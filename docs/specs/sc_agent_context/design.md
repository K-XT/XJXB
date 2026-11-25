# 一、需求与存量功能关系分析

> 版本：v1.0 ｜ 2026-11-25 ｜ 特性锚点：**F9 / T-21** ｜ crate：`sc-agent`（A4）
> 需求基线：`docs/specs/sc_agent_context/spec.md`（40 `CTX-E` / 14 `CTX-A` / 16 `CTX-Q` / 10 `CTX-G`；`CTX-Q-01…16` 全部采信推荐 A，本文不重开）
> 上游契约：`docs/architecture.md` §6、`docs/development.md` §7 RT-12、`docs/specs/sc_agent/design.md` §2.3.2、`docs/specs/workspace_skeleton/spec.md` §5.2
> 隔离声明：本文只写设计，不含实现；不改 `Cargo.toml`/`Cargo.lock`/`scripts/**`/既有 `docs/**`/`crates/**`；唯一新增资产为 `src/context/**`、`tests/ctx_*.rs`、`tests/support/mod.rs`、`fixtures/replay/rt12/**` 与本文。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 只读消费运行轨迹（CTX-E-04） | `AgentTrace`（12 字段，含 `run_id`/`steps`/`state`/`termination`） | `crates/sc-agent/src/types.rs:104` | 100% |
| 工具观察来源（CTX-E-04） | `AgentStep{seq,round,call,observation}` | `crates/sc-agent/src/types.rs:102` | 100% |
| 观察状态与码投影（CTX-E-14） | `ObservationStatus{Ok,Failed,Rejected}` + `code` | `crates/sc-agent/src/types.rs:52-58` | 100% |
| 错误结构外形（CTX-E-29/E-30） | `AgentError{code,field,detail}` + `new()` | `crates/sc-agent/src/errors.rs:1-13` | 75% |
| 确定性摘要原语（CTX-E-17） | FNV-1a-64（固定 offset basis、逐字节 UTF-8、无随机种子） | `crates/sc-agent/src/types.rs:149-169` | 75% |
| 定长观察截断能力（CTX-E-13 前置） | `RuntimeConfig.max_observation_chars` + `Observation.text_chars/truncated` | `crates/sc-agent/src/types.rs:4,10,58`；`runner.rs:43-46` | 50% |
| 契约版本/夹具只读先例（CTX-A-08/E-39） | `AGENT_CONTRACT_VERSION=1`；`fixtures/replay/rt11/`（5 文件） | `crates/sc-agent/src/lib.rs:15`；`fixtures/replay/rt11/` | 50% |

判定依据：字段级逐项对照 `types.rs`；需求只用到既有字段且语义一致记 100%；需新增字段/常量/行为分支记 75%；仅有同类原语但口径不同（字符 vs 字节、定长 vs 配额）记 50%。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 精确 UTF-8 字节计量（CTX-E-09） | `trace.bytes_used = Σ observation.text_chars`（字符近似） | 输入：字符数；输出：需 UTF-8 字节和；`bytes_used` 对中文/emoji 低估 1–3 倍 | **不改 T-20**；T-21 在 `rules::bytes_of` 自算 `str::len()`，`bytes_used` 只读不参与预算（CTX-Q-06） |
| 观察正文载荷（§6.3-4「必要正文」） | `Observation.detail: Option<String>`（T-20 实现未提供独立正文字段） | 输入：`detail` 可承载正文亦承载脱敏错误文案；无 `text` 字段 | 以 `detail` 为唯一正文源（`None` 视为空），只读；`text_chars` 仅作一致性旁证，不参与计量；**不新增 T-20 字段**（D-21-02） |
| 观察摘要值（CTX-E-14 `output_digest`） | T-20 `design.md:409` 定义 `output_digest: u64`，实现 `types.rs:58` **缺失** | 输入无 digest 字段；输出要求 digest 集合压缩前后相等 | T-21 派生 `observation_digest(status,code,detail)`（FNV-1a-64）；压缩前后同源计算，集合恒等可断言（D-21-02） |
| 失败码命名空间（CTX-E-29） | `agent.*` 10 码（`errors.rs:14-25`） | 需求要求独立 `ctx.*` 6 码，不得复用 `agent.*` | 新增 `ContextError` + 6 常量于 `context/types.rs`；与 `AgentError` 同构不同型（CTX-Q-07） |
| 契约版本（CTX-A-08） | 单一 `AGENT_CONTRACT_VERSION` | 需求要求上下文契约可独立演进（比例/折算/分区集合变更即升版） | 并列新增 `CONTEXT_CONTRACT_VERSION: u32 = 1`，不改既有常量 |

### 1.1.3 需要新增的功能或接口

**（A）分区与预算**（依赖：无，纯计算）：`Partition` 五值封闭枚举；`ContextBudget`（tokens/折算）→ `max_context_bytes()` + 五配额；核心逻辑 `u64` + floor + 余数补 `tool_observation`。

**（B）装配**（依赖 A、T-20 轨迹）：`ContextInput<'a>`（轨迹+system+简报+检索+预算，全只读借用）、`ContextView`（五分区结果+固定序 `text`+用量+记录+digest）、`assemble`（唯一编排入口）。

**（C）压缩**（依赖 A、B、规则原语）：`CompressionPlan`（配额/before/目标/动作/触发标记）、`CompressAction`（4 值封闭）、`CompressRecord`（分区 before/after/action）、`plan_compression`/`compress`（可分别调用以复算与单点测试）。

**（D）错误与降级**（依赖 C）：`ContextError{code,field,detail}` + 6 码常量 + `detail` 32 字符脱敏。

**（E）确定性与夹具**（依赖 B/C）：canonical 渲染（固定序、`\n` 分隔、无 `HashMap` 迭代）+ `canonical_digest`；`fixtures/replay/rt12/` 5 文件 + `tests/support/mod.rs` 解析器。

