#![allow(dead_code)]
//! DOCX 正文层：段落/运行、删除修订、隐藏文本、域、链接、alt、表格、脚注。

use std::collections::BTreeMap;

use crate::api::{ParseOptions, StripReason, StripRecord};
use crate::internal::documents::emit::{BlockDraft, DraftKind};
use crate::rules::DECORATIVE_ALT;

use super::style::Styles;
use super::table;
use super::xml::Node;

/// 正文解析结果。
#[derive(Debug, Clone, Default)]
pub(crate) struct BodyResult {
    /// 块草稿。
    pub(crate) blocks: Vec<BlockDraft>,
    /// 首个标题文本（元数据兜底）。
    pub(crate) heading: Option<String>,
    /// 删除修订/隐藏文本记录。
    pub(crate) strips: Vec<StripRecord>,
    /// 保留的 alt 数。
    pub(crate) alt_kept: usize,
    /// 丢弃的装饰 alt 数。
    pub(crate) alt_dropped: usize,
}

/// 解析 `word/document.xml` 的正文。
pub(crate) fn parse(
    document: &Node,
    styles: &Styles,
    footnotes: &BTreeMap<u32, String>,
    options: &ParseOptions,
) -> BodyResult {
    let mut result = BodyResult::default();
    let Some(body) = find_body(document) else {
        return result;
    };
    let mut references = Vec::new();
    parse_children(body, styles, options, &mut references, &mut result);
    if options.keep_footnotes {
        for id in references {
            if let Some(text) = footnotes.get(&id)
                && !text.trim().is_empty()
            {
                result
                    .blocks
                    .push(BlockDraft::text(DraftKind::Footnote, text.trim()));
            }
        }
    }
    result
}

fn find_body(node: &Node) -> Option<&Node> {
    if node.name == "body" {
        return Some(node);
    }
    node.children.iter().find_map(find_body)
}

fn parse_children(
    parent: &Node,
    styles: &Styles,
    options: &ParseOptions,
    references: &mut Vec<u32>,
    result: &mut BodyResult,
) {
    for child in &parent.children {
        match child.name.as_str() {
            "p" => parse_paragraph(child, styles, options, references, result),
            "tbl" => {
                for row in table::rows(child) {
                    result.blocks.push(BlockDraft {
                        kind: DraftKind::TableRow,
                        text: String::new(),
                        level: 0,
                        ordered: false,
                        lang: None,
                        cells: row,
                    });
                }
            }
            "sdt" => {
                if let Some(content) = child.child("sdtContent") {
                    parse_children(content, styles, options, references, result);
                }
            }
            "del" => {
                push_strip(result, StripReason::RevisionDeleted, child);
            }
            "ins" => parse_children(child, styles, options, references, result),
            "sectPr" => {}
            _ => parse_children(child, styles, options, references, result),
        }
    }
}

fn parse_paragraph(
    paragraph: &Node,
    styles: &Styles,
    options: &ParseOptions,
    references: &mut Vec<u32>,
    result: &mut BodyResult,
) {
    let properties = paragraph.child("pPr");
    let style_id = properties
        .and_then(|p| p.child("pStyle"))
        .and_then(|style| style.attr("val"));
    let num_pr = properties.and_then(|p| p.child("numPr"));
    let ilvl = num_pr
        .and_then(|num| num.child("ilvl"))
        .and_then(|level| level.attr("val"))
        .and_then(|value| value.parse::<u8>().ok());

    let mut text = String::new();
    let mut alts = Vec::new();
    collect(paragraph, &mut text, references, &mut alts, result, false);
    let text = text.trim().to_owned();
    if !text.is_empty() {
        let heading = styles.heading(style_id, ilvl);
        if let Some(level) = heading {
            if result.heading.is_none() {
                result.heading = Some(text.clone());
            }
            result.blocks.push(BlockDraft {
                kind: DraftKind::Heading,
                text,
                level,
                ordered: false,
                lang: None,
                cells: Vec::new(),
            });
        } else if num_pr.is_some() {
            result.blocks.push(BlockDraft {
                kind: DraftKind::ListItem,
                text,
                level: 0,
                ordered: styles.ordered(ilvl),
                lang: None,
                cells: Vec::new(),
            });
        } else {
            result
                .blocks
                .push(BlockDraft::text(DraftKind::Paragraph, text));
        }
    }
    if options.keep_image_alt {
        for alt in alts {
            if is_decorative(&alt) {
                result.alt_dropped += 1;
            } else {
                result.alt_kept += 1;
                result
                    .blocks
                    .push(BlockDraft::text(DraftKind::Paragraph, alt));
            }
        }
    }
}

/// 正文递归：`w:del` 跳过整棵子树，`w:ins` 保留文本、丢弃标记。
fn collect(
    node: &Node,
    text: &mut String,
    references: &mut Vec<u32>,
    alts: &mut Vec<String>,
    result: &mut BodyResult,
    hidden: bool,
) {
    match node.name.as_str() {
        "del" | "delText" => {
            push_strip(result, StripReason::RevisionDeleted, node);
            return;
        }
        "vanish" => {
            push_strip(result, StripReason::HiddenText, node);
            return;
        }
        "t" => {
            if !hidden {
                text.push_str(&node.text);
            }
            return;
        }
        "br" | "cr" => {
            text.push('\n');
            return;
        }
        "tab" => {
            text.push(' ');
            return;
        }
        "footnoteReference" => {
            if let Some(id) = node.attr("id").and_then(|value| value.parse::<u32>().ok()) {
                references.push(id);
                text.push('[');
                text.push_str(&references.len().to_string());
                text.push(']');
            }
            return;
        }
        "commentReference" | "commentRangeStart" | "commentRangeEnd" | "instrText" | "fldChar" => {
            return;
        }
        "docPr" => {
            if let Some(value) = node.attr("descr").or_else(|| node.attr("title")) {
                alts.push(value.to_owned());
            }
            return;
        }
        _ => {}
    }
    for child in &node.children {
        collect(child, text, references, alts, result, hidden);
    }
}

fn push_strip(result: &mut BodyResult, reason: StripReason, node: &Node) {
    let chars = node.deep_text().chars().count();
    if chars == 0 {
        return;
    }
    result.strips.push(StripRecord {
        reason,
        path_summary: format!("docx.{}", node.name),
        chars,
        count: 1,
    });
}

fn is_decorative(alt: &str) -> bool {
    let lower = alt.to_ascii_lowercase();
    DECORATIVE_ALT
        .iter()
        .any(|word| lower.contains(&word.to_ascii_lowercase()))
}
