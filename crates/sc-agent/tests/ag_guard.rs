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
    cancel: &dyn CancelSignal,
) -> AgentOutcome {
    let mut agent = Agent::new(config).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet {
        gateway,
        tools,
        budget,
        clock,
        cancel,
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
        cancel: &NoCancel,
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
            &clock,
            &NoCancel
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
            &clock,
            &NoCancel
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
            &clock,
            &NoCancel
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
        code(&run(
            config,
            &mut gw,
            &mut tools,
            &mut budget,
            &clock,
            &NoCancel
        )),
        Some(sc_agent::AGENT_TRACE_LIMIT)
    );
}
#[rustfmt::skip]
struct Cancel(bool);
#[rustfmt::skip]
impl CancelSignal for Cancel { fn is_cancelled(&self) -> bool { self.0 } }
#[rustfmt::skip]
struct ConfirmTools;
#[rustfmt::skip]
impl ToolPort for ConfirmTools {
    fn catalog(&self) -> &[ToolMeta] { &[ToolMeta { name: "danger", confirm_required: true }, ToolMeta { name: "echo", confirm_required: false }] }
    fn call(&mut self, _: &ToolCall) -> Observation { Observation { status: ObservationStatus::Ok, code: None, detail: None, text_chars: 1, truncated: false } }
}
#[rustfmt::skip]
struct BadGateway;
#[rustfmt::skip]
impl GatewayPort for BadGateway {
    fn round(&mut self, _: &str, _: Option<&sc_agent::Plan>, _: Option<&Observation>) -> Result<GatewayReply, AgentError> { Err(AgentError::new(sc_agent::AGENT_UPSTREAM_FAILED, Some("gateway"))) }
}
struct CountingBudget(usize);
impl BudgetPort for CountingBudget {
    fn precheck(&mut self) -> bool {
        self.0 += 1;
        true
    }
}
#[test]
fn ag_guard_config_defaults() {
    let d = RuntimeConfig::default();
    assert_eq!(
        (
            d.max_steps,
            d.max_rounds,
            d.max_trace_bytes,
            d.reflect_every
        ),
        (12, 12, 262_144, 3)
    );
}
#[test]
fn ag_guard_cancel_no_side_effect() {
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("echo"),
        false,
    )]));
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(false);
    let cancel = Cancel(true);
    match run(
        RuntimeConfig::default(),
        &mut gw,
        &mut tools,
        &mut budget,
        &clock,
        &cancel,
    ) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.state, AgentState::Cancelled);
            assert!(trace.steps.is_empty());
            assert_eq!(
                trace.termination,
                Some(sc_agent::TerminationReason::Cancelled)
            );
        }
        AgentOutcome::Err(_) => panic!("cancelled"),
    }
}
#[rustfmt::skip]
#[test]
fn ag_guard_ids_injected() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1); let mut budget = Budget(true); let clock = Clock(false);
    let mut ports = PortSet { gateway: &mut gw, tools: &mut tools, budget: &mut budget, clock: &clock, cancel: &NoCancel };
    let trace = match agent.run(&RunInput { run_id: "run-x", plan_id: "plan-y", goal: "g" }, &mut ports) { AgentOutcome::Ok(t) => t, AgentOutcome::Err(_) => panic!("ok") };
    assert_eq!((trace.run_id.as_str(), trace.plan_id.as_str()), ("run-x", "plan-y"));
}
#[test]
fn ag_guard_error_namespace() {
    for code in [
        sc_agent::AGENT_EMPTY_GOAL,
        sc_agent::AGENT_TIMEOUT,
        sc_agent::AGENT_TRACE_LIMIT,
        sc_agent::AGENT_UPSTREAM_FAILED,
        sc_agent::AGENT_BUDGET_EXHAUSTED,
    ] {
        assert!(code.starts_with("agent."), "{code}");
    }
}
#[test]
fn ag_guard_detail_redact() {
    let error = AgentError::new(sc_agent::AGENT_TIMEOUT, Some("clock"));
    assert!(error.detail.is_none());
}
#[test]
fn ag_guard_upstream_failed() {
    let mut gateway = BadGateway;
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    let outcome = agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    );
    match outcome {
        AgentOutcome::Err(error) => assert_eq!(error.code, sc_agent::AGENT_UPSTREAM_FAILED),
        AgentOutcome::Ok(_) => panic!("expected err"),
    }
}
#[test]
fn ag_guard_outcome_exclusive() {
    let mut gateway = BadGateway;
    let mut tools = Tools(1);
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    let outcome = agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    );
    assert!(matches!(outcome, AgentOutcome::Err(_)));
    assert!(outcome_trace(&outcome).is_none());
}
#[test]
fn ag_guard_budget_precheck() {
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1);
    let mut budget = CountingBudget(0);
    let clock = Clock(false);
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet {
        gateway: &mut gw,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    let _ = agent.run(
        &RunInput {
            run_id: "r",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    );
    assert!(budget.0 >= 1);
}
#[rustfmt::skip]
#[test]
fn ag_guard_step_budget() {
    let config = RuntimeConfig { max_steps: 1, ..RuntimeConfig::default() };
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(call("echo"), false), GatewayReply::Call(call("echo"), false)]));
    let mut tools = Tools(1); let mut budget = Budget(true); let clock = Clock(false);
    assert_eq!(code(&run(config, &mut gw, &mut tools, &mut budget, &clock, &NoCancel)), Some(sc_agent::AGENT_STEP_BUDGET_EXHAUSTED));
}
#[rustfmt::skip]
#[test]
fn ag_guard_trace_step_cap() {
    let config = RuntimeConfig { max_steps: 2, max_trace_bytes: 1_000_000, ..RuntimeConfig::default() };
    let mk = |i: i64| ToolCall { name: "echo".to_owned(), args: Args(vec![("k".to_owned(), ArgValue::Int(i))]), idempotency_key: None };
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(mk(1), false), GatewayReply::Call(mk(2), false), GatewayReply::Call(mk(3), false)]));
    let mut tools = Tools(1); let mut budget = Budget(true); let clock = Clock(false);
    assert_eq!(code(&run(config, &mut gw, &mut tools, &mut budget, &clock, &NoCancel)), Some(sc_agent::AGENT_STEP_BUDGET_EXHAUSTED));
}
#[test]
fn ag_guard_await_confirm() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("danger"),
        false,
    )]));
    let mut tools = ConfirmTools;
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut ports = PortSet {
        gateway: &mut gw,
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
            assert_eq!(trace.state, AgentState::AwaitingUser);
            assert!(trace.pending.is_some());
        }
        AgentOutcome::Err(_) => panic!("await"),
    }
}
fn await_trace() -> (Agent, sc_agent::AgentTrace) {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
        call("danger"),
        false,
    )]));
    let mut tools = ConfirmTools;
    let mut budget = Budget(true);
    let clock = Clock(false);
    let trace = {
        let mut ports = PortSet {
            gateway: &mut gw,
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
            AgentOutcome::Ok(trace) => trace,
            AgentOutcome::Err(_) => panic!("await"),
        }
    };
    (agent, trace)
}
fn resume_with(decision: UserDecision) -> AgentOutcome {
    let (mut agent, trace) = await_trace();
    let mut gw = Gateway(VecDeque::new());
    let mut tools = ConfirmTools;
    let mut budget = Budget(true);
    let clock = Clock(false);
    let mut ports = PortSet {
        gateway: &mut gw,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    agent.resume(trace, decision, &mut ports)
}
#[test]
fn ag_guard_resume_reject() {
    match resume_with(UserDecision::Reject) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.state, AgentState::Cancelled);
            assert!(trace.steps.is_empty());
        }
        AgentOutcome::Err(_) => panic!("reject"),
    }
}
#[test]
fn ag_guard_resume_confirm() {
    match resume_with(UserDecision::Confirm) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.steps.len(), 1);
            assert_eq!(trace.steps[0].call.name, "danger");
        }
        AgentOutcome::Err(_) => panic!("confirm"),
    }
}
#[rustfmt::skip]
#[test]
fn ag_guard_resume_continues() {
    let (mut agent, trace) = await_trace();
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(call("echo"), false), GatewayReply::Finish]));
    let mut tools = ConfirmTools; let mut budget = Budget(true); let clock = Clock(false);
    let mut ports = PortSet { gateway: &mut gw, tools: &mut tools, budget: &mut budget, clock: &clock, cancel: &NoCancel };
    match agent.resume(trace, UserDecision::Confirm, &mut ports) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.steps.len(), 2);
            assert_eq!(trace.steps[1].call.name, "echo");
            assert_eq!(trace.state, AgentState::Done);
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
#[rustfmt::skip]
#[test]
fn ag_guard_entry_goal_bounds() {
    let mut gw = Gateway(VecDeque::new());
    let mut tools = Tools(1); let mut budget = Budget(true); let clock = Clock(false);
    assert_eq!(code(&run(RuntimeConfig::default(), &mut gw, &mut tools, &mut budget, &clock, &NoCancel)), None);
    let mut gw2 = Gateway(VecDeque::new());
    let mut tools2 = Tools(1); let mut budget2 = Budget(true);
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut ports = PortSet { gateway: &mut gw2, tools: &mut tools2, budget: &mut budget2, clock: &clock, cancel: &NoCancel };
    assert_eq!(code(&agent.run(&RunInput { run_id: "r", plan_id: "p", goal: " \t\n" }, &mut ports)), Some(sc_agent::AGENT_EMPTY_GOAL));
}
#[test]
fn ag_guard_determinism_100() {
    let digests = (0..100)
        .map(|_| {
            let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(
                call("echo"),
                false,
            )]));
            let mut tools = Tools(3);
            let mut budget = Budget(true);
            let clock = Clock(false);
            match run(
                RuntimeConfig::default(),
                &mut gw,
                &mut tools,
                &mut budget,
                &clock,
                &NoCancel,
            ) {
                AgentOutcome::Ok(trace) => sc_agent::trace_digest(&trace),
                AgentOutcome::Err(_) => panic!("ok"),
            }
        })
        .collect::<Vec<_>>();
    assert!(digests.iter().all(|digest| *digest == digests[0]));
}
#[rustfmt::skip]
#[test]
fn ag_guard_reflect_replan_exit() {
    let config = RuntimeConfig { reflect_every: 1, ..RuntimeConfig::default() };
    let draft = sc_agent::PlanDraft { steps: vec![sc_agent::PlanStepDraft { intent: "replan".to_owned(), target_tool: None, args: Args::default() }] };
    let mut gw = Gateway(VecDeque::from(vec![GatewayReply::Call(call("echo"), false), GatewayReply::Plan(draft), GatewayReply::Finish]));
    let mut tools = Tools(1); let mut budget = Budget(true); let clock = Clock(false);
    match run(config, &mut gw, &mut tools, &mut budget, &clock, &NoCancel) {
        AgentOutcome::Ok(trace) => {
            assert_eq!(trace.reflections.len(), 1);
            assert_eq!(trace.reflections[0].exit, sc_agent::ReflectExit::Planning);
            assert!(trace.plan.is_some());
            assert_eq!(trace.state, AgentState::Done);
        }
        AgentOutcome::Err(error) => panic!("{}", error.code),
    }
}
fn outcome_trace(outcome: &AgentOutcome) -> Option<&sc_agent::AgentTrace> {
    match outcome {
        AgentOutcome::Ok(trace) => Some(trace),
        AgentOutcome::Err(_) => None,
    }
}
