#![allow(dead_code)]
//! 候选容器评分：五特征整数加权，语义优先 → 评分兜底 → body 兜底。

use crate::internal::dom::DomNode;
use crate::rules::{
    ARTICLE_BODY_BONUS, BLOCK_REF, PUNCT_REF, SCORE_WEIGHTS, SEMANTIC_FALLBACK,
    SEMANTIC_ROLE_BONUS, SEMANTIC_WEIGHTS,
};

/// 文本量权重。
pub(crate) const W_TEXT: u32 = SCORE_WEIGHTS.text;
/// 低链接密度权重。
pub(crate) const W_LINK: u32 = SCORE_WEIGHTS.link;
/// 标点权重。
pub(crate) const W_PUNCT: u32 = SCORE_WEIGHTS.punctuation;
/// 块级子节点权重。
pub(crate) const W_BLOCKS: u32 = SCORE_WEIGHTS.blocks;
/// 语义权重。
pub(crate) const W_SEM: u32 = SCORE_WEIGHTS.semantic;

/// 候选容器（按文档先序追加）。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Candidate {
    pub(crate) order: usize,
    pub(crate) tag: String,
    pub(crate) plain: usize,
    pub(crate) total: usize,
    pub(crate) link: usize,
    pub(crate) punct: usize,
    pub(crate) blocks: usize,
    pub(crate) tags: usize,
    pub(crate) semantic: u32,
    pub(crate) semantic_root: bool,
}

impl Candidate {
    pub(crate) fn new(
        order: usize,
        tag: &str,
        text_chars: usize,
        link_chars: usize,
        punct_chars: usize,
        block_chars: usize,
    ) -> Candidate {
        Candidate {
            order,
            tag: tag.to_owned(),
            plain: text_chars,
            total: text_chars + link_chars,
            link: link_chars,
            punct: punct_chars,
            blocks: block_chars,
            tags: 0,
            semantic: semantic_weight(tag),
            semantic_root: matches!(tag, "article" | "main"),
        }
    }

    pub(crate) fn from_node(order: usize, node: &DomNode) -> Candidate {
        let mut bonus = 0;
        if node.itemprop.as_deref() == Some("articleBody") {
            bonus += ARTICLE_BODY_BONUS;
        }
        if matches!(node.role.as_deref(), Some("main") | Some("article")) {
            bonus += SEMANTIC_ROLE_BONUS;
        }
        Candidate {
            order,
            tag: node.tag.clone(),
            plain: node.plain(),
            total: node.total,
            link: node.link_chars,
            punct: node.plain_punct(),
            blocks: node.block_children,
            tags: node.tags,
            semantic: (semantic_weight(&node.tag) + bonus).min(10_000),
            semantic_root: matches!(node.tag.as_str(), "article" | "main")
                || node.itemprop.as_deref() == Some("articleBody"),
        }
    }
}

/// 五特征整数评分（0..=10000）；不做浮点运算。
pub(crate) fn score(candidate: &Candidate) -> i64 {
    let f_text = ratio(
        candidate.plain as u64,
        (candidate.total + candidate.tags).max(1) as u64,
    );
    let f_link = 10_000 - ratio(candidate.link as u64, candidate.total.max(1) as u64);
    let density = ratio(
        candidate.punct as u64 * 10_000,
        candidate.plain.max(1) as u64,
    );
    let f_punct = (density * 10_000 / PUNCT_REF).min(10_000);
    let f_blocks = (candidate.blocks as u64 * 10_000 / BLOCK_REF).min(10_000);
    let f_sem = candidate.semantic.min(10_000) as u64;
    let weighted = f_text * u64::from(W_TEXT)
        + f_link * u64::from(W_LINK)
        + f_punct * u64::from(W_PUNCT)
        + f_blocks * u64::from(W_BLOCKS)
        + f_sem * u64::from(W_SEM);
    (weighted / 10_000) as i64
}

fn ratio(value: u64, denominator: u64) -> u64 {
    (value * 10_000 / denominator.max(1)).min(10_000)
}

/// 语义权重（未登记标签取兜底值）。
pub(crate) fn semantic_weight(tag: &str) -> u32 {
    SEMANTIC_WEIGHTS
        .iter()
        .find(|(name, _)| *name == tag)
        .map(|(_, weight)| *weight)
        .unwrap_or(SEMANTIC_FALLBACK)
}

/// 选择正文根：语义优先 → 评分兜底（平局取先序） → body 兜底。
pub(crate) fn select_root(candidates: &[Candidate], min_text_chars: usize) -> Option<usize> {
    if let Some(candidate) = candidates
        .iter()
        .find(|candidate| candidate.semantic_root && candidate.plain >= min_text_chars)
    {
        return Some(candidate.order);
    }

    let best = candidates
        .iter()
        .filter(|candidate| candidate.plain >= min_text_chars && candidate.tag != "body")
        .max_by_key(|candidate| (score(candidate), std::cmp::Reverse(candidate.order)));
    if let Some(candidate) = best {
        return Some(candidate.order);
    }

    candidates
        .iter()
        .filter(|candidate| candidate.tag == "body" && candidate.plain >= min_text_chars)
        .max_by_key(|candidate| (score(candidate), std::cmp::Reverse(candidate.order)))
        .map(|candidate| candidate.order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_score_weights_sum() {
        assert_eq!(W_TEXT + W_LINK + W_PUNCT + W_BLOCKS + W_SEM, 10_000);
        assert_eq!(3_000 + 2_500 + 1_500 + 1_000 + 2_000, 10_000);
    }

    #[test]
    fn test_semantic_weights_sum() {
        assert_eq!(semantic_weight("article"), 10_000);
        assert_eq!(semantic_weight("main"), 9_000);
        assert!(semantic_weight("div") < semantic_weight("section"));
    }

    #[test]
    fn test_article_preferred() {
        let candidates = [
            Candidate::new(0, "div", 10_000, 0, 100, 100),
            Candidate::new(1, "article", 200, 0, 2, 2),
        ];
        assert_eq!(select_root(&candidates, 120), Some(1));
    }

    #[test]
    fn test_score_tie_earliest() {
        let candidates = [
            Candidate::new(0, "div", 1_000, 0, 10, 10),
            Candidate::new(1, "div", 1_000, 0, 10, 10),
        ];
        assert_eq!(select_root(&candidates, 120), Some(0));
    }

    #[test]
    fn test_min_text_gate() {
        let candidates = [Candidate::new(0, "article", 100, 0, 1, 1)];
        assert_eq!(select_root(&candidates, 120), None);
    }

    #[test]
    fn test_link_density_penalty() {
        let dense = Candidate::new(0, "div", 1_000, 900, 10, 10);
        let clean = Candidate::new(1, "div", 1_000, 0, 10, 10);
        assert!(score(&clean) > score(&dense));
    }
}
