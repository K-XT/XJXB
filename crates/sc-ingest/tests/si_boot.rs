//! T-11 11.2：启动与端口（6 例）。

mod si_support;

use std::collections::HashSet;
use std::net::TcpListener;

use sc_ingest::IngestConfig;
use si_support::{default_config, send_raw, spawn_server, spawn_server_with};

fn walk(root: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                files.extend(walk(&path));
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                files.push(path);
            }
        }
    }
    files
}

#[test]
fn si_boot_loopback_only() {
    let harness = spawn_server();
    let port = harness.port();
    let response = send_raw(
        port,
        &format!("GET /ingest HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"),
    );
    assert_eq!(response.status, 405);
    harness.shutdown();
}

#[test]
fn si_boot_port_range_20x() {
    let mut ports = HashSet::new();
    for _ in 0..20 {
        let harness = spawn_server();
        let port = harness.port();
        assert!((1024..=65535).contains(&port));
        ports.insert(port);
        harness.shutdown();
    }
    assert!(ports.len() >= 18, "unique={}", ports.len());
}

#[test]
fn si_boot_bind_fail() {
    let occupied = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(_) => panic!("bind"),
    };
    let port = match occupied.local_addr() {
        Ok(address) => address.port(),
        Err(_) => panic!("addr"),
    };
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => panic!("runtime"),
    };
    let _guard = runtime.enter();
    let config = IngestConfig {
        port,
        ..default_config()
    };
    assert!(matches!(
        sc_ingest::bootstrap(config),
        Err(sc_ingest::BootstrapError::BindFailed { .. })
    ));
}

#[test]
fn si_boot_fixed_port() {
    let probe = match TcpListener::bind(("127.0.0.1", 0)) {
        Ok(listener) => listener,
        Err(_) => panic!("bind"),
    };
    let port = match probe.local_addr() {
        Ok(address) => address.port(),
        Err(_) => panic!("addr"),
    };
    drop(probe);
    let harness = spawn_server_with(IngestConfig {
        port,
        ..default_config()
    });
    assert_eq!(harness.port(), port);
    harness.shutdown();
}

#[test]
fn si_boot_same_port_twice() {
    let first = spawn_server();
    let port = first.port();
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => panic!("runtime"),
    };
    let _guard = runtime.enter();
    let second = sc_ingest::bootstrap(IngestConfig {
        port,
        ..default_config()
    });
    assert!(matches!(
        second,
        Err(sc_ingest::BootstrapError::BindFailed { .. })
    ));
    first.shutdown();
}

#[test]
fn si_boot_no_hardcoded_port() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut hits = 0;
    for file in walk(&root) {
        let text = std::fs::read_to_string(&file).unwrap_or_default();
        for needle in ["127.0.0.1:8", "127.0.0.1:3000", "127.0.0.1:8080"] {
            hits += text.matches(needle).count();
        }
    }
    assert_eq!(hits, 0);
}
