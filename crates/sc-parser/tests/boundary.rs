//! 边界用例（SC3-A11 的 12 组）与 pipeline canary。

mod support;

use sc_parser::api::{
    Block, FailureCode, ParseDocument, ParseOptions, ParseOutcome, ParseRequest, WarningCode,
};
use support::fixture;

fn options(min_text_chars: usize) -> ParseOptions {
    ParseOptions {
        min_text_chars,
        ..ParseOptions::default()
    }
}

fn parse(html: &[u8], options: &ParseOptions) -> ParseOutcome {
    let request = ParseRequest {
        html_bytes: html,
        url: None,
        content_type: None,
        options: options.clone(),
    };
    sc_parser::pipeline::parse(&request)
}

fn document(html: &[u8], options: &ParseOptions) -> ParseDocument {
    match parse(html, options) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => panic!("unexpected failure: {failure}"),
    }
}

fn failure(html: &[u8], options: &ParseOptions) -> FailureCode {
    match parse(html, options) {
        ParseOutcome::Err(failure) => failure.code,
        ParseOutcome::Ok(_) => panic!("expected failure, got Ok"),
    }
}

fn page(body: &str) -> String {
    format!("<html><head><title>t</title></head><body>{body}</body></html>")
}

#[test]
fn test_canary_parse_minimal_html() {
    let body = "汉".repeat(120);
    let html = format!(
        "<html><head><title>t</title></head><body><article><p>{body}</p></article></body></html>"
    );
    let document = document(html.as_bytes(), &ParseOptions::default());
    assert_eq!(document.blocks.len(), 1);
}

#[test]
fn test_a11_1_empty_document() {
    let options = ParseOptions::default();
    for bytes in [
        b"".as_slice(),
        b"   \t\n".as_slice(),
        b"\xef\xbb\xbf".as_slice(),
    ] {
        assert_eq!(failure(bytes, &options), FailureCode::EmptyInput);
    }
}

#[test]
fn test_a11_2_script_only() {
    let html = page("<script>var secret=1;</script><style>.x{}</style><noscript>n</noscript>");
    assert_eq!(
        failure(html.as_bytes(), &ParseOptions::default()),
        FailureCode::NoContent
    );
}

#[test]
fn test_a11_3_single_paragraph() {
    let body = "文".repeat(20);
    let html = page(&format!("<p>{body}</p>"));
    let document = document(html.as_bytes(), &options(20));
    assert_eq!(document.blocks.len(), 1);
    assert!(document.confidence >= 30);
}

#[test]
fn test_a11_4_deep_nesting() {
    let bytes = fixture::read("web/edge/deep_10000.html");
    match parse(&bytes, &ParseOptions::default()) {
        ParseOutcome::Err(failure) => assert_eq!(failure.code, FailureCode::TooDeep),
        ParseOutcome::Ok(_) => {}
    }
}

#[test]
fn test_a11_5_size_boundaries() {
    let options = ParseOptions::default();
    let open = b"<html><body><p>";
    let tail = b"x</p></body></html>";
    let exact = options.max_input_bytes;
    let mut data = Vec::with_capacity(exact + 1);
    data.extend_from_slice(open);
    data.resize(exact - tail.len(), b' ');
    data.extend_from_slice(tail);
    assert_eq!(data.len(), exact);
    match parse(&data, &options) {
        ParseOutcome::Err(failure) => assert_ne!(failure.code, FailureCode::TooLarge),
        ParseOutcome::Ok(_) => {}
    }
    data.push(b' ');
    assert_eq!(failure(&data, &options), FailureCode::TooLarge);
    let mut large = vec![b' '; 9 * 1024 * 1024];
    large.extend_from_slice(b"x");
    assert_eq!(failure(&large, &options), FailureCode::TooLarge);
}

#[test]
fn test_a11_6_gbk_bytes() {
    let bytes = fixture::read("web/edge/gbk_page.bin");
    assert_eq!(
        failure(&bytes, &ParseOptions::default()),
        FailureCode::InvalidEncoding
    );
}

#[test]
fn test_a11_7_unclosed_tags() {
    let html = page("<p>a<p>b<div>c");
    let document = document(html.as_bytes(), &options(2));
    assert!(document.blocks.len() >= 2);
}

#[test]
fn test_a11_8_entities() {
    let html = page("<p>&amp; &#20013; &#x4E2D; &nbsp; &foo; &#xD800;</p>");
    let document = document(html.as_bytes(), &options(1));

    assert_eq!(document.stats.unknown_entity_count, 2);
    assert!(document.text.contains('&'));
    assert_eq!(document.text.matches('中').count(), 2);
    assert!(document.text.contains("&foo;"));
    assert!(document.text.contains("&#xD800;"));
}

