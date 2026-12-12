use sc_agent::{
    Agent, AgentError, AgentOutcome, AgentState, ArgValue, Args, BudgetPort, CancelSignal,
    ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PlanDraft, PlanStepDraft,
    PortSet, ReflectExit, ReflectReason, RunInput, RuntimeConfig, ToolCall, ToolMeta, ToolPort,
    UserDecision,
};
use std::collections::VecDeque;

struct NoCancel;
impl CancelSignal for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

struct Gateway(VecDeque<GatewayReply>);
impl GatewayPort for Gateway {
    fn round(
        &mut self,
        _: &str,
        _: Option<&sc_agent::Plan>,
        _: Option<&Observation>,
    ) -> Result<GatewayReply, AgentError> {
        Ok(self.0.pop_front().unwrap_or(GatewayReply::Finish))
    }
}
struct Tools {
    fail: bool,
}
impl ToolPort for Tools {
    fn catalog(&self) -> &[ToolMeta] {
        &[
            ToolMeta {
                name: "echo",
                confirm_required: false,
            },
            ToolMeta {
                name: "confirm",
                confirm_required: true,
            },
        ]
    }

    fn call(&mut self, _: &ToolCall) -> Observation {
        Observation {
            status: if self.fail {
                ObservationStatus::Failed
            } else {
                ObservationStatus::Ok
            },
            code: None,
            detail: None,
            text_chars: 1,
            truncated: false,
        }
    }
}
struct Budget;
impl BudgetPort for Budget {
    fn precheck(&mut self) -> bool {
        true
    }
}
struct Clock;
impl ClockPort for Clock {
    fn expired(&self) -> bool {
        false
    }
}
fn call(name: &str, index: i64) -> ToolCall {
    ToolCall {
        name: name.to_owned(),
        args: Args(vec![("i".to_owned(), ArgValue::Int(index))]),
        idempotency_key: None,
    }
}
fn run(config: RuntimeConfig, gateway: &mut Gateway, tools: &mut Tools) -> AgentOutcome {
    let mut agent = Agent::new(config).unwrap_or_else(|_| panic!("agent"));
    let mut budget = Budget;
    let clock = Clock;
    let mut ports = PortSet {
        gateway,
        tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    )
}
#[test]
fn ag_loop_repeated_call_blocked() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: false };
    match run(
        RuntimeConfig {
            max_rounds: 4,
            ..RuntimeConfig::default()
        },
        &mut gateway,
        &mut tools,
    ) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.steps.len(), 1);
            assert_eq!(trace.blocked.len(), 1);
            assert_eq!(trace.state, AgentState::Done);
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_loop_consecutive_failures_reflect() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 2), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: true };
    match run(
        RuntimeConfig {
            max_consecutive_failures: 2,
            ..RuntimeConfig::default()
        },
        &mut gateway,
        &mut tools,
    ) {
        AgentOutcome::Ok(trace) => assert!(
            trace
                .reflections
                .iter()
                .any(|record| record.reason == sc_agent::ReflectReason::ConsecutiveFailures)
        ),
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_loop_cadence_reflect() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 2), false),
        GatewayReply::Call(call("echo", 3), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: false };
    match run(
        RuntimeConfig {
            reflect_every: 3,
            ..RuntimeConfig::default()
        },
        &mut gateway,
        &mut tools,
    ) {
        AgentOutcome::Ok(trace) => assert!(
            trace
                .reflections
                .iter()
                .any(|record| record.reason == sc_agent::ReflectReason::Cadence)
        ),
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
/// 反思必须真正驱动状态机：Executing → Reflecting → Executing。
#[test]
fn ag_loop_reflect_enters_reflecting_state() {
    let config = RuntimeConfig {
        reflect_every: 1,
        ..RuntimeConfig::default()
    };
    // 先出计划再调工具，保证工具执行时处于 Executing。
    let draft = PlanDraft {
        steps: vec![PlanStepDraft {
            intent: "查一下".to_owned(),
            target_tool: Some("echo".to_owned()),
            args: Args::default(),
        }],
    };
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Plan(draft),
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: false };
    let outcome = run(config, &mut gateway, &mut tools);
    let AgentOutcome::Ok(trace) = outcome else {
        panic!("expected ok trace");
    };
    assert_eq!(trace.reflections.len(), 1, "应当记录一次反思");
    assert_eq!(trace.reflections[0].reason, ReflectReason::Cadence);
    assert_eq!(trace.reflections[0].exit, ReflectExit::Executing);
    // 转换日志里必须能看到 Reflecting 这一站。
    assert!(
        trace
            .transition_log
            .iter()
            .any(|entry| entry.to == AgentState::Reflecting),
        "反思应当真正经过 Reflecting 状态：{:?}",
        trace.transition_log
    );
    assert_eq!(trace.state, AgentState::Done);
}

