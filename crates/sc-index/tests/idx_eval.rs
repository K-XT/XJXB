mod support;

use sc_index::api::{IndexDoc, Query};
use std::sync::Arc;
use support::{build, doc, load_queries, read_text};

#[rustfmt::skip] #[test] fn idx_determinism_100() { let index = build(&[doc("a", "机器 学习"), doc("b", "深度 学习")]); let first = format!("{:?}", index.query(&Query::new("学习", 5)).unwrap_or_else(|_| panic!("q"))); for _ in 0..100 { assert_eq!(format!("{:?}", index.query(&Query::new("学习", 5)).unwrap_or_else(|_| panic!("q"))), first); } }
#[rustfmt::skip] #[test] fn idx_concurrency_8() { let index = Arc::new(build(&[doc("a", "机器 学习"), doc("b", "深度 学习")])); let serial = format!("{:?}", index.query(&Query::new("学习", 5)).unwrap_or_else(|_| panic!("q"))); let mut handles = Vec::new(); for _ in 0..8 { let index = Arc::clone(&index); handles.push(std::thread::spawn(move || format!("{:?}", index.query(&Query::new("学习", 5)).unwrap_or_else(|_| panic!("q"))))); } for handle in handles { assert_eq!(handle.join().unwrap_or_else(|_| panic!("join")), serial); } }
#[rustfmt::skip] #[test] fn idx_recall_fixture_25() { let names = ["tech_blog", "indie_blog", "media_column", "forum_qna", "wiki_entry"]; let texts: Vec<String> = names.iter().map(|name| read_text(&format!("{name}.txt"))).collect(); let docs: Vec<IndexDoc> = names.iter().zip(&texts).map(|(name, text)| doc(name, text)).collect(); let index = build(&docs); let queries = load_queries(); assert_eq!(queries.len(), 25); let mut top1 = 0usize; let mut recall3 = 0usize; for (query, expected) in &queries { let hits = index.query(&Query::new(query, 3)).unwrap_or_else(|_| panic!("q")).hits; if hits.first().is_some_and(|hit| hit.doc_id == *expected) { top1 += 1; }
            if hits.iter().any(|hit| hit.doc_id == *expected) { recall3 += 1; } } println!("recall@3={recall3} top1={top1}"); assert!(recall3 >= 20); assert!(top1 >= 15); }
