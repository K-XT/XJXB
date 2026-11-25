use crate::errors::AgentError;
use crate::state::AgentState;
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct RuntimeConfig { pub max_steps: u8, pub max_rounds: u8, pub max_observation_chars: u32, pub max_observation_blocks: u16, pub max_trace_bytes: u32, pub reflect_every: u8, pub max_consecutive_failures: u8 }
impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            max_steps: 12,
            max_rounds: 12,
            max_observation_chars: 20_000,
            max_observation_blocks: 200,
            max_trace_bytes: 262_144,
            reflect_every: 3,
            max_consecutive_failures: 2,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunInput<'a> {
    pub run_id: &'a str,
    pub plan_id: &'a str,
    pub goal: &'a str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UserDecision {
    Confirm,
    Reject,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Plan { pub plan_id: String, pub goal: String, pub steps: Vec<PlanStep> }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PlanStep { pub seq: u8, pub intent: String, pub target_tool: Option<String>, pub args: Args }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDraft {
    pub steps: Vec<PlanStepDraft>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStepDraft {
    pub intent: String,
    pub target_tool: Option<String>,
    pub args: Args,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlanDigest(pub u64);
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum ArgValue { Text(String), Int(i64), Bool(bool), Null }
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Args(pub Vec<(String, ArgValue)>);
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ToolCall { pub name: String, pub args: Args, pub idempotency_key: Option<String> }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationStatus {
    Ok,
    Failed,
    Rejected,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct Observation { pub status: ObservationStatus, pub code: Option<String>, pub detail: Option<String>, pub text_chars: usize, pub truncated: bool }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureKind {
    Config,
    PlanTooLong,
    StepBudget,
    Budget,
    ToolUnregistered,
    Transition,
    Timeout,
    Upstream,
    TraceLimit,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReflectReason {
    Cadence,
    ConsecutiveFailures,
    RepeatedCall,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReflectExit {
    Planning,
    Executing,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct ReflectRecord { pub after_step: u8, pub reason: ReflectReason, pub exit: ReflectExit }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct BlockedCall { pub round: u8, pub tool: String, pub args_digest: u64 }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct PendingCall { pub round: u8, pub call: ToolCall }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationReason {
    GoalReached,
    StepBudget,
    RoundBudget,
    BudgetExhausted,
    ToolUnregistered,
    Timeout,
    TraceLimit,
    Cancelled,
    AwaitingUser,
    Failed,
}
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct AgentStep { pub seq: u8, pub round: u8, pub call: ToolCall, pub observation: Observation }
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub struct AgentTrace { pub run_id: String, pub plan_id: String, pub goal: String, pub start: AgentState, pub state: AgentState, pub plan: Option<Plan>, pub steps: Vec<AgentStep>, pub reflections: Vec<ReflectRecord>, pub blocked: Vec<BlockedCall>, pub pending: Option<PendingCall>, pub termination: Option<TerminationReason>, pub transition_log: Vec<crate::state::TransitionLog>, pub bytes_used: u32 }
#[allow(clippy::large_enum_variant)]
#[rustfmt::skip]
#[derive(Debug, Clone, PartialEq, Eq)] pub enum AgentOutcome { Ok(AgentTrace), Err(crate::errors::AgentError) }
#[rustfmt::skip]
pub trait GatewayPort { fn round(&mut self, goal: &str, plan: Option<&Plan>, last: Option<&Observation>) -> Result<GatewayReply, AgentError>; }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GatewayReply {
    Plan(PlanDraft),
    Call(ToolCall, bool),
    Finish,
}
#[rustfmt::skip]
pub trait ToolPort { fn catalog(&self) -> &[ToolMeta]; fn call(&mut self, call: &ToolCall) -> Observation; }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToolMeta {
    pub name: &'static str,
    pub confirm_required: bool,
}
#[rustfmt::skip]
pub trait BudgetPort { fn precheck(&mut self) -> bool; }
#[rustfmt::skip]
pub trait ClockPort { fn expired(&self) -> bool; }
#[rustfmt::skip]
pub trait CancelSignal { fn is_cancelled(&self) -> bool; }
#[rustfmt::skip]
pub struct PortSet<'a> { pub gateway: &'a mut dyn GatewayPort, pub tools: &'a mut dyn ToolPort, pub budget: &'a mut dyn BudgetPort, pub clock: &'a dyn ClockPort, pub cancel: &'a dyn CancelSignal }
#[rustfmt::skip]
pub struct Agent { pub config: RuntimeConfig, pub state: AgentState }
impl Agent {
    pub fn new(config: RuntimeConfig) -> Result<Self, AgentError> {
        if config.max_steps == 0
            || config.max_steps > 12
            || config.max_rounds == 0
            || config.max_rounds > 12
        {
            return Err(AgentError::new(
                crate::errors::AGENT_INVALID_CONFIG,
                Some("config"),
            ));
        }
        Ok(Self {
            config,
            state: AgentState::Planning,
        })
    }
}
pub fn args_digest(args: &Args) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for (key, value) in &args.0 {
        for byte in key.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
        let text = format!("{value:?}");
        for byte in text.bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    }
    hash
}
#[rustfmt::skip]
pub fn trace_digest(trace: &AgentTrace) -> u64 {
    let text = format!("{trace:?}");
    let mut hash = 0xcbf29ce484222325u64;
    for byte in text.bytes() { hash ^= u64::from(byte); hash = hash.wrapping_mul(0x100000001b3); }
    hash
}
