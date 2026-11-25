# 实现方案 · sc-agent 运行时首个切片：状态机 + 计划生成 + 工具循环（T-20）

> 版本：v0.1 ｜ 2026-11-25 ｜ 上游：`docs/specs/sc_agent/spec.md`（v0.1，54 AG-E / 14 AG-A / 20 AG-Q / 12 AG-G）｜ 特性锚点 F9 ｜ crate `sc-agent`（A4）
> 口径：**AG-Q-01…20 全部采信推荐 A**，本文件不重开裁决；任务编号 T-20，验收编号 AG-A-01…14，用例前缀 `ag_`。
> 范围：运行入口与端口注入、7 态转移表、计划生成、工具循环、步/轮/轨迹上限、失败与取消、RT-11 回放、预算与门禁。**不含** T-21 上下文五分区、T-22 检查点、T-23 错误映射与积分闸门、T-14/15/17/18 工具实现、UI、prompt、真实模型与联网。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

判据：需求条目所需的**能力语义**已在存量代码中存在，只需被调用或投影；代码位置精确到文件（复杂入口标行号）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 工具清单可枚举（E-02/E-28：注册清单） | `rules::tool_names() -> [&str; 3]` | `crates/sc-tools/src/rules.rs:20` | 100% |
| 三工具统一分派（E-27 选择阶段） | `invoke(ToolArgs, ObservationLimits) -> ToolOutcome` | `crates/sc-tools/src/delegate.rs:73-79` | 100% |
| 工具成败二元互斥（E-32/E-35） | `ToolOutcome = Ok(ToolResult) \| Err(ToolError)` | `crates/sc-tools/src/contract.rs:89-92` | 100% |
| 工具失败信息承载（E-32/E-46） | `ToolError{code,source,detail,field,limit}` | `crates/sc-tools/src/contract.rs:112-117` | 100% |
| 观察截断能力（E-33） | `ObservationLimits` + `ToolResult.truncated` | `crates/sc-tools/src/contract.rs:75-104` | 75% |
| 知识点抽取（RT-11 第 3/6/9 步） | `kp_extract(&ParseDocument, &KpExtractOptions) -> KpExtractOutcome` | `crates/sc-tools/src/kp/extract.rs:29` | 75% |
| 知识点匹配（RT-11 第 10 步） | `kp_match(&[CandidateInput], &[ExistingKp], &MatchOptions) -> KpMatchOutcome` | `crates/sc-tools/src/kpm/matcher.rs:53` | 75% |
| 树只读查询（RT-11 第 11 步） | `tree_query(&View, &TreeQuery) -> Outcome<QueryResult>` | `crates/sc-tools/src/tree/query.rs:59` | 75% |
| 只读挂接计划（RT-11 第 12 步） | `tree_plan_attach(&View, &PlanAttachArgs) -> Outcome<AttachPlan>` | `crates/sc-tools/src/tree/plan.rs:17` | 75% |
| 依赖矩阵约束（E-49） | `Cargo.toml` 仅 `sc-core`、`sc-tools` 两条内部边 | `crates/sc-agent/Cargo.toml:9-11` | 100% |
| crate 头声明（E-49/门禁） | 3 行 `//!`，含「本 crate 不做」 | `crates/sc-agent/src/lib.rs:1-3` | 100% |

### 1.1.2 需要扩展的功能

差异按「输入输出 / 业务逻辑 / 边界条件」三面说明；扩展方向限定在 `crates/sc-agent/**` 与单点脚本常量。

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 工具能力端口（E-02/E-27，AG-Q-02） | 12 个公开入口，形态不一：3 个走 `invoke`，9 个为函数级且参数类型各异（`&ParseDocument`、`&[CandidateInput]`、`&View`） | 输入：运行时只有「工具名 + 自建参数值」，无 `ToolArgs`；输出：`ToolOutcome`/`KpExtractOutcome`/`Outcome<T>` 三种枚举，且 `sc-agent` 不得命名 `sc-parser`/`sc-index` 类型 | 在 `sc-agent` 内定义 `ToolPort{清单, call(name,args)}`；由外层适配器封装 T-14/15/17/18（`src/ports.rs`，≤55 行） |
| 观察投影（E-33/E-34） | `ToolResult.text/blocks/truncated`、`ToolError.detail` 无长度约束（T-14 报告 D 组口径为 ≤33） | 输入：多形态结果；输出：需统一为 `Observation{status,code,detail,text_chars,truncated}`，`detail` ≤32 字符 + `…` | `src/loop.rs` 单点投影 + `src/errors.rs` 脱敏；不复制工具错误码枚举 |
| 工具注册语义（E-02/E-28，AG-C-2） | 无 `ToolSpec`/`ToolRegistry`（`grep ToolSpec crates/` 命中 0） | 无 schema、无 `effects`、无 `requires_confirmation` 元数据 | 由 `ToolPort::catalog()` 返回 `ToolMeta{name, confirm_required}`；不新建注册表类型族 |
| 骨架期入口（AG-Q-20/E-50） | `SKELETON_PHASE_CRATES` 含 `sc-agent`；入口 ≤15 行且禁业务关键字 | 输入：`lib.rs` 将增至数十行并含 `pub use`/`mod`；输出：`checked` 由 6 变 5 | 单点常量移除 `"sc-agent"`，`ENTRY_MAX_LINES=15` 与断言函数保留（`scripts/check_repo_hygiene.py:16-17,132-161`） |
| 回放夹具（E-53，AG-Q-19） | `fixtures/` 有 `web/ docs/ images/ kp/ tree/ framework/`，**无** `replay/` | 输入：RT-11 需 5 个脚本化回合文件；输出：只读、冻结、离线 | 新增 `fixtures/replay/rt11/`（5 文件），测试只读；格式见 §2.4.2 |
| 轨迹上限（E-40） | 无轨迹类型、无字节预算实现 | 无 serde 可用，`AgentTrace` 需自建长度估算 | `src/types.rs` 自建 `TraceBudget` 计数 + `src/loop.rs` 追加时扣减 |

### 1.1.3 需要新增的功能或接口

按业务模块分组；每项标注输入、输出、核心逻辑与依赖模块。

**A. 运行入口与配置（`mod`+`errors`）**
1. `Agent::new(RuntimeConfig) -> Result<Agent, AgentError>`：输入配置（7 字段封闭默认值）；输出实例或 `Err(agent.invalid_config, field)`；逻辑为逐字段区间校验、不静默夹紧（E-06/E-07）。依赖 `types`。
2. `Agent::run(&RunInput, &mut PortSet) -> AgentOutcome`：输入目标、注入标识、取消信号、四端口；输出 `Ok(AgentTrace)` 或 `Err(AgentError)`；逻辑为入口校验 → 初始化 → 主循环（E-01/E-02/E-43/E-47）。依赖 `state`、`plan`、`loop`、`ports`。
3. `Agent::resume(&AgentTrace, UserDecision, &mut PortSet) -> AgentOutcome`：输入 `awaiting_user` 轨迹与裁决；输出续跑结果；逻辑为重建会话、确认后执行 pending 调用、拒绝后 `cancelled`（E-16/E-41）。依赖 `state`、`loop`。

**B. 状态机（`state`）**
4. `AgentState` 7 变体 + `is_terminal()`：输出封闭枚举（E-08/E-12）。
5. `AgentEvent`（`PlanReady / BatchFinished / ReflectDue / ConfirmRequired / FinalDeclared / Failure / Replan / ContinuePlan / UserConfirmed / UserRejected / Cancel`）：输出事件枚举，未登记事件 → 明确失败（E-48）。
6. `transition(AgentState, AgentEvent) -> Result<AgentState, AgentError>`：输入源态与事件；输出目标态或 `Err(agent.invalid_transition)`；逻辑为 10 条显式白名单 + 取消通用规则（E-10/E-11/E-15）。
7. `TransitionLog` 单条记录（`from/to/event/seq_after/plan_seq/reflect_reason`）：供轨迹审计，不含时间戳（E-20/§4.4 审计字段）。

