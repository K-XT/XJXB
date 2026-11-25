# T-21 任务清单（sc-agent 上下文五分区预算与压缩：跑通 RT-12）

> 输入：`docs/specs/sc_agent_context/spec.md`（449 行；40 `CTX-E` / 14 `CTX-A` / 16 `CTX-Q` 全采信推荐 A / 10 `CTX-G`）、`docs/specs/sc_agent_context/design.md`（590 行；`src 389≤400`、`tests 342≤350`、37 个 `ctx_`、6 个 `context/**` 模块、RT-12 5 夹具）。
> 只读上游：`docs/specs/sc_agent/tasks.md`（任务卡模式）、`crates/sc-agent/src/{lib.rs 15,types.rs 170}`、`docs/todo.md:81`（T-21 未开始 0%）、`docs/development.md:181`（RT-12）、`docs/specs/workspace_skeleton/spec.md` §5.2-3/5（`sc-agent → sc-core / sc-tools`，禁 `sc-store`）。
> 本文只做**任务规划**：不写 `.rs`、不改 `spec.md`/`design.md`、不改任何既有文档与既有 crate。
> 规模：**组 0 前置 + 组 1–5 共 16 步 / ≤250 行**；`src 389≤400`、`tests 342≤350`、`ctx_ 37（≥20）`、`lib.rs 15+1=16`。

## 0. 执行口径

### 0.A 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-agent/src/context/{mod,types,budget,assemble,compress,rules}.rs` | 恰 6 文件，行数见各卡；不建 `src/mod.rs` |
| 允许单点改 | `crates/sc-agent/src/lib.rs` | 净 +**1** 行（`pub mod context;`），终值 **16** |
| 允许新增 | `crates/sc-agent/tests/{support/mod.rs,ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs` | 7 文件，全部 `ctx_` 前缀 |
| 允许新增 | `fixtures/replay/rt12/` **5 文件** | 人工一次性冻结，只读；`rt11/**` 零改 |
| 允许新增 | `docs/specs/sc_agent_context/{tasks.md,report.md}` | 本文 + 组 5 报告 |
| 允许回填 | `docs/todo.md` **第 81 行** | 仅状态与进度列 |
| 禁止 | `Cargo.toml`（根与 `crates/sc-agent`）、`Cargo.lock` | 零 diff；内部 2 条边、外部 0、无 `[dev-dependencies]` |
| 禁止 | `scripts/**`（含 `check_repo_hygiene.py`/`verify_deps.py`/`scverify/contracts.py`） | 零 diff；`sc-agent` 已在白名单（第 17 行），无需改 |
| 禁止 | `crates/sc-agent/src/{types,errors,state,plan,runner}.rs`、`tests/ag_*.rs`、其它 crate、`fixtures/**`（除 `rt12/`） | T-20 产物零改 |
| 禁止引入 | `serde`/`serde_json`/`reqwest`/`tempfile`/`rand`/`ulid`/`tracing`/`anyhow`/`thiserror` | 摘要/digest 用 FNV-1a-64 自实现 |

### 0.B 预算（硬）

- **`src 389 ≤ 400`**：`mod 45 + types 90 + budget 45 + assemble 65 + compress 85 + rules 58 = 388`，加 `lib.rs` +1 = **389**。
- **`tests 342 ≤ 350`**：`support 58 + ctx_assemble 42 + ctx_budget 38 + ctx_compress 80 + ctx_guard 58 + ctx_rt12 40 + ctx_det 26 = 342`。
- **用例 37**：assemble 4 / budget 4 / compress 12 / guard 10 / rt12 3 / det 4（含 2 个 `#[ignore]` perf）；非 ignore **35 ≥ 20**；`ctx_` 恰 **37**，`ag_`/`tl_`/`kpm_`/`tr_`/`idx_`/`si_` 计数 0。
- **纪律**：超限只允许**同文件压缩**（合并同构分支、密集结构体 `#[rustfmt::skip]`、抽公共断言到 `support`），**不得删断言、不得改上限、不得把业务塞进 `lib.rs`**；仍超限即 `CTX-A-13` 未通过并如实登记。

### 0.C 固化口径（唯一表，实现期不得另立）

