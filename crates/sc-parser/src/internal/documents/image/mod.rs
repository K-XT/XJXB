//! 职责：图片预处理的编排、文档装配与 `ParseDocument` 投影。
//!
//! 本模块不做：不发起网络、不自带端口实现、不持有全局状态。

mod decode;
mod exif;
mod port;
mod scale;

use crate::api::*;
use crate::api_documents::OutputFormat;
use crate::api_image::{
    AlphaMode, ExifOrientation, ImageDocument, ImageFailure, ImageFailureCode, ImageMeta,
    ImageOptions, ImageOutcome, ImageStats, ImageWarning, ImageWarningCode, NormalizedImage,
    OutputImageFormat, VisionPort,
};
use decode::{decode, mime_matches, sniff};
use exif::read_orientation_checked;
use port::{call, failure, render, split_paragraphs, valid_name, validate};
use scale::normalize;

/// 仅预处理：把图片字节归一化为可投喂载荷。
pub fn preprocess(
    image_bytes: &[u8],
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
) -> Result<NormalizedImage, ImageFailure> {
    run(image_bytes, meta, options).map(|(normalized, _, _)| normalized)
}

/// 预处理 + 取文 + 文档装配。
pub fn extract(
    image_bytes: &[u8],
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
    port: Option<&dyn VisionPort>,
) -> ImageOutcome {
    let (normalized, mut stats, mut warnings) = match run(image_bytes, meta, options) {
        Ok(prepared) => prepared,
        Err(failure) => return ImageOutcome::Err(failure),
    };
    let vision_used = port.is_some();
    match call(&normalized, meta, options, port, &mut warnings) {
        Ok(result) => {
            stats.vision_used = vision_used;
            ImageOutcome::Ok(assemble(stats, warnings, result, options))
        }
        Err(code) => {
            stats.vision_used = vision_used;
            stats.preprocess_done = true;
            ImageOutcome::Err(failure(code, None, stats))
        }
    }
}

fn run(
    image_bytes: &[u8],
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
) -> Result<(NormalizedImage, ImageStats, Vec<ImageWarning>), ImageFailure> {
    let mut stats = ImageStats {
        input_bytes: image_bytes.len(),
        ..ImageStats::default()
    };
    if let Err(field) = validate(options) {
        return Err(failure(ImageFailureCode::InvalidOption, Some(field), stats));
    }
    if image_bytes.is_empty() {
        return Err(failure(ImageFailureCode::EmptyInput, None, stats));
    }
    let sniffed = sniff(image_bytes);
    stats.source_format = sniffed;
    let mut warnings = Vec::new();
    if meta
        .declared_mime
        .is_some_and(|mime| !mime_matches(mime, sniffed))
    {
        push(&mut warnings, ImageWarningCode::MimeMismatch);
    }
    if meta.file_name.is_some_and(|name| !valid_name(name)) {
        push(&mut warnings, ImageWarningCode::FileNameInvalid);
    }
    if meta
        .source_url
        .is_some_and(|url| url.chars().any(char::is_control))
    {
        push(&mut warnings, ImageWarningCode::UrlInvalid);
    }

    let decoded = match decode(
        image_bytes,
        options.max_input_bytes,
        options.max_pixels,
        options.max_frames,
    ) {
        Ok(decoded) => decoded,
        Err(code) => {
            stats.decode_aborted = code == ImageFailureCode::TooLargePixels;
            return Err(failure(code, None, stats));
        }
    };
    stats.declared_width = decoded.declared_width;
    stats.declared_height = decoded.declared_height;
    stats.declared_pixels =
        u64::from(decoded.declared_width).saturating_mul(u64::from(decoded.declared_height));
    stats.frame_count = decoded.frame_count;
    stats.animated = decoded.frame_count > 1;
    if stats.animated {
        push(&mut warnings, ImageWarningCode::Animated);
    }
    let (orientation, invalid) = if options.exif_orientation == ExifOrientation::Apply {
        read_orientation_checked(image_bytes)
    } else {
        (0, false)
    };
    if invalid {
        push(&mut warnings, ImageWarningCode::ExifOrientationInvalid);
    }
    let source_format = decoded.source;
    let frame_count = decoded.frame_count;
    let payload = match normalize(decoded, orientation, options) {
        Ok(payload) => payload,
        Err(code) => return Err(failure(code, None, stats)),
    };
    stats.out_width = payload.width;
    stats.out_height = payload.height;
    stats.out_pixels = u64::from(payload.width) * u64::from(payload.height);
    stats.scale_numerator = payload.scale_numerator;
    stats.scale_denominator = payload.scale_denominator;
    stats.exif_orientation_applied = orientation;
    stats.alpha_present = payload.alpha_present;
    stats.payload_bytes = payload.bytes.len();
    stats.preprocess_done = true;
    let normalized = NormalizedImage {
        bytes: payload.bytes,
        format: if options.alpha_mode == AlphaMode::Preserve {
            OutputImageFormat::Png
        } else {
            options.output_format
        },
        width: payload.width,
        height: payload.height,
        source_format,
        scale_numerator: payload.scale_numerator,
        scale_denominator: payload.scale_denominator,
        alpha_present: payload.alpha_present,
        frame_count,
        exif_orientation_applied: orientation,
    };
    Ok((normalized, stats, warnings))
}

fn assemble(
    mut stats: ImageStats,
    mut warnings: Vec<ImageWarning>,
    result: port::PortResult,
    options: &ImageOptions,
) -> ImageDocument {
    let blocks = split_paragraphs(&result.text);
    let text = render(&blocks);
    stats.block_count = blocks.len();
    stats.text_chars = text.chars().count();
    if warnings.len() > options.max_warnings {
        warnings.truncate(options.max_warnings);
        push(&mut warnings, ImageWarningCode::WarningsTruncated);
        if warnings.len() > options.max_warnings {
            warnings.truncate(options.max_warnings);
        }
        stats.truncated = true;
    }
    ImageDocument {
        blocks,
        text,
        metadata: Metadata {
            title: result.title,
            byline: None,
            published_at: None,
            language: result.language,
        },
        confidence: result.confidence,
        warnings,
        stats,
    }
}

fn push(warnings: &mut Vec<ImageWarning>, code: ImageWarningCode) {
    warnings.push(ImageWarning { code, detail: None });
}

impl ImageDocument {
    /// 投影为 T-09 的 `ParseDocument`（字段 4/4 复制）。
    pub fn into_parse_document(self) -> ParseDocument {
        let ImageDocument {
            blocks,
            text,
            metadata,
            confidence,
            warnings,
            stats,
        } = self;
        let warnings = warnings
            .into_iter()
            .map(|warning| Warning {
                code: WarningCode::Other,
                detail: Some(format!("img:{}", warning.code.as_str())),
                count: 1,
            })
            .collect();
        ParseDocument {
            blocks,
            text,
            metadata,
            confidence,
            warnings,
            stats: Stats {
                input_bytes: stats.input_bytes,
                node_count: 0,
                max_depth_seen: 0,
                block_count: stats.block_count,
                char_count: stats.text_chars,
                stripped_region_count: 0,
                stripped_char_count: 0,
                unknown_entity_count: 0,
                truncated: stats.truncated,
                metadata_sources: MetadataSources {
                    title: "image".to_owned(),
                    byline: "none".to_owned(),
                    published_at: "none".to_owned(),
                    language: "image".to_owned(),
                },
                strips: Vec::new(),
                format: OutputFormat::Image,
                page_count: 0,
                scan: None,
                docx_uncompressed_bytes: None,
            },
        }
    }
}
