# T-16 任务清单（`sc-index` 检索索引首个切片）

> 输入：`docs/specs/sc_index/spec.md`（734 行；74 `IDX-E` / 14 `IDX-A` / 18 `IDX-Q` 全采信推荐 A / 10 `IDX-G`）、`design.md`（795 行；`src 598≤600`、`tests 490≤500`、36 例、7 个 `idx_*` 文件）。
> 只读上游：`docs/specs/sc_tools/kp_extract/{tasks,report}.md`（T-15 卡模式与预算超额教训）、`docs/specs/workspace_skeleton/spec.md` §5.2.1-3/§5.5.1-7、`docs/development.md` §4.1/§4.2、`docs/todo.md` 第 71 行、`crates/sc-index/{src/lib.rs,Cargo.toml}`、`scripts/{scverify/contracts.py,check_repo_hygiene.py,verify_deps.py}`、`deny.toml`、`fixtures/`。
> 本文只做**任务规划**：不写 `.rs`、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate；规模 **6 个编号组（组 0 前置 + 实质 5 组）/ 22 步 / ≤300 行**；`src 598≤600`、`tests 490≤500`、用例 **36**（前缀 `idx_`，7 个测试文件）。

## 0. 执行口径

### 口径 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-index/src/{api,rules,normalize,tokenize,inverted,score}.rs` | 行数见 0.2；仅 `.rs`（L1） |
| 允许改写 | `crates/sc-index/src/lib.rs` | **3 → 13 行**：3 行 `//!` + 2 行属性 + 6 行 `pub mod`/`mod`；**禁 `pub use`**（`BUSINESS_KEYWORDS` 含 `"use "`） |
| 允许追加 | `crates/sc-index/Cargo.toml` | **仅 +1 行** `jieba-rs`；不加 `[dev-dependencies]`/`[features]` |
| 允许变更 | `Cargo.lock` | 仅 `jieba-rs` 及传递包 |
| 允许追加 | `scripts/scverify/contracts.py` | **仅** `EXTERNAL_DEPENDENCY_WHITELIST` 追加 28 条（`owner_task="T-16"`）；`EXPECTED_*`/`FROZEN_CONTRACT_SHA256`/分层规则零改 |
| 允许新增 | `crates/sc-index/tests/{support/mod.rs,idx_build.rs,idx_norm.rs,idx_tokenize.rs,idx_search.rs,idx_contract.rs,idx_eval.rs,idx_perf.rs}` | 7 个 `idx_` 文件；行数见 0.2 |
| 允许新增 | `fixtures/index/{5 篇}.txt`、`fixtures/index/expected/queries.json` | 一次性派生并冻结，此后只读（L6 允许 `.txt`/`.json`） |
| 允许新增 | `docs/specs/sc_index/tasks.md`、`report.md` | 本文与组 5 报告 |
| 允许回填 | `docs/todo.md` 第 **71** 行 | 仅状态与进度列 |
| 禁止 | `scripts/check_repo_hygiene.py`、`scripts/verify_deps.py`、根 `Cargo.toml`、`deny.toml` | 零 diff（`deny.toml` 仅 `R-6` 例外 ≤1 条） |
| 禁止 | `sc-parser`/`sc-tools` 类型、`tests/tl_*`/`tlk_*`、`sc-tools/tests/support/*`、`fixtures/web/`、`fixtures/kp/` | 依赖矩阵与用例隔离 |
| 禁止引入 | `serde`/`serde_json`/`anyhow`/`thiserror`/`sha2`/`regex`/`tokio`/`reqwest` | 唯一直接外部依赖 `jieba-rs` |

### 口径 0.2 预算（硬）

- **`src` 598 ≤ 600**：`lib 13 + api 165 + rules 96 + normalize 74 + tokenize 96 + inverted 96 + score 58`；余量 **2 行**。
- **`tests` 490 ≤ 500**：`support 62 + build 82 + norm 70 + tokenize 56 + search 96 + contract 58 + eval 52 + perf 14`；余量 **10 行**。
- **用例 36**：`build 7 / norm 6 / tokenize 5 / search 8 / contract 6 / eval 3 / perf 1`；全部 `idx_` 前缀；`perf` 1 例 `#[ignore]`。
- **T-15 教训**（`report.md` §1/§3）：T-15 实测 `src 621>450`、`tests 489>400` 判未通过。本任务余量极薄，超限只能**同文件压缩**（合并同构分支/删临时变量），**不得删断言、不得把业务写进 `lib.rs`、不得改阈值**；仍超限按 `IDX-E-72`/`IDX-A-13` 记「未通过」并附实测。

### 口径 0.3 固化口径（11 条，唯一表）

