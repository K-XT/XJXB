#![allow(dead_code)]
//! T-10 金标加载与 `fmt:` 指纹（design §2.6.2）；T-09 的 `blocks_sha256` 保持不变。

use sc_parser::api::Block;

use super::{fixture, json, sha256};

/// `fixtures/docs/expected/*.json` 的只读视图。
#[derive(Debug, Clone, Default)]
pub struct Expected {
    pub format: String,
    pub page_count: usize,
    pub block_count: usize,
    pub block_kinds: Vec<String>,
    pub block_sha256: String,
    pub order_anchors: Vec<String>,
    pub must_exclude: Vec<String>,
    pub heading_levels: Vec<u8>,
    pub list_ordered: Vec<bool>,
    pub title: Option<String>,
    pub needs_ocr: Option<bool>,
    pub scanned_page_count: Option<usize>,
    pub text_layer_chars: Option<usize>,
}

/// 读取 `fixtures/docs/expected/<name>`；缺失或非法返回 `None`。
pub fn expected(name: &str) -> Option<Expected> {
    let bytes = fixture::read(&format!("docs/expected/{name}"));
    if bytes.is_empty() {
        return None;
    }
    let value = json::parse(&String::from_utf8(bytes).ok()?)?;
    Expected::from_json(&value)
}

/// T-10 块序列指纹：`SHA-256("fmt:" + format + "\x1c" + sequence)`。
pub fn fingerprint(format: &str, blocks: &[Block]) -> String {
    let mut input = Vec::new();
    input.extend_from_slice(b"fmt:");
    input.extend_from_slice(format.as_bytes());
    input.push(0x1c);
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 {
            input.push(0x1d);
        }
        let (kind, text, level, ordered, lang, cells) = fields(block);
        input.extend_from_slice(kind.as_bytes());
        input.push(0x1f);
        input.extend_from_slice(text.as_bytes());
        input.push(0x1f);
        input.extend_from_slice(level.as_bytes());
        input.push(0x1f);
        input.extend_from_slice(ordered.as_bytes());
        input.push(0x1f);
        input.extend_from_slice(lang.as_bytes());
        input.push(0x1f);
        input.extend_from_slice(cells.join("\u{1e}").as_bytes());
    }
    sha256::hex(&input)
}

fn fields(block: &Block) -> (&'static str, &str, String, String, String, Vec<String>) {
    let (kind, text, level, ordered, lang, cells): (
        &str,
        &str,
        String,
        String,
        String,
        Vec<String>,
    ) = match block {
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
            if *ordered { "1" } else { "0" }.to_owned(),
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
            "",
            String::new(),
            String::new(),
            String::new(),
            cells.clone(),
        ),
    };
    (kind, text, level, ordered, lang, cells)
}

fn text(value: &json::Value) -> Option<String> {
    match value {
        json::Value::String(text) => Some(text.clone()),
        _ => None,
    }
}

fn number(value: &json::Value) -> Option<usize> {
    match value {
        json::Value::Number(value) => Some(*value as usize),
        _ => None,
    }
}

fn strings(value: &json::Value) -> Vec<String> {
    match value {
        json::Value::Array(items) => items.iter().filter_map(text).collect(),
        _ => Vec::new(),
    }
}

fn numbers(value: &json::Value) -> Vec<u8> {
    match value {
        json::Value::Array(items) => items
            .iter()
            .filter_map(|item| number(item).map(|v| v as u8))
            .collect(),
        _ => Vec::new(),
    }
}

fn booleans(value: &json::Value) -> Vec<bool> {
    match value {
        json::Value::Array(items) => items
            .iter()
            .filter_map(|item| match item {
                json::Value::Bool(value) => Some(*value),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    }
}

impl Expected {
    fn from_json(value: &json::Value) -> Option<Expected> {
        let scan = value.get("scan");
        let flag = |key: &str| -> Option<bool> {
            scan.and_then(|node| node.get(key))
                .and_then(|value| match value {
                    json::Value::Bool(value) => Some(*value),
                    _ => None,
                })
        };
        Some(Expected {
            format: value.get("format").and_then(text)?,
            page_count: value.get("page_count").and_then(number).unwrap_or(0),
            block_count: value.get("block_count").and_then(number).unwrap_or(0),
            block_kinds: value.get("block_kinds").map(strings).unwrap_or_default(),
            block_sha256: value
                .get("expected_block_sha256")
                .and_then(text)
                .unwrap_or_default(),
            order_anchors: value.get("order_anchors").map(strings).unwrap_or_default(),
            must_exclude: value.get("must_exclude").map(strings).unwrap_or_default(),
            heading_levels: value.get("heading_levels").map(numbers).unwrap_or_default(),
            list_ordered: value.get("list_ordered").map(booleans).unwrap_or_default(),
            title: value
                .get("metadata")
                .and_then(|node| node.get("title"))
                .and_then(text),
            needs_ocr: flag("needs_ocr"),
            scanned_page_count: scan
                .and_then(|node| node.get("scanned_page_count"))
                .and_then(number),
            text_layer_chars: scan
                .and_then(|node| node.get("text_layer_chars"))
                .and_then(number),
        })
    }
}
