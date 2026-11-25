//! T-21 压缩：只读计划与按配额截断，保持 UTF-8 边界。
use super::rules::{
    CTX_COMPRESS_FAILED, CTX_EMPTY_TRACE, CTX_PARTITION_OVERFLOW, CTX_TOTAL_INSUFFICIENT, bytes,
    observations_bytes, retrieval_bytes, truncate_bytes,
};
use super::{
    CompressAction, CompressRecord, CompressionPlan, ContextBudget, ContextError, ContextInput,
    ContextView, Partition, PartitionUsage,
};

#[rustfmt::skip]
pub fn plan_compression(input: &ContextInput, budget: &ContextBudget) -> super::ContextOutcome<CompressionPlan> {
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
#[allow(clippy::suspicious_else_formatting)]
#[rustfmt::skip]
pub fn compress(input: &ContextInput, budget: &ContextBudget, _plan: &CompressionPlan) -> super::ContextOutcome<ContextView> {
    budget.validate()?;
    let quotas = budget.quotas();
    let system = input.system.clone();
    if bytes(&system) > quotas[0] { return Err(ContextError::new(CTX_PARTITION_OVERFLOW, Some(Partition::System.as_str()))); }
    let mut observations = input.observations.clone();
    let mut retrieval = input.retrieval.clone();
    let mut brief = input.brief.clone();
    let mut records = Vec::new();
    if observations_bytes(&observations) > quotas[2] { let before = observations_bytes(&observations); let overhead: u64 = observations.iter().map(|item| item.tool.len() as u64 + item.status.len() as u64).sum(); let limit = quotas[2].saturating_sub(overhead) / observations.len().max(1) as u64; for item in &mut observations { item.text = truncate_bytes(&item.text, limit); } let after = observations_bytes(&observations); records.push(CompressRecord { partition: Partition::ToolObservation, action: CompressAction::Truncate, before, after }); } if observations_bytes(&observations) > quotas[2] { return Err(ContextError::new(CTX_COMPRESS_FAILED, Some(Partition::ToolObservation.as_str()))); }
    if retrieval_bytes(&retrieval) > quotas[3] { let before = retrieval_bytes(&retrieval); let overhead: u64 = retrieval.iter().map(|item| item.source_id.len() as u64).sum(); let limit = quotas[3].saturating_sub(overhead) / retrieval.len().max(1) as u64; for item in &mut retrieval { item.text = truncate_bytes(&item.text, limit); } records.push(CompressRecord { partition: Partition::Retrieval, action: CompressAction::Truncate, before, after: retrieval_bytes(&retrieval) }); } if retrieval_bytes(&retrieval) > quotas[3] { return Err(ContextError::new(CTX_COMPRESS_FAILED, Some(Partition::Retrieval.as_str()))); }
    if bytes(&brief) > quotas[1] { let before = bytes(&brief); brief = truncate_bytes(&brief, quotas[1]); records.push(CompressRecord { partition: Partition::TaskBrief, action: CompressAction::Truncate, before, after: bytes(&brief) }); }
    let used = bytes(&system) + bytes(&brief) + observations_bytes(&observations) + retrieval_bytes(&retrieval) + input.output_reserve_bytes as u64;
    if used > budget.max_context_bytes() { return Err(ContextError::new(CTX_TOTAL_INSUFFICIENT, Some("context"))); }
    if used == 0 { return Err(ContextError::new(CTX_EMPTY_TRACE, None)); }
    let usage = vec![PartitionUsage { partition: Partition::System, quota: quotas[0], used: bytes(&system) }, PartitionUsage { partition: Partition::TaskBrief, quota: quotas[1], used: bytes(&brief) }, PartitionUsage { partition: Partition::ToolObservation, quota: quotas[2], used: observations_bytes(&observations) }, PartitionUsage { partition: Partition::Retrieval, quota: quotas[3], used: retrieval_bytes(&retrieval) }, PartitionUsage { partition: Partition::OutputReserve, quota: quotas[4], used: input.output_reserve_bytes as u64 }];
    Ok(ContextView { system, brief, observations, retrieval, usage, bytes_used: used, truncated: !records.is_empty(), records })
}
