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

fn fixture(name: &str) -> String {
    let root =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/tree/rt07");
    std::fs::read_to_string(root.join(name)).unwrap_or_else(|_| panic!("fixture {name}"))
}
fn fields(line: &str) -> std::collections::BTreeMap<&str, &str> {
    let mut values = std::collections::BTreeMap::new();
    for part in line.split(' ') {
        if let Some((key, value)) = part.split_once('=') {
            values.insert(key, value);
        }
    }
    values
}
pub fn rt07_view() -> View {
    let mut nodes = Vec::new();
    for line in fixture("tree.txt")
        .lines()
        .filter(|line| line.starts_with("node="))
    {
        let f = fields(line);
        nodes.push(Node {
            node_id: f["node"].to_owned(),
            parent_id: f
                .get("parent")
                .filter(|value| **value != "none")
                .map(|value| (*value).to_owned()),
            title: f["title"].to_owned(),
            path: f["path"].split('>').map(str::to_owned).collect(),
            depth: f["depth"].parse().unwrap_or_else(|_| panic!("depth")),
            order_key: f["order"].parse().unwrap_or_else(|_| panic!("order")),
        });
    }
    View {
        tree_version: 1,
        nodes,
        links: Vec::new(),
        edges: Vec::new(),
    }
}
pub fn rt07_items() -> Vec<sc_tools::tree::AttachItem> {
    fixture("attach.txt")
        .lines()
        .filter(|line| line.starts_with("item="))
        .map(|line| {
            let f = fields(line);
            sc_tools::tree::AttachItem {
                kp_id: f["item"].to_owned(),
                parent_node_id: Some(f["parent"].to_owned()),
                new_node_id: f["new"].to_owned(),
                title: f["title"].to_owned(),
                order_key: f["order"].parse().unwrap_or_else(|_| panic!("order")),
            }
        })
        .collect()
}
