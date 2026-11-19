//! 领域错误层：单一 `DomainError`、细分 ID 失败原因与聚合容器 `ValidationErrors`。
//!
//! 全部手写 `Display` / `std::error::Error`，不引入 `thiserror`（Q-2 裁决）。

use crate::id::{NodeId, SourceId};
use crate::ulid::Ulid;

/// 聚合校验结果：成功返回实体，失败返回已排序去重的错误集合。
pub type Validation<T> = Result<T, ValidationErrors>;

/// ULID 解析或生成失败的细分原因。
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidIdKind {
    /// 文本长度不等于 26（不做 trim、不补零）。
    Length {
        /// 实际字节数。
        actual: usize,
    },
    /// 出现 Crockford 字符集之外的字符。
    Charset {
        /// 第一个非法字符的 0 基索引。
        position: usize,
    },
    /// 首字符大于 `7`，130 位布局溢出 128 位。
    Overflow {
        /// 触发的首字符。
        first_char: char,
    },
    /// 时间戳超过 `2^48 - 1`。
    TimestampOverflow {
        /// 注入的时间戳。
        injected_ms: u64,
    },
}

/// 领域内唯一的错误枚举（20 个变体，`#[non_exhaustive]`）。
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DomainError {
    /// 必填字段 trim 后为空。
    EmptyField {
        /// 字段路径。
        field: &'static str,
    },
    /// 字段超过长度上限。
    FieldTooLong {
        /// 字段路径。
        field: &'static str,
        /// 上限（字符数）。
        max: usize,
        /// 实际字符数。
        actual: usize,
    },
    /// 字段长度不在闭区间内。
    FieldLengthOutOfRange {
        /// 字段路径。
        field: &'static str,
        /// 下限。
        min: usize,
        /// 上限。
        max: usize,
        /// 实际字符数。
        actual: usize,
    },
    /// 枚举文本不在允许集合内。
    InvalidEnumValue {
        /// 字段路径。
        field: &'static str,
        /// 允许的原始文本。
        allowed: &'static [&'static str],
    },
    /// 集合为空。
    EmptyCollection {
        /// 字段路径。
        field: &'static str,
    },
    /// 同一实体内引用重复。
    DuplicateReference {
        /// 字段路径。
        field: &'static str,
        /// 重复的实体 ID。
        id: SourceId,
    },
    /// 别名归一后等于规范名。
    AliasEqualsCanonical {
        /// 已截断的别名。
        alias: String,
    },
    /// 声明为根节点但携带父节点。
    RootHasParent {
        /// 节点 ID。
        node_id: NodeId,
    },
    /// 父节点不在节点集合内。
    ParentMissing {
        /// 节点 ID。
        node_id: NodeId,
        /// 缺失的父 ID。
        parent_id: NodeId,
    },
    /// 节点以自身为父。
    SelfParent {
        /// 节点 ID。
        node_id: NodeId,
    },
    /// 检出直接或间接环。
    CycleDetected {
        /// 上溯起点。
        node_id: NodeId,
        /// 形成环的祖先。
        ancestor_id: NodeId,
        /// 首尾相同的路径。
        path: Vec<NodeId>,
    },
    /// 同父节点下归一标题重复。
    DuplicateSiblingTitle {
        /// 父节点 ID。
        parent_id: NodeId,
        /// 已截断的标题。
        title: String,
    },
    /// 节点 ID 重复。
    DuplicateId {
        /// 实体名。
        entity: &'static str,
        /// 重复的 ULID。
        id: Ulid,
        /// 实际出现次数。
        occurrences: usize,
    },
    /// 路径或深度与父链不一致。
    PathMismatch {
        /// 节点 ID。
        node_id: NodeId,
    },
    /// 声明或真实深度超过上限。
    DepthExceeded {
        /// 节点 ID。
        node_id: NodeId,
        /// 实际深度。
        depth: u32,
        /// 上限。
        max: u32,
    },
    /// ULID 解析或生成失败。
    InvalidId {
        /// 细分原因。
        kind: InvalidIdKind,
    },
    /// Nil ULID 被用作实体 ID。
    NilIdForbidden {
        /// 实体名。
        entity: &'static str,
    },
    /// 注入时间戳小于已发出的最大值。
    ClockWentBackwards {
        /// 已发出的最大时间戳。
        last_ms: u64,
        /// 本次注入的时间戳。
        injected_ms: u64,
    },
    /// 时间字段顺序不合法。
    TimestampOrder {
        /// 字段路径。
        field: &'static str,
    },
    /// 节点数超过上限。
    TreeTooLarge {
        /// 实际节点数。
        count: usize,
        /// 上限。
        max: usize,
    },
}

