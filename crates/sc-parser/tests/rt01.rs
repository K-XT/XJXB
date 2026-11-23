//! RT-01：10 页合成 fixture 与人工金标比对。

mod support;

use std::collections::BTreeSet;

use sc_parser::api::{Block, ParseDocument, ParseOptions, ParseOutcome, ParseRequest, StripReason};
use support::{fixture, json};

const PAGES: [&str; 10] = [
    "news_portal",
    "tech_blog",
    "wechat_long",
    "forum_qna",
    "docs_site",
    "wiki_entry",
    "product_page",
    "gov_notice",
    "indie_blog",
    "media_column",
];

struct Golden {
    title: String,
    byline: String,
    published_at: String,
    language: String,
    must_include: Vec<String>,
    must_exclude: Vec<String>,
    block_sha256: String,
    reasons: Vec<String>,
    verdict: String,
    notes: String,
}

fn string(value: &json::Value) -> String {
    match value {
        json::Value::String(text) => text.clone(),
        other => panic!("expected string, got {other:?}"),
    }
}

fn array(value: &json::Value) -> Vec<String> {
    match value {
        json::Value::Array(items) => items.iter().map(string).collect(),
        other => panic!("expected array, got {other:?}"),
    }
}

fn field<'a>(value: &'a json::Value, key: &str) -> &'a json::Value {
    value.get(key).unwrap_or_else(|| panic!("missing {key}"))
}

fn load(name: &str) -> Golden {
    let path = fixture::path(&format!("web/expected/{name}.json"));
    let raw = std::fs::read_to_string(path).expect("read golden");
    let value = json::parse(&raw).expect("parse golden");
    let review = field(&value, "review");
    Golden {
        title: string(field(&value, "title")),
        byline: string(field(&value, "byline")),
        published_at: string(field(&value, "published_at")),
        language: string(field(&value, "language")),
        must_include: array(field(&value, "must_include")),
        must_exclude: array(field(&value, "must_exclude")),
        block_sha256: string(field(&value, "expected_block_sha256")),
        reasons: array(field(&value, "stripped_reasons_min")),
        verdict: string(field(review, "verdict")),
        notes: string(field(review, "notes")),
    }
}

fn parse(name: &str) -> ParseDocument {
    let bytes = fixture::read(&format!("web/{name}.html"));
    let request = ParseRequest {
        html_bytes: &bytes,
        url: None,
        content_type: None,
        options: ParseOptions::default(),
    };
    match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => panic!("{name} failed: {failure}"),
    }
}

fn brief(block: &Block) -> String {
    let (kind, text): (&str, String) = match block {
        Block::Heading { text, .. } => ("heading", text.clone()),
        Block::Paragraph { text } => ("paragraph", text.clone()),
        Block::ListItem { text, .. } => ("list_item", text.clone()),
        Block::Quote { text } => ("quote", text.clone()),
        Block::CodeBlock { text, .. } => ("code_block", text.clone()),
        Block::Footnote { text } => ("footnote", text.clone()),
        Block::TableRow { cells } => ("table_row", cells.join("|")),
    };
    let head: String = text.chars().take(32).collect();
    format!("{kind}:{head}")
}

fn briefs(blocks: &[Block]) -> String {
    let head: Vec<String> = blocks.iter().take(5).map(brief).collect();
    format!("blocks={} head={}", blocks.len(), head.join(","))
}

fn reason_name(reason: StripReason) -> &'static str {
    match reason {
        StripReason::Structural => "structural",
        StripReason::Ad => "ad",
        StripReason::Comment => "comment",
        StripReason::Login => "login",
        StripReason::Duplicate => "repeated",
        StripReason::LayoutTable => "layout_table",
        StripReason::LinkDensity => "link_density",
        StripReason::AuthorBio => "author_bio",
        StripReason::Hidden => "hidden",
        StripReason::RunningHeader => "running_header",
        StripReason::RunningFooter => "running_footer",
        StripReason::PageNumber => "page_number",
        StripReason::RevisionDeleted => "revision_deleted",
        StripReason::HiddenText => "hidden_text",
    }
}

#[test]
fn test_recall_200() {
    let mut total = 0usize;
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        let hits = golden
            .must_include
            .iter()
            .filter(|anchor| fixture::occurrences(&document.text, anchor) > 0)
            .count();
        println!("recall {name} hits={hits}/20");
        assert!(hits >= 17, "{name}: hits={hits}/20 < 17");
        total += hits;
    }
    println!("recall_total={total}/200");
    assert!(total >= 190, "recall={total}/200 < 190");
}

