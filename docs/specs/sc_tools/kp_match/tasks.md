# T-17 任务清单（`kp_match` / `kp_resolve` / `kp_undo`）

> 输入：`docs/specs/sc_tools/kp_match/spec.md`（700 行；66 `KPM-E` / 14 `KPM-A` / 18 `KPM-Q` 全采信推荐 A / 12 `KPM-G`）、`design.md`（751 行；`src 490≤500`、`tests 409≤420`、30 例、模块 `src/kpm/{mod,types,rules,match,merge,snapshot}.rs`、夹具 `fixtures/kp/{rt05,rt06}/case.txt`）。
> 只读上游：`docs/specs/sc_tools/kp_extract/{tasks,report}.md`（T-15 卡模式与 `src 621>450`/`tests 489>400` 预算教训）、`docs/specs/sc_index/tasks.md`（入口随步增长）、`docs/specs/sc_core_domain/spec.md` §6.1/6.4、`docs/development.md` §7 RT-05/RT-06（174–175 行）、`docs/todo.md` 第 **72** 行、`crates/sc-tools/{src/lib.rs,src/kp/**,src/contract.rs,tests/support/mod.rs}`。
> 本文只做**任务规划**：不写 `.rs`、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate。
> 规模：**组 0 前置 + 实质 5 组 / 18 步 / ≤300 行**；`src 490≤500`、`tests 409≤420`、用例 **30**（非 ignore **28**≥24，前缀 `kpm_`）。

## 0. 执行口径

### 口径 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-tools/src/kpm/{mod,types,rules,match,merge,snapshot}.rs` | 行数见 0.2；**只 6 个文件**，不得加第 7 个（尤其**不得**新建归一模块） |
| 允许追加 | `crates/sc-tools/src/lib.rs` | **+2 行**：`pub mod kpm;` + `pub use kpm::{…}`（折行允许至 +4）；原 24 行（3 `//!` + 8 声明 + 4 组 `pub use`）不动 |
| 允许新增 | `crates/sc-tools/tests/kpm.rs`、`tests/support/kpm.rs` | 行数见 0.2；单一测试文件承载 30 例 |
| 允许追加 | `crates/sc-tools/tests/support/mod.rs` | **仅 1 行** `pub mod kpm;`，其余 94 行不动 |
| 允许新增 | `fixtures/kp/rt05/case.txt`、`fixtures/kp/rt06/case.txt` | 人工一次性冻结、运行期只读；**仅此 2 个文件** |
| 允许新增 | `docs/specs/sc_tools/kp_match/tasks.md`、`report.md` | 本文与组 5 报告 |
| 允许回填 | `docs/todo.md` 第 **72** 行 | 仅状态与进度列 |
| 禁止 | `crates/sc-tools/Cargo.toml`、根 `Cargo.toml`、`Cargo.lock` | 零 diff；内部 5 边 / 外部 0 |
| 禁止 | `scripts/**`（`check_repo_hygiene.py`、`verify_deps.py`、`scverify/contracts.py`） | 零 diff；`CONTRACT_SHA256` 不变；`checked=6` |
| 禁止 | `src/kp/{mod,extract,normalize,typemap,difficulty}.rs`、`src/contract.rs`、`src/rules.rs` | T-15/T-14 零改（`KpCandidate` 8 字段、`kp_normalize`、`ToolName` 3 变体、`ToolResult` 9 字段） |
| 禁止 | `tests/tl_*.rs`、`tests/tlk.rs`、`tests/support/kp.rs`、`fixtures/web|docs|images` | `tl_`=33、`tlk_`=29 不变 |
| 禁止引入 | `serde`/`regex`/`sha2`/`jieba`/`anyhow`/`thiserror`/`uuid`/`ulid` | 含 dev-dependencies；摘要用 `format!("{outcome:?}")` |

### 口径 0.2 预算（硬）

- **`src` 490 ≤ 500**（T-17 新增）：`lib +2` + `kpm/mod 48 + types 122 + rules 56 + match 116 + merge 94 + snapshot 52 = 488`。存量 `src` 1,198 行不计入。
- **`tests` 409 ≤ 420**（T-17 新增）：`support/kpm 96 + kpm.rs 312 + support/mod +1`。存量 `tests` 1,262 行不计入。
- **用例 30**：匹配 14 / 解析 8 / 降级契约 4 / 确定性并发 2 / 性能 2（`#[ignore]`）；`--list | grep -c '^kpm_'` = 30，非 ignore = 28 ≥ 24。
- **教训纪律**（T-15 `src 603>450`/`tests 489>400`）：超限只能**同文件压缩**（合并同构分支、删临时变量、把逐条 `///` 降为模块级说明），**不得删断言、不得改阈值、不得把业务塞进 `mod.rs`/`lib.rs`**；仍超限即按 `KPM-E-02/63` 判 `KPM-A-13` 未通过并记实测。

### 口径 0.3 固化口径（唯一表）

