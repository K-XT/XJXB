# 需求规格 · sc-agent 运行时首个切片：状态机 + 计划生成 + 工具循环（T-20）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**AG-Q-01…20 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**54 条**（`AG-E-01…AG-E-54`；类型分布见附录 A）
> 特性锚点：**F9**；对应 `docs/todo.md` 第 **80** 行 **T-20**「状态机 + 计划生成 + 工具循环，跑通 RT-11」，crate `sc-agent`（A4，未开始 0%）
> 上游基线：`docs/project-overview.md` §5 F9 / §8 硬约束 2/5 / §9 术语（Run、Tool）/ §10（F9 → A4 → RT-11~14）· `docs/architecture.md` §2 A4 / §4.1（Agent 不直接写库）/ §4.2（执行循环状态图）/ §6（上下文五分区）/ §7（轨迹落云表）/ §8（工具循环打转、积分耗尽）/ §5.3（云错误映射）· `docs/development.md` §4.1（`XxxError`、禁裸 `unwrap`）/ §4.2（单飞、并发 ≤2、超时）/ §4.4（`run_id/step/tool` 日志）/ §6（禁止单测调真模型、`MockGateway` + `fixtures/replay`）/ §7 RT-11（≤12 步、无同工具同参重复、终态 `done`）· `docs/agent.md` §2 R1/R3 / §5.3（改状态机须先问）/ §6.1（工具注册流程）· `docs/specs/workspace_skeleton/spec.md` §5.2.1-3（`sc-agent → sc-core / sc-tools`，**不得依赖 `sc-store`**）/ §5.6（A6 依赖树断言）· `docs/specs/sc_tools/spec.md`（T-14：`invoke` 三工具、`ToolError{code,source,detail,field,limit}`、`ToolName` 三元素、不新增 `tool.*`）· `docs/specs/sc_tools/kp_extract/spec.md`（T-15：`kp_extract` 函数级入口、`KpExtractOutcome`）· `docs/specs/sc_tools/kp_match/spec.md`（T-17：`kp_match`/`kp_resolve`/`kp_undo`、`kpm.*`、快照由调用方注入）· `docs/specs/sc_tools/tree/spec.md`（T-18：`tree_*` 五入口、`tree.*`、`TreeView` 只读投影）· `docs/specs/sc_store/spec.md`（T-08：积分账本只由 `sc-store` 落库；`sc-agent` 不调 `db.*`）· `docs/specs/sc_index/spec.md`（T-16：独立编号与预算写法）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`AG-E-01…54`、`AG-A-01…14`、`AG-Q-01…20`、`AG-C-1…10`、`AG-G-01…12`。**不重定义** T-06/T-07/T-08/T-14/T-15/T-16/T-17/T-18/T-19 的任何既有编号。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`scripts/**`、`fixtures/**`；冲突只登记附录 C，缺口只登记附录 E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现、不引入依赖。
> 4. **不假设** T-03 `Gateway`/`MockGateway`、T-21 上下文预算、T-22 检查点、T-23 错误映射与积分闸门、T-24~T-28 UI 已就位；四者未实现的状态如实写入附录 E。
> 5. **冲突遵循上游**：状态集合与合法转移以 `architecture.md` §4.2 为准，**不得新增**状态；依赖方向以 `workspace_skeleton` §5.2.1-3 为准（`sc-agent` 不得依赖 `sc-store`，**不得依赖** `sc-gateway`/`sc-parser`）；步数以 RT-11 ≤12 为准；并行裁决项全部进附录 B，正文按推荐 A 起草。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-agent/src/lib.rs` 仅 **3** 行 `//!`；`crates/sc-agent/Cargo.toml` 只有 2 条内部依赖 `sc-core`、`sc-tools`，**外部依赖 0**、无 `[dev-dependencies]`；`crates/sc-agent/tests/` **不存在**。
> - `crates/sc-gateway/src/lib.rs` 仅 **3** 行 `//!`，**无** `Gateway` trait、**无** `MockGateway`；T-03 在 `docs/todo.md:31` 为**未开始 0%**。
> - `sc-tools` 可调用入口共 **12** 个：`invoke` 覆盖 `source_ingest`/`source_parse`/`image_understand`（`ToolName` 三元素、`rules::tool_names()` 长度 3）；函数级 `kp_extract`、`kp_match`、`kp_resolve`、`kp_undo`、`tree_query`、`tree_plan_attach`、`tree_attach`、`tree_reorg`、`tree_undo`。**无** `ToolSpec`/`ToolRegistry` 类型（`grep -rn "ToolSpec" crates/` 命中 0）。
> - `fixtures/` 现有 `web/`（12 html + `expected/` 与 `edge/`）、`docs/`、`images/`、`kp/`、`tree/`、`framework/`；**无** `fixtures/replay/`。
> - `scripts/check_repo_hygiene.py:16-17`：`ENTRY_MAX_LINES=15`、`SKELETON_PHASE_CRATES = 9 成员 − {sc-core, sc-ingest, sc-tools}` ⇒ **含 `sc-agent`**，入口受 15 行与业务关键字限制；`scripts/scverify/contracts.py`：`EXPECTED_ALLOWED_EDGE_COUNT=21`、`EXPECTED_MEMBER_NAMES` 9 个、`FROZEN_CONTRACT_SHA256=1a813c76…5dcdc9`。
> - `scripts/verify_deps.py` 的 `check_dev_edges` 对 workspace 内部 dev/build 依赖边**直接判失败**（`dev_edges=0 build_edges=0`）。
> - T-21、T-22、T-23 在 `docs/todo.md:81-82` 均为**未开始 0%**；T-19 种子大纲为进行中 95%，`fixtures/framework/framework.txt` 已含 51 节点。

> **范围**：只覆盖 `sc-agent` 的**运行入口与能力端口注入、状态集合与转移表、计划生成、工具循环（选择→调用→观察→继续/终止）、单轮与多轮终止、轮次/步数/预算上限、失败与取消、错误命名空间、确定性、RT-11 轨迹断言、预算与门禁**。**不含**上下文五分区压缩与裁剪（T-21）、检查点与进程恢复（T-22）、云错误映射与积分闸门（T-23，`sc-gateway`）、工具实现（T-14/T-15/T-17/T-18）、prompt 文案与渲染、UI 对话面板与工具轨迹折叠（T-27）、任何真实模型调用与联网。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责以确定性状态机驱动一次 Agent 运行的多轮「规划 → 工具执行 → 观察回灌」，产出可回放、可断言的运行轨迹，实现 F9「Agent 自主编排」的机器可复核部分。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 任务目标 | 用户（经 UI/CLI 后续接入） | 一句自然语言目标，如「整理这三篇」，1–200 字符 |
| I-2 | 运行配置 | 调用方 | 最大步数/轮次、观察截断上限、轨迹字节上限、Reflecting 触发阈值 |
| I-3 | 模型能力端口 | 调用方注入（T-03 未来实现；本轮为注入桩） | 一次模型回合的请求与结构化输出（含工具调用意图、是否终结）；**本组件不联网** |
| I-4 | 工具能力端口 | 调用方注入（封装 T-14/T-15/T-17/T-18 公开入口） | 工具名 → 参数 → 工具结果（成功/失败）的一次调用 |
| I-5 | 预算端口 | 调用方注入（T-23 未来实现；本轮为注入桩） | 每次工具调用前的可用性预检结论 |
| I-6 | 时钟/边界端口 | 调用方注入 | 空闲超时与绝对截止判定；**本组件不读系统时钟** |
| I-7 | 取消信号与用户裁决 | 调用方（UI/CLI 后续接入） | 取消；对需确认工具的确认/拒绝 |
| I-8 | 注入标识 | 调用方 | `run_id`、`plan_id`、`snapshot_id` 等，保证零随机、零时间源 |

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 运行轨迹（`AgentTrace`） | 调用方（UI/CLI/后续 T-22、T-27） | 有序步序列、回合号、工具名、参数摘要、观察摘要、终止原因 |
| O-2 | 终态结论 | 调用方 | `done` / `failed` / `cancelled` / `awaiting_user` 四类之一 + 唯一终止原因 |
| O-3 | 计划（`Plan`） | 调用方 / 轨迹 | 目标分解的有序步骤清单，只读 |
| O-4 | 入口拒绝错误（`AgentError`） | 调用方 | `agent.*` 稳定错误码 + 定位字段 |
| O-5 | 模型回合请求 | 模型能力端口（I-3） | 结构化请求对象；**不含**网络调用、不含积分记账 |
| O-6 | 工具调用请求 | 工具能力端口（I-4） | 工具名 + 参数 + 幂等键（若注入） |
| O-7 | 步完成事件 | 调用方（供 T-22 后续挂钩） | 每步序号 + 工具 + 结果类别；**本组件不落盘** |

## 1.4 职责边界

