#![allow(dead_code)]
//! 职责：拒绝码封闭映射与错误体序列化。

use crate::state::REJECT_SLOTS;

/// 20 条拒绝码：16 个 HTTP + 4 个启动。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RejectCode {
    NotReady,
    ShuttingDown,
    MethodNotAllowed,
    HeaderAmbiguous,
    HostRejected,
    TokenMissing,
    TokenInvalid,
    OriginRejected,
    OriginMissing,
    ContentTypeUnsupported,
    HeadersTooLarge,
    BodyTooLarge,
    RequestTimeout,
    TooManyRequests,
    InvalidPayload,
    InternalError,
    ConfigInvalid,
    BindFailed,
    HandoffFailed,
    AlreadyStarted,
}

/// 索引即码；与 `state::REJECT_SLOTS` 等长。
pub(crate) const REJECT_ALL: [RejectCode; REJECT_SLOTS] = [
    RejectCode::NotReady,
    RejectCode::ShuttingDown,
    RejectCode::MethodNotAllowed,
    RejectCode::HeaderAmbiguous,
    RejectCode::HostRejected,
    RejectCode::TokenMissing,
    RejectCode::TokenInvalid,
    RejectCode::OriginRejected,
    RejectCode::OriginMissing,
    RejectCode::ContentTypeUnsupported,
    RejectCode::HeadersTooLarge,
    RejectCode::BodyTooLarge,
    RejectCode::RequestTimeout,
    RejectCode::TooManyRequests,
    RejectCode::InvalidPayload,
    RejectCode::InternalError,
    RejectCode::ConfigInvalid,
    RejectCode::BindFailed,
    RejectCode::HandoffFailed,
    RejectCode::AlreadyStarted,
];

impl RejectCode {
    pub(crate) fn code(self) -> &'static str {
        match self {
            Self::NotReady => "ingest.not_ready",
            Self::ShuttingDown => "ingest.shutting_down",
            Self::MethodNotAllowed => "ingest.method_not_allowed",
            Self::HeaderAmbiguous => "ingest.header_ambiguous",
            Self::HostRejected => "ingest.host_rejected",
            Self::TokenMissing => "ingest.token_missing",
            Self::TokenInvalid => "ingest.token_invalid",
            Self::OriginRejected => "ingest.origin_rejected",
            Self::OriginMissing => "ingest.origin_missing",
            Self::ContentTypeUnsupported => "ingest.content_type_unsupported",
            Self::HeadersTooLarge => "ingest.headers_too_large",
            Self::BodyTooLarge => "ingest.body_too_large",
            Self::RequestTimeout => "ingest.request_timeout",
            Self::TooManyRequests => "ingest.too_many_requests",
            Self::InvalidPayload => "ingest.invalid_payload",
            Self::InternalError => "ingest.internal_error",
            Self::ConfigInvalid => "ingest.config_invalid",
            Self::BindFailed => "ingest.bind_failed",
            Self::HandoffFailed => "ingest.handoff_failed",
            Self::AlreadyStarted => "ingest.already_started",
        }
    }

    /// 启动码无 HTTP 状态。
    pub(crate) fn status(self) -> Option<u16> {
        match self {
            Self::NotReady | Self::ShuttingDown => Some(503),
            Self::MethodNotAllowed => Some(405),
            Self::HeaderAmbiguous => Some(400),
            Self::HostRejected | Self::OriginRejected | Self::OriginMissing => Some(403),
            Self::TokenMissing | Self::TokenInvalid => Some(401),
            Self::ContentTypeUnsupported => Some(415),
            Self::HeadersTooLarge => Some(431),
            Self::BodyTooLarge => Some(413),
            Self::RequestTimeout => Some(408),
            Self::TooManyRequests => Some(429),
            Self::InvalidPayload => Some(400),
            Self::InternalError => Some(500),
            Self::ConfigInvalid | Self::BindFailed | Self::HandoffFailed | Self::AlreadyStarted => {
                None
            }
        }
    }

    pub(crate) fn body(self, detail: &[(&str, &str)]) -> String {
        let mut body = format!(
            "{{\"code\":\"{}\",\"message\":\"request rejected\"",
            self.code()
        );
        if !detail.is_empty() {
            let pairs: Vec<String> = detail
                .iter()
                .map(|(key, value)| format!("\"{key}\":\"{value}\""))
                .collect();
            body.push_str(",\"detail\":{");
            body.push_str(&pairs.join(","));
            body.push('}');
        }
        body.push('}');
        body
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AcceptCode {
    Accepted,
}

impl AcceptCode {
    pub(crate) fn code(self) -> &'static str {
        "ingest.accepted"
    }

    pub(crate) fn status(self) -> u16 {
        202
    }

    pub(crate) fn body(self) -> String {
        "{\"code\":\"ingest.accepted\",\"message\":\"accepted\"}".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn si_map_code_table_closed() {
        assert_eq!(REJECT_ALL.len(), REJECT_SLOTS);
        let codes: Vec<&str> = REJECT_ALL.iter().map(|code| code.code()).collect();
        assert_eq!(
            codes.iter().collect::<std::collections::HashSet<_>>().len(),
            20
        );
        assert!(codes.iter().all(|code| code.starts_with("ingest.")));
    }

    #[test]
    fn si_map_error_body_shape() {
        for code in [
            RejectCode::HostRejected,
            RejectCode::TokenMissing,
            RejectCode::OriginRejected,
            RejectCode::ContentTypeUnsupported,
            RejectCode::BodyTooLarge,
            RejectCode::InvalidPayload,
            RejectCode::InternalError,
        ] {
            let body = code.body(&[("stage", "host"), ("field", "origin"), ("limit", "5")]);
            assert!(body.starts_with('{') && body.ends_with('}'));
            assert!(body.contains("\"code\""));
            assert!(body.contains("\"message\""));
            assert!(body.contains("\"detail\""));
            assert!(body.contains("\"stage\""));
            assert!(!body.contains("html"));
            assert!(body.len() < 200);
        }
    }

    #[test]
    fn si_map_startup_codes_no_http() {
        for code in [
            RejectCode::ConfigInvalid,
            RejectCode::BindFailed,
            RejectCode::HandoffFailed,
            RejectCode::AlreadyStarted,
        ] {
            assert_eq!(code.status(), None);
        }
        for code in &REJECT_ALL[..16] {
            assert!(code.status().is_some());
        }
    }

    #[test]
    fn si_map_accept_separate() {
        let accepted = AcceptCode::Accepted;
        assert_eq!(accepted.status(), 202);
        assert_eq!(accepted.code(), "ingest.accepted");
        assert!(!REJECT_ALL.iter().any(|code| code.code() == accepted.code()));
        assert!(accepted.body().contains("ingest.accepted"));
    }
}
