//! 只读验证示例：A4 Agent 状态机 `transition` 与 T-21 上下文五分区预算。
//!
//! 约束：
//! - 不修改任何生产代码（`src/**`）、不联网、不调用模型、不写盘。
//! - 只使用 `sc-agent` 的公开 API，全部为纯内存调用。
//! - stdout 使用 ASCII 键名，避免 Windows CP936 控制台中文乱码。
//!
//! 运行：`cargo run -p sc-agent --example state_check`

use sc_agent::context::{
    CTX_TOTAL_INSUFFICIENT, CompressAction, ContextBudget, ContextInput, ObservationView,
    Partition, RetrievalView, assemble, compress, plan_compression,
};
use sc_agent::{AGENT_CONTRACT_VERSION, AgentEvent, AgentState, TransitionLog, transition};

/// 断言计数器：`check` 计入 pass/fail，`diff` 只记录与架构文档的差异，不计入 fail。
struct Report {
    pass: usize,
    fail: usize,
    diffs: usize,
}

impl Report {
    fn new() -> Self {
        Self {
            pass: 0,
            fail: 0,
            diffs: 0,
        }
    }

    fn check(&mut self, name: &str, ok: bool, evidence: &str) {
        if ok {
            self.pass += 1;
            println!("CHECK | {name} | PASS | {evidence}");
        } else {
            self.fail += 1;
            println!("CHECK | {name} | FAIL | {evidence}");
        }
    }

    fn diff(&mut self, name: &str, detail: &str) {
        self.diffs += 1;
        println!("DIFF | {name} | {detail}");
    }
}

/// `AgentEvent` 没有 `as_str()`，这里按枚举实际变体名打印（与源码一致）。
fn event_name(event: AgentEvent) -> &'static str {
    match event {
        AgentEvent::Start => "Start",
        AgentEvent::PlanReady => "PlanReady",
        AgentEvent::PlanRejected => "PlanRejected",
        AgentEvent::GoalReached => "GoalReached",
        AgentEvent::ToolFailed => "ToolFailed",
        AgentEvent::ReflectContinue => "ReflectContinue",
        AgentEvent::ReflectReplan => "ReflectReplan",
        AgentEvent::ConfirmRequired => "ConfirmRequired",
        AgentEvent::UserConfirmed => "UserConfirmed",
        AgentEvent::UserRejected => "UserRejected",
        AgentEvent::Cancel => "Cancel",
    }
}

/// 走一次合法转换：成功后按 `TransitionLog` 追加到自建日志，并打印一行轨迹。
fn step(
    report: &mut Report,
    log: &mut Vec<TransitionLog>,
    tag: &str,
    from: AgentState,
    event: AgentEvent,
) -> AgentState {
    match transition(from, event) {
        Ok(entry) => {
            log.push(entry);
            let mirrored = entry.from == from && entry.event == event;
            println!(
                "STEP={tag} | FROM={} | EVENT={} | TO={} | OK=true | MIRROR={mirrored} | LOG_N={}",
                entry.from.as_str(),
                event_name(entry.event),
                entry.to.as_str(),
                log.len()
            );
            report.check(
                &format!("{tag}:log_mirrors_request"),
                mirrored,
                "TransitionLog.from/event match the request",
            );
            entry.to
        }
        Err(error) => {
            println!(
                "STEP={tag} | FROM={} | EVENT={} | TO=<err> | OK=false | CODE={} | LOG_N={}",
                from.as_str(),
                event_name(event),
                error.code,
                log.len()
            );
            report.check(
                &format!("{tag}:unexpected_err"),
                false,
                "transition returned Err on a legal path",
            );
            from
        }
    }
}

