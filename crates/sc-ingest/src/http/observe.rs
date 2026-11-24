#![allow(dead_code)]
//! 职责：观测计数，不写日志宏。

use std::sync::atomic::Ordering;

use crate::http::reply::{AcceptCode, REJECT_ALL, RejectCode};
use crate::state::ServiceState;

/// 阶段标签（10 类 + startup）。
pub(crate) fn stage(code: RejectCode) -> &'static str {
    match code {
        RejectCode::NotReady | RejectCode::ShuttingDown => "readiness",
        RejectCode::MethodNotAllowed => "method",
        RejectCode::HeaderAmbiguous => "header",
        RejectCode::HostRejected => "host",
        RejectCode::TokenMissing | RejectCode::TokenInvalid => "token",
        RejectCode::OriginRejected | RejectCode::OriginMissing => "origin",
        RejectCode::ContentTypeUnsupported => "content_type",
        RejectCode::HeadersTooLarge
        | RejectCode::BodyTooLarge
        | RejectCode::RequestTimeout
        | RejectCode::TooManyRequests => "limit",
        RejectCode::InvalidPayload => "payload",
        RejectCode::InternalError => "internal",
        RejectCode::ConfigInvalid
        | RejectCode::BindFailed
        | RejectCode::HandoffFailed
        | RejectCode::AlreadyStarted => "startup",
    }
}

pub(crate) fn record_reject(state: &ServiceState, code: RejectCode) {
    if let Some(index) = REJECT_ALL.iter().position(|item| *item == code) {
        state.record_reject(index);
    }
}

/// 计数 +1 并返回单行事件（≤200 字符，不含 token/URL 全文/正文）。
pub(crate) fn record_accept(state: &ServiceState, bytes: usize, method: &str) -> String {
    state.received_count.fetch_add(1, Ordering::SeqCst);
    format!(
        "event=accept stage=receive code={} bytes={bytes} method={method}",
        AcceptCode::Accepted.code()
    )
}

pub(crate) fn reject_event(code: RejectCode, bytes: usize) -> String {
    format!(
        "event=reject stage={} code={} bytes={bytes}",
        stage(code),
        code.code()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::ServiceState;
    use crate::token::{SecretToken, TokenSlot};

    fn state() -> ServiceState {
        ServiceState::new(1, TokenSlot::new(SecretToken::from_value("t")))
    }

    #[test]
    fn si_observe_reject_stage_map() {
        let state = state();
        let codes = [
            RejectCode::HostRejected,
            RejectCode::TokenMissing,
            RejectCode::OriginRejected,
            RejectCode::ContentTypeUnsupported,
            RejectCode::BodyTooLarge,
            RejectCode::InvalidPayload,
            RejectCode::InternalError,
        ];
        for code in codes {
            record_reject(&state, code);
        }
        let total: u64 = (0..REJECT_ALL.len())
            .map(|index| state.reject_count(index))
            .sum();
        assert_eq!(total, 7);
        let allowed = [
            "readiness",
            "method",
            "header",
            "host",
            "token",
            "origin",
            "content_type",
            "limit",
            "payload",
            "internal",
        ];
        for code in codes {
            assert!(allowed.contains(&stage(code)));
            assert!(reject_event(code, 0).contains(code.code()));
        }
    }

    #[test]
    fn si_observe_accept_event() {
        let state = state();
        let event = record_accept(&state, 42, "POST");
        assert_eq!(state.received_count(), 1);
        assert!(event.len() <= 200);
        let fields: Vec<&str> = event
            .split(' ')
            .filter_map(|part| part.split_once('=').map(|(key, _)| key))
            .collect();
        assert!(
            fields
                .iter()
                .all(|key| ["event", "stage", "code", "bytes", "method"].contains(key))
        );
    }

    #[test]
    fn si_observe_no_log_macros() {
        let needles = [
            format!("{}ln!", "print"),
            format!("{}ln!", "eprint"),
            format!("{}::", "tracing"),
            format!("{}::", "log"),
        ];
        for source in [include_str!("observe.rs"), include_str!("reply.rs")] {
            for needle in &needles {
                assert_eq!(source.matches(needle.as_str()).count(), 0, "{needle}");
            }
        }
    }
}
