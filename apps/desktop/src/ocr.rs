use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(windows)]
use sc_parser::api_image::{ImageMeta, ImageOptions, preprocess};

#[cfg(windows)]
use crate::model::BoundingBoxRecord;
use crate::model::{OcrBlockRecord, OcrPageRecord};

pub const OCR_ENGINE_ID: &str = "windows.media.ocr";
const OCR_RENDER_DPI: u32 = 220;
#[cfg(windows)]
const OCR_MAX_PDF_PAGES: u32 = 100;
#[cfg(windows)]
const OCR_MAX_LONG_EDGE: u32 = 2_400;

#[derive(Debug)]
pub struct OcrDocument {
    pub run_id: String,
    pub title: String,
    pub language: String,
    pub pages: Vec<OcrPageRecord>,
    pub blocks: Vec<OcrBlockRecord>,
    pub text: String,
    pub warnings: Vec<String>,
    pub engine_version: String,
    pub model_version: String,
    pub source_asset_path: String,
}

pub fn is_supported_image(name: &str) -> bool {
    matches!(
        extension(name).as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif"
    )
}

pub fn is_supported_image_bytes(bytes: &[u8]) -> bool {
    bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || bytes.starts_with(&[0xff, 0xd8, 0xff])
        || bytes.starts_with(b"GIF87a")
        || bytes.starts_with(b"GIF89a")
        || (bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WEBP")
}

pub fn is_pdf(name: &str) -> bool {
    extension(name) == "pdf"
}

pub fn is_pdf_bytes(bytes: &[u8]) -> bool {
    bytes.starts_with(b"%PDF-")
}

pub fn extract_image(
    bytes: &[u8],
    file_name: &str,
    asset_root: &Path,
) -> Result<OcrDocument, String> {
    let run_id = new_ocr_id();
    let (pages_dir, originals_dir) = layout_dirs(asset_root, &run_id);
    let source_asset_path = save_original_asset(&originals_dir, file_name, bytes)?;
    let (mut page, blocks, preview_bytes, language) =
        recognize_page(bytes, 1, OCR_RENDER_DPI, "scanned_image")?;
    page.preview_asset_path = save_page_asset(&pages_dir, &run_id, 1, &preview_bytes)?;
    let title = file_stem(file_name);
    assemble(
        title,
        language,
        vec![page],
        blocks,
        run_id,
        "图片",
        source_asset_path,
    )
}

fn layout_dirs(asset_root: &Path, run_id: &str) -> (PathBuf, PathBuf) {
    (
        asset_root.join("runs").join(run_id),
        asset_root.join("originals").join(run_id),
    )
}

pub fn extract_pdf(
    bytes: &[u8],
    file_name: &str,
    asset_root: &Path,
) -> Result<OcrDocument, String> {
    let run_id = new_ocr_id();
    let (pages_dir, originals_dir) = layout_dirs(asset_root, &run_id);
    let source_asset_path = save_original_asset(&originals_dir, file_name, bytes)?;
    let (pages, blocks, language) = render_pdf_pages(bytes, &run_id, &pages_dir)?;
    let title = file_stem(file_name);
    assemble(
        title,
        language,
        pages,
        blocks,
        run_id,
        "PDF",
        source_asset_path,
    )
}

fn assemble(
    title: String,
    language: String,
    pages: Vec<OcrPageRecord>,
    mut blocks: Vec<OcrBlockRecord>,
    run_id: String,
    source_type: &str,
    source_asset_path: String,
) -> Result<OcrDocument, String> {
    if blocks.is_empty() {
        return Err(format!(
            "ocr.low_confidence：{source_type}没有识别到可用文字，请检查图片质量或语言包"
        ));
    }
    blocks.sort_by_key(|block| (block.page_number, block.reading_order));
    let text = blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    let mut warnings = vec![
        "Windows OCR 未提供文字置信度，识别结果已标记为需要人工校对。".to_owned(),
        "公式、复杂表格和手写内容不会被自动视为可靠事实。".to_owned(),
    ];
    for page in pages.iter().filter(|page| page.status == "failed") {
        warnings.push(format!(
            "第 {} 页识别失败：{}",
            page.page_number,
            page.warnings
                .first()
                .map(String::as_str)
                .unwrap_or("未知错误")
        ));
    }
    Ok(OcrDocument {
        run_id,
        title,
        language,
        pages,
        blocks,
        text,
        warnings,
        engine_version: windows_version(),
        model_version: "windows-installed-ocr-language-pack".to_owned(),
        source_asset_path,
    })
}

#[cfg(windows)]
fn render_pdf_pages(
    bytes: &[u8],
    run_id: &str,
    asset_dir: &Path,
) -> Result<(Vec<OcrPageRecord>, Vec<OcrBlockRecord>, String), String> {
    use windows::Data::Pdf::PdfDocument;

    let stream = stream_from_bytes(bytes)?;
    let document = PdfDocument::LoadFromStreamAsync(&stream)
        .map_err(|error| format!("ocr.page_render_failed：无法打开 PDF：{error}"))?
        .join()
        .map_err(|error| format!("ocr.page_render_failed：无法加载 PDF：{error}"))?;
    if document
        .IsPasswordProtected()
        .map_err(|error| format!("ocr.pdf_encrypted：无法检查 PDF 权限：{error}"))?
    {
        return Err("ocr.pdf_encrypted：PDF 受密码保护，请提供有权限访问的文件".to_owned());
    }
    let count = document
        .PageCount()
        .map_err(|error| format!("ocr.page_render_failed：无法读取页数：{error}"))?;
    if count == 0 {
        return Err("ocr.file_corrupt：PDF 没有可处理页面".to_owned());
    }
    if count > OCR_MAX_PDF_PAGES {
        return Err(format!(
            "ocr.resource_limit：PDF 共 {count} 页，首期最多处理 {OCR_MAX_PDF_PAGES} 页"
        ));
    }
    let mut pages = Vec::new();
    let mut blocks = Vec::new();
    let mut language = String::new();
    for index in 0..count {
        match render_one_pdf_page(&document, index, run_id, asset_dir) {
            Ok((page, mut page_blocks, detected_language)) => {
                if language.is_empty() {
                    language = detected_language;
                }
                pages.push(page);
                blocks.append(&mut page_blocks);
            }
            Err(error) => pages.push(OcrPageRecord {
                id: format!("ocr-page-{}", index + 1),
                page_number: index + 1,
                page_kind: "unreadable".to_owned(),
                width: 0,
                height: 0,
                render_dpi: OCR_RENDER_DPI,
                confidence: None,
                status: "failed".to_owned(),
                preview_asset_path: String::new(),
                warnings: vec![error],
            }),
        }
    }
    Ok((pages, blocks, language))
}

#[cfg(windows)]
fn render_one_pdf_page(
    document: &windows::Data::Pdf::PdfDocument,
    index: u32,
    run_id: &str,
    asset_dir: &Path,
) -> Result<(OcrPageRecord, Vec<OcrBlockRecord>, String), String> {
    use windows::Data::Pdf::PdfPageRenderOptions;
    use windows::Storage::Streams::InMemoryRandomAccessStream;

    let page = document.GetPage(index).map_err(|error| {
        format!(
            "ocr.page_render_failed：第 {} 页无法打开：{error}",
            index + 1
        )
    })?;
    let size = page.Size().map_err(|error| {
        format!(
            "ocr.page_render_failed：第 {} 页尺寸读取失败：{error}",
            index + 1
        )
    })?;
    let width = ((size.Width.max(1.0) * f32::from(OCR_RENDER_DPI as u16) / 72.0).round() as u32)
        .clamp(800, 3_600);
    let options = PdfPageRenderOptions::new()
        .map_err(|error| format!("ocr.page_render_failed：渲染选项创建失败：{error}"))?;
    options
        .SetDestinationWidth(width)
        .map_err(|error| format!("ocr.page_render_failed：渲染宽度设置失败：{error}"))?;
    let output = InMemoryRandomAccessStream::new()
        .map_err(|error| format!("ocr.page_render_failed：输出流创建失败：{error}"))?;
    page.RenderWithOptionsToStreamAsync(&output, &options)
        .map_err(|error| {
            format!(
                "ocr.page_render_failed：第 {} 页渲染失败：{error}",
                index + 1
            )
        })?
        .join()
        .map_err(|error| {
            format!(
                "ocr.page_render_failed：第 {} 页渲染失败：{error}",
                index + 1
            )
        })?;
    output
        .Seek(0)
        .map_err(|error| format!("ocr.page_render_failed：渲染结果读取失败：{error}"))?;
    let png = read_stream(&output)?;
    let _ = page.Close();
    let (mut ocr_page, blocks, preview_bytes, language) =
        recognize_page(&png, index + 1, OCR_RENDER_DPI, "scanned_image")?;
    ocr_page.preview_asset_path = save_page_asset(asset_dir, run_id, index + 1, &preview_bytes)?;
    Ok((ocr_page, blocks, language))
}

#[cfg(not(windows))]
fn render_pdf_pages(
    _bytes: &[u8],
    _run_id: &str,
    _asset_dir: &Path,
) -> Result<(Vec<OcrPageRecord>, Vec<OcrBlockRecord>, String), String> {
    Err("ocr.engine_unavailable：当前平台未接入本地 OCR 引擎".to_owned())
}

#[cfg(windows)]
fn recognize_page(
    image_bytes: &[u8],
    page_number: u32,
    render_dpi: u32,
    page_kind: &str,
) -> Result<OcrPageWithBlocks, String> {
    let options = ImageOptions {
        max_long_edge: OCR_MAX_LONG_EDGE,
        max_pixels: 40_000_000,
        ..ImageOptions::default()
    };
    let meta = ImageMeta {
        file_name: None,
        source_url: None,
        declared_mime: None,
        locale_hint: Some("zh-CN"),
    };
    let normalized = preprocess(image_bytes, &meta, &options).map_err(|failure| {
        format!(
            "ocr.image_decode_failed：{}",
            failure.detail.as_deref().unwrap_or(failure.code.as_str())
        )
    })?;

    use windows::Graphics::Imaging::BitmapDecoder;
    let engine = create_engine()?;
    let stream = stream_from_bytes(&normalized.bytes)?;
    let decoder = BitmapDecoder::CreateAsync(&stream)
        .map_err(|error| format!("ocr.image_decode_failed：{error}"))?
        .join()
        .map_err(|error| format!("ocr.image_decode_failed：{error}"))?;
    let bitmap = decoder
        .GetSoftwareBitmapAsync()
        .map_err(|error| format!("ocr.image_decode_failed：{error}"))?
        .join()
        .map_err(|error| format!("ocr.image_decode_failed：{error}"))?;
    let result = engine
        .RecognizeAsync(&bitmap)
        .map_err(|error| format!("ocr.engine_unavailable：Windows OCR 调用失败：{error}"))?
        .join()
        .map_err(|error| format!("ocr.engine_unavailable：Windows OCR 识别失败：{error}"))?;
    let _ = bitmap.Close();
    let lines = result
        .Lines()
        .map_err(|error| format!("ocr.engine_unavailable：读取 OCR 行失败：{error}"))?;
    let mut blocks = Vec::new();
    for index in 0..lines
        .Size()
        .map_err(|error| format!("ocr.engine_unavailable：读取 OCR 行数失败：{error}"))?
    {
        let line = lines
            .GetAt(index)
            .map_err(|error| format!("ocr.engine_unavailable：读取 OCR 行失败：{error}"))?;
        let text = line
            .Text()
            .map_err(|error| format!("ocr.engine_unavailable：读取 OCR 文本失败：{error}"))?
            .to_string()
            .trim()
            .to_owned();
        if text.is_empty() {
            continue;
        }
        let mut min_x = f32::MAX;
        let mut min_y = f32::MAX;
        let mut max_x = 0.0f32;
        let mut max_y = 0.0f32;
        if let Ok(words) = line.Words()
            && let Ok(word_count) = words.Size()
        {
            for word_index in 0..word_count {
                if let Ok(word) = words.GetAt(word_index)
                    && let Ok(rect) = word.BoundingRect()
                {
                    min_x = min_x.min(rect.X);
                    min_y = min_y.min(rect.Y);
                    max_x = max_x.max(rect.X + rect.Width);
                    max_y = max_y.max(rect.Y + rect.Height);
                }
            }
        }
        let bbox = (max_x > min_x && max_y > min_y).then_some(BoundingBoxRecord {
            x: min_x,
            y: min_y,
            width: max_x - min_x,
            height: max_y - min_y,
        });
        blocks.push(OcrBlockRecord {
            id: format!("ocr-block-{page_number}-{index}"),
            page_number,
            block_type: if index == 0 && text.chars().count() <= 60 {
                "title".to_owned()
            } else {
                "paragraph".to_owned()
            },
            raw_text: text.clone(),
            text,
            confidence: None,
            bbox,
            reading_order: index,
            needs_review: true,
            manually_verified: false,
        });
    }
    let language = engine
        .RecognizerLanguage()
        .ok()
        .and_then(|language| language.LanguageTag().ok())
        .map(|tag| tag.to_string())
        .unwrap_or_else(|| "unknown".to_owned());
    let page = OcrPageRecord {
        id: format!("ocr-page-{page_number}"),
        page_number,
        page_kind: page_kind.to_owned(),
        width: normalized.width,
        height: normalized.height,
        render_dpi,
        confidence: None,
        status: "reviewing".to_owned(),
        preview_asset_path: String::new(),
        warnings: vec!["OCR 引擎未提供页面置信度".to_owned()],
    };
    Ok((page, blocks, normalized.bytes, language))
}

type OcrPageWithBlocks = (OcrPageRecord, Vec<OcrBlockRecord>, Vec<u8>, String);

#[cfg(not(windows))]
fn recognize_page(
    _image_bytes: &[u8],
    _page_number: u32,
    _render_dpi: u32,
    _page_kind: &str,
) -> Result<OcrPageWithBlocks, String> {
    Err("ocr.engine_unavailable：当前平台未接入本地 OCR 引擎".to_owned())
}

#[cfg(windows)]
fn create_engine() -> Result<windows::Media::Ocr::OcrEngine, String> {
    use windows::Globalization::Language;
    use windows::Media::Ocr::OcrEngine;

    if let Ok(engine) = OcrEngine::TryCreateFromUserProfileLanguages() {
        return Ok(engine);
    }
    for tag in ["zh-Hans", "zh-Hant", "en-US"] {
        if let Ok(language) = Language::CreateLanguage(&tag.into())
            && let Ok(engine) = OcrEngine::TryCreateFromLanguage(&language)
        {
            return Ok(engine);
        }
    }
    if let Ok(languages) = OcrEngine::AvailableRecognizerLanguages()
        && let Ok(size) = languages.Size()
    {
        for index in 0..size {
            if let Ok(language) = languages.GetAt(index)
                && let Ok(engine) = OcrEngine::TryCreateFromLanguage(&language)
            {
                return Ok(engine);
            }
        }
    }
    Err("ocr.language_model_missing：Windows 未安装可用的 OCR 语言包".to_owned())
}

#[cfg(windows)]
fn stream_from_bytes(
    bytes: &[u8],
) -> Result<windows::Storage::Streams::InMemoryRandomAccessStream, String> {
    use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream};

    let stream = InMemoryRandomAccessStream::new()
        .map_err(|error| format!("ocr.engine_unavailable：内存流创建失败：{error}"))?;
    let writer = DataWriter::new()
        .map_err(|error| format!("ocr.engine_unavailable：数据写入器创建失败：{error}"))?;
    writer
        .WriteBytes(bytes)
        .map_err(|error| format!("ocr.engine_unavailable：页面写入失败：{error}"))?;
    let buffer = writer
        .DetachBuffer()
        .map_err(|error| format!("ocr.engine_unavailable：页面缓冲失败：{error}"))?;
    let output = stream
        .GetOutputStreamAt(0)
        .map_err(|error| format!("ocr.engine_unavailable：输出流定位失败：{error}"))?;
    output
        .WriteAsync(&buffer)
        .map_err(|error| format!("ocr.engine_unavailable：页面提交失败：{error}"))?
        .join()
        .map_err(|error| format!("ocr.engine_unavailable：页面提交失败：{error}"))?;
    output
        .FlushAsync()
        .map_err(|error| format!("ocr.engine_unavailable：页面刷新失败：{error}"))?
        .join()
        .map_err(|error| format!("ocr.engine_unavailable：页面刷新失败：{error}"))?;
    let _ = output.Close();
    let _ = writer.Close();
    stream
        .Seek(0)
        .map_err(|error| format!("ocr.engine_unavailable：页面读取定位失败：{error}"))?;
    Ok(stream)
}

