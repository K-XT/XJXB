#![allow(dead_code)]
//! Markdown 行内文本化：链接只留文本、图片 alt 判定、强调标记剥离。

use crate::rules::DECORATIVE_ALT;

/// 行内事件名清单（用于实现自检与文档追溯）。
pub(crate) const INLINE_EVENTS: &[&str] = &[
    "Link",
    "Image",
    "Strong",
    "Emphasis",
    "Strikethrough",
    "InlineCode",
];

/// 链接文本：丢弃 URL。
pub(crate) fn link_text(text: &str) -> String {
    text.to_owned()
}

/// 图片 alt 文本。
pub(crate) fn image_alt(text: &str) -> String {
    text.trim().to_owned()
}

/// 装饰性 alt 判定。
pub(crate) fn is_decorative(alt: &str) -> bool {
    let lower = alt.to_ascii_lowercase();
    DECORATIVE_ALT
        .iter()
        .any(|word| lower.contains(&word.to_ascii_lowercase()))
}

/// 去除强调/行内代码标记残留。
pub(crate) fn strip_markup(text: &str) -> String {
    text.trim_matches(|character| matches!(character, '*' | '_' | '~' | '`'))
        .to_owned()
}
