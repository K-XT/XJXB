use std::time::{Duration, Instant};

use qrcodegen::{QrCode, QrCodeEcc};
use reqwest::{Client, Method, StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;

use crate::model::WorkBuddyConfigRecord;

const KEYRING_SERVICE: &str = "com.xjxb.stellar-companion";
const KEYRING_USER: &str = "workbuddy-broker-session";
const DEFAULT_BROKER_URL: &str = "http://127.0.0.1:8788";

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyStatus {
    pub broker_url: String,
    pub model: String,
    pub connected: bool,
    pub balance_available: bool,
    pub message: String,
    pub capabilities: WorkBuddyCapabilities,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyCapabilities {
    pub chat: WorkBuddyCapability,
    pub material: WorkBuddyCapability,
    pub tasks: WorkBuddyCapability,
    pub credits: WorkBuddyCapability,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyCapability {
    pub status: String,
    pub available: bool,
    pub message: String,
    pub suggested_action: Option<String>,
}

impl WorkBuddyCapabilities {
    pub fn disconnected() -> Self {
        let unavailable = || WorkBuddyCapability {
            status: "requires_login".to_owned(),
            available: false,
            message: "登录 WorkBuddy 后可检查此能力".to_owned(),
            suggested_action: Some("login".to_owned()),
        };
        Self {
            chat: unavailable(),
            material: unavailable(),
            tasks: unavailable(),
            credits: WorkBuddyCapability {
                status: "limited".to_owned(),
                available: false,
                message: "公开 API 不提供实时积分余额".to_owned(),
                suggested_action: Some("open_workbuddy_account".to_owned()),
            },
        }
    }

    pub fn connected(
        chat_available: bool,
        material_available: bool,
        task_result: Result<(), String>,
    ) -> Self {
        let chat = capability_from_support(
            chat_available,
            "模型对话可用",
            "当前授权或服务端能力不支持模型对话",
        );
        let material = capability_from_support(
            material_available,
            "资料提取与分析可用",
            "当前授权或服务端能力不支持资料提取",
        );
        let tasks = match task_result {
            Ok(()) => WorkBuddyCapability {
                status: "available".to_owned(),
                available: true,
                message: "云端任务列表读取成功".to_owned(),
                suggested_action: None,
            },
            Err(error) => WorkBuddyCapability {
                status: "unavailable".to_owned(),
                available: false,
                message: error,
                suggested_action: Some("reauthorize".to_owned()),
            },
        };
        Self {
            chat,
            material,
            tasks,
            credits: WorkBuddyCapability {
                status: "limited".to_owned(),
                available: false,
                message: "公开 API 不提供余额或消费流水；可在官方账户核对，兑换请求仍可提交"
                    .to_owned(),
                suggested_action: Some("open_workbuddy_account".to_owned()),
            },
        }
    }

    pub fn compatible_api() -> Self {
        let available = || WorkBuddyCapability {
            status: "available".to_owned(),
            available: true,
            message: "兼容 API 通道可用".to_owned(),
            suggested_action: None,
        };
        Self {
            chat: available(),
            material: available(),
            tasks: WorkBuddyCapability {
                status: "requires_workbuddy".to_owned(),
                available: false,
                message: "云端任务仅在 WorkBuddy 通道提供".to_owned(),
                suggested_action: Some("login".to_owned()),
            },
            credits: WorkBuddyCapability {
                status: "requires_workbuddy".to_owned(),
                available: false,
                message: "积分与兑换仅在 WorkBuddy 通道提供".to_owned(),
                suggested_action: Some("login".to_owned()),
            },
        }
    }
}

fn capability_from_support(
    available: bool,
    available_message: &str,
    unavailable_message: &str,
) -> WorkBuddyCapability {
    WorkBuddyCapability {
        status: if available {
            "available"
        } else {
            "unavailable"
        }
        .to_owned(),
        available,
        message: if available {
            available_message.to_owned()
        } else {
            unavailable_message.to_owned()
        },
        suggested_action: (!available).then(|| "retry".to_owned()),
    }
}

#[derive(Clone, Debug)]
pub struct ActiveQrLogin {
    broker_url: String,
    pub login_id: String,
    poll_token: String,
    expires_at: Instant,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyQrStart {
    pub login_id: String,
    pub qr_url: String,
    pub expires_in: u64,
    pub poll_after_ms: u64,
    pub modules: Vec<Vec<bool>>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyQrStatus {
    pub status: String,
    pub message: String,
    pub retry_after_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<Value>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkBuddyModel {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub credit_multiplier: Option<f64>,
}

pub struct QrPollResult {
    pub status: WorkBuddyQrStatus,
    pub finished: bool,
}

#[derive(Debug, Deserialize)]
struct BrokerQrStart {
    login_id: String,
    poll_token: String,
    qr_url: String,
    expires_in: u64,
    poll_after_ms: u64,
}

#[derive(Clone, Debug, Deserialize)]
struct BrokerHealth {
    #[serde(default)]
    api_version: u32,
    #[serde(default)]
    capabilities: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BrokerRuntimeHealth {
    pub api_version: u32,
    pub capabilities: Vec<String>,
}

pub fn public_status(config: &WorkBuddyConfigRecord) -> WorkBuddyStatus {
    let broker_url =
        effective_broker_url(&config.broker_url).unwrap_or_else(|_| DEFAULT_BROKER_URL.to_owned());
    let session = broker_session();
    let connected = matches!(&session, Ok(Some(_)));
    let message = match session {
        Ok(Some(_)) => "WorkBuddy 账号已连接。公开 API 暂不提供实时积分余额查询。".to_owned(),
        Ok(None) => "点击登录后会自动连接账号服务并生成二维码。".to_owned(),
        Err(error) => error,
    };
    WorkBuddyStatus {
        broker_url,
        model: config.model.clone(),
        connected,
        balance_available: false,
        message,
        capabilities: WorkBuddyCapabilities::disconnected(),
    }
}

pub fn effective_broker_url(stored: &str) -> Result<String, String> {
    for key in ["XJXB_WORKBUDDY_BROKER_URL", "WORKBUDDY_BROKER_URL"] {
        if let Ok(value) = std::env::var(key)
            && !value.trim().is_empty()
        {
            return validate_broker_url(&value);
        }
    }
    let configured = stored.trim();
    if !configured.is_empty() && configured != "http://127.0.0.1:8787" {
        return validate_broker_url(configured);
    }
    validate_broker_url(option_env!("XJXB_WORKBUDDY_BROKER_URL").unwrap_or(DEFAULT_BROKER_URL))
}

pub fn validate_broker_url(value: &str) -> Result<String, String> {
    let url = Url::parse(value.trim()).map_err(|_| "Broker URL 无效".to_owned())?;
    if url.host_str().is_none() {
        return Err("Broker URL 缺少主机".to_owned());
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err("Broker URL 不能包含账号、密码、查询参数或片段".to_owned());
    }
    if url.scheme() == "https" {
        return Ok(url.as_str().trim_end_matches('/').to_owned());
    }
    if url.scheme() == "http" && url.host_str() == Some("127.0.0.1") {
        return Ok(url.as_str().trim_end_matches('/').to_owned());
    }
    Err("Broker URL 必须使用 HTTPS；开发环境仅允许 127.0.0.1 HTTP".to_owned())
}

pub async fn login(broker_url: &str) -> Result<Value, String> {
    let broker = validate_broker_url(broker_url)?;
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|error| format!("无法启动本地登录回调：{error}"))?;
    let address = listener
        .local_addr()
        .map_err(|error| format!("无法读取登录回调地址：{error}"))?;
    let callback = format!("http://127.0.0.1:{}/oauth/callback", address.port());
    let state = random_hex(24)?;
    let mut start = Url::parse(&format!("{broker}/oauth/start"))
        .map_err(|_| "Broker OAuth 地址无效".to_owned())?;
    start
        .query_pairs_mut()
        .append_pair("return_to", &callback)
        .append_pair("state", &state);
    open_browser(start.as_str())?;
    let (mut stream, _) = tokio::time::timeout(Duration::from_secs(180), listener.accept())
        .await
        .map_err(|_| "WorkBuddy 登录超时".to_owned())?
        .map_err(|error| format!("登录回调失败：{error}"))?;
    let mut buffer = [0u8; 16_384];
    let read = tokio::time::timeout(Duration::from_secs(10), stream.read(&mut buffer))
        .await
        .map_err(|_| "读取登录回调超时".to_owned())?
        .map_err(|error| format!("读取登录回调失败：{error}"))?;
    let request =
        std::str::from_utf8(&buffer[..read]).map_err(|_| "登录回调编码无效".to_owned())?;
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .ok_or_else(|| "登录回调请求无效".to_owned())?;
    let callback_url = Url::parse(&format!("http://127.0.0.1{}", target))
        .map_err(|_| "登录回调 URL 无效".to_owned())?;
    let values = callback_url
        .query_pairs()
        .into_owned()
        .collect::<std::collections::HashMap<_, _>>();
    if values.get("state") != Some(&state) {
        let _ = write_callback_page(&mut stream, false).await;
        return Err("登录回调 state 校验失败".to_owned());
    }
    let Some(session_id) = values
        .get("session_id")
        .filter(|value| value.len() >= 32)
        .cloned()
    else {
        write_callback_page(&mut stream, false).await?;
        return Err("Broker 未返回登录会话".to_owned());
    };
    write_callback_page(&mut stream, true).await?;
    save_broker_session(&session_id)?;
    profile(broker_url).await
}

pub async fn begin_qr_login(broker_url: &str) -> Result<(WorkBuddyQrStart, ActiveQrLogin), String> {
    let broker = validate_broker_url(broker_url)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|error| format!("创建 Broker 客户端失败：{error}"))?;
    let response = client
        .post(format!("{broker}/api/qr/start"))
        .send()
        .await
        .map_err(|error| format!("无法创建扫码登录：{error}"))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| format!("读取扫码登录响应失败：{error}"))?;
    if !status.is_success() {
        return Err(format!(
            "Broker 无法生成登录二维码（HTTP {}）：{}",
            status.as_u16(),
            truncate(&text, 300)
        ));
    }
    let start: BrokerQrStart =
        serde_json::from_str(&text).map_err(|error| format!("扫码登录响应格式无效：{error}"))?;
    if !valid_hex(&start.login_id, 32)
        || !valid_hex(&start.poll_token, 64)
        || start.poll_after_ms == 0
    {
        return Err("Broker 返回的扫码登录信息无效".to_owned());
    }
    let qr_url = Url::parse(&start.qr_url).map_err(|_| "扫码登录地址无效".to_owned())?;
    if qr_url.scheme() != "https"
        || qr_url.host_str().is_none()
        || !qr_url.username().is_empty()
        || qr_url.password().is_some()
        || qr_url.fragment().is_some()
    {
        return Err("扫码登录地址必须是手机可访问的 HTTPS 地址".to_owned());
    }
    let code = QrCode::encode_text(&start.qr_url, QrCodeEcc::Low)
        .map_err(|error| format!("生成登录二维码失败：{error}"))?;
    let modules = (0..code.size())
        .map(|y| (0..code.size()).map(|x| code.get_module(x, y)).collect())
        .collect();
    let expires_in = start.expires_in.clamp(60, 600);
    let active = ActiveQrLogin {
        broker_url: broker,
        login_id: start.login_id.clone(),
        poll_token: start.poll_token,
        expires_at: Instant::now() + Duration::from_secs(expires_in),
    };
    Ok((
        WorkBuddyQrStart {
            login_id: start.login_id,
            qr_url: start.qr_url,
            expires_in,
            poll_after_ms: start.poll_after_ms.clamp(750, 5000),
            modules,
        },
        active,
    ))
}

pub async fn ensure_broker_running(
    broker_url: &str,
) -> Result<Option<std::process::Child>, String> {
    let broker = validate_broker_url(broker_url)?;
    let parsed = Url::parse(&broker).map_err(|_| "Broker URL 无效".to_owned())?;
    let client = Client::builder()
        .timeout(Duration::from_millis(900))
        .build()
        .map_err(|error| format!("创建 Broker 健康检查客户端失败：{error}"))?;
    if let Some(health) = broker_health(&client, &broker).await {
        if broker_supports_chat(&health) {
            return Ok(None);
        }
        return Err("检测到旧版 WorkBuddy Broker，请结束后台旧进程后重新启动客户端".to_owned());
    }
    if parsed.host_str() != Some("127.0.0.1") {
        return Err("WorkBuddy 后台服务暂时不可用，请稍后重试".to_owned());
    }
    let executable = broker_executable_path()
        .ok_or_else(|| "未找到 WorkBuddy 后台服务组件，请重新安装测试软件".to_owned())?;
    #[cfg(target_os = "windows")]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new(&executable);
        command.creation_flags(0x0800_0000);
        command
    };
    #[cfg(not(target_os = "windows"))]
    let mut command = std::process::Command::new(&executable);
    if let Some(port) = parsed.port() {
        command.env("WORKBUDDY_BROKER_PORT", port.to_string());
    }
    let mut child = command
        .spawn()
        .map_err(|error| format!("无法启动 WorkBuddy 后台服务：{error}"))?;
    for _ in 0..12 {
        tokio::time::sleep(Duration::from_millis(300)).await;
        if let Some(health) = broker_health(&client, &broker).await {
            if broker_supports_chat(&health) {
                return Ok(Some(child));
            }
            let _ = child.kill();
            return Err("WorkBuddy Broker 版本过旧，无法使用对话框模型".to_owned());
        }
        if child
            .try_wait()
            .map_err(|error| format!("无法读取 WorkBuddy 后台服务状态：{error}"))?
            .is_some()
        {
            return Err(
                "WorkBuddy 后台服务启动失败，请检查开放平台应用凭据和 HTTPS 回调配置".to_owned(),
            );
        }
    }
    let _ = child.kill();
    Err("WorkBuddy 后台服务启动超时".to_owned())
}

pub async fn probe_broker(broker_url: &str) -> Result<BrokerRuntimeHealth, String> {
    let broker = validate_broker_url(broker_url)?;
    let client = Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .map_err(|error| format!("创建 Broker 健康检查客户端失败：{error}"))?;
    let health = broker_health(&client, &broker)
        .await
        .ok_or_else(|| "WorkBuddy 后台服务未响应".to_owned())?;
    Ok(BrokerRuntimeHealth {
        api_version: health.api_version,
        capabilities: health.capabilities,
    })
}

async fn broker_health(client: &Client, broker: &str) -> Option<BrokerHealth> {
    let response = client.get(format!("{broker}/health")).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    response.json().await.ok()
}

fn broker_supports_chat(health: &BrokerHealth) -> bool {
    health.api_version >= 3
        && health.capabilities.iter().any(|value| value == "chat")
        && health
            .capabilities
            .iter()
            .any(|value| value == "persistent-sessions")
}

fn broker_executable_path() -> Option<std::path::PathBuf> {
    let directory = std::env::current_exe().ok()?.parent()?.to_path_buf();
    [
        directory.join("workbuddy-broker.exe"),
        directory
            .join("WorkBuddy服务端")
            .join("workbuddy-broker.exe"),
        directory.join("resources").join("workbuddy-broker.exe"),
    ]
    .into_iter()
    .find(|path| path.is_file())
}

pub async fn poll_qr_login(login: &ActiveQrLogin) -> Result<QrPollResult, String> {
    if Instant::now() >= login.expires_at {
        return Ok(QrPollResult {
            status: WorkBuddyQrStatus {
                status: "expired".to_owned(),
                message: "二维码已过期，请重新生成".to_owned(),
                retry_after_ms: 0,
                profile: None,
            },
            finished: true,
        });
    }
    let client = Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|error| format!("创建 Broker 客户端失败：{error}"))?;
    let response = client
        .get(format!(
            "{}/api/qr/status/{}",
            login.broker_url, login.login_id
        ))
        .bearer_auth(&login.poll_token)
        .send()
        .await
        .map_err(|error| format!("查询扫码登录状态失败：{error}"))?;
    let http_status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| format!("读取扫码登录状态失败：{error}"))?;
    if http_status == StatusCode::UNAUTHORIZED {
        return Ok(QrPollResult {
            status: WorkBuddyQrStatus {
                status: "failed".to_owned(),
                message: "扫码登录会话已失效，请重新生成".to_owned(),
                retry_after_ms: 0,
                profile: None,
            },
            finished: true,
        });
    }
    if !http_status.is_success() && http_status != StatusCode::GONE {
        return Err(format!(
            "Broker 查询扫码状态失败（HTTP {}）：{}",
            http_status.as_u16(),
            truncate(&text, 300)
        ));
    }
    let value: Value =
        serde_json::from_str(&text).map_err(|error| format!("扫码登录状态格式无效：{error}"))?;
    let status = value
        .get("status")
        .and_then(Value::as_str)
        .unwrap_or("failed");
    let message = value
        .get("message")
        .and_then(Value::as_str)
        .unwrap_or("扫码登录状态未知")
        .to_owned();
    let retry_after_ms = value
        .get("retry_after_ms")
        .and_then(Value::as_u64)
        .unwrap_or(1500);
    if status == "ready" {
        let session_id = value
            .get("session_id")
            .and_then(Value::as_str)
            .filter(|value| value.len() >= 32)
            .ok_or_else(|| "Broker 未返回有效登录会话".to_owned())?;
        save_broker_session(session_id)?;
        let (profile, message) = match profile(&login.broker_url).await {
            Ok(profile) => (Some(profile), "手机扫码登录成功".to_owned()),
            Err(error) => (
                None,
                format!("授权已完成，但 WorkBuddy 账号验证失败：{error}"),
            ),
        };
        return Ok(QrPollResult {
            status: WorkBuddyQrStatus {
                status: "ready".to_owned(),
                message,
                retry_after_ms: 0,
                profile,
            },
            finished: true,
        });
    }
    let finished = !matches!(status, "pending");
    Ok(QrPollResult {
        status: WorkBuddyQrStatus {
            status: status.to_owned(),
            message,
            retry_after_ms,
            profile: None,
        },
        finished,
    })
}

pub async fn cancel_qr_login(login: &ActiveQrLogin) -> Result<(), String> {
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|error| format!("创建 Broker 客户端失败：{error}"))?;
    let response = client
        .post(format!(
            "{}/api/qr/cancel/{}",
            login.broker_url, login.login_id
        ))
        .bearer_auth(&login.poll_token)
        .send()
        .await
        .map_err(|error| format!("取消扫码登录失败：{error}"))?;
    if response.status().is_success() || response.status() == StatusCode::NOT_FOUND {
        return Ok(());
    }
    Err(format!(
        "Broker 取消失败（HTTP {}）",
        response.status().as_u16()
    ))
}

