//! T-15：`kp_extract` 的公开类型、规则表与常量。
//! 本模块不做：不写盘、不联网、不调模型、不持久化。

mod difficulty;
mod extract;
mod normalize;
mod typemap;

pub use extract::{
    kp_clamp_difficulty, kp_extract, kp_extract_validate_index, kp_extract_validate_outputs,
    kp_normalize,
};

use sc_core::knowledge::{Difficulty, KpType};

use crate::ToolError;

pub const KP_EXTRACT_CONTRACT_VERSION: u32 = 1;
pub const DEFAULT_MAX_CANDIDATES: usize = 50;
pub const DEFAULT_MAX_QUOTE_CHARS: usize = 2_000;
pub const MAX_CANDIDATES_LIMIT: usize = 200;
pub const MAX_QUOTE_LIMIT: usize = 2_000;
pub const MAX_ALIASES: usize = 20;
pub const MAX_ALIAS_CHARS: usize = 100;
pub const MAX_CANONICAL_CHARS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractOptions {
    pub max_candidates: usize,
    pub max_quote_chars: usize,
    pub merge_duplicates: bool,
}
impl Default for KpExtractOptions {
    fn default() -> Self {
        Self {
            max_candidates: DEFAULT_MAX_CANDIDATES,
            max_quote_chars: DEFAULT_MAX_QUOTE_CHARS,
            merge_duplicates: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KpSignal {
    Heading,
    Definition,
    Alias,
    ListRun,
    CodeBlock,
    Formula,
    DifficultyBoost,
    DifficultyReduce,
    TypeDefaulted,
}
impl KpSignal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Heading => "heading",
            Self::Definition => "definition",
            Self::Alias => "alias",
            Self::ListRun => "list_run",
            Self::CodeBlock => "code_block",
            Self::Formula => "formula",
            Self::DifficultyBoost => "difficulty_boost",
            Self::DifficultyReduce => "difficulty_reduce",
            Self::TypeDefaulted => "type_defaulted",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpCandidate {
    pub canonical_name: String,
    pub aliases: Vec<String>,
    pub kp_type: KpType,
    pub difficulty: Difficulty,
    pub definition: Option<String>,
    pub quote: String,
    pub block_index: usize,
    pub signals: Vec<KpSignal>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KpWarningCode {
    NoCandidate,
    TypeDefaulted,
    InvalidType,
    InvalidDifficulty,
    AliasOverflow,
    CandidateTruncated,
    FieldTruncated,
}
impl KpWarningCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoCandidate => "kp.no_candidate",
            Self::TypeDefaulted => "kp.type_defaulted",
            Self::InvalidType => "kp.invalid_type",
            Self::InvalidDifficulty => "kp.invalid_difficulty",
            Self::AliasOverflow => "kp.alias_overflow",
            Self::CandidateTruncated => "kp.candidate_truncated",
            Self::FieldTruncated => "kp.field_truncated",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractWarning {
    pub code: &'static str,
    pub detail: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KpExtractWarnings {
    pub warnings: Vec<KpExtractWarning>,
    pub truncated: bool,
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KpExtractStats {
    pub blocks_scanned: usize,
    pub candidates_out: usize,
    pub candidates_dropped: usize,
    pub duplicates_merged: usize,
    pub occurrences: usize,
    pub truncated: bool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractResult {
    pub candidates: Vec<KpCandidate>,
    pub warnings: KpExtractWarnings,
    pub stats: KpExtractStats,
    pub truncated: bool,
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KpExtractOutcome {
    Ok(KpExtractResult),
    Err(ToolError),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandidateSource {
    Heading,
    Definition,
    Alias,
    ListRun,
    CodeBlock,
}

pub mod rules {
    use super::normalize::clamp_detail;
    use super::{KpExtractWarning, KpWarningCode};

    pub const KEEP_SYMBOLS: [char; 7] = ['+', '#', '.', '_', '-', '/', '&'];
    pub const ALIAS_LEADS: [&str; 7] = ["又称", "简称", "也称为", "亦称", "aka", "alias", "又名"];
    pub const DEFINITION_PREDICATES: [&str; 8] = [
        "是指",
        "指的是",
        "定义为",
        "称为",
        "是一种",
        "means",
        "refers to",
        "is defined as",
    ];
    pub const TYPE_TABLE: [(&str, &str); 6] = [
        ("案例", "Case"),
        ("case", "Case"),
        ("方法", "Method"),
        ("method", "Method"),
        ("工具", "Tool"),
        ("tool", "Tool"),
    ];
    pub const DIFFICULTY_BOOST: [&str; 5] = ["复杂", "高级", "深入", "advanced", "complex"];
    pub const DIFFICULTY_REDUCE: [&str; 5] = ["入门", "基础", "简单", "basic", "simple"];
    pub const FORMULA_MARKERS: [char; 8] = ['=', '∑', '∫', '√', '≤', '≥', '±', '∞'];
    pub fn warning_code_str(code: KpWarningCode) -> &'static str {
        code.as_str()
    }
    pub fn warning(code: KpWarningCode) -> KpExtractWarning {
        KpExtractWarning {
            code: code.as_str(),
            detail: None,
        }
    }
    pub fn warning_with_detail(code: KpWarningCode, detail: &str) -> KpExtractWarning {
        KpExtractWarning {
            code: code.as_str(),
            detail: clamp_detail(detail),
        }
    }
}
