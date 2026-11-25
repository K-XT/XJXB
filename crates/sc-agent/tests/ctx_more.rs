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
fn ctx_budget_custom() {
    let budget = ContextBudget {
        max_context_tokens: 1_000,
    };
    assert_eq!(budget.max_context_bytes(), 4_000);
    assert_eq!(budget.quotas().iter().sum::<u64>(), 4_000);
}
#[test]
fn ctx_quota_remainder_to_observation() {
    let budget = ContextBudget {
        max_context_tokens: 1,
    };
    let quotas = budget.quotas();
    assert_eq!(quotas.iter().sum::<u64>(), 4);
    assert!(quotas[2] >= 2);
}
#[test]
fn ctx_brief_overflow_total() {
    let mut value = input();
    value.brief = "x".repeat(25_601);
    assert_eq!(
        code(&assemble(&value, &ContextBudget::default())),
        Some(sc_agent::context::CTX_TOTAL_INSUFFICIENT)
    );
}
#[test]
fn ctx_output_reserve_overflow() {
    let mut value = input();
    value.output_reserve_bytes = 320_000;
    assert_eq!(
        code(&assemble(&value, &ContextBudget::default())),
        Some(sc_agent::context::CTX_TOTAL_INSUFFICIENT)
    );
}
#[test]
fn ctx_compress_noop() {
    let budget = ContextBudget::default();
    let value = input();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    assert!(plan.records.is_empty());
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(!view.truncated);
}
#[test]
fn ctx_compress_retrieval_truncate() {
    let mut value = input();
    value.retrieval[0].text = "r".repeat(100_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    assert!(
        plan.records
            .iter()
            .any(|record| record.partition == Partition::Retrieval
                && record.action == CompressAction::Truncate)
    );
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(view.bytes_used <= budget.max_context_bytes());
}
#[test]
fn ctx_compress_brief_truncate() {
    let mut value = input();
    value.brief = "b".repeat(30_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    assert!(
        plan.records
            .iter()
            .any(|record| record.partition == Partition::TaskBrief)
    );
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(view.brief.len() <= 25_600);
}
#[test]
fn ctx_plan_order() {
    let mut value = input();
    value.observations[0].text = "o".repeat(200_000);
    value.retrieval[0].text = "r".repeat(100_000);
    let plan =
        plan_compression(&value, &ContextBudget::default()).unwrap_or_else(|_| panic!("plan"));
    let order = plan
        .records
        .iter()
        .map(|record| record.partition)
        .collect::<Vec<_>>();
    assert_eq!(
        order,
        vec![Partition::ToolObservation, Partition::Retrieval]
    );
}
#[test]
fn ctx_compress_system_overflow() {
    let mut value = input();
    value.system = "s".repeat(25_601);
    let plan =
        plan_compression(&value, &ContextBudget::default()).unwrap_or_else(|_| panic!("plan"));
    assert_eq!(
        code(&compress(&value, &ContextBudget::default(), &plan)),
        Some(sc_agent::context::CTX_PARTITION_OVERFLOW)
    );
}
#[test]
fn ctx_plan_empty() {
    let empty = ContextInput {
        system: String::new(),
        brief: String::new(),
        observations: Vec::new(),
        retrieval: Vec::new(),
        output_reserve_bytes: 0,
    };
    assert_eq!(
        code(&plan_compression(&empty, &ContextBudget::default())),
        Some(sc_agent::context::CTX_EMPTY_TRACE)
    );
}
#[test]
fn ctx_output_reserve_never_cut() {
    let mut value = input();
    value.output_reserve_bytes = 12_800;
    let view = assemble(&value, &ContextBudget::default()).unwrap_or_else(|_| panic!("assemble"));
    assert_eq!(view.usage[4].used, 12_800);
    assert_eq!(view.usage[4].partition, Partition::OutputReserve);
}
#[test]
fn ctx_error_codes() {
    let codes = [
        sc_agent::context::CTX_EMPTY_TRACE,
        sc_agent::context::CTX_INVALID_BUDGET,
        sc_agent::context::CTX_PARTITION_OVERFLOW,
        sc_agent::context::CTX_TOTAL_INSUFFICIENT,
        sc_agent::context::CTX_COMPRESS_FAILED,
        sc_agent::context::CTX_MISSING_INPUT,
    ];
    let unique: std::collections::BTreeSet<_> = codes.iter().copied().collect();
    assert_eq!(unique.len(), 6);
    assert!(codes.iter().all(|code| code.starts_with("ctx.")));
}
#[test]
fn ctx_compress_determinism() {
    let mut value = input();
    value.observations[0].text = "o".repeat(200_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    let first = format!("{:?}", compress(&value, &budget, &plan));
    for _ in 0..50 {
        assert_eq!(format!("{:?}", compress(&value, &budget, &plan)), first);
    }
}
#[test]
fn ctx_usage_partition_order() {
    let view = assemble(&input(), &ContextBudget::default()).unwrap_or_else(|_| panic!("assemble"));
    assert_eq!(
        view.usage
            .iter()
            .map(|usage| usage.partition)
            .collect::<Vec<_>>(),
        Partition::ALL.to_vec()
    );
}
#[test]
fn ctx_quota_sum_equals_total() {
    for tokens in [1u32, 1_000, 80_000] {
        let budget = ContextBudget {
            max_context_tokens: tokens,
        };
        assert_eq!(
            budget.quotas().iter().sum::<u64>(),
            budget.max_context_bytes()
        );
    }
}
#[test]
fn ctx_compress_all_three_order() {
    let mut value = input();
    value.observations[0].text = "o".repeat(200_000);
    value.retrieval[0].text = "r".repeat(100_000);
    value.brief = "b".repeat(30_000);
    let plan =
        plan_compression(&value, &ContextBudget::default()).unwrap_or_else(|_| panic!("plan"));
    assert_eq!(
        plan.records
            .iter()
            .map(|record| record.partition)
            .collect::<Vec<_>>(),
        vec![
            Partition::ToolObservation,
            Partition::Retrieval,
            Partition::TaskBrief
        ]
    );
}
#[test]
fn ctx_empty_system_ok() {
    let mut value = input();
    value.system.clear();
    assert!(assemble(&value, &ContextBudget::default()).is_ok());
}
#[test]
fn ctx_invalid_budget_compress() {
    let value = input();
    let plan = sc_agent::context::CompressionPlan {
        records: Vec::new(),
    };
    assert_eq!(
        code(&compress(
            &value,
            &ContextBudget {
                max_context_tokens: 0
            },
            &plan
        )),
        Some(sc_agent::context::CTX_INVALID_BUDGET)
    );
}
#[test]
fn ctx_utf8_retrieval_boundary() {
    let mut value = input();
    value.retrieval[0].text = "中".repeat(60_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(!view.retrieval[0].text.contains('\u{FFFD}'));
}
#[test]
fn ctx_empty_brief_with_observations() {
    let mut value = input();
    value.brief.clear();
    value.system.clear();
    assert!(assemble(&value, &ContextBudget::default()).is_ok());
}
#[test]
fn ctx_token_bytes_constant() {
    assert_eq!(sc_agent::context::TOKEN_BYTES, 4);
}
#[test]
fn ctx_partition_as_str_unique() {
    let values = Partition::ALL
        .iter()
        .map(|partition| partition.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(values.len(), 5);
}
#[test]
fn ctx_partition_ratio_order() {
    assert_eq!(
        Partition::ALL
            .iter()
            .map(|partition| partition.ratio())
            .collect::<Vec<_>>(),
        vec![8, 8, 55, 25, 4]
    );
}
#[test]
fn ctx_view_usage_sum() {
    let view = assemble(&input(), &ContextBudget::default()).unwrap_or_else(|_| panic!("assemble"));
    assert_eq!(
        view.bytes_used,
        view.usage.iter().map(|usage| usage.used).sum::<u64>()
    );
}
#[test]
fn ctx_observation_utf8_boundary() {
    let mut value = input();
    value.observations[0].text = "中".repeat(60_000);
    let budget = ContextBudget::default();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(!view.observations[0].text.contains('\u{FFFD}'));
}
#[test]
fn ctx_plan_retrieval_only() {
    let mut value = input();
    value.retrieval[0].text = "r".repeat(100_000);
    let plan =
        plan_compression(&value, &ContextBudget::default()).unwrap_or_else(|_| panic!("plan"));
    assert_eq!(plan.records.len(), 1);
    assert_eq!(plan.records[0].partition, Partition::Retrieval);
}
#[test]
fn ctx_compress_noop_records_empty() {
    let budget = ContextBudget::default();
    let value = input();
    let plan = plan_compression(&value, &budget).unwrap_or_else(|_| panic!("plan"));
    let view = compress(&value, &budget, &plan).unwrap_or_else(|_| panic!("compress"));
    assert!(view.records.is_empty());
    assert!(!view.truncated);
}
#[test]
fn ctx_partition_compress_order() {
    assert_eq!(
        Partition::COMPRESS_ORDER,
        [
            Partition::ToolObservation,
            Partition::Retrieval,
            Partition::TaskBrief
        ]
    );
}
#[test]
fn ctx_error_details_none() {
    let error =
        sc_agent::context::ContextError::new(sc_agent::context::CTX_MISSING_INPUT, Some("input"));
    assert_eq!(error.field.as_deref(), Some("input"));
    assert!(error.detail.is_none());
}
#[rustfmt::skip]
#[test]
fn ctx_rt12_bytes() {
    let budget = ContextBudget::default();
    let input = ContextInput {
        system: "s".repeat(20_000),
        brief: "b".repeat(45_000),
        observations: vec![ObservationView { step: 1, tool: String::new(), status: String::new(), code: None, text: "o".repeat(300_000) }],
        retrieval: vec![RetrievalView { source_id: String::new(), text: "r".repeat(120_000) }],
        output_reserve_bytes: 12_800,
    };
    let plan = match plan_compression(&input, &budget) { Ok(value) => value, Err(error) => panic!("{}", error.code) };
    assert_eq!(plan.records.len(), 3);
    let view = match compress(&input, &budget, &plan) { Ok(value) => value, Err(error) => panic!("{}", error.code) };
    println!("rt12 bytes_used={} system={} brief={} obs={} ret={}", view.bytes_used, view.system.len(), view.brief.len(), view.observations[0].text.len(), view.retrieval[0].text.len());
    assert_eq!(view.bytes_used, 314_400);
    assert_eq!(view.system.len(), 20_000);
    assert_eq!(view.brief.len(), 25_600);
    assert_eq!(view.observations[0].text.len(), 176_000);
    assert_eq!(view.retrieval[0].text.len(), 80_000);
    assert!(view.truncated);
}
#[rustfmt::skip]
#[test]
fn ctx_compress_failed_oversized() {
    let budget = ContextBudget::default();
    let input = ContextInput { system: "s".to_owned(), brief: String::new(), observations: vec![ObservationView { step: 1, tool: "t".repeat(200_000), status: String::new(), code: None, text: "o".to_owned() }], retrieval: Vec::new(), output_reserve_bytes: 0 };
    let plan = match plan_compression(&input, &budget) { Ok(value) => value, Err(error) => panic!("{}", error.code) };
    let error = compress(&input, &budget, &plan);
    assert_eq!(code(&error), Some(sc_agent::context::CTX_COMPRESS_FAILED));
}
#[rustfmt::skip]
#[test]
fn ctx_rt12_fixture_shape() {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/replay/rt12");
    let system = std::fs::read_to_string(root.join("system-rt12.txt")).unwrap_or_else(|_| panic!("system"));
    let brief = std::fs::read_to_string(root.join("brief-rt12.txt")).unwrap_or_else(|_| panic!("brief"));
    let pool = std::fs::read_to_string(root.join("context-80k.txt")).unwrap_or_else(|_| panic!("pool"));
    let retrieval = std::fs::read_to_string(root.join("retrieval-rt12.txt")).unwrap_or_else(|_| panic!("retrieval"));
    let trace = std::fs::read_to_string(root.join("trace-rt12.txt")).unwrap_or_else(|_| panic!("trace"));
    assert_eq!(system.len(), 20_000);
    assert_eq!(brief.len(), 45_000);
    assert!(pool.len() >= 300_000);
    assert!(retrieval.len() >= 120_000);
    assert_eq!(retrieval.lines().count(), 50);
    assert_eq!(trace.lines().filter(|line| line.starts_with("step ")).count(), 12);
}