pub async fn logout(broker_url: &str) -> Result<(), String> {
    let broker = validate_broker_url(broker_url)?;
    let Some(session_id) = broker_session()? else {
        return Ok(());
    };
    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|error| format!("创建 Broker 客户端失败：{error}"))?;
    let response = client
        .delete(format!("{broker}/api/session"))
        .bearer_auth(session_id)
        .send()
        .await
        .map_err(|error| format!("无法通知 Broker 退出登录：{error}"))?;
    if response.status().is_success()
        || response.status() == StatusCode::UNAUTHORIZED
        || response.status() == StatusCode::NOT_FOUND
    {
        return Ok(());
    }
    Err(format!(
        "Broker 退出登录失败（HTTP {}）",
        response.status().as_u16()
    ))
}

async fn write_callback_page(
    stream: &mut tokio::net::TcpStream,
    success: bool,
) -> Result<(), String> {
    let body = if success {
        "<h2>WorkBuddy 登录完成</h2><p>可以关闭本页面并返回星际学伴。</p>"
    } else {
        "<h2>WorkBuddy 登录失败</h2><p>请返回星际学伴重新尝试。</p>"
    };
    let status = if success { "200 OK" } else { "400 Bad Request" };
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    stream
        .write_all(response.as_bytes())
        .await
        .map_err(|error| format!("写入登录回调页面失败：{error}"))
}

