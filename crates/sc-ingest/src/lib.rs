//! 职责：提供本地接收服务，接收浏览器插件与系统分享投递的原始内容。
//! 组件：A1 宿主（局部：本地接收）。
//! 本 crate 不做：不解析正文、不调用模型、不直接写业务表。

pub use crate::config::IngestConfig;
pub use crate::handle::{
    Bootstrap, BootstrapError, Credential, IngestServer, IngestStats, bootstrap,
};
pub use crate::state::Payload;
pub use crate::token::SecretToken;

mod config;
mod handle;
mod http;
mod state;
mod token;