## 1.2 存量功能详细分析

### 1.2.1 `AgentTrace` / `AgentStep` 契约

- **接口契约**：`AgentTrace` 为 `Debug/Clone/PartialEq/Eq` 的纯内存值，无 serde；`run_id` 由调用方注入并逐字回显；`steps` 只增不改，`seq` 从 1 严格递增（`runner.rs:46`），上限 12；`termination` 封闭 10 值。
- **业务规则与扩展点**：观察条目数 = `steps.len()`（CTX-E-04）；`transition_log`/`reflections` **不参与**内容生成；字段全 `pub`，T-21 只读构造 `ObservationView`，无 trait/钩子，需自校验 `seq` 连续与 `run_id` 非空。
- **约束**：T-20 不保证 `detail` 长度；成功观察可承载长正文、错误观察为短文案（≤32+`…`），T-21 必须同等按字节计量，不得假设最短。

### 1.2.2 `Observation` 投影与字节口径

- `status` 三值封闭，`code: Option<String>` 由上游透传（`parse.*`/`image.*`/`kpm.*`/`tree.*`/`tool.*`）；T-21 只做**字符串保真**，不解析码语义、不做跨域映射（CTX-E-29）。
- `text_chars: usize` 是截断后的字符计数，`truncated: bool` 标记被 T-20 截断过。T-21 的字节口径为 `detail.len()`（UTF-8 字节），与 `text_chars` 的差值即中文/emoji 的多字节部分；两者不等**不是**错误。
- `bytes_used` 为 `Σ text_chars` 的 `u32` 累加（`runner.rs:45`，报告 D-20-02）；T-21 不复用、不回写，避免与精确字节口径混用（CTX-Q-06）。

### 1.2.3 实现与设计的偏差（如实登记，本文内消解）

| # | 偏差 | 证据 | 本文处置 |
| --- | --- | --- | --- |
| D-21-01 | T-20 轨迹字节为字符近似 | `runner.rs:45`；`report.md` D-20-02 | T-21 自算字节，`bytes_used` 只读不参与（CTX-Q-06 已定） |
| D-21-02 | `Observation.output_digest` 设计有、实现无 | `design.md:409` vs `types.rs:58` | T-21 派生 digest，不改 T-20（CTX-E-14 可满足） |
| D-21-03 | 观察正文无独立字段，仅 `detail` | `types.rs:58` | `detail` 作正文源；`None`→空串（不报错） |
| D-21-04 | `AgentStep` 字段与 T-20 design 不同（实现有 `call`，无 `tool/state/rejected`） | `types.rs:102` vs `design.md:431-433` | 工具名取 `step.call.name`，不读不存在的字段 |

> 四项均**不触及** `CTX-Q` 裁决范围，无需改选；不修改 T-20 任何文件。
# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle
actor "调用方（装配点）" as Caller
component "sc-agent::context\nassemble / plan_compression / compress" as Ctx
component "T-20 轨迹（只读）\nAgentTrace" as Trace
component "检索片段\n（T-16 已排序，值类型注入）" as Retr
component "模型端口（T-03 未来）\n不直连" as Model
database "持久化（T-22/T-08）\n不交互" as Store

Caller --> Ctx : ContextInput + ContextOutcome
Trace --> Ctx : &AgentTrace（只读，每次装配）
Retr --> Ctx : &[RetrievalSnippet]（已按 relevance 降序）
Ctx --> Caller : ContextView + PartitionUsage + CompressRecord
Caller --> Model : text（经上层；本模块零调用）
Ctx ..> Store : 禁止（无写盘/无检查点）
@enduml
```

说明：本模块无网络、无线程、无时钟、无随机数；单次调用为同步 CPU 计算，并发由调用方决定。调用频率为「每回合/每次回灌一次」，输入 ≤1 MiB 时 p95 ≤5 ms（CTX-A-04）。

### 2.1.2 服务/组件总体架构

**是否新增 crate 模块**：新增 **crate 内模块** `crates/sc-agent/src/context/`，并在 `lib.rs` 增加一行 `pub mod context;`；**不新增 crate 成员**（`cargo metadata` 仍为 9 包），**不改 `Cargo.toml`/`Cargo.lock`**。选 `pub` 而非 `mod` 的原因：集成测试位于 `tests/`，必须以 `sc_agent::context::*` 访问公开契约（CTX-A-02…14 的可执行性）。

```plantuml
@startuml
package "crates/sc-agent/src" {
  [lib.rs\n+ pub mod context] as Lib
  package "context" {
    [mod.rs\n常量/重导出/Partition] as M
    [types.rs\n值类型/错误] as T
    [budget.rs\n校验/配额/折算] as B
    [assemble.rs\n装配/测量/编排] as A
    [compress.rs\n计划/执行/保底] as C
    [rules.rs\n摘要/切分/UTF-8/digest/canonical] as R
  }
  [types.rs（T-20）\nAgentTrace] as T20
}
Lib --> M
A --> B
A --> R
A --> T
C --> R
C --> T
B --> T
R --> T
A ..> T20 : 只读
C ..> T20 : 只读（经 A 传入 ObservationView）
@enduml
```

依赖为**单向**：`mod → {types,budget,rules,assemble,compress}`；`assemble → {budget,rules}`；`compress → rules`；`rules` 仅依赖 `crate::Observation`（T-20 值类型）。无环形依赖、无 `HashMap`、无外部 crate。

**模块表与预算（新增 `src` ≤400，新增 `tests` ≤350，`ctx_` ≥20）**

| 文件 | 职责 | 行上限 | 新增/改动 |
| --- | --- | --- | --- |
| `src/context/mod.rs` | `CONTEXT_CONTRACT_VERSION`、`TOKEN_BYTES`、比例常量、`Partition`（`ALL`/`as_str`/`ratio`/`index`）、重导出 | 45 | 新增 |
| `src/context/types.rs` | `ContextBudget`/`PartitionUsage`/`ContextInput`/`ContextView`/`ObservationView`/`RetrievalView`/`RetrievalSnippet`/`CompressionPlan`/`CompressAction`/`CompressRecord`/`ContextError`/`ContextOutcome` | 90 | 新增 |
| `src/context/budget.rs` | 预算校验、`max_context_bytes`、五配额（floor + 余数补 `tool_observation`） | 45 | 新增 |
| `src/context/assemble.rs` | `ContextInput` 校验、五分区装配、测量、`assemble` 编排 | 65 | 新增 |
| `src/context/compress.rs` | `plan_compression`、`compress`、差序裁剪、保底判定、记录生成 | 85 | 新增 |
| `src/context/rules.rs` | 字节计量、UTF-8 贪心截断、首句切分、规则摘要、观察 digest、JSON 配平、canonical 渲染 | 58 | 新增 |
| **小计** | | **388** | |
| `src/lib.rs` | `pub mod context;` | +1 | 改 1 行 |
| **新增 src 合计** | | **389 ≤ 400** | |
| `tests/support/mod.rs` | 夹具定位/读取、`mk_trace`、`mk_budget`、`mk_retrieval`、canonical 比对、计数探针 | 58 | 新增 |
| `tests/ctx_assemble.rs` | 4 例 | 42 | 新增 |
| `tests/ctx_budget.rs` | 4 例 | 38 | 新增 |
| `tests/ctx_compress.rs` | 12 例 | 80 | 新增 |
| `tests/ctx_guard.rs` | 10 例 | 58 | 新增 |
| `tests/ctx_rt12.rs` | 3 例 | 40 | 新增 |
| `tests/ctx_det.rs` | 4 例（含 2 个 `#[ignore]` perf） | 26 | 新增 |
| **tests 合计** | | **342 ≤ 350** | |
| `fixtures/replay/rt12/` | 5 文件只读冻结 | 不计入 | 新增 |

