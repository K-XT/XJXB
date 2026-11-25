use crate::errors::{
    AGENT_BUDGET_EXHAUSTED, AGENT_EMPTY_GOAL, AGENT_STEP_BUDGET_EXHAUSTED, AGENT_TIMEOUT,
    AGENT_TOOL_UNREGISTERED, AGENT_TRACE_LIMIT, AgentError,
};
use crate::plan::validate_plan;
use crate::state::AgentState;
use crate::types::*;
use std::collections::BTreeSet;

fn fail(
    trace: &mut AgentTrace,
    code: &'static str,
    field: Option<&str>,
    termination: TerminationReason,
) -> AgentOutcome {
    trace.state = AgentState::Failed;
    trace.termination = Some(termination);
    AgentOutcome::Err(AgentError::new(code, field))
}
fn cancelled(trace: &AgentTrace) -> AgentOutcome {
    let mut trace = trace.clone();
    trace.state = AgentState::Cancelled;
    trace.termination = Some(TerminationReason::Cancelled);
    AgentOutcome::Ok(trace)
}
#[rustfmt::skip]
impl Agent {
    pub fn run(&mut self, input: &RunInput<'_>, ports: &mut PortSet<'_>) -> AgentOutcome {
        if input.goal.trim().is_empty() { return AgentOutcome::Err(AgentError::new(AGENT_EMPTY_GOAL, Some("goal"))); }
        let mut trace = AgentTrace { run_id: input.run_id.to_owned(), plan_id: input.plan_id.to_owned(), start: AgentState::Planning, state: AgentState::Planning, plan: None, steps: Vec::new(), reflections: Vec::new(), blocked: Vec::new(), pending: None, termination: None, transition_log: Vec::new(), bytes_used: 0 };
        if ports.cancel.is_cancelled() { return cancelled(&trace); }
        let mut executed = BTreeSet::new();
        let mut failures = 0u8;
        let mut last: Option<Observation> = None;
        for round in 1..=self.config.max_rounds {
            if ports.cancel.is_cancelled() { return cancelled(&trace); }
            if ports.clock.expired() { return fail(&mut trace, AGENT_TIMEOUT, Some("clock"), TerminationReason::Timeout); }
            if !ports.budget.precheck() { return fail(&mut trace, AGENT_BUDGET_EXHAUSTED, Some("budget"), TerminationReason::BudgetExhausted); }
            let reply = match ports.gateway.round(input.goal, trace.plan.as_ref(), last.as_ref()) { Ok(value) => value, Err(error) => { trace.state = AgentState::Failed; trace.termination = Some(TerminationReason::Failed); return AgentOutcome::Err(error); } };
            match reply {
                GatewayReply::Finish => { trace.state = AgentState::Done; trace.termination = Some(TerminationReason::GoalReached); return AgentOutcome::Ok(trace); }
                GatewayReply::Plan(draft) => match validate_plan(input.plan_id, input.goal, draft, self.config.max_steps) { Ok(plan) => { trace.plan = Some(plan); trace.state = AgentState::Executing; }, Err(error) => { trace.state = AgentState::Failed; trace.termination = Some(TerminationReason::Failed); return AgentOutcome::Err(error); } },
                GatewayReply::Call(call, _) => {
                    if !ports.tools.catalog().iter().any(|meta| meta.name == call.name.as_str()) { return fail(&mut trace, AGENT_TOOL_UNREGISTERED, Some("tool"), TerminationReason::ToolUnregistered); }
                    let key = format!("{}:{}", call.name, args_digest(&call.args));
                    if executed.contains(&key) { trace.blocked.push(BlockedCall { round, tool: call.name.clone(), args_digest: args_digest(&call.args) }); continue; }
                    if ports.tools.catalog().iter().any(|meta| meta.name == call.name.as_str() && meta.confirm_required) {
                        trace.pending = Some(PendingCall { round, call }); trace.state = AgentState::AwaitingUser; trace.termination = Some(TerminationReason::AwaitingUser); return AgentOutcome::Ok(trace);
                    }
                    executed.insert(key);
                    if ports.cancel.is_cancelled() { return cancelled(&trace); }
                    let observation = ports.tools.call(&call);
                    if observation.status == ObservationStatus::Failed { failures += 1; } else { failures = 0; }
                    trace.bytes_used = trace.bytes_used.saturating_add(observation.text_chars as u32);
                    trace.steps.push(AgentStep { seq: trace.steps.len() as u8 + 1, round, call, observation: observation.clone() });
                    last = Some(observation);
                    if ports.cancel.is_cancelled() { return cancelled(&trace); }
                    if trace.steps.len() >= usize::from(self.config.max_steps) {
                        if trace.steps.len() % usize::from(self.config.reflect_every) == 0 { trace.reflections.push(ReflectRecord { after_step: trace.steps.len() as u8, reason: ReflectReason::Cadence, exit: ReflectExit::Executing }); }
                        match ports.gateway.round(input.goal, trace.plan.as_ref(), last.as_ref()) {
                            Ok(GatewayReply::Finish) => { trace.state = AgentState::Done; trace.termination = Some(TerminationReason::GoalReached); return AgentOutcome::Ok(trace); }
                            _ => { return fail(&mut trace, AGENT_STEP_BUDGET_EXHAUSTED, Some("steps"), TerminationReason::StepBudget); }
                        }
                    }
                    if trace.bytes_used > self.config.max_trace_bytes { return fail(&mut trace, AGENT_TRACE_LIMIT, Some("trace"), TerminationReason::TraceLimit); }
                    if failures >= self.config.max_consecutive_failures || trace.steps.len() % usize::from(self.config.reflect_every) == 0 { trace.reflections.push(ReflectRecord { after_step: trace.steps.len() as u8, reason: if failures >= self.config.max_consecutive_failures { ReflectReason::ConsecutiveFailures } else { ReflectReason::Cadence }, exit: ReflectExit::Executing }); }
                }
            }
        }
        fail(&mut trace, AGENT_STEP_BUDGET_EXHAUSTED, Some("rounds"), TerminationReason::RoundBudget)
    }
    pub fn resume(&mut self, mut trace: AgentTrace, decision: UserDecision, ports: &mut PortSet<'_>) -> AgentOutcome {
        if trace.state != AgentState::AwaitingUser { return AgentOutcome::Err(AgentError::new(crate::errors::AGENT_INVALID_TRANSITION, Some("state"))); }
        if ports.cancel.is_cancelled() { trace.state = AgentState::Cancelled; trace.termination = Some(TerminationReason::Cancelled); return AgentOutcome::Ok(trace); }
        match decision {
            UserDecision::Reject => { trace.state = AgentState::Cancelled; trace.termination = Some(TerminationReason::Cancelled); AgentOutcome::Ok(trace) }
            UserDecision::Confirm => { let Some(pending) = trace.pending.take() else { return AgentOutcome::Err(AgentError::new(crate::errors::AGENT_INVALID_TRANSITION, Some("pending"))); }; let observation = ports.tools.call(&pending.call); trace.steps.push(AgentStep { seq: trace.steps.len() as u8 + 1, round: pending.round, call: pending.call, observation }); trace.state = AgentState::Executing; trace.termination = None; AgentOutcome::Ok(trace) }
        }
    }
}
