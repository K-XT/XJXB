//! T-10 9.5：DOCX 11 例（正文/标题/大纲/列表/表格/合并/脚注/alt/噪声/炸弹/旧格式）。

mod support;

use sc_parser::api::{
    Block, FailureCode, ParseDocument, ParseFailure, ParseOptions, ParseOutcome, ParseRequest,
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

fn course() -> ParseDocument {
    let bytes = fixture::read("docs/rt03/course_notes.docx");
    expect_ok(parse(&bytes, Some("course_notes.docx")))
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

fn table_rows(document: &ParseDocument) -> Vec<Vec<String>> {
    document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::TableRow { cells } => Some(cells.clone()),
            _ => None,
        })
        .collect()
}

fn footnote_texts(document: &ParseDocument) -> Vec<String> {
    document
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Footnote { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn count_files(root: &std::path::Path) -> usize {
    let mut total = 0;
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                total += count_files(&path);
            } else {
                total += 1;
            }
        }
    }
    total
}

#[test]
fn sc4_docx_body_text() {
    let document = course();
    assert!(document.text.contains("插入前文本保留插入文本"));
    assert!(document.text.contains("有序列表第一项"));
    assert!(document.text.contains("c1") || document.text.contains("r1c1"));
}

#[test]
fn sc4_docx_heading_levels() {
    let document = course();
    assert_eq!(heading_levels(&document), vec![1, 2, 3, 2, 1]);
    assert!(
        heading_levels(&document)
            .iter()
            .all(|level| (1..=6).contains(level))
    );
}

#[test]
fn sc4_docx_heading_outline() {
    let document = course();
    let levels = heading_levels(&document);
    assert_eq!(levels.len(), 5);
    assert_eq!(levels[2], 3, "outlineLvl 优先级");
}

#[test]
fn sc4_docx_list_ordered() {
    let document = course();
    assert_eq!(list_ordered(&document), vec![true, true, false]);
}

#[test]
fn sc4_docx_table_3x3() {
    let document = course();
    let rows = table_rows(&document);
    assert_eq!(rows.len(), 3);
    for row in &rows {
        assert_eq!(row.len(), 3);
    }
}

#[test]
fn sc4_docx_table_merged() {
    let document = course();
    let rows = table_rows(&document);
    assert_eq!(rows[1][1], "", "vMerge 延续格应为空串");
    let mut cells: Vec<&String> = rows
        .iter()
        .flat_map(|row| row.iter())
        .filter(|cell| !cell.is_empty())
        .collect();
    let before = cells.len();
    cells.sort();
    cells.dedup();
    assert_eq!(cells.len(), before, "cell_dup=0");
}

#[test]
fn sc4_docx_footnote_order() {
    let document = course();
    let footnotes = footnote_texts(&document);
    assert_eq!(footnotes.len(), 2);
    assert_eq!(footnotes[0], "第一条脚注定义");
    assert_eq!(footnotes[1], "第二条脚注定义");
}

#[test]
fn sc4_docx_alt_kept_dropped() {
    let document = course();
    assert!(document.text.contains("增长漏斗示意图"));
    assert!(!document.text.contains("logo"));
}

#[test]
fn sc4_docx_noise_revision() {
    let document = course();
    assert!(!document.text.contains("删除修订文本"));
    assert!(!document.text.contains("隐藏文本"));
    assert!(document.text.contains("保留插入文本"));
}

#[test]
fn sc4_docx_failure_zip_bomb() {
    let root = fixture::repo_root().join("crates");
    let before = count_files(&root);
    let bytes = fixture::read("docs/edge/zip_bomb.docx");
    let failure = expect_err(parse(&bytes, Some("zip_bomb.docx")));
    assert_eq!(failure.code, FailureCode::TooLarge);
    assert_eq!(failure.detail.as_deref(), Some("uncompressed_bytes"));
    assert_eq!(count_files(&root), before, "tmp_writes=0");
}

#[test]
fn sc4_docx_failure_legacy_and_missing() {
    let legacy = fixture::read("docs/edge/legacy.doc");
    let failure = expect_err(parse(&legacy, Some("legacy.doc")));
    assert_eq!(failure.code, FailureCode::NoContent);
    assert_eq!(failure.detail.as_deref(), Some("ole_container"));

    let missing = fixture::read("docs/edge/missing_document.docx");
    let failure = expect_err(parse(&missing, Some("missing_document.docx")));
    assert_eq!(failure.code, FailureCode::NoContent);
    assert_eq!(failure.detail.as_deref(), Some("corrupt"));
}
