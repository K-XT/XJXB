//! 职责：提供模型网关 trait 与云桥实现，负责能力路由、流式聚合与错误码映射。
//! 组件：A3 模型网关。
//! 本 crate 不做：不构造 prompt、不直接访问网络、不写业务库。

use std::collections::{BTreeMap, VecDeque};
use std::fmt;

/// 网关契约版本。
pub const GATEWAY_CONTRACT_VERSION: u32 = 1;
/// 普通调用的默认空闲超时。
pub const DEFAULT_IDLE_TIMEOUT_MS: u64 = 60_000;
/// 单次流式调用的默认总时限。
pub const DEFAULT_CALL_TIMEOUT_MS: u64 = 300_000;

/// 模型能力快照。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelInfo {
    /// 模型标识。
    pub id: String,
    /// 是否支持工具调用。
    pub supports_tool_call: bool,
    /// 是否支持 JSON 对象输出。
    pub supports_json_object: bool,
    /// 最大输入 token。
    pub max_input_tokens: u32,
    /// 最大输出 token。
    pub max_output_tokens: u32,
}

/// 模型选择条件。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModelRequirements {
    /// 必须支持工具调用。
    pub tool_call: bool,
    /// 必须支持 JSON 对象输出。
    pub json_object: bool,
    /// 至少需要的输入窗口。
    pub min_input_tokens: u32,
}

impl Default for ModelRequirements {
    fn default() -> Self {
        Self {
            tool_call: false,
            json_object: false,
            min_input_tokens: 1,
        }
    }
}

/// 从能力表中选择首个满足条件的模型。
pub fn select_model(
    models: &[ModelInfo],
    requirements: ModelRequirements,
) -> Result<&ModelInfo, GatewayError> {
    models
        .iter()
        .find(|model| {
            (!requirements.tool_call || model.supports_tool_call)
                && (!requirements.json_object || model.supports_json_object)
                && model.max_input_tokens >= requirements.min_input_tokens
        })
        .ok_or_else(|| GatewayError::Upstream {
            cloud_code: "model_no_capable_candidate".to_owned(),
            request_id: None,
        })
}

/// 聊天角色。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatRole {
    /// 系统消息。
    System,
    /// 用户消息。
    User,
    /// 助手消息。
    Assistant,
    /// 工具结果。
    Tool,
}

/// 单条聊天消息。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatMessage {
    /// 角色。
    pub role: ChatRole,
    /// 文本内容。
    pub content: String,
    /// 工具调用 ID，仅 `Tool` 消息使用。
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    /// 构造普通文本消息。
    pub fn text(role: ChatRole, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            tool_call_id: None,
        }
    }
}

/// 工具 schema；参数 JSON 由工具层提供，网关不解释业务字段。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolDefinition {
    /// 工具名。
    pub name: String,
    /// 描述。
    pub description: String,
    /// JSON Schema 文本。
    pub parameters_json: String,
}

/// 输出格式要求。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseFormat {
    /// 普通文本。
    Text,
    /// JSON 对象。
    JsonObject,
}

/// 模型请求。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatRequest {
    /// 模型标识。
    pub model: String,
    /// 消息历史。
    pub messages: Vec<ChatMessage>,
    /// 可用工具。
    pub tools: Vec<ToolDefinition>,
    /// 输出格式。
    pub response_format: ResponseFormat,
    /// 输出 token 上限。
    pub max_output_tokens: u32,
    /// 请求流式返回。
    pub stream: bool,
}

/// 完成原因。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FinishReason {
    /// 正常结束。
    Stop,
    /// 请求工具调用。
    ToolCalls,
    /// 输出长度耗尽。
    Length,
    /// 内容过滤。
    ContentFilter,
    /// 其他原因。
    Other,
}

/// 聚合后的工具调用。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolCall {
    /// 调用 ID。
    pub id: String,
    /// 工具名。
    pub name: String,
    /// 完整参数 JSON。
    pub arguments_json: String,
}

/// 聚合后的聊天结果。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatResult {
    /// 文本输出。
    pub text: String,
    /// 工具调用，按增量索引排序。
    pub tool_calls: Vec<ToolCall>,
    /// 完成原因；流缺失结束事件时为 `None`。
    pub finish_reason: Option<FinishReason>,
    /// 云请求关联 ID。
    pub request_id: Option<String>,
    /// 本次调用消耗积分。
    pub credit: Option<u64>,
}

/// 流式增量。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamEvent {
    /// 文本增量。
    TextDelta {
        /// 增量文本。
        delta: String,
        /// 云请求关联 ID。
        request_id: Option<String>,
    },
    /// 工具调用参数增量。
    ToolCallDelta {
        /// 工具调用分片索引。
        index: u32,
        /// 调用 ID，可仅首片出现。
        id: Option<String>,
        /// 工具名，可仅首片出现。
        name: Option<String>,
        /// 参数 JSON 增量。
        arguments_delta: String,
    },
    /// 流结束。
    Done {
        /// 完成原因。
        finish_reason: FinishReason,
        /// 云请求关联 ID。
        request_id: Option<String>,
        /// 本次积分。
        credit: Option<u64>,
    },
}

