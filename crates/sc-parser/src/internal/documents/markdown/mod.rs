#![allow(dead_code)]
//! Markdown：pulldown-cmark 事件流 → 七类块；不渲染、不执行 HTML/脚本。

pub(crate) mod htmlfrag;
pub(crate) mod inline;

use std::collections::BTreeMap;

use pulldown_cmark::{CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

use crate::api::{
    FailureCode, Metadata, MetadataSources, ParseDocument, ParseFailure, ParseOptions,
    ParseOutcome, Stats, Warning, WarningCode,
};
use crate::api_documents::OutputFormat;
use crate::internal::documents::confidence::{self, Features};
use crate::internal::documents::emit::{self, BlockDraft, DraftKind};
use crate::internal::text;

/// 解析 Markdown 为统一文档结果。
pub(crate) fn parse(source: &str, options: &ParseOptions, hint: Option<&str>) -> ParseOutcome {
    let (front_matter, body) = split_front_matter(source);
    let mut warnings = Vec::new();
    let mut blocks = Vec::new();
    if let Some(front) = front_matter {
        if options.enable_md_front_matter {
            warnings.push(Warning {
                code: WarningCode::Other,
                detail: Some("front_matter_unsupported".to_owned()),
                count: 1,
            });
        }
        if !front.trim().is_empty() {
            blocks.push(BlockDraft::text(DraftKind::Paragraph, front));
        }
    }
    if odd_fence_count(&body) {
        warnings.push(Warning {
            code: WarningCode::UnclosedFence,
            detail: Some("unclosed_fence".to_owned()),
            count: 1,
        });
    }

    let mut settings = Options::empty();
    settings.insert(Options::ENABLE_TABLES);
    settings.insert(Options::ENABLE_FOOTNOTES);
    settings.insert(Options::ENABLE_STRIKETHROUGH);
    let parser = Parser::new_ext(&body, settings);
    let mut state = State::default();
    for event in parser {
        state.event(event, &mut blocks, &mut warnings);
    }
    state.flush(&mut blocks, &mut warnings);

    let title = state
        .heading
        .clone()
        .or_else(|| stem(hint))
        .unwrap_or_default();
    if title.trim().is_empty() {
        return fail(FailureCode::TitleMissing, None);
    }
    let blocks = emit::emit(blocks, options);
    if blocks.is_empty() {
        return fail(FailureCode::NoContent, Some("empty_root"));
    }
    let rendered = text::render_text(&blocks);
    let char_count = text::char_count(&rendered);
    if char_count > options.max_output_chars {
        return fail(FailureCode::TooLarge, Some("output_chars"));
    }
    let value = confidence::confidence(Features {
        coverage: 10_000,
        structure: (blocks.len() as u64 * 10_000 / 25).min(10_000),
        noise: 10_000,
        semantic: 6_000,
    });
    if value < options.min_confidence {
        return fail(FailureCode::ExtractionBelowThreshold, Some("confidence"));
    }
    let language = "und".to_owned();
    let statistics = Stats {
        input_bytes: source.len(),
        node_count: 0,
        max_depth_seen: 0,
        block_count: blocks.len(),
        char_count,
        stripped_region_count: 0,
        stripped_char_count: 0,
        unknown_entity_count: 0,
        truncated: false,
        metadata_sources: MetadataSources {
            title: if state.heading.is_some() {
                "heading"
            } else {
                "filename"
            }
            .to_owned(),
            byline: "none".to_owned(),
            published_at: "none".to_owned(),
            language: "none".to_owned(),
        },
        strips: Vec::new(),
        format: OutputFormat::Markdown,
        page_count: 0,
        scan: None,
        docx_uncompressed_bytes: None,
    };
    ParseOutcome::Ok(ParseDocument {
        blocks,
        text: rendered,
        metadata: Metadata {
            title,
            byline: None,
            published_at: None,
            language,
        },
        confidence: value,
        warnings,
        stats: statistics,
    })
}

#[derive(Default)]
struct State {
    text: String,
    heading: Option<String>,
    list_stack: Vec<bool>,
    in_item: bool,
    item_ordered: bool,
    in_code: bool,
    code_lang: Option<String>,
    quote_depth: usize,
    quote_text: String,
    in_table: bool,
    header_cells: usize,
    row: Vec<String>,
    cell: String,
    in_cell: bool,
    in_image: bool,
    image_text: String,
    references: Vec<String>,
    definitions: BTreeMap<String, String>,
    current_footnote: Option<String>,
    footnote_text: String,
}

impl State {
    fn event(
        &mut self,
        event: Event<'_>,
        blocks: &mut Vec<BlockDraft>,
        warnings: &mut Vec<Warning>,
    ) {
        match event {
            Event::Start(tag) => self.start(tag, blocks),
            Event::End(tag) => self.end(tag, blocks, warnings),
            Event::Text(text) => {
                if self.in_image {
                    self.image_text.push_str(&text);
                } else if self.in_cell {
                    self.cell.push_str(&text);
                } else {
                    self.text.push_str(text.as_ref());
                }
            }
            Event::Code(code) => {
                if self.in_cell {
                    self.cell.push_str(code.as_ref());
                } else {
                    self.text.push_str(code.as_ref());
                }
            }
            Event::InlineHtml(html) | Event::Html(html) => {
                let fragment = htmlfrag::strip(html.as_ref());
                if self.in_cell {
                    self.cell.push_str(&fragment.text);
                } else {
                    self.text.push_str(&fragment.text);
                }
            }
            Event::SoftBreak => self.text.push(' '),
            Event::HardBreak => self.text.push('\n'),
            Event::FootnoteReference(label) => {
                let position = self
                    .references
                    .iter()
                    .position(|item| item == label.as_ref())
                    .map(|index| index + 1)
                    .unwrap_or_else(|| {
                        self.references.push(label.to_string());
                        self.references.len()
                    });
                self.text.push('[');
                self.text.push_str(&position.to_string());
                self.text.push(']');
            }
            Event::Rule => {}
            Event::TaskListMarker(_) => {}
            _ => {}
        }
    }

    fn start(&mut self, tag: Tag<'_>, _blocks: &mut [BlockDraft]) {
        match tag {
            Tag::Paragraph => {}
            Tag::Heading { .. } => {
                self.text.clear();
            }
            Tag::List(ordered) => {
                self.list_stack.push(ordered.is_some());
            }
            Tag::Item => {
                self.in_item = true;
                self.item_ordered = self.list_stack.last().copied().unwrap_or(false);
                self.text.clear();
            }
            Tag::BlockQuote(_) => {
                self.quote_depth += 1;
            }
            Tag::CodeBlock(kind) => {
                self.in_code = true;
                self.text.clear();
                self.code_lang = match kind {
                    CodeBlockKind::Fenced(lang) => {
                        let first = lang.split_whitespace().next().unwrap_or("");
                        if first.is_empty() {
                            None
                        } else {
                            Some(first.chars().take(32).collect())
                        }
                    }
                    CodeBlockKind::Indented => None,
                };
            }
            Tag::Table(_) => {
                self.in_table = true;
                self.header_cells = 0;
            }
            Tag::TableHead => {}
            Tag::TableRow => {
                self.row.clear();
            }
            Tag::TableCell => {
                self.cell.clear();
                self.in_cell = true;
            }
            Tag::FootnoteDefinition(label) => {
                self.current_footnote = Some(label.to_string());
                self.text.clear();
                self.footnote_text.clear();
            }
            Tag::Emphasis | Tag::Strong | Tag::Strikethrough => {}
            Tag::Link { .. } => {}
            Tag::Image { .. } => {
                self.in_image = true;
                self.image_text.clear();
            }
            _ => {}
        }
    }

    fn end(&mut self, tag: TagEnd, blocks: &mut Vec<BlockDraft>, warnings: &mut Vec<Warning>) {
        match tag {
            TagEnd::Paragraph => {
                if self.current_footnote.is_some() {
                    if !self.text.trim().is_empty() {
                        self.footnote_text.push_str(self.text.trim());
                        self.footnote_text.push(' ');
                    }
                    self.text.clear();
                } else if self.quote_depth > 0 {
                    if !self.text.trim().is_empty() {
                        self.quote_text.push_str(self.text.trim());
                        self.quote_text.push(' ');
                    }
                    self.text.clear();
                } else {
                    self.flush_paragraph(blocks);
                }
            }
            TagEnd::Heading(level) => {
                let text = self.text.trim().to_owned();
                if !text.is_empty() {
                    if self.heading.is_none() {
                        self.heading = Some(text.clone());
                    }
                    blocks.push(BlockDraft {
                        kind: DraftKind::Heading,
                        text,
                        level: heading_level(level),
                        ordered: false,
                        lang: None,
                        cells: Vec::new(),
                    });
                }
                self.text.clear();
            }
            TagEnd::Item => {
                let text = self.text.trim().to_owned();
                if !text.is_empty() {
                    blocks.push(BlockDraft {
                        kind: DraftKind::ListItem,
                        text,
                        level: 0,
                        ordered: self.item_ordered,
                        lang: None,
                        cells: Vec::new(),
                    });
                }
                self.in_item = false;
                self.text.clear();
            }
            TagEnd::List(ordered) => {
                self.list_stack.pop();
                self.in_item = false;
                if !ordered {
                    self.text.clear();
                }
            }
            TagEnd::BlockQuote(_) => {
                self.quote_depth = self.quote_depth.saturating_sub(1);
                if self.quote_depth == 0 {
                    let text = self.quote_text.trim().to_owned();
                    if !text.is_empty() {
                        blocks.push(BlockDraft::text(DraftKind::Quote, text));
                    }
                    self.quote_text.clear();
                }
            }
            TagEnd::CodeBlock => {
                let text = std::mem::take(&mut self.text);
                if !text.is_empty() {
                    blocks.push(BlockDraft {
                        kind: DraftKind::CodeBlock,
                        text,
                        level: 0,
                        ordered: false,
                        lang: self.code_lang.take(),
                        cells: Vec::new(),
                    });
                }
                self.in_code = false;
            }
            TagEnd::TableHead | TagEnd::TableRow => {
                let row = std::mem::take(&mut self.row);
                if self.header_cells == 0 {
                    self.header_cells = row.len();
                } else if row.len() != self.header_cells {
                    warnings.push(Warning {
                        code: WarningCode::TableColumnMismatch,
                        detail: Some("table_column_mismatch".to_owned()),
                        count: 1,
                    });
                }
                if !row.is_empty() {
                    blocks.push(BlockDraft {
                        kind: DraftKind::TableRow,
                        text: String::new(),
                        level: 0,
                        ordered: false,
                        lang: None,
                        cells: row,
                    });
                }
            }
            TagEnd::TableCell => {
                self.row.push(self.cell.trim().to_owned());
                self.cell.clear();
                self.in_cell = false;
            }
            TagEnd::Table => {
                self.in_table = false;
                self.header_cells = 0;
            }
            TagEnd::FootnoteDefinition => {
                if let Some(label) = self.current_footnote.take() {
                    let text = std::mem::take(&mut self.footnote_text).trim().to_owned();
                    if !text.is_empty() {
                        self.definitions.insert(label, text);
                    }
                }
            }
            TagEnd::Image => {
                let alt = inline::image_alt(&self.image_text);
                if !alt.is_empty() && !inline::is_decorative(&alt) {
                    blocks.push(BlockDraft::text(DraftKind::Paragraph, alt));
                }
                self.in_image = false;
                self.image_text.clear();
            }
            _ => {}
        }
    }

    fn flush_paragraph(&mut self, blocks: &mut Vec<BlockDraft>) {
        let text = self.text.trim().to_owned();
        if !text.is_empty() {
            blocks.push(BlockDraft::text(DraftKind::Paragraph, text));
        }
        self.text.clear();
    }

    fn flush(&mut self, blocks: &mut Vec<BlockDraft>, warnings: &mut Vec<Warning>) {
        self.flush_paragraph(blocks);
        for index in 0..self.references.len() {
            let label = self.references[index].clone();
            if let Some(text) = self.definitions.get(&label) {
                blocks.push(BlockDraft::text(DraftKind::Footnote, text.clone()));
            }
        }
        let _ = warnings;
    }
}

fn heading_level(level: HeadingLevel) -> u8 {
    match level {
        HeadingLevel::H1 => 1,
        HeadingLevel::H2 => 2,
        HeadingLevel::H3 => 3,
        HeadingLevel::H4 => 4,
        HeadingLevel::H5 => 5,
        HeadingLevel::H6 => 6,
    }
}

fn split_front_matter(source: &str) -> (Option<String>, String) {
    let mut lines = source.lines();
    if lines.next().map(str::trim) != Some("---") {
        return (None, source.to_owned());
    }
    let mut front = Vec::new();
    for line in lines.by_ref() {
        if line.trim() == "---" {
            return (Some(front.join("\n")), lines.collect::<Vec<_>>().join("\n"));
        }
        front.push(line);
    }
    (None, source.to_owned())
}

fn odd_fence_count(source: &str) -> bool {
    let count = source
        .lines()
        .filter(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("```") || trimmed.starts_with("~~~")
        })
        .count();
    count % 2 == 1
}

fn stem(hint: Option<&str>) -> Option<String> {
    let hint = hint?;
    let stem = hint
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(hint)
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(hint)
        .trim();
    if stem.is_empty() {
        None
    } else {
        Some(stem.to_owned())
    }
}

fn fail(code: FailureCode, detail: Option<&str>) -> ParseOutcome {
    ParseOutcome::Err(ParseFailure::new(code, detail))
}
