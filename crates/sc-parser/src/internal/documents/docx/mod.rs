#![allow(dead_code)]
//! DOCX 编排：只读 ZIP → XML 树 → 样式/正文/表格/脚注/元数据 → 块草稿。
//! OLE 容器（含 `.doc` 与加密 DOCX）在分派层判 `ole_container`，本模块不做解密。

pub(crate) mod body;
pub(crate) mod footnote;
pub(crate) mod meta;
pub(crate) mod style;
pub(crate) mod table;
pub(crate) mod xml;

use std::collections::BTreeMap;

use crate::api::{
    FailureCode, Metadata, ParseDocument, ParseFailure, ParseOptions, ParseOutcome, Stats, Warning,
    WarningCode,
};
use crate::api_documents::OutputFormat;
use crate::internal::documents::confidence::{self, Features};
use crate::internal::documents::emit;
use crate::internal::documents::zip::{self, ZipError};
use crate::internal::text;

use xml::XmlError;

/// 解析 DOCX 为统一文档结果。
pub(crate) fn parse(bytes: &[u8], options: &ParseOptions, hint: Option<&str>) -> ParseOutcome {
    let archive = match zip::open(bytes, options) {
        Ok(archive) => archive,
        Err(error) => return map_zip(error),
    };
    if !archive.contains("[Content_Types].xml") || !archive.contains("word/document.xml") {
        return fail(FailureCode::NoContent, Some("missing_document"));
    }
    let mut running = 0u64;
    let document_bytes = match archive.read(bytes, "word/document.xml", &mut running, options) {
        Ok(value) => value,
        Err(error) => return map_zip(error),
    };
    let document = match xml::parse(&document_bytes) {
        Ok(node) => node,
        Err(error) => return map_xml(error),
    };
    let styles_tree = read_xml(&archive, bytes, "word/styles.xml", &mut running, options);
    let numbering_tree = read_xml(&archive, bytes, "word/numbering.xml", &mut running, options);
    let footnotes_tree = read_xml(&archive, bytes, "word/footnotes.xml", &mut running, options);
    let endnotes_tree = read_xml(&archive, bytes, "word/endnotes.xml", &mut running, options);
    let core_tree = read_xml(&archive, bytes, "docProps/core.xml", &mut running, options);

    let styles = style::Styles::parse(styles_tree.as_ref(), numbering_tree.as_ref());
    let mut footnotes: BTreeMap<u32, String> = BTreeMap::new();
    if let Some(tree) = footnotes_tree.as_ref() {
        footnotes.extend(footnote::definitions(tree));
    }
    if let Some(tree) = endnotes_tree.as_ref() {
        footnotes.extend(footnote::definitions(tree));
    }

    let body = body::parse(&document, &styles, &footnotes, options);
    let metadata = meta::extract(core_tree.as_ref(), body.heading.as_deref(), hint);
    if metadata.title.trim().is_empty() {
        return fail(FailureCode::TitleMissing, Some(meta::TITLE_MISSING));
    }
    let blocks = emit::emit(body.blocks, options);
    if blocks.is_empty() {
        return fail(FailureCode::NoContent, Some("empty_root"));
    }
    let rendered = text::render_text(&blocks);
    let char_count = text::char_count(&rendered);
    if char_count > options.max_output_chars {
        return fail(FailureCode::TooLarge, Some("output_chars"));
    }

    let mut warnings = Vec::new();
    if body.alt_dropped > 0 {
        warnings.push(Warning {
            code: WarningCode::Other,
            detail: Some("decorative_alt".to_owned()),
            count: body.alt_dropped as u32,
        });
    }
    let stripped_chars: usize = body
        .strips
        .iter()
        .map(|record| record.chars.saturating_mul(record.count as usize))
        .sum();
    let value = confidence::confidence(Features {
        coverage: 10_000,
        structure: (blocks.len() as u64 * 10_000 / 25).min(10_000),
        noise: 10_000u64.saturating_sub(
            (stripped_chars as u64 * 10_000) / (char_count as u64 + stripped_chars as u64).max(1),
        ),
        semantic: 8_000,
    });
    if value < options.min_confidence {
        return fail(FailureCode::ExtractionBelowThreshold, Some("confidence"));
    }

    let statistics = Stats {
        input_bytes: bytes.len(),
        node_count: 0,
        max_depth_seen: 0,
        block_count: blocks.len(),
        char_count,
        stripped_region_count: body.strips.len(),
        stripped_char_count: stripped_chars,
        unknown_entity_count: 0,
        truncated: false,
        metadata_sources: metadata.sources.clone(),
        strips: body.strips,
        format: OutputFormat::Docx,
        page_count: 0,
        scan: None,
        docx_uncompressed_bytes: Some(running),
    };

    ParseOutcome::Ok(ParseDocument {
        blocks,
        text: rendered,
        metadata: Metadata {
            title: metadata.title,
            byline: metadata.byline,
            published_at: metadata.published_at,
            language: metadata.language,
        },
        confidence: value,
        warnings,
        stats: statistics,
    })
}

fn read_xml(
    archive: &zip::Zip,
    bytes: &[u8],
    name: &str,
    running: &mut u64,
    options: &ParseOptions,
) -> Option<xml::Node> {
    if !archive.contains(name) {
        return None;
    }
    let data = archive.read(bytes, name, running, options).ok()?;
    xml::parse(&data).ok()
}

fn map_zip(error: ZipError) -> ParseOutcome {
    match error {
        ZipError::TooLarge => fail(FailureCode::TooLarge, Some("uncompressed_bytes")),
        ZipError::Unsupported => fail(FailureCode::NoContent, Some("unsupported_format")),
        ZipError::Corrupt => fail(FailureCode::NoContent, Some("corrupt")),
    }
}

fn map_xml(error: XmlError) -> ParseOutcome {
    match error {
        XmlError::TooDeep => fail(FailureCode::TooDeep, Some("depth")),
        XmlError::Invalid => fail(FailureCode::InvalidEncoding, None),
        XmlError::Corrupt => fail(FailureCode::NoContent, Some("corrupt")),
    }
}

fn fail(code: FailureCode, detail: Option<&str>) -> ParseOutcome {
    ParseOutcome::Err(ParseFailure::new(code, detail))
}