#[cfg(windows)]
fn read_stream(
    stream: &windows::Storage::Streams::InMemoryRandomAccessStream,
) -> Result<Vec<u8>, String> {
    use windows::Storage::Streams::DataReader;

    let size = stream
        .Size()
        .map_err(|error| format!("ocr.page_render_failed：渲染结果大小读取失败：{error}"))?;
    if size == 0 || size > 40 * 1024 * 1024 {
        return Err("ocr.resource_limit：页面渲染结果为空或超过 40 MB".to_owned());
    }
    let reader = DataReader::CreateDataReader(stream)
        .map_err(|error| format!("ocr.page_render_failed：结果读取器创建失败：{error}"))?;
    let loaded = reader
        .LoadAsync(size.min(u64::from(u32::MAX)) as u32)
        .map_err(|error| format!("ocr.page_render_failed：渲染结果加载失败：{error}"))?
        .join()
        .map_err(|error| format!("ocr.page_render_failed：渲染结果加载失败：{error}"))?;
    let mut bytes = vec![0u8; loaded as usize];
    reader
        .ReadBytes(&mut bytes)
        .map_err(|error| format!("ocr.page_render_failed：渲染结果读取失败：{error}"))?;
    let _ = reader.Close();
    Ok(bytes)
}

fn asset_key(run_id: &str, page_number: u32) -> String {
    format!("runs/{run_id}/page-{page_number}.jpg")
}

