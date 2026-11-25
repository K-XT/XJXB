use sc_agent::{
    Agent, AgentError, AgentOutcome, AgentState, ArgValue, Args, BudgetPort, CancelSignal,
    ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PortSet, RunInput,
    RuntimeConfig, ToolCall, ToolMeta, ToolPort, UserDecision,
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
