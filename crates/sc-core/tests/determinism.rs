//! SC-A10：相同输入逐字节确定、输入顺序无关、子节点排序稳定、错误序列稳定。

use std::collections::HashSet;

use sc_core::error::ValidationErrors;
use sc_core::id::{KpId, NodeId, SourceId};
use sc_core::knowledge::{Difficulty, Kp, KpInput, KpType, SourceQuoteInput};
use sc_core::tree::{KnowledgeTree, NodeInput};

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn invalid_kp_errors() -> ValidationErrors {
    let sources = vec![SourceQuoteInput {
        source_id: SourceId::from_parts(2, [0u8; 10]).expect("source id"),
        quote: "引用",
    }];
    let aliases = ["增长"];
    let candidate = KpInput {
        id: KpId::from_parts(1, [0u8; 10]).expect("kp id"),
        canonical_name: "增长",
        definition: "",
        kp_type: KpType::Method,
        difficulty: Difficulty::new(3).expect("difficulty"),
        aliases: &aliases,
        tags: &[],
        sources: &sources,
        created_at_ms: 10,
        updated_at_ms: 9,
        version: 0,
    };
    Kp::validate(&candidate).expect_err("must fail")
}

fn node_id(value: u64) -> NodeId {
    NodeId::from_parts(value, [0u8; 10]).expect("node id")
}

#[test]
fn fnv1a64_runs_100_unique() {
    let mut fingerprints = HashSet::new();
    for _ in 0..100 {
        let sequence: String = invalid_kp_errors()
            .iter()
            .map(|error| error.to_string())
            .collect::<Vec<String>>()
            .join("\n");
        fingerprints.insert(fnv1a64(sequence.as_bytes()));
    }
    assert_eq!(fingerprints.len(), 1);
    let value = *fingerprints.iter().next().expect("one fingerprint");
    println!("fnv1a64={value:016x} runs=100");
}

#[test]
fn shuffled_input_same_output() {
    let root = node_id(1);
    let child = node_id(2);
    let root_path = [root];
    let child_path = [root, child];
    let forward = [
        NodeInput {
            id: root,
            parent_id: None,
            title: "根",
            path: &root_path,
            depth: 1,
            order_key: 0,
            declared_root: true,
        },
        NodeInput {
            id: child,
            parent_id: Some(root),
            title: "子",
            path: &child_path,
            depth: 2,
            order_key: 5,
            declared_root: false,
        },
    ];
    let reversed = [forward[1].id, forward[0].id];
    let tree_a = KnowledgeTree::try_new(&forward).expect("forward");
    let tree_b = KnowledgeTree::try_new(&[
        NodeInput {
            id: reversed[0],
            parent_id: Some(root),
            title: "子",
            path: &child_path,
            depth: 2,
            order_key: 5,
            declared_root: false,
        },
        NodeInput {
            id: reversed[1],
            parent_id: None,
            title: "根",
            path: &root_path,
            depth: 1,
            order_key: 0,
            declared_root: true,
        },
    ])
    .expect("reversed");
    assert_eq!(tree_a.len(), tree_b.len());
    assert_eq!(tree_a.roots()[0].id(), tree_b.roots()[0].id());
    assert_eq!(
        tree_a.children_of(Some(root))[0].id(),
        tree_b.children_of(Some(root))[0].id()
    );
}

#[test]
fn children_order_stable() {
    let root = node_id(1);
    let first = node_id(2);
    let second = node_id(3);
    let root_path = [root];
    let first_path = [root, first];
    let second_path = [root, second];
    let inputs = [
        NodeInput {
            id: root,
            parent_id: None,
            title: "根",
            path: &root_path,
            depth: 1,
            order_key: 0,
            declared_root: true,
        },
        NodeInput {
            id: second,
            parent_id: Some(root),
            title: "乙",
            path: &second_path,
            depth: 2,
            order_key: 7,
            declared_root: false,
        },
        NodeInput {
            id: first,
            parent_id: Some(root),
            title: "甲",
            path: &first_path,
            depth: 2,
            order_key: 7,
            declared_root: false,
        },
    ];
    let tree = KnowledgeTree::try_new(&inputs).expect("tree");
    let children = tree.children_of(Some(root));
    assert_eq!(children.len(), 2);
    assert!(children[0].id() < children[1].id());
}

#[test]
fn error_order_stable() {
    let first: Vec<String> = invalid_kp_errors()
        .iter()
        .map(|error| error.to_string())
        .collect();
    let second: Vec<String> = invalid_kp_errors()
        .iter()
        .map(|error| error.to_string())
        .collect();
    assert_eq!(first, second);
}
