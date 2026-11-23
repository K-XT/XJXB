//! T-10 9.7/9.8：非功能 4 例（确定性 / 零网络写模型 / 契约封闭 / 性能）。

mod support;

use std::path::{Path, PathBuf};
use std::time::Instant;

use sc_parser::api::{Block, FailureCode, ParseOptions, ParseOutcome, ParseRequest};
use support::{fixture, percentile, sha256, verdict};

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

fn outcome_key(outcome: &ParseOutcome) -> String {
    match outcome {
        ParseOutcome::Ok(document) => format!(
            "{}|{}",
            fixture::blocks_sha256(&document.blocks),
            sha256::hex(document.text.as_bytes())
        ),
        ParseOutcome::Err(failure) => format!("err:{:?}|{:?}", failure.code, failure.detail),
    }
}

fn block_kind(block: &Block) -> &'static str {
    match block {
        Block::Heading { .. } => "heading",
        Block::Paragraph { .. } => "paragraph",
        Block::ListItem { .. } => "list_item",
        Block::Quote { .. } => "quote",
        Block::CodeBlock { .. } => "code_block",
        Block::Footnote { .. } => "footnote",
        Block::TableRow { .. } => "table_row",
    }
}

fn code_name(code: FailureCode) -> &'static str {
    match code {
        FailureCode::EmptyInput => "empty_input",
        FailureCode::InvalidEncoding => "invalid_encoding",
        FailureCode::NoContent => "no_content",
        FailureCode::TooLarge => "too_large",
        FailureCode::InvalidOption => "invalid_option",
        FailureCode::TitleMissing => "title_missing",
        FailureCode::ExtractionBelowThreshold => "extraction_below_threshold",
        FailureCode::TooDeep => "too_deep",
        FailureCode::NotHtml => "not_html",
    }
}

fn walk_rust(root: &Path, out: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk_rust(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                out.push(path);
            }
        }
    }
}

const FIXTURES: [&str; 15] = [
    "docs/rt03/paper_two_column.pdf",
    "docs/rt03/scanned.pdf",
    "docs/rt03/course_notes.docx",
    "docs/rt03/notes.md",
    "docs/edge/corrupt.pdf",
    "docs/edge/deep_objects.pdf",
    "docs/edge/pages_501.pdf",
    "docs/edge/legacy.doc",
    "docs/edge/missing_document.docx",
    "docs/edge/zip_bomb.docx",
    "docs/edge/invalid_utf8.md",
    "docs/edge/front_matter.md",
    "docs/edge/encrypted_owner_only.pdf",
    "docs/edge/encrypted_r6.pdf",
    "docs/edge/encrypted_user_password.pdf",
];

#[test]
fn sc4_nf_determinism_sha256() {
    let runs = 50;
    for path in [
        "docs/rt03/paper_two_column.pdf",
        "docs/rt03/course_notes.docx",
        "docs/rt03/notes.md",
    ] {
        let bytes = fixture::read(path);
        let hint = path.rsplit('/').next().unwrap_or(path);
        let first = outcome_key(&parse(&bytes, Some(hint)));
        for _ in 1..runs {
            assert_eq!(outcome_key(&parse(&bytes, Some(hint))), first, "{path}");
        }
        println!("sha256={first} runs={runs} fixture={path}");
    }
}

#[test]
fn sc4_nf_zero_network_write_model() {
    let root = fixture::repo_root().join("crates/sc-parser/src");
    let mut files = Vec::new();
    walk_rust(&root, &mut files);
    assert!(!files.is_empty());
    let needles = [
        "std::net",
        "reqwest",
        "http://",
        "File::create",
        "OpenOptions",
        "std::fs::write",
        "llm",
        "prompt",
        "Instant::now",
    ];
    let mut hits = 0;
    for path in &files {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        for needle in needles {
            hits += text.matches(needle).count();
        }
    }
    assert_eq!(hits, 0, "forbidden source hits");

    let long = format!("no-content-{}", "x".repeat(500));
    let options = ParseOptions {
        format_hint: Some(long),
        ..ParseOptions::default()
    };
    let request = ParseRequest {
        html_bytes: b"plain text without any structure",
        url: None,
        content_type: None,
        options,
    };
    if let ParseOutcome::Err(failure) = sc_parser::pipeline::parse(&request) {
        let detail = failure.detail.unwrap_or_default();
        assert!(detail.len() <= 33, "detail_len={}", detail.len());
        let forbidden = format!("{}_{}", "api", "key");
        assert!(!detail.contains(&forbidden));
        assert!(!detail.contains("token"));
    }
}

#[test]
fn sc4_nf_contract_closed() {
    let mut unknown_blocks = 0;
    let mut unknown_codes = 0;
    for path in FIXTURES {
        let bytes = fixture::read(path);
        let hint = path.rsplit('/').next().unwrap_or(path);
        match parse(&bytes, Some(hint)) {
            ParseOutcome::Ok(document) => {
                for block in &document.blocks {
                    if !matches!(
                        block_kind(block),
                        "heading"
                            | "paragraph"
                            | "list_item"
                            | "quote"
                            | "code_block"
                            | "footnote"
                            | "table_row"
                    ) {
                        unknown_blocks += 1;
                    }
                }
            }
            ParseOutcome::Err(failure) => {
                if !matches!(
                    code_name(failure.code),
                    "empty_input"
                        | "invalid_encoding"
                        | "no_content"
                        | "too_large"
                        | "invalid_option"
                        | "title_missing"
                        | "extraction_below_threshold"
                        | "too_deep"
                        | "not_html"
                ) {
                    unknown_codes += 1;
                }
            }
        }
    }
    assert_eq!(unknown_blocks, 0, "unknown_block_kinds");
    assert_eq!(unknown_codes, 0, "unknown_code");
}

#[test]
#[ignore]
fn sc4_nf_perf_budget() {
    let cases = [
        ("docs/rt03/paper_two_column.pdf", 2_000.0),
        ("docs/rt03/course_notes.docx", 500.0),
        ("docs/rt03/notes.md", 200.0),
    ];
    for (path, budget) in cases {
        let bytes = fixture::read(path);
        let hint = path.rsplit('/').next().unwrap_or(path);
        let _ = parse(&bytes, Some(hint));
        let mut samples = Vec::new();
        for _ in 0..20 {
            let start = Instant::now();
            let _ = parse(&bytes, Some(hint));
            samples.push(start.elapsed().as_secs_f64() * 1_000.0);
        }
        let p95 = percentile(&samples, 95);
        println!(
            "{}_p95_ms={p95:.2} budget={budget} verdict={}",
            hint.rsplit('.').next().unwrap_or(hint),
            verdict(p95, budget)
        );
        assert!(p95 <= budget, "{path} p95={p95}");
    }

    let (path, _) = cases[0];
    let bytes = fixture::read(path);
    support::reset_peak();
    let _ = parse(&bytes, Some(path.rsplit('/').next().unwrap_or(path)));
    let peak_mb = support::peak_bytes() as f64 / (1024.0 * 1024.0);
    let budget_mb = (12.0 * bytes.len() as f64 + 32.0 * 1024.0 * 1024.0) / (1024.0 * 1024.0);
    println!(
        "peak_mem_mb={peak_mb:.2} budget={budget_mb:.2} verdict={}",
        verdict(peak_mb, budget_mb)
    );
    assert!(peak_mb <= budget_mb);
}
