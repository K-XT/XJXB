//! 图片预处理与多模态取文的公共类型。
//!
//! 本模块不做：不发起网络、不内嵌模型权重、不持有全局状态、不读写文件。

use crate::api::{Block, Metadata};

pub use crate::internal::documents::image::{extract, preprocess};

/// 契约版本；字段增删改义同步提升。
pub const IMAGE_CONTRACT_VERSION: u32 = 1;
/// 默认输入字节上限（20 MiB）。
pub const DEFAULT_MAX_INPUT_BYTES: usize = 20 * 1024 * 1024;
/// 默认解码像素上限（24 MP）。
pub const DEFAULT_MAX_PIXELS: u64 = 24_000_000;
/// 默认输出长边（不放大）。
pub const DEFAULT_MAX_LONG_EDGE: u32 = 1_600;
/// 默认帧数防护上限。
pub const DEFAULT_MAX_FRAMES: u32 = 1_000;
/// 默认取文文本字符上限（2,000,000）。
pub const DEFAULT_MAX_OUTPUT_CHARS: usize = 2_000_000;
/// 默认输出载荷上限（8 MiB）。
pub const DEFAULT_MAX_OUTPUT_BYTES: usize = 8 * 1024 * 1024;
/// 默认告警条数上限。
pub const DEFAULT_MAX_WARNINGS: usize = 200;
/// 默认 JPEG 质量（固定 85）。
pub const DEFAULT_JPEG_QUALITY: u8 = 85;
/// 默认置信度。
pub const DEFAULT_CONFIDENCE: u8 = 100;

/// 图片处理选项（10 字段，与 `ParseOptions` 独立）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageOptions {
    /// 输入字节上限（1..=67,108,864）。
    pub max_input_bytes: usize,
    /// 解码前声明像素上限（1..=100,000,000）。
    pub max_pixels: u64,
    /// 输出长边上限（64..=8192，不放大）。
    pub max_long_edge: u32,
    /// 容器帧数防护上限（1..=10,000）。
    pub max_frames: u32,
    /// 取文文本字符上限（1..=10,000,000）。
    pub max_output_chars: usize,
    /// 输出载荷字节上限（1..=33,554,432）。
    pub max_output_bytes: usize,
    /// 输出格式（`Jpeg` 固定 RGB8 + q85）。
    pub output_format: OutputImageFormat,
    /// 透明通道处理。
    pub alpha_mode: AlphaMode,
    /// EXIF 方向开关。
    pub exif_orientation: ExifOrientation,
    /// 告警条数上限（0..=1000）。
    pub max_warnings: usize,
}

impl Default for ImageOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: DEFAULT_MAX_INPUT_BYTES,
            max_pixels: DEFAULT_MAX_PIXELS,
            max_long_edge: DEFAULT_MAX_LONG_EDGE,
            max_frames: DEFAULT_MAX_FRAMES,
            max_output_chars: DEFAULT_MAX_OUTPUT_CHARS,
            max_output_bytes: DEFAULT_MAX_OUTPUT_BYTES,
            output_format: OutputImageFormat::Jpeg,
            alpha_mode: AlphaMode::FlattenWhite,
            exif_orientation: ExifOrientation::Apply,
            max_warnings: DEFAULT_MAX_WARNINGS,
        }
    }
}

/// 来源元信息（4 个可选提示，不参与格式判定）。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ImageMeta<'a> {
    /// 文件名（1..=255 字符，不含路径分隔符）。
    pub file_name: Option<&'a str>,
    /// 来源 URL（0..=2048 字符，仅作提示）。
    pub source_url: Option<&'a str>,
    /// MIME 声明（0..=128 字符）。
    pub declared_mime: Option<&'a str>,
    /// 语言提示（BCP-47 子集）。
    pub locale_hint: Option<&'a str>,
}

/// 输入格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SourceFormat {
    /// PNG。
    Png,
    /// JPEG。
    Jpeg,
    /// WebP。
    Webp,
    /// GIF（只取首帧）。
    Gif,
    /// 未知/不支持。
    #[default]
    Unknown,
}

/// 输出编码格式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputImageFormat {
    /// JPEG（默认，q85）。
    #[default]
    Jpeg,
    /// PNG（保 alpha 时强制）。
    Png,
}

/// 透明通道处理。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlphaMode {
    /// 白底合成（默认）。
    #[default]
    FlattenWhite,
    /// 保留 alpha（强制 PNG）。
    Preserve,
}