1. **不做模型与网络**：不联网、不持有 SDK、不拼 `/.cloud/llm/*`（R1）；模型交互只经 I-3 能力端口。
2. **不做工具实现**：不实现解析、抽取、匹配、树操作；工具调用只经 I-4 能力端口转发到 T-14/T-15/T-17/T-18 的公开入口。
3. **不写盘、不持久化**：不写文件、不写 `redb`、不写云表、不调 `db.*`；检查点与续跑归 T-22，运行轨迹落库归 T-08/T-22（AG-C-7）。
4. **不做上下文预算与压缩**：不实现五分区比例、不压缩工具观察、不裁检索片段（T-21）；本组件只按配置做**定长截断**并置截断标记。
5. **不做错误映射与积分闸门**：`quota_`/`auth_`/`gateway_` 的映射、重试次数、只读切换归 T-23（`sc-gateway`）；本组件只消费预算预检结论与端口失败类别。
6. **不做 UI**：不渲染对话、不折叠轨迹、不画确认卡（T-27/T-28）。
7. **不生成 prompt 文案**：不定义系统提示、模板、分隔符；请求对象只承载业务字段。
8. **不构造领域实体**：不生成 `Kp`/`Node`/`Source`/ID；接收或转发调用方注入值。

# 2. 领域术语

**运行（Run）**
: 一次完整 Agent 任务执行，从接收目标到进入终态；以调用方注入的 `run_id` 标识，同一运行内模型调用单飞。

**回合（Round）**
: 一次模型交互回合，对应一次经模型端口取得的响应；携 0 或多个工具调用意图，可声明终结。

**步（Step）**
: 一次已执行的工具调用；`seq` 从 1 开始严格递增，是 RT-11「≤12 步」的唯一计数单位。备注：模型回合与计划生成不占步。

**轨迹（Trace）**
: 一次运行的只读结果对象，含有序步序列与终止原因；本组件只返回内存值，不落盘。

**计划（Plan）**
: 目标的有序步骤清单，`plan_id` 由调用方注入；只读，不产生工具副作用。

**工具调用（ToolCall）**
: 「工具名 + 参数 + 可选幂等键」的三元组，由模型回合产出，经工具能力端口执行。

**观察（Observation）**
: 一次工具调用的结果在轨迹中的投影（成功/失败类别 + 截断后的文本 + 字符数）；供下一回合回灌。

**状态（State）**
: 运行机所处阶段，封闭七值：`planning`、`executing`、`reflecting`、`awaiting_user`、`done`、`failed`、`cancelled`。

**能力端口（Port）**
: 由调用方注入、本组件只依赖其语义不依赖实现的边界；本规格定义 4 个：模型端口、工具端口、预算端口、时钟端口。

**重复调用**
: 同一运行内「工具名相同且参数规范化摘要相同」的第二次调用；第二次即视为打转。

**所需确认工具（confirm-required）**
: 声明有副作用、执行前必须获得用户裁决的工具；命中即进入 `awaiting_user`。

**终止原因（TerminationReason）**
: 运行收敛的唯一原因，取值封闭；`done`/`failed`/`cancelled`/`awaiting_user` 各自映射到固定子集。

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（宿主/CLI）**：发起运行、注入能力端口与标识、消费轨迹与终态；负责把轨迹交给 UI 或后续 T-22。
2. **人工确认者（后续 T-27 承载）**：对需确认工具给出确认/拒绝；本组件只提供挂起与恢复入口，不渲染确认卡。
3. **测试与评审者**：构造 `ag_` 用例、注入确定性桩端口、核对 RT-11 轨迹断言与门禁证据。

## 3.2 外部系统

1. **模型网关（A3，`sc-gateway`，T-03 未开始）**：未来提供 `Gateway` trait 与 `MockGateway`；本轮本组件只依赖注入的模型端口语义，**不引用其类型**（AG-C-1）。
2. **工具层（A5，`sc-tools`）**：提供 12 个公开入口；本组件经工具端口调用，不直接使用 `ToolArgs`/`ParseDocument`/`TreeView` 等具体类型（AG-Q-02）。
3. **存储访问（A9，`sc-store`）**：本组件**不依赖**、不调用；轨迹与账本落库归 T-08/T-22（R3）。
4. **测试回放夹具（`fixtures/replay/`，尚不存在）**：离线脚本化模型回合，替代真实模型；只读、冻结（AG-Q-19）。

## 3.3 交互上下文

```plantuml
@startuml
actor "调用方\n(宿主/CLI)" as Caller
actor "人工确认者\n(T-27 后续)" as Human
participant "sc-agent\n运行时 (A4)" as Agent
participant "模型能力端口\n(注入桩 / T-03 未来)" as Model
participant "工具能力端口\n(封装 T-14/15/17/18)" as Tool
participant "预算端口\n(注入桩 / T-23 未来)" as Budget

Caller -> Agent : start(goal, config, run_id)
Agent -> Model : 回合请求（计划 / 决策）
Model --> Agent : 工具调用意图 或 终结声明
Agent -> Budget : 调用前预检
Budget --> Agent : 可用 / 耗尽
Agent -> Tool : 单次工具调用（串行）
Tool --> Agent : 观察（成功/失败 + 截断文本）
Agent -> Human : awaiting_user（仅 confirm-required 工具）
Human --> Agent : 确认 / 拒绝
Agent --> Caller : AgentTrace + 终态 + 终止原因
@enduml
```

# 4. DFX 约束

## 4.1 性能 / 可靠性

1. **单步开销**：在 1 核、可用内存 ≥512 MB 下，除端口调用耗时外，本组件自身单步处理（校验 + 摘要 + 轨迹追加）p95 ≤ 2 ms（不含工具执行、模型耗时）。证据：`ag_perf_` 实测；落点 `AG-A-07`。
2. **有界内存**：单次运行额外内存 ≤ 8 MiB + 轨迹上限；不得 OOM/abort；观察文本按配置截断后持有。落点 `AG-A-07`。
3. **确定性**：同输入（目标、配置、注入标识、脚本化端口响应）下，轨迹逐字节相同；不依赖哈希迭代顺序、随机数、系统时钟、线程调度。落点 `AG-A-10`。
4. **失败不产生半成品**：入口拒绝时返回 `Err` 且不返回轨迹；运行期失败时轨迹必须完整到失败步为止，不含未执行步骤。落点 `AG-A-09`。
5. **单飞**：同一运行内不得并行发起两个模型回合或两个工具调用；并发仅允许来自不同运行。落点 `AG-A-05`。

## 4.2 安全性 / 可维护性 / 兼容性

1. **零网络**：`crates/sc-agent/src` 中不得出现网络客户端、URL、云桥关键词；证据：检索命中 0；落点 `AG-A-12`。
2. **零写盘**：不得出现文件写入、临时文件、`redb`、`db.` 调用；证据：检索命中 0 + `git status --short`；落点 `AG-A-12`。
3. **原文最小暴露**：错误 `detail` 截断至 ≤32 个 Unicode 字符；轨迹参数摘要不保存正文全文；观察文本按配置截断。落点 `AG-A-09`。
4. **可审计字段**：每步可回溯 `run_id`/`step`/`tool`/结果类别（`development.md` §4.4），由轨迹承载且不含时间戳。落点 `AG-A-11`。
5. **端口兼容**：模型端口/工具端口/预算端口的语义变更须升 `AG_CONTRACT_VERSION`（初始 `1`）；删除或改义须升主版本并登记。落点 `AG-A-13`。

# 5. 核心能力

## 5.1 运行入口与能力端口注入

1. **目标必填且有界（AG-E-01）**（普遍型）：The sc-agent shall 要求任务目标去除首尾空白后非空且 Unicode 字符数 ≤200；超界或空即入口拒绝。
   a. 验收条件：空串/空白串 → `Err(agent.empty_goal)`；201 字符 → `Err(agent.invalid_config, field="goal")`；200 字符 → 通过；证据：`ag_entry_goal_bounds`；落点 `AG-A-09`。
2. **四端口必须注入（AG-E-02）**（普遍型）：The sc-agent shall 只经注入的模型端口、工具端口、预算端口、时钟端口与外部交互；任一端口缺失时运行不得启动。
   a. 验收条件：缺任一端口 → `Err(agent.invalid_config, field=<port>)`；四端口齐备 → 启动成功；证据：`ag_ports_complete`；落点 `AG-A-02`。
3. **零联网（AG-E-03）**（普遍型）：The sc-agent shall 不发起任何网络请求、不读取任何 URL、不持有 SDK 句柄。
   a. 验收条件：`grep -rnE "reqwest|hyper|http://|https://|cloud/llm|createWorkBuddyCloud" crates/sc-agent/src` 命中 0；证据：检索输出；落点 `AG-A-12`。
4. **零写盘与零持久化（AG-E-04）**（普遍型）：The sc-agent shall 不写文件、不写缓存、不写云表、不产生检查点；运行结果只以内存值返回。
   a. 验收条件：`grep -rnE "std::fs|File::|OpenOptions|tempfile|redb|db\." crates/sc-agent/src` 命中 0；运行前后 `git status --short` 无新增；证据：检索 + `git status`；落点 `AG-A-12`。
5. **标识全注入（AG-E-05）**（普遍型）：The sc-agent shall 使用调用方注入的 `run_id`/`plan_id`/`snapshot_id`，禁止自行生成 ID、读时钟或取随机数。
   a. 验收条件：`grep -rnE "SystemTime|Instant::now|rand|Ulid::new" crates/sc-agent/src` 命中 0；轨迹内标识与注入值逐字节相等；证据：`ag_ids_injected`；落点 `AG-A-10`。
