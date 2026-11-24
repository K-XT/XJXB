//! T-11 11.4：一次性 token（7 例）。

mod si_support;

use std::collections::HashSet;
use std::sync::{Arc, Barrier};

use si_support::{Response, send_raw, spawn_server};

fn post(port: u16, token: Option<&str>, origin: &str) -> Response {
    let body = "{\"url\":\"https://example.com/tok\",\"html\":\"<p>tok</p>\"}";
    let auth = match token {
        Some(value) => format!("X-Ingest-Token: {value}\r\n"),
        None => String::new(),
    };
    send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\nContent-Type: application/json\r\n{auth}Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    )
}

#[test]
fn si_token_gen_unique_20x() {
    let mut tokens = HashSet::new();
    for _ in 0..20 {
        let harness = spawn_server();
        tokens.insert(harness.credential.token().to_owned());
        harness.shutdown();
    }
    assert_eq!(tokens.len(), 20);
}

#[test]
fn si_token_use_missing() {
    let harness = spawn_server();
    let expected = harness.credential.token().to_owned();
    let response = post(harness.port(), None, "chrome-extension://abc");
    assert_eq!(response.status, 401);
    assert!(response.body.contains("ingest.token_missing"));
    assert!(!response.body.contains(&expected));
    harness.shutdown();
}

#[test]
fn si_token_use_invalid_5cases() {
    let harness = spawn_server();
    let port = harness.port();
    let valid = harness.credential.token().to_owned();
    let cases = vec![
        String::new(),
        "x".to_owned(),
        "a".repeat(200),
        "bad token!".to_owned(),
        valid[..valid.len() - 1].to_owned(),
    ];
    for case in &cases {
        let response = post(port, Some(case.as_str()), "chrome-extension://abc");
        assert_eq!(response.status, 401, "case={case}");
        assert!(response.body.contains("ingest.token_invalid"));
    }
    harness.shutdown();
}

#[test]
fn si_token_use_replay() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let first = post(port, Some(&token), "chrome-extension://abc");
    assert_eq!(first.status, 202, "body={}", first.body);
    let second = post(port, Some(&token), "chrome-extension://abc");
    assert_eq!(second.status, 401);
    assert!(second.body.contains("ingest.token_invalid"));
    assert!(first.body.contains("\"code\""));
    assert!(second.body.contains("\"code\""));
    harness.shutdown();
}

#[test]
fn si_token_use_concurrent_2() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let barrier = Arc::new(Barrier::new(2));
    let mut handles = Vec::new();
    for _ in 0..2 {
        let token = token.clone();
        let barrier = Arc::clone(&barrier);
        handles.push(std::thread::spawn(move || {
            barrier.wait();
            post(port, Some(&token), "chrome-extension://abc").status
        }));
    }
    let statuses: Vec<u16> = handles
        .into_iter()
        .map(|handle| handle.join().unwrap_or(0))
        .collect();
    let accepted = statuses.iter().filter(|status| **status == 202).count();
    assert_eq!(accepted, 1, "statuses={statuses:?}");
    let rejected = statuses
        .iter()
        .filter(|status| **status == 401 || **status == 429)
        .count();
    assert_eq!(rejected, 1, "statuses={statuses:?}");
    harness.shutdown();
}

#[test]
fn si_token_use_after_stage_fail() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let denied = post(port, Some(&token), "https://evil.example");
    assert_eq!(denied.status, 403);
    let retry = post(port, Some(&token), "chrome-extension://abc");
    assert_eq!(retry.status, 401);
    harness.shutdown();
}

#[test]
fn si_token_use_after_shutdown() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    harness.shutdown();
    let outcome = std::net::TcpStream::connect(("127.0.0.1", port));
    assert!(outcome.is_err(), "port {port} still accepting");
    assert!(!token.is_empty());
}