| 项 | 口径 |
| --- | --- |
| 分区 | 五值封闭 `System/TaskBrief/ToolObservation/Retrieval/OutputReserve`；`ALL` 按此序；`COMPRESS_ORDER = [ToolObservation, Retrieval, TaskBrief]` 为 `const` |
| 比例 | `RATIO = [8,8,55,25,4]`（合计 100）；`TOKEN_BYTES=4`；`CONTEXT_CONTRACT_VERSION=1` |
| 配额 | `total = tokens × token_bytes`（`u64`）；`quota(p)=total×ratio/100`（floor）；余数**全部**补 `tool_observation`；`Σquota=total` |
| 触发 | `compressed = Σ before[0..4] > total \|\| ∃p{task_brief,tool_observation,retrieval}: before[p] > quota[p]` |
| 字节 | 唯一口径 `str::len()`（UTF-8 字节）；不用 `text_chars`、不读 `bytes_used`、不写回 T-20 |
| 正文源 | `Observation.detail`（`None`→空串）；脱敏只作用于 `ContextError.detail`（≤32 码位 + `…`） |
| 摘要头 | `#<seq> <tool> <status>[ <code>] <digest16>`，单行单空格；状态取 `step.call.name` + `observation.status/code` |
| 错误 | `ctx.*` 恰 **6** 码；判定序 `invalid_budget → empty_trace → missing_input → partition_overflow → compress_failed → total_insufficient`；不 `panic`/`unwrap` |
| 确定性 | 全 `Vec`/数组保序、整数万分位 `ratio_bp`、canonical 固定序、FNV-1a-64；禁 `HashMap` 迭代/时钟/随机 |
| 零副作用 | 零网络、零模型、零写盘、零检查点、零端口调用；测试只 `std::fs::read_to_string` 读夹具 |

### 0.D 组链与门

1. 组链固定 0 → 1 → 2 → 3 → 4 → 5，不跳组、不并行改写同一文件。
2. 组 1–3 **每步** `cargo check -p sc-agent --all-targets` 退出 0 为门；组 1.1 起 `lib.rs` 临时 `mod context;` 使新模块真实参与编译（组 3.1 升 `pub`，净 +1 行），**不得用 `#[allow(dead_code)]` 掩盖**。
3. 组 1–4 允许新增 `fixtures/replay/rt12/` 5 文件（只读资产，不计 `src`/`tests`）；运行前后 `git status --short fixtures/` 只允许该目录新增。
4. 任一预算/门禁未过即整体未过，**不得删断言凑行数**（`CTX-E-37`）。

## 1. 组 0 · 前置只读（1 步）

组判据：基线输出与卡内一致并记入执行记录；**0 行改动**。

### 0.1 基线只读核对（0 行改动）

- **文件**：只读 `docs/specs/sc_agent_context/{spec,design}.md`、`crates/sc-agent/src/{lib.rs,types.rs}`、`crates/sc-agent/Cargo.toml`、`scripts/{check_repo_hygiene.py,verify_deps.py}`、`fixtures/replay/`、`docs/{todo.md,development.md}`。
- **职责**：锁定 HEAD、`lib.rs=15`/`types.rs=170`、`src/context` 不存在、`tests/` 7 文件（含 `ag_smoke`）、`fixtures/replay/rt12` 缺失、`sc-agent` 已在 hygiene 白名单、依赖 2 条 0 外部、40 `CTX-E`、`todo.md:81`、RT-12 口径。
- **关键签名**：无（本步不写代码）。
- **行数上限**：0 行。
- **验证命令**：`git log --oneline -1`；`git status --short`；`wc -l crates/sc-agent/src/{lib.rs,types.rs}`；`ls crates/sc-agent/src/context 2>/dev/null || echo absent`；`ls crates/sc-agent/tests`；`ls fixtures/replay 2>/dev/null || echo absent`；`sed -n '17p' scripts/check_repo_hygiene.py`；`python3 -B scripts/check_repo_hygiene.py | tail -2`；`python3 -B scripts/verify_deps.py | tail -3`；`grep -cE '^\| CTX-E-' docs/specs/sc_agent_context/spec.md`；`sed -n '81p' docs/todo.md`；`sed -n '181p' docs/development.md`。
- **判据**：HEAD `63eba39`（或用户确认的等价基线）；`lib.rs=15`、`types.rs=170`；`src/context` 不存在；`tests/` 7 文件；`fixtures/replay/rt12` 不存在；第 17 行字面量含 `"sc-agent"`；hygiene `passed=8 failed=0`；`verify_deps passed=9 unlisted=0 stale=0`；`CTX-E=40`；第 81 行为 T-21「未开始 0%」；第 181 行为 RT-12（触发压缩 + JSON 可解析 + system 未裁）。

## 2. 组 1 · 类型 / 规则 / 预算（3 步）

依赖组 0；预算 `mod 45 + types 90 + rules 58 + budget 45 = 238`；组判据：三步各 `cargo check` 退出 0，`src` 累计 ≤238。

### 1.1 `src/context/mod.rs` + `src/context/types.rs`（临时接线）