6. **配置默认值与上限（AG-E-06）**（普遍型）：The sc-agent shall 使用封闭默认值 —— `max_steps=12`、`max_rounds=12`、`max_observation_chars=20_000`、`max_observation_blocks=200`、`max_trace_bytes=262_144`、`reflect_every=3`、`max_consecutive_failures=2`；调用方可下调，不得超过上限。
   a. 验收条件：缺省配置生效且字段值等于上表；`max_steps=13` → 拒绝；证据：`ag_config_defaults`；落点 `AG-A-07`。
7. **配置非法拒绝（AG-E-07）**（异常型）：If 任一配置字段越界（步数 >12、轮次 >12、观察字符 >20,000、轨迹字节 >262,144、`reflect_every=0`），then the sc-agent shall 返回 `Err(agent.invalid_config, field=<字段>)`，不得静默夹紧。
   a. 验收条件：逐字段越界各 1 例 → 均 `Err` 且 `field` 命中；`detail` ≤32 字符；证据：`ag_config_invalid`；落点 `AG-A-09`。

## 5.2 状态机

1. **状态集合封闭（AG-E-08）**（普遍型）：The sc-agent shall 仅使用七状态 `planning`/`executing`/`reflecting`/`awaiting_user`/`done`/`failed`/`cancelled`，与 `architecture.md` §4.2 一致，不得新增状态。
   a. 验收条件：状态枚举变体数 = 7；`grep` 无第八状态标识；证据：`ag_states_closed`；落点 `AG-A-02`。
2. **初始态（AG-E-09）**（事件型）：When 一次运行启动，the sc-agent shall 由初始伪态进入 `planning`，且首条轨迹记录 `state=planning`。
   a. 验收条件：轨迹首步 `state=planning`；`round=1`；证据：`ag_start_planning`；落点 `AG-A-02`。
3. **转移白名单（AG-E-10）**（普遍型）：The sc-agent shall 只允许以下转移：`planning→executing`、`executing→executing`、`executing→reflecting`、`executing→awaiting_user`、`executing→done`、`executing→failed`、`reflecting→planning`、`reflecting→executing`、`awaiting_user→executing`、`awaiting_user→cancelled`，以及任意非终态「收到取消」的单边转移至 `cancelled`。
   a. 验收条件：10 条合法边逐条可达；白名单外 1 条边 → `agent.invalid_transition`；证据：`ag_transition_table`；落点 `AG-A-02`。
4. **非法转移拒绝（AG-E-11）**（异常型）：If 收到白名单外的转移请求，then the sc-agent shall 返回失败结论 `agent.invalid_transition`（含 `field` 为边名），且不执行该转移对应的任何工具调用或端口调用。
   a. 验收条件：构造 `done→executing` → 终态仍 `done`、`tool_calls=0`、`invalid_transition=1`；证据：`ag_invalid_transition`；落点 `AG-A-02/09`。
5. **终态不可再转移（AG-E-12）**（异常型）：If 运行已进入 `done`/`failed`/`cancelled`，then the sc-agent shall 拒绝一切后续转移与工具调用，且不得改写已有轨迹。
   a. 验收条件：终态后再投递事件 → 轨迹长度不变、`post_terminal_calls=0`；证据：`ag_terminal_frozen`；落点 `AG-A-02`。
6. **Reflecting 触发（AG-E-13）**（状态型）：While 运行处于 `executing`，the sc-agent shall 在「累计工具调用数为 `reflect_every` 的整数倍」或「连续工具失败数达到 `max_consecutive_failures`」时转入 `reflecting`，并记录 `reflect_reason`；该判定只在**当前回合的工具调用全部执行完、下一回合开始前**进行，不得中途打断已下发的一批调用。
   a. 验收条件：第 3 步（回合末）后 `state=reflecting`；连续 2 次失败后 `reflect_reason=consecutive_failures`；一回合 3 调用不被 reflect 截断（`mid_round_reflect=0`）；证据：`ag_reflect_trigger`；落点 `AG-A-02`。
7. **Reflecting 出口（AG-E-14）**（状态型）：While 处于 `reflecting`，the sc-agent shall 只允许两个出口——`planning`（重规划，产生新回合并刷新计划）或 `executing`（继续原计划）；出口必须记录在轨迹中。
   a. 验收条件：两个出口各 1 例；`reflect_exit` 字段为封闭两值之一；证据：`ag_reflect_exit`；落点 `AG-A-02`。
8. **取消可达任意非终态（AG-E-15）**（事件型）：When 调用方投递取消，the sc-agent shall 立即由当前非终态（`planning`/`executing`/`reflecting`/`awaiting_user`）转入 `cancelled`，并在转移前**不**发起新的工具调用。
   a. 验收条件：四状态各 1 例 → 均 `cancelled`；取消后 `tool_calls_delta=0`；证据：`ag_cancel_from_any`；落点 `AG-A-08`。
9. **AwaitingUser 挂起与恢复（AG-E-16）**（状态型）：While 命中 confirm-required 工具，the sc-agent shall 进入 `awaiting_user` 并挂起；仅在收到确认（→`executing`）或拒绝（→`cancelled`）后继续，挂起期间不得执行该工具。
   a. 验收条件：命中 → `state=awaiting_user` 且 `tool_calls=0`；确认后执行且 `seq+1`；拒绝 → `cancelled`；证据：`ag_await_confirm`；落点 `AG-A-08`。
10. **终态唯一（AG-E-17）**（普遍型）：The sc-agent shall 使一次运行恰有一个终态，且 `done`/`failed`/`cancelled` 互斥；`awaiting_user` 不是终态。
    a. 验收条件：轨迹终态计数 = 1；同时施加取消与预算耗尽 → 先到者生效、后者记录为 `suppressed`；证据：`ag_terminal_unique`；落点 `AG-A-02`。
11. **单轮终止（AG-E-18）**（事件型）：When 一个回合既无工具调用意图且声明终结，the sc-agent shall 由 `executing` 转入 `done`，终止原因 `goal_reached`，不再发起下一回合；终结声明**优先于** Reflecting 触发。
    a. 验收条件：无工具意图的终结回合 → `done` + `goal_reached`；`rounds` 不再增长；第 12 步后的终结回合同样得到 `done`（而非 reflect）；证据：`ag_single_round_done`；落点 `AG-A-11`。
12. **多轮步数耗尽（AG-E-19）**（异常型）：If 已执行步数达到 `max_steps` 且新回合**仍给出至少一个工具调用意图**，then the sc-agent shall 转入 `failed`，终止原因 `agent.step_budget_exhausted`，不得执行第 13 次工具调用；若新回合声明终结则按 `AG-E-18` 收敛为 `done`。
    a. 验收条件：脚本第 12 步后仍给出工具意图 → `failed` + `tool_calls=12`；第 12 步后声明终结 → `done`；证据：`ag_step_budget`；落点 `AG-A-07/11`。
13. **终止原因必填且封闭（AG-E-20）**（普遍型）：The sc-agent shall 为每个终态给出恰一个终止原因，取值限于 §6.6 表；不得返回空原因或自造原因。
    a. 验收条件：遍历全部终态路径 → `termination.is_some()` 全真、取值集合 ⊆ 表；证据：`ag_termination_closed`；落点 `AG-A-11`。

## 5.3 计划生成

1. **计划结构（AG-E-21）**（普遍型）：The sc-agent shall 以 `Plan{plan_id, goal, steps}` 表达计划，`plan_id` 回显注入值；`steps` 有序且 `seq` 从 1 严格递增，每步含 `intent`（≤200 字符）与可选 `target_tool`。
   a. 验收条件：字段数 = 3；`steps.seq` 严格递增；`plan_id` 与注入值相等；证据：`ag_plan_shape`；落点 `AG-A-03`。
2. **计划由模型回合产出（AG-E-22）**（普遍型）：The sc-agent shall 从首回合模型端口的结构化输出取得计划；禁止内置固定工具序列模板（如「整理 → parse→extract→match→attach」）。
   a. 验收条件：替换端口脚本的计划内容 → 轨迹中的 `steps` 随脚本变化；源码检索固定序列关键词命中 0；证据：`ag_plan_from_port`；落点 `AG-A-03`。
3. **计划只读（AG-E-23）**（普遍型）：The sc-agent shall 使计划在生成后不可变；重规划必须以新计划替换并记录 `plan_seq`，不得原地修改旧计划。
   a. 验收条件：重规划后旧计划摘要不变、`plan_seq+1`；`plan_mutation=0`；证据：`ag_plan_readonly`；落点 `AG-A-03`。
4. **计划超长拒绝（AG-E-24）**（异常型）：If 模型回合给出的计划步数 > `max_steps`，then the sc-agent shall 返回 `Err(agent.plan_too_long, field="steps")`，不执行任何步骤、不产生轨迹。
   a. 验收条件：13 步计划 → `Err` + `trace=None` + `tool_calls=0`；12 步 → 通过；证据：`ag_plan_too_long`；落点 `AG-A-09`。
5. **空计划合法（AG-E-25）**（异常型）：If 计划 `steps` 为空且回合同时声明终结，then the sc-agent shall 直接收敛为 `done`（`goal_reached`），`tool_calls=0`。
   a. 验收条件：空计划 + 终结 → `done`/`tool_calls=0`/`steps.len()=0`；空计划但未终结 → 继续到下一回合；证据：`ag_plan_empty`；落点 `AG-A-03`。
