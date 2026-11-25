use sc_agent::{
    Agent, AgentError, AgentOutcome, AgentState, ArgValue, Args, BudgetPort, CancelSignal,
    ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PortSet, RunInput,
    RuntimeConfig, ToolCall, ToolMeta, ToolPort,
};

const NAMES: [&str; 7] = ["parse", "extract", "index", "match", "tree", "kp", "attach"];
struct NoCancel;
impl CancelSignal for NoCancel {
    fn is_cancelled(&self) -> bool {
        false
    }
}

struct Gateway {
    step: usize,
}
impl GatewayPort for Gateway {
    fn round(
        &mut self,
        _goal: &str,
        _plan: Option<&sc_agent::Plan>,
        _last: Option<&Observation>,
    ) -> Result<GatewayReply, AgentError> {
        if self.step >= 12 {
            return Ok(GatewayReply::Finish);
        }
        let index = self.step;
        self.step += 1;
        Ok(GatewayReply::Call(
            ToolCall {
                name: NAMES[index % 7].to_owned(),
                args: Args(vec![("i".to_owned(), ArgValue::Int(index as i64))]),
                idempotency_key: None,
            },
            false,
        ))
    }
}
struct Tools;
impl ToolPort for Tools {
    fn catalog(&self) -> &[ToolMeta] {
        &[
            ToolMeta {
                name: "parse",
                confirm_required: false,
            },
            ToolMeta {
                name: "extract",
                confirm_required: false,
            },
            ToolMeta {
                name: "index",
                confirm_required: false,
            },
            ToolMeta {
                name: "match",
                confirm_required: false,
            },
            ToolMeta {
                name: "tree",
                confirm_required: false,
            },
            ToolMeta {
                name: "kp",
                confirm_required: false,
            },
            ToolMeta {
                name: "attach",
                confirm_required: false,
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
#[test]
fn ag_rt11_twelve_steps_seven_tools() {
    let mut agent = Agent::new(RuntimeConfig::default()).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway { step: 0 };
    let mut tools = Tools;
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
            run_id: "rt11",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    ) {
        AgentOutcome::Ok(trace) => trace,
        AgentOutcome::Err(error) => panic!("{}", error.code),
    };
    assert_eq!(trace.state, AgentState::Done);
    assert_eq!(trace.steps.len(), 12);
    let mut tools_used = trace
        .steps
        .iter()
        .map(|step| step.call.name.clone())
        .collect::<Vec<_>>();
    tools_used.sort();
    tools_used.dedup();
    assert_eq!(tools_used.len(), 7);
    assert_eq!(trace.reflections.len(), 4);
    assert_eq!(
        trace.termination,
        Some(sc_agent::TerminationReason::GoalReached)
    );
}
fn replay(config: RuntimeConfig) -> AgentOutcome {
    let mut agent = Agent::new(config).unwrap_or_else(|_| panic!("agent"));
    let mut gateway = Gateway { step: 0 };
    let mut tools = Tools;
    let mut budget = Budget;
    let clock = Clock;
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &NoCancel,
    };
    agent.run(
        &RunInput {
            run_id: "rt11",
            plan_id: "p",
            goal: "g",
        },
        &mut ports,
    )
}
#[test]
fn ag_rt11_determinism_100() {
    let digests = (0..100)
        .map(|_| match replay(RuntimeConfig::default()) {
            AgentOutcome::Ok(trace) => sc_agent::trace_digest(&trace),
            AgentOutcome::Err(error) => panic!("{}", error.code),
        })
        .collect::<Vec<_>>();
    assert!(digests.iter().all(|digest| *digest == digests[0]));
}
#[test]
fn ag_rt11_trace_cap() {
    let config = RuntimeConfig {
        max_trace_bytes: 4,
        ..RuntimeConfig::default()
    };
    match replay(config) {
        AgentOutcome::Err(error) => assert_eq!(error.code, sc_agent::AGENT_TRACE_LIMIT),
        AgentOutcome::Ok(_) => panic!("expected trace limit"),
    }
}
