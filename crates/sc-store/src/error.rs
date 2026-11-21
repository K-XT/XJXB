//! 存储错误模型：25 个变体、稳定错误码、可重试标注与请求关联 ID。

use sc_core::error::DomainError;

use crate::error::redact::truncate_for_log;

/// 存储层唯一错误枚举；`code()` 前缀恒为 `store.`，`Domain` 变体透传 `domain.*`。
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum StoreError {
    /// 领域校验失败（解码后二次校验）。
    Domain(DomainError),
    /// 存储形态检查失败。
    ShapeInvalid {
        /// 字段名。
        field: &'static str,
        /// 违反的规则。
        rule: &'static str,
    },
    /// 表未登记。
    UnknownTable {
        /// 原始表名。
        table: String,
    },
    /// 字段未登记。
    UnknownField {
        /// 原始字段名。
        field: String,
    },
    /// 无界查询未显式声明全表扫描。
    UnboundedQuery,
    /// `limit` 越界。
    LimitExceeded {
        /// 上限。
        max: u32,
        /// 实际值。
        actual: u32,
    },
    /// 分页跨度超限。
    OffsetOutOfRange {
        /// 实际跨度。
        span: u64,
        /// 上限。
        max: u64,
    },
    /// 乐观锁版本冲突。
    VersionConflict {
        /// 期望版本。
        expected: u64,
        /// 实际版本。
        actual: u64,
    },
    /// 行不存在或已软删。
    NotFound {
        /// 表名。
        table: &'static str,
        /// 行键。
        row_key: String,
    },
    /// 会话为空。
    NotAuthenticated,
    /// 云侧请求错误。
    BadRequest {
        /// 云错误码。
        code: String,
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 配额耗尽。
    QuotaExhausted {
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 上游失败。
    Upstream {
        /// 请求关联 ID。
        request_id: Option<String>,
        /// 是否可重试。
        retryable: bool,
    },
    /// 批量中途失败。
    BatchFailed {
        /// 0 基失败索引。
        failed_index: usize,
        /// 首个失败原因。
        cause: Box<StoreError>,
    },
    /// 脏行或解码失败。
    CorruptRow {
        /// 表名。
        table: &'static str,
        /// 行 ID。
        row_id: String,
        /// 领域错误码。
        domain_code: &'static str,
    },
    /// schema 版本过高。
    UnsupportedSchema {
        /// 发现的版本。
        found: u32,
        /// 支持的版本。
        supported: u32,
    },
    /// 账本条目不可修改。
    LedgerImmutable {
        /// 原因摘要。
        reason: String,
    },
    /// 账本十字段缺失。
    LedgerFieldMissing {
        /// 缺失字段。
        field: &'static str,
    },
    /// 余额不足。
    InsufficientCredit {
        /// 当前余额。
        balance: u64,
        /// 需要金额。
        required: u64,
    },
    /// 步骤顺序回退。
    OutOfOrder {
        /// 已记录的最大 step。
        last_step: u32,
        /// 本次 step。
        incoming_step: u32,
    },
    /// 已落待补记。
    PendingRecorded {
        /// 待补记 ID。
        pending_id: String,
    },
    /// 对账差异。
    BalanceMismatch {
        /// 账本合计。
        ledger: i64,
        /// 物化余额合计。
        materialized: i64,
    },
    /// 表/投影不在缓存白名单。
    CacheNotAllowed {
        /// 表名。
        table: &'static str,
        /// 投影名。
        projection: &'static str,
    },
    /// 缓存键非法。
    InvalidCacheKey {
        /// 非法段。
        segment: &'static str,
    },
    /// 缓存库被占用。
    CacheLocked {
        /// 路径。
        path: String,
    },
}

impl StoreError {
    /// 稳定错误码。
    pub fn code(&self) -> &'static str {
        match self {
            StoreError::Domain(inner) => inner.code(),
            StoreError::ShapeInvalid { .. } => "store.shape_invalid",
            StoreError::UnknownTable { .. } => "store.unknown_table",
            StoreError::UnknownField { .. } => "store.unknown_field",
            StoreError::UnboundedQuery => "store.unbounded_query",
            StoreError::LimitExceeded { .. } => "store.limit_exceeded",
            StoreError::OffsetOutOfRange { .. } => "store.offset_out_of_range",
            StoreError::VersionConflict { .. } => "store.version_conflict",
            StoreError::NotFound { .. } => "store.not_found",
            StoreError::NotAuthenticated => "store.not_authenticated",
            StoreError::BadRequest { .. } => "store.bad_request",
            StoreError::QuotaExhausted { .. } => "store.quota_exhausted",
            StoreError::Upstream { .. } => "store.upstream",
            StoreError::BatchFailed { .. } => "store.batch_failed",
            StoreError::CorruptRow { .. } => "store.corrupt_row",
            StoreError::UnsupportedSchema { .. } => "store.unsupported_schema",
            StoreError::LedgerImmutable { .. } => "store.ledger_immutable",
            StoreError::LedgerFieldMissing { .. } => "store.ledger_field_missing",
            StoreError::InsufficientCredit { .. } => "store.insufficient_credit",
            StoreError::OutOfOrder { .. } => "store.out_of_order",
            StoreError::PendingRecorded { .. } => "store.pending_recorded",
            StoreError::BalanceMismatch { .. } => "store.balance_mismatch",
            StoreError::CacheNotAllowed { .. } => "store.cache_not_allowed",
            StoreError::InvalidCacheKey { .. } => "store.invalid_cache_key",
            StoreError::CacheLocked { .. } => "store.cache_locked",
        }
    }

    /// 是否可重试；`is_retryable` 仅供上层/网关决策，本 crate 不据此重试。
    pub fn is_retryable(&self) -> bool {
        match self {
            StoreError::VersionConflict { .. } => true,
            StoreError::PendingRecorded { .. } => true,
            StoreError::Upstream { retryable, .. } => *retryable,
            _ => false,
        }
    }

    /// 云侧请求关联 ID。
    pub fn request_id(&self) -> Option<&str> {
        match self {
            StoreError::BadRequest { request_id, .. }
            | StoreError::QuotaExhausted { request_id }
            | StoreError::Upstream { request_id, .. } => request_id.as_deref(),
            _ => None,
        }
    }
}

impl core::fmt::Display for StoreError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            StoreError::Domain(inner) => write!(formatter, "{}", inner.code()),
            StoreError::ShapeInvalid { field, rule } => {
                write!(formatter, "{}: field={} rule={}", self.code(), field, rule)
            }
            StoreError::UnknownTable { table } => {
                write!(
                    formatter,
                    "{}: table={}",
                    self.code(),
                    truncate_for_log(table)
                )
            }
            StoreError::UnknownField { field } => {
                write!(
                    formatter,
                    "{}: field={}",
                    self.code(),
                    truncate_for_log(field)
                )
            }
            StoreError::UnboundedQuery => formatter.write_str(self.code()),
            StoreError::LimitExceeded { max, actual } => {
                write!(formatter, "{}: max={} actual={}", self.code(), max, actual)
            }
            StoreError::OffsetOutOfRange { span, max } => {
                write!(formatter, "{}: span={} max={}", self.code(), span, max)
            }
            StoreError::VersionConflict { expected, actual } => {
                write!(
                    formatter,
                    "{}: expected={} actual={}",
                    self.code(),
                    expected,
                    actual
                )
            }
            StoreError::NotFound { table, row_key } => {
                write!(
                    formatter,
                    "{}: table={} row_key={}",
                    self.code(),
                    table,
                    truncate_for_log(row_key)
                )
            }
            StoreError::NotAuthenticated => formatter.write_str(self.code()),
            StoreError::BadRequest { code, request_id } => {
                write!(
                    formatter,
                    "{}: code={} request_id={}",
                    self.code(),
                    truncate_for_log(code),
                    request_id.as_deref().unwrap_or("none")
                )
            }
            StoreError::QuotaExhausted { request_id } => write!(
                formatter,
                "{}: request_id={}",
                self.code(),
                request_id.as_deref().unwrap_or("none")
            ),
            StoreError::Upstream {
                request_id,
                retryable,
            } => write!(
                formatter,
                "{}: request_id={} retryable={}",
                self.code(),
                request_id.as_deref().unwrap_or("none"),
                retryable
            ),
            StoreError::BatchFailed {
                failed_index,
                cause,
            } => write!(
                formatter,
                "{}: failed_index={} cause={}",
                self.code(),
                failed_index,
                cause.code()
            ),
            StoreError::CorruptRow {
                table,
                row_id,
                domain_code,
            } => write!(
                formatter,
                "{}: table={} row_id={} domain_code={}",
                self.code(),
                table,
                truncate_for_log(row_id),
                domain_code
            ),
            StoreError::UnsupportedSchema { found, supported } => {
                write!(
                    formatter,
                    "{}: found={} supported={}",
                    self.code(),
                    found,
                    supported
                )
            }
            StoreError::LedgerImmutable { reason } => {
                write!(
                    formatter,
                    "{}: reason={}",
                    self.code(),
                    truncate_for_log(reason)
                )
            }
            StoreError::LedgerFieldMissing { field } => {
                write!(formatter, "{}: field={}", self.code(), field)
            }
            StoreError::InsufficientCredit { balance, required } => {
                write!(
                    formatter,
                    "{}: balance={} required={}",
                    self.code(),
                    balance,
                    required
                )
            }
            StoreError::OutOfOrder {
                last_step,
                incoming_step,
            } => write!(
                formatter,
                "{}: last_step={} incoming_step={}",
                self.code(),
                last_step,
                incoming_step
            ),
            StoreError::PendingRecorded { pending_id } => {
                write!(
                    formatter,
                    "{}: pending_id={}",
                    self.code(),
                    truncate_for_log(pending_id)
                )
            }
            StoreError::BalanceMismatch {
                ledger,
                materialized,
            } => write!(
                formatter,
                "{}: ledger={} materialized={}",
                self.code(),
                ledger,
                materialized
            ),
            StoreError::CacheNotAllowed { table, projection } => write!(
                formatter,
                "{}: table={} projection={}",
                self.code(),
                table,
                projection
            ),
            StoreError::InvalidCacheKey { segment } => {
                write!(formatter, "{}: segment={}", self.code(), segment)
            }
            StoreError::CacheLocked { path } => {
                write!(
                    formatter,
                    "{}: path={}",
                    self.code(),
                    truncate_for_log(path)
                )
            }
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            StoreError::Domain(inner) => Some(inner),
            StoreError::BatchFailed { cause, .. } => Some(cause.as_ref()),
            _ => None,
        }
    }
}