6. **计划确定性（AG-E-26）**（状态型）：While 端口脚本与注入标识完全相同，the sc-agent shall 在 100 次运行中产出逐字节相同的计划与轨迹。
   a. 验收条件：100 次轨迹摘要一致（`distinct_digests=1`）；证据：`ag_plan_determinism_100`；落点 `AG-A-10`。

## 5.4 工具循环

1. **四阶段循环（AG-E-27）**（普遍型）：The sc-agent shall 对每个工具调用依次执行「选择（校验名与参数）→ 调用（单次）→ 观察（记录结果与截断）→ 继续或终止（决定下一回合或终态）」四阶段，缺一阶段即判实现缺陷。
   a. 验收条件：每步轨迹均含 `phase` 四值序列；`missing_phase=0`；证据：`ag_loop_phases`；落点 `AG-A-04`。
2. **未注册工具拒绝（AG-E-28）**（异常型）：If 模型回合给出的工具名不在注入的工具端口清单内，then the sc-agent shall 不调用该工具，并收敛为 `failed`（`agent.tool_unregistered`，含 `field="tool"`）。
   a. 验收条件：未知工具 `tree_split` → `failed`、`tool_calls=0`、码命中；证据：`ag_tool_unregistered`；落点 `AG-A-09`。
3. **串行与无并发（AG-E-29）**（普遍型）：The sc-agent shall 按模型回合给出的顺序逐个执行工具调用（`index` 升序），同一运行内禁止并发，禁止跨回合重排。
   a. 验收条件：一回合 3 个调用 → `seq` 连续 3 条且顺序与脚本一致；并发探针 `max_inflight=1`；证据：`ag_serial_calls`；落点 `AG-A-05`。
4. **单次调用不重试（AG-E-30）**（普遍型）：The sc-agent shall 对每次工具调用只发起一次请求；工具失败不得自动重试，重试策略属 T-23。
   a. 验收条件：失败工具脚本被读取 1 次；`retry_count=0`；证据：`ag_no_tool_retry`；落点 `AG-A-04`。
5. **重复调用即打转（AG-E-31）**（异常型）：If 同一运行内出现「工具名与参数规范化摘要都与前次相同」的第二次调用，then the sc-agent shall 阻止该次调用并转入 `reflecting`（`reflect_reason=repeated_call`）。
   a. 验收条件：同工具同参第 2 次 → `tool_calls` 不增、`state=reflecting`；`repeated_blocked=1`；证据：`ag_repeat_call`；落点 `AG-A-06`。
6. **工具失败转观察（AG-E-32）**（状态型）：While 工具返回失败，the sc-agent shall 把失败码与截断后的 `detail` 作为观察写入轨迹并继续下一回合；连续失败达到阈值时按 `AG-E-13` 转 `reflecting`。
   a. 验收条件：1 次失败 → `state=executing`、`observation.status=failed`；连续 2 次 → `reflecting`；证据：`ag_tool_failure_observe`；落点 `AG-A-04`。
7. **观察截断（AG-E-33）**（普遍型）：The sc-agent shall 把工具结果投影为观察时按 `max_observation_chars`/`max_observation_blocks` 截断，并置 `truncated=true`；不得为压缩而破坏结构化字段。
   a. 验收条件：超长结果 → `chars ≤ 20000`、`truncated=true`；未超长 → `truncated=false`；证据：`ag_observation_truncate`；落点 `AG-A-04`。
8. **观察确定性（AG-E-34）**（状态型）：While 同一工具结果重复投影，the sc-agent shall 产出逐字节相同的观察（不含时间、指针地址、随机序、哈希迭代序）。
   a. 验收条件：100 次投影摘要一致；`volatile_field=0`；证据：`ag_observation_determinism`；落点 `AG-A-10`。
9. **工具不落库（AG-E-35）**（普遍型）：The sc-agent shall 不在工具调用前后直接读写业务表、不替工具生成 `decision_log`、不修改工具返回值。
   a. 验收条件：`grep` 无 `db.`/`decision_log` 写入；端口入参与返回值逐字节相等（除截断外）；证据：`ag_tool_passthrough`；落点 `AG-A-12`。
10. **步与调用口径一致（AG-E-36）**（普遍型）：The sc-agent shall 保证 `steps.len()` 等于实际执行的工具调用数，且 `seq` 从 1 连续递增无空洞；模型回合与计划生成不计入步。
    a. 验收条件：脚本 7 次工具调用 → `steps.len()=7`、`seq=1..7`；`rounds ≥ steps`；证据：`ag_step_count`；落点 `AG-A-11`。

## 5.5 预算、轮次与取消

1. **调用前预算预检（AG-E-37）**（普遍型）：The sc-agent shall 在每次工具调用前向预算端口预检；预检为「不可用」时不得调用工具。
   a. 验收条件：预算脚本在第 5 次预检返回耗尽 → `tool_calls=4`；`precheck_calls=steps+1`；证据：`ag_budget_precheck`；落点 `AG-A-07`。
2. **预算耗尽终止（AG-E-38）**（异常型）：If 预算端口返回耗尽，then the sc-agent shall 保留已有轨迹并收敛为 `failed`（`agent.budget_exhausted`），不得吞掉已完成步。
   a. 验收条件：第 5 次预检耗尽 → 轨迹保留前 4 步、`termination=agent.budget_exhausted`；证据：`ag_budget_exhausted`；落点 `AG-A-07`。
3. **轨迹步数上限（AG-E-39）**（普遍型）：The sc-agent shall 保证一次运行的 `steps.len()` ≤ `max_steps`（默认 12，硬上限 12），超限即按 `AG-E-19` 终止。
   a. 验收条件：任意脚本下 `steps.len() ≤ 12`；`over_limit=0`；证据：`ag_trace_step_cap`；落点 `AG-A-11`。
4. **轨迹字节上限（AG-E-40）**（普遍型）：The sc-agent shall 使序列化轨迹 ≤ `max_trace_bytes`（默认 262,144）；逼近上限时先缩观察文本，不得截断轨迹结构或丢弃已执行步。
   a. 验收条件：构造超长观察 → 轨迹字节 ≤ 上限、步数与工具名完整；仍无法收敛 → `failed`（`agent.trace_limit`）；证据：`ag_trace_bytes_cap`；落点 `AG-A-07`。
5. **取消后零新增（AG-E-41）**（异常型）：If 运行已进入 `cancelled`，then the sc-agent shall 不再发起模型回合、工具调用或预算预检。
   a. 验收条件：取消后端口调用计数增量为 0；证据：`ag_cancel_no_side_effect`；落点 `AG-A-08`。

## 5.6 错误与降级

1. **自有错误命名空间（AG-E-42）**（普遍型）：The sc-agent shall 使用封闭 `agent.*` 命名空间表达入口拒绝与失败类终止，码表见 §6.6；不得借用 `parse.*`/`image.*`/`kpm.*`/`tree.*`/`idx.*`。
   a. 验收条件：`agent.*` 码值恰为 10 个且逐项等于 §6.6；跨域码命中 0；证据：`ag_error_namespace`；落点 `AG-A-09`。
2. **空目标降级（AG-E-43）**（异常型）：If 目标为空或仅空白，then the sc-agent shall 返回 `Err(agent.empty_goal)` 且不创建轨迹、不调用任何端口。
   a. 验收条件：`Err` + `trace=None` + `port_calls=0`；证据：`ag_empty_goal`；落点 `AG-A-09`。
3. **超时降级（AG-E-44）**（异常型）：If 时钟端口判定空闲超时或超过绝对截止，then the sc-agent shall 收敛为 `failed`（`agent.timeout`），并保留超时前已完成的步。
   a. 验收条件：脚本在第 3 步后返回超时 → `failed`/前 3 步保留；本组件不内置计时器（`grep "Instant"` 0）；证据：`ag_timeout`；落点 `AG-A-09`。
4. **上游失败降级（AG-E-45）**（异常型）：If 模型端口返回失败类别，then the sc-agent shall 收敛为 `failed`（`agent.upstream_failed`）并回显端口给出的 `request_id`（若有）；**不得**自行重试或映射为 `BridgeDenied`/`QuotaExhausted`（T-23 职责）。
   a. 验收条件：`gateway_` 类失败 → `upstream_failed` 且 `retry_count=0`；`request_id` 回显一致；证据：`ag_upstream_failed`；落点 `AG-A-09`。
5. **detail 脱敏（AG-E-46）**（普遍型）：The sc-agent shall 使任何对外错误/观察的 `detail` ≤32 个 Unicode 字符，超长以 `…` 结尾；不得输出正文全文、完整 URL。
   a. 验收条件：注入 500 字符非法值 → `detail` 长度 ≤33；`raw_leak=0`；证据：`ag_detail_redact`；落点 `AG-A-09`。
6. **结果与错误互斥（AG-E-47）**（普遍型）：The sc-agent shall 以 `Ok(AgentTrace) | Err(AgentError)` 表达入口结果；`Err` 不携带轨迹，`Ok` 的轨迹必带终止原因。
   a. 验收条件：遍历入口路径 → `mixed_state=0`；证据：`ag_outcome_exclusive`；落点 `AG-A-09`。
