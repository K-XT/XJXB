use sc_agent::{Args, PlanDraft, PlanStepDraft, plan_digest, validate_plan};

fn draft(intents: &[&str]) -> PlanDraft {
    PlanDraft {
        steps: intents
            .iter()
            .map(|intent| PlanStepDraft {
                intent: (*intent).to_owned(),
                target_tool: Some("echo".to_owned()),
                args: Args::default(),
            })
            .collect(),
    }
}
#[rustfmt::skip] #[test] fn ag_plan_empty_rejected() { assert!(validate_plan("p", "g", draft(&[]), 12).is_err()); }
#[rustfmt::skip] #[test] fn ag_plan_too_long_rejected() { assert!(validate_plan("p", "g", draft(&["a", "b", "c"]), 2).is_err()); }
#[rustfmt::skip] #[test] fn ag_plan_seq_contiguous() { let plan = validate_plan("p", "g", draft(&["a", "b"]), 12).unwrap_or_else(|_| panic!("plan")); assert_eq!(plan.steps.iter().map(|s| s.seq).collect::<Vec<_>>(), vec![1, 2]); }
#[rustfmt::skip] #[test] fn ag_plan_intent_limit() { let long = "x".repeat(201); assert!(validate_plan("p", "g", draft(&[long.as_str()]), 12).is_err()); }
#[rustfmt::skip] #[test] fn ag_plan_goal_echo() { let plan = validate_plan("p", "goal", draft(&["a"]), 12).unwrap_or_else(|_| panic!("plan")); assert_eq!(plan.goal, "goal"); assert_eq!(plan.plan_id, "p"); }
#[rustfmt::skip] #[test] fn ag_plan_digest_stable() { let a = validate_plan("p", "g", draft(&["a"]), 12).unwrap_or_else(|_| panic!("plan")); let b = validate_plan("p", "g", draft(&["a"]), 12).unwrap_or_else(|_| panic!("plan")); assert_eq!(plan_digest(&a), plan_digest(&b)); }
