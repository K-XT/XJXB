//! 确定性：相同输入逐字节一致（SC3-A9/A12）。

mod support;

use std::collections::BTreeSet;

use sc_parser::api::{ParseDocument, ParseOptions, ParseOutcome, ParseRequest};
use support::fixture;

fn parse_bytes(bytes: &[u8], url: Option<&str>, content_type: Option<&str>) -> ParseDocument {
    let request = ParseRequest {
        html_bytes: bytes,
        url,
        content_type,
        options: ParseOptions::default(),
    };
    match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => panic!("unexpected failure: {failure}"),
    }
}

#[test]
fn test_repeat100_sha256_single() {
    let bytes = fixture::read("web/news_portal.html");
    let mut hashes = BTreeSet::new();
    let mut confidences = BTreeSet::new();
    for _ in 0..100 {
        let document = parse_bytes(&bytes, None, None);
        hashes.insert(fixture::blocks_sha256(&document.blocks));
        confidences.insert(document.confidence);
    }
    assert_eq!(hashes.len(), 1, "sha256 非单一：{hashes:?}");
    assert_eq!(confidences.len(), 1, "confidence 非恒等：{confidences:?}");
    println!(
        "sha256={} runs=100 confidence={}",
        hashes.iter().next().expect("hash"),
        confidences.iter().next().expect("confidence")
    );
}

#[test]
fn test_source_invariance() {
    let bytes = fixture::read("web/tech_blog.html");
    let variants = [
        (None, None),
        (Some("https://example.invalid/a"), None),
        (None, Some("text/html; charset=utf-8")),
        (Some("file:///tmp/x.html"), Some("text/html")),
    ];
    let mut hashes = BTreeSet::new();
    let mut metadata = BTreeSet::new();
    for (url, content_type) in variants {
        let document = parse_bytes(&bytes, url, content_type);
        hashes.insert(fixture::blocks_sha256(&document.blocks));
        metadata.insert(format!("{:?}", document.metadata));
    }
    assert_eq!(hashes.len(), 1, "source_variance != 0");
    assert_eq!(metadata.len(), 1, "metadata_variance != 0");
    println!("source_variance=0 metadata_variance=0");
}

#[test]
fn test_warning_order_stable() {
    let html = "<html><head><title>t</title>\
        <meta property=\"article:published_time\" content=\"2999-01-01\"></head>\
        <body><p>正文内容足够长一些并且可以正常解析。</p></body></html>";
    let options = ParseOptions {
        min_text_chars: 1,
        ..ParseOptions::default()
    };
    let mut orders = BTreeSet::new();
    for _ in 0..10 {
        let request = ParseRequest {
            html_bytes: html.as_bytes(),
            url: None,
            content_type: None,
            options: options.clone(),
        };
        let document = match sc_parser::pipeline::parse(&request) {
            ParseOutcome::Ok(document) => document,
            ParseOutcome::Err(failure) => panic!("unexpected failure: {failure}"),
        };
        let order: Vec<String> = document
            .warnings
            .iter()
            .map(|warning| format!("{:?}", warning.code))
            .collect();
        orders.insert(order);
    }
    assert_eq!(orders.len(), 1, "warning order unstable: {orders:?}");
    let order = orders.iter().next().expect("warnings");
    assert!(order.len() >= 2, "expected >=2 warnings, got {order:?}");
}
