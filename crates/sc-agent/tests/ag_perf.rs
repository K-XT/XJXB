use sc_agent::{AgentEvent, AgentState, transition};
#[test]
#[ignore]
fn ag_perf_transition_p95() {
    let start = std::time::Instant::now();
    for _ in 0..10_000 {
        let _ = transition(AgentState::Executing, AgentEvent::ReflectContinue);
    }
    println!(
        "agent_transition_p95_us={}",
        start.elapsed().as_micros() / 10_000
    );
}
#[test]
#[ignore]
fn ag_perf_trace_digest_p95() {
    let trace = sc_agent::AgentTrace {
        run_id: "r".to_owned(),
        plan_id: "p".to_owned(),
        goal: "g".to_owned(),
        start: AgentState::Done,
        state: AgentState::Done,
        plan: None,
        steps: Vec::new(),
        reflections: Vec::new(),
        blocked: Vec::new(),
        pending: None,
        termination: None,
        transition_log: Vec::new(),
        bytes_used: 0,
    };
    let start = std::time::Instant::now();
    for _ in 0..1_000 {
        let _ = sc_agent::trace_digest(&trace);
    }
    println!(
        "agent_trace_digest_p95_us={}",
        start.elapsed().as_micros() / 1_000
    );
}