pub fn broker_session() -> Result<Option<String>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    match entry.get_password() {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value)),
        Ok(_) | Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(format!("无法读取 WorkBuddy 登录会话：{error}")),
    }
}

pub fn save_broker_session(value: &str) -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    entry
        .set_password(value)
        .map_err(|error| format!("无法保存 WorkBuddy 登录会话：{error}"))
}

pub fn clear_broker_session() -> Result<(), String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("无法打开系统凭据库：{error}"))?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(format!("无法删除 WorkBuddy 登录会话：{error}")),
    }
}

pub async fn profile(broker_url: &str) -> Result<Value, String> {
    request(broker_url, Method::GET, "/api/profile", None).await
}

pub async fn models(broker_url: &str) -> Result<Vec<WorkBuddyModel>, String> {
    let value = request(broker_url, Method::GET, "/api/models", None).await?;
    let models = value
        .get("models")
        .cloned()
        .ok_or_else(|| "WorkBuddy 模型目录缺少 models 字段".to_owned())?;
    serde_json::from_value(models).map_err(|error| format!("WorkBuddy 模型目录格式无效：{error}"))
}

pub async fn analyze_material(
    broker_url: &str,
    model: &str,
    title: &str,
    content: &str,
    instruction: Option<&str>,
) -> Result<Value, String> {
    request_with_timeout(
        broker_url,
        Method::POST,
        "/api/analyze",
        Some(json!({
            "model": model,
            "title": title,
            "content": content,
            "instruction": instruction
        })),
        Duration::from_secs(300),
    )
    .await
}