- **文件**：`crates/sc-agent/src/context/mod.rs`（新增）、`src/context/types.rs`（新增）、`src/lib.rs`（追加临时 `mod context;`）。
- **职责**：`mod.rs` 置常量与 `Partition`（五变体 + `ALL`/`COMPRESS_ORDER`/`as_str`/`ratio`/`index`）+ 全量 `pub use`；`types.rs` 置值类型（见签名）；`lib.rs` 临时 `mod context;`（组 3.1 升 `pub`）。
- **关键签名**：`pub const CONTEXT_CONTRACT_VERSION: u32 = 1;`、`pub const TOKEN_BYTES: u32 = 4;`、`pub const RATIO: [u32; 5] = [8,8,55,25,4];`；`pub enum Partition { System, TaskBrief, ToolObservation, Retrieval, OutputReserve }` + `impl Partition { pub const ALL: [Partition; 5]; pub const COMPRESS_ORDER: [Partition; 3]; pub fn as_str(self) -> &'static str; pub fn ratio(self) -> u32; pub fn index(self) -> usize }`；`pub struct ContextBudget { pub max_context_tokens: u32, pub token_bytes: u32 }`；`pub struct RetrievalSnippet<'a> { pub node_id: &'a str, pub relevance: u32, pub text: &'a str }`；`pub struct ContextInput<'a> { pub trace: &'a AgentTrace, pub system: &'a str, pub task_brief: &'a str, pub retrieval: &'a [RetrievalSnippet<'a>], pub budget: ContextBudget }`；`pub struct ObservationView { pub seq: u8, pub tool: String, pub status: ObservationStatus, pub code: Option<String>, pub output_digest: u64, pub body: String }`；`pub struct RetrievalView { pub node_id: String, pub relevance: u32, pub body: String }`；`pub struct PartitionUsage { pub partition: Partition, pub quota_bytes: u64, pub before_bytes: u64, pub after_bytes: u64, pub ratio_bp: u32, pub action: CompressAction }`；`pub struct ContextView { pub run_id: String, pub max_context_bytes: u64, pub partitions: [PartitionUsage; 5], pub system: String, pub task_brief: String, pub observations: Vec<ObservationView>, pub retrieval: Vec<RetrievalView>, pub output_reserve_bytes: u64, pub text: String, pub compressed: bool, pub records: Vec<CompressRecord>, pub canonical_digest: u64 }`；`pub enum CompressAction { Noop, Truncate, Summary, DropBody }`；`pub struct CompressionPlan { pub quota: [u64; 5], pub before: [u64; 5], pub target_after: [u64; 5], pub actions: [CompressAction; 5], pub total_before: u64, pub total_target: u64, pub triggered: bool }`；`pub struct CompressRecord { pub partition: Partition, pub before: u64, pub after: u64, pub action: CompressAction }`；`pub struct ContextError { pub code: &'static str, pub field: Option<String>, pub detail: Option<String> }` + `pub fn new(code: &'static str, field: Option<&str>, detail: Option<&str>) -> Self`；6 个 `CTX_*` 码常量；`pub enum ContextOutcome { Ok(ContextView), Err(ContextError) }`。
- **行数上限**：`mod ≤45`、`types ≤90`、`lib.rs` +1（本步 ≤16）。
- **验证命令**：`wc -l crates/sc-agent/src/context/{mod,types}.rs crates/sc-agent/src/lib.rs`；`grep -c 'pub const CTX_' crates/sc-agent/src/context/types.rs`；`grep -n 'COMPRESS_ORDER\|pub fn as_str\|pub fn ratio\|pub fn index' crates/sc-agent/src/context/mod.rs`；`grep -rnE 'serde|HashMap|Instant|SystemTime|rand' crates/sc-agent/src/context`；`cargo check -p sc-agent --all-targets`。
- **判据**：`mod ≤45`、`types ≤90`；`Partition` 恰 **5** 变体、`COMPRESS_ORDER` 恰 3 项且为 `[ToolObservation,Retrieval,TaskBrief]`；`ctx.*` 常量恰 **6**；`ContextView` 12 字段；无 serde/HashMap/时钟/随机；`lib.rs=16` 且仅 `pub mod context;` 1 行新增；check 退出 0（允许 `dead_code`）。

### 1.2 `src/context/rules.rs`（原语单点）

