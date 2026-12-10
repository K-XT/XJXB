use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use sc_agent::{
    Agent, AgentError, AgentOutcome, AgentState, ArgValue, Args, BudgetPort, CancelSignal,
    ClockPort, GatewayPort, GatewayReply, Observation, ObservationStatus, PlanDraft, PlanStepDraft,
    PortSet, RunInput, RuntimeConfig, ToolCall, ToolMeta, ToolPort,
};

use crate::agent_progress::AgentRunControl;
use crate::model::{AgentPlanView, AgentRunResponse, AgentStepView, StoreData, truncate_chars};

#[derive(Clone, Copy)]
enum AgentMode {
    Organize,
    Review,
    Search,
}

struct LocalGateway {
    mode: AgentMode,
    plan: PlanDraft,
    calls: u8,
}

impl GatewayPort for LocalGateway {
    fn round(
        &mut self,
        _goal: &str,
        _plan: Option<&sc_agent::Plan>,
        _last: Option<&Observation>,
    ) -> Result<GatewayReply, AgentError> {
        let current = self.calls;
        self.calls = self.calls.saturating_add(1);
        match current {
            0 => Ok(GatewayReply::Plan(self.plan.clone())),
            1 => Ok(GatewayReply::Call(self.call(1), false)),
            2 => Ok(GatewayReply::Call(self.call(2), false)),
            3 if matches!(self.mode, AgentMode::Organize) => {
                Ok(GatewayReply::Call(self.call(3), false))
            }
            _ => Ok(GatewayReply::Finish),
        }
    }
}

impl LocalGateway {
    fn call(&self, seq: u8) -> ToolCall {
        let step = self.plan.steps.get(usize::from(seq.saturating_sub(1)));
        let name = step
            .and_then(|step| step.target_tool.clone())
            .unwrap_or_else(|| "knowledge_search".to_owned());
        ToolCall {
            name,
            args: Args(vec![(
                "query".to_owned(),
                ArgValue::Text(step.map(|step| step.intent.clone()).unwrap_or_default()),
            )]),
            idempotency_key: Some(format!("demo-{seq}")),
        }
    }
}

#[derive(Clone)]
struct DemoContext {
    selected_title: String,
    selected_id: String,
    child_count: usize,
    preview_count: usize,
    candidate_count: usize,
    knowledge_count: usize,
    due_count: usize,
    knowledge_names: Vec<String>,
}

struct DemoTools {
    context: DemoContext,
}

impl ToolPort for DemoTools {
    fn catalog(&self) -> &[ToolMeta] {
        &[
            ToolMeta {
                name: "tree_query",
                confirm_required: false,
            },
            ToolMeta {
                name: "kp_extract",
                confirm_required: false,
            },
            ToolMeta {
                name: "kp_match",
                confirm_required: false,
            },
            ToolMeta {
                name: "review_plan",
                confirm_required: false,
            },
            ToolMeta {
                name: "priority_plan",
                confirm_required: false,
            },
            ToolMeta {
                name: "knowledge_search",
                confirm_required: false,
            },
        ]
    }

    fn call(&mut self, call: &ToolCall) -> Observation {
        let detail = match call.name.as_str() {
            "tree_query" => format!(
                "已定位「{}」，节点 {}，包含 {} 个子节点。",
                self.context.selected_title, self.context.selected_id, self.context.child_count
            ),
            "kp_extract" => format!(
                "收件箱有 {} 篇待整理内容，共识别出 {} 个候选知识点。",
                self.context.preview_count, self.context.candidate_count
            ),
            "kp_match" => format!(
                "对照现有 {} 个知识点完成初筛；正式语义合并等待云模型接入。",
                self.context.knowledge_count
            ),
            "review_plan" => format!(
                "今日有 {} 张卡片到期，先安排遗忘风险最高的条目。",
                self.context.due_count
            ),
            "priority_plan" => {
                "已按间隔和最近评级生成演示复习顺序，不修改任何复习记录。".to_owned()
            }
            "knowledge_search" => {
                let names = if self.context.knowledge_names.is_empty() {
                    "当前知识库为空".to_owned()
                } else {
                    self.context
                        .knowledge_names
                        .iter()
                        .take(5)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("、")
                };
                format!("检索到以下相关知识点：{names}。")
            }
            _ => "工具已完成。".to_owned(),
        };
        Observation {
            status: ObservationStatus::Ok,
            code: None,
            detail: Some(truncate_chars(&detail, 300).to_owned()),
            text_chars: detail.chars().count(),
            truncated: false,
        }
    }
}

struct DemoBudget;
impl BudgetPort for DemoBudget {
    fn precheck(&mut self) -> bool {
        true
    }
}

struct DemoClock;
impl ClockPort for DemoClock {
    fn expired(&self) -> bool {
        false
    }
}

