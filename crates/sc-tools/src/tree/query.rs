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
pub fn validate_view(view: &View) -> Result<(), TreeError> {
    let mut ids = BTreeSet::new();
    for node in &view.nodes {
        if node.node_id.trim().is_empty() || node.node_id.chars().count() > rules::MAX_NODE_ID_CHARS { return Err(err(TreeErrorCode::INVALID_VALUE, Some("node_id"))); }
        if !ids.insert(node.node_id.as_str()) { return Err(err(TreeErrorCode::DUPLICATE_NODE_ID, Some("node_id"))); }
        if node.title.chars().count() > rules::MAX_TITLE_CHARS { return Err(err(TreeErrorCode::INVALID_VALUE, Some("title"))); }
        if node.depth > rules::MAX_DEPTH { return Err(err(TreeErrorCode::DEPTH_EXCEEDED, Some("depth"))); }
        if node.parent_id.as_ref().is_some_and(|parent| !ids.contains(parent.as_str()) && !view.nodes.iter().any(|value| value.node_id == *parent)) { return Err(err(TreeErrorCode::PARENT_MISSING, Some("parent_id"))); }
    }
    for link in &view.links {
        if !ids.contains(link.node_id.as_str()) { return Err(err(TreeErrorCode::NODE_MISSING, Some("node_id"))); }
        if link.kp_id.trim().is_empty() || link.kp_id.chars().count() > rules::MAX_NODE_ID_CHARS { return Err(err(TreeErrorCode::INVALID_VALUE, Some("kp_id"))); }
    }
    for edge in &view.edges {
        if !ids.contains(edge.from_node.as_str()) || !ids.contains(edge.to_node.as_str()) { return Err(err(TreeErrorCode::NODE_MISSING, Some("edge"))); }
        if edge.from_node == edge.to_node { return Err(err(TreeErrorCode::CYCLE_DETECTED, Some("edge"))); }
    }
    Ok(())
}
fn ordered(mut nodes: Vec<Node>) -> Vec<Node> {
    nodes.sort_by(|a, b| {
        a.depth
            .cmp(&b.depth)
            .then_with(|| a.order_key.cmp(&b.order_key))
            .then_with(|| a.node_id.cmp(&b.node_id))
    });
    nodes
}
fn links_for(view: &View, ids: &BTreeSet<&str>) -> Vec<KpNodeLink> {
    let mut links = view
        .links
        .iter()
        .filter(|link| ids.contains(link.node_id.as_str()))
        .cloned()
        .collect::<Vec<_>>();
    links.sort_by(|a, b| {
        a.node_id
            .cmp(&b.node_id)
            .then_with(|| a.kp_id.cmp(&b.kp_id))
    });
    links
}
#[rustfmt::skip]
pub fn tree_query(view: &View, query: &TreeQuery) -> Outcome<QueryResult> {
    if let Err(error) = validate_view(view) { return Outcome::Err(error); }
    if query.max_depth > rules::MAX_DEPTH || query.max_nodes == 0 || query.max_nodes > rules::MAX_QUERY_NODES { return Outcome::Err(err(TreeErrorCode::INVALID_OPTION, Some("query"))); }
    let by_id = view.nodes.iter().map(|node| (node.node_id.clone(), node.clone())).collect::<BTreeMap<_, _>>();
    let (selected, truncated) = match query.kind {
        QueryKind::Full => {
            let mut nodes = ordered(view.nodes.clone());
            let truncated = nodes.len() > query.max_nodes; nodes.truncate(query.max_nodes); (nodes, truncated)
        }
        QueryKind::Subtree => {
            let Some(root_id) = &query.node_id else { return Outcome::Err(err(TreeErrorCode::INVALID_VALUE, Some("node_id"))); };
            if !by_id.contains_key(root_id) { return Outcome::Err(err(TreeErrorCode::NODE_MISSING, Some("node_id"))); }
            let mut selected = Vec::new(); let mut frontier = vec![(root_id.clone(), 0u32)]; let mut seen = BTreeSet::new();
            while let Some((id, level)) = frontier.pop() {
                if level > query.max_depth || !seen.insert(id.clone()) { continue; }
                if let Some(node) = by_id.get(&id) { selected.push(node.clone()); }
                for child in view.nodes.iter().filter(|node| node.parent_id.as_deref() == Some(id.as_str())) { frontier.push((child.node_id.clone(), level + 1)); }
            }
            let nodes = ordered(selected); let truncated = nodes.len() > query.max_nodes; let mut nodes = nodes; nodes.truncate(query.max_nodes); (nodes, truncated)
        }
        QueryKind::Path => {
            let Some(id) = &query.node_id else { return Outcome::Err(err(TreeErrorCode::INVALID_VALUE, Some("node_id"))); };
            let Some(start) = by_id.get(id) else { return Outcome::Err(err(TreeErrorCode::NODE_MISSING, Some("node_id"))); };
            let mut nodes = vec![start.clone()]; let mut current = start; let mut steps = 0u32;
            while let Some(parent) = &current.parent_id {
                steps += 1; if steps > rules::MAX_DEPTH { return Outcome::Err(err(TreeErrorCode::DEPTH_EXCEEDED, Some("depth"))); }
                let Some(node) = by_id.get(parent) else { return Outcome::Err(err(TreeErrorCode::PARENT_MISSING, Some("parent_id"))); };
                nodes.push(node.clone()); current = node;
            }
            nodes.reverse(); (nodes, false)
        }
    };
    let ids = selected.iter().map(|node| node.node_id.as_str()).collect::<BTreeSet<_>>();
    let links = links_for(view, &ids);
    let stats = QueryStats { nodes_in: view.nodes.len(), nodes_out: selected.len(), links_out: links.len() };
    Outcome::Ok(QueryResult { nodes: selected, links, kind: query.kind, truncated, stats })
}
