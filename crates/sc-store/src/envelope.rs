//! 行信封：键、幂等键、schema 版本与存储形态检查。

use crate::error::StoreError;
use crate::registry::{SUPPORTED_SCHEMA_MAX, TableId};

const MAX_KEY_CHARS: usize = 128;

/// 行键（1..=128 字符）。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RowKey(String);

impl RowKey {
    /// 构造并校验长度。
    pub fn new(value: &str) -> Result<RowKey, StoreError> {
        let chars = value.chars().count();
        if chars == 0 {
            return Err(StoreError::ShapeInvalid {
                field: "row_key",
                rule: "non_empty",
            });
        }
        if chars > MAX_KEY_CHARS {
            return Err(StoreError::ShapeInvalid {
                field: "row_key",
                rule: "max_len",
            });
        }
        Ok(RowKey(value.to_owned()))
    }

    /// 原始文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// 幂等键（1..=128 字符且非空白）。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IdempotencyKey(String);

impl IdempotencyKey {
    /// 构造并校验。
    pub fn new(value: &str) -> Result<IdempotencyKey, StoreError> {
        let chars = value.chars().count();
        if value.trim().is_empty() || chars > MAX_KEY_CHARS {
            return Err(StoreError::ShapeInvalid {
                field: "idempotency_key",
                rule: "non_blank_len",
            });
        }
        Ok(IdempotencyKey(value.to_owned()))
    }

    /// 原始文本。
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// schema 版本。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SchemaVersion(u32);

impl SchemaVersion {
    /// 构造并校验上限。
    pub fn new(value: u32) -> Result<SchemaVersion, StoreError> {
        if value > SUPPORTED_SCHEMA_MAX {
            return Err(StoreError::UnsupportedSchema {
                found: value,
                supported: SUPPORTED_SCHEMA_MAX,
            });
        }
        Ok(SchemaVersion(value))
    }

    /// 原始值。
    pub fn value(self) -> u32 {
        self.0
    }
}

/// 行信封元数据。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnvelopeMeta {
    /// 行键。
    pub row_key: RowKey,
    /// 乐观锁版本。
    pub version: u64,
    /// schema 版本。
    pub schema_version: SchemaVersion,
    /// 更新时间（毫秒）。
    pub updated_at_ms: u64,
    /// 软删除时间（毫秒）。
    pub deleted_at_ms: Option<u64>,
}

/// 软删视图。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowView {
    /// 排除已软删行（默认视图）。
    ExcludeDeleted,
    /// 包含已软删行。
    IncludeDeleted,
}

/// 行信封：元数据 + 不透明载荷。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowEnvelope {
    meta: EnvelopeMeta,
    payload: Vec<u8>,
    table: TableId,
}

impl RowEnvelope {
    /// 解码并判定 schema；不解释业务字段。
    pub fn decode(
        table: TableId,
        meta: EnvelopeMeta,
        payload: &[u8],
    ) -> Result<RowEnvelope, StoreError> {
        if meta.schema_version.value() > SUPPORTED_SCHEMA_MAX {
            return Err(StoreError::UnsupportedSchema {
                found: meta.schema_version.value(),
                supported: SUPPORTED_SCHEMA_MAX,
            });
        }
        Ok(RowEnvelope {
            meta,
            payload: payload.to_vec(),
            table,
        })
    }

    /// 存储形态检查；不判业务规则。
    pub fn check_shape(&self) -> Result<(), StoreError> {
        if self.meta.row_key.as_str().trim().is_empty() {
            return Err(StoreError::ShapeInvalid {
                field: "row_key",
                rule: "non_empty",
            });
        }
        if self.payload.len() > 64 * 1024 {
            return Err(StoreError::ShapeInvalid {
                field: "payload",
                rule: "max_bytes",
            });
        }
        Ok(())
    }

    /// 元数据。
    pub fn meta(&self) -> &EnvelopeMeta {
        &self.meta
    }

    /// 载荷字节。
    pub fn payload(&self) -> &[u8] {
        &self.payload
    }

    /// 所属表。
    pub fn table(&self) -> TableId {
        self.table
    }

    /// 是否已软删。
    pub fn is_deleted(&self) -> bool {
        self.meta.deleted_at_ms.is_some()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn meta(key: &str) -> EnvelopeMeta {
        EnvelopeMeta {
            row_key: RowKey::new(key).expect("key"),
            version: 1,
            schema_version: SchemaVersion::new(1).expect("schema"),
            updated_at_ms: 1,
            deleted_at_ms: None,
        }
    }

    #[test]
    fn test_row_key_len_bounds() {
        assert!(RowKey::new("").is_err());
        assert!(RowKey::new(&"a".repeat(128)).is_ok());
        assert!(RowKey::new(&"a".repeat(129)).is_err());
    }

    #[test]
    fn test_idempotency_blank_rejected() {
        assert!(IdempotencyKey::new("   ").is_err());
        assert!(IdempotencyKey::new("k").is_ok());
    }

    #[test]
    fn test_schema_version_cap() {
        assert!(SchemaVersion::new(1).is_ok());
        assert!(matches!(
            SchemaVersion::new(2),
            Err(StoreError::UnsupportedSchema {
                found: 2,
                supported: 1
            })
        ));
    }

    #[test]
    fn test_decode_keeps_payload() {
        let envelope = RowEnvelope::decode(TableId::Kp, meta("r"), b"abc").expect("decode");
        assert_eq!(envelope.payload(), b"abc");
        assert_eq!(envelope.table(), TableId::Kp);
    }

    #[test]
    fn test_check_shape_payload_limit() {
        let oversized = vec![0u8; 64 * 1024 + 1];
        let envelope = RowEnvelope::decode(TableId::Kp, meta("r"), &oversized).expect("decode");
        assert!(matches!(
            envelope.check_shape(),
            Err(StoreError::ShapeInvalid {
                field: "payload",
                ..
            })
        ));
    }

    #[test]
    fn test_row_view_variants() {
        assert_ne!(RowView::ExcludeDeleted, RowView::IncludeDeleted);
        assert!(
            !RowEnvelope::decode(TableId::Kp, meta("r"), b"")
                .expect("decode")
                .is_deleted()
        );
    }
}
