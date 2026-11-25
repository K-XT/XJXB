//! T-21：上下文五分区预算、确定性压缩与 UTF-8 安全截断。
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Partition { System, TaskBrief, ToolObservation, Retrieval, OutputReserve }
impl Partition {
    pub const ALL: [Self; 5] = [
        Self::System,
        Self::TaskBrief,
        Self::ToolObservation,
        Self::Retrieval,
        Self::OutputReserve,
    ];
    pub const COMPRESS_ORDER: [Self; 3] = [Self::ToolObservation, Self::Retrieval, Self::TaskBrief];
    pub fn index(self) -> usize {
        match self {
            Self::System => 0,
            Self::TaskBrief => 1,
            Self::ToolObservation => 2,
            Self::Retrieval => 3,
            Self::OutputReserve => 4,
        }
    }
    pub fn ratio(self) -> u64 {
        [8, 8, 55, 25, 4][self.index()]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::TaskBrief => "task_brief",
            Self::ToolObservation => "tool_observation",
            Self::Retrieval => "retrieval",
            Self::OutputReserve => "output_reserve",
        }
    }
}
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
impl ContextBudget {
    pub fn validate(&self) -> Result<(), ContextError> {
        if self.max_context_tokens == 0 {
            Err(ContextError::new(
                CTX_INVALID_BUDGET,
                Some("max_context_tokens"),
            ))
        } else {
            Ok(())
        }
    }
    pub fn max_context_bytes(&self) -> u64 {
        u64::from(self.max_context_tokens) * u64::from(TOKEN_BYTES)
    }
    pub fn quotas(&self) -> [u64; 5] {
        let total = self.max_context_bytes();
        let mut values = [0u64; 5];
        for partition in Partition::ALL {
            values[partition.index()] = total * partition.ratio() / 100;
        }
        let used: u64 = values.iter().sum();
        values[2] += total.saturating_sub(used);
        values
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
fn bytes(text: &str) -> u64 {
    text.len() as u64
}
fn observations_bytes(items: &[ObservationView]) -> u64 {
    items
        .iter()
        .map(|item| item.text.len() as u64 + item.tool.len() as u64 + item.status.len() as u64)
        .sum()
}
fn retrieval_bytes(items: &[RetrievalView]) -> u64 {
    items
        .iter()
        .map(|item| item.text.len() as u64 + item.source_id.len() as u64)
        .sum()
}
fn truncate_bytes(text: &str, max: u64) -> String {
    if text.len() as u64 <= max {
        return text.to_owned();
    }
    let mut end = max as usize;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}
#[rustfmt::skip]
pub fn assemble(input: &ContextInput, budget: &ContextBudget) -> ContextOutcome<ContextView> {
    budget.validate()?;
    if input.system.trim().is_empty() && input.brief.trim().is_empty() && input.observations.is_empty() && input.retrieval.is_empty() { return Err(ContextError::new(CTX_EMPTY_TRACE, None)); }
    let quotas = budget.quotas();
    let system = bytes(&input.system); let brief = bytes(&input.brief); let obs = observations_bytes(&input.observations); let ret = retrieval_bytes(&input.retrieval);
    if system > quotas[0] { return Err(ContextError::new(CTX_PARTITION_OVERFLOW, Some(Partition::System.as_str()))); }
    if obs > quotas[2] || ret > quotas[3] || brief > quotas[1] || system + brief + obs + ret + input.output_reserve_bytes as u64 > budget.max_context_bytes() { return Err(ContextError::new(CTX_TOTAL_INSUFFICIENT, Some("context"))); }
    let usage = vec![PartitionUsage { partition: Partition::System, quota: quotas[0], used: system }, PartitionUsage { partition: Partition::TaskBrief, quota: quotas[1], used: brief }, PartitionUsage { partition: Partition::ToolObservation, quota: quotas[2], used: obs }, PartitionUsage { partition: Partition::Retrieval, quota: quotas[3], used: ret }, PartitionUsage { partition: Partition::OutputReserve, quota: quotas[4], used: input.output_reserve_bytes as u64 }];
    Ok(ContextView { system: input.system.clone(), brief: input.brief.clone(), observations: input.observations.clone(), retrieval: input.retrieval.clone(), usage, bytes_used: system + brief + obs + ret + input.output_reserve_bytes as u64, truncated: false, records: Vec::new() })
}
#[rustfmt::skip]
pub fn plan_compression(input: &ContextInput, budget: &ContextBudget) -> ContextOutcome<CompressionPlan> {
    budget.validate()?;
    if input.system.trim().is_empty() && input.brief.trim().is_empty() && input.observations.is_empty() && input.retrieval.is_empty() { return Err(ContextError::new(CTX_EMPTY_TRACE, None)); }
    let mut records = Vec::new();
    for partition in Partition::COMPRESS_ORDER {
        let used = match partition { Partition::ToolObservation => observations_bytes(&input.observations), Partition::Retrieval => retrieval_bytes(&input.retrieval), _ => bytes(&input.brief) };
        let quota = budget.quotas()[partition.index()];
        if used > quota { records.push(CompressRecord { partition, action: CompressAction::Truncate, before: used, after: quota }); }
    }
    Ok(CompressionPlan { records })
}
#[rustfmt::skip]
pub fn compress(input: &ContextInput, budget: &ContextBudget, _plan: &CompressionPlan) -> ContextOutcome<ContextView> {
    budget.validate()?;
    let quotas = budget.quotas();
    let system = input.system.clone();
    if bytes(&system) > quotas[0] { return Err(ContextError::new(CTX_PARTITION_OVERFLOW, Some(Partition::System.as_str()))); }
    let mut observations = input.observations.clone();
    let mut retrieval = input.retrieval.clone();
    let mut brief = input.brief.clone();
    let mut records = Vec::new();
    if observations_bytes(&observations) > quotas[2] { let before = observations_bytes(&observations); let limit = quotas[2] / observations.len().max(1) as u64; for item in &mut observations { item.text = truncate_bytes(&item.text, limit); } let after = observations_bytes(&observations); records.push(CompressRecord { partition: Partition::ToolObservation, action: CompressAction::Truncate, before, after }); }
    if retrieval_bytes(&retrieval) > quotas[3] { let before = retrieval_bytes(&retrieval); let limit = quotas[3] / retrieval.len().max(1) as u64; for item in &mut retrieval { item.text = truncate_bytes(&item.text, limit); } records.push(CompressRecord { partition: Partition::Retrieval, action: CompressAction::Truncate, before, after: retrieval_bytes(&retrieval) }); }
    if bytes(&brief) > quotas[1] { let before = bytes(&brief); brief = truncate_bytes(&brief, quotas[1]); records.push(CompressRecord { partition: Partition::TaskBrief, action: CompressAction::Truncate, before, after: bytes(&brief) }); }
    let used = bytes(&system) + bytes(&brief) + observations_bytes(&observations) + retrieval_bytes(&retrieval) + input.output_reserve_bytes as u64;
    if used > budget.max_context_bytes() { return Err(ContextError::new(CTX_TOTAL_INSUFFICIENT, Some("context"))); }
    if used == 0 { return Err(ContextError::new(CTX_EMPTY_TRACE, None)); }
    let usage = vec![PartitionUsage { partition: Partition::System, quota: quotas[0], used: bytes(&system) }, PartitionUsage { partition: Partition::TaskBrief, quota: quotas[1], used: bytes(&brief) }, PartitionUsage { partition: Partition::ToolObservation, quota: quotas[2], used: observations_bytes(&observations) }, PartitionUsage { partition: Partition::Retrieval, quota: quotas[3], used: retrieval_bytes(&retrieval) }, PartitionUsage { partition: Partition::OutputReserve, quota: quotas[4], used: input.output_reserve_bytes as u64 }];
    Ok(ContextView { system, brief, observations, retrieval, usage, bytes_used: used, truncated: !records.is_empty(), records })
}
