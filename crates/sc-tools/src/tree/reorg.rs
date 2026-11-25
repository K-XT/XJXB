use super::query::validate_view;
use super::rules;
use super::types::*;
use crate::{ToolError, ToolErrorSource};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

fn err(code: &'static str, field: Option<&str>) -> TreeError {
    ToolError {
        code,
        source: ToolErrorSource::Tool,
        detail: None,
        field: field.map(str::to_owned),
        limit: None,
    }
}
#[rustfmt::skip]
fn recompute(nodes: &mut [Node]) {
    let parents = nodes.iter().map(|node| (node.node_id.clone(), node.parent_id.clone())).collect::<BTreeMap<_, _>>();
    for node in nodes.iter_mut() { let mut path = vec![node.node_id.clone()]; let mut current = node.parent_id.clone(); let mut depth = 0u32; while let Some(parent) = current { if depth >= rules::MAX_DEPTH { break; } depth += 1; path.push(parent.clone()); current = parents.get(&parent).cloned().flatten(); } path.reverse(); node.path = path; node.depth = depth; }
}
#[rustfmt::skip]
pub fn tree_reorg(view: &View, args: &ReorgArgs) -> Outcome<ReorgResult> {
    if let Err(error) = validate_view(view) { return Outcome::Err(error); }
    if args.tree_version != view.tree_version { return Outcome::Err(err(TreeErrorCode::PLAN_STALE, Some("tree_version"))); }
    if args.ops.is_empty() || args.ops.len() > rules::MAX_OPS { return Outcome::Err(err(TreeErrorCode::INVALID_OPTION, Some("ops"))); }
    let mut nodes = view.nodes.clone(); let mut links = view.links.clone();
    let mut moved = Vec::new(); let mut merged = Vec::new(); let mut changed = false;
    for op in &args.ops {
        match op {
            ReorgOp::Move { node_id, new_parent_id, order_key } => {
                let Some(index) = nodes.iter().position(|node| node.node_id == *node_id) else { return Outcome::Err(err(TreeErrorCode::NODE_MISSING, Some("node_id"))); };
                if let Some(parent) = new_parent_id {
                    if !nodes.iter().any(|node| node.node_id == *parent) { return Outcome::Err(err(TreeErrorCode::PARENT_MISSING, Some("new_parent_id"))); }
                    if parent == node_id { return Outcome::Err(err(TreeErrorCode::CYCLE_DETECTED, Some("new_parent_id"))); }
                }
                let same_parent = nodes[index].parent_id == *new_parent_id;
                let same_order = order_key.is_none_or(|value| nodes[index].order_key == value);
                if !(same_parent && same_order) {
                    nodes[index].parent_id = new_parent_id.clone();
                    if let Some(value) = order_key { nodes[index].order_key = *value; }
                    moved.push(node_id.clone());
                    changed = true;
                }
            }
            ReorgOp::Merge { source_node_id, target_node_id } => {
                if source_node_id == target_node_id { return Outcome::Err(err(TreeErrorCode::INVALID_OPTION, Some("merge"))); }
                if !nodes.iter().any(|node| node.node_id == *source_node_id) || !nodes.iter().any(|node| node.node_id == *target_node_id) { return Outcome::Err(err(TreeErrorCode::NODE_MISSING, Some("merge"))); }
                for link in &mut links { if link.node_id == *source_node_id { link.node_id = target_node_id.clone(); } }
                links.sort_by(|a, b| a.node_id.cmp(&b.node_id).then_with(|| a.kp_id.cmp(&b.kp_id))); links.dedup();
                merged.push(source_node_id.clone()); changed = true;
            }
        }
    }
    recompute(&mut nodes);
    if nodes.iter().any(|node| node.depth > rules::MAX_DEPTH) { return Outcome::Err(err(TreeErrorCode::DEPTH_EXCEEDED, Some("depth"))); }
    moved.sort(); merged.sort();
    let original = view.nodes.iter().map(|node| (node.node_id.clone(), (node.path.clone(), node.depth))).collect::<BTreeMap<_, _>>();
    let path_changed = nodes.iter().filter(|node| original.get(&node.node_id).is_none_or(|(path, depth)| *depth != node.depth || *path != node.path)).count();
    let stats = ReorgStats { ops_in: args.ops.len(), nodes_delta: 0, links_delta: links.len() as isize - view.links.len() as isize, path_changed };
    if !changed { return Outcome::Ok(ReorgResult { nodes, links, edges: view.edges.clone(), moved_node_ids: moved, merged_node_ids: merged, same_state: true, snapshot: None, undo: None, stats }); }
    let snapshot = Arc::new(TreeSnapshot { nodes: view.nodes.clone(), links: view.links.clone(), edges: view.edges.clone(), tree_version: view.tree_version, contract_version: super::TREE_CONTRACT_VERSION, snapshot_id: args.snapshot_id });
    let undo = UndoHandle { snapshot: Arc::clone(&snapshot), consumed: AtomicBool::new(false) };
    Outcome::Ok(ReorgResult { nodes, links, edges: view.edges.clone(), moved_node_ids: moved, merged_node_ids: merged, same_state: false, snapshot: Some(snapshot), undo: Some(undo), stats })
}