**C. 计划（`plan`）**
8. `Plan{plan_id, goal, steps}` / `PlanStep{seq,intent,target_tool}`：输入模型回合草稿；输出只读计划（E-21/E-23）。
9. `validate_plan(&PlanDraft, &RuntimeConfig, &ToolCatalog) -> Result<Plan, AgentError>`：逻辑为 `steps ≤ max_steps`、`seq` 连续、`intent ≤200`、`target_tool` 已注册；超长 → `agent.plan_too_long`（E-24）。
10. `plan_digest(&Plan) -> PlanDigest`（FNV-1a-64，16 hex）：重规划后旧摘要不变（E-23）。

**D. 工具循环与轨迹（`loop`+`types`）**
11. `select(&ToolCall) -> SelectVerdict`：校验注册、需确认、重复调用（E-28/E-31）。
12. `invoke_once`：预算预检 → 单次 `ToolPort::call` → 观察投影（E-29/E-30/E-37）。
13. `Observation` 投影与截断（`max_observation_chars`/`max_observation_blocks`，`truncated` 标记）（E-33/E-34）。
14. `AgentTrace{steps, reflects, blocked, transitions...}` + `append_step`：只增不改、字节上限扣减、超限先缩观察（E-12/E-39/E-40）。

**E. 端口（`ports`）**
15. `GatewayPort`/`ToolPort`/`BudgetPort`/`ClockPort` 四个 trait + `ToolMeta`/`ToolCatalog`/`GatewayFault`（AG-Q-01/02/07；不依赖 `sc-gateway`/`sc-store`）。
16. `MockGateway`/`MockToolPort`/`MockBudgetPort`/`MockClock`/`ScriptedCancel` 仅存在于 `tests/support/`（E-51/development §6）。

**F. 错误（`errors`）**
17. `AgentError{code, field, detail}` 与 10 个 `agent.*` 常量、`detail` ≤32 + `…`（E-42/E-46）。
18. `TerminationReason` 10 值封闭 + 终态映射校验（E-20/E-47）。

## 1.2 存量功能详细分析

### 1.2.1 工具层的接口契约与约束

- **接口契约**：`invoke` 只接受 `ToolArgs<'a>` 三变体（`SourceIngest/Parse/ImageUnderstand`），返回 `ToolOutcome`；`ObservationLimits` 控制 `text` 与 `blocks` 截断。函数级入口 `kp_extract`/`kp_match`/`kp_resolve`/`kp_undo`/`tree_query`/`tree_plan_attach`/`tree_attach`/`tree_reorg`/`tree_undo` 共 9 个，参数分别依赖 `ParseDocument`、`CandidateInput`+`ExistingKp`、`View`+`PlanAttachArgs` 等具体类型（`crates/sc-tools/src/lib.rs:15-34`）。
- **业务规则**：工具层无状态、幂等、被委派能力只调用 1 次、不重试、不超时、不读时钟（`docs/specs/sc_tools/spec.md` §5.1.1 TL-E-14/20/21）。这正好与 T-20「零重试」对齐：**重试与超时都不在工具层，也不在本切片**（T-23 承接）。
- **扩展点**：`ToolOutcome` 与 `KpExtractOutcome`/`KpMatchOutcome`/`Outcome<T>` 均为 `Ok|Err` 二元枚举，可被统一投影为 `Observation.status ∈ {ok, failed, rejected}`，无需改动上游。
- **约束**：
  1. 失败码命名空间分散（`parse.*`/`image.*`/`kpm.*`/`tree.*`/`tool` 参数错），`sc-agent` 只能**透传**为观察 `code`，不得重映射（AG-Q-16）。
  2. `TreeView`（`crates/sc-tools/src/tree/types.rs:17`）为只读投影；`tree_attach`/`tree_reorg`/`kp_resolve` 有副作用且需确认（AG-Q-09 只定义状态，不实现确认卡）。
  3. 快照句柄（`UndoHandle`/`snapshot_id`）由调用方注入，`sc-agent` 不生成（E-05）。

### 1.2.2 依赖与门禁的既有约束

- **依赖矩阵**：`sc-agent → {sc-core, sc-tools}`，不得依赖 `sc-store`（`docs/specs/workspace_skeleton/spec.md:287`、§5.2.1-5）；当前 `Cargo.toml` 无外部依赖、无 `[dev-dependencies]`（`crates/sc-agent/Cargo.toml:9-11`）。
- **骨架门禁**：`check_skeleton_size` 只对 `SKELETON_PHASE_CRATES` 成员断言入口 ≤15 行且无业务关键字；脚本注释明示「进入业务切片即移除」（`scripts/check_repo_hygiene.py:132-141`）。因此移除后**断言函数与 `ENTRY_MAX_LINES` 保留**，仅检查范围缩小（`checked 6→5`，`entries=9` 不变）。
- **契约冻结**：`EXPECTED_MEMBER_NAMES` 9 成员、`EXPECTED_ALLOWED_EDGE_COUNT=21`、`FROZEN_CONTRACT_SHA256`（`scripts/scverify/contracts.py:1038-1052`）**均不改**；本任务不新增 crate、不改边集。
- **开发规范**：`XxxError` + 禁裸 `unwrap`（`docs/development.md` §4.1）、同 `run_id` 单飞（§4.2）、日志字段 `run_id/step/tool`（§4.4）、禁单测调真模型（§6）、RT-11「≤12 步 / 无同工具同参重复 / 终态 done」（§7 第 180 行）。

### 1.2.3 存量能力对设计的硬约束（结论）

1. 工具参数无法借用上游类型 → 必须自建轻量值类型，零 `serde`（AG-Q-03）。
2. 工具清单只有 3 个走 `invoke` → 端口清单必须容纳 12 个名字，但 RT-11 只用 7 个（AG-C-3/AG-G-04）。
3. 无 `Gateway` trait、`sc-gateway` 3 行 → 模型端口只能在 `sc-agent` 内定义（AG-Q-01/AG-G-05）。
4. 轨迹不得落盘 → 字节上限只能靠内存估算（AG-Q-11/E-40）。
5. `sc-agent` 仍在骨架集合 → 实现前必须先做单点脚本改动（AG-Q-20/AG-G-09）。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

调用方向与频率：`run/resume` 每次运行 1 次；模型回合每轮 1 次（RT-11 为 7 次）；预算预检每步 1 次（`steps+1`）；工具调用每步 1 次（≤12）；时钟判定每回合与每步各 1 次；取消检查为纯内存读取，不计数。

```plantuml
@startuml
actor "调用方（宿主/CLI）" as Caller
actor "人工确认者（T-27 后续）" as Human
component "sc-agent 运行时 A4\nrun / resume" as Agent
interface "GatewayPort" as GW
interface "ToolPort" as TP
interface "BudgetPort" as BP
interface "ClockPort" as CK
component "外层适配器\n（T-03 / T-14…18 / T-23 未来）" as Adapter
component "回放夹具\nfixtures/replay/rt11（只读）" as Fixture

Caller --> Agent : RunInput + PortSet（1 次/运行）
Agent --> GW : 回合请求（1 次/回合）
GW --> Agent : 计划草稿 / 工具意图 / 终结声明 / 失败类别
Agent --> BP : 预检（1 次/步）
BP --> Agent : 可用 / 耗尽
Agent --> TP : 单次调用（串行，≤12/运行）
TP --> Agent : 成功 / 失败（观察投影）
Agent --> CK : 超时判定（每回合、每步）
CK --> Agent : 未超时 / 已超时
Adapter ..|> GW
Adapter ..|> TP
Adapter ..|> BP
Adapter ..|> CK
Fixture ..> Adapter : 测试期脚本输入
Agent --> Human : awaiting_user（仅需确认工具）
Human --> Agent : UserDecision（经 resume）
Agent --> Caller : AgentTrace 或 AgentError（纯内存）
@enduml
```

