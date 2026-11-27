use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use tauri::State;

use crate::agent_demo::run_local_agent;
use crate::model::{
    AgentRunResponse, AppSnapshot, KnowledgePointRecord, ParseFileRequest, PreviewRecord,
    ReviewRecord, SourceRecord, StoreData, new_id, parse_import, seed_data, snapshot,
};

pub struct AppState {
    pub data: Mutex<StoreData>,
    data_path: PathBuf,
}

impl AppState {
    pub fn load_or_seed(data_path: PathBuf) -> Self {
        let data = load_data(&data_path).unwrap_or_else(seed_data);
        Self {
            data: Mutex::new(data),
            data_path,
        }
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
}

#[tauri::command]
pub fn bootstrap(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let data = state.lock()?;
    Ok(snapshot(&data, None))
}

#[tauri::command]
pub async fn parse_file(
    state: State<'_, AppState>,
    request: ParseFileRequest,
) -> Result<PreviewRecord, String> {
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
    let interval_days = {
        let review = data
            .reviews
            .iter_mut()
            .find(|review| review.kp_id == request.kp_id)
            .ok_or_else(|| "这张复习卡不存在".to_owned())?;
        review.reviews = review.reviews.saturating_add(1);
        review.due = false;
        review.last_rating = request.rating.clone();
        review.interval_days = match request.rating.as_str() {
            "forgot" => 1,
            "fuzzy" => review.interval_days.saturating_mul(2).max(3),
            "easy" => review.interval_days.saturating_mul(3).max(7),
            _ => return Err("未知的复习评级".to_owned()),
        };
        review.interval_days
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

#[tauri::command]
pub fn run_agent(
    state: State<'_, AppState>,
    request: RunAgentRequest,
) -> Result<AgentRunResponse, String> {
    let data = state.lock()?;
    run_local_agent(&request.goal, &data, &request.selected_node_id)
}

#[tauri::command]
pub fn reset_demo(state: State<'_, AppState>) -> Result<AppSnapshot, String> {
    let data = seed_data();
    state.save(&data)?;
    let snapshot = snapshot(&data, None);
    let mut guard = state.lock()?;
    *guard = data;
    Ok(snapshot)
}

fn load_data(path: &Path) -> Option<StoreData> {
    let bytes = fs::read(path).ok()?;
    let data: StoreData = serde_json::from_slice(&bytes).ok()?;
    if data.version == 1 { Some(data) } else { None }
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
        platform: "本地文件".to_owned(),
        format: preview.format.clone(),
        author: preview.author.clone(),
        added_at: "刚刚".to_owned(),
        confidence: preview.confidence,
        char_count: preview.char_count,
        excerpt: preview.excerpt.clone(),
        location: preview.file_name.clone(),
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

pub fn data_path_for(app_data_dir: &Path) -> PathBuf {
    app_data_dir
        .join("stellar-companion")
        .join("desktop-data.json")
}
