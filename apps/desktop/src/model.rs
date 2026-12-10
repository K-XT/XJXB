use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(any(test, feature = "demo-fixtures"))]
use std::collections::BTreeMap;

use sc_parser::api::{Block, ParseOptions, ParseOutcome, ParseRequest};
use sc_tools::{KpExtractOptions, KpExtractOutcome, kp_extract};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::response_style::ResponseStyleRecord;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TreeNodeRecord {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub depth: u32,
    pub order_key: i64,
    pub mastery: u8,
    pub gap: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgePointRecord {
    pub id: String,
    pub node_id: String,
    pub source_id: String,
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub quote: String,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BoundingBoxRecord {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OcrBlockRecord {
    pub id: String,
    pub page_number: u32,
    pub block_type: String,
    pub text: String,
    #[serde(default)]
    pub raw_text: String,
    #[serde(default)]
    pub confidence: Option<u8>,
    #[serde(default)]
    pub bbox: Option<BoundingBoxRecord>,
    pub reading_order: u32,
    #[serde(default)]
    pub needs_review: bool,
    #[serde(default)]
    pub manually_verified: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OcrPageRecord {
    pub id: String,
    pub page_number: u32,
    pub page_kind: String,
    pub width: u32,
    pub height: u32,
    pub render_dpi: u32,
    #[serde(default)]
    pub confidence: Option<u8>,
    pub status: String,
    /// 相对 assetKey（如 `runs/<run>/page-N.jpg`）；旧数据由启动迁移转换。
    #[serde(default)]
    pub preview_asset_path: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeRevisionRecord {
    pub id: String,
    pub knowledge_id: String,
    pub revision_number: u32,
    #[serde(default)]
    pub snapshot_version: u32,
    pub old_content: Option<String>,
    pub new_content: String,
    pub operation: String,
    pub created_at_ms: u64,
    pub actor: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SourceRecord {
    pub id: String,
    pub title: String,
    pub platform: String,
    pub format: String,
    pub author: String,
    pub added_at: String,
    pub confidence: u8,
    pub char_count: usize,
    pub excerpt: String,
    pub location: String,
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub ocr_pages: Vec<OcrPageRecord>,
    #[serde(default)]
    pub ocr_blocks: Vec<OcrBlockRecord>,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub source_asset_path: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeSourceLinkRecord {
    pub id: String,
    pub kp_id: String,
    pub source_id: String,
    pub quote: String,
    #[serde(default)]
    pub block_index: usize,
    pub relation: String,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct KnowledgeEdgeRecord {
    pub id: String,
    pub from_kp_id: String,
    pub to_kp_id: String,
    pub edge_type: String,
    pub rationale: String,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DecisionLogRecord {
    pub id: String,
    pub operation: String,
    pub entity_type: String,
    pub entity_id: String,
    pub reason: String,
    pub run_id: Option<String>,
    pub created_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CandidateRecord {
    pub id: String,
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub quote: String,
    pub aliases: Vec<String>,
    pub signals: Vec<String>,
    #[serde(default = "default_candidate_origin")]
    pub origin: String,
    #[serde(default = "default_candidate_quality")]
    pub quality: String,
    #[serde(default = "default_candidate_confidence")]
    pub confidence: u8,
    #[serde(default)]
    pub block_index: usize,
    #[serde(default = "default_candidate_quality_score")]
    pub quality_score: u8,
    #[serde(default)]
    pub validation_issues: Vec<String>,
    #[serde(default)]
    pub evidence_page: Option<u32>,
}

fn default_candidate_origin() -> String {
    "legacy".to_owned()
}

fn default_candidate_quality() -> String {
    "needs_review".to_owned()
}

fn default_candidate_confidence() -> u8 {
    70
}

fn default_candidate_quality_score() -> u8 {
    60
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRecord {
    pub id: String,
    pub file_name: String,
    pub source_platform: String,
    pub source_location: String,
    pub format: String,
    pub title: String,
    pub author: String,
    pub language: String,
    pub confidence: u8,
    pub block_count: usize,
    pub char_count: usize,
    pub input_bytes: usize,
    pub blocks: Vec<String>,
    pub excerpt: String,
    #[serde(default)]
    pub content: String,
    pub warnings: Vec<String>,
    pub candidates: Vec<CandidateRecord>,
    #[serde(default)]
    pub ocr_pages: Vec<OcrPageRecord>,
    #[serde(default)]
    pub ocr_blocks: Vec<OcrBlockRecord>,
    #[serde(default)]
    pub ocr_run_id: String,
    #[serde(default)]
    pub ocr_engine_version: String,
    #[serde(default)]
    pub ocr_model_version: String,
    #[serde(default)]
    pub source_asset_path: String,
    #[serde(default)]
    pub source_hash: String,
    #[serde(default)]
    pub parse_status: String,
    #[serde(default)]
    pub target_node_id: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LlmConfigRecord {
    pub base_url: String,
    pub model: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyConfigRecord {
    pub broker_url: String,
    #[serde(default)]
    pub model: String,
}

impl Default for LlmConfigRecord {
    fn default() -> Self {
        Self {
            base_url: "https://api.deepseek.com/v1".to_owned(),
            model: "deepseek-chat".to_owned(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ReviewRecord {
    pub kp_id: String,
    pub interval_days: u32,
    pub reviews: u32,
    pub due: bool,
    pub last_rating: String,
    #[serde(default)]
    pub memory: ReviewMemoryRecord,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(rename_all = "camelCase")]
pub struct ReviewMemoryRecord {
    pub stability: f64,
    pub difficulty: f64,
    pub reps: u32,
    pub lapses: u32,
    pub last_review_ms: u64,
    pub due_at_ms: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StoreData {
    pub version: u32,
    pub mode: String,
    pub nodes: Vec<TreeNodeRecord>,
    pub knowledge_points: Vec<KnowledgePointRecord>,
    pub sources: Vec<SourceRecord>,
    #[serde(default)]
    pub kp_sources: Vec<KnowledgeSourceLinkRecord>,
    #[serde(default)]
    pub knowledge_edges: Vec<KnowledgeEdgeRecord>,
    #[serde(default)]
    pub decision_log: Vec<DecisionLogRecord>,
    pub previews: Vec<PreviewRecord>,
    pub reviews: Vec<ReviewRecord>,
    pub operations: Vec<String>,
    #[serde(default)]
    pub llm: LlmConfigRecord,
    #[serde(default)]
    pub workbuddy: WorkBuddyConfigRecord,
    #[serde(default)]
    pub response_style: ResponseStyleRecord,
    #[serde(default)]
    pub agent_runs: Vec<AgentRunRecord>,
    #[serde(default)]
    pub knowledge_revisions: Vec<KnowledgeRevisionRecord>,
    #[serde(default)]
    pub ocr_runs: Vec<OcrRunRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OcrRunRecord {
    pub id: String,
    pub preview_id: String,
    pub status: String,
    pub engine_id: String,
    pub engine_version: String,
    pub model_version: String,
    pub language_hints: Vec<String>,
    pub profile: String,
    pub started_at_ms: u64,
    pub completed_at_ms: u64,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub source_hash: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunRecord {
    pub id: String,
    pub goal: String,
    pub mode: String,
    pub summary: String,
    pub created_at: String,
    #[serde(default)]
    pub created_at_ms: u64,
    #[serde(default)]
    pub steps: Vec<AgentRunStepRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunStepRecord {
    pub seq: u8,
    pub tool: String,
    pub tool_label: String,
    pub intent: String,
    pub status: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NodeSummary {
    pub id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub depth: u32,
    pub order_key: i64,
    pub mastery: u8,
    pub gap: bool,
    pub kp_count: usize,
    pub child_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSnapshot {
    pub nodes: Vec<NodeSummary>,
    pub knowledge_points: Vec<KnowledgePointRecord>,
    pub sources: Vec<SourceRecord>,
    pub kp_sources: Vec<KnowledgeSourceLinkRecord>,
    pub previews: Vec<PreviewRecord>,
    pub reviews: Vec<ReviewRecord>,
    pub response_style: ResponseStyleRecord,
    pub knowledge_revisions: Vec<KnowledgeRevisionRecord>,
    pub ocr_runs: Vec<OcrRunRecord>,
    pub selected_node_id: String,
    pub stats: SnapshotStats,
    pub service: ServiceStatus,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SnapshotStats {
    pub node_count: usize,
    pub knowledge_count: usize,
    pub source_count: usize,
    pub due_count: usize,
    pub inbox_count: usize,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub mode: String,
    pub model_connected: bool,
    pub message: String,
    pub version: String,
    /// 当前二进制是否用 `e2e-seams` feature 编译；生产恒为 false。
    pub e2e_seams: bool,
    /// `e2e-seams` 编译且 `SC_E2E=1` 时为 true；UI 不读取。
    pub e2e_runtime_enabled: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseFileRequest {
    pub name: String,
    pub bytes: Vec<u8>,
    pub content_type: Option<String>,
    pub source_kind: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentStepView {
    pub seq: u8,
    pub tool: String,
    pub tool_label: String,
    pub intent: String,
    pub status: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentPlanView {
    pub seq: u8,
    pub intent: String,
    pub tool: String,
    #[serde(default)]
    pub role: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentRunResponse {
    pub run_id: String,
    pub state: String,
    pub termination: String,
    pub summary: String,
    pub plan: Vec<AgentPlanView>,
    pub steps: Vec<AgentStepView>,
    pub can_apply: bool,
    pub apply_label: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub warnings: Vec<String>,
}

pub fn empty_data() -> StoreData {
    StoreData {
        version: 6,
        mode: "本地工作台".to_owned(),
        nodes: vec![TreeNodeRecord {
            id: "root-personal".to_owned(),
            parent_id: None,
            title: "我的知识".to_owned(),
            depth: 1,
            order_key: 10,
            mastery: 0,
            gap: false,
        }],
        knowledge_points: Vec::new(),
        sources: Vec::new(),
        kp_sources: Vec::new(),
        knowledge_edges: Vec::new(),
        decision_log: Vec::new(),
        previews: Vec::new(),
        reviews: Vec::new(),
        operations: vec!["本地工作台已初始化".to_owned()],
        llm: LlmConfigRecord::default(),
        workbuddy: WorkBuddyConfigRecord::default(),
        response_style: ResponseStyleRecord::default(),
        agent_runs: Vec::new(),
        knowledge_revisions: Vec::new(),
        ocr_runs: Vec::new(),
    }
}

pub fn fresh_data(demo_dir: Option<&Path>) -> Result<StoreData, String> {
    #[cfg(any(test, feature = "demo-fixtures"))]
    if let Some(directory) = demo_dir {
        return load_demo_data(directory);
    }
    let _ = demo_dir;
    Ok(empty_data())
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn load_demo_data(directory: &Path) -> Result<StoreData, String> {
    let framework_path = directory.join("framework").join("framework.txt");
    let article_path = directory.join("web").join("tech_blog.html");
    let framework = std::fs::read_to_string(&framework_path)
        .map_err(|error| format!("无法读取演示树样本 {}：{error}", framework_path.display()))?;
    let article = std::fs::read(&article_path)
        .map_err(|error| format!("无法读取演示网页样本 {}：{error}", article_path.display()))?;
    Ok(demo_data(&framework, &article))
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn demo_data(framework: &str, article: &[u8]) -> StoreData {
    let nodes = parse_framework(framework);
    let mut knowledge_points = seed_knowledge_points();
    let mut sources = seed_sources();
    let reviews = knowledge_points
        .iter()
        .take(5)
        .enumerate()
        .map(|(index, kp)| ReviewRecord {
            kp_id: kp.id.clone(),
            interval_days: index as u32 + 1,
            reviews: index as u32,
            due: index < 4,
            last_rating: String::new(),
            memory: ReviewMemoryRecord::default(),
        })
        .collect();

    if let Some((source, kp)) = parsed_fixture_sample(article) {
        sources.push(source);
        if let Some(kp) = kp {
            knowledge_points.push(kp);
        }
    }

    StoreData {
        version: 6,
        mode: "本地演示".to_owned(),
        nodes,
        knowledge_points,
        sources,
        kp_sources: Vec::new(),
        knowledge_edges: Vec::new(),
        decision_log: Vec::new(),
        previews: Vec::new(),
        reviews,
        operations: vec!["外部演示样本已初始化".to_owned()],
        llm: LlmConfigRecord::default(),
        workbuddy: WorkBuddyConfigRecord::default(),
        response_style: ResponseStyleRecord::default(),
        agent_runs: Vec::new(),
        knowledge_revisions: Vec::new(),
        ocr_runs: Vec::new(),
    }
}

pub fn snapshot(data: &StoreData, selected_node_id: Option<String>) -> AppSnapshot {
    let default_node = data
        .nodes
        .iter()
        .find(|node| node.id == "fw-io-01-01")
        .or_else(|| data.nodes.first())
        .map(|node| node.id.clone())
        .unwrap_or_default();
    let selected = selected_node_id
        .filter(|id| data.nodes.iter().any(|node| node.id == *id))
        .unwrap_or(default_node);
    let nodes = data
        .nodes
        .iter()
        .map(|node| NodeSummary {
            id: node.id.clone(),
            parent_id: node.parent_id.clone(),
            title: node.title.clone(),
            depth: node.depth,
            order_key: node.order_key,
            mastery: node.mastery,
            gap: node.gap,
            kp_count: data
                .knowledge_points
                .iter()
                .filter(|kp| kp.node_id == node.id)
                .count(),
            child_count: data
                .nodes
                .iter()
                .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
                .count(),
        })
        .collect();
    let due_count = data.reviews.iter().filter(|review| review.due).count();
    AppSnapshot {
        nodes,
        knowledge_points: data.knowledge_points.clone(),
        sources: data.sources.clone(),
        kp_sources: data.kp_sources.clone(),
        previews: data
            .previews
            .iter()
            .map(|preview| {
                let mut preview = preview.clone();
                preview.source_asset_path.clear();
                for page in &mut preview.ocr_pages {
                    page.preview_asset_path.clear();
                }
                preview
            })
            .collect(),
        reviews: data.reviews.clone(),
        response_style: data.response_style.clone(),
        knowledge_revisions: data.knowledge_revisions.clone(),
        ocr_runs: data.ocr_runs.clone(),
        selected_node_id: selected,
        stats: SnapshotStats {
            node_count: data.nodes.len(),
            knowledge_count: data.knowledge_points.len(),
            source_count: data.sources.len(),
            due_count,
            inbox_count: data.previews.len(),
        },
        service: ServiceStatus {
            mode: data.mode.clone(),
            model_connected: false,
            message: if data.mode == "本地演示" {
                "演示样本来自外部目录；Rust 解析与本地工作台已接通，模型与 WorkBuddy 状态以当前连接面板为准。"
                    .to_owned()
            } else {
                "Rust 解析、本地知识库与浏览器采集通道已接通；模型与 WorkBuddy 状态以当前连接面板为准。"
                    .to_owned()
            },
            version: env!("CARGO_PKG_VERSION").to_owned(),
            e2e_seams: cfg!(feature = "e2e-seams"),
            e2e_runtime_enabled: crate::e2e_config::runtime_enabled(),
        },
    }
}

pub fn parse_import(request: &ParseFileRequest) -> Result<PreviewRecord, String> {
    if request.bytes.is_empty() {
        return Err("文件内容为空".to_owned());
    }
    let extension = request
        .name
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    let max_bytes = if extension == "json" {
        50 * 1024 * 1024
    } else {
        30 * 1024 * 1024
    };
    if request.bytes.len() > max_bytes {
        return Err(format!(
            "单个{}文件不能超过 {} MB",
            if extension == "json" { " JSON " } else { "" },
            max_bytes / 1024 / 1024
        ));
    }
    let converted_json = if extension == "json" {
        Some(json_to_markdown(&request.bytes)?)
    } else {
        None
    };
    let parse_bytes = converted_json.as_deref().unwrap_or(&request.bytes);
    if matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp"
    ) {
        return Err("图片预处理能力已具备，但 OCR/多模态通道尚未接通，请先测试 HTML、Markdown、PDF 或 DOCX。"
            .to_owned());
    }

    let options = ParseOptions {
        format_hint: Some(request.name.clone()),
        ..ParseOptions::default()
    };
    let parse_request = ParseRequest {
        html_bytes: parse_bytes,
        url: None,
        content_type: request.content_type.as_deref(),
        options,
    };
    let document = match sc_parser::pipeline::parse(&parse_request) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(failure) => {
            return Err(format!(
                "解析失败（{}）{}",
                failure.code.as_str(),
                failure
                    .detail
                    .as_deref()
                    .map(|detail| format!("：{detail}"))
                    .unwrap_or_default()
            ));
        }
    };
    let title = preferred_source_title(&document, &request.name);
    let mut candidates: Vec<CandidateRecord> =
        match kp_extract(&document, &KpExtractOptions::default()) {
            KpExtractOutcome::Ok(result) => result
                .candidates
                .into_iter()
                .filter(|candidate| {
                    let chars = candidate.canonical_name.chars().count();
                    (2..=80).contains(&chars)
                })
                .take(20)
                .map(|candidate| {
                    let has_definition = candidate.definition.is_some();
                    let definition = candidate
                        .definition
                        .unwrap_or_else(|| candidate.quote.clone());
                    let assessment = crate::extraction_quality::assess_with_context(
                        &candidate.canonical_name,
                        &definition,
                        &candidate.quote,
                        &document.text,
                        &title,
                        false,
                        candidate.kp_type.as_str(),
                    );
                    let signals = candidate
                        .signals
                        .iter()
                        .map(|signal| signal.as_str().to_owned())
                        .collect::<Vec<_>>();
                    let mut confidence = 42u8;
                    if has_definition {
                        confidence = confidence.saturating_add(16);
                    }
                    if !signals.iter().any(|signal| signal == "type_defaulted") {
                        confidence = confidence.saturating_add(10);
                    }
                    if !candidate.aliases.is_empty() {
                        confidence = confidence.saturating_add(8);
                    }
                    if candidate.block_index == 0 {
                        confidence = confidence.saturating_sub(12);
                    }
                    CandidateRecord {
                        id: new_id("candidate"),
                        canonical_name: candidate.canonical_name,
                        definition,
                        kp_type: candidate.kp_type.as_str().to_owned(),
                        difficulty: candidate.difficulty.value(),
                        quote: candidate.quote,
                        aliases: candidate.aliases,
                        signals,
                        origin: "rule".to_owned(),
                        quality: assessment.level.to_owned(),
                        confidence: confidence.min(75),
                        block_index: candidate.block_index,
                        quality_score: assessment.score,
                        validation_issues: assessment.issues,
                        evidence_page: None,
                    }
                })
                .collect::<Vec<CandidateRecord>>(),
            KpExtractOutcome::Err(error) => {
                return Err(format!("知识点提取失败（{}）", error.code));
            }
        };
    candidates.retain(|candidate| candidate.canonical_name.trim() != title.trim());
    supplement_rule_candidates(&document, &title, &mut candidates);
    let format = if extension == "json" {
        "JSON"
    } else {
        match document.stats.format {
            sc_parser::api_documents::OutputFormat::Html => "HTML",
            sc_parser::api_documents::OutputFormat::Pdf => "PDF",
            sc_parser::api_documents::OutputFormat::Docx => "DOCX",
            sc_parser::api_documents::OutputFormat::Markdown => "Markdown",
            sc_parser::api_documents::OutputFormat::Image => "图片",
        }
    };
    let mut warnings = document
        .warnings
        .iter()
        .map(|warning| format!("{:?}", warning.code))
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        warnings
            .push("未发现足够可信的规则候选；可先保存来源，再配置模型进行语义提取。".to_owned());
    } else if candidates
        .iter()
        .all(|candidate| !crate::extraction_quality::is_ready(&candidate.quality))
    {
        warnings.push(format!(
            "{} 条候选均为待修正或低质量内容，默认不勾选；请核对原文后再确认入库。",
            candidates.len()
        ));
    }
    let preview = PreviewRecord {
        id: new_id("preview"),
        file_name: request.name.clone(),
        source_platform: match request.source_kind.as_deref() {
            Some("BrowserExtension") => "浏览器插件",
            Some("Screenshot") => "截图",
            _ => "本地文件",
        }
        .to_owned(),
        source_location: request.name.clone(),
        format: format.to_owned(),
        title,
        author: document
            .metadata
            .byline
            .clone()
            .unwrap_or_else(|| "未署名".to_owned()),
        language: document.metadata.language.clone(),
        confidence: document.confidence,
        block_count: document.stats.block_count,
        char_count: document.stats.char_count,
        input_bytes: document.stats.input_bytes,
        blocks: document.blocks.iter().take(12).map(block_brief).collect(),
        excerpt: truncate_chars(&document.text, 420).to_owned(),
        content: document.text.clone(),
        warnings,
        candidates,
        ocr_pages: Vec::new(),
        ocr_blocks: Vec::new(),
        ocr_run_id: String::new(),
        ocr_engine_version: String::new(),
        ocr_model_version: String::new(),
        source_asset_path: String::new(),
        source_hash: sha256_hex(&request.bytes),
        parse_status: "parsed".to_owned(),
        target_node_id: String::new(),
    };
    Ok(preview)
}

fn preferred_source_title(document: &sc_parser::api::ParseDocument, file_name: &str) -> String {
    let stem = Path::new(file_name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .trim();
    let metadata = document.metadata.title.trim();
    if !metadata.is_empty() && metadata != stem && metadata.chars().count() > 3 {
        return metadata.to_owned();
    }
    document
        .blocks
        .iter()
        .find_map(|block| match block {
            Block::Heading { text, .. } => {
                let text = text.trim();
                (text.chars().count() > metadata.chars().count() && !text.is_empty())
                    .then(|| text.to_owned())
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            if metadata.is_empty() {
                stem.to_owned()
            } else {
                metadata.to_owned()
            }
        })
}

fn supplement_rule_candidates(
    document: &sc_parser::api::ParseDocument,
    title: &str,
    candidates: &mut Vec<CandidateRecord>,
) {
    if candidates
        .iter()
        .filter(|candidate| crate::extraction_quality::is_ready(&candidate.quality))
        .count()
        >= 3
    {
        return;
    }
    let mut seen = candidates
        .iter()
        .map(|candidate| candidate.canonical_name.to_lowercase())
        .collect::<std::collections::HashSet<_>>();
    for (block_index, block) in document.blocks.iter().enumerate() {
        let Block::Paragraph { text } = block else {
            continue;
        };
        for sentence in sentence_segments(text) {
            if sentence.chars().count() < 20 || sentence.chars().count() > 240 {
                continue;
            }
            let Some((name, kp_type)) = rule_name_and_type(sentence) else {
                continue;
            };
            let normalized = name.to_lowercase();
            if seen.contains(&normalized) || name == title {
                continue;
            }
            let assessment = crate::extraction_quality::assess_with_context(
                name,
                sentence,
                sentence,
                &document.text,
                title,
                false,
                &kp_type,
            );
            seen.insert(normalized);
            let confidence = assessment.score.saturating_sub(5).min(82);
            candidates.push(CandidateRecord {
                id: new_id("candidate"),
                canonical_name: name.to_owned(),
                definition: sentence.to_owned(),
                kp_type,
                difficulty: 3,
                quote: sentence.to_owned(),
                aliases: Vec::new(),
                signals: vec!["rule-sentence".to_owned()],
                origin: "rule".to_owned(),
                quality: assessment.level.to_owned(),
                confidence,
                block_index,
                quality_score: assessment.score,
                validation_issues: assessment.issues,
                evidence_page: None,
            });
            if candidates.len() >= 12 {
                return;
            }
        }
    }
}

fn sentence_segments(text: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut start = 0usize;
    for (index, character) in text.char_indices() {
        if matches!(character, '。' | '！' | '？' | '；' | ';') {
            let end = index + character.len_utf8();
            let segment = text[start..end].trim();
            if !segment.is_empty() {
                segments.push(segment);
            }
            start = end;
        }
    }
    let tail = text[start..].trim();
    if !tail.is_empty() {
        segments.push(tail);
    }
    segments
}

fn rule_name_and_type(sentence: &str) -> Option<(&str, String)> {
    const PREDICATES: &[(&str, &str)] = &[
        ("是指", "概念"),
        ("通过", "方法"),
        ("显示", "方法"),
        ("提升", "概念"),
        ("发现", "方法"),
        ("补充", "方法"),
        ("纳入", "方法"),
        ("收敛", "方法"),
        ("包含", "概念"),
        ("包括", "概念"),
        ("采用", "方法"),
        ("遵循", "方法"),
        ("支持", "工具"),
        ("强调", "方法"),
        ("适合", "方法"),
        ("覆盖", "方法"),
        ("保持", "概念"),
        ("针对", "方法"),
        ("决定", "方法"),
        ("影响", "方法"),
        ("提供", "方法"),
    ];
    let mut matches = PREDICATES
        .iter()
        .filter_map(|(predicate, alias)| {
            sentence.find(predicate).map(|position| (position, *alias))
        })
        .collect::<Vec<_>>();
    matches.sort_by_key(|(position, _)| *position);
    for (position, alias) in matches {
        let mut name = sentence[..position].trim_matches(|character: char| {
            character.is_whitespace()
                || matches!(character, '，' | ',' | '：' | ':' | '“' | '”' | '（' | '）')
        });
        for prefix in [
            "其中一处",
            "另一处",
            "第三处",
            "作者随后",
            "团队随后",
            "文档中",
            "所有改动都",
            "所有改动",
            "下一步计划",
        ] {
            name = name.strip_prefix(prefix).unwrap_or(name).trim();
        }
        for suffix in ["将", "统一", "随后", "阶段", "方面", "过程"] {
            name = name.strip_suffix(suffix).unwrap_or(name).trim();
        }
        let chars = name.chars().count();
        if !(4..=24).contains(&chars)
            || name.starts_with("这")
            || name.starts_with("本节")
            || name.starts_with("示例")
            || name.starts_with("调用方")
            || name.starts_with("购买前")
            || name.starts_with("综合")
            || name.starts_with("楼主")
            || name.starts_with("提问者")
            || name.starts_with("我")
            || name.starts_with("我们")
            || name.starts_with("第一周")
            || name.starts_with("第二周")
            || name.starts_with("第三周")
            || name.starts_with("随后")
            || name.starts_with("后来")
            || name.starts_with("同时")
            || name.starts_with("此外")
            || name.starts_with("例如")
            || name.starts_with("比如")
            || name.starts_with("然而")
            || name.starts_with("不过")
            || name.starts_with("因此")
            || name.starts_with("所以")
            || name.starts_with("但是")
            || name.starts_with("如果")
            || name.contains("会返回")
            || name.contains("展示了")
            || name.contains("依次")
            || name.contains("是否")
            || name.ends_with('并')
            || name.contains("正在")
            || name.contains("使得")
            || name.contains("使用")
            || name.contains("要求")
            || name.contains("可以")
            || name.contains("能够")
            || name.contains("进行")
            || name.contains("得到")
            || name.contains("返回")
            || name.contains("展示")
            || name.contains("覆盖")
            || name.contains("采用")
            || name.contains("支持")
            || name.contains("包含")
            || name.contains("需要")
            || name.contains("认为")
            || name.contains("成为")
            || name.contains("完成")
            || name.ends_with('了')
            || (chars > 6 && name.contains('让'))
            || (chars > 12 && name.contains('的'))
        {
            continue;
        }
        return Some((name, alias.to_owned()));
    }
    None
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn json_to_markdown(raw: &[u8]) -> Result<Vec<u8>, String> {
    let value: serde_json::Value =
        serde_json::from_slice(raw).map_err(|error| format!("JSON 文件格式无效：{error}"))?;
    let title = value
        .get("title")
        .or_else(|| value.get("name"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("JSON 知识");
    let body = serde_json::to_string_pretty(&value)
        .map_err(|error| format!("无法序列化 JSON：{error}"))?;
    Ok(format!("# {title}\n\n```json\n{body}\n```\n").into_bytes())
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn parse_framework(source: &str) -> Vec<TreeNodeRecord> {
    let mut nodes = Vec::new();
    for (index, line) in source.lines().enumerate() {
        if !line.starts_with("node=") {
            continue;
        }
        let mut fields = BTreeMap::new();
        for part in line.split_whitespace() {
            if let Some((key, value)) = part.split_once('=') {
                fields.insert(key, value);
            }
        }
        let Some(id) = fields.get("node") else {
            continue;
        };
        let Some(title) = fields.get("title") else {
            continue;
        };
        let depth = fields
            .get("depth")
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(1);
        let order_key = fields
            .get("order")
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or_default();
        let parent_id = fields
            .get("parent")
            .filter(|value| **value != "none")
            .map(|value| (*value).to_owned());
        let gap = matches!(
            *id,
            "fw-io-03-01" | "fw-py-01-01" | "fw-py-03-02" | "fw-ee-02-03"
        );
        let mastery = if gap {
            14
        } else {
            (42 + (index * 11 % 51)) as u8
        };
        nodes.push(TreeNodeRecord {
            id: (*id).to_owned(),
            parent_id,
            title: (*title).to_owned(),
            depth,
            order_key,
            mastery,
            gap,
        });
    }
    nodes
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn seed_sources() -> Vec<SourceRecord> {
    vec![
        SourceRecord {
            id: "source-growth-playbook".to_owned(),
            title: "增长黑客实战手册".to_owned(),
            platform: "浏览器插件".to_owned(),
            format: "HTML".to_owned(),
            author: "林舟".to_owned(),
            added_at: "今天 09:42".to_owned(),
            confidence: 96,
            char_count: 3842,
            excerpt: "增长不是单点动作，而是围绕用户价值建立可重复的实验闭环。先找到北极星指标，再拆解获客、激活、留存、变现与推荐链路。"
                .to_owned(),
            location: "https://example.com/growth-playbook".to_owned(),
            content: "增长不是单点动作，而是围绕用户价值建立可重复的实验闭环。先找到北极星指标，再拆解获客、激活、留存、变现与推荐链路。"
                .to_owned(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            source_hash: String::new(),
            source_asset_path: String::new(),
        },
        SourceRecord {
            id: "source-retention".to_owned(),
            title: "留存分析：从曲线到行动".to_owned(),
            platform: "本地文件".to_owned(),
            format: "PDF".to_owned(),
            author: "产品数据组".to_owned(),
            added_at: "昨天 18:20".to_owned(),
            confidence: 91,
            char_count: 12680,
            excerpt: "留存曲线回答用户是否持续获得价值。平坦尾部代表稳定核心用户，持续下探则说明激活质量或产品价值存在问题。"
                .to_owned(),
            location: "retention-handbook.pdf".to_owned(),
            content: "留存曲线回答用户是否持续获得价值。平坦尾部代表稳定核心用户，持续下探则说明激活质量或产品价值存在问题。"
                .to_owned(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            source_hash: String::new(),
            source_asset_path: String::new(),
        },
        SourceRecord {
            id: "source-funnel".to_owned(),
            title: "指标体系与漏斗复盘".to_owned(),
            platform: "本地文件".to_owned(),
            format: "Markdown".to_owned(),
            author: "个人笔记".to_owned(),
            added_at: "11月25日".to_owned(),
            confidence: 88,
            char_count: 2210,
            excerpt: "漏斗分析必须先把业务过程拆成互斥且可观测的阶段，再比较转化率和停留时长，不能只看最终转化。"
                .to_owned(),
            location: "metrics-notes.md".to_owned(),
            content: "漏斗分析必须先把业务过程拆成互斥且可观测的阶段，再比较转化率和停留时长，不能只看最终转化。"
                .to_owned(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            source_hash: String::new(),
            source_asset_path: String::new(),
        },
    ]
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn seed_knowledge_points() -> Vec<KnowledgePointRecord> {
    vec![
        KnowledgePointRecord {
            id: "kp-aarrr".to_owned(),
            node_id: "fw-io-01-01".to_owned(),
            source_id: "source-growth-playbook".to_owned(),
            canonical_name: "AARRR 模型".to_owned(),
            definition: "用获客、激活、留存、变现、推荐五个阶段描述用户生命周期，帮助团队定位增长瓶颈并选择对应指标。"
                .to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 1,
            quote: "由获客、激活、留存、变现、推荐五阶段组成，每一阶段都应有清晰的所有者和核心指标。"
                .to_owned(),
            tags: vec!["增长".to_owned(), "模型".to_owned()],
            aliases: vec!["海盗模型".to_owned()],
            status: "stable".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-north-star".to_owned(),
            node_id: "fw-io-04-01".to_owned(),
            source_id: "source-growth-playbook".to_owned(),
            canonical_name: "北极星指标".to_owned(),
            definition: "最能代表用户获得核心价值、且能牵引团队短期行动的唯一指标。它不等于收入，也不应频繁改变。"
                .to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 2,
            quote: "北极星指标必须同时反映用户价值和业务增长，否则容易把团队带向局部优化。"
                .to_owned(),
            tags: vec!["指标".to_owned(), "增长".to_owned()],
            aliases: Vec::new(),
            status: "stable".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-retention-curve".to_owned(),
            node_id: "fw-io-01-03".to_owned(),
            source_id: "source-retention".to_owned(),
            canonical_name: "留存曲线".to_owned(),
            definition: "按首次使用时间对用户分组，观察后续仍活跃的比例。平坦尾部通常优于持续下探，但需结合业务周期解释。"
                .to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 3,
            quote: "留存曲线回答用户是否持续获得价值。平坦尾部代表稳定核心用户，持续下探说明产品价值尚未形成习惯。"
                .to_owned(),
            tags: vec!["留存".to_owned(), "数据分析".to_owned()],
            aliases: Vec::new(),
            status: "stable".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-growth-experiment".to_owned(),
            node_id: "fw-io-01-01".to_owned(),
            source_id: "source-growth-playbook".to_owned(),
            canonical_name: "增长实验".to_owned(),
            definition: "围绕明确假设设计最小可行改动，用对照组和预先定义的指标验证效果，再把结论沉淀为可复用规则。"
                .to_owned(),
            kp_type: "Method".to_owned(),
            difficulty: 3,
            quote: "实验开始前先写下假设、目标指标和停止条件，避免看到结果后再解释数据。"
                .to_owned(),
            tags: vec!["实验".to_owned(), "方法".to_owned()],
            aliases: vec!["增长试验".to_owned()],
            status: "stable".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-channel-health".to_owned(),
            node_id: "fw-io-01-02".to_owned(),
            source_id: "source-growth-playbook".to_owned(),
            canonical_name: "渠道健康度".to_owned(),
            definition: "同时观察获客成本、有效激活率、后续留存和回收周期，避免只用低价流量判断渠道优劣。"
                .to_owned(),
            kp_type: "Method".to_owned(),
            difficulty: 3,
            quote: "渠道的短期 ROI 可能掩盖低质量用户，健康度必须跟到留存和回收周期。"
                .to_owned(),
            tags: vec!["渠道".to_owned(), "指标".to_owned()],
            aliases: Vec::new(),
            status: "conflict".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-funnel".to_owned(),
            node_id: "fw-io-04-02".to_owned(),
            source_id: "source-funnel".to_owned(),
            canonical_name: "漏斗分析".to_owned(),
            definition: "把业务过程拆成顺序阶段，比较相邻阶段转化率和流失原因，定位影响最终目标的主要瓶颈。"
                .to_owned(),
            kp_type: "Method".to_owned(),
            difficulty: 2,
            quote: "漏斗阶段需要互斥且可观测，否则转化率无法比较，也无法还原用户实际路径。"
                .to_owned(),
            tags: vec!["漏斗".to_owned(), "数据分析".to_owned()],
            aliases: Vec::new(),
            status: "stable".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-user-segment".to_owned(),
            node_id: "fw-io-04-01".to_owned(),
            source_id: "source-funnel".to_owned(),
            canonical_name: "用户分层".to_owned(),
            definition: "依据行为或价值把用户划分为可行动的人群，并为不同层设计差异化策略。分层不是终点，关键是策略可验证。"
                .to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 2,
            quote: "分层的质量标准不是标签数量，而是每一层是否对应不同且可执行的动作。"
                .to_owned(),
            tags: vec!["用户".to_owned(), "分层".to_owned()],
            aliases: Vec::new(),
            status: "pending".to_owned(),
        },
        KnowledgePointRecord {
            id: "kp-python-scope".to_owned(),
            node_id: "fw-py-03-02".to_owned(),
            source_id: "source-retention".to_owned(),
            canonical_name: "Python 作用域".to_owned(),
            definition: "名称解析遵循 LEGB 顺序：局部、闭包、全局、内置。修改外层变量时必须声明 nonlocal 或 global。"
                .to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 2,
            quote: "闭包捕获的是变量绑定，不是定义时的值；这解释了循环中延迟执行函数为何常读到最后一个值。"
                .to_owned(),
            tags: vec!["Python".to_owned(), "基础".to_owned()],
            aliases: Vec::new(),
            status: "stable".to_owned(),
        },
    ]
}

#[cfg(any(test, feature = "demo-fixtures"))]
fn parsed_fixture_sample(article: &[u8]) -> Option<(SourceRecord, Option<KnowledgePointRecord>)> {
    let request = ParseRequest {
        html_bytes: article,
        url: Some("https://demo.local/parser-modules"),
        content_type: Some("text/html; charset=utf-8"),
        options: ParseOptions::default(),
    };
    let document = match sc_parser::pipeline::parse(&request) {
        ParseOutcome::Ok(document) => document,
        ParseOutcome::Err(_) => return None,
    };
    let source = SourceRecord {
        id: "source-parser-article".to_owned(),
        title: document.metadata.title.clone(),
        platform: "本地演示语料".to_owned(),
        format: "HTML".to_owned(),
        author: document
            .metadata
            .byline
            .clone()
            .unwrap_or_else(|| "未署名".to_owned()),
        added_at: "演示数据".to_owned(),
        confidence: document.confidence,
        char_count: document.stats.char_count,
        excerpt: truncate_chars(&document.text, 280).to_owned(),
        location: "fixtures/web/tech_blog.html".to_owned(),
        content: document.text.clone(),
        ocr_pages: Vec::new(),
        ocr_blocks: Vec::new(),
        source_hash: sha256_hex(document.text.as_bytes()),
        source_asset_path: String::new(),
    };
    let kp = match kp_extract(&document, &KpExtractOptions::default()) {
        KpExtractOutcome::Ok(result) => {
            result
                .candidates
                .into_iter()
                .next()
                .map(|candidate| KnowledgePointRecord {
                    id: "kp-parser-module-demo".to_owned(),
                    node_id: "fw-io-02-03".to_owned(),
                    source_id: source.id.clone(),
                    canonical_name: candidate.canonical_name,
                    definition: candidate
                        .definition
                        .unwrap_or_else(|| truncate_chars(&candidate.quote, 240).to_owned()),
                    kp_type: candidate.kp_type.as_str().to_owned(),
                    difficulty: candidate.difficulty.value(),
                    quote: candidate.quote,
                    tags: vec!["解析器".to_owned(), "工程实践".to_owned()],
                    aliases: candidate.aliases,
                    status: "stable".to_owned(),
                })
        }
        KpExtractOutcome::Err(_) => None,
    };
    Some((source, kp))
}

fn block_brief(block: &Block) -> String {
    match block {
        Block::Heading { level, text } => format!("H{level} · {text}"),
        Block::Paragraph { text } => format!("段落 · {text}"),
        Block::ListItem { ordered, text } => {
            let marker = if *ordered { "有序列表" } else { "列表" };
            format!("{marker} · {text}")
        }
        Block::Quote { text } => format!("引用 · {text}"),
        Block::CodeBlock { lang, text } => {
            format!("代码{} · {}", lang.as_deref().unwrap_or(""), text)
        }
        Block::Footnote { text } => format!("脚注 · {text}"),
        Block::TableRow { cells } => format!("表格 · {}", cells.join(" | ")),
    }
}

pub fn new_id(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQUENCE: AtomicU64 = AtomicU64::new(1);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    let sequence = SEQUENCE.fetch_add(1, Ordering::Relaxed);
    format!("{prefix}-{millis}-{sequence}")
}

pub fn truncate_chars(value: &str, max: usize) -> &str {
    if value.chars().count() <= max {
        return value;
    }
    let end = value
        .char_indices()
        .nth(max)
        .map(|(index, _)| index)
        .unwrap_or(value.len());
    &value[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_contains_tree_sources_and_knowledge() {
        let samples = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures");
        let data = match fresh_data(Some(&samples)) {
            Ok(data) => data,
            Err(error) => panic!("external demo data failed: {error}"),
        };
        assert_eq!(data.nodes.len(), 51);
        assert!(data.sources.len() >= 4);
        assert!(data.knowledge_points.len() >= 8);
        assert_eq!(data.mode, "本地演示");
        let view = snapshot(&data, None);
        assert_eq!(view.stats.node_count, 51);
        assert_eq!(view.selected_node_id, "fw-io-01-01");
    }

    #[test]
    fn technical_fixture_flows_through_real_parser() {
        let article_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("web")
            .join("tech_blog.html");
        let bytes = match std::fs::read(article_path) {
            Ok(bytes) => bytes,
            Err(error) => panic!("external fixture missing: {error}"),
        };
        let request = ParseFileRequest {
            name: "tech_blog.html".to_owned(),
            bytes,
            content_type: Some("text/html; charset=utf-8".to_owned()),
            source_kind: Some("LocalFile".to_owned()),
        };
        match parse_import(&request) {
            Ok(preview) => {
                assert_eq!(preview.format, "HTML");
                assert!(!preview.blocks.is_empty());
                assert!(preview.confidence >= 30);
                let ready = preview
                    .candidates
                    .iter()
                    .filter(|candidate| crate::extraction_quality::is_ready(&candidate.quality))
                    .count();
                assert!(ready >= 3, "candidates={:?}", preview.candidates);
                assert!(preview.candidates.iter().all(|candidate| {
                    candidate.canonical_name != "把解析器拆成小模块的实践记录"
                }));
            }
            Err(error) => panic!("fixture unexpectedly failed: {error}"),
        }
    }

    #[test]
    fn json_import_is_preserved_and_converted_to_markdown() {
        let request = ParseFileRequest {
            name: "knowledge.json".to_owned(),
            bytes: r#"{"title":"JSON 知识","items":["A","B"]}"#.as_bytes().to_vec(),
            content_type: Some("application/json".to_owned()),
            source_kind: Some("LocalFile".to_owned()),
        };
        let preview = parse_import(&request).expect("json preview");
        assert_eq!(preview.format, "JSON");
        assert!(preview.content.contains("JSON 知识"));
        assert!(!preview.blocks.is_empty());
    }

    #[test]
    fn product_page_does_not_promote_narrative_fragments() {
        let article_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("web")
            .join("product_page.html");
        let bytes = match std::fs::read(article_path) {
            Ok(bytes) => bytes,
            Err(error) => panic!("external fixture missing: {error}"),
        };
        let preview = parse_import(&ParseFileRequest {
            name: "product_page.html".to_owned(),
            bytes,
            content_type: Some("text/html; charset=utf-8".to_owned()),
            source_kind: Some("LocalFile".to_owned()),
        })
        .unwrap_or_else(|error| panic!("{error}"));
        assert!(preview.candidates.iter().all(|candidate| {
            !candidate.canonical_name.starts_with("综合")
                && !candidate.canonical_name.starts_with("购买前")
                && !candidate.canonical_name.ends_with('并')
                && !candidate.canonical_name.contains("是否支持")
        }));
    }

    #[test]
    fn news_page_does_not_promote_action_phrases() {
        let article_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("web")
            .join("news_portal.html");
        let bytes = match std::fs::read(article_path) {
            Ok(bytes) => bytes,
            Err(error) => panic!("external fixture missing: {error}"),
        };
        let preview = parse_import(&ParseFileRequest {
            name: "news_portal.html".to_owned(),
            bytes,
            content_type: Some("text/html; charset=utf-8".to_owned()),
            source_kind: Some("LocalFile".to_owned()),
        })
        .unwrap_or_else(|error| panic!("{error}"));
        assert!(preview.candidates.iter().all(|candidate| {
            !candidate.canonical_name.starts_with("实验")
                && !candidate.canonical_name.starts_with("审稿人")
                && !candidate.canonical_name.contains("使用")
                && !candidate.canonical_name.contains("要求")
                && !candidate.canonical_name.ends_with('了')
        }));
    }

    #[test]
    fn forum_dialogue_fragments_are_not_high_quality() {
        let article_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("web")
            .join("forum_qna.html");
        let bytes = match std::fs::read(article_path) {
            Ok(bytes) => bytes,
            Err(error) => panic!("external fixture missing: {error}"),
        };
        let preview = parse_import(&ParseFileRequest {
            name: "forum_qna.html".to_owned(),
            bytes,
            content_type: Some("text/html; charset=utf-8".to_owned()),
            source_kind: Some("LocalFile".to_owned()),
        })
        .unwrap_or_else(|error| panic!("{error}"));
        assert!(preview.candidates.iter().all(|candidate| {
            !crate::extraction_quality::is_ready(&candidate.quality)
                || (!candidate.canonical_name.starts_with("楼主")
                    && !candidate.canonical_name.ends_with('了')
                    && !candidate
                        .validation_issues
                        .iter()
                        .any(|issue| issue.contains("观察结果") || issue.contains("叙述")))
        }));
    }

    #[test]
    fn release_seed_contains_only_product_root() {
        let data = empty_data();
        assert_eq!(data.version, 6);
        assert_eq!(data.mode, "本地工作台");
        assert_eq!(data.nodes.len(), 1);
        assert_eq!(data.nodes[0].id, "root-personal");
        assert!(data.knowledge_points.is_empty());
        assert!(data.sources.is_empty());
    }
}