- **文件**：`crates/sc-agent/src/context/rules.rs`（新增）。
- **职责**：字节计量、UTF-8 贪心截断、首句切分、规则摘要头、观察 digest、结构化判定与 JSON 配平、canonical 渲染与 digest；全部纯函数、无 IO。
- **关键签名**：`pub fn bytes_of(s: &str) -> u64`（`s.len() as u64`，唯一字节口径）；`pub fn truncate_utf8(s: &str, budget: u64) -> &str`（`char_indices` 累加 `len_utf8`，超首字符字节返回 `""`）；`pub fn first_sentence(s: &str) -> &str`（按 `。！？!?.;\n` 切分）；`pub fn observation_digest(status: ObservationStatus, code: Option<&str>, detail: Option<&str>) -> u64`；`pub fn summary_head(seq: u8, tool: &str, status: ObservationStatus, code: Option<&str>, digest: u64) -> String`；`pub fn is_structured(s: &str) -> bool`；`pub fn json_balanced(s: &str) -> bool`（括号深度，跳过串内与转义）；`pub fn render_canonical(view: &ContextView) -> String`；`pub fn canonical_digest(view: &ContextView) -> u64`。
- **行数上限**：`≤58`（累计 ≤193）。
- **验证命令**：`wc -l crates/sc-agent/src/context/rules.rs`；`grep -n 'pub fn bytes_of\|pub fn truncate_utf8\|pub fn first_sentence\|pub fn observation_digest\|pub fn summary_head\|pub fn is_structured\|pub fn json_balanced\|pub fn render_canonical\|pub fn canonical_digest' crates/sc-agent/src/context/rules.rs`；`grep -nE '0xcbf29ce484222325|0x100000001b3' crates/sc-agent/src/context/rules.rs`；`grep -rnE 'chars\(\)\.count\(\)|from_utf8_lossy|\[\.\.' crates/sc-agent/src/context/rules.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤58；`bytes_of` 唯一实现为 `len()`（`chars().count()` 与 `from_utf8_lossy` 命中 0）；FNV-1a-64 常量各 1 处；`truncate_utf8` 不产生 `U+FFFD`（按 `len_utf8` 累加，无字节切片）；canonical 无时间戳/指针/`HashMap`；check 退出 0。

### 1.3 `src/context/budget.rs`（校验 / 配额 / 折算）

- **文件**：`crates/sc-agent/src/context/budget.rs`（新增）。
- **职责**：`ContextBudget` 的 `impl`：合法性校验、`max_context_bytes`、五配额（floor + 余数补 `tool_observation`）、`RATIO` 自检；全程 `u64`。
- **关键签名**：`pub fn new(max_context_tokens: u32, token_bytes: u32) -> Self`；`pub fn validate(&self) -> Result<(), ContextError>`；`pub fn max_context_bytes(&self) -> u64`；`pub fn quotas(&self) -> Result<[u64; 5], ContextError>`；`pub fn quota(&self, p: Partition) -> Result<u64, ContextError>`；`pub fn ratio_sum_ok() -> bool`。
- **行数上限**：`≤45`（累计 ≤238）。
- **验证命令**：`wc -l crates/sc-agent/src/context/budget.rs`；`grep -n 'pub fn validate\|pub fn max_context_bytes\|pub fn quotas\|pub fn quota' crates/sc-agent/src/context/budget.rs`；`grep -nE '200_000|token_bytes == 0|remainder' crates/sc-agent/src/context/budget.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤45；`tokens` 合法域 `1..=200_000`、`token_bytes == 0` 拒绝，`field ∈ {"max_context_tokens","token_bytes"}`；`ContextBudget::new(80_000,4).quotas() == [25_600,25_600,176_000,80_000,12_800]` 且 `Σ=320_000`；余数全补 `tool_observation`（无平均分配）；`101` 等非整除总额 `Σquota=total`；check 退出 0。

## 3. 组 2 · 组装 / 压缩（2 步）

依赖组 1；预算 `assemble 65 + compress 85 = 150`；组判据：两步各 `cargo check` 退出 0，`src` 累计 ≤388。

### 2.1 `src/context/assemble.rs`（校验 / 测量 / 渲染 / 编排）

- **文件**：`crates/sc-agent/src/context/assemble.rs`（新增）。
- **职责**：输入校验（预算 → 空轨迹 → 必填/结构）、五分区测量、`text` 固定序拼接、`assemble` 唯一编排（未超限直接 `Ok(compressed=false)`，`records=[]`）；调 `plan_compression`/`compress`。
- **关键签名**：`pub fn assemble(input: &ContextInput<'_>) -> ContextOutcome`；内部 `fn validate_input(input: &ContextInput<'_>, budget: &ContextBudget) -> Result<(), ContextError>`；`fn measure(input: &ContextInput<'_>) -> [u64; 5]`；`fn render_text(system: &str, brief: &str, obs: &[ObservationView], ret: &[RetrievalView]) -> String`；`fn usage(...) -> [PartitionUsage; 5]`。
- **行数上限**：`≤65`（累计 ≤303）。
- **验证命令**：`wc -l crates/sc-agent/src/context/assemble.rs`；`grep -n 'pub fn assemble' crates/sc-agent/src/context/assemble.rs`；`grep -c 'Partition::ALL' crates/sc-agent/src/context/assemble.rs`；`grep -rnE 'transition_log|reflections|bytes_used|text_chars' crates/sc-agent/src/context/assemble.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤65；`observations.len() == trace.steps.len()`；观察保序（`seq` 升序）、`tool = step.call.name`；`text` 仅四区固定序、`output_reserve` 不出现；`transition_log`/`reflections`/`bytes_used`/`text_chars` 命中 0（不参与内容）；未超限 `compressed=false` 且 `records` 空；check 退出 0。

### 2.2 `src/context/compress.rs`（计划 / 执行 / 保底）

- **文件**：`crates/sc-agent/src/context/compress.rs`（新增）。
- **职责**：`plan_compression`（触发判定 → 五区目标 → 动作）；`compress`（按 `COMPRESS_ORDER` 差序裁剪：观察摘要头保底 + 正文填充、检索按 `relevance` 降序 + `node_id` 全保留、简报首句保底；结构化项整段保留/丢弃；记录按 `Partition::ALL` 序）；三类失败码。
- **关键签名**：`pub fn plan_compression(input: &ContextInput<'_>) -> Result<CompressionPlan, ContextError>`；`pub fn compress(input: &ContextInput<'_>, plan: &CompressionPlan) -> Result<ContextView, ContextError>`；内部 `fn compress_observations(...) -> (Vec<ObservationView>, CompressRecord)`；`fn compress_retrieval(...)`；`fn compress_brief(...)`；`fn ordered_records(...) -> Vec<CompressRecord>`。
- **行数上限**：`≤85`（累计 ≤388）。
- **验证命令**：`wc -l crates/sc-agent/src/context/compress.rs`；`grep -n 'pub fn plan_compression\|pub fn compress' crates/sc-agent/src/context/compress.rs`；`grep -n 'COMPRESS_ORDER' crates/sc-agent/src/context/compress.rs`；`grep -nE 'ctx\.compress_failed|ctx\.total_insufficient|ctx\.partition_overflow' crates/sc-agent/src/context/compress.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：≤85；循环只遍历 `COMPRESS_ORDER`（`system`/`output_reserve` 无裁剪分支，`before==after`）；摘要头含 `seq/tool/status/code/digest16` 且最近 1 步保留；检索 `node_id` 集合与序不变；结构化项 `json_balanced` 恒真（无半段）；`triggered=false` 时五动作全 `Noop` 且 `records` 空；三类失败码 `field` 正确；check 退出 0。