| 项 | 口径 |
| --- | --- |
| 入口 | `kp_match(&[CandidateInput], &[ExistingKp], &MatchOptions)`；`kp_resolve(&[CandidateInput], &[ExistingKp], &[EdgeDraft], &[MatchDecision], &MatchOptions)`；`kp_undo(&UndoHandle)` |
| 归一 | **唯一** `crate::kp::kp_normalize`（T-15 已 `pub` 导出）；**不写第三套**，本任务不新建 `kpm/normalize.rs` |
| 失败结构 | 复用 `ToolError`/`ToolErrorSource{Tool}`；8 码封闭 `kpm.empty_candidates/invalid_option/invalid_value/duplicate_id/missing_kp_id/limit_exceeded/snapshot_limit/undo_exhausted` |
| 契约版本 | `pub const KP_MATCH_CONTRACT_VERSION: u32 = 1` |
| 分类/理由 | `MatchClass{Same,Related,Conflicting,New}`；`ReasonCode` 6 值；`alternatives` 单列结果级 |
| 命名统一 | 快照类型统一 `KpSnapshot`（spec `PreMergeSnapshot` 同名映射，字段语义不变）；`ResolveOutcome`/`UndoOutcome` 同名 |
| 确定 | 0 时钟、0 网络、0 模型、0 写盘、0 持久化、0 全局可变；快照 `Arc` 恰 1 份 |
| ID | `kp_id`/`source_id`/`snapshot_id` 全由调用方提供，本任务不生成/不哈希 |
| 用例隔离 | `kpm_` 前缀；不复用 `tests/support/kp.rs`；`fixtures/kp/expected`（T-15）不碰 |

### 口径 0.4 组链与中间态

1. 组链固定：组 0 → 1 → 2 → 3 → 4 → 5，不跳组、不并行改写同一文件。
2. **入口随步增长**：1.1 即在 `lib.rs` 加 `mod kpm;`（真实编译，杜绝 T-15「未接线空转」）；1.3 升级为 `pub mod kpm;` + `pub use`；组 2 每步在 `kpm/mod.rs` 追加 `mod <file>;`，使 `cargo check` 真实编译该文件。
3. 组 1–3 **每步** `cargo check -p sc-tools --all-targets` 退出 0；1.2–3.1 允许 `dead_code`/`never used`（已声明未调用），3.2 后必须归零，**不得用 `#[allow(dead_code)]` 掩盖**。
4. 基线实测（2026-11-25）：`lib.rs=24`（design §0.2 记 18 为 T-15 前值）、`support/mod.rs=94`；`fixtures/kp` 不存在；`src` 1,198 / `tests` 1,262。

## 1. 组 0 · 前置只读（1 步）

组判据：基线输出与卡内一致并记入执行记录；**0 行改动**。

### 0.1 基线只读核对（0 行改动）

- **文件**：只读 `kp_match/{spec,design}.md`、`src/{lib.rs,contract.rs,kp/*.rs}`、`tests/support/mod.rs`、`tests/*.rs`、`Cargo.toml`、`scripts/{check_repo_hygiene.py,verify_deps.py,scverify/contracts.py}`、`fixtures/`、`docs/todo.md` 第 72 行。
- **职责**：锁定 HEAD/工作区、`lib.rs` 24 行、`support/mod.rs` 94 行、`tl_` 33 / `tlk_` 29、`kp_normalize` 已 `pub`、`ToolError` 5 字段 + `ToolName` 3 变体、`sc-core` 上限常量、5 内部边 0 外部、`checked=6`、`fixtures/kp` 缺失。
- **关键签名**：无（本步不写代码）。
- **行数上限**：0 行改动。
- **验证**：`git log --oneline -1`；`git status --short`；`wc -l crates/sc-tools/src/lib.rs crates/sc-tools/tests/support/mod.rs`；`grep -n 'pub fn kp_normalize' crates/sc-tools/src/kp/extract.rs`；`grep -n 'pub struct ToolError' -A 5 crates/sc-tools/src/contract.rs`；`cargo test -p sc-tools --offline -- --list | grep -c '^tlk_'`；同上 `'^tl_'`；`sed -n '17p' scripts/check_repo_hygiene.py`；`python3 -B scripts/verify_deps.py`；`ls fixtures/kp 2>/dev/null || echo absent`；`sed -n '72p' docs/todo.md`。
- **判据**：`lib.rs=24`、`support/mod.rs=94`、`tlk_=29`、`tl_=33`；`kp_normalize` 命中 1、`ToolError{code,source,detail,field,limit}` 5 字段；`allowed=21 actual=21`；第 17 行差集含 `sc-tools`（`checked=6`）；`fixtures/kp` 不存在；第 72 行为 T-17「未开始 0%」；工作区仅本 `tasks.md` 未提交。

## 2. 组 1 · 类型与规则（3 步）

依赖组 0；本组预算 226（`mod 48 + types 122 + rules 56`）+ `lib +2`；组判据：三步各 `cargo check -p sc-tools --all-targets` 退出 0，`mod.rs+types.rs+rules.rs` ≤226，无网络/写盘/时钟/模型/失败面关键字。

### 1.1 `src/kpm/mod.rs`（骨架 ≤48）+ `src/kpm/types.rs`（≤122）

