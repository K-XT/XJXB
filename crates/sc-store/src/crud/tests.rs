#![allow(clippy::arc_with_non_send_sync)]
//! CRUD 内联测试：使用内存 port，不触碰网络与磁盘。

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use crate::cache::CacheConfig;
use crate::codec::KpPayload;
use crate::envelope::{EnvelopeMeta, IdempotencyKey, RowKey, RowView, SchemaVersion};
use crate::error::StoreError;
use crate::query::Query;
use crate::registry::{FieldId, TableId};

use super::port::{
    CloudError, CloudOp, CloudPort, CloudRequest, CloudResponse, RawRow, SessionPort,
};
use super::{BatchSpec, DeleteSpec, InsertSpec, RowWrite, Store, StoreConfig, UpdateSpec};

struct FakePort {
    rows: RefCell<Vec<RawRow>>,
    fail_at: Cell<Option<usize>>,
    inserts: Cell<usize>,
    selects: Cell<usize>,
    deletes: Cell<usize>,
    update_affected: Cell<u64>,
}

impl FakePort {
    fn new() -> FakePort {
        FakePort {
            rows: RefCell::new(Vec::new()),
            fail_at: Cell::new(None),
            inserts: Cell::new(0),
            selects: Cell::new(0),
            deletes: Cell::new(0),
            update_affected: Cell::new(0),
        }
    }
}

impl CloudPort for FakePort {
    fn select(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        let _ = (
            req.table,
            req.op,
            &req.conditions,
            &req.order,
            req.limit,
            req.offset,
            &req.payload,
            req.expected_version,
        );
        self.selects.set(self.selects.get() + 1);
        Ok(CloudResponse {
            rows: self.rows.borrow().clone(),
            affected: 0,
            request_id: None,
        })
    }

    fn insert(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        let count = self.inserts.get();
        if self.fail_at.get() == Some(count) {
            return Err(CloudError::Request {
                code: "request_bad".to_owned(),
                request_id: Some("rid-1".to_owned()),
            });
        }
        self.inserts.set(count + 1);
        let row_key = req
            .conditions
            .iter()
            .find(|(field, _)| *field == FieldId::RowKey)
            .map(|(_, value)| value.clone())
            .unwrap_or_else(|| "row".to_owned());
        self.rows.borrow_mut().push(RawRow {
            row_key,
            version: 1,
            schema_version: 1,
            updated_at_ms: 1,
            deleted_at_ms: None,
            payload: Vec::new(),
        });
        Ok(CloudResponse {
            rows: Vec::new(),
            affected: 1,
            request_id: None,
        })
    }

    fn update(&self, _req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        Ok(CloudResponse {
            rows: Vec::new(),
            affected: self.update_affected.get(),
            request_id: None,
        })
    }

    fn delete(&self, _req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        self.deletes.set(self.deletes.get() + 1);
        Ok(CloudResponse {
            rows: Vec::new(),
            affected: 1,
            request_id: None,
        })
    }
}

impl<T: CloudPort> CloudPort for Arc<T> {
    fn select(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        (**self).select(req)
    }

    fn insert(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        (**self).insert(req)
    }

    fn update(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        (**self).update(req)
    }

    fn delete(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError> {
        (**self).delete(req)
    }
}

struct FakeSession(Option<&'static str>);

impl SessionPort for FakeSession {
    fn current_user(&self) -> Option<String> {
        self.0.map(str::to_owned)
    }
}

fn store(port: Arc<FakePort>, user: Option<&'static str>) -> Store {
    let config = StoreConfig {
        cache: CacheConfig {
            enabled: false,
            ..CacheConfig::default()
        },
    };
    Store::new(Box::new(port), Box::new(FakeSession(user)), config).expect("store")
}

fn meta(key: &str) -> EnvelopeMeta {
    EnvelopeMeta {
        row_key: RowKey::new(key).expect("row key"),
        version: 1,
        schema_version: SchemaVersion::new(1).expect("schema"),
        updated_at_ms: 1,
        deleted_at_ms: None,
    }
}

fn insert_spec<'a>(key: &str, idempotency: &str, payload: &'a KpPayload) -> InsertSpec<'a> {
    InsertSpec {
        table: TableId::Kp,
        meta: meta(key),
        idempotency_key: IdempotencyKey::new(idempotency).expect("key"),
        payload,
    }
}

#[test]
fn test_insert_is_idempotent() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let first = store
        .insert(insert_spec("row-1", "idem-1", &payload))
        .expect("first");
    assert!(!first.duplicate);
    let second = store
        .insert(insert_spec("row-1", "idem-1", &payload))
        .expect("second");
    assert!(second.duplicate);
}

#[test]
fn test_insert_duplicate_version() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let first = store
        .insert(insert_spec("row-1", "idem-1", &payload))
        .expect("first");
    let second = store
        .insert(insert_spec("row-1", "idem-1", &payload))
        .expect("second");
    assert_eq!(first.version, second.version);
}

#[test]
fn test_insert_single_call() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    store
        .insert(insert_spec("row-1", "idem-1", &payload))
        .expect("insert");
    assert_eq!(port.inserts.get(), 1);
}

#[test]
fn test_update_reports_version_conflict() {
    let port = Arc::new(FakePort::new());
    port.rows.borrow_mut().push(RawRow {
        row_key: "row-1".to_owned(),
        version: 2,
        schema_version: 1,
        updated_at_ms: 1,
        deleted_at_ms: None,
        payload: Vec::new(),
    });
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let error = store
        .update(UpdateSpec {
            table: TableId::Kp,
            row_key: RowKey::new("row-1").expect("key"),
            expected_version: 1,
            meta: meta("row-1"),
            payload: &payload,
        })
        .expect_err("conflict");
    assert_eq!(
        error,
        StoreError::VersionConflict {
            expected: 1,
            actual: 2
        }
    );
}