## 4. 组 3 · 接线与编译门（2 步）

依赖组 2；预算 `lib.rs +1`；组判据：两步 `cargo check` 退出 0，`src` **389**、`lib.rs=16`、`never used=0`。

### 3.1 `lib.rs` 公开面定稿（净 +1 行）

- **文件**：`crates/sc-agent/src/lib.rs`。
- **职责**：临时 `mod context;` 升为 `pub mod context;`（唯一新增行，其余 15 行逐字节不变）；公开面自洽核对（`sc_agent::context::*` 全类型可达）。
- **关键签名**：`pub mod context;`；经 `context/mod.rs` 重导出 `CONTEXT_CONTRACT_VERSION`/`TOKEN_BYTES`/`RATIO`/`Partition`/`ContextBudget`/`ContextInput`/`ContextView`/`ContextError`/`ContextOutcome`/`assemble`/`plan_compression`/`compress`。
- **行数上限**：`lib.rs ≤16`（15+1）。
- **验证命令**：`wc -l crates/sc-agent/src/lib.rs`；`git diff --numstat crates/sc-agent/src/lib.rs`；`grep -n '^pub mod context;' crates/sc-agent/src/lib.rs`；`grep -n '^pub mod' crates/sc-agent/src/lib.rs`；`cargo check -p sc-agent --all-targets`。
- **判据**：`lib.rs=16`；`git diff --numstat` 为 `1 0`；前 15 行与基线逐字节相同；`pub mod` 命中 1 且为 `context`；check 退出 0。

### 3.2 组 3 编译门与静态门

- **文件**：`crates/sc-agent/src/**`；**行数上限**：0 行改动。
- **职责**：全量编译、`dead_code` 归零、`src` 预算核对、五类禁令检索（网络/写盘/时钟随机/`HashMap`/端口调用）、依赖树。
- **关键签名**：无新增。
- **验证命令**：`cargo check -p sc-agent --all-targets`；`cargo check -p sc-agent --all-targets 2>&1 | grep -c 'never used'`；`wc -l crates/sc-agent/src/context/*.rs crates/sc-agent/src/lib.rs`；`grep -rnE 'unwrap\(|expect\(|panic!|unreachable!' crates/sc-agent/src/context`；`grep -rnE 'reqwest|hyper|http://|https://|std::fs::write|File::create|redb' crates/sc-agent/src/context`；`grep -rnE 'Instant::now|SystemTime::now|rand|HashMap' crates/sc-agent/src/context`；`cargo tree -p sc-agent --edges normal --depth 1`。
- **判据**：check 退出 0、`never used=0`；`src` 累计 **389 ≤400**；`unwrap/expect/panic!/unreachable!` 命中 0；网络/写盘/时钟随机/`HashMap` 命中 0；依赖树仅 `sc-core`、`sc-tools`，无 `sc-store`/`sc-gateway`/`sc-parser`/`sc-index`、外部 0。

## 5. 组 4 · 测试（4 步）

依赖组 3；预算 342 / 37 例；组判据：`cargo test -p sc-agent --no-run` 退出 0，35 passed / 0 failed / 2 ignored，`--list` 37，`tests ≤342`。

### 4.1 `tests/support/mod.rs`（≤58）