| 项 | 口径 |
| --- | --- |
| 术语 | 沿用 `design.md` §0：`Hit`（非 `SearchHit`）、`BuildOptions`（非 `IndexBuildOptions`）、`Index::query`（非 `search`） |
| 输入 | 仅 `&[IndexDoc{doc_id,text,terms}]` + `&Query{text?,terms,top_k}`；不接 `ParseDocument`/`KpCandidate`/`&[u8]`/URL |
| 依赖 | `jieba-rs = { version = "=0.11.0", default-features = false, features = ["default-dict"] }`；唯一直接外部依赖 |
| 白名单 | **28 条 = 1 direct + 27 transitive**；以 `cargo metadata` **packages 全集**（含 target 超集）为准，只加不改 |
| 失败结构 | 自有 `IndexError{code,field,detail}`；6 码 `idx.invalid_doc/invalid_option/empty_query/duplicate_doc/limit_exceeded/rules_invalid` |
| 警告码 | `idx.term_dropped`/`idx.query_truncated` 仅 `Ok`；`Err.code` ∩ 警告码 = ∅；≤200 条 |
| 归一 | `N(s)=trim(collapse(keep(lower(collapse(fold_width(s))))))` + `KEEP_SYMBOLS` 7 项，与 T-15 逐字符等价；术语映射为本任务新增层 |
| 分词 | CJK 段 `jieba.cut(s,false)` 精确模式 + 非 CJK 段 ASCII 扫描（实测 jieba 把 `-`/`.`/空格拆开，单通道不满足 `IDX-E-28`） |
| 字段通道 | `text` → `text`（`w'=1`）；`terms` → `canonical`（`w'=10`）；`alias`/`tag` 位保留但无输入通道（恒 `false`）；`idx_field_weight_order` 判 **2/2**，缺口登记 `D-16-01` |
| 入口 | `lib.rs` 13 行；4 个 `pub mod` + 2 个私有 `mod`；无 `use `/`pub use`/业务关键字 |
| 用例隔离 | `idx_` 前缀；`tl_` 保持 33、`tlk_` 保持 29；不复用 `sc-tools/tests/support` 与 `fixtures/kp/` |

### 口径 0.4 组链与中间态

1. 组链固定：0 → 1 → 2 → 3 → 4 → 5，不跳组、不并行改写同一文件。
2. **入口随步增长**：2.1 起每步在 `lib.rs` 追加本条目的 `pub mod`/`mod`，使 `cargo check` 真实编译该文件（T-15 的「未接线空转」不再重演）；3.3 达 13 行终态。
3. 2.1 的 `Index::{build,build_with,query}` 为**占位实现**（返回 `Err(InvalidOption)`/`Ok(空)`，注释 `// 3.3 接线前占位`）；3.3 替换后 `grep -c "接线前占位"` 必须为 0，占位不得进入组 4。
4. 组 1–3 每步 `cargo check -p sc-index --all-targets --offline` 退出 0；2.1–3.2 允许 `dead_code`/`never used`（已声明未调用），3.3 后必须归零，**不得用 `#[allow(dead_code)]` 掩盖**。

## 1. 组 0 · 前置只读（1 步）

组判据：基线输出与卡内一致并记入执行记录；**0 行改动**。

### 0.1 基线只读核对（0 行改动）

- **文件**：只读 `sc_index/{spec,design}.md`、`crates/sc-index/{src/lib.rs,Cargo.toml}`、`scripts/{scverify/contracts.py,check_repo_hygiene.py,verify_deps.py}`、`deny.toml`、`fixtures/`、`docs/todo.md`。
- **上限**：0 行改动。
- **职责**：锁定 HEAD/工作区、入口骨架（3 行、外部 0）、`jieba-rs` 缓存、白名单基线、`CONTRACT_SHA256`、门禁基线、`tl_`/`tlk_` 计数、`fixtures/index` 缺失。
- **签名**：无（本步不写代码）。
- **验证**：`git rev-parse --short HEAD`；`git status --short`；`wc -l crates/sc-index/src/lib.rs`；`grep -c 'jieba' crates/sc-index/Cargo.toml`；`ls ~/.cargo/registry/cache/*/jieba-rs-0.11.0* 2>/dev/null`；`grep -c 'ExternalDependency(' scripts/scverify/contracts.py`；`grep -c 'owner_task="T-16"' scripts/scverify/contracts.py`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`；`cargo test -p sc-tools --offline -- --list | grep -c '^tlk_'`；同上 `'^tl_'`；`ls fixtures/index 2>/dev/null || echo absent`。
- **判据**：HEAD `2570b3d`；`lib.rs=3`；`Cargo.toml` 无 `jieba`、外部依赖 0；`jieba-rs-0.11.0` 缓存命中 **≥1**（为 0 → 记环境缺口，按 `design §2.7.4` 宿主机 `cargo fetch` 一次后回 `--offline`）；白名单基线**实测记录**（`grep` 计 116 条含重名，`design §0.2` 记 115 条/114 不重名，以脚本为准）；`T-16` 命中 0；`passed=9 failed=0` 且 `CONTRACT_SHA256` 原文记录；hygiene `passed=8 checked=6 violations=0`；`tlk_=29`、`tl_=33`；`fixtures/index` 不存在；工作区仅本 `tasks.md` 未提交。

## 2. 组 1 · 依赖与白名单（3 步）

依赖组 0；组判据：`cargo check` 退出 0、`verify_deps` 三零、门禁零改、`CONTRACT_SHA256` 不变。

### 1.1 `cargo add jieba-rs`（Cargo.toml +1 / lock）

- **文件**：`crates/sc-index/Cargo.toml`（+1 行）、`Cargo.lock`；**上限** 1 行 + lock。
- **职责**：pin `=0.11.0`、关默认 feature、只开 `default-dict`（内嵌词典、零运行时 IO、零外部路径）。
- **签名**：`jieba-rs = { version = "=0.11.0", default-features = false, features = ["default-dict"] }`。
- **验证**：`cargo add jieba-rs@=0.11.0 --no-default-features --features default-dict -p sc-index --offline`（不支持则直接 Edit 依赖行后 `cargo metadata --offline`）；`git diff crates/sc-index/Cargo.toml`；`cargo check -p sc-index --offline`。
- **判据**：依赖行与签名逐字一致；无 `[dev-dependencies]`/`[features]`；`git diff --stat` 仅 `Cargo.toml`/`Cargo.lock`；`cargo check` 退出 0。

### 1.2 `cargo metadata` 复核 37 包

- **文件**：0 行改动；**上限** 0。
- **职责**：确认依赖闭包 **37** 包（含 target 超集）、直接外部仅 `jieba-rs`、9 成员/21 边不变。
- **签名**：无。
- **验证**：`cargo metadata --format-version 1 --offline`；`cargo tree -p sc-index --edges normal,build --prefix none | sort -u | wc -l`；`cargo tree -p sc-index --edges normal,build --target all --prefix none | sort -u | wc -l`；`cargo tree -p sc-index --edges normal --depth 1`；`cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys;print(len(json.load(sys.stdin)['packages']))"`。
- **判据**：tree **36**、`--target all` **37**（差额 `r-efi` 仅 UEFI target）；直接外部集合 = `{jieba-rs}`；workspace 成员 **9**、允许边 **21**（`allowed=21 actual=21`）。

