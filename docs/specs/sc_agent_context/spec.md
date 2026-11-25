# 需求规格 · sc-agent 上下文五分区预算与压缩策略（T-21）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**CTX-Q-01…16 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**40 条**（`CTX-E-01…CTX-E-40`；类型分布见附录 A）
> 特性锚点：**F9**；对应 `docs/todo.md` 第 **81** 行 **T-21**「上下文五分区预算 + 压缩策略，跑通 RT-12」，crate `sc-agent`（A4，未开始 0%）
> 上游基线：`docs/project-overview.md` §5 F9 / §7（单任务步数 ≤12）/ §8 硬约束 1（模型只走云）/ 5（可回溯）· `docs/architecture.md` §2 A4（Agent 运行时含上下文预算）/ §4.2（执行循环「工具返回，喂回上下文」）/ §6（**上下文预算：五分区 8%/8%/55%/25%/4%，先压工具观察、再裁检索片段、永不裁 system**）/ §7（轨迹落云表，归 T-22/T-08）· `docs/development.md` §6（禁单测调真模型、`MockGateway` + `fixtures/replay`）/ §7 **RT-12**（构造 80K token 超长上下文 → 触发压缩且输出 JSON 完整可解析；system 段未被裁剪）/ §4.4（`run_id/step/tool` 审计）· `docs/specs/workspace_skeleton/spec.md` §5.2-3（`sc-agent → sc-core / sc-tools`，**不得依赖 `sc-store`**）/ §5.2.4（反向依赖禁令）· `docs/specs/sc_agent/spec.md`（T-20：54 `AG-E`；§1.4 边界 4「不做上下文预算与压缩，只做定长截断」；AG-C-9 上下文归 T-21）/ `docs/specs/sc_agent/design.md`（T-20 `AgentTrace`/`AgentStep`/`Observation` 结构，§2.3.2）/ `docs/specs/sc_agent/report.md`（T-20 D-20-02 轨迹字节近似 / D-20-04…06 状态机未完备）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`CTX-E-01…40`、`CTX-A-01…14`、`CTX-Q-01…16`、`CTX-G-01…10`。**不重定义** T-20（`AG-*`）及任何既有编号；失败码命名空间独立为 `ctx.*`（CTX-Q-07）。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/*.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`scripts/**`、`fixtures/**`；冲突登记附录 B（`CTX-Q`），缺口登记附录 C（`CTX-G`）。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现、不引入依赖。
> 4. **纯函数式边界**：本组件只做「上下文组装 / 预算裁剪 / 压缩」的纯计算；**不联网、不调模型、不写盘、不持久化、不发起端口调用、不重写状态机**。消费 T-20 `AgentTrace`/步骤/观察，不产生 `AgentState` 转移。
> 5. **冲突遵循上游**：分区比例与压缩顺序以 `architecture.md` §6 为准；依赖方向以 `workspace_skeleton` §5.2-3 为准（`sc-agent` 仅 `sc-core`/`sc-tools`，不得依赖 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`）。并行裁决项全部进附录 B，正文按推荐 A 起草。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-agent/src/` 现有 **6** 文件（`lib.rs` 15、`types.rs` 170、`runner.rs` 69、`state.rs` 43、`plan.rs` 22、`errors.rs` 25，合计 **344** 行）；`crates/sc-agent/tests/` 现有 7 文件。
> - T-20 `AgentTrace` 现有字段：`run_id/plan_id/start/state/plan/steps/reflections/blocked/pending/termination/transition_log/bytes_used`；`AgentStep{seq,round,call,observation}`；`Observation{status,code,detail,text_chars,truncated}`。**无** 上下文分区/预算类型。
> - T-20 `bytes_used` 为 `observation.text_chars` 累加近似（report **D-20-02**），非精确 UTF-8 字节；T-21 需自算精确字节（CTX-Q-06）。
> - T-22、T-23 在 `docs/todo.md:82-83` 均**未开始 0%**；`fixtures/replay/` 尚无 `rt12/`（T-20 D-20-03 称 `rt11/` 仅人类快照）。
> - `sc-index`（T-16）检索片段接口若未就绪，RT-12 以桩片段注入（CTX-G-05）。

> **范围**：只覆盖 `sc-agent` 的**上下文五分区装配、配额公式、token↔字节折算、压缩（裁剪/摘要/截断）、保底与溢出差序、错误与降级命名空间、确定性、UTF-8 安全、RT-12 可执行验收、预算与门禁**。**不含**：状态机/计划/工具循环（T-20）、检查点与进程恢复（T-22）、云错误映射与积分闸门（T-23）、检索算法本身（T-16）、工具实现（T-14/15/17/18）、prompt 文案与渲染、UI、真实模型与联网。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把一次 Agent 运行的只读轨迹、任务简报与检索片段**确定性地装配为五分区上下文**，在 `maxInputTokens` 硬顶内按比例分配并压缩，实现 F9 长上下文可控、可复算、可断言。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 运行轨迹 `AgentTrace` | T-20（只读消费） | 有序步序列、观察投影、状态、终止原因；本组件不改写 |
| I-2 | 系统提示文本 | 调用方注入（只读） | 逐字稳定的 system 段原文，用于前缀缓存 |
| I-3 | 任务简报文本 | 调用方注入 | 当前目标与最近一轮进度摘要，可滚动替换 |
| I-4 | 检索片段列表 | 调用方注入（源自 T-16 已排序） | 每条含 `node_id`、`relevance`、正文片段 |
| I-5 | 上下文预算配置 | 调用方注入 | `max_context_tokens`、比例常量、折算常数、输出预留 |

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 上下文包 `ContextBundle` | 调用方 / 模型端口（T-03 未来，经上层） | 五分区已裁剪内容 + 有序拼接文本 |
| O-2 | 分区用量报告 `PartitionUsage` | 调用方 / 测试 | 各分区配额字节、压缩后字节、占比、动作记录 |
| O-3 | 压缩记录 `CompressRecord` | 调用方 | 每轮每分区 `before/after/action`，确定性可复核 |
| O-4 | 失败错误 `CtxError` | 调用方 | 封闭 `ctx.*` 稳定错误码 + 定位字段 |

## 1.4 职责边界

1. **不做模型与网络**：不调模型做摘要、不联网、不持有 SDK（R1）；摘要一律规则化（CTX-E-16）。
2. **不重写状态机**：不产生/改写 `AgentState`、不发起模型/工具/预算/时钟端口调用；只读消费 T-20 结果。
3. **不写盘、不持久化**：不写文件、`redb`、云表、不建检查点（检查点归 T-22）。
4. **不做积分闸门**：不做 `quota_`/`auth_`/`gateway_` 映射、重试、只读切换（T-23）；**上下文 token 预算 ≠ 积分预算**。
5. **不做检索**：不实现分词、归一、召回、相关度排序（T-16）；只消费已排序片段。
6. **不生成 prompt 文案**：不定义 system 文本、模板、分隔符；只按固定顺序拼接注入内容。
7. **不落库、不回填**：不定义轨迹落库表结构、不做续跑（T-08/T-22）。

# 2. 领域术语

**上下文包（ContextBundle）**
: 一次装配的只读结果，含五分区裁剪后内容与固定顺序拼接文本；纯内存值。

**分区（Partition）**
: 上下文的五个逻辑区之一，取值封闭：`system`、`task_brief`、`tool_observation`、`retrieval`、`output_reserve`。

**配额（Quota）**
: 某分区在一次装配中的字节上限，由总额按固定比例向下取整得出，可复算。

**总额（maxContextBytes）**
: 上下文硬顶的字节口径，等于 `max_context_tokens × TOKEN_BYTES`；超限即触发压缩。

**用量（Usage）**
: 某分区实际持有内容的 UTF-8 字节之和，`usage(p) = Σ utf8_len(item)`。

**压缩（Compress）**
: 总量超限时对分区按优先级执行的「裁剪 / 规则化摘要 / 截断」，使总量收敛到总额内。

**规则化摘要（RuleSummary）**
: 不调用模型、按固定规则从观察中提取的结构化摘要（`status/code/digest/前 N 字符`）。

**保底（Floor）**
: 某分区压缩后必须保留的最小内容，低于此值即视为「丢关键状态」。

**溢出差序（OverflowOrder）**
: 分区被裁剪的固定先后：`tool_observation → retrieval → task_brief`，`system`/`output_reserve` 永不裁。

**前缀稳定（PrefixStable）**
: system 段逐字不变，以命中模型前缀缓存（architecture §6）。

**token↔字节折算（TOKEN_BYTES）**
: 确定性常数，`maxContextBytes = maxContextTokens × TOKEN_BYTES`；本规格取 4（CTX-Q-03）。

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（宿主/运行时装配点）**：注入轨迹、system、简报、检索片段与预算配置，消费 `ContextBundle` 与用量报告。
2. **测试与评审者**：构造 `ctx_` 用例与 RT-12 夹具，核对分区字节/占比、确定性、UTF-8 边界。

## 3.2 外部系统

1. **sc-agent 运行时（A4，T-20 已实现）**：提供 `AgentTrace`/`AgentStep`/`Observation`；本组件只读消费，不改写。
2. **检索索引（A8，`sc-index`，T-16）**：提供已按 `relevance` 排序的片段与 `node_id`；本组件不主动查询。
3. **模型端口（T-03 未来）**：未来接收拼接文本；本组件不直接调用、不依赖其类型。
4. **检查点/落库（T-22/T-08）**：不交互；本组件不持久化。

## 3.3 交互上下文

```plantuml
@startuml
actor "调用方\n(装配点)" as Caller
participant "sc-agent 上下文装配器\n(T-21, 纯函数)" as Ctx
database "T-20 轨迹\n(只读)" as Trace
participant "检索片段\n(sc-index/T-16 已排序)" as Retr
participant "模型端口\n(T-03 未来, 不直连)" as Model

Caller -> Ctx : assemble(trace, system, brief, retrieval, budget)
Trace --> Ctx : AgentTrace / AgentStep / Observation（只读）
Retr --> Ctx : 片段[node_id, relevance, text]
Ctx -> Ctx : 五分区装配 → 配额计算 → 压缩
Ctx --> Caller : ContextBundle + PartitionUsage + CompressRecord
Caller -> Model : 拼接文本（经上层，本组件不调用）
@enduml
```

# 4. DFX 约束

## 4.1 性能 / 可靠性

1. **单次装配开销**：除输入规模线性项外，单次 `assemble` 自身处理（分桶 + 字节测量 + 规则摘要 + 截断）在 1 核、输入 ≤ 1 MiB 下 p95 ≤ 5 ms；证据 `ctx_perf_assemble`；落点 `CTX-A-04`。
2. **有界内存**：装配期间峰值额外内存 ≤ 输入规模 × 2 + 64 KiB；不得 OOM/abort；证据 `ctx_perf_memory`；落点 `CTX-A-04`。
3. **失败不产生半成品**：任一错误（`ctx.*`）返回 `Err` 且不返回 `ContextBundle`；落点 `CTX-A-06`。
4. **幂等纯函数**：同输入 100 次调用产出逐字节相同的 `ContextBundle` 与 `PartitionUsage`；落点 `CTX-A-10`。

## 4.2 安全性 / 可维护性 / 兼容性

1. **零网络零模型**：`src` 中不得出现网络客户端、URL、云桥、模型调用关键词；证据：检索命中 0；落点 `CTX-A-14`。
2. **零写盘**：不得出现 `std::fs` 写、`tempfile`、`redb`、`db.` 写调用；落点 `CTX-A-14`。
3. **UTF-8 完整性**：所有截断必须落在 Unicode 标量边界，禁止产生非法 UTF-8 或替换字符；落点 `CTX-A-11`。
4. **原文最小暴露**：错误 `detail` ≤32 个 Unicode 字符并以 `…` 结尾；落点 `CTX-A-06`。
5. **契约兼容**：比例常量、`TOKEN_BYTES`、分区集合变更须升 `CTX_CONTRACT_VERSION`（初始 `1`）；落点 `CTX-A-08`。

# 5. 核心能力

## 5.1 上下文装配与五分区

1. **纯函数装配（CTX-E-01）**（普遍型）：本组件应当以纯函数 `assemble` 装配上下文，输入只读、输出新值，不得修改任何输入对象、不得产生外部副作用。
   a. 验收条件：装配前后输入轨迹/片段逐字节相等；`input_mutation=0`；证据 `ctx_assemble_pure`；落点 `CTX-A-02`。
2. **五分区齐备（CTX-E-02）**（普遍型）：本组件应当输出恰含五分区 `system`/`task_brief`/`tool_observation`/`retrieval`/`output_reserve`，缺一即实现缺陷，不得新增第六分区。
   a. 验收条件：分区枚举变体数 = 5；`partitions.len()=5`；证据 `ctx_five_partitions`；落点 `CTX-A-02`。
3. **拼接顺序固定（CTX-E-03）**（普遍型）：本组件应当按 `system → task_brief → tool_observation → retrieval` 的固定顺序拼接进 `ContextBundle.text`；`output_reserve` 只占配额、不进入拼接文本。
   a. 验收条件：拼接顺序逐段等于固定序；`output_reserve` 不出现在 `text` 中；证据 `ctx_partition_order`；落点 `CTX-A-02`。
4. **消费 T-20 轨迹（CTX-E-04）**（普遍型）：本组件应当只读消费 `AgentTrace.steps[].observation` 作为工具观察来源，不得重算状态转移、不得读取 `transition_log` 参与内容生成。
   a. 验收条件：观察条目数 = `trace.steps.len()`；`state_recomputed=0`；证据 `ctx_consume_trace`；落点 `CTX-A-02`。
5. **不持久化（CTX-E-05）**（普遍型）：本组件应当不写任何文件/缓存/云表、不建检查点；结果只以内存值返回。
   a. 验收条件：`grep -rnE "std::fs::write|File::create|redb|db\." crates/sc-agent/src` 中上下文相关命中 0；运行前后 `git status --short` 无新增；证据 `ctx_no_persist`；落点 `CTX-A-14`。

## 5.2 预算计算与配额

1. **比例常量固定（CTX-E-06）**（普遍型）：本组件应当使用封闭比例常量 `system=8`、`task_brief=8`、`tool_observation=55`、`retrieval=25`、`output_reserve=4`（单位 %），合计必须 = 100。
   a. 验收条件：五比例之和 = 100；逐项等于上表；证据 `ctx_ratio_constants`；落点 `CTX-A-03`。
2. **配额可复算（CTX-E-07）**（普遍型）：本组件应当以 `quota(p) = floor(maxContextBytes × ratio(p) / 100)` 计算各分区配额；向下取整产生的余数应补入 `tool_observation`，使五配额之和恰等于 `maxContextBytes`。
   a. 验收条件：`Σ quota(p) = maxContextBytes`；逐分区等于公式值（余数在 `tool_observation`）；证据 `ctx_quota_formula`；落点 `CTX-A-03`。
3. **token↔字节折算（CTX-E-08）**（普遍型）：本组件应当以确定性常数 `TOKEN_BYTES=4` 计算 `maxContextBytes = max_context_tokens × TOKEN_BYTES`；默认 `max_context_tokens=80000`（RT-12 口径）。
   a. 验收条件：`max_context_tokens=80000 → maxContextBytes=320000`；证据 `ctx_token_bytes`；落点 `CTX-A-03`。
4. **用量测量（CTX-E-09）**（普遍型）：本组件应当以 `usage(p) = Σ utf8_len(item)` 精确测量分区用量，UTF-8 字节为唯一计量单位，不得使用字符数近似。
   a. 验收条件：含中文/emoji 的条目 `usage` 等于其 UTF-8 字节和；`char_approx=0`；证据 `ctx_usage_bytes`；落点 `CTX-A-03`。
5. **总额触发阈值（CTX-E-10）**（状态型）：While 装配后 `Σ usage(p) > maxContextBytes`，本组件应当判定为「超限」并进入压缩流程；否则原样返回且不记任何压缩动作。
   a. 验收条件：`total>total_max` → `compressed=true`；`total≤total_max` → `compressed=false` 且 `records` 为空；证据 `ctx_trigger`；落点 `CTX-A-04`。

## 5.3 压缩策略（裁剪 / 摘要 / 截断）

1. **溢出差序固定（CTX-E-11）**（普遍型）：本组件应当在超限时严格按 `tool_observation → retrieval → task_brief` 顺序裁剪；`system` 与 `output_reserve` 永不裁剪。
   a. 验收条件：任一超限输入下，裁剪动作序首命中 `tool_observation`；`system`/`output_reserve` 的 `before==after`；证据 `ctx_overflow_order`；落点 `CTX-A-05`。
2. **规则化摘要不调模型（CTX-E-12）**（普遍型）：本组件应当以固定规则对工具观察生成摘要（提取 `status`/`code`/`output_digest`/正文前 N 字符，N 由剩余配额派生），**不得调用任何模型或联网**。
   a. 验收条件：摘要内容仅由观察字段确定；`model_calls=0`；`grep` 无模型客户端；证据 `ctx_summary_rule`；落点 `CTX-A-04`。
3. **UTF-8 安全截断（CTX-E-13）**（普遍型）：本组件应当在截断文本时按 Unicode 标量边界截取，禁止切断多字节序列、禁止产生替换字符 `U+FFFD`。
   a. 验收条件：对含 1/2/3/4 字节字符的文本在任意配额下截断，结果均可被合法解码且无 `U+FFFD`；证据 `ctx_utf8_boundary`；落点 `CTX-A-11`。
4. **不丢关键状态（CTX-E-14）**（普遍型）：本组件应当在压缩后保留：system 全文、每步观察的 `status`/`code`/`output_digest`、每条检索片段的 `node_id`；仅允许丢弃正文与低相关片段。
   a. 验收条件：压缩后 `status`/`code`/`digest`/`node_id` 集合与压缩前相等；`key_state_lost=0`；证据 `ctx_keep_state`；落点 `CTX-A-04`。
5. **检索按相关度截断（CTX-E-15）**（状态型）：While 检索片段超配额，本组件应当按 `relevance` 降序保留、丢弃尾部低相关正文，并保留被保留片段的 `node_id` 与顺序。
   a. 验收条件：保留集合 = 前 K 条高相关；`node_ids` 保持原序；证据 `ctx_retrieval_cut`；落点 `CTX-A-04`。
6. **禁止截断 JSON（CTX-E-16）**（普遍型）：本组件应当对结构化载荷（如观察内嵌套 JSON）整段保留或整段丢弃，禁止截半；单条结构化项不得跨越截断点。
   a. 验收条件：任一保留的结构化项括号配平、可解析；`half_json=0`；证据 `ctx_no_json_truncate`；落点 `CTX-A-04`。
7. **压缩确定性（CTX-E-17）**（状态型）：While 输入完全相同，本组件应当 100 次装配产出逐字节相同的 `ContextBundle.text` 与 `PartitionUsage`。
   a. 验收条件：100 次 canonical 渲染 `distinct_digests=1`；证据 `ctx_determinism_100`；落点 `CTX-A-10`。

## 5.4 保底与溢出收敛

1. **system 保底（CTX-E-18）**（普遍型）：本组件应当保证 `system` 分区逐字不变、100% 保留，永不参与压缩。
   a. 验收条件：任意超限输入下 `system.before==system.after`；证据 `ctx_floor_system`；落点 `CTX-A-05`。
2. **输出预留保底（CTX-E-19）**（普遍型）：本组件应当为 `output_reserve` 保留 `quota` 字节且不参与拼接与裁剪；若总额扣除其余分区保底后不足以容纳该预留，判 `ctx.total_insufficient`。
   a. 验收条件：`output_reserve` 配额恒等于 `floor(total×4/100)`；证据 `ctx_floor_output`；落点 `CTX-A-05`。
3. **工具观察保底（CTX-E-20）**（普遍型）：本组件应当至少保留最近 1 步观察的 `status`/`code`/`output_digest`（规则摘要形态），即便其正文被全部丢弃。
   a. 验收条件：压缩后最近 1 步三字段存在；证据 `ctx_floor_observation`；落点 `CTX-A-05`。
4. **任务简报保底（CTX-E-21）**（普遍型）：本组件应当至少保留最近一轮任务简报的首句（按句末标点切分），不得压至空。
   a. 验收条件：压缩后 `task_brief` 非空且含首句；证据 `ctx_floor_brief`；落点 `CTX-A-05`。
5. **检索片段保底（CTX-E-22）**（普遍型）：本组件应当至少保留全部 `node_id` 列表（可丢正文），不得丢任何 `node_id`。
   a. 验收条件：压缩后 `node_id` 计数 = 压缩前；证据 `ctx_floor_retrieval_id`；落点 `CTX-A-05`。
6. **总额不足失败（CTX-E-23）**（异常型）：If 各分区压到保底后 `Σ usage(p) + output_reserve > maxContextBytes`，then 本组件应当返回 `Err(ctx.total_insufficient)`，不返回半成品上下文。
   a. 验收条件：构造 `system + 保底和 > total` → `Err` + `bundle=None`；证据 `ctx_total_insufficient`；落点 `CTX-A-06`。
7. **压缩记录完整（CTX-E-24）**（普遍型）：本组件应当为每一轮每个被处理的分区记录一条 `CompressRecord{partition,before,after,action}`，`action ∈ {truncate,summary,drop_body,noop}`；顺序确定。
   a. 验收条件：记录数 = 被处理分区轮次数；`action` 取值封闭；证据 `ctx_compress_records`；落点 `CTX-A-05`。

## 5.5 错误与降级

1. **空轨迹降级（CTX-E-25）**（异常型）：If `AgentTrace.steps` 为空，then 本组件应当返回 `Err(ctx.empty_trace)`，不装配空上下文、不返回 `ContextBundle`。
   a. 验收条件：`steps=[]` → `Err(ctx.empty_trace)` + `bundle=None`；证据 `ctx_empty_trace`；落点 `CTX-A-06`。
2. **非法预算拒绝（CTX-E-26）**（异常型）：If 比例不等于 8/8/55/25/4 或合计≠100，或 `max_context_tokens` 越界（<1 或 >200000）或 `TOKEN_BYTES` 非正，then 本组件应当返回 `Err(ctx.invalid_budget, field=<字段>)`，不得静默夹紧。
   a. 验收条件：逐字段构造非法值 → 均 `Err` 且 `field` 命中；证据 `ctx_invalid_budget`；落点 `CTX-A-06`。
3. **分区越界拒绝（CTX-E-27）**（异常型）：If 某分区原始用量超过其自身配额且该分区属不可压缩类（`system` 超 `quota`），then 本组件应当返回 `Err(ctx.partition_overflow, field=<分区>)`。
   a. 验收条件：`system` 字节 > 8% 配额 → `Err(ctx.partition_overflow)`；证据 `ctx_partition_overflow`；落点 `CTX-A-06`。
4. **压缩失败（CTX-E-28）**（异常型）：If 规则化摘要或截断在保底内仍无法使某分区收敛（如单条 `code` 自身超长、结构化项不可整段丢弃），then 本组件应当返回 `Err(ctx.compress_failed, field=<分区>)`。
   a. 验收条件：注入超长不可压项 → `Err(ctx.compress_failed)`；证据 `ctx_compress_failed`；落点 `CTX-A-06`。
5. **失败码命名空间封闭（CTX-E-29）**（普遍型）：本组件应当使用封闭 `ctx.*` 命名空间表达全部失败，码表见 §6.5；不得借用 `agent.*`/`parse.*`/`image.*`/`kpm.*`/`tree.*`/`idx.*`。
   a. 验收条件：`ctx.*` 码值恰为 6 个且逐项等于 §6.5；跨域码命中 0；证据 `ctx_error_namespace`；落点 `CTX-A-06`。
6. **detail 脱敏（CTX-E-30）**（普遍型）：本组件应当使任何对外错误 `detail` ≤32 个 Unicode 字符，超长以 `…` 结尾，不得输出正文全文。
   a. 验收条件：注入 500 字符非法值 → `detail` 长度 ≤33；`raw_leak=0`；证据 `ctx_detail_redact`；落点 `CTX-A-06`。

## 5.6 与相邻任务边界对齐

1. **不重写状态机（CTX-E-31）**（普遍型）：本组件应当不产生/改写 `AgentState`、不发起模型/工具/预算/时钟端口调用、不追加轨迹步。
   a. 验收条件：装配前后 `trace.state`、`trace.steps.len()`、`trace.termination` 不变；`port_calls=0`；证据 `ctx_no_state_machine`；落点 `CTX-A-07`。
2. **零联网零模型（CTX-E-32）**（普遍型）：本组件应当不发起任何网络请求、不调用任何模型、不持有 SDK 句柄。
   a. 验收条件：`grep -rnE "reqwest|hyper|http://|https://|cloud/llm|createWorkBuddy" crates/sc-agent/src` 上下文相关命中 0；证据：检索输出；落点 `CTX-A-14`。
3. **不持久化边界（CTX-E-33）**（普遍型）：本组件应当不建检查点、不写云表、不依赖 T-22 检查点；压缩结果不进入任何持久化路径。
   a. 验收条件：无检查点字段/写入；`checkpoint_touch=0`；证据 `ctx_no_checkpoint`；落点 `CTX-A-07`。
4. **积分闸门边界（CTX-E-34）**（普遍型）：本组件应当只处理上下文 token 预算，不做积分预检、额度记账、只读切换（T-23）；两者术语不得混用。
   a. 验收条件：无 `budget_exhausted`/`quota`/积分相关调用；证据 `ctx_no_accounting`；落点 `CTX-A-07`。

## 5.7 工程边界与门禁

1. **依赖仅两条（CTX-E-35）**（普遍型）：本组件应当仅依赖 `sc-core`、`sc-tools`；不得新增 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index` 依赖，不得新增 `[dev-dependencies]`。
   a. 验收条件：`cargo tree -p sc-agent` 不含上述 crate；`python3 scripts/verify_deps.py` 判 `unlisted=0 stale=0`；证据：依赖树 + 脚本输出；落点 `CTX-A-12`。
2. **测试前缀与隔离（CTX-E-36）**（普遍型）：本组件应当以 `ctx_` 前缀命名全部新增测试，不得复用 `ag_`/`tl_`/`kpm_`/`tr_`/`idx_`/`si_` 前缀。
   a. 验收条件：`cargo test -p sc-agent -- --list | grep -c '^ctx_'` ≥20；其他前缀计数 0；证据：计数命令；落点 `CTX-A-13`。
3. **预算（CTX-E-37）**（普遍型）：本组件应当把新增 `src` 控制在 ≤400 行、新增 `tests` 控制在 ≤350 行、`ctx_` 用例 ≥20；超预算须如实登记并判未通过，不得删断言凑行数。
   a. 验收条件：`wc -l` 新增上下文源码 ≤400、`tests` ≤350；`ctx_` ≥20；证据：行数与计数；落点 `CTX-A-13`。
4. **零新增第三方依赖（CTX-E-38）**（普遍型）：本组件应当不新增任何外部 crate；分区/预算/摘要结构不得依赖序列化框架（无 `serde`/`serde_json`）。
   a. 验收条件：`Cargo.lock` 外部包数不变；`cargo tree -p sc-agent` 外部依赖 0；证据：`Cargo.lock` diff + 依赖树；落点 `CTX-A-12`。
5. **夹具只读（CTX-E-39）**（普遍型）：本组件应当只读取冻结的 RT-12 夹具，不得在测试中生成、改写或删除夹具，不得录制真实模型响应。
   a. 验收条件：运行后 `git status --short fixtures/` 为空；夹具文件数不变；证据：`git status`；落点 `CTX-A-13`。
6. **RT-12 输出完整可解析（CTX-E-40）**（普遍型）：本组件应当保证压缩后 `ContextBundle` 中结构化载荷完整可解析，且 system 段未被裁剪（RT-12 核心口径）。
   a. 验收条件：RT-12 输入下 `json_parse_ok=true`、`system.after==system.before`；证据 `ctx_rt12`；落点 `CTX-A-09`。

# 6. 数据约束

## 6.1 上下文预算配置（ContextBudget）

1. **max_context_tokens**：默认 80,000；允许 1–200,000；整数。
2. **TOKEN_BYTES**：默认 4；必须 ≥1；确定性常数。
3. **maxContextBytes**：派生值 = `max_context_tokens × TOKEN_BYTES`；默认 320,000。
4. **ratio**：五分区比例固定 8/8/55/25/4（%）；合计必须 =100；不可由调用方任意改写（CTX-Q-14）。
5. **输出预留**：`output_reserve` 配额 = `floor(maxContextBytes×4/100)`；只占配额不进拼接。

## 6.2 分区用量（PartitionUsage）

1. **partition**：必填；取值 ⊆ 五分区枚举。
2. **quota_bytes**：必填；`= floor(maxContextBytes×ratio/100)`（余数补 `tool_observation`）。
3. **before_bytes**：必填；装配前原始 UTF-8 字节和。
4. **after_bytes**：必填；压缩后 UTF-8 字节和；`after ≤ quota`（`system`/`output_reserve` 例外见保底）。
5. **ratio_actual**：`= after_bytes / maxContextBytes`；用于占比断言。
6. **action**：≥ 一条 `CompressRecord`；`action ∈ {truncate,summary,drop_body,noop}`。

## 6.3 上下文包（ContextBundle）

1. **run_id**：必填；回显自 `AgentTrace.run_id`，逐字节相等。
2. **system**：必填；逐字等于注入 system 原文，不可裁。
3. **task_brief**：必填；压缩后非空且含最近一轮首句。
4. **tool_observation**：0–N 条；每条含 `seq`、`status`、`code`、`output_digest`、必要正文。
5. **retrieval**：0–N 条；每条含 `node_id`、`relevance`、正文片段；`node_id` 集合压缩前后不变。
6. **text**：固定顺序拼接；`output_reserve` 不出现。
7. **output_reserve_bytes**：配额值；不拼接。

## 6.4 压缩记录（CompressRecord）

1. **partition**：被处理分区。
2. **before**：该轮处理前字节。
3. **after**：处理后字节；`after ≤ before`。
4. **action**：封闭四值之一。

## 6.5 失败码边界（`ctx.` 前缀，6 码）

**入口/运行失败（`Err`，6 码，`ctx.` 前缀）**

| 码 | 触发 |
| --- | --- |
| `ctx.empty_trace` | 轨迹为空（`steps` 为 0） |
| `ctx.invalid_budget` | 比例错/合计≠100/token 越界/TOKEN_BYTES≤0 |
| `ctx.partition_overflow` | 不可压缩分区（`system`）超自身配额 |
| `ctx.total_insufficient` | 各分区保底和 + 输出预留 > 总额 |
| `ctx.compress_failed` | 规则摘要/截断在保底内仍无法收敛 |
| `ctx.missing_input` | 必填输入缺失（system/简报/轨迹结构非法） |

> 口径：`ctx.*` 码值恰 6 个，不设第 7 个；与 T-20 `agent.*`（10 码）**互不复用**；失败一律返回 `Err`，不返回半成品 `ContextBundle`。

# 7. 验收口径

> **本轮只判 `CTX-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `CTX-A-01` | `grep -cE '^\| CTX-E-' docs/specs/sc_agent_context/spec.md` | 条款 **40**；分布 **普遍 32 / 异常 5 / 状态 3 / 事件 0 / 可选 0**（见附录 A） |
| `CTX-A-02` | `cargo test -p sc-agent ctx_five_partitions ctx_partition_order ctx_consume_trace ctx_assemble_pure` | 五分区齐备；拼接顺序固定；观察数=步数；输入不可变 |
| `CTX-A-03` | `cargo test -p sc-agent ctx_ratio_constants ctx_quota_formula ctx_token_bytes ctx_usage_bytes` | 比例 8/8/55/25/4；配额和=总额；80000→320000；字节精确 |
| `CTX-A-04` | `cargo test -p sc-agent ctx_trigger ctx_summary_rule ctx_keep_state ctx_retrieval_cut ctx_no_json_truncate ctx_perf_` | 超限触发；摘要不调模型；关键状态保留；检索按相关度；无半 JSON |
| `CTX-A-05` | `cargo test -p sc-agent ctx_overflow_order ctx_floor_system ctx_floor_output ctx_floor_observation ctx_floor_brief ctx_floor_retrieval_id ctx_compress_records` | 差序固定；各保底满足；记录完整 |
| `CTX-A-06` | `cargo test -p sc-agent ctx_empty_trace ctx_invalid_budget ctx_partition_overflow ctx_total_insufficient ctx_compress_failed ctx_error_namespace ctx_detail_redact` | 6 码命中；`detail`≤33；跨域码 0 |
| `CTX-A-07` | `cargo test -p sc-agent ctx_no_state_machine ctx_no_checkpoint ctx_no_accounting` | 状态/步数不变；端口调用 0；不建检查点；不做积分 |
| `CTX-A-08` | `cargo tree -p sc-agent`；源码检索 | 依赖仅两条；`CTX_CONTRACT_VERSION=1` 存在 |
| `CTX-A-09` | `cargo test -p sc-agent ctx_rt12`（见 §7.2） | 触发压缩；总量≤预算；system 未裁；JSON 可解析 |
| `CTX-A-10` | `cargo test -p sc-agent ctx_determinism_100 ctx_rt12_determinism_100` | 100 次 `distinct_digests=1` |
| `CTX-A-11` | `cargo test -p sc-agent ctx_utf8_boundary ctx_rt12_utf8_boundary` | 截断点合法、无 `U+FFFD` |
| `CTX-A-12` | `cargo tree -p sc-agent`；`verify_deps.py`；`Cargo.lock` diff | 不含 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`；外部依赖 0 |
| `CTX-A-13` | `--list` 计数；`wc -l`；`git status --short fixtures/` | `ctx_` ≥20；`src ≤400`、`tests ≤350`；夹具无新增 |
| `CTX-A-14` | 源码检索（网络/模型/写盘） | 命中 0 |

## 7.2 RT-12 可执行验收

**输入**：构造 80K token 超长上下文。夹具 `fixtures/replay/rt12/`（**新增、只读、冻结**，CTX-Q-16）：`context-80k.txt`（超长观察正文，含中文与 emoji 以覆盖 UTF-8 边界）、`retrieval-rt12.txt`（≥50 条 `node_id`+正文+`relevance`）、`trace-rt12.plan`（12 步 `AgentTrace` 语义脚本，观察引用 `context-80k.txt` 切片）。

**预算**：`max_context_tokens=80000`、`TOKEN_BYTES=4` ⇒ `maxContextBytes=320000`；各分区配额：`system 25600`、`task_brief 25600`、`tool_observation 176000`、`retrieval 80000`、`output_reserve 12800`（合计 320000，无余数）。

**输入 / 期望各分区字节与占比**

| 分区 | 配额(字节) | 输入 before(字节) | 压缩后 after(字节) | after 占比 | 动作 |
| --- | --- | --- | --- | --- | --- |
| system | 25600 | 20000 | 20000 | 6.25% | noop（永不裁） |
| task_brief | 25600 | 45000 | 25600 | 8.00% | truncate（保首句） |
| tool_observation | 176000 | 300000 | 176000 | 55.00% | summary |
| retrieval | 80000 | 120000 | 80000 | 25.00% | truncate |
| output_reserve | 12800 | （预留） | 12800 | 4.00% | noop |
| **合计** | **320000** | **485000** | **314400**（含预留） | **98.25%** | — |

**断言（`ctx_rt12`）**

1. `total_before=485000 > maxContextBytes=320000`（触发压缩，`compressed=true`）。
2. `total_after=301600`（不含预留）`+12800=314400 ≤ 320000`（总量 ≤ 预算）。
3. `system.before==system.after==20000`（RT-12：system 段未被裁剪）。
4. 各分区 `after ≤ quota`；`Σ after(不含预留)=301600 ≤ 320000`。
5. 12 步观察的 `status`/`code`/`output_digest` 全部保留（`key_state_lost=0`）。
6. 检索 `node_id` 集合（≥50）压缩前后完全相等。
7. `ContextBundle` 中结构化载荷 `json_parse_ok=true`（不截半、可解析）。
8. 确定性：同夹具运行 100 次 → `distinct_digests=1`。
9. UTF-8：所有分区文本可合法解码、无 `U+FFFD`（`ctx_rt12_utf8_boundary`）。

**证据**：`ctx_rt12`（1–7）、`ctx_rt12_determinism_100`（8）、`ctx_rt12_utf8_boundary`（9）。

## 7.3 通过定义

1. `CTX-A-01` 本轮即判；其余 13 项为实现阶段判据，**本轮不得标绿**。
2. `CTX-A-02…14` 全部通过方计 T-21 完成；任一未过不得在 `docs/todo.md` 标 100%。
3. 预算类（`CTX-A-13`）与边界类（`CTX-A-12/14`）为**否决项**：超预算或越界即整体未通过。
4. RT-12 是 F9 的上下文门禁；`CTX-A-09` 未过时，`CTX-Q-03`（折算口径）必须同步复检。

# 附录 A EARS 条款索引（唯一计数口径：40 条）

| 编号 | 类型 | 主题 | 章节 | 落点 |
| --- | --- | --- | --- | --- |
| CTX-E-01 | 普遍型 | 纯函数装配 | §5.1 | A-02 |
| CTX-E-02 | 普遍型 | 五分区齐备 | §5.1 | A-02 |
| CTX-E-03 | 普遍型 | 拼接顺序固定 | §5.1 | A-02 |
| CTX-E-04 | 普遍型 | 消费 T-20 轨迹 | §5.1 | A-02 |
| CTX-E-05 | 普遍型 | 不持久化 | §5.1 | A-14 |
| CTX-E-06 | 普遍型 | 比例常量固定 | §5.2 | A-03 |
| CTX-E-07 | 普遍型 | 配额可复算 | §5.2 | A-03 |
| CTX-E-08 | 普遍型 | token↔字节折算 | §5.2 | A-03 |
| CTX-E-09 | 普遍型 | 用量测量 | §5.2 | A-03 |
| CTX-E-10 | 状态型 | 总额触发阈值 | §5.2 | A-04 |
| CTX-E-11 | 普遍型 | 溢出差序固定 | §5.3 | A-05 |
| CTX-E-12 | 普遍型 | 规则化摘要不调模型 | §5.3 | A-04 |
| CTX-E-13 | 普遍型 | UTF-8 安全截断 | §5.3 | A-11 |
| CTX-E-14 | 普遍型 | 不丢关键状态 | §5.3 | A-04 |
| CTX-E-15 | 状态型 | 检索按相关度截断 | §5.3 | A-04 |
| CTX-E-16 | 普遍型 | 禁止截断 JSON | §5.3 | A-04 |
| CTX-E-17 | 状态型 | 压缩确定性 | §5.3 | A-10 |
| CTX-E-18 | 普遍型 | system 保底 | §5.4 | A-05 |
| CTX-E-19 | 普遍型 | 输出预留保底 | §5.4 | A-05 |
| CTX-E-20 | 普遍型 | 工具观察保底 | §5.4 | A-05 |
| CTX-E-21 | 普遍型 | 任务简报保底 | §5.4 | A-05 |
| CTX-E-22 | 普遍型 | 检索片段保底 | §5.4 | A-05 |
| CTX-E-23 | 异常型 | 总额不足失败 | §5.4 | A-06 |
| CTX-E-24 | 普遍型 | 压缩记录完整 | §5.4 | A-05 |
| CTX-E-25 | 异常型 | 空轨迹降级 | §5.5 | A-06 |
| CTX-E-26 | 异常型 | 非法预算拒绝 | §5.5 | A-06 |
| CTX-E-27 | 异常型 | 分区越界拒绝 | §5.5 | A-06 |
| CTX-E-28 | 异常型 | 压缩失败 | §5.5 | A-06 |
| CTX-E-29 | 普遍型 | 失败码命名空间封闭 | §5.5 | A-06 |
| CTX-E-30 | 普遍型 | detail 脱敏 | §5.5 | A-06 |
| CTX-E-31 | 普遍型 | 不重写状态机 | §5.6 | A-07 |
| CTX-E-32 | 普遍型 | 零联网零模型 | §5.6 | A-14 |
| CTX-E-33 | 普遍型 | 不持久化边界 | §5.6 | A-07 |
| CTX-E-34 | 普遍型 | 积分闸门边界 | §5.6 | A-07 |
| CTX-E-35 | 普遍型 | 依赖仅两条 | §5.7 | A-12 |
| CTX-E-36 | 普遍型 | 测试前缀与隔离 | §5.7 | A-13 |
| CTX-E-37 | 普遍型 | 预算 | §5.7 | A-13 |
| CTX-E-38 | 普遍型 | 零新增第三方依赖 | §5.7 | A-12 |
| CTX-E-39 | 普遍型 | 夹具只读 | §5.7 | A-13 |
| CTX-E-40 | 普遍型 | RT-12 输出完整可解析 | §5.7 | A-09 |

**类型分布（合计 40，逐条清点）**：普遍型（The）**32**：01,02,03,04,05,06,07,08,09,11,12,13,14,16,18,19,20,21,22,24,29,30,31,32,33,34,35,36,37,38,39,40 ｜ 异常型（If）**5**：23,25,26,27,28 ｜ 状态型（While）**3**：10,15,17 ｜ 事件型（When）**0** ｜ 可选型（Where）**0**。
**校验**：32 + 5 + 3 + 0 + 0 = 40 ✓（与 `CTX-A-01` 一致）。

---

# 附录 B 问题台账（CTX-Q-01…16，待裁决）

> 本轮**未获裁决**；正文按「推荐 A」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **CTX-Q-01** | 五分区命名口径：任务书列出「系统/任务/计划/历史/观察」，架构 §6 为「system/任务简报/工具观察/检索片段/输出预留」，两者非一一对应。 | A 按架构 §6 原名（计划并入任务简报、历史并入工具观察、检索=检索片段、观察=工具观察）；B 强行改写为任务书五名，偏离架构；C 并存两套名（术语混乱） | **A** |
| **CTX-Q-02** | 摘要实现：架构 §6 称「用低成本模型压成结构化摘要」，但 T-21 为纯函数、不调模型。 | A 规则化摘要（不调模型），偏离架构措辞；B 引入模型调用（违反纯函数/零联网）；C 不摘要只丢弃 | **A** |
| **CTX-Q-03** | token↔字节折算常数取值（默认 4 bytes/token）及其保守性。 | A `TOKEN_BYTES=4`（确定性，安全侧需实测校准）；B 按语言动态估算（不确定）；C 只以字节为口径不暴露 token | **A** |
| **CTX-Q-04** | `system` 原始超 8% 配额时如何处理。 | A 判 `ctx.partition_overflow`（保证前缀缓存与硬顶）；B 让 `system` 溢出占用其他分区；C 截断 system（违反 RT-12） | **A** |
| **CTX-Q-05** | `output_reserve` 是否计入 `total_used` 与触发压缩。 | A 只占配额、不拼接、不计入压缩触发（预留语义）；B 计入总量并触发；C 忽略该分区 | **A** |
| **CTX-Q-06** | 与 T-20 `bytes_used`（D-20-02 `text_chars` 近似）的关系。 | A T-21 自按 `Observation` 字段重算精确 UTF-8 字节，不回改 T-20；B 要求 T-20 先修正（跨任务阻塞）；C 沿用 `text_chars` 近似（违反精确字节） | **A** |
| **CTX-Q-07** | 失败码命名空间：独立 `ctx.*` 还是复用 `agent.*`。 | A 独立 `ctx.*` 六码；B 复用 `agent.*`（污染 T-20 封闭 10 码）；C 共用 `context.*` 混名 | **A** |
| **CTX-Q-08** | 检索片段来源与相关度由谁算。 | A 消费 T-16 已排序片段（含 `node_id`/`relevance`），本组件不检索；B 本组件自行检索（越界、违反依赖）；C 无相关度直接顺序裁 | **A** |
| **CTX-Q-09** | 与 T-22 检查点边界：压缩结果是否进检查点。 | A 不进；检查点存原始轨迹，恢复时重算（纯函数幂等）；B 压缩结果入检查点（耦合纯函数与持久化）；C 二者合并 | **A** |
| **CTX-Q-10** | 与 T-23 积分闸门边界与术语。 | A CTX 只做 token 预算，积分闸门归 T-23；B CTX 兼做积分预检（越界）；C 二者共用「budget」类型（混淆） | **A** |
| **CTX-Q-11** | 任务简报「滚动替换」语义。 | A 只保留最近一轮简报（替换，非追加）；B 累积历史简报（膨胀）；C 固定全部保留 | **A** |
| **CTX-Q-12** | 工具观察摘要粒度。 | A 每步一条结构化摘要（status/code/digest/前 N 字符）；B 合并全部步为一条；C 仅留最后一步 | **A** |
| **CTX-Q-13** | 空轨迹是否允许装配（system/brief 非空）。 | A `steps` 为空即 `ctx.empty_trace`（无运行轨迹不合规）；B 允许仅 system+brief；C 返回空 bundle | **A** |
| **CTX-Q-14** | 溢出差序/比例是否可由配置覆盖。 | A 固定不可配（与架构一致）；B 可配（增加不确定性与测试面）；C 仅比例可配 | **A** |
| **CTX-Q-15** | 确定性判据口径。 | A canonical 渲染逐字节比较（字段固定序）；B 仅比较 digest；C 比较结构化相等 | **A** |
| **CTX-Q-16** | RT-12 夹具是否改动 `fixtures/replay/rt11`。 | A 新增独立 `fixtures/replay/rt12/`，不动 rt11；B 复用并修改 rt11（破坏 T-20 冻结）；C 内联生成（违反只读） | **A** |

---

# 附录 C 缺口台账（CTX-G-01…10）

> 如实列出未实现/未验证/依赖未就绪项，不修饰。

| 编号 | 类别 | 缺口 | 影响 | 承接 |
| --- | --- | --- | --- | --- |
| **CTX-G-01** | 依赖未就绪 | T-22 检查点与恢复未实现（0%）。 | 恢复时上下文重算路径无法端到端验证，仅靠纯函数幂等推断。 | T-22 |
| **CTX-G-02** | 依赖未就绪 | T-23 错误映射与积分闸门未实现（0%）。 | CTX token 预算与积分预算的联动/边界未实测。 | T-23 |
| **CTX-G-03** | 上游偏差 | T-20 D-20-02 轨迹字节为 `text_chars` 近似。 | T-21 需自算精确 UTF-8 字节，与 `bytes_used` 口径不一致。 | 本规格 CTX-E-09 / CTX-Q-06 |
| **CTX-G-04** | 上游偏差 | T-20 D-20-04/05/06 反射出口/取消信号/resume 未完备。 | 消费的 `AgentTrace` 在异常路径可能形态不全，RT-12 只用成功轨迹。 | T-20 补全 |
| **CTX-G-05** | 依赖未就绪 | `sc-index`（T-16）检索片段接口若未就绪。 | RT-12 以桩片段注入，真实相关度未验证。 | T-16 |
| **CTX-G-06** | 能力缺口 | 架构 §6「低成本模型摘要」在纯函数切片内无法实现。 | 本切片只能用规则化摘要，模型摘要能力缺失。 | T-03 后续 |
| **CTX-G-07** | 口径缺口 | 真实 token 化由 T-03/T-23 决定，CTX 用字节折算近似。 | 折算常数可能与真实分词偏差，需实测校准。 | CTX-Q-03 |
| **CTX-G-08** | 夹具缺口 | RT-12 真实 80K token 语料未定，暂用构造夹具。 | 真实语料下分区占比可能与构造值偏离。 | 实现期固化夹具 |
| **CTX-G-09** | 边界缺口 | `output_reserve` 与模型 `max_tokens` 的实际映射归 T-03。 | 预留额是否触发模型截断未验证。 | T-03 |
| **CTX-G-10** | 计数已复核 | 附录 A 类型分布已按逐条清点核实：40 = 普遍 32 + 异常 5 + 状态 3 + 事件 0 + 可选 0，与 `CTX-A-01` 一致。 | 无（本文件自检通过）。 | 本轮自检 |