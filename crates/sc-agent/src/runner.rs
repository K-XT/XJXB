use crate::errors::{
    AGENT_BUDGET_EXHAUSTED, AGENT_EMPTY_GOAL, AGENT_STEP_BUDGET_EXHAUSTED, AGENT_TIMEOUT,
    AGENT_TOOL_UNREGISTERED, AGENT_TRACE_LIMIT, AgentError,
};
use crate::plan::validate_plan;
use crate::state::{AgentEvent, AgentState, transition};
use crate::types::*;
use std::collections::BTreeSet;

/// 唯一的状态变更入口：先校验转换是否合法，再追加 TransitionLog，最后改 state。
/// 转换非法时不改 state、不写日志，直接返回 agent.invalid_transition。
fn advance(trace: &mut AgentTrace, event: AgentEvent) -> Result<(), AgentError> {
    let entry = transition(trace.state, event)?;
    let to = entry.to;
    trace.transition_log.push(entry);
    trace.state = to;
    Ok(())
}

fn fail(
    trace: &mut AgentTrace,
    code: &'static str,
    field: Option<&str>,
    termination: TerminationReason,
) -> AgentOutcome {
    if let Err(error) = advance(trace, AgentEvent::ToolFailed) {
        trace.termination = Some(termination);
        return AgentOutcome::Err(error);
    }
    trace.termination = Some(termination);
    AgentOutcome::Err(AgentError::new(code, field))
}

fn cancelled(trace: &mut AgentTrace) -> AgentOutcome {
    if let Err(error) = advance(trace, AgentEvent::Cancel) {
        trace.termination = Some(TerminationReason::Cancelled);
        return AgentOutcome::Err(error);
    }
    trace.termination = Some(TerminationReason::Cancelled);
    AgentOutcome::Ok(trace.clone())
}

