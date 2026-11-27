use crate::errors::{AGENT_INVALID_TRANSITION, AgentError};
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum AgentState { Planning, Executing, Reflecting, AwaitingUser, Done, Failed, Cancelled }
impl AgentState {
    pub fn is_terminal(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Cancelled)
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Planning => "planning",
            Self::Executing => "executing",
            Self::Reflecting => "reflecting",
            Self::AwaitingUser => "awaiting_user",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
        }
    }
}
#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum AgentEvent { Start, PlanReady, PlanRejected, GoalReached, ToolFailed, ReflectContinue, ReflectReplan, ConfirmRequired, UserConfirmed, UserRejected, Cancel }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitionLog {
    pub from: AgentState,
    pub event: AgentEvent,
    pub to: AgentState,
}
#[rustfmt::skip]
pub fn transition(from: AgentState, event: AgentEvent) -> Result<TransitionLog, AgentError> {
    let to = match (from, event) {
        (AgentState::Planning, AgentEvent::Start | AgentEvent::PlanReady) => AgentState::Executing,
        (AgentState::Planning, AgentEvent::PlanRejected) => AgentState::Failed,
        (AgentState::Executing, AgentEvent::GoalReached) => AgentState::Done,
        (AgentState::Executing, AgentEvent::ToolFailed) => AgentState::Failed,
        (AgentState::Executing, AgentEvent::ReflectContinue | AgentEvent::ReflectReplan | AgentEvent::ConfirmRequired) => if event == AgentEvent::ConfirmRequired { AgentState::AwaitingUser } else { AgentState::Reflecting },
        (AgentState::Reflecting, AgentEvent::ReflectContinue | AgentEvent::ReflectReplan) => if event == AgentEvent::ReflectReplan { AgentState::Planning } else { AgentState::Executing },
        (AgentState::AwaitingUser, AgentEvent::UserConfirmed) => AgentState::Executing,
        (AgentState::AwaitingUser, AgentEvent::UserRejected) => AgentState::Cancelled,
        (AgentState::Planning, AgentEvent::GoalReached) => AgentState::Done,
        (AgentState::Planning, AgentEvent::ConfirmRequired) => AgentState::AwaitingUser,
        (AgentState::Planning, AgentEvent::ToolFailed) => AgentState::Failed,
        (AgentState::Executing, AgentEvent::PlanReady) => AgentState::Executing,
        (AgentState::Reflecting, AgentEvent::ToolFailed) => AgentState::Failed,
        (AgentState::Reflecting, AgentEvent::GoalReached) => AgentState::Done,
        (_, AgentEvent::Cancel) if !from.is_terminal() => AgentState::Cancelled,
        _ => return Err(AgentError::new(AGENT_INVALID_TRANSITION, Some("state"))),
    };
    Ok(TransitionLog { from, event, to })
}
