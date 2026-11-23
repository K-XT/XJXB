#![allow(dead_code)]
//! 格式嗅探与分派：只判定，不解析；魔数优先于声明。

use crate::api::ParseOptions;

/// 分派决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FormatDecision {
    /// 空输入。
    Empty,
    /// HTML（T-09 原路径）。
    Html,
    /// PDF。
    Pdf,
    /// DOCX。
    Docx,
    /// Markdown。
    Markdown,
    /// 未知或不支持。
    Unknown,
}

/// 分派结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Dispatch {
    /// 最终决策。
    pub(crate) decision: FormatDecision,
    /// 魔数与声明冲突。
    pub(crate) declaration_mismatch: bool,
}

/// 判定输入格式。
pub(crate) fn dispatch(
    bytes: &[u8],
    options: &ParseOptions,
    content_type: Option<&str>,
) -> Dispatch {
    let hint = options.format_hint.as_deref();
    let declared = content_type.unwrap_or("").to_ascii_lowercase();
    let hint_lower = hint.unwrap_or("").to_ascii_lowercase();

    if is_empty(bytes) {
        return Dispatch {
            decision: FormatDecision::Empty,
            declaration_mismatch: false,
        };
    }

    let head = strip_bom(bytes);
    if head.starts_with(b"%PDF-") {
        let mismatch = !(declared.is_empty() || declared.contains("pdf"))
            || (!hint_lower.is_empty() && !hint_lower.ends_with(".pdf"));
        return Dispatch {
            decision: FormatDecision::Pdf,
            declaration_mismatch: mismatch,
        };
    }

    if head.starts_with(b"PK\x03\x04") {
        let has_content_types = contains(head, b"[Content_Types].xml");
        let has_document = contains(head, b"word/document.xml");
        if has_content_types && has_document {
            let mismatch = !(declared.is_empty()
                || declared.contains("docx")
                || declared.contains("officedocument"))
                || (!hint_lower.is_empty() && !hint_lower.ends_with(".docx"));
            return Dispatch {
                decision: FormatDecision::Docx,
                declaration_mismatch: mismatch,
            };
        }
        return Dispatch {
            decision: FormatDecision::Unknown,
            declaration_mismatch: false,
        };
    }

    if head.starts_with(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1") {
        return Dispatch {
            decision: FormatDecision::Unknown,
            declaration_mismatch: false,
        };
    }

    let declared_html =
        declared.contains("html") || hint_lower.ends_with(".html") || hint_lower.ends_with(".htm");
    if declared_html || looks_like_html(head) {
        return Dispatch {
            decision: FormatDecision::Html,
            declaration_mismatch: false,
        };
    }

    let Ok(text) = std::str::from_utf8(head) else {
        return Dispatch {
            decision: FormatDecision::Unknown,
            declaration_mismatch: false,
        };
    };
    let declared_markdown = declared.contains("markdown") || hint_lower.ends_with(".md");
    if declared_markdown || looks_like_markdown(text) {
        return Dispatch {
            decision: FormatDecision::Markdown,
            declaration_mismatch: false,
        };
    }

    Dispatch {
        decision: FormatDecision::Unknown,
        declaration_mismatch: false,
    }
}

fn strip_bom(bytes: &[u8]) -> &[u8] {
    bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes)
}

fn is_empty(bytes: &[u8]) -> bool {
    strip_bom(bytes)
        .iter()
        .all(|byte| byte.is_ascii_whitespace())
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn looks_like_html(bytes: &[u8]) -> bool {
    let window = &bytes[..bytes.len().min(4_096)];
    let mut index = 0usize;
    while index + 1 < window.len() {
        if window[index] == b'<' {
            let next = window[index + 1];
            if next.is_ascii_alphabetic() || next == b'!' || next == b'/' {
                return true;
            }
        }
        index += 1;
    }
    false
}

fn looks_like_markdown(text: &str) -> bool {
    let window: String = text.chars().take(4_096).collect();
    for line in window.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#')
            && trimmed
                .chars()
                .nth(1)
                .is_some_and(|ch| ch == ' ' || ch == '\t')
        {
            return true;
        }
        if trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed.starts_with("+ ")
            || trimmed.starts_with('>')
            || trimmed.starts_with("```")
            || trimmed.starts_with("~~~")
        {
            return true;
        }
        if trimmed.contains('|') && trimmed.contains("---") {
            return true;
        }
        if !line.trim().is_empty()
            && (line.chars().all(|ch| ch == '=') || line.chars().all(|ch| ch == '-'))
        {
            return true;
        }
    }
    false
}
