#![allow(dead_code)]
//! 元数据识别：标题/作者/时间/语言的固定优先级与来源登记（优先级只看信号类型）。

use crate::api::{Metadata, MetadataSources, Warning, WarningCode};

const AUTHOR_MAX: usize = 100;
const DEFAULT_YEAR_MAX: u16 = 2100;

/// 元数据输入。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MetadataInput {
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
    pub(crate) reference_year: Option<u16>,
}

/// 元数据抽取结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct MetadataResult {
    pub(crate) metadata: Metadata,
    pub(crate) sources: MetadataSources,
    pub(crate) warnings: Vec<Warning>,
}

/// 选择标题并登记来源。
pub(crate) fn select_title(input: &MetadataInput) -> (Option<String>, &'static str) {
    if let Some(value) = input
        .og_title
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return (Some(strip_suffix(value)), "og:title");
    }
    if input.h1.len() == 1 {
        let value = input.h1[0].trim();
        if !value.is_empty() {
            return (Some(strip_suffix(value)), "h1");
        }
    }
    if let Some(value) = input
        .title_tag
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return (Some(strip_suffix(value)), "title");
    }
    (None, "none")
}

fn strip_suffix(title: &str) -> String {
    let trimmed = title.trim();
    match trimmed.rsplit_once(" - ") {
        Some((head, _tail)) => head.trim().to_owned(),
        None => trimmed.to_owned(),
    }
}

/// 选择作者并登记来源。
pub(crate) fn select_author(input: &MetadataInput) -> (Option<String>, &'static str) {
    let candidates = [
        (input.meta_author.as_deref(), "meta:author"),
        (input.rel_author.as_deref(), "rel:author"),
        (input.class_author.as_deref(), "class:author"),
        (input.bio_author.as_deref(), "bio:author"),
    ];
    for (value, source) in candidates {
        if let Some(text) = value {
            let cleaned = normalize_author(text);
            if !cleaned.is_empty() {
                return (Some(cleaned), source);
            }
        }
    }
    (None, "none")
}

fn normalize_author(value: &str) -> String {
    let trimmed = value.trim();
    let cleaned = trimmed
        .strip_prefix("By ")
        .or_else(|| trimmed.strip_prefix("by "))
        .or_else(|| trimmed.strip_prefix("作者："))
        .or_else(|| trimmed.strip_prefix("作者:"))
        .unwrap_or(trimmed)
        .trim();
    cleaned.chars().take(AUTHOR_MAX).collect()
}

/// 选择时间并校验；非法返回 `None` 且产生告警。
pub(crate) fn select_time(input: &MetadataInput) -> (Option<String>, bool) {
    let candidates = [input.og_time.as_deref(), input.time_tag.as_deref()];
    for value in candidates {
        if let Some(text) = value
            && valid_timestamp(text, input.reference_year)
        {
            return (Some(text.trim().to_owned()), false);
        }
    }
    let had_signal = input
        .og_time
        .as_deref()
        .or(input.time_tag.as_deref())
        .is_some();
    (None, had_signal)
}

fn valid_timestamp(value: &str, reference_year: Option<u16>) -> bool {
    let trimmed = value.trim();
    let Some(year) = trimmed.get(0..4).and_then(|text| text.parse::<u16>().ok()) else {
        return false;
    };
    let max = reference_year.map_or(DEFAULT_YEAR_MAX, |year| year.saturating_add(1));
    if year < 1970 || year > max {
        return false;
    }
    let Some(rest) = trimmed.get(4..10) else {
        return false;
    };
    if !rest.starts_with('-') {
        return false;
    }
    let parts: Vec<&str> = rest[1..].split('-').collect();
    if parts.len() != 2 {
        return false;
    }
    let (Some(month), Some(day)) = (parts[0].parse::<u32>().ok(), parts[1].parse::<u32>().ok())
    else {
        return false;
    };
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

/// 选择语言并登记来源。
pub(crate) fn select_language(input: &MetadataInput) -> (String, &'static str) {
    if let Some(value) = input
        .html_lang
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return (value.trim().to_ascii_lowercase(), "html:lang");
    }
    if let Some(value) = input
        .meta_lang
        .as_deref()
        .filter(|value| !value.trim().is_empty())
    {
        return (value.trim().to_ascii_lowercase(), "meta:lang");
    }
    ("und".to_owned(), "default")
}

