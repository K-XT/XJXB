//! 流水线分段验证夹具：F2 解析（source_parse）与 A8 检索（sc-index）。
//!
//! 运行：`cargo run -p sc-tools --example pipeline_check`
//! 只读 `fixtures/**`；所有输出键名保持 ASCII，便于在 CP936 控制台排查。
use std::fs;
use std::path::{Path, PathBuf};

use sc_index::api::{Index, IndexDoc, Query, SearchResult};
use sc_tools::{
    ObservationLimits, SourceIngestArgs, SourceParseArgs, SourcePayload, ToolArgs, ToolName,
    ToolOutcome, invoke, source_ingest, source_parse,
};

fn fixture_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("fixtures")
}

fn file_name_of(relative: &str) -> &str {
    relative.rsplit('/').next().unwrap_or(relative)
}

fn content_type_for(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.ends_with(".html") || lower.ends_with(".htm") {
        Some("text/html")
    } else if lower.ends_with(".pdf") {
        Some("application/pdf")
    } else if lower.ends_with(".docx") {
        Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document")
    } else if lower.ends_with(".doc") {
        Some("application/msword")
    } else if lower.ends_with(".md") || lower.ends_with(".markdown") {
        Some("text/markdown")
    } else {
        None
    }
}

/// 解析单个网页/文本夹具，打印一行结果；成功时返回正文文本供检索阶段复用。
fn run_parse(relative: &str, limits: &ObservationLimits) -> Option<String> {
    let path = fixture_root().join(relative);
    let file_name = file_name_of(relative);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!(
                "FILE={} RESULT=err CODE=io.read DETAIL={}",
                file_name,
                error.kind()
            );
            return None;
        }
    };
    let url = format!("fixture://{relative}");
    let args = SourceParseArgs {
        bytes: &bytes,
        url: Some(url.as_str()),
        content_type: content_type_for(file_name),
        options: None,
    };
    match source_parse(args, *limits) {
        ToolOutcome::Ok(result) => {
            let format = result.stats.format.unwrap_or("-");
            println!(
                "FILE={} RESULT=ok FORMAT={} CHARS={} BLOCKS={} CONF={} WARN={}",
                file_name,
                format,
                result.stats.chars_out,
                result.stats.blocks_out,
                result.confidence.unwrap_or(0),
                result.warnings.len()
            );
            result.text
        }
        ToolOutcome::Err(error) => {
            println!(
                "FILE={} RESULT=err CODE={} FIELD={}",
                file_name,
                error.code,
                error.field.as_deref().unwrap_or("-")
            );
            None
        }
    }
}

/// 解析单个文档夹具（PDF/DOCX/MD），额外输出 NEEDS_OCR 观测项。
fn run_document(relative: &str, limits: &ObservationLimits) -> bool {
    let path = fixture_root().join(relative);
    let file_name = file_name_of(relative);
    let bytes = match fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!(
                "FILE={} RESULT=err CODE=io.read NEEDS_OCR=n/a DETAIL={}",
                file_name,
                error.kind()
            );
            return false;
        }
    };
    let url = format!("fixture://{relative}");
    let args = SourceParseArgs {
        bytes: &bytes,
        url: Some(url.as_str()),
        content_type: content_type_for(file_name),
        options: None,
    };
    match source_parse(args, *limits) {
        ToolOutcome::Ok(result) => {
            let format = result.stats.format.unwrap_or("-");
            let needs_ocr = match result.stats.needs_ocr {
                Some(true) => "true",
                Some(false) => "false",
                None => "n/a",
            };
            let warning_codes = if result.warnings.is_empty() {
                "-".to_owned()
            } else {
                result
                    .warnings
                    .iter()
                    .map(|warning| warning.code)
                    .collect::<Vec<_>>()
                    .join("|")
            };
            println!(
                "FILE={} RESULT=ok FORMAT={} CHARS={} BLOCKS={} NEEDS_OCR={} WARN={} WARN_CODES={}",
                file_name,
                format,
                result.stats.chars_out,
                result.stats.blocks_out,
                needs_ocr,
                result.warnings.len(),
                warning_codes
            );
            true
        }
        ToolOutcome::Err(error) => {
            println!(
                "FILE={} RESULT=err CODE={} NEEDS_OCR=n/a FIELD={}",
                file_name,
                error.code,
                error.field.as_deref().unwrap_or("-")
            );
            false
        }
    }
}

fn run_group(
    group: &str,
    relatives: &[&str],
    limits: &ObservationLimits,
) -> (usize, usize, Vec<(String, String)>) {
    let mut ok = 0_usize;
    let mut err = 0_usize;
    let mut documents = Vec::new();
    for relative in relatives {
        match run_parse(relative, limits) {
            Some(text) => {
                ok += 1;
                documents.push((file_name_of(relative).to_owned(), text));
            }
            None => err += 1,
        }
    }
    println!("GROUP={group} ok={ok} err={err}");
    (ok, err, documents)
}

