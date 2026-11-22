#![allow(dead_code)]
//! DOM 构建与自有树模型：全 crate 唯一的第三方 DOM 依赖点。

use scraper::{ElementRef, Html, Selector, node::Node};

use crate::rules::{BLOCK_TAGS, PUNCT_SET};

/// 元素句柄。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NodeHandle(pub(crate) u32);

/// 元素引用包装。
pub(crate) struct Elem<'d> {
    pub(crate) html: &'d Html,
    pub(crate) handle: NodeHandle,
}

/// 自有树节点：索引即文档先序；聚合字段为整棵子树口径。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DomNode {
    pub(crate) tag: String,
    pub(crate) class: String,
    pub(crate) text: String,
    pub(crate) own_text: String,
    pub(crate) class_words: Vec<String>,
    pub(crate) id: String,
    pub(crate) role: Option<String>,
    pub(crate) aria_label: Option<String>,
    pub(crate) aria_hidden: bool,
    pub(crate) hidden: bool,
    pub(crate) style_hidden: bool,
    pub(crate) itemprop: Option<String>,
    pub(crate) rel: Option<String>,
    pub(crate) lang: Option<String>,
    pub(crate) datetime: Option<String>,
    pub(crate) alt: Option<String>,
    pub(crate) cells: Vec<String>,
    pub(crate) is_link: bool,
    pub(crate) parent: Option<usize>,
    pub(crate) depth: u16,
    pub(crate) children: Vec<usize>,
    pub(crate) block_children: usize,
    pub(crate) total: usize,
    pub(crate) link_chars: usize,
    pub(crate) space: usize,
    pub(crate) punct: usize,
    pub(crate) link_punct: usize,
    pub(crate) tags: usize,
    pub(crate) has_heading: bool,
    pub(crate) has_author: bool,
    pub(crate) has_time: bool,
    pub(crate) data_ad: bool,
}

impl DomNode {
    /// 非链接非空白字符数。
    pub(crate) fn plain(&self) -> usize {
        self.total
            .saturating_sub(self.link_chars)
            .saturating_sub(self.space)
    }

    /// `plain` 中的标点字符数。
    pub(crate) fn plain_punct(&self) -> usize {
        self.punct.saturating_sub(self.link_punct)
    }

    /// 链接密度（百分比，0..=100）。
    pub(crate) fn link_density(&self) -> u8 {
        ((self.link_chars * 100) / self.total.max(1)).min(100) as u8
    }

    /// 区域属性词：`class`/`id`/`role`/`aria-label` 整词合并。
    pub(crate) fn attribute_words(&self) -> Vec<String> {
        let mut words = self.class_words.clone();
        append_words(&mut words, &self.id);
        if let Some(role) = &self.role {
            append_words(&mut words, role);
        }
        if let Some(label) = &self.aria_label {
            append_words(&mut words, label);
        }
        words
    }
}

/// 原始元数据信号。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RawMeta {
    pub(crate) og_title: Option<String>,
    pub(crate) title_tag: Option<String>,
    pub(crate) h1: Vec<String>,
    pub(crate) meta_author: Option<String>,
    pub(crate) rel_author: Option<String>,
    pub(crate) class_author: Option<String>,
    pub(crate) bio_author: Option<String>,
    pub(crate) og_time: Option<String>,
    pub(crate) time_tag: Option<String>,
    pub(crate) html_lang: Option<String>,
    pub(crate) meta_lang: Option<String>,
}

/// 自有文档树。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Dom {
    pub(crate) nodes: Vec<DomNode>,
    pub(crate) meta: RawMeta,
    pub(crate) page_text: String,
    pub(crate) node_count: usize,
    pub(crate) max_depth_seen: u16,
}

impl Dom {
    /// 是否 `ancestor` 的后代（不含自身）。
    pub(crate) fn is_descendant(&self, index: usize, ancestor: usize) -> bool {
        let mut cursor = self.nodes[index].parent;
        while let Some(parent) = cursor {
            if parent == ancestor {
                return true;
            }
            cursor = self.nodes[parent].parent;
        }
        false
    }

    /// 祖先链上是否存在某标签（不含自身）。
    pub(crate) fn has_ancestor_tag(&self, index: usize, tag: &str) -> bool {
        let mut cursor = self.nodes[index].parent;
        while let Some(parent) = cursor {
            if self.nodes[parent].tag == tag {
                return true;
            }
            cursor = self.nodes[parent].parent;
        }
        false
    }
}

