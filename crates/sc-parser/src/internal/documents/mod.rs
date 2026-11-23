#![allow(dead_code)]
//! 文档分支编排：分派失败集中、统计装配、置信度阈值（骨架期）。

pub(crate) mod confidence;
pub(crate) mod docx;
pub(crate) mod emit;
pub(crate) mod markdown;
pub(crate) mod metadata;
pub(crate) mod pdf;
pub(crate) mod zip;

#[allow(unused_imports)]
pub(crate) use emit::BlockDraft;

use crate::api::{FailureCode, ParseFailure, ParseOptions, ParseOutcome};
use crate::internal::format::{Dispatch, FormatDecision};

/// 文档分支入口：失败时只返回 `ParseFailure`，不构造部分正文。
pub(crate) fn parse_document(
    bytes: &[u8],
    dispatch: Dispatch,
    options: &ParseOptions,
    content_type: Option<&str>,
    url: Option<&str>,
) -> ParseOutcome {
    let _ = (options, content_type, url);
    match dispatch.decision {
        FormatDecision::Empty => fail(FailureCode::EmptyInput, None),
        FormatDecision::Unknown => {
            if std::str::from_utf8(bytes).is_err() {
                fail(FailureCode::InvalidEncoding, None)
            } else {
                fail(FailureCode::NoContent, Some("unsupported_format"))
            }
        }
        FormatDecision::Pdf => pdf::parse(bytes, options, options.format_hint.as_deref()),
        FormatDecision::Docx => docx::parse(bytes, options, options.format_hint.as_deref()),
        FormatDecision::Markdown => match std::str::from_utf8(bytes) {
            Ok(source) => markdown::parse(source, options, options.format_hint.as_deref()),
            Err(_) => fail(FailureCode::InvalidEncoding, None),
        },
        FormatDecision::Html => fail(FailureCode::NoContent, Some("internal_dispatch")),
    }
}

/// 统一失败构造：细节走 32 字符截断。
pub(crate) fn fail(code: FailureCode, detail: Option<&str>) -> ParseOutcome {
    ParseOutcome::Err(ParseFailure::new(code, detail))
}
