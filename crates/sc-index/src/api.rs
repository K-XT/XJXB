//! 公开类型与 Index 门面：文档级召回、定点评分、确定性排序。
use crate::inverted::{self, IndexData};
use crate::rules::{MAX_TERM_CHARS, MAX_TERMS_PER_DOC};

pub const IDX_CONTRACT_VERSION: u32 = 1;

pub struct IndexDoc<'a> {
    pub doc_id: &'a str,
    pub text: &'a str,
    pub terms: &'a [&'a str],
}
impl<'a> IndexDoc<'a> {
    pub fn new(doc_id: &'a str, text: &'a str, terms: &'a [&'a str]) -> Self {
        Self {
            doc_id,
            text,
            terms,
        }
    }
}
pub struct Query<'a> {
    pub text: Option<&'a str>,
    pub terms: &'a [&'a str],
    pub top_k: u16,
}
impl<'a> Query<'a> {
    pub fn new(text: &'a str, top_k: u16) -> Self {
        Self {
            text: Some(text),
            terms: &[],
            top_k,
        }
    }
    pub fn from_terms(terms: &'a [&'a str], top_k: u16) -> Self {
        Self {
            text: None,
            terms,
            top_k,
        }
    }
}
#[derive(Default)]
pub struct BuildOptions<'a> {
    pub stopwords: &'a [&'a str],
    pub synonyms: &'a [(&'a str, &'a str)],
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fields {
    pub text: bool,
    pub canonical: bool,
    pub alias: bool,
    pub tag: bool,
}
impl Fields {
    pub(crate) fn apply(&mut self, flags: u8) {
        self.text |= flags & crate::rules::FLAG_TEXT != 0;
        self.canonical |= flags & crate::rules::FLAG_CANONICAL != 0;
        self.alias |= flags & crate::rules::FLAG_ALIAS != 0;
        self.tag |= flags & crate::rules::FLAG_TAG != 0;
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub doc_id: String,
    pub score: u32,
    pub matched_terms: Vec<String>,
    pub fields: Fields,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchStats {
    pub docs_indexed: u32,
    pub terms_indexed: u32,
    pub query_tokens: u32,
    pub hits_out: u32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningCode {
    TermDropped,
    QueryTruncated,
}
impl WarningCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TermDropped => "idx.term_dropped",
            Self::QueryTruncated => "idx.query_truncated",
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    pub code: WarningCode,
    pub detail: String,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchResult {
    pub hits: Vec<Hit>,
    pub warnings: Vec<Warning>,
    pub stats: SearchStats,
    pub truncated: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexErrorCode {
    InvalidDoc,
    InvalidOption,
    EmptyQuery,
    DuplicateDoc,
    LimitExceeded,
    RulesInvalid,
}
impl IndexErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidDoc => "idx.invalid_doc",
            Self::InvalidOption => "idx.invalid_option",
            Self::EmptyQuery => "idx.empty_query",
            Self::DuplicateDoc => "idx.duplicate_doc",
            Self::LimitExceeded => "idx.limit_exceeded",
            Self::RulesInvalid => "idx.rules_invalid",
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    DocId,
    Text,
    Terms,
    TopK,
    Docs,
    Tokens,
    Memory,
    Stopwords,
    Synonyms,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexError {
    pub code: IndexErrorCode,
    pub field: Option<Field>,
    pub detail: String,
}
pub type IndexOutcome = Result<SearchResult, IndexError>;

pub struct Index {
    data: IndexData,
}
impl Index {
    pub fn build(docs: &[IndexDoc<'_>]) -> Result<Index, IndexError> {
        Self::build_with(docs, &BuildOptions::default())
    }
    pub fn build_with(
        docs: &[IndexDoc<'_>],
        options: &BuildOptions<'_>,
    ) -> Result<Index, IndexError> {
        Self::build_with_tokenizer(
            docs,
            options,
            std::sync::Arc::new(crate::tokenize::JiebaTokenizer::new()),
        )
    }
    pub fn build_with_tokenizer(
        docs: &[IndexDoc<'_>],
        options: &BuildOptions<'_>,
        tokenizer: std::sync::Arc<dyn crate::tokenize::Tokenizer>,
    ) -> Result<Index, IndexError> {
        let _ = (MAX_TERMS_PER_DOC, MAX_TERM_CHARS);
        Ok(Self {
            data: inverted::build(docs, options, tokenizer)?,
        })
    }
    pub fn query(&self, query: &Query<'_>) -> IndexOutcome {
        inverted::query(&self.data, query)
    }
    pub fn len(&self) -> usize {
        self.data.docs.len()
    }
    pub fn is_empty(&self) -> bool {
        self.data.docs.is_empty()
    }
    pub fn terms_indexed(&self) -> usize {
        self.data.terms.len()
    }
    pub fn truncated(&self) -> bool {
        self.data.truncated
    }
    pub const fn contract_version(&self) -> u32 {
        IDX_CONTRACT_VERSION
    }
}
