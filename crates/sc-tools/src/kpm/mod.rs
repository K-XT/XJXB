//! T-17：`kp_match` / `kp_resolve` / `kp_undo` 的公开面与默认口径。
mod matcher;
mod merge;
mod rules;
mod snapshot;
mod types;
pub use matcher::kp_match;
pub use merge::kp_resolve;
pub use snapshot::kp_undo;
pub use types::*;
pub const KP_MATCH_CONTRACT_VERSION: u32 = 1;
pub const DEFAULT_MAX_ALTERNATIVES: u8 = 5;
pub const DEFAULT_SAME_THRESHOLD: u16 = 900;
pub const DEFAULT_RELATED_THRESHOLD: u16 = 600;