**边界裁决**：`sc-agent` 只认四个端口 trait，不认 `sc-gateway`/`sc-store`/`sc-parser` 的类型；适配器在 crate 外（未来 `sc-cli` 或 T-23）实现。因此 `cargo tree -p sc-agent` 不变（E-49/AG-C-1）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
package "sc-agent (src ≤600)" {
  [lib.rs\n入口与导出] as L
  [types.rs\n值类型与轨迹] as T
  [state.rs\n7 态与转移表] as S
  [plan.rs\n计划校验与摘要] as P
  [loop.rs\n主循环与观察投影] as C
  [ports.rs\n四端口 trait] as O
  [errors.rs\nagent.* 与脱敏] as E
}
L --> T
L --> S
L --> P
L --> C
L --> O
L --> E
S --> T
S --> E
P --> T
P --> O
P --> E
C --> T
C --> S
C --> P
C --> O
C --> E
T --> E
@enduml
```

依赖为单向：`types/errors` 为叶子（只依赖 `std` 与 `sc-core` 基础类型），`loop` 为唯一持有可变运行状态者；无循环依赖、无全局可变状态。

**模块清单与行数预算**（`src` 合计 **593 ≤ 600**；`Cargo.toml`/`Cargo.lock` 不改）

| # | 文件（相对 `crates/sc-agent/`） | 动作 | 职责 | 预算（行） |
| --- | --- | --- | --- | --- |
| M-1 | `src/lib.rs` | 改写（保留 3 行 `//!`） | crate 入口：`mod` 声明、`pub use` 公开面、`AGENT_CONTRACT_VERSION=1` 的再导出；**承担 `mod.rs` 职责，不另建 `src/mod.rs`**（Rust crate root 唯一） | **48** |
| M-2 | `src/types.rs` | 新增 | `RuntimeConfig`/`RunInput`/`PortSet`/`AgentTrace`/`AgentStep`/`Observation`/`Plan`/`PlanStep`/`ToolCall`/`Args`/`ArgValue`/`TerminationReason`/`PlanDigest`/`ReflectRecord`/`BlockedCall`/`PendingCall`/`TraceBudget` | 130 |
| M-3 | `src/state.rs` | 新增 | `AgentState`（7）、`AgentEvent`（11）、`transition()` 白名单、`TransitionLog`、`is_terminal()` | 95 |
| M-4 | `src/plan.rs` | 新增 | `PlanDraft`→`Plan` 校验、`plan_seq` 递增、`plan_digest`、计划只读存储 | 65 |
| M-5 | `src/loop.rs` | 新增 | `run`/`resume` 主循环、四阶段、重复检测、预算预检、步/轮/轨迹上限、取消检查点、观察投影与截断 | 125 |
| M-6 | `src/ports.rs` | 新增 | `GatewayPort`/`GatewayRequest`/`GatewayReply`/`GatewayFault`、`ToolPort`/`ToolCatalog`/`ToolMeta`、`BudgetPort`/`BudgetVerdict`、`ClockPort` | 55 |
| M-7 | `src/errors.rs` | 新增 | `AgentError`、10 个 `agent.*` 码常量、`detail` 脱敏（≤32+`…`）、`code_of(termination)` 映射 | 75 |
| **合计** | | | | **593 ≤ 600** |

**性能与内存落点**（E-01/AG-A-07）：单步自身开销只由「注册查表（`BTreeMap`/切片线性 ≤12）+ digest（FNV-1a 单遍）+ 观察截断 + 轨迹追加」构成，无排序、无 `format!` 大拼接、无 `serde`；观察文本一次性截断持有（≤20,000 字符），运行额外内存 ≤ 8 MiB + 轨迹上限。

**入口行数口径**：`src/lib.rs` 目标 48 行（其中 3 行为既有 `//!`），移除骨架期检查后不受 `ENTRY_MAX_LINES=15` 约束；同时仍满足 `check_crate_header` 的 `//!` + 「不做」声明（`scripts/check_repo_hygiene.py:120-131`）。

### 2.1.3 实现设计文档

#### （a）状态机：7 态 + 10 条显式边 + 取消通用边

```plantuml
@startuml
[*] --> planning : RunInput 校验通过
planning --> executing : PlanReady
executing --> executing : BatchFinished（回合内）
executing --> reflecting : ReflectDue
executing --> awaiting_user : ConfirmRequired
executing --> done : FinalDeclared
executing --> failed : Failure(kind)
reflecting --> planning : Replan
reflecting --> executing : ContinuePlan
awaiting_user --> executing : UserConfirmed
awaiting_user --> cancelled : UserRejected
planning --> cancelled : Cancel
executing --> cancelled : Cancel
reflecting --> cancelled : Cancel
done --> [*]
failed --> [*]
cancelled --> [*]
@enduml
```

**转移表**（源态/事件/目标态/副作用；`seq` 指步序号，`plan_seq` 指计划代次）

| # | 源态 | 事件 | 目标态 | 副作用（全为内存写） |
| --- | --- | --- | --- | --- |
| T-1 | `planning` | `PlanReady` | `executing` | `round=1`；`plan_seq=1`；计划校验并冻结；`transitions.push` |
| T-2 | `executing` | `BatchFinished` | `executing` | 追加本回合已执行的步；`tool_calls += n`；回合末进入判定 |
| T-3 | `executing` | `ReflectDue` | `reflecting` | 记 `reflect_reason ∈ {cadence, consecutive_failures, repeated_call}`；关闭当前回合 |
| T-4 | `executing` | `ConfirmRequired` | `awaiting_user` | 生成 `PendingCall`（工具名+参数摘要）；**不调用**工具；`tool_calls` 不增 |
| T-5 | `executing` | `FinalDeclared` | `done` | `termination=goal_reached`；冻结轨迹（后续事件拒绝） |
| T-6 | `executing` | `Failure(kind)` | `failed` | 记 `agent.step_budget_exhausted`/`budget_exhausted`/`tool_unregistered`/`timeout`/`upstream_failed`/`trace_limit` 之一；保留已完成步 |
| T-7 | `reflecting` | `Replan` | `planning` | `round+=1`；`plan_seq+=1`；旧计划摘要入 `plan_history`；请求新计划 |
| T-8 | `reflecting` | `ContinuePlan` | `executing` | `round+=1`；`reflect_exit=executing`；沿用当前计划 |
| T-9 | `awaiting_user` | `UserConfirmed` | `executing` | `tool_calls+=1`；执行 `PendingCall` 一次；`seq+1` |
| T-10 | `awaiting_user` | `UserRejected` | `cancelled` | `termination=cancelled`；不执行工具 |
| C-1 | `planning`/`executing`/`reflecting`/`awaiting_user` | `Cancel` | `cancelled` | `termination=cancelled`；立即冻结；不再发起模型回合/工具调用/预算预检 |

**计数口径**：显式白名单 10 条（T-1…T-10）与 spec §5.2-3 一致；取消为**通用边规则**（E-15），覆盖 4 个非终态，其中 `awaiting_user→cancelled` 已含于 T-10，故实现侧合法边共 **13 条**。此差异源自 `architecture.md:148-152` 只画了 `awaiting_user→cancelled`（AG-C-4），本设计按产品口径扩展取消，不改架构图。

**判定顺序（每回合末，严格串行）**：`终态检查` → `终结声明优先`（无工具意图 + `FinalDeclared` → T-5，**优先于**任何 reflect）→ `步数上限`（`steps==max_steps` 且新回合有工具意图 → T-6）→ `reflect 触发`（`tool_calls % reflect_every == 0` 或 `consecutive_failures ≥ 2` → T-3）→ 生成下一回合（`ContinuePlan`）。`reflecting` 出口只允许 T-7/T-8（E-14），每次记录 `reflect_exit`。

