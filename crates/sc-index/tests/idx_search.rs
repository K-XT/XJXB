mod support;

use sc_index::api::{BuildOptions, Field, Fields, Hit, Index, IndexErrorCode, Query, WarningCode};
use support::{build, doc, doc_terms, fake_tokenizer};

fn err_code(
    outcome: Result<sc_index::api::SearchResult, sc_index::api::IndexError>,
) -> Option<IndexErrorCode> {
    outcome.err().map(|error| error.code)
}
#[rustfmt::skip] #[test] fn idx_search_empty_query() { let index = build(&[]); assert_eq!(err_code(index.query(&Query::new("", 5))), Some(IndexErrorCode::EmptyQuery)); assert_eq!(err_code(index.query(&Query::from_terms(&[], 5))), Some(IndexErrorCode::EmptyQuery)); }
#[rustfmt::skip] #[test] fn idx_search_empty_index_no_hit() { let result = build(&[]).query(&Query::from_terms(&["甲"], 5)).unwrap_or_else(|_| panic!("q")); assert!(result.hits.is_empty()); assert_eq!(result.stats.docs_indexed, 0); assert!(result.warnings.is_empty()); }
#[rustfmt::skip] #[test] fn idx_search_topk_bounds() { let index = build(&[]); for top_k in [0u16, 101, u16::MAX] { assert_eq!(err_code(index.query(&Query::new("甲", top_k))), Some(IndexErrorCode::InvalidOption)); } for top_k in [1u16, 100] { assert!(index.query(&Query::new("甲", top_k)).is_ok()); } }
#[rustfmt::skip] #[test] fn idx_query_shape_truncate() { let index = build(&[doc("a", "x")]); let terms: Vec<String> = (0..65).map(|index| format!("t{index}")).collect(); let refs: Vec<&str> = terms.iter().map(String::as_str).collect(); let result = index.query(&Query::from_terms(&refs, 5)).unwrap_or_else(|_| panic!("q")); assert!(result.truncated); assert!(result.warnings.iter().any(|warning| warning.code == WarningCode::QueryTruncated)); assert_eq!(result.stats.query_tokens, 64); }
#[rustfmt::skip] #[test] fn idx_hit_fields_closed() { let index = build(&[doc_terms("a", "机器学习", &["机器学习"])]); let hit = index.query(&Query::new("机器学习", 5)).unwrap_or_else(|_| panic!("q")).hits[0].clone(); let Hit { doc_id, score, matched_terms, fields } = hit; let Fields { text, canonical, alias, tag } = fields; assert_eq!(doc_id, "a"); assert!(score > 0); assert!(!matched_terms.is_empty()); assert!(text || canonical); assert!(!alias); assert!(!tag); }
#[rustfmt::skip] #[test] fn idx_sort_rule_stable() { let index = build(&[doc("b", "苹果"), doc("a", "苹果"), doc("c", "苹果")]); let ids: Vec<String> = index.query(&Query::new("苹果", 10)).unwrap_or_else(|_| panic!("q")).hits.into_iter().map(|hit| hit.doc_id).collect(); assert_eq!(ids, vec!["a", "b", "c"]); }
#[rustfmt::skip] #[test] fn idx_score_recompute() { let index = build(&[doc_terms("a", "机器 学习", &["机器学习"]), doc("b", "机器 学习")]); let first = format!("{:?}", index.query(&Query::new("机器学习", 5)).unwrap_or_else(|_| panic!("q"))); for _ in 0..100 { assert_eq!(format!("{:?}", index.query(&Query::new("机器学习", 5)).unwrap_or_else(|_| panic!("q"))), first); } }
#[rustfmt::skip] #[test] fn idx_field_weight_order() { let index = Index::build_with_tokenizer(&[doc("text", "机器学习"), doc_terms("term", "", &["机器学习"])], &BuildOptions::default(), fake_tokenizer()).unwrap_or_else(|_| panic!("b")); let hits = index.query(&Query::from_terms(&["机器学习"], 5)).unwrap_or_else(|_| panic!("q")).hits; assert_eq!(hits[0].doc_id, "term"); assert!(hits[0].score > hits[1].score); assert!(hits[0].fields.canonical); assert!(hits[1].fields.text); let _ = Field::DocId; }
