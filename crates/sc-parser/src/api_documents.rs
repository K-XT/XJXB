//! 文档格式的公共类型：输出格式、扫描统计、文档统计。
//!
//! 本模块只放纯值类型，不持有全局状态，也不依赖 `internal` 之外的能力。

/// 输出格式；未知格式不会出现在成功结果中。
///
/// - 副作用：无。
/// - 幂等：是（仅作为值传递）。
/// - 失败部分输出：不适用（格式不参与失败构造）。
/// - 全局状态：不持有。
///
/// 新增变体属破坏性变更：调用方穷尽 `match` 会失效，因此不设
/// `#[non_exhaustive]`，由 `CONTRACT_VERSION` 文档登记“新增格式即主版本变更”。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OutputFormat {
    /// HTML 网页。
    #[default]
    Html,
    /// PDF 文档。
    Pdf,
    /// DOCX 文档。
    Docx,
    /// Markdown 文档。
    Markdown,
    /// 图片（T-13；新增变体按 `CONTRACT_VERSION` 记主版本变更）。
    Image,
}

/// 扫描件信号与 PDF 文本层统计；仅 PDF 有值。
///
/// - 副作用：无。
/// - 幂等：是（纯值）。
/// - 失败部分输出：不适用（只在成功或扫描件失败时装配）。
/// - 全局状态：不持有。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ScanStats {
    /// 是否需要上层 OCR/多模态处理。
    pub needs_ocr: bool,
    /// 判定为扫描件的页数。
    pub scanned_page_count: usize,
    /// 成功映射的字形字符数。
    pub text_layer_chars: usize,
    /// 未能映射的字符数。
    pub unmapped_glyph_count: usize,
}

/// 文档格式的汇总统计；供 `Stats` 的 3 个可选字段组合使用。
///
/// - 副作用：无。
/// - 幂等：是（纯值）。
/// - 失败部分输出：不适用（不进入 `ParseFailure`）。
/// - 全局状态：不持有。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DocumentStats {
    /// PDF 页数；非 PDF 为 0。
    pub page_count: usize,
    /// 扫描件统计；非 PDF 为 `None`。
    pub scan: Option<ScanStats>,
    /// DOCX 实际解压字节数；非 DOCX 为 `None`。
    pub docx_uncompressed_bytes: Option<u64>,
}
/// 内部密码学 KAT 自检（仅测试调用；不暴露原语或密钥）。
///
/// - 副作用：无（纯计算）。
/// - 幂等：是。
/// - 失败部分输出：不适用。
/// - 全局状态：不持有。
#[doc(hidden)]
pub fn crypto_kat_selftest() -> Result<(), &'static str> {
    crate::internal::documents::pdf::stream::crypto_kat()
}