/// 连续失败必须触发重规划：Reflecting → Planning，旧计划被丢弃。
#[test]
fn ag_loop_consecutive_failures_replan_to_planning() {
    let config = RuntimeConfig {
        reflect_every: 100,
        max_consecutive_failures: 2,
        ..RuntimeConfig::default()
    };
    let draft = PlanDraft {
        steps: vec![PlanStepDraft {
            intent: "查一下".to_owned(),
            target_tool: Some("echo".to_owned()),
            args: Args::default(),
        }],
    };
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Plan(draft),
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 2), false),
        GatewayReply::Plan(PlanDraft {
            steps: vec![PlanStepDraft {
                intent: "换路子".to_owned(),
                target_tool: Some("echo".to_owned()),
                args: Args::default(),
            }],
        }),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: true };
    let outcome = run(config, &mut gateway, &mut tools);
    let AgentOutcome::Ok(trace) = outcome else {
        panic!("expected ok trace");
    };
    assert_eq!(trace.reflections.len(), 1);
    assert_eq!(
        trace.reflections[0].reason,
        ReflectReason::ConsecutiveFailures
    );
    assert_eq!(trace.reflections[0].exit, ReflectExit::Planning);
    assert!(
        trace
            .transition_log
            .iter()
            .any(|entry| entry.to == AgentState::Planning),
        "重规划应当回到 Planning：{:?}",
        trace.transition_log
    );
    // 新计划必须替换旧计划。
    let plan = trace.plan.unwrap_or_else(|| panic!("plan"));
    assert_eq!(plan.steps[0].intent, "换路子");
}

/// 网关在 Planning 下直接返回 Call 时，反思只留痕、不驱动状态机。
#[test]
fn ag_loop_reflect_in_planning_state_only_records() {
    let config = RuntimeConfig {
        reflect_every: 1,
        ..RuntimeConfig::default()
    };
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: false };
    let outcome = run(config, &mut gateway, &mut tools);
    let AgentOutcome::Ok(trace) = outcome else {
        panic!("expected ok trace");
    };
    assert_eq!(trace.reflections.len(), 1, "反思仍应留痕");
    assert!(
        !trace
            .transition_log
            .iter()
            .any(|entry| entry.to == AgentState::Reflecting),
        "Planning 下不应发出 Reflect 事件"
    );
}
#[test]
fn ag_loop_step_budget() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 2), false),
    ]));
    let mut tools = Tools { fail: false };
    assert!(
        matches!(run(RuntimeConfig { max_steps: 1, ..RuntimeConfig::default() }, &mut gateway, &mut tools), AgentOutcome::Err(error) if error.code == sc_agent::AGENT_STEP_BUDGET_EXHAUSTED)
    );
}
#[test]
fn ag_loop_round_budget() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 1), false),
        GatewayReply::Call(call("echo", 2), false),
    ]));
    let mut tools = Tools { fail: false };
    assert!(
        matches!(run(RuntimeConfig { max_rounds: 1, ..RuntimeConfig::default() }, &mut gateway, &mut tools), AgentOutcome::Err(error) if error.code == sc_agent::AGENT_STEP_BUDGET_EXHAUSTED)
    );
}
#[test]
fn ag_loop_confirm_pending() {
    let mut gateway = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("confirm", 1),
        false,
    )]));
    let mut tools = Tools { fail: false };
    match run(RuntimeConfig::default(), &mut gateway, &mut tools) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.state, AgentState::AwaitingUser);
            assert!(trace.pending.is_some());
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_loop_resume_reject() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("confirm", 1),
        false,
    )]));
    let mut tools = Tools { fail: false };
    let mut budget = Budget;
    let clock = Clock;
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    let trace = match agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    ) {
        AgentOutcome::Ok(trace) => trace,
        AgentOutcome::Err(error) => panic!("{}", error.code),
    };
    match agent.resume(trace, UserDecision::Reject, &mut ports) {
        AgentOutcome::Ok(trace) => assert_eq!(trace.state, AgentState::Cancelled),
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_loop_resume_invalid() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway(VecDeque::from(vec![GatewayReply::Finish]));
    let mut tools = Tools { fail: false };
    let mut budget = Budget;
    let clock = Clock;
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    let trace = match agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    ) {
        AgentOutcome::Ok(trace) => trace,
        AgentOutcome::Err(error) => panic!("{}", error.code),
    };
    assert!(
        matches!(agent.resume(trace, UserDecision::Confirm, &mut ports), AgentOutcome::Err(error) if error.code == sc_agent::AGENT_INVALID_TRANSITION)
    );
}
#[test]
fn ag_loop_blocked_not_in_steps() {
    let mut gateway = Gateway(VecDeque::from(vec![
        GatewayReply::Call(call("echo", 7), false),
        GatewayReply::Call(call("echo", 7), false),
        GatewayReply::Finish,
    ]));
    let mut tools = Tools { fail: false };
    match run(RuntimeConfig::default(), &mut gateway, &mut tools) {
        AgentOutcome::Ok(trace) => assert_eq!(
            trace
                .steps
                .iter()
                .filter(|step| step.call.name == "echo")
                .count(),
            1
        ),
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
