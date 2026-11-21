#![allow(dead_code)]
//! 云表访问唯一出口：查询、插入、更新、软删除与批量写。

pub(crate) mod port;

use std::cell::{Cell, RefCell};

use crate::cache::{Cache, CacheConfig};
use crate::codec::{StorePayload, encode};
use crate::envelope::{EnvelopeMeta, IdempotencyKey, RowEnvelope, RowKey, RowView, SchemaVersion};
use crate::error::StoreError;
use crate::query::{Page, Query, ValidatedQuery};
use crate::registry::{CURRENT_CACHE_FORMAT, FieldId, MAX_LIMIT, ProjectionId, TableId};

use port::{CloudError, CloudOp, CloudPort, CloudRequest, CloudResponse, RawRow, SessionPort};

/// 存储层配置。
pub struct StoreConfig {
    /// 缓存配置。
    pub cache: CacheConfig,
}

/// 存储门面；构造仅 crate 内可见。
pub struct Store {
    db: Box<dyn CloudPort>,
    session: Box<dyn SessionPort>,
    cache: RefCell<Cache>,
    config: StoreConfig,
    seq: Cell<u64>,
}

/// 插入输入。
pub struct InsertSpec<'a> {
    /// 目标表。
    pub table: TableId,
    /// 行元数据。
    pub meta: EnvelopeMeta,
    /// 幂等键。
    pub idempotency_key: IdempotencyKey,
    /// 载荷。
    pub payload: &'a dyn StorePayload,
}

/// 更新输入。
pub struct UpdateSpec<'a> {
    /// 目标表。
    pub table: TableId,
    /// 行键。
    pub row_key: RowKey,
    /// 期望版本（必填）。
    pub expected_version: u64,
    /// 新元数据。
    pub meta: EnvelopeMeta,
    /// 载荷。
    pub payload: &'a dyn StorePayload,
}

/// 软删除输入。
pub struct DeleteSpec {
    /// 目标表。
    pub table: TableId,
    /// 行键。
    pub row_key: RowKey,
    /// 期望版本。
    pub expected_version: u64,
    /// 删除时间（毫秒）。
    pub deleted_at_ms: u64,
}

/// 批量行写。
pub struct RowWrite<'a> {
    /// 行元数据。
    pub meta: EnvelopeMeta,
    /// 载荷。
    pub payload: &'a dyn StorePayload,
}

/// 批量写输入。
pub struct BatchSpec<'a> {
    /// 目标表。
    pub table: TableId,
    /// 行集合。
    pub rows: &'a [RowWrite<'a>],
}

/// 单写结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WriteOutcome {
    /// 行键。
    pub row_key: RowKey,
    /// 版本。
    pub version: u64,
    /// 是否命中幂等。
    pub duplicate: bool,
}

/// 批量写结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchOutcome {
    /// 生效行数。
    pub applied: usize,
    /// 各行版本。
    pub versions: Vec<u64>,
}

impl Store {
    pub(crate) fn new(
        port: Box<dyn CloudPort>,
        session: Box<dyn SessionPort>,
        config: StoreConfig,
    ) -> Result<Store, StoreError> {
        let cache = Cache::open(config.cache.clone(), 0)?;
        Ok(Store {
            db: port,
            session,
            cache: RefCell::new(cache),
            config,
            seq: Cell::new(0),
        })
    }

    /// 查询；等值行键查询会尝试缓存。
    pub fn select(&self, query: Query) -> Result<Page, StoreError> {
        let validated = query.validate()?;
        self.require_session()?;
        if self.config.cache.enabled {
            let _ = self.cache_probe(&validated)?;
        }
        let request = self.select_request(&validated);
        let response = self.db.select(&request).map_err(map_cloud_error)?;
        self.page_from(validated.table(), &response)
    }

    /// 插入；幂等键命中返回既有行。
    pub fn insert(&self, spec: InsertSpec<'_>) -> Result<WriteOutcome, StoreError> {
        self.require_session()?;
        let idempotency = spec.idempotency_key.as_str();
        let conditions = vec![(FieldId::RowKey, idempotency.to_owned())];
        // 幂等查询取 limit: 2 条以识别重复
        let before = self.fetch_limit(spec.table, &conditions, 2, RowView::ExcludeDeleted)?;
        if let Some(row) = before.first() {
            return Ok(WriteOutcome {
                row_key: RowKey::new(&row.row_key)?,
                version: row.version,
                duplicate: true,
            });
        }

        let request = CloudRequest {
            table: spec.table,
            op: CloudOp::Insert,
            conditions,
            payload: encode(spec.payload),
            expected_version: None,
            limit: 1,
            offset: 0,
            order: Vec::new(),
        };
        let inserted = self.db.insert(&request).map_err(map_cloud_error)?;
        let confirmed = self.fetch_limit(
            spec.table,
            &[(FieldId::RowKey, idempotency.to_owned())],
            2,
            RowView::ExcludeDeleted,
        )?;
        let version = confirmed
            .first()
            .map(|row| row.version)
            .unwrap_or(inserted.affected.max(1));
        self.invalidate(spec.table, &spec.meta.row_key);
        Ok(WriteOutcome {
            row_key: spec.meta.row_key,
            version,
            duplicate: false,
        })
    }

