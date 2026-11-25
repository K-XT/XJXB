use sc_parser::api::{Block, Metadata, MetadataSources, ParseDocument, Stats};
use sc_parser::api_documents::OutputFormat;
use sc_tools::KpExtractOutcome;

pub fn doc_from_blocks(blocks: Vec<Block>) -> ParseDocument {
    let text = blocks
        .iter()
        .filter_map(text_of)
        .collect::<Vec<_>>()
        .join("\n");
    ParseDocument {
        blocks,
        text,
        metadata: Metadata {
            title: "T".to_owned(),
            byline: None,
            published_at: None,
            language: "und".to_owned(),
        },
        confidence: 100,
        warnings: Vec::new(),
        stats: Stats {
            input_bytes: 0,
            node_count: 0,
            max_depth_seen: 0,
            block_count: 0,
            char_count: 0,
            stripped_region_count: 0,
            stripped_char_count: 0,
            unknown_entity_count: 0,
            truncated: false,
            metadata_sources: MetadataSources {
                title: "none".to_owned(),
                byline: "none".to_owned(),
                published_at: "none".to_owned(),
                language: "none".to_owned(),
            },
            strips: Vec::new(),
            format: OutputFormat::Html,
            page_count: 0,
            scan: None,
            docx_uncompressed_bytes: None,
        },
    }
}

fn text_of(block: &Block) -> Option<&str> {
    match block {
        Block::Heading { text, .. }
        | Block::Paragraph { text }
        | Block::ListItem { text, .. }
        | Block::Quote { text }
        | Block::CodeBlock { text, .. }
        | Block::Footnote { text } => Some(text),
        Block::TableRow { cells } => cells.first().map(String::as_str),
    }
}

pub fn h(level: u8, text: &str) -> Block {
    Block::Heading {
        level,
        text: text.to_owned(),
    }
}
pub fn p(text: &str) -> Block {
    Block::Paragraph {
        text: text.to_owned(),
    }
}
pub fn li(text: &str) -> Block {
    Block::ListItem {
        ordered: false,
        text: text.to_owned(),
    }
}
pub fn q(text: &str) -> Block {
    Block::Quote {
        text: text.to_owned(),
    }
}
pub fn code(text: &str) -> Block {
    Block::CodeBlock {
        lang: Some("rust".to_owned()),
        text: text.to_owned(),
    }
}
pub fn digest(outcome: &KpExtractOutcome) -> String {
    format!("{outcome:?}")
}
