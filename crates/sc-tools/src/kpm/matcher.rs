use super::rules;
use super::types::*;
use crate::kp::kp_normalize;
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
    Ok(())
}

fn valid_text(value: &str, max: usize) -> bool {
    let trimmed = value.trim();
    !trimmed.is_empty() && trimmed.chars().count() <= max
}

fn validate(
    candidates: &[CandidateInput],
    existing: &[ExistingKp],
    options: &MatchOptions,
) -> Result<(), ToolError> {
    validate_options(options)?;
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
        if !valid_text(&candidate.source_id, rules::MAX_SOURCE_CHARS) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("source_id")));
        }
        if !valid_text(&candidate.quote, rules::MAX_QUOTE_CHARS) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("quote")));
        }
        match &candidate.kp_id {
            Some(id) if !valid_text(id, rules::MAX_SOURCE_CHARS) => {
                return Err(error(rules::KPM_INVALID_VALUE, Some("kp_id")));
            }
            _ => {}
        }
        if !valid_text(
            &candidate.candidate.canonical_name,
            rules::MAX_CANONICAL_CHARS,
        ) {
            return Err(error(rules::KPM_INVALID_VALUE, Some("canonical_name")));
        }
    }
    let mut seen = std::collections::BTreeSet::new();
    for kp in existing {
        if !seen.insert(kp.kp_id.as_str()) {
            return Err(error(rules::KPM_DUPLICATE_ID, Some("kp_id")));
        }
        if !valid_text(&kp.kp_id, rules::MAX_SOURCE_CHARS)
            || !valid_text(&kp.canonical_name, rules::MAX_CANONICAL_CHARS)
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
    let mut score = if exact { rules::WEIGHT_NAME } else { 0 };
    if exact || kp.aliases.iter().any(|alias| kp_normalize(alias) == name) {
        score = score.saturating_add(rules::WEIGHT_ALIAS);
    }
    let definition = kp_normalize(&kp.definition);
    if !definition.is_empty()
        && name
            .split(' ')
            .any(|word| word.chars().count() >= 2 && definition.contains(word))
    {
        score = score.saturating_add(rules::WEIGHT_DEFINITION);
    }
    if candidate.candidate.kp_type == kp.kp_type {
        score = score.saturating_add(rules::WEIGHT_TYPE);
    }
    (score.min(rules::SCORE_MAX), exact)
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
    score: u16,
    exact: bool,
    marker: bool,
    existing_len: usize,
    options: &MatchOptions,
) -> (MatchClass, ReasonCode) {
    if marker {
        return (MatchClass::Conflicting, ReasonCode::ConflictMarkerHit);
    }
    if exact && score >= options.same_threshold {
        return (MatchClass::Same, ReasonCode::SameNameExact);
    }
    if score >= options.same_threshold {
        return (MatchClass::Same, ReasonCode::SameScoreHigh);
    }
    if score >= options.related_threshold {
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
