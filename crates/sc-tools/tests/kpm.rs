use sc_core::knowledge::{Difficulty, KpType};
use sc_tools::kp::{KpCandidate, KpSignal};
use sc_tools::kpm::{
    CandidateInput, ExistingKp, KpMatchOutcome, MatchClass, MatchOptions, ResolveOutcome,
    UndoOutcome,
};

fn difficulty() -> Difficulty {
    Difficulty::new(3).unwrap_or_else(|_| panic!("difficulty"))
}
fn candidate(name: &str, quote: &str) -> KpCandidate {
    KpCandidate {
        canonical_name: name.to_owned(),
        aliases: Vec::new(),
        kp_type: KpType::Concept,
        difficulty: difficulty(),
        definition: None,
        quote: quote.to_owned(),
        block_index: 0,
        signals: vec![KpSignal::Heading],
    }
}
fn input(name: &str, id: &str, quote: &str) -> CandidateInput {
    CandidateInput {
        candidate: candidate(name, quote),
        kp_id: Some(id.to_owned()),
        source_id: format!("s-{id}"),
        quote: quote.to_owned(),
    }
}
fn existing(name: &str) -> ExistingKp {
    ExistingKp {
        kp_id: "kp-1".to_owned(),
        canonical_name: name.to_owned(),
        aliases: vec!["别名".to_owned()],
        kp_type: KpType::Concept,
        difficulty: difficulty(),
        definition: "定义".to_owned(),
        source_ids: vec!["s-a".to_owned()],
        tags: Vec::new(),
    }
}

#[test]
fn kpm_match_same_name() {
    let result = sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习")],
        &[existing("机器学习")],
        &MatchOptions::default(),
    );
    match result {
        KpMatchOutcome::Ok(result) => assert_eq!(result.decisions[0].class, MatchClass::Same),
        KpMatchOutcome::Err(_) => panic!("expected ok"),
    }
}

#[test]
fn kpm_match_new_when_empty() {
    let result = sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习")],
        &[],
        &MatchOptions::default(),
    );
    match result {
        KpMatchOutcome::Ok(result) => assert_eq!(result.decisions[0].class, MatchClass::New),
        KpMatchOutcome::Err(_) => panic!("expected ok"),
    }
}

#[test]
fn kpm_match_conflict_marker() {
    let result = sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习 错误 相反")],
        &[existing("机器学习")],
        &MatchOptions::default(),
    );
    match result {
        KpMatchOutcome::Ok(result) => {
            assert_eq!(result.decisions[0].class, MatchClass::Conflicting)
        }
        KpMatchOutcome::Err(_) => panic!("expected ok"),
    }
}

#[test]
fn kpm_resolve_merge_and_undo() {
    let match_result = sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习")],
        &[existing("机器学习")],
        &MatchOptions::default(),
    );
    let decisions = match match_result {
        KpMatchOutcome::Ok(result) => result.decisions,
        KpMatchOutcome::Err(_) => panic!("expected ok"),
    };
    let options = MatchOptions {
        snapshot_id: Some(7),
        ..MatchOptions::default()
    };
    let outcome = sc_tools::kp_resolve(
        &[input("机器学习", "c1", "机器学习")],
        &[existing("机器学习")],
        &[],
        &decisions,
        &options,
    );
    let handle = match outcome {
        ResolveOutcome::Ok(result) => {
            assert_eq!(result.actions.len(), 1);
            assert_eq!(result.snapshot.snapshot_id, 7);
            result.undo
        }
        ResolveOutcome::Err(_) => panic!("expected ok"),
    };
    assert!(matches!(sc_tools::kp_undo(&handle), UndoOutcome::Ok(_)));
    assert!(matches!(sc_tools::kp_undo(&handle), UndoOutcome::Err(_)));
}