/// EXIF 方向开关。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ExifOrientation {
    /// 读标签并转正（默认）。
    #[default]
    Apply,
    /// 不读标签，输出与方向 1 一致。
    Ignore,
}

/// 规范化后的图片（只持编码字节，不持像素缓冲）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedImage {
    /// 编码后的载荷字节。
    pub bytes: Vec<u8>,
    /// 输出格式。
    pub format: OutputImageFormat,
    /// 输出宽。
    pub width: u32,
    /// 输出高。
    pub height: u32,
    /// 嗅探到的原始格式。
    pub source_format: SourceFormat,
    /// 缩放比例分子（不放大为 1）。
    pub scale_numerator: u32,
    /// 缩放比例分母（不放大为 1）。
    pub scale_denominator: u32,
    /// 是否含 alpha（仅 `Preserve` 且源含 alpha）。
    pub alpha_present: bool,
    /// 原始帧数（>1 表示动画）。
    pub frame_count: u32,
    /// 已应用方向（1..=8）；0 表示未应用。
    pub exif_orientation_applied: u8,
}

impl NormalizedImage {
    /// 派生像素数（`width × height`，不落冗余字段）。
    pub fn pixel_count(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

/// 图片统计（21 字段；与 `Stats` 并列）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImageStats {
    /// 输入字节数。
    pub input_bytes: usize,
    /// 嗅探格式。
    pub source_format: SourceFormat,
    /// 声明宽（0 = 不可读）。
    pub declared_width: u32,
    /// 声明高（0 = 不可读）。
    pub declared_height: u32,
    /// 声明像素数（饱和乘）。
    pub declared_pixels: u64,
    /// 输出宽（失败为 0）。
    pub out_width: u32,
    /// 输出高（失败为 0）。
    pub out_height: u32,
    /// 输出像素数。
    pub out_pixels: u64,
    /// 缩放比例分子（失败为 0）。
    pub scale_numerator: u32,
    /// 缩放比例分母（失败为 1）。
    pub scale_denominator: u32,
    /// 帧数（静态为 1）。
    pub frame_count: u32,
    /// 是否动画。
    pub animated: bool,
    /// 已应用方向（0..=8）。
    pub exif_orientation_applied: u8,
    /// 是否含 alpha。
    pub alpha_present: bool,
    /// 输出载荷字节数（失败为 0）。
    pub payload_bytes: usize,
    /// 是否调用过端口。
    pub vision_used: bool,
    /// 块数。
    pub block_count: usize,
    /// 文本字符数。
    pub text_chars: usize,
    /// 是否因上限中止解码。
    pub decode_aborted: bool,
    /// 告警是否被截断。
    pub truncated: bool,
    /// 预处理是否完成。
    pub preprocess_done: bool,
}

/// 失败时的部分统计（6 + `preprocess_done`）。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImagePartialStats {
    /// 输入字节数。
    pub input_bytes: usize,
    /// 嗅探格式。
    pub source_format: SourceFormat,
    /// 声明宽（0 = 不可读）。
    pub declared_width: u32,
    /// 声明高（0 = 不可读）。
    pub declared_height: u32,
    /// 声明像素数。
    pub declared_pixels: u64,
    /// 是否因上限中止解码。
    pub decode_aborted: bool,
    /// 预处理是否完成。
    pub preprocess_done: bool,
}

/// 图片告警码（9 变体；独立于 `WarningCode`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageWarningCode {
    /// 声明 MIME/扩展名与魔数不一致。
    MimeMismatch,
    /// 魔数后存在多余字节。
    TrailingBytes,
    /// 文件名非法。
    FileNameInvalid,
    /// URL 非法。
    UrlInvalid,
    /// EXIF 方向值非法。
    ExifOrientationInvalid,
    /// 动画图只取首帧。
    Animated,
    /// 端口未给置信度。
    ConfidenceAbsent,
    /// 端口告警透传。
    VisionDetail,
    /// 告警被截断。
    WarningsTruncated,
}

impl ImageWarningCode {
    /// 稳定码串。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::MimeMismatch => "mime_mismatch",
            Self::TrailingBytes => "trailing_bytes",
            Self::FileNameInvalid => "file_name_invalid",
            Self::UrlInvalid => "url_invalid",
            Self::ExifOrientationInvalid => "exif_orientation_invalid",
            Self::Animated => "animated",
            Self::ConfidenceAbsent => "confidence_absent",
            Self::VisionDetail => "vision_detail",
            Self::WarningsTruncated => "warnings_truncated",
        }
    }
}

