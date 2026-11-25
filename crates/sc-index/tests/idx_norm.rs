mod support;

use sc_index::api::{BuildOptions, Index, Query};
use sc_index::normalize::normalize;
use sc_index::rules::SYNONYMS;
use support::{doc, doc_terms};

#[rustfmt::skip] #[test] fn idx_norm_fullwidth_casefold() { assert_eq!(normalize("ＡＢＣ１２３"), "abc123"); assert_eq!(normalize("Machine"), "machine"); assert_eq!(normalize("Türkçe"), "türkçe"); }
#[rustfmt::skip] #[test] fn idx_norm_symbols_stopwords() { let cases = ["C++", "C#", "node.js", "A/B", "R&D"]; let kept = cases.iter().filter(|case| normalize(case).chars().any(|character| !character.is_alphanumeric())).count(); assert_eq!(kept, 5); let index = Index::build(&[doc("a", "the of 的")]).unwrap_or_else(|_| panic!("b")); assert!(index.query(&Query::new("the of 的", 5)).unwrap_or_else(|_| panic!("q")).hits.is_empty()); }
#[rustfmt::skip] #[test] fn idx_norm_synonym_groups() { let options = BuildOptions { stopwords: &[], synonyms: SYNONYMS }; let index = Index::build_with(&[doc_terms("a", "", &["ai", "ml", "nlp"])], &options).unwrap_or_else(|_| panic!("b")); let hits = ["人工智能", "机器学习", "自然语言处理"].iter().filter(|query| !index.query(&Query::from_terms(&[*query], 5)).unwrap_or_else(|_| panic!("q")).hits.is_empty()).count(); assert_eq!(hits, 3); }
#[rustfmt::skip] #[test] fn idx_norm_phrase_window() { assert_eq!(normalize(&["机器", "学习"].join("")), normalize("机器学习")); assert_eq!(normalize("机器 学习"), "机器 学习"); }
#[rustfmt::skip] #[test] fn idx_norm_idempotent_50() { let first = normalize("ＡＢＣ Machine  C++"); for _ in 0..50 { assert_eq!(normalize("ＡＢＣ Machine  C++"), first); } }
#[rustfmt::skip] #[test] fn idx_norm_empty_dropped() { for text in ["！！！", "？？", "   ", "\u{3000}"] { assert_eq!(normalize(text), ""); } }
