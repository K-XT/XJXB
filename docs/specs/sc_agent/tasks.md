# T-20 任务清单（sc-agent 运行时首个切片：状态机 + 计划生成 + 工具循环）

> 输入：`docs/specs/sc_agent/spec.md`（598 行；54 `AG-E` / 14 `AG-A` / 20 `AG-Q` 全采信推荐 A / 12 `AG-G`）、`docs/specs/sc_agent/design.md`（758 行；7 态 + 10 显式边 + 取消边；`src 593≤600`、`tests 490≤500`、49 个 `ag_`；RT-11 夹具 5 文件）。
> 只读上游：`docs/specs/sc_tools/tasks.md`、`docs/specs/sc_tools/kp_match/tasks.md`（任务卡模式）、`docs/specs/workspace_skeleton/spec.md` §5.2.1-3、`docs/development.md` RT-11（第 **180** 行）、`docs/todo.md` 第 **80** 行、`scripts/check_repo_hygiene.py` 第 **17** 行、`crates/sc-agent/{src/lib.rs,Cargo.toml}`。
> 本文只做**任务规划**：不写 `.rs`、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate。
> 规模：**6 组 / 19 步 / ≤300 行**；`src 593≤600`、`tests 490≤500`、`ag_ 49`（非 ignore **47≥24**）、`lib.rs 48`。

## 0. 执行口径

### 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-agent/src/{types,state,plan,loop,ports,errors}.rs` | 行数见 0.2；只 6 个文件，不建 `src/mod.rs`（crate root 唯一） |
| 允许改写 | `crates/sc-agent/src/lib.rs` | 保留原 3 行 `//!`；终值 ≤**48** 行 |
| 允许单点改 | `scripts/check_repo_hygiene.py` **第 17 行** | 差集字面量追加 `"sc-agent"`；`ENTRY_MAX_LINES=15`/`BUSINESS_KEYWORDS`/`check_skeleton_size` 函数体不动 |
| 允许新增 | `crates/sc-agent/tests/{support/mod.rs,ag_state,ag_plan,ag_loop,ag_guard,ag_rt11,ag_perf}.rs` | 行数见 0.2；全部 `ag_` 前缀 |
| 允许新增 | `fixtures/replay/rt11/` **5 文件** | 人工一次性冻结、运行期只读；格式见 4.2 |
| 允许新增 | `docs/specs/sc_agent/tasks.md`、`report.md` | 本文与组 5 报告 |
| 允许回填 | `docs/todo.md` **第 80 行** | 仅状态与进度列 |
| 禁止 | `crates/sc-agent/Cargo.toml`、根 `Cargo.toml`、`Cargo.lock` | 零 diff；内部 2 条边、外部 0、无 `[dev-dependencies]` |
| 禁止 | `scripts/verify_deps.py`、`scripts/scverify/contracts.py`、其余 `scripts/**` | 零 diff；`EXPECTED_ALLOWED_EDGE_COUNT=21`/成员 9/`FROZEN_CONTRACT_SHA256` 不变 |
| 禁止 | `crates/**`（除 `sc-agent`）、`fixtures/web|docs|images|kp|tree|framework`、其它 `docs/**` | T-14/15/17/18/19 产物零改；冲突只登记 |
| 禁止引入 | `serde`/`serde_json`/`reqwest`/`tempfile`/`rand`/`ulid`/`tracing`/`anyhow`/`thiserror` | 含 dev-dependencies；摘要用 FNV-1a-64 自实现 |

### 0.2 预算（硬）

- **`src 593 ≤ 600`**：`lib 48 + types 140 + state 80 + plan 60 + loop 125 + ports 50 + errors 90`；不含 `tests`；单文件不超卡内上限。
- **`tests 490 ≤ 500`**：`support 75 + ag_state 100 + ag_plan 62 + ag_loop 92 + ag_guard 103 + ag_rt11 42 + ag_perf 16`。
- **用例 49**：状态 10 / 计划 6 / 循环 9 / 守卫 19 / RT-11 3 / 性能 2；非 ignore **47 ≥ 24**；全部 `ag_` 前缀，`tl_`/`tlk_`/`kpm_`/`tr_`/`idx_`/`si_` 计数 0。
- **纪律**：超限只允许**同文件压缩**（合并同构分支、删临时变量、`///` 降为模块级），**不得删断言、不得改上限、不得把业务塞进 `lib.rs`**；仍超限即 `AG-A-13` 未通过并如实登记（吸取 T-17 `tests 563>420`）。

### 0.3 固化口径（唯一表，实现期不得另立）