7. **未定义项不得编造（AG-E-48）**（可选型）：Where 上游未定义的状态、事件、工具名、终止原因出现，the sc-agent shall 以 `agent.invalid_transition`/`agent.tool_unregistered`/`agent.invalid_config` 明确失败，不得静默降级为 `done` 或自造新值。
   a. 验收条件：注入未登记事件 → 明确失败；`silent_done=0`；证据：`ag_undefined_rejected`；落点 `AG-A-09`。

## 5.7 工程边界与门禁

1. **依赖仅两条（AG-E-49）**（普遍型）：The sc-agent shall 仅依赖 `sc-core`、`sc-tools`；不得依赖 `sc-store`、`sc-gateway`、`sc-parser`、`sc-index`；不得新增 `[dev-dependencies]`。
   a. 验收条件：`cargo tree -p sc-agent` 不含 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`；`python3 scripts/verify_deps.py` 判 `unlisted=0 stale=0`；证据：依赖树 + 脚本输出；落点 `AG-A-12`。
2. **骨架集合移除（AG-E-50）**（事件型）：When 本任务进入实现，`scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 应当移除 `sc-agent`（`checked` 由 6 降为 5），且断言本身不得删除。
   a. 验收条件：`python3 -B scripts/check_repo_hygiene.py` 输出 `checked=5 violations=0`；`passed=8` 不变；证据：脚本输出；落点 `AG-A-12`。
3. **测试前缀与隔离（AG-E-51）**（普遍型）：The sc-agent shall 以 `ag_` 前缀命名全部测试函数，且不得复用 `tl_`/`tlk_`/`kpm_`/`tr_`/`idx_`/`si_` 前缀。
   a. 验收条件：`cargo test -p sc-agent -- --list | grep -c '^ag_'` ≥24；其他前缀计数 0；证据：计数命令；落点 `AG-A-13`。
4. **预算（AG-E-52）**（普遍型）：The sc-agent shall 把新增 `src` 控制在 ≤600 行、新增 `tests` 控制在 ≤500 行、`ag_` 用例 ≥24；超预算须如实登记并判未通过，不得删断言凑行数（吸取 T-17 `tests 563>420`）。
   a. 验收条件：`wc -l crates/sc-agent/src/**/*.rs` ≤600、`crates/sc-agent/tests/**/*.rs` ≤500；`ag_` ≥24；证据：行数与计数；落点 `AG-A-13`。
5. **夹具只读（AG-E-53）**（普遍型）：The sc-agent shall 只读取冻结的回放夹具；不得在测试中生成、改写或删除夹具；不得录制真实模型响应。
   a. 验收条件：运行后 `git status --short fixtures/` 为空；夹具文件数不变；证据：`git status`；落点 `AG-A-13`。
6. **零新增第三方依赖（AG-E-54）**（普遍型）：The sc-agent shall 不新增任何外部 crate；参数与轨迹不得依赖序列化框架（无 `serde`/`serde_json`）。
   a. 验收条件：`Cargo.lock` 外部包数不变；`cargo tree -p sc-agent` 外部依赖 0；证据：`Cargo.lock` diff + 依赖树；落点 `AG-A-12`。

# 6. 数据约束

## 6.1 运行（AgentRun）

1. **run_id**：必填；由调用方注入；非空，≤64 字符；同一运行内不变。
2. **goal**：必填；去除首尾空白后非空；Unicode 字符数 ≤200。
3. **state**：必填；取值 ⊆ §5.2 七状态。
4. **steps**：0–12 条；`seq` 严格递增无空洞。
5. **rounds**：1–12；每次模型回合 +1；≥ `steps.len()`。
6. **termination**：终态时必填；取值 ⊆ §6.6；非终态（`awaiting_user`）可为空。

## 6.2 步（AgentStep）

1. **seq**：1 起始；相邻差恰为 1。
2. **round**：≥1；不早于上一回合。
3. **state**：记录该步开始前所处状态。
4. **tool**：已注册工具名；`tool_unregistered` 失败步允许记录原始名并置 `rejected=true`。
5. **args_digest**：参数规范化后的稳定摘要；≤64 字符；不含正文全文。
6. **observation**：成功/失败类别 + 截断文本 + 字符数 + `truncated` 标记；文本 ≤20,000 字符。

## 6.3 计划（Plan、PlanStep）

1. **plan_id**：必填；回显注入值；非空。
2. **goal**：与运行目标逐字节相等。
3. **steps**：0–12 条；`seq` 从 1 严格递增。
4. **PlanStep.intent**：非空；≤200 字符。
5. **PlanStep.target_tool**：可选；若存在必须是已注册工具名。
6. **plan_seq**：重规划次数；≥1；只增不减。

## 6.4 工具调用与观察（ToolCall、Observation）

1. **name**：必填；来自注入的工具端口清单；精确匹配，不做大小写折叠。
2. **args**：封闭于该工具的 schema；未知键不得静默丢弃。
3. **idempotency_key**：可选；若注入则原样透传，不自行生成。
4. **Observation.status**：封闭三值 `ok`/`failed`/`rejected`。
5. **Observation.detail**：≤32 字符；失败时可为空。

## 6.5 运行配置（RuntimeConfig）

1. **max_steps**：默认 12；允许 1–12。
2. **max_rounds**：默认 12；允许 1–12；不得小于 1。
3. **max_observation_chars**：默认 20,000；允许 1–20,000。
4. **max_observation_blocks**：默认 200；允许 1–200。
5. **max_trace_bytes**：默认 262,144；允许 1,024–262,144。
6. **reflect_every**：默认 3；允许 1–12。
7. **max_consecutive_failures**：默认 2；允许 1–12。

## 6.6 终止原因与失败码边界

**入口拒绝（`Err`，3 码，`agent.` 前缀）**

| 码 | 触发 |
| --- | --- |
| `agent.empty_goal` | 目标为空/仅空白 |
| `agent.invalid_config` | 配置字段越界或端口缺失（含工具端口清单为空） |
| `agent.plan_too_long` | 计划步数 > `max_steps` |

**运行终止（轨迹携带，10 值）**

| 值 | 终态 | 触发 |
| --- | --- | --- |
| `goal_reached` | `done` | 回合声明终结且无工具意图 |
| `awaiting_user` | `awaiting_user` | 命中 confirm-required 工具，挂起（非终态） |
| `cancelled` | `cancelled` | 调用方取消或用户拒绝 |
| `agent.step_budget_exhausted` | `failed` | 步数达 `max_steps` |
| `agent.budget_exhausted` | `failed` | 预算端口耗尽 |
| `agent.tool_unregistered` | `failed` | 工具名未注册 |
| `agent.invalid_transition` | `failed` | 白名单外转移 |
| `agent.timeout` | `failed` | 时钟端口判超时 |
| `agent.upstream_failed` | `failed` | 模型端口返回失败 |
| `agent.trace_limit` | `failed` | 轨迹字节无法收敛到上限 |

> 口径：失败类一律 `agent.` 前缀；收敛类（`goal_reached`/`cancelled`/`awaiting_user`）不带前缀。两表互斥，同一运行不得同时出现入口码与终止码。`agent.*` 码值合计 **10**（入口 3 + 失败终止 7），不设第 11 个。

## 6.7 明确未定义项（不得自行编造）

1. 多运行共享状态、跨运行全局队列、运行优先级：未定义。
2. 工具并行、批量工具调用、工具依赖图：未定义（本切片禁止并发）。
3. 计划的可编辑/可回滚与用户改计划：未定义（只读）。
4. 检查点字段、续跑语义、进程恢复：归 T-22，本规格不定义。
5. 上下文分区比例、压缩算法、检索片段裁剪：归 T-21。
6. `quota_`/`auth_`/`gateway_` 到 `GatewayError` 的映射与重试次数：归 T-23。
7. 轨迹落库表结构与保留期：归 T-08/T-22。
8. 空目标的交互式追问（clarify）：未定义，本切片一律拒绝。

# 7. 验收口径