**非法与终态保护**：`transition()` 对白名单外输入返回 `Err(agent.invalid_transition{field="<from>→<to>"})`，调用方把该次请求计为 `invalid_transition=1` 且**不执行**对应端口调用（E-11）；终态（`done`/`failed`/`cancelled`）收到任何事件直接 `Err`，轨迹长度与内容不变（E-12）。

#### （b）计划生成（模型回合 → 计划）

```plantuml
@startuml
[*] --> AskPlan : planning（round=1 或 Replan 后）
AskPlan --> Rejected : GatewayFault
AskPlan --> Empty : PlanDraft 空
AskPlan --> TooLong : steps > max_steps
AskPlan --> Checked : 1..=max_steps
Checked --> Rejected : seq 不连续 / intent>200 / 未知 target_tool
Checked --> Frozen : 通过
Frozen --> [*] : executing（plan_seq+1，只读）
Empty --> Done : 同回合声明终结 → done(goal_reached)
Empty --> NextRound : 未声明终结 → 下一回合
TooLong --> [*] : Err(agent.plan_too_long)，trace=None
Rejected --> [*] : Err(agent.invalid_config / agent.upstream_failed)
@enduml
```

**规则**：计划内容**只来自** `GatewayReply::Plan(Vec<PlanStepDraft>)`，源码中不存在固定「`source_parse`→`kp_extract`→`kp_match`→`tree_plan_attach`」序列（E-22；`ag_plan_from_port` 以替换脚本证明）。`goal` 与 `RunInput.goal` 逐字节相等；`plan_id` 回显注入值；`steps.seq` 从 1 严格递增。重规划走 T-7：旧 `Plan` 保持只读、只追加 `PlanDigest` 与 `plan_seq`，不原地修改（E-23）。计划超长属**入口拒绝**：返回 `Err` 且不产生轨迹、不调用任何端口（E-24）。

#### （c）工具循环（选择 → 调用 → 观察 → 继续/终止）

| 阶段 | 输入 | 判定与动作 | 失败/异常处置 |
| --- | --- | --- | --- |
| 选择 | `ToolCall{name,args,idempotency_key}` | `name` 精确匹配 `ToolCatalog`（大小写不折叠）；`confirm_required` 命中 → T-4；`args_digest` 与已执行集合命中 → 阻断并 T-3(`repeated_call`) | 未注册 → `failed(agent.tool_unregistered, field="tool")`；未登记事件 → `agent.invalid_transition`（E-48） |
| 调用 | 已选调用 | `ClockPort` 超时判定 → `failed(agent.timeout)`；`BudgetPort::precheck` 不可用 → `failed(agent.budget_exhausted)`；`ToolPort::call` **一次** | 端口失败作为观察，**不重试**（E-30/T-23 承接） |
| 观察 | 工具返回 | 投影 `status∈{ok,failed,rejected}` + `code`（≤64）+ `detail`（≤32+`…`）+ `text_chars` + `truncated`；文本按 `max_observation_chars/blocks` 截断 | 失败观察仍写入轨迹并继续下一回合；`consecutive_failures+=1` |
| 继续/终止 | 回合末 | 见 §2.1.3(a) 判定顺序：终结 → done；步数耗尽 → failed；cadence/连续失败 → reflecting；否则下一回合 | 步上限硬顶 12；第 13 次调用永不发生（E-19/E-39） |

**串行与计数**：一回合内多个意图按 `index` 升序逐个执行，`max_inflight=1`（E-29）；`steps.len()` 等于实际执行调用数，`seq` 1..n 无空洞，模型回合与计划不占步（E-36/AG-Q-12）。**重复调用**以「工具名 + args 规范化摘要」为键，第二次**不执行**、不增 `tool_calls`/`steps`，仅追加 `BlockedCall` 并 T-3（E-31）。

#### （d）轨迹、步与轮的上限

1. `steps ≤ max_steps`（默认 12、硬顶 12），`rounds ≤ max_rounds`（默认 12）；`rounds ≥ steps`（同一回合可含多步）。
2. 轨迹字节：`TraceBudget{limit, used}` 在每次追加时扣减；单步估算 `≈96 + |tool| + 2×|digest| + |code| + |detail| + text_chars + 固定分隔`。逼近上限时**先缩观察文本**（保留 `status/code/truncated`，文本缩至剩余预算），不截断步结构、不丢已执行步；仍无法收敛 → `failed(agent.trace_limit)`（E-40）。
3. 不落盘、不序列化：对外为内存值；测试侧用 canonical 渲染（`tests/support`）做字节证据（AG-Q-11）。

#### （e）取消与挂起恢复

- **取消检查点**（纯内存读，不新增端口调用）：`run` 入口、每次模型回合前、每次选择前、每次预算预检前、每步追加后。命中即在当前非终态转 `cancelled`（C-1），之后 `tool_calls_delta=0`、`precheck_delta=0`、`model_rounds_delta=0`（E-41）。
- **挂起**：`run` 返回 `Ok(AgentTrace{state=awaiting_user, termination=Some(AwaitingUser), pending=Some(PendingCall)})`；轨迹已含此前步，挂起期间零工具调用（E-16）。
- **恢复**：`resume(trace, UserConfirmed)` → T-9，执行 pending 一次并 `seq+1`；`UserRejected` → T-10 `cancelled`。`resume` 对非 `awaiting_user` 轨迹返回 `Err(agent.invalid_transition)`。
- **竞态**：同一次 `run` 内「取消」与「预算耗尽」同时到达时，以先被检查者为准，后者记 `suppressed`（E-17）；单飞语义使二者不可能并行发生。

## 2.2 接口设计

### 2.2.1 总体设计

接口分四类：入口（`new/run/resume`）、值类型（配置/输入/计划/调用/观察/轨迹）、端口（4 个 trait）、错误（1 类型 + 10 常量）。命名与业务语言一致（`Run/Round/Step/Plan/ToolCall/Observation/Termination`）；除入口与 `pub` 字段外不暴露内部会话状态；全部值类型零 `serde`、零外部 crate。版本策略：`AGENT_CONTRACT_VERSION: u32 = 1`；端口语义变更（增删方法、改义）须升主版本并登记（§4.2-5 端口兼容条款）。

| 接口 | 稳定性 | 说明 |
| --- | --- | --- |
| `Agent::{new,run,resume}` | 稳定 | 唯一入口；语义变更即升 `AGENT_CONTRACT_VERSION` |
| `GatewayPort`/`ToolPort`/`BudgetPort`/`ClockPort` | 稳定（实验期 1 版） | 由外层适配器实现；本 crate 不提供实现 |
| `AgentState`/`AgentEvent`/`TransitionLog` | 稳定 | 7 态封闭；事件集封闭 |
| `Plan`/`PlanStep`/`PlanDraft` | 稳定 | 只读计划；`PlanDraft` 仅端口入参 |
| `ToolCall`/`Args`/`ArgValue`/`Observation` | 稳定 | 轻量值类型，零 serde |
| `AgentTrace`/`AgentStep`/`ReflectRecord`/`BlockedCall`/`PendingCall` | 稳定 | 纯内存只读结果 |
| `AgentError`/`TerminationReason`/`AGENT_*_CODE` | 稳定 | 10 个 `agent.*` 码，不增第 11 个 |

### 2.2.2 接口清单

**（1）配置与入口**

