//! 知识树：节点本地校验、全树结构校验、环与深度检测、稳定读取 API。

use crate::error::{DomainError, Validation, ValidationErrors};
use crate::id::NodeId;
use crate::text;

/// 节点深度上限。
pub const MAX_DEPTH: u32 = 32;
/// 单棵树节点数上限。
pub const MAX_TREE_NODES: usize = 10_000;
/// 节点标题字符上限。
pub const MAX_NODE_TITLE_CHARS: usize = 200;

/// 节点构造输入。
pub struct NodeInput<'a> {
    /// 节点 ID。
    pub id: NodeId,
    /// 父节点 ID；根节点为 `None`。
    pub parent_id: Option<NodeId>,
    /// 标题。
    pub title: &'a str,
    /// 从根到自身的路径。
    pub path: &'a [NodeId],
    /// 声明深度。
    pub depth: u32,
    /// 同级排序键。
    pub order_key: i64,
    /// 是否为根的显式声明，仅参与 `RootHasParent` 判定。
    pub declared_root: bool,
}

/// 知识树节点实体。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeNode {
    id: NodeId,
    parent_id: Option<NodeId>,
    title: String,
    path: Vec<NodeId>,
    depth: u32,
    order_key: i64,
}

impl KnowledgeNode {
    /// 单节点本地校验并构造。
    pub fn try_new(input: NodeInput<'_>) -> Validation<KnowledgeNode> {
        let mut errors = Vec::new();

        let title = text::trim(input.title);
        let title_chars = text::char_count(title);
        if title.is_empty() {
            errors.push(DomainError::EmptyField {
                field: "node.title",
            });
        }
        if title_chars > MAX_NODE_TITLE_CHARS {
            errors.push(DomainError::FieldTooLong {
                field: "node.title",
                max: MAX_NODE_TITLE_CHARS,
                actual: title_chars,
            });
        }
        if input.parent_id == Some(input.id) {
            errors.push(DomainError::SelfParent { node_id: input.id });
        }
        if input.depth == 0 || input.depth > MAX_DEPTH {
            errors.push(DomainError::DepthExceeded {
                node_id: input.id,
                depth: input.depth,
                max: MAX_DEPTH,
            });
        }
        let path_ok = !input.path.is_empty()
            && input.path.last() == Some(&input.id)
            && input.path.len() as u32 == input.depth;
        if !path_ok {
            errors.push(DomainError::PathMismatch { node_id: input.id });
        }
        if input.declared_root && input.parent_id.is_some() {
            errors.push(DomainError::RootHasParent { node_id: input.id });
        }

        if errors.is_empty() {
            Ok(KnowledgeNode {
                id: input.id,
                parent_id: input.parent_id,
                title: title.to_owned(),
                path: input.path.to_vec(),
                depth: input.depth,
                order_key: input.order_key,
            })
        } else {
            Err(ValidationErrors::finish(errors))
        }
    }

    /// 节点 ID。
    pub fn id(&self) -> NodeId {
        self.id
    }

    /// 父节点 ID。
    pub fn parent_id(&self) -> Option<NodeId> {
        self.parent_id
    }

    /// 标题。
    pub fn title(&self) -> &str {
        &self.title
    }

    /// 从根到自身的路径。
    pub fn path(&self) -> &[NodeId] {
        &self.path
    }

    /// 声明深度。
    pub fn depth(&self) -> u32 {
        self.depth
    }

    /// 同级排序键。
    pub fn order_key(&self) -> i64 {
        self.order_key
    }

    /// 是否为根；由 `parent_id` 为空派生。
    pub fn is_root(&self) -> bool {
        self.parent_id.is_none()
    }
}

/// 知识树实体；内部节点按 `NodeId` 升序。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KnowledgeTree {
    nodes: Vec<KnowledgeNode>,
}

