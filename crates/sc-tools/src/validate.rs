use crate::contract::{
    ImageUnderstandArgs, ObservationLimits, SourceIngestArgs, SourceParseArgs, ToolError,
    ToolErrorSource,
};
use crate::rules::{
    CONTENT_TYPE_MAX_CHARS, DECLARED_MIME_MAX_CHARS, FILE_NAME_MAX_CHARS, FORMAT_HINT_MAX_CHARS,
    LIMITS_MAX_BLOCKS, LIMITS_MAX_CHARS, LOCALE_HINT_MAX_CHARS, MAX_SOURCE_PAYLOAD_BYTES,
    PARAM_CODE_IMAGE, PARAM_CODE_PARSE, SOURCE_URL_MAX_CHARS, URL_MAX_CHARS,
};
const TEXT_PREFIXES: [&[u8]; 5] = [b"data:", b"base64:", b"http://", b"https://", b"file://"];
fn param_error(code: &'static str, field: &str, limit: Option<u64>) -> ToolError {
    ToolError {
        code,
        source: ToolErrorSource::Tool,
        detail: None,
        field: Some(field.to_owned()),
        limit,
    }
}
fn check_opt(
    value: Option<&str>,
    max: usize,
    code: &'static str,
    field: &str,
) -> Result<(), ToolError> {
    match value {
        Some(text) if text.chars().count() > max => Err(param_error(code, field, Some(max as u64))),
        _ => Ok(()),
    }
}
fn check_url(value: Option<&str>) -> Result<(), ToolError> {
    if let Some(url) = value {
        if url.chars().any(char::is_control) {
            return Err(param_error(PARAM_CODE_PARSE, "url", None));
        }
        if url.chars().count() > URL_MAX_CHARS {
            return Err(param_error(
                PARAM_CODE_PARSE,
                "url",
                Some(URL_MAX_CHARS as u64),
            ));
        }
    }
    Ok(())
}
pub fn validate_limits(limits: &ObservationLimits) -> Result<(), ToolError> {
    if !(1..=LIMITS_MAX_CHARS).contains(&limits.max_chars) {
        return Err(param_error(
            PARAM_CODE_PARSE,
            "limits",
            Some(limits.max_chars as u64),
        ));
    }
    if !(1..=LIMITS_MAX_BLOCKS).contains(&limits.max_blocks) {
        return Err(param_error(
            PARAM_CODE_PARSE,
            "limits",
            Some(limits.max_blocks as u64),
        ));
    }
    Ok(())
}
pub fn validate_source_ingest(args: &SourceIngestArgs<'_>) -> Result<(), ToolError> {
    let url = args.url.trim();
    if url.is_empty() || url.chars().any(char::is_control) {
        return Err(param_error(PARAM_CODE_PARSE, "url", None));
    }
    if url.chars().count() > URL_MAX_CHARS {
        return Err(param_error(
            PARAM_CODE_PARSE,
            "url",
            Some(URL_MAX_CHARS as u64),
        ));
    }
    if args.payload.is_empty() {
        return Err(param_error(PARAM_CODE_PARSE, "payload", None));
    }
    if args.payload.len() > MAX_SOURCE_PAYLOAD_BYTES {
        return Err(param_error(
            PARAM_CODE_PARSE,
            "payload",
            Some(MAX_SOURCE_PAYLOAD_BYTES as u64),
        ));
    }
    let optional = [
        (args.content_type, CONTENT_TYPE_MAX_CHARS, "content_type"),
        (args.format_hint, FORMAT_HINT_MAX_CHARS, "format_hint"),
    ];
    for (value, max, field) in optional {
        check_opt(value, max, PARAM_CODE_PARSE, field)?;
    }
    Ok(())
}
pub fn validate_source_parse(args: &SourceParseArgs<'_>) -> Result<(), ToolError> {
    check_url(args.url)?;
    check_opt(
        args.content_type,
        CONTENT_TYPE_MAX_CHARS,
        PARAM_CODE_PARSE,
        "content_type",
    )
}
pub fn validate_image_understand(args: &ImageUnderstandArgs<'_>) -> Result<(), ToolError> {
    if TEXT_PREFIXES.iter().any(|prefix| {
        args.image_bytes.len() >= prefix.len()
            && args.image_bytes[..prefix.len()].eq_ignore_ascii_case(prefix)
    }) {
        return Err(param_error(PARAM_CODE_IMAGE, "image_bytes", None));
    }
    if let Some(name) = args.meta.file_name {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.contains('/') || trimmed.contains('\\') {
            return Err(param_error(PARAM_CODE_IMAGE, "file_name", None));
        }
        if trimmed.chars().count() > FILE_NAME_MAX_CHARS {
            return Err(param_error(
                PARAM_CODE_IMAGE,
                "file_name",
                Some(FILE_NAME_MAX_CHARS as u64),
            ));
        }
    }
    let optional = [
        (args.meta.source_url, SOURCE_URL_MAX_CHARS, "source_url"),
        (
            args.meta.declared_mime,
            DECLARED_MIME_MAX_CHARS,
            "declared_mime",
        ),
        (args.meta.locale_hint, LOCALE_HINT_MAX_CHARS, "locale_hint"),
    ];
    for (value, max, field) in optional {
        check_opt(value, max, PARAM_CODE_IMAGE, field)?;
    }
    Ok(())
}
/// 把从 URL 推导出的文件名截到 `FORMAT_HINT_MAX_CHARS`（按字符），空串视为无提示。
pub(crate) fn clamp_format_hint(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    Some(trimmed.chars().take(FORMAT_HINT_MAX_CHARS).collect())
}
