//! 公共契约：请求、选项、结果、失败、块模型与观察者端口。

use crate::api_documents::{OutputFormat, ScanStats};

/// 一次解析请求；`html_bytes` 借用调用方内存。
#[derive(Debug, Clone)]
pub struct ParseRequest<'a> {
    /// 原始 HTML 字节。
    pub html_bytes: &'a [u8],
    /// 来源 URL；仅作元数据回填，不发起网络访问。
    pub url: Option<&'a str>,
    /// 内容类型声明；仅读取 charset 片段。
    pub content_type: Option<&'a str>,
    /// 解析选项。
    pub options: ParseOptions,
}

/// 全部阈值与开关；默认值即规格值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOptions {
    /// 输入字节上限。
    pub max_input_bytes: usize,
    /// 节点上限。
    pub max_nodes: usize,
    /// 深度上限。
    pub max_depth: u16,
    /// 输出字符上限。
    pub max_output_chars: usize,
    /// 最小正文字符数。
    pub min_text_chars: usize,
    /// 最小置信度。
    pub min_confidence: u8,
    /// 链接密度阈值。
    pub link_density_threshold: u8,
    /// 是否保留表格。
    pub keep_tables: bool,
    /// 是否保留图片替代文本。
    pub keep_image_alt: bool,
    /// 是否保留脚注。
    pub keep_footnotes: bool,
    /// 是否保存原始 HTML；恒为 `false`。
    pub store_raw: bool,
    /// 参考年份。
    pub reference_year: Option<u16>,
    /// PDF 最大页数（1..=2_000）。
    pub max_pdf_pages: usize,
    /// 单页最大字符数（1..=1_000_000）。
    pub max_chars_per_page: usize,
    /// 判定扫描件的最小每页文本层字符数（0..=10_000）。
    pub min_text_layer_chars_per_page: usize,
    /// 判定扫描件的最小文本覆盖率（万分比，0..=10_000）。
    pub min_text_coverage: u16,
    /// DOCX 解压后最大字节数（1..=268_435_456）。
    pub max_docx_uncompressed_bytes: u64,
    /// DOCX 最大压缩比（1..=1_000）。
    pub max_docx_compression_ratio: u16,
    /// DOCX 最大条目数（1..=100_000）。
    pub max_docx_entries: usize,
    /// 是否解析 Markdown front matter；本轮固定按 `false` 处理。
    pub enable_md_front_matter: bool,
    /// 格式提示（文件名/声明），长度 ≤255；不参与魔数判定。
    pub format_hint: Option<String>,
}

impl Default for ParseOptions {
    fn default() -> Self {
        ParseOptions {
            max_input_bytes: 8_388_608,
            max_nodes: 200_000,
            max_depth: 256,
            max_output_chars: 2_000_000,
            min_text_chars: 120,
            min_confidence: 30,
            link_density_threshold: 50,
            keep_tables: true,
            keep_image_alt: true,
            keep_footnotes: true,
            store_raw: false,
            reference_year: None,
            max_pdf_pages: 500,
            max_chars_per_page: 200_000,
            min_text_layer_chars_per_page: 20,
            min_text_coverage: 2,
            max_docx_uncompressed_bytes: 67_108_864,
            max_docx_compression_ratio: 100,
            max_docx_entries: 10_000,
            enable_md_front_matter: false,
            format_hint: None,
        }
    }
}

