#![allow(dead_code)]
//! 预检：在 DOM 构建前用 O(n) 扫描止损（L2），不替代 L3 的最终深度判定。

use crate::api::{FailureCode, ParseOptions};

/// 标签数量与括号式深度上界检查。
pub(crate) fn check_upper_bounds(text: &str, options: &ParseOptions) -> Result<(), FailureCode> {
    let tag_count = text.bytes().filter(|byte| *byte == b'<').count();
    if tag_count > options.max_nodes {
        return Err(FailureCode::TooLarge);
    }

    let limit = i64::from(options.max_depth) * 4;
    let mut depth = 0i64;
    let mut max_depth = 0i64;

    for segment in text.split('<').skip(1) {
        let trimmed = segment.trim_start();
        if trimmed.starts_with('!') || trimmed.starts_with('?') {
            continue;
        }
        if trimmed.starts_with('/') {
            depth -= 1;
            if depth < 0 {
                depth = 0;
            }
        } else {
            depth += 1;
            max_depth = max_depth.max(depth);
        }
    }

    if max_depth > limit {
        return Err(FailureCode::TooDeep);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> ParseOptions {
        ParseOptions::default()
    }

    #[test]
    fn test_tag_upper_bound() {
        let text = "<br>".repeat(200_001);
        assert_eq!(
            check_upper_bounds(&text, &options()).unwrap_err(),
            FailureCode::TooLarge
        );
    }

    #[test]
    fn test_depth_upper_bound() {
        let text = "<div>".repeat(1_025);
        assert_eq!(
            check_upper_bounds(&text, &options()).unwrap_err(),
            FailureCode::TooDeep
        );
    }

    #[test]
    fn test_wide_tree() {
        let text = "<br>".repeat(100);
        assert!(check_upper_bounds(&text, &options()).is_ok());
    }
}
