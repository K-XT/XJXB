#![allow(dead_code)]
//! PDF 版式：行重建、块聚类、双栏排序、页眉页脚剥离、跨页合并。
//!
//! 排序键全部为整数（千分之一页高/页宽）；不使用浮点排序。

use std::collections::BTreeMap;

use crate::api::{StripReason, StripRecord};

use super::content::GlyphRun;
use crate::internal::documents::emit::{BlockDraft, DraftKind};

const PER_MILLE: i64 = 1000;
const COLUMN_BINS: usize = 64;
const HEADER_BOTTOM: i64 = 120;
const HEADER_TOP: i64 = 880;
/// SentenceEnd 集合：跨页合并在这些句末字符处停止。
const SENTENCE_END: &[char] = &['。', '．', '.', '!', '?', '！', '？', '；', ';'];
/// connector 词表：下页以这些词开头时允许跨页合并。
const CONNECTORS: &[&str] = &["and", "but", "or", "所以", "因此", "但是"];

#[derive(Debug, Clone)]
struct Line {
    page: usize,
    y: i64,
    size: i64,
    x0: i64,
    x1: i64,
    text: String,
}

/// 版式结果。
#[derive(Debug, Clone, Default)]
pub(crate) struct Layout {
    /// 块草稿。
    pub(crate) blocks: Vec<BlockDraft>,
    /// 页眉/页脚/页码剥离记录。
    pub(crate) strips: Vec<StripRecord>,
}

/// 由 glyph runs 构建块序列。
pub(crate) fn build(runs: &[GlyphRun], page_count: usize) -> Layout {
    let lines = build_lines(runs);
    let (mut strips, kept) = strip_running(&lines, page_count);
    let mut blocks = build_blocks(&kept);
    merge_cross_page(&mut blocks);

    strips.sort_by_key(|record| (record.path_summary.clone(), record.reason as u8));
    Layout { blocks, strips }
}

fn median_size(runs: &[GlyphRun]) -> i64 {
    let mut sizes: Vec<i64> = runs.iter().map(|run| run.size.max(1)).collect();
    if sizes.is_empty() {
        return 12;
    }
    sizes.sort_unstable();
    sizes[sizes.len() / 2].max(1)
}

fn build_lines(runs: &[GlyphRun]) -> Vec<Line> {
    // 行聚类容差 0.3 × 中位字号，用整数近似：3/10。
    let tolerance = (median_size(runs) * 3 / 10).max(1);
    let mut ordered: Vec<&GlyphRun> = runs.iter().collect();
    ordered.sort_by_key(|run| (run.page, -run.y, run.x));
    let mut lines: Vec<Line> = Vec::new();
    for run in ordered {
        if let Some(line) = lines
            .iter_mut()
            .rev()
            .find(|line| line.page == run.page && (line.y - run.y).abs() <= tolerance)
        {
            let gap = run.x.saturating_sub(line.x1);
            if gap > median_size(runs) / 4 {
                line.text.push(' ');
            }
            line.text.push_str(&run.text);
            line.x1 = line
                .x1
                .max(run.x + run.size.min(run.size.saturating_mul(2)));
            line.size = line.size.max(run.size);
            continue;
        }
        lines.push(Line {
            page: run.page,
            y: run.y,
            size: run.size,
            x0: run.x,
            x1: run.x + run.size.min(run.size.saturating_mul(2)),
            text: run.text.clone(),
        });
    }
    lines
}

fn strip_running(lines: &[Line], page_count: usize) -> (Vec<StripRecord>, Vec<Line>) {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for line in lines {
        if in_margin(line) {
            *counts.entry(normalize(&line.text)).or_default() += 1;
        }
    }
    let mut records = Vec::new();
    let mut kept = Vec::new();
    for line in lines {
        if !in_margin(line) {
            kept.push(line.clone());
            continue;
        }
        let trimmed = line.text.trim();
        if trimmed.is_empty() || trimmed.chars().count() > 80 {
            kept.push(line.clone());
            continue;
        }
        let repeated = counts.get(&normalize(trimmed)).copied().unwrap_or(0) >= 2;
        let page_number = looks_like_page_number(trimmed);
        let reason = if page_number {
            Some(StripReason::PageNumber)
        } else if repeated && line.y >= HEADER_TOP {
            Some(StripReason::RunningHeader)
        } else if repeated && line.y <= HEADER_BOTTOM {
            Some(StripReason::RunningFooter)
        } else {
            None
        };
        if let Some(reason) = reason {
            let suffix = if line.y >= HEADER_TOP {
                "header"
            } else {
                "footer"
            };
            records.push(StripRecord {
                reason,
                path_summary: format!("p{}.{suffix}", line.page.min(page_count.max(1))),
                chars: trimmed.chars().count(),
                count: 1,
            });
        } else {
            kept.push(line.clone());
        }
    }
    (records, kept)
}

fn in_margin(line: &Line) -> bool {
    line.y >= HEADER_TOP || line.y <= HEADER_BOTTOM
}

