#![allow(dead_code)]
//! DOM 构建与资源护栏：全 crate 唯一 `use scraper` 点。

use scraper::{ElementRef, Html, Selector};

/// 元素句柄（显式栈遍历用，不暴露第三方类型）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NodeHandle(pub(crate) u32);

/// 元素引用包装。
pub(crate) struct Elem<'d> {
    pub(crate) html: &'d Html,
    pub(crate) handle: NodeHandle,
}

/// 解析 HTML 文档。
pub(crate) fn parse_document(html: &str) -> Html {
    Html::parse_document(html)
}

/// 解析 CSS 选择器；失败返回 `None`，由调用方转 `parse.no_content`。
pub(crate) fn parse_selector(css: &str) -> Option<Selector> {
    Selector::parse(css).ok()
}

/// 用显式栈统计元素节点数与最大深度，避免递归。
pub(crate) fn walk_stats(html: &Html) -> (usize, u16) {
    let mut stack: Vec<(ElementRef<'_>, u16)> = vec![(html.root_element(), 0)];
    let mut count = 0usize;
    let mut max_depth = 0u16;

    while let Some((element, depth)) = stack.pop() {
        count += 1;
        max_depth = max_depth.max(depth);
        for child in element.children().filter_map(ElementRef::wrap) {
            stack.push((child, depth + 1));
        }
    }
    (count, max_depth)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_count_exact() {
        let html = parse_document("<html><body><div><p>x</p><span>y</span></div></body></html>");
        let (count, _) = walk_stats(&html);
        assert_eq!(count, 6, "html/head/body/div/p/span");
    }

    #[test]
    fn test_max_depth_seen() {
        let html = parse_document("<html><body><div><p><span>x</span></p></div></body></html>");
        let (_, depth) = walk_stats(&html);
        assert_eq!(depth, 4);
    }

    #[test]
    fn test_explicit_stack_no_recursion() {
        let mut text = String::from("<html><body>");
        for _ in 0..300 {
            text.push_str("<div>");
        }
        text.push('x');
        let html = parse_document(&text);
        let (count, depth) = walk_stats(&html);
        assert!(count > 300);
        assert!(depth >= 300);
    }

    #[test]
    fn test_selector_smoke() {
        assert!(parse_selector("article").is_some());
        assert!(parse_selector("div[class~=\"body\"]").is_some());
    }
}
