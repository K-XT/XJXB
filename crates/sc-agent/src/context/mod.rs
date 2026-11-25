//! T-21：上下文五分区预算、确定性压缩与 UTF-8 安全截断。
mod assemble;
mod budget;
mod compress;
mod rules;
mod types;

pub use assemble::assemble;
pub use compress::{compress, plan_compression};
pub use rules::*;
pub use types::*;

#[rustfmt::skip]
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Partition { System, TaskBrief, ToolObservation, Retrieval, OutputReserve }
impl Partition {
    pub const ALL: [Self; 5] = [
        Self::System,
        Self::TaskBrief,
        Self::ToolObservation,
        Self::Retrieval,
        Self::OutputReserve,
    ];
    pub const COMPRESS_ORDER: [Self; 3] = [Self::ToolObservation, Self::Retrieval, Self::TaskBrief];
    pub fn index(self) -> usize {
        match self {
            Self::System => 0,
            Self::TaskBrief => 1,
            Self::ToolObservation => 2,
            Self::Retrieval => 3,
            Self::OutputReserve => 4,
        }
    }
    pub fn ratio(self) -> u64 {
        [8, 8, 55, 25, 4][self.index()]
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::TaskBrief => "task_brief",
            Self::ToolObservation => "tool_observation",
            Self::Retrieval => "retrieval",
            Self::OutputReserve => "output_reserve",
        }
    }
}
