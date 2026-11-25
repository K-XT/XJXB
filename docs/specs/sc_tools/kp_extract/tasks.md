# T-15 任务清单（`kp_extract`）

> 输入：`docs/specs/sc_tools/kp_extract/spec.md`（584 行；52 `TLK-E` / 12 `TLK-A` / 14 `TLK-Q` 全采信推荐 A）、`design.md`（800 行；`src 439≤450`、`tests 396≤400`、29 例）。
> 只读上游：`docs/specs/sc_tools/{spec,design,tasks,report}.md`、`docs/specs/sc_parser/spec.md` §6.2–6.6、`docs/specs/sc_core_domain/spec.md` §5.1/§6.1、`docs/development.md` §7 RT-04、`docs/todo.md` 第 70 行、`crates/sc-tools/{src,tests}`。
> 本文只做**任务规划**：不写实现代码、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate。
> 规模：**5 组 / 21 步 / ≤300 行**；`src 439≤450`、`tests 396≤400`、用例 **29**（≥20，前缀 `tlk_`）。

## 0. 执行口径

### 口径 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-tools/src/kp/{mod,normalize,extract,typemap,difficulty}.rs` | 行数见 0.2；`mod.rs` 内含 `pub mod rules` 单点规则表 |
| 允许追加 | `crates/sc-tools/src/lib.rs` | **仅 +4 行**：`pub mod kp;` + `pub use kp::{…}`；保留原 3 行 `//!` |
| 允许新增 | `crates/sc-tools/tests/{support/kp.rs,tlk_args.rs,tlk_norm.rs,tlk_candidate.rs,tlk_merge.rs,tlk_type.rs,tlk_difficulty.rs,tlk_degrade.rs,tlk_outcome.rs,tlk_determinism.rs,tlk_rt04.rs,tlk_perf.rs}` | 行数见 0.2 |
| 允许追加 | `crates/sc-tools/tests/support/mod.rs` | **仅 1 行** `pub mod kp;`，其余 92 行不动 |
| 允许新增 | `fixtures/kp/expected/{tech_blog,indie_blog,media_column,forum_qna,wiki_entry}.json` | 人工冻结金标，24 条；运行期只读 |
| 允许新增 | `docs/specs/sc_tools/kp_extract/report.md` | 组 4 验收报告 |
| 允许回填 | `docs/todo.md` **第 70 行** | 仅状态与进度列 |
| 禁止 | `crates/sc-tools/Cargo.toml`、`Cargo.lock`、根 `Cargo.toml` | 零 diff；依赖 5 内部 / 0 外部 |
| 禁止 | `scripts/scverify/contracts.py`、`scripts/check_repo_hygiene.py`、`scripts/verify_deps.py` | 零 diff；`CONTRACT_SHA256` 不变；`checked=6` 不返工 |
| 禁止 | T-14 的 `ToolName`/`ToolArgs`/`ToolOutcome`/`ToolResult`/`invoke`、`tests/tl_*.rs`、既有 `support` 符号 | 33 例与 9 字段契约不变 |
| 禁止 | `docs/specs/**`（除本文件与 `report.md`）、`fixtures/web/`、`fixtures/docs/`、其它 crate | 冲突只登记 |
| 禁止引入 | `serde`/`serde_json`/`regex`/`jieba`/`sha2`/`thiserror`/`tempfile`/`reqwest` | 含 dev-dependencies；归一/截断自实现 |

### 口径 0.2 预算（硬）

- **`src` 439 ≤ 450**（T-15 新增）：`mod 155 + normalize 50 + extract 160 + typemap 40 + difficulty 30 + lib +4`；单文件 ≤160；T-14 既有 595 行不改、不计入。
- **`tests` 396 ≤ 400**（T-15 新增）：`support/kp 65 + args 30 + norm 34 + candidate 42 + merge 28 + type 32 + difficulty 24 + degrade 36 + outcome 22 + determinism 22 + rt04 38 + perf 22 + mod +1`。
- **用例 29**：`args 2 / norm 4 / candidate 4 / merge 2 / type 3 / difficulty 2 / degrade 4 / outcome 2 / determinism 2 / rt04 2 / perf 2`；全部 `tlk_` 前缀；`perf` 2 例 `#[ignore]`。
- **T-14 教训（`report.md:43`）**：存量 `tests 771>500` 不由本任务修复；本任务只判新增 396，不把 1167 作为失败依据，也不删改 T-14 用例。

### 口径 0.3 固化口径（8 条，唯一表）