impl DomainError {
    /// 稳定错误码，前缀恒为 `domain.`。
    pub fn code(&self) -> &'static str {
        match self {
            DomainError::EmptyField { .. } => "domain.empty_field",
            DomainError::FieldTooLong { .. } => "domain.field_too_long",
            DomainError::FieldLengthOutOfRange { .. } => "domain.field_length_out_of_range",
            DomainError::InvalidEnumValue { .. } => "domain.invalid_enum_value",
            DomainError::EmptyCollection { .. } => "domain.empty_collection",
            DomainError::DuplicateReference { .. } => "domain.duplicate_reference",
            DomainError::AliasEqualsCanonical { .. } => "domain.alias_equals_canonical",
            DomainError::RootHasParent { .. } => "domain.root_has_parent",
            DomainError::ParentMissing { .. } => "domain.parent_missing",
            DomainError::SelfParent { .. } => "domain.self_parent",
            DomainError::CycleDetected { .. } => "domain.cycle_detected",
            DomainError::DuplicateSiblingTitle { .. } => "domain.duplicate_sibling_title",
            DomainError::DuplicateId { .. } => "domain.duplicate_id",
            DomainError::PathMismatch { .. } => "domain.path_mismatch",
            DomainError::DepthExceeded { .. } => "domain.depth_exceeded",
            DomainError::InvalidId { .. } => "domain.invalid_id",
            DomainError::NilIdForbidden { .. } => "domain.nil_id_forbidden",
            DomainError::ClockWentBackwards { .. } => "domain.clock_went_backwards",
            DomainError::TimestampOrder { .. } => "domain.timestamp_order",
            DomainError::TreeTooLarge { .. } => "domain.tree_too_large",
        }
    }

    /// 错误所属实体名，用于稳定排序与展示分组。
    pub fn entity(&self) -> &'static str {
        match self {
            DomainError::EmptyField { .. }
            | DomainError::FieldTooLong { .. }
            | DomainError::EmptyCollection { .. }
            | DomainError::DuplicateReference { .. }
            | DomainError::AliasEqualsCanonical { .. }
            | DomainError::InvalidEnumValue {
                field: "kp.kp_type" | "kp.difficulty",
                ..
            }
            | DomainError::TimestampOrder { .. } => "kp",
            DomainError::InvalidEnumValue {
                field: "source.platform",
                ..
            }
            | DomainError::FieldLengthOutOfRange { .. } => "source",
            DomainError::RootHasParent { .. }
            | DomainError::ParentMissing { .. }
            | DomainError::SelfParent { .. }
            | DomainError::CycleDetected { .. }
            | DomainError::DuplicateSiblingTitle { .. }
            | DomainError::DuplicateId { .. }
            | DomainError::PathMismatch { .. }
            | DomainError::DepthExceeded { .. } => "node",
            DomainError::TreeTooLarge { .. } => "tree",
            DomainError::InvalidId { .. }
            | DomainError::NilIdForbidden { .. }
            | DomainError::ClockWentBackwards { .. } => "id",
            _ => "kp",
        }
    }

    /// 字段定位；无字段语义时返回空串。
    pub fn field(&self) -> &'static str {
        match self {
            DomainError::EmptyField { field }
            | DomainError::FieldTooLong { field, .. }
            | DomainError::FieldLengthOutOfRange { field, .. }
            | DomainError::InvalidEnumValue { field, .. }
            | DomainError::EmptyCollection { field }
            | DomainError::TimestampOrder { field } => field,
            DomainError::DuplicateReference { .. } => "kp.sources",
            DomainError::AliasEqualsCanonical { .. } => "kp.aliases",
            DomainError::RootHasParent { .. }
            | DomainError::ParentMissing { .. }
            | DomainError::SelfParent { .. }
            | DomainError::CycleDetected { .. } => "node.parent_id",
            DomainError::DuplicateSiblingTitle { .. } => "node.title",
            DomainError::DuplicateId { .. } => "node.id",
            DomainError::PathMismatch { .. } => "node.path",
            DomainError::DepthExceeded { .. } => "node.depth",
            DomainError::InvalidId { .. }
            | DomainError::NilIdForbidden { .. }
            | DomainError::ClockWentBackwards { .. }
            | DomainError::TreeTooLarge { .. } => "",
        }
    }
}