#[test]
fn kpm_rt05_batch_merge_three_sources() {
    let inputs = [
        input("机器学习", "k1", "机器学习 又称 ML"),
        input("机器学习", "k2", "机器学习 又称 ML"),
        input("机器学习", "k3", "机器学习 又称 ML"),
    ];
    let matched = sc_tools::kp_match(&inputs, &[], &MatchOptions::default());
    let decisions = match matched {
        KpMatchOutcome::Ok(value) => value.decisions,
        KpMatchOutcome::Err(_) => panic!("match"),
    };
    let options = MatchOptions {
        snapshot_id: Some(11),
        ..MatchOptions::default()
    };
    match sc_tools::kp_resolve(&inputs, &[], &[], &decisions, &options) {
        ResolveOutcome::Ok(result) => {
            assert_eq!(result.actions.len(), 3);
            assert_eq!(result.actions[0].action_kind.as_str(), "create");
            assert_eq!(result.actions[1].action_kind.as_str(), "merge");
            assert_eq!(result.actions[2].action_kind.as_str(), "merge");
            assert_eq!(result.stats.kps_delta, 1);
            assert_eq!(result.stats.sources_delta, 3);
        }
        ResolveOutcome::Err(_) => panic!("resolve"),
    }
}

#[test]
fn kpm_rt06_conflicting_edge() {
    let inputs = [input("机器学习", "k2", "机器学习 错误 相反")];
    let matched = sc_tools::kp_match(&inputs, &[existing("机器学习")], &MatchOptions::default());
    let decisions = match matched {
        KpMatchOutcome::Ok(value) => value.decisions,
        KpMatchOutcome::Err(_) => panic!("match"),
    };
    let options = MatchOptions {
        snapshot_id: Some(12),
        ..MatchOptions::default()
    };
    match sc_tools::kp_resolve(&inputs, &[existing("机器学习")], &[], &decisions, &options) {
        ResolveOutcome::Ok(result) => {
            assert_eq!(result.edges.len(), 1);
            assert_eq!(result.edges[0].edge_type.as_str(), "conflicting");
            assert_ne!(result.edges[0].from_kp, result.edges[0].to_kp);
        }
        ResolveOutcome::Err(_) => panic!("resolve"),
    }
}

#[test]
fn kpm_options_bounds_rejected() {
    let candidates = [input("机器学习", "c1", "机器学习")];
    for options in [
        MatchOptions {
            max_alternatives: 0,
            ..MatchOptions::default()
        },
        MatchOptions {
            max_alternatives: 21,
            ..MatchOptions::default()
        },
        MatchOptions {
            same_threshold: 500,
            related_threshold: 600,
            ..MatchOptions::default()
        },
    ] {
        assert!(matches!(
            sc_tools::kp_match(&candidates, &[], &options),
            KpMatchOutcome::Err(_)
        ));
    }
}
#[test]
fn kpm_empty_candidates_rejected() {
    assert!(matches!(
        sc_tools::kp_match(&[], &[existing("机器学习")], &MatchOptions::default()),
        KpMatchOutcome::Err(_)
    ));
}
#[test]
fn kpm_duplicate_existing_rejected() {
    let existing = [existing("机器学习"), existing("机器学习")];
    assert!(matches!(
        sc_tools::kp_match(
            &[input("机器学习", "c1", "机器学习")],
            &existing,
            &MatchOptions::default()
        ),
        KpMatchOutcome::Err(_)
    ));
}
#[test]
fn kpm_invalid_source_id_rejected() {
    let mut candidate = input("机器学习", "c1", "机器学习");
    candidate.source_id = "   ".to_owned();
    assert!(matches!(
        sc_tools::kp_match(&[candidate], &[], &MatchOptions::default()),
        KpMatchOutcome::Err(_)
    ));
}
#[test]
fn kpm_determinism_100() {
    let candidates = [input("机器学习", "c1", "机器学习")];
    let existing = [existing("机器学习")];
    let first = format!(
        "{:?}",
        sc_tools::kp_match(&candidates, &existing, &MatchOptions::default())
    );
    for _ in 0..100 {
        assert_eq!(
            format!(
                "{:?}",
                sc_tools::kp_match(&candidates, &existing, &MatchOptions::default())
            ),
            first
        );
    }
}
#[test]
fn kpm_concurrency_8() {
    let candidates = [input("机器学习", "c1", "机器学习")];
    let existing = [existing("机器学习")];
    let serial = format!(
        "{:?}",
        sc_tools::kp_match(&candidates, &existing, &MatchOptions::default())
    );
    let mut handles = Vec::new();
    for _ in 0..8 {
        let candidates = candidates.clone();
        let existing = existing.clone();
        handles.push(std::thread::spawn(move || {
            format!(
                "{:?}",
                sc_tools::kp_match(&candidates, &existing, &MatchOptions::default())
            )
        }));
    }
    for handle in handles {
        assert_eq!(handle.join().unwrap_or_else(|_| panic!("thread")), serial);
    }
}

