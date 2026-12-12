//! OCR 页面预览与原始资料的安全读取边界。
//!
//! 前端不持有任何磁盘路径：它只拿 previewId + pageNumber 调 ocr_page_asset 命令，
//! 由本模块把「资料库里的相对 assetKey」解析成「asset 根目录下的真实文件」。
//!
//! 三条硬边界：
//!
//! 1. assetKey 必须是 runs/<run>/page-N.jpg 形状，逐段校验，不接受任何路径穿越；
//! 2. run id 必须由本进程生成（ocr-<毫秒时间戳>），不接受外部传入的任意目录名；
//! 3. 读取结果必须仍落在 asset 根目录之内（canonicalize 后二次校验）。

use std::fs;
use std::path::{Component, Path, PathBuf};

/// 页面或原始资料不存在、不可读。
pub const ERR_UNAVAILABLE: &str = "ocr.asset_unavailable";
/// 请求越界：run id 或 assetKey 不符合本模块的形状约束。
pub const ERR_OUT_OF_SCOPE: &str = "ocr.asset_out_of_scope";

/// 页面预览相对路径前缀。
const RUNS_PREFIX: &str = "runs";
/// 原始资料相对路径前缀。
const ORIGINALS_PREFIX: &str = "originals";
/// 页面预览固定扩展名。
const PAGE_EXTENSION: &str = "jpg";
/// 单个页面预览的读取上限，防止异常文件撑爆 IPC 响应。
const MAX_PAGE_ASSET_BYTES: u64 = 32 * 1024 * 1024;

/// run id 是否由本进程 OCR 流程生成：ocr-<十进制毫秒时间戳>。
///
/// 只接受 ASCII 数字后缀，因此天然不含分隔符、空白与大小写歧义。
pub fn validate_run_id(run_id: &str) -> bool {
    let Some(stamp) = run_id.strip_prefix("ocr-") else {
        return false;
    };
    !stamp.is_empty() && stamp.bytes().all(|byte| byte.is_ascii_digit())
}

/// assetKey 是否为合法相对键。
///
/// 接受两种形状：
/// - runs/<run>/page-<N>.jpg （页面预览）
/// - originals/<run>/source.<ext> （原始资料）
///
/// 逐段校验：只允许 Normal 组件，不允许 ..、绝对路径、盘符与任何分隔符歧义。
pub fn validate_asset_key(key: &str) -> bool {
    let trimmed = key.trim();
    if trimmed.is_empty() || trimmed.len() > 200 || trimmed.contains('\\') {
        return false;
    }
    let path = Path::new(trimmed);
    if path.is_absolute() {
        return false;
    }
    let mut segments = path.components();
    let (Some(Component::Normal(prefix)), Some(Component::Normal(run))) =
        (segments.next(), segments.next())
    else {
        return false;
    };
    let (Some(Component::Normal(file)), None) = (segments.next(), segments.next()) else {
        return false;
    };
    let (Some(prefix), Some(run), Some(file)) = (prefix.to_str(), run.to_str(), file.to_str())
    else {
        return false;
    };
    if !validate_run_id(run) {
        return false;
    }
    match prefix {
        RUNS_PREFIX => is_page_file(file),
        ORIGINALS_PREFIX => is_source_file(file),
        _ => false,
    }
}

/// page-<N>.jpg，N 为不含前导零歧义的正整数。
fn is_page_file(file: &str) -> bool {
    let Some(number) = file
        .strip_prefix("page-")
        .and_then(|value| value.strip_suffix(&format!(".{PAGE_EXTENSION}")))
    else {
        return false;
    };
    !number.is_empty()
        && !number.starts_with('0')
        && number.bytes().all(|byte| byte.is_ascii_digit())
}

