//! 抽取流水线：解码、预检、DOM、候选、剥离、块生成（骨架期仅 G-0/G-1）。

use crate::api::{
    FailureCode, NullObserver, ParseFailure, ParseObserver, ParseOutcome, ParseRequest,
};

/// 解析 HTML 字节为正文块序列与元数据。
///
/// 骨架期只执行选项校验与空输入闸门；其余输入返回 `NoContent`。
pub fn parse(request: &ParseRequest<'_>) -> ParseOutcome {
    parse_observed(request, &NullObserver)
}

/// 与 `parse` 一致，并把阶段事件发送给观察者。
pub fn parse_observed(request: &ParseRequest<'_>, observer: &dyn ParseObserver) -> ParseOutcome {
    let _ = observer;
    if let Err(field) = request.options.validate() {
        return ParseOutcome::Err(ParseFailure {
            code: FailureCode::InvalidOption,
            detail: Some(field.to_owned()),
            stats: None,
        });
    }
    if request.html_bytes.is_empty() {
        return ParseOutcome::Err(ParseFailure {
            code: FailureCode::EmptyInput,
            detail: None,
            stats: None,
        });
    }
    // TODO(T-09)：接入 decode → precheck → dom → candidate → strip → blocks。
    ParseOutcome::Err(ParseFailure {
        code: FailureCode::NoContent,
        detail: Some("skeleton".to_owned()),
        stats: None,
    })
}