- **文件**：`crates/sc-tools/src/kpm/mod.rs`（新增）、`crates/sc-tools/src/kpm/types.rs`（新增）、`crates/sc-tools/src/lib.rs`（+1 行 `mod kpm;`）。
- **职责**：`mod.rs` 承载模块 `//!`、`KP_MATCH_CONTRACT_VERSION`、4 个默认阈值/上限常量、`mod types; mod rules;` 与 re-export 骨架；`types.rs` 承载 23 个公开类型（7 枚举）+ `Default` + `as_str`，字段封闭。
- **关键签名**：`pub const KP_MATCH_CONTRACT_VERSION: u32 = 1`；`DEFAULT_MAX_ALTERNATIVES: u8 = 5`、`DEFAULT_SAME_THRESHOLD: u16 = 900`、`DEFAULT_RELATED_THRESHOLD: u16 = 600`；`CandidateInput{candidate: KpCandidate, kp_id: Option<String>, source_id: String, quote: String}`；`ExistingKp{kp_id, canonical_name, aliases, kp_type: KpType, difficulty: Difficulty, definition, source_ids, tags}`；`MatchOptions{max_alternatives: u8, same_threshold: u16, related_threshold: u16, merge_enabled: bool, snapshot_id: Option<u64>}`（`Default`）；`MatchClass`/`ReasonCode`/`ActionKind`/`EdgeType`（4/6/4/2 变体 + `as_str`）；`MatchDecision`（5 字段）/`Alternative`/`KpMatchStats`/`KpMatchResult`/`KpMatchOutcome`；`ResolveAction`（5+1）/`KpSourceLink`/`EdgeDraft`/`DecisionRecord`（8 字段）/`ResolveStats`（10 计数）/`KpSnapshot`（5 字段）/`UndoHandle`（私有字段）/`ResolveResult`/`ResolveOutcome`/`UndoResult`/`UndoOutcome`。
- **行数上限**：`mod.rs` ≤48、`types.rs` ≤122（本步合计 ≤170）。
- **验证**：`wc -l crates/sc-tools/src/kpm/{mod,types}.rs`；`grep -c 'pub struct\|pub enum\|pub const' crates/sc-tools/src/kpm/types.rs`；`grep -n 'pub struct MatchDecision' -A 6`；`grep -n 'pub struct ResolveAction' -A 7`；`grep -nE 'ToolResult|ParseDocument|SearchResult|serde|ulid|content_hash|Instant::now' crates/sc-tools/src/kpm`；`cargo check -p sc-tools --all-targets`。
- **判据**：`types.rs` 类型数 **23**、枚举 7 个（变体 4/6/4/2）；`MatchDecision` 恰 5 字段、`ResolveAction` 5+1、`KpSnapshot` 5 字段、`UndoHandle` 字段全私有；`MatchOptions::default()` = `5/900/600/true/None`；每个 pub 项 `///` 写明副作用/幂等/部分输出/全局状态；禁用类型与关键字命中 0；`lib.rs=25`；check 退出 0。

### 1.2 `src/kpm/rules.rs`（≤56）

- **文件**：`crates/sc-tools/src/kpm/rules.rs`（新增）、`src/kpm/mod.rs`（追加 `mod rules;`）。
- **职责**：分数权重、阈值、对立标记表、上限常量、理由码镜像、类别表的**单点**登记 + 表长自检；上限只引用 `sc_core::knowledge` 常量，不复制数值。
- **关键签名**：`pub const SCORE_WEIGHTS: [u16; 3] = [600, 250, 150]`；`pub const CONFLICT_MARKERS: [&str; 16]`（中文 8：`并非/但是/相反/不成立/错误/反例/不支持/有误`；英文 8：`however/whereas/contrary/not always/false/myth/contradicts/on the contrary`）；`pub const MAX_ALTERNATIVES: u8 = 20`、`MAX_CANDIDATES: usize = 200`、`MAX_EXISTING: usize = 1_000`、`MAX_ALIAS_SET: usize = 20`、`MAX_DEF_WORDS: usize = 64`、`MAX_SNAPSHOT_KPS: usize = 1_000`、`MAX_SNAPSHOT_SOURCES/EDGES: usize = 5_000`、`MAX_DECISIONS: usize = 1_000`；`pub const REASON_CODES: [&str; 6]`；`pub(crate) fn rules_item_count() -> usize`。
- **行数上限**：≤56。
- **验证**：`wc -l crates/sc-tools/src/kpm/rules.rs`；`grep -c 'pub const' crates/sc-tools/src/kpm/rules.rs`；`grep -n 'CONFLICT_MARKERS' -A 20`；`grep -n 'MAX_CANONICAL_NAME_CHARS\|MAX_DEFINITION_CHARS\|MAX_SOURCES_PER_KP\|MAX_QUOTE_CHARS' crates/sc-tools/src/kpm/rules.rs`；`grep -nE '900|600' crates/sc-tools/src/kpm/{match,merge,snapshot}.rs 2>/dev/null`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤56；规则项 **49 ≤64**（权重 3+3 阈值 4 / 上限 13 / 标记 16 / 理由码 6 / 类别 4）；标记表恰 16 项；4 个 `sc-core` 上限以 `use` 引用、无字面量重复；阈值不在 `match/merge` 内出现字面量；无站点名/夹具名/语料名；check 退出 0。

### 1.3 `src/lib.rs` 接线（`pub mod kpm;` + `pub use kpm::{…}`）

- **文件**：`crates/sc-tools/src/lib.rs`（`mod kpm;` → `pub mod kpm;`，追加 1 行 `pub use`）。
- **职责**：把 `kpm` 公开化并导出当前已存在的符号（`KP_MATCH_CONTRACT_VERSION` + `types` 的输入/选项/判定结果类型）；T-14 的 4 组 `pub use` 与 3 行 `//!` 不动。
- **关键签名**：仅 `mod`/`pub use` 声明，无函数体（入口函数在 3.1 补齐）。
- **行数上限**：`lib.rs ≤28`（24+2，折行允许 +4）。
- **验证**：`git diff crates/sc-tools/src/lib.rs`；`wc -l crates/sc-tools/src/lib.rs`；`grep -n '^pub mod kpm;\|^pub use kpm' crates/sc-tools/src/lib.rs`；`grep -nE 'ToolName|ToolResult|invoke' crates/sc-tools/src/lib.rs`（应与基线条数一致）；`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`；`cargo check -p sc-tools --all-targets`。
- **判据**：`lib.rs ≤28`、diff 仅 `mod kpm;` 一行改写 + `pub use kpm::{…}` 新增；`ToolName`/`ToolResult`/`invoke` 无新增；`KP_MATCH_CONTRACT_VERSION` 可从 crate 根访问；check 退出 0（**首轮真实编译 `kpm`**）。

## 3. 组 2 · 匹配 / 合并 / 快照（3 步）