fn looks_like_page_number(text: &str) -> bool {
    let text = text.trim();
    if crate::rules::PAGE_NUMBER_FORMS
        .iter()
        .any(|form| text.starts_with(form))
    {
        return true;
    }
    if !text.is_empty() && text.chars().all(|character| character.is_ascii_digit()) {
        return true;
    }
    if !text.is_empty()
        && text.chars().all(|character| {
            matches!(
                character.to_ascii_lowercase(),
                'i' | 'v' | 'x' | 'l' | 'c' | 'd' | 'm'
            )
        })
    {
        return true;
    }
    if text.starts_with("第 ") && text.ends_with(" 页") {
        return true;
    }
    if text.starts_with("Page ") {
        return true;
    }
    if text.starts_with("- ") && text.ends_with(" -") {
        return true;
    }
    false
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn build_blocks(lines: &[Line]) -> Vec<BlockDraft> {
    let mut by_page: BTreeMap<usize, Vec<Line>> = BTreeMap::new();
    for line in lines {
        by_page.entry(line.page).or_default().push(line.clone());
    }
    let mut blocks = Vec::new();
    for (page, mut page_lines) in by_page {
        page_lines.sort_by_key(|line| (-line.y, line.x0));
        if let Some((left, _right)) = columns(&page_lines) {
            // interleave=0：左栏全部输出后，再输出右栏。
            let mut full = Vec::new();
            let mut middle = Vec::new();
            for line in page_lines {
                if is_full_width(&line) {
                    full.push(line);
                } else {
                    middle.push(line);
                }
            }
            full.sort_by_key(|line| -line.y);
            blocks.extend(blocks_from_lines(&full, page));
            let mut left_lines = Vec::new();
            let mut right_lines = Vec::new();
            for line in middle {
                if line.x0 < left {
                    left_lines.push(line);
                } else {
                    right_lines.push(line);
                }
            }
            left_lines.sort_by_key(|line| -line.y);
            right_lines.sort_by_key(|line| -line.y);
            let full_blocks = blocks_from_lines(&full, page);
            let left_blocks = blocks_from_lines(&left_lines, page);
            let right_blocks = blocks_from_lines(&right_lines, page);

            blocks.extend(full_blocks);
            blocks.extend(left_blocks);
            blocks.extend(right_blocks);
        } else {
            blocks.extend(blocks_from_lines(&page_lines, page));
        }
    }
    blocks
}

fn columns(lines: &[Line]) -> Option<(i64, i64)> {
    if lines.len() < 4 {
        return None;
    }
    let mut bins = [0usize; COLUMN_BINS];
    for line in lines {
        let bin = (line.x0.clamp(0, PER_MILLE) * COLUMN_BINS as i64 / PER_MILLE) as usize;
        bins[bin.min(COLUMN_BINS - 1)] += 1;
    }
    let start = COLUMN_BINS * 20 / 100;
    let end = COLUMN_BINS * 80 / 100;
    let mut best = (0usize, start, start);
    let mut cursor = start;
    while cursor < end {
        if bins[cursor] != 0 {
            cursor += 1;
            continue;
        }
        let began = cursor;
        while cursor < end && bins[cursor] == 0 {
            cursor += 1;
        }
        if cursor - began > best.0 {
            best = (cursor - began, began, cursor);
        }
    }
    let width = best.0 as i64 * PER_MILLE / COLUMN_BINS as i64;
    let left = lines
        .iter()
        .filter(|line| line.x0 < best.1 as i64 * PER_MILLE / COLUMN_BINS as i64)
        .count();
    let right = lines
        .iter()
        .filter(|line| line.x0 > best.2 as i64 * PER_MILLE / COLUMN_BINS as i64)
        .count();

    if width >= PER_MILLE * 4 / 100
        && left * 100 >= lines.len() * 35
        && right * 100 >= lines.len() * 35
    {
        Some((
            best.1 as i64 * PER_MILLE / COLUMN_BINS as i64,
            best.2 as i64 * PER_MILLE / COLUMN_BINS as i64,
        ))
    } else {
        None
    }
}

fn is_full_width(line: &Line) -> bool {
    line.x1 - line.x0 > PER_MILLE * 60 / 100
}

fn blocks_from_lines(lines: &[Line], _page: usize) -> Vec<BlockDraft> {
    let mut blocks: Vec<(i64, String)> = Vec::new();
    for line in lines {
        let text = line.text.trim();
        if text.is_empty() {
            continue;
        }
        let mut merged = false;
        if let Some((last_y, current)) = blocks.last_mut() {
            // 行距阈值 1.6 × 字号。
            if (*last_y - line.y).abs() <= line.size.saturating_mul(16) / 10 && !current.is_empty()
            {
                current.push(' ');
                current.push_str(text);
                *last_y = line.y;
                merged = true;
            }
        }
        if !merged {
            blocks.push((line.y, text.to_owned()));
        }
    }
    blocks
        .into_iter()
        .map(|(_, text)| BlockDraft::text(DraftKind::Paragraph, text))
        .collect()
}

fn merge_cross_page(blocks: &mut Vec<BlockDraft>) {
    let mut merged: Vec<BlockDraft> = Vec::with_capacity(blocks.len());
    for block in blocks.drain(..) {
        if let Some(previous) = merged.last_mut()
            && previous.kind == DraftKind::Paragraph
            && block.kind == DraftKind::Paragraph
            && should_merge(&previous.text, &block.text)
        {
            previous.text.push(' ');
            previous.text.push_str(block.text.trim());
            continue;
        }
        merged.push(block);
    }
    *blocks = merged;
}

fn should_merge(previous: &str, next: &str) -> bool {
    let previous = previous.trim_end();
    let next = next.trim_start();
    if previous.is_empty() || next.is_empty() {
        return false;
    }
    let ends_sentence = previous
        .chars()
        .last()
        .is_some_and(|character| SENTENCE_END.contains(&character));
    let continues = next
        .chars()
        .next()
        .is_some_and(|character| character.is_lowercase())
        || CONNECTORS.iter().any(|word| next.starts_with(word));
    !ends_sentence || continues
}