fn run_document_group(
    group: &str,
    relatives: &[&str],
    limits: &ObservationLimits,
) -> (usize, usize) {
    let mut ok = 0_usize;
    let mut err = 0_usize;
    for relative in relatives {
        if run_document(relative, limits) {
            ok += 1;
        } else {
            err += 1;
        }
    }
    println!("GROUP={group} ok={ok} err={err}");
    (ok, err)
}

fn head_chars(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn flag(value: bool) -> &'static str {
    if value { "T" } else { "F" }
}

fn fields_label(fields: &sc_index::api::Fields) -> String {
    format!(
        "text={},canonical={},alias={},tag={}",
        flag(fields.text),
        flag(fields.canonical),
        flag(fields.alias),
        flag(fields.tag)
    )
}

fn print_hits(label: &str, result: &SearchResult) {
    println!("{label} RESULT=ok HITS={}", result.hits.len());
    for (position, hit) in result.hits.iter().enumerate() {
        println!(
            "{} HIT={} DOC={} SCORE={} FIELDS={} TERMS={}",
            label,
            position + 1,
            hit.doc_id,
            hit.score,
            fields_label(&hit.fields),
            hit.matched_terms.join("|")
        );
    }
}

/// 读取期望 JSON 中某个字符串数组（仅处理 `"key": [ "..." ]` 这一固定结构）。
fn json_string_array(json: &str, key: &str) -> Vec<String> {
    let pattern = format!("\"{key}\"");
    let Some(key_position) = json.find(&pattern) else {
        return Vec::new();
    };
    let tail = &json[key_position + pattern.len()..];
    let Some(bracket_offset) = tail.find('[') else {
        return Vec::new();
    };
    let array = &tail[bracket_offset + 1..];
    let mut values = Vec::new();
    let mut current = String::new();
    let mut in_string = false;
    let mut escaped = false;
    for character in array.chars() {
        if in_string {
            if escaped {
                current.push(character);
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == '"' {
                in_string = false;
                values.push(std::mem::take(&mut current));
            } else {
                current.push(character);
            }
        } else if character == '"' {
            in_string = true;
        } else if character == ']' {
            break;
        }
    }
    values
}

/// 对照 `fixtures/web/expected/*.json` 的 must_include / must_exclude 字段。
fn check_expected(documents: &[(String, String)]) {
    for (file_name, text) in documents {
        let stem = file_name
            .strip_suffix(".html")
            .unwrap_or(file_name.as_str());
        let path = fixture_root()
            .join("web")
            .join("expected")
            .join(format!("{stem}.json"));
        let json = match fs::read_to_string(&path) {
            Ok(json) => json,
            Err(error) => {
                println!(
                    "EXPECT FILE={} RESULT=skip CODE=io.read DETAIL={}",
                    file_name,
                    error.kind()
                );
                continue;
            }
        };
        let must_include = json_string_array(&json, "must_include");
        let must_exclude = json_string_array(&json, "must_exclude");
        let include_hit = must_include
            .iter()
            .filter(|needle| text.contains(needle.as_str()))
            .count();
        let exclude_present = must_exclude
            .iter()
            .filter(|needle| text.contains(needle.as_str()))
            .count();
        let verdict = if include_hit == must_include.len() && exclude_present == 0 {
            "ok"
        } else {
            "mismatch"
        };
        println!(
            "EXPECT FILE={} INCLUDE={}/{} EXCLUDE_PRESENT={}/{} RESULT={}",
            file_name,
            include_hit,
            must_include.len(),
            exclude_present,
            must_exclude.len(),
            verdict
        );
    }
}

fn check_index(documents: &[(String, String)]) {
    let mut index_docs = Vec::new();
    for (file_name, text) in documents.iter().take(3) {
        index_docs.push(IndexDoc::new(file_name.as_str(), text.as_str(), &[]));
    }
    let index = match Index::build(&index_docs) {
        Ok(index) => index,
        Err(error) => {
            println!("INDEX RESULT=err CODE={}", error.code.as_str());
            return;
        }
    };
    println!(
        "INDEX RESULT=ok DOCS={} TERMS={}",
        index.len(),
        index.terms_indexed()
    );
    let query_text = match documents.first() {
        Some((_, text)) => head_chars(text, 200),
        None => {
            println!("QUERY_TEXT RESULT=skip CODE=no_document");
            return;
        }
    };
    match index.query(&Query::new(query_text.as_str(), 3)) {
        Ok(result) => print_hits("QUERY_TEXT", &result),
        Err(error) => println!("QUERY_TEXT RESULT=err CODE={}", error.code.as_str()),
    }
    let terms = ["解析器", "模块", "构建"];
    match index.query(&Query::from_terms(terms.as_slice(), 3)) {
        Ok(result) => print_hits("QUERY_TERMS", &result),
        Err(error) => println!("QUERY_TERMS RESULT=err CODE={}", error.code.as_str()),
    }
    println!("SIMILARITY_API=none REASON=no_public_similarity_fn_in_sc_index_api");
}

fn opt_u64(value: Option<u64>) -> String {
    match value {
        Some(limit) => limit.to_string(),
        None => "n/a".to_owned(),
    }
}

fn check_tool_contract(limits: &ObservationLimits) {
    let html = "<html><body><p>contract check</p></body></html>";
    let normal = SourceIngestArgs {
        url: "fixture://web/tech_blog.html",
        payload: SourcePayload::Html(html),
        content_type: Some("text/html"),
        format_hint: Some("html"),
    };
    match source_ingest(normal, *limits) {
        ToolOutcome::Ok(result) => {
            let code = result
                .source_registration
                .as_ref()
                .map(|registration| registration.result_code)
                .unwrap_or("-");
            println!("INGEST_NORMAL RESULT=ok CODE={code}");
        }
        ToolOutcome::Err(error) => println!("INGEST_NORMAL RESULT=err CODE={}", error.code),
    }
    let long_url = format!("https://example.test/{}", "a".repeat(3_000));
    let over_limit = SourceIngestArgs {
        url: long_url.as_str(),
        payload: SourcePayload::Bytes(b"payload"),
        content_type: None,
        format_hint: None,
    };
    match source_ingest(over_limit, *limits) {
        ToolOutcome::Ok(_) => println!("INGEST_OVER_LIMIT RESULT=ok CODE=unexpected"),
        ToolOutcome::Err(error) => println!(
            "INGEST_OVER_LIMIT RESULT=err CODE={} LIMIT={}",
            error.code,
            opt_u64(error.limit)
        ),
    }
    match ToolName::from_name("bogus_tool") {
        Ok(_) => println!("INVOKE_ILLEGAL RESULT=ok CODE=unexpected"),
        Err(error) => println!("INVOKE_ILLEGAL RESULT=err CODE={}", error.code),
    }
    let bytes = match fs::read(fixture_root().join("web/tech_blog.html")) {
        Ok(bytes) => bytes,
        Err(error) => {
            println!(
                "INVOKE_VALID RESULT=skip CODE=io.read DETAIL={}",
                error.kind()
            );
            println!("IMAGE=n/a(no fixture)");
            return;
        }
    };
    let args = ToolArgs::SourceParse(SourceParseArgs {
        bytes: &bytes,
        url: Some("fixture://web/tech_blog.html"),
        content_type: Some("text/html"),
        options: None,
    });
    match invoke(args, *limits) {
        ToolOutcome::Ok(result) => println!(
            "INVOKE_VALID RESULT=ok FORMAT={} CHARS={}",
            result.stats.format.unwrap_or("-"),
            result.stats.chars_out
        ),
        ToolOutcome::Err(error) => println!("INVOKE_VALID RESULT=err CODE={}", error.code),
    }
    println!("IMAGE=n/a(no fixture)");
}

fn main() {
    let limits = ObservationLimits::default();
    let mut total_ok = 0_usize;
    let mut total_err = 0_usize;

    // 阶段 1：干净网页正文。
    let (ok, err, documents) = run_group(
        "stage1_web_clean",
        &[
            "web/tech_blog.html",
            "web/indie_blog.html",
            "web/news_portal.html",
            "web/wiki_entry.html",
            "web/docs_site.html",
        ],
        &limits,
    );
    total_ok += ok;
    total_err += err;

    // 阶段 2：其余网页类型与边界页。
    let (ok, err, _) = run_group(
        "stage2_web_edge",
        &[
            "web/forum_qna.html",
            "web/gov_notice.html",
            "web/media_column.html",
            "web/product_page.html",
            "web/wechat_long.html",
            "web/edge/login_wall.html",
            "web/edge/entities.html",
            "web/edge/footnotes.html",
            "web/edge/deep_10000.html",
        ],
        &limits,
    );
    total_ok += ok;
    total_err += err;

    // 阶段 3：PDF / DOCX / DOC / MD 文档。
    let (ok, err) = run_document_group(
        "stage3_documents",
        &[
            "docs/rt03/paper_two_column.pdf",
            "docs/rt03/scanned.pdf",
            "docs/rt03/course_notes.docx",
            "docs/rt03/notes.md",
            "docs/edge/pages_501.pdf",
            "docs/edge/deep_objects.pdf",
            "docs/edge/corrupt.pdf",
            "docs/edge/missing_document.docx",
            "docs/edge/zip_bomb.docx",
            "docs/edge/legacy.doc",
        ],
        &limits,
    );
    total_ok += ok;
    total_err += err;

    // 阶段 4：检索能力与工具契约。
    check_index(&documents);
    check_expected(&documents);
    check_tool_contract(&limits);

    println!("SUMMARY ok={total_ok} err={total_err}");
}