/// 流式事件聚合器。
#[derive(Debug, Default)]
pub struct StreamAccumulator {
    text: String,
    tools: BTreeMap<u32, ToolCall>,
    finish_reason: Option<FinishReason>,
    request_id: Option<String>,
    credit: Option<u64>,
}

impl StreamAccumulator {
    /// 新建空聚合器。
    pub fn new() -> Self {
        Self::default()
    }

    /// 消费一个事件。
    pub fn push(&mut self, event: StreamEvent) {
        match event {
            StreamEvent::TextDelta { delta, request_id } => {
                self.text.push_str(&delta);
                if request_id.is_some() {
                    self.request_id = request_id;
                }
            }
            StreamEvent::ToolCallDelta {
                index,
                id,
                name,
                arguments_delta,
            } => {
                let call = self.tools.entry(index).or_insert_with(|| ToolCall {
                    id: String::new(),
                    name: String::new(),
                    arguments_json: String::new(),
                });
                if let Some(id) = id {
                    call.id.push_str(&id);
                }
                if let Some(name) = name {
                    call.name.push_str(&name);
                }
                call.arguments_json.push_str(&arguments_delta);
            }
            StreamEvent::Done {
                finish_reason,
                request_id,
                credit,
            } => {
                self.finish_reason = Some(finish_reason);
                self.request_id = request_id.or(self.request_id.take());
                self.credit = credit.or(self.credit);
            }
        }
    }

    /// 结束聚合并返回结果。
    pub fn finish(self) -> ChatResult {
        ChatResult {
            text: self.text,
            tool_calls: self.tools.into_values().collect(),
            finish_reason: self.finish_reason,
            request_id: self.request_id,
            credit: self.credit,
        }
    }
}

/// 网关错误。
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum GatewayError {
    /// 请求参数不合法。
    BadRequest {
        /// 云错误码。
        cloud_code: String,
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 桥接被拒绝或会话不可用。
    BridgeDenied {
        /// 云错误码。
        cloud_code: String,
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 配额耗尽。
    QuotaExhausted {
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 限流；仅在云端给出等待时间时允许重试。
    RateLimited {
        /// 请求关联 ID。
        request_id: Option<String>,
        /// 云建议等待时间。
        retry_after_ms: Option<u64>,
    },
    /// 上游模型或网关失败。
    Upstream {
        /// 云错误码。
        cloud_code: String,
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 云端内部错误。
    Internal {
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 桥接不可用。
    BridgeUnavailable,
    /// 调用超时。
    Timeout {
        /// 超时阶段。
        phase: TimeoutPhase,
        /// 请求关联 ID。
        request_id: Option<String>,
    },
    /// 调用方取消。
    Cancelled,
}

/// 超时阶段。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeoutPhase {
    /// 建立桥接。
    Connect,
    /// 等待首个增量。
    FirstByte,
    /// 流式空闲。
    Idle,
    /// 总调用时限。
    Total,
}

impl GatewayError {
    /// 稳定错误码。
    pub fn code(&self) -> &'static str {
        match self {
            GatewayError::BadRequest { .. } => "gateway.bad_request",
            GatewayError::BridgeDenied { .. } => "gateway.bridge_denied",
            GatewayError::QuotaExhausted { .. } => "gateway.quota_exhausted",
            GatewayError::RateLimited { .. } => "gateway.rate_limited",
            GatewayError::Upstream { .. } => "gateway.upstream",
            GatewayError::Internal { .. } => "gateway.internal",
            GatewayError::BridgeUnavailable => "gateway.bridge_unavailable",
            GatewayError::Timeout { .. } => "gateway.timeout",
            GatewayError::Cancelled => "gateway.cancelled",
        }
    }

    /// 请求关联 ID。
    pub fn request_id(&self) -> Option<&str> {
        match self {
            GatewayError::BadRequest { request_id, .. }
            | GatewayError::BridgeDenied { request_id, .. }
            | GatewayError::QuotaExhausted { request_id }
            | GatewayError::RateLimited { request_id, .. }
            | GatewayError::Upstream { request_id, .. }
            | GatewayError::Internal { request_id }
            | GatewayError::Timeout { request_id, .. } => request_id.as_deref(),
            GatewayError::BridgeUnavailable | GatewayError::Cancelled => None,
        }
    }

    /// 是否应进入只读模式。
    pub fn requires_read_only(&self) -> bool {
        matches!(
            self,
            GatewayError::QuotaExhausted { .. }
                | GatewayError::BridgeDenied { .. }
                | GatewayError::BridgeUnavailable
        )
    }
}

impl fmt::Display for GatewayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.code())?;
        if let Some(request_id) = self.request_id() {
            write!(formatter, " (request_id={request_id})")?;
        }
        Ok(())
    }
}

