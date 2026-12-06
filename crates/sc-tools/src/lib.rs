//! 职责：提供 Agent 可调用工具的 schema、副作用声明与实现集合。
//! 组件：A5 工具层。
//! 本 crate 不做：不直连云服务，外部调用必须经模型网关或存储访问。

#![allow(clippy::possible_missing_else)]

mod contract;
mod delegate;
mod ingest_reg;
pub mod kp;
pub mod kpm;
mod map;
mod rules;
pub mod tree;
mod validate;

pub use contract::{
    ImageUnderstandArgs, ObservationLimits, SourceIngestArgs, SourceParseArgs, SourcePayload,
    SourceRegistration, TOOL_CONTRACT_VERSION, ToolArgs, ToolError, ToolErrorSource, ToolName,
    ToolOutcome, ToolResult, ToolStats, ToolWarning,
};
pub use delegate::{image_understand, invoke, source_ingest, source_parse};
pub use kp::{
    KP_EXTRACT_CONTRACT_VERSION, KpCandidate, KpExtractOptions, KpExtractOutcome, KpExtractResult,
    kp_clamp_difficulty, kp_extract, kp_extract_validate_index, kp_extract_validate_outputs,
    kp_normalize,
};
pub use kpm::{
    CandidateInput, ExistingKp, KP_MATCH_CONTRACT_VERSION, KpMatchOutcome, MatchClass,
    MatchOptions, ResolveOutcome, UndoOutcome, kp_match, kp_resolve, kp_undo,
};
pub use rules::{DEFAULT_MAX_OBSERVATION_BLOCKS, DEFAULT_MAX_OBSERVATION_CHARS, tool_names};
pub use tree::{
    Outcome, TREE_CONTRACT_VERSION, TreeError, TreeView, tree_attach, tree_plan_attach, tree_query,
    tree_reorg, tree_undo,
};
