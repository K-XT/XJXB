//! SC-A12：release 下的 p95 与 1 万节点结构校验（全部标记为忽略，需显式 `--ignored`）。

use std::time::Instant;

use sc_core::id::{KpId, NodeId, SourceId};
use sc_core::knowledge::{Difficulty, Kp, KpInput, KpType, SourceQuoteInput};
use sc_core::tree::{KnowledgeTree, MAX_TREE_NODES, NodeInput};

const SINGLE_KP_BUDGET_MS: u128 = 1;
const TREE_10K_BUDGET_MS: u128 = 50;
const SINGLE_KP_RUNS: usize = 1_000;

fn node_id(value: u64) -> NodeId {
    NodeId::from_parts(value, [0u8; 10]).expect("node id")
}

#[test]
#[ignore]
fn perf_single_kp_p95() {
    let sources = vec![SourceQuoteInput {
        source_id: SourceId::from_parts(2, [0u8; 10]).expect("source id"),
        quote: "第一章：增长假设",
    }];
    let aliases = ["GROWTH"];
    let candidate = KpInput {
        id: KpId::from_parts(1, [0u8; 10]).expect("kp id"),
        canonical_name: "增长黑客",
        definition: "以数据驱动快速验证增长假设的方法体系",
        kp_type: KpType::Method,
        difficulty: Difficulty::new(3).expect("difficulty"),
        aliases: &aliases,
        tags: &["ai"],
        sources: &sources,
        created_at_ms: 1_731_000_000_000,
        updated_at_ms: 1_731_000_060_000,
        version: 0,
    };

    let mut samples = Vec::with_capacity(SINGLE_KP_RUNS);
    for _ in 0..SINGLE_KP_RUNS {
        let started = Instant::now();
        assert!(Kp::validate(&candidate).is_ok());
        samples.push(started.elapsed().as_micros());
    }
    samples.sort_unstable();
    let p95_index = (samples.len() * 95) / 100;
    let p95_ms = samples[p95_index] / 1_000;
    println!(
        "p95_ms={p95_ms} budget_ms={SINGLE_KP_BUDGET_MS} samples={}",
        samples.len()
    );
    assert!(p95_ms <= SINGLE_KP_BUDGET_MS);
}

#[test]
#[ignore]
fn perf_tree_10k() {
    let count = MAX_TREE_NODES;
    let ids: Vec<NodeId> = (1..=count as u64).map(node_id).collect();
    let paths: Vec<[NodeId; 1]> = ids.iter().map(|value| [*value]).collect();
    let titles: Vec<String> = (0..count).map(|index| format!("根{index}")).collect();
    let inputs: Vec<NodeInput<'_>> = ids
        .iter()
        .enumerate()
        .map(|(index, value)| NodeInput {
            id: *value,
            parent_id: None,
            title: &titles[index],
            path: &paths[index],
            depth: 1,
            order_key: 0,
            declared_root: true,
        })
        .collect();

    let started = Instant::now();
    let result = KnowledgeTree::try_new(&inputs);
    let elapsed_ms = started.elapsed().as_millis();
    println!(
        "tree_10k_ms={elapsed_ms} budget_ms={TREE_10K_BUDGET_MS} nodes={count} ok={}",
        result.is_ok()
    );
    assert!(elapsed_ms <= TREE_10K_BUDGET_MS);
    assert!(
        result.is_ok(),
        "树构建必须成功，实际错误：{:?}",
        result.err()
    );
}

#[test]
#[ignore]
fn perf_report_lines() {
    assert_eq!(SINGLE_KP_BUDGET_MS, 1);
    assert_eq!(TREE_10K_BUDGET_MS, 50);
    println!("budget_ms={SINGLE_KP_BUDGET_MS} tree_budget_ms={TREE_10K_BUDGET_MS}");
}
