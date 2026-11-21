//! 性能预算：release 下显式 `--ignored` 运行，默认测试不执行。

use std::time::Instant;

use sc_store::envelope::IdempotencyKey;
use sc_store::ledger::{CreditAmount, DebitRequest, Ledger, RunId, Step};
use sc_store::query::{Query, ValidatedQuery};
use sc_store::registry::{FieldId, TableId};

const DEBIT_BUDGET_MS: u128 = 1;
const QUERY_BUDGET_MS: u128 = 1;
const TOTAL_BUDGET_MS: u128 = 5;

fn request(step: u32) -> DebitRequest {
    DebitRequest {
        run_id: RunId::new(1),
        step: Step::new(step).expect("step"),
        tool: "tool".to_owned(),
        amount: CreditAmount::new(1).expect("amount"),
        idempotency_key: IdempotencyKey::new(&format!("k{step}")).expect("key"),
        request_id: "rid".to_owned(),
        occurred_at_ms: u64::from(step),
        reason: "reason".to_owned(),
    }
}

#[test]
#[ignore]
fn perf_debit_1000() {
    let mut ledger = Ledger::new(10_000);
    let started = Instant::now();
    for step in 1..=1_000u32 {
        ledger.debit(request(step)).expect("debit");
    }
    let elapsed_ms = started.elapsed().as_millis();
    println!("debit_1000_ms={elapsed_ms} budget_ms={DEBIT_BUDGET_MS}");
    assert!(elapsed_ms <= DEBIT_BUDGET_MS);
}

#[test]
#[ignore]
fn perf_query_validate_1000() {
    let started = Instant::now();
    for _ in 0..1_000 {
        let validated: ValidatedQuery = Query::new(TableId::Kp)
            .where_eq(FieldId::RowKey, "r")
            .validate()
            .expect("valid");
        assert_eq!(validated.table(), TableId::Kp);
    }
    let elapsed_ms = started.elapsed().as_millis();
    println!("query_1000_ms={elapsed_ms} budget_ms={QUERY_BUDGET_MS}");
    assert!(elapsed_ms <= QUERY_BUDGET_MS);
}

#[test]
#[ignore]
fn perf_reconcile_1000() {
    let mut ledger = Ledger::new(10_000);
    for step in 1..=1_000u32 {
        ledger.debit(request(step)).expect("debit");
    }
    let started = Instant::now();
    for _ in 0..1_000 {
        assert!(ledger.reconcile().is_ok());
    }
    let elapsed_ms = started.elapsed().as_millis();
    println!("reconcile_1000_ms={elapsed_ms} budget_ms={TOTAL_BUDGET_MS}");
    assert!(elapsed_ms <= TOTAL_BUDGET_MS);
}

#[test]
#[ignore]
fn perf_report_lines() {
    assert_eq!(DEBIT_BUDGET_MS, 1);
    assert_eq!(QUERY_BUDGET_MS, 1);
    assert_eq!(TOTAL_BUDGET_MS, 5);
    println!(
        "budget_ms={DEBIT_BUDGET_MS} query_budget_ms={QUERY_BUDGET_MS} total_budget_ms={TOTAL_BUDGET_MS}"
    );
}