impl ParseOptions {
    /// 校验选项范围；返回首个越界字段名，不夹取。
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=16_777_216).contains(&self.max_input_bytes) {
            return Err("max_input_bytes");
        }
        if !(1..=1_000_000).contains(&self.max_nodes) {
            return Err("max_nodes");
        }
        if !(1..=4_096).contains(&self.max_depth) {
            return Err("max_depth");
        }
        if !(1..=10_000_000).contains(&self.max_output_chars) {
            return Err("max_output_chars");
        }
        if !(1..=100_000).contains(&self.min_text_chars) {
            return Err("min_text_chars");
        }
        if self.min_confidence > 100 {
            return Err("min_confidence");
        }
        if self.link_density_threshold > 100 {
            return Err("link_density_threshold");
        }
        if self.store_raw {
            return Err("store_raw");
        }
        if let Some(year) = self.reference_year
            && !(1970..=9999).contains(&year)
        {
            return Err("reference_year");
        }
        if !(1..=2_000).contains(&self.max_pdf_pages) {
            return Err("max_pdf_pages");
        }
        if !(1..=1_000_000).contains(&self.max_chars_per_page) {
            return Err("max_chars_per_page");
        }
        if self.min_text_layer_chars_per_page > 10_000 {
            return Err("min_text_layer_chars_per_page");
        }
        if self.min_text_coverage > 10_000 {
            return Err("min_text_coverage");
        }
        if !(1..=268_435_456).contains(&self.max_docx_uncompressed_bytes) {
            return Err("max_docx_uncompressed_bytes");
        }
        if !(1..=1_000).contains(&self.max_docx_compression_ratio) {
            return Err("max_docx_compression_ratio");
        }
        if !(1..=100_000).contains(&self.max_docx_entries) {
            return Err("max_docx_entries");
        }
        if let Some(hint) = self.format_hint.as_ref()
            && hint.len() > 255
        {
            return Err("format_hint");
        }
        Ok(())
    }
}

/// 解析结果；成功与失败互斥。
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone)]
pub enum ParseOutcome {
    /// 成功。
    Ok(ParseDocument),
    /// 失败。
    Err(ParseFailure),
}

/// 一次成功解析的完整产物。
#[derive(Debug, Clone)]
pub struct ParseDocument {
    /// 正文块序列（≥1）。
    pub blocks: Vec<Block>,
    /// 纯文本（块间 `\n`）。
    pub text: String,
    /// 元数据。
    pub metadata: Metadata,
    /// 置信度（0..=100）。
    pub confidence: u8,
    /// 告警（≤200）。
    pub warnings: Vec<Warning>,
    /// 统计。
    pub stats: Stats,
}

/// 一次失败解析的诊断信息；不含正文。
#[derive(Debug, Clone)]
pub struct ParseFailure {
    /// 失败码。
    pub code: FailureCode,
    /// 截断后的细节。
    pub detail: Option<String>,
    /// 尽量完整的统计。
    pub stats: Option<PartialStats>,
}

impl core::fmt::Display for ParseFailure {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.code.as_str())
    }
}

impl std::error::Error for ParseFailure {}

impl ParseFailure {
    /// 构造失败结果；`detail` 按 32 字符截断（`SC3-E-05`）。
    pub fn new(code: FailureCode, detail: Option<&str>) -> Self {
        ParseFailure {
            code,
            detail: detail.map(crate::internal::text::truncate32),
            stats: None,
        }
    }
}

/// 七类正文块。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    /// 标题块。
    Heading {
        /// 层级（1..=6）。
        level: u8,
        /// 文本。
        text: String,
    },
    /// 段落块。
    Paragraph {
        /// 文本。
        text: String,
    },
    /// 列表项。
    ListItem {
        /// 是否有序。
        ordered: bool,
        /// 文本。
        text: String,
    },
    /// 引用块。
    Quote {
        /// 文本。
        text: String,
    },
    /// 代码块。
    CodeBlock {
        /// 语言标识。
        lang: Option<String>,
        /// 代码文本。
        text: String,
    },
    /// 脚注。
    Footnote {
        /// 文本。
        text: String,
    },
    /// 表格行。
    TableRow {
        /// 单元格。
        cells: Vec<String>,
    },
}

/// 四类元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    /// 标题（成功时非空）。
    pub title: String,
    /// 作者。
    pub byline: Option<String>,
    /// 发布时间。
    pub published_at: Option<String>,
    /// 语言。
    pub language: String,
}

