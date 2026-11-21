#![allow(dead_code)]
//! 云端口与原始行：仅 crate 内可见，不进入任何 `pub` 签名。

use crate::query::OrderKey;
use crate::registry::{FieldId, TableId};

/// 原始行（云侧字节形态）。
#[derive(Clone, Debug)]
pub(crate) struct RawRow {
    pub(crate) row_key: String,
    pub(crate) version: u64,
    pub(crate) schema_version: u32,
    pub(crate) updated_at_ms: u64,
    pub(crate) deleted_at_ms: Option<u64>,
    pub(crate) payload: Vec<u8>,
}

/// 云请求。
#[derive(Clone, Debug)]
pub(crate) struct CloudRequest {
    pub(crate) table: TableId,
    pub(crate) op: CloudOp,
    pub(crate) conditions: Vec<(FieldId, String)>,
    pub(crate) payload: Vec<u8>,
    pub(crate) expected_version: Option<u64>,
    pub(crate) limit: u32,
    pub(crate) offset: u64,
    pub(crate) order: Vec<(FieldId, OrderKey)>,
}

/// 云操作类型。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CloudOp {
    Select,
    Insert,
    Update,
    Delete,
}

/// 云响应。
#[derive(Clone, Debug)]
pub(crate) struct CloudResponse {
    pub(crate) rows: Vec<RawRow>,
    pub(crate) affected: u64,
    pub(crate) request_id: Option<String>,
}

/// 云错误。
#[derive(Clone, Debug)]
pub(crate) enum CloudError {
    /// 会话失效。
    Auth(String),
    /// 请求错误。
    Request {
        code: String,
        request_id: Option<String>,
    },
    /// 配额耗尽。
    Quota { request_id: Option<String> },
    /// 内部错误。
    Internal {
        request_id: Option<String>,
        retry_hint: bool,
    },
}

/// 云表端口；每个方法只调用一次，不重试。
pub(crate) trait CloudPort {
    fn select(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn insert(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn update(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn delete(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
}

/// 会话端口。
pub(crate) trait SessionPort {
    fn current_user(&self) -> Option<String>;
}
