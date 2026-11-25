use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use super::rules;
use super::types::*;
use crate::{ToolError, ToolErrorSource};

fn error(code: &'static str, field: Option<&str>) -> ToolError {
    ToolError {
        code,
        source: ToolErrorSource::Tool,
        detail: None,
        field: field.map(str::to_owned),
        limit: None,
    }
}

fn validate_options(options: &MatchOptions) -> Result<(), ToolError> {
    if !(1..=rules::MAX_ALTERNATIVES).contains(&options.max_alternatives) {
        return Err(error(rules::KPM_INVALID_OPTION, Some("max_alternatives")));
    }
    if options.same_threshold > 1000 || options.related_threshold > options.same_threshold {
        return Err(error(rules::KPM_INVALID_OPTION, Some("thresholds")));
    }
    if options.snapshot_id.is_none() {
        return Err(error(rules::KPM_INVALID_OPTION, Some("snapshot_id")));
    }
    Ok(())
}

fn edges_len(existing: &[ExistingKp]) -> usize {
    existing.iter().map(|kp| kp.source_ids.len()).sum()
}

fn validate(
    candidates: &[CandidateInput],
    existing: &[ExistingKp],
    decisions: &[MatchDecision],
    options: &MatchOptions,
) -> Result<(), ToolError> {
    validate_options(options)?;
    if candidates.is_empty() {
        return Err(error(rules::KPM_EMPTY_CANDIDATES, None));
    }
    if decisions.len() != candidates.len() {
        return Err(error(rules::KPM_INVALID_VALUE, Some("decisions")));
    }
    let ids = existing
        .iter()
        .map(|kp| kp.kp_id.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    for (index, decision) in decisions.iter().enumerate() {
        if decision.candidate_index != index {
            return Err(error(rules::KPM_INVALID_VALUE, Some("decisions")));
        }
        match &decision.kp_id {
            Some(kp_id) if !ids.contains(kp_id.as_str()) => {
                return Err(error(rules::KPM_MISSING_KP_ID, Some("kp_id")));
            }
            _ => {}
        }
    }
    if existing.len() > rules::MAX_SNAPSHOT_KPS
        || edges_len(existing) > rules::MAX_SNAPSHOT_SOURCES
        || candidates.len() > rules::MAX_SNAPSHOT_DECISIONS
    {
        return Err(error(rules::KPM_SNAPSHOT_LIMIT, Some("snapshot")));
    }
    for kp in existing {
        if kp.source_ids.len() > rules::MAX_SOURCES_PER_KP {
            return Err(error(rules::KPM_LIMIT_EXCEEDED, Some("sources")));
        }
        if kp.definition.chars().count() > rules::MAX_DEFINITION_CHARS
            || kp
                .aliases
                .iter()
                .any(|alias| alias.chars().count() > rules::MAX_ALIAS_CHARS)
        {
            return Err(error(rules::KPM_INVALID_VALUE, Some("existing")));
        }
    }
    Ok(())
}

pub fn kp_resolve(
    candidates: &[CandidateInput],
    existing: &[ExistingKp],
    edges: &[EdgeDraft],
    decisions: &[MatchDecision],
    options: &MatchOptions,
) -> ResolveOutcome {
    if let Err(error) = validate(candidates, existing, decisions, options) {
        return ResolveOutcome::Err(error);
    }
    let snapshot_id = options.snapshot_id.unwrap_or(0);
    let mut sources = Vec::new();
    for kp in existing {
        for source in &kp.source_ids {
            sources.push(KpSourceLink {
                kp_id: kp.kp_id.clone(),
                source_id: source.clone(),
                quote: String::new(),
            });
        }
    }
    let mut records = Vec::new();
    for (index, decision) in decisions.iter().enumerate() {
        records.push(DecisionRecord {
            seq: index as u32,
            action_kind: ActionKind::Create,
            target_kp_id: decision.kp_id.clone().unwrap_or_default(),
            candidate_index: index,
            class: decision.class,
            score: decision.score,
            reason: decision.reason,
            snapshot_id,
        });
    }
    let snapshot = Arc::new(KpSnapshot {
        snapshot_id,
        kps: existing.to_vec(),
        sources: sources.clone(),
        edges: edges.to_vec(),
        decisions: records.clone(),
    });
    let undo = UndoHandle {
        snapshot: Arc::clone(&snapshot),
        consumed: AtomicBool::new(false),
    };
    let mut actions = Vec::new();
    let mut stats = ResolveStats {
        candidates_in: candidates.len(),
        existing_in: existing.len(),
        ..ResolveStats::default()
    };
    for (index, decision) in decisions.iter().enumerate() {
        let target = decision.kp_id.clone().unwrap_or_default();
        let action_kind = match decision.class {
            MatchClass::Same => {
                stats.same_out += 1;
                if options.merge_enabled {
                    ActionKind::Merge
                } else {
                    ActionKind::Create
                }
            }
            MatchClass::Related => {
                stats.related_out += 1;
                ActionKind::AttachRelated
            }
            MatchClass::Conflicting => {
                stats.conflicting_out += 1;
                ActionKind::RecordConflict
            }
            MatchClass::New => {
                stats.new_out += 1;
                ActionKind::Create
            }
        };
        if action_kind == ActionKind::Create && candidates[index].kp_id.is_none() {
            return ResolveOutcome::Err(error(rules::KPM_MISSING_KP_ID, Some("kp_id")));
        }
        let target_kp_id = if action_kind == ActionKind::Create {
            candidates[index].kp_id.clone().unwrap_or_default()
        } else {
            target
        };
        actions.push(ResolveAction {
            seq: index as u32,
            action_kind,
            target_kp_id: target_kp_id.clone(),
            candidate_index: index,
            merged_aliases: if action_kind == ActionKind::Merge {
                Some(candidates[index].candidate.aliases.clone())
            } else {
                None
            },
            added_source_ids: vec![candidates[index].source_id.clone()],
        });
        stats.actions_out += 1;
        if matches!(
            decision.class,
            MatchClass::Related | MatchClass::Conflicting
        ) {
            if !target_kp_id.is_empty()
                && !edges
                    .iter()
                    .any(|edge| edge.from_kp == target_kp_id && edge.to_kp == target_kp_id)
            {
                stats.edges_delta += 1;
            }
            stats.kps_delta += 0;
        }
        if action_kind == ActionKind::Create {
            stats.kps_delta += 1;
        }
        stats.sources_delta += 1;
    }
    ResolveOutcome::Ok(ResolveResult {
        actions,
        snapshot,
        undo,
        decisions: records,
        stats,
        truncated: false,
    })
}
