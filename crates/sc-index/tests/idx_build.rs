mod support;

use sc_index::api::{Index, IndexErrorCode, Query};
use support::{build, doc, doc_terms};

fn query_digest(index: &Index) -> String {
    format!(
        "{:?}",
        index
            .query(&Query::new("学习", 5))
            .unwrap_or_else(|_| panic!("q"))
    )
}
#[rustfmt::skip] #[test] fn idx_build_empty() { assert!(build(&[]).is_empty()); }
#[rustfmt::skip] #[test] fn idx_build_idempotent() { let index = build(&[doc("a", "机器 学习"), doc("b", "深度 学习")]); let first = query_digest(&index); for _ in 0..100 { assert_eq!(query_digest(&index), first); } }
#[rustfmt::skip] #[test] fn idx_build_duplicate_doc() { let error = Index::build(&[doc("a", "x"), doc("a", "y")]).err().unwrap_or_else(|| panic!("e")); assert_eq!(error.code, IndexErrorCode::DuplicateDoc); }
#[rustfmt::skip] #[test] fn idx_build_failure_atomic() { let error = Index::build(&[doc("a", "x"), doc("", "y")]).err().unwrap_or_else(|| panic!("e")); assert_eq!(error.code, IndexErrorCode::InvalidDoc); }
#[rustfmt::skip] #[test] fn idx_df_full_scan() { let index = build(&[doc_terms("a", "", &["共享"]), doc_terms("b", "", &["共享", "独占"])]); let result = index.query(&Query::from_terms(&["共享"], 10)).unwrap_or_else(|_| panic!("q")); assert_eq!(result.stats.docs_indexed, 2); assert_eq!(result.hits.len(), 2); }
#[rustfmt::skip] #[test] fn idx_rebuild_replaces() { let first = build(&[doc_terms("a", "", &["甲"])]); let second = build(&[doc_terms("b", "", &["甲"])]); assert_eq!(first.query(&Query::from_terms(&["甲"], 5)).unwrap_or_else(|_| panic!("q")).hits[0].doc_id, "a"); assert_eq!(second.query(&Query::from_terms(&["甲"], 5)).unwrap_or_else(|_| panic!("q")).hits[0].doc_id, "b"); }
#[rustfmt::skip] #[test] fn idx_index_shape_closed() { let index = build(&[doc_terms("a", "", &["甲", "乙"])]); assert_eq!(index.len(), 1); assert_eq!(index.terms_indexed(), 2); assert!(!index.truncated()); assert_eq!(index.contract_version(), 1); }