依赖组 1；本组预算 262（`match 116 + merge 94 + snapshot 52`）；组判据：三步各 `cargo check -p sc-tools --all-targets` 退出 0，三文件 ≤262，实现只用 `kp_normalize` 作比较键。

### 2.1 `src/kpm/match.rs`（≤116）

- **文件**：`crates/sc-tools/src/kpm/match.rs`（新增）、`src/kpm/mod.rs`（追加 `mod match;` + re-export `kp_match`）。
- **职责**：V-1…V-9 两阶段校验（选项→规模→字段→唯一性，首错即返）；现有侧预计算 `K/A/D`；逐候选×逐现有算 `name_exact`/`alias_milli`/`def_milli`/`score`/`marker_hits`；四类判据（含 related B 通道）、优先级、`alternatives` 全序截断；`kp_match` 入口。
- **关键签名**：`pub fn kp_match(candidates: &[CandidateInput], existing: &[ExistingKp], options: &MatchOptions) -> KpMatchOutcome`；内部 `validate_match`/`key_sets`/`alias_milli`/`def_milli`/`score_of`/`classify`/`pick_primary`/`alternatives_of`；`#[doc(hidden)] pub fn kpm_validate_raw(kp_type: &str, difficulty: i16) -> Result<(), (&'static str, &'static str)>`。
- **行数上限**：≤116。
- **验证**：`wc -l crates/sc-tools/src/kpm/match.rs`；`grep -n 'pub fn kp_match' -A 6`；`grep -nE 'kp_normalize' crates/sc-tools/src/kpm/match.rs`；`grep -nE 'fn normalize|fold_fullwidth' crates/sc-tools/src/kpm`；`grep -nE 'jieba|Index::build|posting|idf|bm25|cosine|embedding' crates/sc-tools/src/kpm/match.rs`；`grep -nE 'unwrap\(|expect\(|panic!|unreachable!' crates/sc-tools/src/kpm/match.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤116；比较键**全部**经 `kp_normalize`（本 crate 无第二份归一实现，`fn normalize` 命中 0）；`score = 600×name_exact + (250×alias_milli + 150×def_milli)/1000` 整数先加后除；判据含 related B 通道（`name_exact=0` 且 `alias_milli/def_milli ≥300`）与「无标记不判冲突」；`Err` 不产判定；`decisions.len()==candidates.len()`；`New ⇒ kp_id=None`；无 `unwrap/expect/panic!`；check 退出 0。

### 2.2 `src/kpm/merge.rs`（≤94）

- **文件**：`crates/sc-tools/src/kpm/merge.rs`（新增）、`src/kpm/mod.rs`（追加 `mod merge;` + re-export `kp_resolve`）。
- **职责**：V-10…V-14 补校验；批内贪心归并计划（冲突通道优先 → same 通道 → **共享别名通道**，仅批内新建生效）；动作映射 `Merge/AttachRelated/RecordConflict/Create`；`sources`/`aliases` 并集、`definition` 保留既有；`actions`/`decisions`/`stats` 装配；`kps_delta`；`merge_enabled=false` 时 `same` 降级 `Create`。
- **关键签名**：`pub fn kp_resolve(candidates: &[CandidateInput], existing: &[ExistingKp], existing_edges: &[EdgeDraft], decisions: &[MatchDecision], options: &MatchOptions) -> ResolveOutcome`；内部 `validate_resolve`/`plan_batch`/`apply_plan`/`assemble`；`#[doc(hidden)] pub fn kpm_plan_digest(candidates: &[CandidateInput], existing: &[ExistingKp]) -> String`。
- **行数上限**：≤94。
- **验证**：`wc -l crates/sc-tools/src/kpm/merge.rs`；`grep -n 'pub fn kp_resolve' -A 7`；`grep -nE 'fn plan_batch|fn apply_plan|shared_alias' crates/sc-tools/src/kpm/merge.rs`；`grep -nE 'Kp::try_new|Ulid|KpId::new|SourceId::new|content_hash|redb|db\.' crates/sc-tools/src/kpm/merge.rs`；`grep -nE 'unwrap\(|expect\(|panic!' crates/sc-tools/src/kpm/merge.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤94；`actions`/`decisions` 按 `seq` 0 基连续升序；`decisions.len() ≥ actions.len()` 且 `reason` 非空；`same` 合并后 `kp_id` 不变、`definition/difficulty/kp_type` 保留既有；冲突两侧 `sources` 不混；无 ID/hash/存储调用；`Err` 无部分结果；check 退出 0。

### 2.3 `src/kpm/snapshot.rs`（≤52）

- **文件**：`crates/sc-tools/src/kpm/snapshot.rs`（新增）、`src/kpm/mod.rs`（追加 `mod snapshot;` + re-export `kp_undo`）。
- **职责**：动作前五元快照（`kps`/`sources`/`edges`/`decisions` 恒空/`version`）；`Arc<KpSnapshot>` 恰 1 份（结果 + 句柄各 1 引用）；`AtomicBool::compare_exchange` 单次生效；`kp_undo` 首次 `Ok`、二次 `Err(kpm.undo_exhausted)` 且不改数据。
- **关键签名**：`pub(crate) fn build_snapshot(existing: &[ExistingKp], edges: &[EdgeDraft]) -> KpSnapshot`（`sources` 由 `existing.source_ids` 派生、`quote` 置空串）；`pub(crate) fn make_handle(snapshot: Arc<KpSnapshot>) -> UndoHandle`；`pub fn kp_undo(handle: &UndoHandle) -> UndoOutcome`。
- **行数上限**：≤52。
- **验证**：`wc -l crates/sc-tools/src/kpm/snapshot.rs`；`grep -n 'pub fn kp_undo' -A 5`；`grep -nE 'compare_exchange|AtomicBool' crates/sc-tools/src/kpm/snapshot.rs`；`grep -nE 'Instant::now|SystemTime::now|std::fs|File::|tempfile|redb' crates/sc-tools/src/kpm/snapshot.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤52；快照五字段、`decisions.is_empty()`、`version=1`；`kps`/`sources`/`edges` 各按登记全序排序；`Arc` 分配恰 1 份（`Arc::strong_count ≤2`）；二次撤销走 `Err(undo_exhausted)` 且不读写数据；无时钟/写盘/持久化；check 退出 0。

