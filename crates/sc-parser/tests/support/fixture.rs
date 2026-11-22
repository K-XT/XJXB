#![allow(dead_code)]
//! fixture 路径与归一化：以仓库根为基准，零依赖。

use std::path::{Path, PathBuf};

/// 仓库根（`crates/sc-parser` 的上两级）。
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// fixture 绝对路径（仓库根 `fixtures/`）。
pub fn path(relative: &str) -> PathBuf {
    repo_root().join("fixtures").join(relative)
}

/// 读取 fixture 字节；缺失时返回空。
pub fn read(relative: &str) -> Vec<u8> {
    std::fs::read(path(relative)).unwrap_or_default()
}

/// 归一化：`\n`→空格、连续空白折叠、trim、小写；不做 NFC。
pub fn normalize(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending = false;
    for character in text.chars() {
        if character.is_whitespace() {
            pending = true;
            continue;
        }
        if pending && !out.is_empty() {
            out.push(' ');
        }
        pending = false;
        out.push(character);
    }
    out.trim().to_lowercase()
}

/// 片段在归一化文本中的不重叠出现次数。
pub fn occurrences(text: &str, fragment: &str) -> usize {
    let haystack = normalize(text);
    let needle = normalize(fragment);
    if needle.is_empty() {
        return 0;
    }
    haystack.match_indices(&needle).count()
}

/// `residue_chars`：全部不重叠出现的字符长度之和。
pub fn residue_chars(text: &str, fragment: &str) -> usize {
    let needle = normalize(fragment);
    if needle.is_empty() {
        return 0;
    }
    occurrences(text, fragment) * needle.chars().count()
}
/// 块序列指纹：固定字节串规范（`design.md` §2.6.2/§2.7.3）。
pub fn blocks_sha256(blocks: &[sc_parser::api::Block]) -> String {
    use sc_parser::api::Block;
    let mut bytes = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            bytes.push(0x1d);
        }
        let (kind, text, level, ordered, lang, cells) = match block {
            Block::Heading { level, text } => (
                "heading",
                text,
                level.to_string(),
                String::new(),
                String::new(),
                Vec::new(),
            ),
            Block::Paragraph { text } => (
                "paragraph",
                text,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            ),
            Block::ListItem { ordered, text } => (
                "list_item",
                text,
                String::new(),
                ordered.to_string(),
                String::new(),
                Vec::new(),
            ),
            Block::Quote { text } => (
                "quote",
                text,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            ),
            Block::CodeBlock { lang, text } => (
                "code_block",
                text,
                String::new(),
                String::new(),
                lang.clone().unwrap_or_default(),
                Vec::new(),
            ),
            Block::Footnote { text } => (
                "footnote",
                text,
                String::new(),
                String::new(),
                String::new(),
                Vec::new(),
            ),
            Block::TableRow { cells } => (
                "table_row",
                &String::new(),
                String::new(),
                String::new(),
                String::new(),
                cells.clone(),
            ),
        };
        bytes.extend_from_slice(kind.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(text.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(level.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(ordered.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(lang.as_bytes());
        bytes.push(0x1f);
        bytes.extend_from_slice(cells.join("\u{1e}").as_bytes());
    }
    crate::support::sha256::hex(&bytes)
}
