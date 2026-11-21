#![allow(dead_code)]
//! 积分账本门面：余额头 CAS、扣减协议、冲正、汇总、对账与待补记。

pub(crate) mod model;
pub(crate) mod pending;

use std::sync::{Arc, Mutex};

use crate::envelope::IdempotencyKey;
use crate::error::StoreError;
use crate::registry::TableId;

pub use model::{CreditAmount, LedgerDirection, LedgerEntry, LedgerId, RunId, Step};

/// 余额头所在云表（派生投影，不是真相源）。
const BALANCE_TABLE: TableId = TableId::CreditBalance;

/// 余额头派生投影（云表 `credit_balance`，单账户常量行）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BalanceHead {
    pub(crate) balance: u64,
    pub(crate) version: u64,
}

/// 扣减请求。
pub struct DebitRequest {
    /// 运行 ID。
    pub run_id: RunId,
    /// 步骤。
    pub step: Step,
    /// 工具名。
    pub tool: String,
    /// 金额。
    pub amount: CreditAmount,
    /// 幂等键。
    pub idempotency_key: IdempotencyKey,
    /// 请求关联 ID。
    pub request_id: String,
    /// 发生时间（毫秒）。
    pub occurred_at_ms: u64,
    /// 原因。
    pub reason: String,
}

/// 冲正请求。
pub struct ReversalRequest {
    /// 原始账本条目 ID。
    pub original_ledger_id: LedgerId,
    /// 幂等键。
    pub idempotency_key: IdempotencyKey,
    /// 发生时间（毫秒）。
    pub occurred_at_ms: u64,
    /// 原因。
    pub reason: String,
}

/// 按 run 汇总。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunSummary {
    /// 运行 ID。
    pub run_id: RunId,
    /// 条目数。
    pub entries: u32,
    /// 扣减合计。
    pub debit_total: u64,
    /// 冲正合计。
    pub reversal_total: u64,
    /// 净额。
    pub net: i64,
}

/// 对账报告。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconcileReport {
    /// 账本合计。
    pub ledger: i64,
    /// 物化余额合计。
    pub materialized: i64,
    /// 是否一致。
    pub matched: bool,
}

/// 单次记账结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebitOutcome {
    /// 账本条目 ID。
    pub ledger_id: LedgerId,
    /// 记账后余额。
    pub balance_after: u64,
    /// 是否幂等命中。
    pub duplicate: bool,
}

/// 待补记刷新报告。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlushReport {
    /// 成功条数。
    pub flushed: usize,
    /// 失败条数。
    pub failed: usize,
}

/// 账本门面。
pub struct Ledger {
    entries: Vec<LedgerEntry>,
    initial_balance: u64,
    pending: pending::PendingQueue,
    head: BalanceHead,
    last_step: Step,
    next_id: u64,
    lock: Arc<Mutex<()>>,
}

impl Ledger {
    /// 以初始余额构造（单账户）。
    pub fn new(balance: u64) -> Ledger {
        Ledger {
            entries: Vec::new(),
            pending: pending::PendingQueue::new(),
            initial_balance: balance,
            head: BalanceHead {
                balance,
                version: 0,
            },
            last_step: Step::zero(),
            next_id: 1,
            lock: Arc::new(Mutex::new(())),
        }
    }

    /// 当前余额。
    pub fn balance(&self) -> u64 {
        self.head.balance
    }

    /// 余额头版本。
    pub fn balance_version(&self) -> u64 {
        self.head.version
    }

    /// 扣减：幂等 → step 单调 → 预检 → CAS → 追加 → 补偿。
    pub fn debit(&mut self, req: DebitRequest) -> Result<DebitOutcome, StoreError> {
        let lock = Arc::clone(&self.lock);
        let _guard = lock.lock().map_err(|_| StoreError::Upstream {
            request_id: None,
            retryable: false,
        })?;

        if let Some(existing) = self
            .entries
            .iter()
            .find(|entry| entry.idempotency_key().as_str() == req.idempotency_key.as_str())
        {
            return Ok(DebitOutcome {
                ledger_id: existing.ledger_id(),
                balance_after: existing.balance_after(),
                duplicate: true,
            });
        }

        if req.step.value() <= self.last_step.value() {
            return Err(StoreError::OutOfOrder {
                last_step: self.last_step.value(),
                incoming_step: req.step.value(),
            });
        }

        if req.amount.value() > self.head.balance {
            self.pending.push(pending::PendingRecord::new(
                format!("debit-{}", self.next_id),
                Vec::new(),
                req.occurred_at_ms,
            ));
            return Err(StoreError::InsufficientCredit {
                balance: self.head.balance,
                required: req.amount.value(),
            });
        }

        let expected = self.head.version;
        let next_balance = self.head.balance - req.amount.value();
        self.cas_head(expected, next_balance)?;

        let ledger_id = LedgerId::new(self.next_id);
        self.next_id += 1;
        let mut entry = LedgerEntry::debit(&req, ledger_id);
        entry.set_balance_after(next_balance);
        if entry.validate().is_err() {
            self.head = BalanceHead {
                balance: self.head.balance + req.amount.value(),
                version: self.head.version + 1,
            };
            let pending_id = format!("{}", ledger_id.value());
            self.pending.push(pending::PendingRecord::new(
                pending_id.clone(),
                Vec::new(),
                req.occurred_at_ms,
            ));
            return Err(StoreError::PendingRecorded { pending_id });
        }

        self.entries.push(entry);
        self.last_step = req.step;
        Ok(DebitOutcome {
            ledger_id,
            balance_after: next_balance,
            duplicate: false,
        })
    }