余量：src 11 行、tests 8 行。超预算即判 `CTX-A-13` 未过，不得删断言凑行数（CTX-E-37）；优先抽公共断言到 `tests/support/mod.rs`。

### 2.1.3 实现设计

**（a）装配与压缩总流程**

```plantuml
@startuml
start
:validate_budget(budget);
if (非法?) then (是)
  :Err(ctx.invalid_budget, field);
  stop
endif
if (steps 为空?) then (是)
  :Err(ctx.empty_trace);
  stop
endif
if (system/brief/run_id/seq 非法?) then (是)
  :Err(ctx.missing_input, field);
  stop
endif
:测量 before[5]（精确 UTF-8 字节）;
if (system > quota(system)?) then (是)
  :Err(ctx.partition_overflow, field=system);
  stop
endif
if (Σbefore[0..4] > total\n或 ∃p: before[p] > quota[p]?) then (否)
  :全部 Noop;
  :render + canonical_digest;
  :Ok(ContextView{compressed=false});
  stop
endif
:plan_compression → 差序裁剪;
if (摘要头/单条不可分项 > 目标?) then (是)
  :Err(ctx.compress_failed, field=p);
  stop
endif
if (保底和 + reserve > total?) then (是)
  :Err(ctx.total_insufficient);
  stop
endif
:records（Partition::ALL 序）;
:render + canonical_digest;
:Ok(ContextView{compressed=true});
stop
@enduml
```

**编译期约束**：`COMPRESS_ORDER = [ToolObservation, Retrieval, TaskBrief]` 为 `const` 数组，压缩循环只遍历它，因此「差序固定、system/output 永不裁」由类型而非分支保证（CTX-E-11/E-18/E-19）。

**（b）配额算法（D-21-04）**

1. `total = max_context_tokens as u64 × token_bytes as u64`（全程 `u64`，`200000×4294967295` 不溢出）。
2. `quota(p) = total × ratio(p) / 100`（整数除法即 floor）。
3. `remainder = total − Σ quota(p)`，**全部**加到 `tool_observation`；断言 `Σ quota = total`（CTX-E-07）。
4. `output_reserve` 的 `before` 恒等于 `quota`（预留不来自输入），且**不计入**触发判据与 `text`（CTX-Q-05）。
5. 默认 `max_context_tokens=80000`、`token_bytes=4` ⇒ `total=320000`；配额 `25600/25600/176000/80000/12800`，余数 0。

**（c）触发判据（D-21-05，消解「总量超限」与「分区配额」的张力）**

`compressed = (Σ before[0..4] > total) || (∃ p ∈ {task_brief, tool_observation, retrieval}: before[p] > quota[p])`。

依据：§6.2-4 要求 `after ≤ quota`（`system`/`output_reserve` 例外），故任一分区超自身配额即必须裁剪，否则不变量破裂；RT-12 期望表中 `task_brief 45000→25600`、`tool_observation 300000→176000`、`retrieval 120000→80000` 正是「逐分区裁到配额」的结果，仅按总量裁 165000 会得到 `brief=44000`，与 §7.2 期望冲突。本判据不改变 `CTX-Q` 任何裁决，只把 `CTX-E-10` 的「超限」实现为其充分条件。

**（d）差序裁剪细则**

| 序 | 分区 | 目标 | 保留（保底） | 丢弃 | 动作 |
| --- | --- | --- | --- | --- | --- |
| 1 | `tool_observation` | `quota` | 每步摘要头（`seq/tool/status/code/digest`）+ 最近 1 步完整头 | 正文尾部、结构化项整段 | `Summary`（有余量填正文）或 `DropBody`（无余量） |
| 2 | `retrieval` | `quota` | **全部** `node_id`（含 `relevance`） | 低相关正文，按 `relevance` 降序保留 | `Truncate` |
| 3 | `task_brief` | `quota` | 首句（按 `。！？!?.;\n` 切分） | 首句之后的正文尾部 | `Truncate` |
| — | `system` | `quota` | 全文 | 无 | `Noop`（超配即错误） |
| — | `output_reserve` | `quota` | 配额本身 | 不拼接 | `Noop` |

