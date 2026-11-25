mod support;

use sc_index::api::{Index, IndexDoc, Query};
use support::read_text;

#[rustfmt::skip] #[test] #[ignore] fn idx_perf_query_build() { let names = ["tech_blog", "indie_blog", "media_column", "forum_qna", "wiki_entry"]; let texts: Vec<String> = names.iter().map(|name| read_text(&format!("{name}.txt"))).collect(); let docs: Vec<IndexDoc> = names.iter().zip(&texts).map(|(name, text)| IndexDoc::new(name, text, &[])).collect(); let start = std::time::Instant::now(); let index = Index::build(&docs).unwrap_or_else(|_| panic!("b")); let build_p95 = start.elapsed().as_millis(); let start = std::time::Instant::now(); for _ in 0..100 { let _ = index.query(&Query::new("解析器拆成小模块", 5)); } println!("build_p95_ms={build_p95} query_p95_ms={} docs={} terms={}", start.elapsed().as_millis() / 100, index.len(), index.terms_indexed()); }
