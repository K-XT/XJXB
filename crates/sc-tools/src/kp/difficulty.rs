use super::KpSignal;
use super::rules::{DIFFICULTY_BOOST, DIFFICULTY_REDUCE, FORMULA_MARKERS};

pub(crate) struct DifficultyCtx {
    pub(crate) heading_level: Option<u8>,
    pub(crate) is_code: bool,
    pub(crate) list_run_len: usize,
}

pub(crate) fn compute(raw: &str, ctx: &DifficultyCtx) -> (u8, Vec<KpSignal>) {
    let mut value: i16 = 2;
    let mut signals = Vec::new();
    if ctx.heading_level.is_some_and(|level| level <= 2) {
        value += 1;
        signals.push(KpSignal::Heading);
    }
    if ctx.is_code
        || raw
            .chars()
            .any(|character| FORMULA_MARKERS.contains(&character))
    {
        value += 1;
        signals.push(KpSignal::Formula);
    }
    if ctx.list_run_len >= 5 {
        value += 1;
        signals.push(KpSignal::ListRun);
    }
    let lowered = raw.to_lowercase();
    if DIFFICULTY_BOOST.iter().any(|word| lowered.contains(word)) {
        value += 1;
        signals.push(KpSignal::DifficultyBoost);
    }
    if DIFFICULTY_REDUCE.iter().any(|word| lowered.contains(word)) {
        value -= 1;
        signals.push(KpSignal::DifficultyReduce);
    }
    (clamp_difficulty(value), signals)
}

pub(crate) fn clamp_difficulty(value: i16) -> u8 {
    value.clamp(1, 5) as u8
}
