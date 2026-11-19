//! 三个实体 ID newtype：`KpId`、`NodeId`、`SourceId`，互不提供转换。

use crate::error::DomainError;
use crate::ulid::Ulid;

/// 知识点 ID。
///
/// # 类型隔离（SC-E-39）
///
/// `KpId` 与 `NodeId` 之间不存在任何转换，下面这段必须编译失败：
///
/// ```compile_fail
/// use sc_core::id::{KpId, NodeId};
///
/// let node = NodeId::from_parts(1, [0u8; 10]).expect("valid");
/// let _kp: KpId = node;
/// ```
///
/// 正向用法：
///
/// ```rust
/// use sc_core::id::KpId;
///
/// let kp = KpId::from_parts(1, [0u8; 10]).expect("valid");
/// assert_eq!(kp.to_text().len(), 26);
/// ```
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KpId(Ulid);

impl KpId {
    /// 从 `Ulid` 构造；Nil 被拒绝。
    pub fn new(value: Ulid) -> Result<KpId, DomainError> {
        if value.is_nil() {
            return Err(DomainError::NilIdForbidden { entity: "kp" });
        }
        Ok(KpId(value))
    }

    /// 用时间戳与随机值直接构造。
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<KpId, DomainError> {
        KpId::new(Ulid::from_parts(timestamp_ms, randomness)?)
    }

    /// 从 26 字符文本解析。
    pub fn parse(text: &str) -> Result<KpId, DomainError> {
        KpId::new(Ulid::parse(text)?)
    }

    /// 降级为通用 ULID。
    pub fn as_ulid(self) -> Ulid {
        self.0
    }

    /// 输出规范文本。
    pub fn to_text(self) -> String {
        self.0.to_text()
    }
}

/// 知识树节点 ID。
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(Ulid);

impl NodeId {
    /// 从 `Ulid` 构造；Nil 被拒绝。
    pub fn new(value: Ulid) -> Result<NodeId, DomainError> {
        if value.is_nil() {
            return Err(DomainError::NilIdForbidden { entity: "node" });
        }
        Ok(NodeId(value))
    }

    /// 用时间戳与随机值直接构造。
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<NodeId, DomainError> {
        NodeId::new(Ulid::from_parts(timestamp_ms, randomness)?)
    }

    /// 从 26 字符文本解析。
    pub fn parse(text: &str) -> Result<NodeId, DomainError> {
        NodeId::new(Ulid::parse(text)?)
    }

    /// 降级为通用 ULID。
    pub fn as_ulid(self) -> Ulid {
        self.0
    }

    /// 输出规范文本。
    pub fn to_text(self) -> String {
        self.0.to_text()
    }
}

/// 来源 ID。
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(Ulid);

impl SourceId {
    /// 从 `Ulid` 构造；Nil 被拒绝。
    pub fn new(value: Ulid) -> Result<SourceId, DomainError> {
        if value.is_nil() {
            return Err(DomainError::NilIdForbidden { entity: "source" });
        }
        Ok(SourceId(value))
    }

    /// 用时间戳与随机值直接构造。
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<SourceId, DomainError> {
        SourceId::new(Ulid::from_parts(timestamp_ms, randomness)?)
    }

    /// 从 26 字符文本解析。
    pub fn parse(text: &str) -> Result<SourceId, DomainError> {
        SourceId::new(Ulid::parse(text)?)
    }

    /// 降级为通用 ULID。
    pub fn as_ulid(self) -> Ulid {
        self.0
    }

    /// 输出规范文本。
    pub fn to_text(self) -> String {
        self.0.to_text()
    }
}
