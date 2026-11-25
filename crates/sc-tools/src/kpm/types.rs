use crate::kp::KpCandidate;
use sc_core::knowledge::{Difficulty, KpType};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[rustfmt::skip]
#[derive(Clone)] pub struct CandidateInput { pub candidate: KpCandidate, pub kp_id: Option<String>, pub source_id: String, pub quote: String }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ExistingKp { pub kp_id: String, pub canonical_name: String, pub aliases: Vec<String>, pub kp_type: KpType, pub difficulty: Difficulty, pub definition: String, pub source_ids: Vec<String>, pub tags: Vec<String> }
#[rustfmt::skip]
pub struct MatchOptions { pub max_alternatives: u8, pub same_threshold: u16, pub related_threshold: u16, pub merge_enabled: bool, pub snapshot_id: Option<u64> }
impl Default for MatchOptions {
    fn default() -> Self {
        Self {
            max_alternatives: crate::kpm::DEFAULT_MAX_ALTERNATIVES,
            same_threshold: crate::kpm::DEFAULT_SAME_THRESHOLD,
            related_threshold: crate::kpm::DEFAULT_RELATED_THRESHOLD,
            merge_enabled: true,
            snapshot_id: None,
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum MatchClass { Same, Related, Conflicting, New }
impl MatchClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::Related => "related",
            Self::Conflicting => "conflicting",
            Self::New => "new",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ReasonCode { SameNameExact, SameScoreHigh, RelatedPartial, ConflictMarkerHit, NewBelowThreshold, NewNoExisting }
impl ReasonCode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SameNameExact => "same_name_exact",
            Self::SameScoreHigh => "same_score_high",
            Self::RelatedPartial => "related_partial",
            Self::ConflictMarkerHit => "conflict_marker_hit",
            Self::NewBelowThreshold => "new_below_threshold",
            Self::NewNoExisting => "new_no_existing",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct MatchDecision { pub candidate_index: usize, pub kp_id: Option<String>, pub class: MatchClass, pub score: u16, pub reason: ReasonCode }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Alternative { pub kp_id: String, pub score: u16 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct KpMatchStats { pub candidates_in: usize, pub existing_in: usize, pub same_out: usize, pub related_out: usize, pub conflicting_out: usize, pub new_out: usize, pub alternatives_out: usize }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct KpMatchResult { pub decisions: Vec<MatchDecision>, pub alternatives: Vec<Vec<Alternative>>, pub stats: KpMatchStats, pub truncated: bool }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum KpMatchOutcome { Ok(KpMatchResult), Err(crate::ToolError) }
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ActionKind { Merge, AttachRelated, RecordConflict, Create }
impl ActionKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::AttachRelated => "attach_related",
            Self::RecordConflict => "record_conflict",
            Self::Create => "create",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ResolveAction { pub seq: u32, pub action_kind: ActionKind, pub target_kp_id: String, pub candidate_index: usize, pub merged_aliases: Option<Vec<String>>, pub added_source_ids: Vec<String> }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct KpSourceLink { pub kp_id: String, pub source_id: String, pub quote: String }
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum EdgeType { Related, Conflicting }
impl EdgeType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Related => "related",
            Self::Conflicting => "conflicting",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct EdgeDraft { pub from_kp: String, pub to_kp: String, pub edge_type: EdgeType }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct DecisionRecord { pub seq: u32, pub action_kind: ActionKind, pub target_kp_id: String, pub candidate_index: usize, pub class: MatchClass, pub score: u16, pub reason: ReasonCode, pub snapshot_id: u64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct ResolveStats { pub candidates_in: usize, pub existing_in: usize, pub same_out: usize, pub related_out: usize, pub conflicting_out: usize, pub new_out: usize, pub actions_out: usize, pub kps_delta: i64, pub sources_delta: i64, pub edges_delta: i64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct KpSnapshot { pub snapshot_id: u64, pub kps: Vec<ExistingKp>, pub sources: Vec<KpSourceLink>, pub edges: Vec<EdgeDraft>, pub decisions: Vec<DecisionRecord> }
pub struct UndoHandle {
    pub(crate) snapshot: Arc<KpSnapshot>,
    pub(crate) consumed: AtomicBool,
}
#[rustfmt::skip]
pub struct ResolveResult { pub actions: Vec<ResolveAction>, pub edges: Vec<EdgeDraft>, pub snapshot: Arc<KpSnapshot>, pub undo: UndoHandle, pub decisions: Vec<DecisionRecord>, pub stats: ResolveStats, pub truncated: bool }
#[rustfmt::skip]
pub enum ResolveOutcome { Ok(ResolveResult), Err(crate::ToolError) }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct UndoResult { pub snapshot: Arc<KpSnapshot> }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum UndoOutcome { Ok(UndoResult), Err(crate::ToolError) }