- **文件**：`crates/sc-agent/tests/support/mod.rs`（新增）。
- **职责**：夹具定位与只读读取、单点构造（`mk_trace`/`mk_budget`/`mk_retrieval`）、canonical 比对、计数探针（`Cell`，仅测试侧）；`#![allow(dead_code)]` 单点声明。
- **关键签名**：`pub fn fixtures_root() -> PathBuf`（`CARGO_MANIFEST_DIR/../..`）；`pub fn fixture(name: &str) -> PathBuf`；`pub fn read_fixture(name: &str) -> String`；`pub fn mk_budget() -> ContextBudget`（`80_000,4`）；`pub fn mk_trace(steps: &[(&str, ObservationStatus, Option<&str>, &str)]) -> AgentTrace`；`pub fn mk_retrieval(n: usize) -> Vec<RetrievalSnippet<'static>>`；`pub fn snippet(...)`；`pub fn canonical_digest(view: &ContextView) -> u64`；`pub fn assert_utf8(s: &str)`；`pub fn assert_ids(view: &ContextView, ids: &[&str])`；`pub struct Counters { pub input_mutation: Cell<u32>, pub model_calls: Cell<u32>, pub port_calls: Cell<u32> }`。
- **行数上限**：`≤58`。
- **验证命令**：`wc -l crates/sc-agent/tests/support/mod.rs`；`grep -n 'pub fn fixture\|pub fn mk_budget\|pub fn mk_trace\|pub fn mk_retrieval\|pub fn canonical_digest' crates/sc-agent/tests/support/mod.rs`；`grep -rnE 'std::fs::write|File::create|tempfile|TcpStream|reqwest|serde|sleep' crates/sc-agent/tests`；`cargo test -p sc-agent --no-run`。
- **判据**：≤58；夹具路径解析到 `fixtures/replay/rt12/` 且仅 `read_to_string`；构造器单点（37 例不各写一份）；无写盘/网络/serde/`sleep`；`--no-run` 退出 0（此时尚无 `ctx_` 用例，允许 0 例）。

### 4.2 `fixtures/replay/rt12/` 5 文件（人工冻结，0 行 Rust）

- **文件**：`fixtures/replay/rt12/{system-rt12.txt,brief-rt12.txt,context-80k.txt,retrieval-rt12.txt,trace-rt12.plan}`；**行数上限**：0 行 Rust；5 文件。
- **职责**：`system-rt12.txt` 20000 B（中文 + emoji）；`brief-rt12.txt` 45000 B（首句 + 长正文 + ASCII 填充）；`context-80k.txt` ≥300000 B（12 段观察正文池，含中文/emoji/结构化 JSON）；`retrieval-rt12.txt` 50 行 `node_id\trelevance\ttext`（`relevance` 递减、含同分对，≥120000 B）；`trace-rt12.plan` 12 行 `step <seq> <round> <tool> <status> <code|-> slice=<start>..<len>`。
- **关键签名**：无代码；纯数据。切片引用由 support 校验越界（测试侧 panic 定位）。
- **验证命令**：`ls fixtures/replay/rt12`；`wc -c fixtures/replay/rt12/*`；`wc -l fixtures/replay/rt12/trace-rt12.plan fixtures/replay/rt12/retrieval-rt12.txt`；`grep -c '^step ' fixtures/replay/rt12/trace-rt12.plan`；`awk -F'\t' '{print $2}' fixtures/replay/rt12/retrieval-rt12.txt | sort -rn | head -3`；`git status --short fixtures/`。
- **判据**：恰 5 文件；`system=20000`、`brief=45000`、`context-80k ≥300000`、`retrieval ≥120000` 且 **50** 行、`step` 行 **12**；`relevance` 递减且至少 1 组同分；`seq=1..12` 连续；`git status` 仅该目录新增、`rt11` 无变更；**不得由被测实现生成、不得为凑断言改夹具**。

### 4.3 37 例（6 文件）

- **文件**：`crates/sc-agent/tests/{ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs`（新增）；**行数上限**：42 / 38 / 80 / 58 / 40 / 26。
- **职责**：`ctx_assemble` 4 例（`ctx_five_partitions`/`ctx_partition_order`/`ctx_consume_trace`/`ctx_assemble_pure`）；`ctx_budget` 4 例（`ctx_ratio_constants`/`ctx_quota_formula`/`ctx_token_bytes`/`ctx_usage_bytes`）；`ctx_compress` 12 例（`ctx_trigger`/`ctx_summary_rule`/`ctx_keep_state`/`ctx_retrieval_cut`/`ctx_no_json_truncate`/`ctx_overflow_order`/`ctx_floor_system`/`ctx_floor_output`/`ctx_floor_observation`/`ctx_floor_brief`/`ctx_floor_retrieval_id`/`ctx_compress_records`）；`ctx_guard` 10 例（`ctx_empty_trace`/`ctx_invalid_budget`/`ctx_partition_overflow`/`ctx_total_insufficient`/`ctx_compress_failed`/`ctx_error_namespace`/`ctx_detail_redact`/`ctx_no_state_machine`/`ctx_no_checkpoint`/`ctx_no_accounting`）；`ctx_rt12` 3 例（`ctx_rt12`/`ctx_rt12_determinism_100`/`ctx_rt12_utf8_boundary`）；`ctx_det` 4 例（`ctx_determinism_100`/`ctx_utf8_boundary`/`#[ignore] ctx_perf_assemble`/`#[ignore] ctx_perf_memory`）。
- **关键签名**：`#[test] fn ctx_*(…)`；`#[test] #[ignore] fn ctx_perf_*(…)`；`mod support;` 引入共享构造；RT-12 只读 `fixtures/replay/rt12/`；`--nocapture` 打印 `expected` 实测值。
- **行数上限**：42 / 38 / 80 / 58 / 40 / 26（合计 284）。
- **验证命令**：`cargo test -p sc-agent --test ctx_assemble`；`--test ctx_budget`；`--test ctx_compress`；`--test ctx_guard`；`--test ctx_rt12`；`--test ctx_det`；`cargo test -p sc-agent -- --list | grep -c '^ctx_'`；`wc -l crates/sc-agent/tests/{ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs`。
- **判据**：4+4+12+10+3 passed、2 ignored；五分区/固定序/观察数=步数/`input_mutation=0`；比例与配额和、`80000→320000`、中文/emoji 字节精确；触发双分支（总量超 / 单区超 / 都不超）、摘要 `model_calls=0`、三字段集合守恒、检索按 `relevance` 降序且 `node_id` 保序、结构化项配平、差序首命中 `tool_observation`、四项保底、记录完备；6 码封闭 + `detail ≤33` + 端口调用 0；100 次 `distinct_digests=1`；各文件不超上限。