struct DemoCancel(Arc<AtomicBool>);
impl CancelSignal for DemoCancel {
    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

pub fn run_local_agent(
    goal: &str,
    data: &StoreData,
    selected_node_id: &str,
    run_id: String,
    control: AgentRunControl,
) -> Result<AgentRunResponse, String> {
    if goal.trim().is_empty() {
        return Err("请输入要交给 Agent 的任务".to_owned());
    }
    control.emit(
        "executing",
        "本地执行器",
        "正在检查知识库与收件箱",
        "running",
    );
    let mode = detect_mode(goal);
    if matches!(mode, AgentMode::Organize) && data.previews.is_empty() {
        control.emit("completed", "本地执行器", "检查完成", "done");
        return Ok(AgentRunResponse {
            run_id,
            state: "done".to_owned(),
            termination: "GoalReached".to_owned(),
            summary: "收件箱为空，无需整理。请先通过「采集收件箱」导入 PDF、Word、Markdown、HTML 或 JSON，再执行整理。".to_owned(),
            plan: vec![AgentPlanView {
                seq: 1,
                intent: "检查待整理收件箱".to_owned(),
                tool: "inbox_check".to_owned(),
                role: "本地执行器".to_owned(),
            }],
            steps: vec![AgentStepView {
                seq: 1,
                tool: "inbox_check".to_owned(),
                tool_label: "收件箱检查".to_owned(),
                intent: "检查待整理收件箱".to_owned(),
                status: "ok".to_owned(),
                detail: "待整理条目：0 篇。没有需要写入知识树的内容。".to_owned(),
            }],
            can_apply: false,
            apply_label: String::new(),
            mode: "local".to_owned(),
            warnings: Vec::new(),
        });
    }
    let node = data
        .nodes
        .iter()
        .find(|node| node.id == selected_node_id)
        .or_else(|| data.nodes.first())
        .ok_or_else(|| "知识树尚未初始化".to_owned())?;
    let context = DemoContext {
        selected_title: node.title.clone(),
        selected_id: node.id.clone(),
        child_count: data
            .nodes
            .iter()
            .filter(|child| child.parent_id.as_deref() == Some(node.id.as_str()))
            .count(),
        preview_count: data.previews.len(),
        candidate_count: data
            .previews
            .iter()
            .map(|preview| preview.candidates.len())
            .sum(),
        knowledge_count: data.knowledge_points.len(),
        due_count: data.reviews.iter().filter(|review| review.due).count(),
        knowledge_names: data
            .knowledge_points
            .iter()
            .map(|kp| kp.canonical_name.clone())
            .take(12)
            .collect(),
    };
    let plan = plan_for(mode, &context);
    let mut gateway = LocalGateway {
        mode,
        plan,
        calls: 0,
    };
    let mut tools = DemoTools { context };
    let mut budget = DemoBudget;
    let clock = DemoClock;
    let cancel = DemoCancel(control.cancellation());
    let mut ports = PortSet {
        gateway: &mut gateway,
        tools: &mut tools,
        budget: &mut budget,
        clock: &clock,
        cancel: &cancel,
    };
    let mut agent = Agent::new(RuntimeConfig::default()).map_err(|error| error.code.to_owned())?;
    let plan_id = format!("{run_id}-plan");
    let outcome = agent.run(
        &RunInput {
            run_id: &run_id,
            plan_id: &plan_id,
            goal,
        },
        &mut ports,
    );
    match outcome {
        AgentOutcome::Ok(trace) => {
            let plan_views = trace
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
                                .unwrap_or_else(|| "本地工具".to_owned()),
                            role: "本地执行器".to_owned(),
                        })
                        .collect()
                })
                .unwrap_or_default();
            let steps = trace
                .steps
                .iter()
                .map(|step| {
                    let intent = trace
                        .plan
                        .as_ref()
                        .and_then(|plan| plan.steps.iter().find(|item| item.seq == step.seq))
                        .map(|item| item.intent.clone())
                        .unwrap_or_else(|| "执行本地工具".to_owned());
                    AgentStepView {
                        seq: step.seq,
                        tool: step.call.name.clone(),
                        tool_label: tool_label(&step.call.name).to_owned(),
                        intent,
                        status: match step.observation.status {
                            ObservationStatus::Ok => "ok",
                            ObservationStatus::Failed => "failed",
                            ObservationStatus::Rejected => "rejected",
                        }
                        .to_owned(),
                        detail: step.observation.detail.clone().unwrap_or_default(),
                    }
                })
                .collect::<Vec<_>>();
            let can_apply = matches!(mode, AgentMode::Organize) && !data.previews.is_empty();
            let candidate_count: usize = data
                .previews
                .iter()
                .map(|preview| preview.candidates.len())
                .sum();
            let summary = match mode {
                AgentMode::Organize if data.previews.is_empty() => {
                    "当前收件箱为空。可以从「采集」导入 PDF、Word、Markdown 或 HTML，再让我整理。"
                        .to_owned()
                }
                AgentMode::Organize => format!(
                    "已完成本地预检：{} 篇内容、{} 个候选知识点。批准后会把它们挂到当前节点，云端语义合并尚未接入。",
                    data.previews.len(),
                    candidate_count
                ),
                AgentMode::Review => format!(
                    "今天有 {} 张卡片到期。已生成只读复习顺序，可在「今日复习」开始。",
                    data.reviews.iter().filter(|review| review.due).count()
                ),
                AgentMode::Search => format!(
                    "已检查当前节点和相关知识点，共索引 {} 条本地知识。",
                    data.knowledge_points.len()
                ),
            };
            control.emit("completed", "本地执行器", "本地执行完成", "done");
            Ok(AgentRunResponse {
                run_id,
                state: state_label(trace.state).to_owned(),
                termination: trace
                    .termination
                    .map(|value| format!("{value:?}"))
                    .unwrap_or_else(|| "Running".to_owned()),
                summary,
                plan: plan_views,
                steps,
                can_apply,
                apply_label: format!("批准并整理 {} 篇", data.previews.len()),
                mode: "local".to_owned(),
                warnings: Vec::new(),
            })
        }
        AgentOutcome::Err(error) => {
            if control.is_cancelled() {
                return Ok(cancelled_response(&control));
            }
            Err(format!("Agent 执行失败：{}", error.code))
        }
    }
}