**摘要头格式（确定性、无模型，D-21-06）**：`#<seq> <tool> <status>[ <code>] <digest16>`，单行、单空格分隔、行尾无空格；`status` 小写固定；`code` 为 `None` 时整段省略；`digest16` 为 `observation_digest` 的 16 位小写十六进制。正文前缀紧随其后，以 `\n` 分隔，填充至剩余预算。

**（e）UTF-8 截断与结构化载荷**

- 截断只按 `char_indices()` 累加 `char.len_utf8()`，`≤ budget` 的最大前缀；预算小于首字符字节数时返回空串（不产生 `U+FFFD`、不切多字节序列）。
- 结构化判定：正文首个非空白字符为 `{` 或 `[` 时视为结构化；用括号深度扫描（跳过 `"` 内字符与 `\` 转义）判配平。保留时**整段**进入预算，否则整段丢弃并记录 `DropBody`，不存在半段（CTX-E-16）。

**（f）确定性（CTX-E-17、CTX-Q-15）**

- `canonical`：`run_id\nmax_context_bytes\n` + 五分区固定序 `partition|quota|before|after|ratio_bp` + `\n` + `text` + `\n` + 记录固定序 `partition|before|after|action`；无时间戳、无指针、无 `HashMap`。
- `canonical_digest = FNV-1a-64(canonical.as_bytes())`；100 次调用 `distinct=1`。
- 排序：检索用**稳定**降序（`relevance` desc，同分保持输入相对序）；观察保序（`seq` 升序）。

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 签名要点 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `CONTEXT_CONTRACT_VERSION` | `u32 = 1` | 稳定 | 比例、`TOKEN_BYTES`、分区集合、`text` 拼接序变更须升版（CTX-A-08） |
| `Partition` | 5 变体 + `ALL` | 稳定 | 增删变体即契约破坏 |
| `ContextBudget` | 2 字段 + 3 方法 | 稳定 | 调用方唯一可调旋钮（tokens/折算） |

| `ContextView` | 12 字段 | 稳定 | 输出契约；新增字段须升版 |
| `CompressionPlan` / `CompressAction` / `CompressRecord` | 见 §2.2.2 | 稳定 | 4 值封闭动作 |
| `ContextError` / `ContextOutcome` | 结构 + 6 常量 | 稳定 | `ctx.*` 封闭 |
| `assemble` / `plan_compression` / `compress` | 见 §2.2.2 | 稳定 | 纯函数、无副作用 |

接口变更策略：字段只增不删、变体只增不删（`Partition`/`CompressAction` 例外，属封闭集合，增删即升 `CONTEXT_CONTRACT_VERSION`）。

### 2.2.2 接口清单

**（1）常量与分区**

```rust
pub const CONTEXT_CONTRACT_VERSION: u32 = 1;
pub const TOKEN_BYTES: u32 = 4;
pub const RATIO: [u32; 5] = [8, 8, 55, 25, 4];

pub enum Partition { System, TaskBrief, ToolObservation, Retrieval, OutputReserve }
impl Partition {
    pub const ALL: [Partition; 5];
    pub const COMPRESS_ORDER: [Partition; 3];  // [ToolObservation, Retrieval, TaskBrief]
    pub fn as_str(self) -> &'static str;       // "system" | "task_brief" | ...
    pub fn ratio(self) -> u32;                 // 8 | 8 | 55 | 25 | 4
    pub fn index(self) -> usize;               // 0..=4，与 ALL 一致
}
```

业务说明：五分区唯一真值源；`as_str` 用于 `text` 分节与错误 `field`，禁止另写字面量（术语统一）。前置条件：无。后置条件：无。异常：无。

**（2）预算**

```rust
pub struct ContextBudget { pub max_context_tokens: u32, pub token_bytes: u32 }
impl ContextBudget {
    pub fn new(max_context_tokens: u32, token_bytes: u32) -> Self;
    pub fn validate(&self) -> Result<(), ContextError>;
    pub fn max_context_bytes(&self) -> u64;
    pub fn quotas(&self) -> Result<[u64; 5], ContextError>;
    pub fn quota(&self, p: Partition) -> Result<u64, ContextError>;
}
```

业务说明：`validate` 拒绝 `max_context_tokens` 不在 `1..=200_000`、`token_bytes == 0`；`quotas` 返回 floor 后已补余数到 `tool_observation` 的五元组。前置：无。后置：无副作用。异常映射：`ctx.invalid_budget`，`field ∈ {"max_context_tokens","token_bytes"}`。调用示例：`ContextBudget::new(80_000, 4).quotas()? == [25_600,25_600,176_000,80_000,12_800]`。

**（3）输入与片段**

```rust
pub struct RetrievalSnippet<'a> { pub node_id: &'a str, pub relevance: u32, pub text: &'a str }
pub struct ContextInput<'a> {
    pub trace: &'a AgentTrace, pub system: &'a str, pub task_brief: &'a str,
    pub retrieval: &'a [RetrievalSnippet<'a>], pub budget: ContextBudget,
}
```

业务说明：`trace` 只读借用，禁止改写；`retrieval` 由调用方按 T-16 结果映射为值类型（**不依赖 `sc-index`**，CTX-Q-08）；`relevance` 越大越相关。前置：`retrieval` 元素 `node_id` 非空。后置：无。异常：`ctx.missing_input, field="retrieval"`（`node_id` 为空）。

**（4）输出**

```rust
pub struct ObservationView { pub seq: u8, pub tool: String, pub status: ObservationStatus,
                             pub code: Option<String>, pub output_digest: u64, pub body: String }
pub struct RetrievalView { pub node_id: String, pub relevance: u32, pub body: String }
pub struct PartitionUsage { pub partition: Partition, pub quota_bytes: u64, pub before_bytes: u64,
                            pub after_bytes: u64, pub ratio_bp: u32, pub action: CompressAction }