```rust
pub const AGENT_CONTRACT_VERSION: u32 = 1;

pub struct RuntimeConfig {
    pub max_steps: u8,              // 默认 12，允许 1..=12
    pub max_rounds: u8,             // 默认 12，允许 1..=12
    pub max_observation_chars: u32, // 默认 20_000，允许 1..=20_000
    pub max_observation_blocks: u16,// 默认 200，允许 1..=200
    pub max_trace_bytes: u32,       // 默认 262_144，允许 1_024..=262_144
    pub reflect_every: u8,          // 默认 3，允许 1..=12
    pub max_consecutive_failures: u8, // 默认 2，允许 1..=12
}
impl Default for RuntimeConfig { /* 上述默认值 */ }

pub struct RunInput<'a> {
    pub run_id: &'a str,            // 注入；非空 ≤64
    pub plan_id: &'a str,           // 注入；非空
    pub goal: &'a str,              // trim 后非空，Unicode ≤200
    pub snapshot_id: Option<u64>,   // 注入或 None
}

pub enum UserDecision { Confirm, Reject }

pub struct PortSet<'a> {
    pub gateway: &'a mut dyn GatewayPort,
    pub tools: &'a mut dyn ToolPort,
    pub budget: &'a mut dyn BudgetPort,
    pub clock: &'a dyn ClockPort,
    pub cancel: &'a dyn CancelSignal,
}

pub enum AgentOutcome {
    Ok(AgentTrace),
    Err(AgentError),
}

impl Agent {
    pub fn new(config: RuntimeConfig) -> Result<Agent, AgentError>;
    pub fn run(&self, input: &RunInput<'_>, ports: &mut PortSet<'_>) -> AgentOutcome;
    pub fn resume(&self, trace: AgentTrace, decision: UserDecision,
                  ports: &mut PortSet<'_>) -> AgentOutcome;
}
```

前置条件：四端口齐备且 `ToolCatalog` 非空，否则 `Err(agent.invalid_config, field="gateway|tools|budget|clock|catalog")`（E-02）。后置条件：`Ok` 必带唯一 `termination`；`Err` 不带轨迹（E-47）。异常映射：入口拒绝 → `agent.*`（3 码）；运行失败 → 轨迹内 7 个失败终止原因。

**（2）状态、事件与转移**

```rust
pub enum AgentState { Planning, Executing, Reflecting, AwaitingUser, Done, Failed, Cancelled }
impl AgentState { pub fn is_terminal(&self) -> bool; pub fn as_str(&self) -> &'static str; }

pub enum AgentEvent {
    PlanReady, BatchFinished, ReflectDue, ConfirmRequired, FinalDeclared,
    Failure(FailureKind), Replan, ContinuePlan, UserConfirmed, UserRejected, Cancel,
}
pub enum FailureKind {
    StepBudgetExhausted, BudgetExhausted, ToolUnregistered,
    InvalidTransition, Timeout, UpstreamFailed, TraceLimit,
}

pub struct TransitionLog {
    pub from: AgentState, pub to: AgentState, pub event: AgentEvent,
    pub steps_after: u8, pub plan_seq: u16,
    pub reflect_reason: Option<ReflectReason>, pub reflect_exit: Option<ReflectExit>,
}

pub fn transition(from: AgentState, event: &AgentEvent)
    -> Result<AgentState, AgentError>;   // 白名单外 → agent.invalid_transition
```

**（3）计划与步骤**

```rust
pub struct Plan { pub plan_id: String, pub goal: String, pub steps: Vec<PlanStep> }
pub struct PlanStep { pub seq: u8, pub intent: String, pub target_tool: Option<String> }
pub struct PlanDraft { pub steps: Vec<PlanStepDraft> }   // 来自 GatewayReply
pub struct PlanStepDraft { pub intent: String, pub target_tool: Option<String> }
pub struct PlanDigest(pub u64);   // FNV-1a-64；16 hex 展示，≤64 字符
```

契约：`plan_id` 回显注入值；`goal` 逐字节等于 `RunInput.goal`；`steps.len() ∈ 0..=max_steps`；`seq` 从 1 连续；`intent` 非空 ≤200 字符；`target_tool` 若存在必须已在 `ToolCatalog`（`agent.invalid_config, field="target_tool"`）。

**（4）工具调用、参数与观察**

```rust
pub struct ToolCall { pub name: String, pub args: Args,
                      pub idempotency_key: Option<String> }
pub enum ArgValue { Text(String), Int(i64), Bool(bool),
                    List(Vec<ArgValue>), Map(Vec<(String, ArgValue)>) }
pub struct Args(pub Vec<(String, ArgValue)>);   // 有序；Map 有序，保证确定性

pub enum ObservationStatus { Ok, Failed, Rejected }
pub struct Observation {
    pub status: ObservationStatus,
    pub code: Option<String>,        // 透传上游码（parse./image./kpm./tree./tool.）
    pub detail: Option<String>,      // ≤32 Unicode 字符 + '…'
    pub text_chars: u32,             // 截断后
    pub truncated: bool,
    pub output_digest: u64,          // 结果 canonical 摘要（确定性）
}
```

契约：`name` 精确匹配、不折叠大小写；`args` 未知键不静默丢弃（选择阶段即 `failed`，沿用 `agent.tool_unregistered` 之外的参数错误由工具端口返回并投影为 `failed` 观察）；`idempotency_key` 注入则原样透传（E-05）。

**（5）轨迹与步**

```rust
pub struct AgentTrace {
    pub run_id: String, pub plan_id: String, pub goal: String,
    pub plan_seq: u16, pub rounds: u8, pub tool_calls: u8,
    pub state: AgentState, pub termination: Option<TerminationReason>,
    pub steps: Vec<AgentStep>, pub reflects: Vec<ReflectRecord>,
    pub blocked: Vec<BlockedCall>, pub transitions: Vec<TransitionLog>,
    pub pending: Option<PendingCall>,
}

pub struct AgentStep {
    pub seq: u8, pub round: u8, pub state: AgentState, pub tool: String,
    pub args_digest: u64, pub observation: Observation, pub rejected: bool,
}
pub struct ReflectRecord { pub after_step: u8, pub reason: ReflectReason,
                           pub exit: Option<ReflectExit> }
pub enum ReflectReason { Cadence, ConsecutiveFailures, RepeatedCall }
pub enum ReflectExit { Planning, Executing }
pub struct BlockedCall { pub round: u8, pub tool: String, pub args_digest: u64 }
pub struct PendingCall { pub round: u8, pub call: ToolCall }
pub enum TerminationReason {
    GoalReached, AwaitingUser, Cancelled,
    StepBudgetExhausted, BudgetExhausted, ToolUnregistered,
    InvalidTransition, Timeout, UpstreamFailed, TraceLimit,
}
```

**（6）错误与 10 个码（`AGENT_CONTRACT_VERSION=1`）**

```rust
pub struct AgentError {
    pub code: &'static str,          // ∈ 10 个 agent.* 之一
    pub field: Option<String>,       // ≤32 字符
    pub detail: Option<String>,      // ≤32 字符 + '…'
}
pub const AGENT_EMPTY_GOAL: &str = "agent.empty_goal";
pub const AGENT_INVALID_CONFIG: &str = "agent.invalid_config";
pub const AGENT_PLAN_TOO_LONG: &str = "agent.plan_too_long";
pub const AGENT_STEP_BUDGET_EXHAUSTED: &str = "agent.step_budget_exhausted";
pub const AGENT_BUDGET_EXHAUSTED: &str = "agent.budget_exhausted";
pub const AGENT_TOOL_UNREGISTERED: &str = "agent.tool_unregistered";
pub const AGENT_INVALID_TRANSITION: &str = "agent.invalid_transition";
pub const AGENT_TIMEOUT: &str = "agent.timeout";
pub const AGENT_UPSTREAM_FAILED: &str = "agent.upstream_failed";
pub const AGENT_TRACE_LIMIT: &str = "agent.trace_limit";
```

映射：入口 3 码 → `Err`；其余 7 码 → `failed` 终止原因（`code` 与 `termination` 一一对应）。`agent.*` 恰 10 个，不借用 `parse.*`/`image.*`/`kpm.*`/`tree.*`/`idx.*`（E-42）。

