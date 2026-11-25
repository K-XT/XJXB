#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentError {
    pub code: &'static str,
    pub field: Option<String>,
    pub detail: Option<String>,
}
impl AgentError {
    pub fn new(code: &'static str, field: Option<&str>) -> Self {
        Self {
            code,
            field: field.map(str::to_owned),
            detail: None,
        }
    }
}
pub const AGENT_EMPTY_GOAL: &str = "agent.empty_goal";
pub const AGENT_INVALID_CONFIG: &str = "agent.invalid_config";
pub const AGENT_PLAN_TOO_LONG: &str = "agent.plan_too_long";
pub const AGENT_STEP_BUDGET_EXHAUSTED: &str = "agent.step_budget_exhausted";
pub const AGENT_BUDGET_EXHAUSTED: &str = "agent.budget_exhausted";
pub const AGENT_TOOL_UNREGISTERED: &str = "agent.tool_unregistered";
pub const AGENT_INVALID_TRANSITION: &str = "agent.invalid_transition";
pub const AGENT_TIMEOUT: &str = "agent.timeout";
pub const AGENT_UPSTREAM_FAILED: &str = "agent.upstream_failed";
pub const AGENT_TRACE_LIMIT: &str = "agent.trace_limit";