impl core::fmt::Display for DomainError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            DomainError::EmptyField { field } => {
                write!(formatter, "{}: field={}", self.code(), field)
            }
            DomainError::FieldTooLong { field, max, actual } => {
                write!(
                    formatter,
                    "{}: field={} max={} actual={}",
                    self.code(),
                    field,
                    max,
                    actual
                )
            }
            DomainError::FieldLengthOutOfRange {
                field,
                min,
                max,
                actual,
            } => {
                write!(
                    formatter,
                    "{}: field={} min={} max={} actual={}",
                    self.code(),
                    field,
                    min,
                    max,
                    actual
                )
            }
            DomainError::InvalidEnumValue { field, allowed } => {
                write!(formatter, "{}: field={} allowed=", self.code(), field)?;
                for (index, value) in allowed.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str("|")?;
                    }
                    formatter.write_str(value)?;
                }
                Ok(())
            }
            DomainError::EmptyCollection { field } => {
                write!(formatter, "{}: field={}", self.code(), field)
            }
            DomainError::DuplicateReference { field, id } => {
                write!(
                    formatter,
                    "{}: field={} id={}",
                    self.code(),
                    field,
                    id.to_text()
                )
            }
            DomainError::AliasEqualsCanonical { alias } => {
                write!(formatter, "{}: alias={}", self.code(), alias)
            }
            DomainError::RootHasParent { node_id } => {
                write!(formatter, "{}: node_id={}", self.code(), node_id.to_text())
            }
            DomainError::ParentMissing { node_id, parent_id } => {
                write!(
                    formatter,
                    "{}: node_id={} parent_id={}",
                    self.code(),
                    node_id.to_text(),
                    parent_id.to_text()
                )
            }
            DomainError::SelfParent { node_id } => {
                write!(formatter, "{}: node_id={}", self.code(), node_id.to_text())
            }
            DomainError::CycleDetected {
                node_id,
                ancestor_id,
                path,
            } => {
                write!(
                    formatter,
                    "{}: node_id={} ancestor_id={} path=",
                    self.code(),
                    node_id.to_text(),
                    ancestor_id.to_text()
                )?;
                for (index, id) in path.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str(">")?;
                    }
                    formatter.write_str(&id.to_text())?;
                }
                Ok(())
            }
            DomainError::DuplicateSiblingTitle { parent_id, title } => {
                write!(
                    formatter,
                    "{}: parent_id={} title={}",
                    self.code(),
                    parent_id.to_text(),
                    title
                )
            }
            DomainError::DuplicateId {
                entity,
                id,
                occurrences,
            } => {
                write!(
                    formatter,
                    "{}: entity={} id={} occurrences={}",
                    self.code(),
                    entity,
                    id.to_text(),
                    occurrences
                )
            }
            DomainError::PathMismatch { node_id } => {
                write!(formatter, "{}: node_id={}", self.code(), node_id.to_text())
            }
            DomainError::DepthExceeded {
                node_id,
                depth,
                max,
            } => {
                write!(
                    formatter,
                    "{}: node_id={} depth={} max={}",
                    self.code(),
                    node_id.to_text(),
                    depth,
                    max
                )
            }
            DomainError::InvalidId { kind } => match kind {
                InvalidIdKind::Length { actual } => {
                    write!(formatter, "{}: kind=length actual={}", self.code(), actual)
                }
                InvalidIdKind::Charset { position } => {
                    write!(
                        formatter,
                        "{}: kind=charset position={}",
                        self.code(),
                        position
                    )
                }
                InvalidIdKind::Overflow { first_char } => {
                    write!(
                        formatter,
                        "{}: kind=overflow first_char={}",
                        self.code(),
                        first_char
                    )
                }
                InvalidIdKind::TimestampOverflow { injected_ms } => {
                    write!(
                        formatter,
                        "{}: kind=timestamp_overflow injected_ms={}",
                        self.code(),
                        injected_ms
                    )
                }
            },
            DomainError::NilIdForbidden { entity } => {
                write!(formatter, "{}: entity={}", self.code(), entity)
            }
            DomainError::ClockWentBackwards {
                last_ms,
                injected_ms,
            } => {
                write!(
                    formatter,
                    "{}: last_ms={} injected_ms={}",
                    self.code(),
                    last_ms,
                    injected_ms
                )
            }
            DomainError::TimestampOrder { field } => {
                write!(formatter, "{}: field={}", self.code(), field)
            }
            DomainError::TreeTooLarge { count, max } => {
                write!(formatter, "{}: count={} max={}", self.code(), count, max)
            }
        }
    }
}

