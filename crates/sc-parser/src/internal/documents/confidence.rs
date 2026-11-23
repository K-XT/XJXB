#![allow(dead_code)]
//! 文档置信度：4 特征整数加权（Σ=10000）。

/// 覆盖度权重。
pub(crate) const W_COVERAGE: u64 = 3_000;
/// 结构完整度权重。
pub(crate) const W_STRUCTURE: u64 = 2_500;
/// 洁净度权重。
pub(crate) const W_NOISE: u64 = 2_500;
/// 语义权重。
pub(crate) const W_SEMANTIC: u64 = 2_000;

/// 4 特征输入（各自 0..=10000）。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Features {
    /// 覆盖度。
    pub(crate) coverage: u64,
    /// 结构完整度。
    pub(crate) structure: u64,
    /// 洁净度。
    pub(crate) noise: u64,
    /// 语义。
    pub(crate) semantic: u64,
}

/// 整数加权置信度，钳在 `0..=100`。
pub(crate) fn confidence(features: Features) -> u8 {
    let weighted = features.coverage.min(10_000) * W_COVERAGE
        + features.structure.min(10_000) * W_STRUCTURE
        + features.noise.min(10_000) * W_NOISE
        + features.semantic.min(10_000) * W_SEMANTIC;
    let scaled = weighted / 10_000;
    ((scaled + 50) / 100).min(100) as u8
}
