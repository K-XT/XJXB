#![allow(dead_code)]
//! DOCX 元数据：`core.xml` 优先，标题回退首个 Heading/文件名主干。

use crate::api::MetadataSources;

use super::xml::Node;

/// 标题缺失失败明细。
pub(crate) const TITLE_MISSING: &str = "title_missing";

/// DOCX 元数据草稿。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DocxMetadata {
    /// 标题。
    pub(crate) title: String,
    /// 作者。
    pub(crate) byline: Option<String>,
    /// 发布时间。
    pub(crate) published_at: Option<String>,
    /// 语言。
    pub(crate) language: String,
    /// 来源登记。
    pub(crate) sources: MetadataSources,
}

impl Default for DocxMetadata {
    fn default() -> DocxMetadata {
        DocxMetadata {
            title: String::new(),
            byline: None,
            published_at: None,
            language: "und".to_owned(),
            sources: MetadataSources {
                title: "none".to_owned(),
                byline: "none".to_owned(),
                published_at: "none".to_owned(),
                language: "none".to_owned(),
            },
        }
    }
}

/// 解析核心属性：`dc:title`、`dcterms:created` 等本地名。
pub(crate) fn extract(
    core: Option<&Node>,
    heading: Option<&str>,
    hint: Option<&str>,
) -> DocxMetadata {
    let mut result = DocxMetadata {
        language: "und".to_owned(),
        sources: MetadataSources {
            title: "none".to_owned(),
            byline: "none".to_owned(),
            published_at: "none".to_owned(),
            language: "none".to_owned(),
        },
        ..DocxMetadata::default()
    };
    if let Some(root) = core {
        if let Some(value) = find_text(root, "title") {
            result.title = value;
            result.sources.title = "core".to_owned();
        }
        if let Some(value) = find_text(root, "creator") {
            result.byline = Some(value);
            result.sources.byline = "core".to_owned();
        }
        if let Some(value) = find_text(root, "created") {
            result.published_at = Some(value);
            result.sources.published_at = "core".to_owned();
        }
        if let Some(value) = find_text(root, "language") {
            result.language = value;
            result.sources.language = "core".to_owned();
        }
    }
    if result.title.trim().is_empty()
        && let Some(heading) = heading
    {
        result.title = heading.trim().to_owned();
        result.sources.title = "heading".to_owned();
    }
    if result.title.trim().is_empty()
        && let Some(hint) = hint
    {
        let stem = hint
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(hint)
            .rsplit_once('.')
            .map(|(stem, _)| stem)
            .unwrap_or(hint)
            .trim();
        if !stem.is_empty() {
            result.title = stem.to_owned();
            result.sources.title = "filename".to_owned();
        }
    }
    result
}

fn find_text(node: &Node, name: &str) -> Option<String> {
    if node.name == name {
        let text = node.deep_text().trim().to_owned();
        if !text.is_empty() {
            return Some(text);
        }
    }
    node.children
        .iter()
        .find_map(|child| find_text(child, name))
}
