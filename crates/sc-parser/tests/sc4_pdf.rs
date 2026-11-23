//! T-10 9.3/9.4：PDF 11 例（文本 / 双栏 / 页眉页脚 / 跨页 / 扫描 / 元数据 / 失败 / 加密两态）。

mod support;

use sc_parser::api::{
    Block, FailureCode, ParseDocument, ParseFailure, ParseOptions, ParseOutcome, ParseRequest,
    StripReason, WarningCode,
};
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

fn expect_err(outcome: ParseOutcome) -> ParseFailure {
    match outcome {
        ParseOutcome::Ok(document) => {
            panic!("expected failure, got {} blocks", document.blocks.len())
        }
        ParseOutcome::Err(failure) => failure,
    }
}

fn type1() -> Vec<u8> {
    b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec()
}

fn type0() -> Vec<u8> {
    b"<< /Type /Font /Subtype /Type0 /BaseFont /Fake /Encoding /Identity-H >>".to_vec()
}

/// 最小 PDF：`resources` 由调用方按 `font_start = 3 + 页数` 拼好。
fn build_pdf(
    contents: &[String],
    resources: &str,
    fonts: &[Vec<u8>],
    info_title: Option<&str>,
) -> Vec<u8> {
    let pages = contents.len();
    let font_start = 3 + pages;
    let stream_start = font_start + fonts.len();
    let mut objects: Vec<Vec<u8>> = Vec::new();
    objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..pages)
        .map(|index| format!("{} 0 R", 3 + index))
        .collect();
    objects.push(
        format!(
            "<< /Type /Pages /Kids [{}] /Count {pages} >>",
            kids.join(" ")
        )
        .into_bytes(),
    );
    for index in 0..pages {
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << {resources} >> /Contents {} 0 R >>",
                stream_start + index
            )
            .into_bytes(),
        );
    }
    objects.extend_from_slice(fonts);
    for content in contents {
        objects.push(
            format!(
                "<< /Length {} >>\nstream\n{}\nendstream",
                content.len(),
                content
            )
            .into_bytes(),
        );
    }
    let info = info_title.map(|title| {
        objects.push(format!("<< /Title ({title}) >>").into_bytes());
        objects.len()
    });
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, body) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", index + 1).into_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).into_bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").into_bytes());
    }
    let info = info
        .map(|number| format!(" /Info {number} 0 R"))
        .unwrap_or_default();
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R{info} >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .into_bytes(),
    );
    out
}

fn text_at(x: i64, y: i64, text: &str) -> String {
    format!("BT /F1 12 Tf 1 0 0 1 {x} {y} Tm ({text}) Tj ET")
}

#[test]
fn sc4_pdf_text_single_column() {
    let first = "Single column first paragraph with enough characters";
    let second = "Single column second paragraph after a larger vertical gap";
    let content = format!("{}\n{}", text_at(72, 650, first), text_at(72, 560, second));
    let pdf = build_pdf(&[content], "/Font << /F1 4 0 R >>", &[type1()], None);
    let document = expect_ok(parse(&pdf, Some("single.pdf")));
    let first_at = document.text.find(first).expect("first paragraph");
    let second_at = document.text.find(second).expect("second paragraph");
    assert!(first_at < second_at);
    let scan = document.stats.scan.expect("pdf scan stats");
    assert_eq!(scan.unmapped_glyph_count, 0);
}

#[test]
fn sc4_pdf_text_unmapped() {
    let mapped = "Mapped text used to keep the page above scan threshold";
    let content = format!(
        "{}\nBT /F2 12 Tf 1 0 0 1 72 600 Tm <00410042> Tj ET",
        text_at(72, 650, mapped)
    );
    let pdf = build_pdf(
        &[content],
        "/Font << /F1 4 0 R /F2 5 0 R >>",
        &[type1(), type0()],
        None,
    );
    let document = expect_ok(parse(&pdf, Some("unmapped.pdf")));
    let scan = document.stats.scan.expect("pdf scan stats");
    assert!(scan.unmapped_glyph_count > 0);
    assert!(!document.text.contains('\u{FFFD}'));
}

#[test]
fn sc4_pdf_layout_two_column() {
    let bytes = fixture::read("docs/rt03/paper_two_column.pdf");
    let document = expect_ok(parse(&bytes, Some("paper.pdf")));
    let order = [
        "Left paragraph 1 line 1",
        "Left paragraph 2 line 1",
        "Left paragraph 3 line 1",
        "Right paragraph 1 line 1",
        "Right paragraph 2 line 1",
        "Right paragraph 3 line 1",
    ];
    let mut cursor = 0;
    for needle in order {
        let at = document
            .text
            .find(needle)
            .unwrap_or_else(|| panic!("{needle}"));
        assert!(at >= cursor, "interleave at {needle}");
        cursor = at;
    }
    let title = document
        .text
        .find("Advances in Synthetic Systems")
        .expect("title");
    let left = document.text.find("Left paragraph 1 line 1").expect("left");
    assert!(title < left);
}

#[test]
fn sc4_pdf_layout_header_footer() {
    let bytes = fixture::read("docs/rt03/paper_two_column.pdf");
    let document = expect_ok(parse(&bytes, Some("paper.pdf")));
    for needle in [
        "Journal of Synthetic Studies",
        "Synthetic Systems Preprint",
        "- 1 -",
        "- 2 -",
    ] {
        assert_eq!(fixture::occurrences(&document.text, needle), 0, "{needle}");
    }
    let reasons: Vec<StripReason> = document
        .stats
        .strips
        .iter()
        .map(|record| record.reason)
        .collect();
    assert!(reasons.contains(&StripReason::RunningHeader));
    assert!(reasons.contains(&StripReason::RunningFooter));
    assert!(reasons.contains(&StripReason::PageNumber));
}

