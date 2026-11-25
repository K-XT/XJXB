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
