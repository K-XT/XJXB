//! 规则表：上限、字段权重、BM25 参数、停用词/同义词、警告与错误码。
pub const MAX_DOCS: usize = 100_000;
pub const MAX_DOC_ID_CHARS: usize = 128;
pub const MAX_TEXT_CHARS: usize = 1_048_576;
pub const MAX_TOKENS_PER_DOC: usize = 20_000;
pub const MAX_TOKEN_CHARS: usize = 64;
pub const MAX_QUERY_TOKENS: usize = 64;
pub const MAX_TOP_K: u16 = 100;
pub const MAX_TERMS_PER_DOC: usize = 20;
pub const MAX_TERM_CHARS: usize = 100;
pub const MAX_STOPWORDS: usize = 128;
pub const MAX_SYNONYMS: usize = 256;
pub const MAX_WARNINGS: usize = 200;
pub const MAX_MATCHED_TERMS: usize = 8;
pub const WEIGHT_TEXT: u32 = 5;
pub const WEIGHT_CANONICAL: u32 = 50;
pub const WEIGHT_ALIAS: u32 = 30;
pub const WEIGHT_TAG: u32 = 15;
pub const BM25_K1_MILLI: u32 = 1_200;
pub const BM25_B_MILLI: u32 = 750;
pub const SCORE_SCALE: u32 = 1_000;
pub const SCORE_CEIL: u32 = 1_000_000;
pub const STOPWORDS: &[&str] = &[
    "的", "了", "和", "是", "在", "与", "a", "an", "the", "of", "to", "is",
];
pub const SYNONYMS: &[(&str, &str)] = &[
    ("ai", "人工智能"),
    ("ml", "机器学习"),
    ("nlp", "自然语言处理"),
];
pub const FLAG_TEXT: u8 = 1;
pub const FLAG_CANONICAL: u8 = 2;
pub const FLAG_ALIAS: u8 = 4;
pub const FLAG_TAG: u8 = 8;