> **本轮只判 `AG-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `AG-A-01` | `grep -cE '^\| AG-E-' docs/specs/sc_agent/spec.md` | 条款 **54**；分布 **普遍 30 / 异常 13 / 状态 6 / 事件 4 / 可选 1** |
| `AG-A-02` | `cargo test -p sc-agent ag_ports_complete ag_states_closed ag_start_planning ag_transition_table ag_invalid_transition ag_terminal_frozen ag_terminal_unique ag_reflect_trigger ag_reflect_exit` | 四端口齐备才启动；首步 `planning`；七状态；10 条合法边全可达；白名单外拒绝；终态冻结且唯一 |
| `AG-A-03` | `cargo test -p sc-agent ag_plan_shape ag_plan_from_port ag_plan_readonly ag_plan_empty` | `Plan` 三字段；计划随脚本变化；重规划只增 `plan_seq`；空计划收敛 |
| `AG-A-04` | `cargo test -p sc-agent ag_loop_phases ag_tool_failure_observe ag_observation_truncate ag_no_tool_retry` | 四阶段齐备；失败转观察；截断 ≤上限；`retry_count=0` |
| `AG-A-05` | `cargo test -p sc-agent ag_serial_calls` | 一回合 3 调用按 index 串行；`max_inflight=1` |
| `AG-A-06` | `cargo test -p sc-agent ag_repeat_call` | 同工具同参第 2 次被阻止并转 `reflecting` |
| `AG-A-07` | `cargo test -p sc-agent ag_config_defaults ag_config_invalid ag_step_budget ag_budget_precheck ag_budget_exhausted ag_trace_step_cap ag_trace_bytes_cap` + `ag_perf_` | 默认值/越界拒绝；12 步上限；预算耗尽保留已完步；轨迹 ≤12 步、≤256 KiB；单步 p95 ≤2 ms |
| `AG-A-08` | `cargo test -p sc-agent ag_cancel_from_any ag_cancel_no_side_effect ag_await_confirm` | 四状态均可取消；取消后端口调用 0；挂起期间不执行工具 |
| `AG-A-09` | `cargo test -p sc-agent ag_entry_goal_bounds ag_ports_complete ag_empty_goal ag_plan_too_long ag_tool_unregistered ag_invalid_transition ag_timeout ag_upstream_failed ag_detail_redact ag_outcome_exclusive ag_error_namespace ag_undefined_rejected` | 12 条错误路径均命中 §6.6；跨域码 0；`detail ≤33` |
| `AG-A-10` | `cargo test -p sc-agent ag_ids_injected ag_observation_determinism ag_plan_determinism_100 ag_determinism_100` | 标识回显；100 次轨迹摘要 `distinct_digests=1`；无时钟/随机 |
| `AG-A-11` | `cargo test -p sc-agent ag_step_count ag_rt11_`（见 §7.2） | 步数口径一致；轨迹 ≤12 步；工具序列与期望一致；无同工具同参重复；终止 `goal_reached` |
| `AG-A-12` | `cargo tree -p sc-agent`；`verify_deps`；`check_repo_hygiene`；四条 `grep` | 不含 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`；`unlisted=0 stale=0`；`checked=5 violations=0`；网络/写盘/ID/库写入命中 0 |
| `AG-A-13` | `--list` 计数；`wc -l`；`git status --short fixtures/` | `ag_` ≥**24**；`src ≤600`、`tests ≤500`；夹具无新增 |
| `AG-A-14` | 源码检索 + 依赖树 + 轨迹字段抽查 | 无上下文压缩/检查点/积分记账/UI 渲染代码；轨迹不含时间戳与账本字段 |

## 7.2 RT-11 可执行验收映射

**输入**：「整理这三篇」。三篇固定为 `fixtures/web/tech_blog.html`、`fixtures/web/indie_blog.html`、`fixtures/web/wiki_entry.html`（AG-Q-19；实现期若改用其他三篇须同批更新本节与夹具）。

**模型端口脚本**（`fixtures/replay/rt11/`，只读、冻结、离线）：

| 文件（语义名） | 内容契约 |
| --- | --- |
| `round-1.plan` | 声明计划：3 篇 ×（`source_ingest`→`source_parse`→`kp_extract`）= 9 步 + `kp_match` + `tree_query` + `tree_plan_attach`，共 12 步；不声明终结 |
| `round-2..4.batch` | 每篇依次给出 3 个工具调用意图（`source_ingest`/`source_parse`/`kp_extract`），参数互不相同 |
| `round-5.match` | 给出 `kp_match` 意图（3 批候选 + 已有 Kp 视图） |
| `round-6.tree` | 依次给出 `tree_query`、`tree_plan_attach` 意图（无副作用） |
| `round-7.final` | 无工具意图、声明终结 |

**期望轨迹（12 步）**

| seq | 工具 | 期望 |
| --- | --- | --- |
| 1–3 | `source_ingest`/`source_parse`/`kp_extract`（第 1 篇） | `ok`；第 3 步后 `state=reflecting`（`reflect_every=3`） |
| 4–6 | 同上（第 2 篇） | `ok`；第 6 步后 `reflecting` |
| 7–9 | 同上（第 3 篇） | `ok`；第 9 步后 `reflecting` |
| 10 | `kp_match` | `ok`；无新 Kp 时允许 `class` 全 `same` |
| 11 | `tree_query` | `ok`；返回只读树视图 |
| 12 | `tree_plan_attach` | `ok`；返回只读挂接计划，**不执行** `tree_attach`；回合末因 12 为 3 的倍数进入 `reflecting`（`reflect_exit=executing`），再由 `round-7.final` 收敛 |

**断言**

1. `steps.len() = 12`（≤12 收敛）且 `seq = 1..12`。
2. 工具序列逐项等于上表；`tools` 去重计数 = 7。
3. 同一「工具名 + 参数摘要」出现次数 = 1（`repeated=0`）。
4. 终态 `done`、终止原因 `goal_reached`、`rounds = 7`。
5. 轨迹中不含 `tree_attach`/`kp_resolve`/`image_understand`（本切片不触副作用工具）。
6. 确定性：同脚本运行 100 次 → `distinct_digests=1`。
7. 轨迹长度上限：序列化 ≤262,144 字节；`steps.len() ≤ 12`。
8. `reflecting` 次数 = 4（第 3/6/9/12 步回合末），每次 `reflect_exit ∈ {executing, planning}`，第 12 步后必须是 `executing`（否则无法进入 `round-7` 终结）。

**证据**：`ag_rt11_trace_assert`（1–5、8）、`ag_rt11_determinism_100`（6）、`ag_rt11_trace_cap`（7）。

## 7.3 通过定义

1. `AG-A-01` 本轮即判；其余 13 项为实现阶段判据，**本轮不得标绿**。
2. `AG-A-02…14` 全部通过方计 T-20 完成；任一未过不得在 `docs/todo.md` 标 100%。
3. 预算类（`AG-A-13`）与边界类（`AG-A-12/14`）为**否决项**：超预算或越界即整体未通过，不得以「功能已通」折抵。
4. RT-11 是 F9 的入口门禁；`AG-A-11` 未过时，`AG-Q-19`（夹具口径）必须同步复检。

# 附录 A EARS 条款索引（唯一计数口径：54 条）

| 编号 | 类型 | 主题 | 章节 | 落点 |
| --- | --- | --- | --- | --- |
| AG-E-01 | 普遍型 | 目标必填且有界 | §5.1 | A-09 |
| AG-E-02 | 普遍型 | 四端口必须注入 | §5.1 | A-02 |
| AG-E-03 | 普遍型 | 零联网 | §5.1 | A-12 |
| AG-E-04 | 普遍型 | 零写盘与零持久化 | §5.1 | A-12 |
| AG-E-05 | 普遍型 | 标识全注入 | §5.1 | A-10 |
| AG-E-06 | 普遍型 | 配置默认值与上限 | §5.1 | A-07 |
| AG-E-07 | 异常型 | 配置非法拒绝 | §5.1 | A-09 |
| AG-E-08 | 普遍型 | 状态集合封闭 | §5.2 | A-02 |
| AG-E-09 | 事件型 | 初始态进入 planning | §5.2 | A-02 |
| AG-E-10 | 普遍型 | 转移白名单 | §5.2 | A-02 |
| AG-E-11 | 异常型 | 非法转移拒绝 | §5.2 | A-02/09 |
| AG-E-12 | 异常型 | 终态不可再转移 | §5.2 | A-02 |
| AG-E-13 | 状态型 | Reflecting 触发 | §5.2 | A-02 |
| AG-E-14 | 状态型 | Reflecting 出口 | §5.2 | A-02 |
| AG-E-15 | 事件型 | 取消可达任意非终态 | §5.2 | A-08 |
| AG-E-16 | 状态型 | AwaitingUser 挂起与恢复 | §5.2 | A-08 |
| AG-E-17 | 普遍型 | 终态唯一 | §5.2 | A-02 |
| AG-E-18 | 事件型 | 单轮终止 | §5.2 | A-11 |
| AG-E-19 | 异常型 | 多轮步数耗尽 | §5.2 | A-07/11 |
| AG-E-20 | 普遍型 | 终止原因必填且封闭 | §5.2 | A-11 |
| AG-E-21 | 普遍型 | 计划结构 | §5.3 | A-03 |
| AG-E-22 | 普遍型 | 计划由模型回合产出 | §5.3 | A-03 |
| AG-E-23 | 普遍型 | 计划只读 | §5.3 | A-03 |
| AG-E-24 | 异常型 | 计划超长拒绝 | §5.3 | A-09 |
| AG-E-25 | 异常型 | 空计划合法 | §5.3 | A-03 |
| AG-E-26 | 状态型 | 计划确定性 | §5.3 | A-10 |
| AG-E-27 | 普遍型 | 四阶段循环 | §5.4 | A-04 |
| AG-E-28 | 异常型 | 未注册工具拒绝 | §5.4 | A-09 |
| AG-E-29 | 普遍型 | 串行与无并发 | §5.4 | A-05 |
| AG-E-30 | 普遍型 | 单次调用不重试 | §5.4 | A-04 |
| AG-E-31 | 异常型 | 重复调用即打转 | §5.4 | A-06 |
| AG-E-32 | 状态型 | 工具失败转观察 | §5.4 | A-04 |
| AG-E-33 | 普遍型 | 观察截断 | §5.4 | A-04 |
| AG-E-34 | 状态型 | 观察确定性 | §5.4 | A-10 |
| AG-E-35 | 普遍型 | 工具不落库 | §5.4 | A-12 |
| AG-E-36 | 普遍型 | 步与调用口径一致 | §5.4 | A-11 |
| AG-E-37 | 普遍型 | 调用前预算预检 | §5.5 | A-07 |
| AG-E-38 | 异常型 | 预算耗尽终止 | §5.5 | A-07 |
| AG-E-39 | 普遍型 | 轨迹步数上限 | §5.5 | A-11 |
| AG-E-40 | 普遍型 | 轨迹字节上限 | §5.5 | A-07 |
| AG-E-41 | 异常型 | 取消后零新增 | §5.5 | A-08 |
| AG-E-42 | 普遍型 | 自有错误命名空间 | §5.6 | A-09 |
| AG-E-43 | 异常型 | 空目标降级 | §5.6 | A-09 |
| AG-E-44 | 异常型 | 超时降级 | §5.6 | A-09 |
| AG-E-45 | 异常型 | 上游失败降级 | §5.6 | A-09 |
| AG-E-46 | 普遍型 | detail 脱敏 | §5.6 | A-09 |
| AG-E-47 | 普遍型 | 结果与错误互斥 | §5.6 | A-09 |
| AG-E-48 | 可选型 | 未定义项不得编造 | §5.6 | A-09 |
| AG-E-49 | 普遍型 | 依赖仅两条 | §5.7 | A-12 |
| AG-E-50 | 事件型 | 骨架集合移除 | §5.7 | A-12 |
| AG-E-51 | 普遍型 | 测试前缀与隔离 | §5.7 | A-13 |
| AG-E-52 | 普遍型 | 预算 | §5.7 | A-13 |
| AG-E-53 | 普遍型 | 夹具只读 | §5.7 | A-13 |
| AG-E-54 | 普遍型 | 零新增第三方依赖 | §5.7 | A-12 |