/// 统一抽取；四键来源恒存在。
pub(crate) fn extract(input: &MetadataInput) -> MetadataResult {
    let (title, title_source) = select_title(input);
    let (byline, byline_source) = select_author(input);
    let (published_at, invalid_time) = select_time(input);
    let (language, language_source) = select_language(input);

    let mut warnings = Vec::new();
    if byline.is_none() {
        warnings.push(Warning {
            code: WarningCode::AuthorMissing,
            detail: None,
            count: 1,
        });
    }
    if invalid_time {
        warnings.push(Warning {
            code: WarningCode::PublishedAtInvalid,
            detail: None,
            count: 1,
        });
    }

    MetadataResult {
        metadata: Metadata {
            title: title.unwrap_or_default(),
            byline,
            published_at,
            language,
        },
        sources: MetadataSources {
            title: title_source.to_owned(),
            byline: byline_source.to_owned(),
            published_at: if input.og_time.is_some() {
                "og:published_time".to_owned()
            } else if input.time_tag.is_some() {
                "time:datetime".to_owned()
            } else {
                "none".to_owned()
            },
            language: language_source.to_owned(),
        },
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> MetadataInput {
        MetadataInput::default()
    }

    #[test]
    fn test_title_og_first() {
        let mut input = base();
        input.og_title = Some("OG".to_owned());
        input.title_tag = Some("TAG".to_owned());
        assert_eq!(select_title(&input).0.as_deref(), Some("OG"));
    }

    #[test]
    fn test_title_h1_unique() {
        let mut input = base();
        input.h1 = vec!["唯一标题".to_owned()];
        assert_eq!(select_title(&input).0.as_deref(), Some("唯一标题"));
        input.h1.push("第二个".to_owned());
        input.title_tag = Some("回退".to_owned());
        assert_eq!(select_title(&input).0.as_deref(), Some("回退"));
    }

    #[test]
    fn test_title_suffix_last() {
        let mut input = base();
        input.title_tag = Some("标题 - 站点 - 栏目".to_owned());
        assert_eq!(select_title(&input).0.as_deref(), Some("标题 - 站点"));
    }

    #[test]
    fn test_title_missing() {
        assert_eq!(select_title(&base()).0, None);
    }

    #[test]
    fn test_author_prefix_stripped() {
        let mut input = base();
        input.meta_author = Some("By Alice".to_owned());
        assert_eq!(select_author(&input).0.as_deref(), Some("Alice"));
        assert!(!select_author(&input).0.unwrap().contains("By "));
    }

    #[test]
    fn test_author_missing_none() {
        let result = extract(&base());
        assert!(result.metadata.byline.is_none());
        assert!(
            result
                .warnings
                .iter()
                .any(|warning| warning.code == WarningCode::AuthorMissing)
        );
    }

    #[test]
    fn test_author_bio_fills() {
        let mut input = base();
        input.bio_author = Some("张三".to_owned());
        assert_eq!(select_author(&input).0.as_deref(), Some("张三"));
    }

    #[test]
    fn test_time_offset_kept() {
        let mut input = base();
        input.og_time = Some("2026-11-21T10:00:00+08:00".to_owned());
        assert_eq!(
            select_time(&input).0.as_deref(),
            Some("2026-11-21T10:00:00+08:00")
        );
    }

    #[test]
    fn test_time_invalid() {
        for value in ["昨天", "9999-99-99", "1969-12-31"] {
            let mut input = base();
            input.og_time = Some(value.to_owned());
            assert!(select_time(&input).0.is_none(), "{value}");
        }
    }

    #[test]
    fn test_language_pass_through() {
        let mut input = base();
        input.html_lang = Some("ZH-CN".to_owned());
        assert_eq!(select_language(&input).0, "zh-cn");
    }

    #[test]
    fn test_language_und() {
        assert_eq!(select_language(&base()).0, "und");
    }

    #[test]
    fn test_sources_four_keys() {
        let mut input = base();
        input.og_title = Some("t".to_owned());
        input.og_time = Some("2026-11-21".to_owned());
        let result = extract(&input);
        assert!(!result.sources.title.is_empty());
        assert!(!result.sources.byline.is_empty());
        assert!(!result.sources.published_at.is_empty());
        assert!(!result.sources.language.is_empty());
    }
}