pub async fn extract_knowledge(
    broker_url: &str,
    model: &str,
    title: &str,
    content: &str,
) -> Result<Value, String> {
    request_with_timeout(
        broker_url,
        Method::POST,
        "/api/knowledge-points",
        Some(json!({
            "model": model,
            "title": title,
            "content": content
        })),
        Duration::from_secs(300),
    )
    .await
}

/// 经 Broker 调用 WorkBuddy 对话模型。
///
/// `timeout_override` 为 `None` 时使用 300 秒默认值；Agent 路径传入更短的上限，
/// 保证单次调用不会拖过 Agent 状态机的截止时间。
pub async fn chat(
    broker_url: &str,
    model: &str,
    messages: Vec<(String, String)>,
    max_tokens: u32,
    timeout_override: Option<Duration>,
) -> Result<String, String> {
    let value = request_with_timeout(
        broker_url,
        Method::POST,
        "/api/chat",
        Some(json!({
            "model": model,
            "messages": messages
                .into_iter()
                .map(|(role, content)| json!({"role": role, "content": content}))
                .collect::<Vec<_>>(),
            "max_tokens": max_tokens
        })),
        timeout_override.unwrap_or(Duration::from_secs(300)),
    )
    .await?;
    value
        .get("text")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|text| !text.trim().is_empty())
        .ok_or_else(|| "WorkBuddy 未返回对话内容".to_owned())
}