pub(crate) mod redact;
#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Vec<StoreError> {
        vec![
            StoreError::Domain(sc_core::error::DomainError::EmptyField {
                field: "kp.canonical_name",
            }),
            StoreError::ShapeInvalid {
                field: "row_key",
                rule: "non_empty",
            },
            StoreError::UnknownTable {
                table: "x".to_owned(),
            },
            StoreError::UnknownField {
                field: "x".to_owned(),
            },
            StoreError::UnboundedQuery,
            StoreError::LimitExceeded {
                max: 1_000,
                actual: 1_001,
            },
            StoreError::OffsetOutOfRange { span: 1, max: 0 },
            StoreError::VersionConflict {
                expected: 1,
                actual: 2,
            },
            StoreError::NotFound {
                table: "kp",
                row_key: "r".to_owned(),
            },
            StoreError::NotAuthenticated,
            StoreError::BadRequest {
                code: "c".to_owned(),
                request_id: None,
            },
            StoreError::QuotaExhausted { request_id: None },
            StoreError::Upstream {
                request_id: None,
                retryable: true,
            },
            StoreError::BatchFailed {
                failed_index: 1,
                cause: Box::new(StoreError::NotAuthenticated),
            },
            StoreError::CorruptRow {
                table: "kp",
                row_id: "r".to_owned(),
                domain_code: "store.codec",
            },
            StoreError::UnsupportedSchema {
                found: 2,
                supported: 1,
            },
            StoreError::LedgerImmutable {
                reason: "x".to_owned(),
            },
            StoreError::LedgerFieldMissing { field: "step" },
            StoreError::InsufficientCredit {
                balance: 1,
                required: 2,
            },
            StoreError::OutOfOrder {
                last_step: 2,
                incoming_step: 1,
            },
            StoreError::PendingRecorded {
                pending_id: "p".to_owned(),
            },
            StoreError::BalanceMismatch {
                ledger: 1,
                materialized: 2,
            },
            StoreError::CacheNotAllowed {
                table: "kp",
                projection: "m",
            },
            StoreError::InvalidCacheKey { segment: "s" },
            StoreError::CacheLocked {
                path: "p".to_owned(),
            },
        ]
    }

    #[test]
    fn test_code_prefix_store_or_domain() {
        for error in sample() {
            let code = error.code();
            assert!(
                code.starts_with("store.") || code.starts_with("domain."),
                "{code}"
            );
        }
    }

    #[test]
    fn test_codes_unique() {
        let mut codes: Vec<&str> = sample().iter().map(StoreError::code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 25);
    }

    #[test]
    fn test_display_single_line() {
        for error in sample() {
            assert!(!error.to_string().contains('\n'));
        }
    }

    #[test]
    fn test_retryable_flags() {
        assert!(
            StoreError::VersionConflict {
                expected: 1,
                actual: 2
            }
            .is_retryable()
        );
        assert!(!StoreError::NotAuthenticated.is_retryable());
        assert!(
            StoreError::Upstream {
                request_id: None,
                retryable: true
            }
            .is_retryable()
        );
    }
}
