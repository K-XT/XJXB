//! T-11 11.7：限额（6 例）。

mod si_support;

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use sc_ingest::IngestConfig;
use si_support::{Response, default_config, rss_kib, send_raw, spawn_server, spawn_server_with};

#[test]
fn si_limit_body_declared() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let request = format!(
        "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: 5242881\r\nConnection: close\r\n\r\nx"
    );
    let response = send_raw(port, &request);
    assert_eq!(response.status, 413);
    assert!(response.body.contains("ingest.body_too_large"));
    harness.shutdown();
}

#[test]
fn si_limit_body_streaming() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let mut stream = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => stream,
        Err(_) => panic!("connect"),
    };
    let header = format!(
        "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nTransfer-Encoding: chunked\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(header.as_bytes());
    let chunk = "4000\r\n".to_owned() + &"a".repeat(0x4000) + "\r\n";
    for _ in 0..330 {
        if stream.write_all(chunk.as_bytes()).is_err() {
            break;
        }
    }
    let _ = stream.write_all(b"0\r\n\r\n");
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    let first = text.lines().next().unwrap_or("");
    assert!(first.contains(" 413"), "status line={first}");
    harness.shutdown();
}

#[test]
fn si_limit_header_431() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let request = format!(
        "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nX-Big: {}\r\nConnection: close\r\n\r\n",
        "a".repeat(20_000)
    );
    let response: Response = send_raw(port, &request);
    assert_eq!(response.status, 431);
    assert!(response.body.contains("ingest.headers_too_large"));
    harness.shutdown();
}

#[test]
fn si_limit_timeout_408() {
    let harness = spawn_server_with(IngestConfig {
        request_timeout_ms: 300,
        ..default_config()
    });
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let mut stream = match TcpStream::connect(("127.0.0.1", port)) {
        Ok(stream) => stream,
        Err(_) => panic!("connect"),
    };
    let header = format!(
        "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: 100\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(b"x");
    let start = std::time::Instant::now();
    let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let elapsed = start.elapsed().as_millis();
    let text = String::from_utf8_lossy(&raw);
    let first = text.lines().next().unwrap_or("");
    assert!(first.contains(" 408"), "status line={first}");
    assert!(elapsed <= 800, "elapsed_ms={elapsed}");
    harness.shutdown();
}

#[test]
fn si_limit_concurrency_429() {
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();

    let slow_token = token.clone();
    let slow = std::thread::spawn(move || {
        let mut stream = match TcpStream::connect(("127.0.0.1", port)) {
            Ok(stream) => stream,
            Err(_) => return 0,
        };
        let header = format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {slow_token}\r\nContent-Length: 100\r\nConnection: close\r\n\r\nx"
        );
        let _ = stream.write_all(header.as_bytes());
        std::thread::sleep(Duration::from_millis(600));
        let _ = stream.set_read_timeout(Some(Duration::from_secs(1)));
        let mut raw = Vec::new();
        let _ = stream.read_to_end(&mut raw);
        let text = String::from_utf8_lossy(&raw);
        let first = text.lines().next().unwrap_or("");
        if first.contains(" 408") { 408 } else { 0 }
    });

    std::thread::sleep(Duration::from_millis(200));
    let blocked = send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}"
        ),
    );
    assert_eq!(blocked.status, 429);
    assert!(blocked.body.contains("ingest.too_many_requests"));
    let slow_status = slow.join().unwrap_or(0);
    assert!(slow_status == 408 || slow_status == 0, "slow={slow_status}");
    harness.shutdown();
}

#[test]
fn si_limit_release_1000() {
    let harness = spawn_server();
    let port = harness.port();
    let before = rss_kib();
    for _ in 0..1_000 {
        let request =
            format!("POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n");
        let response = send_raw(port, &request);
        assert_eq!(response.status, 401);
    }
    let after = rss_kib();
    if before > 0 && after > 0 {
        assert!(
            after <= before + before / 10,
            "rss before={before} after={after}"
        );
    }
    harness.shutdown();
}
