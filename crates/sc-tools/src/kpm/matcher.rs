use super::rules;
use super::types::*;
use crate::kp::kp_normalize;
use crate::{ToolError, ToolErrorSource};
use std::collections::BTreeSet;

fn error(code: &'static str, field: Option<&str>) -> ToolError {
    ToolError {
        code,
        source: ToolErrorSource::Tool,
        detail: None,
        field: field.map(str::to_owned),
        limit: None,
    }
}
fn valid(value: &str, max: usize) -> bool {
    let text = value.trim();
    !text.is_empty() && text.chars().count() <= max
}
fn options_valid(options: &MatchOptions) -> bool {
    (1..=rules::MAX_ALTERNATIVES).contains(&options.max_alternatives)
        && options.same_threshold <= 1000
        && options.related_threshold <= options.same_threshold
}
fn validate(
    candidates: &[CandidateInput],
    existing: &[ExistingKp],
    options: &MatchOptions,
) -> Result<(), ToolError> {
    if !options_valid(options) {
        return Err(error(rules::KPM_INVALID_OPTION, Some("options")));
    }
    if candidates.is_empty() {
        return Err(error(rules::KPM_EMPTY_CANDIDATES, None));
    }
    if candidates.len() > rules::MAX_CANDIDATES {
        return Err(error(rules::KPM_LIMIT_EXCEEDED, Some("candidates")));
    }
    if existing.len() > rules::MAX_EXISTING {
        return Err(error(rules::KPM_LIMIT_EXCEEDED, Some("existing")));
    }
    for candidate in candidates {
        if !valid(&candidate.source_id, rules::MAX_SOURCE_CHARS) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("source_id")));
        }
        if !valid(&candidate.quote, rules::MAX_QUOTE_CHARS) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("quote")));
        }
        if candidate
            .kp_id
            .as_deref()
            .is_some_and(|id| !valid(id, rules::MAX_SOURCE_CHARS))
        {
            return Err(error(rules::KPM_INVALID_VALUE, Some("kp_id")));
        }
        if !valid(
            &candidate.candidate.canonical_name,
            rules::MAX_CANONICAL_CHARS,
        ) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("canonical_name")));
        }
    }
    let mut seen = BTreeSet::new();
    for kp in existing {
        if !seen.insert(kp.kp_id.as_str()) {
            return Err(error(rules::KPM_DUPLICATE_ID, Some("kp_id")));
        }
        if !valid(&kp.kp_id, rules::MAX_SOURCE_CHARS)
            || !valid(&kp.canonical_name, rules::MAX_CANONICAL_CHARS)
            || kp.aliases.len() > rules::MAX_ALIASES
        {
            return Err(error(rules::KPM_INVALID_VALUE, Some("existing")));
        }
    }
    Ok(())
}
fn score(candidate: &CandidateInput, kp: &ExistingKp) -> (u16, bool) {
    let name = kp_normalize(&candidate.candidate.canonical_name);
    let existing_name = kp_normalize(&kp.canonical_name);
    let exact = name == existing_name;
    let mut value = if exact { rules::WEIGHT_NAME } else { 0 };
    if exact || kp.aliases.iter().any(|alias| kp_normalize(alias) == name) {
        value = value.saturating_add(rules::WEIGHT_ALIAS);
    }
    let definition = kp_normalize(&kp.definition);
    if !definition.is_empty()
        && name
            .split(' ')
            .any(|word| word.chars().count() >= 2 && definition.contains(word))
    {
        value = value.saturating_add(rules::WEIGHT_DEFINITION);
    }
    if candidate.candidate.kp_type == kp.kp_type {
        value = value.saturating_add(rules::WEIGHT_TYPE);
    }
    (value.min(rules::SCORE_MAX), exact)
}
fn marker_hit(candidate: &CandidateInput) -> bool {
    let text = kp_normalize(&format!(
        "{} {}",
        candidate.candidate.quote, candidate.quote
    ));
    rules::CONFLICT_MARKERS
        .iter()
        .any(|marker| text.contains(marker))
}
fn classify(
    value: u16,
    exact: bool,
    marker: bool,
    existing_len: usize,
    options: &MatchOptions,
) -> (MatchClass, ReasonCode) {
    if marker {
        return (MatchClass::Conflicting, ReasonCode::ConflictMarkerHit);
    }
    if exact && value >= options.same_threshold {
        return (MatchClass::Same, ReasonCode::SameNameExact);
    }
    if value >= options.same_threshold {
        return (MatchClass::Same, ReasonCode::SameScoreHigh);
    }
    if value >= options.related_threshold {
        return (MatchClass::Related, ReasonCode::RelatedPartial);
    }
    if existing_len == 0 {
        (MatchClass::New, ReasonCode::NewNoExisting)
    } else {
        (MatchClass::New, ReasonCode::NewBelowThreshold)
    }
}
pub fn kp_match(
    candidates: &[CandidateInput],
    existing: &[ExistingKp],
    options: &MatchOptions,
) -> KpMatchOutcome {
    if let Err(error) = validate(candidates, existing, options) {
        return KpMatchOutcome::Err(error);
    }
    let mut decisions = Vec::new();
    let mut alternatives = Vec::new();
    let mut stats = KpMatchStats {
        candidates_in: candidates.len(),
        existing_in: existing.len(),
        ..KpMatchStats::default()
    };
    for (index, candidate) in candidates.iter().enumerate() {
        let mut scored = existing
            .iter()
            .map(|kp| (kp, score(candidate, kp)))
            .collect::<Vec<_>>();
        scored.sort_by(|left, right| {
            right
                .1
                .0
                .cmp(&left.1.0)
                .then_with(|| left.0.kp_id.cmp(&right.0.kp_id))
        });
        let best = scored
            .first()
            .map(|(kp, (value, exact))| (kp, *value, *exact));
        let (class, reason, kp_id, best_score) = match best {
            Some((kp, value, exact)) => {
                let (class, reason) =
                    classify(value, exact, marker_hit(candidate), existing.len(), options);
                let kp_id = if class == MatchClass::New {
                    None
                } else {
                    Some(kp.kp_id.clone())
                };
                (class, reason, kp_id, value)
            }
            None => (MatchClass::New, ReasonCode::NewNoExisting, None, 0),
        };
        match class {
            MatchClass::Same => stats.same_out += 1,
            MatchClass::Related => stats.related_out += 1,
            MatchClass::Conflicting => stats.conflicting_out += 1,
            MatchClass::New => stats.new_out += 1,
        }
        decisions.push(MatchDecision {
            candidate_index: index,
            kp_id,
            class,
            score: best_score,
            reason,
        });
        let mut list = scored
            .into_iter()
            .filter(|(_, (value, _))| *value > 0)
            .map(|(kp, (value, _))| Alternative {
                kp_id: kp.kp_id.clone(),
                score: value,
            })
            .take(usize::from(options.max_alternatives))
            .collect::<Vec<_>>();
        list.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.kp_id.cmp(&right.kp_id))
        });
        stats.alternatives_out += list.len();
        alternatives.push(list);
    }
    KpMatchOutcome::Ok(KpMatchResult {
        decisions,
        alternatives,
        stats,
        truncated: false,
    })
}
