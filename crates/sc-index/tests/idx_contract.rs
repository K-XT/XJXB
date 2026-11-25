mod support;

use sc_index::api::{Index, IndexDoc, IndexErrorCode, WarningCode};
use sc_index::rules::{
    MAX_STOPWORDS, MAX_SYNONYMS, STOPWORDS, SYNONYMS, WEIGHT_ALIAS, WEIGHT_CANONICAL, WEIGHT_TAG,
    WEIGHT_TEXT,
};

#[rustfmt::skip] #[test] fn idx_doc_input_invalid() { let ids = ["".to_owned(), " ".to_owned(), "a".repeat(129), format!("a{}", '\u{0}'), format!("a{}", '\u{7f}')]; for id in &ids { assert_eq!(Index::build(&[IndexDoc::new(id, "x", &[])]).err().map(|error| error.code), Some(IndexErrorCode::InvalidDoc)); } let huge = "x".repeat(1_048_577); assert_eq!(Index::build(&[IndexDoc::new("a", &huge, &[])]).err().map(|error| error.code), Some(IndexErrorCode::InvalidDoc)); }
#[rustfmt::skip] #[test] fn idx_terms_limit_warning() { let terms: Vec<String> = (0..21).map(|index| format!("t{index}")).collect(); let refs: Vec<&str> = terms.iter().map(String::as_str).collect(); let index = Index::build(&[IndexDoc::new("a", "", &refs)]).unwrap_or_else(|_| panic!("b")); assert_eq!(index.len(), 1); assert!(index.terms_indexed() <= 20); }
#[rustfmt::skip] #[test] fn idx_error_code_detail_clamped() { for code in [IndexErrorCode::InvalidDoc, IndexErrorCode::InvalidOption, IndexErrorCode::EmptyQuery, IndexErrorCode::DuplicateDoc, IndexErrorCode::LimitExceeded, IndexErrorCode::RulesInvalid] { assert!(code.as_str().starts_with("idx.")); } let error = Index::build(&[IndexDoc::new("", "x", &[])]).err().unwrap_or_else(|| panic!("e")); assert!(error.detail.chars().count() <= 33); }
#[rustfmt::skip] #[test] fn idx_outcome_exclusive() { let outcome = Index::build(&[IndexDoc::new("", "x", &[])]); assert!(outcome.is_err()); assert!(outcome.ok().is_none()); }
#[rustfmt::skip] #[test] fn idx_warning_namespace() { for code in [WarningCode::TermDropped.as_str(), WarningCode::QueryTruncated.as_str()] { assert!(code.starts_with("idx.")); assert!(!code.is_empty()); } for code in [IndexErrorCode::InvalidDoc.as_str(), IndexErrorCode::EmptyQuery.as_str()] { assert!(!code.starts_with("idx.term_dropped") && !code.starts_with("idx.query_truncated")); } }
#[rustfmt::skip] #[test] fn idx_rules_single_source() { assert!(STOPWORDS.len() <= MAX_STOPWORDS); assert!(SYNONYMS.len() <= MAX_SYNONYMS); for weight in [WEIGHT_CANONICAL, WEIGHT_ALIAS, WEIGHT_TAG, WEIGHT_TEXT] { assert!(weight > 0); } }
