#![allow(dead_code)]
//! 日志截断与敏感信息遮蔽原语（crate 内私有）。

/// 截断到 32 字符，超出补 `…`。
pub(crate) fn truncate_for_log(value: &str) -> String {
    if value.chars().count() <= 32 {
        return value.to_owned();
    }
    let mut out: String = value.chars().take(32).collect();
    out.push('…');
    out
}

/// 遮蔽后再截断；当前仅保留长度信息，不输出原文。
#[allow(dead_code)]
pub(crate) fn redact(value: &str) -> String {
    format!("<redacted len={}>", value.chars().count())
}
