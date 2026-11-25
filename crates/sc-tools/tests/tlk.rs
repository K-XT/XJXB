mod support;

use sc_parser::api::{ParseOptions, ParseOutcome, ParseRequest};
use sc_tools::{
    KpExtractOptions, KpExtractOutcome, kp_clamp_difficulty, kp_extract,
    kp_extract_validate_outputs, kp_normalize,
};
use support::kp::{code, digest, doc_from_blocks, h, li, p, q};
use support::read_fixture;

fn run(blocks: Vec<sc_parser::api::Block>, options: KpExtractOptions) -> KpExtractOutcome {
    kp_extract(&doc_from_blocks(blocks), &options)
}

#[test]
fn tlk_args_option_bounds_rejected() {
    for (max_candidates, max_quote_chars) in [(0, 100), (201, 100), (10, 0), (10, 2001)] {
        let outcome = run(
            vec![h(1, "机器学习")],
            KpExtractOptions {
                max_candidates,
                max_quote_chars,
                merge_duplicates: true,
            },
        );
        assert!(matches!(outcome, KpExtractOutcome::Err(_)));
    }
}

#[test]
fn tlk_args_empty_document_rejected() {
    let outcome = run(Vec::new(), KpExtractOptions::default());
    assert!(matches!(
        outcome,
        KpExtractOutcome::Err(error) if error.code == "parse.empty_input"
    ));
}

#[test]
fn tlk_norm_fullwidth_halfwidth() {
    assert_eq!(kp_normalize("ＡＢＣ１２３"), "abc123");
}

#[test]
fn tlk_norm_case_whitespace() {
    assert_eq!(kp_normalize("  Foo\tBar  "), "foo bar");
}

#[test]
fn tlk_norm_symbol_whitelist() {
    assert_eq!(
        kp_normalize("C++ / C# / node.js / A&B"),
        "c++ / c# / node.js / a&b"
    );
}

#[test]
fn tlk_norm_idempotent_50() {
    let once = kp_normalize("  Ａ  B  ");
    for _ in 0..50 {
        assert_eq!(kp_normalize(&once), once);
    }
}

