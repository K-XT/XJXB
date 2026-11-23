#![allow(dead_code)]
//! 统计：十项可复算计数、剥离记录 2000 上限、告警 200 上限与 `truncated`。

use crate::api::{MetadataSources, Stats, StripReason, StripRecord, Warning, WarningCode};
use crate::api_documents::OutputFormat;

/// 剥离记录上限。
pub(crate) const STRIP_CAP: usize = 2_000;
/// 告警上限。
pub(crate) const WARNING_CAP: usize = 200;

/// 剥离记录容器。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct StripLog {
    pub(crate) records: Vec<StripRecord>,
    pub(crate) truncated: bool,
}

impl StripLog {
    pub(crate) fn push(&mut self, reason: StripReason, chars: usize) {
        self.push_with_path(reason, chars, "");
    }

    pub(crate) fn push_with_path(&mut self, reason: StripReason, chars: usize, path: &str) {
        if self.records.len() >= STRIP_CAP {
            if let Some(last) = self.records.last_mut() {
                last.count = last.count.saturating_add(1);
            }
            self.truncated = true;
            return;
        }
        self.records.push(StripRecord {
            reason,
            path_summary: path.to_owned(),
            chars,
            count: 1,
        });
    }

    pub(crate) fn stripped_region_count(&self) -> usize {
        self.records
            .iter()
            .map(|record| record.count as usize)
            .sum()
    }

    pub(crate) fn stripped_char_count(&self) -> usize {
        self.records
            .iter()
            .map(|record| record.chars * record.count as usize)
            .sum()
    }
}

/// 告警容器：保留前 199 条，其余合并为 1 条 `other`。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WarningLog {
    pub(crate) warnings: Vec<Warning>,
    pub(crate) truncated: bool,
}

impl WarningLog {
    pub(crate) fn push(&mut self, warning: Warning) {
        if self.warnings.len() < WARNING_CAP - 1 {
            self.warnings.push(warning);
            return;
        }
        self.truncated = true;
        if let Some(last) = self.warnings.last_mut()
            && last.code == WarningCode::Other
        {
            last.count = last.count.saturating_add(warning.count);
            return;
        }
        self.warnings.push(Warning {
            code: WarningCode::Other,
            detail: None,
            count: warning.count,
        });
    }
}

/// 构造十项统计。
#[allow(clippy::too_many_arguments)]
pub(crate) fn build_stats(
    input_bytes: usize,
    node_count: usize,
    max_depth_seen: u16,
    block_count: usize,
    char_count: usize,
    strip_log: &StripLog,
    unknown_entity_count: usize,
    metadata_sources: MetadataSources,
) -> Stats {
    Stats {
        input_bytes,
        node_count,
        max_depth_seen,
        block_count,
        char_count,
        stripped_region_count: strip_log.stripped_region_count(),
        stripped_char_count: strip_log.stripped_char_count(),
        unknown_entity_count,
        truncated: strip_log.truncated,
        metadata_sources,
        strips: strip_log.records.clone(),
        format: OutputFormat::Html,
        page_count: 0,
        scan: None,
        docx_uncompressed_bytes: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stats_ten_fields() {
        let strip = StripLog::default();
        let stats = build_stats(
            10,
            5,
            3,
            2,
            100,
            &strip,
            0,
            MetadataSources {
                title: "og".to_owned(),
                byline: "none".to_owned(),
                published_at: "none".to_owned(),
                language: "default".to_owned(),
            },
        );
        assert_eq!(stats.input_bytes, 10);
        assert_eq!(stats.node_count, 5);
        assert_eq!(stats.max_depth_seen, 3);
        assert_eq!(stats.block_count, 2);
        assert_eq!(stats.char_count, 100);
        assert_eq!(stats.stripped_region_count, 0);
        assert_eq!(stats.stripped_char_count, 0);
        assert_eq!(stats.unknown_entity_count, 0);
        assert!(!stats.truncated);
        assert_eq!(stats.metadata_sources.title, "og");
    }

    #[test]
    fn test_strip_cap_2000() {
        let mut log = StripLog::default();
        for _ in 0..2_001 {
            log.push(StripReason::Structural, 3);
        }
        assert_eq!(log.records.len(), STRIP_CAP);
        assert!(log.truncated);
        let last = log.records.last().expect("last");
        assert_eq!(last.count, 2);
        assert!(!log.records.iter().any(|record| record.count == 0));
    }

    #[test]
    fn test_warning_cap_200() {
        let mut log = WarningLog::default();
        for _ in 0..201 {
            log.push(Warning {
                code: WarningCode::UnknownEntity,
                detail: None,
                count: 1,
            });
        }
        assert_eq!(log.warnings.len(), WARNING_CAP);
        assert!(log.truncated);
        assert_eq!(log.warnings.last().expect("last").code, WarningCode::Other);
    }
}