fn cancelled_response(control: &AgentRunControl) -> AgentRunResponse {
    control.emit(
        "cancelled",
        "本地执行器",
        "任务已停止，未写入知识库",
        "cancelled",
    );
    AgentRunResponse {
        run_id: control.run_id().to_owned(),
        state: "cancelled".to_owned(),
        termination: "Cancelled".to_owned(),
        summary: "任务已停止，取消发生在知识树写入之前。".to_owned(),
        plan: Vec::new(),
        steps: Vec::new(),
        can_apply: false,
        apply_label: String::new(),
        mode: "local".to_owned(),
        warnings: Vec::new(),
    }
}

fn plan_for(mode: AgentMode, context: &DemoContext) -> PlanDraft {
    let steps = match mode {
        AgentMode::Organize => vec![
            PlanStepDraft {
                intent: format!("检查「{}」的当前位置与子节点", context.selected_title),
                target_tool: Some("tree_query".to_owned()),
                args: Args::default(),
            },
            PlanStepDraft {
                intent: "读取收件箱并提取候选知识点".to_owned(),
                target_tool: Some("kp_extract".to_owned()),
                args: Args::default(),
            },
            PlanStepDraft {
                intent: "对照现有知识库识别重复与冲突".to_owned(),
                target_tool: Some("kp_match".to_owned()),
                args: Args::default(),
            },
        ],
        AgentMode::Review => vec![
            PlanStepDraft {
                intent: "检查今日到期卡片".to_owned(),
                target_tool: Some("review_plan".to_owned()),
                args: Args::default(),
            },
            PlanStepDraft {
                intent: "生成优先复习顺序".to_owned(),
                target_tool: Some("priority_plan".to_owned()),
                args: Args::default(),
            },
        ],
        AgentMode::Search => vec![
            PlanStepDraft {
                intent: "定位当前知识树分支".to_owned(),
                target_tool: Some("tree_query".to_owned()),
                args: Args::default(),
            },
            PlanStepDraft {
                intent: "检索相关知识点".to_owned(),
                target_tool: Some("knowledge_search".to_owned()),
                args: Args::default(),
            },
        ],
    };
    PlanDraft { steps }
}

fn detect_mode(goal: &str) -> AgentMode {
    if goal.contains("复习") || goal.contains("卡片") || goal.contains("到期") {
        AgentMode::Review
    } else if goal.contains("找")
        || goal.contains("搜索")
        || goal.contains("哪里")
        || goal.contains("路径")
    {
        AgentMode::Search
    } else {
        AgentMode::Organize
    }
}

fn tool_label(tool: &str) -> &'static str {
    match tool {
        "tree_query" => "查询知识树",
        "kp_extract" => "提取知识点",
        "kp_match" => "去重比对",
        "review_plan" => "读取复习计划",
        "priority_plan" => "生成复习顺序",
        "knowledge_search" => "检索知识",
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
    use crate::model::empty_data;

    #[test]
    fn local_agent_runs_real_runtime_to_completion() {
        let data = empty_data();
        let control = AgentRunControl::new(
            "run-local-test".to_owned(),
            Arc::new(AtomicBool::new(false)),
            None,
        );
        match run_local_agent(
            "整理收件箱到当前节点",
            &data,
            "root-personal",
            "run-local-test".to_owned(),
            control,
        ) {
            Ok(result) => {
                assert_eq!(result.state, "done");
                assert_eq!(result.plan.len(), 1);
                assert_eq!(result.steps.len(), 1);
                assert!(result.summary.contains("收件箱为空"));
                assert!(!result.can_apply);
            }
            Err(error) => panic!("agent unexpectedly failed: {error}"),
        }
    }
}