#[test]
fn kpm_match_related_partial() {
    let mut kp = existing("人工智能");
    kp.aliases = vec!["机器学习".to_owned()];
    kp.definition = "机器学习是人工智能的分支".to_owned();
    match sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习")],
        &[kp],
        &MatchOptions::default(),
    ) {
        KpMatchOutcome::Ok(result) => assert_eq!(result.decisions[0].class, MatchClass::Related),
        KpMatchOutcome::Err(_) => panic!("match"),
    }
}
#[test]
fn kpm_match_same_threshold_override() {
    let options = MatchOptions {
        same_threshold: 1000,
        related_threshold: 600,
        ..MatchOptions::default()
    };
    let mut kp = existing("人工智能");
    kp.aliases = vec!["机器学习".to_owned()];
    kp.definition = "机器学习是人工智能的分支".to_owned();
    match sc_tools::kp_match(&[input("机器学习", "c1", "机器学习")], &[kp], &options) {
        KpMatchOutcome::Ok(result) => assert_eq!(result.decisions[0].class, MatchClass::Related),
        KpMatchOutcome::Err(_) => panic!("match"),
    }
}
#[test]
fn kpm_match_alternatives_bounded() {
    let mut second = existing("机器学习");
    second.kp_id = "kp-2".to_owned();
    let options = MatchOptions {
        max_alternatives: 1,
        ..MatchOptions::default()
    };
    match sc_tools::kp_match(
        &[input("机器学习", "c1", "机器学习")],
        &[existing("机器学习"), second],
        &options,
    ) {
        KpMatchOutcome::Ok(result) => assert!(result.alternatives[0].len() <= 1),
        KpMatchOutcome::Err(_) => panic!("match"),
    }
}
#[test]
fn kpm_resolve_merge_disabled_creates() {
    let inputs = [input("机器学习", "k9", "机器学习")];
    let matched = sc_tools::kp_match(&inputs, &[existing("机器学习")], &MatchOptions::default());
    let decisions = match matched {
        KpMatchOutcome::Ok(value) => value.decisions,
        KpMatchOutcome::Err(_) => panic!("match"),
    };
    let options = MatchOptions {
        merge_enabled: false,
        snapshot_id: Some(3),
        ..MatchOptions::default()
    };
    match sc_tools::kp_resolve(&inputs, &[existing("机器学习")], &[], &decisions, &options) {
        ResolveOutcome::Ok(result) => {
            assert_eq!(result.actions[0].action_kind.as_str(), "create");
            assert_eq!(result.stats.kps_delta, 1);
        }
        ResolveOutcome::Err(_) => panic!("resolve"),
    }
}
#[test]
fn kpm_resolve_missing_kp_id() {
    let mut inputs = [input("机器学习", "k9", "机器学习")];
    inputs[0].kp_id = None;
    let matched = sc_tools::kp_match(&inputs, &[], &MatchOptions::default());
    let decisions = match matched {
        KpMatchOutcome::Ok(value) => value.decisions,
        KpMatchOutcome::Err(_) => panic!("match"),
    };
    let options = MatchOptions {
        snapshot_id: Some(4),
        ..MatchOptions::default()
    };
    assert!(matches!(
        sc_tools::kp_resolve(&inputs, &[], &[], &decisions, &options),
        ResolveOutcome::Err(_)
    ));
}
#[test]
fn kpm_match_stats_counts() {
    let existing = [existing("机器学习")];
    let candidates = [
        input("机器学习", "c1", "机器学习"),
        input("量子计算", "c2", "量子计算"),
    ];
    match sc_tools::kp_match(&candidates, &existing, &MatchOptions::default()) {
        KpMatchOutcome::Ok(result) => {
            assert_eq!(result.stats.candidates_in, 2);
            assert_eq!(result.stats.same_out, 1);
            assert_eq!(result.stats.new_out, 1);
        }
        KpMatchOutcome::Err(_) => panic!("match"),
    }
}
