//! 确定性：相同输入序列产生相同结果；错误码与指纹稳定。

use sc_store::codec::fnv1a64;
use sc_store::envelope::IdempotencyKey;
use sc_store::ledger::{CreditAmount, DebitRequest, Ledger, RunId, Step};

fn request(step: u32, amount: u64, key: &str) -> DebitRequest {
    DebitRequest {
        run_id: RunId::new(9),
        step: Step::new(step).expect("step"),
        tool: "tool".to_owned(),
        amount: CreditAmount::new(amount).expect("amount"),
        idempotency_key: IdempotencyKey::new(key).expect("key"),
        request_id: "rid".to_owned(),
        occurred_at_ms: step as u64,
        reason: "reason".to_owned(),
    }
}

#[test]
fn test_debit_sequence_deterministic() {
    let mut first = Ledger::new(100);
    let mut second = Ledger::new(100);
    for step in 1..=10 {
        assert_eq!(
            first
                .debit(request(step, 1, &format!("k{step}")))
                .expect("a"),
            second
                .debit(request(step, 1, &format!("k{step}")))
                .expect("b")
        );
    }
    assert_eq!(first.balance(), second.balance());
    assert_eq!(
        first.summary_by_run(RunId::new(9)).expect("a"),
        second.summary_by_run(RunId::new(9)).expect("b")
    );
}

#[test]
fn test_fingerprint_stable() {
    assert_eq!(fnv1a64(b"abc"), fnv1a64(b"abc"));
    assert_ne!(fnv1a64(b"abc"), fnv1a64(b"abd"));
}

#[test]
fn test_error_code_stable() {
    assert_eq!(
        sc_store::error::StoreError::NotAuthenticated.code(),
        "store.not_authenticated"
    );
}

#[test]
fn test_reconcile_deterministic() {
    let mut ledger = Ledger::new(10);
    ledger.debit(request(1, 3, "k1")).expect("debit");
    assert_eq!(
        ledger.reconcile().expect("first"),
        ledger.reconcile().expect("second")
    );
}
