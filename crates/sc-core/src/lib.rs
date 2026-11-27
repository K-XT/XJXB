//! 职责：提供知识点与知识树等领域实体、树操作、FSRS 排程与 ID 规则。
//! 组件：A7 领域核心。
//! 本 crate 不做：任何 IO、持久化、网络与模型调用，保持为零依赖叶子。

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod error;
pub mod id;
pub mod knowledge;
pub mod review;
pub(crate) mod text;
pub mod tree;
pub mod ulid;
