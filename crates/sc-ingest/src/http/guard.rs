#![allow(dead_code)]
//! 职责：Host、Origin、Content-Type 与关键头唯一性校验。

use axum::http::{HeaderMap, HeaderName, header};

use crate::http::reply::RejectCode;

/// 逐字节等于 `127.0.0.1:<bound_port>`；拒绝域名/别名/省略端口/端口不符。
/// 不判重复：重复 `Host` 由 HTTP/1 解析层先行 400（U-04）。
pub(crate) fn check_host(value: Option<&str>, bound_port: u16) -> Result<(), RejectCode> {
    let expected = format!("127.0.0.1:{bound_port}");
    match value {
        Some(host) if host == expected => Ok(()),
        _ => Err(RejectCode::HostRejected),
    }
}

/// 逐字节命中注入白名单；`http(s)://` 与 `null` 一律拒绝。
pub(crate) fn check_origin(
    origin: Option<&str>,
    allowlist: &[String],
    allow_missing: bool,
) -> Result<(), RejectCode> {
    let Some(origin) = origin else {
        return if allow_missing {
            Ok(())
        } else {
            Err(RejectCode::OriginMissing)
        };
    };
    if origin.starts_with("http://") || origin.starts_with("https://") || origin == "null" {
        return Err(RejectCode::OriginRejected);
    }
    if allowlist.iter().any(|allowed| allowed == origin) {
        Ok(())
    } else {
        Err(RejectCode::OriginRejected)
    }
}

/// 主类型大小写不敏感；参数仅允许 `charset=utf-8`。
pub(crate) fn check_content_type(value: Option<&str>) -> Result<(), RejectCode> {
    let Some(value) = value else {
        return Err(RejectCode::ContentTypeUnsupported);
    };
    let mut parts = value.split(';');
    let main = parts.next().unwrap_or_default().trim();
    if !main.eq_ignore_ascii_case("application/json") {
        return Err(RejectCode::ContentTypeUnsupported);
    }
    for param in parts {
        let param = param.trim();
        if param.is_empty() {
            continue;
        }
        let (key, value) = param.split_once('=').unwrap_or((param, ""));
        if !key.trim().eq_ignore_ascii_case("charset")
            || !value.trim().eq_ignore_ascii_case("utf-8")
        {
            return Err(RejectCode::ContentTypeUnsupported);
        }
    }
    Ok(())
}

/// 只扫应用层可见头；重复 `Host`/`Content-Length`/`Transfer-Encoding` 不在此层判定（U-04）。
pub(crate) fn scan_duplicates(headers: &HeaderMap) -> Result<(), (RejectCode, &'static str)> {
    let token = HeaderName::from_static("x-ingest-token");
    for (name, label) in [
        (header::ORIGIN, "origin"),
        (header::CONTENT_TYPE, "content-type"),
        (token, "x-ingest-token"),
    ] {
        if headers.get_all(name).iter().count() > 1 {
            return Err((RejectCode::HeaderAmbiguous, label));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn si_origin_host_pure_matrix() {
        assert_eq!(check_host(Some("127.0.0.1:51234"), 51234), Ok(()));
        for host in [
            "evil.example:51234",
            "127.0.0.1:51235",
            "127.0.0.1",
            "localhost:51234",
            "[::1]:51234",
            "0.0.0.0:51234",
        ] {
            assert_eq!(
                check_host(Some(host), 51234),
                Err(RejectCode::HostRejected),
                "{host}"
            );
        }
    }

    #[test]
    fn si_origin_allowlist_pure() {
        let allowlist = vec!["chrome-extension://abc".to_owned()];
        assert_eq!(
            check_origin(Some("chrome-extension://abc"), &allowlist, true),
            Ok(())
        );
        for origin in [
            "Chrome-extension://abc",
            "chrome-extension://abc/",
            "chrome-extension://abcd",
        ] {
            assert_eq!(
                check_origin(Some(origin), &allowlist, true),
                Err(RejectCode::OriginRejected),
                "{origin}"
            );
        }
        assert_eq!(
            check_origin(Some("chrome-extension://abc"), &[], true),
            Err(RejectCode::OriginRejected)
        );
    }

    #[test]
    fn si_origin_web_pure() {
        for origin in ["http://127.0.0.1:51234", "https://example.com", "null"] {
            assert_eq!(
                check_origin(Some(origin), &["chrome-extension://abc".to_owned()], true),
                Err(RejectCode::OriginRejected),
                "{origin}"
            );
        }
    }

    #[test]
    fn si_origin_ct_pure() {
        for value in [
            "application/json",
            "application/json; charset=utf-8",
            "Application/JSON",
        ] {
            assert_eq!(check_content_type(Some(value)), Ok(()), "{value}");
        }
        for value in [
            "text/plain",
            "application/x-www-form-urlencoded",
            "multipart/form-data",
            "application/json; charset=gbk",
        ] {
            assert_eq!(
                check_content_type(Some(value)),
                Err(RejectCode::ContentTypeUnsupported),
                "{value}"
            );
        }
        assert_eq!(
            check_content_type(None),
            Err(RejectCode::ContentTypeUnsupported)
        );
    }

    #[test]
    fn si_origin_duplicate_pure() {
        let mut headers = HeaderMap::new();
        for _ in 0..2 {
            headers.append(
                header::ORIGIN,
                HeaderValue::from_static("chrome-extension://abc"),
            );
        }
        assert_eq!(
            scan_duplicates(&headers),
            Err((RejectCode::HeaderAmbiguous, "origin"))
        );

        let mut headers = HeaderMap::new();
        for _ in 0..2 {
            headers.append(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/json"),
            );
        }
        assert_eq!(
            scan_duplicates(&headers),
            Err((RejectCode::HeaderAmbiguous, "content-type"))
        );

        let mut headers = HeaderMap::new();
        let token = HeaderName::from_static("x-ingest-token");
        for _ in 0..2 {
            headers.append(&token, HeaderValue::from_static("t"));
        }
        assert_eq!(
            scan_duplicates(&headers),
            Err((RejectCode::HeaderAmbiguous, "x-ingest-token"))
        );

        let mut headers = HeaderMap::new();
        for _ in 0..2 {
            headers.append(header::HOST, HeaderValue::from_static("127.0.0.1:1"));
        }
        assert_eq!(scan_duplicates(&headers), Ok(()));
    }
}
