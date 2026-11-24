//! T-11 11.6：来源校验（10 例）。

mod si_support;

use sc_ingest::IngestConfig;
use si_support::{Response, default_config, send_raw, spawn_server, spawn_server_with};

fn body() -> &'static str {
    "{\"url\":\"https://example.com/o\",\"html\":\"<p>o</p>\"}"
}

fn request(
    port: u16,
    host: &str,
    token: Option<&str>,
    origin: Option<&str>,
    content_type: Option<&str>,
    extra: &str,
) -> Response {
    let auth = token
        .map(|value| format!("X-Ingest-Token: {value}\r\n"))
        .unwrap_or_default();
    let org = origin
        .map(|value| format!("Origin: {value}\r\n"))
        .unwrap_or_default();
    let ct = content_type
        .map(|value| format!("Content-Type: {value}\r\n"))
        .unwrap_or_default();
    send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: {host}\r\n{org}{ct}{auth}{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{}",
            body().len(),
            body()
        ),
    )
}

#[test]
fn si_origin_host_matrix() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let good = format!("127.0.0.1:{port}");
    let response = request(
        port,
        &good,
        Some(&token),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 202, "body={}", response.body);

    for host in [
        format!("evil.example:{port}"),
        format!("127.0.0.1:{}", port.saturating_sub(1)),
        "127.0.0.1".to_owned(),
        format!("localhost:{port}"),
        format!("[::1]:{port}"),
        format!("0.0.0.0:{port}"),
    ] {
        let response = request(
            port,
            &host,
            None,
            Some("chrome-extension://abc"),
            Some("application/json"),
            "",
        );
        assert_eq!(response.status, 403, "{host}");
        assert!(response.body.contains("ingest.host_rejected"));
    }
    harness.shutdown();
}

#[test]
fn si_origin_allowlist_hit() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let response = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 202);
    harness.shutdown();
}

#[test]
fn si_origin_allowlist_absent() {
    let harness = spawn_server_with(IngestConfig {
        origin_allowlist: Vec::new(),
        ..default_config()
    });
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let response = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 403);
    assert!(response.body.contains("ingest.origin_rejected"));
    harness.shutdown();
}

#[test]
fn si_origin_web_denied() {
    for kind in 0..3 {
        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        let origin = match kind {
            0 => "https://example.com".to_owned(),
            1 => format!("http://127.0.0.1:{port}"),
            _ => "null".to_owned(),
        };
        let response = request(
            port,
            &format!("127.0.0.1:{port}"),
            Some(&token),
            Some(&origin),
            Some("application/json"),
            "",
        );
        assert_eq!(response.status, 403, "{origin}");
        assert!(response.body.contains("ingest.origin_rejected"));
        harness.shutdown();
    }
}

#[test]
fn si_origin_missing_default() {
    let relaxed = spawn_server();
    let port = relaxed.port();
    let token = relaxed.credential.token().to_owned();
    let response = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        None,
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 202);
    relaxed.shutdown();

    let strict = spawn_server_with(IngestConfig {
        allow_missing_origin: false,
        ..default_config()
    });
    let port = strict.port();
    let token = strict.credential.token().to_owned();
    let response = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        None,
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 403);
    assert!(response.body.contains("ingest.origin_missing"));
    strict.shutdown();
}

#[test]
fn si_origin_duplicate_header() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let response = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "Origin: chrome-extension://abc\r\n",
    );
    assert_eq!(response.status, 400);
    assert!(response.body.contains("ingest.header_ambiguous"));
    harness.shutdown();
}

#[test]
fn si_origin_content_type_matrix() {
    for content_type in ["application/json", "application/json; charset=utf-8"] {
        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        let response = request(
            port,
            &format!("127.0.0.1:{port}"),
            Some(&token),
            Some("chrome-extension://abc"),
            Some(content_type),
            "",
        );
        assert_eq!(response.status, 202, "{content_type}");
        harness.shutdown();
    }
    for content_type in [
        Some("text/plain"),
        Some("application/json; charset=gbk"),
        None,
    ] {
        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        let response = request(
            port,
            &format!("127.0.0.1:{port}"),
            Some(&token),
            Some("chrome-extension://abc"),
            content_type,
            "",
        );
        assert_eq!(response.status, 415, "{content_type:?}");
        assert!(response.body.contains("ingest.content_type_unsupported"));
        harness.shutdown();
    }
}

#[test]
fn si_origin_order_shortcircuit() {
    let harness = spawn_server();
    let port = harness.port();
    let mut codes = std::collections::HashSet::new();
    for _ in 0..100 {
        let response = request(
            port,
            "evil.example:1",
            Some("wrong"),
            Some("https://evil.example"),
            Some("text/plain"),
            "",
        );
        codes.insert(response.status);
        assert_eq!(response.status, 403);
        assert!(response.body.contains("ingest.host_rejected"));
    }
    assert_eq!(codes.len(), 1);
    harness.shutdown();
}

#[test]
fn si_origin_options_405() {
    let harness = spawn_server();
    let port = harness.port();
    let response = send_raw(
        port,
        &format!("OPTIONS /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(response.status, 405);
    assert!(
        response
            .headers
            .iter()
            .any(|(key, value)| key == "allow" && value.eq_ignore_ascii_case("POST"))
    );
    assert!(
        !response
            .headers
            .iter()
            .any(|(key, _)| key == "access-control-allow-origin")
    );
    harness.shutdown();
}

#[test]
fn si_origin_http2_rejected() {
    let harness = spawn_server();
    let port = harness.port();
    let mut stream = match std::net::TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => stream,
        Err(_) => panic!("connect"),
    };
    use std::io::{Read, Write};
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_millis(1_000)));
    let preface = b"PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n\x00\x00\x00\x04\x00\x00\x00\x00\x00";
    let _ = stream.write_all(preface);
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    let first = text.lines().next().unwrap_or("");
    assert!(!first.starts_with("HTTP/1.1 2"), "unexpected 2xx: {first}");
    harness.shutdown();
}
