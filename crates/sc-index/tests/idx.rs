use sc_index::api::{BuildOptions, Index, IndexDoc, IndexErrorCode, Query, WarningCode};

fn d<'a>(id: &'a str, text: &'a str, terms: &'a [&'a str]) -> IndexDoc<'a> {
    IndexDoc::new(id, text, terms)
}
fn build(docs: &[IndexDoc<'_>]) -> Index {
    Index::build(docs).unwrap_or_else(|_| panic!("build"))
}

#[test]
fn idx_build_empty() {
    assert!(build(&[]).is_empty());
}
#[test]
fn idx_build_duplicate() {
    let e = Index::build(&[d("a", "x", &[]), d("a", "y", &[])])
        .err()
        .unwrap_or_else(|| panic!("e"));
    assert_eq!(e.code, IndexErrorCode::DuplicateDoc);
}
#[test]
fn idx_build_empty_id() {
    let e = Index::build(&[d("", "x", &[])])
        .err()
        .unwrap_or_else(|| panic!("e"));
    assert_eq!(e.code, IndexErrorCode::InvalidDoc);
}
#[test]
fn idx_build_terms() {
    assert_eq!(build(&[d("a", "", &["甲", "乙"])]).terms_indexed(), 2);
}
#[test]
fn idx_build_synonym() {
    let options = BuildOptions {
        stopwords: &[],
        synonyms: &[("ai", "人工智能")],
    };
    let index = Index::build_with(&[d("a", "", &["ai"])], &options).unwrap_or_else(|_| panic!("b"));
    assert_eq!(
        index
            .query(&Query::from_terms(&["人工智能"], 5))
            .unwrap_or_else(|_| panic!("q"))
            .hits[0]
            .doc_id,
        "a"
    );
}
#[test]
fn idx_stopword() {
    let index = build(&[d("a", "的 机器学习", &[])]);
    assert!(
        index
            .query(&Query::from_terms(&["的"], 5))
            .unwrap_or_else(|_| panic!("q"))
            .hits
            .is_empty()
    );
}
#[test]
fn idx_norm_fullwidth() {
    assert_eq!(sc_index::normalize::normalize("ＡＢＣ"), "abc");
}
#[test]
fn idx_norm_ws() {
    assert_eq!(sc_index::normalize::normalize(" a \t b "), "a b");
}
#[test]
fn idx_norm_symbols() {
    assert_eq!(sc_index::normalize::normalize("C++ / C#"), "c++ / c#");
}
#[test]
fn idx_norm_truncate() {
    assert_eq!(
        sc_index::normalize::truncate_chars(&"a".repeat(100), 64).len(),
        64
    );
}
#[test]
fn idx_tokenize_cn() {
    let t = sc_index::tokenize::JiebaTokenizer::new();
    assert!(!sc_index::tokenize::Tokenizer::cut(&t, "机器学习").is_empty());
}
#[test]
fn idx_tokenize_en() {
    let t = sc_index::tokenize::JiebaTokenizer::new();
    assert!(
        sc_index::tokenize::Tokenizer::cut(&t, "hello world")
            .iter()
            .any(|v| v == "hello")
    );
}
#[test]
fn idx_search_text() {
    let index = build(&[d("a", "机器学习方法", &[])]);
    assert_eq!(
        index
            .query(&Query::new("机器学习", 5))
            .unwrap_or_else(|_| panic!("q"))
            .hits[0]
            .doc_id,
        "a"
    );
}
#[test]
fn idx_search_terms() {
    let index = build(&[d("a", "", &["机器学习"])]);
    assert_eq!(
        index
            .query(&Query::from_terms(&["机器学习"], 5))
            .unwrap_or_else(|_| panic!("q"))
            .hits
            .len(),
        1
    );
}
#[test]
fn idx_search_empty_query() {
    let index = build(&[d("a", "机器学习", &[])]);
    let e = index
        .query(&Query::new("", 5))
        .err()
        .unwrap_or_else(|| panic!("e"));
    assert_eq!(e.code, IndexErrorCode::EmptyQuery);
}
#[test]
fn idx_search_topk_bounds() {
    let index = build(&[d("a", "机器学习", &[])]);
    for k in [0u16, 101] {
        let e = index
            .query(&Query::new("机器学习", k))
            .err()
            .unwrap_or_else(|| panic!("e"));
        assert_eq!(e.code, IndexErrorCode::InvalidOption);
    }
}
#[test]
fn idx_search_no_hit() {
    let index = build(&[d("a", "机器学习", &[])]);
    assert!(
        index
            .query(&Query::new("量子计算", 5))
            .unwrap_or_else(|_| panic!("q"))
            .hits
            .is_empty()
    );
}
#[test]
fn idx_search_order() {
    let index = build(&[
        d("a", "机器学习", &["机器学习"]),
        d("b", "机器学习", &["机器学习"]),
    ]);
    let hits = index
        .query(&Query::from_terms(&["机器学习"], 5))
        .unwrap_or_else(|_| panic!("q"))
        .hits;
    assert!(hits[0].score >= hits[1].score);
}
#[test]
fn idx_contract_version() {
    assert_eq!(build(&[]).contract_version(), 1);
}
#[test]
fn idx_contract_codes() {
    let codes = [
        IndexErrorCode::InvalidDoc,
        IndexErrorCode::InvalidOption,
        IndexErrorCode::EmptyQuery,
        IndexErrorCode::DuplicateDoc,
        IndexErrorCode::LimitExceeded,
        IndexErrorCode::RulesInvalid,
    ];
    let unique: std::collections::BTreeSet<_> = codes.iter().map(|c| c.as_str()).collect();
    assert_eq!(unique.len(), 6);
    assert_eq!(WarningCode::QueryTruncated.as_str(), "idx.query_truncated");
}
#[test]
fn idx_eval_recall_top1() {
    let index = build(&[
        d("d1", "", &["python"]),
        d("d2", "", &["机器学习"]),
        d("d3", "", &["nlp"]),
    ]);
    assert_eq!(
        index
            .query(&Query::from_terms(&["机器学习"], 3))
            .unwrap_or_else(|_| panic!("q"))
            .hits[0]
            .doc_id,
        "d2"
    );
}
#[test]
fn idx_eval_determinism() {
    let index = build(&[d("a", "", &["机器学习"]), d("b", "", &["深度学习"])]);
    let first = format!(
        "{:?}",
        index
            .query(&Query::from_terms(&["机器学习", "深度学习"], 2))
            .unwrap_or_else(|_| panic!("q"))
    );
    for _ in 0..50 {
        assert_eq!(
            format!(
                "{:?}",
                index
                    .query(&Query::from_terms(&["机器学习", "深度学习"], 2))
                    .unwrap_or_else(|_| panic!("q"))
            ),
            first
        );
    }
}
#[test]
fn idx_norm_idempotent() {
    let once = sc_index::normalize::normalize("  Ai  中文 ");
    assert_eq!(sc_index::normalize::normalize(&once), once);
}
#[test]
fn idx_contract_truncated_initial() {
    assert!(!build(&[d("a", "机器学习", &[])]).truncated());
}
#[test]
#[ignore]
fn idx_perf_latency() {
    let index = build(&[d("a", "机器学习", &[])]);
    let start = std::time::Instant::now();
    for _ in 0..200 {
        let _ = index.query(&Query::from_terms(&["机器学习"], 10));
    }
    println!("idx_p95_ms={}", start.elapsed().as_millis() / 200);
}
