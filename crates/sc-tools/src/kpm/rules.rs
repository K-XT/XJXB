//! T-17 规则表：上限、权重、阈值、冲突标记与错误码串。
pub const MAX_CANDIDATES: usize = 200;
pub const MAX_EXISTING: usize = 1_000;
pub const MAX_ALTERNATIVES: u8 = 20;
pub const MAX_SOURCES_PER_KP: usize = 50;
pub const MAX_SNAPSHOT_KPS: usize = 1_000;
pub const MAX_SNAPSHOT_SOURCES: usize = 5_000;
pub const MAX_SNAPSHOT_EDGES: usize = 5_000;
pub const MAX_SNAPSHOT_DECISIONS: usize = 1_000;
pub const MAX_SOURCE_CHARS: usize = 128;
pub const MAX_QUOTE_CHARS: usize = 2_000;
pub const MAX_CANONICAL_CHARS: usize = 200;
pub const MAX_DEFINITION_CHARS: usize = 4_000;
pub const MAX_ALIASES: usize = 20;
pub const MAX_ALIAS_CHARS: usize = 100;
pub const WEIGHT_NAME: u16 = 500;
pub const WEIGHT_ALIAS: u16 = 300;
pub const WEIGHT_DEFINITION: u16 = 150;
pub const WEIGHT_TYPE: u16 = 50;
pub const SCORE_MAX: u16 = 1_000;
pub const CONFLICT_MARKERS: &[&str] = &[
    "相反",
    "反对",
    "不支持",
    "错误",
    "异议",
    "conflict",
    "oppose",
    "against",
    "disagree",
    "counter",
    "但",
    "然而",
    "not",
    "no",
    "false",
    "wrong",
];
pub const KPM_EMPTY_CANDIDATES: &str = "kpm.empty_candidates";
pub const KPM_INVALID_OPTION: &str = "kpm.invalid_option";
pub const KPM_INVALID_VALUE: &str = "kpm.invalid_value";
pub const KPM_DUPLICATE_ID: &str = "kpm.duplicate_id";
pub const KPM_MISSING_KP_ID: &str = "kpm.missing_kp_id";
pub const KPM_LIMIT_EXCEEDED: &str = "kpm.limit_exceeded";
pub const KPM_SNAPSHOT_LIMIT: &str = "kpm.snapshot_limit";
pub const KPM_UNDO_EXHAUSTED: &str = "kpm.undo_exhausted";