| 项 | 口径 |
| --- | --- |
| 状态/事件 | 7 态封闭：`planning/executing/reflecting/awaiting_user/done/failed/cancelled`；11 事件；10 条显式边 + 取消通用边（4 非终态），`awaiting_user→cancelled` 已含 T-10，实现合法边 **13** 条 |
| 模块落位 | `AgentState` 定义于 `types.rs`、`state.rs` re-export（避免 `types↔state` 循环）；`TerminationReason`/`AgentError` 同置 `errors.rs`（叶子）；`PortSet` 与 4 个 trait 同置 `ports.rs`；`types` 单向依赖 `errors`，`ports` 单向依赖 `types` |
| 端口 | `GatewayPort`/`ToolPort`/`BudgetPort`/`ClockPort` + `CancelSignal`；`sc-agent` 不命名 `sc-gateway`/`sc-store`/`sc-parser`/`sc-index` 类型 |
| 错误码 | `agent.*` 恰 **10** 个：入口 3（`empty_goal`/`invalid_config`/`plan_too_long`）+ 失败终止 7；不设第 11 个，不借用 `parse.*`/`image.*`/`kpm.*`/`tree.*`/`idx.*` |
| 计数 | 步 = 已执行工具调用（1 基，`seq` 无空洞）；模型回合与计划不占步；`rounds ≥ steps`；`reflecting` 只在回合末判定 |
| 确定性 | 同输入下轨迹逐字节相同；`Args` 用 `Vec` 保序；FNV-1a-64 单遍；禁 `HashMap` 迭代参与摘要、禁时钟/随机/线程调度 |
| 上限 | `max_steps=12`、`max_rounds=12`、`max_observation_chars=20_000`、`max_observation_blocks=200`、`max_trace_bytes=262_144`、`reflect_every=3`、`max_consecutive_failures=2`；越界拒绝不夹紧 |
| 零副作用 | 零网络、零写盘、零持久化、零 `db.*`、零 `decision_log`；测试仅 `std::fs::read_to_string` 读夹具（不算写盘） |
| 夹具 | `fixtures/replay/rt11/` 5 文件行式 DSL（`# round: N` 分节、`plan`/`call`/`final`）；只读冻结，不得由被测实现生成或为凑断言改写 |

### 0.4 组链、中间态与门

1. 组链固定：组 0 → 1 → 2 → 3 → 4 → 5，不跳组、不并行改写同一文件；`mod`/`pub use` 随文件所属组逐步追加（1.2 临时接线，1.3 完成公开面，组 2/3 逐组追加）。
2. 组 1–3 **每步** `cargo check -p sc-agent --all-targets` 退出 0 为门；1.2–3.2 允许 `dead_code`（已声明未调用），3.3 后 `never used=0`，**不得用 `#[allow(dead_code)]` 掩盖**。
3. 组 1.1 **先改脚本再接业务代码**（design R-10）：此后 `check_repo_hygiene` 保持绿（`checked=5`）；若仍报 `sc-agent` 入口超限，只查脚本与文件归属，**不得回退常量或删断言**。
4. 组 1–4 允许新建 `fixtures/replay/rt11/` 5 文件（只读资产，不计入 `src`/`tests` 预算）；运行前后 `git status --short fixtures/` 只允许该目录新增。

## 1. 组 0 · 前置只读（1 步）

组判据：基线输出与卡内一致并记入执行记录；**0 行改动**。

### 0.1 基线只读核对（0 行改动）

- **文件**：只读 `docs/specs/sc_agent/{spec,design}.md`、`crates/sc-agent/{src/lib.rs,Cargo.toml}`、`scripts/{check_repo_hygiene.py,verify_deps.py,scverify/contracts.py}`、`fixtures/`、`docs/{todo.md,development.md}`；**行数上限**：0 行。
- **职责**：锁定 HEAD/工作区、`lib.rs` 3 行、依赖 2 条 0 外部、`tests/` 与 `fixtures/replay/` 缺失、第 17 行含 `sc-agent`（`checked=6`）、`AG-E` 54 条、`todo.md` 第 80 行、RT-11 口径（第 180 行）、无 `ToolSpec` 注册表。
- **关键签名**：无（本步不写代码）。
- **验证命令**：`git log --oneline -1`；`git status --short`；`wc -l crates/sc-agent/src/lib.rs docs/specs/sc_agent/{spec,design}.md`；`sed -n '9,14p' crates/sc-agent/Cargo.toml`；`ls crates/sc-agent/tests 2>/dev/null || echo absent`；`ls fixtures/replay 2>/dev/null || echo absent`；`sed -n '17p' scripts/check_repo_hygiene.py`；`python3 -B scripts/check_repo_hygiene.py | tail -2`；`python3 -B scripts/verify_deps.py | tail -3`；`grep -cE '^\| AG-E-' docs/specs/sc_agent/spec.md`；`sed -n '80p;180p' docs/todo.md docs/development.md`；`grep -rn 'ToolSpec' crates/ | wc -l`。
- **判据**：HEAD `2de193e`（或用户确认的等价基线）；`lib.rs=3`、`spec=598`、`design=758`；依赖仅 `sc-core`/`sc-tools` 且无 `[dev-dependencies]`；`tests/` 与 `fixtures/replay/` 均不存在；第 17 行差集含 `sc-agent` 且 `checked=6 violations=0`；`verify_deps` `unlisted=0 stale=0 allowed=21 actual=21`；`AG-E=54`；第 80 行为 T-20「未开始 0%」；第 180 行为 RT-11（≤12 步/无同工具同参/终态 `done`）；`ToolSpec` 命中 0。

## 2. 组 1 · 门禁与公开面（3 步）

依赖组 0；预算 `errors 90 + types 140 + lib 48`；组判据：三步各 `cargo check` 退出 0，`src` 累计 ≤278，`hygiene checked=5`。

### 1.1 单点移除骨架期 `sc-agent`（脚本 1 行）