    /// 更新；必须携带 `expected_version`。
    pub fn update(&self, spec: UpdateSpec<'_>) -> Result<WriteOutcome, StoreError> {
        self.require_session()?;
        let conditions = vec![
            (FieldId::RowKey, spec.row_key.as_str().to_owned()),
            (FieldId::Version, spec.expected_version.to_string()),
        ];
        let request = CloudRequest {
            table: spec.table,
            op: CloudOp::Update,
            conditions,
            payload: encode(spec.payload),
            expected_version: Some(spec.expected_version),
            limit: 1,
            offset: 0,
            order: Vec::new(),
        };
        let response = self.db.update(&request).map_err(map_cloud_error)?;
        if response.affected == 0 {
            let existing = self.fetch_limit(
                spec.table,
                &[(FieldId::RowKey, spec.row_key.as_str().to_owned())],
                1,
                RowView::IncludeDeleted,
            )?;
            return match existing.first() {
                Some(row) if row.version != spec.expected_version => {
                    Err(StoreError::VersionConflict {
                        expected: spec.expected_version,
                        actual: row.version,
                    })
                }
                Some(_) => Err(StoreError::NotFound {
                    table: spec.table.as_str(),
                    row_key: spec.row_key.as_str().to_owned(),
                }),
                None => Err(StoreError::NotFound {
                    table: spec.table.as_str(),
                    row_key: spec.row_key.as_str().to_owned(),
                }),
            };
        }
        if response.affected > 1 {
            return Err(StoreError::Upstream {
                request_id: response.request_id,
                retryable: false,
            });
        }
        self.invalidate(spec.table, &spec.row_key);
        Ok(WriteOutcome {
            row_key: spec.row_key,
            version: spec.expected_version + 1,
            duplicate: false,
        })
    }

    /// 软删除；公共 API 无硬删除。
    pub fn soft_delete(&self, spec: DeleteSpec) -> Result<WriteOutcome, StoreError> {
        self.require_session()?;
        let conditions = vec![
            (FieldId::RowKey, spec.row_key.as_str().to_owned()),
            (FieldId::Version, spec.expected_version.to_string()),
        ];
        let request = CloudRequest {
            table: spec.table,
            op: CloudOp::Update,
            conditions,
            payload: spec.deleted_at_ms.to_be_bytes().to_vec(),
            expected_version: Some(spec.expected_version),
            limit: 1,
            offset: 0,
            order: Vec::new(),
        };
        let response = self.db.update(&request).map_err(map_cloud_error)?;
        if response.affected == 0 {
            return Err(StoreError::NotFound {
                table: spec.table.as_str(),
                row_key: spec.row_key.as_str().to_owned(),
            });
        }
        self.invalidate(spec.table, &spec.row_key);
        Ok(WriteOutcome {
            row_key: spec.row_key,
            version: spec.expected_version + 1,
            duplicate: false,
        })
    }

    /// 批量写；全成功或逆序补偿。
    pub fn write_batch(&self, spec: BatchSpec<'_>) -> Result<BatchOutcome, StoreError> {
        self.require_session()?;
        if spec.rows.len() > MAX_LIMIT as usize {
            return Err(StoreError::LimitExceeded {
                max: MAX_LIMIT,
                actual: spec.rows.len() as u32,
            });
        }
        for row in spec.rows {
            let envelope = RowEnvelope::decode(spec.table, row.meta.clone(), &[])?;
            envelope.check_shape()?;
        }

        let batch_id = format!("batch:{}", self.tick());
        let mut applied = 0usize;
        let mut versions = Vec::with_capacity(spec.rows.len());
        for (index, row) in spec.rows.iter().enumerate() {
            let request = CloudRequest {
                table: spec.table,
                op: CloudOp::Insert,
                conditions: vec![(FieldId::RowKey, row.meta.row_key.as_str().to_owned())],
                payload: encode(row.payload),
                expected_version: None,
                limit: 1,
                offset: 0,
                order: Vec::new(),
            };
            match self.db.insert(&request) {
                Ok(_) => {
                    applied += 1;
                    versions.push(row.meta.version);
                }
                Err(error) => {
                    let cause = map_cloud_error(error);
                    for done in (0..applied).rev() {
                        let compensation = CloudRequest {
                            table: spec.table,
                            op: CloudOp::Delete,
                            conditions: vec![(
                                FieldId::RowKey,
                                spec.rows[done].meta.row_key.as_str().to_owned(),
                            )],
                            payload: Vec::new(),
                            expected_version: None,
                            limit: 1,
                            offset: 0,
                            order: Vec::new(),
                        };
                        let _ = self.db.delete(&compensation);
                    }
                    let _ = batch_id;
                    let failed_index = index;
                    return Err(StoreError::BatchFailed {
                        failed_index,
                        cause: Box::new(cause),
                    });
                }
            }
        }
        Ok(BatchOutcome { applied, versions })
    }

