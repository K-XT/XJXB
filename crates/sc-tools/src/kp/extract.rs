use sc_core::knowledge::{Difficulty, KpType};
use sc_parser::api::{Block, ParseDocument};

use super::difficulty::{DifficultyCtx, compute};
use super::normalize::{normalize, truncate_chars};
use super::rules::{ALIAS_LEADS, DEFINITION_PREDICATES};
use super::typemap::map_type;
use super::{
    CandidateSource, KpCandidate, KpExtractOptions, KpExtractOutcome, KpExtractResult,
    KpExtractStats, KpExtractWarning, KpExtractWarnings, KpSignal, KpWarningCode,
};
use super::{
    MAX_ALIAS_CHARS, MAX_ALIASES, MAX_CANDIDATES_LIMIT, MAX_CANONICAL_CHARS, MAX_QUOTE_LIMIT,
};
use crate::{ToolError, ToolErrorSource};

#[rustfmt::skip]
struct Draft { canonical: String, aliases: Vec<String>, raw_type: &'static str, defaulted: bool, signals: Vec<KpSignal>, difficulty: u8, definition: Option<String>, quote: String, block_index: usize, }

#[allow(clippy::suspicious_else_formatting)]
#[rustfmt::skip]
pub fn kp_extract(document: &ParseDocument, options: &KpExtractOptions) -> KpExtractOutcome { if let Err(error) = validate_options(options) { return KpExtractOutcome::Err(error); } if document.blocks.is_empty() && document.text.trim().is_empty() { return KpExtractOutcome::Err(param_error("parse.empty_input", "document")); } let mut drafts = Vec::new(); let mut heading_level = None; for (index, block) in document.blocks.iter().enumerate() { if let Block::Heading { level, .. } = block { heading_level = Some(*level); } if let Some(draft) = draft_of(block, index, heading_level, options) { drafts.push(draft); } } KpExtractOutcome::Ok(assemble(drafts, document.blocks.len(), options)) }

#[allow(clippy::suspicious_else_formatting)]
#[rustfmt::skip]
fn validate_options(options: &KpExtractOptions) -> Result<(), ToolError> { if !(1..=MAX_CANDIDATES_LIMIT).contains(&options.max_candidates) { return Err(param_error("parse.invalid_option", "max_candidates")); } if !(1..=MAX_QUOTE_LIMIT).contains(&options.max_quote_chars) { return Err(param_error("parse.invalid_option", "max_quote_chars")); } Ok(()) }

#[rustfmt::skip]
fn param_error(code: &'static str, field: &str) -> ToolError { ToolError { code, source: ToolErrorSource::Tool, detail: None, field: Some(field.to_owned()), limit: None, } }

fn draft_of(
    block: &Block,
    index: usize,
    heading_level: Option<u8>,
    options: &KpExtractOptions,
) -> Option<Draft> {
    let (text, is_code, source) = match block {
        Block::Heading { level, text } if *level <= 3 => {
            (text.as_str(), false, CandidateSource::Heading)
        }
        Block::Paragraph { text } => (text.as_str(), false, CandidateSource::Definition),
        Block::Quote { text } => (text.as_str(), false, CandidateSource::Definition),
        Block::ListItem { text, .. } => (text.as_str(), false, CandidateSource::ListRun),
        Block::CodeBlock { text, .. } => (text.as_str(), true, CandidateSource::CodeBlock),
        _ => return None,
    };
    let lowered = text.to_lowercase();
    let (canonical, definition, aliases, source) =
        if let Some(lead) = ALIAS_LEADS.iter().find(|lead| lowered.contains(**lead)) {
            let position = lowered.find(lead).unwrap_or(0);
            let canonical = text.split_at(position).0.trim();
            let tail = text.split_at(position + lead.len()).1.trim();
            let aliases = tail
                .split(['、', '，', ',', ';', '；'])
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(|value| truncate_chars(value, MAX_ALIAS_CHARS).to_owned())
                .take(MAX_ALIASES)
                .collect::<Vec<_>>();
            (canonical, None, aliases, CandidateSource::Alias)
        } else if let Some(predicate) = DEFINITION_PREDICATES
            .iter()
            .find(|predicate| lowered.contains(**predicate))
        {
            let position = lowered.find(predicate).unwrap_or(0);
            (
                text.split_at(position).0.trim(),
                Some(text),
                Vec::new(),
                source,
            )
        } else {
            (text.trim(), None, Vec::new(), source)
        };
    if definition.is_none() && aliases.is_empty() && matches!(source, CandidateSource::Definition) {
        return None;
    }
    if matches!(source, CandidateSource::ListRun) && !text.contains(':') && !text.contains('：') {
        return None;
    }
    let canonical = canonical.trim();
    if canonical.is_empty() || is_metadata_fragment(canonical) {
        return None;
    }
    let canonical = normalize(canonical);
    if canonical.is_empty() {
        return None;
    }
    let canonical = truncate_chars(&canonical, MAX_CANONICAL_CHARS).to_owned();
    let haystack = normalize(text);
    let (raw_type, default_signal) = map_type(&haystack, source);
    let (difficulty, mut signals) = compute(
        text,
        &DifficultyCtx {
            heading_level,
            is_code,
            list_run_len: usize::from(matches!(block, Block::ListItem { .. })),
        },
    );
    let defaulted = default_signal.is_some();
    if let Some(signal) = default_signal {
        signals.push(signal);
    }
    signals.push(match source {
        CandidateSource::Heading => KpSignal::Heading,
        CandidateSource::Definition => KpSignal::Definition,
        CandidateSource::Alias => KpSignal::Alias,
        CandidateSource::ListRun => KpSignal::ListRun,
        CandidateSource::CodeBlock => KpSignal::CodeBlock,
    });
    Some(Draft {
        canonical,
        aliases,
        raw_type,
        defaulted,
        signals,
        difficulty,
        definition: definition.map(str::to_owned),
        quote: truncate_chars(text, options.max_quote_chars).to_owned(),
        block_index: index,
    })
}

fn assemble(
    drafts: Vec<Draft>,
    blocks_scanned: usize,
    options: &KpExtractOptions,
) -> KpExtractResult {
    let mut warnings = KpExtractWarnings::default();
    let mut candidates: Vec<KpCandidate> = Vec::new();
    let mut duplicates_merged = 0usize;
    let mut dropped = 0usize;
    for draft in drafts {
        if draft.defaulted {
            push_warning(&mut warnings, KpWarningCode::TypeDefaulted);
        }
        if draft.aliases.len() > MAX_ALIASES {
            push_warning(&mut warnings, KpWarningCode::AliasOverflow);
        }
        let kp_type = match KpType::parse(draft.raw_type) {
            Ok(value) => value,
            Err(_) => {
                push_warning(&mut warnings, KpWarningCode::InvalidType);
                dropped += 1;
                continue;
            }
        };
        let difficulty = match Difficulty::new(draft.difficulty) {
            Ok(value) => value,
            Err(_) => {
                push_warning(&mut warnings, KpWarningCode::InvalidDifficulty);
                dropped += 1;
                continue;
            }
        };
        let mut candidate = KpCandidate {
            canonical_name: draft.canonical,
            aliases: draft.aliases,
            kp_type,
            difficulty,
            definition: draft.definition,
            quote: draft.quote,
            block_index: draft.block_index,
            signals: draft.signals,
        };
        candidate.aliases.truncate(MAX_ALIASES);
        if !options.merge_duplicates {
            candidates.push(candidate);
            continue;
        }
        if let Some(existing) = candidates
            .iter_mut()
            .find(|value| near_duplicate(value, &candidate))
        {
            let exact_name = existing.canonical_name == candidate.canonical_name;
            existing.block_index = existing.block_index.min(candidate.block_index);
            for alias in candidate.aliases {
                if !existing.aliases.contains(&alias) {
                    existing.aliases.push(alias);
                }
            }
            for signal in candidate.signals {
                if !existing.signals.contains(&signal) {
                    existing.signals.push(signal);
                }
            }
            if !exact_name && !existing.signals.contains(&KpSignal::NearDuplicateMerged) {
                existing.signals.push(KpSignal::NearDuplicateMerged);
            }
            duplicates_merged += 1;
            continue;
        }
        candidates.push(candidate);
    }
    if candidates.len() > options.max_candidates {
        dropped += candidates.len() - options.max_candidates;
        candidates.truncate(options.max_candidates);
        push_warning(&mut warnings, KpWarningCode::CandidateTruncated);
        warnings.truncated = true;
    }
    if candidates.is_empty() {
        push_warning(&mut warnings, KpWarningCode::NoCandidate);
    }
    let candidates_out = candidates.len();
    let occurrences = candidates_out + dropped + duplicates_merged;
    let truncated = warnings.truncated;
    KpExtractResult {
        candidates,
        warnings,
        stats: KpExtractStats {
            blocks_scanned,
            candidates_out,
            candidates_dropped: dropped,
            duplicates_merged,
            occurrences,
            truncated,
        },
        truncated,
    }
}

fn is_metadata_fragment(value: &str) -> bool {
    let compact = value.trim().to_lowercase();
    let Some((label, _)) = compact.split_once([':', '：']) else {
        return false;
    };
    matches!(
        label.trim(),
        "类型" | "难度" | "标签" | "作者" | "来源" | "日期" | "时间" | "摘要" | "关键词"
    )
}

fn near_duplicate(left: &KpCandidate, right: &KpCandidate) -> bool {
    let left_key = duplicate_key(&left.canonical_name);
    let right_key = duplicate_key(&right.canonical_name);
    if !left_key.is_empty() && left_key == right_key {
        return true;
    }
    match (&left.definition, &right.definition) {
        (Some(left), Some(right)) => {
            let left = normalize(left);
            let right = normalize(right);
            left.chars().count() >= 8 && left == right
        }
        _ => false,
    }
}

fn duplicate_key(value: &str) -> String {
    normalize(value)
        .replace('₀', "0")
        .replace('₁', "1")
        .replace('₂', "2")
        .replace('₃', "3")
        .replace('₄', "4")
        .replace('₅', "5")
        .replace('₆', "6")
        .replace('₇', "7")
        .replace('₈', "8")
        .replace('₉', "9")
        .replace('ₙ', "n")
        .chars()
        .filter(|character| {
            !character.is_whitespace()
                && !matches!(
                    character,
                    '{' | '}' | '(' | ')' | '[' | ']' | '_' | '-' | '—' | '…' | '.' | ':'
                )
        })
        .collect()
}

#[rustfmt::skip]
fn push_warning(warnings: &mut KpExtractWarnings, code: KpWarningCode) { if !warnings .warnings .iter() .any(|warning| warning.code == code.as_str()) { warnings.warnings.push(KpExtractWarning { code: code.as_str(), detail: None, }); } }

#[doc(hidden)]
pub fn kp_extract_validate_outputs(
    raw_type: &str,
    raw_difficulty: u8,
) -> Result<(KpType, Difficulty), KpWarningCode> {
    let kp_type = KpType::parse(raw_type).map_err(|_| KpWarningCode::InvalidType)?;
    let difficulty =
        Difficulty::new(raw_difficulty).map_err(|_| KpWarningCode::InvalidDifficulty)?;
    Ok((kp_type, difficulty))
}

#[doc(hidden)]
pub fn kp_extract_validate_index(
    blocks_len: usize,
    block_index: usize,
) -> Result<(), KpWarningCode> {
    if block_index < blocks_len {
        Ok(())
    } else {
        Err(KpWarningCode::FieldTruncated)
    }
}

#[doc(hidden)]
#[rustfmt::skip]
pub fn kp_normalize(raw: &str) -> String { normalize(raw) }

#[doc(hidden)]
#[rustfmt::skip]
pub fn kp_clamp_difficulty(value: i16) -> u8 { super::difficulty::clamp_difficulty(value) }
