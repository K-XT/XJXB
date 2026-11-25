//! T-21 规则表：契约版本、分区比例来源、错误码与 UTF-8 安全度量。
use super::Partition;

pub const CONTEXT_CONTRACT_VERSION: u32 = 1;
pub const TOKEN_BYTES: u32 = 4;
pub const DEFAULT_MAX_CONTEXT_TOKENS: u32 = 80_000;
pub const CTX_EMPTY_TRACE: &str = "ctx.empty_trace";
pub const CTX_INVALID_BUDGET: &str = "ctx.invalid_budget";
pub const CTX_PARTITION_OVERFLOW: &str = "ctx.partition_overflow";
pub const CTX_TOTAL_INSUFFICIENT: &str = "ctx.total_insufficient";
pub const CTX_COMPRESS_FAILED: &str = "ctx.compress_failed";
pub const CTX_MISSING_INPUT: &str = "ctx.missing_input";

#[rustfmt::skip]
pub(crate) fn bytes(text: &str) -> u64 { text.len() as u64 }
#[rustfmt::skip]
pub(crate) fn observations_bytes(items: &[super::ObservationView]) -> u64 { items.iter().map(|item| item.text.len() as u64 + item.tool.len() as u64 + item.status.len() as u64).sum() }
#[rustfmt::skip]
pub(crate) fn retrieval_bytes(items: &[super::RetrievalView]) -> u64 { items.iter().map(|item| item.text.len() as u64 + item.source_id.len() as u64).sum() }
#[rustfmt::skip]
pub(crate) fn truncate_bytes(text: &str, max: u64) -> String { if text.len() as u64 <= max { return text.to_owned(); } let mut end = max as usize; while end > 0 && !text.is_char_boundary(end) { end -= 1; } text[..end].to_owned() }
#[rustfmt::skip]
pub(crate) fn partition_quota(total: u64, partition: Partition) -> u64 { total * partition.ratio() / 100 }