### 1.3 `contracts.py` 28 条登记 + 三门复核

- **文件**：`scripts/scverify/contracts.py`（**仅** `EXTERNAL_DEPENDENCY_WHITELIST` 追加 28 条）；**上限** 28 条（约 112 行），其余零改。
- **职责**：1 条 direct + 27 条 transitive，全部 `owner_task="T-16"`；按 metadata name 集合覆盖，只加不改。
- **签名**：`ExternalDependency(name="jieba-rs", version="=0.11.0", license="MIT", owner_task="T-16", kind="direct")`；27 条传递用裸版本号：`jieba-macros`、`bytecount`、`dary_heap`、`hashbrown`、`allocator-api2`、`foldhash`、`equivalent`、`include-flate`/`-codegen`/`-compress`、`libflate`/`libflate_lz77`、`rle-decode-fast`、`adler32`、`no_std_io2`、`zstd`/`zstd-safe`/`zstd-sys`、`cc`、`jobserver`、`find-msvc-tools`、`pkg-config`、`shlex`、`proc-macro-error3`/`-attr3`、`getrandom`、`r-efi`。
- **验证**：`grep -c 'owner_task="T-16"' scripts/scverify/contracts.py`；`grep -c 'ExternalDependency(' scripts/scverify/contracts.py`；`grep -c 'kind="direct"' scripts/scverify/contracts.py`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`；`cargo deny check licenses advisories bans sources`；`git diff --stat -- scripts/ Cargo.toml deny.toml`。
- **判据**：`T-16`=**28**、`ExternalDependency(`=基线+28、`kind="direct"`=基线+1；`passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21`；hygiene `checked=6 violations=0`；`deny` 退出 0（`bytecount` SPDX 异常时按 `R-6` 仅加 1 条 exceptions 并在报告登记）；`git diff` 只命中 `contracts.py`/`crates/sc-index/Cargo.toml`/`Cargo.lock`；根 `Cargo.toml`、`deny.toml`、`check_repo_hygiene.py`、`verify_deps.py` 零 diff；`CONTRACT_SHA256` 与 0.1 一致。

## 3. 组 2 · 基础层（4 步）

依赖组 1；本组预算 431（`api 165 + rules 96 + normalize 74 + tokenize 96`）+ `lib 13`；组判据：四步各 `cargo check -p sc-index --all-targets --offline` 退出 0，`src` ≤444，无网络/写盘/时钟/环境读取/失败面关键字。

### 2.1 `src/api.rs` 类型与门面（新增，≤165 行）

- **文件**：`crates/sc-index/src/api.rs`；`lib.rs` 追加 `pub mod api;`；**上限** ≤165。
- **职责**：13 个公开类型 + 契约版本 + `Index` 门面；字段封闭（`Hit` 4 字段、`Fields` 4 位、`SearchStats` 4 计数、`IndexError` 3 字段）。
- **签名**：`IndexDoc{doc_id,text,terms}`、`Query{text:Option,terms,top_k}`、`BuildOptions{limits,stopwords,synonyms,tokenizer}`（`Default`）、`Hit{doc_id,score,matched_terms,fields}`、`Fields{text,canonical,alias,tag}`、`SearchStats{docs_indexed,terms_indexed,query_tokens,hits_out}`、`Warning{code,detail}`、`WarningCode{TermDropped,QueryTruncated}`、`SearchResult{hits,warnings,stats,truncated}`、`IndexError{code,field,detail}`、`IndexErrorCode`（6 变体 + `as_str`）、`Field`（9 变体 + `as_str`）、`pub type IndexOutcome`、`pub const IDX_CONTRACT_VERSION: u32 = 1`；`Index::{build,build_with,query,len,is_empty,terms_indexed,contract_version}`。
- **验证**：`wc -l crates/sc-index/src/api.rs`；`grep -c 'pub struct\|pub enum\|pub const\|pub type' crates/sc-index/src/api.rs`；`grep -nE 'ParseDocument|KpCandidate|ToolResult|&\[u8\]|from_url|from_html|from_path' crates/sc-index/src/api.rs`；`grep -nE 'impl Default for Index|Index::new' crates/sc-index/src/api.rs`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤165；13 类型 + 门面 7 方法；6 码/9 `Field`；`Index` 无 `Default`/`new`；禁用类型/入口命中 0；每个 pub 项 `///` 写明副作用/幂等/部分输出/全局状态；占位实现带 `// 3.3 接线前占位` 且无 `unwrap`/`expect`/`panic!`；check 退出 0。

### 2.2 `src/rules.rs` 单点规则表（新增，≤96 行）

- **文件**：`crates/sc-index/src/rules.rs`；`lib.rs` 追加 `pub mod rules;`；**上限** ≤96。
- **职责**：上限/权重/BM25/词表/码的唯一登记点；表校验（项数、项长、目标已归一、无环）。
- **签名**：`Limits{max_docs,max_tokens_per_doc,max_token_chars}`（默认 100,000 / 20,000 / 64）；`STOPWORDS: &[&str]`（≤128）；`SYNONYMS: &[(&str,&str)]`（≤256）；`FIELD_WEIGHTS: [(&str,u16,u16);4]`（50/30/15/5 → w' 10/6/3/1）；`BM25_K1_MILLI=1200`、`BM25_B_MILLI=750`；`KEEP_SYMBOLS: [char;7]`；`MAX_QUERY_TOKENS=64`、`MAX_TOP_K=100`、`SCORE_CEIL=1_000_000`、`MAX_MATCHED_TERMS=8`、`MAX_WARNINGS=200`；`fn validate_rules(&BuildOptions)->Result<(),IndexError>`。
- **验证**：`wc -l`；`grep -n 'STOPWORDS\|SYNONYMS\|FIELD_WEIGHTS\|BM25_'`；`grep -n 'MAX_TAGS\|MAX_ALIAS_CHARS' crates/sc-index/src/rules.rs`；`grep -nE 'serde|regex|jieba|sha2|anyhow'`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤96；停用 ≤128、同义 ≤256、权重 4 行、符号 7 项、6+2 码齐全；`terms` 上限引用 `sc_core::{MAX_TAGS,MAX_ALIAS_CHARS}` **不复制数值**；同义目标须已归一且不再作左值（环 → `rules_invalid`）；无常量散落；check 退出 0。

### 2.3 `src/normalize.rs` 归一（新增，≤74 行）

- **文件**：`crates/sc-index/src/normalize.rs`；`lib.rs` 追加 `pub mod normalize;`；**上限** ≤74。
- **职责**：`N(s)` 5 步（全半角/大小写/空白/符号白名单/再折叠）、短语窗口键化、字符边界截断、`detail` 脱敏。
- **签名**：`pub fn n(s: &str) -> String`；`pub fn phrase_key(words: &[&str]) -> String`；`pub fn truncate_chars(s: &str, max: usize) -> &str`；`pub fn clamp_detail(s: &str) -> String`。
- **验证**：`wc -l`；`grep -n 'char_indices().nth'`；`grep -nE '&s\[\.\.|as_bytes\(\)\[|String::truncate'`；`grep -nE 'NFKC|unicode_normalization|to_uppercase'`；`grep -n 'KEEP_SYMBOLS'`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤74 且 `KEEP_SYMBOLS` 从 `rules` 引用不重定义；`char_indices().nth` ≥1 且为**唯一截断原语**，字节下标/`String::truncate` 命中 0；无 NFKC/大写折叠；`phrase_key` 去空格拼接；check 退出 0。

### 2.4 `src/tokenize.rs` 双通道分词（新增，≤96 行）

- **文件**：`crates/sc-index/src/tokenize.rs`；`lib.rs` 追加 `pub mod tokenize;`；**上限** ≤96。
- **职责**：`Tokenizer` 扩展点 + `JiebaTokenizer`（CJK 段精确模式、非 CJK 段 ASCII 扫描）；丢弃空白/标点/emoji/零宽；零分配切片。
- **签名**：`pub trait Tokenizer: Send + Sync + std::fmt::Debug { fn cut<'a>(&self, text: &'a str) -> Vec<&'a str>; fn name(&self) -> &'static str; }`；`pub struct JiebaTokenizer(Arc<Jieba>)`；`pub fn new() -> Self`；内部 `is_cjk`/`scan_ascii`。
- **验证**：`wc -l`；`grep -n 'pub trait Tokenizer'`；`grep -nE 'cut_for_search|add_word|try_add_word'`；`grep -nE 'std::thread|Instant::now|env::var|current_dir'`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤96；`cut<'a>` 返回值全部借用入参、不分配；CJK 只用 `cut(s,false)`；ASCII 词内允许 `+ # . _ - / &`、词尾裁到字母数字；`Tokenizer: Send+Sync`；无新词发现/搜索模式；check 退出 0。

## 4. 组 3 · 索引与评分（3 步）

依赖组 2；本组预算 154（`inverted 96 + score 58`）+ `lib` 收口；组判据：三步各 `cargo check -p sc-index --all-targets --offline` 退出 0，3.3 后 `src` = **598**、`lib.rs` = **13**、`never used=0`。

### 3.1 `src/inverted.rs` 倒排装配（新增，≤96 行）

- **文件**：`crates/sc-index/src/inverted.rs`；`lib.rs` 追加 `mod inverted;`；**上限** ≤96。
- **职责**：两阶段构建（先全量校验、再装配）、`DocMeta`/`TermEntry` SoA、key 字节序排序、`df`/`N`/`avg_len`/`total_tokens`。
- **签名**：`pub(crate) struct Snapshot { docs: Vec<DocMeta>, terms: Vec<TermEntry>, avg_len: u32, total_tokens: u64 }`；`DocMeta{doc_id:String,len:u32}`；`TermEntry{key:Box<str>,df:u32,doc:Vec<u32>,tf:Vec<u32>,flags:Vec<u8>}`；`pub(crate) fn build_snapshot(docs:&[IndexDoc], options:&BuildOptions, tk:&dyn Tokenizer)->Result<Snapshot,IndexError>`；内部 `validate_docs`/`assemble`。
- **验证**：`wc -l`；`grep -n 'fn validate_docs\|fn assemble'`；`grep -nE 'use crate::score|sc_score'`；`grep -nE 'unwrap\(|expect\(|panic!|unreachable!'`；`grep -nE 'Sc|原文|raw_text'`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤96；校验全部通过前不构造 `Snapshot`（`Err` 无半成品）；`key` 按 UTF-8 字节序、`df=postings.len()`、`avg_len=(total+N/2)/N`（N=0→0）；`flags` 4 位、不存原文/位置；**不 `use crate::score`**（与 3.2 解耦，常量经 `rules` 取）；无 `unwrap`/`expect`/`panic!`；check 退出 0。

### 3.2 `src/score.rs` 定点 BM25（新增，≤58 行）

- **文件**：`crates/sc-index/src/score.rs`；`lib.rs` 追加 `mod score;`；**上限** ≤58。
- **职责**：`idf_milli` 整数 ln、`norm_milli`、贡献累加、4 键全序、`top_k` 截断。
- **签名**：`pub(crate) fn idf_milli(n:u32, df:u32) -> u64`；`pub(crate) fn norm_milli(len:u32, avg:u32) -> u64`；`pub(crate) fn part(idf:u64, tf:u32, norm:u64) -> u64`；`pub(crate) fn total_order(a:&Hit,b:&Hit) -> std::cmp::Ordering`；`pub(crate) fn top_k(hits:&mut Vec<Hit>, k:usize)`。
- **验证**：`wc -l`；`grep -nE 'f32|f64|as f64|as f32'`；`grep -nE 'as u32|as u16'`；`grep -n 'fn total_order'`；`cargo check -p sc-index --all-targets --offline`。
- **判据**：≤58；全程 `u64`/`i128` 整数，无浮点；分数 `min(SCORE_CEIL)` 钳位、**无窄化 `as` 截断**；全序 = `score` 降序 → `doc_id` 字节序升序 → `matched_terms` 升序 → `doc_idx` 升序；`hits_out=hits.len()`、不补空位；check 退出 0。

### 3.3 `src/lib.rs` 接线 + 组 3 编译门

- **文件**：`crates/sc-index/src/lib.rs`（3 → **13** 行）；`api.rs`（替换占位为真实 `build`/`query`）；**上限** ≤13 + 占位删除。
- **职责**：6 个模块声明收口；`Index::build` 调 `inverted::build_snapshot`、`Index::query` 调 `score`；删除全部占位。
- **签名**：`pub mod api; pub mod rules; pub mod normalize; pub mod tokenize; mod inverted; mod score;`（+ 3 行 `//!` + 2 行属性 = 13）；`Index` 字段私有（`docs/terms/avg_len/total_tokens/tokenizer`）。
- **验证**：`wc -l crates/sc-index/src/lib.rs`；`git diff crates/sc-index/src/lib.rs`；`grep -nE '^(pub )?use |pub use' crates/sc-index/src/lib.rs`；`grep -nE 'struct |enum |impl |trait |const |static ' crates/sc-index/src/lib.rs`；`grep -c '接线前占位' crates/sc-index/src`；`wc -l crates/sc-index/src/*.rs | tail -1`；`cargo check -p sc-index --all-targets --offline 2>&1 | grep -c 'never used'`；`cargo test -p sc-index --no-run --offline`。
- **判据**：`lib.rs=13`；6 个模块声明、4 pub + 2 私有；`use `/`pub use`/业务关键字命中 0；占位注释 0；`never used=0`；`src` 合计 **598≤600**；`cargo check` 与 `--no-run` 均退出 0。

## 5. 组 4 · 测试（6 步）

依赖组 3；本组预算 490 / 36 例；组判据：`cargo test -p sc-index --no-run --offline` 退出 0，最终 `35 passed / 0 failed / 1 ignored`、`--list` 中 `idx_`=**36**、`tests`=490、`tl_`=33、`tlk_`=29 不变。

### 4.1 `tests/support/mod.rs` + `fixtures/index/` 派生（≤62 行 + 7 夹具文件）

- **文件**：`crates/sc-index/tests/support/mod.rs`（新增）；`fixtures/index/{tech_blog,indie_blog,media_column,forum_qna,wiki_entry}.txt`、`fixtures/index/expected/queries.json`（新增）；**上限** ≤62 行 Rust + 0 行入库脚本。
- **职责**：只读夹具路径、`IndexDoc` 构造、结果摘要（`format!("{r:?}")`，不引 `sha2`）、`fake_tokenizer`（按空白切分，支撑 8 组定点与 20,001 词项）、`jieba_tokenizer`、25 条金标极简 JSON 读取（不引 `serde`）。
- **签名**：`pub fn fixtures_root() -> PathBuf`；`pub fn read_text(rel:&str)->String`；`pub fn doc(id:&str,text:&str)->IndexDoc`；`pub fn doc_terms(id:&str,text:&str,terms:&[&str])->IndexDoc`；`pub fn search_digest(&SearchResult)->String`；`pub fn fake_tokenizer()->Arc<dyn Tokenizer>`；`pub fn jieba_tokenizer()->Arc<dyn Tokenizer>`；`pub fn load_queries()->Vec<(String,String)>`。
- **验证**：`wc -l crates/sc-index/tests/support/mod.rs`；`grep -nE 'serde|serde_json|reqwest|std::fs::write|File::create|tempfile'`；`ls fixtures/index fixtures/index/expected`；`python3 -c "import json;d=json.load(open('fixtures/index/expected/queries.json'));print(len(d))"`；`git status --short fixtures/`；`cargo test -p sc-index --no-run --offline`。
- **判据**：≤62；5 个 `.txt` + 1 个 `queries.json`；金标 **25** 条且每条形如 `{"query":…,"expected_doc":…}`、`expected_doc ∈ 5 文件名`；派生用一次性 `python3 - <<'PY'`（`html.parser` 去标签 + `re` 折叠空白），脚本不入库、不改 `scripts/**`；`fixtures/web/` 零 diff；`git status --short fixtures/` 仅 `index/` 新增；无写盘/网络/第三方解析；`--no-run` 退出 0。

### 4.2 `tests/idx_build.rs`（7 例，≤82 行）

- **文件**：`crates/sc-index/tests/idx_build.rs`；**上限** ≤82。
- **职责**：空/幂等/重复/失败原子/df 全量/重建替换/倒排形状。
- **签名**：`idx_build_empty`（E-20）、`idx_build_idempotent`（E-42，100 次摘要）、`idx_build_duplicate_doc`（E-43）、`idx_build_failure_atomic`（E-45）、`idx_df_full_scan`（E-41）、`idx_rebuild_replaces`（E-21/47）、`idx_index_shape_closed`（E-39）。
- **验证**：`cargo test -p sc-index --offline --test idx_build`；`wc -l`；`cargo test -p sc-index --offline --test idx_build -- --list | grep -c '^idx_'`。
- **判据**：7 passed；`build(&[])` → `Ok` 且 `len()=0`；`["a","a"]`/`["a","b","a"]` → `Err(duplicate_doc)` 且 `docs_indexed=0`；末条非法 → `Err` 无新快照（`partial_index=0`）；旧快照结果不变（`in_place_mutation=0`）；`raw_text_hits=0`。

### 4.3 `tests/idx_norm.rs`（6 例，≤70）+ `tests/idx_tokenize.rs`（5 例，≤56）

- **文件**：`tests/idx_norm.rs`、`tests/idx_tokenize.rs`；**上限** 70 / 56（本卡合计 126）。
- **职责**：全半角+大小写、符号+停用词、同义组、短语窗口、幂等 50、空丢弃；中文/英混/纯标点/确定性/上限截断。
- **签名**：`idx_norm_fullwidth_casefold`、`idx_norm_symbols_stopwords`、`idx_norm_synonym_groups`、`idx_norm_phrase_window`、`idx_norm_idempotent_50`、`idx_norm_empty_dropped`；`idx_tokenize_chinese`、`idx_tokenize_english_mixed`、`idx_tokenize_punct_only`、`idx_tokenize_deterministic_100`、`idx_tokenize_limits_truncate`。
- **验证**：`cargo test -p sc-index --offline --test idx_norm`；`--test idx_tokenize`；两个 `--list | grep -c '^idx_'`。
- **判据**：6 + 5 passed；`ＡＢＣ１２３=abc123`、`Machine=machine`、`Türkçe=türkçe`；`C++/C#/node.js/A/B/R&D` **5/5**；纯停用词 0 命中；`machine learning`/`机器学习`/`ML` 同键 **3/3**；幂等 **50/50**、`empty_key=0`；中文 `zh_tokens=4/4`；`sc-index T-16 1.0 node.js` **4/4**；`""`/空白/`"！？。"`/`"的 the of"` → 0 词项；20,001→20,000、65 字符丢弃、`utf8_valid=4/4`。

### 4.4 `tests/idx_search.rs`（8 例，≤96 行）

- **文件**：`crates/sc-index/tests/idx_search.rs`；**上限** ≤96。
- **职责**：空查询、空索引+无命中、top_k、查询形状与截断、命中字段、排序、8 组分数复算、字段权重顺序。
- **签名**：`idx_search_empty_query`、`idx_search_empty_index_no_hit`、`idx_search_topk_bounds`、`idx_query_shape_truncate`、`idx_hit_fields_closed`、`idx_sort_rule_stable`、`idx_score_recompute`、`idx_field_weight_order`。
- **验证**：`cargo test -p sc-index --offline --test idx_search`；`wc -l`。
- **判据**：8 passed；`text=""`/`terms=[]`/`"的 the"` → `Err(empty_query)`；空索引 → `Ok(hits=[])`、0 警告；`0/101/u16::MAX` → `Err`，`1/100` → `Ok` 且 `hits ≤ top_k`；65 词 → 前 64 + `truncated` + `query_truncated`；`.*`/`[` 当普通标点；命中 4 字段穷尽解构、`matched_terms ≤8` 升序；同分 `b/a/c` → `a,b,c`；**8 组定点逐条 `diff=0`**（经 `build_with`+`fake_tokenizer` 以 text 重复构造 `tf_eff`，不读私有字段）+ 100 次重算；字段权重 **2/2**（`terms` canonical > `text`，`D-16-01`）。

### 4.5 `tests/idx_contract.rs`（6 例，≤58 行）

- **文件**：`crates/sc-index/tests/idx_contract.rs`；**上限** ≤58。
- **职责**：输入非法、`terms` 上限降级、错误码+脱敏、结果/错误互斥、警告命名空间、词表单点来源。
- **签名**：`idx_doc_input_invalid`、`idx_terms_limit_warning`、`idx_error_code_detail_clamped`、`idx_outcome_exclusive`、`idx_warning_namespace`、`idx_rules_single_source`。
- **验证**：`cargo test -p sc-index --offline --test idx_contract`；`wc -l`。
- **判据**：6 passed；空/纯空白/129 字符/`\u{0}`/`\u{7f}`/1,048,577 字符 → `Err(invalid_doc)`；21 项 → 20 + `truncated`、空项/101 字符丢弃 + 2 警告且文档仍入索引；6 码 ×2 例 → `unknown_code=0`、500 字符入参 `detail ≤33` 码位；`mixed_state=0`/`partial_on_fail=0`；`Err.code` ∩ 警告码 = ∅、`warnings ≤200` 有序；词表一次读全、≤128/≤256、权重 4 行、无站点/夹具名。

### 4.6 `tests/idx_eval.rs`（3 例，≤52）+ `tests/idx_perf.rs`（1 例，≤14）+ 全量门

- **文件**：`tests/idx_eval.rs`、`tests/idx_perf.rs`；**上限** 52 / 14（tests 累计 490）。
- **职责**：全流程 100 次确定性、8 线程并发、25 条召回；性能 1 例 `#[ignore]`（query p95 + build p95 + peak）。
- **签名**：`idx_determinism_100`、`idx_concurrency_8`、`idx_recall_fixture_25`；`#[ignore] idx_perf_query_build`。
- **验证**：`cargo test -p sc-index --offline`；`cargo test -p sc-index --offline -- --list | grep -c '^idx_'`；`cargo test -p sc-tools --offline -- --list | grep -c '^tlk_'`；同上 `'^tl_'`；`wc -l crates/sc-index/tests/{support/mod.rs,idx_*.rs} | tail -1`；`git diff --stat -- crates/*/tests`。
- **判据**：`35 passed / 0 failed / 1 ignored`；`idx_`=**36**、`tlk_=29`、`tl_=33`；`tests` 合计 **490≤500**；`runs=100 identical=true`；8 线程 `mismatch=0`/`panic=0`；召回打印 `recall@3`/`top1`/`empty_hit`（门槛在 5.4 判）；`RUST_BACKTRACE` 下 `panic_count=0`；`crates/*/tests` diff 只含 `sc-index/tests`。

## 6. 组 5 · 验收与报告（5 步）

依赖组 4；代码预算不变（598/490）；组判据：`IDX-A-01…14` 全满足或如实登记未通过项。

### 5.1 格式门、clippy 与全量回归

- **文件**：无改动；**上限** 0 行。
- **职责**：workspace 格式、`sc-index` 全 target `-D warnings`、全量测试。
- **签名**：无。
- **验证**：`cargo fmt --all -- --check`；`cargo clippy -p sc-index --all-targets -- -D warnings`；`cargo test -p sc-index --offline`。
- **判据**：三条退出 0；`35 passed / 0 failed / 1 ignored`；无 `dead_code`/`missing_docs`/`unwrap_used` 警告；6 模块均被使用。

### 5.2 用例计数与行数预算

- **文件**：无改动；**上限** 0 行。
- **职责**：统计 `idx_` 与相邻前缀、核对 `src`/`tests` 预算与入口 13 行。
- **签名**：无。
- **验证**：`cargo test -p sc-index --offline -- --list | grep -c '^idx_'`；`wc -l crates/sc-index/src/{lib,api,rules,normalize,tokenize,inverted,score}.rs`；`wc -l crates/sc-index/src/*.rs | tail -1`；`wc -l crates/sc-index/tests/{support/mod.rs,idx_*.rs} | tail -1`；`wc -l crates/sc-index/src/lib.rs`。
- **判据**：`idx_`=36；`src`=598≤600；`tests`=490≤500；`lib.rs`=13≤15；单文件不超各卡上限。

### 5.3 依赖、卫生与 deny

- **文件**：无改动；**上限** 0 行。
- **职责**：白名单三零、卫生门、依赖树、静态四条检索、禁止路径零 diff。
- **签名**：无。
- **验证**：`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`；`cargo deny check licenses advisories bans sources`；`cargo tree -p sc-index --edges normal --depth 1`；`cargo metadata --no-deps --format-version 1 | python3 -c "import json,sys;print(len(json.load(sys.stdin)['packages']))"`；`grep -rnE 'std::net|reqwest|ureq|TcpStream|lookup_host' crates/sc-index/src`；`grep -rnE 'std::fs|File::|OpenOptions|tempfile|redb' crates/sc-index/src`；`grep -rnE 'Instant::now|SystemTime::now|env::var|current_dir' crates/sc-index/src`；`grep -rnE 'Ulid|KpId|SourceId|content_hash|embedding|vector|cosine' crates/sc-index/src`；`git diff --stat -- scripts/check_repo_hygiene.py scripts/verify_deps.py Cargo.toml deny.toml`。
- **判据**：`passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21`、`CONTRACT_SHA256` 与 0.1 一致；hygiene `passed=8 checked=6 violations=0`；`deny` 退出 0（例外 ≤1 条且已登记）；直接外部仅 `jieba-rs`、成员 9；四条检索均 0 行；禁止路径零 diff。

### 5.4 召回、确定性与性能取证

- **文件**：只读 `fixtures/index/`；**上限** 0 行代码。
- **职责**：25 条金标现算 `recall@3`/`top1`/`empty_hit`；性能 1 例手工执行；按「命令/实测/budget/verdict」四列记录。
- **签名**：无。
- **验证**：`cargo test -p sc-index --offline --test idx_eval idx_recall_fixture_25 -- --nocapture`；`cargo test -p sc-index --release idx_perf_ -- --ignored --nocapture`；`cargo test -p sc-index --offline --test idx_eval idx_determinism_100 -- --nocapture`；`git status --short fixtures/`。
- **判据**：`recall@3 ≥0.80`、`top1 ≥0.60`、`empty_hit=0`、25×4 次顺序一致；性能打印 `query_p95_ms ≤20`、`build_p95_ms ≤2,000`、`peak_extra_mib ≤64`（参考机未固定则只打印并按 `IDX-E-02` 登记）；未达 → 「部分通过」+ 实测，**不改金标/门槛**；结论注明「代理语料 5 篇」（`IDX-G-10`）。

### 5.5 `report.md`、`todo.md` 第 71 行与终验复跑

- **文件**：`docs/specs/sc_index/report.md`（新增）；`docs/todo.md` 第 **71** 行（1 行）；**上限** 0 行代码。
- **职责**：按 T-15 `report.md` 结构写（结论/门禁/交付物行数/`IDX-A-01…14` 逐项/偏差/验收口径/回滚/状态）；回填 T-16 状态与进度；复跑 `G-01…G-14`。
- **签名**：无。
- **验证**：`grep -n '| T-16 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_index/report.md`；`G-01…G-14` 复跑。
- **判据**：T-16 在**第 71 行**且 diff 仅该行；报告每条「通过」附命令原文与数字，按「本机实测/仅静态断言/未验证」分列；`IDX-A-11` 四列表；`IDX-A-13` 明写 `src 598≤600`、`tests 490≤500`、`idx_ 36`；偏差至少登记 `D-16-01`（alias/tag 无输入通道）；复跑与 5.1–5.4 一致；无允许清单外新增文件。

## 7. 验收口径（不阻塞交付）

1. **参考机 p95**：本机非 4 核/8 GB，`idx_perf_query_build` 只打印实测，`IDX-A-11` 按四列如实登记，不据此判「通过」。
2. **代理语料**：`fixtures/web/` 5 篇派生（2.7–3.1 KB/页）为唯一代理，报告须注明「代理语料」（`IDX-G-10`）。
3. **金标冻结**：`queries.json` 25 条一次性冻结，禁止由被测实现生成或修改；`git diff fixtures/` 非空即失败。
4. **字段通道缺口**：`alias`/`tag` 无输入通道（`D-16-01`），`idx_field_weight_order` 只判 2/2；权重表 4 行仍单点登记，不删不缩。
5. **T-15 存量**：`sc-tools` 存量 `src 621`/`tests 489` 超预算不在本任务修复范围；只判 `sc-index` 新增。

## 8. 验收命令清单（14 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-index --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-index --offline` | 35 passed / 0 failed / 1 ignored |
| G-04 | `--list \| grep -c '^idx_'`；`tlk_`/`tl_` 计数 | 36；29/33 |
| G-05 | `wc -l`（`src/*.rs`、`tests/{support,idx_*}`、`lib.rs`） | 598≤600、490≤500、13 |
| G-06 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21` |
| G-07 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`、`checked=6 entries=9 violations=0` |
| G-08 | 四条 `grep`（网络/写盘+redb/时钟+环境/ID+向量） | 均 0 行 |
| G-09 | `cargo tree -p sc-index --edges normal --depth 1`；`cargo metadata` 成员数；禁止路径 `git diff --stat` | 外部仅 `jieba-rs`；9；空输出 |
| G-10 | `cargo deny check licenses advisories bans sources` | 退出 0（例外 ≤1 条） |
| G-11 | `cargo test -p sc-index --offline --test idx_eval idx_recall_fixture_25 -- --nocapture` | `recall@3≥0.80`、`top1≥0.60`、`empty_hit=0` |
| G-12 | `cargo test -p sc-index --release idx_perf_ -- --ignored --nocapture` | 打印 `query_p95`/`build_p95`/`peak` |
| G-13 | `ls fixtures/index fixtures/index/expected`；`git status --short fixtures/` | 5 txt + 1 json；仅 `index/` 新增 |
| G-14 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | 删 `src/{api,rules,normalize,tokenize,inverted,score}.rs`；`git restore src/lib.rs crates/sc-index/Cargo.toml Cargo.lock` | `lib.rs=3`；`cargo metadata` 无 `jieba` 系 |
| R-02 | 删 `contracts.py` 28 条 `owner_task="T-16"`；删 `tests/` 与 `fixtures/index/` | `T-16`=0、`idx_`=0、`verify_deps` 三零回基线 |

> 计数口径：验收门禁 **14 条**（G-01…G-14）；回滚 **2 条**（R-01/R-02）单列。回滚顺序：先删依赖 → 再删白名单（否则 `stale>0`）→ 后删代码/测试/夹具。

## 9. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 依赖 | `Cargo.toml` 删 `jieba-rs` 行；`git restore Cargo.lock` | `cargo metadata --offline` 无 `jieba` 系包 |
| 白名单 | `contracts.py` 删 28 条 `owner_task="T-16"` | `T-16`=0；`unlisted=0 stale=0`；`CONTRACT_SHA256` 回基线 |
| 代码 | 删 `src/{api,rules,normalize,tokenize,inverted,score}.rs`；`git restore src/lib.rs` | `wc -l src/lib.rs` = 3 |
| 测试 | 删 `crates/sc-index/tests/`（8 文件） | `--list \| grep -c '^idx_'` = 0 |
| 夹具 | 删 `fixtures/index/`；不触碰 `fixtures/web/` | `git status --short fixtures/` 干净 |
| 文档 | 删 `report.md`；`todo.md` 第 71 行回「未开始 0%」 | `git diff -- docs/todo.md` 为空 |
| 门禁 | `bytecount` exceptions 若加过则删除 | `cargo deny check licenses` 仍通过 |

## 待用户确认：无