| 项 | 口径 |
| --- | --- |
| 输入 | 唯一入口 `pub fn kp_extract(document: &ParseDocument, options: &KpExtractOptions) -> KpExtractOutcome`；不接 `ToolResult`/`&[u8]`/URL |
| 失败结构 | 复用 `ToolError`/`ToolErrorSource`；失败码仅 `parse.invalid_option`、`parse.empty_input`；`source=Tool` |
| 警告码 | `kp.*` 七码仅出现在 `warnings[].code`，绝不作 `Err` 码 |
| 类型/难度 | `KpType` 四值（`SC-E-14`）、`Difficulty` `1..=5`（`SC-E-15`）；不新增 `Fact`/`Formula` |
| 契约版本 | `pub const KP_EXTRACT_CONTRACT_VERSION: u32 = 1`，与 `TOOL_CONTRACT_VERSION` 独立 |
| T-14 集成 | **不新增** `ToolName` 变体、`ToolArgs` 变体、`invoke` 分支；注册归 T-20 |
| 归一 | 仅作比较键，输出保留原文；`sc-core::text` 为 `pub(crate)`，不声称复用 |
| 用例隔离 | `tlk_` 前缀；`tl_` 保持 33；`tests/support/mod.rs` 仅 +1 行 |

### 口径 0.4 组链与中间态

1. 组链固定：组 0 → 1 → 2 → 3 → 4，不跳组、不并行改写同一文件。
2. 组 1–2 **每步** `cargo check -p sc-tools --all-targets` 退出 0。**如实标注**：组 1 与 2.1–2.4 尚未被 `mod kp` 引用，`check` 只证明既有面不回归；语法级自检用 `rustfmt --edition 2021 --check`，**不记作"已编译通过"**；2.5 接线后才做首轮真实编译门。
3. 组 2.1–2.4 预期 `dead_code`/`never used`（未接线），2.5 后必须归零；不得用 `#[allow(dead_code)]` 掩盖。
4. `check_repo_hygiene` 全程预期绿（`sc-tools` 已在骨架期集合外），不据此判失败、不改脚本。

## 1. 组 0 · 前置只读（1 步）

组判据：基线命令输出与卡内一致并记入执行记录；**0 行改动**。
### 0.1 基线只读核对（0 行改动）
- **文件**：只读 `kp_extract/{spec,design}.md`、`crates/sc-tools/{src/lib.rs,Cargo.toml}`、`tests/support/mod.rs`、`tests/*.rs`、`scripts/{check_repo_hygiene.py,scverify/contracts.py}`、`fixtures/`、`docs/todo.md`。
- **上限**：0 行改动。
- **职责**：锁定 HEAD/工作区/文档 sha256、`lib.rs` 18 行、`support/mod.rs` 92 行、`tl_` 33 例、5 条内部边 0 外部包、骨架期集合 6 项（不含 `sc-tools`）、`fixtures/kp` 不存在、白名单无 `T-15`。
- **签名**：无（本步不写代码）。
- **验证**：`git log --oneline -1`；`git status --short`；`shasum -a 256 docs/specs/sc_tools/kp_extract/{spec,design}.md`；`wc -l crates/sc-tools/src/lib.rs crates/sc-tools/tests/support/mod.rs`；`cargo test -p sc-tools --offline -- --list | grep -c '^tl_'`；`sed -n '17p' scripts/check_repo_hygiene.py`；`grep -c 'T-15' scripts/scverify/contracts.py`；`ls fixtures/kp 2>/dev/null || true`。
- **判据**：`lib.rs=18`、`support/mod.rs=92`、`tl_=33`；第 17 行差集含 `sc-tools`（`checked=6`）；`T-15` 命中 0；`fixtures/kp` 不存在；工作区仅本 `tasks.md` 未提交改动。

## 2. 组 1 · normalize + typemap + difficulty（4 步）