## 4. 组 3 · 入口与撤销收口（2 步）

依赖组 2；预算 0（仅 `mod.rs` + `lib.rs` 的 re-export 行，计入 0.2）；组判据：两步各 `cargo check` 退出 0，3.2 后 `never used=0`、公开面自洽。

### 3.1 入口导出收口（`kpm/mod.rs` + `lib.rs`）

- **文件**：`crates/sc-tools/src/kpm/mod.rs`（补齐 `pub use` 三入口 + 23 类型 + 常量）、`crates/sc-tools/src/lib.rs`（`pub use kpm::{kp_match, kp_resolve, kp_undo, …}` 补齐）。
- **职责**：让 `sc_tools::{kp_match, kp_resolve, kp_undo, MatchOptions, KpSnapshot, UndoOutcome, …}` 全部可从 crate 根访问；不改任何函数体。
- **关键签名**：`pub use types::{…}`；`pub use match::kp_match;`、`pub use merge::kp_resolve;`、`pub use snapshot::kp_undo;`（`kpm_validate_raw`/`kpm_plan_digest` 仅 `#[doc(hidden)]` 导出）。
- **行数上限**：`mod.rs` 累计 ≤48（re-export 行替换骨架）、`lib.rs ≤28`。
- **验证**：`wc -l crates/sc-tools/src/kpm/mod.rs crates/sc-tools/src/lib.rs`；`grep -n 'pub use' crates/sc-tools/src/kpm/mod.rs`；`grep -n '^pub use kpm' -A 4 crates/sc-tools/src/lib.rs`；`cargo check -p sc-tools --all-targets`；`cargo doc -p sc-tools --no-deps 2>&1 | grep -c 'missing documentation'`。
- **判据**：`mod.rs ≤48`、`lib.rs ≤28`；三入口 + 23 类型 + `KP_MATCH_CONTRACT_VERSION` 均可从根访问；`ToolName` 仍 3 变体、`ToolResult` 仍 9 字段；check 退出 0。

### 3.2 组 3 编译门与静态门

- **文件**：`crates/sc-tools/src/kpm/**`、`src/lib.rs`；**上限** 0 行改动。
- **职责**：编译门、`never used` 归零、`src` 预算核对、五条禁令检索（网络/模型、写盘/持久化、时钟、ID/hash、第二套归一）。
- **关键签名**：无新增。
- **行数上限**：0 行改动。
- **验证**：`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`；`wc -l crates/sc-tools/src/{lib.rs,kpm/*.rs}`；`grep -rnE 'std::net|reqwest|ureq|TcpStream|lookup_host|gateway|chat|prompt' crates/sc-tools/src/kpm`；`grep -rnE 'std::fs|File::|OpenOptions|tempfile|redb|db\.' crates/sc-tools/src/kpm`；`grep -rnE 'Instant::now|SystemTime::now' crates/sc-tools/src/kpm`；`grep -rnE 'Ulid|KpId::new|SourceId::new|content_hash|Kp::try_new|Kp::validate' crates/sc-tools/src/kpm`；`grep -rcE 'fn normalize\(' crates/sc-tools/src/kpm`。
- **判据**：check 退出 0、`never used=0`；`never used` 无 `#[allow(dead_code)]` 掩盖；`kpm/` 合计 **488 ≤500**、`lib.rs ≤28`；五条检索均 0 行；`fn normalize(` 命中 0（复用 `kp_normalize`）。

## 5. 组 4 · 测试（5 步）

依赖组 3；本组预算 409 / 30 例；组判据：`cargo test -p sc-tools --no-run --offline` 退出 0，全量 **86 passed / 0 failed / 6 ignored**（基线 58/4 + 新增 28/2）、`--list` 中 `kpm_`=30、`tl_`=33、`tlk_`=29，新增 `tests` ≤409。

### 4.1 `tests/support/kpm.rs`（≤96）+ `support/mod.rs`（+1）

- **文件**：`crates/sc-tools/tests/support/kpm.rs`（新增）、`tests/support/mod.rs`（**仅 1 行** `pub mod kpm;`）。
- **职责**：`CandidateInput`/`ExistingKp`/`MatchOptions` 构造器（含 `KpCandidate` 8 字段最小构造）、两个 Outcome 的 `Debug` 摘要、`|` 分隔行式夹具解析（`#` 注释、`[existing]`/`[candidates]` 段，无 `serde`）、`fixtures_root()` 复用。
- **关键签名**：`pub fn cand(canonical: &str, aliases: &[&str], def: Option<&str>, src: &str, kp: Option<&str>, quote: &str) -> CandidateInput`；`pub fn existing(kp: &str, canonical: &str, aliases: &[&str], def: &str, srcs: &[&str]) -> ExistingKp`；`pub fn opts() -> MatchOptions`；`pub fn match_digest(&KpMatchOutcome) -> String`；`pub fn resolve_digest(&ResolveOutcome) -> String`；`pub fn undo_digest(&UndoOutcome) -> String`；`pub fn read_case(rel: &str) -> (Vec<ExistingKp>, Vec<CandidateInput>)`。
- **行数上限**：`support/kpm.rs` ≤96、`support/mod.rs` +1。
- **验证**：`wc -l crates/sc-tools/tests/support/kpm.rs`；`git diff crates/sc-tools/tests/support/mod.rs`；`grep -n '^pub mod kpm;$' crates/sc-tools/tests/support/mod.rs`；`grep -nE 'serde|serde_json|regex|sha2|std::fs::write|File::create|tempfile|reqwest' crates/sc-tools/tests/support/kpm.rs`；`cargo test -p sc-tools --no-run --offline`。
- **判据**：≤96；`mod.rs` 仅 1 行新增且内容为 `pub mod kpm;`；摘要只用 `format!("{outcome:?}")`；无写盘/网络/第三方解析；`read_case` 只读、缺文件返回空而非 panic；`--no-run` 退出 0。

