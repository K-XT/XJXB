use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use sc_core::review::{ReviewMemory, ReviewRating, schedule_review};
use sc_ingest::{
    Bootstrap, BootstrapError, Credential, IngestConfig, IngestServer,
    bootstrap as ingest_bootstrap,
};
use serde::Serialize;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

use crate::agent_demo::run_local_agent;
use crate::agent_smart::{AgentMode, run_smart_agent};
use crate::knowledge_exchange::{
    ExternalAgentStatus, export_capsule, external_agent_statuses, looks_like_capsule,
    sync_external_agent as sync_external_knowledge,
};
use crate::llm::{
    LlmBackend, LlmConfigPublic, api_key, clear_api_key, public_config, save_api_key,
    test_connection,
};
use crate::model::{
    AgentRunRecord, AgentRunResponse, AppSnapshot, CandidateRecord, KnowledgePointRecord,
    LlmConfigRecord, ParseFileRequest, PreviewRecord, ReviewRecord, SourceRecord, StoreData,
    WorkBuddyConfigRecord, new_id, parse_import, snapshot, truncate_chars,
};
use crate::workbuddy::{self, WorkBuddyStatus};

const EXTENSION_ID: &str = "kkehkpdlfdjmcihdcmneohiphhgpckhl";

pub struct AppState {
    pub data: Mutex<StoreData>,
    data_path: PathBuf,
    demo_dir: Option<PathBuf>,
    ingest: Mutex<IngestRuntimeState>,
    workbuddy_qr: Mutex<Option<workbuddy::ActiveQrLogin>>,
    workbuddy_broker_process: Mutex<Option<std::process::Child>>,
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

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapFinding {
    pub node_id: String,
    pub title: String,
    pub reason: String,
    pub severity: String,
    pub related_sources: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GapReport {
    pub findings: Vec<GapFinding>,
    pub scanned_nodes: usize,
    pub coverage_percent: u8,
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
        let data = load_data(&data_path).unwrap_or_else(|| {
            crate::model::fresh_data(demo_dir.as_deref())
                .unwrap_or_else(|_| crate::model::empty_data())
        });
        let state = Self {
            data: Mutex::new(data),
            data_path,
            demo_dir,
            ingest: Mutex::new(IngestRuntimeState {
                session: None,
                last_error: None,
            }),
            workbuddy_qr: Mutex::new(None),
            workbuddy_broker_process: Mutex::new(None),
        };
        state.start_ingest();
        state
    }

    fn save(&self, data: &StoreData) -> Result<(), String> {
        if let Some(parent) = self.data_path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("无法创建本地数据目录：{error}"))?;
        }
        let bytes = serde_json::to_vec_pretty(data)
            .map_err(|error| format!("无法序列化本地数据：{error}"))?;
        fs::write(&self.data_path, bytes).map_err(|error| format!("无法保存本地数据：{error}"))
    }

    fn lock(&self) -> Result<std::sync::MutexGuard<'_, StoreData>, String> {
        self.data
            .lock()
            .map_err(|_| "本地数据状态暂时不可用，请重启应用。".to_owned())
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
    view.service.message = if view.service.model_connected {
        "内置 Agent 已配置在线模型；知识库仍保存在本机。".to_owned()
    } else {
        "内置 Agent 可用；在 Agent 面板配置在线模型后可生成真实分析与多 Agent 汇总。".to_owned()
    };
    Ok(view)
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
        return Ok(first);
    }
    let preview = tauri::async_runtime::spawn_blocking(move || parse_import(&request))
        .await
        .map_err(|error| format!("解析任务异常结束：{error}"))??;
    {
        let mut data = state.lock()?;
        data.previews.push(preview.clone());
        data.operations.push(format!(
            "解析《{}》：{} 个候选知识点",
            preview.title,
            preview.candidates.len()
        ));
    }
    let data = state.lock()?;
    state.save(&data)?;
    Ok(preview)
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
                    "html", "htm", "md", "markdown", "txt", "json", "pdf", "docx",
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
        parse_local_paths(local_paths, errors)
    })
    .await
    .map_err(|error| format!("文件分析任务异常结束：{error}"))?;
    if !parsed.previews.is_empty() {
        let mut data = state.lock()?;
        for preview in &parsed.previews {
            data.previews.push(preview.clone());
            data.operations.push(format!(
                "解析《{}》：{} 个候选知识点",
                preview.title,
                preview.candidates.len()
            ));
        }
        state.save(&data)?;
    }
    Ok(parsed)
}