**（7）四个端口**

```rust
pub struct GatewayRequest<'a> {
    pub run_id: &'a str, pub round: u8, pub goal: &'a str,
    pub plan: Option<&'a Plan>, pub observations: &'a [Observation],
    pub remaining_steps: u8,
}
pub enum GatewayReply {
    Plan(PlanDraft),
    Calls(Vec<ToolCall>),
    Final,                       // 无工具意图 + 声明终结
}
pub enum GatewayFault { Upstream { request_id: Option<String> }, Malformed }
pub trait GatewayPort {
    fn round(&mut self, req: &GatewayRequest<'_>) -> Result<GatewayReply, GatewayFault>;
}

pub struct ToolMeta { pub name: &'static str, pub confirm_required: bool }
pub struct ToolCatalog { pub items: Vec<ToolMeta> }   // 非空；名字唯一
pub trait ToolPort {
    fn catalog(&self) -> &ToolCatalog;
    fn call(&mut self, name: &str, args: &Args) -> RawToolOutcome;
}
pub enum RawToolOutcome {
    Ok { code: &'static str, text: String, blocks: usize },
    Err { code: &'static str, detail: Option<String>, field: Option<String> },
}

pub enum BudgetVerdict { Available, Exhausted }
pub trait BudgetPort {
    fn precheck(&mut self, run_id: &str, step: u8) -> BudgetVerdict;
}

pub trait ClockPort {
    fn expired(&self, run_id: &str, round: u8, step: u8) -> bool;
}

pub trait CancelSignal { fn is_cancelled(&self) -> bool; }
```

**与 T-03 的边界**：`GatewayPort` 是本 crate 的最小语义端口（`AG-Q-01` A），`sc-gateway` 未来的 `Gateway trait` 由外层适配器实现 `GatewayPort`，把 `GatewayError` 折叠为 `GatewayFault::Upstream{request_id}`，**不引入 `sc-gateway` 依赖**，也不映射为 `BridgeDenied`/`QuotaExhausted`（T-23）。`ToolPort` 同理封装 T-14/15/17/18，`sc-agent` 不命名 `ParseDocument`/`CandidateInput`/`View`。

**Mock 实现要求**（仅 `tests/support/mod.rs`）：`MockGateway` 按脚本顺序消费回合、暴露 `round_calls` 与 `fail_at`；`MockToolPort` 固定返回成功/失败、暴露 `calls`、`retry_count`、`max_inflight` 探针；`MockBudgetPort` 在第 N 次预检返回 `Exhausted`、暴露 `prechecks`；`MockClock` 在第 N 次判定 `expired=true`；`ScriptedCancel` 用 `Cell<bool>` 在第 K 次取样后置真。全部零网络、零写盘、无 `sleep`。

## 2.3 数据模型

### 2.3.1 设计目标

1. 支持「目标→计划→逐步执行→观察回灌→终结」的单次运行全流程，且全流程可逐字段复核（E-21/E-36/§4.4）。
2. 确定性：同输入（目标、配置、注入标识、脚本）下轨迹逐字节相同；不依赖哈希迭代序、随机数、系统时钟、线程调度（E-26/E-34）。
3. 容量：`steps ≤12`、`rounds ≤12`、轨迹 ≤262,144 字节、观察文本 ≤20,000 字符；运行额外内存 ≤8 MiB（E-39/E-40）。
4. 兼容：零 `serde`、零第三方 crate；领域术语与 spec §2 一致（运行/回合/步/轨迹/计划/工具调用/观察）；不定义落库结构（T-08/T-22）。

### 2.3.2 模型实现

```plantuml
@startuml
class RuntimeConfig {
  max_steps: u8
  max_rounds: u8
  max_observation_chars: u32
  max_observation_blocks: u16
  max_trace_bytes: u32
  reflect_every: u8
  max_consecutive_failures: u8
  validate() -> Result<(), AgentError>
}
class RunInput {
  run_id: &str
  plan_id: &str
  goal: &str
  snapshot_id: Option<u64>
}
class AgentTrace {
  run_id: String
  plan_id: String
  goal: String
  plan_seq: u16
  rounds: u8
  tool_calls: u8
  state: AgentState
  termination: Option<TerminationReason>
  pending: Option<PendingCall>
  append_step(AgentStep, TraceBudget) -> Result<(), AgentError>
}
class AgentStep {
  seq: u8
  round: u8
  state: AgentState
  tool: String
  args_digest: u64
  rejected: bool
}
class Observation {
  status: ObservationStatus
  code: Option<String>
  detail: Option<String>
  text_chars: u32
  truncated: bool
  output_digest: u64
}
class Plan {
  plan_id: String
  goal: String
}
class PlanStep {
  seq: u8
  intent: String
  target_tool: Option<String>
}
class PlanDigest {
  value: u64
}
class ToolCall {
  name: String
  idempotency_key: Option<String>
}
class Args {
  entries: Vec<(String, ArgValue)>
}
class TransitionLog {
  from: AgentState
  to: AgentState
  event: AgentEvent
  steps_after: u8
  plan_seq: u16
}
class ReflectRecord {
  after_step: u8
  reason: ReflectReason
  exit: Option<ReflectExit>
}
class BlockedCall {
  round: u8
  tool: String
  args_digest: u64
}
class AgentError {
  code: &'static str
  field: Option<String>
  detail: Option<String>
}

AgentTrace "1" *-- "0..12" AgentStep : steps
AgentTrace "1" *-- "0..12" ReflectRecord : reflects
AgentTrace "1" *-- "0..12" BlockedCall : blocked
AgentTrace "1" *-- "0..16" TransitionLog : transitions
AgentTrace "1" o-- "0..1" PendingCall : pending
AgentTrace "1" o-- "1" Plan : frozen_plan
AgentStep "1" *-- "1" Observation : observation
Plan "1" *-- "0..12" PlanStep : steps
Plan ..> PlanDigest : digest
ToolCall "1" *-- "1" Args : args
RunInput ..> RuntimeConfig : validated_by
@enduml
```

关系说明：`AgentTrace` 组合步/反思/阻断/转移记录（创建即持有所需容量，运行中只增不改）；`Plan` 为聚合只可读，重规划以新计划替换并只保留 `PlanDigest`（避免历史计划膨胀）；`PendingCall` 只在 `awaiting_user` 存在。

**创建与销毁**：`run` 在入口一次性构造 `AgentTrace`（预分配 `Vec` 容量 `max_steps`）与 `TraceBudget`；`resume` 以传入轨迹重建会话（不复制历史步，只续写）；函数返回即整体移交调用方，无全局池、无跨运行共享。

**持久化策略**：无。轨迹为纯内存值，不写文件/cache/redb/云表；检查点与落库由 T-22/T-08 承接（AG-Q-11/AG-C-7）。

**确定性实现要点**：`Args` 用 `Vec` 保序；工具注册清单用 `Vec<ToolMeta>` 顺序查表；`args_digest`/`output_digest` 用 FNV-1a-64（固定 offset basis、逐字节 UTF-8、无随机种子）；禁止 `HashMap` 迭代参与摘要；观察文本截断按 Unicode 标量边界，不按字节切断。

## 2.4 RT-11 回放设计

### 2.4.1 输入与期望

输入「整理这三篇」；三篇固定 `fixtures/web/tech_blog.html`、`fixtures/web/indie_blog.html`、`fixtures/web/wiki_entry.html`（均已存在，AG-Q-19）。

### 2.4.2 回放夹具（`fixtures/replay/rt11/`，5 文件，只读冻结）

行式 DSL（零 JSON、零 serde）：`# round: N` 分节；`plan <seq> <intent> <target_tool?>` 声明计划步；`call <name> <key=value,...>` 声明工具意图；`final` 声明终结。文件与内容契约：

