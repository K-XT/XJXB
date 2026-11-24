#![allow(dead_code)]
//! 职责：路由装配与 404/405 的兜底。

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::to_bytes;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::any;

use crate::config::IngestConfig;
use crate::http::body::{check_declared_length, check_header_bytes};
use crate::http::dispatch::judge_meta;
use crate::http::observe::{record_accept, record_reject};
use crate::http::payload::parse_payload;
use crate::http::reply::{AcceptCode, RejectCode};
use crate::state::ServiceState;

pub(crate) struct Context {
    pub(crate) state: Arc<ServiceState>,
    pub(crate) config: IngestConfig,
    pub(crate) bound_port: u16,
}

fn reject(code: RejectCode) -> Response {
    let status = code.status().unwrap_or(500);
    let mut response = (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        code.body(&[]),
    )
        .into_response();
    if code == RejectCode::MethodNotAllowed {
        response
            .headers_mut()
            .insert(header::ALLOW, axum::http::HeaderValue::from_static("POST"));
    }
    response
}

/// 10 s 计时起点 = handler 入口（U-06），不覆盖读头阶段。
pub(crate) async fn with_timeout<F, T>(millis: u64, future: F) -> Result<T, RejectCode>
where
    F: std::future::Future<Output = T>,
{
    match tokio::time::timeout(Duration::from_millis(millis), future).await {
        Ok(value) => Ok(value),
        Err(_) => Err(RejectCode::RequestTimeout),
    }
}

/// 读体失败归因：超限 → 413；其它 → 500（不把已读片段放入已接收集合）。
pub(crate) fn classify_body_error(too_large: bool) -> RejectCode {
    if too_large {
        RejectCode::BodyTooLarge
    } else {
        RejectCode::InternalError
    }
}

pub(crate) async fn dispatch(context: Arc<Context>, request: Request) -> Response {
    let (parts, body) = request.into_parts();
    let method = parts.method.clone();
    let path = parts.uri.path().to_owned();
    let headers = parts.headers;

    let permit = match judge_meta(
        &method,
        &path,
        &headers,
        &context.state,
        &context.config,
        context.bound_port,
    ) {
        Ok(permit) => permit,
        Err(code) => {
            record_reject(&context.state, code);
            return reject(code);
        }
    };

    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok());
    if let Err(code) = check_declared_length(declared, context.config.max_body_bytes) {
        record_reject(&context.state, code);
        return reject(code);
    }
    if let Err(code) = check_header_bytes(&headers, context.config.max_header_bytes) {
        record_reject(&context.state, code);
        return reject(code);
    }

    let read = with_timeout(context.config.request_timeout_ms, async {
        match to_bytes(body, context.config.max_body_bytes).await {
            Ok(bytes) => Ok(bytes),
            Err(_) => Err(classify_body_error(true)),
        }
    })
    .await;
    let bytes = match read {
        Ok(Ok(bytes)) => bytes,
        Ok(Err(code)) | Err(code) => {
            record_reject(&context.state, code);
            return reject(code);
        }
    };

    let payload = match parse_payload(&bytes) {
        Ok(payload) => payload,
        Err(_error) => {
            record_reject(&context.state, RejectCode::InvalidPayload);
            return reject(RejectCode::InvalidPayload);
        }
    };

    context.state.put_payload(payload);
    let _ = record_accept(&context.state, bytes.len(), method.as_str());
    drop(permit);
    (
        StatusCode::ACCEPTED,
        [(header::CONTENT_TYPE, "application/json; charset=utf-8")],
        AcceptCode::Accepted.body(),
    )
        .into_response()
}

pub(crate) fn build(context: Arc<Context>) -> Router {
    Router::new()
        .route(
            "/ingest",
            any(move |request: Request| {
                let context = Arc::clone(&context);
                async move { dispatch(context, request).await }
            }),
        )
        .fallback(|| async { reject(RejectCode::MethodNotAllowed) })
}