### 4.2 夹具 `fixtures/kp/{rt05,rt06}/case.txt`（人工冻结，0 行 Rust）

- **文件**：`fixtures/kp/rt05/case.txt`、`fixtures/kp/rt06/case.txt`（各 1 文件）。
- **职责**：rt05 = `[existing]` 空 + 3 候选（A `增量学习`/`k-1`/`s-1`；B `持续学习`/别名`增量学习`/`None`/`s-2`；C `incremental learning`/别名`增量学习`/`None`/`s-3`）；rt06 = `[existing]` 空 + 2 候选（A `刻意练习`/`k-1`/`s-1`，定义含「有效/必须」；B `刻意练习`/`k-2`/`s-2`，定义含「但是/并非/反例」）。行式格式 `label|canonical|aliases|type|difficulty|definition|source_id|kp_id`。
- **关键签名**：无代码；纯数据文件。
- **行数上限**：0 行 Rust（每文件 ≤12 行数据）。
- **验证**：`ls fixtures/kp/rt05 fixtures/kp/rt06`；`cat fixtures/kp/rt05/case.txt`；`grep -c '|' fixtures/kp/rt05/case.txt fixtures/kp/rt06/case.txt`；`git status --short fixtures/`；`git diff --stat -- fixtures/web fixtures/docs fixtures/images fixtures/kp/expected`。
- **判据**：两目录各 1 个 `case.txt`；字段 8 列、`type` ∈ 四值、`difficulty` ∈ `1..=5`；rt05 三条 `source_id` 互异（`s-1/s-2/s-3`）、B/C 别名含 `增量学习`；rt06 两条 `kp_id` 互异（`k-1/k-2`）；`git status` 仅此 2 文件新增；`fixtures/web|docs|images` 与 T-15 `kp/expected` 零 diff；**不得由被测实现生成、不得为凑断言改夹具/阈值**。

### 4.3 `tests/kpm.rs` 匹配组 14 例（≤150）

- **文件**：`crates/sc-tools/tests/kpm.rs`（新增，本步写入匹配段）。
- **职责**：输入契约、比较键、四类判据、分数复算、备选与全序。
- **关键签名**：`kpm_match_args_options_reject`、`kpm_match_empty_duplicate_reject`、`kpm_match_invalid_value_reject`、`kpm_match_empty_existing_all_new`、`kpm_match_compare_key_equivalence_idempotent`、`kpm_match_alias_definition_overlap`、`kpm_match_scope_isolated`、`kpm_match_class_same`、`kpm_match_class_related`、`kpm_match_class_conflicting`、`kpm_match_class_new_priority`、`kpm_match_no_marker_no_conflict`、`kpm_match_score_recompute`、`kpm_match_alternatives_top5_ordering`。
- **行数上限**：≤150（累计 ≤150）。
- **验证**：`cargo test -p sc-tools --offline --test kpm kpm_match_`；`cargo test -p sc-tools --offline --test kpm -- --list | grep -c '^kpm_match_'`；`wc -l crates/sc-tools/tests/kpm.rs`。
- **判据**：14 passed；选项越界 ≥8 组（`0`/`21`、阈值 `1001`、倒置 `600/900`、`snapshot_id` 缺失）全 `invalid_option` + `field`；空候选 `empty_candidates`、重复 `kp_id`/`(kp_id,source_id)` → `duplicate_id`、6 组非法值 → `invalid_value`；比较键等价 **12/12**、幂等 **50/50**；四值封闭、`unknown_class=0`、`unknown_reason=0`；C1–C8 逐条 `diff=0`；`alternatives ≤5` 且同分 `kp_id` 升序；`spurious_conflict=0`；`decisions_out=0`（失败用例）。

### 4.4 `tests/kpm.rs` 解析 / 降级 / 契约 / 确定性 16 例（累计 ≤312）

- **文件**：`crates/sc-tools/tests/kpm.rs`（追加）。
- **职责**：RT-05/06 合并与冲突、related 边、决策记录、快照原子性与入参不可变、撤销三类、降级截断、字段封闭、错误复用与脱敏、无 ID/hash、确定性 100 次、并发 8 线程、性能 2 例（`#[ignore]`）。
- **关键签名**：`kpm_resolve_rt05_merge_three_sources`、`kpm_resolve_rt06_conflicting_edge`、`kpm_resolve_related_edge`、`kpm_resolve_decision_log_reason`、`kpm_resolve_snapshot_atomic_input_immutable`、`kpm_resolve_undo_restore`、`kpm_resolve_undo_twice_exhausted`、`kpm_resolve_undo_concurrent_once`、`kpm_degrade_limits_truncate`、`kpm_contract_fields_closed`、`kpm_error_reuse_detail_clamped`、`kpm_no_id_hash_persist`、`kpm_determinism_100`、`kpm_concurrency_8`、`#[ignore] kpm_perf_p95_budget`、`#[ignore] kpm_perf_memory`。
- **行数上限**：累计 ≤312（本步 ≤162）。
- **验证**：`cargo test -p sc-tools --offline --test kpm`；`cargo test -p sc-tools --offline --test kpm -- --list | grep -c '^kpm_'`；`grep -c '#\[ignore\]' crates/sc-tools/tests/kpm.rs`；`wc -l crates/sc-tools/tests/kpm.rs`。
- **判据**：16 passed / 2 ignored（本文件合计 **30 例 = 28 + 2**）；RT-05：`kps_delta=1`、目标 `kp_id=k-1` 唯一、`sources.len()=3` 互异、`actions` 含 1 `create`+2 `merge`、`decisions ≥3` 且 `empty_reason=0`；RT-06：`kps_delta=1`、两侧 `kp_id` 不同、`edges` 恰 1 条 `conflicting`、`source_ids` 无交集；撤销：`restore_eq=true`、二次 `Err(undo_exhausted)` 且 `state_unchanged=true`、并发 2 线程恰 1 `Ok`+1 `Err`；`partial_actions=0`、`input_mutated=false`、`truncated` 5 组命中、`detail ≤33` 码位；`runs=100 identical=true`、`concurrency_identical=true`、`panic_count=0`。

