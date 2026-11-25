//! T-21 装配：预算校验、五分区测量与按配额装配。
use super::rules::{
    CTX_EMPTY_TRACE, CTX_PARTITION_OVERFLOW, CTX_TOTAL_INSUFFICIENT, bytes, observations_bytes,
    retrieval_bytes,
};
use super::{ContextBudget, ContextError, ContextInput, ContextView, Partition, PartitionUsage};

#[rustfmt::skip]
pub fn assemble(input: &ContextInput, budget: &ContextBudget) -> super::ContextOutcome<ContextView> {
    budget.validate()?;
    if input.system.trim().is_empty() && input.brief.trim().is_empty() && input.observations.is_empty() && input.retrieval.is_empty() { return Err(ContextError::new(CTX_EMPTY_TRACE, None)); }
    let quotas = budget.quotas();
    let system = bytes(&input.system); let brief = bytes(&input.brief); let obs = observations_bytes(&input.observations); let ret = retrieval_bytes(&input.retrieval);
    if system > quotas[0] { return Err(ContextError::new(CTX_PARTITION_OVERFLOW, Some(Partition::System.as_str()))); }
    if obs > quotas[2] || ret > quotas[3] || brief > quotas[1] || system + brief + obs + ret + input.output_reserve_bytes as u64 > budget.max_context_bytes() { return Err(ContextError::new(CTX_TOTAL_INSUFFICIENT, Some("context"))); }
    let usage = vec![PartitionUsage { partition: Partition::System, quota: quotas[0], used: system }, PartitionUsage { partition: Partition::TaskBrief, quota: quotas[1], used: brief }, PartitionUsage { partition: Partition::ToolObservation, quota: quotas[2], used: obs }, PartitionUsage { partition: Partition::Retrieval, quota: quotas[3], used: ret }, PartitionUsage { partition: Partition::OutputReserve, quota: quotas[4], used: input.output_reserve_bytes as u64 }];
    Ok(ContextView { system: input.system.clone(), brief: input.brief.clone(), observations: input.observations.clone(), retrieval: input.retrieval.clone(), usage, bytes_used: system + brief + obs + ret + input.output_reserve_bytes as u64, truncated: false, records: Vec::new() })
}