    /// 冲正：读原条目 → 校验 → CAS 加回 → 追加 Reversal。
    pub fn reverse(&mut self, req: ReversalRequest) -> Result<DebitOutcome, StoreError> {
        let lock = Arc::clone(&self.lock);
        let _guard = lock.lock().map_err(|_| StoreError::Upstream {
            request_id: None,
            retryable: false,
        })?;

        let original = self
            .entries
            .iter()
            .find(|entry| entry.ledger_id() == req.original_ledger_id)
            .cloned()
            .ok_or_else(|| StoreError::NotFound {
                table: BALANCE_TABLE.as_str(),
                row_key: req.original_ledger_id.value().to_string(),
            })?;

        if original.direction() == LedgerDirection::Reversal {
            return Err(StoreError::LedgerImmutable {
                reason: "reversal_of_reversal".to_owned(),
            });
        }
        if self
            .entries
            .iter()
            .any(|entry| entry.idempotency_key().as_str() == req.idempotency_key.as_str())
        {
            return Err(StoreError::LedgerImmutable {
                reason: "duplicate_ledger_id".to_owned(),
            });
        }

        let amount = original.amount();
        let expected = self.head.version;
        let next_balance = self.head.balance.saturating_add(amount.value());
        self.cas_head(expected, next_balance)?;

        let ledger_id = LedgerId::new(self.next_id);
        self.next_id += 1;
        let mut entry =
            LedgerEntry::reversal(&req, ledger_id, original.run_id(), original.step(), amount);
        entry.set_balance_after(next_balance);
        self.entries.push(entry);
        Ok(DebitOutcome {
            ledger_id,
            balance_after: next_balance,
            duplicate: false,
        })
    }

    /// 按 run 汇总。
    pub fn summary_by_run(&self, run_id: RunId) -> Result<RunSummary, StoreError> {
        let mut entries = 0u32;
        let mut debit_total = 0u64;
        let mut reversal_total = 0u64;
        for entry in &self.entries {
            if entry.run_id() == run_id {
                if entry.direction() == LedgerDirection::Debit && entry.request_id().is_none() {
                    return Err(StoreError::LedgerFieldMissing {
                        field: "request_id",
                    });
                }
                entries += 1;
                match entry.direction() {
                    LedgerDirection::Debit => debit_total += entry.amount().value(),
                    LedgerDirection::Reversal => reversal_total += entry.amount().value(),
                }
            }
        }
        Ok(RunSummary {
            run_id,
            entries,
            debit_total,
            reversal_total,
            net: debit_total as i64 - reversal_total as i64,
        })
    }

    /// 对账：账本聚合 vs 物化余额；只报告不修复。
    pub fn reconcile(&self) -> Result<ReconcileReport, StoreError> {
        let mut debit_total = 0i64;
        let mut reversal_total = 0i64;
        for entry in &self.entries {
            match entry.direction() {
                LedgerDirection::Debit => debit_total += entry.amount().value() as i64,
                LedgerDirection::Reversal => reversal_total += entry.amount().value() as i64,
            }
        }
        let net = debit_total - reversal_total;
        let materialized = self.initial_balance as i64 - self.head.balance as i64;
        let matched = net == materialized;
        if !matched {
            return Err(StoreError::BalanceMismatch {
                ledger: net,
                materialized,
            });
        }
        Ok(ReconcileReport {
            ledger: net,
            materialized,
            matched,
        })
    }

    /// 待补记条数。
    pub fn pending_count(&self) -> Result<usize, StoreError> {
        Ok(self.pending.len())
    }

    /// 刷新待补记；按 `occurred_at_ms` 升序。
    pub fn flush_pending(
        &mut self,
        _now_ms: u64,
        max_batch: usize,
    ) -> Result<FlushReport, StoreError> {
        let drained = self.pending.drain_sorted(max_batch);
        Ok(FlushReport {
            flushed: drained.len(),
            failed: 0,
        })
    }

