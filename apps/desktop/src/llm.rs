use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::model::LlmConfigRecord;
use crate::workbuddy;

const KEYRING_SERVICE: &str = "com.xjxb.stellar-companion";
const KEYRING_USER: &str = "llm-api-key";
const MAX_RESPONSE_CHARS: usize = 16_000;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LlmConfigPublic {
    pub base_url: String,
    pub model: String,
    pub configured: bool,
}

#[derive(Clone, Debug)]
pub struct ChatMessage {
    pub role: &'static str,
    pub content: String,
}

pub enum LlmBackend<'a> {
    OpenAi {
        config: &'a LlmConfigRecord,
        key: &'a str,
    },
    WorkBuddy {
        broker_url: &'a str,
        model: &'a str,
    },
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: "system",
            content: content.into(),
        }
    }

    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: "user",
            content: content.into(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct CompletionEnvelope {
    choices: Vec<CompletionChoice>,
}

#[derive(Debug, Deserialize)]
struct CompletionChoice {
    message: CompletionMessage,
}

#[derive(Debug, Deserialize)]
struct CompletionMessage {
    #[serde(default)]
    content: Value,
}

pub fn public_config(config: &LlmConfigRecord) -> LlmConfigPublic {
    let configured = api_key().ok().flatten().is_some();
    LlmConfigPublic {
        base_url: config.base_url.clone(),
        model: config.model.clone(),
        configured,
    }
}

pub fn save_api_key(value: &str) -> Result<(), String> {
    let value = value.trim();
    if value.len() < 8 {
        return Err("API Key 至少需要 8 个字符".to_owned());
    }
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    entry
        .set_password(value)
        .map_err(|error| format!("无法保存 API Key：{error}"))
}

pub fn api_key() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    match entry.get_password() {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value)),
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(format!("无法读取 API Key：{error}")),
    }
}

pub fn clear_api_key() -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!("无法删除 API Key：{error}")),
    }
}

pub async fn complete(
    config: &LlmConfigRecord,
    key: &str,
    messages: Vec<ChatMessage>,
    response_json: bool,
    max_tokens: u32,
    timeout_override: Option<Duration>,
) -> Result<String, String> {
    let base_url = normalized_chat_url(&config.base_url);
    let payload_messages = messages
        .iter()
        .map(|message| json!({"role": message.role, "content": message.content}))
        .collect::<Vec<_>>();
    let mut payload = json!({
        "model": config.model,
        "messages": payload_messages,
        "temperature": 0.2,
        "max_tokens": max_tokens,
        "stream": false
    });
    if response_json && let Some(object) = payload.as_object_mut() {
        object.insert("response_format".to_owned(), json!({"type": "json_object"}));
    }
    let client = Client::builder()
        .connect_timeout(Duration::from_secs(15))
        .timeout(timeout_override.unwrap_or(Duration::from_secs(180)))
        .build()
        .map_err(|error| format!("无法创建模型客户端：{error}"))?;
    let response = client
        .post(base_url)
        .bearer_auth(key)
        .json(&payload)
        .send()
        .await
        .map_err(|error| format!("模型网络请求失败：{error}"))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|error| format!("无法读取模型响应：{error}"))?;
    if !status.is_success() {
        return Err(format!(
            "模型服务返回 HTTP {}：{}",
            status.as_u16(),
            truncate(&body, 500)
        ));
    }
    let envelope: CompletionEnvelope =
        serde_json::from_str(&body).map_err(|error| format!("模型响应格式无效：{error}"))?;
    let choice = envelope
        .choices
        .into_iter()
        .next()
        .ok_or_else(|| "模型响应缺少 choices".to_owned())?;
    let content = match choice.message.content {
        Value::String(value) => value,
        Value::Array(parts) => parts
            .into_iter()
            .filter_map(|part| part.get("text").and_then(Value::as_str).map(str::to_owned))
            .collect::<Vec<_>>()
            .join(""),
        Value::Null => String::new(),
        other => other.to_string(),
    };
    let content = content.trim().to_owned();
    if content.is_empty() {
        return Err("模型未返回文本内容".to_owned());
    }
    Ok(truncate(&content, MAX_RESPONSE_CHARS))
}

/// Agent 单次模型调用的超时上限（秒）。
///
/// 必须严格小于 `AGENT_TIMEOUT_SECONDS`：状态机的截止时间只在轮与轮之间检查，
/// 单次调用一旦阻塞超过截止时间，`agent.timeout` 就永远不会触发。
pub const AGENT_MODEL_CALL_TIMEOUT_SECONDS: u64 = 150;

/// 单次模型调用（Agent 与非 Agent 路径共用）。
///
/// `timeout_override` 为 `None` 时沿用各通道的默认超时；Agent 路径传入
/// [`AGENT_MODEL_CALL_TIMEOUT_SECONDS`]，保证单次调用不会拖过 Agent 截止时间。
pub async fn complete_with_backend(
    backend: &LlmBackend<'_>,
    messages: Vec<ChatMessage>,
    response_json: bool,
    max_tokens: u32,
    timeout_override: Option<Duration>,
) -> Result<String, String> {
    match backend {
        LlmBackend::OpenAi { config, key } => {
            complete(
                config,
                key,
                messages,
                response_json,
                max_tokens,
                timeout_override,
            )
            .await
        }
        LlmBackend::WorkBuddy { broker_url, model } => {
            workbuddy::chat(
                broker_url,
                model,
                messages
                    .into_iter()
                    .map(|message| (message.role.to_owned(), message.content))
                    .collect(),
                max_tokens,
                timeout_override,
            )
            .await
        }
    }
}

pub async fn test_connection(config: &LlmConfigRecord, key: &str) -> Result<String, String> {
    complete(
        config,
        key,
        vec![
            ChatMessage::system("你是连接测试助手。只回复 OK。"),
            ChatMessage::user("请回复 OK"),
        ],
        false,
        16,
        None,
    )
    .await
}

fn normalized_chat_url(base_url: &str) -> String {
    let base = base_url.trim().trim_end_matches('/');
    if base.ends_with("/chat/completions") {
        base.to_owned()
    } else {
        format!("{base}/chat/completions")
    }
}

fn truncate(value: &str, max: usize) -> String {
    if value.chars().count() <= max {
        return value.to_owned();
    }
    let end = value
        .char_indices()
        .nth(max)
        .map(|(index, _)| index)
        .unwrap_or(value.len());
    format!("{}…", &value[..end])
}

#[cfg(test)]
mod tests {
    use super::{ChatMessage, LlmConfigRecord, complete, normalized_chat_url};

    #[test]
    fn normalizes_openai_compatible_base_urls() {
        assert_eq!(
            normalized_chat_url("https://api.deepseek.com/v1/"),
            "https://api.deepseek.com/v1/chat/completions"
        );
        assert_eq!(
            normalized_chat_url("https://example.com/v1/chat/completions"),
            "https://example.com/v1/chat/completions"
        );
    }

    #[test]
    #[ignore = "requires DEEPSEEK_API_KEY and network access"]
    fn live_deepseek_connection_smoke() {
        let key = std::env::var("DEEPSEEK_API_KEY").expect("DEEPSEEK_API_KEY");
        let config = LlmConfigRecord {
            base_url: "https://api.deepseek.com/v1".to_owned(),
            model: "deepseek-chat".to_owned(),
        };
        let result = tauri::async_runtime::block_on(complete(
            &config,
            &key,
            vec![
                ChatMessage::system("只回复 OK。"),
                ChatMessage::user("连接测试"),
            ],
            false,
            16,
            None,
        ))
        .expect("live model response");
        assert!(!result.trim().is_empty());
    }
}
