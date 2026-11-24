#![allow(dead_code)]
//! 职责：请求体限额、超时与失败归因。

use axum::http::HeaderMap;

use crate::http::reply::RejectCode;

/// 默认 5 MiB（与 spec §7.2 一致）。
pub(crate) const DEFAULT_MAX_BODY_BYTES: usize = 5_242_880;

/// 默认 16 KiB。
pub(crate) const DEFAULT_MAX_HEADER_BYTES: usize = 16_384;

/// L0：`Content-Length` 超限即 413，不读体。
pub(crate) fn check_declared_length(value: Option<&str>, limit: usize) -> Result<(), RejectCode> {
    let Some(value) = value else {
        return Ok(());
    };
    let Ok(declared) = value.trim().parse::<usize>() else {
        return Ok(());
    };
    if declared > limit {
        Err(RejectCode::BodyTooLarge)
    } else {
        Ok(())
    }
}

/// L4：头部逻辑字节 = Σ(name + value + 4)。
pub(crate) fn header_bytes(headers: &HeaderMap) -> usize {
    headers
        .iter()
        .map(|(name, value)| name.as_str().len() + value.as_bytes().len() + 4)
        .sum()
}

pub(crate) fn check_header_bytes(headers: &HeaderMap, limit: usize) -> Result<(), RejectCode> {
    if header_bytes(headers) > limit {
        Err(RejectCode::HeadersTooLarge)
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::{HeaderName, HeaderValue};

    #[test]
    fn si_limit_body_declared_pure() {
        assert_eq!(
            check_declared_length(Some("5242881"), DEFAULT_MAX_BODY_BYTES),
            Err(RejectCode::BodyTooLarge)
        );
        assert_eq!(
            check_declared_length(Some("5242880"), DEFAULT_MAX_BODY_BYTES),
            Ok(())
        );
        assert_eq!(check_declared_length(None, DEFAULT_MAX_BODY_BYTES), Ok(()));
    }

    #[test]
    fn si_limit_header_pure() {
        let mut headers = HeaderMap::new();
        headers.insert(
            HeaderName::from_static("x-a"),
            HeaderValue::from_static("b"),
        );
        assert!(check_header_bytes(&headers, DEFAULT_MAX_HEADER_BYTES).is_ok());

        let mut big = HeaderMap::new();
        let value = HeaderValue::from_str(&"a".repeat(20_000))
            .unwrap_or_else(|_| HeaderValue::from_static(""));
        big.insert(HeaderName::from_static("x-big"), value);
        assert_eq!(
            check_header_bytes(&big, DEFAULT_MAX_HEADER_BYTES),
            Err(RejectCode::HeadersTooLarge)
        );
    }
}
