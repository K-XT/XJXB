#![allow(dead_code)]
//! 账本模型：十字段条目、固定顺序校验与标量类型。

use crate::envelope::IdempotencyKey;
use crate::error::StoreError;

use super::{DebitRequest, ReversalRequest};

/// 账本条目 ID。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LedgerId(u64);

impl LedgerId {
    /// 构造。
    pub fn new(value: u64) -> LedgerId {
        LedgerId(value)
    }

    /// 原始值。
    pub fn value(self) -> u64 {
        self.0
    }
}

/// 运行 ID。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RunId(u64);

impl RunId {
    /// 构造。
    pub fn new(value: u64) -> RunId {
        RunId(value)
    }

    /// 原始值。
    pub fn value(self) -> u64 {
        self.0
    }
}

/// 步骤序号。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Step(u32);

impl Step {
    /// 内部零值哨兵（仅用于"尚无步骤"）。
    pub(crate) fn zero() -> Step {
        Step(0)
    }

    /// 构造；0 非法。
    pub fn new(value: u32) -> Result<Step, StoreError> {
        if value == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "step" });
        }
        Ok(Step(value))
    }

    /// 原始值。
    pub fn value(self) -> u32 {
        self.0
    }
}

/// 积分金额（整数，类型层不存在浮点）。
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CreditAmount(u64);

impl CreditAmount {
    /// 构造；0 非法。
    pub fn new(value: u64) -> Result<CreditAmount, StoreError> {
        if value == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "amount" });
        }
        Ok(CreditAmount(value))
    }

    /// 原始值。
    pub fn value(self) -> u64 {
        self.0
    }
}

/// 账本方向。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LedgerDirection {
    /// 扣减。
    Debit,
    /// 冲正。
    Reversal,
}

/// 账本条目（10 必填 + 2 条件字段）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
    ledger_id: LedgerId,
    run_id: RunId,
    step: Step,
    tool: String,
    amount: CreditAmount,
    direction: LedgerDirection,
    balance_after: u64,
    idempotency_key: IdempotencyKey,
    occurred_at_ms: u64,
    reason: String,
    request_id: Option<String>,
    original_ledger_id: Option<LedgerId>,
}

impl LedgerEntry {
    /// 由扣减请求构造（尚未校验）。
    pub fn debit(req: &DebitRequest, ledger_id: LedgerId) -> LedgerEntry {
        LedgerEntry {
            ledger_id,
            run_id: req.run_id,
            step: req.step,
            tool: req.tool.clone(),
            amount: req.amount,
            direction: LedgerDirection::Debit,
            balance_after: 0,
            idempotency_key: req.idempotency_key.clone(),
            occurred_at_ms: req.occurred_at_ms,
            reason: req.reason.clone(),
            request_id: Some(req.request_id.clone()),
            original_ledger_id: None,
        }
    }

    /// 由冲正请求构造（尚未校验）。
    pub fn reversal(
        req: &ReversalRequest,
        ledger_id: LedgerId,
        run_id: RunId,
        step: Step,
        amount: CreditAmount,
    ) -> LedgerEntry {
        LedgerEntry {
            ledger_id,
            run_id,
            step,
            tool: String::from("reversal"),
            amount,
            direction: LedgerDirection::Reversal,
            balance_after: 0,
            idempotency_key: req.idempotency_key.clone(),
            occurred_at_ms: req.occurred_at_ms,
            reason: req.reason.clone(),
            request_id: None,
            original_ledger_id: Some(req.original_ledger_id),
        }
    }

    /// 固定顺序校验：只返回第一个缺失字段。
    pub fn validate(&self) -> Result<(), StoreError> {
        if self.ledger_id.value() == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "ledger_id" });
        }
        if self.run_id.value() == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "run_id" });
        }
        if self.step.value() == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "step" });
        }
        if self.tool.trim().is_empty() {
            return Err(StoreError::LedgerFieldMissing { field: "tool" });
        }
        if self.amount.value() == 0 {
            return Err(StoreError::LedgerFieldMissing { field: "amount" });
        }
        if self.idempotency_key.as_str().trim().is_empty() {
            return Err(StoreError::LedgerFieldMissing {
                field: "idempotency_key",
            });
        }
        if self.occurred_at_ms == 0 {
            return Err(StoreError::LedgerFieldMissing {
                field: "occurred_at_ms",
            });
        }
        if self.reason.trim().is_empty() {
            return Err(StoreError::LedgerFieldMissing { field: "reason" });
        }
        match self.direction {
            LedgerDirection::Debit => {
                if self.request_id.as_deref().unwrap_or("").trim().is_empty() {
                    return Err(StoreError::LedgerFieldMissing {
                        field: "request_id",
                    });
                }
            }
            LedgerDirection::Reversal => {
                if self.original_ledger_id.is_none() {
                    return Err(StoreError::LedgerFieldMissing {
                        field: "original_ledger_id",
                    });
                }
            }
        }
        Ok(())
    }

    /// 设置记账后余额。
    pub fn set_balance_after(&mut self, balance_after: u64) {
        self.balance_after = balance_after;
    }

    /// 条目 ID。
    pub fn ledger_id(&self) -> LedgerId {
        self.ledger_id
    }

    /// 运行 ID。
    pub fn run_id(&self) -> RunId {
        self.run_id
    }

    /// 步骤。
    pub fn step(&self) -> Step {
        self.step
    }

    /// 方向。
    pub fn direction(&self) -> LedgerDirection {
        self.direction
    }

    /// 金额。
    pub fn amount(&self) -> CreditAmount {
        self.amount
    }

    /// 记账后余额。
    pub fn balance_after(&self) -> u64 {
        self.balance_after
    }

    /// 幂等键。
    pub fn idempotency_key(&self) -> &IdempotencyKey {
        &self.idempotency_key
    }

    /// 请求关联 ID。
    pub fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    /// 原始条目 ID（仅冲正）。
    pub fn original_ledger_id(&self) -> Option<LedgerId> {
        self.original_ledger_id
    }
}
