#![allow(dead_code)]
//! 三格式元数据兜底：标题优先级、来源登记与 `title_missing` 判定。

use crate::api::{Metadata, MetadataSources};

/// 元数据草稿。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MetadataDraft {
    /// 标题。
    pub(crate) title: String,
    /// 作者。
    pub(crate) byline: Option<String>,
    /// 发布时间。
    pub(crate) published_at: Option<String>,
    /// 语言。
    pub(crate) language: String,
    /// 来源。
    pub(crate) sources: MetadataSources,
}

impl Default for MetadataDraft {
    fn default() -> MetadataDraft {
        MetadataDraft {
            title: String::new(),
            byline: None,
            published_at: None,
            language: "und".to_owned(),
            sources: empty_sources(),
        }
    }
}

/// 空来源登记。
pub(crate) fn empty_sources() -> MetadataSources {
    MetadataSources {
        title: "none".to_owned(),
        byline: "none".to_owned(),
        published_at: "none".to_owned(),
        language: "none".to_owned(),
    }
}

/// 标题兜底：显式标题 → 文件名主干 → 失败（空串）。
pub(crate) fn fallback_title(explicit: Option<&str>, hint: Option<&str>) -> (String, &'static str) {
    if let Some(title) = explicit.map(str::trim).filter(|title| !title.is_empty()) {
        return (title.to_owned(), "document");
    }
    if let Some(hint) = hint {
        let stem = hint
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or(hint)
            .rsplit_once('.')
            .map(|(stem, _)| stem)
            .unwrap_or(hint)
            .trim();
        if !stem.is_empty() {
            return (stem.to_owned(), "filename");
        }
    }
    (String::new(), "none")
}

/// 草稿转公共元数据。
pub(crate) fn into_metadata(draft: MetadataDraft) -> Metadata {
    Metadata {
        title: draft.title,
        byline: draft.byline,
        published_at: draft.published_at,
        language: draft.language,
    }
}
