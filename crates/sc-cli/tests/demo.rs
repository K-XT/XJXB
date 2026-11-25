//! 第一版 CLI 纵向切片：parse → kp_extract → index → kp_match → tree。
//! 运行：cargo test -p sc-cli --test demo -- --nocapture

use std::path::PathBuf;

use sc_index::api::{Index, IndexDoc, Query};
use sc_parser::api::{ParseOptions, ParseOutcome, ParseRequest};
use sc_tools::kpm::{CandidateInput, ExistingKp, KpMatchOutcome, MatchOptions};
use sc_tools::tree::{
    AttachItem, Node, Outcome, PlanAttachArgs, TreeQuery, View, tree_plan_attach, tree_query,
};
use sc_tools::{KpExtractOptions, KpExtractOutcome, kp_extract};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
}

fn tree_view() -> View {
    let text = std::fs::read_to_string(root().join("fixtures/framework/framework.txt"))
        .unwrap_or_else(|_| panic!("framework.txt"));
    let mut nodes = Vec::new();
    for line in text.lines() {
        if !line.starts_with("node=") {
            continue;
        }
        let mut fields = std::collections::BTreeMap::new();
        for part in line.split(' ') {
            if let Some((key, value)) = part.split_once('=') {
                fields.insert(key, value);
            }
        }
        let depth = fields
            .get("depth")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let order_key = fields
            .get("order")
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);
        let parent = fields
            .get("parent")
            .filter(|v| **v != "none")
            .map(|v| (*v).to_owned());
        let path = fields
            .get("path")
            .map(|v| v.split('>').map(str::to_owned).collect())
            .unwrap_or_default();
        nodes.push(Node {
            node_id: fields.get("node").unwrap_or(&"").to_string(),
            parent_id: parent,
            title: fields.get("title").unwrap_or(&"").to_string(),
            path,
            depth,
            order_key,
        });
    }
    View {
        tree_version: 1,
        nodes,
        links: Vec::new(),
        edges: Vec::new(),
    }
}

#[test]
fn demo_first_slice() {
    let bytes = std::fs::read(root().join("fixtures/web/tech_blog.html"))
        .unwrap_or_else(|_| panic!("fixture"));
    let request = ParseRequest {
        html_bytes: &bytes,
        url: Some("https://demo.local/tech"),
        content_type: None,
        options: ParseOptions::default(),
    };
    let document = match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => panic!("parse {}", failure.code),
    };
    println!(
        "stage1 parse: blocks={} chars={} title={}",
        document.blocks.len(),
        document.text.chars().count(),
        document.metadata.title
    );

    let extracted = match kp_extract(&document, &KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => result,
        KpExtractOutcome::Err(error) => panic!("kp_extract {}", error.code),
    };
    println!(
        "stage2 kp_extract: candidates={} types={:?}",
        extracted.candidates.len(),
        extracted
            .candidates
            .iter()
            .map(|c| c.kp_type)
            .collect::<Vec<_>>()
    );

    let terms = extracted
        .candidates
        .iter()
        .map(|candidate| candidate.canonical_name.as_str())
        .collect::<Vec<_>>();
    let index = Index::build(&[IndexDoc::new("doc-1", &document.text, &terms)])
        .unwrap_or_else(|error| panic!("index {}", error.code.as_str()));
    let query_text = extracted
        .candidates
        .first()
        .map(|c| c.canonical_name.as_str())
        .unwrap_or(document.metadata.title.as_str());
    let hits = index
        .query(&Query::new(query_text, 5))
        .unwrap_or_else(|error| panic!("query {}", error.code.as_str()));
    println!(
        "stage3 index: terms={} query={} hits={}",
        index.terms_indexed(),
        query_text,
        hits.hits.len()
    );

    let candidates = extracted
        .candidates
        .iter()
        .cloned()
        .map(|candidate| CandidateInput {
            candidate,
            kp_id: Some("kp-demo-1".to_owned()),
            source_id: "s1".to_owned(),
            quote: "demo".to_owned(),
        })
        .collect::<Vec<_>>();
    let existing: Vec<ExistingKp> = Vec::new();
    match sc_tools::kp_match(&candidates, &existing, &MatchOptions::default()) {
        KpMatchOutcome::Ok(matched) => println!(
            "stage4 match: decisions={} new={} alternatives={}",
            matched.decisions.len(),
            matched.stats.new_out,
            matched.stats.alternatives_out
        ),
        KpMatchOutcome::Err(error) => panic!("kp_match {}", error.code),
    }

    let view = tree_view();
    let queried = match tree_query(&view, &TreeQuery::default()) {
        Outcome::Ok(result) => result,
        Outcome::Err(error) => panic!("tree {}", error.code),
    };
    println!(
        "stage5 tree: nodes={} roots={} depth={}",
        queried.nodes.len(),
        queried
            .nodes
            .iter()
            .filter(|n| n.parent_id.is_none())
            .count(),
        queried.nodes.iter().map(|n| n.depth).max().unwrap_or(0)
    );
    assert_eq!(queried.nodes.len(), 51);

    let attach = match tree_plan_attach(
        &view,
        &PlanAttachArgs {
            tree_version: view.tree_version,
            plan_id: 1,
            items: vec![AttachItem {
                kp_id: "kp-demo-1".to_owned(),
                parent_node_id: Some("fw-io-01-01".to_owned()),
                new_node_id: "fw-io-01-01-01".to_owned(),
                title: "增长实验".to_owned(),
                order_key: 40,
            }],
            create_root: false,
        },
    ) {
        Outcome::Ok(plan) => plan,
        Outcome::Err(error) => panic!("tree_plan_attach {}", error.code),
    };
    println!(
        "stage6 attach: steps={} new_nodes={} max_depth={} path={}",
        attach.stats.steps_out,
        attach.stats.new_nodes_out,
        attach.stats.max_depth_after,
        attach.steps[0].path.join(">")
    );
    assert_eq!(attach.steps[0].depth, 4);
    assert_eq!(attach.new_nodes.len(), 1);
    assert_eq!(attach.steps[0].kp_id, "kp-demo-1");
}
