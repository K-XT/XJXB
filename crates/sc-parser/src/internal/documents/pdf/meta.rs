#![allow(dead_code)]
//! PDF 元数据：`/Info` 优先，`/Lang` 与文件名主干兜底；不伪造字符。

use crate::api::MetadataSources;

use super::object::{PdfDocument, PdfValue, dict_name};
use super::stream::decode_filters;

/// 标题缺失失败明细。
pub(crate) const TITLE_MISSING: &str = "title_missing";

/// PDF 元数据草稿。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PdfMetadata {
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

impl Default for PdfMetadata {
    fn default() -> PdfMetadata {
        PdfMetadata {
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

/// 提取元数据；标题缺失时用文件名主干兜底。
pub(crate) fn extract(document: &PdfDocument, hint: Option<&str>) -> PdfMetadata {
    let info = document
        .trailer
        .get("Info")
        .and_then(|value| document.resolve(value));
    let info = match info {
        Some(PdfValue::Dict(dict)) => Some(dict),
        _ => None,
    };
    let mut title = String::new();
    let mut byline = None;
    let mut published_at = None;
    let mut language = String::new();
    let mut sources = MetadataSources {
        title: "none".to_owned(),
        byline: "none".to_owned(),
        published_at: "none".to_owned(),
        language: "none".to_owned(),
    };

    if let Some(dict) = info {
        if let Some(text) = dict.get("Title").and_then(pdf_text) {
            title = text;
            sources.title = "info".to_owned();
        }
        if let Some(text) = dict.get("Author").and_then(pdf_text) {
            byline = Some(text);
            sources.byline = "info".to_owned();
        }
        if let Some(text) = dict.get("CreationDate").and_then(pdf_text) {
            published_at = Some(text);
            sources.published_at = "info".to_owned();
        }
    }

    let catalog = document
        .trailer
        .get("Root")
        .and_then(|value| document.resolve(value));
    if let Some(PdfValue::Dict(catalog)) = catalog
        && let Some(value) = dict_name(catalog, "Lang")
    {
        language = value.to_owned();
        sources.language = "catalog".to_owned();
    }

    if title.trim().is_empty()
        && let Some(text) = xmp_title(document)
    {
        title = text;
        sources.title = "xmp".to_owned();
    }

    if title.trim().is_empty()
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
            title = stem.to_owned();
            sources.title = "filename".to_owned();
        }
    }
    if language.is_empty() {
        language = "und".to_owned();
    }
    PdfMetadata {
        title,
        byline,
        published_at,
        language,
        sources,
    }
}

fn xmp_title(document: &PdfDocument) -> Option<String> {
    let catalog = document
        .trailer
        .get("Root")
        .and_then(|value| document.resolve(value))?;
    let PdfValue::Dict(catalog) = catalog else {
        return None;
    };
    let metadata = catalog
        .get("Metadata")
        .and_then(|value| document.resolve(value))?;
    let PdfValue::Stream { dict, data } = metadata else {
        return None;
    };
    let filters = match dict.get("Filter") {
        Some(PdfValue::Name(name)) => vec![name.clone()],
        Some(PdfValue::Array(items)) => items
            .iter()
            .filter_map(|item| match item {
                PdfValue::Name(name) => Some(name.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    let decoded = decode_filters(data, &filters).ok()?;
    let text = std::str::from_utf8(&decoded).ok()?;
    let start = text.find("<dc:title")?;
    let after = text.get(start..)?;
    let item = after.find("<rdf:li")?;
    let value_start = after.get(item..)?.find('>')? + item + 1;
    let value_end = after.get(value_start..)?.find("</rdf:li>")? + value_start;
    let value = after.get(value_start..value_end)?.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_owned())
    }
}

fn pdf_text(value: &PdfValue) -> Option<String> {
    let PdfValue::String(bytes) = value else {
        return None;
    };
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let pairs = bytes.get(2..)?;
        if !pairs.len().is_multiple_of(2) {
            return None;
        }
        let units: Vec<u16> = pairs
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        let mut text = String::new();
        for character in std::char::decode_utf16(units) {
            text.push(character.ok()?);
        }
        return Some(text);
    }
    if let Ok(text) = std::str::from_utf8(bytes) {
        return Some(text.to_owned());
    }
    let mut text = String::new();
    for byte in bytes {
        text.push(char::from(*byte));
    }
    Some(text)
}
