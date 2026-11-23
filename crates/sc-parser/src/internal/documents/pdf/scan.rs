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
    let threshold = options.min_text_coverage;
    for page in pages {
        let page_runs: Vec<&GlyphRun> = runs.iter().filter(|run| run.page == page.number).collect();
        let chars: usize = page_runs.iter().map(|run| run.text.chars().count()).sum();
        total_chars += chars;
        let coverage_bp = vertical_coverage(&page_runs);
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

/// 文本行纵向覆盖率（万分比）：`y`/`size` 为千分之一页高，同页重叠区间取并集。
fn vertical_coverage(runs: &[&GlyphRun]) -> u16 {
    let mut ranges: Vec<(i64, i64)> = runs
        .iter()
        .map(|run| (run.y, run.y.saturating_add(run.size.max(0))))
        .collect();
    ranges.sort_unstable();
    let mut covered = 0i64;
    let mut cursor: Option<i64> = None;
    for (start, end) in ranges {
        let start = cursor.map_or(start, |cursor| start.max(cursor));
        if end > start {
            covered += end - start;
            cursor = Some(end);
        }
    }
    (covered.clamp(0, 1000) * 10) as u16
}