依赖组 0；预算 120（50+40+30）；组判据：三步各 `cargo check` 退出 0（未接线口径见 0.4-2）、`rustfmt --check` 通过，三文件 ≤120，无网络/写盘/时钟/失败面关键字。
### 1.1 `src/kp/normalize.rs`（新增，≤50 行）
- **文件**：`crates/sc-tools/src/kp/normalize.rs`；**上限** ≤50。
- **职责**：全半角统一、逐 `char` 大小写折叠、Unicode 空白折叠、符号白名单、`char` 边界截断、`detail` 压 32+`…`；只产比较键，不改输出原文。
- **签名**：`pub(crate) fn normalize(input: &str) -> String`；`pub(crate) fn truncate_chars(input: &str, max_chars: usize) -> &str`；`pub(crate) fn clamp_detail(input: &str) -> String`；内部 `fold_fullwidth`/`fold_case`/`collapse_whitespace`/`keep_symbols`。
- **验证**：`wc -l crates/sc-tools/src/kp/normalize.rs`；`rustfmt --edition 2021 --check crates/sc-tools/src/kp/normalize.rs`；`grep -nE '&text\[\.\.|as_bytes\(\)\[|String::truncate' crates/sc-tools/src/kp/normalize.rs`；`grep -n 'char_indices().nth' crates/sc-tools/src/kp/normalize.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤50；`char_indices().nth` ≥1 且作为唯一截断原语；字节下标/`String::truncate` 命中 0；`NFKC`/`unicode_normalization`/`to_uppercase` 命中 0；`KEEP_SYMBOLS` 从 `super::rules` 引用、不在本文件重定义（规则表 2.2 落地）；check 退出 0。

### 1.2 `src/kp/typemap.rs`（新增，≤40 行）
- **文件**：`crates/sc-tools/src/kp/typemap.rs`；**上限** ≤40。
- **职责**：按 6 行短路表产出**原始类型字符串**与信号；兜底 `Concept`+`type_defaulted`；不持有关键词表副本。
- **签名**：`pub(crate) fn map_type(haystack: &str, source: CandidateSource) -> (&'static str, Option<KpSignal>)`；内部 `matches_any` 引用 `super::rules::TYPE_TABLE`。
- **验证**：`wc -l crates/sc-tools/src/kp/typemap.rs`；`grep -c 'TYPE_TABLE' …/typemap.rs`；`grep -nE 'Fact|Formula|keyword_score|tf|idf' …/typemap.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤40；`TYPE_TABLE` 引用 1 处、无第二份关键词字面量；`Fact`/`Formula`/`tf`/`idf` 命中 0；优先级 `Case>Method>Tool>Concept` 由表序保证；check 退出 0。

### 1.3 `src/kp/difficulty.rs`（新增，≤30 行）
- **文件**：`crates/sc-tools/src/kp/difficulty.rs`；**上限** ≤30。
- **职责**：基础 2 + 标题层级/代码公式/列表规模/提升降低词四项调整；夹到 `1..=5`；返回所用信号。
- **签名**：`pub(crate) fn compute(raw: &str, ctx: &DifficultyCtx) -> (u8, Vec<KpSignal>)`；`pub(crate) fn clamp_difficulty(value: i16) -> u8`；`pub(crate) struct DifficultyCtx { heading_level: Option<u8>, is_code: bool, list_run_len: usize }`。
- **验证**：`wc -l crates/sc-tools/src/kp/difficulty.rs`；`grep -n 'clamp' …/difficulty.rs`；`grep -nE 'Instant::now|SystemTime::now|hash|rand' …/difficulty.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤30；`clamp_difficulty` 恰 1 处且区间字面量为 `1..=5`；提升/降低词只引用 `rules` 常量、首次命中只应用一次；无时钟/随机/哈希；check 退出 0。

### 1.4 组 1 编译与静态门
- **文件**：`crates/sc-tools/src/kp/{normalize,typemap,difficulty}.rs`；**上限** 三文件合计 ≤120。
- **职责**：语法级自检 + 关键字检索 + 预算核对（未接线，见 0.4-2）。
- **签名**：无新增。
- **验证**：`rustfmt --edition 2021 --check crates/sc-tools/src/kp/*.rs`；`wc -l crates/sc-tools/src/kp/{normalize,typemap,difficulty}.rs | tail -1`；`grep -rnE 'std::net|std::fs|File::|Instant::now|unwrap\(|expect\(|panic!|unreachable!' crates/sc-tools/src/kp`；`cargo check -p sc-tools --all-targets`。
- **判据**：`rustfmt` 退出 0；≤120；检索 0 行（`unwrap` 无例外）；check 退出 0；`lib.rs` 仍 18 行（未接线）。

## 3. 组 2 · extract + mod + lib 接线（5 步）

依赖组 1；预算 319（155+160+4）；组判据：五步各 `cargo check` 退出 0，2.5 后 `never used=0`、`src` 合计 439、`lib.rs` ≤22，公开面自洽。
### 2.1 `src/kp/mod.rs` 类型段（新增，≤95 行）
- **文件**：`crates/sc-tools/src/kp/mod.rs`；**上限** 本步 ≤95（合计 ≤155）。
- **职责**：公开常量与 9 个值类型；`KpCandidate` 恰 8 字段；`KpExtractOutcome` 类型层互斥；内部 `CandidateSource`。
- **签名**：`pub const KP_EXTRACT_CONTRACT_VERSION: u32 = 1`；`DEFAULT_MAX_CANDIDATES=50`；`DEFAULT_MAX_QUOTE_CHARS=2_000`；`pub struct KpExtractOptions`（`Default`）；`pub enum KpSignal`（9 变体 + `as_str`）；`pub struct KpCandidate`（8 字段）；`pub enum KpWarningCode`（7 变体 + `as_str`）；`pub struct KpExtractWarning`/`KpExtractWarnings`/`KpExtractStats`（6 字段）/`KpExtractResult`/`pub enum KpExtractOutcome`；`pub(crate) enum CandidateSource`。
- **验证**：`grep -n 'pub struct KpCandidate' -A 10 crates/sc-tools/src/kp/mod.rs`；`sed -n '/pub enum KpSignal/,/^}/p' crates/sc-tools/src/kp/mod.rs | grep -c '^    [A-Z]'`；`grep -nE 'ToolResult|KpId|SourceId|content_hash|Ulid|serde' crates/sc-tools/src/kp/mod.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤95；`KpCandidate` 恰 8 字段；`KpSignal` 9 变体（`spec §6.2-8` 写 0–8 项，按设计 §2.3.2 记口径差）、`KpWarningCode` 7 变体；`KP_EXTRACT_CONTRACT_VERSION=1`；禁用字段命中 0；每个公开项 `///` 写明副作用/幂等/部分输出/全局状态；check 退出 0。

### 2.2 `src/kp/mod.rs` 规则表段（累计 ≤155 行）
- **文件**：`crates/sc-tools/src/kp/mod.rs`；**上限** 累计 ≤155。
- **职责**：`pub mod rules` 单点登记——符号白名单、别名引导词、6 行类型表、8 项定义谓词、难度提升/降低词、公式标记、上限常量（复用 `sc_core::knowledge`）、来源→块类型映射。
- **签名**：`pub const KEEP_SYMBOLS: [char; 7]`；`pub const ALIAS_LEADS: [&str; 7]`；`pub const DEFINITION_PREDICATES: [&str; 8]`；`pub const TYPE_TABLE: [TypeRule; 6]`；`pub const DIFFICULTY_BOOST/REDUCE: [&str; 5]`；`pub const FORMULA_MARKERS: [char; 8]`；`pub const ALIAS_LIMIT=20`、`ALIAS_CHARS=100`；`pub fn warning_code_str(KpWarningCode) -> &'static str`。
- **验证**：`grep -n 'pub mod rules' crates/sc-tools/src/kp/mod.rs`；`grep -c 'pub const' …/mod.rs`；`grep -nE 'serde|regex|jieba|sha2' crates/sc-tools/src/kp`；`grep -n 'MAX_CANONICAL_NAME_CHARS\|MAX_QUOTE_CHARS' crates/sc-tools/src/kp/mod.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：累计 ≤155；规则项合计 **59 ≤64**（符号 7 + 引导词 7 + 谓词 8 + 类型表 6×2 + 难度 5+5 + 公式 8 = 52，加 7 个警告码 = 59）；上限只引用 `sc_core::knowledge` 常量、不复制数值；常量 `UPPER_SNAKE_CASE`；check 退出 0。

### 2.3 `src/kp/extract.rs` 入口与扫描（新增，≤95 行）
- **文件**：`crates/sc-tools/src/kp/extract.rs`；**上限** 本步 ≤95（合计 ≤160）。
- **职责**：入口签名、校验顺序 V-1→V-2→V-4、按块顺序扫描 5 类信号、规范名/定义/别名生成、候选草稿（含 `block_index`/来源/列表连续长度）。
- **签名**：`pub fn kp_extract(document: &ParseDocument, options: &KpExtractOptions) -> KpExtractOutcome`；内部 `validate_options`/`scan_blocks`/`canonical_of`/`definition_of`/`aliases_of`/`quote_of`；`struct Draft`。
- **验证**：`grep -n 'pub fn kp_extract' -A 6 crates/sc-tools/src/kp/extract.rs`；`grep -nE 'ToolResult|&\[u8\]|url:|String\)' …/extract.rs`；`grep -nE 'sort_by|blocks\.sort|confidence =|retain' …/extract.rs`；`grep -n 'for (block_index, block) in' …/extract.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤95；入口恰 2 形参且无 `ToolResult`/字节/URL；校验短路顺序正确、越界即 `Err` 不扫块；`enumerate` 生成索引；无排序/改写块/重算置信度；check 退出 0。

### 2.4 `src/kp/extract.rs` 收口（累计 ≤160 行）
- **文件**：`crates/sc-tools/src/kp/extract.rs`；**上限** 合计 ≤160。
- **职责**：同文档合并（最小索引 + 并集）、类型/难度接线与非法值丢弃、字段超限降级、候选截断、警告排序/上限、统计装配、两个 `#[doc(hidden)]` 测试缝。
- **签名**：内部 `merge_duplicates`/`apply_limits`/`assemble`；`#[doc(hidden)] pub fn kp_extract_validate_outputs(raw_type: &str, raw_difficulty: u8) -> Result<(KpType, Difficulty), KpWarningCode>`；`#[doc(hidden)] pub fn kp_extract_validate_index(blocks_len: usize, block_index: usize) -> Result<(), KpWarningCode>`。
- **验证**：`grep -n 'fn merge_duplicates\|fn apply_limits\|fn assemble' crates/sc-tools/src/kp/extract.rs`；`grep -nE 'Kp::try_new|Kp::validate|Ulid|content_hash|db\.|redb' crates/sc-tools/src/kp/extract.rs`；`grep -nE 'duration|elapsed|Instant' crates/sc-tools/src/kp/extract.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤160；合并取最小 `block_index`、别名/信号并集去重；`occurrences = candidates_out + candidates_dropped + duplicates_merged`；`truncated` 覆盖候选/字段/警告三类；`Err` 不携带候选/统计；无 ID/hash/存储/计时；check 退出 0。

### 2.5 `src/lib.rs` 接线 + 组 2 编译门
- **文件**：`crates/sc-tools/src/lib.rs`；**上限** ≤22（18+4）；`src` 合计 ≤439。
- **职责**：追加 `pub mod kp;` 与 `pub use kp::{kp_extract, KP_EXTRACT_CONTRACT_VERSION, KpCandidate, …};`；不改 T-14 导出与 3 行 `//!`。
- **签名**：仅 `mod`/`pub use` 声明，无新函数体。
- **验证**：`git diff crates/sc-tools/src/lib.rs`；`wc -l crates/sc-tools/src/lib.rs`；`grep -n '^pub mod kp;\|^pub use kp' crates/sc-tools/src/lib.rs`；`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`；`wc -l crates/sc-tools/src/{lib.rs,kp/*.rs} | tail -1`；`cargo check -p sc-tools --all-targets`。
- **判据**：`lib.rs ≤22` 且 `diff` 仅 4 行新增；`git diff` 中 `ToolName`/`ToolArgs`/`invoke` 命中 0；`never used=0`；`src` 合计 439≤450；check 退出 0（**首轮真实编译**）；`KP_EXTRACT_CONTRACT_VERSION` 可从 crate 根访问。

## 4. 组 3 · 测试支撑与 29 例（6 步）

依赖组 2；预算 396 / 29 例；组判据：`cargo test -p sc-tools --no-run` 退出 0，58 passed / 0 failed / 4 ignored，`--list` 中 `tlk_`=29、`tl_`=33，`tests` 新增 ≤396。
### 3.1 `tests/support/kp.rs` + `mod.rs` 1 行（≤65 行）
- **文件**：`crates/sc-tools/tests/support/kp.rs`（新增）、`tests/support/mod.rs`（+1）；**上限** ≤65 + 1。
- **职责**：内存构造 `ParseDocument` 与七类块、连续列表、结果摘要、金标 JSON 子集读取（无 `serde`）；复用既有 `fixtures_root()`。
- **签名**：`pub fn doc_from_blocks(Vec<Block>) -> ParseDocument`；`pub fn h(level: u8, text: &str) -> Block`、`p`/`li`/`q`/`code(Option<&str>, &str)`；`pub fn li_run(n: usize, text: &str) -> Vec<Block>`；`pub fn kp_digest(&KpExtractOutcome) -> String`；`pub fn read_expected(name: &str) -> Vec<Vec<KpExpectedEntry>>`。
- **验证**：`git diff crates/sc-tools/tests/support/mod.rs`；`grep -n '^pub mod kp;$' crates/sc-tools/tests/support/mod.rs`；`grep -nE 'std::fs::write|File::create|tempfile|serde|reqwest' crates/sc-tools/tests/support/kp.rs`；`cargo test -p sc-tools --no-run`。
- **判据**：`mod.rs` 仅 1 行新增且内容为 `pub mod kp;`；无写盘/网络/第三方解析；`kp_digest` 只 `format!("{outcome:?}")`；编译通过。

### 3.2 `tlk_args.rs`（2 例 / ≤30）+ `tlk_norm.rs`（4 例 / ≤34）
- **文件**：`tests/tlk_args.rs`、`tests/tlk_norm.rs`；**上限** 30 / 34（累计 130）。
- **职责**：选项越界与空文档拒绝；四类归一、字符边界截断、符号白名单（别名先抽）。
- **签名**：`tlk_args_option_bounds_rejected`、`tlk_args_empty_document_rejected`、`tlk_norm_fullwidth_halfwidth`、`tlk_norm_case_whitespace`、`tlk_norm_symbol_whitelist`、`tlk_norm_idempotent_50`。
- **验证**：`cargo test -p sc-tools --offline --test tlk_args`；`cargo test -p sc-tools --offline --test tlk_norm`；`cargo test -p sc-tools --offline --test tlk_args -- --list | grep -c '^tlk_'`。
- **判据**：6 passed；≥8 组越界（0/201/`usize::MAX`、0/2001、组合）全部 `parse.invalid_option` + `field` 名；`blocks=[]` 与 `text=" \n\t"` 均 `parse.empty_input`；全半角/大小写/空白成对等价；`C++/C#/node.js/A/B/R&D` 5/5；幂等 50/50；`utf8_valid=4/4`。

### 3.3 `tlk_candidate.rs`（4 例 / ≤42）+ `tlk_merge.rs`（2 例 / ≤28）
- **文件**：`tests/tlk_candidate.rs`、`tests/tlk_merge.rs`；**上限** 42 / 28（累计 200）。
- **职责**：5 类来源与规范名/定义/别名/引用；同文档合并开/关、跨文档不合并。
- **签名**：`tlk_candidate_five_sources`、`tlk_candidate_canonical_rules`、`tlk_candidate_alias_signals`、`tlk_candidate_block_index_quote`、`tlk_merge_same_document`、`tlk_merge_disabled_no_cross`。
- **验证**：`cargo test -p sc-tools --offline --test tlk_candidate`；`cargo test -p sc-tools --offline --test tlk_merge`。
- **判据**：6 passed；5 类各 2 例、规范名 5/5 逐字一致（200/201 各 1）；别名三来源 6/6、>20 项保留前 20 + 告警；`block_index < len` 100%、`quote` 非空；3 处同术语 → 1 条、`duplicates_merged=2`；`merge_duplicates=false` → 3 条；两次独立调用互不影响、`content_hash` 命中 0。

### 3.4 `tlk_type.rs`（3 例 / ≤32）+ `tlk_difficulty.rs`（2 例 / ≤24）
- **文件**：`tests/tlk_type.rs`、`tests/tlk_difficulty.rs`；**上限** 32 / 24（累计 256）。
- **职责**：类型四值封闭、6 行映射 12/12、兜底可见、非法类型丢弃；难度 1–5、6 组复算、非法 0/6 丢弃。
- **签名**：`tlk_type_closed_mapping`、`tlk_type_defaulted_visible`、`tlk_type_invalid_dropped`、`tlk_difficulty_range_rules`、`tlk_difficulty_invalid_dropped`。
- **验证**：`cargo test -p sc-tools --offline --test tlk_type`；`cargo test -p sc-tools --offline --test tlk_difficulty`。
- **判据**：5 passed；类型 4/4、映射 12/12、`unknown_type=0`；兜底 `Concept` + `type_defaulted` 信号 + 1 条 `kp.type_defaulted`；`Fact`/`concept` 注入丢弃 2/2；难度全 ∈{1..5}、6 组复算 `diff=0`、0/6 丢弃 2/2。

### 3.5 `tlk_degrade.rs`（4 例 / ≤36）+ `tlk_outcome.rs`（2 例 / ≤22）
- **文件**：`tests/tlk_degrade.rs`、`tests/tlk_outcome.rs`；**上限** 36 / 22（累计 314）。
- **职责**：无候选 `Ok`、字段/候选/警告截断与统计同步、变异输入不 panic；`Err` 互斥、8 字段封闭、`detail` 脱敏。
- **签名**：`tlk_degrade_no_candidate_ok`、`tlk_degrade_field_limits`、`tlk_degrade_truncation_stats`、`tlk_degrade_no_panic_matrix`、`tlk_outcome_err_exclusive`、`tlk_outcome_fields_closed_eight`。
- **验证**：`cargo test -p sc-tools --offline --test tlk_degrade`；`cargo test -p sc-tools --offline --test tlk_outcome`。
- **判据**：6 passed；纯导航文本 → `Ok` 空列表 + 1 条 `kp.no_candidate`；200/201、4000/4001、2000/2001、21 别名、101 字符别名 5 组逐条一致；截断统计 6/6；1,000 组变异 `panic_count=0`；`partial_on_fail=0`、候选 8 字段穷尽解构、`detail` ≤33 码位、失败码 ⊆ `parse.*`。

### 3.6 `tlk_determinism.rs`（2 / ≤22）+ `tlk_rt04.rs`（2 / ≤38）+ `tlk_perf.rs`（2 / ≤22）+ 组 3 全量门
- **文件**：`tests/tlk_determinism.rs`、`tests/tlk_rt04.rs`、`tests/tlk_perf.rs`；**上限** 22 / 38 / 22（累计 396）。
- **职责**：100 次逐字节、8 线程一致；RT-04 5 篇结构 + 金标召回/精确/别名；p95 与无第二缓冲（`#[ignore]`）。
- **签名**：`tlk_determinism_100_runs`、`tlk_determinism_8_threads`、`tlk_rt04_five_docs_structure`、`tlk_rt04_gold_metrics`、`#[ignore] tlk_perf_p95_budget`、`#[ignore] tlk_perf_no_second_buffer`。
- **验证**：`cargo test -p sc-tools --no-run`；`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^tlk_'`；`cargo test -p sc-tools --offline -- --list | grep -c '^tl_'`；`wc -l crates/sc-tools/tests/{support/kp.rs,tlk_*.rs} | tail -1`。
- **判据**：`--no-run` 退出 0；**58 passed / 0 failed / 4 ignored**；`tlk_`=29、`tl_`=33；新增 `tests` 396≤400；`runs=100 identical=true`、8 线程 `panic_count=0`；5 篇 `per_doc_in_range=5/5`、`empty_canonical=0`、`unknown_type=0`、`dup_in_doc=0`；金标（若已冻结）`recall≥0.60`/`precision≥0.70`/`alias≥0.50`，未冻结则本步记「金标未就绪」交由 4.4；2 例标 `ignored`。

## 5. 组 4 · 验收、报告与回填（5 步）

依赖组 3；代码预算不变（439/396）；组判据：G-01…G-14 全满足或如实登记未通过项。
### 4.1 格式门与 clippy
- **文件**：`crates/sc-tools/{src,tests}/**`；**上限** 0 行改动。
- **职责**：workspace 格式检查与 `sc-tools` 全 target `-D warnings`。
- **签名**：无新增。
- **验证**：`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`。
- **判据**：两条退出 0；无 `dead_code`/`unwrap_used` 警告；`rules`/`normalize`/`typemap`/`difficulty` 均已被使用。

### 4.2 全量测试、用例计数与行数预算
- **文件**：无改动；**上限** 0 行。
- **职责**：跑全量、统计两类前缀、核对 `src`/`tests` 预算。
- **签名**：无。
- **验证**：`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^tlk_'`；`cargo test -p sc-tools --offline -- --list | grep -c '^tl_'`；`wc -l crates/sc-tools/src/{lib.rs,kp/*.rs} | tail -1`；`wc -l crates/sc-tools/tests/{support/mod.rs,support/kp.rs,tlk_*.rs} | tail -1`。
- **判据**：58 passed / 0 failed / 4 ignored；`tlk_`=29、`tl_`=33；`src` 439≤450；`tests` 新增 396≤400（`support/mod.rs` 只计 +1，T-14 存量 771 不并入判定）。

### 4.3 依赖、卫生与静态取证
- **文件**：无改动；**上限** 0 行。
- **职责**：依赖白名单/指纹、卫生门、四条静态检索、依赖树、禁止路径零 diff、夹具只读。
- **签名**：无。
- **验证**：`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`；`grep -rnE 'std::net|reqwest|ureq|TcpStream|lookup_host' crates/sc-tools/src/kp`；`grep -rnE 'std::fs|File::|OpenOptions|tempfile' crates/sc-tools/src/kp`；`grep -rnE 'Instant::now|SystemTime::now' crates/sc-tools/src/kp`；`grep -rnE 'Ulid|KpId|SourceId|content_hash|redb|db\.|tool\.' crates/sc-tools/src/kp`；`cargo tree -p sc-tools --edges normal --depth 1`；`git diff --stat -- Cargo.toml Cargo.lock crates/sc-tools/Cargo.toml scripts/scverify/contracts.py scripts/check_repo_hygiene.py`；`git status --short fixtures/`。
- **判据**：`passed=9 failed=0`、`unlisted=0 stale=0`、指纹不变；hygiene `passed=8 failed=0 entries=9 checked=6 violations=0`；四条检索 0 行；内部 5 条 / 外部 0；禁止路径空 diff；`fixtures/` 仅 `kp/expected` 新增、运行期无写。

### 4.4 RT-04 语料、金标与人工评分 + 性能取证
- **文件**：`fixtures/kp/expected/*.json`（只读使用）；**上限** 0 行代码。
- **职责**：5 篇代理语料现算、金标 24 条核验、三项指标与分布打印、人工评分如实登记、性能两例手工执行。
- **签名**：无。
- **验证**：`cargo test -p sc-tools --offline --test tlk_rt04 -- --nocapture`；`ls fixtures/kp/expected`；`grep -c 'canonical_name' fixtures/kp/expected/*.json`；`cargo test -p sc-tools --release tlk_perf_ -- --ignored --nocapture`。
- **判据**：5 文件名齐（`tech_blog`/`indie_blog`/`media_column`/`forum_qna`/`wiki_entry`）；金标合计 24 条 ≥20，`recall≥0.60`/`precision≥0.70`/`alias≥0.50` 逐项打印；类型 ≥3 类、难度 ≥3 取值；`kp_extract_p95_ms` 与 `peak_extra_mib≤4`/`oom=false` 原样记录；人工评分未执行 → 报告写「未验证」，不得以金标冒充；金标缺失 → 记「未验证」并按 `TLK-E-52` 判「部分通过」，**不改门槛**。

### 4.5 `report.md`、`todo.md` 第 70 行与终验复跑
- **文件**：`docs/specs/sc_tools/kp_extract/report.md`（新增约 100 行）、`docs/todo.md` 第 70 行（1 行）；**上限** 0 行代码。
- **职责**：按 T-14 `report.md` 结构写（结论 / 门禁 / 交付物与行数 / `TLK-A-01…12` 逐项 / 偏差与口径差 / 验收口径 / 回滚 / 状态）；回填 T-15 状态与进度；复跑 G-01…G-13。
- **签名**：无。
- **验证**：`grep -n '| T-15 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_tools/kp_extract/report.md`；G-01…G-13 复跑。
- **判据**：T-15 仍在**第 70 行**且 diff 仅该行；报告中每条「通过」都有命令原文与数字，按「本机实测 / 仅静态断言 / 未验证」分列；`TLK-A-10` 用「实测 / target / budget / verdict」四列；`TLK-A-11` 明写 `src 439≤450`、`tests 新增 396≤400`、用例 29；复跑结果与 4.1–4.4 一致；无允许清单外新增文件。

## 6. 验收口径（不阻塞交付）

1. **参考机 p95**：本机非 4 核/8 GB，`tlk_perf_*` 只打印实测，`TLK-A-10` 按四列如实登记，不据此判「通过」。
2. **代理语料**：`fixtures/web/` 5 篇为唯一代理，报告须注明「代理语料」（`TLK-G-09`）。
3. **人工评分**：无评分流水，未执行即「未验证」（`TLK-G-08`），不得用金标或规则结果冒充。
4. **T-14 存量**：`tests 771>500` 不在本任务修复范围；若 T-15 新增 >400，`TLK-A-11` 判未通过并登记实测。
5. **口径差**：`spec §6.2-8` 的 `signals 0–8` 与设计的 9 变体不一致，按设计 9 变体实现并在报告登记差异。

## 7. 验收命令清单（14 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-tools --offline` | 58 passed / 0 failed / 4 ignored |
| G-04 | `--list \| grep -c '^tlk_'` 与 `grep -c '^tl_'` | 29 与 33 |
| G-05 | `wc -l`（`src/{lib,kp/*}`、`tests/{support/*,tlk_*}`） | 439≤450、新增 396≤400 |
| G-06 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0` |
| G-07 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`、`checked=6 entries=9 violations=0` |
| G-08 | 四条 `grep`（网络/写盘/时钟/ID+`tool.`） | 均 0 行 |
| G-09 | `cargo tree -p sc-tools --edges normal --depth 1` + 禁止路径 `git diff --stat` | 内部 5 / 外部 0；空输出 |
| G-10 | `cargo test -p sc-tools --offline --test tlk_rt04` | 5/5 篇；`per_doc_in_range=5/5` |
| G-11 | `ls fixtures/kp/expected` + `grep -c canonical_name` | 5 文件、24 条 ≥20 |
| G-12 | 人工评分记录（5 篇 × ≥20 条） | 有记录则报接受率；无则「未验证」 |
| G-13 | `cargo test -p sc-tools --release tlk_perf_ -- --ignored --nocapture` | 2 例执行并打印 p95 / peak |
| G-14 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | 删 `src/kp/` 后 `git restore crates/sc-tools/src/lib.rs`；`cargo check` | `lib.rs`=18、check 退出 0 |
| R-02 | 删 `tests/tlk_*.rs`+`support/kp.rs`，`git restore tests/support/mod.rs` | `tlk_`=0、`tl_`=33 |

> 计数口径：实现与取证门禁 **14 条**（G-01…G-14）；回滚 **2 条**（R-01/R-02）单列。

## 8. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `crates/sc-tools/src/kp/`；`git restore crates/sc-tools/src/lib.rs` | `lib.rs=18`；R-01 |
| 测试 | 删除 `tests/tlk_*.rs`、`tests/support/kp.rs`；`git restore tests/support/mod.rs` | R-02 → `tlk_`=0、`tl_`=33 |
| 夹具 | 删除 `fixtures/kp/`；不触碰 `fixtures/web/`、`fixtures/docs/` | `git status --short fixtures/` 为空 |
| 依赖/门禁 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`contracts.py`/`check_repo_hygiene.py` 均未改） | G-09 空输出；`checked=6` |
| 文档 | 删除 `report.md`；`docs/todo.md` 第 70 行回「未开始 `[□□□□□□□□□□]` 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无