/// 十项可复算统计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
    /// 输入字节数。
    pub input_bytes: usize,
    /// 节点数。
    pub node_count: usize,
    /// 观测最大深度。
    pub max_depth_seen: u16,
    /// 块数。
    pub block_count: usize,
    /// 字符数。
    pub char_count: usize,
    /// 剥离区域数。
    pub stripped_region_count: usize,
    /// 剥离字符数。
    pub stripped_char_count: usize,
    /// 未知实体数。
    pub unknown_entity_count: usize,
    /// 是否截断。
    pub truncated: bool,
    /// 元数据来源。
    pub metadata_sources: MetadataSources,
    /// 剥离记录（≤2000）。
    pub strips: Vec<StripRecord>,
    /// 输出格式。
    pub format: OutputFormat,
    /// PDF 页数；非 PDF 为 0。
    pub page_count: usize,
    /// 扫描件统计；非 PDF 为 `None`。
    pub scan: Option<ScanStats>,
    /// DOCX 实际解压字节数；非 DOCX 为 `None`。
    pub docx_uncompressed_bytes: Option<u64>,
}

/// 失败时的部分统计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartialStats {
    /// 输入字节数。
    pub input_bytes: usize,
    /// 节点数（若已解析）。
    pub node_count: Option<usize>,
    /// 最大深度（若已解析）。
    pub max_depth_seen: Option<u16>,
    /// 阈值失败时的置信度。
    pub confidence: Option<u8>,
}

/// 元数据来源（四键恒存在）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataSources {
    /// 标题来源。
    pub title: String,
    /// 作者来源。
    pub byline: String,
    /// 时间来源。
    pub published_at: String,
    /// 语言来源。
    pub language: String,
}

/// 告警记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Warning {
    /// 告警码。
    pub code: WarningCode,
    /// 截断细节。
    pub detail: Option<String>,
    /// 同一告警的聚合次数。
    pub count: u32,
}

/// 告警码（12 项，含 `other`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WarningCode {
    /// charset 声明与字节不一致。
    EncodingDeclarationMismatch,
    /// 未知或非法实体。
    UnknownEntity,
    /// 作者缺失。
    AuthorMissing,
    /// 作者截断。
    BylineTruncated,
    /// 时间非法。
    PublishedAtInvalid,
    /// 语言非法。
    LanguageInvalid,
    /// 链接密度过高。
    HighLinkDensity,
    /// 表格被丢弃。
    TableDropped,
    /// 表格单元格截断。
    TableCellsTruncated,
    /// 布局表噪声。
    TableRowNoise,
    /// 脚注被丢弃。
    FootnotesDropped,
    /// 魔数与 `content_type` 声明冲突。
    FormatDeclarationMismatch,
    /// 不支持的格式（`.doc`/RTF/ODT/EPUB/未知）。
    UnsupportedFormat,
    /// 加密且空用户密码不可解密。
    EncryptedDocument,
    /// 损坏、截断或缺件。
    CorruptDocument,
    /// 无页/全空且无图像。
    EmptyDocument,
    /// 扫描件信号。
    ScannedPdf,
    /// 未映射字形。
    UnmappedGlyph,
    /// 页眉被剥离。
    RunningHeader,
    /// 页脚被剥离。
    RunningFooter,
    /// 页码被剥离。
    PageNumber,
    /// Markdown 未闭合围栏。
    UnclosedFence,
    /// 表格列数不一致。
    TableColumnMismatch,
    /// 告警聚合桶。
    Other,
}

/// 解析失败码：8 个解析码 + 1 个参数码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCode {
    /// 空输入。
    EmptyInput,
    /// 非 HTML。
    NotHtml,
    /// 编码非法。
    InvalidEncoding,
    /// 超过字节上限。
    TooLarge,
    /// 超过深度上限。
    TooDeep,
    /// 标题缺失。
    TitleMissing,
    /// 无正文。
    NoContent,
    /// 抽取低于阈值。
    ExtractionBelowThreshold,
    /// 参数非法。
    InvalidOption,
}

impl FailureCode {
    /// 稳定的对外错误码。
    pub fn as_str(self) -> &'static str {
        match self {
            FailureCode::EmptyInput => "parse.empty_input",
            FailureCode::NotHtml => "parse.not_html",
            FailureCode::InvalidEncoding => "parse.invalid_encoding",
            FailureCode::TooLarge => "parse.too_large",
            FailureCode::TooDeep => "parse.too_deep",
            FailureCode::TitleMissing => "parse.title_missing",
            FailureCode::NoContent => "parse.no_content",
            FailureCode::ExtractionBelowThreshold => "parse.extraction_below_threshold",
            FailureCode::InvalidOption => "parse.invalid_option",
        }
    }
}

