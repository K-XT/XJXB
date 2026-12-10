use std::collections::HashSet;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use sc_core::knowledge::{Difficulty, KpType};
use sc_core::review::{ReviewMemory, ReviewRating, schedule_review};
use sc_index::api::{BuildOptions, Index, IndexDoc, Query};
use sc_ingest::{
    Bootstrap, BootstrapError, Credential, IngestConfig, IngestServer,
    bootstrap as ingest_bootstrap,
};
use sc_tools::{
    CandidateInput, ExistingKp, KpCandidate, KpMatchOutcome, MatchClass, MatchOptions, kp_match,
};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::agent_demo::run_local_agent;
use crate::agent_progress::AgentRunControl;
use crate::agent_runtime::{OwnedLlmBackend, run_tool_agent};
use crate::agent_smart::{AgentMode, run_smart_agent, should_decompose};
use crate::extraction_quality;
use crate::knowledge_exchange::{
    ExternalAgentStatus, export_capsule, external_agent_statuses, looks_like_capsule,
    sync_external_agent as sync_external_knowledge,
};
use crate::llm::{
    ChatMessage, LlmBackend, LlmConfigPublic, api_key, clear_api_key, complete, public_config,
    save_api_key, test_connection,
};
use crate::model::{
    AgentPlanView, AgentRunRecord, AgentRunResponse, AgentRunStepRecord, AgentStepView,
    AppSnapshot, CandidateRecord, DecisionLogRecord, KnowledgeEdgeRecord, KnowledgePointRecord,
    KnowledgeRevisionRecord, KnowledgeSourceLinkRecord, LlmConfigRecord, OcrBlockRecord,
    OcrRunRecord, ParseFileRequest, PreviewRecord, ReviewRecord, SourceRecord, StoreData,
    WorkBuddyConfigRecord, new_id, parse_import, sha256_hex, snapshot, truncate_chars,
};
use crate::ocr;
use crate::persistence::{CURRENT_DATA_VERSION, StorageState, StorageStatus};
use crate::response_style::{
    ResponseStyleQuestionnaire, SaveResponseStyleRequest, agent_instruction, apply_response_style,
    questionnaire,
};
use crate::workbuddy::{self, WorkBuddyStatus};

const EXTENSION_ID: &str = "kkehkpdlfdjmcihdcmneohiphhgpckhl";
const KNOWLEDGE_REVISION_SNAPSHOT_VERSION: u32 = 1;

pub struct AppState {
    pub data: Mutex<StoreData>,
    demo_dir: Option<PathBuf>,
    ocr_asset_dir: PathBuf,
    storage: Mutex<StorageState>,
    ingest: Mutex<IngestRuntimeState>,
    workbuddy_qr: Mutex<Option<workbuddy::ActiveQrLogin>>,
    workbuddy_broker_process: Mutex<Option<std::process::Child>>,
    active_agent_run: Mutex<Option<ActiveAgentRun>>,
}

struct ActiveAgentRun {
    run_id: String,
    cancelled: Arc<AtomicBool>,
}

struct IngestRuntimeState {
    session: Option<IngestSession>,
    last_error: Option<String>,
}