impl std::error::Error for GatewayError {}

/// 将云错误码前缀映射为稳定网关错误。
pub fn map_cloud_error(
    cloud_code: &str,
    request_id: Option<String>,
    retry_after_ms: Option<u64>,
) -> GatewayError {
    if cloud_code.starts_with("request_") {
        GatewayError::BadRequest {
            cloud_code: cloud_code.to_owned(),
            request_id,
        }
    } else if cloud_code.starts_with("auth_") {
        GatewayError::BridgeDenied {
            cloud_code: cloud_code.to_owned(),
            request_id,
        }
    } else if cloud_code.starts_with("quota_") {
        if retry_after_ms.is_some() {
            GatewayError::RateLimited {
                request_id,
                retry_after_ms,
            }
        } else {
            GatewayError::QuotaExhausted { request_id }
        }
    } else if cloud_code.starts_with("gateway_") || cloud_code.starts_with("model_") {
        GatewayError::Upstream {
            cloud_code: cloud_code.to_owned(),
            request_id,
        }
    } else {
        GatewayError::Internal { request_id }
    }
}

/// 一次重试决策。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RetryDecision {
    /// 不重试。
    Stop,
    /// 等待指定毫秒后重试。
    After {
        /// 下一次尝试序号（1 基）。
        attempt: u8,
        /// 等待时间。
        delay_ms: u64,
    },
}

/// 网关重试策略；只返回决策，不执行 sleep。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetryPolicy {
    /// 上游错误最大重试次数。
    pub max_retries: u8,
    /// 指数退避基数。
    pub base_delay_ms: u64,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 2,
            base_delay_ms: 250,
        }
    }
}

impl RetryPolicy {
    /// 根据错误和已尝试次数给出决策。
    pub fn decide(&self, error: &GatewayError, attempted_retries: u8) -> RetryDecision {
        match error {
            GatewayError::Upstream { .. } if attempted_retries < self.max_retries => {
                let shift = u32::from(attempted_retries).min(8);
                RetryDecision::After {
                    attempt: attempted_retries.saturating_add(1),
                    delay_ms: self.base_delay_ms.saturating_mul(1_u64 << shift),
                }
            }
            GatewayError::RateLimited {
                retry_after_ms: Some(delay),
                ..
            } if attempted_retries == 0 => RetryDecision::After {
                attempt: 1,
                delay_ms: *delay,
            },
            _ => RetryDecision::Stop,
        }
    }
}

/// 模型网关端口。
pub trait Gateway {
    /// 拉取模型能力。
    fn list_models(&mut self) -> Result<Vec<ModelInfo>, GatewayError>;

    /// 执行一次聚合后的聊天调用。
    fn chat(&mut self, request: ChatRequest) -> Result<ChatResult, GatewayError>;
}

/// 录制-回放用 Mock Gateway。
#[derive(Debug, Default)]
pub struct MockGateway {
    models: Vec<ModelInfo>,
    replies: VecDeque<Result<ChatResult, GatewayError>>,
    requests: Vec<ChatRequest>,
}

impl MockGateway {
    /// 构造空 Mock。
    pub fn new(models: Vec<ModelInfo>) -> Self {
        Self {
            models,
            replies: VecDeque::new(),
            requests: Vec::new(),
        }
    }

    /// 追加成功响应。
    pub fn push_result(&mut self, result: ChatResult) {
        self.replies.push_back(Ok(result));
    }

    /// 追加错误响应。
    pub fn push_error(&mut self, error: GatewayError) {
        self.replies.push_back(Err(error));
    }

    /// 已接收请求。
    pub fn requests(&self) -> &[ChatRequest] {
        &self.requests
    }
}

impl Gateway for MockGateway {
    fn list_models(&mut self) -> Result<Vec<ModelInfo>, GatewayError> {
        Ok(self.models.clone())
    }

    fn chat(&mut self, request: ChatRequest) -> Result<ChatResult, GatewayError> {
        self.requests.push(request);
        self.replies
            .pop_front()
            .unwrap_or(Err(GatewayError::BridgeUnavailable))
    }
}

