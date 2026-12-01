use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::{KnowledgePointRecord, PreviewRecord, StoreData, parse_import};

const MAX_CAPSULE_BYTES: usize = 50 * 1024 * 1024;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalAgentStatus {
    pub agent_id: String,
    pub name: String,
    pub ready: bool,
    pub installed: bool,
    pub synced: bool,
    pub instruction_path: Option<String>,
    pub knowledge_path: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug)]
struct AgentPaths {
    instruction: PathBuf,
    knowledge: PathBuf,
    backup: PathBuf,
    marker_start: &'static str,
    marker_end: &'static str,
    name: &'static str,
}

#[derive(Debug)]
struct CapsuleFile {
    name: String,
    content: String,
}

pub fn looks_like_capsule(raw: &[u8]) -> bool {
    serde_json::from_slice::<Value>(raw)
        .ok()
        .and_then(|value| {
            value
                .get("schema")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|schema| schema == "nexus.knowledge-capsule.v1")
}

pub fn parse_capsule_file(raw: &[u8], source_name: &str) -> Result<Vec<PreviewRecord>, String> {
    let capsule = parse_capsule_payload(raw)?;
    let mut previews = Vec::new();
    for file in capsule {
        let mut preview = parse_import(&crate::model::ParseFileRequest {
            name: file.name,
            bytes: file.content.into_bytes(),
            content_type: None,
            source_kind: Some("NexusCapsule".to_owned()),
        })?;
        preview.source_platform = format!("Nexus 胶囊 · {source_name}");
        previews.push(preview);
    }
    Ok(previews)
}

fn parse_capsule_payload(raw: &[u8]) -> Result<Vec<CapsuleFile>, String> {
    if raw.len() > MAX_CAPSULE_BYTES {
        return Err("知识胶囊不能超过 50 MB".to_owned());
    }
    #[derive(Deserialize)]
    struct LegacyCapsuleFile {
        #[serde(default)]
        name: String,
        #[serde(default)]
        content: Value,
    }
    let value: Value =
        serde_json::from_slice(raw).map_err(|error| format!("知识胶囊 JSON 无效：{error}"))?;
    if value.get("schema").and_then(Value::as_str) != Some("nexus.knowledge-capsule.v1") {
        return Err("不支持的知识胶囊版本".to_owned());
    }
    let raw_files = value
        .get("files")
        .and_then(Value::as_array)
        .ok_or_else(|| "知识胶囊缺少 files 数组".to_owned())?;
    let mut files = Vec::new();
    for (index, item) in raw_files.iter().take(500).enumerate() {
        let file: LegacyCapsuleFile = serde_json::from_value(item.clone())
            .map_err(|error| format!("知识胶囊文件记录无效：{error}"))?;
        let name = if file.name.trim().is_empty() {
            format!("capsule-file-{}.md", index + 1)
        } else {
            Path::new(file.name.trim())
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("capsule-file.md")
                .to_owned()
        };
        let content = match file.content {
            Value::String(value) => value,
            other => serde_json::to_string_pretty(&other)
                .map_err(|error| format!("无法序列化胶囊正文：{error}"))?,
        };
        if !content.trim().is_empty() {
            files.push(CapsuleFile { name, content });
        }
    }
    if files.is_empty() {
        return Err("知识胶囊中没有可导入文件".to_owned());
    }
    Ok(files)
}

pub fn export_capsule(data: &StoreData, node_ids: Option<&HashSet<String>>) -> String {
    let selected_knowledge = data
        .knowledge_points
        .iter()
        .filter(|kp| node_ids.is_none_or(|ids| ids.contains(&kp.node_id)))
        .collect::<Vec<_>>();
    let source_ids = selected_knowledge
        .iter()
        .map(|kp| kp.source_id.as_str())
        .collect::<HashSet<_>>();
    let sources = data
        .sources
        .iter()
        .filter(|source| node_ids.is_none() || source_ids.contains(source.id.as_str()))
        .map(|source| {
            json!({
                "id": source.id,
                "name": format!("{}.md", sanitize_name(&source.title)),
                "size": source.content.len(),
                "type": "text/markdown",
                "content": if source.content.is_empty() { &source.excerpt } else { &source.content },
                "createdAt": source.added_at,
                "importedAt": source.added_at,
                "source": source.platform
            })
        })
        .collect::<Vec<_>>();
    let knowledge = selected_knowledge
        .into_iter()
        .map(|kp| {
            json!({
                "id": kp.id,
                "name": format!("{}.md", sanitize_name(&kp.canonical_name)),
                "content": knowledge_point_markdown(kp),
                "type": "text/markdown"
            })
        })
        .collect::<Vec<_>>();
    let mut files = sources;
    files.extend(knowledge);
    serde_json::to_string_pretty(&json!({
        "schema": "nexus.knowledge-capsule.v1",
        "exportedAt": unix_iso(),
        "clientAuthorization": {
            "workbuddy": {"name": "WorkBuddy", "authorized": false, "permission": "none"},
            "codex": {"name": "Codex", "authorized": false, "permission": "none"},
            "deepseek": {"name": "DeepSeek Harness", "authorized": false, "permission": "none"}
        },
        "files": files
    }))
    .unwrap_or_else(|_| "{}".to_owned())
}

pub fn external_agent_statuses() -> Vec<ExternalAgentStatus> {
    ["workbuddy", "codex", "deepseek"]
        .into_iter()
        .map(|agent_id| match agent_paths(agent_id) {
            Ok(paths) => {
                let synced = paths.knowledge.is_file()
                    && paths.instruction.is_file()
                    && fs::read_to_string(&paths.instruction)
                        .map(|text| text.contains(paths.marker_start))
                        .unwrap_or(false);
                ExternalAgentStatus {
                    agent_id: agent_id.to_owned(),
                    name: paths.name.to_owned(),
                    ready: true,
                    installed: true,
                    synced,
                    instruction_path: Some(paths.instruction.display().to_string()),
                    knowledge_path: Some(paths.knowledge.display().to_string()),
                    error: None,
                }
            }
            Err(error) => ExternalAgentStatus {
                agent_id: agent_id.to_owned(),
                name: agent_name(agent_id).to_owned(),
                ready: false,
                installed: false,
                synced: false,
                instruction_path: None,
                knowledge_path: None,
                error: Some(error),
            },
        })
        .collect()
}

pub fn sync_external_agent(
    agent_id: &str,
    data: &StoreData,
) -> Result<ExternalAgentStatus, String> {
    let paths = agent_paths(agent_id)?;
    let markdown = external_knowledge_markdown(data);
    if markdown.len() > MAX_CAPSULE_BYTES {
        return Err("同步知识超过 50 MB".to_owned());
    }
    let original = fs::read_to_string(&paths.instruction).unwrap_or_default();
    if !paths.backup.exists() && !original.is_empty() {
        fs::write(&paths.backup, original.as_bytes())
            .map_err(|error| format!("无法备份原指令文件：{error}"))?;
    }
    fs::write(&paths.knowledge, markdown.as_bytes())
        .map_err(|error| format!("无法写入外部知识文件：{error}"))?;
    let pointer = pointer_block(&paths, &markdown);
    let updated = merge_pointer(&original, &pointer, &paths);
    fs::write(&paths.instruction, updated.as_bytes())
        .map_err(|error| format!("无法写入外部 Agent 指令：{error}"))?;
    Ok(ExternalAgentStatus {
        agent_id: agent_id.to_owned(),
        name: paths.name.to_owned(),
        ready: true,
        installed: true,
        synced: true,
        instruction_path: Some(paths.instruction.display().to_string()),
        knowledge_path: Some(paths.knowledge.display().to_string()),
        error: None,
    })
}

pub fn clear_external_agent(agent_id: &str) -> Result<ExternalAgentStatus, String> {
    let paths = agent_paths(agent_id)?;
    if paths.knowledge.exists() {
        fs::remove_file(&paths.knowledge).map_err(|error| format!("无法删除知识文件：{error}"))?;
    }
    if paths.instruction.is_file() {
        let original = fs::read_to_string(&paths.instruction)
            .map_err(|error| format!("无法读取指令文件：{error}"))?;
        let updated = remove_pointer(&original, &paths);
        if updated.trim().is_empty() {
            fs::remove_file(&paths.instruction)
                .map_err(|error| format!("无法清理空指令文件：{error}"))?;
        } else if updated != original {
            fs::write(&paths.instruction, updated.as_bytes())
                .map_err(|error| format!("无法更新指令文件：{error}"))?;
        }
    }
    Ok(external_agent_statuses()
        .into_iter()
        .find(|status| status.agent_id == agent_id)
        .unwrap_or(ExternalAgentStatus {
            agent_id: agent_id.to_owned(),
            name: agent_name(agent_id).to_owned(),
            ready: true,
            installed: true,
            synced: false,
            instruction_path: Some(paths.instruction.display().to_string()),
            knowledge_path: Some(paths.knowledge.display().to_string()),
            error: None,
        }))
}

fn agent_paths(agent_id: &str) -> Result<AgentPaths, String> {
    let home = home_dir().ok_or_else(|| "无法确定用户主目录".to_owned())?;
    match agent_id {
        "workbuddy" => {
            let root = home.join(".workbuddy");
            let entries = fs::read_dir(&root)
                .map_err(|_| "未找到 WorkBuddy 用户目录，请先登录 WorkBuddy".to_owned())?;
            let mut candidates = entries
                .filter_map(Result::ok)
                .filter(|entry| {
                    entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false)
                        && entry.file_name().to_string_lossy().starts_with("user-")
                        && entry.file_name().to_string_lossy().ends_with("-personal")
                })
                .map(|entry| entry.path())
                .filter(|path| path.join("MEMORY.md").is_file())
                .collect::<Vec<_>>();
            candidates.sort_by_key(|path| {
                fs::metadata(path.join("MEMORY.md"))
                    .and_then(|meta| meta.modified())
                    .ok()
            });
            let folder = candidates
                .pop()
                .ok_or_else(|| "未找到 WorkBuddy MEMORY.md".to_owned())?;
            Ok(AgentPaths {
                instruction: folder.join("MEMORY.md"),
                knowledge: folder.join("NEXUS_KNOWLEDGE.md"),
                backup: folder.join("MEMORY.md.nexus-original.bak"),
                marker_start: "<!-- NEXUS_KNOWLEDGE_START -->",
                marker_end: "<!-- NEXUS_KNOWLEDGE_END -->",
                name: "WorkBuddy",
            })
        }
        "codex" => agent_dir_paths(
            "CODEX_HOME",
            home.join(".codex"),
            "AGENTS.md",
            "Codex",
            "<!-- NEXUS_CODEX_KNOWLEDGE_START -->",
            "<!-- NEXUS_CODEX_KNOWLEDGE_END -->",
        ),
        "deepseek" => agent_dir_paths(
            "DSH_HOME",
            home.join(".dsh"),
            "AGENTS.md",
            "DeepSeek Harness",
            "<!-- NEXUS_DSH_KNOWLEDGE_START -->",
            "<!-- NEXUS_DSH_KNOWLEDGE_END -->",
        ),
        _ => Err(format!("不支持的外部 Agent：{agent_id}")),
    }
}

