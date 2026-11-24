#![allow(dead_code)]
//! 职责：判定链的唯一实现与阶段短路。

use axum::http::{HeaderMap, Method, header};
use tokio::sync::OwnedSemaphorePermit;

use crate::config::IngestConfig;
use crate::http::guard;
use crate::http::reply::RejectCode;
use crate::state::{Phase, ServiceState};
use crate::token::Verdict;

const TOKEN_HEADER: &str = "x-ingest-token";

/// 阶段 0–5：不读体；返回准入许可，调用方在响应写出后释放。
/// 计时起点由 handler 入口负责（U-06）。
/// 阶段 2.5 不消耗 token（U-08）。
pub(crate) fn judge_meta(
    method: &Method,
    path: &str,
    headers: &HeaderMap,
    state: &ServiceState,
    config: &IngestConfig,
    bound_port: u16,
) -> Result<OwnedSemaphorePermit, RejectCode> {
    match state.phase() {
        Phase::Ready => {}
        Phase::Starting => return Err(RejectCode::NotReady),
        Phase::Stopped => return Err(RejectCode::ShuttingDown),
    }

    let method_allowed = *method == Method::POST;
    let path_allowed = path == "/ingest";
    if !method_allowed || !path_allowed {
        return Err(RejectCode::MethodNotAllowed);
    }

    if let Err((code, _field)) = guard::scan_duplicates(headers) {
        return Err(code);
    }

    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    guard::check_host(host, bound_port)?;

    let permit = state.try_admit().ok_or(RejectCode::TooManyRequests)?;

    let token = headers
        .get(TOKEN_HEADER)
        .and_then(|value| value.to_str().ok());
    let Some(token) = token else {
        return Err(RejectCode::TokenMissing);
    };
    if state.token.verify_and_consume(token) != Verdict::Accepted {
        return Err(RejectCode::TokenInvalid);
    }

    let origin = headers
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());
    guard::check_origin(
        origin,
        &config.origin_allowlist,
        config.allow_missing_origin,
    )?;

    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok());
    guard::check_content_type(content_type)?;

    Ok(permit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;
    use std::sync::Arc;

    use crate::token::{SecretToken, TokenSlot};

    fn state(phase: Phase) -> Arc<ServiceState> {
        let state = ServiceState::new(1, TokenSlot::new(SecretToken::from_value("candidate-43")));
        if phase == Phase::Ready {
            state.transition_to_ready();
        }
        if phase == Phase::Stopped {
            state.stop();
        }
        Arc::new(state)
    }

    fn config() -> IngestConfig {
        IngestConfig {
            origin_allowlist: vec!["chrome-extension://abc".to_owned()],
            ..IngestConfig::default()
        }
    }

    fn headers(token: &str, origin: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("127.0.0.1:51234"));
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_str(origin).unwrap_or(HeaderValue::from_static("")),
        );
        headers.insert(
            header::HeaderName::from_static(TOKEN_HEADER),
            HeaderValue::from_str(token).unwrap_or(HeaderValue::from_static("")),
        );
        headers
    }

    #[test]
    fn si_origin_order_shortcircuit_unit() {
        let state = state(Phase::Ready);
        let config = config();
        let base = headers("candidate-43", "chrome-extension://abc");

        let mut bad_all = base.clone();
        bad_all.insert(header::HOST, HeaderValue::from_static("evil.example:51234"));
        bad_all.insert(
            header::HeaderName::from_static(TOKEN_HEADER),
            HeaderValue::from_static("wrong"),
        );
        bad_all.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://example.com"),
        );
        for _ in 0..100 {
            assert_eq!(
                judge_meta(&Method::POST, "/ingest", &bad_all, &state, &config, 51234).map(drop),
                Err(RejectCode::HostRejected)
            );
        }

        let mut token_bad = base;
        token_bad.insert(
            header::HeaderName::from_static(TOKEN_HEADER),
            HeaderValue::from_static("wrong"),
        );
        token_bad.insert(
            header::ORIGIN,
            HeaderValue::from_static("https://example.com"),
        );
        assert_eq!(
            judge_meta(&Method::POST, "/ingest", &token_bad, &state, &config, 51234).map(drop),
            Err(RejectCode::TokenInvalid)
        );
    }

    #[test]
    fn si_limit_concurrency_429_unit() {
        let state = state(Phase::Ready);
        let config = config();
        let headers = headers("candidate-43", "chrome-extension://abc");
        let held = state.try_admit();
        assert!(held.is_some());
        assert_eq!(
            judge_meta(&Method::POST, "/ingest", &headers, &state, &config, 51234).map(drop),
            Err(RejectCode::TooManyRequests)
        );
        drop(held);
        assert!(judge_meta(&Method::POST, "/ingest", &headers, &state, &config, 51234).is_ok());
    }

    #[test]
    fn si_lifecycle_starting_503_unit() {
        let state = state(Phase::Starting);
        let config = config();
        let headers = headers("candidate-43", "chrome-extension://abc");
        assert_eq!(
            judge_meta(&Method::POST, "/ingest", &headers, &state, &config, 51234).map(drop),
            Err(RejectCode::NotReady)
        );
    }

    #[test]
    fn si_limit_timeout_unit() {
        let runtime = match tokio::runtime::Runtime::new() {
            Ok(runtime) => runtime,
            Err(_) => panic!("runtime"),
        };
        let start = std::time::Instant::now();
        let outcome = runtime.block_on(crate::http::router::with_timeout(100, async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            1
        }));
        assert_eq!(outcome, Err(RejectCode::RequestTimeout));
        assert!(start.elapsed().as_millis() <= 600);
    }

    #[test]
    fn si_map_internal_500_unit() {
        assert_eq!(
            crate::http::router::classify_body_error(false),
            RejectCode::InternalError
        );
        assert_eq!(RejectCode::InternalError.status(), Some(500));
        assert_ne!(
            crate::http::router::classify_body_error(true),
            RejectCode::InternalError
        );
    }
}