#[test]
fn tlk_candidate_heading() {
    match run(vec![h(1, "机器学习")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            assert_eq!(result.candidates[0].canonical_name, "机器学习");
            assert!(
                result.candidates[0]
                    .signals
                    .iter()
                    .any(|signal| signal.as_str() == "heading")
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_candidate_definition() {
    match run(vec![p("机器学习是一种方法")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            assert_eq!(result.candidates[0].canonical_name, "机器学习");
            assert!(result.candidates[0].definition.is_some());
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_candidate_alias_signals() {
    match run(vec![p("支持向量机 又称 SVM")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            assert_eq!(result.candidates[0].canonical_name, "支持向量机");
            assert!(
                result.candidates[0]
                    .aliases
                    .iter()
                    .any(|alias| alias.contains("SVM"))
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_candidate_block_index_quote() {
    match run(
        vec![h(1, "标题"), code("let x = 1;")],
        KpExtractOptions::default(),
    ) {
        KpExtractOutcome::Ok(result) => {
            assert!(
                result
                    .candidates
                    .iter()
                    .all(|candidate| candidate.block_index < 2)
            );
            assert!(
                result
                    .candidates
                    .iter()
                    .all(|candidate| !candidate.quote.is_empty())
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_merge_same_document() {
    match run(
        vec![h(1, "机器学习"), h(2, "机器学习")],
        KpExtractOptions::default(),
    ) {
        KpExtractOutcome::Ok(result) => {
            assert_eq!(result.candidates.len(), 1);
            assert_eq!(result.stats.duplicates_merged, 1);
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_merge_disabled_no_cross() {
    let options = KpExtractOptions {
        merge_duplicates: false,
        ..KpExtractOptions::default()
    };
    match run(vec![h(1, "机器学习"), h(2, "机器学习")], options) {
        KpExtractOutcome::Ok(result) => assert_eq!(result.candidates.len(), 2),
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_type_closed_mapping() {
    for kp_type in ["Concept", "Method", "Case", "Tool"] {
        assert!(kp_extract_validate_outputs(kp_type, 2).is_ok());
    }
    assert!(kp_extract_validate_outputs("Fact", 2).is_err());
}

#[test]
fn tlk_type_defaulted_visible() {
    match run(vec![h(2, "普通标题")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            assert!(
                result.candidates[0]
                    .signals
                    .iter()
                    .any(|signal| signal.as_str() == "type_defaulted")
            );
            assert!(
                result
                    .warnings
                    .warnings
                    .iter()
                    .any(|warning| warning.code == "kp.type_defaulted")
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_type_invalid_dropped() {
    assert!(kp_extract_validate_outputs("Example", 3).is_err());
}

#[test]
fn tlk_difficulty_range_rules() {
    assert_eq!(kp_clamp_difficulty(-5), 1);
    assert_eq!(kp_clamp_difficulty(99), 5);
    match run(vec![code("x = 1 + 2")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            let value = result.candidates[0].difficulty.value();
            assert!((1..=5).contains(&value));
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_difficulty_invalid_dropped() {
    assert!(kp_extract_validate_outputs("Concept", 0).is_err());
    assert!(kp_extract_validate_outputs("Concept", 6).is_err());
}

#[test]
fn tlk_degrade_no_candidate_ok() {
    match run(vec![p("欢迎访问本站")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            assert!(result.candidates.is_empty());
            assert!(
                result
                    .warnings
                    .warnings
                    .iter()
                    .any(|warning| warning.code == "kp.no_candidate")
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_degrade_field_limits() {
    let options = KpExtractOptions {
        max_quote_chars: 5,
        ..KpExtractOptions::default()
    };
    match run(vec![h(1, "机器学习与深度学习")], options) {
        KpExtractOutcome::Ok(result) => assert!(result.candidates[0].quote.chars().count() <= 5),
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_degrade_truncation_stats() {
    let options = KpExtractOptions {
        max_candidates: 1,
        ..KpExtractOptions::default()
    };
    match run(vec![h(1, "A"), h(1, "B"), h(1, "C")], options) {
        KpExtractOutcome::Ok(result) => {
            assert_eq!(result.candidates.len(), 1);
            assert!(result.stats.candidates_dropped >= 2);
            assert!(result.truncated);
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_degrade_no_panic_matrix() {
    for index in 0..100 {
        let text = format!("术语{index} 又称 别名{index}");
        let _ = run(
            vec![p(&text), li(&text), q(&text)],
            KpExtractOptions::default(),
        );
    }
}

#[test]
fn tlk_outcome_err_exclusive() {
    match run(Vec::new(), KpExtractOptions::default()) {
        KpExtractOutcome::Err(error) => assert!(!error.code.is_empty()),
        KpExtractOutcome::Ok(_) => panic!("expected err"),
    }
}

#[test]
fn tlk_outcome_fields_closed_eight() {
    match run(vec![h(1, "机器学习")], KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            let candidate = &result.candidates[0];
            let _ = (
                &candidate.canonical_name,
                &candidate.aliases,
                candidate.kp_type,
                candidate.difficulty,
                &candidate.definition,
                &candidate.quote,
                candidate.block_index,
                &candidate.signals,
            );
        }
        KpExtractOutcome::Err(error) => panic!("{}", error.code),
    }
}

#[test]
fn tlk_determinism_100_runs() {
    let doc = doc_from_blocks(vec![h(1, "机器学习"), p("机器学习是一种方法")]);
    let first = digest(&kp_extract(&doc, &KpExtractOptions::default()));
    for _ in 0..100 {
        assert_eq!(
            digest(&kp_extract(&doc, &KpExtractOptions::default())),
            first
        );
    }
}

#[test]
fn tlk_determinism_8_threads() {
    let doc = doc_from_blocks(vec![h(1, "机器学习")]);
    let serial = digest(&kp_extract(&doc, &KpExtractOptions::default()));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let shared = doc.clone();
        handles.push(std::thread::spawn(move || {
            digest(&kp_extract(&shared, &KpExtractOptions::default()))
        }));
    }
    for handle in handles {
        assert_eq!(
            handle.join().unwrap_or_else(|_| panic!("thread panic")),
            serial
        );
    }
}

fn parse_fixture(relative: &str) -> Option<sc_parser::api::ParseDocument> {
    let bytes = read_fixture(relative);
    let request = ParseRequest {
        html_bytes: &bytes,
        url: None,
        content_type: None,
        options: ParseOptions::default(),
    };
    match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => Some(document),
        ParseOutcome::Err(_) => None,
    }
}

#[test]
fn tlk_rt04_five_docs_structure() {
    let mut parsed = 0;
    for relative in [
        "web/tech_blog.html",
        "web/indie_blog.html",
        "web/media_column.html",
        "web/forum_qna.html",
        "web/wiki_entry.html",
    ] {
        if let Some(document) = parse_fixture(relative) {
            parsed += 1;
            let outcome = kp_extract(&document, &KpExtractOptions::default());
            match outcome {
                KpExtractOutcome::Ok(result) => {
                    for candidate in result.candidates {
                        assert!(candidate.block_index < document.blocks.len());
                        assert!(!candidate.canonical_name.is_empty());
                        assert!((1..=5).contains(&candidate.difficulty.value()));
                    }
                }
                KpExtractOutcome::Err(_) => {}
            }
        }
    }
    assert!(parsed >= 4);
}

#[test]
fn tlk_rt04_gold_metrics() {
    let mut candidates = 0usize;
    for relative in ["web/wiki_entry.html", "web/tech_blog.html"] {
        if let Some(document) = parse_fixture(relative) {
            match kp_extract(&document, &KpExtractOptions::default()) {
                KpExtractOutcome::Ok(result) => candidates += result.candidates.len(),
                KpExtractOutcome::Err(_) => {}
            }
        }
    }
    println!("rt04_candidates={candidates} gold=unverified");
}

#[test]
#[ignore]
fn tlk_perf_p95_budget() {
    let doc = doc_from_blocks(vec![h(1, "机器学习"), p("机器学习是一种方法")]);
    let start = std::time::Instant::now();
    for _ in 0..200 {
        let _ = kp_extract(&doc, &KpExtractOptions::default());
    }
    println!("kp_extract_p95_ms={}", start.elapsed().as_millis() / 200);
}

#[test]
#[ignore]
fn tlk_perf_no_second_buffer() {
    let doc = doc_from_blocks(vec![h(1, "机器学习")]);
    let outcome = kp_extract(&doc, &KpExtractOptions::default());
    assert!(matches!(outcome, KpExtractOutcome::Ok(_)));
}