pub struct CompressRecord { pub partition: Partition, pub before: u64, pub after: u64,
                            pub action: CompressAction }
pub struct ContextView {
    pub run_id: String, pub max_context_bytes: u64,
    pub partitions: [PartitionUsage; 5],
    pub system: String, pub task_brief: String,
    pub observations: Vec<ObservationView>, pub retrieval: Vec<RetrievalView>,
    pub output_reserve_bytes: u64, pub text: String,
    pub compressed: bool, pub records: Vec<CompressRecord>, pub canonical_digest: u64,
}
```

业务说明：`ratio_bp = after × 10_000 / total`（万分位整数，避免浮点不确定性）；`text` 仅含四个拼接分区，`output_reserve` 不出现；`observations.len() == trace.steps.len()`。前置：无。后置：纯值，无外部状态。

**（5）压缩计划与动作**

```rust
pub enum CompressAction { Noop, Truncate, Summary, DropBody }
pub struct CompressionPlan {
    pub quota: [u64; 5], pub before: [u64; 5], pub target_after: [u64; 5],
    pub actions: [CompressAction; 5], pub total_before: u64,
    pub total_target: u64, pub triggered: bool,
}
```

业务说明：`target_after` 为裁剪目标（`system`/`output_reserve` 等于 `before`）；`triggered=false` 时五个动作全 `Noop`。异常：`ctx.partition_overflow`、`ctx.compress_failed`、`ctx.total_insufficient`（见 §2.5）。

**（6）错误与结果**

```rust
pub struct ContextError { pub code: &'static str, pub field: Option<String>, pub detail: Option<String> }
impl ContextError { pub fn new(code: &'static str, field: Option<&str>, detail: Option<&str>) -> Self; }
pub const CTX_EMPTY_TRACE: &str = "ctx.empty_trace";
pub const CTX_INVALID_BUDGET: &str = "ctx.invalid_budget";
pub const CTX_PARTITION_OVERFLOW: &str = "ctx.partition_overflow";
pub const CTX_TOTAL_INSUFFICIENT: &str = "ctx.total_insufficient";
pub const CTX_COMPRESS_FAILED: &str = "ctx.compress_failed";
pub const CTX_MISSING_INPUT: &str = "ctx.missing_input";

pub enum ContextOutcome { Ok(ContextView), Err(ContextError) }
```

业务说明：`new` 内做 `detail` 脱敏（前 32 个 Unicode 标量 + `…`，结果 ≤33 字符）；`field` 取值封闭于 `Partition::as_str` 与 `{"max_context_tokens","token_bytes","run_id","steps"}`。前置：`code` 必须为上述 6 常量之一（其余值属实现缺陷）。异常：不 panic、不 `unwrap`（workspace `unwrap_used = "deny"`）。

**（7）入口函数**

```rust
pub fn assemble(input: &ContextInput<'_>) -> ContextOutcome;
pub fn plan_compression(input: &ContextInput<'_>) -> Result<CompressionPlan, ContextError>;
pub fn compress(input: &ContextInput<'_>, plan: &CompressionPlan) -> Result<ContextView, ContextError>;
```

业务说明：`assemble` 为唯一编排（校验 → 测量 → 计划 → 压缩 → 渲染），未超限时不产生 `records`；`plan_compression` 只读、不渲染，供复算与单点断言；`compress` 依计划执行并渲染，不重新判定触发。前置：`plan` 由同一 `input` 生成（`quota/before` 必须一致，否则属误用）。后置：同输入逐字节相同输出。异常：见 §2.5。

调用示例：`let out = assemble(&ContextInput{ trace: &trace, system: SYS, task_brief: BRIEF, retrieval: &snips, budget: ContextBudget::new(80_000, 4) });`

## 2.3 数据模型

### 2.3.1 设计目标

1. 支持 1 次运行的 1 次装配，输入 ≤1 MiB、步 ≤12、片段 ≤100（§6.2/§7.2 上限）。
2. 兼容存量：只读借用 `AgentTrace`，**不复制、不克隆轨迹**（内存 ≤ 输入 × 2 + 64 KiB）；不新增 T-20 字段。
3. 不持久化：全部为栈/堆值，返回即移交；压缩结果**不进** T-22 检查点（CTX-Q-09）；术语逐词沿用 `spec.md` §2。

### 2.3.2 模型实现

```plantuml
@startuml
class ContextBudget { max_context_tokens : u32
  token_bytes : u32
  max_context_bytes() : u64
  quotas() : Result<[u64;5], ContextError> }
class Partition <<enum>> { System
  TaskBrief
  ToolObservation
  Retrieval
  OutputReserve }
class PartitionUsage { partition : Partition
  quota_bytes : u64
  before_bytes : u64
  after_bytes : u64
  ratio_bp : u32
  action : CompressAction }
class ContextView { run_id : String
  max_context_bytes : u64
  system : String
  task_brief : String
  output_reserve_bytes : u64
  text : String
  compressed : bool
  canonical_digest : u64 }
class ObservationView { seq : u8
  tool : String
  status : ObservationStatus
  code : Option<String>
  output_digest : u64
  body : String }
class RetrievalView { node_id : String
  relevance : u32
  body : String }
class CompressionPlan { quota : [u64;5]
  before : [u64;5]
  target_after : [u64;5]
  actions : [CompressAction;5]
  triggered : bool }
class CompressRecord { partition : Partition
  before : u64
  after : u64
  action : CompressAction }
class ContextError { code : &'static str
  field : Option<String>
  detail : Option<String> }

ContextView "1" *-- "5" PartitionUsage : partitions
ContextView "1" *-- "0..12" ObservationView : observations
ContextView "1" *-- "0..100" RetrievalView : retrieval
ContextView "1" *-- "0..5" CompressRecord : records
CompressionPlan "1" *-- "5" CompressAction : actions
PartitionUsage "1" o-- "1" Partition : partition
CompressRecord "1" o-- "1" Partition : partition
ContextBudget ..> Partition : quotas_by
@enduml
```

**创建与销毁**：`ContextView` 由 `assemble`/`compress` 一次性构造并移交，无 `Drop` 副作用、无缓存；`CompressionPlan` 为中间值，随调用结束回收。**持久化策略**：无（不写文件/`redb`/云表，不建检查点）。**多重性**：分区恒 5；观察 = 步数（0 步已在入口拒绝，故实为 1..=12）；检索 0..=100；记录 0..=5（仅被处理分区各 1 条）。

## 2.4 RT-12 回放设计

### 2.4.1 输入与预算

`max_context_tokens=80000`、`token_bytes=4` ⇒ `total=320000`；配额 `system 25600 / task_brief 25600 / tool_observation 176000 / retrieval 80000 / output_reserve 12800`（余数 0）。输入轨迹 12 步（`AgentTrace` 语义脚本），观察正文从 `context-80k.txt` 切片取用。

### 2.4.2 回放夹具（`fixtures/replay/rt12/`，5 文件，只读冻结，CTX-Q-16）

| 文件 | 内容 | 字节口径 |
| --- | --- | --- |
| `system-rt12.txt` | system 原文，含中文与 emoji | 20000（精确） |
| `brief-rt12.txt` | 任务简报，首句 + 长正文，末尾 ASCII 填充段 | 45000（精确） |
| `context-80k.txt` | 12 段观察正文池（含中文/emoji/结构化 JSON 块），供 `trace-rt12.plan` 按 `slice=start..len` 引用 | ≥300000 |
| `retrieval-rt12.txt` | 50 行 `node_id\trelevance\ttext`，`relevance` 递减且含同分对 | ≥120000 |
| `trace-rt12.plan` | 行式 DSL：`step <seq> <round> <tool> <status> <code|-> slice=<start>..<len>` ×12 | 12 行 |

**只读约束**：测试仅 `read_to_string`；不生成/改写/删除；运行后 `git status --short fixtures/` 为空（CTX-E-39）。**不触碰 `fixtures/replay/rt11/`**。

### 2.4.3 期望各分区字节与占比（`ctx_rt12`）

| 分区 | 配额 | before | after | after 占比 | 动作 |
| --- | --- | --- | --- | --- | --- |
| system | 25600 | 20000 | 20000 | 6.25% | `Noop` |
| task_brief | 25600 | 45000 | 25600 | 8.00% | `Truncate` |
| tool_observation | 176000 | 300000 | 176000 | 55.00% | `Summary` |
| retrieval | 80000 | 120000 | 80000 | 25.00% | `Truncate` |
| output_reserve | 12800 | 12800 | 12800 | 4.00% | `Noop` |
| **合计** | **320000** | **485000** | **314400** | **98.25%** | — |

精确命中说明：`brief`、观察正文、检索正文的夹具尾段为 ASCII 填充（单字节、4 字节对齐），使「贪心填满 ≤ 配额」的结果恰好等于 `25600/176000/80000`；若夹具改写导致 1–3 字节缺口，断言按 `after ∈ [quota−3, quota]` 判，但 `expected` 探针必须打印实测值（不修饰）。

### 2.4.4 断言映射

| # | 断言 | 期望 | 证据用例 |
| --- | --- | --- | --- |
| 1 | 触发压缩 | `total_before=485000 > 320000`；`compressed=true` | `ctx_rt12` |
| 2 | 总量不超预算 | `Σafter[0..4]=301600 + 12800 = 314400 ≤ 320000` | `ctx_rt12` |
| 3 | system 未裁 | `system.before==after==20000` | `ctx_rt12` |
| 4 | 分区不超配 | 逐区 `after ≤ quota` | `ctx_rt12` |
| 5 | 关键状态守恒 | 12 步 `status/code/output_digest` 集合不变 | `ctx_rt12` |
| 6 | 检索 id 守恒 | 50 个 `node_id` 压缩前后相等且保序 | `ctx_rt12` |
| 7 | JSON 完整 | 保留的结构化项 `json_balanced=true` | `ctx_rt12` |
| 8 | 确定性 | 100 次 `distinct_digests=1` | `ctx_rt12_determinism_100` |
| 9 | UTF-8 合法 | 各分区文本 `from_utf8` 通过、无 `U+FFFD` | `ctx_rt12_utf8_boundary` |

## 2.5 错误与降级

### 2.5.1 码表与判定顺序（唯一优先级，自上而下）

| 序 | 码 | 触发条件 | `field` | 返回 |
| --- | --- | --- | --- | --- |
| 1 | `ctx.invalid_budget` | `tokens` 不在 `1..=200000`；`token_bytes=0`；`RATIO` 自检不通过（合计≠100 或逐项不符；`mod.rs` 以 `const` 断言捕获，运行时为防御分支） | `max_context_tokens` / `token_bytes` / `ratio` | `Err`，无半成品 |
| 2 | `ctx.empty_trace` | `trace.steps.is_empty()` | `steps` | `Err` |
| 3 | `ctx.missing_input` | `system` 空/全空白；`task_brief` 空；`run_id` 空；`seq` 非 `1..=n` 严格递增；`node_id` 空 | `system` / `task_brief` / `run_id` / `steps` / `retrieval` | `Err` |
| 4 | `ctx.partition_overflow` | `before[system] > quota[system]`（不可压缩分区超自身配额） | `system` | `Err` |
| 5 | `ctx.compress_failed` | 摘要头合计 > `quota(tool_observation)`；或首句 > `quota(task_brief)`；或单条不可分结构化项 > 目标而无法整段丢弃 | 对应分区名 | `Err` |
| 6 | `ctx.total_insufficient` | 各分区压至保底后 `Σafter[0..4] + quota(output_reserve) > total` | `output_reserve` | `Err` |

顺序依据：预算/轨迹/输入为**前置校验**（不装配）；分区越界先于压缩（`system` 不可裁，越界即无解）；分区内不可收敛（5）先于全局装不下（6），否则会把「单条超长」误报为「总额不足」。

### 2.5.2 降级矩阵

| 场景 | 处置 | 是否返回 `ContextView` |
| --- | --- | --- |
| 空轨迹 | `Err(ctx.empty_trace)` | 否 |
| 预算非法（tokens/折算/比例） | `Err(ctx.invalid_budget, field)`，**不夹紧** | 否 |
| `system` 超 8% | `Err(ctx.partition_overflow, field="system")` | 否 |
| 单条摘要头/首句超配额 | `Err(ctx.compress_failed, field=p)` | 否 |
| 保底和 + 预留 > 总额 | `Err(ctx.total_insufficient)` | 否 |
| 必填输入缺失/结构非法 | `Err(ctx.missing_input, field)` | 否 |
| 未超限 | `Ok(compressed=false, records=[])` | 是 |
| 超限且可收敛 | `Ok(compressed=true)`，逐区 `after ≤ quota` | 是 |

`detail` 一律 ≤33 字符并以 `…` 结尾；不得回显正文（CTX-E-30）。

## 2.6 测试设计

### 2.6.1 文件与用例分布（37 例；`ctx_` ≥20 达标）

> 口径说明：`spec.md` §7.1 的验收命令按**具名过滤**执行，故 35 个具名断言各自落地为独立 `#[test]`（不并名、不改名，避免命令 0 命中）；3 例 RT-12 + 2 例 `#[ignore]` perf。总数 37 ≥ 20 下限，不新增断言、不重复计数。

| 文件 | 用例（`ctx_` 前缀） | 例数 | 行上限 |
| --- | --- | --- | --- |
| `tests/ctx_assemble.rs` | `ctx_five_partitions`、`ctx_partition_order`、`ctx_consume_trace`、`ctx_assemble_pure` | 4 | 42 |
| `tests/ctx_budget.rs` | `ctx_ratio_constants`、`ctx_quota_formula`、`ctx_token_bytes`、`ctx_usage_bytes` | 4 | 38 |
| `tests/ctx_compress.rs` | `ctx_trigger`、`ctx_summary_rule`、`ctx_keep_state`、`ctx_retrieval_cut`、`ctx_no_json_truncate`、`ctx_overflow_order`、`ctx_floor_system`、`ctx_floor_output`、`ctx_floor_observation`、`ctx_floor_brief`、`ctx_floor_retrieval_id`、`ctx_compress_records` | 12 | 80 |
| `tests/ctx_guard.rs` | `ctx_empty_trace`、`ctx_invalid_budget`、`ctx_partition_overflow`、`ctx_total_insufficient`、`ctx_compress_failed`、`ctx_error_namespace`、`ctx_detail_redact`、`ctx_no_state_machine`、`ctx_no_checkpoint`、`ctx_no_accounting` | 10 | 58 |
| `tests/ctx_rt12.rs` | `ctx_rt12`、`ctx_rt12_determinism_100`、`ctx_rt12_utf8_boundary` | 3 | 40 |
| `tests/ctx_det.rs` | `ctx_determinism_100`、`ctx_utf8_boundary`、`ctx_perf_assemble`（ignored）、`ctx_perf_memory`（ignored） | 4 | 26 |
| **合计** | | **37** | **342** |

映射：`CTX-A-02`(4) / `A-03`(4) / `A-04`(5+2 perf) / `A-05`(7) / `A-06`(7) / `A-07`(3) / `A-09`(1) / `A-10`(2) / `A-11`(2)；`A-01/A-08/A-12/A-13/A-14` 为文档与脚本判据，不计入 `ctx_`。

### 2.6.2 support 复用（`tests/support/mod.rs`，58 行，不计用例）

- `fixture(name) -> PathBuf`：`CARGO_MANIFEST_DIR/../..` 定位，仅读。
- `mk_budget()`、`mk_trace(steps)`、`mk_retrieval(n)`：单点构造，避免 37 例各写一份（防 Mock/夹具漂移）。
- `canonical_digest(view) -> u64`、`assert_utf8(&str)`、`assert_ids(&[RetrievalView], &[&str])`：共享断言原语。
- `count` 探针（`input_mutation`/`model_calls`/`port_calls`，以 `Cell` 计数，仅测试侧）与 `mod support;` 引入方式；`support/mod.rs` 置于子目录，不被当独立测试 crate，`#![allow(dead_code)]` 单点声明。

### 2.6.3 隔离与无副作用

- 全部函数 `ctx_` 前缀；不复用 `ag_`/`tl_`/`kpm_`/`tr_`/`idx_`/`si_`（CTX-E-36）。
- 无 `TcpStream`/HTTP/模型客户端/`tempfile`/`sleep`/`std::fs` 写；夹具只读（CTX-E-32/E-39）；调用前后 `trace`/`system`/`retrieval` 的 canonical 串相等（CTX-E-01）。

## 2.7 门禁与回滚

### 2.7.1 门禁清单

| 项 | 命令 | 期望 |
| --- | --- | --- |
| 单测 | `cargo test -p sc-agent` | 37 例新增全绿；`--list \| grep -c '^ctx_'` ≥20 |
| 行数 | `wc -l crates/sc-agent/src/context/*.rs`；`wc -l crates/sc-agent/tests/{ctx_*.rs,support/mod.rs}` | src ≤400（规划 389）；tests ≤350（规划 342） |
| 借用 | `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0（`unwrap_used=deny`，源码零 `unwrap`/`expect`） |
| 格式 | `cargo fmt -p sc-agent -- --check` | 0 |
| 依赖 | `cargo tree -p sc-agent`；`python3 -B scripts/verify_deps.py` | 仅 `sc-core`/`sc-tools`；`unlisted=0 stale=0`；外部包 0 |
| 零网络/零写盘 | `grep -rnE "reqwest\|hyper\|http://\|https://\|std::fs::write\|File::create\|redb" crates/sc-agent/src/context` | 0 |
| 夹具冻结 | `git status --short fixtures/` | 仅 `?? fixtures/replay/rt12/`（新增目录），`rt11` 无变更 |
| 卫生 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8` 不变（`sc-agent` 已在骨架期之外） |

### 2.7.2 零改清单

`Cargo.toml`（workspace 与 `crates/sc-agent/Cargo.toml`）、`Cargo.lock`、`scripts/**`、`docs/*.md`、`docs/specs/**`（除本文件）、`crates/sc-agent/src/{types,errors,state,plan,runner}.rs`、`crates/sc-agent/tests/ag_*.rs`、`fixtures/replay/rt11/**`、其他 crate。

**唯一改动既有文件**：`crates/sc-agent/src/lib.rs` 增加 `pub mod context;`（1 行）。
**唯一新增资产**：`src/context/*.rs`（6）、`tests/{support/mod.rs, ctx_*.rs}`（7）、`fixtures/replay/rt12/**`（5）、本文件。

### 2.7.3 回滚（4 步，全可逆）

1. 删除 `crates/sc-agent/src/context/`，`git restore crates/sc-agent/src/lib.rs`；
2. 删除 `crates/sc-agent/tests/{ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs` 与 `tests/support/`；
3. 删除 `fixtures/replay/rt12/`；
4. `Cargo.toml`/`Cargo.lock`/`scripts/**` 无需回滚（从未改动）。

## 2.8 风险与需确认项

| # | 风险 | 触发条件 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **字节精度漂移** | 用 `chars().count()`、`text_chars` 或 `format!` 估算替代 `len()` | `usage`/`before/after` 偏小，`after ≤ quota` 假通过，RT-12 字节断言失败 | 单点 `rules::bytes_of(&str) -> u64 = s.len() as u64`；`ctx_usage_bytes` 用中文/emoji 逐项核对；`ctx_rt12` 打印实测 |
| R-2 | **配额余数错配** | 余数丢弃或平均分配，`Σquota ≠ total` | `ctx_quota_formula` 失败；总量恒差 0–4 字节 | 余数**全部**加 `tool_observation`；对 `total=101/320000/800000` 三组断言 |
| R-3 | **UTF-8 截断非法** | 用 `truncate(byte)`、`&s[..n]` 按字节切 | 产生非法 UTF-8/`U+FFFD`，模型输入损坏 | 只按 `char_indices` 累加 `len_utf8()`；`ctx_utf8_boundary` 覆盖 1/2/3/4 字节字符 × 多预算 |
| R-4 | **摘要丢状态** | 摘要只留正文前缀，丢 `code`/`digest`；或 `DropBody` 连头一起丢 | `key_state_lost>0`，模型无法判断失败原因 | 摘要头为**结构体字段渲染**而非字符串切片；`ctx_keep_state` 比对三字段集合；`ctx_floor_observation` 断言最近 1 步 |
| R-5 | **T-20 轨迹变更** | T-20 后续补 `output_digest`/`text` 或改 `AgentStep` 字段 | 派生 digest 与原生字段并存，口径分叉；编译失败 | 只经 `Observation.status/code/detail` 与 `step.call.name` 取数；T-20 改字段时按 `CONTEXT_CONTRACT_VERSION` 升版并复跑 `ctx_rt12` |
| R-6 | **预算超额** | 类型膨胀、canonical 渲染写长、断言分散 | `CTX-A-13` 否决（整体未过） | 逐文件行上限 + `#[rustfmt::skip]` 密集结构体；超限先抽 support/合并构造，**不删断言** |
| R-7 | **触发判据歧义回归** | 只判总量超限，忽略「单分区超配额」 | RT-12 的 `task_brief` 得 44000 而非 25600，§7.2 期望全错 | 触发判据含 `∃p: before[p] > quota[p]`（D-21-05）；`ctx_trigger` 双分支（总量超/单区超/都不超） |
| R-8 | **结构化项截半** | 摘要用字节预算直接切 JSON 文本 | 模型幻觉补全，`json_parse_ok=false` | 首字符 `{`/`[` 判结构化 → 整段保留或整段丢弃；`ctx_no_json_truncate` 用配平扫描断言 |
| R-9 | **确定性被容器序破坏** | `HashMap`/`HashSet` 参与渲染或排序；浮点 `ratio` | 100 次多个 digest；占比断言抖动 | 全 `Vec`/数组保序；`ratio_bp` 用整数万分位；`ctx_determinism_100` + `ctx_rt12_determinism_100` |
| R-10 | **夹具与实现漂移** | 夹具被改写、切片越界、ASCII 填充段不足 | `after` 偏离配额 1–3 字节，断言红 | 夹具只读冻结 + `expected` 探针打印实测；切片越界由 support 校验并 panic 定位（测试侧） |
| R-11 | **`detail` 承载正文被误当错误文案脱敏** | 对 `Observation.detail` 套用 32 字符截断 | 工具观察只剩 32 字符，RT-12 无法构造 300K 字节 | 脱敏只作用于 `ContextError.detail`（**输出**），输入 `Observation.detail` 原样计量（§1.2.2） |
| R-12 | **零写盘被测试破坏** | 测试为比对写临时文件/生成夹具 | `git status` 出现新增，CTX-E-05/E-39 失败 | 测试只用 `read_to_string`；canonical 比对在内存 `String` 上做 |

**需确认项：0**。`CTX-Q-01…16` 全部已按推荐 A 采信；本文新增的 `D-21-01…06` 均为存量偏差的**设计内消解**（不改 T-20、不改依赖、不改夹具），无需新裁决；未修改任何其他文档。