//! T-21 值类型与错误：五分区输入/输出、压缩记录与预算结构。
use super::Partition;
use super::rules::DEFAULT_MAX_CONTEXT_TOKENS;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextError {
    pub code: &'static str,
    pub field: Option<String>,
    pub detail: Option<String>,
}
impl ContextError {
    pub fn new(code: &'static str, field: Option<&str>) -> Self {
        Self {
            code,
            field: field.map(str::to_owned),
            detail: None,
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ContextBudget { pub max_context_tokens: u32 }
impl Default for ContextBudget {
    fn default() -> Self {
        Self {
            max_context_tokens: DEFAULT_MAX_CONTEXT_TOKENS,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationView {
    pub step: u8,
    pub tool: String,
    pub status: String,
    pub code: Option<String>,
    pub text: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetrievalView {
    pub source_id: String,
    pub text: String,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ContextInput { pub system: String, pub brief: String, pub observations: Vec<ObservationView>, pub retrieval: Vec<RetrievalView>, pub output_reserve_bytes: usize }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PartitionUsage { pub partition: Partition, pub quota: u64, pub used: u64 }
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum CompressAction { Noop, Truncate, DropBody }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompressRecord {
    pub partition: Partition,
    pub action: CompressAction,
    pub before: u64,
    pub after: u64,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ContextView { pub system: String, pub brief: String, pub observations: Vec<ObservationView>, pub retrieval: Vec<RetrievalView>, pub usage: Vec<PartitionUsage>, pub bytes_used: u64, pub truncated: bool, pub records: Vec<CompressRecord> }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompressionPlan {
    pub records: Vec<CompressRecord>,
}
pub type ContextOutcome<T> = Result<T, ContextError>;
