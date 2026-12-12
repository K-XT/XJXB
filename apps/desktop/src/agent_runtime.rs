use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};

use sc_agent::context::{
    CompressionPlan, ContextInput, ObservationView, compress, plan_compression,
};
use sc_agent::{
    AGENT_UPSTREAM_FAILED, Agent, AgentError, AgentOutcome, AgentState, ArgValue, Args, BudgetPort,
    CancelSignal, ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PlanDraft,
    PlanStepDraft, PortSet, RunInput, RuntimeConfig, ToolCall, ToolMeta, ToolPort,
};
use sc_index::api::Query;
use serde::Deserialize;
use serde_json::Value;

use crate::agent_progress::AgentRunControl;
use crate::agent_smart::{AGENT_CONTEXT_BUDGET, build_knowledge_index, knowledge_context};
use crate::llm::{
    AGENT_MODEL_CALL_TIMEOUT_SECONDS, ChatMessage, LlmBackend, complete_with_backend,
};
use crate::model::{
    AgentPlanView, AgentRunResponse, AgentStepView, LlmConfigRecord, StoreData, new_id,
    truncate_chars,
};
use crate::response_style::agent_instruction;

const MAX_TOOL_STEPS: u8 = 6;
const MAX_MODEL_ROUNDS: u8 = 8;
const AGENT_TIMEOUT_SECONDS: u64 = 180;

// 状态机只在轮与轮之间检查截止时间；单次模型调用若能拖过它，agent.timeout 永不触发。
const _: () = assert!(AGENT_MODEL_CALL_TIMEOUT_SECONDS < AGENT_TIMEOUT_SECONDS);

const TOOL_METAS: [ToolMeta; 4] = [
    ToolMeta {
        name: "knowledge_search",
        confirm_required: false,
    },
    ToolMeta {
        name: "tree_query",
        confirm_required: false,
    },
    ToolMeta {
        name: "inbox_overview",
        confirm_required: false,
    },
    ToolMeta {
        name: "review_plan",
        confirm_required: false,
    },
];

#[derive(Clone)]
pub enum OwnedLlmBackend {
    OpenAi {
        config: LlmConfigRecord,
        key: String,
    },
    WorkBuddy {
        broker_url: String,
        model: String,
    },
}

impl OwnedLlmBackend {
    fn complete_blocking(
        &self,
        messages: Vec<ChatMessage>,
        response_json: bool,
        max_tokens: u32,
        control: &AgentRunControl,
    ) -> Result<String, String> {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| format!("无法创建 Agent 模型运行时：{error}"))?;
        runtime.block_on(async {
            let completion = async {
                match self {
                    Self::OpenAi { config, key } => {
                        let backend = LlmBackend::OpenAi { config, key };
                        complete_with_backend(
                            &backend,
                            messages,
                            response_json,
                            max_tokens,
                            Some(Duration::from_secs(AGENT_MODEL_CALL_TIMEOUT_SECONDS)),
                        )
                        .await
                    }
                    Self::WorkBuddy { broker_url, model } => {
                        let backend = LlmBackend::WorkBuddy { broker_url, model };
                        complete_with_backend(
                            &backend,
                            messages,
                            response_json,
                            max_tokens,
                            Some(Duration::from_secs(AGENT_MODEL_CALL_TIMEOUT_SECONDS)),
                        )
                        .await
                    }
                }
            };
            tokio::pin!(completion);
            loop {
                tokio::select! {
                    result = &mut completion => return result,
                    _ = tokio::time::sleep(Duration::from_millis(100)) => {
                        if control.is_cancelled() {
                            return Err("agent.cancelled: 用户已停止当前任务".to_owned());
                        }
                    }
                }
            }
        })
    }
}

#[derive(Debug, Deserialize)]
struct ModelPlan {
    #[serde(default)]
    steps: Vec<ModelPlanStep>,
}

#[derive(Debug, Deserialize)]
struct ModelPlanStep {
    #[serde(default)]
    intent: String,
    #[serde(default)]
    tool: String,
    #[serde(default)]
    args: Value,
}

#[derive(Debug, Deserialize)]
struct ModelAction {
    #[serde(default)]
    kind: String,
    #[serde(default)]
    tool: String,
    #[serde(default)]
    args: Value,
}

