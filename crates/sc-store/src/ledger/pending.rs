#![allow(dead_code)]
//! 待补记队列：账本写入失败后的本地耐久记录。

/// 待补记 ID。
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct PendingId(String);

impl PendingId {
    pub(crate) fn new(value: impl Into<String>) -> PendingId {
        PendingId(value.into())
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

/// 待补记记录；`attempts` 在每次重投时递增，失败保留。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PendingRecord {
    pub(crate) id: PendingId,
    pub(crate) payload: Vec<u8>,
    pub(crate) occurred_at_ms: u64,
    pub(crate) attempts: u32,
}

impl PendingRecord {
    pub(crate) fn new(
        id: impl Into<String>,
        payload: Vec<u8>,
        occurred_at_ms: u64,
    ) -> PendingRecord {
        PendingRecord {
            id: PendingId::new(id),
            payload,
            occurred_at_ms,
            attempts: 0,
        }
    }

    pub(crate) fn mark_attempt(&mut self) {
        self.attempts = self.attempts.saturating_add(1);
    }
}

/// 内存待补记队列；持久化由 `cache::backend::LOCAL_DURABLE` 承担。
#[derive(Default)]
pub(crate) struct PendingQueue {
    records: Vec<PendingRecord>,
}

impl PendingQueue {
    pub(crate) fn new() -> PendingQueue {
        PendingQueue {
            records: Vec::new(),
        }
    }

    pub(crate) fn len(&self) -> usize {
        self.records.len()
    }

    pub(crate) fn push(&mut self, record: PendingRecord) {
        self.records.push(record);
    }

    pub(crate) fn drain_sorted(&mut self, max: usize) -> Vec<PendingRecord> {
        self.records.sort_by_key(|record| record.occurred_at_ms);
        let count = max.min(self.records.len());
        self.records.drain(..count).collect()
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_attempts_zero() {
        let record = PendingRecord::new("p", Vec::new(), 1);
        assert_eq!(record.attempts, 0);
    }

    #[test]
    fn test_mark_attempt_increments() {
        let mut record = PendingRecord::new("p", Vec::new(), 1);
        record.mark_attempt();
        assert_eq!(record.attempts, 1);
    }

    #[test]
    fn test_drain_sorted_order() {
        let mut queue = PendingQueue::new();
        queue.push(PendingRecord::new("b", Vec::new(), 2));
        queue.push(PendingRecord::new("a", Vec::new(), 1));
        let drained = queue.drain_sorted(10);
        assert_eq!(drained[0].id.as_str(), "a");
    }

    #[test]
    fn test_drain_limits() {
        let mut queue = PendingQueue::new();
        for index in 0..3 {
            queue.push(PendingRecord::new(format!("p{index}"), Vec::new(), 1));
        }
        assert_eq!(queue.drain_sorted(2).len(), 2);
        assert_eq!(queue.len(), 1);
    }
}
