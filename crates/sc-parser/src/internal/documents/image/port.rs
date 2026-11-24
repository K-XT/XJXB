//! 职责：端口单次调用、4 类错误映射、文本清洗/分段与元数据兜底。
//!
//! 本文件不做：不重试、不计时、不捕获 panic、不透出实现内部字符串。

use crate::api::Block;
use crate::api_image::{
    AlphaMode, DEFAULT_CONFIDENCE, ImageFailure, ImageFailureCode, ImageMeta, ImageOptions,
    ImagePartialStats, ImageStats, ImageWarning, ImageWarningCode, NormalizedImage,
    OutputImageFormat, VisionErrorKind, VisionPort,
};

/// 端口调用与兜底后的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PortResult {
    /// 清洗后的文本。
    pub(crate) text: String,
    /// 标题（端口或文件名兜底；非空）。
    pub(crate) title: String,
    /// 语言（缺失为 `und`）。
    pub(crate) language: String,
    /// 置信度（0..=100）。
    pub(crate) confidence: u8,
}

/// 清洗文本：CRLF/CR → LF、去 NUL、去首尾空白。
pub(crate) fn clean_text(text: &str) -> String {
    let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
    let filtered: String = normalized.chars().filter(|ch| *ch != '\0').collect();
    filtered.trim().to_owned()
}

/// 连续非空行成段、空行分段；只产 `Paragraph`。
pub(crate) fn split_paragraphs(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut current: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(paragraph(&current));
                current.clear();
            }
        } else {
            current.push(line);
        }
    }
    if !current.is_empty() {
        blocks.push(paragraph(&current));
    }
    if blocks.is_empty() {
        blocks.push(Block::Paragraph {
            text: text.to_owned(),
        });
    }
    blocks
}

fn paragraph(lines: &[&str]) -> Block {
    Block::Paragraph {
        text: lines.join("\n"),
    }
}

/// 块序列按「块间 `\n`」渲染。
pub(crate) fn render(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|block| match block {
            Block::Paragraph { text } => text.as_str(),
            _ => "",
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn file_stem(name: &str) -> Option<&str> {
    let trimmed = name.trim();
    if !valid_name(trimmed) {
        return None;
    }
    let stem = trimmed
        .rsplit_once('.')
        .map(|(stem, _)| stem)
        .unwrap_or(trimmed)
        .trim();
    (!stem.is_empty()).then_some(stem)
}

pub(crate) fn valid_name(name: &str) -> bool {
    let trimmed = name.trim();
    !trimmed.is_empty()
        && trimmed.chars().count() <= 255
        && !trimmed.contains('/')
        && !trimmed.contains('\\')
}

fn warn(warnings: &mut Vec<ImageWarning>, code: ImageWarningCode) {
    warnings.push(ImageWarning { code, detail: None });
}

/// 调用端口并完成清洗/兜底；端口缺失稳定失败。
pub(crate) fn call(
    image: &NormalizedImage,
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
    port: Option<&dyn VisionPort>,
    warnings: &mut Vec<ImageWarning>,
) -> Result<PortResult, ImageFailureCode> {
    let Some(port) = port else {
        return Err(ImageFailureCode::VisionUnavailable);
    };
    let returned = port
        .extract(image, meta)
        .map_err(|error| match error.kind {
            VisionErrorKind::Unavailable => ImageFailureCode::VisionUnavailable,
            VisionErrorKind::Rejected => ImageFailureCode::VisionRejected,
            VisionErrorKind::Timeout => ImageFailureCode::VisionTimeout,
            VisionErrorKind::Failed => ImageFailureCode::VisionFailed,
        })?;

    let text = clean_text(&returned.text);
    let chars = text.chars().count();
    if chars == 0 {
        return Err(ImageFailureCode::VisionEmpty);
    }
    if chars > options.max_output_chars {
        return Err(ImageFailureCode::TextTooLong);
    }

    let confidence = match returned.confidence {
        Some(value) if value <= 100 => value,
        Some(_) => return Err(ImageFailureCode::VisionFailed),
        None => {
            warn(warnings, ImageWarningCode::ConfidenceAbsent);
            DEFAULT_CONFIDENCE
        }
    };

    let title = match returned
        .title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => match meta.file_name.and_then(file_stem) {
            Some(stem) => stem.to_owned(),
            None => {
                if meta.file_name.is_some() {
                    warn(warnings, ImageWarningCode::FileNameInvalid);
                }
                return Err(ImageFailureCode::TitleMissing);
            }
        },
    };

    let language = returned
        .language
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| "und".to_owned());

    warnings.extend(returned.warnings);
    Ok(PortResult {
        text,
        title,
        language,
        confidence,
    })
}

/// 构造失败产物（部分统计尽量回填）。
pub(crate) fn failure(
    code: ImageFailureCode,
    detail: Option<&'static str>,
    stats: ImageStats,
) -> ImageFailure {
    ImageFailure {
        code,
        detail: detail.map(str::to_owned),
        stats: Some(ImagePartialStats {
            input_bytes: stats.input_bytes,
            source_format: stats.source_format,
            declared_width: stats.declared_width,
            declared_height: stats.declared_height,
            declared_pixels: stats.declared_pixels,
            decode_aborted: stats.decode_aborted,
            preprocess_done: stats.preprocess_done,
        }),
    }
}

/// 选项范围校验；返回首个越界字段名。
pub(crate) fn validate(options: &ImageOptions) -> Result<(), &'static str> {
    let checks = [
        (
            (1..=67_108_864).contains(&options.max_input_bytes),
            "max_input_bytes",
        ),
        (
            (1..=100_000_000).contains(&options.max_pixels),
            "max_pixels",
        ),
        (
            (64..=8_192).contains(&options.max_long_edge),
            "max_long_edge",
        ),
        ((1..=10_000).contains(&options.max_frames), "max_frames"),
        (
            (1..=10_000_000).contains(&options.max_output_chars),
            "max_output_chars",
        ),
        (
            (1..=33_554_432).contains(&options.max_output_bytes),
            "max_output_bytes",
        ),
        (options.max_warnings <= 1_000, "max_warnings"),
        (
            !(options.alpha_mode == AlphaMode::Preserve
                && options.output_format == OutputImageFormat::Jpeg),
            "alpha_mode",
        ),
    ];
    checks
        .iter()
        .find(|(ok, _)| !ok)
        .map_or(Ok(()), |(_, field)| Err(*field))
}