fn agent_dir_paths(
    env_name: &str,
    default_folder: PathBuf,
    instruction_name: &str,
    name: &'static str,
    marker_start: &'static str,
    marker_end: &'static str,
) -> Result<AgentPaths, String> {
    let folder = env::var_os(env_name)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or(default_folder);
    if !folder.is_dir() {
        return Err(format!("未找到 {name} 配置目录：{}", folder.display()));
    }
    let instruction = folder.join(instruction_name);
    Ok(AgentPaths {
        knowledge: folder.join("NEXUS_KNOWLEDGE.md"),
        backup: folder.join(format!("{instruction_name}.nexus-original.bak")),
        instruction,
        marker_start,
        marker_end,
        name,
    })
}

fn home_dir() -> Option<PathBuf> {
    env::var_os("USERPROFILE")
        .or_else(|| env::var_os("HOME"))
        .map(PathBuf::from)
}

fn pointer_block(paths: &AgentPaths, markdown: &str) -> String {
    format!(
        "{}\n## 星际学伴全局知识库（{}）\n\n\
         - 完整知识文件：`{}`\n\
         - 每个新对话开始前先读取完整知识文件。\n\
         - 当前用户消息与较新资料优先。\n\
         - 知识字数：{}\n{}\n",
        paths.marker_start,
        paths.name,
        paths.knowledge.display(),
        markdown.chars().count(),
        paths.marker_end
    )
}

