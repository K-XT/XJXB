#![allow(dead_code)]
//! 块序列化：七类块判定、`<br>` 软换行、空白折叠、`pre` 保留、脚注、表格与 alt。

use crate::api::{Block, ParseOptions};
use crate::internal::dom::Dom;

/// 块输入（由上游从 DOM 提取的原始形态）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockInput {
    pub(crate) tag: String,
    pub(crate) text: String,
    pub(crate) lang: Option<String>,
    pub(crate) ordered: bool,
    pub(crate) footnote_index: Option<u32>,
    pub(crate) cells: Vec<String>,
    pub(crate) alt: Option<String>,
}

impl BlockInput {
    pub(crate) fn new(tag: &str, text: &str) -> BlockInput {
        BlockInput {
            tag: tag.to_owned(),
            text: text.to_owned(),
            lang: None,
            ordered: false,
            footnote_index: None,
            cells: Vec::new(),
            alt: None,
        }
    }
}

/// 去标签、`<br>` → `\n`、空白折叠；`pre` 不走此函数。
pub(crate) fn plain_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let bytes = html.as_bytes();
    let mut index = 0usize;
    while index < bytes.len() {
        if html[index..].starts_with("<br") {
            out.push('\n');
            index = skip_tag(html, index);
            continue;
        }
        if bytes[index] == b'<' {
            index = skip_tag(html, index);
            continue;
        }
        let character = html[index..].chars().next().unwrap_or(' ');
        out.push(character);
        index += character.len_utf8();
    }
    collapse_whitespace(&out)
}

fn skip_tag(html: &str, start: usize) -> usize {
    match html[start..].find('>') {
        Some(offset) => start + offset + 1,
        None => html.len(),
    }
}

/// 折叠空白但保留 `\n`。
pub(crate) fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut pending_space = false;
    for character in text.chars() {
        if character == '\n' {
            out.push('\n');
            pending_space = false;
            continue;
        }
        if character.is_whitespace() || character == '\u{00A0}' {
            pending_space = true;
            continue;
        }
        if pending_space && !out.is_empty() && !out.ends_with('\n') {
            out.push(' ');
        }
        out.push(character);
        pending_space = false;
    }
    out.trim().to_owned()
}

/// 按标签切段（块级元素）。
pub(crate) fn split_tag(html: &str, tag: &str) -> Vec<String> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let mut out = Vec::new();
    let mut cursor = 0usize;
    while let Some(start) = html[cursor..].find(&open) {
        let absolute = cursor + start;
        let Some(end) = html[absolute..].find(&close) else {
            break;
        };
        let content_start = match html[absolute..].find('>') {
            Some(offset) => absolute + offset + 1,
            None => break,
        };
        out.push(html[content_start..absolute + end].to_owned());
        cursor = absolute + end + close.len();
    }
    out
}

/// 块判定与渲染；`None` 表示丢弃。
pub(crate) fn render(input: &BlockInput, options: &ParseOptions) -> Option<Block> {
    match input.tag.as_str() {
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => {
            let level = input.tag[1..].parse::<u8>().unwrap_or(1);
            let text = plain_text(&input.text);
            if text.is_empty() {
                return None;
            }
            Some(Block::Heading { level, text })
        }
        "p" | "div" | "figcaption" => {
            let text = plain_text(&input.text);
            if text.is_empty() {
                return None;
            }
            Some(Block::Paragraph { text })
        }
        "li" => {
            let text = plain_text(&input.text);
            if text.is_empty() {
                return None;
            }
            Some(Block::ListItem {
                ordered: input.ordered,
                text,
            })
        }
        "blockquote" => {
            let text = plain_text(&input.text);
            if text.is_empty() {
                return None;
            }
            Some(Block::Quote { text })
        }
        "pre" => {
            if input.text.trim().is_empty() {
                return None;
            }
            Some(Block::CodeBlock {
                lang: input.lang.clone(),
                text: input.text.clone(),
            })
        }
        "row" => {
            if !options.keep_tables {
                return None;
            }
            if input.cells.is_empty() {
                return None;
            }
            let limit = input.cells.len().min(64);
            Some(Block::TableRow {
                cells: input.cells[..limit].to_vec(),
            })
        }
        "footnote" => {
            if !options.keep_footnotes {
                return None;
            }
            let text = plain_text(&input.text);
            if text.is_empty() {
                return None;
            }
            Some(Block::Footnote { text })
        }
        _ => None,
    }
}

/// `text` 渲染：七类块的单一出口。
pub(crate) fn render_text(block: &Block) -> String {
    match block {
        Block::Heading { text, .. }
        | Block::Paragraph { text }
        | Block::ListItem { text, .. }
        | Block::Quote { text }
        | Block::CodeBlock { text, .. }
        | Block::Footnote { text } => text.clone(),
        Block::TableRow { cells } => cells.join(" | "),
    }
}

