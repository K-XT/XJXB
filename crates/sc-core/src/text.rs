//! 归一化原语（crate 内私有，不进公共 API）。

/// 去除首尾空白。
pub(crate) fn trim(value: &str) -> &str {
    value.trim()
}

/// 按 Unicode 标量值计数。
pub(crate) fn char_count(value: &str) -> usize {
    value.chars().count()
}

/// 小写映射（非 casefold，U-5 裁决）。
pub(crate) fn fold_case(value: &str) -> String {
    value.to_lowercase()
}

/// 把内部连续空白折叠为单个空格。
pub(crate) fn collapse_whitespace(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut in_space = false;
    for character in value.chars() {
        if character.is_whitespace() {
            if !in_space {
                out.push(' ');
                in_space = true;
            }
        } else {
            out.push(character);
            in_space = false;
        }
    }
    out
}

/// 展示截断：`c ≤ 32` 原样；`c ≥ 33` 取前 32 字符加 `…`。
pub(crate) fn truncate_display(value: &str) -> String {
    if char_count(value) <= 32 {
        return value.to_owned();
    }
    let mut out: String = value.chars().take(32).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_at_32_keeps_original() {
        let value = "a".repeat(32);
        assert_eq!(truncate_display(&value), value);
    }

    #[test]
    fn truncate_at_33_adds_ellipsis() {
        let value = "a".repeat(33);
        let truncated = truncate_display(&value);
        assert_eq!(char_count(&truncated), 33);
        assert!(truncated.ends_with('…'));
    }

    #[test]
    fn char_count_uses_scalar_values() {
        assert_eq!(char_count("增长"), 2);
        assert_eq!(char_count("a增长"), 3);
    }

    #[test]
    fn collapse_whitespace_reduces_runs() {
        assert_eq!(
            collapse_whitespace("machine \t\n learning"),
            "machine learning"
        );
    }

    #[test]
    fn fold_case_lowercases() {
        assert_eq!(fold_case("GROWTH"), "growth");
    }

    #[test]
    fn trim_removes_edges() {
        assert_eq!(trim("  增长  "), "增长");
    }
}
