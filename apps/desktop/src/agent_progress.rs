//! Agent 运行控制：取消信号、进度事件与运行标识。
//!
//! AgentRunControl 是宿主层唯一同时被四条 Agent 路径（本地、工具循环、单/多 Agent、
//! 缺口分析）共享的控制句柄。它不持有业务状态，只做三件事：
//!
//! 1. 暴露 run_id，供审计落盘与取消校验使用；
//! 2. 暴露取消信号（Arc<AtomicBool>），供状态机 CancelSignal 与模型调用轮询复用；
//! 3. 把阶段进度通过 agent://progress 事件推给前端。
//!
//! 进度事件只是可观测性通道：推送失败一律静默忽略，绝不让 Agent 运行因 UI 通道
//! 异常而中断。

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

/// 前端监听的进度事件名；与 ui/app.js 的 listen("agent://progress", …) 对应。
pub const AGENT_PROGRESS_EVENT: &str = "agent://progress";

/// 推给前端的一条进度记录。
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AgentProgressPayload {
    /// 运行标识。
    pub run_id: String,
    /// 阶段：starting / planning / executing / answering / connecting /
    /// scanning / completed / cancelled。
    pub phase: String,
    /// 当前角色，例如「协调员」「计划器」「资料研究员」。
    pub role: String,
    /// 面向用户的一句话说明。
    pub label: String,
    /// running / done / cancelled。
    pub status: String,
    /// 自运行开始的毫秒数；前端据此续接本地计时器。
    pub elapsed_ms: u64,
}

/// 单次 Agent 运行的控制句柄；可跨线程克隆。
#[derive(Clone)]
pub struct AgentRunControl {
    run_id: String,
    cancelled: Arc<AtomicBool>,
    app: Option<AppHandle>,
    started_at: Instant,
}

impl AgentRunControl {
    /// 新建控制句柄。app 为 None 时进度事件不推送（单元测试与无窗口场景）。
    pub fn new(run_id: String, cancelled: Arc<AtomicBool>, app: Option<AppHandle>) -> Self {
        Self {
            run_id,
            cancelled,
            app,
            started_at: Instant::now(),
        }
    }

    /// 运行标识。
    pub fn run_id(&self) -> &str {
        &self.run_id
    }

    /// 是否已被用户取消。
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// 取消信号的共享句柄；交给 sc-agent 的 CancelSignal 实现复用同一原子位。
    pub fn cancellation(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.cancelled)
    }

    /// 自运行开始的毫秒数。
    pub fn elapsed_ms(&self) -> u64 {
        u64::try_from(self.started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    /// 推送一条进度事件；无宿主或推送失败时静默忽略。
    pub fn emit(&self, phase: &str, role: &str, label: &str, status: &str) {
        let Some(app) = self.app.as_ref() else {
            return;
        };
        let payload = AgentProgressPayload {
            run_id: self.run_id.clone(),
            phase: phase.to_owned(),
            role: role.to_owned(),
            label: label.to_owned(),
            status: status.to_owned(),
            elapsed_ms: self.elapsed_ms(),
        };
        let _ = app.emit(AGENT_PROGRESS_EVENT, payload);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn control() -> AgentRunControl {
        AgentRunControl::new(
            "run-test".to_owned(),
            Arc::new(AtomicBool::new(false)),
            None,
        )
    }

    #[test]
    fn exposes_run_id_and_live_cancellation() {
        let cancelled = Arc::new(AtomicBool::new(false));
        let control = AgentRunControl::new("run-1".to_owned(), Arc::clone(&cancelled), None);
        assert_eq!(control.run_id(), "run-1");
        assert!(!control.is_cancelled());
        cancelled.store(true, Ordering::SeqCst);
        assert!(control.is_cancelled());
        assert!(control.cancellation().load(Ordering::SeqCst));
    }

    #[test]
    fn emit_without_app_handle_is_a_no_op() {
        let control = control();
        control.emit("planning", "计划器", "正在拆解任务", "running");
    }

    #[test]
    fn payload_uses_camel_case_for_the_ui() {
        let payload = AgentProgressPayload {
            run_id: "run-2".to_owned(),
            phase: "executing".to_owned(),
            role: "资料研究员".to_owned(),
            label: "检索本地知识".to_owned(),
            status: "running".to_owned(),
            elapsed_ms: 1_234,
        };
        let value = serde_json::to_value(&payload).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(value["runId"], "run-2");
        assert_eq!(value["elapsedMs"], 1_234);
        assert_eq!(value["role"], "资料研究员");
        assert!(value.get("run_id").is_none());
    }

    #[test]
    fn cloned_control_shares_the_same_cancellation_flag() {
        let control = control();
        let clone = control.clone();
        control.cancellation().store(true, Ordering::SeqCst);
        assert!(clone.is_cancelled());
    }
}
