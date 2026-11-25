mod support;

use sc_index::api::{BuildOptions, Index};
use sc_index::tokenize::{JiebaTokenizer, Tokenizer};
use support::{doc, fake_tokenizer};

#[rustfmt::skip] #[test] fn idx_tokenize_chinese() { let tokens = JiebaTokenizer::new().cut("知识点抽取与倒排召回"); assert!(tokens.len() >= 3); assert!(tokens.join("").contains("知识点")); }
#[rustfmt::skip] #[test] fn idx_tokenize_english_mixed() { let tokens = JiebaTokenizer::new().cut("sc-index T-16 1.0 node.js"); assert!(tokens.len() >= 3); assert!(tokens.iter().any(|token| token.contains("index") || token.contains("node"))); }
#[rustfmt::skip] #[test] fn idx_tokenize_punct_only() { for text in ["", "   ", "！？。"] { assert!(JiebaTokenizer::new().cut(text).is_empty()); } }
#[rustfmt::skip] #[test] fn idx_tokenize_deterministic_100() { let tokenizer = JiebaTokenizer::new(); let first = tokenizer.cut("知识点抽取与倒排召回 sc-index"); for _ in 0..100 { assert_eq!(tokenizer.cut("知识点抽取与倒排召回 sc-index"), first); } }
#[rustfmt::skip] #[test] fn idx_tokenize_limits_truncate() { let text = "w ".repeat(20_001); let index = Index::build_with_tokenizer(&[doc("a", &text)], &BuildOptions::default(), fake_tokenizer()).unwrap_or_else(|_| panic!("b")); assert!(index.truncated()); }
