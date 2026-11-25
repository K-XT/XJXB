use sc_agent::{AgentEvent, AgentState, transition};

#[rustfmt::skip] #[test] fn ag_state_plan_ready() { assert_eq!(transition(AgentState::Planning, AgentEvent::PlanReady).ok().map(|log| log.to), Some(AgentState::Executing)); }
#[rustfmt::skip] #[test] fn ag_state_plan_rejected() { assert_eq!(transition(AgentState::Planning, AgentEvent::PlanRejected).ok().map(|log| log.to), Some(AgentState::Failed)); }
#[rustfmt::skip] #[test] fn ag_state_goal_reached() { assert_eq!(transition(AgentState::Executing, AgentEvent::GoalReached).ok().map(|log| log.to), Some(AgentState::Done)); }
#[rustfmt::skip] #[test] fn ag_state_tool_failed() { assert_eq!(transition(AgentState::Executing, AgentEvent::ToolFailed).ok().map(|log| log.to), Some(AgentState::Failed)); }
#[rustfmt::skip] #[test] fn ag_state_reflect_continue() { assert_eq!(transition(AgentState::Executing, AgentEvent::ReflectContinue).ok().map(|log| log.to), Some(AgentState::Reflecting)); }
#[rustfmt::skip] #[test] fn ag_state_reflect_replan() { assert_eq!(transition(AgentState::Reflecting, AgentEvent::ReflectReplan).ok().map(|log| log.to), Some(AgentState::Planning)); }
#[rustfmt::skip] #[test] fn ag_state_confirm_required() { assert_eq!(transition(AgentState::Executing, AgentEvent::ConfirmRequired).ok().map(|log| log.to), Some(AgentState::AwaitingUser)); }
#[rustfmt::skip] #[test] fn ag_state_user_confirmed() { assert_eq!(transition(AgentState::AwaitingUser, AgentEvent::UserConfirmed).ok().map(|log| log.to), Some(AgentState::Executing)); }
#[rustfmt::skip] #[test] fn ag_state_cancel_any() { assert_eq!(transition(AgentState::Executing, AgentEvent::Cancel).ok().map(|log| log.to), Some(AgentState::Cancelled)); }
#[rustfmt::skip] #[test] fn ag_state_terminal_cancel_rejected() { assert!(transition(AgentState::Done, AgentEvent::Cancel).is_err()); }