/// 非法转换：必须返回 Err，且自建日志条数不增。
fn expect_reject(
    report: &mut Report,
    log: &mut Vec<TransitionLog>,
    tag: &str,
    from: AgentState,
    event: AgentEvent,
) {
    let before = log.len();
    let result = transition(from, event);
    let code = match &result {
        Ok(entry) => {
            log.push(*entry);
            "none"
        }
        Err(error) => error.code,
    };
    println!(
        "REJECT={tag} | FROM={} | EVENT={} | OK={} | CODE={code} | LOG_N={}",
        from.as_str(),
        event_name(event),
        result.is_err(),
        log.len()
    );
    report.check(
        &format!("{tag}:rejected"),
        result.is_err(),
        "illegal transition returns Err",
    );
    report.check(
        &format!("{tag}:log_unchanged"),
        log.len() == before,
        "no new TransitionLog entry",
    );
}

/// D1：合法主路径 planning → executing → reflecting → executing → done。
fn d1_main_path(report: &mut Report) {
    println!("---- D1 legal main path ----");
    let mut log: Vec<TransitionLog> = Vec::new();
    let mut state = AgentState::Planning;
    let mut transitions = 0usize;
    let plan = [
        ("d1-start", AgentEvent::Start),
        ("d1-reflect-continue", AgentEvent::ReflectContinue),
        ("d1-reflect-continue-2", AgentEvent::ReflectContinue),
        ("d1-goal-reached", AgentEvent::GoalReached),
    ];
    for (tag, event) in plan {
        let before = log.len();
        state = step(report, &mut log, tag, state, event);
        if log.len() == before + 1 {
            transitions += 1;
        }
    }
    println!("LOG_N={} | TRANSITIONS={transitions}", log.len());
    report.check(
        "d1:terminal_done",
        state == AgentState::Done,
        "final state == done",
    );
    report.check(
        "d1:log_count_equals_transitions",
        transitions == 4 && log.len() == transitions,
        "log entries == transition count == 4",
    );
    report.check(
        "d1:all_states_non_terminal_before_done",
        log.iter()
            .take(3)
            .all(|entry| !entry.from.is_terminal() && !entry.to.is_terminal()),
        "planning/executing/reflecting are non-terminal",
    );
}

/// D2：awaiting_user 分支（确认 / 拒绝）与 failed 分支。
fn d2_branches(report: &mut Report) {
    println!("---- D2 awaiting_user and failed ----");
    let mut log: Vec<TransitionLog> = Vec::new();
    let mut state = step(
        report,
        &mut log,
        "d2-confirm-required-1",
        AgentState::Executing,
        AgentEvent::ConfirmRequired,
    );
    report.check(
        "d2:confirm_enters_awaiting_user",
        state == AgentState::AwaitingUser,
        "ConfirmRequired -> awaiting_user",
    );
    state = step(
        report,
        &mut log,
        "d2-user-confirmed",
        state,
        AgentEvent::UserConfirmed,
    );
    report.check(
        "d2:confirm_returns_to_executing",
        state == AgentState::Executing,
        "UserConfirmed -> executing",
    );
    state = step(
        report,
        &mut log,
        "d2-confirm-required-2",
        state,
        AgentEvent::ConfirmRequired,
    );
    state = step(
        report,
        &mut log,
        "d2-user-rejected",
        state,
        AgentEvent::UserRejected,
    );
    report.check(
        "d2:reject_enters_cancelled",
        state == AgentState::Cancelled,
        "UserRejected -> cancelled",
    );
    report.check(
        "d2:awaiting_branch_log_count",
        log.len() == 4,
        "awaiting_user branch produced 4 log entries",
    );

    let mut failed_log: Vec<TransitionLog> = Vec::new();
    let tool_failed = step(
        report,
        &mut failed_log,
        "d2-tool-failed",
        AgentState::Executing,
        AgentEvent::ToolFailed,
    );
    report.check(
        "d2:tool_failed_enters_failed",
        tool_failed == AgentState::Failed,
        "ToolFailed -> failed",
    );
    let plan_rejected = step(
        report,
        &mut failed_log,
        "d2-plan-rejected",
        AgentState::Planning,
        AgentEvent::PlanRejected,
    );
    report.check(
        "d2:plan_rejected_enters_failed",
        plan_rejected == AgentState::Failed,
        "PlanRejected -> failed",
    );
    report.check(
        "d2:failed_branch_log_count",
        failed_log.len() == 2,
        "failed branch produced 2 log entries",
    );
    report.diff(
        "d2:no_budget_events",
        "architecture says executing->failed on step/credit exhaustion, but AgentEvent has only ToolFailed/PlanRejected reaching failed; no StepBudget/BudgetExhausted event exists",
    );
}