    fn require_session(&self) -> Result<(), StoreError> {
        if self.session.current_user().is_none() {
            return Err(StoreError::NotAuthenticated);
        }
        Ok(())
    }

    fn tick(&self) -> u64 {
        let next = self.seq.get() + 1;
        self.seq.set(next);
        next
    }

    fn select_request(&self, validated: &ValidatedQuery) -> CloudRequest {
        CloudRequest {
            table: validated.table(),
            op: CloudOp::Select,
            conditions: validated.conditions().to_vec(),
            payload: Vec::new(),
            expected_version: None,
            limit: validated.limit(),
            offset: validated.offset(),
            order: validated.order().to_vec(),
        }
    }

    fn fetch_limit(
        &self,
        table: TableId,
        conditions: &[(FieldId, String)],
        limit: u32,
        view: RowView,
    ) -> Result<Vec<RawRow>, StoreError> {
        let view_filter = match view {
            RowView::ExcludeDeleted => Vec::new(),
            RowView::IncludeDeleted => Vec::new(),
        };
        let conditions = conditions
            .iter()
            .chain(view_filter.iter())
            .cloned()
            .collect::<Vec<(FieldId, String)>>();
        let request = CloudRequest {
            table,
            op: CloudOp::Select,
            conditions,
            payload: Vec::new(),
            expected_version: None,
            limit,
            offset: 0,
            order: Vec::new(),
        };
        let response = self.db.select(&request).map_err(map_cloud_error)?;
        Ok(response.rows)
    }

    fn page_from(&self, table: TableId, response: &CloudResponse) -> Result<Page, StoreError> {
        let mut rows = Vec::with_capacity(response.rows.len());
        for row in &response.rows {
            let schema = SchemaVersion::new(row.schema_version)?;
            let meta = EnvelopeMeta {
                row_key: RowKey::new(&row.row_key)?,
                version: row.version,
                schema_version: schema,
                updated_at_ms: row.updated_at_ms,
                deleted_at_ms: row.deleted_at_ms,
            };
            rows.push(RowEnvelope::decode(table, meta, &row.payload)?);
        }
        Ok(Page {
            rows,
            next_cursor: None,
            scanned: response.rows.len() as u64,
        })
    }

    fn cache_probe(&self, validated: &ValidatedQuery) -> Result<Option<String>, StoreError> {
        let Some((_, value)) = validated
            .conditions()
            .iter()
            .find(|(field, _)| *field == FieldId::RowKey)
        else {
            return Ok(None);
        };
        let row_key = RowKey::new(value)?;
        let cache_key = CacheKeyBuilder::build(validated.table(), &row_key)?;
        let mut cache = self.cache.borrow_mut();
        if matches!(
            cache.get(&cache_key, self.tick())?,
            crate::cache::CacheOutcome::Miss
        ) {
            cache.put(&cache_key, &[], self.tick())?;
        }
        Ok(Some(cache_key.into_text()))
    }

    fn invalidate(&self, table: TableId, row_key: &RowKey) {
        let mut cache = self.cache.borrow_mut();
        if cache.invalidate_row(table, row_key).is_err() {
            let _ = cache.invalidation_failures();
        }
    }
}

struct CacheKeyBuilder;

impl CacheKeyBuilder {
    fn build(table: TableId, row_key: &RowKey) -> Result<crate::cache::CacheKey, StoreError> {
        crate::cache::CacheKey::build(CURRENT_CACHE_FORMAT, table, row_key, ProjectionId::Models)
    }
}

trait CacheKeyText {
    fn into_text(self) -> String;
}

impl CacheKeyText for crate::cache::CacheKey {
    fn into_text(self) -> String {
        self.as_str().to_owned()
    }
}

fn map_cloud_error(error: CloudError) -> StoreError {
    match error {
        CloudError::Auth(_) => StoreError::NotAuthenticated,
        CloudError::Request { code, request_id } => {
            if code.starts_with("auth_") {
                StoreError::NotAuthenticated
            } else if code.starts_with("request_") {
                StoreError::BadRequest { code, request_id }
            } else if code.starts_with("quota_") || code.starts_with("internal_") {
                if code.starts_with("quota_") {
                    StoreError::QuotaExhausted { request_id }
                } else {
                    StoreError::Upstream {
                        request_id,
                        retryable: false,
                    }
                }
            } else {
                StoreError::Upstream {
                    request_id,
                    retryable: false,
                }
            }
        }
        CloudError::Quota { request_id } => StoreError::QuotaExhausted { request_id },
        CloudError::Internal {
            request_id,
            retry_hint,
        } => StoreError::Upstream {
            request_id,
            retryable: retry_hint,
        },
    }
}

#[cfg(test)]
mod tests;
