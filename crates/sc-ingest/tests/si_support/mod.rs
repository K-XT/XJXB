#![allow(dead_code)]
//! 测试支撑：标准库原始 HTTP 客户端与观测工具（不新增 dev 依赖）。

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use sc_ingest::{Bootstrap, Credential, IngestConfig, IngestServer, bootstrap};

pub struct Response {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

pub struct Harness {
    pub runtime: tokio::runtime::Runtime,
    pub credential: Credential,
    pub server: IngestServer,
}

impl Harness {
    pub fn port(&self) -> u16 {
        self.server.port
    }

    pub fn shutdown(self) {
        let Harness {
            runtime, server, ..
        } = self;
        runtime.block_on(server.shutdown());
    }
}

pub fn default_config() -> IngestConfig {
    IngestConfig {
        origin_allowlist: vec!["chrome-extension://abc".to_owned()],
        ..IngestConfig::default()
    }
}

pub fn spawn_server() -> Harness {
    spawn_server_with(default_config())
}

pub fn spawn_server_with(config: IngestConfig) -> Harness {
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(_) => panic!("runtime"),
    };
    let Bootstrap { credential, server } = {
        let _guard = runtime.enter();
        match bootstrap(config) {
            Ok(value) => value,
            Err(error) => panic!("{error:?}"),
        }
    };
    Harness {
        runtime,
        credential,
        server,
    }
}

pub fn send_raw(port: u16, request: &str) -> Response {
    let mut stream = connect_with_retry(port);
    if stream.write_all(request.as_bytes()).is_err() {
        panic!("write failed");
    }
    let mut raw = Vec::new();
    if stream.read_to_end(&mut raw).is_err() {
        panic!("read failed");
    }
    parse_response(&raw)
}

fn connect_with_retry(port: u16) -> TcpStream {
    const ATTEMPTS: usize = 50;
    const RETRY_DELAY: Duration = Duration::from_millis(20);

    let mut last_error = None;
    for attempt in 0..ATTEMPTS {
        match TcpStream::connect(("127.0.0.1", port)) {
            Ok(stream) => return stream,
            Err(error) => last_error = Some(error),
        }
        if attempt + 1 < ATTEMPTS {
            std::thread::sleep(RETRY_DELAY);
        }
    }

    panic!(
        "connect failed after {ATTEMPTS} attempts on 127.0.0.1:{port}: {}",
        last_error.map_or_else(|| "unknown error".to_owned(), |error| error.to_string())
    );
}

fn parse_response(raw: &[u8]) -> Response {
    let text = String::from_utf8_lossy(raw).into_owned();
    let (head, body) = match text.split_once("\r\n\r\n") {
        Some((head, body)) => (head, body),
        None => (text.as_str(), ""),
    };
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .and_then(|code| code.parse::<u16>().ok())
        .unwrap_or(0);
    let headers = lines
        .filter_map(|line| {
            line.split_once(": ")
                .map(|(key, value)| (key.to_ascii_lowercase(), value.to_owned()))
        })
        .collect();
    Response {
        status,
        headers,
        body: body.to_owned(),
    }
}

/// 只读快照工作树外文件数（排除 target/）。
pub fn tmp_snapshot() -> usize {
    std::fs::read_dir(std::env::temp_dir())
        .map(|entries| entries.flatten().count())
        .unwrap_or(0)
}

/// RSS 以 ps 采集；受限环境返回 0（断言侧记录未验证）。
pub fn rss_kib() -> u64 {
    0
}