/// D3：非法转换必须拒绝且不写日志。
fn d3_illegal(report: &mut Report) {
    println!("---- D3 illegal transitions ----");
    let mut log: Vec<TransitionLog> = Vec::new();
    let cases = [
        ("d3-done-start", AgentState::Done, AgentEvent::Start),
        (
            "d3-cancelled-goal-reached",
            AgentState::Cancelled,
            AgentEvent::GoalReached,
        ),
        ("d3-failed-cancel", AgentState::Failed, AgentEvent::Cancel),
        (
            "d3-awaiting-user-goal-reached",
            AgentState::AwaitingUser,
            AgentEvent::GoalReached,
        ),
    ];
    for (tag, from, event) in cases {
        expect_reject(report, &mut log, tag, from, event);
    }
    report.check(
        "d3:terminal_cancel_rejected",
        transition(AgentState::Done, AgentEvent::Cancel).is_err(),
        "done + Cancel is rejected because done is terminal",
    );
    report.check(
        "d3:no_log_growth",
        log.is_empty(),
        "illegal transitions never append to TransitionLog",
    );
}

/// 正常装配输入：五分区各给一小段内容。
fn base_context_input() -> ContextInput {
    ContextInput {
        system: "system: read-only verification, no network, no model call.".to_owned(),
        brief: "brief: verify five-partition budget assembly and compression order.".to_owned(),
        observations: vec![ObservationView {
            step: 1,
            tool: "echo".to_owned(),
            status: "ok".to_owned(),
            code: None,
            text: "observation payload ".repeat(100),
        }],
        retrieval: vec![
            RetrievalView {
                source_id: "src-1".to_owned(),
                text: "retrieval snippet ".repeat(60),
            },
            RetrievalView {
                source_id: "src-2".to_owned(),
                text: "retrieval snippet ".repeat(50),
            },
        ],
        output_reserve_bytes: 4096,
    }
}

/// 极简 JSON 结构检查：括号配平 + 字符串闭合（只用于演示截断是否破坏结构）。
fn json_balanced(text: &str) -> bool {
    let mut stack: Vec<char> = Vec::new();
    let mut in_string = false;
    let mut escaped = false;
    for ch in text.chars() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' | '[' => stack.push(ch),
            '}' => {
                if stack.pop() != Some('{') {
                    return false;
                }
            }
            ']' => {
                if stack.pop() != Some('[') {
                    return false;
                }
            }
            _ => {}
        }
    }
    !in_string && stack.is_empty()
}

/// 构造一段超过工具观察配额的合法 JSON。
fn oversized_json() -> String {
    let mut text = String::from("{\"nodes\":[");
    for index in 0..3200usize {
        if index > 0 {
            text.push(',');
        }
        text.push_str(&format!(
            "{{\"id\":\"n{index}\",\"title\":\"node {index}\",\"body\":\"body text for node {index}\"}}"
        ));
    }
    text.push_str("]}");
    text
}