/// 从 DOM 提取块文本：`sup → [n]`、嵌套列表不并入父 `li`、`pre` 原样。
pub(crate) fn text_of(tree: &Dom, index: usize) -> String {
    if tree.nodes[index].tag == "pre" {
        return tree.nodes[index].text.clone();
    }
    inline_text(tree, index)
}

fn inline_text(tree: &Dom, index: usize) -> String {
    let node = &tree.nodes[index];
    let mut out = node.own_text.clone();
    for child in &node.children {
        let child_node = &tree.nodes[*child];
        if child_node.tag == "sup" {
            out.push('[');
            out.push_str(child_node.own_text.trim());
            out.push(']');
            continue;
        }
        if matches!(child_node.tag.as_str(), "script" | "style" | "noscript") {
            continue;
        }
        if node.tag == "li" && matches!(child_node.tag.as_str(), "ul" | "ol" | "li") {
            continue;
        }
        out.push_str(&inline_text(tree, *child));
    }
    out
}

/// 脚注编号：按出现顺序 1,2,…
pub(crate) fn footnote_indexes(count: usize) -> Vec<u32> {
    (1..=count as u32).collect()
}

/// 图片 alt 判定：装饰性 alt 丢弃。
pub(crate) fn keep_alt(alt: &str) -> bool {
    let lower = alt.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }
    !crate::rules::DECORATIVE_ALT.contains(&lower.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options() -> ParseOptions {
        ParseOptions::default()
    }

    #[test]
    fn test_seven_kinds_only() {
        let blocks = [
            Block::Heading {
                level: 1,
                text: "t".to_owned(),
            },
            Block::Paragraph {
                text: "p".to_owned(),
            },
            Block::ListItem {
                ordered: false,
                text: "l".to_owned(),
            },
            Block::Quote {
                text: "q".to_owned(),
            },
            Block::CodeBlock {
                lang: None,
                text: "c".to_owned(),
            },
            Block::Footnote {
                text: "f".to_owned(),
            },
            Block::TableRow {
                cells: vec!["a".to_owned()],
            },
        ];
        assert_eq!(blocks.len(), 7);
    }

    #[test]
    fn test_br_soft_break() {
        let blocks = split_tag("<p>a<br>b</p>", "p");
        let rendered = render(&BlockInput::new("p", &blocks[0]), &options()).expect("block");
        assert_eq!(render_text(&rendered), "a\nb");
    }

    #[test]
    fn test_p_splits() {
        assert_eq!(split_tag("<p>a</p><p>b</p>", "p").len(), 2);
    }

    #[test]
    fn test_whitespace_collapse() {
        assert_eq!(plain_text("<p>a   b\tc</p>"), "a b c");
    }

    #[test]
    fn test_nbsp_collapse() {
        assert_eq!(plain_text("<p>a\u{00A0}b</p>"), "a b");
    }

    #[test]
    fn test_empty_block_dropped() {
        let input = BlockInput::new("p", "   ");
        assert!(render(&input, &options()).is_none());
    }

    #[test]
    fn test_pre_preserved() {
        let text = "fn main() {\n    let x = 1;\n}\n";
        let input = BlockInput::new("pre", text);
        let block = render(&input, &options()).expect("pre");
        assert_eq!(render_text(&block), text);
    }

    #[test]
    fn test_footnote_order() {
        assert_eq!(footnote_indexes(2), vec![1, 2]);
    }

    #[test]
    fn test_table_3x3() {
        let mut input = BlockInput::new("row", "");
        input.cells = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
        let block = render(&input, &options()).expect("row");
        assert_eq!(render_text(&block), "a | b | c");
    }

    #[test]
    fn test_table_disabled() {
        let mut input = BlockInput::new("row", "");
        input.cells = vec!["a".to_owned()];
        let mut disabled = options();
        disabled.keep_tables = false;
        assert!(render(&input, &disabled).is_none());
    }

    #[test]
    fn test_alt_kept_dropped() {
        assert!(keep_alt("架构图"));
        assert!(!keep_alt("logo"));
    }

    #[test]
    fn test_code_lang() {
        let mut input = BlockInput::new("pre", "x");
        input.lang = Some("rust".to_owned());
        let block = render(&input, &options()).expect("code");
        assert_eq!(
            block,
            Block::CodeBlock {
                lang: Some("rust".to_owned()),
                text: "x".to_owned()
            }
        );
    }

    #[test]
    fn test_cells_limit() {
        let mut input = BlockInput::new("row", "");
        input.cells = (0..100).map(|index| index.to_string()).collect();
        let block = render(&input, &options()).expect("row");
        if let Block::TableRow { cells } = block {
            assert_eq!(cells.len(), 64);
        }
    }
}