impl KnowledgeTree {
    /// 一站式构造：本地校验 + 全树结构校验，错误合并返回。
    pub fn try_new(inputs: &[NodeInput<'_>]) -> Validation<KnowledgeTree> {
        let mut errors = Vec::new();
        if inputs.len() > MAX_TREE_NODES {
            errors.push(DomainError::TreeTooLarge {
                count: inputs.len(),
                max: MAX_TREE_NODES,
            });
        }

        let mut nodes = Vec::new();
        for input in inputs {
            let rebuilt = NodeInput {
                id: input.id,
                parent_id: input.parent_id,
                title: input.title,
                path: input.path,
                depth: input.depth,
                order_key: input.order_key,
                declared_root: input.declared_root,
            };
            match KnowledgeNode::try_new(rebuilt) {
                Ok(node) => nodes.push(node),
                Err(validation) => errors.extend(validation.into_vec()),
            }
        }

        nodes.sort_by_key(|node| node.id);
        collect_duplicate_ids(&nodes, &mut errors);
        collect_structure_errors(&nodes, &mut errors);
        collect_sibling_title_errors(&nodes, &mut errors);

        if errors.is_empty() {
            Ok(KnowledgeTree { nodes })
        } else {
            Err(ValidationErrors::finish(errors))
        }
    }

    /// 节点数。
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// 是否为空。
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// 按 ID 查找节点。
    pub fn get(&self, id: NodeId) -> Option<&KnowledgeNode> {
        self.nodes
            .binary_search_by_key(&id, |node| node.id)
            .ok()
            .map(|index| &self.nodes[index])
    }

    /// 根集合；按 `NodeId` 升序。
    pub fn roots(&self) -> Vec<&KnowledgeNode> {
        self.nodes.iter().filter(|node| node.is_root()).collect()
    }

    /// 子节点；按 `(order_key, NodeId)` 升序。
    pub fn children_of(&self, parent: Option<NodeId>) -> Vec<&KnowledgeNode> {
        let mut children: Vec<&KnowledgeNode> = self
            .nodes
            .iter()
            .filter(|node| node.parent_id == parent)
            .collect();
        children.sort_by_key(|node| (node.order_key, node.id));
        children
    }

    /// 节点路径。
    pub fn path_of(&self, id: NodeId) -> Option<&[NodeId]> {
        self.get(id).map(|node| node.path.as_slice())
    }
}

fn collect_duplicate_ids(nodes: &[KnowledgeNode], errors: &mut Vec<DomainError>) {
    let mut index = 0;
    while index < nodes.len() {
        let mut end = index + 1;
        while end < nodes.len() && nodes[end].id == nodes[index].id {
            end += 1;
        }
        if end - index > 1 {
            errors.push(DomainError::DuplicateId {
                entity: "node",
                id: nodes[index].id.as_ulid(),
                occurrences: end - index,
            });
        }
        index = end;
    }
}

fn collect_structure_errors(nodes: &[KnowledgeNode], errors: &mut Vec<DomainError>) {
    for node in nodes {
        let Some(parent_id) = node.parent_id else {
            continue;
        };
        if find_index(nodes, parent_id).is_none() {
            errors.push(DomainError::ParentMissing {
                node_id: node.id,
                parent_id,
            });
            continue;
        }

        let mut walk = vec![node.id];
        let mut current = parent_id;
        let mut cycle = false;
        loop {
            if walk.contains(&current) {
                let mut path = walk.clone();
                path.push(current);
                errors.push(DomainError::CycleDetected {
                    node_id: node.id,
                    ancestor_id: current,
                    path,
                });
                cycle = true;
                break;
            }
            walk.push(current);
            if walk.len() > MAX_DEPTH as usize + 1 {
                break;
            }
            let Some(index) = find_index(nodes, current) else {
                break;
            };
            match nodes[index].parent_id {
                Some(next) => current = next,
                None => break,
            }
        }
        if cycle {
            continue;
        }

        let real_depth = walk.len() as u32;
        if real_depth > MAX_DEPTH {
            errors.push(DomainError::DepthExceeded {
                node_id: node.id,
                depth: real_depth,
                max: MAX_DEPTH,
            });
            continue;
        }
        if real_depth != node.depth {
            errors.push(DomainError::PathMismatch { node_id: node.id });
            continue;
        }
        let mut real_path = walk;
        real_path.reverse();
        if real_path.as_slice() != node.path.as_slice() {
            errors.push(DomainError::PathMismatch { node_id: node.id });
        }
    }
}

fn collect_sibling_title_errors(nodes: &[KnowledgeNode], errors: &mut Vec<DomainError>) {
    let mut groups: Vec<(Option<NodeId>, String, NodeId)> = nodes
        .iter()
        .map(|node| (node.parent_id, text::fold_case(&node.title), node.id))
        .collect();
    groups.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(&right.1)));

    let mut index = 0;
    while index < groups.len() {
        let mut end = index + 1;
        while end < groups.len()
            && groups[end].0 == groups[index].0
            && groups[end].1 == groups[index].1
        {
            end += 1;
        }
        if end - index > 1 {
            let parent_id = groups[index].0.unwrap_or(groups[index].2);
            errors.push(DomainError::DuplicateSiblingTitle {
                parent_id,
                title: text::truncate_display(&groups[index].1),
            });
        }
        index = end;
    }
}

fn find_index(nodes: &[KnowledgeNode], id: NodeId) -> Option<usize> {
    nodes.binary_search_by_key(&id, |node| node.id).ok()
}
