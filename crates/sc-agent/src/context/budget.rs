//! T-21 预算：区间校验、字节折算与五分区配额。
use super::rules::{CTX_INVALID_BUDGET, TOKEN_BYTES, partition_quota};
use super::{ContextBudget, ContextError, Partition};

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
            values[partition.index()] = partition_quota(total, partition);
        }
        let used: u64 = values.iter().sum();
        values[2] += total.saturating_sub(used);
        values
    }
}
