#![allow(dead_code)]
//! 文本原语：空白、计数、32 字符截断与 `text` 渲染（单一实现点）。

use crate::api::Block;

/// 去首尾空白。
pub(crate) fn trim(value: &str) -> &str {
    value.trim()
}

/// 折叠连续空白为单个空格（保留换行）。
pub(crate) fn collapse(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut pending = false;
    for character in value.chars() {
        if character == '\n' {
            out.push('\n');
            pending = false;
            continue;
        }
        if character.is_whitespace() || character == '\u{00A0}' {
            pending = true;
            continue;
        }
        if pending && !out.is_empty() && !out.ends_with('\n') {
            out.push(' ');
        }
        out.push(character);
        pending = false;
    }
    out.trim().to_owned()
}

/// 按 Unicode 标量计数。
pub(crate) fn char_count(value: &str) -> usize {
    value.chars().count()
}

/// 截断到 32 字符并补 `…`；按 `char` 而非字节。
pub(crate) fn truncate32(value: &str) -> String {
    if char_count(value) <= 32 {
        return value.to_owned();
    }
    let mut out: String = value.chars().take(32).collect();
    out.push('…');
    out
}

/// 块序列 → 纯文本（块间 `\n`）。
pub(crate) fn render_text(blocks: &[Block]) -> String {
    let mut out = String::new();
    for block in blocks {
        if !out.is_empty() {
            out.push('\n');
        }
        match block {
            Block::Heading { text, .. }
            | Block::Paragraph { text }
            | Block::ListItem { text, .. }
            | Block::Quote { text }
            | Block::CodeBlock { text, .. }
            | Block::Footnote { text } => out.push_str(text),
            Block::TableRow { cells } => out.push_str(&cells.join(" | ")),
        }
    }
    out
}