impl std::fmt::Display for FailureCode {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// 剥离记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StripRecord {
    /// 原因。
    pub reason: StripReason,
    /// 路径摘要（`标签` + 前 3 个 class 词，≤64 字符）。
    pub path_summary: String,
    /// 剥离字符数（单条）。
    pub chars: usize,
    /// 同因聚合次数。
    pub count: u32,
}

/// 剥离原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripReason {
    /// 结构词表命中。
    Structural,
    /// 广告。
    Ad,
    /// 评论。
    Comment,
    /// 登录墙。
    Login,
    /// 同构重复块。
    Duplicate,
    /// 布局表。
    LayoutTable,
    /// 链接密度过高。
    LinkDensity,
    /// 作者简介。
    AuthorBio,
    /// 隐藏元素。
    Hidden,
    /// 页眉。
    RunningHeader,
    /// 页脚。
    RunningFooter,
    /// 页码。
    PageNumber,
    /// 删除修订。
    RevisionDeleted,
    /// 隐藏文本。
    HiddenText,
}

/// 解析阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// 解码。
    Decode,
    /// 预检。
    Precheck,
    /// DOM 构建。
    Dom,
    /// 候选评分。
    Candidate,
    /// 区域剥离。
    Strip,
    /// 块生成。
    Blocks,
}

/// 阶段事件；只含计数与登记名。
pub struct ParseEvent<'a> {
    /// 阶段。
    pub stage: Stage,
    /// 节点数。
    pub nodes: usize,
    /// 字符数。
    pub chars: usize,
    /// 登记注记。
    pub note: &'a str,
}

/// 调用方注入的观察者端口。
pub trait ParseObserver {
    /// 接收阶段事件。
    fn on_event(&self, event: &ParseEvent<'_>);
}

/// 空观察者。
pub struct NullObserver;

impl ParseObserver for NullObserver {
    fn on_event(&self, _event: &ParseEvent<'_>) {}
}

/// 块的类别标签（七类，类型封闭）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    /// 标题。
    Heading,
    /// 段落。
    Paragraph,
    /// 列表项。
    ListItem,
    /// 引用。
    Quote,
    /// 代码块。
    CodeBlock,
    /// 脚注。
    Footnote,
    /// 表格行。
    TableRow,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::CONTRACT_VERSION;

    #[test]
    fn test_contract_version_is_one() {
        assert_eq!(CONTRACT_VERSION, 1);
    }

    #[test]
    fn test_options_default_matches_spec() {
        let options = ParseOptions::default();
        assert_eq!(options.max_input_bytes, 8_388_608);
        assert_eq!(options.max_nodes, 200_000);
        assert_eq!(options.max_depth, 256);
        assert_eq!(options.min_confidence, 30);
        assert!(options.validate().is_ok());
    }

    #[test]
    fn test_failure_codes_unique() {
        let parsing = [
            FailureCode::EmptyInput,
            FailureCode::NotHtml,
            FailureCode::InvalidEncoding,
            FailureCode::TooLarge,
            FailureCode::TooDeep,
            FailureCode::TitleMissing,
            FailureCode::NoContent,
            FailureCode::ExtractionBelowThreshold,
        ];
        let mut codes: Vec<&str> = parsing.iter().map(|code| code.as_str()).collect();
        assert_eq!(codes.len(), 8);
        codes.push(FailureCode::InvalidOption.as_str());
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 9);
    }

    #[test]
    fn test_outcome_is_exclusive() {
        let request = ParseRequest {
            html_bytes: b"",
            url: None,
            content_type: None,
            options: ParseOptions::default(),
        };
        match crate::pipeline::parse(&request) {
            ParseOutcome::Ok(document) => assert!(!document.blocks.is_empty()),
            ParseOutcome::Err(failure) => assert_eq!(failure.code, FailureCode::EmptyInput),
        }
        assert_eq!(BlockKind::Heading, BlockKind::Heading);
    }
}