| 文件 | 内容 | 对应回合 |
| --- | --- | --- |
| `round-1.plan` | 12 个 `plan` 行（3 篇 × `source_ingest/source_parse/kp_extract` + `kp_match` + `tree_query` + `tree_plan_attach`）；无 `final` | round 1 |
| `round-2..4.batch` | 3 个 `# round: 2/3/4` 分节，每节 3 个 `call`（同一篇的三个工具，参数互不相同） | round 2–4 |
| `round-5.match` | 1 个 `call kp_match`（3 批候选 + 已有 Kp 视图） | round 5 |
| `round-6.tree` | 2 个 `call`：`tree_query`、`tree_plan_attach`（无副作用，不执行 `tree_attach`） | round 6 |
| `round-7.final` | `final`（无工具意图） | round 7 |

测试仅 `std::fs::read_to_string`（读，不算写盘）；不生成、不改写、不删除夹具；`git status --short fixtures/` 必须为空（E-53）。

### 2.4.3 12 步期望轨迹

| seq | 工具 | 回合 | 期望观察 | 回合末状态 |
| --- | --- | --- | --- | --- |
| 1–3 | `source_ingest` / `source_parse` / `kp_extract`（第 1 篇） | 2 | `ok`；参数各不相同 | 第 3 步后 `reflecting`（`cadence`）→ `ContinuePlan` |
| 4–6 | 同上（第 2 篇） | 3 | `ok` | 第 6 步后 `reflecting`（`cadence`）→ `ContinuePlan` |
| 7–9 | 同上（第 3 篇） | 4 | `ok` | 第 9 步后 `reflecting`（`cadence`）→ `ContinuePlan` |
| 10 | `kp_match` | 5 | `ok`；无新 Kp 时 `class` 允许全 `same` | 不触发（10 % 3 ≠ 0） |
| 11 | `tree_query` | 6 | `ok`；只读树视图 | 不触发 |
| 12 | `tree_plan_attach` | 6 | `ok`；只读挂接计划，**不执行** `tree_attach` | 第 12 步后 `reflecting`（`cadence`）→ `ContinuePlan` |

第 12 步后 `round=7`：`round-7.final` 无工具意图 + 终结 → T-5 `done`，`termination=goal_reached`。`reflecting` 共 4 次（第 3/6/9/12 步），每次 `reflect_exit ∈ {planning, executing}`；第 12 步后**必须** `executing`，否则无法进入 round 7（AG-A-11-8）。

### 2.4.4 RT-11 断言映射

| # | 断言 | 期望值 | 证据用例 |
| --- | --- | --- | --- |
| 1 | `steps.len()` / `seq` | `=12`；`1..=12` 连续 | `ag_rt11_trace_assert` |
| 2 | 工具序列 | 逐项等于 §2.4.3；去重计数 `=7` | `ag_rt11_trace_assert` |
| 3 | 重复调用 | 同「工具名+参数摘要」出现次数 `=1`；`blocked.len()=0` | `ag_rt11_trace_assert` |
| 4 | 终态 | `done` + `goal_reached`；`rounds=7` | `ag_rt11_trace_assert` |
| 5 | 副作用工具未触达 | 轨迹不含 `tree_attach`/`kp_resolve`/`image_understand` | `ag_rt11_trace_assert` |
| 6 | 确定性 | 同脚本 100 次 `distinct_digests=1` | `ag_rt11_determinism_100` |
| 7 | 轨迹上限 | canonical 渲染 ≤262,144 字节；`steps ≤12` | `ag_rt11_trace_cap` |
| 8 | 反思 | `reflects.len()=4`；第 12 步 `exit=executing` | `ag_rt11_trace_assert` |

**轨迹大小**：12 步的观察以「码 + 摘要 + 截断标记」为主（每步 ≤200 字符），估计实体约 3–5 KiB，远低于 262,144；`ag_rt11_trace_cap` 打印实测字节并以硬上限断言，不用估算值代替证据。**确定性证据**：canonical 渲染（字段固定顺序 + `\n` 分隔）字符串逐字节比较，`runs=100`，`distinct_digests=1`。

## 2.5 错误、降级与取消

| 场景 | 触发点 | 处置 | 轨迹 | 端口调用 |
| --- | --- | --- | --- | --- |
| 目标空/超 200 | `run` 入口 | `Err(agent.empty_goal)` / `Err(agent.invalid_config, field="goal")` | 不创建 | 0 |
| 配置越界 | `run` 入口 | `Err(agent.invalid_config, field=<字段>)`，不静默夹紧 | 不创建 | 0 |
| 端口缺失/清单空 | `run` 入口 | `Err(agent.invalid_config, field="<port>|catalog")` | 不创建 | 0 |
| 计划 > `max_steps` | 计划校验 | `Err(agent.plan_too_long, field="steps")` | 不创建 | 仅 1 次计划回合 |
| 非法转移 | 事件投递 | `Err(agent.invalid_transition, field="<from>→<to>")`，状态与轨迹不变 | 不变 | 0 |
| 未注册工具 | 选择 | `failed(agent.tool_unregistered, field="tool")` | 保留已完成步 | 该工具 0 次 |
| 工具失败 | 调用返回 | 观察 `failed` + 透传码；不重试；连续 2 次 → `reflecting` | 追加失败步 | 1 次 |
| 预算耗尽 | 预检 | `failed(agent.budget_exhausted)`，保留前 N 步 | 保留 | 预检 `steps+1` |
| 步数耗尽 | 回合开始（新回合含工具意图） | `failed(agent.step_budget_exhausted)`，不执行第 13 次 | 12 步 | 0（新回合无调用） |
| 时钟超时 | 回合/步前判定 | `failed(agent.timeout)`，保留超时前步 | 保留 | 0 |
| 模型端口失败 | 回合 | `failed(agent.upstream_failed)`，回显 `request_id`；不重试、不映射 | 保留 | 1 次 |
| 轨迹不可收敛 | 追加后 | 先缩观察；仍超 → `failed(agent.trace_limit)` | 保留已缩步 | 0 |
| 取消（任意非终态） | 5 个检查点 | `cancelled`，立即冻结 | 保留 | 之后 0 |
| 用户拒绝 | `resume` | `cancelled`，不执行 pending | 保留 | 0 |
| 未登记事件 | 转移 | `Err(agent.invalid_transition)`，`silent_done=0` | 不变 | 0 |

**互斥与优先级**：终态保护（`done/failed/cancelled` 后零副作用）；「终结声明」优先于 reflect、「取消」优先于本回合剩余意图、「先到者生效、后到者 `suppressed`」（E-17）。**降级红线**：任何失败都不得静默转 `done`，不得借用 `parse.*`/`image.*`/`kpm.*`/`tree.*`/`idx.*` 码；`quota_`/`auth_`/`gateway_` 的具体映射与重试归 T-23（AG-Q-16/E-45）。

**`agent.invalid_transition` 的两条语义**（消解 E-11 与 §6.6 的张力）：①**外部投递**白名单外事件 → 返回 `Err(agent.invalid_transition)`，源态与轨迹**不变**（`done` 仍为 `done`），满足 E-11/E-12 验收的「终态仍 `done`、`tool_calls=0`」，不写成 `failed`；②**内部状态自检**发现不可能组合（如 `reflecting` 收到 `ConfirmRequired`）→ 记 `failed` + 该码并保留已完成步。两者共用同一码值，不新增第 11 个 `agent.*`。

## 2.6 测试设计

### 2.6.1 文件与预算（`tests` 合计 **490 ≤ 500**；`ag_` 用例 **49 ≥ 24**）