pub async fn create_task(
    broker_url: &str,
    prompt: &str,
    name: Option<&str>,
) -> Result<Value, String> {
    if prompt.trim().is_empty() {
        return Err("WorkBuddy 任务指令不能为空".to_owned());
    }
    request(
        broker_url,
        Method::POST,
        "/api/tasks",
        Some(json!({ "prompt": prompt.trim(), "name": name })),
    )
    .await
}

pub async fn list_tasks(broker_url: &str, page: u32, size: u32) -> Result<Value, String> {
    request(
        broker_url,
        Method::GET,
        &format!(
            "/api/tasks?page={}&size={}",
            page.max(1),
            size.clamp(1, 100)
        ),
        None,
    )
    .await
}

pub async fn get_task(broker_url: &str, task_id: &str) -> Result<Value, String> {
    if task_id.is_empty() || !task_id.chars().all(|character| character.is_ascii_digit()) {
        return Err("WorkBuddy task_id 无效".to_owned());
    }
    request(
        broker_url,
        Method::GET,
        &format!("/api/tasks/{task_id}"),
        None,
    )
    .await
}

pub async fn redeem(broker_url: &str, code: &str, request_id: &str) -> Result<Value, String> {
    if code.trim().is_empty() {
        return Err("兑换码不能为空".to_owned());
    }
    request(
        broker_url,
        Method::POST,
        "/api/redemptions",
        Some(json!({ "code": code.trim(), "request_id": request_id })),
    )
    .await
}

