//! 职责：无头 Agent 状态机、计划生成与工具循环（端口注入）。
//! 组件：A6 Agent 运行时。
//! 本 crate 不做：不联网、不调模型、不写盘、不持有全局状态。

#![allow(clippy::possible_missing_else)]

pub mod context;
mod errors;
mod plan;
mod runner;
mod state;
mod types;

pub use errors::*;
pub use plan::{plan_digest, validate_plan};
pub use state::{AgentEvent, AgentState, TransitionLog, transition};
pub use types::*;
pub const AGENT_CONTRACT_VERSION: u32 = 1;
