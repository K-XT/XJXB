use sc_agent::context::{
    CompressAction, ContextBudget, ContextInput, ObservationView, Partition, RetrievalView,
    assemble, compress, plan_compression,
};

fn input() -> ContextInput {
    ContextInput {
        system: "system".to_owned(),
        brief: "brief".to_owned(),
        observations: vec![ObservationView {
            step: 1,
            tool: "echo".to_owned(),
            status: "ok".to_owned(),
            code: None,
            text: "obs".to_owned(),
        }],
        retrieval: vec![RetrievalView {
            source_id: "s1".to_owned(),
            text: "ret".to_owned(),
        }],
        output_reserve_bytes: 100,
    }
}
fn code<T>(result: &Result<T, sc_agent::context::ContextError>) -> Option<&'static str> {
    result.as_ref().err().map(|error| error.code)
}
#[test]
fn ctx_budget_quotas() {
    let budget = ContextBudget::default();
    assert_eq!(budget.max_context_bytes(), 320_000);
    assert_eq!(budget.quotas(), [25_600, 25_600, 176_000, 80_000, 12_800]);
}
#[test]
fn ctx_invalid_budget() {
    assert_eq!(
        code(&assemble(
            &input(),
            &ContextBudget {
                max_context_tokens: 0
            }
        )),
        Some(sc_agent::context::CTX_INVALID_BUDGET)
    );
}
#[test]
fn ctx_empty_rejected() {
    let empty = ContextInput {
        system: String::new(),
        brief: String::new(),
        observations: Vec::new(),
        retrieval: Vec::new(),
        output_reserve_bytes: 0,
    };
    assert_eq!(
        code(&assemble(&empty, &ContextBudget::default())),
        Some(sc_agent::context::CTX_EMPTY_TRACE)
    );
}
#[test]
fn ctx_system_overflow() {
    let mut value = input();
    value.system = "x".repeat(25_601);
    assert_eq!(
        code(&assemble(&value, &ContextBudget::default())),
        Some(sc_agent::context::CTX_PARTITION_OVERFLOW)
    );
}
#[test]
fn ctx_assemble_usage() {
    let view = assemble(&input(), &ContextBudget::default()).unwrap_or_else(|_| panic!("assemble"));
    assert_eq!(view.usage.len(), 5);
    assert!(view.bytes_used <= 320_000);
    assert_eq!(view.usage[4].partition, Partition::OutputReserve);
    assert_eq!(view.usage[4].used, 100);
}
#[test]
fn ctx_observation_truncate() {
    let mut value = input();
    value.observations[0].text = "中".repeat(60_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    assert!(
        plan.records
            .iter()
            .any(|record| record.partition == Partition::ToolObservation
                && record.action == CompressAction::Truncate)
    );
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(view.truncated);
    assert!(view.bytes_used <= budget.max_context_bytes());
}
#[test]
fn ctx_utf8_boundary_safe() {
    let mut value = input();
    value.brief = "中".repeat(20_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(!view.brief.contains('\u{FFFD}'));
}
#[test]
fn ctx_determinism() {
    let budget = ContextBudget::default();
    let first = format!("{:?}", assemble(&input(), &budget));
    for _ in 0..100 {
        assert_eq!(format!("{:?}", assemble(&input(), &budget)), first);
    }
}
