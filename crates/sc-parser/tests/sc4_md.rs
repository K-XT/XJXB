//! T-10 9.6：Markdown 9 例（标题/段落/列表/引用/代码/表格/脚注/链接图片/HTML）。

mod support;

use sc_parser::api::{Block, ParseDocument, ParseOptions, ParseOutcome, ParseRequest, WarningCode};
use support::fixture;

fn parse(bytes: &[u8], hint: Option<&str>) -> ParseOutcome {
    let options = ParseOptions {
        format_hint: hint.map(str::to_owned),
        ..ParseOptions::default()
    };
    let request = ParseRequest {
        html_bytes: bytes,
        url: None,
        content_type: None,
        options,
    };
    sc_parser::pipeline::parse(&request)
}

fn expect_ok(outcome: ParseOutcome) -> ParseDocument {
    match outcome {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => panic!(
            "expected ok, got code={:?} detail={:?}",
            failure.code, failure.detail
        ),
    }
}

fn notes() -> ParseDocument {
    let bytes = fixture::read("docs/rt03/notes.md");
    expect_ok(parse(&bytes, Some("notes.md")))
}

fn heading_levels(document: &ParseDocument) -> Vec<u8> {
    document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Heading { level, .. } => Some(*level),
            _ => None,
        })
        .collect()
}

fn list_ordered(document: &ParseDocument) -> Vec<bool> {
    document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::ListItem { ordered, .. } => Some(*ordered),
            _ => None,
        })
        .collect()
}

#[test]
fn sc4_md_heading_atx_setext() {
    let document = notes();
    assert_eq!(heading_levels(&document), vec![1, 1, 2, 2, 3, 4, 5, 6]);
    assert_eq!(document.metadata.title, "一级标题");
}

#[test]
fn sc4_md_paragraph_hardbreak() {
    let document = notes();
    let paragraphs: Vec<&String> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Paragraph { text } => Some(text),
            _ => None,
        })
        .collect();
    assert!(paragraphs.len() >= 3, "paragraphs={}", paragraphs.len());
    assert!(
        paragraphs.iter().any(|text| text.contains('\n')),
        "hardbreak missing"
    );
}

#[test]
fn sc4_md_list_ordered() {
    let document = notes();
    assert_eq!(
        list_ordered(&document),
        vec![true, false, false, true, false, false]
    );
}

#[test]
fn sc4_md_quote_nested() {
    let document = notes();
    let quotes: Vec<&String> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Quote { text } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(quotes.len(), 1);
    assert!(quotes[0].contains("引用第一行"));
    assert!(quotes[0].contains("嵌套引用"));
}

#[test]
fn sc4_md_code_fence() {
    let document = notes();
    let codes: Vec<(Option<String>, &String)> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::CodeBlock { lang, text } => Some((lang.clone(), text)),
            _ => None,
        })
        .collect();
    assert_eq!(codes.len(), 1);
    assert_eq!(codes[0].0.as_deref(), Some("rust"));
    assert!(codes[0].1.contains("        println!"), "indent kept");
    assert!(codes[0].1.contains("\n\n"), "blank line kept");

    let unclosed = "```rust\nfn main() {\n".as_bytes();
    let outcome = parse(unclosed, Some("unclosed.md"));
    let document = expect_ok(outcome);
    assert!(
        document
            .warnings
            .iter()
            .any(|warning| warning.code == WarningCode::UnclosedFence),
        "unclosed_fence missing"
    );
}

#[test]
fn sc4_md_table_3x3() {
    let document = notes();
    let rows: Vec<Vec<String>> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::TableRow { cells } => Some(cells.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0].len(), 3);
    assert_eq!(rows[1].len(), 3);
    assert_eq!(rows[2].len(), 3);
    assert!(!document.text.contains("---"));
}

#[test]
fn sc4_md_footnote() {
    let document = notes();
    let footnotes: Vec<&String> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Footnote { text } => Some(text),
            _ => None,
        })
        .collect();
    assert_eq!(footnotes.len(), 2);
    assert_eq!(footnotes[0], "第一条脚注定义");
    assert_eq!(footnotes[1], "第二条脚注定义");
}

#[test]
fn sc4_md_link_image() {
    let document = notes();
    assert!(!document.text.contains("https://"), "url_leak");
    assert!(document.text.contains("增长漏斗示意图"));
    assert!(!document.text.contains("logo"));
    assert!(!document.text.contains("]("));
    assert!(!document.text.contains("!["));
    assert!(!document.text.contains("**"));
    assert!(!document.text.contains('`'));
}

#[test]
fn sc4_md_html_script_and_entity() {
    let document = notes();
    assert!(!document.text.contains("alert(1)"));
    assert!(document.text.contains("粗体"));
    assert!(document.text.contains('&'));
    assert!(!document.text.contains("&amp;"));
    assert!(!document.text.contains("<script"));
}
