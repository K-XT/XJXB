use crate::errors::{AGENT_PLAN_TOO_LONG, AgentError};
use crate::types::{Plan, PlanDigest, PlanDraft, PlanStep};
#[rustfmt::skip]
pub fn validate_plan(plan_id: &str, goal: &str, draft: PlanDraft, max_steps: u8) -> Result<Plan, AgentError> {
    if draft.steps.is_empty() || draft.steps.len() > usize::from(max_steps) { return Err(AgentError::new(AGENT_PLAN_TOO_LONG, Some("steps"))); }
    let mut steps = Vec::new();
    for (index, item) in draft.steps.into_iter().enumerate() {
        if item.intent.trim().is_empty() || item.intent.chars().count() > 200 { return Err(AgentError::new(AGENT_PLAN_TOO_LONG, Some("intent"))); }
        steps.push(PlanStep { seq: (index + 1) as u8, intent: item.intent, target_tool: item.target_tool, args: item.args });
    }
    Ok(Plan { plan_id: plan_id.to_owned(), goal: goal.to_owned(), steps })
}
pub fn plan_digest(plan: &Plan) -> PlanDigest {
    let mut hash = 0xcbf29ce484222325u64;
    for step in &plan.steps {
        for byte in step.intent.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    PlanDigest(hash)
}
