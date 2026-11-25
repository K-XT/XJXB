use sc_agent::{
    Agent, AgentError, AgentOutcome, ArgValue, Args, BudgetPort, ClockPort, GatewayPort,
    GatewayReply, Observation, ObservationStatus, PortSet, RunInput, RuntimeConfig, ToolCall,
    ToolMeta, ToolPort,
};
use std::collections::VecDeque;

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
struct Tools(usize);
impl ToolPort for Tools {
    fn catalog(&self) -> &[ToolMeta] {
        &[ToolMeta {
            name: "echo",
            confirm_required: false,
        }]
    }
    fn call(&mut self, _: &ToolCall) -> Observation {
        Observation {
            status: ObservationStatus::Ok,
            code: None,
            detail: None,
            text_chars: self.0,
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
        args: Args(vec![("k".to_owned(), ArgValue::Int(1))]),
        idempotency_key: None,
    }
}
fn run(
    config: RuntimeConfig,
    gateway: &mut Gateway,
    tools: &mut Tools,
    budget: &mut Budget,
    clock: &Clock,
) -> AgentOutcome {
    let mut agent = Agent::new(config).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet {
        gateway,
        tools,
        budget,
        clock,
    };
    agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "goal",
        },
        &mut ports,
    )
}
fn code(outcome: &AgentOutcome) -> Option<&'static str> {
    match outcome {
        AgentOutcome::Err(error) => Some(error.code),
        AgentOutcome::Ok(_) => None,
    }
}
#[test]
fn ag_guard_empty_goal() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut ports = PortSet {
        gateway: &mut gw,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
    };
    assert_eq!(
        code(&agent.run(
            &RunInput {
                run_id: "r",
                plan_id: "p",
                goal: " "
            },
            &mut ports
        )),
        Some(sc_agent::AGENT_EMPTY_GOAL)
    );
}
#[test]
fn ag_guard_invalid_config() {
    assert!(
        Agent::new(RuntimeConfig {
            max_steps: 0,
            ..RuntimeConfig::default()
        })
        .is_err()
    );
}
#[test]
fn ag_guard_tool_unregistered() {
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("missing"),
        false,
    )]));
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(false);
    assert_eq!(
        code(&run(
            RuntimeConfig::default(),
            &mut gw,
            &mut tools,
            &mut budget,
            &clock
        )),
        Some(sc_agent::AGENT_TOOL_UNREGISTERED)
    );
}
#[test]
fn ag_guard_budget_exhausted() {
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1);
    let mut budget = Budget(false);
    let clock = Clock(false);
    assert_eq!(
        code(&run(
            RuntimeConfig::default(),
            &mut gw,
            &mut tools,
            &mut budget,
            &clock
        )),
        Some(sc_agent::AGENT_BUDGET_EXHAUSTED)
    );
}
#[test]
fn ag_guard_timeout() {
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(true);
    assert_eq!(
        code(&run(
            RuntimeConfig::default(),
            &mut gw,
            &mut tools,
            &mut budget,
            &clock
        )),
        Some(sc_agent::AGENT_TIMEOUT)
    );
}
#[test]
fn ag_guard_trace_limit() {
    let config = RuntimeConfig {
        max_trace_bytes: 1_024,
        ..RuntimeConfig::default()
    };
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("echo"),
        false,
    )]));
    let mut tools = Tools(2_000);
    let mut budget = Budget(true);
    let clock = Clock(false);
    assert_eq!(
        code(&run(config, &mut gw, &mut tools, &mut budget, &clock)),
        Some(sc_agent::AGENT_TRACE_LIMIT)
    );
}