### 4.5 组 4 全量门

- **文件**：无改动；**上限** 0 行。
- **职责**：全量编译/运行、三类前缀计数、`tests` 预算、夹具只读核对。
- **关键签名**：无。
- **行数上限**：0 行改动。
- **验证**：`cargo test -p sc-tools --no-run --offline`；`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^kpm_'`；同上 `'^tlk_'`、`'^tl_'`；`wc -l crates/sc-tools/tests/{support/mod.rs,support/kpm.rs,kpm.rs}`；`git status --short fixtures/`；`git diff --stat -- crates/sc-tools/tests/tl_*.rs crates/sc-tools/tests/tlk.rs crates/sc-tools/tests/support/kp.rs`。
- **判据**：`--no-run` 与全量均退出 0；**86 passed / 0 failed / 6 ignored**；`kpm_`=**30**、`tlk_`=29、`tl_`=33；新增 `tests` **409 ≤420**（`support/mod.rs` 只计 +1，存量 1,262 不并入）；`fixtures/` 仅 `kp/rt05`、`kp/rt06` 新增；T-14/T-15 测试文件零 diff。

## 6. 组 5 · 验收（4 步）

依赖组 4；代码预算不变（488/409）；组判据：`KPM-A-02…A-14` 全满足或如实登记未通过项。

### 5.1 格式门、clippy 与全量回归

