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
    LlmConfigPublic, api_key, clear_api_key, public_config, save_api_key, test_connection,
};
use crate::model::{
    AgentRunRecord, AgentRunResponse, AppSnapshot, KnowledgePointRecord, LlmConfigRecord,
    ParseFileRequest, PreviewRecord, ReviewRecord, SourceRecord, StoreData, new_id, parse_import,
    snapshot,
};

const EXTENSION_ID: &str = "kkehkpdlfdjmcihdcmneohiphhgpckhl";

pub struct AppState {
    pub data: Mutex<StoreData>,
    data_path: PathBuf,
    demo_dir: Option<PathBuf>,
    ingest: Mutex<IngestRuntimeState>,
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
    let key = api_key()?;
    let Some(key) = key else {
        let data = state.lock()?;
        let mut local = run_local_agent(&request.goal, &data, &request.selected_node_id)?;
        local.warnings.push(
            "尚未配置在线模型，本次使用本地 Agent。请点击 Agent 面板顶部“模型”完成配置。"
                .to_owned(),
        );
        local.mode = "local".to_owned();
        return Ok(local);
    };
    let mode = AgentMode::parse(&mode_label);
    let mut response = run_smart_agent(
        &request.goal,
        &request.selected_node_id,
        mode,
        &data_snapshot,
        &config,
        &key,
    )
    .await?;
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
}
