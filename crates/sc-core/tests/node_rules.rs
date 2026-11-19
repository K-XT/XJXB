//! SC-A9-6：节点标题、根声明与深度边界。

use sc_core::error::{DomainError, ValidationErrors};
use sc_core::id::NodeId;
use sc_core::tree::{KnowledgeNode, MAX_DEPTH, MAX_NODE_TITLE_CHARS, NodeInput};

fn node_id(timestamp: u64) -> NodeId {
    NodeId::from_parts(timestamp, [0u8; 10]).expect("node id")
}

fn input<'a>(
    id: NodeId,
    parent_id: Option<NodeId>,
    title: &'a str,
    path: &'a [NodeId],
    depth: u32,
    declared_root: bool,
) -> NodeInput<'a> {
    NodeInput {
        id,
        parent_id,
        title,
        path,
        depth,
        order_key: 0,
        declared_root,
    }
}

fn first_error<'a>(errors: &'a ValidationErrors, code: &str) -> &'a DomainError {
    errors
        .iter()
        .find(|error| error.code() == code)
        .expect("error with code")
}

#[test]
fn blank_title() {
    let id = node_id(1);
    let path = [id];
    for title in ["", "  "] {
        let candidate = input(id, None, title, &path, 1, true);
        let errors = KnowledgeNode::try_new(candidate).expect_err("must fail");
        assert_eq!(
            first_error(&errors, "domain.empty_field"),
            &DomainError::EmptyField {
                field: "node.title"
            }
        );
    }
    let candidate = input(id, None, "增长", &path, 1, true);
    assert!(KnowledgeNode::try_new(candidate).is_ok());
}

#[test]
fn title_len_200_ok() {
    let id = node_id(1);
    let path = [id];
    let title = "题".repeat(MAX_NODE_TITLE_CHARS);
    let candidate = input(id, None, &title, &path, 1, true);
    assert!(KnowledgeNode::try_new(candidate).is_ok());
}

#[test]
fn title_len_201_err() {
    let id = node_id(1);
    let path = [id];
    let title = "题".repeat(MAX_NODE_TITLE_CHARS + 1);
    let candidate = input(id, None, &title, &path, 1, true);
    let errors = KnowledgeNode::try_new(candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.field_too_long"),
        &DomainError::FieldTooLong {
            field: "node.title",
            max: MAX_NODE_TITLE_CHARS,
            actual: MAX_NODE_TITLE_CHARS + 1,
        }
    );
}

#[test]
fn root_with_parent() {
    let root = node_id(1);
    let child = node_id(2);
    let path = [root, child];
    let candidate = input(child, Some(root), "子节点", &path, 2, true);
    let errors = KnowledgeNode::try_new(candidate).expect_err("must fail");
    assert_eq!(
        first_error(&errors, "domain.root_has_parent"),
        &DomainError::RootHasParent { node_id: child }
    );
}

#[test]
fn depth_32_ok() {
    let mut ids = Vec::new();
    for timestamp in 1..=MAX_DEPTH as u64 {
        ids.push(node_id(timestamp));
    }
    let path: Vec<NodeId> = ids.clone();
    let parent = if ids.len() > 1 {
        Some(ids[ids.len() - 2])
    } else {
        None
    };
    let candidate = input(
        ids[ids.len() - 1],
        parent,
        "深层节点",
        &path,
        MAX_DEPTH,
        false,
    );
    assert!(KnowledgeNode::try_new(candidate).is_ok());
}

#[test]
fn depth_33_err() {
    let mut ids = Vec::new();
    for timestamp in 1..=(MAX_DEPTH + 1) as u64 {
        ids.push(node_id(timestamp));
    }
    let path: Vec<NodeId> = ids.clone();
    let parent = ids[ids.len() - 2];
    let candidate = input(
        ids[ids.len() - 1],
        Some(parent),
        "超深节点",
        &path,
        MAX_DEPTH + 1,
        false,
    );
    let errors = KnowledgeNode::try_new(candidate).expect_err("must fail");
    assert!(errors.contains_code("domain.depth_exceeded"));
    assert_eq!(
        first_error(&errors, "domain.depth_exceeded"),
        &DomainError::DepthExceeded {
            node_id: ids[ids.len() - 1],
            depth: MAX_DEPTH + 1,
            max: MAX_DEPTH,
        }
    );
}
