#![allow(dead_code)]
//! 职责：状态机、计数数组、准入闸与载荷驻留位（容量 1）。

use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::token::TokenSlot;

/// 拒绝码槽位数；索引即码，码表由 http 层提供。
pub(crate) const REJECT_SLOTS: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    Starting = 0,
    Ready = 1,
    Stopped = 2,
}

/// 最近一次成功投递的载荷。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Payload {
    pub(crate) url: String,
    pub(crate) html: String,
}

pub(crate) struct ServiceState {
    phase: AtomicU8,
    ready_events: AtomicU64,
    pub(crate) received_count: AtomicU64,
    rejected: [AtomicU64; REJECT_SLOTS],
    admission: Arc<Semaphore>,
    payload: Mutex<Option<Payload>>,
    pub(crate) token: TokenSlot,
}

impl ServiceState {
    pub(crate) fn new(max_concurrency: usize, token: TokenSlot) -> Self {
        Self {
            phase: AtomicU8::new(Phase::Starting as u8),
            ready_events: AtomicU64::new(0),
            received_count: AtomicU64::new(0),
            rejected: std::array::from_fn(|_| AtomicU64::new(0)),
            admission: Arc::new(Semaphore::new(max_concurrency)),
            payload: Mutex::new(None),
            token,
        }
    }

    pub(crate) fn phase(&self) -> Phase {
        match self.phase.load(Ordering::SeqCst) {
            1 => Phase::Ready,
            2 => Phase::Stopped,
            _ => Phase::Starting,
        }
    }

    /// `Starting → Ready` 恰一次；返回本次是否迁移成功。
    pub(crate) fn transition_to_ready(&self) -> bool {
        if self
            .phase
            .compare_exchange(
                Phase::Starting as u8,
                Phase::Ready as u8,
                Ordering::SeqCst,
                Ordering::SeqCst,
            )
            .is_ok()
        {
            self.ready_events.fetch_add(1, Ordering::SeqCst);
            true
        } else {
            false
        }
    }

    pub(crate) fn stop(&self) {
        self.phase.store(Phase::Stopped as u8, Ordering::SeqCst);
    }

    pub(crate) fn ready_events(&self) -> u64 {
        self.ready_events.load(Ordering::SeqCst)
    }

    pub(crate) fn received_count(&self) -> u64 {
        self.received_count.load(Ordering::SeqCst)
    }

    /// 不排队：拿不到许可立即返回 `None`。
    pub(crate) fn try_admit(&self) -> Option<OwnedSemaphorePermit> {
        self.admission.clone().try_acquire_owned().ok()
    }

    pub(crate) fn record_reject(&self, index: usize) {
        if let Some(slot) = self.rejected.get(index) {
            slot.fetch_add(1, Ordering::SeqCst);
        }
    }

    pub(crate) fn reject_count(&self, index: usize) -> u64 {
        self.rejected
            .get(index)
            .map_or(0, |slot| slot.load(Ordering::SeqCst))
    }

    /// 容量 1：新载荷替换旧载荷，计数只增不减。
    pub(crate) fn put_payload(&self, payload: Payload) {
        let mut slot = self
            .payload
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *slot = Some(payload);
        self.received_count.fetch_add(1, Ordering::SeqCst);
    }

    pub(crate) fn take_payload(&self) -> Option<Payload> {
        self.payload
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token::SecretToken;

    fn state() -> ServiceState {
        ServiceState::new(1, TokenSlot::new(SecretToken::from_value("test-token")))
    }

    #[test]
    fn si_state_ready_events_once() {
        let state = state();
        assert_eq!(state.phase(), Phase::Starting);
        assert!(state.transition_to_ready());
        assert!(!state.transition_to_ready());
        assert_eq!(state.ready_events(), 1);
        assert_eq!(state.phase(), Phase::Ready);

        state.stop();
        assert_eq!(state.phase(), Phase::Stopped);
        assert!(!state.transition_to_ready());
        assert_eq!(state.ready_events(), 1);
    }

    #[test]
    fn si_state_reject_counter_index() {
        let state = state();
        for index in 0..REJECT_SLOTS {
            assert_eq!(state.reject_count(index), 0);
            state.record_reject(index);
            assert_eq!(state.reject_count(index), 1);
        }
    }

    #[test]
    fn si_state_payload_slot_capacity_1() {
        let state = state();
        state.put_payload(Payload {
            url: "u1".to_owned(),
            html: "h1".to_owned(),
        });
        state.put_payload(Payload {
            url: "u2".to_owned(),
            html: "h2".to_owned(),
        });
        assert_eq!(
            state.take_payload(),
            Some(Payload {
                url: "u2".to_owned(),
                html: "h2".to_owned(),
            })
        );
        assert_eq!(state.take_payload(), None);
        assert_eq!(state.received_count(), 2);
    }
}
