#![allow(dead_code)]
//! 扫描件判定：每页可还原字符与文本覆盖率（万分比）。

use crate::api::ParseOptions;
use crate::api_documents::ScanStats;

use super::content::GlyphRun;
use super::page::Page;

/// 计算扫描件信号。
pub(crate) fn evaluate(
    pages: &[Page],
    runs: &[GlyphRun],
    unmapped: usize,
    options: &ParseOptions,
) -> ScanStats {
    let mut scanned = 0usize;
    let mut total_chars = 0usize;
    for page in pages {
        let chars: usize = runs
            .iter()
            .filter(|run| run.page == page.number)
            .map(|run| run.text.chars().count())
            .sum();
        total_chars += chars;
        let coverage_bp = if chars == 0 { 0u16 } else { 10_000 };
        let threshold = options.min_text_coverage.saturating_mul(10_000);
        if chars < options.min_text_layer_chars_per_page || coverage_bp < threshold {
            scanned += 1;
        }
    }
    ScanStats {
        needs_ocr: scanned > 0,
        scanned_page_count: scanned,
        text_layer_chars: total_chars,
        unmapped_glyph_count: unmapped,
    }
}
