use sc_parser::api::{Block, ParseDocument};
use sc_parser::api_image::ImageDocument;

use crate::contract::{ObservationLimits, ToolName, ToolResult, ToolStats, ToolWarning};
use crate::rules;

pub fn truncate_text(text: &str, max_chars: usize) -> (String, bool) {
    if let Some((index, _)) = text.char_indices().nth(max_chars) {
        (text.split_at(index).0.to_owned(), true)
    } else {
        (text.to_owned(), false)
    }
}

pub fn truncate_blocks(mut blocks: Vec<Block>, max_blocks: usize) -> (Vec<Block>, bool) {
    let truncated = blocks.len() > max_blocks;
    blocks.truncate(max_blocks);
    (blocks, truncated)
}

pub fn clamp_32(detail: Option<&str>) -> Option<String> {
    detail.map(|text| {
        let mut chars = text.chars();
        let mut output: String = chars.by_ref().take(32).collect();
        if chars.next().is_some() {
            output.push('…');
        }
        output
    })
}

pub fn map_parse(document: ParseDocument, limits: ObservationLimits) -> ToolResult {
    let (blocks, blocks_truncated) = truncate_blocks(document.blocks, limits.max_blocks);
    let (text, text_truncated) = truncate_text(&document.text, limits.max_chars);
    let truncated = text_truncated || blocks_truncated;
    let warnings = document
        .warnings
        .iter()
        .map(|warning| ToolWarning {
            code: rules::warning_code_str(warning.code),
            detail: clamp_32(warning.detail.as_deref()),
        })
        .collect::<Vec<_>>();
    let stats = ToolStats {
        input_bytes: document.stats.input_bytes,
        delegate_calls: 1,
        blocks_out: blocks.len(),
        chars_out: text.chars().count(),
        truncated,
        text_truncated,
        blocks_truncated,
        source_truncated: Some(document.stats.truncated),
        format: Some(rules::output_format_str(document.stats.format)),
        page_count: Some(document.stats.page_count),
        needs_ocr: document.stats.scan.as_ref().map(|scan| scan.needs_ocr),
        ..ToolStats::default()
    };
    ToolResult {
        tool: ToolName::SourceParse,
        blocks: Some(blocks),
        text: Some(text),
        metadata: Some(document.metadata),
        confidence: Some(document.confidence),
        warnings,
        stats,
        truncated,
        source_registration: None,
    }
}

pub fn map_image(document: ImageDocument, limits: ObservationLimits) -> ToolResult {
    let (blocks, blocks_truncated) = truncate_blocks(document.blocks, limits.max_blocks);
    let (text, text_truncated) = truncate_text(&document.text, limits.max_chars);
    let truncated = text_truncated || blocks_truncated;
    let warnings = document
        .warnings
        .iter()
        .map(|warning| ToolWarning {
            code: warning.code.as_str(),
            detail: clamp_32(warning.detail.as_deref()),
        })
        .collect::<Vec<_>>();
    let stats = ToolStats {
        input_bytes: document.stats.input_bytes,
        delegate_calls: 1,
        blocks_out: blocks.len(),
        chars_out: text.chars().count(),
        truncated,
        text_truncated,
        blocks_truncated,
        source_truncated: Some(document.stats.truncated),
        format: Some("image"),
        page_count: None,
        needs_ocr: None,
        frame_count: Some(document.stats.frame_count),
        animated: Some(document.stats.animated),
        vision_used: Some(document.stats.vision_used),
        preprocess_done: Some(document.stats.preprocess_done),
    };
    ToolResult {
        tool: ToolName::ImageUnderstand,
        blocks: Some(blocks),
        text: Some(text),
        metadata: Some(document.metadata),
        confidence: Some(document.confidence),
        warnings,
        stats,
        truncated,
        source_registration: None,
    }
}