impl std::error::Error for DomainError {}

/// 已排序去重的错误集合；只能由 crate 内的 `finish` 构造。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationErrors {
    errors: Vec<DomainError>,
}

impl ValidationErrors {
    /// 排序并去重后构造（唯一构造路径）。
    pub(crate) fn finish(mut errors: Vec<DomainError>) -> ValidationErrors {
        errors.sort_by_key(sort_key);
        errors.dedup();
        ValidationErrors { errors }
    }

    /// 错误条数。
    pub fn len(&self) -> usize {
        self.errors.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    /// 按稳定排序返回切片。
    pub fn as_slice(&self) -> &[DomainError] {
        &self.errors
    }

    /// 只读迭代器。
    pub fn iter(&self) -> core::slice::Iter<'_, DomainError> {
        self.errors.iter()
    }

    /// 是否包含指定错误码。
    pub fn contains_code(&self, code: &str) -> bool {
        self.errors.iter().any(|error| error.code() == code)
    }

    /// 取出底层错误列表。
    pub fn into_vec(self) -> Vec<DomainError> {
        self.errors
    }
}

impl<'a> IntoIterator for &'a ValidationErrors {
    type Item = &'a DomainError;
    type IntoIter = core::slice::Iter<'a, DomainError>;

    fn into_iter(self) -> Self::IntoIter {
        self.errors.iter()
    }
}

impl From<DomainError> for ValidationErrors {
    fn from(error: DomainError) -> Self {
        ValidationErrors {
            errors: vec![error],
        }
    }
}

fn entity_rank(entity: &str) -> u8 {
    match entity {
        "kp" => 0,
        "source" => 1,
        "node" => 2,
        "tree" => 3,
        "id" => 4,
        _ => 5,
    }
}

fn error_id(error: &DomainError) -> u128 {
    match error {
        DomainError::DuplicateReference { id, .. } => id.as_ulid().to_u128(),
        DomainError::RootHasParent { node_id } => node_id.as_ulid().to_u128(),
        DomainError::ParentMissing { node_id, .. } => node_id.as_ulid().to_u128(),
        DomainError::SelfParent { node_id } => node_id.as_ulid().to_u128(),
        DomainError::CycleDetected { node_id, .. } => node_id.as_ulid().to_u128(),
        DomainError::DuplicateSiblingTitle { parent_id, .. } => parent_id.as_ulid().to_u128(),
        DomainError::DuplicateId { id, .. } => id.to_u128(),
        DomainError::PathMismatch { node_id } => node_id.as_ulid().to_u128(),
        DomainError::DepthExceeded { node_id, .. } => node_id.as_ulid().to_u128(),
        _ => 0,
    }
}

fn sort_key(error: &DomainError) -> (u8, &'static str, u128, u32) {
    (
        entity_rank(error.entity()),
        error.field(),
        error_id(error),
        0,
    )
}
