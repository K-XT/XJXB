//! 职责：无头 Agent 状态机、计划生成与工具循环（端口注入）。
//! 组件：A6 Agent 运行时。
//! 本 crate 不做：不联网、不调模型、不写盘、不持有全局状态。

mod errors;
mod state;
mod types;

pub use errors::*;
pub use state::{transition, AgentEvent, AgentState, TransitionLog};
pub use types::*;
pub const AGENT_CONTRACT_VERSION: u32 = 1;
