//! T-10 9.2：格式分派、魔数优先与来源不变（5 例）。

mod support;

use sc_parser::api::{ParseDocument, ParseOptions, ParseOutcome, ParseRequest, WarningCode};
use support::{fixture, sha256};

fn parse(
    bytes: &[u8],
    hint: Option<&str>,
    content_type: Option<&str>,
    url: Option<&str>,
) -> ParseOutcome {
    let options = ParseOptions {
        format_hint: hint.map(str::to_owned),
        ..ParseOptions::default()
    };
    let request = ParseRequest {
        html_bytes: bytes,
        url,
        content_type,
        options,
    };
    sc_parser::pipeline::parse(&request)
}

fn expect_ok(outcome: ParseOutcome) -> ParseDocument {
    match outcome {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => {
            panic!(
                "expected ok, got code={:?} detail={:?}",
                failure.code, failure.detail
            )
        }
    }
}

fn format_name(document: &ParseDocument) -> String {
    format!("{:?}", document.stats.format)
}

fn mismatch_count(document: &ParseDocument) -> u32 {
    document
        .warnings
        .iter()
        .filter(|warning| warning.code == WarningCode::FormatDeclarationMismatch)
        .map(|warning| warning.count)
        .sum()
}

fn metadata_key(document: &ParseDocument) -> String {
    format!(
        "{:?}|{:?}|{:?}|{}",
        document.metadata.title,
        document.metadata.byline,
        document.metadata.published_at,
        document.metadata.language
    )
}

#[test]
fn sc4_entry_pdf_dispatch() {
    let bytes = fixture::read("docs/rt03/paper_two_column.pdf");
    let document = expect_ok(parse(&bytes, Some("sample.pdf"), Some("text/html"), None));
    assert_eq!(format_name(&document), "Pdf");
    assert_eq!(mismatch_count(&document), 1);
}

#[test]
fn sc4_entry_docx_dispatch() {
    let bytes = fixture::read("docs/rt03/course_notes.docx");
    let document = expect_ok(parse(&bytes, Some("sample.docx"), None, None));
    assert_eq!(format_name(&document), "Docx");
    assert_eq!(mismatch_count(&document), 0);
}

#[test]
fn sc4_entry_md_dispatch() {
    let bytes = fixture::read("docs/rt03/notes.md");
    let document = expect_ok(parse(&bytes, Some("sample.md"), None, None));
    assert_eq!(format_name(&document), "Markdown");
    assert_eq!(mismatch_count(&document), 0);
}

#[test]
fn sc4_entry_magic_over_declaration() {
    let bytes = fixture::read("docs/rt03/paper_two_column.pdf");
    let first = expect_ok(parse(
        &bytes,
        Some("sample.pdf"),
        Some("text/html"),
        Some("https://a.example/alpha"),
    ));
    let second = expect_ok(parse(
        &bytes,
        Some("sample.pdf"),
        Some("application/pdf"),
        Some("https://b.example/beta"),
    ));
    assert_eq!(format_name(&first), "Pdf");
    assert_eq!(format_name(&second), "Pdf");
    assert_eq!(mismatch_count(&first), 1);
    assert_eq!(
        fixture::blocks_sha256(&first.blocks),
        fixture::blocks_sha256(&second.blocks)
    );
    assert_eq!(
        sha256::hex(first.text.as_bytes()),
        sha256::hex(second.text.as_bytes())
    );
    assert_eq!(
        sha256::hex(metadata_key(&first).as_bytes()),
        sha256::hex(metadata_key(&second).as_bytes())
    );
    assert_eq!(first.confidence, second.confidence);
}

#[test]
fn sc4_entry_source_invariance() {
    for (path, hint) in [
        ("docs/rt03/paper_two_column.pdf", "sample.pdf"),
        ("docs/rt03/course_notes.docx", "sample.docx"),
        ("docs/rt03/notes.md", "sample.md"),
    ] {
        let bytes = fixture::read(path);
        let document = expect_ok(parse(&bytes, Some(hint), None, None));
        assert_eq!(document.stats.block_count, document.blocks.len(), "{path}");
        assert_eq!(
            document.stats.char_count,
            document.text.chars().count(),
            "{path}"
        );
    }
}
