use super::query::validate_view;
use super::rules;
use super::types::*;
use crate::{ToolError, ToolErrorSource};
use std::collections::{BTreeMap, BTreeSet};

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
pub fn tree_plan_attach(view: &View, args: &PlanAttachArgs) -> Outcome<AttachPlan> {
    if let Err(error) = validate_view(view) { return Outcome::Err(error); }
    if args.tree_version == 0 || args.items.is_empty() || args.items.len() > rules::MAX_ITEMS { return Outcome::Err(err(TreeErrorCode::INVALID_OPTION, Some("args"))); }
    let mut by_id = view.nodes.iter().map(|node| (node.node_id.clone(), node.clone())).collect::<BTreeMap<_, _>>();
    let mut used_ids = by_id.keys().cloned().collect::<BTreeSet<_>>();
    let mut sibling_titles = BTreeSet::new();
    for node in &view.nodes { if let Some(parent) = &node.parent_id { sibling_titles.insert((parent.clone(), node.title.clone())); } }
    let mut steps = Vec::new(); let mut new_nodes = Vec::new();
    for (seq, item) in args.items.iter().enumerate() {
        if item.kp_id.trim().is_empty() || item.new_node_id.trim().is_empty() || item.new_node_id.chars().count() > rules::MAX_NODE_ID_CHARS || item.title.trim().is_empty() || item.title.chars().count() > rules::MAX_TITLE_CHARS { return Outcome::Err(err(TreeErrorCode::INVALID_VALUE, Some("item"))); }
        if !used_ids.insert(item.new_node_id.clone()) { return Outcome::Err(err(TreeErrorCode::DUPLICATE_NODE_ID, Some("new_node_id"))); }
        let (parent_id, path, depth) = match &item.parent_node_id {
            Some(parent) => { let Some(parent_node) = by_id.get(parent) else { return Outcome::Err(err(TreeErrorCode::PARENT_MISSING, Some("parent_node_id"))); }; if parent_node.depth + 1 > rules::MAX_DEPTH { return Outcome::Err(err(TreeErrorCode::DEPTH_EXCEEDED, Some("depth"))); } let mut path = parent_node.path.clone(); path.push(item.new_node_id.clone()); (Some(parent.clone()), path, parent_node.depth + 1) }
            None => { if !args.create_root || !view.nodes.is_empty() { return Outcome::Err(err(TreeErrorCode::PARENT_MISSING, Some("parent_node_id"))); } (None, vec![item.new_node_id.clone()], 1) }
        };
        if parent_id.as_ref().is_some_and(|parent| !sibling_titles.insert((parent.clone(), item.title.clone()))) { return Outcome::Err(err(TreeErrorCode::DUPLICATE_SIBLING_TITLE, Some("title"))); }
        let node = Node { node_id: item.new_node_id.clone(), parent_id: parent_id.clone(), title: item.title.clone(), path: path.clone(), depth, order_key: item.order_key };
        by_id.insert(node.node_id.clone(), node.clone()); new_nodes.push(node);
        steps.push(PlanAction { seq: seq as u32, kp_id: item.kp_id.clone(), parent_node_id: parent_id, new_node_id: item.new_node_id.clone(), title: item.title.clone(), order_key: item.order_key, path, depth });
    }
    new_nodes.sort_by(|a, b| a.depth.cmp(&b.depth).then_with(|| a.order_key.cmp(&b.order_key)).then_with(|| a.node_id.cmp(&b.node_id)));
    let max_depth_after = new_nodes.iter().map(|node| node.depth).max().unwrap_or(0);
    let stats = PlanStats { items_in: args.items.len(), steps_out: steps.len(), new_nodes_out: new_nodes.len(), max_depth_after };
    Outcome::Ok(AttachPlan { plan_id: args.plan_id, tree_version: args.tree_version, steps, new_nodes, stats, truncated: false })
}