fn save_page_asset(
    asset_dir: &Path,
    run_id: &str,
    page_number: u32,
    bytes: &[u8],
) -> Result<String, String> {
    fs::create_dir_all(asset_dir)
        .map_err(|error| format!("ocr.resource_limit：无法创建 OCR 页面目录：{error}"))?;
    let path: PathBuf = asset_dir.join(format!("page-{page_number}.jpg"));
    fs::write(&path, bytes)
        .map_err(|error| format!("ocr.resource_limit：无法保存 OCR 页面预览：{error}"))?;
    Ok(asset_key(run_id, page_number))
}

fn save_original_asset(asset_dir: &Path, file_name: &str, bytes: &[u8]) -> Result<String, String> {
    fs::create_dir_all(asset_dir)
        .map_err(|error| format!("ocr.resource_limit：无法创建原始资料目录：{error}"))?;
    let extension = extension(file_name);
    let file_name = if extension.is_empty() {
        "source.bin".to_owned()
    } else {
        format!("source.{extension}")
    };
    let path = asset_dir.join(file_name);
    fs::write(&path, bytes)
        .map_err(|error| format!("ocr.resource_limit：无法保存 OCR 原始资料：{error}"))?;
    Ok(path.display().to_string())
}

fn extension(name: &str) -> String {
    name.rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn file_stem(name: &str) -> String {
    Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .unwrap_or("OCR 资料")
        .to_owned()
}

fn new_ocr_id() -> String {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    format!("ocr-{stamp}")
}

fn windows_version() -> String {
    std::env::var("OS").unwrap_or_else(|_| "Windows".to_owned())
}
