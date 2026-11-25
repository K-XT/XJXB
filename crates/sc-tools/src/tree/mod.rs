//! T-18：树查询、挂接计划/执行、重组与快照撤销。
mod attach;
mod plan;
mod query;
mod reorg;
mod rules;
mod types;
pub use attach::{tree_attach, tree_undo};
pub use plan::tree_plan_attach;
pub use query::tree_query;
pub use reorg::tree_reorg;
pub use rules::*;
pub use types::*;
pub const TREE_CONTRACT_VERSION: u32 = 1;