| # | 文件 | 职责 | 预算（行） | 用例数 |
| --- | --- | --- | --- | --- |
| T-1 | `tests/support/mod.rs` | fixture 定位（`CARGO_MANIFEST_DIR/../..`）、`MockGateway`/`MockToolPort`/`MockBudgetPort`/`MockClock`/`ScriptedCancel`、DSL 解析、canonical 渲染、计数探针 | 75 | — |
| T-2 | `tests/ag_state.rs` | `ag_states_closed`、`ag_start_planning`、`ag_transition_table`（10 显式边 + 4 源取消）、`ag_invalid_transition`、`ag_terminal_frozen`、`ag_terminal_unique`、`ag_reflect_trigger`、`ag_reflect_exit`、`ag_ports_complete`、`ag_cancel_from_any` | 100 | 10 |
| T-3 | `tests/ag_plan.rs` | `ag_plan_shape`、`ag_plan_from_port`、`ag_plan_readonly`、`ag_plan_empty`、`ag_plan_too_long`、`ag_plan_determinism_100` | 62 | 6 |
| T-4 | `tests/ag_loop.rs` | `ag_loop_phases`、`ag_serial_calls`、`ag_no_tool_retry`、`ag_repeat_call`、`ag_tool_failure_observe`、`ag_observation_truncate`、`ag_tool_unregistered`、`ag_step_count`、`ag_observation_determinism` | 92 | 9 |
| T-5 | `tests/ag_guard.rs` | `ag_entry_goal_bounds`、`ag_empty_goal`、`ag_config_defaults`、`ag_config_invalid`、`ag_undefined_rejected`、`ag_outcome_exclusive`、`ag_error_namespace`、`ag_detail_redact`、`ag_ids_injected`、`ag_timeout`、`ag_upstream_failed`、`ag_budget_precheck`、`ag_budget_exhausted`、`ag_step_budget`、`ag_trace_step_cap`、`ag_trace_bytes_cap`、`ag_cancel_no_side_effect`、`ag_await_confirm`、`ag_determinism_100` | 103 | 19 |
| T-6 | `tests/ag_rt11.rs` | `ag_rt11_trace_assert`、`ag_rt11_determinism_100`、`ag_rt11_trace_cap` | 42 | 3 |
| T-7 | `tests/ag_perf.rs` | `ag_perf_step_p95`、`ag_perf_memory_bound`（`#[ignore]`，手工 `--release`） | 16 | 2 |
| **合计** | | | **490** | **49** |

**用例分配口径**：AG-A-02（9）/ A-03（4）/ A-04（4）/ A-05（1）/ A-06（1）/ A-07（7 + perf 2）/ A-08（3）/ A-09（10，`ag_invalid_transition` 归 A-02 不重复计）/ A-10（4）/ A-11（4）；合计 **49**。AG-A-12/13/14 为脚本与检索判据，不出现在 `ag_` 计数中。spec `AG-A-02…11` 命令中的 **47 个具名用例 + 2 个 `ag_perf_*`** 全部存在，无改名、无并名，避免验收命令落空。

**隔离与无副作用**：全部函数 `ag_` 前缀；不复用 `tl_`/`tlk_`/`kpm_`/`tr_`/`idx_`/`si_`；无 `TcpStream`/HTTP 客户端/`tempfile`/`sleep`；fixture 只读；不写任何路径（`git status --short fixtures/` 为空）。

**Mock 漂移防护**：`MockToolPort` 的 `catalog()` 固定 7 个 RT-11 工具名并另注入 1 个未注册名用于负例；`MockGateway` 的脚本指纹在 support 内单点定义，RT-11 与单元用例共用同一脚本常量，避免「测试脚本与夹具各写一份」。

## 2.7 门禁与回滚

**唯一脚本改动**（单点、1 行；`ENTRY_MAX_LINES` 与 `check_skeleton_size` 断言保留）：

```diff
-SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core", "sc-ingest", "sc-tools"}
+SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core", "sc-ingest", "sc-tools", "sc-agent"}
```

期望证据：`python3 -B scripts/check_repo_hygiene.py` → `entries=9 checked=5 violations=0`、`passed=8` 不变；`python3 -B scripts/verify_deps.py` → `unlisted=0 stale=0`、指纹不变。

**零改清单**：`Cargo.toml`（workspace 与 `crates/sc-agent/Cargo.toml`）、`Cargo.lock`、`scripts/scverify/contracts.py`（`EXPECTED_MEMBER_NAMES`/边数/指纹）、`scripts/verify_deps.py`、其余脚本、`fixtures/web/**`、其他 crate、其他 `docs/**`。**RT-11 新增**仅 `fixtures/replay/rt11/` 5 文件（只读资产，不计入 `src`/`tests` 预算）。

**回滚**（4 步，全部可逆）：1）`git restore scripts/check_repo_hygiene.py`（`checked` 回 6）；2）删除 `crates/sc-agent/src/{types,state,plan,loop,ports,errors}.rs` 并 `git restore crates/sc-agent/src/lib.rs`；3）删除 `crates/sc-agent/tests/`；4）删除 `fixtures/replay/rt11/`。`Cargo.toml`/`Cargo.lock`/`contracts.py` 无需回滚。

## 2.8 风险与需确认项

| # | 风险 | 触发条件 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **状态漏边** | 白名单实现为散落 `match` 分支，新增分支未同步测试 | 10 条边不可全达，`ag_transition_table` 失败 | 单点常量表 + 双向遍历（每边 1 正例、白名单外 1 负例） |
| R-2 | **Mock 漂移** | 测试内联脚本与 `fixtures/replay/rt11/` 各写一份 | RT-11 通过但真实适配器行为不一致 | support 单点定义脚本指纹；RT-11 只读夹具并断言 `5` 文件哈希不变 |
| R-3 | **轨迹爆炸** | 观察原文未截断、`blocks` 未限 200、重复记录全量 plan 历史 | 超 256 KiB / 内存超 8 MiB，`agent.trace_limit` 被误触发 | 追加时扣减 `TraceBudget`；只存 `PlanDigest`；`ag_trace_bytes_cap` 断言 |
| R-4 | **工具注册不一致** | `ToolCatalog` 名字与 T-14/15/17/18 入口拼写不一致（如 `tree_plan_attach` vs `tree_plan`） | 选择阶段全判未注册，RT-11 在第 1 步失败 | 清单在 support 与 `ports.rs` 单点定义；`ag_rt11_trace_assert` 逐项比对 7 个名字 |
| R-5 | **预算超额** | 49 例 + 长断言挤爆 `tests ≤500`；`src` 因公开签名膨胀超 600 | AG-A-13 否决，整体未通过 | 每文件预算硬约束；超限优先合并 perf/确定性用例、抽辅助到 support，**不删断言** |
| R-6 | **骨架门禁回退** | 误删整段 `check_skeleton_size` 或改 `ENTRY_MAX_LINES` | `passed=8` 下降，T-06 约束被废除 | 只改一行常量；评审核对 `git diff scripts/` 仅 1 行 |
| R-7 | **确定性被哈希序破坏** | 用 `HashMap` 存参数/注册表，迭代顺序参与摘要 | 100 次轨迹出现多个 digest | `Vec` 保序 + FNV-1a 单遍；`ag_determinism_100` 与三个 determinism 用例 |
| R-8 | **取消与预算竞态** | 同一检查点同时读到取消与耗尽 | 终态二选一未定，`suppressed` 计数错 | 固定检查顺序（取消优先）、单飞语义、`ag_terminal_unique` 断言先到者生效 |
| R-9 | **工具失败被当致命** | 把 `Err(ToolError)` 直接收敛 `failed` | 与 E-32「失败转观察」冲突，RT-11 提前终止 | 观察投影只产 `status=failed`；仅 `tool_unregistered` 等状态级失败终止 |
| R-10 | **入口行数假设失效** | 忘记先移除骨架集合即写 48 行 `lib.rs` | `check_repo_hygiene` 报 `>15 行`，门禁红 | 实现第一步先改脚本常量，再写代码 |

**需确认项：0**。全部口径已由 AG-Q-01…20 推荐 A 覆盖；本文件未引入新裁决，未修改其他文档。