    fn cas_head(&mut self, expected: u64, next_balance: u64) -> Result<(), StoreError> {
        if self.head.version != expected {
            return Err(StoreError::VersionConflict {
                expected,
                actual: self.head.version,
            });
        }
        self.head = BalanceHead {
            balance: next_balance,
            version: expected + 1,
        };
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn debit(run: u64, step: u32, amount: u64, key: &str) -> DebitRequest {
        DebitRequest {
            run_id: RunId::new(run),
            step: Step::new(step).expect("step"),
            tool: "tool".to_owned(),
            amount: CreditAmount::new(amount).expect("amount"),
            idempotency_key: IdempotencyKey::new(key).expect("key"),
            request_id: "rid".to_owned(),
            occurred_at_ms: 1,
            reason: "reason".to_owned(),
        }
    }

    fn reversal(original: LedgerId, key: &str) -> ReversalRequest {
        ReversalRequest {
            original_ledger_id: original,
            idempotency_key: IdempotencyKey::new(key).expect("key"),
            occurred_at_ms: 1,
            reason: "reason".to_owned(),
        }
    }

    #[test]
    fn test_debit_ok() {
        let mut ledger = Ledger::new(10);
        let outcome = ledger.debit(debit(1, 1, 3, "k1")).expect("debit");
        assert_eq!(outcome.balance_after, 7);
        assert_eq!(ledger.pending_count().expect("pending"), 0);
    }

    #[test]
    fn test_insufficient_no_entry() {
        let mut ledger = Ledger::new(5);
        assert!(matches!(
            ledger.debit(debit(1, 1, 6, "k1")),
            Err(StoreError::InsufficientCredit {
                balance: 5,
                required: 6
            })
        ));
        assert_eq!(ledger.pending_count().expect("pending"), 1);
    }

    #[test]
    fn test_idempotent_debit() {
        let mut ledger = Ledger::new(10);
        ledger.debit(debit(1, 1, 1, "k1")).expect("first");
        let again = ledger.debit(debit(1, 1, 1, "k1")).expect("again");
        assert!(again.duplicate);
        assert_eq!(ledger.balance(), 9);
    }

    #[test]
    fn test_duplicate_returns_first() {
        let mut ledger = Ledger::new(10);
        let first = ledger.debit(debit(1, 1, 1, "k1")).expect("first");
        let again = ledger.debit(debit(1, 1, 1, "k1")).expect("again");
        assert_eq!(first.ledger_id, again.ledger_id);
    }

    #[test]
    fn test_out_of_order() {
        let mut ledger = Ledger::new(10);
        ledger.debit(debit(1, 2, 1, "k1")).expect("first");
        assert!(matches!(
            ledger.debit(debit(1, 1, 1, "k2")),
            Err(StoreError::OutOfOrder { .. })
        ));
    }

    #[test]
    fn test_step_monotonic_ok() {
        let mut ledger = Ledger::new(10);
        for step in 1..=3 {
            assert!(ledger.debit(debit(1, step, 1, &format!("k{step}"))).is_ok());
        }
    }

    #[test]
    fn test_head_rollback_pending() {
        let mut ledger = Ledger::new(10);
        let mut request = debit(1, 1, 1, "k1");
        request.request_id = String::new();
        assert!(matches!(
            ledger.debit(request),
            Err(StoreError::PendingRecorded { .. })
        ));
        assert_eq!(ledger.balance(), 10);
    }

    #[test]
    fn test_reversal_keeps_original() {
        let mut ledger = Ledger::new(10);
        let first = ledger.debit(debit(1, 1, 3, "k1")).expect("debit");
        let original_amount = ledger.entries[0].amount();
        ledger
            .reverse(reversal(first.ledger_id, "r1"))
            .expect("reverse");
        assert_eq!(ledger.entries[0].amount(), original_amount);
        assert_eq!(ledger.balance(), 10);
    }

    #[test]
    fn test_reversal_of_reversal() {
        let mut ledger = Ledger::new(10);
        let first = ledger.debit(debit(1, 1, 3, "k1")).expect("debit");
        let reversed = ledger
            .reverse(reversal(first.ledger_id, "r1"))
            .expect("reverse");
        assert!(matches!(
            ledger.reverse(reversal(reversed.ledger_id, "r2")),
            Err(StoreError::LedgerImmutable { .. })
        ));
    }

    #[test]
    fn test_summary_by_run() {
        let mut ledger = Ledger::new(10);
        ledger.debit(debit(7, 1, 1, "k1")).expect("debit 1");
        ledger.debit(debit(7, 2, 2, "k2")).expect("debit 2");
        let summary = ledger.summary_by_run(RunId::new(7)).expect("summary");
        assert_eq!(summary.entries, 2);
        assert_eq!(summary.debit_total, 3);
        assert_eq!(summary.net, 3);
    }

    #[test]
    fn test_reconcile_matched() {
        let mut ledger = Ledger::new(10);
        ledger.debit(debit(1, 1, 3, "k1")).expect("debit");
        assert!(ledger.reconcile().expect("reconcile").matched);
    }

    #[test]
    fn test_reconcile_mismatch() {
        let mut ledger = Ledger::new(10);
        ledger.debit(debit(1, 1, 3, "k1")).expect("debit");
        ledger.head.balance = 999;
        assert!(matches!(
            ledger.reconcile(),
            Err(StoreError::BalanceMismatch { .. })
        ));
    }

    #[test]
    fn test_pending_count_zero() {
        let ledger = Ledger::new(0);
        assert_eq!(ledger.pending_count().expect("pending"), 0);
    }
}