#[rustfmt::skip]
fn executed_key(call: &ToolCall) -> String { format!("{}:{}", call.name, args_digest(&call.args)) }
#[rustfmt::skip]
impl Agent {
    pub fn run(&mut self, input: &RunInput<'_>, ports: &mut PortSet<'_>) -> AgentOutcome {
        if input.goal.trim().is_empty() { return AgentOutcome::Err(AgentError::new(AGENT_EMPTY_GOAL, Some("goal"))); }
        let mut trace = AgentTrace { run_id: input.run_id.to_owned(), plan_id: input.plan_id.to_owned(), goal: input.goal.to_owned(), start: AgentState::Planning, state: AgentState::Planning, plan: None, steps: Vec::new(), reflections: Vec::new(), blocked: Vec::new(), pending: None, termination: None, transition_log: Vec::new(), bytes_used: 0 };
        if ports.cancel.is_cancelled() { return cancelled(&mut trace); }
        self.drive(trace, ports)
    }
    fn drive(&mut self, mut trace: AgentTrace, ports: &mut PortSet<'_>) -> AgentOutcome {
        let goal = trace.goal.clone();
        let plan_id = trace.plan_id.clone();
        let mut executed = trace.steps.iter().map(|step| executed_key(&step.call)).collect::<BTreeSet<_>>();
        let mut failures = 0u8;
        for step in trace.steps.iter().rev() { if step.observation.status == ObservationStatus::Failed { failures += 1; } else { break; } }
        let mut last = trace.steps.last().map(|step| step.observation.clone());
        let mut round = trace.steps.last().map(|step| step.round).unwrap_or(0);
        while round < self.config.max_rounds {
            round += 1;
            if ports.cancel.is_cancelled() { return cancelled(&mut trace); }
            if ports.clock.expired() { return fail(&mut trace, AGENT_TIMEOUT, Some("clock"), TerminationReason::Timeout); }
            if !ports.budget.precheck() { return fail(&mut trace, AGENT_BUDGET_EXHAUSTED, Some("budget"), TerminationReason::BudgetExhausted); }
            let reply = match ports.gateway.round(&goal, trace.plan.as_ref(), last.as_ref()) {
                Ok(value) => value,
                Err(error) => {
                    if let Err(transition_error) = advance(&mut trace, AgentEvent::ToolFailed) { return AgentOutcome::Err(transition_error); }
                    trace.termination = Some(TerminationReason::Failed);
                    return AgentOutcome::Err(error);
                }
            };
            match reply {
                GatewayReply::Finish => { if let Err(error) = advance(&mut trace, AgentEvent::GoalReached) { return AgentOutcome::Err(error); } trace.termination = Some(TerminationReason::GoalReached); return AgentOutcome::Ok(trace); }
                GatewayReply::Plan(draft) => match validate_plan(&plan_id, &goal, draft, self.config.max_steps) {
                    Ok(plan) => {
                        if let Some(last) = trace.reflections.last_mut() && last.exit == ReflectExit::Executing { last.exit = ReflectExit::Planning; }
                        trace.plan = Some(plan);
                        if let Err(error) = advance(&mut trace, AgentEvent::PlanReady) { return AgentOutcome::Err(error); }
                    }
                    Err(error) => {
                        if let Err(transition_error) = advance(&mut trace, AgentEvent::ToolFailed) { return AgentOutcome::Err(transition_error); }
                        trace.termination = Some(TerminationReason::Failed);
                        return AgentOutcome::Err(error);
                    }
                },
                GatewayReply::Call(call, _) => {
                    if !ports.tools.catalog().iter().any(|meta| meta.name == call.name.as_str()) { return fail(&mut trace, AGENT_TOOL_UNREGISTERED, Some("tool"), TerminationReason::ToolUnregistered); }
                    let key = executed_key(&call);
                    if executed.contains(&key) { trace.blocked.push(BlockedCall { round, tool: call.name.clone(), args_digest: args_digest(&call.args) }); continue; }
                    if ports.tools.catalog().iter().any(|meta| meta.name == call.name.as_str() && meta.confirm_required) {
                        trace.pending = Some(PendingCall { round, call });
                        if let Err(error) = advance(&mut trace, AgentEvent::ConfirmRequired) { return AgentOutcome::Err(error); }
                        trace.termination = Some(TerminationReason::AwaitingUser);
                        return AgentOutcome::Ok(trace);
                    }
                    executed.insert(key);
                    if ports.cancel.is_cancelled() { return cancelled(&mut trace); }
                    let observation = ports.tools.call(&call);
                    if observation.status == ObservationStatus::Failed { failures += 1; } else { failures = 0; }
                    trace.bytes_used = trace.bytes_used.saturating_add(observation.text_chars as u32);
                    trace.steps.push(AgentStep { seq: trace.steps.len() as u8 + 1, round, call, observation: observation.clone() });
                    last = Some(observation);
                    if ports.cancel.is_cancelled() { return cancelled(&mut trace); }
                    if trace.steps.len() >= usize::from(self.config.max_steps) {
                        if trace.steps.len().is_multiple_of(usize::from(self.config.reflect_every)) { trace.reflections.push(ReflectRecord { after_step: trace.steps.len() as u8, reason: ReflectReason::Cadence, exit: ReflectExit::Executing }); }
                        match ports.gateway.round(&goal, trace.plan.as_ref(), last.as_ref()) {
                            Ok(GatewayReply::Finish) => { if let Err(error) = advance(&mut trace, AgentEvent::GoalReached) { return AgentOutcome::Err(error); } trace.termination = Some(TerminationReason::GoalReached); return AgentOutcome::Ok(trace); }
                            _ => { return fail(&mut trace, AGENT_STEP_BUDGET_EXHAUSTED, Some("steps"), TerminationReason::StepBudget); }
                        }
                    }
                    if trace.bytes_used > self.config.max_trace_bytes { return fail(&mut trace, AGENT_TRACE_LIMIT, Some("trace"), TerminationReason::TraceLimit); }
                    let reason = if failures >= self.config.max_consecutive_failures {
                        Some(ReflectReason::ConsecutiveFailures)
                    } else if trace.steps.len().is_multiple_of(usize::from(self.config.reflect_every)) {
                        Some(ReflectReason::Cadence)
                    } else {
                        None
                    };
                    if let Some(reason) = reason {
                        // 连续失败说明原计划已不可行，需要退回 Planning 重新规划；
                        // 其余情况只是节奏性反思，继续沿用当前计划。
                        let replan = matches!(reason, ReflectReason::ConsecutiveFailures);
                        let exit = if replan { ReflectExit::Planning } else { ReflectExit::Executing };
                        // 只有 Executing 接受 Reflect* 事件：网关允许在 Planning 下直接返回
                        // Call（跳过出计划），此时记录反思但不驱动状态机。
                        if trace.state == AgentState::Executing {
                            // Executing --ReflectContinue--> Reflecting --Reflect*--> Executing|Planning。
                            if let Err(error) = advance(&mut trace, AgentEvent::ReflectContinue) {
                                return AgentOutcome::Err(error);
                            }
                            let exit_event = if replan {
                                AgentEvent::ReflectReplan
                            } else {
                                AgentEvent::ReflectContinue
                            };
                            if let Err(error) = advance(&mut trace, exit_event) {
                                return AgentOutcome::Err(error);
                            }
                        }
                        trace.reflections.push(ReflectRecord {
                            after_step: trace.steps.len() as u8,
                            reason,
                            exit,
                        });
                    }
                }
            }
        }
        fail(&mut trace, AGENT_STEP_BUDGET_EXHAUSTED, Some("rounds"), TerminationReason::RoundBudget)
    }
    pub fn resume(&mut self, mut trace: AgentTrace, decision: UserDecision, ports: &mut PortSet<'_>) -> AgentOutcome {
        if trace.state != AgentState::AwaitingUser { return AgentOutcome::Err(AgentError::new(crate::errors::AGENT_INVALID_TRANSITION, Some("state"))); }
        if ports.cancel.is_cancelled() {
            if let Err(error) = advance(&mut trace, AgentEvent::Cancel) { return AgentOutcome::Err(error); }
            trace.termination = Some(TerminationReason::Cancelled);
            return AgentOutcome::Ok(trace);
        }
        match decision {
            UserDecision::Reject => {
                if let Err(error) = advance(&mut trace, AgentEvent::UserRejected) { return AgentOutcome::Err(error); }
                trace.termination = Some(TerminationReason::Cancelled);
                AgentOutcome::Ok(trace)
            }
            UserDecision::Confirm => {
                let Some(pending) = trace.pending.take() else { return AgentOutcome::Err(AgentError::new(crate::errors::AGENT_INVALID_TRANSITION, Some("pending"))); };
                let observation = ports.tools.call(&pending.call);
                trace.bytes_used = trace.bytes_used.saturating_add(observation.text_chars as u32);
                trace.steps.push(AgentStep { seq: trace.steps.len() as u8 + 1, round: pending.round, call: pending.call, observation });
                if let Err(error) = advance(&mut trace, AgentEvent::UserConfirmed) { return AgentOutcome::Err(error); }
                trace.termination = None;
                self.drive(trace, ports)
            }
        }
    }
}