- **文件**：`crates/sc-tools/{src,tests}/**`；**上限** 0 行改动。
- **职责**：workspace 格式、`sc-tools` 全 target `-D warnings`、全量测试、两道脚本门。
- **关键签名**：无新增。
- **验证**：`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`；`cargo test -p sc-tools --offline`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`。
- **判据**：五条退出 0；`86 passed / 0 failed / 6 ignored`；无 `dead_code`/`missing_docs`/`unwrap_used` 警告；`passed=9 failed=0 unlisted=0 stale=0 allowed=21 actual=21`；hygiene `passed=8 failed=0 checked=6 entries=9 violations=0`。

### 5.2 用例计数与行数预算

- **文件**：无改动；**上限** 0 行。
- **职责**：`--list` 三类前缀计数、`src`/`tests`/`lib.rs` 行数核对。
- **关键签名**：无。
- **验证**：`cargo test -p sc-tools --offline -- --list | grep -c '^kpm_'`；同上 `'^tlk_'`、`'^tl_'`；`wc -l crates/sc-tools/src/{lib.rs,kpm/*.rs}`；`wc -l crates/sc-tools/src/{lib.rs,kpm/*.rs} | tail -1`；`wc -l crates/sc-tools/tests/{support/mod.rs,support/kpm.rs,kpm.rs} | tail -1`；`cargo test -p sc-tools --offline -- --list | grep -c '^kpm_' --`；`grep -c '#\[ignore\]' crates/sc-tools/tests/kpm.rs`。
- **判据**：`kpm_`=**30**、非 ignore **28 ≥24**、`tlk_`=29、`tl_`=33；`kpm/` = **488 ≤500**、含 `lib.rs` 新增 ≤492 ≤500；`tests` 新增 **409 ≤420**；单文件不超各卡上限（`mod 48/types 122/rules 56/match 116/merge 94/snapshot 52`）。

### 5.3 RT-05/06 与确定性、并发、性能取证

- **文件**：只读 `fixtures/kp/{rt05,rt06}`；**上限** 0 行代码。
- **职责**：RT-05 四项 / RT-06 三项逐项取证；确定性 100 次与 8 线程并发；两例性能手工执行并按「命令/实测/target/verdict」四列记录；F4 召回单列「未验证」。
- **关键签名**：无。
- **验证**：`cargo test -p sc-tools --offline kpm_resolve_rt05_ -- --nocapture`；`cargo test -p sc-tools --offline kpm_resolve_rt06_ -- --nocapture`；`cargo test -p sc-tools --offline kpm_resolve_undo_ -- --nocapture`；`cargo test -p sc-tools --offline kpm_determinism_100 kpm_concurrency_8 -- --nocapture`；`cargo test -p sc-tools --release kpm_perf_ -- --ignored --nocapture`；`git status --short fixtures/`。
- **判据**：RT-05 `kps_delta=1`/`kp_source_count=3`/`decisions ≥3` 理由非空/1 `create`+2 `merge` **4/4**；RT-06 `kps_delta=1`/`edge_type=conflicting`/`source_ids` 无交集 **3/3**；撤销 `restore_eq=true` + 二次 `Err(kpm.undo_exhausted)` + 状态不变；`runs=100 identical=true`、`concurrency_identical=true`、`panic_count=0`；`kpm_match_p95_ms ≤25`、`peak_extra_mib ≤8`、`snapshots_held ≤1`（参考机未固定则只打印实测并按 `KPM-E-02` 如实登记）；**召回 ≥70% 与 G2 口径记「未验证（无金标、无模型）」，不得用夹具结果冒充召回率**。

### 5.4 `report.md`、`todo.md` 第 72 行与终验复跑

- **文件**：`docs/specs/sc_tools/kp_match/report.md`（新增）、`docs/todo.md` 第 **72** 行（1 行）；**上限** 0 行代码。
- **职责**：按 T-15/T-16 `report.md` 结构写（结论 / 门禁 / 交付物与行数 / `KPM-A-01…14` 逐项 / 偏差与口径差 / 验收口径 / 回滚 / 状态）；回填 T-17 状态与进度；复跑 G-01…G-14。
- **关键签名**：无。
- **行数上限**：`report.md` ≈100 行、`todo.md` 1 行。
- **验证**：`grep -n '| T-17 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_tools/kp_match/report.md`；G-01…G-14 复跑；`git status --short`。
- **判据**：T-17 仍在**第 72 行**且 diff 仅该行；报告每条「通过」附命令原文与数字，按「本机实测 / 仅静态断言 / 未验证」分列；`KPM-A-11` 用四列；`KPM-A-13` 明写 `src 488≤500`、`tests 409≤420`、`kpm_ 30`（非 ignore 28）；偏差至少登记 `D-17-01`（复用 `kp_normalize`）、`D-17-06`（共享别名通道）、`D-17-09`（related B 通道）；复跑与 5.1–5.3 一致；无允许清单外新增文件。

## 7. 验收口径（不阻塞交付）

1. **参考机 p95**：本机非 4 核/8 GB，`kpm_perf_*` 只打印实测，`KPM-A-11` 按四列如实登记，不据此判「通过」。
2. **召回率**：F4「冲突识别召回 ≥70%」与 G2 口径无金标、无模型 → 「未验证」，不得用 RT-06 夹具结果冒充。
3. **夹具冻结**：`fixtures/kp/{rt05,rt06}/case.txt` 一次性冻结，禁止由被测实现生成或为凑断言修改；`git diff fixtures/` 非空即失败。
4. **存量预算**：`sc-tools` 存量 `src 1,198`/`tests 1,262` 不在本任务修复范围；只判 T-17 新增 488/409。
5. **事实差**：design §0.2 记 `lib.rs=18`、`support/mod.rs=92` 系 T-15 前基线，实测 **24/94**；本任务以实测为基线并在报告登记。

## 8. 验收命令清单（14 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-tools --offline` | 86 passed / 0 failed / 6 ignored |
| G-04 | `--list \| grep -c '^kpm_'`；`tlk_`/`tl_` | 30（28 非 ignore）；29/33 |
| G-05 | `wc -l`（`src/{lib,kpm/*}`、`tests/{support/mod,support/kpm,kpm.rs}`） | 488≤500（含 lib ≤492）、409≤420 |
| G-06 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21` |
| G-07 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0 checked=6 entries=9 violations=0` |
| G-08 | 五条 `grep`（网络/模型、写盘/持久化、时钟、ID/hash、第二套归一） | 均 0 行 |
| G-09 | `cargo tree -p sc-tools --edges normal --depth 1`；禁止路径 `git diff --stat` | 内部 5 / 外部 0；空输出 |
| G-10 | `cargo test -p sc-tools --release kpm_perf_ -- --ignored --nocapture` | 2 例执行并打印 p95 / peak / snapshots |
| G-11 | `cargo test -p sc-tools --offline kpm_resolve_rt05_ kpm_resolve_rt06_ kpm_resolve_undo_` | RT-05 4/4、RT-06 3/3、撤销 3/3 |
| G-12 | `cargo test -p sc-tools --offline kpm_determinism_100 kpm_concurrency_8` | `identical=true`、`panic_count=0` |
| G-13 | `ls fixtures/kp/rt05 fixtures/kp/rt06`；`git status --short fixtures/` | 2 个 `case.txt`；仅 `kp/` 新增 |
| G-14 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | 删 `src/kpm/` 后 `git restore crates/sc-tools/src/lib.rs`；`cargo check` | `lib.rs`=24；`pub mod kpm` 命中 0；check 退出 0 |
| R-02 | 删 `tests/kpm.rs`、`tests/support/kpm.rs`、`fixtures/kp/`；`git restore tests/support/mod.rs` | `kpm_`=0；`tl_`=33、`tlk_`=29；`fixtures/` 干净 |

> 计数口径：验收门禁 **14 条**（G-01…G-14）；回滚 **2 条**（R-01/R-02）单列。回滚顺序：先删测试/夹具 → 再删代码与 `lib.rs`。

## 9. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `crates/sc-tools/src/kpm/`；`git restore crates/sc-tools/src/lib.rs` | `wc -l src/lib.rs`=24；`grep -c 'pub mod kpm'`=0；check 退出 0 |
| 测试 | 删除 `tests/kpm.rs`、`tests/support/kpm.rs`；`git restore tests/support/mod.rs` | `--list \| grep -c '^kpm_'`=0；`tl_`=33、`tlk_`=29 |
| 夹具 | 删除 `fixtures/kp/`（仅本任务新增；T-15 `kp/expected` 若存在须保留） | `git status --short fixtures/` 干净；`fixtures/web/docs/images` 未动 |
| 依赖/门禁 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`scripts/**` 均零改） | G-06/G-07 指纹不变；`checked=6` |
| 文档 | 删除 `report.md`；`docs/todo.md` 第 72 行回「未开始 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无