/// source.<ext>，扩展名只允许字母数字。
fn is_source_file(file: &str) -> bool {
    let Some(extension) = file
        .strip_prefix("source.")
        .filter(|value| !value.is_empty())
    else {
        return false;
    };
    extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// 把 assetKey 解析为根目录下的真实文件并读取字节。
///
/// 失败一律返回 ERR_UNAVAILABLE，不回显磁盘路径，避免把本机目录结构暴露给前端。
pub fn read_page_asset_key(root: &Path, key: &str) -> Result<Vec<u8>, String> {
    if !validate_asset_key(key) {
        return Err(ERR_OUT_OF_SCOPE.to_owned());
    }
    let path = root.join(key.trim());
    let metadata = fs::metadata(&path).map_err(|_| ERR_UNAVAILABLE.to_owned())?;
    if !metadata.is_file() || metadata.len() > MAX_PAGE_ASSET_BYTES {
        return Err(ERR_UNAVAILABLE.to_owned());
    }
    // 二次校验：解析符号链接后仍须落在根目录之内。
    let canonical_root = fs::canonicalize(root).map_err(|_| ERR_UNAVAILABLE.to_owned())?;
    let canonical_path = fs::canonicalize(&path).map_err(|_| ERR_UNAVAILABLE.to_owned())?;
    if !canonical_path.starts_with(&canonical_root) {
        return Err(ERR_OUT_OF_SCOPE.to_owned());
    }
    fs::read(&canonical_path).map_err(|_| ERR_UNAVAILABLE.to_owned())
}

/// 把历史数据中的绝对磁盘路径迁移为相对 assetKey。
///
/// 返回是否改动了任何记录。旧版本把预览图与原始资料的绝对路径直接写进数据库，
/// 一旦用户移动安装目录就会失效；这里按 run id 重建相对键。
pub fn migrate_legacy_assets(data: &mut crate::model::StoreData, root: &Path) -> bool {
    let mut changed = false;
    for preview in &mut data.previews {
        if !validate_run_id(&preview.ocr_run_id) {
            continue;
        }
        for page in &mut preview.ocr_pages {
            let stored = page.preview_asset_path.trim().to_owned();
            if stored.is_empty() || validate_asset_key(&stored) {
                continue;
            }
            let migrated = format!(
                "{RUNS_PREFIX}/{}/page-{}.{PAGE_EXTENSION}",
                preview.ocr_run_id, page.page_number
            );
            if root.join(&migrated).is_file() {
                page.preview_asset_path = migrated;
                changed = true;
            }
        }
        let stored = preview.source_asset_path.trim().to_owned();
        if stored.is_empty() || validate_asset_key(&stored) {
            continue;
        }
        if let Some(migrated) = legacy_source_key(root, &preview.ocr_run_id, &stored) {
            preview.source_asset_path = migrated;
            changed = true;
        }
    }
    changed
}

/// 在 originals/<run>/ 下找到与历史绝对路径同名的原始资料，返回相对键。
///
/// 历史路径可能来自 Windows（含 `\`），因此不能依赖 `Path::file_name`：
/// 在非 Windows 平台上它不把反斜杠当分隔符，会把整条路径当成文件名。
fn legacy_source_key(root: &Path, run_id: &str, legacy: &str) -> Option<String> {
    let file_name = legacy
        .rsplit(['/', '\\'])
        .next()
        .filter(|value| !value.is_empty())?;
    if !is_source_file(file_name) {
        return None;
    }
    let key = format!("{ORIGINALS_PREFIX}/{run_id}/{file_name}");
    root.join(&key).is_file().then_some(key)
}

/// 供宿主删除某个 run 的全部落盘资源。
pub fn remove_run_assets(root: &Path, run_id: &str) {
    if !validate_run_id(run_id) {
        return;
    }
    for prefix in [RUNS_PREFIX, ORIGINALS_PREFIX] {
        let directory: PathBuf = root.join(prefix).join(run_id);
        if directory.starts_with(root) {
            let _ = fs::remove_dir_all(directory);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_id_must_be_process_generated() {
        assert!(validate_run_id("ocr-1733999999999"));
        assert!(!validate_run_id("ocr-"));
        assert!(!validate_run_id("ocr-12a"));
        assert!(!validate_run_id("ocr-1/2"));
        assert!(!validate_run_id("run-1"));
        assert!(!validate_run_id("../ocr-1"));
    }

    #[test]
    fn asset_key_accepts_only_known_shapes() {
        assert!(validate_asset_key("runs/ocr-1/page-2.jpg"));
        assert!(validate_asset_key("originals/ocr-1/source.pdf"));
        assert!(validate_asset_key("originals/ocr-1/source.bin"));
        assert!(!validate_asset_key("runs/ocr-1/page-0.jpg"));
        assert!(!validate_asset_key("runs/ocr-1/page-02.jpg"));
        assert!(!validate_asset_key("runs/ocr-1/page-2.png"));
        assert!(!validate_asset_key("runs/ocr-1/page-2.jpg/extra"));
        assert!(!validate_asset_key("runs/ocr-1/../../secret.jpg"));
        assert!(!validate_asset_key("../runs/ocr-1/page-2.jpg"));
        assert!(!validate_asset_key("runs/other-1/page-2.jpg"));
        assert!(!validate_asset_key("secret/ocr-1/page-2.jpg"));
        assert!(!validate_asset_key("originals/ocr-1/source.pdf.exe"));
        assert!(!validate_asset_key("originals/ocr-1/source."));
        assert!(!validate_asset_key("runs\\ocr-1\\page-2.jpg"));
        assert!(!validate_asset_key("/runs/ocr-1/page-2.jpg"));
        assert!(!validate_asset_key(""));
    }

    #[test]
    fn read_rejects_out_of_scope_key() {
        let root = std::env::temp_dir().join(format!("sc-ocr-assets-{}", std::process::id()));
        let _ = fs::create_dir_all(&root);
        assert_eq!(
            read_page_asset_key(&root, "../secret.jpg").expect_err("traversal must fail"),
            ERR_OUT_OF_SCOPE
        );
        assert_eq!(
            read_page_asset_key(&root, "runs/ocr-1/page-1.jpg").expect_err("missing file"),
            ERR_UNAVAILABLE
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn read_returns_bytes_for_valid_key() {
        let root = std::env::temp_dir().join(format!("sc-ocr-assets-read-{}", std::process::id()));
        let page_dir = root.join(RUNS_PREFIX).join("ocr-1");
        fs::create_dir_all(&page_dir).unwrap_or_else(|error| panic!("{error}"));
        fs::write(page_dir.join("page-1.jpg"), b"jpeg-bytes")
            .unwrap_or_else(|error| panic!("{error}"));
        let bytes = read_page_asset_key(&root, "runs/ocr-1/page-1.jpg")
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(bytes, b"jpeg-bytes");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn legacy_absolute_paths_migrate_to_relative_keys() {
        let root =
            std::env::temp_dir().join(format!("sc-ocr-assets-migrate-{}", std::process::id()));
        fs::create_dir_all(root.join(RUNS_PREFIX).join("ocr-7"))
            .unwrap_or_else(|error| panic!("{error}"));
        fs::create_dir_all(root.join(ORIGINALS_PREFIX).join("ocr-7"))
            .unwrap_or_else(|error| panic!("{error}"));
        fs::write(
            root.join(RUNS_PREFIX).join("ocr-7").join("page-3.jpg"),
            b"p",
        )
        .unwrap_or_else(|error| panic!("{error}"));
        fs::write(
            root.join(ORIGINALS_PREFIX).join("ocr-7").join("source.pdf"),
            b"s",
        )
        .unwrap_or_else(|error| panic!("{error}"));

        let mut data = crate::model::empty_data();
        data.previews.push(crate::model::PreviewRecord {
            id: "p1".to_owned(),
            file_name: "scan.pdf".to_owned(),
            source_platform: "本地文件".to_owned(),
            source_location: "scan.pdf".to_owned(),
            format: "PDF".to_owned(),
            title: "扫描件".to_owned(),
            author: String::new(),
            language: "zh".to_owned(),
            confidence: 90,
            block_count: 0,
            char_count: 0,
            input_bytes: 0,
            blocks: Vec::new(),
            excerpt: String::new(),
            content: String::new(),
            warnings: Vec::new(),
            candidates: Vec::new(),
            ocr_pages: vec![crate::model::OcrPageRecord {
                id: "ocr-page-3".to_owned(),
                page_number: 3,
                page_kind: "scanned_pdf".to_owned(),
                width: 100,
                height: 100,
                render_dpi: 220,
                confidence: None,
                status: "reviewing".to_owned(),
                preview_asset_path: "C:\\Users\\someone\\runs\\ocr-7\\page-3.jpg".to_owned(),
                warnings: Vec::new(),
            }],
            ocr_blocks: Vec::new(),
            ocr_run_id: "ocr-7".to_owned(),
            ocr_engine_version: String::new(),
            ocr_model_version: String::new(),
            source_asset_path: "D:\\old\\originals\\ocr-7\\source.pdf".to_owned(),
            source_hash: String::new(),
            parse_status: "parsed".to_owned(),
            target_node_id: String::new(),
        });

        assert!(migrate_legacy_assets(&mut data, &root));
        assert_eq!(
            data.previews[0].ocr_pages[0].preview_asset_path,
            "runs/ocr-7/page-3.jpg"
        );
        assert_eq!(
            data.previews[0].source_asset_path,
            "originals/ocr-7/source.pdf"
        );
        // 幂等：再次迁移不应产生改动。
        assert!(!migrate_legacy_assets(&mut data, &root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn remove_run_assets_ignores_foreign_run_ids() {
        let root = std::env::temp_dir().join(format!("sc-ocr-assets-rm-{}", std::process::id()));
        let page_dir = root.join(RUNS_PREFIX).join("ocr-9");
        fs::create_dir_all(&page_dir).unwrap_or_else(|error| panic!("{error}"));
        fs::write(page_dir.join("page-1.jpg"), b"p").unwrap_or_else(|error| panic!("{error}"));
        remove_run_assets(&root, "../escape");
        assert!(page_dir.join("page-1.jpg").is_file());
        remove_run_assets(&root, "ocr-9");
        assert!(!page_dir.exists());
        let _ = fs::remove_dir_all(&root);
    }
}
