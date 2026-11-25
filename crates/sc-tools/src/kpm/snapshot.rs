use std::sync::Arc;
use std::sync::atomic::Ordering;

use super::rules;
use super::types::{UndoHandle, UndoOutcome, UndoResult};
use crate::{ToolError, ToolErrorSource};

pub fn kp_undo(handle: &UndoHandle) -> UndoOutcome {
    if handle
        .consumed
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        UndoOutcome::Ok(UndoResult {
            snapshot: Arc::clone(&handle.snapshot),
        })
    } else {
        UndoOutcome::Err(ToolError {
            code: rules::KPM_UNDO_EXHAUSTED,
            source: ToolErrorSource::Tool,
            detail: None,
            field: None,
            limit: None,
        })
    }
}
