#![allow(dead_code)]
//! 同构签名：自写 FNV-1a 64，标签前 3 层 + 排序后的 class 词，与 DOM 顺序无关。

use std::collections::BTreeMap;

/// FNV-1a 64 偏移基。
pub(crate) const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64 质数。
pub(crate) const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// 自写 FNV-1a 64；不使用 `DefaultHasher`。
pub(crate) fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = FNV_OFFSET;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(FNV_PRIME);
    }
    hash
}

/// 签名输入：标签路径与 class 词。
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BlockSignatureSource {
    pub(crate) tag_path: Vec<String>,
    pub(crate) class_words: Vec<String>,
}

impl BlockSignatureSource {
    pub(crate) fn new(tag_path: &[&str], class_words: &[&str]) -> BlockSignatureSource {
        BlockSignatureSource {
            tag_path: tag_path.iter().map(|tag| (*tag).to_owned()).collect(),
            class_words: class_words.iter().map(|word| (*word).to_owned()).collect(),
        }
    }
}

/// 同构签名：只取前 3 层标签；class 词排序去重后参与。
pub(crate) fn sig(source: &BlockSignatureSource) -> u64 {
    let mut words = source.class_words.clone();
    words.sort();
    words.dedup();

    let mut buffer = String::new();
    for tag in source.tag_path.iter().take(3) {
        buffer.push_str(tag);
        buffer.push('\u{1f}');
    }
    buffer.push('\u{1e}');
    for word in &words {
        buffer.push_str(word);
        buffer.push('\u{1f}');
    }
    fnv1a64(buffer.as_bytes())
}

/// 子树签名：块内前 3 层标签 + 全子树 class 词并集。
pub(crate) fn node_signature(dom: &crate::internal::dom::Dom, index: usize) -> u64 {
    let base = dom.nodes[index].depth;
    let mut tags: Vec<String> = Vec::new();
    let mut words: Vec<String> = Vec::new();
    let mut stack = vec![index];
    while let Some(current) = stack.pop() {
        let node = &dom.nodes[current];
        if node.depth <= base + 2 {
            tags.push(node.tag.clone());
        }
        words.extend(node.attribute_words());
        for child in node.children.iter().rev() {
            stack.push(*child);
        }
    }
    let source = BlockSignatureSource {
        tag_path: tags,
        class_words: words,
    };
    sig(&source)
}

/// 每个直接子元素与其同构兄弟的计数（含自身）；按父节点计算。
pub(crate) fn sibling_same_counts(dom: &crate::internal::dom::Dom, parent: usize) -> Vec<usize> {
    let children = &dom.nodes[parent].children;
    let signatures: Vec<u64> = children
        .iter()
        .map(|child| node_signature(dom, *child))
        .collect();
    let groups = group(&signatures);
    let mut counts = vec![1usize; children.len()];
    for indexes in groups.values() {
        for index in indexes {
            counts[*index] = indexes.len();
        }
    }
    counts
}

/// 按签名分组，组内按出现顺序；使用 `BTreeMap` 保证键有序。
pub(crate) fn group(signatures: &[u64]) -> BTreeMap<u64, Vec<usize>> {
    let mut groups: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    for (index, signature) in signatures.iter().enumerate() {
        groups.entry(*signature).or_default().push(index);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fnv1a64_vector() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn test_signature_stable() {
        let source = BlockSignatureSource::new(&["div", "p"], &["body", "article"]);
        assert_eq!(sig(&source), sig(&source));
    }

    #[test]
    fn test_signature_independent_of_order() {
        let first = BlockSignatureSource::new(&["div", "p"], &["body", "article"]);
        let second = BlockSignatureSource::new(&["div", "p"], &["article", "body"]);
        assert_eq!(sig(&first), sig(&second));
        let groups = group(&[sig(&first), sig(&second), 7]);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[&sig(&first)], vec![0, 1]);
    }
}
