use crate::contract::{
    ObservationLimits, SourceIngestArgs, SourceRegistration, ToolName, ToolResult, ToolStats,
};
use crate::rules::{REGISTERED_CODE, SOURCE_URL_MAX_CHARS};

pub fn register(args: SourceIngestArgs<'_>, _limits: ObservationLimits) -> ToolResult {
    let url_chars = args.url.trim().chars().count().min(SOURCE_URL_MAX_CHARS);
    let payload_bytes = args.payload.len();
    let stats = ToolStats {
        input_bytes: payload_bytes,
        delegate_calls: 0,
        ..ToolStats::default()
    };
    ToolResult {
        tool: ToolName::SourceIngest,
        blocks: None,
        text: None,
        metadata: None,
        confidence: None,
        warnings: Vec::new(),
        stats,
        truncated: false,
        source_registration: Some(SourceRegistration {
            url_chars,
            payload_bytes,
            content_type_len: args.content_type.map(|value| value.chars().count()),
            format_hint_len: args.format_hint.map(|value| value.chars().count()),
            parseable: None,
            warning_count: 0,
            result_code: REGISTERED_CODE,
        }),
    }
}