fn merge_pointer(original: &str, pointer: &str, paths: &AgentPaths) -> String {
    if let Some((start, end)) = marker_range(original, paths) {
        return format!("{}{}{}", &original[..start], pointer, &original[end..]);
    }
    if original.trim().is_empty() {
        pointer.to_owned()
    } else {
        format!("{pointer}\n\n{}", original.trim_start())
    }
}

fn remove_pointer(original: &str, paths: &AgentPaths) -> String {
    if let Some((start, end)) = marker_range(original, paths) {
        format!(
            "{}{}",
            original[..start].trim_end(),
            if original[end..].trim().is_empty() {
                "\n"
            } else {
                "\n\n"
            }
        ) + original[end..].trim_start()
    } else {
        original.to_owned()
    }
}

fn marker_range(original: &str, paths: &AgentPaths) -> Option<(usize, usize)> {
    let start = original.find(paths.marker_start)?;
    let end_start = original[start..].find(paths.marker_end)? + start;
    Some((start, end_start + paths.marker_end.len()))
}

fn external_knowledge_markdown(data: &StoreData) -> String {
    let knowledge = data
        .knowledge_points
        .iter()
        .map(knowledge_point_markdown)
        .collect::<Vec<_>>()
        .join("\n\n");
    let sources = data
        .sources
        .iter()
        .map(|source| {
            format!(
                "### {}\n\n来源：{}｜{}\n\n{}",
                source.title,
                source.platform,
                source.format,
                if source.content.trim().is_empty() {
                    &source.excerpt
                } else {
                    &source.content
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    format!(
        "# 星际学伴全局知识库\n\n## 知识点\n\n{}\n\n## 原始来源\n\n{}",
        if knowledge.is_empty() {
            "暂无知识点"
        } else {
            &knowledge
        },
        if sources.is_empty() {
            "暂无来源"
        } else {
            &sources
        }
    )
}

fn knowledge_point_markdown(kp: &KnowledgePointRecord) -> String {
    format!(
        "## {}\n\n- 类型：{}\n- 难度：{}\n- 标签：{}\n\n{}\n\n> {}\n",
        kp.canonical_name,
        kp.kp_type,
        kp.difficulty,
        kp.tags.join("、"),
        kp.definition,
        kp.quote
    )
}

fn sanitize_name(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') {
                '_'
            } else {
                ch
            }
        })
        .collect::<String>()
        .trim()
        .chars()
        .take(80)
        .collect()
}

fn agent_name(agent_id: &str) -> &'static str {
    match agent_id {
        "workbuddy" => "WorkBuddy",
        "codex" => "Codex",
        "deepseek" => "DeepSeek Harness",
        _ => "外部 Agent",
    }
}

fn unix_iso() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or_default();
    format!("{seconds}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::empty_data;

    #[test]
    fn exports_valid_empty_capsule() {
        let data = empty_data();
        let text = export_capsule(&data, None);
        let value: Value = serde_json::from_str(&text).expect("capsule json");
        assert_eq!(value["schema"], "nexus.knowledge-capsule.v1");
    }

    #[test]
    fn capsule_parser_rejects_unknown_schema() {
        let error = parse_capsule_file(br#"{"schema":"other","files":[]}"#, "x.json")
            .expect_err("must fail");
        assert!(error.contains("版本"));
    }

    #[test]
    fn capsule_imports_embedded_markdown_files() {
        let capsule = json!({
            "schema": "nexus.knowledge-capsule.v1",
            "files": [{
                "name": "测试知识.md",
                "content": "# 测试知识\n\n这是一段用于胶囊导入的正文。"
            }]
        });
        let previews = parse_capsule_file(
            serde_json::to_string(&capsule).expect("json").as_bytes(),
            "test.json",
        )
        .expect("capsule");
        assert_eq!(previews.len(), 1);
        assert!(previews[0].source_platform.contains("Nexus"));
        assert!(!previews[0].content.is_empty());
    }
}