### 4.4 组 4 全量门

- **文件**：无改动；**行数上限**：0 行。
- **职责**：全量编译/运行、`ctx_` 计数、前缀隔离、`tests` 预算、夹具只读核对。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent --no-run`；`cargo test -p sc-agent`；`cargo test -p sc-agent -- --list | grep -c '^ctx_'`；`cargo test -p sc-agent -- --list | grep -cE '^(ag_|tl_|kpm_|tr_|idx_|si_)'`；`grep -c '#\[ignore\]' crates/sc-agent/tests/ctx_det.rs`；`wc -l crates/sc-agent/tests/{support/mod.rs,ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs | tail -1`；`git status --short fixtures/`。
- **判据**：`--no-run` 与全量均退出 0；**35 passed / 0 failed / 2 ignored**；`ctx_` **37**（≥20）；`tests` **342 ≤350**；`fixtures/` 仅 `replay/rt12/` 5 文件新增、`rt11` 零 diff；存量 `ag_` 测试零改动（`ag_` 计数不变）。

## 6. 组 5 · 验收（4 步）

依赖组 4；代码预算不变（389/342）；组判据：`CTX-A-02…14` 全满足或如实登记未通过项。

### 5.1 格式门、clippy 与全量回归

- **文件**：`crates/sc-agent/{src,tests}/**`；**行数上限**：0 行改动。
- **职责**：workspace 格式、`sc-agent` 全 target `-D warnings`、全量测试、两道脚本门。
- **关键签名**：无新增。
- **验证命令**：`cargo fmt --all -- --check`；`cargo clippy -p sc-agent --all-targets -- -D warnings`；`cargo test -p sc-agent`；`python3 -B scripts/check_repo_hygiene.py`；`python3 -B scripts/verify_deps.py`。
- **判据**：五条退出 0；35 passed / 0 failed / 2 ignored；无 `dead_code`/`unwrap_used`/`missing_docs` 警告；hygiene `passed=8 failed=0`；`verify_deps passed=9 unlisted=0 stale=0`、`CONTRACT_SHA256` 不变。

### 5.2 用例计数、行数与零改取证

- **文件**：无改动；**行数上限**：0 行。
- **职责**：`--list` 计数、`src`/`tests`/`lib.rs` 行数、依赖树、禁止路径 diff、夹具冻结。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent -- --list | grep -c '^ctx_'`；`wc -l crates/sc-agent/src/context/*.rs crates/sc-agent/src/lib.rs`；`wc -l crates/sc-agent/src/context/*.rs crates/sc-agent/src/lib.rs | tail -1`；`wc -l crates/sc-agent/tests/{support/mod.rs,ctx_*.rs} | tail -1`；`cargo tree -p sc-agent --edges normal --depth 1`；`git diff --stat -- Cargo.toml Cargo.lock crates/sc-agent/Cargo.toml scripts fixtures/replay/rt11`；`git status --short fixtures/`。
- **判据**：`ctx_` **37**（非 ignore 35 ≥20）、其它前缀 0；`src` **389 ≤400**、`tests` **342 ≤350**、`lib.rs=16`；依赖树内部 2 条、外部 0；`Cargo.toml`/`Cargo.lock`/`scripts/**`/`rt11` 空 diff；`fixtures/` 仅 `rt12/` 新增。

### 5.3 RT-12 断言与确定性、UTF-8 取证

- **文件**：只读 `fixtures/replay/rt12/`；**行数上限**：0 行代码。
- **职责**：RT-12 九条断言逐项取证（1–7 由 `ctx_rt12`、8 由 `ctx_rt12_determinism_100`、9 由 `ctx_rt12_utf8_boundary`）；`expected` 探针打印实测。
- **关键签名**：无。
- **验证命令**：`cargo test -p sc-agent ctx_rt12 -- --nocapture`；`cargo test -p sc-agent ctx_rt12_determinism_100 -- --nocapture`；`cargo test -p sc-agent ctx_rt12_utf8_boundary -- --nocapture`；`cargo test -p sc-agent --release ctx_perf_ -- --ignored --nocapture`；`git status --short fixtures/`。
- **判据**：`total_before=485000 > 320000`、`compressed=true`；`Σafter(不含预留)=301600 + 12800 = 314400 ≤ 320000`；`system.before==after==20000`（未裁）；逐区 `after ≤ quota`；12 步 `status/code/output_digest` 集合不变；50 个 `node_id` 前后相等且保序；保留结构化项 `json_balanced=true`；100 次 `distinct_digests=1`；各分区文本合法、`U+FFFD` 命中 0；性能两例只打印实测（参考机未固定则不据此判 `CTX-A-04` 达标，如实登记）。

### 5.4 `report.md`、`todo.md` 第 81 行与终验复跑

- **文件**：`docs/specs/sc_agent_context/report.md`（新增约 90 行）、`docs/todo.md` 第 **81** 行（1 行）；**行数上限**：0 行代码。
- **职责**：按 T-20 `report.md` 结构写（结论 / 门禁与基线 / 交付物与行数 / `CTX-A-01…14` 逐项 / 偏差登记 / 验收口径 / 回滚 / 状态）；回填 T-21 状态与进度；复跑 G-01…G-12。
- **关键签名**：无。
- **验证命令**：`grep -n '| T-21 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_agent_context/report.md`；G-01…G-12 复跑；`git status --short`。
- **判据**：T-21 仍在**第 81 行**且 diff 仅该行；报告每条「通过」附命令原文与数字，按「本机实测 / 仅静态断言 / 未验证」分列；`CTX-A-13` 明写 `src 389≤400`、`tests 342≤350`、`ctx_ 37`；偏差至少登记 `D-21-01…04`（字节近似 / 缺 `output_digest` / 仅 `detail` 正文 / `AgentStep` 字段差异）；复跑与 5.1–5.3 一致；无允许清单外新增文件。

## 7. 验收命令清单（12 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-agent --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-agent` | 35 passed / 0 failed / 2 ignored |
| G-04 | `cargo test -p sc-agent -- --list \| grep -c '^ctx_'`；其它前缀计数 | 37（非 ignore 35 ≥20）；其它前缀 0 |
| G-05 | `wc -l crates/sc-agent/src/context/*.rs crates/sc-agent/src/lib.rs`；`wc -l crates/sc-agent/tests/{support/mod.rs,ctx_*.rs}` | `src` 389≤400；`tests` 342≤350；`lib.rs=16` |
| G-06 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0` |
| G-07 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、指纹不变 |
| G-08 | `cargo test -p sc-agent ctx_rt12 -- --nocapture` | 485000 / 314400 / system 20000 未裁 / 逐区 ≤quota / 12 步状态守恒 / 50 id / JSON 配平 |
| G-09 | `cargo test -p sc-agent ctx_rt12_determinism_100 ctx_rt12_utf8_boundary -- --nocapture` | `distinct_digests=1`；`U+FFFD=0` |
| G-10 | 四条 `grep`（网络 / 写盘 / 时钟随机 / `HashMap`） | 命中均 0 行 |
| G-11 | `cargo tree -p sc-agent --edges normal --depth 1`；禁止路径 `git diff --stat` | 内部 2 条 / 外部 0；空输出 |
| G-12 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | 删 `crates/sc-agent/src/context/`；`git restore crates/sc-agent/src/lib.rs`；`cargo check -p sc-agent` | `lib.rs=15`；check 退出 0 |
| R-02 | 删 `crates/sc-agent/tests/{support,ctx_*.rs}` 与 `fixtures/replay/rt12/`；`--list \| grep -c '^ctx_'` | `ctx_`=0；`git status --short fixtures/` 干净 |

> 计数口径：验收门禁 **12 条**（G-01…G-12，其中 G-05 命令路径以 `crates/` 为准）+ 回滚 **2 条**（R-01/R-02）= **14 条**；回滚顺序：先删测试/夹具，再删代码与 `lib.rs`。

## 8. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 代码 | 删 `src/context/`（6 文件）；`git restore crates/sc-agent/src/lib.rs` | `lib.rs=15`；`grep -c '^pub mod context'`=0；check 退出 0 |
| 测试 | 删 `tests/{support/,ctx_assemble,ctx_budget,ctx_compress,ctx_guard,ctx_rt12,ctx_det}.rs` | `--list \| grep -c '^ctx_'`=0；`ag_` 7 文件不变 |
| 夹具 | 删 `fixtures/replay/rt12/`（仅本任务新增） | `git status --short fixtures/` 干净；`rt11` 零改 |
| 依赖/脚本 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`scripts/**` 零改） | G-07/G-11 指纹不变 |
| 文档 | 删除 `report.md`；`docs/todo.md` 第 81 行回「未开始 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无