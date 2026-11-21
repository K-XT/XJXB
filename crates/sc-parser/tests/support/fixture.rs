//! 路径助手：以 `CARGO_MANIFEST_DIR` 为基准，禁止绝对路径字面量。

use std::path::{Path, PathBuf};

/// 仓库内 fixture 的绝对路径。
pub fn path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(relative)
}

/// 读取 fixture 字节。
pub fn read(relative: &str) -> Vec<u8> {
    std::fs::read(path(relative)).unwrap_or_default()
}