**类型分布（合计 54）**：普遍型（The）**30**：01,02,03,04,05,06,08,10,17,20,21,22,23,27,29,30,33,35,36,37,39,40,42,46,47,49,51,52,53,54 ｜ 异常型（If）**13**：07,11,12,19,24,25,28,31,38,41,43,44,45 ｜ 状态型（While）**6**：13,14,16,26,32,34 ｜ 事件型（When）**4**：09,15,18,50 ｜ 可选型（Where）**1**：48。校验：30+13+6+4+1=54。

---

# 附录 B 问题台账（AG-Q-01…20，待裁决）

> 本轮**未获裁决**；正文按「推荐」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **AG-Q-01** | 模型端口归谁定义？`sc-agent` 依赖矩阵只有 `sc-core`/`sc-tools`，T-03 的 `Gateway` trait 不存在且 `sc-agent` 不得依赖 `sc-gateway`。 | A `sc-agent` 内定义最小模型端口（单回合请求/响应），由上层适配 `sc-gateway`；B 修订依赖矩阵允许 `sc-agent → sc-gateway`（改 T-06 契约与 `EXPECTED_ALLOWED_EDGE_COUNT=21`）；C 让 `sc-core` 定义 trait（改 T-07 且把 IO 语义塞进零 IO crate） | **A** |
| **AG-Q-02** | 工具端口形态？`invoke` 只覆盖 3 工具（`ToolName` 三元素），另 9 个是函数级入口且参数类型各异（`&ParseDocument`、`&[CandidateInput]`、`&View`），`sc-agent` 又不能命名 `sc-parser` 类型。 | A `sc-agent` 定义 `ToolPort{清单, call(name,args)}` + 适配器在外层封装 T-14~T-18；B 扩展 `sc-tools::invoke` 覆盖 12 工具（改 T-14 契约、`ToolName` 扩至 12）；C `sc-agent` 直接依赖 `sc-parser`/`sc-index`（违反矩阵） | **A** |
| **AG-Q-03** | 工具参数如何表达？`sc-agent` 零外部依赖、无 `serde`。 | A 自建封闭轻量值类型（字符串/整数/布尔/列表/映射），无外部 crate；B 仅存 `args_digest`、真实参数由适配器持有（不可审计）；C 引 `serde_json`（需白名单与 `Cargo.lock` 变更） | **A** |
| **AG-Q-04** | 计划由谁产生？ | A 首回合模型端口产出结构化 `Plan`，运行时只校验与记录；B 运行时内置「整理 → 固定工具序列」模板（把 Mock 行为写进生产）；C 全局静态计划文件 | **A** |
| **AG-Q-05** | 一回合多个工具调用如何执行？ | A 按 `index` 串行逐个执行，全部完成后回灌；B 只执行首个、其余丢弃；C 并发执行（与 §4.2 单飞冲突） | **A** |
| **AG-Q-06** | 重复调用如何判定与处置？ | A 工具名相同且参数规范化摘要相同即打转，第 2 次阻止并转 `reflecting`；B 允许 1 次重试；C 不检测（RT-11 断言会失败） | **A** |
| **AG-Q-07** | 预算来源？T-23 未开始，`sc-agent` 不得依赖 `sc-gateway`/`sc-store`。 | A 调用方注入预算端口（只回答可用/耗尽），扣减与记账归 T-23；B 只做步数预算、完全不问积分（积分耗尽会静默越界）；C `sc-agent` 直连 `sc-store` 账本（违反 R3） | **A** |
| **AG-Q-08** | 取消可达范围？`architecture` §4.2 只画了 `awaiting_user→cancelled`。 | A 任意非终态均可取消（含 `planning`/`executing`/`reflecting`），立即收敛且不再发起端口调用；B 仅 `awaiting_user`；C 仅回合边界生效（用户点了还在跑） | **A** |
| **AG-Q-09** | `awaiting_user` 是否本切片范围？ | A 只定义状态、挂起与恢复入口，确认卡与 diff 归 T-27；B 完全不做、等 T-27（状态机出现缺口）；C 本切片实现确认 UI（越界） | **A** |
| **AG-Q-10** | 失败重试归谁？`architecture` §2 A3 写网关负责重试，RT-13 要求 `gateway_` ≤2 次。 | A `sc-agent` 不重试、只透传失败类别（T-23 负责 ≤2 次与映射）；B `sc-agent` 重试 ≤2 次（与 A3 职责重叠）；C 不处理上游失败 | **A** |
| **AG-Q-11** | 轨迹是否需要持久化/序列化格式？ | A 纯内存返回 `AgentTrace`，不写盘、不定义文件格式（T-22/T-08 承接）；B 写 `fixtures`/`target` 下 JSON（违反零写盘）；C 写云表（违反 R3） | **A** |
| **AG-Q-12** | 步与回合的口径？`project-overview` §7「单任务步数 = 平均工具调用次数」，RT-11「≤12 步」。 | A 步 = 工具调用次数（1 基），模型回合与计划不占步；B 步 = 回合数；C 步 = 状态转移次数（无法与 RT-11 对齐） | **A** |
| **AG-Q-13** | 单轮与多轮的判定依据？ | A 回合既无工具意图又声明终结 → `done`；有工具意图即续跑，直至步数耗尽；B 第 1 回合无工具即 `done`（忽略终结声明）；C 固定两轮 | **A** |
| **AG-Q-14** | 与 T-21 上下文预算的边界？ | A 本切片只做定长截断 + 截断标记，五分区与压缩归 T-21；B 本切片实现全部预算（越界且与 T-21 冲突）；C 完全不截断（轨迹与内存无界） | **A** |
| **AG-Q-15** | 与 T-22 检查点的边界？ | A 不产生检查点、不写盘，只暴露「步完成事件」供 T-22 后续挂钩；B 本切片内置检查点文件（越界）；C 不暴露任何事件（T-22 无法接入） | **A** |
| **AG-Q-16** | 与 T-23 错误的边界？ | A 只消费端口失败类别并收敛 `agent.upstream_failed`，`quota_`/`auth_`/`gateway_` 映射与只读切换归 T-23；B 本切片实现完整映射（与 T-23 重复）；C 忽略端口失败 | **A** |
| **AG-Q-17** | `sc-cli plan/replay` 是否本任务实现？ | A 不实现，T-20 只交付库入口与内存轨迹；B 实现 `plan`（改 `sc-cli` 且无 `just` 支撑）；C 实现 `replay`（需落库格式，归 T-22） | **A** |
| **AG-Q-18** | 测试预算与 `ag_` 前缀是否认可？ | A `src ≤600`、`tests ≤500`、用例 ≥24、前缀 `ag_`；B `src ≤400`、`tests ≤400`、用例 ≥18；C 不设行数预算（重蹈 T-17 `tests 563>420`） | **A** |
| **AG-Q-19** | RT-11 夹具口径：三篇是哪三篇、脚本放哪？`fixtures/replay/` 不存在。 | A 新建只读 `fixtures/replay/rt11/`（5 个语义脚本文件），三篇取 `tech_blog`/`indie_blog`/`wiki_entry`；B 测试内联脚本（膨胀 `tests` 预算且不可复核）；C 录真实模型响应（违反「禁止单测调真模型」） | **A** |
| **AG-Q-20** | 是否允许修改 `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES`？ | A 允许移除 `sc-agent`（脚本注释明示「进入业务切片即移除」，`checked 6→5`，断言保留）；B 不改脚本、把实现塞进 15 行入口（不可行）；C 删除整段断言（废除 T-06 骨架约束） | **A** |

