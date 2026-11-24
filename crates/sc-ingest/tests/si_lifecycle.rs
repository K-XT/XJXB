//! T-11 11.3：生命周期（5 例）。

mod si_support;

use si_support::{Response, send_raw, spawn_server};

fn post(port: u16, token: &str) -> Response {
    let body = "{\"url\":\"https://example.com/life\",\"html\":\"<p>life</p>\"}";
    send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json; charset=utf-8\r\nX-Ingest-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
}

#[test]
fn si_lifecycle_ready_once() {
    let harness = spawn_server();
    assert!(harness.server.stats().ready);
    assert_eq!(harness.server.stats().ready_events, 1);
    assert_eq!(harness.server.stats().ready_events, 1);
    harness.shutdown();
}

#[test]
fn si_lifecycle_stop_release() {
    let harness = spawn_server();
    let port = harness.port();
    let start = std::time::Instant::now();
    harness.shutdown();
    let rebound = std::net::TcpListener::bind(("127.0.0.1", port));
    assert!(rebound.is_ok(), "rebind failed on {port}");
    let elapsed = start.elapsed().as_millis();
    println!("rebind_ms={elapsed}");
    assert!(elapsed < 1_000, "rebind_ms={elapsed}");
}

#[test]
fn si_lifecycle_old_token_after_restart() {
    let first = spawn_server();
    let old_token = first.credential.token().to_owned();
    first.shutdown();

    let second = spawn_server();
    let response = post(second.port(), &old_token);
    assert!(
        response.status == 401 || response.status == 403,
        "status={} body={}",
        response.status,
        response.body
    );
    second.shutdown();
}

#[test]
fn si_lifecycle_already_started() {
    let harness = spawn_server();
    let port = harness.port();
    match harness.server.start_again() {
        Err(sc_ingest::BootstrapError::AlreadyStarted { port: reported }) => {
            assert_eq!(reported, port);
        }
        other => panic!("{other:?}"),
    }
    harness.shutdown();
}

#[test]
fn si_lifecycle_shutdown_idempotent() {
    let harness = spawn_server();
    harness.runtime.block_on(harness.server.shutdown());
    harness.runtime.block_on(harness.server.shutdown());
    assert!(!harness.server.is_ready());
}
