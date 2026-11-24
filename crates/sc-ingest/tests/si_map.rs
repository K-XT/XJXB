//! T-11 11.8：码表与错误体（4 例）。

mod si_support;

use si_support::{Response, send_raw, spawn_server};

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
            "POST /ingest HTTP/1.1\r\nHost: {host}\r\n{org}{ct}{auth}{extra}Content-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        ),
    )
}

fn body_keys(body: &str) -> Vec<&str> {
    let mut keys = Vec::new();
    if body.contains("\"code\"") {
        keys.push("code");
    }
    if body.contains("\"message\"") {
        keys.push("message");
    }
    if body.contains("\"detail\"") {
        keys.push("detail");
    }
    keys
}

#[test]
fn si_map_table_rows() {
    let cases: Vec<(u16, &str)> = {
        let mut rows = Vec::new();

        let harness = spawn_server();
        let port = harness.port();
        rows.push((
            send_raw(
                port,
                &format!(
                    "GET /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
                ),
            )
            .status,
            "ingest.method_not_allowed",
        ));
        harness.shutdown();

        let harness = spawn_server();
        let port = harness.port();
        rows.push((
            request(
                port,
                &format!("127.0.0.1:{port}"),
                None,
                Some("chrome-extension://abc"),
                Some("application/json"),
                "",
            )
            .status,
            "ingest.token_missing",
        ));
        harness.shutdown();

        let harness = spawn_server();
        let port = harness.port();
        rows.push((
            request(
                port,
                &format!("evil.example:{port}"),
                None,
                Some("chrome-extension://abc"),
                Some("application/json"),
                "",
            )
            .status,
            "ingest.host_rejected",
        ));
        harness.shutdown();

        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        rows.push((
            request(
                port,
                &format!("127.0.0.1:{port}"),
                Some(&token),
                Some("https://evil.example"),
                Some("application/json"),
                "",
            )
            .status,
            "ingest.origin_rejected",
        ));
        harness.shutdown();

        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        rows.push((
            request(
                port,
                &format!("127.0.0.1:{port}"),
                Some(&token),
                Some("chrome-extension://abc"),
                Some("text/plain"),
                "",
            )
            .status,
            "ingest.content_type_unsupported",
        ));
        harness.shutdown();

        let harness = spawn_server();
        let port = harness.port();
        let token = harness.credential.token().to_owned();
        rows.push((
            send_raw(
                port,
                &format!(
                    "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: 5242881\r\nConnection: close\r\n\r\nx"
                ),
            )
            .status,
            "ingest.body_too_large",
        ));
        harness.shutdown();

        rows
    };

    assert_eq!(cases.len(), 6);
    assert_eq!(cases[0].0, 405);
    assert_eq!(cases[1].0, 401);
    assert_eq!(cases[2].0, 403);
    assert_eq!(cases[3].0, 403);
    assert_eq!(cases[4].0, 415);
    assert_eq!(cases[5].0, 413);
}

#[test]
fn si_map_error_body_shape() {
    let harness = spawn_server();
    let port = harness.port();
    let response = request(
        port,
        &format!("evil.example:{port}"),
        None,
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_eq!(response.status, 403);
    let keys = body_keys(&response.body);
    assert!(!keys.is_empty());
    assert!(
        keys.iter()
            .all(|key| ["code", "message", "detail"].contains(key))
    );
    assert!(response.body.starts_with('{') && response.body.ends_with('}'));
    assert!(response.body.len() <= 200);
    harness.shutdown();
}

#[test]
fn si_map_no_2xx_with_code() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let body = "{\"url\":\"https://example.com/m\",\"html\":\"<p>m</p>\"}";
    let ok = send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(ok.status, 202, "body={}", ok.body);
    assert!(ok.body.contains("ingest.accepted"));
    assert!(!ok.body.contains("ingest.error"));

    let denied = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some("wrong"),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_ne!(denied.status / 100, 2);
    harness.shutdown();
}

#[test]
fn si_map_internal_500() {
    // 读体未知错误无法从外部注入；此处只验证正常路径不产生 5xx，
    // 以及 500 码本身由 src 内联单测 `si_map_internal_500_unit` 覆盖。
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let ok = request(
        port,
        &format!("127.0.0.1:{port}"),
        Some(&token),
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_ne!(ok.status / 100, 5);
    let missing = request(
        port,
        &format!("127.0.0.1:{port}"),
        None,
        Some("chrome-extension://abc"),
        Some("application/json"),
        "",
    );
    assert_ne!(missing.status / 100, 5);
    harness.shutdown();
}