#[test]
fn test_update_not_found() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let error = store
        .update(UpdateSpec {
            table: TableId::Kp,
            row_key: RowKey::new("row-1").expect("key"),
            expected_version: 1,
            meta: meta("row-1"),
            payload: &payload,
        })
        .expect_err("not found");
    assert!(matches!(error, StoreError::NotFound { .. }));
}

#[test]
fn test_update_affected_more_than_one() {
    let port = Arc::new(FakePort::new());
    port.update_affected.set(2);
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let error = store
        .update(UpdateSpec {
            table: TableId::Kp,
            row_key: RowKey::new("row-1").expect("key"),
            expected_version: 1,
            meta: meta("row-1"),
            payload: &payload,
        })
        .expect_err("dirty batch");
    assert!(matches!(
        error,
        StoreError::Upstream {
            retryable: false,
            ..
        }
    ));
}

#[test]
fn test_soft_delete_returns_next_version() {
    let port = Arc::new(FakePort::new());
    port.update_affected.set(1);
    let store = store(Arc::clone(&port), Some("user"));
    let outcome = store
        .soft_delete(DeleteSpec {
            table: TableId::Kp,
            row_key: RowKey::new("row-1").expect("key"),
            expected_version: 1,
            deleted_at_ms: 9,
        })
        .expect("soft delete");
    assert_eq!(outcome.version, 2);
}

#[test]
fn test_batch_reports_zero_based_failed_index() {
    let port = Arc::new(FakePort::new());
    port.fail_at.set(Some(1));
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let rows = [
        RowWrite {
            meta: meta("row-0"),
            payload: &payload,
        },
        RowWrite {
            meta: meta("row-1"),
            payload: &payload,
        },
    ];
    let error = store
        .write_batch(BatchSpec {
            table: TableId::Kp,
            rows: &rows,
        })
        .expect_err("batch failure");
    assert!(matches!(
        error,
        StoreError::BatchFailed {
            failed_index: 1,
            ..
        }
    ));
}

#[test]
fn test_batch_compensation_deletes_applied() {
    let port = Arc::new(FakePort::new());
    port.fail_at.set(Some(1));
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let rows = [
        RowWrite {
            meta: meta("row-0"),
            payload: &payload,
        },
        RowWrite {
            meta: meta("row-1"),
            payload: &payload,
        },
    ];
    let _ = store.write_batch(BatchSpec {
        table: TableId::Kp,
        rows: &rows,
    });
    assert_eq!(port.deletes.get(), 1);
}

#[test]
fn test_batch_rejects_oversized() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let payload = KpPayload(Vec::new());
    let rows: Vec<RowWrite<'_>> = (0..1_001)
        .map(|index| RowWrite {
            meta: meta(&format!("row-{index}")),
            payload: &payload,
        })
        .collect();
    let error = store
        .write_batch(BatchSpec {
            table: TableId::Kp,
            rows: &rows,
        })
        .expect_err("oversized");
    assert!(matches!(error, StoreError::LimitExceeded { .. }));
}

#[test]
fn test_empty_session_short_circuits() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), None);
    let error = store
        .select(Query::new(TableId::Kp).where_eq(FieldId::RowKey, "row-1"))
        .expect_err("no session");
    assert_eq!(error, StoreError::NotAuthenticated);
    assert_eq!(port.selects.get(), 0);
}

#[test]
fn test_select_rejects_unbounded() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let error = store
        .select(Query::new(TableId::Kp))
        .expect_err("unbounded");
    assert_eq!(error, StoreError::UnboundedQuery);
}

#[test]
fn test_select_counts_single_call() {
    let port = Arc::new(FakePort::new());
    let store = store(Arc::clone(&port), Some("user"));
    let _ = store.select(Query::new(TableId::Kp).where_eq(FieldId::RowKey, "row-1"));
    assert_eq!(port.selects.get(), 1);
}

#[test]
fn test_cloud_error_prefixes_map_to_store_codes() {
    let cases = [
        (
            CloudError::Auth("auth_expired".to_owned()),
            "store.not_authenticated",
        ),
        (
            CloudError::Request {
                code: "quota_exceeded".to_owned(),
                request_id: None,
            },
            "store.quota_exhausted",
        ),
        (
            CloudError::Request {
                code: "internal_boom".to_owned(),
                request_id: None,
            },
            "store.upstream",
        ),
        (
            CloudError::Internal {
                request_id: None,
                retry_hint: true,
            },
            "store.upstream",
        ),
    ];
    for (error, expected) in cases {
        assert_eq!(super::map_cloud_error(error).code(), expected);
    }
    let _ = CloudOp::Select;
    let _ = TableId::Kp;
}

#[test]
fn test_delete_view_select_returns_row() {
    let port = Arc::new(FakePort::new());
    port.rows.borrow_mut().push(RawRow {
        row_key: "row-1".to_owned(),
        version: 1,
        schema_version: 1,
        updated_at_ms: 1,
        deleted_at_ms: Some(5),
        payload: Vec::new(),
    });
    let store = store(Arc::clone(&port), Some("user"));
    let page = store
        .select(
            Query::new(TableId::Kp)
                .where_eq(FieldId::RowKey, "row-1")
                .view(RowView::IncludeDeleted),
        )
        .expect("select");
    assert_eq!(page.len(), 1);
}
