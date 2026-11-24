use std::fmt;

use sc_parser::api::{Block, Metadata, ParseOptions};
use sc_parser::api_image::{ImageMeta, ImageOptions, VisionPort};

pub const TOOL_CONTRACT_VERSION: u32 = 1;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolName {
    SourceIngest,
    SourceParse,
    ImageUnderstand,
}
impl ToolName {
    pub fn from_name(name: &str) -> Result<Self, ToolError> {
        match name {
            "source_ingest" => Ok(Self::SourceIngest),
            "source_parse" => Ok(Self::SourceParse),
            "image_understand" => Ok(Self::ImageUnderstand),
            _ => Err(ToolError {
                code: crate::rules::PARAM_CODE_PARSE,
                source: ToolErrorSource::Tool,
                detail: None,
                field: Some("tool".to_owned()),
                limit: None,
            }),
        }
    }
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SourceIngest => "source_ingest",
            Self::SourceParse => "source_parse",
            Self::ImageUnderstand => "image_understand",
        }
    }
}
pub enum ToolArgs<'a> {
    SourceIngest(SourceIngestArgs<'a>),
    SourceParse(SourceParseArgs<'a>),
    ImageUnderstand(ImageUnderstandArgs<'a>),
}
pub struct SourceIngestArgs<'a> {
    pub url: &'a str,
    pub payload: SourcePayload<'a>,
    pub content_type: Option<&'a str>,
    pub format_hint: Option<&'a str>,
}
pub enum SourcePayload<'a> {
    Html(&'a str),
    Bytes(&'a [u8]),
}
impl SourcePayload<'_> {
    pub fn len(&self) -> usize {
        match self {
            Self::Html(text) => text.len(),
            Self::Bytes(bytes) => bytes.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
pub struct SourceParseArgs<'a> {
    pub bytes: &'a [u8],
    pub url: Option<&'a str>,
    pub content_type: Option<&'a str>,
    pub options: Option<&'a ParseOptions>,
}
pub struct ImageUnderstandArgs<'a> {
    pub image_bytes: &'a [u8],
    pub meta: ImageMeta<'a>,
    pub options: Option<&'a ImageOptions>,
    pub vision_port: Option<&'a dyn VisionPort>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservationLimits {
    pub max_chars: usize,
    pub max_blocks: usize,
}
impl Default for ObservationLimits {
    fn default() -> Self {
        Self {
            max_chars: crate::rules::DEFAULT_MAX_OBSERVATION_CHARS,
            max_blocks: crate::rules::DEFAULT_MAX_OBSERVATION_BLOCKS,
        }
    }
}
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum ToolOutcome {
    Ok(ToolResult),
    Err(ToolError),
}
#[derive(Debug, Clone, PartialEq)]
pub struct ToolResult {
    pub tool: ToolName,
    pub blocks: Option<Vec<Block>>,
    pub text: Option<String>,
    pub metadata: Option<Metadata>,
    pub confidence: Option<u8>,
    pub warnings: Vec<ToolWarning>,
    pub stats: ToolStats,
    pub truncated: bool,
    pub source_registration: Option<SourceRegistration>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToolErrorSource {
    Parse,
    Image,
    Tool,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolError {
    pub code: &'static str,
    pub source: ToolErrorSource,
    pub detail: Option<String>,
    pub field: Option<String>,
    pub limit: Option<u64>,
}
impl fmt::Display for ToolError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} ({:?})", self.code, self.source)
    }
}
impl std::error::Error for ToolError {}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToolStats {
    pub input_bytes: usize,
    pub delegate_calls: u8,
    pub blocks_out: usize,
    pub chars_out: usize,
    pub truncated: bool,
    pub text_truncated: bool,
    pub blocks_truncated: bool,
    pub source_truncated: Option<bool>,
    pub format: Option<&'static str>,
    pub page_count: Option<usize>,
    pub needs_ocr: Option<bool>,
    pub frame_count: Option<u32>,
    pub animated: Option<bool>,
    pub vision_used: Option<bool>,
    pub preprocess_done: Option<bool>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolWarning {
    pub code: &'static str,
    pub detail: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceRegistration {
    pub url_chars: usize,
    pub payload_bytes: usize,
    pub content_type_len: Option<usize>,
    pub format_hint_len: Option<usize>,
    pub parseable: Option<bool>,
    pub warning_count: usize,
    pub result_code: &'static str,
}
