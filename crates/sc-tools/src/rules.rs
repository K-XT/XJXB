use sc_parser::api::WarningCode;
use sc_parser::api_documents::OutputFormat;

pub const DEFAULT_MAX_OBSERVATION_CHARS: usize = 20_000;
pub const DEFAULT_MAX_OBSERVATION_BLOCKS: usize = 200;
pub const LIMITS_MAX_CHARS: usize = 10_000_000;
pub const LIMITS_MAX_BLOCKS: usize = 10_000;
pub const MAX_SOURCE_PAYLOAD_BYTES: usize = 5_242_880;
pub const URL_MAX_CHARS: usize = 2_048;
pub const CONTENT_TYPE_MAX_CHARS: usize = 128;
pub const FORMAT_HINT_MAX_CHARS: usize = 255;
pub const FILE_NAME_MAX_CHARS: usize = 255;
pub const SOURCE_URL_MAX_CHARS: usize = 2_048;
pub const DECLARED_MIME_MAX_CHARS: usize = 128;
pub const LOCALE_HINT_MAX_CHARS: usize = 64;
pub const PARAM_CODE_PARSE: &str = "parse.invalid_option";
pub const PARAM_CODE_IMAGE: &str = "image.invalid_option";
pub const REGISTERED_CODE: &str = "registered";

pub fn tool_names() -> [&'static str; 3] {
    ["source_ingest", "source_parse", "image_understand"]
}

pub fn output_format_str(format: OutputFormat) -> &'static str {
    match format {
        OutputFormat::Html => "html",
        OutputFormat::Pdf => "pdf",
        OutputFormat::Docx => "docx",
        OutputFormat::Markdown => "markdown",
        OutputFormat::Image => "image",
    }
}

pub fn warning_code_str(code: WarningCode) -> &'static str {
    match code {
        WarningCode::EncodingDeclarationMismatch => "encoding_declaration_mismatch",
        WarningCode::UnknownEntity => "unknown_entity",
        WarningCode::AuthorMissing => "author_missing",
        WarningCode::BylineTruncated => "byline_truncated",
        WarningCode::PublishedAtInvalid => "published_at_invalid",
        WarningCode::LanguageInvalid => "language_invalid",
        WarningCode::HighLinkDensity => "high_link_density",
        WarningCode::TableDropped => "table_dropped",
        WarningCode::TableCellsTruncated => "table_cells_truncated",
        WarningCode::TableRowNoise => "table_row_noise",
        WarningCode::FootnotesDropped => "footnotes_dropped",
        WarningCode::FormatDeclarationMismatch => "format_declaration_mismatch",
        WarningCode::UnsupportedFormat => "unsupported_format",
        WarningCode::EncryptedDocument => "encrypted_document",
        WarningCode::CorruptDocument => "corrupt_document",
        WarningCode::EmptyDocument => "empty_document",
        WarningCode::ScannedPdf => "scanned_pdf",
        WarningCode::UnmappedGlyph => "unmapped_glyph",
        WarningCode::RunningHeader => "running_header",
        WarningCode::RunningFooter => "running_footer",
        WarningCode::PageNumber => "page_number",
        WarningCode::UnclosedFence => "unclosed_fence",
        WarningCode::TableColumnMismatch => "table_column_mismatch",
        WarningCode::Other => "other",
    }
}