/// 解析 HTML 文档。
pub(crate) fn parse_document(html: &str) -> Html {
    Html::parse_document(html)
}

/// 解析 CSS 选择器；失败返回 `None`（调用方跳过，不 panic）。
pub(crate) fn parse_selector(css: &str) -> Option<Selector> {
    Selector::parse(css).ok()
}

/// 显式栈统计元素节点数与最大深度（`html` 为 0）。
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

/// 构建自有树：文档先序索引 + 子树聚合。
pub(crate) fn build(html: &Html) -> Dom {
    let mut nodes: Vec<DomNode> = Vec::new();
    let mut stack: Vec<(ElementRef<'_>, Option<usize>, u16)> = vec![(html.root_element(), None, 0)];
    let mut max_depth_seen = 0u16;

    while let Some((element, parent, depth)) = stack.pop() {
        let index = nodes.len();
        if let Some(parent_index) = parent {
            nodes[parent_index].children.push(index);
        }
        let tag = element.value().name().to_ascii_lowercase();
        let class = element.value().attr("class").unwrap_or("").to_owned();
        let style = element
            .value()
            .attr("style")
            .unwrap_or("")
            .to_ascii_lowercase();
        let (total, space, punct) = own_text_stats(&element);
        let text = element.text().collect::<String>();
        let own_text = direct_text(&element);
        let cells = if tag == "tr" {
            row_cells(&element)
        } else {
            Vec::new()
        };
        let class_words = split_words(&class);
        let itemprop = element.value().attr("itemprop").map(str::to_owned);
        let rel = element.value().attr("rel").map(str::to_owned);
        let has_heading = matches!(tag.as_str(), "h1" | "h2" | "h3" | "h4" | "h5" | "h6");
        let has_author = class_words
            .iter()
            .any(|word| word == "author" || word == "byline")
            || itemprop.as_deref() == Some("author")
            || rel.as_deref() == Some("author");
        let has_time = tag == "time"
            || class_words
                .iter()
                .any(|word| matches!(word.as_str(), "time" | "date" | "published" | "pubdate"));
        let data_ad = element.value().attr("data-ad").is_some()
            || element.value().attr("data-ad-slot").is_some();
        nodes.push(DomNode {
            class_words,
            class,
            text,
            own_text,
            id: element.value().attr("id").unwrap_or("").to_owned(),
            role: element.value().attr("role").map(str::to_owned),
            aria_label: element.value().attr("aria-label").map(str::to_owned),
            aria_hidden: element.value().attr("aria-hidden") == Some("true"),
            hidden: element.value().attr("hidden").is_some(),
            style_hidden: style.contains("display:none")
                || style.contains("display: none")
                || style.contains("visibility:hidden")
                || style.contains("visibility: hidden"),
            itemprop,
            rel,
            lang: element.value().attr("lang").map(str::to_owned),
            datetime: element.value().attr("datetime").map(str::to_owned),
            alt: element.value().attr("alt").map(str::to_owned),
            cells,
            is_link: tag == "a",
            tag,
            parent,
            depth,
            children: Vec::new(),
            block_children: 0,
            total,
            link_chars: 0,
            space,
            punct,
            link_punct: 0,
            tags: 0,
            has_heading,
            has_author,
            has_time,
            data_ad,
        });
        max_depth_seen = max_depth_seen.max(depth);

        let children: Vec<ElementRef<'_>> =
            element.children().filter_map(ElementRef::wrap).collect();
        for child in children.iter().rev() {
            let child_tag = child.value().name().to_ascii_lowercase();
            if BLOCK_TAGS.contains(&child_tag.as_str()) {
                nodes[index].block_children += 1;
            }
            stack.push((*child, Some(index), depth + 1));
        }
    }

    aggregate(&mut nodes);
    let page_text = nodes
        .first()
        .map(|node| node.text.clone())
        .unwrap_or_default();
    Dom {
        node_count: nodes.len(),
        max_depth_seen,
        nodes,
        meta: collect_meta(html),
        page_text,
    }
}

fn aggregate(nodes: &mut [DomNode]) {
    for index in (0..nodes.len()).rev() {
        if nodes[index].is_link {
            nodes[index].link_chars = nodes[index].total;
            nodes[index].link_punct = nodes[index].punct;
        }
        let Some(parent) = nodes[index].parent else {
            continue;
        };
        let total = nodes[index].total;
        let link = nodes[index].link_chars;
        let space = nodes[index].space;
        let punct = nodes[index].punct;
        let link_punct = nodes[index].link_punct;
        let tags = nodes[index].tags;
        let heading = nodes[index].has_heading;
        let author = nodes[index].has_author;
        let time = nodes[index].has_time;
        let parent_node = &mut nodes[parent];
        parent_node.total += total;
        parent_node.link_chars += link;
        parent_node.space += space;
        parent_node.punct += punct;
        parent_node.link_punct += link_punct;
        parent_node.tags += 1 + tags;
        parent_node.has_heading |= heading;
        parent_node.has_author |= author;
        parent_node.has_time |= time;
    }
}

fn direct_text(element: &ElementRef<'_>) -> String {
    let mut out = String::new();
    for child in element.children() {
        if let Node::Text(text) = child.value() {
            out.push_str(text);
        }
    }
    out
}

fn own_text_stats(element: &ElementRef<'_>) -> (usize, usize, usize) {
    let mut total = 0usize;
    let mut space = 0usize;
    let mut punct = 0usize;
    for child in element.children() {
        if let Node::Text(text) = child.value() {
            for character in text.chars() {
                total += 1;
                if character.is_whitespace() || character == '\u{00A0}' {
                    space += 1;
                }
                if PUNCT_SET.contains(&character) {
                    punct += 1;
                }
            }
        }
    }
    (total, space, punct)
}

fn row_cells(element: &ElementRef<'_>) -> Vec<String> {
    let Some(selector) = parse_selector("td, th") else {
        return Vec::new();
    };
    element
        .select(&selector)
        .map(|cell| cell.text().collect::<String>().trim().to_owned())
        .collect()
}

fn split_words(value: &str) -> Vec<String> {
    value
        .split(|character: char| character.is_whitespace() || matches!(character, '-' | '_' | '.'))
        .filter(|word| !word.is_empty())
        .map(str::to_ascii_lowercase)
        .collect()
}

fn append_words(words: &mut Vec<String>, value: &str) {
    words.extend(split_words(value));
}

fn collect_meta(html: &Html) -> RawMeta {
    RawMeta {
        og_title: attr_content(html, "meta[property=\"og:title\"]"),
        title_tag: first_text(html, "title"),
        h1: select_texts(html, "h1"),
        meta_author: attr_content(html, "meta[name=\"author\"]"),
        rel_author: first_text(html, "[rel=\"author\"]"),
        class_author: first_text(html, "[class~=\"author\"]"),
        bio_author: first_text(html, "[class~=\"bio\"]"),
        og_time: attr_content(html, "meta[property=\"article:published_time\"]"),
        time_tag: first_attr(html, "time[datetime]", "datetime"),
        html_lang: first_attr(html, "html", "lang"),
        meta_lang: attr_content(html, "meta[http-equiv=\"content-language\"]"),
    }
}

fn first_attr(html: &Html, css: &str, name: &str) -> Option<String> {
    let selector = parse_selector(css)?;
    html.select(&selector)
        .next()
        .and_then(|element| element.value().attr(name).map(str::to_owned))
        .filter(|text| !text.trim().is_empty())
}

fn first_text(html: &Html, css: &str) -> Option<String> {
    let selector = parse_selector(css)?;
    html.select(&selector)
        .next()
        .map(|element| element.text().collect::<String>().trim().to_owned())
        .filter(|text| !text.is_empty())
}

fn select_texts(html: &Html, css: &str) -> Vec<String> {
    let Some(selector) = parse_selector(css) else {
        return Vec::new();
    };
    html.select(&selector)
        .map(|element| element.text().collect::<String>().trim().to_owned())
        .filter(|text| !text.is_empty())
        .collect()
}

fn attr_content(html: &Html, css: &str) -> Option<String> {
    let selector = parse_selector(css)?;
    html.select(&selector)
        .next()
        .and_then(|element| element.value().attr("content").map(str::to_owned))
        .filter(|text| !text.trim().is_empty())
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
