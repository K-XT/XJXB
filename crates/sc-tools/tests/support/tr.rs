use sc_tools::tree::{Edge, KpNodeLink, Node, View};

pub fn node(id: &str, parent: Option<&str>, title: &str, depth: u32, order_key: i64) -> Node {
    let path = match parent {
        Some(parent) => vec![parent.to_owned(), id.to_owned()],
        None => vec![id.to_owned()],
    };
    Node {
        node_id: id.to_owned(),
        parent_id: parent.map(str::to_owned),
        title: title.to_owned(),
        path,
        depth,
        order_key,
    }
}
pub fn view() -> View {
    View {
        tree_version: 1,
        nodes: vec![
            node("root", None, "Root", 0, 0),
            node("child", Some("root"), "Child", 1, 1),
        ],
        links: vec![KpNodeLink {
            node_id: "root".to_owned(),
            kp_id: "kp-root".to_owned(),
        }],
        edges: Vec::<Edge>::new(),
    }
}
pub fn ids(nodes: &[Node]) -> Vec<String> {
    let mut values = nodes
        .iter()
        .map(|node| node.node_id.clone())
        .collect::<Vec<_>>();
    values.sort();
    values
}
pub fn code<T>(outcome: &sc_tools::tree::Outcome<T>) -> Option<&'static str> {
    match outcome {
        sc_tools::tree::Outcome::Err(error) => Some(error.code),
        sc_tools::tree::Outcome::Ok(_) => None,
    }
}