#[test]
fn test_residue_5pct() {
    assert_eq!(fixture::normalize("  A\n\tB  "), "a b");
    assert_eq!(
        fixture::residue_chars("x 0123456789 y 0123456789", "0123456789"),
        20
    );
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        let residue: usize = golden
            .must_exclude
            .iter()
            .map(|anchor| fixture::residue_chars(&document.text, anchor))
            .sum();
        let total = fixture::normalize(&document.text).chars().count().max(1);
        println!("residue {name} residue_chars={residue} text_chars={total}");
        assert!(
            residue * 100 <= total * 5,
            "{name}: residue_ratio={residue}/{total} > 5%"
        );
    }
}

#[test]
fn test_excluded_hits() {
    let mut hits = 0usize;
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        hits += golden
            .must_exclude
            .iter()
            .filter(|anchor| fixture::occurrences(&document.text, anchor) > 0)
            .count();
    }
    println!("excluded_hits={hits}/50");
    assert!(hits <= 10, "excluded_hits={hits} > 10");
}

#[test]
fn test_script_leak() {
    let markers = [
        "<script",
        "</script",
        "javascript:",
        "function(",
        "var ",
        "const ",
    ];
    for name in PAGES {
        let text = fixture::normalize(&parse(name).text);
        for marker in markers {
            assert!(
                !text.contains(marker),
                "{name}: script_leak marker={marker}"
            );
        }
    }
}

#[test]
fn test_metadata_10() {
    let (mut title, mut byline, mut published, mut language) = (0usize, 0usize, 0usize, 0usize);
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        if fixture::normalize(&document.metadata.title) == fixture::normalize(&golden.title) {
            title += 1;
        }
        let actual = document.metadata.byline.clone().unwrap_or_default();
        if fixture::normalize(&actual) == fixture::normalize(&golden.byline) {
            byline += 1;
        }
        let actual = document.metadata.published_at.clone().unwrap_or_default();
        if fixture::normalize(&actual) == fixture::normalize(&golden.published_at) {
            published += 1;
        }
        if fixture::normalize(&document.metadata.language) == fixture::normalize(&golden.language) {
            language += 1;
        }
    }
    println!("title={title}/10 byline={byline}/10 published={published}/10 language={language}/10");
    assert_eq!(title, 10, "title mismatch");
    assert_eq!(byline, 10, "byline mismatch");
    assert!(published >= 8, "published_at={published}/10 < 8");
    assert_eq!(language, 10, "language mismatch");
}

#[test]
fn test_block_sha256_10() {
    let mut missing = Vec::new();
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        let actual = fixture::blocks_sha256(&document.blocks);
        if golden.block_sha256.is_empty() {
            missing.push(format!("{name}={actual} {}", briefs(&document.blocks)));
            continue;
        }
        assert_eq!(
            golden.block_sha256,
            actual,
            "{name}: block sha256 mismatch {}",
            briefs(&document.blocks)
        );
    }
    assert!(
        missing.is_empty(),
        "待回填 expected_block_sha256:\n{}",
        missing.join("\n")
    );
}

#[test]
fn test_stripped_reasons_min() {
    let mut covered: BTreeSet<&'static str> = BTreeSet::new();
    for name in PAGES {
        let document = parse(name);
        let golden = load(name);
        let kinds: BTreeSet<&'static str> = document
            .stats
            .strips
            .iter()
            .map(|record| reason_name(record.reason))
            .collect();
        println!("reasons {name} kinds={kinds:?} min={:?}", golden.reasons);
        assert!(kinds.len() >= 2, "{name}: reason kinds < 2");
        for expected in &golden.reasons {
            assert!(
                kinds.contains(expected.as_str()),
                "{name}: missing reason {expected}"
            );
        }
        covered.extend(kinds);
    }
    for required in ["structural", "comment", "ad", "repeated"] {
        assert!(covered.contains(required), "10 页未覆盖 reason={required}");
    }
}

#[test]
fn test_review_verdict_zero_fix() {
    for name in PAGES {
        let golden = load(name);
        assert_eq!(golden.verdict, "ok", "{name}: review verdict != ok");
        assert!(!golden.notes.trim().is_empty(), "{name}: empty notes");
    }
    let raw =
        std::fs::read_to_string(fixture::path("web/expected/REVIEW.md")).expect("read REVIEW.md");
    let rows: Vec<&str> = raw
        .lines()
        .filter(|line| line.contains('|') && !line.starts_with("page |"))
        .collect();
    assert_eq!(rows.len(), 10, "REVIEW.md rows != 10");
    let fix = rows
        .iter()
        .filter(|line| line.split('|').nth(3).map(str::trim) == Some("fix"))
        .count();
    assert_eq!(fix, 0, "REVIEW.md verdict=fix count != 0");
}