async fn request(
    broker_url: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> Result<Value, String> {
    request_with_timeout(broker_url, method, path, body, Duration::from_secs(30)).await
}

async fn request_with_timeout(
    broker_url: &str,
    method: Method,
    path: &str,
    body: Option<Value>,
    timeout: Duration,
) -> Result<Value, String> {
    let broker = validate_broker_url(broker_url)?;
    let session_id = broker_session()?.ok_or_else(|| "尚未连接 WorkBuddy 账号".to_owned())?;
    let client = Client::builder()
        .timeout(timeout)
        .build()
        .map_err(|error| format!("创建 Broker 客户端失败：{error}"))?;
    let mut request = client
        .request(method, format!("{broker}{path}"))
        .bearer_auth(session_id);
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.map_err(|error| {
        if error.is_timeout() {
            format!("Broker 请求超时（{} 秒）", timeout.as_secs())
        } else {
            format!("Broker 请求失败：{error}")
        }
    })?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| format!("读取 Broker 响应失败：{error}"))?;
    if status == StatusCode::UNAUTHORIZED {
        clear_broker_session()?;
        return Err("WorkBuddy 登录已失效，请重新连接账号".to_owned());
    }
    if !status.is_success() {
        return Err(classify_broker_error(status));
    }
    let value =
        serde_json::from_str(&text).map_err(|error| format!("WorkBuddy 响应格式无效：{error}"))?;
    Ok(sanitize_response(value))
}

