use super::rules::TYPE_TABLE;
use super::{CandidateSource, KpSignal};

pub(crate) fn map_type(
    haystack: &str,
    _source: CandidateSource,
) -> (&'static str, Option<KpSignal>) {
    let lowered = haystack.to_lowercase();
    for (needle, kp_type) in TYPE_TABLE {
        if lowered.contains(needle) {
            return (kp_type, None);
        }
    }
    ("Concept", Some(KpSignal::TypeDefaulted))
}