struct ModelGateway {
    backend: OwnedLlmBackend,
    context: String,
    style_instruction: String,
    plan_requested: bool,
    observations: Vec<String>,
    final_answer: Arc<Mutex<Option<String>>>,
    warning: Arc<Mutex<Option<String>>>,
    control: AgentRunControl,
}

impl GatewayPort for ModelGateway {
    fn round(
        &mut self,
        goal: &str,
        plan: Option<&sc_agent::Plan>,
        last: Option<&Observation>,
    ) -> Result<GatewayReply, AgentError> {
        if let Some(last) = last
            && let Some(detail) = &last.detail
        {
            self.observations.push(detail.clone());
        }
        if !self.plan_requested {
            self.plan_requested = true;
            return self.plan(goal);
        }
        let plan_summary = plan
            .map(|plan| {
                plan.steps
                    .iter()
                    .map(|step| {
                        format!(
                            "{}. {} [{}]",
                            step.seq,
                            step.intent,
                            step.target_tool.as_deref().unwrap_or("未指定")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .unwrap_or_else(|| "未提供计划".to_owned());
        let observation_text = self.observation_text();
        let output = self
            .backend
            .complete_blocking(
                vec![
                    ChatMessage::system(
                        "你是星际学伴的工具选择器。每轮只返回合法 JSON。\
                         可用工具：knowledge_search、tree_query、inbox_overview、review_plan。\
                         调用格式：{\"kind\":\"call\",\"tool\":\"knowledge_search\",\"args\":{\"query\":\"...\"}}。\
                         信息足够时返回：{\"kind\":\"finish\"}。不得选择未注册工具。",
                    ),
                    ChatMessage::user(format!(
                        "目标：{goal}\n\n当前计划：\n{plan_summary}\n\n已有观察：\n{observation_text}\n\n请选择下一步。"
                    )),
                ],
                true,
                700,
                &self.control,
            )
            .map_err(upstream_error)?;
        let action: ModelAction = parse_json(&output).map_err(upstream_error)?;
        if action.kind == "finish" {
            let final_answer = self.finish_answer(goal).unwrap_or_else(|error| {
                if let Ok(mut warning) = self.warning.lock() {
                    *warning = Some(error);
                }
                self.observations.join("\n")
            });
            if let Ok(mut answer) = self.final_answer.lock() {
                *answer = Some(final_answer);
            }
            return Ok(GatewayReply::Finish);
        }
        if action.kind != "call" || !TOOL_METAS.iter().any(|meta| meta.name == action.tool) {
            return Err(upstream_error(format!(
                "模型返回了无效工具动作：{} {}",
                action.kind, action.tool
            )));
        }
        Ok(GatewayReply::Call(
            ToolCall {
                name: action.tool,
                args: json_args(&action.args),
                idempotency_key: Some(format!("model-{}", self.observations.len() + 1)),
            },
            false,
        ))
    }
}

impl ModelGateway {
    /// 把累积的工具观察渲染成受配额约束的文本。
    ///
    /// 观察作为 `ToolObservation` 分区进入 `sc-agent::context`，由 `compress()` 统一截断。
    /// 旧实现把 `observations` 无上限拼接后每轮全量重发，长任务下 token 成本线性失控；
    /// 现在超配额的部分会被确定性裁剪，并把裁剪事实并入文本，让模型知道资料不完整。
    fn observation_text(&self) -> String {
        if self.observations.is_empty() {
            return "尚无工具结果".to_owned();
        }
        let items = self
            .observations
            .iter()
            .enumerate()
            .map(|(index, value)| ObservationView {
                step: u8::try_from(index + 1).unwrap_or(u8::MAX),
                tool: "tool".to_owned(),
                status: "ok".to_owned(),
                code: None,
                text: value.clone(),
            })
            .collect::<Vec<_>>();
        let input = ContextInput {
            system: String::new(),
            brief: String::new(),
            observations: items,
            retrieval: Vec::new(),
            output_reserve_bytes: 0,
        };
        let plan = plan_compression(&input, &AGENT_CONTEXT_BUDGET).unwrap_or(CompressionPlan {
            records: Vec::new(),
        });
        let Ok(view) = compress(&input, &AGENT_CONTEXT_BUDGET, &plan) else {
            return "工具观察超出上下文预算，无法完整提供；请基于已有计划谨慎作答。".to_owned();
        };
        let mut text = view
            .observations
            .iter()
            .map(|item| format!("观察 {}：{}", item.step, item.text))
            .collect::<Vec<_>>()
            .join("\n");
        if view.truncated {
            text.push_str("\n（较早的观察已按上下文预算截断）");
        }
        text
    }
    fn plan(&self, goal: &str) -> Result<GatewayReply, AgentError> {
        self.control
            .emit("planning", "计划器", "正在拆解任务与选择工具", "running");
        let output = self
            .backend
            .complete_blocking(
                vec![
                    ChatMessage::system(
                        "你是星际学伴的计划器。只返回合法 JSON，不要 Markdown。\
                         格式：{\"steps\":[{\"intent\":\"要查什么\",\"tool\":\"knowledge_search\",\
                         \"args\":{\"query\":\"搜索词\"}}]}。最多 4 步。\
                         可用工具只有 knowledge_search、tree_query、inbox_overview、review_plan。\
                         工具均为只读；不得编造写入或删除步骤。",
                    ),
                    ChatMessage::user(format!("目标：{goal}\n\n初始上下文：\n{}", self.context)),
                ],
                true,
                1_000,
                &self.control,
            )
            .map_err(upstream_error)?;
        let plan: ModelPlan = parse_json(&output).map_err(upstream_error)?;
        let steps = plan
            .steps
            .into_iter()
            .take(4)
            .filter(|step| TOOL_METAS.iter().any(|meta| meta.name == step.tool))
            .map(|step| PlanStepDraft {
                intent: if step.intent.trim().is_empty() {
                    format!("调用 {}", step.tool)
                } else {
                    truncate_chars(step.intent.trim(), 200).to_owned()
                },
                target_tool: Some(step.tool),
                args: json_args(&step.args),
            })
            .collect::<Vec<_>>();
        if steps.is_empty() {
            return Ok(GatewayReply::Plan(PlanDraft {
                steps: vec![PlanStepDraft {
                    intent: "检索与目标相关的本地知识".to_owned(),
                    target_tool: Some("knowledge_search".to_owned()),
                    args: Args(vec![(
                        "query".to_owned(),
                        ArgValue::Text(truncate_chars(goal, 120).to_owned()),
                    )]),
                }],
            }));
        }
        Ok(GatewayReply::Plan(PlanDraft { steps }))
    }

    fn finish_answer(&self, goal: &str) -> Result<String, String> {
        self.control
            .emit("answering", "协调员", "正在汇总工具结果", "running");
        let observations = if self.observations.is_empty() {
            "无可用工具结果；必须明确说明资料不足。".to_owned()
        } else {
            self.observations.join("\n")
        };
        self.backend.complete_blocking(
            vec![
                ChatMessage::system(format!(
                    "你是星际学伴的最终回答器。只能使用工具观察和初始上下文，不能编造事实。\
                     结论先行，保留来源线索，明确资料缺口。使用中文 Markdown。{}",
                    self.style_instruction
                )),
                ChatMessage::user(format!(
                    "目标：{goal}\n\n初始上下文：\n{}\n\n工具观察：\n{observations}\n\n请完成最终回答。",
                    self.context
                )),
            ],
            false,
            2_800,
            &self.control,
        )
    }
}

struct KnowledgeTools<'a> {
    data: &'a StoreData,
    selected_node_id: &'a str,
}

impl ToolPort for KnowledgeTools<'_> {
    fn catalog(&self) -> &[ToolMeta] {
        &TOOL_METAS
    }

    fn call(&mut self, call: &ToolCall) -> Observation {
        let arg = |name: &str| {
            call.args.0.iter().find_map(|(key, value)| {
                (key == name).then(|| match value {
                    ArgValue::Text(value) => value.clone(),
                    ArgValue::Int(value) => value.to_string(),
                    ArgValue::Bool(value) => value.to_string(),
                    ArgValue::Null => String::new(),
                })
            })
        };
        let detail = match call.name.as_str() {
            "knowledge_search" => {
                let query = arg("query").unwrap_or_else(|| self.data.mode.clone());
                search_detail(self.data, &query)
            }
            "tree_query" => {
                let query = arg("query").unwrap_or_default();
                tree_detail(self.data, self.selected_node_id, &query)
            }
            "inbox_overview" => inbox_detail(self.data),
            "review_plan" => review_detail(self.data),
            _ => {
                return Observation {
                    status: ObservationStatus::Failed,
                    code: Some("agent.tool_unregistered".to_owned()),
                    detail: Some(format!("未知工具：{}", call.name)),
                    text_chars: 0,
                    truncated: false,
                };
            }
        };
        Observation {
            status: ObservationStatus::Ok,
            code: None,
            text_chars: detail.chars().count(),
            detail: Some(truncate_chars(&detail, 3_000).to_owned()),
            truncated: detail.chars().count() > 3_000,
        }
    }
}

struct RuntimeBudget {
    remaining: u8,
}

impl BudgetPort for RuntimeBudget {
    fn precheck(&mut self) -> bool {
        if self.remaining == 0 {
            return false;
        }
        self.remaining -= 1;
        true
    }
}

struct DeadlineClock {
    deadline: Instant,
}

impl ClockPort for DeadlineClock {
    fn expired(&self) -> bool {
        Instant::now() >= self.deadline
    }
}

struct AtomicCancel(Arc<AtomicBool>);

impl CancelSignal for AtomicCancel {
    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn run_tool_agent(
    goal: &str,
    selected_node_id: &str,
    mode: &str,
    data: &StoreData,
    backend: OwnedLlmBackend,
    run_id: String,
    control: AgentRunControl,
) -> Result<AgentRunResponse, String> {
    let goal = goal.trim();
    if goal.is_empty() {
        return Err("请输入要交给 Agent 的任务".to_owned());
    }
    let context = knowledge_context(data, selected_node_id, goal);
    let style_instruction = agent_instruction(&data.response_style);
    let plan_id = new_id("plan");
    let final_answer = Arc::new(Mutex::new(None));
    let warning = Arc::new(Mutex::new(None));
    let mut gateway = ModelGateway {
        backend,
        context,
        style_instruction,
        plan_requested: false,
        observations: Vec::new(),
        final_answer: Arc::clone(&final_answer),
        warning: Arc::clone(&warning),
        control: control.clone(),
    };
    let mut tools = KnowledgeTools {
        data,
        selected_node_id,
    };
    let mut budget = RuntimeBudget {
        remaining: MAX_MODEL_ROUNDS,
    };
    let clock = DeadlineClock {
        deadline: Instant::now() + Duration::from_secs(AGENT_TIMEOUT_SECONDS),
    };
    let cancel = AtomicCancel(control.cancellation());
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &cancel,
    };
    let mut agent = Agent::new(RuntimeConfig {
        max_steps: MAX_TOOL_STEPS,
        max_rounds: MAX_MODEL_ROUNDS,
        reflect_every: 3,
        ..RuntimeConfig::default()
    })
    .map_err(|error| error.code.to_owned())?;
    let outcome = agent.run(
        &RunInput {
            run_id: &run_id,
            plan_id: &plan_id,
            goal,
        },
        &mut ports,
    );
    let trace = match outcome {
        AgentOutcome::Ok(trace) => trace,
        AgentOutcome::Err(error) => {
            if control.is_cancelled() {
                control.emit("cancelled", "系统", "任务已停止", "cancelled");
                return Ok(cancelled_response(&control, mode));
            }
            return Err(format!(
                "{}：{}",
                error.code,
                error.detail.unwrap_or_default()
            ));
        }
    };
    let summary = final_answer
        .lock()
        .map_err(|_| "Agent 最终结果状态不可用".to_owned())?
        .clone()
        .unwrap_or_else(|| "工具执行完成，但模型没有生成最终回答。".to_owned());
    let plan: Vec<AgentPlanView> = trace
        .plan
        .as_ref()
        .map(|plan| {
            plan.steps
                .iter()
                .map(|step| AgentPlanView {
                    seq: step.seq,
                    intent: step.intent.clone(),
                    tool: step
                        .target_tool
                        .clone()
                        .unwrap_or_else(|| "未指定工具".to_owned()),
                    role: "工具计划".to_owned(),
                })
                .collect()
        })
        .unwrap_or_default();
    let steps = trace
        .steps
        .iter()
        .map(|step| AgentStepView {
            seq: step.seq,
            tool: step.call.name.clone(),
            tool_label: tool_label(&step.call.name).to_owned(),
            intent: plan
                .get(usize::from(step.seq.saturating_sub(1)))
                .map(|step| step.intent.clone())
                .unwrap_or_else(|| "执行工具".to_owned()),
            status: match step.observation.status {
                ObservationStatus::Ok => "ok",
                ObservationStatus::Failed => "failed",
                ObservationStatus::Rejected => "rejected",
            }
            .to_owned(),
            detail: step.observation.detail.clone().unwrap_or_default(),
        })
        .collect::<Vec<_>>();
    Ok(AgentRunResponse {
        run_id,
        state: state_label(trace.state).to_owned(),
        termination: trace
            .termination
            .map(|value| format!("{value:?}"))
            .unwrap_or_else(|| "Unknown".to_owned()),
        summary,
        plan,
        steps,
        can_apply: false,
        apply_label: String::new(),
        mode: mode.to_owned(),
        warnings: warning
            .lock()
            .ok()
            .and_then(|value| value.clone())
            .into_iter()
            .collect(),
    })
}

fn cancelled_response(control: &AgentRunControl, mode: &str) -> AgentRunResponse {
    control.emit("cancelled", "系统", "任务已停止，未写入知识库", "cancelled");
    AgentRunResponse {
        run_id: control.run_id().to_owned(),
        state: "cancelled".to_owned(),
        termination: "Cancelled".to_owned(),
        summary: "任务已停止。当前实现会停止本地等待与后续工具步骤；已发给云端模型的请求可能仍在上游完成，但不会写回知识库。".to_owned(),
        plan: Vec::new(),
        steps: Vec::new(),
        can_apply: false,
        apply_label: String::new(),
        mode: mode.to_owned(),
        warnings: Vec::new(),
    }
}

fn search_detail(data: &StoreData, query: &str) -> String {
    let knowledge = data.knowledge_points.iter().collect::<Vec<_>>();
    let Ok(index) = build_knowledge_index(&knowledge) else {
        return "索引构建失败。".to_owned();
    };
    let Ok(result) = index.query(&Query::new(query, 8)) else {
        return "检索失败。".to_owned();
    };
    if result.hits.is_empty() {
        return "没有找到相关本地知识点。".to_owned();
    }
    result
        .hits
        .iter()
        .filter_map(|hit| {
            data.knowledge_points
                .iter()
                .find(|kp| kp.id == hit.doc_id)
                .map(|kp| {
                    format!(
                        "- {}：{}；引用：{}",
                        kp.canonical_name,
                        truncate_chars(&kp.definition, 240),
                        truncate_chars(&kp.quote, 160)
                    )
                })
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn tree_detail(data: &StoreData, selected_node_id: &str, query: &str) -> String {
    let node = data
        .nodes
        .iter()
        .find(|node| !query.is_empty() && node.title.contains(query))
        .or_else(|| data.nodes.iter().find(|node| node.id == selected_node_id))
        .or_else(|| data.nodes.first());
    let Some(node) = node else {
        return "知识树为空。".to_owned();
    };
    let children = data
        .nodes
        .iter()
        .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
        .map(|child| child.title.as_str())
        .collect::<Vec<_>>();
    let knowledge = data
        .knowledge_points
        .iter()
        .filter(|kp| kp.node_id == node.id)
        .map(|kp| kp.canonical_name.as_str())
        .collect::<Vec<_>>();
    format!(
        "节点：{} ({})\n子节点：{}\n直属知识点：{}",
        node.title,
        node.id,
        if children.is_empty() {
            "无".to_owned()
        } else {
            children.join("、")
        },
        if knowledge.is_empty() {
            "无".to_owned()
        } else {
            knowledge.join("、")
        }
    )
}

fn inbox_detail(data: &StoreData) -> String {
    if data.previews.is_empty() {
        return "收件箱为空。".to_owned();
    }
    data.previews
        .iter()
        .take(12)
        .map(|preview| {
            format!(
                "- 《{}》：{} 个候选，其中 {} 条已验证",
                preview.title,
                preview.candidates.len(),
                preview
                    .candidates
                    .iter()
                    .filter(|candidate| {
                        matches!(candidate.quality.as_str(), "high" | "verified")
                    })
                    .count()
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn review_detail(data: &StoreData) -> String {
    let due = data.reviews.iter().filter(|review| review.due).count();
    let names = data
        .reviews
        .iter()
        .filter(|review| review.due)
        .filter_map(|review| {
            data.knowledge_points
                .iter()
                .find(|kp| kp.id == review.kp_id)
        })
        .take(8)
        .map(|kp| kp.canonical_name.as_str())
        .collect::<Vec<_>>();
    format!(
        "到期卡片：{due}\n优先知识点：{}",
        if names.is_empty() {
            "无".to_owned()
        } else {
            names.join("、")
        }
    )
}

fn json_args(value: &Value) -> Args {
    let Some(object) = value.as_object() else {
        return Args::default();
    };
    Args(
        object
            .iter()
            .map(|(key, value)| {
                let value = match value {
                    Value::String(value) => ArgValue::Text(value.clone()),
                    Value::Number(value) => value
                        .as_i64()
                        .map(ArgValue::Int)
                        .unwrap_or_else(|| ArgValue::Text(value.to_string())),
                    Value::Bool(value) => ArgValue::Bool(*value),
                    Value::Null => ArgValue::Null,
                    other => ArgValue::Text(other.to_string()),
                };
                (key.clone(), value)
            })
            .collect(),
    )
}

fn parse_json<T: for<'de> Deserialize<'de>>(value: &str) -> Result<T, String> {
    let trimmed = value.trim();
    let trimmed = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .strip_suffix("```")
        .unwrap_or(trimmed)
        .trim();
    serde_json::from_str(trimmed).map_err(|error| format!("模型 JSON 无效：{error}"))
}

fn upstream_error(detail: String) -> AgentError {
    let mut error = AgentError::new(AGENT_UPSTREAM_FAILED, Some("model"));
    error.detail = Some(detail);
    error
}

fn tool_label(tool: &str) -> &'static str {
    match tool {
        "knowledge_search" => "检索知识",
        "tree_query" => "查询知识树",
        "inbox_overview" => "检查收件箱",
        "review_plan" => "读取复习计划",
        _ => "本地工具",
    }
}

fn state_label(state: AgentState) -> &'static str {
    match state {
        AgentState::Planning => "planning",
        AgentState::Executing => "executing",
        AgentState::Reflecting => "reflecting",
        AgentState::AwaitingUser => "awaiting_user",
        AgentState::Done => "done",
        AgentState::Failed => "failed",
        AgentState::Cancelled => "cancelled",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{KnowledgePointRecord, SourceRecord, empty_data};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::thread;

    fn data_with_knowledge() -> StoreData {
        let mut data = empty_data();
        data.sources.push(SourceRecord {
            id: "source-runtime".to_owned(),
            title: "运行时测试来源".to_owned(),
            platform: "本地文件".to_owned(),
            format: "Markdown".to_owned(),
            author: "测试".to_owned(),
            added_at: "刚刚".to_owned(),
            confidence: 90,
            char_count: 20,
            excerpt: "缓存穿透是查询不存在的数据。".to_owned(),
            location: "runtime.md".to_owned(),
            content: "缓存穿透是查询不存在的数据。".to_owned(),
            ocr_pages: Vec::new(),
            ocr_blocks: Vec::new(),
            source_hash: String::new(),
            source_asset_path: String::new(),
        });
        data.knowledge_points.push(KnowledgePointRecord {
            id: "kp-runtime".to_owned(),
            node_id: "root-personal".to_owned(),
            source_id: "source-runtime".to_owned(),
            canonical_name: "缓存穿透".to_owned(),
            definition: "查询不存在的数据，使请求落到数据库。".to_owned(),
            kp_type: "Concept".to_owned(),
            difficulty: 2,
            quote: "缓存穿透是查询不存在的数据。".to_owned(),
            tags: vec!["缓存".to_owned()],
            aliases: vec!["Cache Penetration".to_owned()],
            status: "stable".to_owned(),
        });
        data
    }

    #[test]
    fn tool_runtime_searches_real_local_knowledge() {
        let data = data_with_knowledge();
        let mut tools = KnowledgeTools {
            data: &data,
            selected_node_id: "root-personal",
        };
        let observation = tools.call(&ToolCall {
            name: "knowledge_search".to_owned(),
            args: Args(vec![(
                "query".to_owned(),
                ArgValue::Text("缓存穿透".to_owned()),
            )]),
            idempotency_key: None,
        });
        assert_eq!(observation.status, ObservationStatus::Ok);
        let detail = observation.detail.unwrap_or_default();
        assert!(detail.contains("缓存穿透"));
        assert!(detail.contains("查询不存在的数据"));
    }

    #[test]
    fn plan_and_action_json_parser_accept_markdown_wrappers() {
        let plan: ModelPlan = parse_json(
            "```json\n{\"steps\":[{\"intent\":\"搜索\",\"tool\":\"knowledge_search\"}]}\n```",
        )
        .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(plan.steps.len(), 1);
        let action: ModelAction =
            parse_json("{\"kind\":\"call\",\"tool\":\"tree_query\",\"args\":{}}")
                .unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(action.kind, "call");
        assert_eq!(action.tool, "tree_query");
    }

    #[test]
    fn tool_agent_completes_plan_call_observe_finish_loop() {
        let responses = vec![
            r#"{"steps":[{"intent":"检索缓存穿透","tool":"knowledge_search","args":{"query":"缓存穿透"}}]}"#.to_owned(),
            r#"{"kind":"call","tool":"knowledge_search","args":{"query":"缓存穿透"}}"#.to_owned(),
            r#"{"kind":"finish"}"#.to_owned(),
            "根据本地资料，缓存穿透是查询不存在的数据。".to_owned(),
        ];
        let (base_url, server) = mock_model_server(responses);
        let data = data_with_knowledge();
        let control = AgentRunControl::new(
            "run-tool-test".to_owned(),
            Arc::new(AtomicBool::new(false)),
            None,
        );
        let result = tauri::async_runtime::block_on(async move {
            tauri::async_runtime::spawn_blocking(move || {
                run_tool_agent(
                    "缓存穿透是什么？",
                    "root-personal",
                    "single-tool",
                    &data,
                    OwnedLlmBackend::OpenAi {
                        config: LlmConfigRecord {
                            base_url,
                            model: "mock-model".to_owned(),
                        },
                        key: "test-key".to_owned(),
                    },
                    "run-tool-test".to_owned(),
                    control,
                )
            })
            .await
            .unwrap_or_else(|error| panic!("{error}"))
        })
        .unwrap_or_else(|error| panic!("{error}"));
        server.join().unwrap_or_else(|error| panic!("{error:?}"));
        assert_eq!(result.steps[0].tool, "knowledge_search");
        assert!(result.steps[0].detail.contains("缓存穿透"));
        assert!(result.summary.contains("查询不存在的数据"));
        assert_eq!(result.state, "done");
    }

    fn mock_model_server(responses: Vec<String>) -> (String, thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap_or_else(|error| panic!("{error}"));
        let address = listener
            .local_addr()
            .unwrap_or_else(|error| panic!("{error}"));
        let handle = thread::spawn(move || {
            for content in responses {
                let (mut stream, _) = listener.accept().unwrap_or_else(|error| panic!("{error}"));
                let mut request = Vec::new();
                let mut buffer = [0u8; 4096];
                let body_length = loop {
                    let count = stream
                        .read(&mut buffer)
                        .unwrap_or_else(|error| panic!("{error}"));
                    if count == 0 {
                        break 0;
                    }
                    request.extend_from_slice(&buffer[..count]);
                    if let Some(header_end) =
                        request.windows(4).position(|window| window == b"\r\n\r\n")
                    {
                        let headers = String::from_utf8_lossy(&request[..header_end]);
                        let length = headers
                            .lines()
                            .find_map(|line| {
                                line.to_ascii_lowercase()
                                    .strip_prefix("content-length:")
                                    .and_then(|value| value.trim().parse::<usize>().ok())
                            })
                            .unwrap_or(0);
                        break length;
                    }
                };
                while request.len()
                    < body_length.saturating_add(
                        request
                            .windows(4)
                            .position(|window| window == b"\r\n\r\n")
                            .unwrap_or(0)
                            + 4,
                    )
                {
                    let count = stream
                        .read(&mut buffer)
                        .unwrap_or_else(|error| panic!("{error}"));
                    if count == 0 {
                        break;
                    }
                    request.extend_from_slice(&buffer[..count]);
                }
                let envelope = serde_json::json!({
                    "choices": [{"message": {"content": content}}]
                });
                let body = serde_json::to_vec(&envelope).unwrap_or_else(|error| panic!("{error}"));
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream
                    .write_all(response.as_bytes())
                    .unwrap_or_else(|error| panic!("{error}"));
                stream
                    .write_all(&body)
                    .unwrap_or_else(|error| panic!("{error}"));
            }
        });
        (format!("http://{address}/v1"), handle)
    }
}