fn classify_broker_error(status: StatusCode) -> String {
    match status {
        StatusCode::FORBIDDEN => {
            "WorkBuddy 当前授权缺少此操作的权限，请重新授权或联系账号管理员".to_owned()
        }
        StatusCode::NOT_FOUND => "WorkBuddy 当前服务不提供此能力，请更新后台服务后重试".to_owned(),
        StatusCode::CONFLICT => "WorkBuddy 数据状态冲突，请刷新后重试".to_owned(),
        StatusCode::TOO_MANY_REQUESTS => "WorkBuddy 请求过于频繁，请稍后重试".to_owned(),
        StatusCode::NOT_IMPLEMENTED => {
            "当前 WorkBuddy 插件权限不支持此能力，请重新授权或联系账号管理员".to_owned()
        }
        StatusCode::BAD_GATEWAY | StatusCode::SERVICE_UNAVAILABLE | StatusCode::GATEWAY_TIMEOUT => {
            "WorkBuddy 服务暂时不可用，请稍后重试".to_owned()
        }
        status if status.is_client_error() => {
            "WorkBuddy 请求参数或账号状态不受支持，请检查当前账号后重试".to_owned()
        }
        _ => "WorkBuddy 服务响应失败，请稍后重试".to_owned(),
    }
}

fn open_browser(url: &str) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut command = {
        use std::os::windows::process::CommandExt;
        let mut command = std::process::Command::new("explorer.exe");
        command.creation_flags(0x0800_0000);
        command
    };
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(all(unix, not(target_os = "macos")))]
    let mut command = std::process::Command::new("xdg-open");
    command
        .arg(url)
        .spawn()
        .map_err(|error| format!("无法打开 WorkBuddy 登录页面：{error}"))?;
    Ok(())
}