struct IngestSession {
    credential: Credential,
    server: IngestServer,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestStatus {
    pub running: bool,
    pub ready: bool,
    pub port: Option<u16>,
    pub token: Option<String>,
    pub token_active: bool,
    pub received: u64,
    pub last_error: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IngestPollResponse {
    pub snapshot: AppSnapshot,
    pub preview: Option<PreviewRecord>,
    pub error: Option<String>,
    pub status: IngestStatus,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelHealth {
    pub status: String,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub broker_version: Option<String>,
    pub required_broker_version: Option<String>,
    pub health_check: bool,
    pub session_valid: bool,
    pub model_catalog_available: bool,
    pub last_checked_at: u64,
    pub error_code: Option<String>,
    pub error_message: Option<String>,
    pub suggested_action: Option<String>,
    pub capabilities: workbuddy::WorkBuddyCapabilities,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapFinding {
    pub node_id: String,
    pub title: String,
    pub gap_type: String,
    pub reason: String,
    pub severity: String,
    pub related_knowledge: Vec<String>,
    pub related_sources: Vec<String>,
    pub evidence: Vec<String>,
    pub impact: String,
    pub next_step: String,
    pub scanned_at_ms: u64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapReport {
    pub findings: Vec<GapFinding>,
    pub scanned_nodes: usize,
    pub coverage_percent: u8,
    pub scanned_at_ms: u64,
    pub rules: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportRequest {
    pub format: String,
    pub node_id: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportDocument {
    pub filename: String,
    pub mime: String,
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum ExportSaveResult {
    Saved {
        path: String,
        filename: String,
        #[serde(rename = "bytesWritten")]
        bytes_written: usize,
        sha256: String,
    },
    Cancelled,
    Failed {
        code: String,
        message: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PickParseResponse {
    pub previews: Vec<PreviewRecord>,
    pub errors: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNodeRequest {
    pub parent_id: String,
    pub title: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RenameNodeRequest {
    pub node_id: String,
    pub title: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveNodeRequest {
    pub node_id: String,
    pub parent_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeleteNodeRequest {
    pub node_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateKnowledgePointRequest {
    pub node_id: String,
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub tags: Vec<String>,
    pub quote: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateKnowledgePointRequest {
    pub kp_id: String,
    pub node_id: String,
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub tags: Vec<String>,
    pub aliases: Vec<String>,
    pub quote: String,
    pub status: String,
    #[serde(default)]
    pub reason: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreKnowledgeRevisionRequest {
    pub revision_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestoreKnowledgeRevisionResponse {
    pub snapshot: AppSnapshot,
    pub knowledge_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitKnowledgePointPart {
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub quote: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SplitKnowledgePointRequest {
    pub kp_id: String,
    pub node_id: String,
    pub parts: Vec<SplitKnowledgePointPart>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MergeKnowledgePointsRequest {
    pub target_kp_id: String,
    pub source_kp_ids: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyConfigRequest {
    pub broker_url: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyTaskRequest {
    pub prompt: String,
    pub name: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyRedeemRequest {
    pub code: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyModelRequest {
    pub model: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyAnalyzeRequest {
    pub material_id: String,
    pub instruction: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyExtractRequest {
    pub preview_id: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedTreeNode {
    pub name: String,
    pub reason: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyExtractionResult {
    pub snapshot: AppSnapshot,
    pub summary: String,
    pub suggested_nodes: Vec<SuggestedTreeNode>,
    pub added_count: usize,
    pub model: String,
}

#[derive(Debug, serde::Deserialize)]
struct WorkBuddyKnowledgePayload {
    #[serde(default)]
    summary: String,
    #[serde(default, alias = "knowledgePoints")]
    knowledge_points: Vec<WorkBuddyKnowledgePoint>,
    #[serde(default, alias = "suggestedNodes")]
    suggested_nodes: Vec<WorkBuddySuggestedNode>,
}

#[derive(Debug, serde::Deserialize)]
struct WorkBuddyKnowledgePoint {
    #[serde(default, alias = "canonicalName", alias = "name")]
    canonical_name: String,
    #[serde(default)]
    definition: String,
    #[serde(alias = "kpType", alias = "type", default = "default_kp_type")]
    kp_type: String,
    #[serde(default = "default_difficulty")]
    difficulty: u8,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    quote: String,
    #[serde(default)]
    confidence: f64,
}

#[derive(Debug, serde::Deserialize)]
struct WorkBuddySuggestedNode {
    #[serde(default, alias = "title", alias = "nodeName", alias = "node_name")]
    name: String,
    #[serde(default)]
    reason: String,
}

fn default_kp_type() -> String {
    "Concept".to_owned()
}

fn default_difficulty() -> u8 {
    2
}

impl AppState {
    pub fn load_or_prepare(data_path: PathBuf, demo_dir: Option<PathBuf>) -> Self {
        let legacy_path = legacy_data_path_for(&data_path);
        let ocr_asset_dir = data_path
            .parent()
            .unwrap_or_else(|| Path::new("."))
            .join("ocr-assets");
        let mut storage = StorageState::open(data_path, legacy_path, None);
        let mut data = match storage.load_payload() {
            Ok(Some(payload)) => match serde_json::from_slice::<StoreData>(&payload) {
                Ok(mut data) if (2..=CURRENT_DATA_VERSION).contains(&data.version) => {
                    if data.version != CURRENT_DATA_VERSION {
                        data.version = CURRENT_DATA_VERSION;
                    }
                    data
                }
                Ok(data) => {
                    storage.mark_corrupt(format!("数据版本 {} 不受支持", data.version));
                    crate::model::empty_data()
                }
                Err(error) => {
                    storage.mark_corrupt(error.to_string());
                    crate::model::empty_data()
                }
            },
            Ok(None) => crate::model::fresh_data(demo_dir.as_deref())
                .unwrap_or_else(|_| crate::model::empty_data()),
            Err(_) => crate::model::empty_data(),
        };
        let migrated = migrate_store_data(&mut data);
        let assets_migrated = crate::ocr_assets::migrate_legacy_assets(&mut data, &ocr_asset_dir);
        if (migrated || assets_migrated || storage.needs_object_sync())
            && !storage.status().write_blocked
            && let Err(error) = storage.save(&data)
        {
            storage.mark_corrupt(format!("schema 迁移无法提交：{error}"));
        }
        let state = Self {
            data: Mutex::new(data),
            demo_dir,
            ocr_asset_dir,
            storage: Mutex::new(storage),
            ingest: Mutex::new(IngestRuntimeState {
                session: None,
                last_error: None,
            }),
            workbuddy_qr: Mutex::new(None),
            workbuddy_broker_process: Mutex::new(None),
            active_agent_run: Mutex::new(None),
        };
        state.start_ingest();
        state
    }

    fn save(&self, data: &StoreData) -> Result<(), String> {
        self.storage
            .lock()
            .map_err(|_| "本地存储状态暂时不可用，请重启应用。".to_owned())?
            .save(data)
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, StoreData>, String> {
        self.data
            .lock()
            .map_err(|_| "本地数据状态暂时不可用，请重启应用。".to_owned())
    }

    fn register_agent_run(&self, run_id: &str) -> Result<Arc<AtomicBool>, String> {
        let mut active = self
            .active_agent_run
            .lock()
            .map_err(|_| "Agent 运行状态暂时不可用".to_owned())?;
        if active.is_some() {
            return Err("agent.busy: 已有 Agent 任务正在运行".to_owned());
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        *active = Some(ActiveAgentRun {
            run_id: run_id.to_owned(),
            cancelled: Arc::clone(&cancelled),
        });
        Ok(cancelled)
    }

    fn cancel_agent_run(&self, run_id: &str) -> Result<bool, String> {
        let active = self
            .active_agent_run
            .lock()
            .map_err(|_| "Agent 运行状态暂时不可用".to_owned())?;
        let Some(active) = active.as_ref() else {
            return Ok(false);
        };
        if active.run_id != run_id {
            return Ok(false);
        }
        active.cancelled.store(true, Ordering::SeqCst);
        Ok(true)
    }

    fn finish_agent_run(&self, run_id: &str) {
        if let Ok(mut active) = self.active_agent_run.lock()
            && active
                .as_ref()
                .is_some_and(|active| active.run_id == run_id)
        {
            *active = None;
        }
    }

    fn workbuddy_broker_url(&self) -> Result<String, String> {
        let stored = self.lock()?.workbuddy.broker_url.clone();
        workbuddy::effective_broker_url(&stored)
    }

    async fn ensure_workbuddy_broker(&self, broker_url: &str) -> Result<(), String> {
        let child = workbuddy::ensure_broker_running(broker_url).await?;
        if let Some(child) = child {
            let mut process = self
                .workbuddy_broker_process
                .lock()
                .map_err(|_| "WorkBuddy 后台服务状态不可用".to_owned())?;
            *process = Some(child);
        }
        Ok(())
    }

    fn fresh_data(&self) -> Result<StoreData, String> {
        crate::model::fresh_data(self.demo_dir.as_deref())
    }

    fn start_ingest(&self) {
        let config = Self::ingest_config();
        let started = tauri::async_runtime::block_on(async move { ingest_bootstrap(config) });
        self.install_ingest(started);
    }

    fn ingest_config() -> IngestConfig {
        IngestConfig {
            port: 0,
            origin_allowlist: vec![format!("chrome-extension://{EXTENSION_ID}")],
            allow_missing_origin: false,
            max_concurrency: 2,
            ..IngestConfig::default()
        }
    }

    fn install_ingest(&self, started: Result<Bootstrap, BootstrapError>) {
        let mut guard = match self.ingest.lock() {
            Ok(guard) => guard,
            Err(_) => return,
        };
        match started {
            Ok(started) => {
                guard.session = Some(IngestSession {
                    credential: started.credential,
                    server: started.server,
                });
                guard.last_error = None;
            }
            Err(error) => {
                guard.session = None;
                guard.last_error = Some(format!("{error:?}"));
            }
        }
    }

    fn ingest_status(&self) -> Result<IngestStatus, String> {
        let guard = self
            .ingest
            .lock()
            .map_err(|_| "浏览器采集状态暂时不可用".to_owned())?;
        let Some(session) = guard.session.as_ref() else {
            return Ok(IngestStatus {
                running: false,
                ready: false,
                port: None,
                token: None,
                token_active: false,
                received: 0,
                last_error: guard.last_error.clone(),
            });
        };
        let stats = session.server.stats();
        Ok(IngestStatus {
            running: true,
            ready: stats.ready,
            port: Some(session.server.port),
            token: Some(session.credential.token().to_owned()),
            token_active: stats.received == 0,
            received: stats.received,
            last_error: guard.last_error.clone(),
        })
    }

    fn take_ingest_payload(&self) -> Result<Option<sc_ingest::Payload>, String> {
        let guard = self
            .ingest
            .lock()
            .map_err(|_| "浏览器采集状态暂时不可用".to_owned())?;
        Ok(guard
            .session
            .as_ref()
            .and_then(|session| session.server.take_payload()))
    }
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitPreviewRequest {
    pub preview_id: String,
    pub node_id: String,
    pub candidate_ids: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetPreviewTargetRequest {
    pub preview_id: String,
    pub node_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdatePreviewCandidateRequest {
    pub preview_id: String,
    pub candidate_id: String,
    pub canonical_name: String,
    pub definition: String,
    pub kp_type: String,
    pub difficulty: u8,
    pub quote: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub aliases: Vec<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateOcrBlockRequest {
    pub preview_id: String,
    pub block_id: String,
    pub text: String,
    #[serde(default)]
    pub verified: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyOcrPageRequest {
    pub preview_id: String,
    pub page_number: u32,
    pub verified: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RetryOcrRequest {
    pub preview_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitAllRequest {
    pub node_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RateReviewRequest {
    pub kp_id: String,
    pub rating: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunAgentRequest {
    pub goal: String,
    pub selected_node_id: String,
    #[serde(default)]
    pub mode: String,
    #[serde(default)]
    pub intent: Option<AgentIntent>,
}

#[derive(Clone, Copy, Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AgentIntent {
    ScanKnowledgeGaps,
    OrganizeInbox,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CancelAgentRequest {
    pub run_id: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchKnowledgeResponse {
    pub hits: Vec<SearchKnowledgeHit>,
    pub docs_indexed: usize,
    pub terms_indexed: usize,
    pub warnings: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchKnowledgeHit {
    pub kp_id: String,
    pub score: u32,
    pub matched_terms: Vec<String>,
    pub canonical_match: bool,
    pub alias_match: bool,
    pub tag_match: bool,
    pub text_match: bool,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmConfigRequest {
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: Option<String>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAgentRequest {
    pub agent_id: String,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CapsuleExportRequest {
    #[serde(default)]
    pub node_id: Option<String>,
}

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let data = state.lock()?;
    let mut view = snapshot(&data, None);
    view.service.model_connected = api_key().ok().flatten().is_some();
    let storage = state
        .storage
        .lock()
        .map_err(|_| "本地存储状态暂时不可用。".to_owned())?
        .status();
    view.service.message = if storage.write_blocked {
        storage
            .error
            .clone()
            .unwrap_or_else(|| "本地数据处于恢复模式，写入已暂停。".to_owned())
    } else if view.service.model_connected {
        "内置 Agent 已配置在线模型；知识库仍保存在本机事务数据库中。".to_owned()
    } else {
        "内置 Agent 可用；在 Agent 面板配置在线模型后可生成真实分析与多 Agent 汇总。".to_owned()
    };
    Ok(view)
}

fn redact_preview_assets(preview: &PreviewRecord) -> PreviewRecord {
    let mut preview = preview.clone();
    preview.source_asset_path.clear();
    for page in &mut preview.ocr_pages {
        page.preview_asset_path.clear();
    }
    preview
}

fn redact_previews(previews: &[PreviewRecord]) -> Vec<PreviewRecord> {
    previews.iter().map(redact_preview_assets).collect()
}

fn parse_request_with_ocr(
    request: &ParseFileRequest,
    asset_dir: &Path,
) -> Result<PreviewRecord, String> {
    if ocr::is_supported_image_bytes(&request.bytes)
        || ocr::is_supported_image(&request.name)
            && request
                .content_type
                .as_deref()
                .is_some_and(|value| value.starts_with("image/"))
    {
        let document = ocr::extract_image(&request.bytes, &request.name, asset_dir)?;
        return preview_from_ocr(request, document, "图片");
    }
    match parse_import(request) {
        Ok(preview) => Ok(preview),
        Err(native_error) if ocr::is_pdf_bytes(&request.bytes) || ocr::is_pdf(&request.name) => {
            match ocr::extract_pdf(&request.bytes, &request.name, asset_dir) {
                Ok(document) => preview_from_ocr(request, document, "PDF"),
                Err(ocr_error) => Err(format!(
                    "PDF 文本层解析失败：{native_error}；OCR 回退失败：{ocr_error}"
                )),
            }
        }
        Err(error) => Err(error),
    }
}

fn preview_from_ocr(
    request: &ParseFileRequest,
    document: ocr::OcrDocument,
    format: &str,
) -> Result<PreviewRecord, String> {
    let partial = document.pages.iter().any(|page| page.status == "failed");
    let markdown = format!("# {}\n\n{}", document.title, document.text);
    let extraction_request = ParseFileRequest {
        name: "ocr-content.md".to_owned(),
        bytes: markdown.into_bytes(),
        content_type: Some("text/markdown; charset=utf-8".to_owned()),
        source_kind: request.source_kind.clone(),
    };
    let mut preview = parse_import(&extraction_request)?;
    let ocr_needs_review = document
        .blocks
        .iter()
        .any(|block| block.needs_review && !block.manually_verified);
    for candidate in &mut preview.candidates {
        let assessment = extraction_quality::assess_with_context(
            &candidate.canonical_name,
            &candidate.definition,
            &candidate.quote,
            &document.text,
            &document.title,
            ocr_needs_review,
            &candidate.kp_type,
        );
        candidate.quality = assessment.level.to_owned();
        candidate.quality_score = assessment.score;
        candidate.validation_issues = assessment.issues;
        candidate.evidence_page = evidence_page_for_quote(&document.blocks, &candidate.quote);
    }
    preview.file_name = request.name.clone();
    preview.source_location = request.name.clone();
    preview.format = format.to_owned();
    preview.title = document.title;
    preview.author = "OCR 未识别作者".to_owned();
    preview.language = document.language;
    preview.confidence = 0;
    preview.block_count = document.blocks.len();
    preview.char_count = document.text.chars().count();
    preview.input_bytes = request.bytes.len();
    preview.blocks = document
        .blocks
        .iter()
        .take(12)
        .map(|block| block.text.clone())
        .collect();
    preview.excerpt = truncate_chars(&document.text, 420).to_owned();
    preview.content = document.text;
    preview.warnings = document.warnings;
    preview.ocr_pages = document.pages;
    preview.ocr_blocks = document.blocks;
    preview.ocr_run_id = document.run_id;
    preview.ocr_engine_version = document.engine_version;
    preview.ocr_model_version = document.model_version;
    preview.source_asset_path = document.source_asset_path;
    preview.source_hash = sha256_hex(&request.bytes);
    preview.parse_status = if partial {
        "partial_ocr".to_owned()
    } else {
        "reviewing_ocr".to_owned()
    };
    Ok(preview)
}

fn push_ocr_run(data: &mut StoreData, preview: &PreviewRecord) {
    if preview.ocr_run_id.is_empty() || data.ocr_runs.iter().any(|run| run.id == preview.ocr_run_id)
    {
        return;
    }
    data.ocr_runs.push(OcrRunRecord {
        id: preview.ocr_run_id.clone(),
        preview_id: preview.id.clone(),
        status: "reviewing".to_owned(),
        engine_id: ocr::OCR_ENGINE_ID.to_owned(),
        engine_version: preview.ocr_engine_version.clone(),
        model_version: preview.ocr_model_version.clone(),
        language_hints: vec![preview.language.clone()],
        profile: "balanced".to_owned(),
        started_at_ms: unix_ms(),
        completed_at_ms: unix_ms(),
        error_code: None,
        error_message: None,
        source_hash: preview.source_hash.clone(),
    });
}

fn preview_already_exists(data: &StoreData, preview: &PreviewRecord) -> bool {
    !preview.source_hash.is_empty()
        && (data
            .previews
            .iter()
            .any(|item| item.source_hash == preview.source_hash)
            || data
                .sources
                .iter()
                .any(|item| item.source_hash == preview.source_hash))
}

fn cleanup_ocr_assets(root: &Path, preview: &PreviewRecord) {
    if preview.ocr_run_id.is_empty()
        || !preview.ocr_run_id.starts_with("ocr-")
        || preview
            .ocr_run_id
            .chars()
            .any(|character| matches!(character, '/' | '\\' | ':'))
    {
        return;
    }
    for directory in [
        root.join("runs").join(&preview.ocr_run_id),
        root.join("originals").join(&preview.ocr_run_id),
        root.join(&preview.ocr_run_id),
    ] {
        if directory.starts_with(root) {
            let _ = fs::remove_dir_all(directory);
        }
    }
}

fn update_ocr_run_status(data: &mut StoreData, run_id: &str, completed: bool) {
    if let Some(run) = data.ocr_runs.iter_mut().find(|run| run.id == run_id) {
        run.status = if completed {
            "completed".to_owned()
        } else {
            "reviewing".to_owned()
        };
        run.completed_at_ms = unix_ms();
    }
}

#[tauri::command]
pub async fn parse_file(
    state: State<'_, AppState>,
    request: ParseFileRequest,
) -> Result<PreviewRecord, String> {
    if request.name.to_ascii_lowercase().ends_with(".json") && looks_like_capsule(&request.bytes) {
        let mut previews =
            crate::knowledge_exchange::parse_capsule_file(&request.bytes, &request.name)?;
        if previews.is_empty() {
            return Err("知识胶囊中没有可导入文件".to_owned());
        }
        {
            let mut data = state.lock()?;
            for preview in &previews {
                data.previews.push(preview.clone());
            }
            data.operations.push(format!(
                "解析知识胶囊《{}》：{} 个文件",
                request.name,
                previews.len()
            ));
        }
        let data = state.lock()?;
        state.save(&data)?;
        let first = previews.remove(0);
        return Ok(redact_preview_assets(&first));
    }
    let asset_dir = state.ocr_asset_dir.clone();
    let preview =
        tauri::async_runtime::spawn_blocking(move || parse_request_with_ocr(&request, &asset_dir))
            .await
            .map_err(|error| format!("解析任务异常结束：{error}"))??;
    {
        let mut data = state.lock()?;
        if preview_already_exists(&data, &preview) {
            cleanup_ocr_assets(&state.ocr_asset_dir, &preview);
            return Err("该文件内容已经导入，请勿重复添加".to_owned());
        }
        push_ocr_run(&mut data, &preview);
        data.previews.push(preview.clone());
        data.operations.push(format!(
            "解析《{}》：{} 个候选知识点",
            preview.title,
            preview.candidates.len()
        ));
    }
    let data = state.lock()?;
    state.save(&data)?;
    Ok(redact_preview_assets(&preview))
}

#[tauri::command]
pub async fn pick_files_and_parse(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<PickParseResponse, String> {
    let dialog_app = app.clone();
    let paths = tauri::async_runtime::spawn_blocking(move || {
        dialog_app
            .dialog()
            .file()
            .set_title("选择要分析的文件")
            .add_filter(
                "支持的文件",
                &[
                    "html", "htm", "md", "markdown", "txt", "json", "pdf", "docx", "png", "jpg",
                    "jpeg", "webp", "gif",
                ],
            )
            .blocking_pick_files()
    })
    .await
    .map_err(|error| format!("文件选择器异常结束：{error}"))?
    .unwrap_or_default();
    if paths.is_empty() {
        return Ok(PickParseResponse {
            previews: Vec::new(),
            errors: Vec::new(),
        });
    }
    let asset_dir = state.ocr_asset_dir.clone();
    let parsed = tauri::async_runtime::spawn_blocking(move || {
        let mut errors = Vec::new();
        let mut local_paths = Vec::new();
        for path in paths {
            match path.into_path() {
                Ok(path) => local_paths.push(path),
                Err(error) => {
                    errors.push(format!("无法读取文件路径：{error}"));
                }
            }
        }
        parse_local_paths(local_paths, errors, &asset_dir)
    })
    .await
    .map_err(|error| format!("文件分析任务异常结束：{error}"))?;
    if !parsed.previews.is_empty() {
        let mut data = state.lock()?;
        for preview in &parsed.previews {
            if preview_already_exists(&data, preview) {
                cleanup_ocr_assets(&state.ocr_asset_dir, preview);
                continue;
            }
            push_ocr_run(&mut data, preview);
            data.previews.push(preview.clone());
            data.operations.push(format!(
                "解析《{}》：{} 个候选知识点",
                preview.title,
                preview.candidates.len()
            ));
        }
        state.save(&data)?;
    }
    Ok(PickParseResponse {
        previews: redact_previews(&parsed.previews),
        errors: parsed.errors,
    })
}

#[tauri::command]
pub fn dismiss_preview(
    state: State<'_, AppState>,
    preview_id: String,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let preview = data
        .previews
        .iter()
        .find(|preview| preview.id == preview_id)
        .cloned();
    data.previews.retain(|preview| preview.id != preview_id);
    state.save(&data)?;
    if let Some(preview) = preview {
        cleanup_ocr_assets(&state.ocr_asset_dir, &preview);
    }
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub fn update_preview_candidate(
    state: State<'_, AppState>,
    request: UpdatePreviewCandidateRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let preview = data
        .previews
        .iter_mut()
        .find(|preview| preview.id == request.preview_id)
        .ok_or_else(|| "没有找到要修改的待处理资料".to_owned())?;
    let candidate = preview
        .candidates
        .iter_mut()
        .find(|candidate| candidate.id == request.candidate_id)
        .ok_or_else(|| "没有找到要修改的候选知识点".to_owned())?;
    let canonical_name = request.canonical_name.trim();
    let definition = request.definition.trim();
    let quote = request.quote.trim();
    if canonical_name.is_empty() || definition.is_empty() || quote.is_empty() {
        return Err("名称、定义和原文依据均不能为空".to_owned());
    }
    let kp_type = KpType::parse(&request.kp_type)
        .map_err(|_| "知识点类型不合法".to_owned())?
        .as_str()
        .to_owned();
    if !(1..=5).contains(&request.difficulty) {
        return Err("知识点难度必须在 1–5 之间".to_owned());
    }
    let ocr_needs_review = preview
        .ocr_blocks
        .iter()
        .any(|block| block.needs_review && !block.manually_verified);
    let assessment = extraction_quality::assess_with_context(
        canonical_name,
        definition,
        quote,
        &preview.content,
        &preview.title,
        ocr_needs_review,
        &kp_type,
    );
    candidate.canonical_name = truncate_chars(canonical_name, 200).to_owned();
    candidate.definition = truncate_chars(definition, 4_000).to_owned();
    candidate.quote = truncate_chars(quote, 2_000).to_owned();
    candidate.kp_type = kp_type;
    candidate.difficulty = request.difficulty;
    candidate.aliases = request
        .aliases
        .into_iter()
        .map(|value| truncate_chars(value.trim(), 120).to_owned())
        .filter(|value| !value.is_empty())
        .take(20)
        .collect();
    let origin = candidate.origin.clone();
    candidate.signals.retain(|signal| {
        !matches!(
            signal.as_str(),
            "WorkBuddy" | "OpenAICompatible" | "manual-edit"
        )
    });
    candidate.signals.push(origin);
    candidate.signals.push("manual-edit".to_owned());
    candidate.signals.extend(
        request
            .tags
            .into_iter()
            .map(|value| truncate_chars(value.trim(), 40).to_owned())
            .filter(|value| !value.is_empty())
            .take(20),
    );
    candidate.signals.sort();
    candidate.signals.dedup();
    candidate.quality = assessment.level.to_owned();
    candidate.quality_score = assessment.score;
    candidate.validation_issues = assessment.issues;
    candidate.evidence_page = evidence_page_for_quote(&preview.ocr_blocks, quote);
    push_decision(
        &mut data,
        "edit_candidate",
        "candidate",
        &request.candidate_id,
        "用户在确认前修改候选知识点",
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub fn set_preview_target_node(
    state: State<'_, AppState>,
    request: SetPreviewTargetRequest,
) -> Result<(), String> {
    let mut data = state.lock()?;
    let mut staged = data.clone();
    set_preview_target_node_in_data(&mut staged, &request.preview_id, &request.node_id)?;
    state.save(&staged)?;
    *data = staged;
    Ok(())
}

fn set_preview_target_node_in_data(
    data: &mut StoreData,
    preview_id: &str,
    node_id: &str,
) -> Result<(), String> {
    if !data.nodes.iter().any(|node| node.id == node_id) {
        return Err("preview.target_node_missing: 目标知识树节点不存在".to_owned());
    }
    let preview = data
        .previews
        .iter_mut()
        .find(|preview| preview.id == preview_id)
        .ok_or_else(|| "preview.not_found: 没有找到该收件箱资料".to_owned())?;
    preview.target_node_id = node_id.to_owned();
    Ok(())
}

#[tauri::command]
pub fn verify_ocr_page(
    state: State<'_, AppState>,
    request: VerifyOcrPageRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let preview = data
        .previews
        .iter_mut()
        .find(|preview| preview.id == request.preview_id)
        .ok_or_else(|| "没有找到要校对的 OCR 资料".to_owned())?;
    let page = preview
        .ocr_pages
        .iter_mut()
        .find(|page| page.page_number == request.page_number)
        .ok_or_else(|| "没有找到该 OCR 页面".to_owned())?;
    page.status = if request.verified {
        "completed".to_owned()
    } else {
        "reviewing".to_owned()
    };
    for block in preview
        .ocr_blocks
        .iter_mut()
        .filter(|block| block.page_number == request.page_number)
    {
        block.manually_verified = request.verified;
        block.needs_review = !request.verified;
    }
    let run_id = preview.ocr_run_id.clone();
    let completed = preview
        .ocr_pages
        .iter()
        .all(|page| page.status == "completed");
    reassess_preview_candidates(preview);
    update_ocr_run_status(&mut data, &run_id, completed);
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub async fn retry_preview_ocr(
    state: State<'_, AppState>,
    request: RetryOcrRequest,
) -> Result<AppSnapshot, String> {
    let (source_path, file_name, source_kind) = {
        let data = state.lock()?;
        let preview = data
            .previews
            .iter()
            .find(|preview| preview.id == request.preview_id)
            .ok_or_else(|| "没有找到要重新识别的 OCR 资料".to_owned())?;
        if preview.source_asset_path.is_empty() {
            return Err("该资料没有保存 OCR 原始文件，无法重新识别".to_owned());
        }
        (
            PathBuf::from(&preview.source_asset_path),
            preview.file_name.clone(),
            preview.source_platform.clone(),
        )
    };
    let bytes =
        fs::read(&source_path).map_err(|error| format!("无法读取 OCR 原始文件：{error}"))?;
    let asset_dir = state.ocr_asset_dir.clone();
    let refreshed = tauri::async_runtime::spawn_blocking(move || {
        let parse_request = ParseFileRequest {
            name: file_name,
            bytes: bytes.clone(),
            content_type: None,
            source_kind: Some(source_kind),
        };
        if ocr::is_pdf_bytes(&bytes) {
            let document = ocr::extract_pdf(&bytes, &parse_request.name, &asset_dir)?;
            preview_from_ocr(&parse_request, document, "PDF")
        } else {
            let document = ocr::extract_image(&bytes, &parse_request.name, &asset_dir)?;
            preview_from_ocr(&parse_request, document, "图片")
        }
    })
    .await
    .map_err(|error| format!("OCR 重新识别任务异常结束：{error}"))??;
    let mut data = state.lock()?;
    let index = data
        .previews
        .iter()
        .position(|preview| preview.id == request.preview_id)
        .ok_or_else(|| "OCR 任务对应的资料已经不存在".to_owned())?;
    let old_preview = data.previews[index].clone();
    let mut replacement = refreshed;
    replacement.id = old_preview.id.clone();
    push_ocr_run(&mut data, &replacement);
    data.previews[index] = replacement;
    state.save(&data)?;
    cleanup_ocr_assets(&state.ocr_asset_dir, &old_preview);
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub fn update_ocr_block(
    state: State<'_, AppState>,
    request: UpdateOcrBlockRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let preview = data
        .previews
        .iter_mut()
        .find(|preview| preview.id == request.preview_id)
        .ok_or_else(|| "没有找到要校对的 OCR 资料".to_owned())?;
    let block = preview
        .ocr_blocks
        .iter_mut()
        .find(|block| block.id == request.block_id)
        .ok_or_else(|| "没有找到要校对的 OCR 文本块".to_owned())?;
    let text = request.text.trim();
    if text.is_empty() {
        return Err("OCR 文本不能为空；无法辨认时请使用“标记整页已校对”以外的处理方式".to_owned());
    }
    block.text = truncate_chars(text, 8_000).to_owned();
    block.manually_verified = request.verified;
    block.needs_review = !request.verified;
    let page_number = block.page_number;
    let page_complete = preview
        .ocr_blocks
        .iter()
        .filter(|item| item.page_number == page_number)
        .all(|item| item.manually_verified || !item.needs_review);
    if let Some(page) = preview
        .ocr_pages
        .iter_mut()
        .find(|page| page.page_number == page_number)
    {
        page.status = if page_complete {
            "completed".to_owned()
        } else {
            "reviewing".to_owned()
        };
    }
    preview.content = preview
        .ocr_blocks
        .iter()
        .map(|block| block.text.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");
    reassess_preview_candidates(preview);
    let run_id = preview.ocr_run_id.clone();
    let completed = preview
        .ocr_pages
        .iter()
        .all(|page| page.status == "completed");
    update_ocr_run_status(&mut data, &run_id, completed);
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

fn reassess_preview_candidates(preview: &mut PreviewRecord) {
    let content = if preview.content.trim().is_empty() {
        preview.blocks.join("\n")
    } else {
        preview.content.clone()
    };
    let ocr_needs_review = preview
        .ocr_blocks
        .iter()
        .any(|block| block.needs_review && !block.manually_verified);
    for candidate in &mut preview.candidates {
        let quality = extraction_quality::assess_with_context(
            &candidate.canonical_name,
            &candidate.definition,
            &candidate.quote,
            &content,
            &preview.title,
            ocr_needs_review,
            &candidate.kp_type,
        );
        candidate.quality = quality.level.to_owned();
        candidate.quality_score = quality.score;
        candidate.validation_issues = quality.issues;
    }
}

#[tauri::command]
pub fn commit_preview(
    state: State<'_, AppState>,
    request: CommitPreviewRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    commit_one(
        &mut data,
        &request.preview_id,
        &request.node_id,
        &request.candidate_ids,
    )?;
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn commit_all_previews(
    state: State<'_, AppState>,
    request: CommitAllRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    if data.previews.is_empty() {
        return Err("收件箱中没有待整理内容".to_owned());
    }
    let entries = data
        .previews
        .iter()
        .filter_map(|preview| {
            let candidate_ids = preview
                .candidates
                .iter()
                .filter(|candidate| extraction_quality::is_ready(&candidate.quality))
                .map(|candidate| candidate.id.clone())
                .collect::<Vec<_>>();
            (!candidate_ids.is_empty()).then(|| (preview.id.clone(), candidate_ids))
        })
        .collect::<Vec<_>>();
    if entries.is_empty() {
        return Err(
            "收件箱中的候选都是未校验草稿。请先核对并手动选择，或配置模型重新提取。".to_owned(),
        );
    }
    let remaining = data.previews.len().saturating_sub(entries.len());
    for (preview_id, candidate_ids) in entries {
        commit_one(&mut data, &preview_id, &request.node_id, &candidate_ids)?;
    }
    if remaining > 0 {
        data.operations.push(format!(
            "批量整理跳过 {remaining} 篇仅含待修正或低质量候选的资料；内容仍保留在收件箱"
        ));
    }
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn rate_review(
    state: State<'_, AppState>,
    request: RateReviewRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let rating = ReviewRating::parse(&request.rating).map_err(|_| "未知的复习评级".to_owned())?;
    let index = data
        .reviews
        .iter()
        .position(|review| review.kp_id == request.kp_id)
        .ok_or_else(|| "这张复习卡不存在".to_owned())?;
    let now_ms = unix_ms();
    let previous_record = data.reviews[index].memory.clone();
    let previous = (previous_record.reps > 0).then_some(ReviewMemory {
        stability: previous_record.stability,
        difficulty: previous_record.difficulty,
        reps: previous_record.reps,
        lapses: previous_record.lapses,
        last_review_ms: previous_record.last_review_ms,
    });
    let elapsed_days = if previous.is_some() {
        now_ms.saturating_sub(previous_record.last_review_ms) as f64 / 86_400_000.0
    } else {
        0.0
    };
    let update = schedule_review(previous.as_ref(), rating, elapsed_days, now_ms, None)
        .map_err(|error| error.code.to_owned())?;
    let interval_days = update.interval_days;
    let review = &mut data.reviews[index];
    review.reviews = update.memory.reps;
    review.due = false;
    review.last_rating = request.rating.clone();
    review.interval_days = interval_days;
    review.memory = crate::model::ReviewMemoryRecord {
        stability: update.memory.stability,
        difficulty: update.memory.difficulty,
        reps: update.memory.reps,
        lapses: update.memory.lapses,
        last_review_ms: update.memory.last_review_ms,
        due_at_ms: update.due_at_ms,
    };
    let title = data
        .knowledge_points
        .iter()
        .find(|kp| kp.id == request.kp_id)
        .map(|kp| kp.canonical_name.clone())
        .unwrap_or_else(|| "知识点".to_owned());
    data.operations
        .push(format!("复习「{title}」：{interval_days} 天后再次出现"));
    push_decision(
        &mut data,
        "review_card",
        "knowledge_point",
        &request.kp_id,
        &format!("复习评级 {}，下次间隔 {} 天", request.rating, interval_days),
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub fn response_style_questionnaire() -> ResponseStyleQuestionnaire {
    questionnaire()
}

#[tauri::command]
pub fn save_response_style(
    state: State<'_, AppState>,
    request: SaveResponseStyleRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    apply_response_style(&mut data, &request)?;
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub fn storage_status(state: State<'_, AppState>) -> Result<StorageStatus, String> {
    state
        .storage
        .lock()
        .map_err(|_| "本地存储状态暂时不可用。".to_owned())
        .map(|mut storage| storage.status())
}

#[tauri::command]
pub fn restore_storage_backup(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    restore_latest_payload(&state, "已从最近一次有效备份恢复本地知识库。")
}

#[tauri::command]
pub fn undo_last_change(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    restore_latest_payload(
        &state,
        "已撤销至上一次本地修订。若继续撤销，将按备份顺序回到更早版本。",
    )
}

fn restore_latest_payload(state: &AppState, message: &str) -> Result<AppSnapshot, String> {
    let payload = state
        .storage
        .lock()
        .map_err(|_| "本地存储状态暂时不可用。".to_owned())?
        .recover_latest_backup()?;
    let mut data: StoreData =
        serde_json::from_slice(&payload).map_err(|error| format!("备份内容无法读取：{error}"))?;
    if !(2..=CURRENT_DATA_VERSION).contains(&data.version) {
        return Err(format!("备份数据版本 {} 不受支持", data.version));
    }
    data.version = CURRENT_DATA_VERSION;
    migrate_store_data(&mut data);
    state
        .storage
        .lock()
        .map_err(|_| "本地存储状态暂时不可用。".to_owned())?
        .save(&data)?;
    {
        let mut current = state.lock()?;
        *current = data;
    }
    let data = state.lock()?;
    let mut view = snapshot(&data, None);
    view.service.model_connected = api_key().ok().flatten().is_some();
    view.service.message = message.to_owned();
    Ok(view)
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

#[tauri::command]
pub async fn run_agent(
    app: AppHandle,
    state: State<'_, AppState>,
    request: RunAgentRequest,
) -> Result<AgentRunResponse, String> {
    let run_id = new_id("run");
    let cancelled = state.register_agent_run(&run_id)?;
    let control = AgentRunControl::new(run_id.clone(), cancelled, Some(app));
    control.emit("starting", "协调员", "正在启动 Agent 任务", "running");
    let result = run_agent_controlled(&state, request, &control).await;
    let was_cancelled = control.is_cancelled();
    state.finish_agent_run(&run_id);
    if was_cancelled {
        control.emit("cancelled", "系统", "任务已停止，未写入知识库", "cancelled");
        return Ok(cancelled_agent_response(&control));
    }
    result
}

#[tauri::command]
pub fn agent_cancel(
    state: State<'_, AppState>,
    request: CancelAgentRequest,
) -> Result<bool, String> {
    state.cancel_agent_run(&request.run_id)
}

async fn run_agent_controlled(
    state: &State<'_, AppState>,
    request: RunAgentRequest,
    control: &AgentRunControl,
) -> Result<AgentRunResponse, String> {
    let mode_label = request.mode.trim().to_ascii_lowercase();
    let route = route_agent_intent(&request.goal, request.intent, &mode_label);
    if route == AgentRoute::GapAnalysis {
        control.emit(
            "scanning",
            "缺口分析器",
            "正在扫描知识树结构缺口",
            "running",
        );
        if control.is_cancelled() {
            return Err("agent.cancelled".to_owned());
        }
        let mut data = state.lock()?;
        let response = run_gap_agent(
            &data,
            &request.selected_node_id,
            control.run_id().to_owned(),
        );
        if control.is_cancelled() {
            return Err("agent.cancelled".to_owned());
        }
        record_agent_run(&mut data, &request.goal, &response);
        state.save(&data)?;
        control.emit("completed", "缺口分析器", "知识缺口扫描完成", "done");
        return Ok(response);
    }
    if matches!(route, AgentRoute::Local | AgentRoute::InboxWrite) {
        if control.is_cancelled() {
            return Err("agent.cancelled".to_owned());
        }
        let mut data = state.lock()?;
        let mut response = run_local_agent(
            &request.goal,
            &data,
            &request.selected_node_id,
            control.run_id().to_owned(),
            control.clone(),
        )?;
        if control.is_cancelled() {
            return Err("agent.cancelled".to_owned());
        }
        if route == AgentRoute::InboxWrite {
            response.warnings.push(
                "整理收件箱属于本地写操作，已自动切换为本地 Agent，不会交给在线多 Agent 生成报告。"
                    .to_owned(),
            );
        }
        record_agent_run(&mut data, &request.goal, &response);
        state.save(&data)?;
        return Ok(response);
    }
    let (data_snapshot, config) = {
        let data = state.lock()?;
        (data.clone(), data.llm.clone())
    };
    let mode = AgentMode::parse(&mode_label);
    let use_tool_runtime = matches!(mode, AgentMode::Single)
        || matches!(mode, AgentMode::Auto) && !should_decompose(&request.goal);
    let workbuddy_connected = workbuddy::broker_session()?.is_some();
    let mut response = if workbuddy_connected {
        control.emit("connecting", "WorkBuddy", "正在检查模型连接", "running");
        let model = data_snapshot.workbuddy.model.trim().to_owned();
        if model.is_empty() {
            return Err("请先在 WorkBuddy 设置中选择系统全局模型".to_owned());
        }
        let broker_url = state.workbuddy_broker_url()?;
        state.ensure_workbuddy_broker(&broker_url).await?;
        if control.is_cancelled() {
            return Err("agent.cancelled".to_owned());
        }
        if use_tool_runtime {
            let goal = request.goal.clone();
            let node_id = request.selected_node_id.clone();
            let data = data_snapshot.clone();
            let backend = OwnedLlmBackend::WorkBuddy { broker_url, model };
            let mode = if matches!(mode, AgentMode::Single) {
                "single-tool"
            } else {
                "auto-tool"
            };
            let run_id = control.run_id().to_owned();
            let control = control.clone();
            tauri::async_runtime::spawn_blocking(move || {
                run_tool_agent(&goal, &node_id, mode, &data, backend, run_id, control)
            })
            .await
            .map_err(|error| format!("Agent 工具循环异常结束：{error}"))??
        } else {
            let backend = LlmBackend::WorkBuddy {
                broker_url: &broker_url,
                model: &model,
            };
            run_smart_agent(
                &request.goal,
                &request.selected_node_id,
                mode,
                &data_snapshot,
                &backend,
                control,
            )
            .await?
        }
    } else {
        let key = api_key()?;
        let Some(key) = key else {
            let mut data = state.lock()?;
            let mut local = run_local_agent(
                &request.goal,
                &data,
                &request.selected_node_id,
                control.run_id().to_owned(),
                control.clone(),
            )?;
            if control.is_cancelled() {
                return Err("agent.cancelled".to_owned());
            }
            local
                .warnings
                .push("尚未连接 WorkBuddy 且未配置兼容模型，本次使用本地 Agent。".to_owned());
            local.mode = "local".to_owned();
            record_agent_run(&mut data, &request.goal, &local);
            state.save(&data)?;
            return Ok(local);
        };
        let mut response = if use_tool_runtime {
            let goal = request.goal.clone();
            let node_id = request.selected_node_id.clone();
            let data = data_snapshot.clone();
            let backend = OwnedLlmBackend::OpenAi {
                config: config.clone(),
                key,
            };
            let mode = if matches!(mode, AgentMode::Single) {
                "single-tool"
            } else {
                "auto-tool"
            };
            let run_id = control.run_id().to_owned();
            let control = control.clone();
            tauri::async_runtime::spawn_blocking(move || {
                run_tool_agent(&goal, &node_id, mode, &data, backend, run_id, control)
            })
            .await
            .map_err(|error| format!("Agent 工具循环异常结束：{error}"))??
        } else {
            let backend = LlmBackend::OpenAi {
                config: &config,
                key: &key,
            };
            run_smart_agent(
                &request.goal,
                &request.selected_node_id,
                mode,
                &data_snapshot,
                &backend,
                control,
            )
            .await?
        };
        response
            .warnings
            .push("WorkBuddy 未连接，当前使用兼容 API 模型通道。".to_owned());
        response
    };
    if control.is_cancelled() {
        return Err("agent.cancelled".to_owned());
    }
    let mut data = state.lock()?;
    record_agent_run(&mut data, &request.goal, &response);
    state.save(&data)?;
    response.mode = response.mode.trim().to_owned();
    Ok(response)
}

fn cancelled_agent_response(control: &AgentRunControl) -> AgentRunResponse {
    AgentRunResponse {
        run_id: control.run_id().to_owned(),
        state: "cancelled".to_owned(),
        termination: "Cancelled".to_owned(),
        summary: "任务已停止，未记录 Agent 结果，也未写入知识点或来源。已发给云端模型的请求可能仍在上游完成，但不会回写本地知识库。"
            .to_owned(),
        plan: Vec::new(),
        steps: Vec::new(),
        can_apply: false,
        apply_label: String::new(),
        mode: "cancelled".to_owned(),
        warnings: Vec::new(),
    }
}

fn record_agent_run(data: &mut StoreData, goal: &str, response: &AgentRunResponse) {
    data.agent_runs.push(AgentRunRecord {
        id: response.run_id.clone(),
        goal: goal.to_owned(),
        mode: response.mode.clone(),
        summary: response.summary.clone(),
        created_at: "刚刚".to_owned(),
        created_at_ms: unix_ms(),
        steps: response
            .steps
            .iter()
            .map(|step| AgentRunStepRecord {
                seq: step.seq,
                tool: step.tool.clone(),
                tool_label: step.tool_label.clone(),
                intent: step.intent.clone(),
                status: step.status.clone(),
                detail: step.detail.clone(),
            })
            .collect(),
    });
    if data.agent_runs.len() > 50 {
        let excess = data.agent_runs.len() - 50;
        data.agent_runs.drain(0..excess);
    }
    push_decision(
        data,
        "agent_run",
        "agent_run",
        &response.run_id,
        &format!("Agent 完成「{}」：{}", goal, response.mode),
        Some(&response.run_id),
    );
    data.operations
        .push(format!("Agent 完成「{}」：{}", goal, response.mode));
}

#[tauri::command]
pub fn search_knowledge(
    state: State<'_, AppState>,
    query: String,
) -> Result<SearchKnowledgeResponse, String> {
    let data = state.lock()?;
    search_knowledge_in_data(&data, &query)
}

fn search_knowledge_in_data(
    data: &StoreData,
    query: &str,
) -> Result<SearchKnowledgeResponse, String> {
    let query = query.trim();
    if query.is_empty() {
        return Err("搜索内容不能为空".to_owned());
    }
    let query = truncate_chars(query, 200);
    let documents = data
        .knowledge_points
        .iter()
        .map(|kp| {
            let mut terms = Vec::new();
            terms.push(kp.canonical_name.clone());
            terms.extend(kp.aliases.iter().cloned());
            terms.extend(kp.tags.iter().cloned());
            (
                kp.id.clone(),
                format!(
                    "{} {} {} {}",
                    kp.canonical_name,
                    kp.definition,
                    kp.aliases.join(" "),
                    kp.tags.join(" ")
                ),
                terms,
            )
        })
        .collect::<Vec<_>>();
    let term_refs = documents
        .iter()
        .map(|(_, _, terms)| terms.iter().map(String::as_str).collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let index_docs = documents
        .iter()
        .zip(term_refs.iter())
        .map(|((id, text, _), terms)| IndexDoc::new(id, text, terms))
        .collect::<Vec<_>>();
    let index = Index::build_with(&index_docs, &BuildOptions::default())
        .map_err(|error| format!("知识索引构建失败（{}）", error.code.as_str()))?;
    let result = index
        .query(&Query::new(query, 20))
        .map_err(|error| format!("知识检索失败（{}）", error.code.as_str()))?;
    Ok(SearchKnowledgeResponse {
        hits: result
            .hits
            .into_iter()
            .map(|hit| SearchKnowledgeHit {
                kp_id: hit.doc_id,
                score: hit.score,
                matched_terms: hit.matched_terms,
                canonical_match: hit.fields.canonical,
                alias_match: hit.fields.alias,
                tag_match: hit.fields.tag,
                text_match: hit.fields.text,
            })
            .collect(),
        docs_indexed: index.len(),
        terms_indexed: index.terms_indexed(),
        warnings: result
            .warnings
            .into_iter()
            .map(|warning| warning.code.as_str().to_owned())
            .collect(),
    })
}

fn is_inbox_write_intent(goal: &str) -> bool {
    let compact = goal
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    compact.contains("收件箱")
        && ["整理", "挂载", "入库", "合并", "分类"]
            .iter()
            .any(|action| compact.contains(action))
}

fn is_gap_analysis_intent(goal: &str) -> bool {
    let compact = goal
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect::<String>();
    compact.contains("缺口")
        && ["找", "扫描", "分析", "缺失", "哪里", "前置"]
            .iter()
            .any(|action| compact.contains(action))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AgentRoute {
    GapAnalysis,
    InboxWrite,
    Local,
    General,
}

fn route_agent_intent(goal: &str, intent: Option<AgentIntent>, mode: &str) -> AgentRoute {
    match intent {
        Some(AgentIntent::ScanKnowledgeGaps) => AgentRoute::GapAnalysis,
        Some(AgentIntent::OrganizeInbox) if mode == "local" => AgentRoute::Local,
        Some(AgentIntent::OrganizeInbox) => AgentRoute::InboxWrite,
        None if is_gap_analysis_intent(goal) => AgentRoute::GapAnalysis,
        None if mode == "local" => AgentRoute::Local,
        None if is_inbox_write_intent(goal) => AgentRoute::InboxWrite,
        None => AgentRoute::General,
    }
}

fn run_gap_agent(data: &StoreData, selected_node_id: &str, run_id: String) -> AgentRunResponse {
    let report = build_gap_report(data);
    let selected = data
        .nodes
        .iter()
        .find(|node| node.id == selected_node_id)
        .or_else(|| data.nodes.first());
    let selected_title = selected
        .map(|node| node.title.as_str())
        .unwrap_or("我的知识");
    let selected_id = selected
        .map(|node| node.id.as_str())
        .unwrap_or("root-personal");
    let findings = if report.findings.is_empty() {
        format!(
            "扫描 {selected_title} 及整棵树共 {} 个节点，叶子覆盖率 {}%。本轮没有发现显式缺口、无内容叶子或悬空前置。",
            report.scanned_nodes, report.coverage_percent
        )
    } else {
        report
            .findings
            .iter()
            .take(6)
            .map(|finding| {
                format!(
                    "{}：{}（{}）",
                    finding.title, finding.reason, finding.severity
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    AgentRunResponse {
        run_id,
        state: "done".to_owned(),
        termination: "GoalReached".to_owned(),
        summary: findings,
        plan: vec![
            AgentPlanView {
                seq: 1,
                intent: format!("定位知识树分支「{selected_title}」"),
                tool: "tree_query".to_owned(),
                role: "缺口分析器".to_owned(),
            },
            AgentPlanView {
                seq: 2,
                intent: "执行确定性知识缺口扫描".to_owned(),
                tool: "scan_gaps".to_owned(),
                role: "缺口分析器".to_owned(),
            },
        ],
        steps: vec![
            AgentStepView {
                seq: 1,
                tool: "tree_query".to_owned(),
                tool_label: "查询知识树".to_owned(),
                intent: "定位扫描范围".to_owned(),
                status: "ok".to_owned(),
                detail: format!(
                    "当前节点：{selected_title}（{selected_id}），共 {} 个树节点。",
                    data.nodes.len()
                ),
            },
            AgentStepView {
                seq: 2,
                tool: "scan_gaps".to_owned(),
                tool_label: "扫描知识缺口".to_owned(),
                intent: "检查缺内容叶子、显式缺口和相关来源".to_owned(),
                status: "ok".to_owned(),
                detail: format!(
                    "扫描 {} 个节点，叶子覆盖率 {}%，发现 {} 个缺口。",
                    report.scanned_nodes,
                    report.coverage_percent,
                    report.findings.len()
                ),
            },
        ],
        can_apply: false,
        apply_label: String::new(),
        mode: "local-gap-tool".to_owned(),
        warnings: vec!["缺口表示知识库结构覆盖不足，不等同于用户已经掌握的判断。".to_owned()],
    }
}

#[tauri::command]
pub fn llm_config_get(state: State<'_, AppState>) -> Result<LlmConfigPublic, String> {
    let data = state.lock()?;
    Ok(public_config(&data.llm))
}

#[tauri::command]
pub fn llm_config_save(
    state: State<'_, AppState>,
    request: LlmConfigRequest,
) -> Result<LlmConfigPublic, String> {
    let base_url = request.base_url.trim().trim_end_matches('/').to_owned();
    if !base_url.starts_with("https://") {
        return Err("模型 Base URL 必须以 https:// 开头".to_owned());
    }
    let model = request.model.trim().to_owned();
    if model.is_empty() || model.chars().count() > 120 {
        return Err("模型名称不能为空且不能超过 120 个字符".to_owned());
    }
    if let Some(key) = request
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
    {
        save_api_key(key)?;
    }
    let mut data = state.lock()?;
    data.llm = LlmConfigRecord { base_url, model };
    data.operations.push("在线模型配置已更新".to_owned());
    let config = data.llm.clone();
    state.save(&data)?;
    drop(data);
    Ok(public_config(&config))
}

#[tauri::command]
pub fn llm_config_clear_key(state: State<'_, AppState>) -> Result<LlmConfigPublic, String> {
    clear_api_key()?;
    let data = state.lock()?;
    let config = data.llm.clone();
    Ok(public_config(&config))
}

#[tauri::command]
pub async fn llm_test_connection(
    state: State<'_, AppState>,
    request: LlmConfigRequest,
) -> Result<String, String> {
    let stored = state.lock()?.llm.clone();
    let config = LlmConfigRecord {
        base_url: if request.base_url.trim().is_empty() {
            stored.base_url
        } else {
            request.base_url.trim().trim_end_matches('/').to_owned()
        },
        model: if request.model.trim().is_empty() {
            stored.model
        } else {
            request.model.trim().to_owned()
        },
    };
    let key = match request
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => value.to_owned(),
        None => api_key()?.ok_or_else(|| "尚未保存 API Key".to_owned())?,
    };
    test_connection(&config, &key).await
}

#[tauri::command]
pub async fn workbuddy_status(state: State<'_, AppState>) -> Result<WorkBuddyStatus, String> {
    let (config, mut status) = {
        let data = state.lock()?;
        let status = workbuddy::public_status(&data.workbuddy);
        (data.workbuddy.clone(), status)
    };
    if !status.connected {
        return Ok(status);
    }
    let broker_url = state.workbuddy_broker_url()?;
    if let Err(error) = state.ensure_workbuddy_broker(&broker_url).await {
        status.connected = workbuddy::broker_session()?.is_some();
        status.message = format!("WorkBuddy 登录凭据已安全保留，后台服务恢复后会自动重连：{error}");
        status.capabilities = workbuddy::WorkBuddyCapabilities::connected(
            false,
            false,
            Err("后台服务恢复后可重新检查云端任务".to_owned()),
        );
        return Ok(status);
    }
    let broker_capabilities = workbuddy::probe_broker(&broker_url)
        .await
        .map(|health| health.capabilities)
        .unwrap_or_default();
    let chat_available = broker_capabilities.iter().any(|value| value == "chat")
        && broker_capabilities
            .iter()
            .any(|value| value == "persistent-sessions");
    let material_available = broker_capabilities
        .iter()
        .any(|value| value == "knowledge-points");
    let task_result = workbuddy::list_tasks(&broker_url, 1, 1).await.map(|_| ());
    match workbuddy::profile(&broker_url).await {
        Ok(_) => {
            status.connected = true;
            status.model = config.model;
            status.message = "WorkBuddy 账号已连接，登录状态已从本机安全恢复。".to_owned();
            status.capabilities = workbuddy::WorkBuddyCapabilities::connected(
                chat_available,
                material_available,
                task_result,
            );
        }
        Err(error) => {
            status.connected = workbuddy::broker_session()?.is_some();
            status.message = if !status.connected {
                "WorkBuddy 登录已失效，请重新连接账号。".to_owned()
            } else {
                format!("WorkBuddy 登录凭据已保留，当前网络或账号服务暂时不可用：{error}")
            };
            status.capabilities = if status.connected {
                workbuddy::WorkBuddyCapabilities::connected(
                    chat_available,
                    material_available,
                    task_result,
                )
            } else {
                workbuddy::WorkBuddyCapabilities::disconnected()
            };
        }
    }
    Ok(status)
}

#[tauri::command]
pub async fn model_health(state: State<'_, AppState>) -> Result<ModelHealth, String> {
    Ok(compute_model_health(state).await)
}

async fn compute_model_health(state: State<'_, AppState>) -> ModelHealth {
    let (config, llm) = state
        .lock()
        .ok()
        .map(|data| (data.workbuddy.clone(), data.llm.clone()))
        .unzip();
    let session = workbuddy::broker_session();
    let compat_key = api_key().ok().flatten();
    let checked = unix_ms();
    if matches!(session, Ok(Some(_))) {
        let broker_url = match state.workbuddy_broker_url() {
            Ok(value) => value,
            Err(error) => {
                return ModelHealth {
                    status: "invalid".to_owned(),
                    provider: Some("workbuddy".to_owned()),
                    model: config.as_ref().map(|value| value.model.clone()),
                    broker_version: None,
                    required_broker_version: Some("3".to_owned()),
                    health_check: false,
                    session_valid: false,
                    model_catalog_available: false,
                    last_checked_at: checked,
                    error_code: Some("broker.url_invalid".to_owned()),
                    error_message: Some(error),
                    suggested_action: Some("configure".to_owned()),
                    capabilities: workbuddy::WorkBuddyCapabilities::disconnected(),
                };
            }
        };
        if let Err(error) = state.ensure_workbuddy_broker(&broker_url).await {
            return ModelHealth {
                status: "invalid".to_owned(),
                provider: Some("workbuddy".to_owned()),
                model: config.as_ref().map(|value| value.model.clone()),
                broker_version: None,
                required_broker_version: Some("3".to_owned()),
                health_check: false,
                session_valid: true,
                model_catalog_available: false,
                last_checked_at: checked,
                error_code: Some("broker.version_incompatible".to_owned()),
                error_message: Some(error),
                suggested_action: Some("update_broker".to_owned()),
                capabilities: workbuddy::WorkBuddyCapabilities::connected(
                    false,
                    false,
                    Err("后台服务恢复后可重新检查云端任务".to_owned()),
                ),
            };
        }
        let broker_health = workbuddy::probe_broker(&broker_url).await.ok();
        let broker_version = broker_health
            .as_ref()
            .map(|health| health.api_version.to_string());
        let broker_capabilities = broker_health
            .as_ref()
            .map(|health| health.capabilities.clone())
            .unwrap_or_default();
        let chat_available = broker_capabilities.iter().any(|value| value == "chat")
            && broker_capabilities
                .iter()
                .any(|value| value == "persistent-sessions");
        let material_available = broker_capabilities
            .iter()
            .any(|value| value == "knowledge-points");
        let task_result = workbuddy::list_tasks(&broker_url, 1, 1).await.map(|_| ());
        let capabilities = workbuddy::WorkBuddyCapabilities::connected(
            chat_available,
            material_available,
            task_result,
        );
        let model = config
            .as_ref()
            .map(|value| value.model.trim().to_owned())
            .filter(|value| !value.is_empty());
        match workbuddy::models(&broker_url).await {
            Ok(models) => {
                let catalog_matches = model
                    .as_ref()
                    .is_some_and(|selected| models.iter().any(|item| &item.id == selected));
                if catalog_matches {
                    ModelHealth {
                        status: "ready".to_owned(),
                        provider: Some("workbuddy".to_owned()),
                        model,
                        broker_version,
                        required_broker_version: Some("3".to_owned()),
                        health_check: true,
                        session_valid: true,
                        model_catalog_available: true,
                        last_checked_at: checked,
                        error_code: None,
                        error_message: None,
                        suggested_action: None,
                        capabilities: capabilities.clone(),
                    }
                } else {
                    ModelHealth {
                        status: "authenticated_unavailable".to_owned(),
                        provider: Some("workbuddy".to_owned()),
                        model,
                        broker_version,
                        required_broker_version: Some("3".to_owned()),
                        health_check: true,
                        session_valid: true,
                        model_catalog_available: true,
                        last_checked_at: checked,
                        error_code: Some("model.not_selected".to_owned()),
                        error_message: Some("WorkBuddy 已登录，但尚未选择可用模型".to_owned()),
                        suggested_action: Some("configure".to_owned()),
                        capabilities: capabilities.clone(),
                    }
                }
            }
            Err(error) => {
                let login_invalid = error.contains("登录已失效") || error.contains("尚未连接");
                ModelHealth {
                    status: if login_invalid {
                        "invalid"
                    } else {
                        "authenticated_unavailable"
                    }
                    .to_owned(),
                    provider: Some("workbuddy".to_owned()),
                    model,
                    broker_version,
                    required_broker_version: Some("3".to_owned()),
                    health_check: true,
                    session_valid: !login_invalid,
                    model_catalog_available: false,
                    last_checked_at: checked,
                    error_code: Some(
                        if login_invalid {
                            "model.session.invalid"
                        } else {
                            "model.catalog.unavailable"
                        }
                        .to_owned(),
                    ),
                    error_message: Some(error),
                    suggested_action: Some(
                        if login_invalid { "login" } else { "retry" }.to_owned(),
                    ),
                    capabilities: if login_invalid {
                        workbuddy::WorkBuddyCapabilities::disconnected()
                    } else {
                        capabilities.clone()
                    },
                }
            }
        }
    } else if compat_key.is_some()
        && llm
            .as_ref()
            .is_some_and(|value| !value.model.trim().is_empty())
    {
        ModelHealth {
            status: "ready".to_owned(),
            provider: Some("compatible-api".to_owned()),
            model: llm.map(|value| value.model),
            broker_version: None,
            required_broker_version: None,
            health_check: true,
            session_valid: true,
            model_catalog_available: true,
            last_checked_at: checked,
            error_code: None,
            error_message: None,
            suggested_action: None,
            capabilities: workbuddy::WorkBuddyCapabilities::compatible_api(),
        }
    } else {
        ModelHealth {
            status: "unconfigured".to_owned(),
            provider: None,
            model: None,
            broker_version: None,
            required_broker_version: Some("3".to_owned()),
            health_check: false,
            session_valid: false,
            model_catalog_available: false,
            last_checked_at: checked,
            error_code: None,
            error_message: None,
            suggested_action: Some("configure".to_owned()),
            capabilities: workbuddy::WorkBuddyCapabilities::disconnected(),
        }
    }
}

#[tauri::command]
pub fn workbuddy_config_save(
    state: State<'_, AppState>,
    request: WorkBuddyConfigRequest,
) -> Result<WorkBuddyStatus, String> {
    let broker_url = workbuddy::validate_broker_url(&request.broker_url)?;
    let mut data = state.lock()?;
    let model = data.workbuddy.model.clone();
    data.workbuddy = WorkBuddyConfigRecord { broker_url, model };
    data.operations
        .push("WorkBuddy Broker 配置已更新".to_owned());
    state.save(&data)?;
    Ok(workbuddy::public_status(&data.workbuddy))
}

#[tauri::command]
pub async fn workbuddy_login(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    let previous = state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())?
        .take();
    if let Some(previous) = previous {
        let _ = workbuddy::cancel_qr_login(&previous).await;
    }
    workbuddy::login(&broker_url).await
}

#[tauri::command]
pub async fn workbuddy_qr_start(
    state: State<'_, AppState>,
) -> Result<workbuddy::WorkBuddyQrStart, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    let previous = state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())?
        .take();
    if let Some(previous) = previous
        && let Err(error) = workbuddy::cancel_qr_login(&previous).await
    {
        *state
            .workbuddy_qr
            .lock()
            .map_err(|_| "扫码登录状态不可用".to_owned())? = Some(previous);
        return Err(error);
    }
    let (display, active) = workbuddy::begin_qr_login(&broker_url).await?;
    *state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())? = Some(active);
    Ok(display)
}

#[tauri::command]
pub async fn workbuddy_qr_poll(
    state: State<'_, AppState>,
) -> Result<workbuddy::WorkBuddyQrStatus, String> {
    let active = state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())?
        .clone()
        .ok_or_else(|| "当前没有进行中的扫码登录，请重新生成二维码".to_owned())?;
    let result = workbuddy::poll_qr_login(&active).await?;
    if result.finished {
        let mut current = state
            .workbuddy_qr
            .lock()
            .map_err(|_| "扫码登录状态不可用".to_owned())?;
        if current
            .as_ref()
            .is_some_and(|login| login.login_id == active.login_id)
        {
            *current = None;
        }
    }
    Ok(result.status)
}

#[tauri::command]
pub async fn workbuddy_qr_cancel(state: State<'_, AppState>) -> Result<(), String> {
    let active = state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())?
        .take();
    if let Some(active) = active
        && let Err(error) = workbuddy::cancel_qr_login(&active).await
    {
        *state
            .workbuddy_qr
            .lock()
            .map_err(|_| "扫码登录状态不可用".to_owned())? = Some(active);
        return Err(error);
    }
    Ok(())
}

#[tauri::command]
pub async fn workbuddy_logout(state: State<'_, AppState>) -> Result<WorkBuddyStatus, String> {
    let active = state
        .workbuddy_qr
        .lock()
        .map_err(|_| "扫码登录状态不可用".to_owned())?
        .take();
    if let Some(active) = active {
        let _ = workbuddy::cancel_qr_login(&active).await;
    }
    if let Ok(broker_url) = state.workbuddy_broker_url() {
        let _ = state.ensure_workbuddy_broker(&broker_url).await;
        let _ = workbuddy::logout(&broker_url).await;
    }
    workbuddy::clear_broker_session()?;
    let data = state.lock()?;
    Ok(workbuddy::public_status(&data.workbuddy))
}

#[tauri::command]
pub async fn workbuddy_profile(state: State<'_, AppState>) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::profile(&broker_url).await
}

#[tauri::command]
pub async fn workbuddy_models(
    state: State<'_, AppState>,
) -> Result<Vec<workbuddy::WorkBuddyModel>, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::models(&broker_url).await
}

#[tauri::command]
pub async fn workbuddy_model_save(
    state: State<'_, AppState>,
    request: WorkBuddyModelRequest,
) -> Result<WorkBuddyStatus, String> {
    let model = request.model.trim();
    if model.is_empty() || model.chars().count() > 128 {
        return Err("请选择有效的 WorkBuddy 模型".to_owned());
    }
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    let models = workbuddy::models(&broker_url).await?;
    if !models.iter().any(|candidate| candidate.id == model) {
        return Err("所选模型已不在当前账号的可用模型列表中".to_owned());
    }
    let mut data = state.lock()?;
    data.workbuddy.model = model.to_owned();
    data.operations
        .push(format!("WorkBuddy 全局模型切换为 {model}"));
    state.save(&data)?;
    Ok(workbuddy::public_status(&data.workbuddy))
}

#[tauri::command]
pub async fn workbuddy_analyze_material(
    state: State<'_, AppState>,
    request: WorkBuddyAnalyzeRequest,
) -> Result<serde_json::Value, String> {
    let (title, content, model, response_style) = {
        let data = state.lock()?;
        if let Some(preview) = data
            .previews
            .iter()
            .find(|preview| preview.id == request.material_id)
        {
            let content = if preview.content.trim().is_empty() {
                preview.blocks.join("\n")
            } else {
                preview.content.clone()
            };
            (
                preview.title.clone(),
                content,
                data.workbuddy.model.clone(),
                data.response_style.clone(),
            )
        } else if let Some(source) = data
            .sources
            .iter()
            .find(|source| source.id == request.material_id)
        {
            (
                source.title.clone(),
                source.content.clone(),
                data.workbuddy.model.clone(),
                data.response_style.clone(),
            )
        } else {
            return Err("没有找到要分析的资料".to_owned());
        }
    };
    if model.trim().is_empty() {
        return Err("请先在 WorkBuddy 设置中选择系统全局模型".to_owned());
    }
    if content.trim().is_empty() {
        return Err("资料没有可分析的正文".to_owned());
    }
    let content = truncate_chars(&content, 120_000);
    let requested_instruction = request
        .instruction
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| truncate_chars(value, 4_000));
    let instruction = format!(
        "{}\n{}",
        requested_instruction.unwrap_or("请分析这份资料，给出有依据的结论、关键风险和下一步建议。"),
        agent_instruction(&response_style)
    );
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::analyze_material(
        &broker_url,
        model.trim(),
        &title,
        content,
        Some(instruction.as_str()),
    )
    .await
}

#[tauri::command]
pub async fn workbuddy_extract_knowledge(
    state: State<'_, AppState>,
    request: WorkBuddyExtractRequest,
) -> Result<WorkBuddyExtractionResult, String> {
    let (title, content, existing_names, workbuddy_model, llm_config, ocr_blocks) = {
        let data = state.lock()?;
        let preview = data
            .previews
            .iter()
            .find(|preview| preview.id == request.preview_id)
            .ok_or_else(|| "没有找到要识别的资料".to_owned())?;
        let content = if preview.content.trim().is_empty() {
            preview.blocks.join("\n")
        } else {
            preview.content.clone()
        };
        (
            preview.title.clone(),
            content,
            preview
                .candidates
                .iter()
                .map(|candidate| extraction_quality::near_duplicate_key(&candidate.canonical_name))
                .collect::<HashSet<_>>(),
            data.workbuddy.model.clone(),
            data.llm.clone(),
            preview.ocr_blocks.clone(),
        )
    };
    if content.trim().is_empty() {
        return Err("资料没有可识别的正文".to_owned());
    }
    let workbuddy_connected = workbuddy::broker_session()?.is_some();
    let (text, origin, model_label) = if workbuddy_connected && !workbuddy_model.trim().is_empty() {
        let broker_url = state.workbuddy_broker_url()?;
        state.ensure_workbuddy_broker(&broker_url).await?;
        let response = workbuddy::extract_knowledge(
            &broker_url,
            workbuddy_model.trim(),
            &title,
            truncate_chars(&content, 120_000),
        )
        .await?;
        (
            response
                .get("text")
                .and_then(serde_json::Value::as_str)
                .ok_or_else(|| "WorkBuddy 未返回知识点识别结果".to_owned())?
                .to_owned(),
            "workbuddy",
            workbuddy_model,
        )
    } else {
        let key =
            api_key()?.ok_or_else(|| "请先连接 WorkBuddy 或配置 OpenAI 兼容模型".to_owned())?;
        let prompt = knowledge_extraction_prompt(&title, &content, &existing_names);
        let text = complete(
            &llm_config,
            &key,
            vec![
                ChatMessage::system(
                    "你是知识点提取器。只输出合法 JSON，不要 Markdown，不要解释。\
                     每个知识点必须给出可在原文中逐字找到的 quote；无法给出原文依据的内容不得输出。",
                ),
                ChatMessage::user(prompt),
            ],
            true,
            4_000,
        )
        .await?;
        (text, "openai", llm_config.model.clone())
    };
    let json = extract_json_object(&text)?;
    let payload: WorkBuddyKnowledgePayload = serde_json::from_value(json)
        .map_err(|error| format!("WorkBuddy 知识点结果格式无效：{error}"))?;
    let mut seen = existing_names;
    let mut candidates = Vec::new();
    let ocr_needs_review = ocr_blocks
        .iter()
        .any(|block| block.needs_review && !block.manually_verified);
    for point in payload.knowledge_points.into_iter().take(15) {
        let canonical_name = point.canonical_name.trim();
        let definition = point.definition.trim();
        if canonical_name.is_empty() || definition.is_empty() {
            continue;
        }
        let canonical_name = truncate_chars(canonical_name, 200);
        if !seen.insert(extraction_quality::near_duplicate_key(canonical_name)) {
            continue;
        }
        let quote = point.quote.trim();
        if quote.is_empty() || !evidence_contains(&content, quote) {
            continue;
        }
        let definition = truncate_chars(definition, 4_000).to_owned();
        let kp_type = normalize_kp_type(&point.kp_type);
        let quality = extraction_quality::assess_with_context(
            canonical_name,
            &definition,
            quote,
            &content,
            &title,
            ocr_needs_review,
            &kp_type,
        );
        let evidence_page = evidence_page_for_quote(&ocr_blocks, quote);
        let mut signals = point
            .tags
            .into_iter()
            .map(|tag| truncate_chars(tag.trim(), 40).to_owned())
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>();
        signals.push(if origin == "workbuddy" {
            "WorkBuddy".to_owned()
        } else {
            "OpenAICompatible".to_owned()
        });
        signals.sort();
        signals.dedup();
        candidates.push(CandidateRecord {
            id: new_id("cand"),
            canonical_name: canonical_name.to_owned(),
            definition,
            kp_type,
            difficulty: point.difficulty.clamp(1, 5),
            quote: truncate_chars(quote, 2_000).to_owned(),
            aliases: point
                .aliases
                .into_iter()
                .map(|alias| truncate_chars(alias.trim(), 120).to_owned())
                .filter(|alias| !alias.is_empty())
                .take(10)
                .collect(),
            signals,
            origin: origin.to_owned(),
            quality: quality.level.to_owned(),
            confidence: normalize_model_confidence(point.confidence),
            block_index: 0,
            quality_score: quality.score,
            validation_issues: quality.issues,
            evidence_page,
        });
    }
    if candidates.is_empty() {
        return Err("模型没有识别出新的有效知识点".to_owned());
    }
    let added_count = candidates.len();
    let suggested_nodes = payload
        .suggested_nodes
        .into_iter()
        .filter_map(|node| {
            let name = truncate_chars(node.name.trim(), 200).to_owned();
            (!name.is_empty()).then(|| SuggestedTreeNode {
                name,
                reason: truncate_chars(node.reason.trim(), 300).to_owned(),
            })
        })
        .take(8)
        .collect::<Vec<_>>();
    let mut data = state.lock()?;
    let preview = data
        .previews
        .iter_mut()
        .find(|preview| preview.id == request.preview_id)
        .ok_or_else(|| "资料在识别过程中已被移除".to_owned())?;
    preview.candidates.extend(candidates);
    data.operations.push(format!(
        "{} 识别《{}》：新增 {} 个候选知识点",
        if origin == "workbuddy" {
            "WorkBuddy 模型"
        } else {
            "兼容 API 模型"
        },
        title,
        added_count
    ));
    state.save(&data)?;
    Ok(WorkBuddyExtractionResult {
        snapshot: snapshot(&data, None),
        summary: truncate_chars(payload.summary.trim(), 1_000).to_owned(),
        suggested_nodes,
        added_count,
        model: model_label,
    })
}

fn knowledge_extraction_prompt(
    title: &str,
    content: &str,
    existing_names: &HashSet<String>,
) -> String {
    let existing = existing_names
        .iter()
        .take(40)
        .cloned()
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "资料标题：{title}\n\n已有知识点名称（不要重复输出）：\n{}\n\n\
         请从资料中提取 3–15 个原子知识点，最多 15 个。输出格式：\n\
         {{\"summary\":\"一句话摘要\",\"knowledge_points\":[{{\
           \"canonical_name\":\"规范名称\",\
           \"definition\":\"简洁准确的独立定义\",\
           \"type\":\"Concept|Method|Case|Tool\",\
           \"difficulty\":1,\
           \"aliases\":[],\
           \"tags\":[],\
           \"quote\":\"原文中逐字存在的依据片段\",\
           \"confidence\":0.9\
         }}],\"suggested_nodes\":[{{\"name\":\"建议节点\",\"reason\":\"理由\"}}]}}\n\n\
         规则：quote 只能复制原文，不得改写；definition 不得只是标题复述；\
         只输出资料中明确支持的内容；不得在 definition 中加入 quote 未直接支持的因果、\
         高低、快慢、增减、数值或时间关系。资料正文：\n{}",
        if existing.is_empty() {
            "无"
        } else {
            &existing
        },
        truncate_chars(content, 80_000)
    )
}

fn extract_json_object(text: &str) -> Result<serde_json::Value, String> {
    let start = text
        .find('{')
        .ok_or_else(|| "模型未返回 JSON 对象".to_owned())?;
    let end = text
        .rfind('}')
        .ok_or_else(|| "模型返回的 JSON 不完整".to_owned())?;
    if end <= start {
        return Err("模型返回的 JSON 范围无效".to_owned());
    }
    serde_json::from_str(&text[start..=end]).map_err(|error| format!("JSON 解析失败：{error}"))
}

fn normalize_kp_type(value: &str) -> String {
    match value.trim().to_ascii_lowercase().as_str() {
        "method" | "方法" => "Method",
        "case" | "案例" => "Case",
        "tool" | "工具" => "Tool",
        _ => "Concept",
    }
    .to_owned()
}

fn evidence_contains(source: &str, quote: &str) -> bool {
    let quote = evidence_key(quote);
    quote.chars().count() >= 4 && evidence_key(source).contains(&quote)
}

fn evidence_key(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

fn evidence_page_for_quote(blocks: &[OcrBlockRecord], quote: &str) -> Option<u32> {
    let quote = evidence_key(quote);
    blocks
        .iter()
        .find(|block| {
            evidence_key(&block.text).contains(&quote)
                || evidence_key(&block.raw_text).contains(&quote)
        })
        .map(|block| block.page_number)
}

fn normalize_model_confidence(value: f64) -> u8 {
    let value = if (0.0..=1.0).contains(&value) && value > 0.0 {
        value * 100.0
    } else if value == 0.0 {
        75.0
    } else {
        value
    };
    value.round().clamp(0.0, 100.0) as u8
}

#[tauri::command]
pub async fn workbuddy_create_task(
    state: State<'_, AppState>,
    request: WorkBuddyTaskRequest,
) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::create_task(&broker_url, &request.prompt, request.name.as_deref()).await
}

#[tauri::command]
pub async fn workbuddy_list_tasks(
    state: State<'_, AppState>,
    page: Option<u32>,
    size: Option<u32>,
) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::list_tasks(&broker_url, page.unwrap_or(1), size.unwrap_or(20)).await
}

#[tauri::command]
pub async fn workbuddy_get_task(
    state: State<'_, AppState>,
    task_id: String,
) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::get_task(&broker_url, &task_id).await
}

#[tauri::command]
pub async fn workbuddy_redeem(
    state: State<'_, AppState>,
    request: WorkBuddyRedeemRequest,
) -> Result<serde_json::Value, String> {
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::redeem(&broker_url, &request.code, &new_id("wb-redeem")).await
}

#[tauri::command]
pub fn external_agent_status() -> Vec<ExternalAgentStatus> {
    external_agent_statuses()
}

#[tauri::command]
pub fn sync_external_agent(
    state: State<'_, AppState>,
    request: ExternalAgentRequest,
) -> Result<ExternalAgentStatus, String> {
    let data = state.lock()?;
    sync_external_knowledge(&request.agent_id, &data)
}

#[tauri::command]
pub fn clear_external_agent(request: ExternalAgentRequest) -> Result<ExternalAgentStatus, String> {
    crate::knowledge_exchange::clear_external_agent(&request.agent_id)
}

fn build_export_document(
    data: &StoreData,
    format: &str,
    node_id: Option<&str>,
) -> Result<ExportDocument, String> {
    if let Some(node_id) = node_id
        && !data.nodes.iter().any(|node| node.id == node_id)
    {
        return Err("导出节点不存在".to_owned());
    }
    let stamp = unix_ms();
    match format {
        "markdown" | "opml" => {
            let mut nodes = node_id
                .map(|node_id| collect_subtree(data, node_id))
                .unwrap_or_else(|| data.nodes.clone());
            nodes.sort_by_key(|node| {
                (
                    node.depth,
                    node.order_key,
                    node.parent_id.clone().unwrap_or_default(),
                )
            });
            match format {
                "markdown" => Ok(ExportDocument {
                    filename: format!("stellar-companion-{stamp}.md"),
                    mime: "text/markdown;charset=utf-8".to_owned(),
                    content: export_markdown(data, &nodes),
                }),
                "opml" => Ok(ExportDocument {
                    filename: format!("stellar-companion-{stamp}.opml"),
                    mime: "text/x-opml;charset=utf-8".to_owned(),
                    content: export_opml(data, &nodes),
                }),
                _ => unreachable!("outer match only admits tree export formats"),
            }
        }
        "capsule" => {
            let node_ids = node_id.map(|node_id| descendant_node_ids(data, node_id));
            Ok(ExportDocument {
                filename: format!("knowledge_capsule_{stamp}.json"),
                mime: "application/json;charset=utf-8".to_owned(),
                content: export_capsule(data, node_ids.as_ref()),
            })
        }
        _ => Err("不支持的导出格式".to_owned()),
    }
}

#[tauri::command]
pub async fn export_and_save(
    app: AppHandle,
    state: State<'_, AppState>,
    request: ExportRequest,
) -> Result<ExportSaveResult, String> {
    let document = match state
        .lock()
        .and_then(|data| build_export_document(&data, &request.format, request.node_id.as_deref()))
    {
        Ok(document) => document,
        Err(message) => {
            return Ok(ExportSaveResult::Failed {
                code: "export.invalid_request".to_owned(),
                message,
            });
        }
    };
    let extension = match Path::new(&document.filename)
        .extension()
        .and_then(|value| value.to_str())
    {
        Some(extension) if !extension.is_empty() => extension.to_owned(),
        _ => {
            return Ok(ExportSaveResult::Failed {
                code: "export.invalid_document".to_owned(),
                message: "导出文件缺少扩展名".to_owned(),
            });
        }
    };
    let filter_label = match extension.as_str() {
        "md" => "Markdown",
        "opml" => "OPML",
        "json" => "Nexus 知识胶囊",
        _ => "导出文件",
    };
    let default_filename = document.filename.clone();
    let target = match crate::e2e_config::export_target(&default_filename) {
        Ok(target) => target,
        Err(message) => {
            return Ok(ExportSaveResult::Failed {
                code: "export.invalid_target".to_owned(),
                message,
            });
        }
    };
    if crate::e2e_config::export_cancel() {
        return Ok(ExportSaveResult::Cancelled);
    }
    let selected_path = match target {
        Some(path) => path,
        None => {
            let dialog_extension = extension.clone();
            let selected = tauri::async_runtime::spawn_blocking(move || {
                app.dialog()
                    .file()
                    .set_title("保存导出文件")
                    .set_file_name(&default_filename)
                    .add_filter(filter_label, &[dialog_extension.as_str()])
                    .blocking_save_file()
            })
            .await;
            let selected = match selected {
                Ok(selected) => selected,
                Err(error) => {
                    return Ok(ExportSaveResult::Failed {
                        code: "export.dialog_failed".to_owned(),
                        message: format!("保存对话框异常结束：{error}"),
                    });
                }
            };
            match selected {
                Some(path) => match path.into_path() {
                    Ok(path) => path,
                    Err(error) => {
                        return Ok(ExportSaveResult::Failed {
                            code: "export.invalid_path".to_owned(),
                            message: format!("无法读取所选保存位置：{error}"),
                        });
                    }
                },
                None => return Ok(ExportSaveResult::Cancelled),
            }
        }
    };
    Ok(tauri::async_runtime::spawn_blocking(move || {
        save_export_to_selected_path(document, Some(selected_path))
    })
    .await
    .unwrap_or_else(|error| ExportSaveResult::Failed {
        code: "export.write_failed".to_owned(),
        message: format!("导出写入任务异常结束：{error}"),
    }))
}

fn save_export_to_selected_path(
    document: ExportDocument,
    selected_path: Option<PathBuf>,
) -> ExportSaveResult {
    let Some(selected_path) = selected_path else {
        return ExportSaveResult::Cancelled;
    };
    let Some(extension) = Path::new(&document.filename)
        .extension()
        .and_then(|value| value.to_str())
    else {
        return ExportSaveResult::Failed {
            code: "export.invalid_document".to_owned(),
            message: "导出文件缺少扩展名".to_owned(),
        };
    };
    let destination = ensure_export_extension(selected_path, extension);
    match write_export_file_atomically(&destination, &document.content) {
        Ok(outcome) => ExportSaveResult::Saved {
            path: destination.display().to_string(),
            filename: destination
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| document.filename.clone()),
            bytes_written: outcome.bytes_written,
            sha256: outcome.sha256,
        },
        Err(ExportWriteFailure::Write(message)) => ExportSaveResult::Failed {
            code: "export.write_failed".to_owned(),
            message,
        },
        Err(ExportWriteFailure::Verify(message)) => ExportSaveResult::Failed {
            code: "export.verify_failed".to_owned(),
            message,
        },
    }
}

fn ensure_export_extension(mut path: PathBuf, expected: &str) -> PathBuf {
    let has_expected_extension = path
        .extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.eq_ignore_ascii_case(expected));
    if !has_expected_extension {
        let mut filename = path
            .file_name()
            .map(|value| value.to_os_string())
            .unwrap_or_else(|| "export".into());
        filename.push(".");
        filename.push(expected);
        path.set_file_name(filename);
    }
    path
}

struct ExportWriteOutcome {
    bytes_written: usize,
    sha256: String,
}

#[derive(Debug)]
enum ExportWriteFailure {
    Write(String),
    Verify(String),
}

fn write_export_file_atomically(
    destination: &Path,
    content: &str,
) -> Result<ExportWriteOutcome, ExportWriteFailure> {
    let parent = destination
        .parent()
        .ok_or_else(|| ExportWriteFailure::Write("所选保存位置没有父目录".to_owned()))?;
    let filename = destination
        .file_name()
        .ok_or_else(|| ExportWriteFailure::Write("所选保存位置不是文件".to_owned()))?
        .to_string_lossy();
    if !parent.is_dir() {
        return Err(ExportWriteFailure::Write(format!(
            "保存目录不存在：{}",
            parent.display()
        )));
    }
    let stamp = unix_ms();
    let mut temporary = None;
    for attempt in 0..100 {
        let candidate = parent.join(format!(
            ".{filename}.partial-{}-{stamp}-{attempt}",
            std::process::id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(file) => {
                temporary = Some((candidate, file));
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(ExportWriteFailure::Write(format!(
                    "无法创建导出临时文件：{error}"
                )));
            }
        }
    }
    let (temporary_path, mut temporary_file) = temporary
        .ok_or_else(|| ExportWriteFailure::Write("无法创建唯一的导出临时文件".to_owned()))?;
    let write_result = temporary_file
        .write_all(content.as_bytes())
        .and_then(|_| temporary_file.sync_all());
    drop(temporary_file);
    if let Err(error) = write_result {
        let _ = fs::remove_file(&temporary_path);
        return Err(ExportWriteFailure::Write(format!(
            "导出内容写入失败：{error}"
        )));
    }
    if verify_written_export(&temporary_path, content.as_bytes()).is_err() {
        let _ = fs::remove_file(&temporary_path);
        return Err(ExportWriteFailure::Verify(
            "导出写后校验失败：临时文件内容与期望不一致".to_owned(),
        ));
    }
    if let Err(error) = replace_export_file(&temporary_path, destination) {
        let _ = fs::remove_file(&temporary_path);
        return Err(ExportWriteFailure::Write(format!(
            "无法提交导出文件：{error}"
        )));
    }
    let written = fs::read(destination)
        .map_err(|error| ExportWriteFailure::Verify(format!("导出写后回读失败：{error}")))?;
    if written.len() != content.len() || sha256_hex(&written) != sha256_hex(content.as_bytes()) {
        return Err(ExportWriteFailure::Verify(format!(
            "导出写后校验失败：最终目标内容不一致（期望 {} 字节，回读 {} 字节）",
            content.len(),
            written.len()
        )));
    }
    Ok(ExportWriteOutcome {
        bytes_written: written.len(),
        sha256: sha256_hex(&written),
    })
}

fn verify_written_export(path: &Path, expected: &[u8]) -> Result<(), String> {
    let written = fs::read(path).map_err(|error| format!("导出写后回读失败：{error}"))?;
    if written.len() != expected.len() {
        return Err(format!(
            "导出写后校验失败：长度不一致（期望 {}，回读 {}）",
            expected.len(),
            written.len()
        ));
    }
    if sha256_hex(&written) != sha256_hex(expected) {
        return Err("导出写后校验失败：SHA-256 不一致".to_owned());
    }
    Ok(())
}

#[cfg(windows)]
fn replace_export_file(temporary: &Path, destination: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };
    use windows::core::PCWSTR;

    let temporary = temporary
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    let destination = destination
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect::<Vec<_>>();
    unsafe {
        MoveFileExW(
            PCWSTR(temporary.as_ptr()),
            PCWSTR(destination.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(|error| error.to_string())
}

#[cfg(not(windows))]
fn replace_export_file(temporary: &Path, destination: &Path) -> Result<(), String> {
    fs::rename(temporary, destination).map_err(|error| error.to_string())
}

#[tauri::command]
pub fn export_knowledge_capsule(
    state: State<'_, AppState>,
    request: CapsuleExportRequest,
) -> Result<ExportDocument, String> {
    let data = state.lock()?;
    build_export_document(&data, "capsule", request.node_id.as_deref())
}

#[tauri::command]
pub fn scan_gaps(state: State<'_, AppState>) -> Result<GapReport, String> {
    let data = state.lock()?;
    Ok(build_gap_report(&data))
}

fn build_gap_report(data: &StoreData) -> GapReport {
    let mut findings = Vec::new();
    for node in &data.nodes {
        let direct = data
            .knowledge_points
            .iter()
            .filter(|kp| kp.node_id == node.id)
            .count();
        let children = data
            .nodes
            .iter()
            .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
            .count();
        let reason = if node.gap {
            Some(("high", "该节点被标记为前置缺口，尚无独立内容。"))
        } else if direct == 0 && children == 0 && node.parent_id.is_some() {
            Some(("medium", "叶子节点尚无挂载知识点。"))
        } else {
            None
        };
        if let Some((severity, reason)) = reason {
            let terms = title_terms(&node.title);
            let related_sources = data
                .sources
                .iter()
                .filter(|source| {
                    let haystack = format!("{} {} {}", source.title, source.excerpt, source.author);
                    terms.iter().any(|term| haystack.contains(term))
                })
                .take(3)
                .map(|source| source.title.clone())
                .collect::<Vec<_>>();
            let related_knowledge = data
                .knowledge_points
                .iter()
                .filter(|kp| {
                    terms.iter().any(|term| {
                        kp.canonical_name.contains(term)
                            || kp.definition.contains(term)
                            || kp.tags.iter().any(|tag| tag.contains(term))
                    })
                })
                .take(5)
                .map(|kp| kp.canonical_name.clone())
                .collect::<Vec<_>>();
            let evidence = related_sources
                .iter()
                .map(|title| format!("来源《{title}》与缺口主题相关"))
                .chain(
                    related_knowledge
                        .iter()
                        .map(|name| format!("知识点「{name}」引用了该主题")),
                )
                .collect::<Vec<_>>();
            findings.push(GapFinding {
                node_id: node.id.clone(),
                title: node.title.clone(),
                gap_type: if node.gap {
                    "explicit_prerequisite".to_owned()
                } else {
                    "empty_leaf".to_owned()
                },
                reason: reason.to_owned(),
                severity: severity.to_owned(),
                related_sources,
                related_knowledge,
                evidence,
                impact: format!("当前节点有 {direct} 个直接知识点、{children} 个子节点。"),
                next_step: "优先补充该节点的独立定义和至少一条可追溯来源。".to_owned(),
                scanned_at_ms: unix_ms(),
            });
        }
    }
    let leaves = data
        .nodes
        .iter()
        .filter(|node| {
            data.nodes
                .iter()
                .all(|child| child.parent_id.as_deref() != Some(node.id.as_str()))
        })
        .collect::<Vec<_>>();
    let covered = leaves
        .iter()
        .filter(|node| data.knowledge_points.iter().any(|kp| kp.node_id == node.id))
        .count();
    let coverage_percent = if leaves.is_empty() {
        100
    } else {
        ((covered * 100) / leaves.len()) as u8
    };
    GapReport {
        findings,
        scanned_nodes: data.nodes.len(),
        coverage_percent,
        scanned_at_ms: unix_ms(),
        rules: vec![
            "显式 gap 标记".to_owned(),
            "无知识点且无子节点的叶子".to_owned(),
            "标题、标签与来源的关联证据".to_owned(),
        ],
    }
}

#[tauri::command]
pub fn export_tree(
    state: State<'_, AppState>,
    request: ExportRequest,
) -> Result<ExportDocument, String> {
    let data = state.lock()?;
    build_export_document(&data, &request.format, request.node_id.as_deref())
}

#[tauri::command]
pub fn create_node(
    state: State<'_, AppState>,
    request: CreateNodeRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    validate_node_title(&data, &request.parent_id, &request.title, None)?;
    if data.nodes.len() >= 10_000 {
        return Err("知识树节点数量已达到上限".to_owned());
    }
    let (parent_id, parent_depth) = data
        .nodes
        .iter()
        .find(|node| node.id == request.parent_id)
        .map(|node| (node.id.clone(), node.depth))
        .ok_or_else(|| "父节点不存在".to_owned())?;
    if parent_depth >= 32 {
        return Err("知识树深度已达到上限".to_owned());
    }
    let order_key = data
        .nodes
        .iter()
        .filter(|node| node.parent_id.as_deref() == Some(parent_id.as_str()))
        .map(|node| node.order_key)
        .max()
        .unwrap_or_default()
        .saturating_add(10);
    let id = new_id("node");
    data.nodes.push(crate::model::TreeNodeRecord {
        id: id.clone(),
        parent_id: Some(parent_id),
        title: request.title.trim().to_owned(),
        depth: parent_depth + 1,
        order_key,
        mastery: 0,
        gap: false,
    });
    data.operations
        .push(format!("新建节点「{}」", request.title.trim()));
    push_decision(
        &mut data,
        "create_node",
        "node",
        &id,
        &format!("用户新建节点「{}」", request.title.trim()),
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, Some(id)))
}

#[tauri::command]
pub fn rename_node(
    state: State<'_, AppState>,
    request: RenameNodeRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let parent_id = data
        .nodes
        .iter()
        .find(|node| node.id == request.node_id)
        .and_then(|node| node.parent_id.clone());
    if let Some(parent_id) = parent_id.as_deref() {
        validate_node_title(&data, parent_id, &request.title, Some(&request.node_id))?;
    } else {
        validate_title(&request.title)?;
    }
    let title = request.title.trim().to_owned();
    let node = data
        .nodes
        .iter_mut()
        .find(|node| node.id == request.node_id)
        .ok_or_else(|| "节点不存在".to_owned())?;
    let old = std::mem::replace(&mut node.title, title.clone());
    data.operations
        .push(format!("节点重命名：「{old}」→「{title}」"));
    push_decision(
        &mut data,
        "rename_node",
        "node",
        &request.node_id,
        &format!("节点标题由「{old}」改为「{title}」"),
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn move_node(
    state: State<'_, AppState>,
    request: MoveNodeRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let node = data
        .nodes
        .iter()
        .find(|node| node.id == request.node_id)
        .cloned()
        .ok_or_else(|| "节点不存在".to_owned())?;
    if node.parent_id.is_none() {
        return Err("根节点不能移动".to_owned());
    }
    let subtree = descendant_node_ids(&data, &node.id);
    if subtree.contains(&request.parent_id) {
        return Err("不能把节点移动到自身或其子节点下".to_owned());
    }
    validate_node_title(&data, &request.parent_id, &node.title, Some(&node.id))?;
    let parent = data
        .nodes
        .iter()
        .find(|item| item.id == request.parent_id)
        .ok_or_else(|| "目标父节点不存在".to_owned())?;
    let max_relative_depth = data
        .nodes
        .iter()
        .filter(|item| subtree.contains(&item.id))
        .map(|item| item.depth.saturating_sub(node.depth))
        .max()
        .unwrap_or_default();
    if parent.depth + 1 + max_relative_depth > 32 {
        return Err("移动后将超过知识树深度上限".to_owned());
    }
    let new_parent_id = parent.id.clone();
    let new_parent_depth = parent.depth;
    let order_key = data
        .nodes
        .iter()
        .filter(|item| item.parent_id.as_deref() == Some(new_parent_id.as_str()))
        .map(|item| item.order_key)
        .max()
        .unwrap_or_default()
        .saturating_add(10);
    let old_depth = node.depth;
    for item in data.nodes.iter_mut() {
        if !subtree.contains(&item.id) {
            continue;
        }
        item.depth = new_parent_depth + 1 + item.depth.saturating_sub(old_depth);
        if item.id == node.id {
            item.parent_id = Some(new_parent_id.clone());
            item.order_key = order_key;
        }
    }
    data.operations
        .push(format!("移动节点「{}」到新父节点", node.title));
    push_decision(
        &mut data,
        "move_node",
        "node",
        &node.id,
        &format!("移动到父节点 {}", request.parent_id),
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, Some(node.id)))
}

#[tauri::command]
pub fn delete_node(
    state: State<'_, AppState>,
    request: DeleteNodeRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    if data.nodes.len() <= 1 {
        return Err("至少保留一个节点".to_owned());
    }
    let node = data
        .nodes
        .iter()
        .find(|node| node.id == request.node_id)
        .cloned()
        .ok_or_else(|| "节点不存在".to_owned())?;
    if node.parent_id.is_none() {
        return Err("根节点不能删除".to_owned());
    }
    if data
        .nodes
        .iter()
        .any(|item| item.parent_id.as_deref() == Some(node.id.as_str()))
    {
        return Err("请先删除或移动子节点".to_owned());
    }
    if data.knowledge_points.iter().any(|kp| kp.node_id == node.id) {
        return Err("节点仍挂载知识点，不能删除".to_owned());
    }
    data.nodes.retain(|item| item.id != node.id);
    data.operations.push(format!("删除节点「{}」", node.title));
    push_decision(
        &mut data,
        "delete_node",
        "node",
        &node.id,
        &format!("仅删除空节点「{}」", node.title),
        None,
    );
    let selected = data
        .nodes
        .iter()
        .find(|item| item.parent_id == node.parent_id)
        .map(|item| item.id.clone());
    state.save(&data)?;
    Ok(snapshot(&data, selected))
}

#[tauri::command]
pub fn create_knowledge_point(
    state: State<'_, AppState>,
    request: CreateKnowledgePointRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    if !data.nodes.iter().any(|node| node.id == request.node_id) {
        return Err("目标知识树节点不存在".to_owned());
    }
    let name = request.canonical_name.trim();
    let definition = request.definition.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err("知识点名称必须为 1–200 个字符".to_owned());
    }
    if definition.is_empty() || definition.chars().count() > 4_000 {
        return Err("知识点定义必须为 1–4000 个字符".to_owned());
    }
    if !(1..=5).contains(&request.difficulty) {
        return Err("难度必须在 1–5 之间".to_owned());
    }
    let kp_type = sc_core::knowledge::KpType::parse(&request.kp_type)
        .map_err(|_| "知识点类型不合法".to_owned())?;
    let mut tags = request
        .tags
        .into_iter()
        .map(|tag| tag.trim().to_owned())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    tags.sort();
    tags.dedup();
    if tags.len() > 20 || tags.iter().any(|tag| tag.chars().count() > 50) {
        return Err("标签最多 20 个，每个不超过 50 个字符".to_owned());
    }
    let quote = request
        .quote
        .as_deref()
        .map(str::trim)
        .filter(|quote| !quote.is_empty())
        .unwrap_or(definition);
    let quote = truncate_text(quote, 2_000);
    let source_id = new_id("source");
    let kp_id = new_id("kp");
    let source = SourceRecord {
        id: source_id.clone(),
        title: format!("手动创建 · {name}"),
        platform: "手动创建".to_owned(),
        format: "手动".to_owned(),
        author: "本地用户".to_owned(),
        added_at: "刚刚".to_owned(),
        confidence: 100,
        char_count: definition.chars().count(),
        excerpt: truncate_text(definition, 280),
        location: format!("manual://{source_id}"),
        content: definition.to_owned(),
        ocr_pages: Vec::new(),
        ocr_blocks: Vec::new(),
        source_hash: sha256_hex(definition.as_bytes()),
        source_asset_path: String::new(),
    };
    data.sources.push(source);
    data.knowledge_points.push(KnowledgePointRecord {
        id: kp_id.clone(),
        node_id: request.node_id.clone(),
        source_id: source_id.clone(),
        canonical_name: name.to_owned(),
        definition: definition.to_owned(),
        kp_type: kp_type.as_str().to_owned(),
        difficulty: request.difficulty,
        quote: quote.clone(),
        tags,
        aliases: Vec::new(),
        status: "stable".to_owned(),
    });
    data.kp_sources.push(KnowledgeSourceLinkRecord {
        id: new_id("kp-source"),
        kp_id: kp_id.clone(),
        source_id: source_id.clone(),
        quote,
        block_index: 0,
        relation: "primary".to_owned(),
        created_at_ms: unix_ms(),
    });
    push_decision(
        &mut data,
        "create_manual_kp",
        "knowledge_point",
        &kp_id,
        "用户手动创建知识点",
        None,
    );
    push_decision(
        &mut data,
        "create_manual_source",
        "source",
        &source_id,
        "为手动知识点创建可追溯来源",
        None,
    );
    data.reviews.push(ReviewRecord {
        kp_id,
        interval_days: 1,
        reviews: 0,
        due: true,
        last_rating: String::new(),
        memory: crate::model::ReviewMemoryRecord::default(),
    });
    data.operations.push(format!("手动创建知识点「{name}」"));
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn update_knowledge_point(
    state: State<'_, AppState>,
    request: UpdateKnowledgePointRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    if !data.nodes.iter().any(|node| node.id == request.node_id) {
        return Err("目标知识树节点不存在".to_owned());
    }
    let name = request.canonical_name.trim();
    let definition = request.definition.trim();
    let quote = request.quote.trim();
    if name.is_empty() || name.chars().count() > 200 {
        return Err("知识点名称必须为 1–200 个字符".to_owned());
    }
    if definition.is_empty() || definition.chars().count() > 4_000 {
        return Err("知识点定义必须为 1–4000 个字符".to_owned());
    }
    if quote.is_empty() || quote.chars().count() > 2_000 {
        return Err("原文依据必须为 1–2000 个字符".to_owned());
    }
    if !(1..=5).contains(&request.difficulty) {
        return Err("难度必须在 1–5 之间".to_owned());
    }
    let kp_type = KpType::parse(&request.kp_type)
        .map_err(|_| "知识点类型不合法".to_owned())?
        .as_str()
        .to_owned();
    let status = match request.status.trim() {
        "stable" | "pending" | "conflict" | "invalid" | "deprecated" => {
            request.status.trim().to_owned()
        }
        _ => return Err("知识点状态不合法".to_owned()),
    };
    let mut tags = request
        .tags
        .into_iter()
        .map(|tag| truncate_chars(tag.trim(), 50).to_owned())
        .filter(|tag| !tag.is_empty())
        .collect::<Vec<_>>();
    tags.sort();
    tags.dedup();
    tags.truncate(20);
    let mut aliases = request
        .aliases
        .into_iter()
        .map(|alias| truncate_chars(alias.trim(), 120).to_owned())
        .filter(|alias| !alias.is_empty())
        .collect::<Vec<_>>();
    aliases.sort();
    aliases.dedup();
    aliases.truncate(20);
    let index = data
        .knowledge_points
        .iter()
        .position(|kp| kp.id == request.kp_id)
        .ok_or_else(|| "没有找到要修改的知识点".to_owned())?;
    let old_content = serde_json::to_string(&data.knowledge_points[index])
        .map_err(|error| format!("无法记录知识点修订：{error}"))?;
    let updated = KnowledgePointRecord {
        id: request.kp_id.clone(),
        node_id: request.node_id.clone(),
        source_id: data.knowledge_points[index].source_id.clone(),
        canonical_name: name.to_owned(),
        definition: definition.to_owned(),
        kp_type,
        difficulty: request.difficulty,
        quote: quote.to_owned(),
        tags,
        aliases,
        status,
    };
    let new_content =
        serde_json::to_string(&updated).map_err(|error| format!("无法记录知识点修订：{error}"))?;
    data.knowledge_points[index] = updated;
    for link in data
        .kp_sources
        .iter_mut()
        .filter(|link| link.kp_id == request.kp_id && link.relation == "primary")
    {
        link.quote = quote.to_owned();
    }
    append_knowledge_revision(
        &mut data,
        &request.kp_id,
        "edit",
        Some(old_content),
        new_content,
        request.reason.trim(),
    );
    push_decision(
        &mut data,
        "edit_knowledge",
        "knowledge_point",
        &request.kp_id,
        "用户修改知识点并创建修订记录",
        None,
    );
    data.operations
        .push(format!("修改知识点「{name}」并记录修订"));
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn restore_knowledge_revision(
    state: State<'_, AppState>,
    request: RestoreKnowledgeRevisionRequest,
) -> Result<RestoreKnowledgeRevisionResponse, String> {
    let mut data = state.lock()?;
    commit_knowledge_revision_restore(&mut data, &request.revision_id, |staged| state.save(staged))
}

fn commit_knowledge_revision_restore<F>(
    current: &mut StoreData,
    revision_id: &str,
    save_staged: F,
) -> Result<RestoreKnowledgeRevisionResponse, String>
where
    F: FnOnce(&StoreData) -> Result<(), String>,
{
    let mut staged = current.clone();
    let (knowledge_id, node_id) = restore_knowledge_revision_in_data(&mut staged, revision_id)?;
    save_staged(&staged)?;
    *current = staged;
    Ok(RestoreKnowledgeRevisionResponse {
        snapshot: snapshot(current, Some(node_id)),
        knowledge_id,
    })
}

fn restore_knowledge_revision_in_data(
    data: &mut StoreData,
    revision_id: &str,
) -> Result<(String, String), String> {
    let revision = data
        .knowledge_revisions
        .iter()
        .find(|revision| revision.id == revision_id)
        .cloned()
        .ok_or_else(|| "knowledge_restore.not_found: 没有找到该修订记录".to_owned())?;
    if matches!(revision.operation.as_str(), "split" | "merge") {
        return Err(
            "knowledge_restore.unsupported_compound_revision: 拆分/合并修订无法从单一知识点快照无损恢复"
                .to_owned(),
        );
    }
    if revision.snapshot_version > KNOWLEDGE_REVISION_SNAPSHOT_VERSION {
        return Err(format!(
            "knowledge_restore.unsupported_snapshot: 修订快照版本 {} 不受支持",
            revision.snapshot_version
        ));
    }
    let before_content = revision.old_content.as_deref().ok_or_else(|| {
        "knowledge_restore.missing_before: 该修订缺少可恢复的 before 内容".to_owned()
    })?;
    let restored: KnowledgePointRecord = serde_json::from_str(before_content)
        .map_err(|error| format!("knowledge_restore.invalid_before: 修订内容无法恢复：{error}"))?;
    if restored.id != revision.knowledge_id {
        return Err("knowledge_restore.invalid_before: before 快照与修订的知识点不匹配".to_owned());
    }
    let index = data
        .knowledge_points
        .iter()
        .position(|kp| kp.id == revision.knowledge_id)
        .ok_or_else(|| {
            "knowledge_restore.target_missing: 知识点已被删除，无法恢复该修订".to_owned()
        })?;
    if !data.nodes.iter().any(|node| node.id == restored.node_id) {
        return Err(
            "knowledge_restore.target_missing: 知识点原挂载节点已不存在，无法恢复该修订".to_owned(),
        );
    }
    let old_content = serde_json::to_string(&data.knowledge_points[index])
        .map_err(|error| format!("无法记录恢复修订：{error}"))?;
    let new_content =
        serde_json::to_string(&restored).map_err(|error| format!("无法记录恢复修订：{error}"))?;
    let node_id = restored.node_id.clone();
    data.knowledge_points[index] = restored;
    for link in data
        .kp_sources
        .iter_mut()
        .filter(|link| link.kp_id == revision.knowledge_id && link.relation == "primary")
    {
        link.quote = data.knowledge_points[index].quote.clone();
    }
    append_knowledge_revision(
        data,
        &revision.knowledge_id,
        "restore",
        Some(old_content),
        new_content,
        "用户恢复历史修订",
    );
    push_decision(
        data,
        "restore_knowledge",
        "knowledge_point",
        &revision.knowledge_id,
        "用户从修订历史恢复知识点",
        None,
    );
    Ok((revision.knowledge_id, node_id))
}

#[tauri::command]
pub fn split_knowledge_point(
    state: State<'_, AppState>,
    request: SplitKnowledgePointRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    if !data.nodes.iter().any(|node| node.id == request.node_id) {
        return Err("目标知识树节点不存在".to_owned());
    }
    if !(2..=10).contains(&request.parts.len()) {
        return Err("拆分必须生成 2–10 个知识点".to_owned());
    }
    let index = data
        .knowledge_points
        .iter()
        .position(|kp| kp.id == request.kp_id)
        .ok_or_else(|| "没有找到要拆分的知识点".to_owned())?;
    let original = data.knowledge_points[index].clone();
    let old_content =
        serde_json::to_string(&original).map_err(|error| format!("无法记录拆分修订：{error}"))?;
    let mut created = Vec::new();
    for part in request.parts {
        let name = part.canonical_name.trim();
        let definition = part.definition.trim();
        let quote = part.quote.trim();
        if name.is_empty() || definition.is_empty() || quote.is_empty() {
            return Err("拆分后的名称、定义和依据均不能为空".to_owned());
        }
        if !(1..=5).contains(&part.difficulty) {
            return Err("拆分后的难度必须在 1–5 之间".to_owned());
        }
        let kp_type = KpType::parse(&part.kp_type)
            .map_err(|_| "拆分后的知识点类型不合法".to_owned())?
            .as_str()
            .to_owned();
        let kp_id = new_id("kp");
        let mut tags = part.tags;
        tags.sort();
        tags.dedup();
        let mut aliases = part.aliases;
        aliases.sort();
        aliases.dedup();
        let kp = KnowledgePointRecord {
            id: kp_id.clone(),
            node_id: request.node_id.clone(),
            source_id: original.source_id.clone(),
            canonical_name: truncate_chars(name, 200).to_owned(),
            definition: truncate_chars(definition, 4_000).to_owned(),
            kp_type,
            difficulty: part.difficulty,
            quote: truncate_chars(quote, 2_000).to_owned(),
            tags,
            aliases,
            status: "stable".to_owned(),
        };
        data.kp_sources.push(KnowledgeSourceLinkRecord {
            id: new_id("kp-source"),
            kp_id: kp_id.clone(),
            source_id: original.source_id.clone(),
            quote: kp.quote.clone(),
            block_index: 0,
            relation: "primary".to_owned(),
            created_at_ms: unix_ms(),
        });
        data.reviews.push(ReviewRecord {
            kp_id: kp_id.clone(),
            interval_days: 1,
            reviews: 0,
            due: true,
            last_rating: String::new(),
            memory: crate::model::ReviewMemoryRecord::default(),
        });
        created.push(kp);
    }
    data.knowledge_points.remove(index);
    data.knowledge_points.extend(created.iter().cloned());
    data.kp_sources.retain(|link| link.kp_id != request.kp_id);
    data.reviews.retain(|review| review.kp_id != request.kp_id);
    data.knowledge_edges
        .retain(|edge| edge.from_kp_id != request.kp_id && edge.to_kp_id != request.kp_id);
    let new_content =
        serde_json::to_string(&created).map_err(|error| format!("无法记录拆分结果：{error}"))?;
    append_knowledge_revision(
        &mut data,
        &request.kp_id,
        "split",
        Some(old_content),
        new_content,
        "用户把知识点拆分为多个独立知识点",
    );
    push_decision(
        &mut data,
        "split_knowledge",
        "knowledge_point",
        &request.kp_id,
        "用户执行知识点拆分",
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, Some(request.node_id)))
}

#[tauri::command]
pub fn merge_knowledge_points(
    state: State<'_, AppState>,
    request: MergeKnowledgePointsRequest,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    let target_index = data
        .knowledge_points
        .iter()
        .position(|kp| kp.id == request.target_kp_id)
        .ok_or_else(|| "没有找到合并后的目标知识点".to_owned())?;
    let source_ids = request
        .source_kp_ids
        .into_iter()
        .filter(|id| id != &request.target_kp_id)
        .collect::<HashSet<_>>();
    if source_ids.is_empty() {
        return Err("请选择至少一个要合并的知识点".to_owned());
    }
    if !source_ids
        .iter()
        .all(|id| data.knowledge_points.iter().any(|kp| &kp.id == id))
    {
        return Err("部分待合并知识点已经不存在".to_owned());
    }
    let old_target = data.knowledge_points[target_index].clone();
    let old_content =
        serde_json::to_string(&old_target).map_err(|error| format!("无法记录合并修订：{error}"))?;
    let source_points = data
        .knowledge_points
        .iter()
        .filter(|kp| source_ids.contains(&kp.id))
        .cloned()
        .collect::<Vec<_>>();
    for source in source_points {
        let target = &mut data.knowledge_points[target_index];
        target.tags.extend(source.tags.clone());
        target.aliases.extend(source.aliases.clone());
        target.aliases.push(source.canonical_name.clone());
    }
    {
        let target = &mut data.knowledge_points[target_index];
        target.tags.sort();
        target.tags.dedup();
        target.aliases.sort();
        target.aliases.dedup();
    }
    for link in data
        .kp_sources
        .iter_mut()
        .filter(|link| source_ids.contains(&link.kp_id))
    {
        link.kp_id = request.target_kp_id.clone();
        link.relation = "merged".to_owned();
    }
    for edge in &mut data.knowledge_edges {
        if source_ids.contains(&edge.from_kp_id) {
            edge.from_kp_id = request.target_kp_id.clone();
        }
        if source_ids.contains(&edge.to_kp_id) {
            edge.to_kp_id = request.target_kp_id.clone();
        }
    }
    data.knowledge_edges
        .retain(|edge| edge.from_kp_id != edge.to_kp_id);
    data.knowledge_points
        .retain(|kp| !source_ids.contains(&kp.id));
    data.reviews
        .retain(|review| !source_ids.contains(&review.kp_id));
    let target_index = data
        .knowledge_points
        .iter()
        .position(|kp| kp.id == request.target_kp_id)
        .ok_or_else(|| "合并后的目标知识点丢失".to_owned())?;
    let new_content = serde_json::to_string(&data.knowledge_points[target_index])
        .map_err(|error| format!("无法记录合并结果：{error}"))?;
    let node_id = data.knowledge_points[target_index].node_id.clone();
    append_knowledge_revision(
        &mut data,
        &request.target_kp_id,
        "merge",
        Some(old_content),
        new_content,
        "用户把多个知识点合并到当前知识点",
    );
    push_decision(
        &mut data,
        "merge_knowledge",
        "knowledge_point",
        &request.target_kp_id,
        "用户执行知识点合并",
        None,
    );
    state.save(&data)?;
    Ok(snapshot(&data, Some(node_id)))
}

#[tauri::command]
pub fn ingest_status(state: State<'_, AppState>) -> Result<IngestStatus, String> {
    state.ingest_status()
}

#[tauri::command]
pub async fn restart_ingest(state: State<'_, AppState>) -> Result<IngestStatus, String> {
    let old_session = {
        let mut guard = state
            .ingest
            .lock()
            .map_err(|_| "浏览器采集状态暂时不可用".to_owned())?;
        guard.session.take()
    };
    if let Some(session) = old_session {
        session.server.shutdown().await;
    }
    let config = AppState::ingest_config();
    let started = tauri::async_runtime::spawn(async move { ingest_bootstrap(config) })
        .await
        .map_err(|error| format!("浏览器采集通道启动任务异常：{error}"))?;
    state.install_ingest(started);
    state.ingest_status()
}

#[tauri::command]
pub async fn ingest_poll(state: State<'_, AppState>) -> Result<IngestPollResponse, String> {
    let payload = state.take_ingest_payload()?;
    let mut preview = None;
    let mut error = None;
    if let Some(payload) = payload {
        let file_name = browser_file_name(&payload.url);
        let request = ParseFileRequest {
            name: file_name,
            bytes: payload.html.into_bytes(),
            content_type: Some("text/html; charset=utf-8".to_owned()),
            source_kind: Some("BrowserExtension".to_owned()),
        };
        let parsed = tauri::async_runtime::spawn_blocking(move || parse_import(&request)).await;
        match parsed {
            Ok(Ok(mut parsed)) => {
                parsed.file_name = payload.url.clone();
                parsed.source_platform = "浏览器插件".to_owned();
                parsed.source_location = payload.url;
                let duplicate = {
                    let mut data = state.lock()?;
                    if preview_already_exists(&data, &parsed) {
                        true
                    } else {
                        data.previews.push(parsed.clone());
                        data.operations.push(format!(
                            "浏览器收录《{}》：{} 个候选知识点",
                            parsed.title,
                            parsed.candidates.len()
                        ));
                        false
                    }
                };
                if duplicate {
                    error = Some("该网页内容已经导入，请勿重复添加".to_owned());
                } else {
                    let data = state.lock()?;
                    state.save(&data)?;
                    preview = Some(parsed);
                }
            }
            Ok(Err(message)) => error = Some(message),
            Err(join_error) => {
                error = Some(format!("浏览器内容解析任务异常结束：{join_error}"));
            }
        }
    }
    let data = state.lock()?;
    Ok(IngestPollResponse {
        snapshot: snapshot(&data, None),
        preview: preview.map(|preview| redact_preview_assets(&preview)),
        error,
        status: state.ingest_status()?,
    })
}

#[tauri::command]
pub fn reset_data(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let mut data = state.fresh_data()?;
    let (llm, response_style) = {
        let current = state.lock()?;
        (current.llm.clone(), current.response_style.clone())
    };
    data.llm = llm;
    data.response_style = response_style;
    let _ = fs::remove_dir_all(&state.ocr_asset_dir);
    state.save(&data)?;
    let mut snapshot = snapshot(&data, None);
    snapshot.service.model_connected = api_key().ok().flatten().is_some();
    let mut guard = state.lock()?;
    *guard = data;
    Ok(snapshot)
}

fn collect_subtree(data: &StoreData, root_id: &str) -> Vec<crate::model::TreeNodeRecord> {
    let ids = descendant_node_ids(data, root_id);
    data.nodes
        .iter()
        .filter(|node| ids.contains(&node.id))
        .cloned()
        .collect()
}

fn descendant_node_ids(data: &StoreData, root_id: &str) -> HashSet<String> {
    let mut ids = HashSet::from([root_id.to_owned()]);
    let mut changed = true;
    while changed {
        changed = false;
        for node in &data.nodes {
            if let Some(parent_id) = node.parent_id.as_deref()
                && ids.contains(parent_id)
                && ids.insert(node.id.clone())
            {
                changed = true;
            }
        }
    }
    ids
}

fn title_terms(title: &str) -> Vec<String> {
    let chars = title.chars().collect::<Vec<_>>();
    let mut terms = chars
        .windows(2)
        .map(|pair| pair.iter().collect::<String>())
        .filter(|term| !term.trim().is_empty())
        .collect::<Vec<_>>();
    if terms.is_empty() {
        terms.push(title.to_owned());
    }
    terms.sort();
    terms.dedup();
    terms
}

fn validate_title(title: &str) -> Result<(), String> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err("节点标题不能为空".to_owned());
    }
    if trimmed.chars().count() > 200 {
        return Err("节点标题不能超过 200 个字符".to_owned());
    }
    Ok(())
}

fn truncate_text(value: &str, max_chars: usize) -> String {
    if value.chars().count() <= max_chars {
        return value.to_owned();
    }
    value.chars().take(max_chars).collect()
}

fn validate_node_title(
    data: &StoreData,
    parent_id: &str,
    title: &str,
    excluding_id: Option<&str>,
) -> Result<(), String> {
    validate_title(title)?;
    let folded = title.trim().to_lowercase();
    if data.nodes.iter().any(|node| {
        node.parent_id.as_deref() == Some(parent_id)
            && Some(node.id.as_str()) != excluding_id
            && node.title.to_lowercase() == folded
    }) {
        return Err("同一父节点下已存在同名节点".to_owned());
    }
    Ok(())
}

fn export_markdown(data: &StoreData, nodes: &[crate::model::TreeNodeRecord]) -> String {
    let ids = nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect::<HashSet<_>>();
    let roots = nodes
        .iter()
        .filter(|node| {
            node.parent_id
                .as_deref()
                .is_none_or(|parent| !ids.contains(parent))
        })
        .collect::<Vec<_>>();
    let mut output = String::from("---\ngenerator: 星际学伴\ntags: [stellar-companion]\n---\n\n");
    for root in roots {
        write_markdown_node(&mut output, data, nodes, root, 1);
    }
    output
}

fn write_markdown_node(
    output: &mut String,
    data: &StoreData,
    nodes: &[crate::model::TreeNodeRecord],
    node: &crate::model::TreeNodeRecord,
    level: usize,
) {
    let heading_level = level.clamp(1, 6);
    output.push_str(&format!(
        "{} {}\n\n",
        "#".repeat(heading_level),
        node.title.replace(['\r', '\n'], " ")
    ));
    for kp in data
        .knowledge_points
        .iter()
        .filter(|kp| kp.node_id == node.id)
    {
        output.push_str(&format!(
            "- **[[{}]]** · {} · 难度 {}\n",
            kp.canonical_name.replace(['[', ']'], ""),
            kp.kp_type,
            kp.difficulty
        ));
        output.push_str(&format!("  {}\n", kp.definition.replace('\n', " ")));
        if !kp.quote.is_empty() {
            output.push_str(&format!("  > {}\n", kp.quote.replace('\n', " ")));
        }
        if let Some(source) = data.sources.iter().find(|source| source.id == kp.source_id) {
            if source.location.starts_with("http://") || source.location.starts_with("https://") {
                output.push_str(&format!(
                    "  来源：[{}]({})\n",
                    source.title, source.location
                ));
            } else {
                output.push_str(&format!("  来源：{} · {}\n", source.title, source.location));
            }
            if let Some(page) = source
                .ocr_blocks
                .iter()
                .find(|block| evidence_contains(&block.text, &kp.quote))
                .map(|block| block.page_number)
            {
                output.push_str(&format!("  OCR 页码：{page}\n"));
            }
        }
        if !kp.tags.is_empty() {
            output.push_str(&format!(
                "  标签：{}\n",
                kp.tags
                    .iter()
                    .map(|tag| format!("#{tag}"))
                    .collect::<Vec<_>>()
                    .join(" ")
            ));
        }
        output.push('\n');
    }
    let mut children = nodes
        .iter()
        .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
        .collect::<Vec<_>>();
    children.sort_by_key(|child| child.order_key);
    for child in children {
        write_markdown_node(output, data, nodes, child, level + 1);
    }
}

fn export_opml(data: &StoreData, nodes: &[crate::model::TreeNodeRecord]) -> String {
    let ids = nodes
        .iter()
        .map(|node| node.id.as_str())
        .collect::<HashSet<_>>();
    let roots = nodes
        .iter()
        .filter(|node| {
            node.parent_id
                .as_deref()
                .is_none_or(|parent| !ids.contains(parent))
        })
        .collect::<Vec<_>>();
    let mut output =
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<opml version=\"2.0\"><head><title>星际学伴知识树</title></head><body>\n"
            .to_owned();
    for root in roots {
        write_opml_node(&mut output, data, nodes, root);
    }
    output.push_str("</body></opml>\n");
    output
}

fn write_opml_node(
    output: &mut String,
    data: &StoreData,
    nodes: &[crate::model::TreeNodeRecord],
    node: &crate::model::TreeNodeRecord,
) {
    let kp_count = data
        .knowledge_points
        .iter()
        .filter(|kp| kp.node_id == node.id)
        .count();
    let mut children = nodes
        .iter()
        .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
        .collect::<Vec<_>>();
    children.sort_by_key(|child| child.order_key);
    output.push_str(&format!(
        "<outline text=\"{}\" _nodeId=\"{}\" _knowledgePoints=\"{}\">\n",
        escape_xml(&node.title),
        escape_xml(&node.id),
        kp_count
    ));
    for child in children {
        write_opml_node(output, data, nodes, child);
    }
    output.push_str("</outline>\n");
}

fn escape_xml(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn browser_file_name(url: &str) -> String {
    let path = url
        .split(['?', '#'])
        .next()
        .unwrap_or_default()
        .trim_end_matches('/');
    let file_name = path.rsplit('/').next().unwrap_or_default();
    if file_name.ends_with(".html") || file_name.ends_with(".htm") {
        file_name.to_owned()
    } else {
        "captured-page.html".to_owned()
    }
}

fn content_type_for_path(path: &Path) -> Option<String> {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "html" | "htm" => Some("text/html".to_owned()),
        "md" | "markdown" | "txt" => Some("text/markdown".to_owned()),
        "json" => Some("application/json".to_owned()),
        "pdf" => Some("application/pdf".to_owned()),
        "docx" => Some(
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document".to_owned(),
        ),
        "png" => Some("image/png".to_owned()),
        "jpg" | "jpeg" => Some("image/jpeg".to_owned()),
        "webp" => Some("image/webp".to_owned()),
        "gif" => Some("image/gif".to_owned()),
        _ => None,
    }
}

fn parse_local_paths(
    paths: Vec<PathBuf>,
    mut errors: Vec<String>,
    asset_dir: &Path,
) -> PickParseResponse {
    let mut previews = Vec::new();
    for path in paths {
        let name = path
            .file_name()
            .and_then(|value| value.to_str())
            .unwrap_or("unnamed")
            .to_owned();
        match fs::read(&path) {
            Ok(bytes)
                if bytes.len()
                    > (if name.to_ascii_lowercase().ends_with(".json") {
                        50 * 1024 * 1024
                    } else {
                        30 * 1024 * 1024
                    }) =>
            {
                errors.push(format!("{name} 超过允许大小"));
            }
            Ok(bytes) => {
                if name.to_ascii_lowercase().ends_with(".json") && looks_like_capsule(&bytes) {
                    match crate::knowledge_exchange::parse_capsule_file(&bytes, &name) {
                        Ok(mut items) => previews.append(&mut items),
                        Err(error) => errors.push(error),
                    }
                    continue;
                }
                let request = ParseFileRequest {
                    name,
                    bytes,
                    content_type: content_type_for_path(&path),
                    source_kind: Some("LocalFile".to_owned()),
                };
                match parse_request_with_ocr(&request, asset_dir) {
                    Ok(preview) => previews.push(preview),
                    Err(error) => errors.push(error),
                }
            }
            Err(error) => errors.push(format!("无法读取 {}：{error}", path.display())),
        }
    }
    PickParseResponse { previews, errors }
}

fn commit_one(
    data: &mut StoreData,
    preview_id: &str,
    node_id: &str,
    candidate_ids: &[String],
) -> Result<(), String> {
    if !data.nodes.iter().any(|node| node.id == node_id) {
        return Err("目标知识树节点不存在".to_owned());
    }
    let index = data
        .previews
        .iter()
        .position(|preview| preview.id == preview_id)
        .ok_or_else(|| "待处理内容已不存在".to_owned())?;
    let preview = data.previews.remove(index);
    let selected = candidate_ids.iter().cloned().collect::<HashSet<_>>();
    let source_id = new_id("source");
    let source = SourceRecord {
        id: source_id.clone(),
        title: preview.title.clone(),
        platform: preview.source_platform,
        format: preview.format.clone(),
        author: preview.author.clone(),
        added_at: "刚刚".to_owned(),
        confidence: preview.confidence,
        char_count: preview.char_count,
        excerpt: preview.excerpt.clone(),
        location: preview.source_location,
        content: preview.content.clone(),
        ocr_pages: preview.ocr_pages.clone(),
        ocr_blocks: preview.ocr_blocks.clone(),
        source_hash: preview.source_hash.clone(),
        source_asset_path: preview.source_asset_path.clone(),
    };
    let preview_title = preview.title.clone();
    let mut imported = 0usize;
    let mut merged = 0usize;
    for candidate in preview
        .candidates
        .into_iter()
        .filter(|candidate| selected.contains(&candidate.id))
    {
        let candidate_type = match KpType::parse(&candidate.kp_type) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let difficulty = match Difficulty::new(candidate.difficulty) {
            Ok(value) => value,
            Err(_) => continue,
        };
        let input = CandidateInput {
            candidate: KpCandidate {
                canonical_name: candidate.canonical_name.clone(),
                aliases: candidate.aliases.clone(),
                kp_type: candidate_type,
                difficulty,
                definition: Some(candidate.definition.clone()),
                quote: candidate.quote.clone(),
                block_index: candidate.block_index,
                signals: Vec::new(),
            },
            kp_id: None,
            source_id: source_id.clone(),
            quote: candidate.quote.clone(),
        };
        let existing = existing_kps(data);
        let decision = match kp_match(&[input], &existing, &MatchOptions::default()) {
            KpMatchOutcome::Ok(result) => result
                .decisions
                .into_iter()
                .next()
                .ok_or_else(|| "知识点匹配没有返回判断结果".to_owned())?,
            KpMatchOutcome::Err(error) => {
                return Err(format!("知识点匹配失败（{}）", error.code));
            }
        };
        if matches!(decision.class, MatchClass::Same | MatchClass::Related)
            && let Some(target_id) = decision.kp_id.as_deref()
            && let Some(target) = data
                .knowledge_points
                .iter_mut()
                .find(|kp| kp.id == target_id)
        {
            if !target.aliases.contains(&candidate.canonical_name) {
                target.aliases.push(candidate.canonical_name.clone());
            }
            for alias in candidate.aliases {
                if !target.aliases.contains(&alias) {
                    target.aliases.push(alias);
                }
            }
            for tag in candidate.signals {
                if !target.tags.contains(&tag) {
                    target.tags.push(tag);
                }
            }
            if !data.kp_sources.iter().any(|link| {
                link.kp_id == target_id
                    && link.source_id == source_id
                    && link.quote == candidate.quote
            }) {
                data.kp_sources.push(KnowledgeSourceLinkRecord {
                    id: new_id("kp-source"),
                    kp_id: target_id.to_owned(),
                    source_id: source_id.clone(),
                    quote: candidate.quote.clone(),
                    block_index: candidate.block_index,
                    relation: decision.class.as_str().to_owned(),
                    created_at_ms: unix_ms(),
                });
            }
            push_decision(
                data,
                "merge_source",
                "knowledge_point",
                target_id,
                &format!(
                    "{}；匹配原因 {}；分数 {}",
                    decision.reason.as_str(),
                    decision.class.as_str(),
                    decision.score
                ),
                None,
            );
            merged += 1;
            continue;
        }
        let id = new_id("kp");
        let is_conflict = decision.class == MatchClass::Conflicting;
        data.knowledge_points.push(KnowledgePointRecord {
            id: id.clone(),
            node_id: node_id.to_owned(),
            source_id: source_id.clone(),
            canonical_name: candidate.canonical_name.clone(),
            definition: candidate.definition.clone(),
            kp_type: candidate.kp_type.clone(),
            difficulty: candidate.difficulty,
            quote: candidate.quote.clone(),
            tags: candidate.signals.clone(),
            aliases: candidate.aliases.clone(),
            status: if is_conflict {
                "conflict".to_owned()
            } else {
                "stable".to_owned()
            },
        });
        data.kp_sources.push(KnowledgeSourceLinkRecord {
            id: new_id("kp-source"),
            kp_id: id.clone(),
            source_id: source_id.clone(),
            quote: candidate.quote.clone(),
            block_index: candidate.block_index,
            relation: if is_conflict {
                "conflicting".to_owned()
            } else {
                "primary".to_owned()
            },
            created_at_ms: unix_ms(),
        });
        if is_conflict && let Some(target_id) = decision.kp_id {
            data.knowledge_edges.push(KnowledgeEdgeRecord {
                id: new_id("kp-edge"),
                from_kp_id: id.clone(),
                to_kp_id: target_id.clone(),
                edge_type: "conflicting".to_owned(),
                rationale: format!(
                    "冲突标记 {}；匹配分数 {}",
                    decision.reason.as_str(),
                    decision.score
                ),
                created_at_ms: unix_ms(),
            });
        }
        push_decision(
            data,
            if is_conflict {
                "create_conflicting_kp"
            } else {
                "create_new_kp"
            },
            "knowledge_point",
            &id,
            &format!(
                "用户确认从《{}》导入；匹配分类 {}；原因 {}；分数 {}",
                truncate_chars(&preview_title, 120),
                decision.class.as_str(),
                decision.reason.as_str(),
                decision.score
            ),
            None,
        );
        data.reviews.push(ReviewRecord {
            kp_id: id,
            interval_days: 1,
            reviews: 0,
            due: true,
            last_rating: String::new(),
            memory: crate::model::ReviewMemoryRecord::default(),
        });
        imported += 1;
    }
    data.sources.push(source);
    push_decision(
        data,
        "import_source",
        "source",
        &source_id,
        &format!("用户确认导入《{}》", truncate_chars(&preview_title, 120)),
        None,
    );
    data.operations.push(format!(
        "整理《{}》：入库 1 个来源、{} 个新知识点、{} 个合并来源",
        preview_title, imported, merged
    ));
    Ok(())
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OcrPageAssetRequest {
    pub preview_id: String,
    pub page_number: u32,
}

fn ocr_page_asset_key(
    data: &StoreData,
    preview_id: &str,
    page_number: u32,
) -> Result<String, String> {
    let preview = data
        .previews
        .iter()
        .find(|preview| preview.id == preview_id)
        .ok_or_else(|| crate::ocr_assets::ERR_UNAVAILABLE.to_owned())?;
    let page = preview
        .ocr_pages
        .iter()
        .find(|page| page.page_number == page_number)
        .ok_or_else(|| crate::ocr_assets::ERR_UNAVAILABLE.to_owned())?;
    let stored = page.preview_asset_path.trim();
    if !stored.is_empty()
        && !Path::new(stored).is_absolute()
        && crate::ocr_assets::validate_asset_key(stored)
    {
        return Ok(stored.to_owned());
    }
    if !crate::ocr_assets::validate_run_id(&preview.ocr_run_id) {
        return Err(crate::ocr_assets::ERR_OUT_OF_SCOPE.to_owned());
    }
    Ok(format!(
        "runs/{}/page-{page_number}.jpg",
        preview.ocr_run_id
    ))
}

#[tauri::command]
pub async fn ocr_page_asset(
    state: State<'_, AppState>,
    request: OcrPageAssetRequest,
) -> Result<tauri::ipc::Response, String> {
    let (asset_key, root) = {
        let data = state.lock()?;
        let asset_key = ocr_page_asset_key(&data, &request.preview_id, request.page_number)?;
        (asset_key, state.ocr_asset_dir.clone())
    };
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        crate::ocr_assets::read_page_asset_key(&root, &asset_key)
    })
    .await
    .map_err(|_| crate::ocr_assets::ERR_UNAVAILABLE.to_owned())??;
    Ok(tauri::ipc::Response::new(bytes))
}

pub fn data_path_for(app_data_dir: &Path, demo_mode: bool) -> PathBuf {
    let file_name = if demo_mode {
        "desktop-data-demo.sqlite3"
    } else {
        "desktop-data.sqlite3"
    };
    app_data_dir.join("stellar-companion").join(file_name)
}

fn legacy_data_path_for(database_path: &Path) -> PathBuf {
    let file_name = if database_path
        .file_name()
        .and_then(|value| value.to_str())
        .is_some_and(|value| value.starts_with("desktop-data-demo"))
    {
        "desktop-data-demo.json"
    } else {
        "desktop-data.json"
    };
    database_path.with_file_name(file_name)
}

fn migrate_store_data(data: &mut StoreData) -> bool {
    let mut changed = false;
    if data.version != CURRENT_DATA_VERSION {
        data.version = CURRENT_DATA_VERSION;
        changed = true;
    }
    let now = unix_ms();
    let knowledge_points = data.knowledge_points.clone();
    for kp in knowledge_points {
        if !data
            .kp_sources
            .iter()
            .any(|link| link.kp_id == kp.id && link.source_id == kp.source_id)
        {
            data.kp_sources.push(KnowledgeSourceLinkRecord {
                id: new_id("kp-source"),
                kp_id: kp.id,
                source_id: kp.source_id,
                quote: kp.quote,
                block_index: 0,
                relation: "primary".to_owned(),
                created_at_ms: now,
            });
            changed = true;
        }
    }
    for preview in &mut data.previews {
        if preview.source_hash.is_empty() {
            preview.source_hash = sha256_hex(preview.content.as_bytes());
            changed = true;
        }
        let ocr_needs_review = preview
            .ocr_blocks
            .iter()
            .any(|block| block.needs_review && !block.manually_verified);
        for candidate in &mut preview.candidates {
            if matches!(
                candidate.quality.as_str(),
                "verified" | "draft" | "needs_review" | "low"
            ) {
                let assessment = extraction_quality::assess_with_context(
                    &candidate.canonical_name,
                    &candidate.definition,
                    &candidate.quote,
                    &preview.content,
                    &preview.title,
                    ocr_needs_review,
                    &candidate.kp_type,
                );
                candidate.quality = assessment.level.to_owned();
                candidate.quality_score = assessment.score;
                candidate.validation_issues = assessment.issues;
                candidate.evidence_page =
                    evidence_page_for_quote(&preview.ocr_blocks, &candidate.quote);
                changed = true;
            }
        }
    }
    for source in &mut data.sources {
        if source.source_hash.is_empty() {
            source.source_hash = sha256_hex(source.content.as_bytes());
            changed = true;
        }
    }
    changed
}

fn push_decision(
    data: &mut StoreData,
    operation: &str,
    entity_type: &str,
    entity_id: &str,
    reason: &str,
    run_id: Option<&str>,
) {
    data.decision_log.push(DecisionLogRecord {
        id: new_id("decision"),
        operation: operation.to_owned(),
        entity_type: entity_type.to_owned(),
        entity_id: entity_id.to_owned(),
        reason: reason.to_owned(),
        run_id: run_id.map(str::to_owned),
        created_at_ms: unix_ms(),
    });
}

fn append_knowledge_revision(
    data: &mut StoreData,
    knowledge_id: &str,
    operation: &str,
    old_content: Option<String>,
    new_content: String,
    reason: &str,
) {
    let revision_number = data
        .knowledge_revisions
        .iter()
        .filter(|revision| revision.knowledge_id == knowledge_id)
        .map(|revision| revision.revision_number)
        .max()
        .unwrap_or_default()
        .saturating_add(1);
    data.knowledge_revisions.push(KnowledgeRevisionRecord {
        id: new_id("kp-revision"),
        knowledge_id: knowledge_id.to_owned(),
        revision_number,
        snapshot_version: KNOWLEDGE_REVISION_SNAPSHOT_VERSION,
        old_content,
        new_content,
        operation: operation.to_owned(),
        created_at_ms: unix_ms(),
        actor: "user".to_owned(),
        reason: reason.to_owned(),
    });
}

fn existing_kps(data: &StoreData) -> Vec<ExistingKp> {
    data.knowledge_points
        .iter()
        .filter_map(|kp| {
            let kp_type = KpType::parse(&kp.kp_type).ok()?;
            let difficulty = Difficulty::new(kp.difficulty).ok()?;
            let mut source_ids = data
                .kp_sources
                .iter()
                .filter(|link| link.kp_id == kp.id)
                .map(|link| link.source_id.clone())
                .collect::<Vec<_>>();
            if source_ids.is_empty() {
                source_ids.push(kp.source_id.clone());
            }
            source_ids.sort();
            source_ids.dedup();
            Some(ExistingKp {
                kp_id: kp.id.clone(),
                canonical_name: kp.canonical_name.clone(),
                aliases: kp.aliases.clone(),
                kp_type,
                difficulty,
                definition: kp.definition.clone(),
                source_ids,
                tags: kp.tags.clone(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{OcrPageRecord, TreeNodeRecord, empty_data};

    fn sample_store() -> StoreData {
        let mut data = empty_data();
        data.nodes.push(TreeNodeRecord {
            id: "node-test".to_owned(),
            parent_id: Some("root-personal".to_owned()),
            title: "测试主题".to_owned(),
            depth: 2,
            order_key: 10,
            mastery: 40,
            gap: false,
        });
        data.sources.push(SourceRecord {
            id: "source-test".to_owned(),
            title: "测试来源".to_owned(),
            platform: "本地文件".to_owned(),
            format: "Markdown".to_owned(),
            author: "测试".to_owned(),
            added_at: "今天".to_owned(),
            confidence: 90,
            char_count: 100,
            excerpt: "测试主题用于验证导出。".to_owned(),
            location: "notes.md".to_owned(),
            content: "测试主题用于验证导出。".to_owned(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            source_hash: String::new(),
            source_asset_path: String::new(),
        });
        data.knowledge_points.push(KnowledgePointRecord {
            id: "kp-test".to_owned(),
            node_id: "node-test".to_owned(),
            source_id: "source-test".to_owned(),
            canonical_name: "测试知识点".to_owned(),
            definition: "这是用于导出和缺口扫描测试的定义。".to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 2,
            quote: "测试主题用于验证导出。".to_owned(),
            tags: vec!["测试".to_owned()],
            aliases: Vec::new(),
            status: "stable".to_owned(),
        });
        data
    }

    fn sample_preview(id: &str) -> PreviewRecord {
        PreviewRecord {
            id: id.to_owned(),
            file_name: format!("{id}.md"),
            source_platform: "本地文件".to_owned(),
            source_location: format!("{id}.md"),
            format: "Markdown".to_owned(),
            title: "收件箱资料".to_owned(),
            author: "测试".to_owned(),
            language: "zh".to_owned(),
            confidence: 90,
            block_count: 1,
            char_count: 8,
            input_bytes: 8,
            blocks: vec!["收件箱正文".to_owned()],
            excerpt: "收件箱正文".to_owned(),
            content: "收件箱正文".to_owned(),
            warnings: Vec::new(),
            candidates: Vec::new(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            ocr_run_id: String::new(),
            ocr_engine_version: String::new(),
            ocr_model_version: String::new(),
            source_asset_path: String::new(),
            source_hash: String::new(),
            parse_status: "parsed".to_owned(),
            target_node_id: String::new(),
        }
    }

    #[test]
    fn markdown_and_opml_exports_are_well_formed() {
        let data = sample_store();
        let markdown = export_markdown(&data, &data.nodes);
        assert!(markdown.contains("[[测试知识点]]"));
        assert!(markdown.contains("notes.md"));
        let opml = export_opml(&data, &data.nodes);
        assert!(opml.starts_with("<?xml version=\"1.0\""));
        assert!(opml.contains("_nodeId=\"node-test\""));
        assert!(opml.ends_with("</body></opml>\n"));
    }

    #[test]
    fn export_document_builder_covers_all_three_formats() {
        let data = sample_store();
        let markdown =
            build_export_document(&data, "markdown", Some("node-test")).expect("markdown export");
        let opml = build_export_document(&data, "opml", Some("node-test")).expect("opml export");
        let capsule =
            build_export_document(&data, "capsule", Some("node-test")).expect("capsule export");

        assert!(markdown.filename.ends_with(".md"));
        assert!(markdown.content.contains("[[测试知识点]]"));
        assert!(opml.filename.ends_with(".opml"));
        assert!(opml.content.starts_with("<?xml version=\"1.0\""));
        assert!(capsule.filename.ends_with(".json"));
        let capsule_json: serde_json::Value =
            serde_json::from_str(&capsule.content).expect("capsule json");
        assert_eq!(capsule_json["schema"], "nexus.knowledge-capsule.v1");
        assert!(
            build_export_document(&data, "markdown", Some("missing-node")).is_err(),
            "unknown export scope must be rejected"
        );
    }

    #[test]
    fn export_save_cancel_is_an_explicit_non_success_result() {
        let document =
            build_export_document(&sample_store(), "markdown", None).expect("markdown export");
        assert_eq!(
            save_export_to_selected_path(document, None),
            ExportSaveResult::Cancelled
        );
    }

    #[test]
    fn export_save_atomically_replaces_existing_file_and_reports_path() {
        let dir = std::env::temp_dir().join(format!(
            "xjxb-export-save-{}-{}",
            std::process::id(),
            unix_ms()
        ));
        fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        let destination = dir.join("knowledge.md");
        fs::write(&destination, "old content")
            .unwrap_or_else(|error| panic!("old fixture: {error}"));
        let document = ExportDocument {
            filename: "knowledge.md".to_owned(),
            mime: "text/markdown;charset=utf-8".to_owned(),
            content: "# new content\n".to_owned(),
        };
        let expected_content = document.content.clone();
        let expected_bytes = document.content.len();

        let result = save_export_to_selected_path(document, Some(destination.clone()));

        match result {
            ExportSaveResult::Saved {
                path,
                filename,
                bytes_written,
                sha256,
            } => {
                assert_eq!(PathBuf::from(path), destination);
                assert_eq!(filename, "knowledge.md");
                assert_eq!(bytes_written, expected_bytes);
                assert_eq!(sha256, sha256_hex(expected_content.as_bytes()));
            }
            other => panic!("expected saved result, got {other:?}"),
        }
        assert_eq!(
            fs::read_to_string(&destination).expect("saved content"),
            expected_content
        );
        let leftovers = fs::read_dir(&dir)
            .expect("read export dir")
            .filter_map(Result::ok)
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".partial-"))
            .collect::<Vec<_>>();
        assert!(
            leftovers.is_empty(),
            "temporary files remain: {leftovers:?}"
        );
        fs::remove_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn export_save_write_failure_returns_failed_not_success() {
        let dir = std::env::temp_dir().join(format!(
            "xjxb-export-fail-{}-{}",
            std::process::id(),
            unix_ms()
        ));
        let destination = dir.join("missing-parent").join("knowledge.md");
        let document = ExportDocument {
            filename: "knowledge.md".to_owned(),
            mime: "text/markdown;charset=utf-8".to_owned(),
            content: "# should fail\n".to_owned(),
        };

        let result = save_export_to_selected_path(document, Some(destination));

        match result {
            ExportSaveResult::Failed { code, message } => {
                assert_eq!(code, "export.write_failed");
                assert!(!message.trim().is_empty());
            }
            other => panic!("expected failed result, got {other:?}"),
        }
    }

    #[test]
    fn export_verification_rejects_mismatched_bytes() {
        let dir = std::env::temp_dir().join(format!(
            "xjxb-export-verify-{}-{}",
            std::process::id(),
            unix_ms()
        ));
        fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        let path = dir.join("verify.bin");
        fs::write(&path, b"written").unwrap_or_else(|error| panic!("{error}"));
        assert!(verify_written_export(&path, b"expected").is_err());
        assert!(verify_written_export(&path, b"written").is_ok());
        fs::remove_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn ocr_assets_are_served_without_the_asset_protocol() {
        let config: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).expect("tauri config");
        let security = &config["app"]["security"];
        assert!(
            security.get("assetProtocol").is_none(),
            "asset protocol must be removed"
        );
        let csp = security["csp"].as_str().expect("csp");
        let img_src = csp
            .split(';')
            .map(str::trim)
            .find(|part| part.starts_with("img-src"))
            .expect("img-src directive");
        assert!(img_src.contains("blob:"), "{img_src}");
        assert!(!img_src.contains("asset:"), "{img_src}");
        assert!(!img_src.contains("http://asset.localhost"), "{img_src}");
        assert!(!img_src.contains("data:"), "{img_src}");

        let app_js = include_str!("../ui/app.js");
        assert!(
            !app_js.contains("convertFileSrc"),
            "app.js must not use convertFileSrc"
        );
        assert!(!app_js.contains("asset.localhost"));
        assert!(
            !app_js.contains("previewAssetPath"),
            "app.js must not read DB asset paths"
        );
    }

    #[test]
    fn ocr_page_request_rejects_unknown_fields() {
        let valid: OcrPageAssetRequest = serde_json::from_value(serde_json::json!({
            "previewId": "p",
            "pageNumber": 1
        }))
        .expect("valid request");
        assert_eq!(valid.preview_id, "p");
        assert!(
            serde_json::from_value::<OcrPageAssetRequest>(serde_json::json!({
                "previewId": "p",
                "pageNumber": 1,
                "path": "C:/secret.jpg"
            }))
            .is_err(),
            "extra path field must be rejected"
        );
        assert!(
            serde_json::from_value::<OcrPageAssetRequest>(serde_json::json!({
                "previewId": "p"
            }))
            .is_err(),
            "page number is required"
        );
    }

    #[test]
    fn ocr_page_lookup_requires_known_preview_and_page() {
        let mut data = empty_data();
        assert_eq!(
            ocr_page_asset_key(&data, "missing", 1).expect_err("missing preview"),
            crate::ocr_assets::ERR_UNAVAILABLE
        );
        data.previews.push(PreviewRecord {
            id: "preview-ocr".to_owned(),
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
            ocr_pages: vec![OcrPageRecord {
                id: "ocr-page-1".to_owned(),
                page_number: 1,
                page_kind: "scanned_pdf".to_owned(),
                width: 100,
                height: 100,
                render_dpi: 220,
                confidence: None,
                status: "reviewing".to_owned(),
                preview_asset_path: String::new(),
                warnings: Vec::new(),
            }],
            ocr_blocks: Vec::new(),
            ocr_run_id: "ocr-1".to_owned(),
            ocr_engine_version: String::new(),
            ocr_model_version: String::new(),
            source_asset_path: String::new(),
            source_hash: String::new(),
            parse_status: "parsed".to_owned(),
            target_node_id: String::new(),
        });
        assert_eq!(
            ocr_page_asset_key(&data, "preview-ocr", 1).expect("known page"),
            "runs/ocr-1/page-1.jpg"
        );
        assert_eq!(
            ocr_page_asset_key(&data, "preview-ocr", 2).expect_err("unknown page"),
            crate::ocr_assets::ERR_UNAVAILABLE
        );
    }

    #[test]
    fn gap_report_reports_empty_leaf() {
        let mut data = empty_data();
        data.nodes.push(TreeNodeRecord {
            id: "node-gap".to_owned(),
            parent_id: Some("root-personal".to_owned()),
            title: "待补主题".to_owned(),
            depth: 2,
            order_key: 10,
            mastery: 0,
            gap: false,
        });
        let report = build_gap_report(&data);
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].node_id, "node-gap");
        assert_eq!(report.coverage_percent, 0);
    }

    #[test]
    fn gap_analysis_uses_deterministic_scan_tool() {
        let mut data = sample_store();
        data.knowledge_points.clear();
        let response = run_gap_agent(&data, "node-test", "run-gap-test".to_owned());
        assert_eq!(response.mode, "local-gap-tool");
        assert!(response.steps.iter().any(|step| step.tool == "scan_gaps"));
        assert!(!response.can_apply);
        assert!(!response.summary.trim().is_empty());
    }

    #[test]
    fn structured_gap_intent_routes_without_relying_on_prompt_keywords() {
        assert_eq!(
            route_agent_intent(
                "找出当前分支里缺失的知识",
                Some(AgentIntent::ScanKnowledgeGaps),
                "auto"
            ),
            AgentRoute::GapAnalysis
        );
        assert_eq!(
            route_agent_intent(
                "执行这个结构化动作",
                Some(AgentIntent::ScanKnowledgeGaps),
                "auto"
            ),
            AgentRoute::GapAnalysis
        );
        assert_eq!(
            route_agent_intent("找出当前分支的知识缺口", None, "auto"),
            AgentRoute::GapAnalysis
        );
        assert_eq!(
            route_agent_intent("复习今天的内容", None, "auto"),
            AgentRoute::General
        );
        assert_eq!(
            route_agent_intent("整理收件箱到当前节点", None, "auto"),
            AgentRoute::InboxWrite
        );
    }

    #[test]
    fn preview_target_nodes_are_saved_per_preview() {
        let mut data = sample_store();
        data.previews.push(sample_preview("preview-a"));
        data.previews.push(sample_preview("preview-b"));

        set_preview_target_node_in_data(&mut data, "preview-a", "node-test")
            .expect("first preview target");
        set_preview_target_node_in_data(&mut data, "preview-b", "root-personal")
            .expect("second preview target");

        assert_eq!(data.previews[0].target_node_id, "node-test");
        assert_eq!(data.previews[1].target_node_id, "root-personal");
        let before = serde_json::to_string(&data).expect("preview state");
        let error = set_preview_target_node_in_data(&mut data, "preview-a", "missing-node")
            .expect_err("missing target must fail");
        assert!(error.starts_with("preview.target_node_missing:"));
        assert_eq!(
            serde_json::to_string(&data).expect("unchanged preview state"),
            before
        );
    }

    #[test]
    fn knowledge_revision_round_trips_without_unwrap_panics() {
        let mut data = sample_store();
        let original = data.knowledge_points[0].clone();
        let mut changed = original.clone();
        changed.definition = "修订后的独立定义，用于验证恢复流程。".to_owned();
        let old_content = serde_json::to_string(&original).expect("old kp json");
        let new_content = serde_json::to_string(&changed).expect("new kp json");
        data.knowledge_points[0] = changed;
        append_knowledge_revision(
            &mut data,
            &original.id,
            "edit",
            Some(old_content),
            new_content,
            "测试修订",
        );
        assert_eq!(data.knowledge_revisions.len(), 1);
        let restored: KnowledgePointRecord =
            serde_json::from_str(&data.knowledge_revisions[0].new_content).expect("revision json");
        assert_eq!(restored.definition, "修订后的独立定义，用于验证恢复流程。");
    }

    #[test]
    fn restore_knowledge_revision_uses_before_snapshot_and_keeps_quote_in_sync() {
        let mut data = sample_store();
        data.kp_sources.push(KnowledgeSourceLinkRecord {
            id: "kp-source-primary".to_owned(),
            kp_id: "kp-test".to_owned(),
            source_id: "source-test".to_owned(),
            quote: "测试主题用于验证导出。".to_owned(),
            block_index: 0,
            relation: "primary".to_owned(),
            created_at_ms: 1,
        });
        let before = data.knowledge_points[0].clone();
        let mut after = before.clone();
        after.definition = "修订后的定义 B。".to_owned();
        after.quote = "修订后的原文依据 B。".to_owned();
        data.knowledge_points[0] = after.clone();
        data.kp_sources[0].quote = after.quote.clone();
        append_knowledge_revision(
            &mut data,
            &before.id,
            "edit",
            Some(serde_json::to_string(&before).expect("before snapshot")),
            serde_json::to_string(&after).expect("after snapshot"),
            "从 A 修改到 B",
        );
        let revision_id = data.knowledge_revisions[0].id.clone();
        let history_before = data.knowledge_revisions.len();

        let (knowledge_id, _) = restore_knowledge_revision_in_data(&mut data, &revision_id)
            .unwrap_or_else(|error| panic!("{error}"));

        assert_eq!(knowledge_id, before.id);
        assert_eq!(data.knowledge_points[0], before);
        assert_eq!(data.knowledge_revisions.len(), history_before + 1);
        let restore = data.knowledge_revisions.last().expect("restore revision");
        assert_eq!(restore.operation, "restore");
        assert_eq!(
            restore.snapshot_version,
            KNOWLEDGE_REVISION_SNAPSHOT_VERSION
        );
        let after_json = serde_json::to_string(&after).expect("after json");
        assert_eq!(restore.old_content.as_deref(), Some(after_json.as_str()));
        let restored_after: KnowledgePointRecord =
            serde_json::from_str(&restore.new_content).expect("restored after snapshot");
        assert_eq!(restored_after, before);
        assert_eq!(data.kp_sources[0].quote, data.knowledge_points[0].quote);
    }

    #[test]
    fn failed_restore_transaction_leaves_memory_and_history_unchanged() {
        let mut data = sample_store();
        let before = data.knowledge_points[0].clone();
        let mut after = before.clone();
        after.definition = "事务失败前已经保存的 B。".to_owned();
        data.knowledge_points[0] = after;
        let after_json = serde_json::to_string(&data.knowledge_points[0]).expect("after snapshot");
        append_knowledge_revision(
            &mut data,
            &before.id,
            "edit",
            Some(serde_json::to_string(&before).expect("before snapshot")),
            after_json,
            "测试事务回滚",
        );
        let revision_id = data.knowledge_revisions[0].id.clone();
        let original_json = serde_json::to_string(&data).expect("original store");

        let error = match commit_knowledge_revision_restore(&mut data, &revision_id, |_| {
            Err("simulated transaction failure".to_owned())
        }) {
            Ok(_) => panic!("restore must fail when the staged save fails"),
            Err(error) => error,
        };

        assert_eq!(error, "simulated transaction failure");
        assert_eq!(
            serde_json::to_string(&data).expect("unchanged store"),
            original_json
        );
    }

    #[test]
    fn restore_without_before_content_returns_classified_error() {
        let mut data = sample_store();
        let current = data.knowledge_points[0].clone();
        append_knowledge_revision(
            &mut data,
            &current.id,
            "edit",
            None,
            serde_json::to_string(&current).expect("current snapshot"),
            "缺少 before 快照",
        );
        let revision_id = data.knowledge_revisions[0].id.clone();
        let original_json = serde_json::to_string(&data).expect("original store");

        let error = match commit_knowledge_revision_restore(&mut data, &revision_id, |_| Ok(())) {
            Ok(_) => panic!("missing before content must be rejected"),
            Err(error) => error,
        };

        assert!(error.starts_with("knowledge_restore.missing_before:"));
        assert_eq!(
            serde_json::to_string(&data).expect("unchanged store"),
            original_json
        );
    }

    #[test]
    fn restore_rejects_split_and_merge_snapshots_as_unsupported() {
        for operation in ["split", "merge"] {
            let mut data = sample_store();
            let current = data.knowledge_points[0].clone();
            append_knowledge_revision(
                &mut data,
                &current.id,
                operation,
                Some(serde_json::to_string(&current).expect("before snapshot")),
                serde_json::to_string(&current).expect("after snapshot"),
                "复合修订",
            );
            let revision_id = data.knowledge_revisions[0].id.clone();
            let original_json = serde_json::to_string(&data).expect("original store");

            let error = match commit_knowledge_revision_restore(&mut data, &revision_id, |_| Ok(()))
            {
                Ok(_) => panic!("compound revision must be rejected"),
                Err(error) => error,
            };

            assert!(error.starts_with("knowledge_restore.unsupported_compound_revision:"));
            assert_eq!(
                serde_json::to_string(&data).expect("unchanged store"),
                original_json
            );
        }
    }

    #[test]
    fn restore_accepts_legacy_before_snapshot_without_explicit_version() {
        let mut data = sample_store();
        let before = data.knowledge_points[0].clone();
        let mut after = before.clone();
        after.definition = "旧版修订之后的 B。".to_owned();
        data.knowledge_points[0] = after;
        let after_json = serde_json::to_string(&data.knowledge_points[0]).expect("after snapshot");
        append_knowledge_revision(
            &mut data,
            &before.id,
            "edit",
            Some(serde_json::to_string(&before).expect("before snapshot")),
            after_json,
            "旧版修订",
        );
        data.knowledge_revisions[0].snapshot_version = 0;
        let revision_id = data.knowledge_revisions[0].id.clone();

        let response = commit_knowledge_revision_restore(&mut data, &revision_id, |_| Ok(()))
            .expect("legacy snapshot version must remain compatible");

        assert_eq!(response.knowledge_id, before.id);
        assert_eq!(data.knowledge_points[0], before);
    }

    #[test]
    fn successfully_restored_revision_survives_storage_reopen() {
        let mut data = sample_store();
        let before = data.knowledge_points[0].clone();
        let mut after = before.clone();
        after.definition = "重启前显示的 B。".to_owned();
        after.quote = "重启前的来源引用 B。".to_owned();
        data.knowledge_points[0] = after.clone();
        data.kp_sources.push(KnowledgeSourceLinkRecord {
            id: "kp-source-primary-persist".to_owned(),
            kp_id: before.id.clone(),
            source_id: "source-test".to_owned(),
            quote: after.quote.clone(),
            block_index: 0,
            relation: "primary".to_owned(),
            created_at_ms: 1,
        });
        append_knowledge_revision(
            &mut data,
            &before.id,
            "edit",
            Some(serde_json::to_string(&before).expect("before snapshot")),
            serde_json::to_string(&after).expect("after snapshot"),
            "重启持久化测试",
        );
        let revision_id = data.knowledge_revisions[0].id.clone();
        let dir = std::env::temp_dir().join(format!(
            "xjxb-restore-persist-{}-{}",
            std::process::id(),
            unix_ms()
        ));
        fs::create_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
        let database_path = dir.join("desktop-data.sqlite3");
        let legacy_path = dir.join("desktop-data.json");
        let mut storage = StorageState::open(database_path.clone(), legacy_path.clone(), None);
        storage
            .load_payload()
            .unwrap_or_else(|error| panic!("{error}"));
        storage
            .save(&data)
            .unwrap_or_else(|error| panic!("initial save failed: {error}"));

        commit_knowledge_revision_restore(&mut data, &revision_id, |staged| storage.save(staged))
            .unwrap_or_else(|error| panic!("{error}"));
        drop(storage);

        let mut reopened = StorageState::open(database_path, legacy_path, None);
        let payload = reopened
            .load_payload()
            .unwrap_or_else(|error| panic!("{error}"))
            .expect("persisted store");
        let loaded: StoreData =
            serde_json::from_slice(&payload).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(loaded.knowledge_points[0], before);
        assert_eq!(
            loaded
                .knowledge_revisions
                .last()
                .map(|revision| revision.operation.as_str()),
            Some("restore")
        );
        assert_eq!(
            loaded
                .kp_sources
                .iter()
                .find(|link| link.relation == "primary")
                .map(|link| link.quote.as_str()),
            Some(before.quote.as_str())
        );
        drop(reopened);
        fs::remove_dir_all(&dir).unwrap_or_else(|error| panic!("{error}"));
    }

    #[test]
    fn sibling_titles_must_be_unique() {
        let mut data = empty_data();
        data.nodes.push(TreeNodeRecord {
            id: "node-a".to_owned(),
            parent_id: Some("root-personal".to_owned()),
            title: "同名".to_owned(),
            depth: 2,
            order_key: 10,
            mastery: 0,
            gap: false,
        });
        assert!(validate_node_title(&data, "root-personal", "同名", None).is_err());
    }

    #[test]
    fn inbox_write_intent_is_routed_to_local_agent() {
        assert!(is_inbox_write_intent("整理收件箱到当前节点"));
        assert!(is_inbox_write_intent(" 把收件箱内容 挂载 到当前节点 "));
        assert!(!is_inbox_write_intent("分析收件箱中的内容"));
        assert!(!is_inbox_write_intent("整理当前知识树"));
    }

    #[test]
    fn local_path_pipeline_parses_without_webview_bytes() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("..")
            .join("fixtures")
            .join("web")
            .join("tech_blog.html");
        let asset_dir =
            std::env::temp_dir().join(format!("xjxb-parser-test-assets-{}", std::process::id()));
        let response = parse_local_paths(vec![fixture], Vec::new(), &asset_dir);
        assert!(response.errors.is_empty());
        assert_eq!(response.previews.len(), 1);
        assert!(!response.previews[0].blocks.is_empty());
    }

    #[test]
    fn model_json_can_be_wrapped_in_markdown() {
        let value =
            extract_json_object("```json\n{\"summary\":\"ok\",\"knowledge_points\":[]}\n```")
                .expect("json");
        assert_eq!(value["summary"], "ok");
    }

    #[test]
    fn model_knowledge_types_are_normalized() {
        assert_eq!(normalize_kp_type("方法"), "Method");
        assert_eq!(normalize_kp_type("case"), "Case");
        assert_eq!(normalize_kp_type("unknown"), "Concept");
    }

    #[test]
    fn matching_candidate_reuses_existing_kp_and_records_source() {
        let mut data = sample_store();
        data.kp_sources.clear();
        data.previews.push(PreviewRecord {
            id: "preview-merge".to_owned(),
            file_name: "merge.md".to_owned(),
            source_platform: "本地文件".to_owned(),
            source_location: "merge.md".to_owned(),
            format: "Markdown".to_owned(),
            title: "第二个来源".to_owned(),
            author: "测试".to_owned(),
            language: "zh".to_owned(),
            confidence: 90,
            block_count: 1,
            char_count: 20,
            input_bytes: 20,
            blocks: vec!["测试知识点是同一概念的另一种说法。".to_owned()],
            excerpt: "测试知识点是同一概念的另一种说法。".to_owned(),
            content: "测试知识点是同一概念的另一种说法。".to_owned(),
            warnings: Vec::new(),
            candidates: vec![CandidateRecord {
                id: "candidate-merge".to_owned(),
                canonical_name: "测试知识点".to_owned(),
                definition: "测试知识点是同一概念的另一种说法。".to_owned(),
                kp_type: "Concept".to_owned(),
                difficulty: 2,
                quote: "测试知识点是同一概念的另一种说法。".to_owned(),
                aliases: vec!["测试概念".to_owned()],
                signals: vec!["WorkBuddy".to_owned()],
                origin: "workbuddy".to_owned(),
                quality: "high".to_owned(),
                confidence: 90,
                block_index: 0,
                quality_score: 90,
                validation_issues: Vec::new(),
                evidence_page: None,
            }],
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            ocr_run_id: String::new(),
            ocr_engine_version: String::new(),
            ocr_model_version: String::new(),
            source_asset_path: String::new(),
            source_hash: String::new(),
            parse_status: "parsed".to_owned(),
            target_node_id: String::new(),
        });
        commit_one(
            &mut data,
            "preview-merge",
            "node-test",
            &["candidate-merge".to_owned()],
        )
        .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(data.knowledge_points.len(), 1);
        assert!(data.kp_sources.iter().any(|link| {
            link.kp_id == "kp-test" && link.source_id != "source-test" && link.relation != "primary"
        }));
        assert!(
            data.decision_log
                .iter()
                .any(|decision| decision.operation == "merge_source")
        );
    }

    #[test]
    fn model_quote_must_exist_in_source() {
        assert!(evidence_contains(
            "缓存穿透指的是查询根本不存在的数据。",
            "缓存穿透指的是查询根本不存在的数据"
        ));
        assert!(!evidence_contains(
            "缓存穿透指的是查询根本不存在的数据。",
            "这是模型编造的另一句话"
        ));
        assert_eq!(normalize_model_confidence(0.82), 82);
        assert_eq!(normalize_model_confidence(82.0), 82);
    }

    #[test]
    fn extraction_prompt_requires_grounded_quotes_and_hides_known_names() {
        let existing = HashSet::from(["已有概念".to_owned()]);
        let prompt = knowledge_extraction_prompt("标题", "正文中的定义句。", &existing);
        assert!(prompt.contains("已有概念"));
        assert!(prompt.contains("逐字存在"));
        assert!(prompt.contains("不得改写"));
        assert!(prompt.contains("因果"));
        assert!(prompt.contains("高低"));
        assert!(prompt.contains("正文中的定义句"));
    }

    #[test]
    fn migration_creates_primary_source_links() {
        let mut data = sample_store();
        data.version = 4;
        data.kp_sources.clear();
        assert!(migrate_store_data(&mut data));
        assert_eq!(data.version, CURRENT_DATA_VERSION);
        assert_eq!(data.kp_sources.len(), 1);
        assert_eq!(data.kp_sources[0].kp_id, "kp-test");
        assert_eq!(data.kp_sources[0].source_id, "source-test");
    }

    #[test]
    fn indexed_search_returns_ranked_knowledge_points() {
        let data = sample_store();
        let result = search_knowledge_in_data(&data, "测试 知识点")
            .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(result.docs_indexed, 1);
        assert_eq!(result.hits[0].kp_id, "kp-test");
        assert!(result.hits[0].canonical_match || result.hits[0].text_match);
    }
}
