//! 公开契约：稳定类型、错误码与值对象的最小外部断言。

use sc_store::envelope::{EnvelopeMeta, IdempotencyKey, RowKey, RowView, SchemaVersion};
use sc_store::error::StoreError;
use sc_store::ledger::{CreditAmount, Ledger, LedgerDirection, RunId, Step};
use sc_store::query::{OrderKey, Query};
use sc_store::registry::{
    CACHE_CAP_PER_PROJECTION, CACHE_TTL_MS, CURRENT_CACHE_FORMAT, DEFAULT_LIMIT, FieldId,
    MAX_LIMIT, MAX_OFFSET_SPAN, ProjectionId, SUPPORTED_SCHEMA_MAX, TableId,
};

#[test]
fn test_table_names_roundtrip() {
    for name in [
        "kp",
        "node",
        "edge",
        "source",
        "kp_source",
        "kp_node",
        "framework",
        "agent_run",
        "agent_step",
        "agent_checkpoint",
        "review_card",
        "quiz_item",
        "decision_log",
        "credit_ledger",
        "credit_balance",
        "model_capability",
        "render_recent",
    ] {
        let table = TableId::try_from(name).expect("known table");
        assert_eq!(table.as_str(), name);
    }
}

#[test]
fn test_error_code_prefix() {
    assert_eq!(
        StoreError::NotAuthenticated.code(),
        "store.not_authenticated"
    );
    assert!(!StoreError::NotAuthenticated.is_retryable());
    assert!(
        StoreError::VersionConflict {
            expected: 1,
            actual: 2
        }
        .is_retryable()
    );
}

#[test]
fn test_envelope_meta_fields() {
    let meta = EnvelopeMeta {
        row_key: RowKey::new("r").expect("key"),
        version: 1,
        schema_version: SchemaVersion::new(1).expect("schema"),
        updated_at_ms: 1,
        deleted_at_ms: None,
    };
    assert_eq!(meta.row_key.as_str(), "r");
    assert_eq!(meta.schema_version.value(), 1);
}

#[test]
fn test_query_validate_contract() {
    let query = Query::new(TableId::Kp).where_eq(FieldId::RowKey, "r");
    assert!(query.validate().is_ok());
    assert!(Query::new(TableId::Kp).validate().is_err());
    let _ = (OrderKey::Asc, RowView::ExcludeDeleted);
}

#[test]
fn test_ledger_public_flow() {
    let mut ledger = Ledger::new(10);
    let request = sc_store::ledger::DebitRequest {
        run_id: RunId::new(1),
        step: Step::new(1).expect("step"),
        tool: "tool".to_owned(),
        amount: CreditAmount::new(3).expect("amount"),
        idempotency_key: IdempotencyKey::new("k").expect("key"),
        request_id: "rid".to_owned(),
        occurred_at_ms: 1,
        reason: "reason".to_owned(),
    };
    let outcome = ledger.debit(request).expect("debit");
    assert_eq!(outcome.balance_after, 7);
    assert_eq!(ledger.balance(), 7);
    let summary = ledger.summary_by_run(RunId::new(1)).expect("summary");
    assert_eq!(summary.entries, 1);
    assert!(ledger.reconcile().expect("reconcile").matched);
    let _ = LedgerDirection::Debit;
}

#[test]
fn test_projection_names() {
    assert_eq!(ProjectionId::Models.as_str(), "model_capability");
    assert_eq!(ProjectionId::Recent.as_str(), "render_recent");
}

#[test]
fn test_registry_constants_are_public() {
    assert_eq!(DEFAULT_LIMIT, 200);
    assert_eq!(MAX_LIMIT, 1_000);
    assert_eq!(MAX_OFFSET_SPAN, 10_000);
    assert_eq!(CACHE_CAP_PER_PROJECTION, 200);
    assert_eq!(CACHE_TTL_MS, 300_000);
    assert_eq!(SUPPORTED_SCHEMA_MAX, 1);
    assert_eq!(CURRENT_CACHE_FORMAT, 1);
}

#[test]
fn test_field_names() {
    assert_eq!(FieldId::RowKey.as_str(), "row_key");
    assert_eq!(FieldId::DeletedAtMs.as_str(), "deleted_at_ms");
}
