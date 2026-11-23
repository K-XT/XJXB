#![allow(dead_code)]
//! 块草稿归一：空块丢弃、单元格/语言/文本上限；文档分支共用。

use crate::api::{Block, ParseOptions};

/// 草稿块类型（与 `Block` 七类型一一对应）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum DraftKind {
    /// 标题。
    #[default]
    Heading,
    /// 段落。
    Paragraph,
    /// 列表项。
    ListItem,
    /// 引用。
    Quote,
    /// 代码块。
    CodeBlock,
    /// 脚注。
    Footnote,
    /// 表格行。
    TableRow,
}

/// 文档分支的块草稿。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct BlockDraft {
    /// 类型。
    pub(crate) kind: DraftKind,
    /// 文本。
    pub(crate) text: String,
    /// 标题层级。
    pub(crate) level: u8,
    /// 是否有序列表。
    pub(crate) ordered: bool,
    /// 代码语言。
    pub(crate) lang: Option<String>,
    /// 表格单元格。
    pub(crate) cells: Vec<String>,
}

impl BlockDraft {
    /// 构造纯文本草稿。
    pub(crate) fn text(kind: DraftKind, text: impl Into<String>) -> BlockDraft {
        BlockDraft {
            kind,
            text: text.into(),
            ..BlockDraft::default()
        }
    }
}

/// 归一为公共 `Block`：空文本丢弃，表格/脚注按选项过滤。
pub(crate) fn emit(drafts: Vec<BlockDraft>, options: &ParseOptions) -> Vec<Block> {
    let mut blocks = Vec::new();
    for draft in drafts {
        let text = draft.text.trim().to_owned();
        match draft.kind {
            DraftKind::TableRow => {
                if !options.keep_tables || draft.cells.is_empty() {
                    continue;
                }
                let cells: Vec<String> = draft
                    .cells
                    .iter()
                    .take(64)
                    .map(|cell| cell.trim().chars().take(4_096).collect())
                    .collect();
                blocks.push(Block::TableRow { cells });
            }
            DraftKind::Footnote => {
                if options.keep_footnotes && !text.is_empty() {
                    blocks.push(Block::Footnote { text });
                }
            }
            DraftKind::Heading => {
                if !text.is_empty() {
                    blocks.push(Block::Heading {
                        level: draft.level.clamp(1, 6),
                        text,
                    });
                }
            }
            DraftKind::ListItem => {
                if !text.is_empty() {
                    blocks.push(Block::ListItem {
                        ordered: draft.ordered,
                        text,
                    });
                }
            }
            DraftKind::Quote => {
                if !text.is_empty() {
                    blocks.push(Block::Quote { text });
                }
            }
            DraftKind::CodeBlock => {
                if !text.is_empty() {
                    blocks.push(Block::CodeBlock {
                        lang: draft.lang.map(|lang| lang.chars().take(32).collect()),
                        text,
                    });
                }
            }
            DraftKind::Paragraph => {
                if !text.is_empty() {
                    blocks.push(Block::Paragraph { text });
                }
            }
        }
    }
    blocks
}
