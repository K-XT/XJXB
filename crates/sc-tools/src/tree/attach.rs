use super::types::*;
use crate::{ToolError, ToolErrorSource};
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
pub fn tree_attach(view: &View, plan: &AttachPlan, args: &AttachArgs) -> Outcome<AttachResult> {
    if args.tree_version != view.tree_version || plan.tree_version != args.tree_version { return Outcome::Err(err(TreeErrorCode::PLAN_STALE, Some("tree_version"))); }
    if plan.steps.len() != plan.new_nodes.len() || plan.steps.iter().enumerate().any(|(index, step)| step.seq != index as u32) { return Outcome::Err(err(TreeErrorCode::PLAN_INVALID, Some("steps"))); }
    let existing = view.nodes.iter().map(|node| node.node_id.as_str()).collect::<std::collections::BTreeSet<_>>();
    if plan.new_nodes.iter().any(|node| existing.contains(node.node_id.as_str())) { return Outcome::Err(err(TreeErrorCode::DUPLICATE_NODE_ID, Some("new_node_id"))); }
    let snapshot = Arc::new(TreeSnapshot { nodes: view.nodes.clone(), links: view.links.clone(), edges: view.edges.clone(), tree_version: view.tree_version, contract_version: super::TREE_CONTRACT_VERSION, snapshot_id: args.snapshot_id });
    let undo = UndoHandle { snapshot: Arc::clone(&snapshot), consumed: AtomicBool::new(false) };
    let mut nodes = view.nodes.clone(); nodes.extend(plan.new_nodes.clone());
    let mut links = view.links.clone(); let mut added = 0usize;
    for step in &plan.steps {
        if !links.iter().any(|link| link.node_id == step.new_node_id && link.kp_id == step.kp_id) { links.push(KpNodeLink { node_id: step.new_node_id.clone(), kp_id: step.kp_id.clone() }); added += 1; }
    }
    let mut added_node_ids = plan.new_nodes.iter().map(|node| node.node_id.clone()).collect::<Vec<_>>(); added_node_ids.sort();
    let stats = AttachStats { nodes_in: view.nodes.len(), nodes_out: nodes.len(), links_in: view.links.len(), links_out: links.len(), steps_in: plan.steps.len(), nodes_delta: plan.new_nodes.len(), links_delta: added, path_changed: plan.new_nodes.len() };
    Outcome::Ok(AttachResult { nodes, links, edges: view.edges.clone(), added_node_ids, added_link_count: added, snapshot, undo, stats, truncated: false })
}
#[rustfmt::skip]
pub fn tree_undo(handle: &UndoHandle) -> Outcome<UndoResult> {
    if handle.consumed.compare_exchange(false, true, std::sync::atomic::Ordering::SeqCst, std::sync::atomic::Ordering::SeqCst).is_ok() {
        let snapshot = &handle.snapshot;
        Outcome::Ok(UndoResult { nodes: snapshot.nodes.clone(), links: snapshot.links.clone(), edges: snapshot.edges.clone(), tree_version: snapshot.tree_version })
    } else { Outcome::Err(err(TreeErrorCode::UNDO_EXHAUSTED, None)) }
}
