use std::sync::Arc;
use std::sync::atomic::AtomicBool;
pub type NodeId = String;
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Node { pub node_id: NodeId, pub parent_id: Option<NodeId>, pub title: String, pub path: Vec<NodeId>, pub depth: u32, pub order_key: i64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct KpNodeLink { pub node_id: NodeId, pub kp_id: String }
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum EdgeKind { Prerequisite, Related }
impl EdgeKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prerequisite => "prerequisite",
            Self::Related => "related",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Edge { pub from_node: NodeId, pub to_node: NodeId, pub edge_kind: EdgeKind }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct View { pub tree_version: u64, pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge> }
pub type TreeView = View;
pub type TreeNodeView = Node;
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum QueryKind { Full, Subtree, Path }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct TreeQuery { pub kind: QueryKind, pub node_id: Option<NodeId>, pub max_depth: u32, pub max_nodes: usize }
impl Default for TreeQuery {
    fn default() -> Self {
        Self {
            kind: QueryKind::Full,
            node_id: None,
            max_depth: 32,
            max_nodes: 200,
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct QueryStats { pub nodes_in: usize, pub nodes_out: usize, pub links_out: usize }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct QueryResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub kind: QueryKind, pub truncated: bool, pub stats: QueryStats }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct AttachItem { pub kp_id: String, pub parent_node_id: Option<NodeId>, pub new_node_id: NodeId, pub title: String, pub order_key: i64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PlanAttachArgs { pub tree_version: u64, pub plan_id: u64, pub items: Vec<AttachItem>, pub create_root: bool }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PlanAction { pub seq: u32, pub kp_id: String, pub parent_node_id: Option<NodeId>, pub new_node_id: NodeId, pub title: String, pub order_key: i64, pub path: Vec<NodeId>, pub depth: u32 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct PlanStats { pub items_in: usize, pub steps_out: usize, pub new_nodes_out: usize, pub max_depth_after: u32 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct AttachPlan { pub plan_id: u64, pub tree_version: u64, pub steps: Vec<PlanAction>, pub new_nodes: Vec<Node>, pub stats: PlanStats, pub truncated: bool }
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub struct AttachArgs { pub tree_version: u64, pub snapshot_id: u64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct AttachStats { pub nodes_in: usize, pub nodes_out: usize, pub links_in: usize, pub links_out: usize, pub steps_in: usize, pub nodes_delta: usize, pub links_delta: usize, pub path_changed: usize }
#[rustfmt::skip]
pub struct AttachResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>, pub added_node_ids: Vec<NodeId>, pub added_link_count: usize, pub snapshot: Arc<TreeSnapshot>, pub undo: UndoHandle, pub stats: AttachStats, pub truncated: bool }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum ReorgOp { Move { node_id: NodeId, new_parent_id: Option<NodeId>, order_key: Option<i64> }, Merge { source_node_id: NodeId, target_node_id: NodeId } }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ReorgArgs { pub tree_version: u64, pub snapshot_id: u64, pub ops: Vec<ReorgOp> }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq, Default)] pub struct ReorgStats { pub ops_in: usize, pub nodes_delta: isize, pub links_delta: isize, pub path_changed: usize }
#[rustfmt::skip]
pub struct ReorgResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>, pub moved_node_ids: Vec<NodeId>, pub merged_node_ids: Vec<NodeId>, pub same_state: bool, pub snapshot: Option<Arc<TreeSnapshot>>, pub undo: Option<UndoHandle>, pub stats: ReorgStats }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct TreeSnapshot { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>, pub tree_version: u64, pub contract_version: u32, pub snapshot_id: u64 }
pub struct UndoHandle {
    pub(crate) snapshot: Arc<TreeSnapshot>,
    pub(crate) consumed: AtomicBool,
}
impl UndoHandle {
    pub fn snapshot_id(&self) -> u64 {
        self.snapshot.snapshot_id
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct UndoResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>, pub tree_version: u64 }
pub type TreeError = crate::ToolError;
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum Outcome<T> { Ok(T), Err(TreeError) }
pub struct TreeErrorCode;
impl TreeErrorCode {
    pub const EMPTY_TREE: &'static str = "tree.empty_tree";
    pub const NODE_MISSING: &'static str = "tree.node_missing";
    pub const PARENT_MISSING: &'static str = "tree.parent_missing";
    pub const DEPTH_EXCEEDED: &'static str = "tree.depth_exceeded";
    pub const CYCLE_DETECTED: &'static str = "tree.cycle_detected";
    pub const DUPLICATE_NODE_ID: &'static str = "tree.duplicate_node_id";
    pub const DUPLICATE_LINK: &'static str = "tree.duplicate_link";
    pub const DUPLICATE_SIBLING_TITLE: &'static str = "tree.duplicate_sibling_title";
    pub const INVALID_VALUE: &'static str = "tree.invalid_value";
    pub const INVALID_OPTION: &'static str = "tree.invalid_option";
    pub const PLAN_STALE: &'static str = "tree.plan_stale";
    pub const PLAN_INVALID: &'static str = "tree.plan_invalid";
    pub const PATH_MISMATCH: &'static str = "tree.path_mismatch";
    pub const UNDO_EXHAUSTED: &'static str = "tree.undo_exhausted";
    pub const LIMIT_EXCEEDED: &'static str = "tree.limit_exceeded";
}
