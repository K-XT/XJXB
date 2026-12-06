//! 职责：封装云表读写、本地 redb 缓存与积分账本。
//! 组件：A9 存储访问。
//! 本 crate 不做：不写业务 SQL、不承载业务规则。

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod cache;
pub mod codec;
pub mod crud;
pub mod envelope;
pub mod error;
pub mod ledger;
pub mod local;
pub mod query;
pub mod registry;