#[tauri::command]
pub fn dismiss_preview(
    state: State<'_, AppState>,
    preview_id: String,
) -> Result<AppSnapshot, String> {
    let mut data = state.lock()?;
    data.previews.retain(|preview| preview.id != preview_id);
    state.save(&data)?;
    Ok(snapshot(&data, None))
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
        .map(|preview| {
            (
                preview.id.clone(),
                preview
                    .candidates
                    .iter()
                    .map(|candidate| candidate.id.clone())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    for (preview_id, candidate_ids) in entries {
        commit_one(&mut data, &preview_id, &request.node_id, &candidate_ids)?;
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
    review.last_rating = request.rating;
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
    state.save(&data)?;
    Ok(snapshot(&data, None))
}

fn unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as u64)
        .unwrap_or_default()
}

#[tauri::command]
pub async fn run_agent(
    state: State<'_, AppState>,
    request: RunAgentRequest,
) -> Result<AgentRunResponse, String> {
    let mode_label = request.mode.trim().to_ascii_lowercase();
    let inbox_write = is_inbox_write_intent(&request.goal);
    if mode_label == "local" || inbox_write {
        let data = state.lock()?;
        let mut response = run_local_agent(&request.goal, &data, &request.selected_node_id)?;
        if inbox_write && mode_label != "local" {
            response.warnings.push(
                "整理收件箱属于本地写操作，已自动切换为本地 Agent，不会交给在线多 Agent 生成报告。"
                    .to_owned(),
            );
        }
        return Ok(response);
    }
    let (data_snapshot, config) = {
        let data = state.lock()?;
        (data.clone(), data.llm.clone())
    };
    let mode = AgentMode::parse(&mode_label);
    let workbuddy_connected = workbuddy::broker_session()?.is_some();
    let mut response = if workbuddy_connected {
        let model = data_snapshot.workbuddy.model.trim().to_owned();
        if model.is_empty() {
            return Err("请先在 WorkBuddy 设置中选择系统全局模型".to_owned());
        }
        let broker_url = state.workbuddy_broker_url()?;
        state.ensure_workbuddy_broker(&broker_url).await?;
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
        )
        .await?
    } else {
        let key = api_key()?;
        let Some(key) = key else {
            let data = state.lock()?;
            let mut local = run_local_agent(&request.goal, &data, &request.selected_node_id)?;
            local
                .warnings
                .push("尚未连接 WorkBuddy 且未配置兼容模型，本次使用本地 Agent。".to_owned());
            local.mode = "local".to_owned();
            return Ok(local);
        };
        let backend = LlmBackend::OpenAi {
            config: &config,
            key: &key,
        };
        let mut response = run_smart_agent(
            &request.goal,
            &request.selected_node_id,
            mode,
            &data_snapshot,
            &backend,
        )
        .await?;
        response
            .warnings
            .push("WorkBuddy 未连接，当前使用兼容 API 模型通道。".to_owned());
        response
    };
    let mut data = state.lock()?;
    data.agent_runs.push(AgentRunRecord {
        id: response.run_id.clone(),
        goal: request.goal.clone(),
        mode: response.mode.clone(),
        summary: response.summary.clone(),
        created_at: "刚刚".to_owned(),
    });
    if data.agent_runs.len() > 50 {
        let excess = data.agent_runs.len() - 50;
        data.agent_runs.drain(0..excess);
    }
    data.operations
        .push(format!("Agent 完成「{}」：{}", request.goal, response.mode));
    state.save(&data)?;
    response.mode = response.mode.trim().to_owned();
    Ok(response)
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
pub fn workbuddy_status(state: State<'_, AppState>) -> Result<WorkBuddyStatus, String> {
    let data = state.lock()?;
    Ok(workbuddy::public_status(&data.workbuddy))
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
    let (title, content, model) = {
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
            (preview.title.clone(), content, data.workbuddy.model.clone())
        } else if let Some(source) = data
            .sources
            .iter()
            .find(|source| source.id == request.material_id)
        {
            (
                source.title.clone(),
                source.content.clone(),
                data.workbuddy.model.clone(),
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
    let instruction = request
        .instruction
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| truncate_chars(value, 4_000));
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    workbuddy::analyze_material(&broker_url, model.trim(), &title, content, instruction).await
}

#[tauri::command]
pub async fn workbuddy_extract_knowledge(
    state: State<'_, AppState>,
    request: WorkBuddyExtractRequest,
) -> Result<WorkBuddyExtractionResult, String> {
    let (title, content, existing_names, excerpt, model) = {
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
                .map(|candidate| candidate.canonical_name.to_lowercase())
                .collect::<HashSet<_>>(),
            preview.excerpt.clone(),
            data.workbuddy.model.clone(),
        )
    };
    if model.trim().is_empty() {
        return Err("请先在 WorkBuddy 设置中选择系统全局模型".to_owned());
    }
    if content.trim().is_empty() {
        return Err("资料没有可识别的正文".to_owned());
    }
    let broker_url = state.workbuddy_broker_url()?;
    state.ensure_workbuddy_broker(&broker_url).await?;
    let response = workbuddy::extract_knowledge(
        &broker_url,
        model.trim(),
        &title,
        truncate_chars(&content, 120_000),
    )
    .await?;
    let text = response
        .get("text")
        .and_then(serde_json::Value::as_str)
        .ok_or_else(|| "WorkBuddy 未返回知识点识别结果".to_owned())?;
    let json = extract_json_object(text)?;
    let payload: WorkBuddyKnowledgePayload = serde_json::from_value(json)
        .map_err(|error| format!("WorkBuddy 知识点结果格式无效：{error}"))?;
    let mut seen = existing_names;
    let mut candidates = Vec::new();
    for point in payload.knowledge_points.into_iter().take(15) {
        let canonical_name = point.canonical_name.trim();
        let definition = point.definition.trim();
        if canonical_name.is_empty() || definition.is_empty() {
            continue;
        }
        let canonical_name = truncate_chars(canonical_name, 200);
        if !seen.insert(canonical_name.to_lowercase()) {
            continue;
        }
        let mut signals = point
            .tags
            .into_iter()
            .map(|tag| truncate_chars(tag.trim(), 40).to_owned())
            .filter(|tag| !tag.is_empty())
            .collect::<Vec<_>>();
        signals.push("WorkBuddy".to_owned());
        signals.sort();
        signals.dedup();
        candidates.push(CandidateRecord {
            id: new_id("cand"),
            canonical_name: canonical_name.to_owned(),
            definition: truncate_chars(definition, 4_000).to_owned(),
            kp_type: normalize_kp_type(&point.kp_type),
            difficulty: point.difficulty.clamp(1, 5),
            quote: truncate_chars(
                if point.quote.trim().is_empty() {
                    &excerpt
                } else {
                    point.quote.trim()
                },
                2_000,
            )
            .to_owned(),
            aliases: point
                .aliases
                .into_iter()
                .map(|alias| truncate_chars(alias.trim(), 120).to_owned())
                .filter(|alias| !alias.is_empty())
                .take(10)
                .collect(),
            signals,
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
        "WorkBuddy 模型识别《{}》：新增 {} 个候选知识点",
        title, added_count
    ));
    state.save(&data)?;
    Ok(WorkBuddyExtractionResult {
        snapshot: snapshot(&data, None),
        summary: truncate_chars(payload.summary.trim(), 1_000).to_owned(),
        suggested_nodes,
        added_count,
        model: model.trim().to_owned(),
    })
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

#[tauri::command]
pub fn export_knowledge_capsule(
    state: State<'_, AppState>,
    request: CapsuleExportRequest,
) -> Result<ExportDocument, String> {
    let data = state.lock()?;
    let node_ids = request
        .node_id
        .as_deref()
        .map(|node_id| descendant_node_ids(&data, node_id));
    let content = export_capsule(&data, node_ids.as_ref());
    Ok(ExportDocument {
        filename: format!("knowledge_capsule_{}.json", unix_ms()),
        mime: "application/json;charset=utf-8".to_owned(),
        content,
    })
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
                .collect();
            findings.push(GapFinding {
                node_id: node.id.clone(),
                title: node.title.clone(),
                reason: reason.to_owned(),
                severity: severity.to_owned(),
                related_sources,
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
    }
}

#[tauri::command]
pub fn export_tree(
    state: State<'_, AppState>,
    request: ExportRequest,
) -> Result<ExportDocument, String> {
    let data = state.lock()?;
    let mut nodes = if let Some(node_id) = request.node_id.as_deref() {
        if !data.nodes.iter().any(|node| node.id == node_id) {
            return Err("导出节点不存在".to_owned());
        }
        collect_subtree(&data, node_id)
    } else {
        data.nodes.clone()
    };
    nodes.sort_by_key(|node| {
        (
            node.depth,
            node.order_key,
            node.parent_id.clone().unwrap_or_default(),
        )
    });
    let stamp = unix_ms();
    match request.format.as_str() {
        "markdown" => Ok(ExportDocument {
            filename: format!("stellar-companion-{stamp}.md"),
            mime: "text/markdown;charset=utf-8".to_owned(),
            content: export_markdown(&data, &nodes),
        }),
        "opml" => Ok(ExportDocument {
            filename: format!("stellar-companion-{stamp}.opml"),
            mime: "text/x-opml;charset=utf-8".to_owned(),
            content: export_opml(&data, &nodes),
        }),
        _ => Err("不支持的导出格式".to_owned()),
    }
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
    };
    data.sources.push(source);
    data.knowledge_points.push(KnowledgePointRecord {
        id: kp_id.clone(),
        node_id: request.node_id.clone(),
        source_id,
        canonical_name: name.to_owned(),
        definition: definition.to_owned(),
        kp_type: kp_type.as_str().to_owned(),
        difficulty: request.difficulty,
        quote,
        tags,
        aliases: Vec::new(),
        status: "stable".to_owned(),
    });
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
                {
                    let mut data = state.lock()?;
                    data.previews.push(parsed.clone());
                    data.operations.push(format!(
                        "浏览器收录《{}》：{} 个候选知识点",
                        parsed.title,
                        parsed.candidates.len()
                    ));
                }
                let data = state.lock()?;
                state.save(&data)?;
                preview = Some(parsed);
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
        preview,
        error,
        status: state.ingest_status()?,
    })
}

#[tauri::command]
pub fn reset_data(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let mut data = state.fresh_data()?;
    data.llm = state.lock()?.llm.clone();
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

fn load_data(path: &Path) -> Option<StoreData> {
    let bytes = fs::read(path).ok()?;
    let mut data: StoreData = serde_json::from_slice(&bytes).ok()?;
    if !(2..=3).contains(&data.version) {
        return None;
    }
    data.version = 3;
    Some(data)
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
        _ => None,
    }
}

fn parse_local_paths(paths: Vec<PathBuf>, mut errors: Vec<String>) -> PickParseResponse {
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
                match parse_import(&request) {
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
    };
    let mut imported = 0usize;
    for candidate in preview
        .candidates
        .into_iter()
        .filter(|candidate| selected.contains(&candidate.id))
    {
        let id = new_id("kp");
        data.knowledge_points.push(KnowledgePointRecord {
            id: id.clone(),
            node_id: node_id.to_owned(),
            source_id: source_id.clone(),
            canonical_name: candidate.canonical_name,
            definition: candidate.definition,
            kp_type: candidate.kp_type,
            difficulty: candidate.difficulty,
            quote: candidate.quote,
            tags: candidate.signals,
            aliases: candidate.aliases,
            status: "stable".to_owned(),
        });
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
    data.operations.push(format!(
        "整理《{}》：入库 1 个来源、{} 个知识点",
        preview.title, imported
    ));
    Ok(())
}

pub fn data_path_for(app_data_dir: &Path, demo_mode: bool) -> PathBuf {
    let file_name = if demo_mode {
        "desktop-data-demo.json"
    } else {
        "desktop-data.json"
    };
    app_data_dir.join("stellar-companion").join(file_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{TreeNodeRecord, empty_data};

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
        let response = parse_local_paths(vec![fixture], Vec::new());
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
}