fn random_hex(bytes: usize) -> Result<String, String> {
    let mut buffer = vec![0u8; bytes];
    getrandom::fill(&mut buffer).map_err(|error| format!("无法生成登录状态：{error}"))?;
    Ok(buffer.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}

fn valid_hex(value: &str, length: usize) -> bool {
    value.len() == length && value.chars().all(|character| character.is_ascii_hexdigit())
}

fn sanitize_response(value: Value) -> Value {
    match value {
        Value::Object(mut object) => {
            object.retain(|key, _| {
                !matches!(
                    key.to_ascii_lowercase().as_str(),
                    "token" | "access_token" | "refresh_token" | "client_secret" | "authorization"
                )
            });
            Value::Object(
                object
                    .into_iter()
                    .map(|(key, value)| (key, sanitize_response(value)))
                    .collect(),
            )
        }
        Value::Array(values) => Value::Array(values.into_iter().map(sanitize_response).collect()),
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broker_url_requires_tls_except_loopback() {
        assert!(validate_broker_url("https://broker.example.com").is_ok());
        assert!(validate_broker_url("http://127.0.0.1:8787").is_ok());
        assert!(validate_broker_url("http://broker.example.com").is_err());
        assert!(validate_broker_url("ftp://broker.example.com").is_err());
        assert!(validate_broker_url("https://user@broker.example.com").is_err());
        assert!(validate_broker_url("https://broker.example.com?debug=1").is_err());
    }

    #[test]
    fn task_id_is_numeric() {
        assert!("123456".chars().all(|value| value.is_ascii_digit()));
        assert!(!"12x456".chars().all(|value| value.is_ascii_digit()));
    }

    #[test]
    fn qr_login_identifiers_require_fixed_hex_lengths() {
        assert!(valid_hex(&"a".repeat(32), 32));
        assert!(valid_hex(&"b".repeat(64), 64));
        assert!(!valid_hex("not-hex", 7));
        assert!(!valid_hex(&"a".repeat(31), 32));
    }

    #[test]
    fn broker_health_requires_persistent_sessions() {
        let transient = BrokerHealth {
            api_version: 2,
            capabilities: vec!["chat".to_owned()],
        };
        assert!(!broker_supports_chat(&transient));
        let persistent = BrokerHealth {
            api_version: 3,
            capabilities: vec!["chat".to_owned(), "persistent-sessions".to_owned()],
        };
        assert!(broker_supports_chat(&persistent));
    }

    #[test]
    fn sensitive_response_fields_are_removed_recursively() {
        let value = json!({
            "task_id": "42",
            "token": "temporary-task-token",
            "nested": {
                "access_token": "secret",
                "safe": "visible"
            },
            "items": [{ "refresh_token": "secret", "status": "working" }]
        });
        let sanitized = sanitize_response(value);
        assert!(sanitized.get("token").is_none());
        assert!(sanitized["nested"].get("access_token").is_none());
        assert!(sanitized["items"][0].get("refresh_token").is_none());
        assert_eq!(sanitized["nested"]["safe"], "visible");
        assert_eq!(sanitized["items"][0]["status"], "working");
    }

    #[test]
    fn unsupported_capability_error_is_user_facing_without_raw_json() {
        let message = classify_broker_error(StatusCode::NOT_IMPLEMENTED);
        assert!(message.contains("插件权限不支持"));
        assert!(!message.contains("HTTP"));
        assert!(!message.contains('{'));
        assert!(!message.contains('}'));
    }

    #[test]
    fn capability_matrix_separates_chat_material_tasks_and_credits() {
        let capabilities =
            WorkBuddyCapabilities::connected(true, true, Err("云端任务权限不足".to_owned()));
        assert!(capabilities.chat.available);
        assert!(capabilities.material.available);
        assert!(!capabilities.tasks.available);
        assert_eq!(capabilities.tasks.message, "云端任务权限不足");
        assert_eq!(capabilities.credits.status, "limited");
        assert!(!capabilities.credits.available);
    }
}
