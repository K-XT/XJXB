#![allow(dead_code)]
//! PDF 编排：对象/解密 → 页树 → 字体/内容 → 版式 → 扫描/元数据 → 块草稿。

pub(crate) mod content;
pub(crate) mod font;
pub(crate) mod layout;
pub(crate) mod lexer;
pub(crate) mod meta;
pub(crate) mod object;
pub(crate) mod page;
pub(crate) mod scan;
pub(crate) mod stream;

use crate::api::{
    FailureCode, Metadata, ParseDocument, ParseFailure, ParseOptions, ParseOutcome, Stats, Warning,
    WarningCode,
};
use crate::api_documents::OutputFormat;
use crate::internal::documents::confidence::{self, Features};
use crate::internal::documents::emit;
use crate::internal::text;

use object::PdfError;

/// 解析 PDF 为统一文档结果。
pub(crate) fn parse(bytes: &[u8], options: &ParseOptions, hint: Option<&str>) -> ParseOutcome {
    let document = match object::parse_pdf(bytes) {
        Ok(document) => document,
        Err(error) => return map_error(error),
    };
    let pages = match page::collect(&document, options.max_pdf_pages) {
        Ok(pages) => pages,
        Err(error) => return map_error(error),
    };

    let mut runs = Vec::new();
    let mut unmapped = 0usize;
    let mut truncated = false;
    for page in &pages {
        let result = content::extract(&document, page, options);
        runs.extend(result.runs);
        unmapped += result.unmapped;
        truncated |= result.truncated;
    }
    if truncated {
        return fail(FailureCode::TooLarge, Some("page_chars"));
    }
    let layout = layout::build(&runs, pages.len());
    let strips = layout.strips;
    let scan = scan::evaluate(&pages, &runs, unmapped, options);
    if !pages.is_empty() && scan.scanned_page_count == pages.len() {
        return fail(FailureCode::NoContent, Some("scanned"));
    }

    let metadata = meta::extract(&document, hint);
    if metadata.title.trim().is_empty() {
        return fail(FailureCode::TitleMissing, Some(meta::TITLE_MISSING));
    }
    let blocks = emit::emit(layout.blocks, options);
    if blocks.is_empty() {
        return fail(FailureCode::NoContent, Some("empty_root"));
    }
    let rendered = text::render_text(&blocks);
    let char_count = text::char_count(&rendered);
    if char_count > options.max_output_chars {
        return fail(FailureCode::TooLarge, Some("output_chars"));
    }
    if char_count
        > options
            .max_chars_per_page
            .saturating_mul(pages.len().max(1))
    {
        return fail(FailureCode::TooLarge, Some("page_chars"));
    }

    let mut warnings = Vec::new();
    if scan.needs_ocr {
        warnings.push(Warning {
            code: WarningCode::ScannedPdf,
            detail: None,
            count: 1,
        });
    }
    if scan.unmapped_glyph_count > 0 {
        warnings.push(Warning {
            code: WarningCode::UnmappedGlyph,
            detail: None,
            count: 1,
        });
    }

    let stripped_chars: usize = strips
        .iter()
        .map(|record| record.chars.saturating_mul(record.count as usize))
        .sum();
    let structure = (blocks.len() as u64 * 10_000 / 25).min(10_000);
    let clean = 10_000
        - (stripped_chars as u64 * 10_000)
            .checked_div((char_count as u64 + stripped_chars as u64).max(1))
            .unwrap_or(0);
    let value = confidence::confidence(Features {
        coverage: 10_000,
        structure,
        noise: clean.min(10_000),
        semantic: 5_000,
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
        stripped_region_count: strips.len(),
        stripped_char_count: stripped_chars,
        unknown_entity_count: 0,
        truncated: false,
        metadata_sources: metadata.sources.clone(),
        strips,
        format: OutputFormat::Pdf,
        page_count: pages.len(),
        scan: Some(scan),
        docx_uncompressed_bytes: None,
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

fn map_error(error: PdfError) -> ParseOutcome {
    match error {
        PdfError::Encrypted => fail(FailureCode::NoContent, Some("encrypted")),
        PdfError::Corrupt => fail(FailureCode::NoContent, Some("corrupt")),
        PdfError::TooLarge => fail(FailureCode::TooLarge, Some("page_count")),
        PdfError::TooDeep => fail(FailureCode::TooDeep, Some("depth")),
    }
}

fn fail(code: FailureCode, detail: Option<&str>) -> ParseOutcome {
    ParseOutcome::Err(ParseFailure::new(code, detail))
}
