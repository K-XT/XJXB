//! T-11 11.5：秘密面（4 例）。

mod si_support;

use si_support::{Response, send_raw, spawn_server};

fn raw(port: u16, request: &str) -> Response {
    send_raw(port, request)
}

fn body_has_secret(response: &Response, token: &str) -> bool {
    response.body.contains(token)
}

#[test]
fn si_secret_response_clean() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let body = "{\"url\":\"https://example.com/s\",\"html\":\"<p>secret</p>\"}";

    let cases = vec![
        format!(
            "POST /ingest HTTP/1.1\r\nHost: evil.example:{port}\r\nX-Ingest-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
        format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nConnection: close\r\n\r\n"
        ),
        format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nX-Ingest-Token: wrong-token\r\nConnection: close\r\n\r\n"
        ),
        format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: https://evil.example\r\nX-Ingest-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
        format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nX-Ingest-Token: {token}\r\nConnection: close\r\n\r\n"
        ),
    ];
    for request in cases {
        let response = raw(port, &request);
        assert!(
            !body_has_secret(&response, &token),
            "status={} body={}",
            response.status,
            response.body
        );
    }

    let ok = raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            harness.credential.token(),
            body.len()
        ),
    );
    assert!(!body_has_secret(&ok, &token));
    harness.shutdown();
}

#[test]
fn si_secret_event_clean() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let secret = "SECRET-PAYLOAD-FRAGMENT";
    let body = format!("{{\"url\":\"https://example.com/e\",\"html\":\"<p>{secret}</p>\"}}");
    let response = raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(response.status, 202);
    assert!(!response.body.contains(&token));
    assert!(!response.body.contains(secret));
    harness.shutdown();
}

#[test]
fn si_secret_source_scan() {
    let sources = [
        include_str!("../src/lib.rs"),
        include_str!("../src/config.rs"),
        include_str!("../src/token.rs"),
        include_str!("../src/state.rs"),
        include_str!("../src/handle.rs"),
        include_str!("../src/http/mod.rs"),
        include_str!("../src/http/body.rs"),
        include_str!("../src/http/dispatch.rs"),
        include_str!("../src/http/guard.rs"),
        include_str!("../src/http/observe.rs"),
        include_str!("../src/http/payload.rs"),
        include_str!("../src/http/reply.rs"),
        include_str!("../src/http/router.rs"),
    ];
    let needles = [
        format!("{}ln!", "print"),
        format!("{}ln!", "eprint"),
        format!("{}::", "tracing"),
        format!("{}::", "log"),
    ];
    for source in sources {
        for needle in &needles {
            assert_eq!(source.matches(needle.as_str()).count(), 0, "{needle}");
        }
    }
}

#[test]
fn si_secret_token_not_in_query() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let response = raw(
        port,
        &format!(
            "POST /ingest?token={token} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n"
        ),
    );
    assert_eq!(response.status, 401);
    assert!(response.body.contains("ingest.token_missing"));
    assert!(!response.body.contains(&token));
    harness.shutdown();
}
