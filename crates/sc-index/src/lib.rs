//! 职责：提供中文分词、术语归一、倒排召回与相似度计算。
//! 组件：A8 检索索引。
//! 本 crate 不做：不持久化索引，倒排结构每次启动重建。

pub mod api;
pub mod inverted;
pub mod normalize;
pub mod rules;
pub mod score;
pub mod tokenize;