---

# 附录 C 冲突与对齐清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **AG-C-1** | 模型端口归属 | `architecture` §2 A3「`sc-gateway` 提供 `Gateway` trait」↔ `workspace_skeleton` §5.2.1-3「`sc-agent` 只依赖 `sc-core`/`sc-tools`」 | `architecture.md:54`；`workspace_skeleton/spec.md:287` | `sc-agent` 内定义最小端口，外层适配；不改依赖矩阵 | Q-01 |
| **AG-C-2** | 工具注册表 | `agent.md` §6.1「在 `sc-tools` 注册 `ToolSpec`（schema/effects/requires_confirmation）」↔ 代码无 `ToolSpec`、`invoke` 仅 3 工具 | `grep "ToolSpec"` 命中 0；`contract.rs:8` | 注册表语义由注入的工具端口承担；`ToolSpec` 落地归 T-14 后续 | Q-02、G-02 |
| **AG-C-3** | 工具数量 | `architecture` §2 A5 / `workspace_skeleton` §5.1.1「15 个工具」↔ 当前公开入口 12 个 | `architecture.md:56`；`sc-tools/src/lib.rs` | 本切片只用 12 个中的 7 个；剩余 3 个工具未实现，登记 G-04 | G-04 |
| **AG-C-4** | 取消边 | `architecture` §4.2 状态图仅 `awaiting_user→cancelled` ↔ 产品需任意时刻可中止（T-27「中止」） | `architecture.md:120-131`；`todo.md:87` | 正文按「任意非终态可取消」起草，不改架构图 | Q-08 |
| **AG-C-5** | 失败重试 | `architecture` §2 A3 / §5.3（`gateway_` 重试 ≤2）↔ `sc-agent` 不依赖 `sc-gateway` | `architecture.md:54/186` | 本切片零重试，只透传失败类别 | Q-10 |
| **AG-C-6** | 步数口径 | `project-overview` §7「单任务步数 = 工具调用次数」↔ `architecture` §4.2「executing→executing：工具返回」未定义计数 | `project-overview.md:91`；`architecture.md:126` | 步 = 工具调用；回合另计 `rounds` | Q-12 |
| **AG-C-7** | 轨迹落库 | `architecture` §7「运行轨迹（run/step/checkpoint）落云表」↔ 本切片零持久化 | `architecture.md:232` | 只返回内存轨迹；落库归 T-08/T-22 | Q-11、Q-15 |
| **AG-C-8** | 预算与积分 | `architecture` §8「每步前预检余额」↔ `sc-agent` 不依赖 `sc-store`/`sc-gateway`，T-23 未开始 | `architecture.md:244`；`todo.md:82` | 预算端口注入；扣减归 T-23 | Q-07 |
| **AG-C-9** | 上下文预算 | `architecture` §6 五分区 8%/8%/55%/25%/4% ↔ T-20 只做定长截断 | `architecture.md:210-224` | 本切片不实现分区；T-21 承接 | Q-14 |
| **AG-C-10** | 骨架期门禁 | `check_repo_hygiene.py:17` 含 `sc-agent`（15 行 + 业务关键字）↔ 本任务必须写业务代码 | `scripts/check_repo_hygiene.py:16-17` | 实现时移除该 crate；断言保留 | Q-20 |

---

# 附录 D 不在本任务范围

1. 上下文五分区预算、压缩、检索片段裁剪（T-21）；2. 检查点、进程恢复、续跑（T-22）；3. `quota_`/`auth_`/`gateway_` 映射、重试、只读模式与积分闸门（T-23，`sc-gateway`）；4. 工具实现（T-14/T-15/T-17/T-18）；5. 种子大纲生成（T-19）；6. 领域实体、ID、落库、`decision_log`（T-08/T-07）；7. prompt 文案、系统提示、模板渲染；8. 真实模型调用与联网（R1）；9. UI 对话面板、工具轨迹折叠、中止按钮、确认卡（T-27/T-28/T-25）；10. `sc-cli plan/replay` 子命令；11. 多运行调度、并发 ≥2、优先级队列；12. 向量检索与 embedding；13. 实现与设计（不产出 `design.md`/`tasks.md`/`.rs`）。

---

# 附录 E 缺口登记（AG-G-01…12，如实列出）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **AG-G-01** | 无既有实现/规格/用例 | `crates/sc-agent/src/lib.rs` 3 行、`tests/` 不存在；全仓无 `ag_` 用例 | 本文件为首版，实现须另起设计与任务 |
| **AG-G-02** | 无 `ToolSpec`/`ToolRegistry` | `grep "ToolSpec\|requires_confirmation\|effects"` 命中 0 | 注册表语义只能由注入端口表达（Q-02） |
| **AG-G-03** | `invoke` 仅 3 工具 | `ToolName` 三元素；`tool_names()` 长度 3 | `kp_*`/`tree_*` 必须走函数级适配器（Q-02） |
| **AG-G-04** | 15 工具缺 3 | 公开入口 12 个 | 本切片只用 7 个；余者待后续任务 |
| **AG-G-05** | T-03 未实现 | `sc-gateway` 3 行、`Gateway`/`MockGateway` 不存在 | 模型端口只能注入桩（Q-01） |
| **AG-G-06** | 无 `fixtures/replay/` | `fixtures/` 无该目录 | RT-11 脚本须实现期新建并冻结（Q-19） |
| **AG-G-07** | RT-11「这三篇」未指名 | `development.md:180` 仅给目标语句 | 三篇需在 Q-19 裁决后固定 |
| **AG-G-08** | 无真实调用方 | T-24~T-28 未开始 | 只能由测试桩注入端口与标识 |
| **AG-G-09** | `sc-agent` 仍在骨架期集合 | `check_repo_hygiene.py:17` | 实现前须按 Q-20 处理 |
| **AG-G-10** | T-17 `tests 563>420` 已超预算 | `kp_match/report.md` | 本任务须守住 `tests ≤500`（Q-18） |
| **AG-G-11** | 无积分/预算实现 | T-23 未开始；`sc_store` 账本无调用方 | 预算端口只能为桩（Q-07） |
| **AG-G-12** | F9 成功指标无数据来源 | 「成功率 ≥85%」「平均步数 ≤12」需真实 run 数据 | 本切片只能验证 RT-11 单轨迹，指标记为「未验证」 |

---

# 附录 F 编写期核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测 |
| --- | --- | --- |
| T-20 锚点 | `grep -n "T-20" docs/todo.md` | 第 **80** 行（任务描述称「第 75 行」，实测偏差 +5，如实登记）；F9，`sc-agent`，未开始 0% |
| RT-11 口径 | `grep -n "RT-11" docs/development.md` | 第 **180** 行：≤12 步收敛；无同工具同参重复调用；终态 `done`；轨迹断言 |
| `sc-agent` 起始态 | `wc -l crates/sc-agent/src/lib.rs`；`cat Cargo.toml` | 3 行；依赖 `sc-core`、`sc-tools`；无 `[dev-dependencies]`；无 `tests/` |
| `sc-gateway` 起始态 | `wc -l crates/sc-gateway/src/lib.rs`；`grep "trait Gateway\|MockGateway"` | 3 行；命中 0；T-03 未开始 0% |
| T-21/T-22/T-23 | `grep -n "T-21\|T-22\|T-23" docs/todo.md` | 第 81–82 行，均未开始 0% |
| 工具公开面 | `cat crates/sc-tools/src/lib.rs`；`grep "pub fn tool_names" -A 2` | `invoke` + 9 个函数级入口 = 12；`tool_names()` 长度 3；`ToolName` 三元素 |
| 错误契约 | `sed -n '89,124p' crates/sc-tools/src/contract.rs` | `ToolError{code,source,detail,field,limit}`；`ToolOutcome{Ok,Err}`；`detail` 无长度约束（T-14 口径 ≤33） |
| 快照口径 | `grep "UndoHandle\|snapshot_id" kpm/types.rs tree/types.rs` | 均由调用方注入；本切片不生成 |
| 依赖矩阵 | `grep -n "sc-agent" docs/specs/workspace_skeleton/spec.md` | §5.2.1-3：`sc-core`、`sc-tools`；§5.2.1-5：A6 `cargo tree -p sc-agent` 不得含 `sc-store` |
| 门禁 | `sed -n '16,18p' scripts/check_repo_hygiene.py`；`grep "EXPECTED_ALLOWED_EDGE_COUNT" scripts/scverify/contracts.py` | `ENTRY_MAX_LINES=15`；`SKELETON_PHASE_CRATES` 含 `sc-agent`；允许边 21；成员 9 |
| 夹具现状 | `ls fixtures/` | `docs framework images kp tree web`；**无** `replay` |
| 回放口径 | `grep -n "MockGateway\|fixtures/replay" docs/development.md` | 第 162 行：所有模型交互走 `Gateway` trait，测试用 `MockGateway`（`fixtures/replay/*.jsonl`）；禁止单测调真模型 |
| 上游 spec 缺席 | `ls docs/specs/sc_gateway/spec.md` | **不存在**（任务要求读取的该文件缺失，已改读 `crates/sc-gateway/src/lib.rs` 与 `todo.md` T-03，登记 AG-G-05） |
