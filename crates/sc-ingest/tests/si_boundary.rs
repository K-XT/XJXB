//! T-11 11.9：边界（5 例）。

mod si_support;

use si_support::{send_raw, spawn_server, tmp_snapshot};

fn sources() -> Vec<&'static str> {
    vec![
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
    ]
}

#[test]
fn si_boundary_no_outbound() {
    let needles = [
        "TcpStream::connect",
        "reqwest",
        "ureq",
        "lookup_host",
        "ToSocketAddrs",
    ];
    for source in sources() {
        for needle in needles {
            assert_eq!(source.matches(needle).count(), 0, "{needle}");
        }
    }
}

#[test]
fn si_boundary_no_tmp_writes() {
    let before = tmp_snapshot();
    let harness = spawn_server();
    let port = harness.port();
    let token = harness.credential.token().to_owned();
    let body = "{\"url\":\"https://example.com/b\",\"html\":\"<p>b</p>\"}";
    let response = send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: chrome-extension://abc\r\nContent-Type: application/json\r\nX-Ingest-Token: {token}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ),
    );
    assert_eq!(response.status, 202);
    harness.shutdown();
    let after = tmp_snapshot();
    assert!(after <= before + 1, "tmp before={before} after={after}");
}

#[test]
fn si_boundary_no_partial_receive() {
    let harness = spawn_server();
    let port = harness.port();
    let before = harness.server.stats().received;
    let host = format!("127.0.0.1:{port}");

    let _ = send_raw(
        port,
        &format!("GET /ingest HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
    );
    let _ = send_raw(
        port,
        &format!("POST /ingest HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n"),
    );
    let _ = send_raw(
        port,
        &format!("POST /ingest HTTP/1.1\r\nHost: evil.example:{port}\r\nConnection: close\r\n\r\n"),
    );
    let _ = send_raw(
        port,
        &format!(
            "POST /ingest HTTP/1.1\r\nHost: {host}\r\nContent-Type: text/plain\r\nConnection: close\r\n\r\n"
        ),
    );

    let after = harness.server.stats().received;
    assert_eq!(before, after);
    assert!(harness.server.take_payload().is_none());
    harness.shutdown();
}

#[test]
fn si_boundary_internal_deps() {
    let output = match std::process::Command::new("cargo")
        .args([
            "tree",
            "-p",
            "sc-ingest",
            "--offline",
            "--edges",
            "normal",
            "--depth",
            "1",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    {
        Ok(output) => output,
        Err(_) => panic!("cargo tree failed to start"),
    };
    let text = String::from_utf8_lossy(&output.stdout);
    let internal: Vec<&str> = text
        .lines()
        .filter_map(|line| {
            line.split_whitespace()
                .find(|part| *part == "sc-ingest" || *part == "sc-core")
        })
        .collect();
    assert_eq!(
        internal,
        vec!["sc-ingest", "sc-core"],
        "internal={internal:?}"
    );
}

#[test]
fn si_boundary_no_business_rules() {
    let needles = [
        "sc_parser",
        "sc_agent",
        "sc_store",
        "content_hash",
        "KnowledgePoint",
    ];
    for source in sources() {
        for needle in needles {
            assert_eq!(source.matches(needle).count(), 0, "{needle}");
        }
    }
}