/// D4：五分区预算装配 + 超限压缩路径。
fn d4_context(report: &mut Report) {
    println!("---- D4 context five-partition budget ----");
    let budget = ContextBudget::default();
    println!(
        "BUDGET | MAX_TOKENS={} | MAX_BYTES={}",
        budget.max_context_tokens,
        budget.max_context_bytes()
    );
    let input = base_context_input();
    match assemble(&input, &budget) {
        Ok(view) => {
            for usage in &view.usage {
                println!(
                    "BUDGET | PART={} | QUOTA={} | USED={} | OVER={} | RATIO={}",
                    usage.partition.as_str(),
                    usage.quota,
                    usage.used,
                    usage.used > usage.quota,
                    usage.partition.ratio()
                );
            }
            println!(
                "BUDGET | BYTES_USED={} | TRUNCATED={} | TOTAL_OVER={} | MAX_BYTES={}",
                view.bytes_used,
                view.truncated,
                view.bytes_used > budget.max_context_bytes(),
                budget.max_context_bytes()
            );
            report.check(
                "d4:assemble_five_partitions",
                view.usage.len() == Partition::ALL.len(),
                "assemble returns 5 PartitionUsage entries",
            );
            report.check(
                "d4:assemble_within_total",
                view.bytes_used <= budget.max_context_bytes(),
                "bytes_used <= max_context_bytes",
            );
            report.check(
                "d4:assemble_not_truncated",
                !view.truncated,
                "normal assembly does not truncate",
            );
            report.check(
                "d4:assemble_partitions_within_quota",
                view.usage.iter().all(|usage| usage.used <= usage.quota),
                "every partition used <= quota",
            );
            report.check(
                "d4:output_reserve_used",
                view.usage[4].partition == Partition::OutputReserve
                    && view.usage[4].used == input.output_reserve_bytes as u64,
                "output_reserve.used == input.output_reserve_bytes",
            );
        }
        Err(error) => {
            println!(
                "BUDGET | ASSEMBLE_ERR={} | FIELD={:?}",
                error.code, error.field
            );
            report.check(
                "d4:assemble_ok",
                false,
                "normal assembly unexpectedly returned Err",
            );
        }
    }

    let mut over = base_context_input();
    over.observations = vec![ObservationView {
        step: 2,
        tool: "echo".to_owned(),
        status: "ok".to_owned(),
        code: None,
        text: "x".repeat(200_000),
    }];
    let quotas = budget.quotas();
    println!(
        "BUDGET | OBS_QUOTA={} | OBS_INPUT_BYTES={}",
        quotas[Partition::ToolObservation.index()],
        over.observations[0].text.len()
    );
    match assemble(&over, &budget) {
        Ok(view) => {
            println!(
                "BUDGET | OVER_LIMIT_ASSEMBLE=ok | TRUNCATED={} | BYTES_USED={}",
                view.truncated, view.bytes_used
            );
            report.check(
                "d4:assemble_rejects_overflow",
                false,
                "assemble accepted an over-quota tool observation",
            );
        }
        Err(error) => {
            println!(
                "BUDGET | OVER_LIMIT_ASSEMBLE=err | CODE={} | FIELD={:?} | TRUNCATED=false",
                error.code, error.field
            );
            report.check(
                "d4:assemble_rejects_overflow",
                error.code == CTX_TOTAL_INSUFFICIENT,
                "assemble rejects over-quota observation with ctx.total_insufficient",
            );
        }
    }
    report.diff(
        "d4:assemble_has_no_compression",
        "assemble() rejects over-quota observations instead of compressing; compression exists only in plan_compression()/compress() and is not wired into assemble()",
    );

    match plan_compression(&over, &budget) {
        Ok(plan) => {
            for record in &plan.records {
                println!(
                    "COMPRESS_PLAN | PART={} | ACTION={:?} | BEFORE={} | AFTER={}",
                    record.partition.as_str(),
                    record.action,
                    record.before,
                    record.after
                );
            }
            report.check(
                "d4:plan_marks_tool_observation",
                plan.records.iter().any(|record| {
                    record.partition == Partition::ToolObservation
                        && record.action == CompressAction::Truncate
                }),
                "plan_compression marks tool_observation as Truncate",
            );
            match compress(&over, &budget, &plan) {
                Ok(view) => {
                    println!(
                        "COMPRESS | TRUNCATED={} | BYTES_USED={} | OBS_USED={} | OBS_QUOTA={}",
                        view.truncated, view.bytes_used, view.usage[2].used, view.usage[2].quota
                    );
                    report.check(
                        "d4:compress_truncated",
                        view.truncated && !view.records.is_empty(),
                        "compress path is triggered (truncated=true)",
                    );
                    report.check(
                        "d4:compress_within_budget",
                        view.bytes_used <= budget.max_context_bytes(),
                        "compressed view stays within max_context_bytes",
                    );
                    report.check(
                        "d4:compress_shrinks_observation",
                        view.observations[0].text.len() < over.observations[0].text.len(),
                        "observation text is shortened",
                    );
                    report.check(
                        "d4:compress_observation_quota",
                        view.usage[2].used <= view.usage[2].quota,
                        "compressed observation fits its quota",
                    );
                }
                Err(error) => {
                    println!("COMPRESS | ERR={} | FIELD={:?}", error.code, error.field);
                    report.check(
                        "d4:compress_truncated",
                        false,
                        "compress unexpectedly returned Err",
                    );
                }
            }
        }
        Err(error) => {
            println!(
                "COMPRESS_PLAN | ERR={} | FIELD={:?}",
                error.code, error.field
            );
            report.check(
                "d4:plan_marks_tool_observation",
                false,
                "plan_compression unexpectedly returned Err",
            );
        }
    }

    let json = oversized_json();
    let mut json_input = base_context_input();
    json_input.observations = vec![ObservationView {
        step: 3,
        tool: "json_echo".to_owned(),
        status: "ok".to_owned(),
        code: None,
        text: json.clone(),
    }];
    println!(
        "JSON | INPUT_BYTES={} | INPUT_BALANCED={}",
        json.len(),
        json_balanced(&json)
    );
    match plan_compression(&json_input, &budget) {
        Ok(plan) => match compress(&json_input, &budget, &plan) {
            Ok(view) => {
                let compressed = &view.observations[0].text;
                println!(
                    "JSON | OUTPUT_BYTES={} | OUTPUT_BALANCED={} | TRUNCATED={}",
                    compressed.len(),
                    json_balanced(compressed),
                    view.truncated
                );
                report.check(
                    "d4:json_input_is_valid",
                    json_balanced(&json),
                    "oversized input JSON is structurally valid before compression",
                );
                report.check(
                    "d4:json_compression_triggered",
                    view.truncated && compressed.len() < json.len(),
                    "compression actually truncated the JSON observation",
                );
                report.check(
                    "d4:json_structure_broken",
                    !json_balanced(compressed),
                    "measured: truncation breaks JSON structure (implementation has no JSON guard)",
                );
            }
            Err(error) => {
                println!(
                    "JSON | COMPRESS_ERR={} | FIELD={:?}",
                    error.code, error.field
                );
                report.check(
                    "d4:json_compression_triggered",
                    false,
                    "compress unexpectedly returned Err for JSON input",
                );
            }
        },
        Err(error) => {
            println!("JSON | PLAN_ERR={} | FIELD={:?}", error.code, error.field);
            report.check(
                "d4:json_compression_triggered",
                false,
                "plan_compression unexpectedly returned Err for JSON input",
            );
        }
    }
    report.diff(
        "d4:json_not_protected",
        "architecture.md forbids truncating JSON, but compress() truncates observation text by byte quota without any JSON detection; measured structure is broken",
    );
}

fn main() {
    println!("AGENT_STATE_CHECK | CONTRACT_VERSION={AGENT_CONTRACT_VERSION}");
    let mut report = Report::new();
    d1_main_path(&mut report);
    d2_branches(&mut report);
    d3_illegal(&mut report);
    d4_context(&mut report);
    report.diff(
        "runner:transition_unused",
        "runner.rs never calls transition(); AgentTrace.transition_log is initialized empty and never appended, so runtime state changes bypass TransitionLog",
    );
    println!("DIFF_COUNT={}", report.diffs);
    println!("SUMMARY pass={} fail={}", report.pass, report.fail);
    if report.fail > 0 {
        std::process::exit(1);
    }
}
