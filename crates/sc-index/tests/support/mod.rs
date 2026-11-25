#![allow(dead_code)]
use sc_index::api::{Index, IndexDoc, SearchResult};
use sc_index::tokenize::{JiebaTokenizer, Tokenizer};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug)]
pub struct FakeTokenizer;
impl Tokenizer for FakeTokenizer {
    fn cut(&self, text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }
    fn name(&self) -> &'static str {
        "fake"
    }
}
pub fn fixtures_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/index")
}
pub fn read_text(rel: &str) -> String {
    std::fs::read_to_string(fixtures_root().join(rel)).unwrap_or_else(|_| panic!("fixture {rel}"))
}
pub fn doc<'a>(id: &'a str, text: &'a str) -> IndexDoc<'a> {
    IndexDoc::new(id, text, &[])
}
pub fn doc_terms<'a>(id: &'a str, text: &'a str, terms: &'a [&'a str]) -> IndexDoc<'a> {
    IndexDoc::new(id, text, terms)
}
pub fn build(docs: &[IndexDoc<'_>]) -> Index {
    Index::build(docs).unwrap_or_else(|_| panic!("build"))
}
pub fn search_digest(result: &SearchResult) -> String {
    format!("{result:?}")
}
pub fn fake_tokenizer() -> Arc<dyn Tokenizer> {
    Arc::new(FakeTokenizer)
}
pub fn jieba_tokenizer() -> Arc<dyn Tokenizer> {
    Arc::new(JiebaTokenizer::new())
}
fn field(line: &str, key: &str) -> String {
    let start = line.find(key).unwrap_or_else(|| panic!("key")) + key.len();
    let rest = &line[start..];
    let first = rest.find('"').unwrap_or_else(|| panic!("quote")) + 1;
    let end = rest[first..].find('"').unwrap_or_else(|| panic!("quote")) + first;
    rest[first..end].to_owned()
}
pub fn load_queries() -> Vec<(String, String)> {
    read_text("expected/queries.json")
        .lines()
        .filter(|line| line.contains("\"query\""))
        .map(|line| (field(line, "\"query\":"), field(line, "\"expected_doc\":")))
        .collect()
}