#[test]
fn sc4_pdf_layout_cross_page() {
    let bytes = fixture::read("docs/rt03/paper_two_column.pdf");
    let document = expect_ok(parse(&bytes, Some("paper.pdf")));
    let merged = document
        .blocks
        .iter()
        .filter(|block| match block {
            Block::Paragraph { text } => {
                text.contains("Right paragraph 3") && text.contains("continuing paragraph 1")
            }
            _ => false,
        })
        .count();
    assert_eq!(merged, 1, "merged_blocks");
    let titles = document
        .blocks
        .iter()
        .filter(|block| match block {
            Block::Paragraph { text } => text.contains("Advances in Synthetic Systems"),
            _ => false,
        })
        .count();
    assert_eq!(titles, 1);
}

#[test]
fn sc4_pdf_scan_all_pages() {
    let bytes = fixture::read("docs/rt03/scanned.pdf");
    let failure = expect_err(parse(&bytes, Some("scanned.pdf")));
    assert_eq!(failure.code, FailureCode::NoContent);
    assert_eq!(failure.detail.as_deref(), Some("scanned"));
    let clean = impact_clean_pdf();
    let document = expect_ok(parse(&clean, Some("clean.pdf")));
    let scan = document.stats.scan.expect("pdf scan stats");
    assert!(!scan.needs_ocr);
    assert_eq!(scan.scanned_page_count, 0);
}

fn impact_clean_pdf() -> Vec<u8> {
    let content = text_at(72, 650, "Clean page body with enough characters");
    build_pdf(&[content], "/Font << /F1 4 0 R >>", &[type1()], None)
}

#[test]
fn sc4_pdf_meta_title_priority() {
    let content = text_at(72, 650, "Metadata priority probe with enough characters");
    let with_info = build_pdf(
        std::slice::from_ref(&content),
        "/Font << /F1 4 0 R >>",
        &[type1()],
        Some("Info Title"),
    );
    let document = expect_ok(parse(&with_info, Some("fallback.pdf")));
    assert_eq!(document.metadata.title, "Info Title");
    let without_info = build_pdf(&[content], "/Font << /F1 4 0 R >>", &[type1()], None);
    let document = expect_ok(parse(&without_info, Some("fallback.pdf")));
    assert_eq!(document.metadata.title, "fallback");
}

#[test]
fn sc4_pdf_encrypted_empty_password() {
    sc_parser::api_documents::crypto_kat_selftest()
        .unwrap_or_else(|primitive| panic!("KAT failed: {primitive}"));
    for name in ["encrypted_owner_only.pdf", "encrypted_r6.pdf"] {
        let bytes = fixture::read(&format!("docs/edge/{name}"));
        let document = expect_ok(parse(&bytes, Some(name)));
        assert!(!document.blocks.is_empty(), "{name}");
        assert!(!document.text.is_empty(), "{name}");
        assert_eq!(format!("{:?}", document.stats.format), "Pdf");
        assert_eq!(
            document
                .warnings
                .iter()
                .filter(|warning| warning.code == WarningCode::EncryptedDocument)
                .count(),
            0,
            "{name}"
        );
    }
}

#[test]
fn sc4_pdf_failure_encrypted() {
    let bytes = fixture::read("docs/edge/encrypted_user_password.pdf");
    let failure = expect_err(parse(&bytes, Some("encrypted_user_password.pdf")));
    assert_eq!(failure.code, FailureCode::NoContent);
    assert_eq!(failure.detail.as_deref(), Some("encrypted"));
}

#[test]
fn sc4_pdf_failure_corrupt() {
    let bytes = fixture::read("docs/edge/corrupt.pdf");
    let failure = expect_err(parse(&bytes, Some("corrupt.pdf")));
    assert_eq!(failure.code, FailureCode::NoContent);
}

#[test]
fn sc4_pdf_failure_limits() {
    let bytes = fixture::read("docs/edge/pages_501.pdf");
    let failure = expect_err(parse(&bytes, Some("pages_501.pdf")));
    assert_eq!(failure.code, FailureCode::TooLarge);
    assert_eq!(failure.detail.as_deref(), Some("page_count"));

    let body = "Page body text longer than twenty characters for threshold";
    let contents: Vec<String> = (0..500).map(|_| text_at(72, 650, body)).collect();
    let pdf = build_pdf(&contents, "/Font << /F1 503 0 R >>", &[type1()], None);
    if let ParseOutcome::Err(failure) = parse(&pdf, Some("limit500.pdf")) {
        panic!(
            "500 pages rejected: code={:?} detail={:?}",
            failure.code, failure.detail
        );
    }

    let long = format!(
        "BT /F1 12 Tf 1 0 0 1 72 650 Tm ({}) Tj ET",
        "a".repeat(200_001)
    );
    let pdf = build_pdf(&[long], "/Font << /F1 4 0 R >>", &[type1()], None);
    let failure = expect_err(parse(&pdf, Some("long.pdf")));
    assert_eq!(failure.code, FailureCode::TooLarge);
    assert_eq!(failure.detail.as_deref(), Some("page_chars"));
}