- **文件**：`scripts/check_repo_hygiene.py` 第 17 行；**行数上限**：1 行改动。
- **职责**：差集字面量 `{"sc-core", "sc-ingest", "sc-tools"}` → `{"sc-core", "sc-ingest", "sc-tools", "sc-agent"}`；断言函数与 `ENTRY_MAX_LINES` 保留。
- **关键签名**：不改 Python 函数签名；不改 `contracts.py`/`verify_deps.py`/`Cargo.toml`/`Cargo.lock`。
- **验证命令**：`git diff --stat scripts/check_repo_hygiene.py`；`sed -n '17p' scripts/check_repo_hygiene.py`；`python3 -B scripts/check_repo_hygiene.py | tail -3`；`cargo check -p sc-agent --all-targets`。
- **判据**：diff 恰 `1 insertion(+), 1 deletion(-)`；第 17 行含 `"sc-agent"`；`passed=8 failed=0`、`entries=9 checked=5 violations=0`；`ENTRY_MAX_LINES=15` 与函数体零 diff；check 退出 0。

### 1.2 `types.rs` + `errors.rs`（临时接线）

- **文件**：`crates/sc-agent/src/types.rs`、`src/errors.rs`、`src/lib.rs`；**行数上限**：types ≤140、errors ≤90、lib 临时 ≤10。
- **职责**：值类型（`RuntimeConfig` 7 字段 + `Default`/`validate`、`RunInput`、`AgentState` 7 变体、`AgentTrace`/`AgentStep`/`Observation`、`Plan`/`PlanStep`/`PlanDraft`、`ToolCall`/`Args`/`ArgValue`、`TraceBudget`/`PendingCall`/`BlockedCall`/`ReflectRecord`）；错误（`AgentError{code,field,detail}`、10 个 `agent.*` 常量、`TerminationReason` 10 值 + `as_str`、`code_of`、`redact_detail` ≤32+`…`）。
- **关键签名**：`impl Default for RuntimeConfig`；`fn validate(&self) -> Result<(), AgentError>`；`pub enum AgentState { Planning, Executing, Reflecting, AwaitingUser, Done, Failed, Cancelled }` + `is_terminal`/`as_str`；`pub struct AgentError { pub code: &'static str, pub field: Option<String>, pub detail: Option<String> }`；`pub enum TerminationReason { GoalReached, AwaitingUser, Cancelled, StepBudgetExhausted, BudgetExhausted, ToolUnregistered, InvalidTransition, Timeout, UpstreamFailed, TraceLimit }`；`pub fn redact_detail(raw: &str) -> Option<String>`；`pub fn code_of(t: TerminationReason) -> &'static str`。
- **验证命令**：`wc -l crates/sc-agent/src/{types,errors,lib}.rs`；`grep -c 'pub const AGENT_' crates/sc-agent/src/errors.rs`；`grep -n 'GoalReached\|TraceLimit' crates/sc-agent/src/errors.rs`；`grep -nE 'serde|serde_json|HashMap|Instant|SystemTime|rand|Ulid' crates/sc-agent/src/{types,errors}.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：`types ≤140`、`errors ≤90`；`agent.*` 常量恰 **10**、`TerminationReason` 恰 **10** 变体；`detail` 截断 ≤32 码位 + `…`；无 serde/HashMap/时钟/随机；`lib.rs` 仅 `mod types; mod errors;` + 最小 `pub use`（1.3 完成）；check 退出 0（允许 `dead_code`）。

### 1.3 `lib.rs` 公开面接线

- **文件**：`crates/sc-agent/src/lib.rs`；**行数上限**：本步 ≤30（终值 48）。
- **职责**：保留原 3 行 `//!`；`mod types; mod errors;`、`pub use types::{…}`、`pub use errors::{AgentError, TerminationReason, AGENT_*}`、`pub const AGENT_CONTRACT_VERSION: u32 = 1`；不提前声明 `state/plan/ports/loop`。
- **关键签名**：`pub const AGENT_CONTRACT_VERSION: u32 = 1;`；从 crate 根可达 `RuntimeConfig`/`RunInput`/`AgentTrace`/`AgentStep`/`Observation`/`Plan`/`PlanStep`/`ToolCall`/`Args`/`ArgValue`/`AgentState`/`AgentError`/`TerminationReason`/10 个码常量。
- **验证命令**：`wc -l crates/sc-agent/src/lib.rs`；`grep -n '^//! ' crates/sc-agent/src/lib.rs`；`grep -n '^mod \|^pub use ' crates/sc-agent/src/lib.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：前 3 行与基线逐字节相同；≤30；`mod state|plan|ports|loop` 命中 0；公开面自洽、`AGENT_CONTRACT_VERSION==1`；check 退出 0；hygiene 仍 `checked=5`。

## 3. 组 2 · 状态机（2 步）

依赖组 1；预算 `state 80`；组判据：两步各 `cargo check` 退出 0，`state.rs ≤80`，7 态/10 边/非法边拒绝齐备。

### 2.1 `state.rs` + 转移表与非法边测试缝

- **文件**：`crates/sc-agent/src/state.rs`、`src/lib.rs`（追加 `mod state;` + `pub use`）；**行数上限**：state ≤80、lib 本步 ≤14。
- **职责**：`AgentEvent` 11 变体、`FailureKind` 7 变体、`ReflectReason`/`ReflectExit`、`TransitionLog{from,to,event,steps_after,plan_seq,reflect_reason,reflect_exit}`、`transition(from, &event) -> Result<AgentState, AgentError>`（10 显式边 + 取消通用边）、`legal_edges()` 单点表（供测试双向遍历）、终态冻结。
- **关键签名**：`pub fn transition(from: AgentState, event: &AgentEvent) -> Result<AgentState, AgentError>`；`#[doc(hidden)] pub fn legal_edges() -> &'static [(AgentState, AgentEvent, AgentState)]`；`pub use crate::types::AgentState;`。
- **验证命令**：`wc -l crates/sc-agent/src/state.rs`；`grep -c '=>' crates/sc-agent/src/state.rs`；`grep -n 'legal_edges' crates/sc-agent/src/state.rs`；`grep -nE 'Instant|SystemTime|rand|HashMap' crates/sc-agent/src/state.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤80；`AgentEvent` 恰 **11** 变体、`FailureKind` 恰 **7**；`legal_edges()` 恰 **10** 条显式边；`Cancel` 对 `planning/executing/reflecting/awaiting_user` 均返回 `Cancelled`；白名单外返回 `Err(agent.invalid_transition)` 且 `field` 为边名；终态收到任何事件均 `Err` 且不改源态；无时钟/随机/哈希迭代；check 退出 0。

### 2.2 组 2 编译门

- **文件**：`crates/sc-agent/src/{state,types,errors,lib}.rs`；**行数上限**：0 行改动。
- **职责**：编译门 + 状态面静态检索 + 行数核对。
- **关键签名**：无新增。
- **验证命令**：`cargo check -p sc-agent --all-targets`；`wc -l crates/sc-agent/src/{lib,types,errors,state}.rs | tail -1`；`grep -rnE 'unwrap\(|expect\(|panic!|unreachable!' crates/sc-agent/src`；`grep -rn 'db\.\|decision_log\|std::fs\|std::net' crates/sc-agent/src`；`cargo check -p sc-agent --all-targets 2>&1 | grep -c 'never used'`。
- **判据**：check 退出 0；`src` 累计 ≤290；`unwrap/expect/panic!/unreachable!` 命中 0；网络/写盘/库调用命中 0；`never used` 允许存在（3.3 归零）。

## 4. 组 3 · 计划 / 循环 / 端口（4 步）

依赖组 2；预算 `plan 60 + ports 50 + loop 125`；组判据：四步各 `cargo check` 退出 0，`src` ≤593，`never used=0`。

### 3.1 `plan.rs`（计划校验与摘要）

- **文件**：`crates/sc-agent/src/plan.rs`、`src/lib.rs`（追加 `mod plan;` + `pub use`）；**行数上限**：plan ≤60、lib 本步 ≤18。
- **职责**：`PlanDraft`→`Plan` 校验（`steps ≤ max_steps`、`seq` 连续、`intent` 非空 ≤200、`target_tool` 已注册）、重规划只读替换与 `plan_seq` 递增、`plan_digest`（FNV-1a-64，16 hex）。
- **关键签名**：`pub fn validate_plan(draft: &PlanDraft, cfg: &RuntimeConfig, catalog: &ToolCatalog) -> Result<Plan, AgentError>`；`pub fn plan_digest(plan: &Plan) -> PlanDigest`；`pub fn next_plan(prev: &Plan, draft: &PlanDraft, plan_seq: u16) -> Result<Plan, AgentError>`。
- **验证命令**：`wc -l crates/sc-agent/src/plan.rs`；`grep -n 'pub fn validate_plan\|pub fn plan_digest\|pub fn next_plan' crates/sc-agent/src/plan.rs`；`grep -nE 'fnv|0x100000001b3|source_parse|kp_extract|kp_match|tree_plan_attach' crates/sc-agent/src/plan.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤60；超长 → `Err(agent.plan_too_long, field="steps")`；`intent >200`/`seq` 断裂/未知 `target_tool` → `agent.invalid_config` + 字段；`plan_digest` 固定 16 hex、同输入同值；源码**无**固定工具序列模板（7 个工具名仅经 `ToolCatalog` 匹配，字面量命中 0）；check 退出 0。

