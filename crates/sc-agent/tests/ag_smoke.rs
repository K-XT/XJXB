use sc_agent::{
    Agent, AgentError, AgentEvent, AgentOutcome, AgentState, ArgValue, Args, BudgetPort,
    CancelSignal, ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PortSet,
    RunInput, RuntimeConfig, ToolCall, ToolMeta, ToolPort, UserDecision,
};
use std::collections::VecDeque;

struct NoCancel;
impl CancelSignal for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

struct Gateway {
    replies: VecDeque<GatewayReply>,
}
impl GatewayPort for Gateway {
    fn round(
        &mut self,
        _goal: &str,
        _plan: Option<&sc_agent::Plan>,
        _last: Option<&Observation>,
    ) -> Result<GatewayReply, AgentError> {
        Ok(self.replies.pop_front().unwrap_or(GatewayReply::Finish))
    }
}
struct Tools;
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

    fn call(&mut self, _call: &ToolCall) -> Observation {
        Observation {
            status: ObservationStatus::Ok,
            code: None,
            detail: None,
            text_chars: 1,
            truncated: false,
        }
    }
}
struct Budget(bool);
impl BudgetPort for Budget {
    fn precheck(&mut self) -> bool {
        self.0
    }
}
struct Clock(bool);
impl ClockPort for Clock {
    fn expired(&self) -> bool {
        self.0
    }
}
fn call(name: &str) -> ToolCall {
    ToolCall {
        name: name.to_owned(),
        args: Args(vec![("k".to_owned(), ArgValue::Text("v".to_owned()))]),
        idempotency_key: None,
    }
}
#[test]
fn ag_run_finish() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway {
        replies: VecDeque::from(vec![
            GatewayReply::Call(call("echo"), false),
            GatewayReply::Finish,
        ]),
    };
    let mut tools = Tools;
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    match agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    ) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.state, AgentState::Done);
            assert_eq!(trace.steps.len(), 1);
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_confirm_resume() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway {
        replies: VecDeque::from(vec![GatewayReply::Call(call("confirm"), false)]),
    };
    let mut tools = Tools;
    let mut budget = Budget(true);
    let clock = Clock(false);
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
    assert_eq!(trace.state, AgentState::AwaitingUser);
    match agent.resume(trace, UserDecision::Confirm, &mut ports) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.state, AgentState::Done);
            assert_eq!(
                trace.termination,
                Some(sc_agent::TerminationReason::GoalReached)
            );
            assert_eq!(trace.steps.len(), 1);
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[test]
fn ag_state_edges() {
    assert_eq!(
        sc_agent::transition(AgentState::Planning, AgentEvent::PlanReady)
            .ok()
            .map(|log| log.to),
        Some(AgentState::Executing)
    );
    assert!(sc_agent::transition(AgentState::Done, AgentEvent::Cancel).is_err());
}