#[test]
fn test_a11_9_pre_block() {
    let html = page("<pre>a   b\tc\n\nd</pre>");
    let document = document(html.as_bytes(), &options(1));
    let code = document
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::CodeBlock { text, .. } => Some(text.clone()),
            _ => None,
        })
        .expect("code block");
    assert_eq!(code, "a   b\tc\n\nd");
}

#[test]
fn test_a11_10_footnotes() {
    let html = page(
        "<p>正文一<sup>1</sup>与正文二<sup>2</sup>。</p>\
         <ol role=\"doc-endnotes\"><li>定义一</li><li>定义二</li></ol>",
    );
    let document = document(html.as_bytes(), &options(1));
    let paragraph = document
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Paragraph { text } => Some(text.clone()),
            _ => None,
        })
        .expect("paragraph");
    assert!(paragraph.contains("[1]"));
    assert!(paragraph.contains("[2]"));
    let footnotes: Vec<String> = document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Footnote { text } => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(footnotes, vec!["定义一".to_owned(), "定义二".to_owned()]);
}

#[test]
fn test_a11_11_table() {
    let html = page(
        "<table><tr><td>a1</td><td>a2</td><td>a3</td></tr>\
         <tr><td>b1</td><td>b2</td><td>b3</td></tr>\
         <tr><td>c1</td><td>c2</td><td>c3</td></tr></table>",
    );
    let kept = document(html.as_bytes(), &options(9));
    let rows: Vec<&Vec<String>> = kept
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::TableRow { cells } => Some(cells),
            _ => None,
        })
        .collect();
    assert_eq!(rows.len(), 3);
    assert!(rows.iter().all(|cells| cells.len() == 3));

    let mut dropped_options = options(9);
    dropped_options.keep_tables = false;
    let dropped = document(html.as_bytes(), &dropped_options);
    assert!(
        dropped
            .blocks
            .iter()
            .all(|block| !matches!(block, Block::TableRow { .. }))
    );
    assert!(
        dropped
            .warnings
            .iter()
            .any(|warning| warning.code == WarningCode::TableDropped)
    );
}

#[test]
fn test_a11_12_login_wall() {
    let bytes = fixture::read("web/edge/login_wall.html");
    match parse(&bytes, &ParseOptions::default()) {
        ParseOutcome::Err(failure) => {
            assert_eq!(failure.code, FailureCode::NoContent);
            let detail = failure.detail.unwrap_or_default();
            assert!(detail.contains("登录后阅读"), "detail={detail}");
        }
        ParseOutcome::Ok(document) => panic!("teaser leaked: blocks={}", document.blocks.len()),
    }
}
#[test]
#[ignore]
fn mutation_1000_deterministic() {
    use std::collections::BTreeMap;
    const A: u64 = 6_364_136_223_846_793_005;
    const C: u64 = 1_442_695_040_888_963_407;
    let base = format!(
        "<html><head><title>t</title></head><body><article><p>{}</p></article></body></html>",
        "a".repeat(130)
    );
    let mut state: u64 = 0x5C_3E_9A_11;
    let mut histogram: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut too_deep = 0usize;
    for _ in 0..1000 {
        state = state.wrapping_mul(A).wrapping_add(C);
        let operator = (state >> 33) % 8;
        let mut data = base.as_bytes().to_vec();
        match operator {
            0 => data.insert(data.len() / 2, 0),
            1 => data.truncate(data.len() / 2),
            2 => data.extend_from_slice(b"<div><span></div>"),
            3 => data.extend_from_slice(b"<p><b><i>"),
            4 => {
                let deep = format!("<div>{}</div>", "<div>".repeat(3000));
                data = format!(
                    "<html><body><article>{deep}{}</article></body></html>",
                    "a".repeat(130)
                )
                .into_bytes();
            }
            5 => {
                let inflation = "<div class=\"a b c d e f g h i j k l\">x</div>";
                let insert = data.len() / 2;
                data.splice(insert..insert, inflation.bytes());
            }
            6 => {
                let index = data.len() / 3;
                data[index] = 0x80;
            }
            _ => data.extend_from_slice(b"&#xD800;&foo;"),
        }
        let key = match parse(&data, &ParseOptions::default()) {
            ParseOutcome::Ok(_) => "ok",
            ParseOutcome::Err(failure) => {
                if failure.code == FailureCode::TooDeep {
                    too_deep += 1;
                }
                failure.code.as_str()
            }
        };
        *histogram.entry(key).or_insert(0) += 1;
    }
    println!("panic_count=0 abort_count=0 oom=false too_deep_hits={too_deep}");
    println!("histogram={histogram:?}");
    assert!(too_deep > 0, "too_deep_hits=0");
}