/// 图片告警。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageWarning {
    /// 告警码。
    pub code: ImageWarningCode,
    /// 截断细节（≤32 字符）。
    pub detail: Option<String>,
}

/// 图片失败码（15 项；`image.` 前缀）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFailureCode {
    /// 空输入。
    EmptyInput,
    /// 选项非法。
    InvalidOption,
    /// 不支持的格式（含 HEIC/AVIF）。
    UnsupportedFormat,
    /// 解码失败或损坏。
    DecodeFailed,
    /// 输入字节超限。
    TooLargeBytes,
    /// 像素超限。
    TooLargePixels,
    /// 输出载荷超限。
    PayloadTooLarge,
    /// 动画帧数超限。
    TooManyFrames,
    /// 端口未注入或报不可用。
    VisionUnavailable,
    /// 端口返回错误。
    VisionFailed,
    /// 端口返回空文本。
    VisionEmpty,
    /// 端口超时。
    VisionTimeout,
    /// 端口拒绝。
    VisionRejected,
    /// 文本超 `max_output_chars`。
    TextTooLong,
    /// 标题缺失。
    TitleMissing,
}

impl ImageFailureCode {
    /// 稳定码串（`image.*`）。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::EmptyInput => "image.empty_input",
            Self::InvalidOption => "image.invalid_option",
            Self::UnsupportedFormat => "image.unsupported_format",
            Self::DecodeFailed => "image.decode_failed",
            Self::TooLargeBytes => "image.too_large_bytes",
            Self::TooLargePixels => "image.too_large_pixels",
            Self::PayloadTooLarge => "image.payload_too_large",
            Self::TooManyFrames => "image.too_many_frames",
            Self::VisionUnavailable => "image.vision_unavailable",
            Self::VisionFailed => "image.vision_failed",
            Self::VisionEmpty => "image.vision_empty",
            Self::VisionTimeout => "image.vision_timeout",
            Self::VisionRejected => "image.vision_rejected",
            Self::TextTooLong => "image.text_too_long",
            Self::TitleMissing => "image.title_missing",
        }
    }
}

/// 端口返回文本。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisionText {
    /// 取文结果（未清洗）。
    pub text: String,
    /// 标题（可选）。
    pub title: Option<String>,
    /// 语言（可选，BCP-47 子集）。
    pub language: Option<String>,
    /// 置信度（0..=100）；缺失时由本组件回退。
    pub confidence: Option<u8>,
    /// 端口告警。
    pub warnings: Vec<ImageWarning>,
}

/// 端口错误种类（4 类封闭）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionErrorKind {
    /// 能力不可用。
    Unavailable,
    /// 调用被拒绝。
    Rejected,
    /// 调用超时（由实现方判定）。
    Timeout,
    /// 其它内部失败。
    Failed,
}

/// 端口错误（不透出实现内部字符串）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisionError {
    /// 错误种类。
    pub kind: VisionErrorKind,
    /// 短原因（≤32 字符）。
    pub detail: Option<String>,
}

/// 多模态取文端口；**crate 内不得实现**，由上层注入。
pub trait VisionPort: Send + Sync {
    /// 对规范化图片取文；只调用一次、不重试、不计时。
    fn extract(
        &self,
        image: &NormalizedImage,
        meta: &ImageMeta<'_>,
    ) -> Result<VisionText, VisionError>;
}

/// 图片成功产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageDocument {
    /// 段落块（只含 `Paragraph`）。
    pub blocks: Vec<Block>,
    /// 渲染文本。
    pub text: String,
    /// 元数据（`byline`/`published_at` 恒 `None`）。
    pub metadata: Metadata,
    /// 置信度（0..=100）。
    pub confidence: u8,
    /// 图片告警。
    pub warnings: Vec<ImageWarning>,
    /// 图片统计。
    pub stats: ImageStats,
}

/// 图片失败产物。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageFailure {
    /// 失败码。
    pub code: ImageFailureCode,
    /// 截断细节（≤200 字符）。
    pub detail: Option<String>,
    /// 尽量完整的部分统计。
    pub stats: Option<ImagePartialStats>,
}

/// 图片处理结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageOutcome {
    /// 成功。
    Ok(ImageDocument),
    /// 失败。
    Err(ImageFailure),
}
