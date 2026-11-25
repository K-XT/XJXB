//! T-12 端到端冒烟启动器：仅监听 127.0.0.1，打印端口与一次性 token，供 Chrome 手工冒烟使用。
use sc_ingest::{IngestConfig, bootstrap};

const EXTENSION_ID: &str = "kkehkpdlfdjmcihdcmneohiphhgpckhl";

fn main() -> Result<(), String> {
    let runtime = tokio::runtime::Runtime::new().map_err(|error| error.to_string())?;
    let _guard = runtime.enter();
    let origin = format!("chrome-extension://{EXTENSION_ID}");
    let config = IngestConfig {
        port: 0,
        origin_allowlist: vec![origin.clone()],
        allow_missing_origin: false,
        ..IngestConfig::default()
    };
    let started = bootstrap(config).map_err(|error| format!("{error:?}"))?;
    println!("port={}", started.server.port);
    println!("token={}", started.credential.token());
    println!("origin_allowlist={origin}");
    println!("ready={}", started.server.is_ready());
    println!("按 Ctrl-C 退出");
    std::thread::park();
    Ok(())
}
