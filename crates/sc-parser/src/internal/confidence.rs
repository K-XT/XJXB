#![allow(dead_code)]
//! 置信度：五特征万分比整数加权，结果钳在 `0..=100`，全程 `u64`。

use crate::internal::candidate;
use crate::internal::dom::Dom;
use crate::rules::CONFIDENCE_WEIGHTS;

/// 覆盖度权重。
pub(crate) const W_COVERAGE: u64 = CONFIDENCE_WEIGHTS.coverage as u64;
/// 低链接密度权重。
pub(crate) const W_LINK: u64 = CONFIDENCE_WEIGHTS.link as u64;
/// 结构权重。
pub(crate) const W_STRUCTURE: u64 = CONFIDENCE_WEIGHTS.structure as u64;
/// 洁净度权重。
pub(crate) const W_CLEAN: u64 = CONFIDENCE_WEIGHTS.clean as u64;
/// 语义权重。
pub(crate) const W_SEM: u64 = CONFIDENCE_WEIGHTS.semantic as u64;

/// 五特征输入（各自 0..=10000）。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ConfidenceInput {
    pub(crate) coverage: u64,
    pub(crate) link_quality: u64,
    pub(crate) structure: u64,
    pub(crate) clean: u64,
    pub(crate) semantic: u64,
}

impl ConfidenceInput {
    pub(crate) fn new(
        coverage: u64,
        link_quality: u64,
        structure: u64,
        clean: u64,
        semantic: u64,
    ) -> ConfidenceInput {
        ConfidenceInput {
            coverage: coverage.min(10_000),
            link_quality: link_quality.min(10_000),
            structure: structure.min(10_000),
            clean: clean.min(10_000),
            semantic: semantic.min(10_000),
        }
    }
}

/// 整数加权置信度，钳在 `0..=100`。
pub(crate) fn confidence(input: &ConfidenceInput) -> u8 {
    let weighted = input.coverage * W_COVERAGE
        + input.link_quality * W_LINK
        + input.structure * W_STRUCTURE
        + input.clean * W_CLEAN
        + input.semantic * W_SEM;
    let scaled = weighted / 10_000;
    ((scaled + 50) / 100).min(100) as u8
}

/// 正文根五特征置信度。
pub(crate) fn for_root(tree: &Dom, root: usize, block_count: usize, stripped_chars: usize) -> u8 {
    let node = &tree.nodes[root];
    let page_plain = tree.nodes.first().map(|item| item.plain()).unwrap_or(0);
    let coverage = ratio(node.plain() as u64, page_plain.max(1) as u64);
    let link_quality = 10_000 - u64::from(node.link_density()) * 10_000 / 100;
    let structure =
        (block_count as u64 * 10_000 / 25).min(10_000) + if node.has_heading { 2_000 } else { 0 };
    let clean = 10_000
        - ratio(
            stripped_chars as u64,
            (node.plain() + stripped_chars).max(1) as u64,
        );
    let semantic = u64::from(candidate::semantic_weight(&node.tag));
    confidence(&ConfidenceInput::new(
        coverage,
        link_quality,
        structure.min(10_000),
        clean,
        semantic,
    ))
}

fn ratio(value: u64, denominator: u64) -> u64 {
    (value * 10_000 / denominator.max(1)).min(10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_weights_sum() {
        assert_eq!(3_000 + 2_000 + 2_000 + 1_500 + 1_500, 10_000);
        assert_eq!(W_COVERAGE + W_LINK + W_STRUCTURE + W_CLEAN + W_SEM, 10_000);
    }

    #[test]
    fn test_confidence_range() {
        for coverage in [0u64, 5_000, 10_000] {
            for semantic in [0u64, 5_000, 10_000] {
                let value = confidence(&ConfidenceInput::new(
                    coverage, 5_000, 5_000, 5_000, semantic,
                ));
                assert!(value <= 100);
            }
        }
    }

    #[test]
    fn test_confidence_deterministic() {
        let input = ConfidenceInput::new(8_000, 7_000, 6_000, 9_000, 7_500);
        assert_eq!(confidence(&input), confidence(&input));
    }

    #[test]
    fn test_below_threshold() {
        let low = ConfidenceInput::new(0, 0, 0, 0, 0);
        assert!(confidence(&low) < 30);
        let full = ConfidenceInput::new(10_000, 10_000, 10_000, 10_000, 10_000);
        assert_eq!(confidence(&full), 100);
    }
}
