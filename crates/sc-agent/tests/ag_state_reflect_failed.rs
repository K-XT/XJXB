use sc_agent::{AGENT_INVALID_TRANSITION, AgentEvent, AgentState, transition};

#[rustfmt::skip] #[test] fn ag_state_reflect_tool_failed() { assert_eq!(transition(AgentState::Reflecting, AgentEvent::ToolFailed).ok().map(|log| log.to), Some(AgentState::Failed)); }
#[rustfmt::skip] #[test] fn ag_state_reflect_goal_reached() { assert_eq!(transition(AgentState::Reflecting, AgentEvent::GoalReached).ok().map(|log| log.to), Some(AgentState::Done)); }
#[rustfmt::skip] #[test] fn ag_state_planning_goal_reached() { assert_eq!(transition(AgentState::Planning, AgentEvent::GoalReached).ok().map(|log| log.to), Some(AgentState::Done)); }
#[rustfmt::skip] #[test] fn ag_state_planning_confirm_required() { assert_eq!(transition(AgentState::Planning, AgentEvent::ConfirmRequired).ok().map(|log| log.to), Some(AgentState::AwaitingUser)); }
#[rustfmt::skip] #[test] fn ag_state_planning_tool_failed() { assert_eq!(transition(AgentState::Planning, AgentEvent::ToolFailed).ok().map(|log| log.to), Some(AgentState::Failed)); }
#[rustfmt::skip] #[test] fn ag_state_executing_plan_ready() { assert_eq!(transition(AgentState::Executing, AgentEvent::PlanReady).ok().map(|log| log.to), Some(AgentState::Executing)); }
#[rustfmt::skip] #[test] fn ag_state_illegal_edges_kept() { for (from, event) in [(AgentState::AwaitingUser, AgentEvent::GoalReached), (AgentState::Done, AgentEvent::ToolFailed)] { let error = transition(from, event).expect_err("illegal edge must stay rejected"); assert_eq!(error.code, AGENT_INVALID_TRANSITION); assert_eq!(error.field.as_deref(), Some("state")); } }
