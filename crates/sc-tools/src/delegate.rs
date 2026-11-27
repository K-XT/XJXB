use sc_parser::api::{ParseOptions, ParseOutcome, ParseRequest};
use sc_parser::api_image::ImageOutcome;

use crate::contract::{
    ImageUnderstandArgs, ObservationLimits, SourceIngestArgs, SourceParseArgs, ToolArgs, ToolError,
    ToolErrorSource, ToolOutcome,
};
use crate::ingest_reg;
use crate::map;
use crate::validate;

fn upstream_error(code: &'static str, source: ToolErrorSource, detail: Option<&str>) -> ToolError {
    ToolError {
        code,
        source,
        detail: map::clamp_32(detail),
        field: None,
        limit: None,
    }
}

pub fn source_ingest(args: SourceIngestArgs<'_>, limits: ObservationLimits) -> ToolOutcome {
    if let Err(error) = validate::validate_limits(&limits) {
        return ToolOutcome::Err(error);
    }
    if let Err(error) = validate::validate_source_ingest(&args) {
        return ToolOutcome::Err(error);
    }
    ToolOutcome::Ok(ingest_reg::register(args, limits))
}

/// 从 URL 末段取出文件名（含扩展名）作为解析格式提示；仅借用、不做百分号解码。
fn hint_from_url(url: &str) -> Option<&str> {
    let path = match url.find("://") {
        Some(index) => url.get(index + 3..)?,
        None => url,
    };
    let cut = path.find(['?', '#']).unwrap_or(path.len());
    let path = path.get(..cut)?;
    let last = path
        .rsplit(['/', '\\'])
        .find(|segment| !segment.trim().is_empty())?;
    let last = last.trim();
    if last.is_empty() || last == "." || last == ".." {
        return None;
    }
    Some(last)
}

pub fn source_parse(args: SourceParseArgs<'_>, limits: ObservationLimits) -> ToolOutcome {
    if let Err(error) = validate::validate_limits(&limits) {
        return ToolOutcome::Err(error);
    }
    if let Err(error) = validate::validate_source_parse(&args) {
        return ToolOutcome::Err(error);
    }
    let base = args.options.cloned().unwrap_or_default();
    let explicit = base
        .format_hint
        .as_deref()
        .map(str::trim)
        .is_some_and(|hint| !hint.is_empty());
    let format_hint = if explicit {
        base.format_hint.clone()
    } else {
        args.url
            .and_then(hint_from_url)
            .and_then(validate::clamp_format_hint)
    };
    let request = ParseRequest {
        html_bytes: args.bytes,
        url: args.url,
        content_type: args.content_type,
        options: ParseOptions {
            format_hint,
            ..base
        },
    };
    match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => ToolOutcome::Ok(map::map_parse(document, limits)),
        ParseOutcome::Err(failure) => ToolOutcome::Err(upstream_error(
            failure.code.as_str(),
            ToolErrorSource::Parse,
            failure.detail.as_deref(),
        )),
    }
}

pub fn image_understand(args: ImageUnderstandArgs<'_>, limits: ObservationLimits) -> ToolOutcome {
    if let Err(error) = validate::validate_limits(&limits) {
        return ToolOutcome::Err(error);
    }
    if let Err(error) = validate::validate_image_understand(&args) {
        return ToolOutcome::Err(error);
    }
    let options = args.options.cloned().unwrap_or_default();
    match sc_parser::api_image::extract(args.image_bytes, &args.meta, &options, args.vision_port) {
        ImageOutcome::Ok(document) => ToolOutcome::Ok(map::map_image(document, limits)),
        ImageOutcome::Err(failure) => ToolOutcome::Err(upstream_error(
            failure.code.as_str(),
            ToolErrorSource::Image,
            failure.detail.as_deref(),
        )),
    }
}

pub fn invoke(args: ToolArgs<'_>, limits: ObservationLimits) -> ToolOutcome {
    match args {
        ToolArgs::SourceIngest(arguments) => source_ingest(arguments, limits),
        ToolArgs::SourceParse(arguments) => source_parse(arguments, limits),
        ToolArgs::ImageUnderstand(arguments) => image_understand(arguments, limits),
    }
}
