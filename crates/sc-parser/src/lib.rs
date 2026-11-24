//! 职责：提供网页正文抽取与 PDF、DOCX、Markdown、图片预处理能力。
//! 组件：A6 解析层。
//! 本 crate 不做：不调用模型、不访问网络、不写入存储。

#![deny(missing_docs)]
#![forbid(unsafe_code)]

pub mod api;
pub mod api_documents;
pub mod api_image;
#[cfg(feature = "fixture-gen")]
pub mod fixture_gen;
mod internal;
pub mod pipeline;
mod rules;