/// 将流事件批量聚合为结果。
pub fn aggregate_stream(events: impl IntoIterator<Item = StreamEvent>) -> ChatResult {
    let mut accumulator = StreamAccumulator::new();
    for event in events {
        accumulator.push(event);
    }
    accumulator.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> ModelInfo {
        ModelInfo {
            id: "mock-model".to_owned(),
            supports_tool_call: true,
            supports_json_object: true,
            max_input_tokens: 128_000,
            max_output_tokens: 8_192,
        }
    }

    fn request() -> ChatRequest {
        ChatRequest {
            model: "mock-model".to_owned(),
            messages: vec![ChatMessage::text(ChatRole::User, "整理知识")],
            tools: Vec::new(),
            response_format: ResponseFormat::JsonObject,
            max_output_tokens: 1_000,
            stream: true,
        }
    }

    #[test]
    fn model_selection_requires_capabilities() {
        let models = [model()];
        let selected = select_model(
            &models,
            ModelRequirements {
                tool_call: true,
                json_object: true,
                min_input_tokens: 100_000,
            },
        );
        assert_eq!(selected.map(|item| item.id.as_str()), Ok("mock-model"));
        assert!(
            select_model(
                &models,
                ModelRequirements {
                    min_input_tokens: 200_000,
                    ..ModelRequirements::default()
                }
            )
            .is_err()
        );
    }

    #[test]
    fn stream_aggregates_text_and_tool_fragments() {
        let result = aggregate_stream([
            StreamEvent::TextDelta {
                delta: "先检查".to_owned(),
                request_id: Some("rid".to_owned()),
            },
            StreamEvent::TextDelta {
                delta: "知识树".to_owned(),
                request_id: None,
            },
            StreamEvent::ToolCallDelta {
                index: 0,
                id: Some("call-1".to_owned()),
                name: Some("tree_".to_owned()),
                arguments_delta: "{\"node\":".to_owned(),
            },
            StreamEvent::ToolCallDelta {
                index: 0,
                id: None,
                name: Some("query".to_owned()),
                arguments_delta: "\"root\"}".to_owned(),
            },
            StreamEvent::Done {
                finish_reason: FinishReason::ToolCalls,
                request_id: Some("rid".to_owned()),
                credit: Some(7),
            },
        ]);
        assert_eq!(result.text, "先检查知识树");
        assert_eq!(result.tool_calls[0].name, "tree_query");
        assert_eq!(result.tool_calls[0].arguments_json, "{\"node\":\"root\"}");
        assert_eq!(result.finish_reason, Some(FinishReason::ToolCalls));
        assert_eq!(result.credit, Some(7));
    }

    #[test]
    fn stream_without_done_is_detectable() {
        let result = aggregate_stream([StreamEvent::TextDelta {
            delta: "半成品".to_owned(),
            request_id: None,
        }]);
        assert_eq!(result.finish_reason, None);
        assert_eq!(result.text, "半成品");
    }

    #[test]
    fn cloud_errors_map_to_stable_contract() {
        let cases = [
            ("request_bad", "gateway.bad_request"),
            ("auth_denied", "gateway.bridge_denied"),
            ("quota_exhausted", "gateway.quota_exhausted"),
            ("gateway_down", "gateway.upstream"),
            ("model_overloaded", "gateway.upstream"),
            ("internal_oops", "gateway.internal"),
        ];
        for (cloud_code, expected) in cases {
            assert_eq!(
                map_cloud_error(cloud_code, Some("rid".to_owned()), None).code(),
                expected
            );
        }
        assert_eq!(
            map_cloud_error("quota_busy", None, Some(1_500)),
            GatewayError::RateLimited {
                request_id: None,
                retry_after_ms: Some(1_500)
            }
        );
    }

    #[test]
    fn retry_policy_is_bounded() {
        let policy = RetryPolicy::default();
        let upstream = GatewayError::Upstream {
            cloud_code: "gateway_down".to_owned(),
            request_id: None,
        };
        assert_eq!(
            policy.decide(&upstream, 0),
            RetryDecision::After {
                attempt: 1,
                delay_ms: 250
            }
        );
        assert_eq!(
            policy.decide(&upstream, 1),
            RetryDecision::After {
                attempt: 2,
                delay_ms: 500
            }
        );
        assert_eq!(policy.decide(&upstream, 2), RetryDecision::Stop);
        assert_eq!(
            policy.decide(
                &GatewayError::RateLimited {
                    request_id: None,
                    retry_after_ms: Some(900)
                },
                0
            ),
            RetryDecision::After {
                attempt: 1,
                delay_ms: 900
            }
        );
    }

    #[test]
    fn mock_gateway_replays_without_network() {
        let expected = ChatResult {
            text: "完成".to_owned(),
            tool_calls: Vec::new(),
            finish_reason: Some(FinishReason::Stop),
            request_id: Some("rid".to_owned()),
            credit: Some(1),
        };
        let mut gateway = MockGateway::new(vec![model()]);
        gateway.push_result(expected.clone());
        let result = match gateway.chat(request()) {
            Ok(result) => result,
            Err(error) => panic!("{error}"),
        };
        assert_eq!(result, expected);
        assert_eq!(gateway.requests().len(), 1);
    }
}