### 3.2 `ports.rs`（四端口 + `PortSet`）

- **文件**：`crates/sc-agent/src/ports.rs`、`src/lib.rs`（追加 `mod ports;` + `pub use`）；**行数上限**：ports ≤50、lib 本步 ≤24。
- **职责**：`GatewayPort`/`GatewayRequest`/`GatewayReply`/`GatewayFault`、`ToolPort`/`ToolCatalog`/`ToolMeta`/`RawToolOutcome`、`BudgetPort`/`BudgetVerdict`、`ClockPort`/`CancelSignal`、`PortSet`；不含任何 Mock 实现。
- **关键签名**：`pub trait GatewayPort { fn round(&mut self, req: &GatewayRequest<'_>) -> Result<GatewayReply, GatewayFault>; }`；`pub trait ToolPort { fn catalog(&self) -> &ToolCatalog; fn call(&mut self, name: &str, args: &Args) -> RawToolOutcome; }`；`pub trait BudgetPort { fn precheck(&mut self, run_id: &str, step: u8) -> BudgetVerdict; }`；`pub trait ClockPort { fn expired(&self, run_id: &str, round: u8, step: u8) -> bool; }`；`pub trait CancelSignal { fn is_cancelled(&self) -> bool; }`；`pub struct PortSet<'a> { gateway, tools, budget, clock, cancel }`。
- **验证命令**：`wc -l crates/sc-agent/src/ports.rs`；`grep -c 'pub trait' crates/sc-agent/src/ports.rs`；`grep -nE 'sc_gateway|sc_store|sc_parser|sc_index|Mock' crates/sc-agent/src/ports.rs`；`grep -nE 'fn round|fn catalog|fn call|fn precheck|fn expired|fn is_cancelled' crates/sc-agent/src/ports.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤50；恰 **4** 个业务 trait + `CancelSignal`；`PortSet` 5 字段；无 `sc-gateway`/`sc-store`/`sc-parser`/`sc-index`/`Mock` 引用；`RawToolOutcome` 覆盖 `Ok{code,text,blocks}`/`Err{code,detail,field}`；check 退出 0。

### 3.3 `loop.rs`（入口 + 主循环 + 观察投影）

- **文件**：`crates/sc-agent/src/loop.rs`、`src/lib.rs`（追加 `mod loop;` + `pub use loop::{Agent, AgentOutcome, UserDecision}`）；**行数上限**：loop ≤125、lib 终值 48。
- **职责**：`Agent::new/run/resume`；入口校验（目标/配置/四端口/清单非空）→ `planning` → 回合循环（选择→预算预检→单次调用→观察→继续/终止）；重复调用阻断、串行 `max_inflight=1`、`reflect_every`/连续失败触发、步/轮/轨迹上限、5 个取消检查点、`awaiting_user` 挂起恢复、观察截断（`max_observation_chars`/`blocks`）与 `TraceBudget` 扣减。
- **关键签名**：`pub fn new(config: RuntimeConfig) -> Result<Agent, AgentError>`；`pub fn run(&self, input: &RunInput<'_>, ports: &mut PortSet<'_>) -> AgentOutcome`；`pub fn resume(&self, trace: AgentTrace, decision: UserDecision, ports: &mut PortSet<'_>) -> AgentOutcome`；内部 `select`/`invoke_once`/`project_observation`/`append_step`/`finish`。
- **验证命令**：`wc -l crates/sc-agent/src/loop.rs crates/sc-agent/src/lib.rs`；`grep -n 'pub fn new\|pub fn run\|pub fn resume' crates/sc-agent/src/loop.rs`；`grep -nE 'retry|sleep|Instant::now|SystemTime::now|std::fs|db\.|decision_log|serde' crates/sc-agent/src/loop.rs`；`grep -n 'max_inflight\|reflect_every\|max_consecutive_failures' crates/sc-agent/src/loop.rs`；`cargo check -p sc-agent --all-targets`；`cargo check -p sc-agent --all-targets 2>&1 | grep -c 'never used'`。
- **判据**：`loop ≤125`、`lib=48`；三入口齐备；判定顺序为「终态 → 终结声明 → 步数上限 → reflect → 下一回合」；重复调用不增 `tool_calls`/`steps`；取消后 `model_rounds/tool_calls/prechecks` 增量均 0；`tool_unregistered`/`budget_exhausted`/`timeout`/`upstream_failed`/`trace_limit` 七类失败码映射正确；无重试/时钟/写盘/库写入/serde；check 退出 0、`never used=0`。

### 3.4 组 3 编译门与静态门

- **文件**：`crates/sc-agent/src/**`；**行数上限**：0 行改动。
- **职责**：全量编译、`dead_code` 归零、`src` 预算、五条禁令检索、依赖树与 `lib.rs` 终值核对。
- **关键签名**：无新增。
- **验证命令**：`cargo check -p sc-agent --all-targets`；`cargo check -p sc-agent --all-targets 2>&1 | grep -c 'never used'`；`wc -l crates/sc-agent/src/{lib,types,state,plan,ports,loop,errors}.rs | tail -1`；`grep -rnE 'std::net|reqwest|TcpStream|http://|https://|cloud/llm' crates/sc-agent/src`；`grep -rnE 'std::fs|File::|OpenOptions|tempfile|redb|db\.' crates/sc-agent/src`；`grep -rnE 'Instant::now|SystemTime::now|rand|Ulid::new' crates/sc-agent/src`；`grep -rnE 'decision_log|HashMap' crates/sc-agent/src`；`cargo tree -p sc-agent --edges normal --depth 1`。
- **判据**：check 退出 0、`never used=0`；`src` 累计 **593 ≤600**、`lib.rs=48`；网络/写盘/时钟/随机/库写入 5 类检索 0 行；`decision_log`/`HashMap` 0 行；依赖树仅 `sc-core`、`sc-tools`，无 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`，外部 0。

## 5. 组 4 · 测试（5 步）

依赖组 3；预算 490 / 49 例；组判据：`cargo test -p sc-agent --no-run` 退出 0，47 passed / 0 failed / 2 ignored，`--list` 49，`tests ≤490`。

### 4.1 `tests/support/mod.rs`（≤75）

- **文件**：`crates/sc-agent/tests/support/mod.rs`（新增）；**行数上限**：≤75。
- **职责**：`fixtures_root()`（`CARGO_MANIFEST_DIR/../..`）、行式 DSL 解析（`# round:`/`plan`/`call`/`final`）、canonical 渲染（字段固定序 + `\n`）、`MockGateway`（按脚本消费回合、`round_calls`/`fail_at`）、`MockToolPort`（7 个 RT-11 名 + 1 个未注册名、`calls`/`retry_count`/`max_inflight`）、`MockBudgetPort`（第 N 次 `Exhausted`、`prechecks`）、`MockClock`（第 N 次 `expired`）、`ScriptedCancel`（`Cell<bool>`，第 K 次取样置真）。
- **关键签名**：`pub fn fixtures_root() -> PathBuf`；`pub fn read_script(rel: &str) -> Script`；`pub fn canonical_trace(t: &AgentTrace) -> String`；`pub fn digest(s: &str) -> u64`；5 个 Mock 类型（仅 tests）。
- **验证命令**：`wc -l crates/sc-agent/tests/support/mod.rs`；`grep -n 'impl GatewayPort\|impl ToolPort\|impl BudgetPort\|impl ClockPort\|impl CancelSignal' crates/sc-agent/tests/support/mod.rs`；`grep -nE 'std::fs::write|File::create|tempfile|TcpStream|reqwest|serde|sleep' crates/sc-agent/tests`；`cargo test -p sc-agent --no-run`。
- **判据**：≤75；5 个端口实现各 1（仅 tests，`src` 为 0）；DSL 仅 `std::fs::read_to_string` 读，无写盘/网络/serde/`sleep`；Mock 清单 7 个 RT-11 名 + 1 个未注册名；`--no-run` 退出 0。

### 4.2 `fixtures/replay/rt11/` 5 文件（人工冻结，0 行 Rust）

- **文件**：`fixtures/replay/rt11/{round-1.plan,round-2..4.batch,round-5.match,round-6.tree,round-7.final}`；**行数上限**：0 行 Rust；5 文件。
- **职责**：round 1 声明 12 步计划（3 篇 × `source_ingest/source_parse/kp_extract` + `kp_match` + `tree_query` + `tree_plan_attach`）；round 2–4 每节 3 个 `call`（同一篇三工具，参数互不相同）；round 5 `kp_match`；round 6 `tree_query` + `tree_plan_attach`；round 7 `final`（无工具意图）。
- **关键签名**：无代码；纯数据。DSL 行：`# round: N`、`plan <seq> <intent> <target_tool?>`、`call <name> <key=value,...>`、`final`。
- **验证命令**：`ls fixtures/replay/rt11`；`wc -l fixtures/replay/rt11/*`；`grep -c '^plan ' fixtures/replay/rt11/round-1.plan`；`grep -c '^call ' fixtures/replay/rt11/round-2..4.batch fixtures/replay/rt11/round-5.match fixtures/replay/rt11/round-6.tree`；`grep -c '^final' fixtures/replay/rt11/round-7.final`；`git status --short fixtures/`。
- **判据**：恰 5 文件；`plan` 行 **12**、`call` 行合计 **12**（9 + 1 + 2）、`final` 行 **1**；三篇为 `tech_blog`/`indie_blog`/`wiki_entry`；不含 `tree_attach`/`kp_resolve`/`image_understand`；同节 `call` 参数互不相同；`git status` 仅该 5 文件新增；**不得由被测实现生成、不得为凑断言改夹具**。

### 4.3 `tests/ag_state.rs`（100/10）+ `tests/ag_plan.rs`（62/6）

- **文件**：`crates/sc-agent/tests/ag_state.rs`、`tests/ag_plan.rs`（新增）；**行数上限**：100 / 62。
- **职责**：状态 10 例 `ag_states_closed`/`ag_start_planning`/`ag_transition_table`/`ag_invalid_transition`/`ag_terminal_frozen`/`ag_terminal_unique`/`ag_reflect_trigger`/`ag_reflect_exit`/`ag_ports_complete`/`ag_cancel_from_any`；计划 6 例 `ag_plan_shape`/`ag_plan_from_port`/`ag_plan_readonly`/`ag_plan_empty`/`ag_plan_too_long`/`ag_plan_determinism_100`。
- **关键签名**：`#[test] fn ag_*(…)`；用 `support::{MockGateway, MockToolPort, MockBudgetPort, MockClock, ScriptedCancel}` 注入。
- **验证命令**：`cargo test -p sc-agent --test ag_state`；`cargo test -p sc-agent --test ag_plan`；`cargo test -p sc-agent -- --list | grep -c '^ag_(state\|plan)'`；`cargo test -p sc-agent --test ag_state -- --list | grep -c '^ag_'`；`cargo test -p sc-agent --test ag_plan -- --list | grep -c '^ag_'`；`wc -l crates/sc-agent/tests/{ag_state,ag_plan}.rs`。
- **判据**：10 + 6 passed；7 态、11 事件、10 显式边逐条可达、白名单外 1 例拒绝、终态冻结且唯一；`reflecting` 两个出口各 1；取消四状态各 1；四端口缺任一 → `invalid_config`；计划三字段、随脚本变化、只增 `plan_seq`、空计划收敛、13 步拒绝且 `trace=None`、100 次 `distinct_digests=1`；行数 ≤100/62。

### 4.4 `ag_loop`（92/9）+ `ag_guard`（103/19）+ `ag_rt11`（42/3）+ `ag_perf`（16/2）

- **文件**：`crates/sc-agent/tests/{ag_loop,ag_guard,ag_rt11,ag_perf}.rs`（新增）；**行数上限**：92/103/42/16。
- **职责**：循环 9 例（`ag_loop_phases`/`ag_serial_calls`/`ag_no_tool_retry`/`ag_repeat_call`/`ag_tool_failure_observe`/`ag_observation_truncate`/`ag_tool_unregistered`/`ag_step_count`/`ag_observation_determinism`）；守卫 19 例（入口/配置/错误/取消/预算/上限/超时/挂起/确定性，含 `ag_entry_goal_bounds`/`ag_config_defaults`/`ag_config_invalid`/`ag_detail_redact`/`ag_error_namespace`/`ag_outcome_exclusive`/`ag_ids_injected`/`ag_timeout`/`ag_upstream_failed`/`ag_budget_precheck`/`ag_budget_exhausted`/`ag_step_budget`/`ag_trace_step_cap`/`ag_trace_bytes_cap`/`ag_cancel_no_side_effect`/`ag_await_confirm`/`ag_determinism_100`/`ag_empty_goal`/`ag_undefined_rejected`）；RT-11 3 例（`ag_rt11_trace_assert`/`ag_rt11_determinism_100`/`ag_rt11_trace_cap`）；性能 2 例（`#[ignore] ag_perf_step_p95`/`ag_perf_memory_bound`）。
- **关键签名**：`#[test] fn ag_*(…)`；`#[test] #[ignore] fn ag_perf_*(…)`；RT-11 只读 `fixtures/replay/rt11/`。
- **验证命令**：`cargo test -p sc-agent --test ag_loop`；`cargo test -p sc-agent --test ag_guard`；`cargo test -p sc-agent --test ag_rt11`；`cargo test -p sc-agent --test ag_perf`；`cargo test -p sc-agent -- --list | grep -c '^ag_'`；`grep -c '#\[ignore\]' crates/sc-agent/tests/ag_perf.rs`；`wc -l crates/sc-agent/tests/{ag_loop,ag_guard,ag_rt11,ag_perf}.rs`。
- **判据**：9 + 19 + 3 passed、2 ignored；四阶段齐备、一回合 3 调用串行 `max_inflight=1`、`retry_count=0`、同工具同参第 2 次阻断且 `tool_calls` 不增、失败转观察、截断 ≤20,000、步数口径一致；12 条入口/错误路径均命中 §6.6、`detail ≤33`、10 码封闭、超时/上游失败保留已完成步；RT-11 断言 8 条全过（见 5.3）；行数 ≤92/103/42/16。

### 4.5 组 4 全量门

- **文件**：无改动；**行数上限**：0 行。
- **职责**：全量编译/运行、`ag_` 计数、前缀隔离、`tests` 预算、夹具只读核对。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent --no-run`；`cargo test -p sc-agent`；`cargo test -p sc-agent -- --list | grep -c '^ag_'`；`cargo test -p sc-agent -- --list | grep -cE '^(tl_|tlk_|kpm_|tr_|idx_|si_)'`；`grep -c '#\[ignore\]' crates/sc-agent/tests/ag_perf.rs`；`wc -l crates/sc-agent/tests/{support/mod.rs,ag_state,ag_plan,ag_loop,ag_guard,ag_rt11,ag_perf}.rs | tail -1`；`git status --short fixtures/`。
- **判据**：`--no-run` 与全量均退出 0；**47 passed / 0 failed / 2 ignored**；`ag_` **49**（非 ignore 47）；其它前缀计数 **0**；`tests` **490 ≤500**；`fixtures/` 仅 `replay/rt11/` 5 文件新增；存量 `sc-tools`/`sc-index` 测试零 diff。

## 6. 组 5 · 验收（4 步）

依赖组 4；代码预算不变（593/490）；组判据：`AG-A-02…14` 全满足或如实登记未通过项。

### 5.1 格式门、clippy 与全量回归

- **文件**：`crates/sc-agent/{src,tests}/**`；**行数上限**：0 行改动。
- **职责**：workspace 格式、`sc-agent` 全 target `-D warnings`、全量测试、两道脚本门。
- **关键签名**：无新增。
- **验证命令**：`cargo fmt --all -- --check`；`cargo clippy -p sc-agent --all-targets -- -D warnings`；`cargo test -p sc-agent`；`python3 -B scripts/check_repo_hygiene.py`；`python3 -B scripts/verify_deps.py`。
- **判据**：五条退出 0；47 passed / 0 failed / 2 ignored；无 `dead_code`/`unwrap_used`/`missing_docs` 警告；hygiene `passed=8 failed=0 entries=9 checked=5 violations=0`；`verify_deps passed=9 failed=0 unlisted=0 stale=0 allowed=21 actual=21`、指纹不变。

### 5.2 用例计数、行数与依赖树

- **文件**：无改动；**行数上限**：0 行。
- **职责**：`--list` 计数、`src`/`tests`/`lib.rs` 行数、依赖树、禁止路径 diff。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent -- --list | grep -c '^ag_'`；`grep -c '#\[ignore\]' crates/sc-agent/tests/ag_perf.rs`；`wc -l crates/sc-agent/src/{lib,types,state,plan,ports,loop,errors}.rs`；同上 `| tail -1`；`wc -l crates/sc-agent/tests/{support/mod.rs,ag_state,ag_plan,ag_loop,ag_guard,ag_rt11,ag_perf}.rs | tail -1`；`cargo tree -p sc-agent --edges normal --depth 1`；`git diff --stat -- Cargo.toml Cargo.lock crates/sc-agent/Cargo.toml scripts/verify_deps.py scripts/scverify/contracts.py fixtures/web fixtures/docs fixtures/images`。
- **判据**：`ag_` **49**、非 ignore **47 ≥24**、其他前缀 0；`src` **593 ≤600**、`tests` **490 ≤500**、`lib.rs=48`；各文件不超卡内上限；依赖树内部仅 2 条、外部 0；禁止路径空 diff；`fixtures/web|docs|images` 零 diff。

### 5.3 RT-11 轨迹断言与确定性、上限取证

- **文件**：只读 `fixtures/replay/rt11/`；**行数上限**：0 行代码。
- **职责**：RT-11 八条断言逐项取证；确定性 100 次；canonical 字节上限；性能两例手工执行并按「命令/实测/target/verdict」四列记录。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent ag_rt11_trace_assert -- --nocapture`；`cargo test -p sc-agent ag_rt11_determinism_100 -- --nocapture`；`cargo test -p sc-agent ag_rt11_trace_cap -- --nocapture`；`cargo test -p sc-agent --release ag_perf_ -- --ignored --nocapture`；`git status --short fixtures/`。
- **判据**：`steps.len()=12`、`seq=1..12`；工具序列逐项符合、去重 **7**、`repeated=0`；终态 `done` + `goal_reached` + `rounds=7`；`reflecting` 恰 **4** 次（第 3/6/9/12 步），第 12 步 `reflect_exit=executing`；不含 `tree_attach`/`kp_resolve`/`image_understand`；100 次 `distinct_digests=1`；canonical **≤262,144 B**、`steps ≤12`；性能只打印实测（`ag_perf_step_p95`/`ag_perf_memory_bound`），参考机未固定则不据此判 `AG-A-07` 达标、如实登记。

### 5.4 `report.md`、`todo.md` 第 80 行与终验复跑

- **文件**：`docs/specs/sc_agent/report.md`（新增约 100 行）、`docs/todo.md` 第 **80** 行（1 行）；**行数上限**：0 行代码。
- **职责**：按 T-15/T-17 `report.md` 结构写（结论 / 门禁与基线 / 交付物与行数 / `AG-A-01…14` 逐项 / 偏差登记 / 验收口径 / 回滚 / 状态）；回填 T-20 状态与进度；复跑 G-01…G-12。
- **关键签名**：无。
- **验证命令**：`grep -n '| T-20 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_agent/report.md`；G-01…G-12 复跑；`git status --short`。
- **判据**：T-20 仍在**第 80 行**且 diff 仅该行；报告每条「通过」附命令原文与数字，按「本机实测 / 仅静态断言 / 未验证」分列；`AG-A-13` 明写 `src 593≤600`、`tests 490≤500`、`ag_ 49`（非 ignore 47）；偏差至少登记「`AgentState` 落 `types.rs`」「`TerminationReason` 落 `errors.rs`」「`PortSet` 落 `ports.rs`」「合法边 13 条」；复跑与 5.1–5.3 一致；无允许清单外新增文件。

## 7. 验收命令清单（12 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-agent --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-agent` | 47 passed / 0 failed / 2 ignored |
| G-04 | `cargo test -p sc-agent -- --list \| grep -c '^ag_'`；其它前缀计数 | 49（非 ignore 47）；其它前缀 0 |
| G-05 | `wc -l`（`src` 7 文件、`tests` 7 文件、`lib.rs`） | 593≤600；490≤500；lib=48 |
| G-06 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0 checked=5 entries=9 violations=0` |
| G-07 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21` |
| G-08 | `cargo test -p sc-agent ag_rt11_trace_assert` | 12 步 / 7 工具 / `goal_reached` / `rounds=7` / 4 次 reflecting |
| G-09 | `cargo test -p sc-agent ag_rt11_determinism_100 ag_rt11_trace_cap` | `distinct_digests=1`；≤262,144 B |
| G-10 | 五条 `grep`（网络/写盘/时钟/ID/库写入） | 命中均 0 行 |
| G-11 | `cargo tree -p sc-agent --edges normal --depth 1`；禁止路径 `git diff --stat` | 内部 2 条 / 外部 0；空输出 |
| G-12 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | `git restore scripts/check_repo_hygiene.py`；删 `src/{types,state,plan,ports,loop,errors}.rs`；`git restore crates/sc-agent/src/lib.rs`；`cargo check -p sc-agent` | `checked=6`、`lib.rs=3`；check 退出 0 |
| R-02 | 删 `crates/sc-agent/tests/` 与 `fixtures/replay/`；`--list \| grep -c '^ag_'` | `ag_`=0；`git status --short fixtures/` 干净 |

> 计数口径：验收门禁 **12 条**（G-01…G-12）+ 回滚 **2 条**（R-01/R-02）= **14 条**；回滚顺序：先删测试/夹具，再删代码与 `lib.rs`，最后回滚脚本。

## 8. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 门禁 | `git restore scripts/check_repo_hygiene.py` | `checked=6`、`passed=8` |
| 代码 | 删 `src/{types,state,plan,ports,loop,errors}.rs`；`git restore crates/sc-agent/src/lib.rs` | `wc -l src/lib.rs`=3；`grep -c '^mod '`=0；check 退出 0 |
| 测试 | 删 `crates/sc-agent/tests/`（含 `support/`） | `--list \| grep -c '^ag_'`=0；存量其他 crate 测试不变 |
| 夹具 | 删 `fixtures/replay/`（仅本任务新增） | `git status --short fixtures/` 干净；`fixtures/web|docs|images` 未动 |
| 依赖/脚本 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`verify_deps.py`/`contracts.py` 零改） | G-07/G-11 指纹不变；`allowed=21 actual=21` |
| 文档 | 删除 `report.md`；`docs/todo.md` 第 80 行回「未开始 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无