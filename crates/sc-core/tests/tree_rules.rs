//! SC-A9-7 / SC-A9-8：重复 ID、父缺失、同级同名、路径篡改、自环、互指、三节点环与多根。

use sc_core::id::NodeId;
use sc_core::tree::{KnowledgeTree, MAX_TREE_NODES, NodeInput};

fn id(value: u64) -> NodeId {
    NodeId::from_parts(value, [0u8; 10]).expect("node id")
}

fn node<'a>(
    node_id: NodeId,
    parent_id: Option<NodeId>,
    title: &'a str,
    path: &'a [NodeId],
    depth: u32,
    declared_root: bool,
) -> NodeInput<'a> {
    NodeInput {
        id: node_id,
        parent_id,
        title,
        path,
        depth,
        order_key: 0,
        declared_root,
    }
}

#[test]
fn duplicate_node_id_occurrences_2() {
    let same = id(1);
    let path_a = [same];
    let inputs = [
        node(same, None, "甲", &path_a, 1, true),
        node(same, None, "乙", &path_a, 1, true),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.duplicate_id"));
    let message = errors
        .iter()
        .find(|error| error.code() == "domain.duplicate_id")
        .expect("duplicate")
        .to_string();
    assert!(message.contains("occurrences=2"));
}

#[test]
fn duplicate_node_id_occurrences_3() {
    let same = id(1);
    let path = [same];
    let inputs = [
        node(same, None, "甲", &path, 1, true),
        node(same, None, "乙", &path, 1, true),
        node(same, None, "丙", &path, 1, true),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    let message = errors
        .iter()
        .find(|error| error.code() == "domain.duplicate_id")
        .expect("duplicate")
        .to_string();
    assert!(message.contains("occurrences=3"));
}

#[test]
fn parent_missing() {
    let root = id(1);
    let child = id(2);
    let missing = id(3);
    let root_path = [root];
    let child_path = [missing, child];
    let inputs = [
        node(root, None, "根", &root_path, 1, true),
        node(child, Some(missing), "子", &child_path, 2, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.parent_missing"));
}

#[test]
fn duplicate_sibling_title_same_parent() {
    let root = id(1);
    let left = id(2);
    let right = id(3);
    let root_path = [root];
    let left_path = [root, left];
    let right_path = [root, right];
    let inputs = [
        node(root, None, "根", &root_path, 1, true),
        node(left, Some(root), "Python", &left_path, 2, false),
        node(right, Some(root), " python ", &right_path, 2, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.duplicate_sibling_title"));
}

#[test]
fn duplicate_sibling_title_diff_parent_ok() {
    let root = id(1);
    let left = id(2);
    let other_root = id(4);
    let root_path = [root];
    let left_path = [root, left];
    let other_path = [other_root];
    let inputs = [
        node(root, None, "根", &root_path, 1, true),
        node(left, Some(root), "Python", &left_path, 2, false),
        node(other_root, None, "python", &other_path, 1, true),
    ];
    let tree = KnowledgeTree::try_new(&inputs).expect("different parents are legal");
    assert_eq!(tree.roots().len(), 2);
}

#[test]
fn path_tampered_middle() {
    let root = id(1);
    let child = id(2);
    let wrong = id(9);
    let root_path = [root];
    let tampered = [wrong, child];
    let inputs = [
        node(root, None, "根", &root_path, 1, true),
        node(child, Some(root), "子", &tampered, 2, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.path_mismatch"));
}

#[test]
fn path_tampered_length() {
    let root = id(1);
    let child = id(2);
    let extra = id(9);
    let root_path = [root];
    let tampered = [root, extra, child];
    let inputs = [
        node(root, None, "根", &root_path, 1, true),
        node(child, Some(root), "子", &tampered, 3, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.path_mismatch"));
}

#[test]
fn self_loop() {
    let value = id(2);
    let path = [value];
    let inputs = [node(value, Some(value), "自环", &path, 1, false)];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.self_parent"));
}

#[test]
fn mutual_loop() {
    let first = id(1);
    let second = id(2);
    let mutex_path = [second, first];
    let second_path = [first, second];
    let inputs = [
        node(first, Some(second), "甲", &mutex_path, 2, false),
        node(second, Some(first), "乙", &second_path, 2, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    assert!(errors.contains_code("domain.cycle_detected"));
}

#[test]
fn three_node_cycle() {
    let first = id(1);
    let second = id(2);
    let third = id(3);
    let first_path = [third, first];
    let second_path = [first, second];
    let third_path = [second, third];
    let inputs = [
        node(first, Some(second), "甲", &first_path, 2, false),
        node(second, Some(third), "乙", &second_path, 2, false),
        node(third, Some(first), "丙", &third_path, 2, false),
    ];
    let errors = KnowledgeTree::try_new(&inputs).expect_err("must fail");
    let message = errors
        .iter()
        .find(|error| error.code() == "domain.cycle_detected")
        .expect("cycle")
        .to_string();
    assert!(message.contains("path="));
}

#[test]
fn multi_root_and_tree_too_large() {
    let first = id(1);
    let second = id(2);
    let first_path = [first];
    let second_path = [second];
    let small = [
        node(first, None, "甲", &first_path, 1, true),
        node(second, None, "乙", &second_path, 1, true),
    ];
    let tree = KnowledgeTree::try_new(&small).expect("multi root");
    assert_eq!(tree.roots().len(), 2);

    let count = MAX_TREE_NODES + 1;
    let ids: Vec<NodeId> = (1..=count as u64).map(id).collect();
    let paths: Vec<[NodeId; 1]> = ids.iter().map(|value| [*value]).collect();
    let large: Vec<NodeInput<'_>> = ids
        .iter()
        .enumerate()
        .map(|(index, value)| NodeInput {
            id: *value,
            parent_id: None,
            title: "根",
            path: &paths[index],
            depth: 1,
            order_key: 0,
            declared_root: true,
        })
        .collect();
    let errors = KnowledgeTree::try_new(&large).expect_err("too large");
    assert!(errors.contains_code("domain.tree_too_large"));
}
