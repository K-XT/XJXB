# 实现方案 · sc-index 检索索引首个切片（T-16）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_index/spec.md`（74 条 `IDX-E`、14 条 `IDX-A`、18 条 `IDX-Q` **全采信推荐 A**、10 条 `IDX-G`）
> 特性锚点：**F4**；crate `sc-index`（A8 检索索引）；`docs/todo.md` 第 **71** 行 T-16。
> 本文只做**设计**：不写任何 `.rs`、不写 `tasks.md`、不改 `docs/specs/**` 其他文件、不改 `docs/*.md`、不改 `crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`。
> 术语沿用规格 §2（索引文档/文档标识/词项/归一键/词元归一/术语归一/停用词/倒排表/文档频率/字段权重/命中/top_k/只读快照/确定性/如实登记）。命名同义、全文统一用后者：`SearchHit`→`Hit`，`IndexBuildOptions`→`BuildOptions`，`search`→`Index::query`。

---

## 0. 口径声明

### 0.1 `IDX-Q-01…18` 落点（全 A，不重开）

| 编号 | 裁决 → 落点 |
| --- | --- |
| Q-01 / Q-02 | 自有 `IndexDoc{doc_id,text,terms}`（§2.2.2）；文档级召回，`Hit` 4 字段 |
| Q-03 / Q-04 / Q-05 | 独立 `idx.*` 6 码 + 自有 `IndexError`（§2.5）；空查询 `Err`；无命中 `Ok` 空 + 0 警告 |
| Q-06 / Q-09 / Q-15 | 重复 id 拒绝整次构建；同分按 `doc_id` 字节序；只全量重建（§2.1.3） |
| Q-07 | 100k 文档 / 20k 词项 / 64 字符 / 64 查询词 / top_k 100（§2.4.1 `Limits`） |
| Q-08 / Q-16 | BM25 `k1=1.2`、`b=0.75` 转整数定点（§2.4.3）；权重 canonical 50/alias 30/tag 15/text 5（§2.4.4） |
| Q-10 | 字符级与 T-15 `N(s)` 等价 + 术语映射为新增层（§2.4.2） |
| Q-11 / Q-12 | pin `=0.11.0`、`default-features=false` + `default-dict`；词典内嵌（§2.7.1） |
| Q-13 / Q-14 | 派生只读 `fixtures/index/`（§2.6.4）；`sc-index` 不移出骨架期，入口仅 `pub mod` |
| Q-17 / Q-18 | 内置停用 ≤128 / 同义 ≤256；25 条查询、`recall@3 ≥0.80`、`top1 ≥0.60`（§2.6.5） |

### 0.2 只读事实基线（本轮实测，2026-11-25）

| 事实 | 证据 | 实测 |
| --- | --- | --- |
| 入口骨架 | `crates/sc-index/src/lib.rs` | 3 行 `//!`，无 `mod`、无 API |
| 依赖声明 | `crates/sc-index/Cargo.toml` | 内部边 1 条（`sc-core`），外部 0，无 feature/dev-deps |
| 消费者已就位 | `crates/sc-tools/Cargo.toml:12` | 已声明 `sc-index`，21 条允许边已含 `sc-tools → sc-index` → **无需新增边** |
| 入口门禁 | `check_repo_hygiene.py:16-18,151-159` | `ENTRY_MAX_LINES=15`；`BUSINESS_KEYWORDS` 含 `"use "`；`SKELETON_PHASE_CRATES` 含 `sc-index`（`checked=6`）→ **禁 `pub use`** |
| 分层门禁 | `contracts.py:859-866` | L1（`crates/`）只允许 `.rs` 与 `Cargo.toml` → **`src/*.txt` 不存在空间** |
| 白名单 | `contracts.py` + `verify_deps` 实跑 | **115 条 / 114 个不重名**（`syn` 有 2.0.119/3.0.10 两条）；`external=115 whitelisted=114 unlisted=0 stale=0`，无 `jieba` 系 |
| 依赖校验 | `verify_deps.py:239-258` | 用 `cargo metadata` **packages 全集**比 **name 集合**（不看 version/license）；`unlisted/stale` 必须 0 |
| dev 边 | `verify_deps.py:217-236` | workspace 内部 dev/build 边任一即失败 → **不可 dev-depend `sc-parser`** |
| 归一不可复用 | `crates/sc-core/src/lib.rs:11` | `pub(crate) mod text`（`IDX-G-09`） |
| `jieba-rs` 元信息 | `cargo info jieba-rs` | `0.11.0`；`MIT`；`default=[default-dict]`；`default-dict=[dep:include-flate]` |
| 分词 API | `jieba-rs-0.11.0/src/lib.rs:1018` | `cut<'a>(&self, &'a str, bool) -> Vec<Token<'a>>`；`Token.word: &'a str` |
| 线程模型 | 同上 `:174,367` | 仅 `thread_local! SCRATCH`；`Jieba` 字段全不可变 → `Send+Sync`，`cut(&self)` 无内部可变状态 |
| 传递依赖 | `/tmp` 探针 `cargo metadata` + `cargo tree -e normal,build` | metadata **37** 包（含 target 超集 `getrandom`/`r-efi`）；tree 36；**9** 个已登记 → 新增 **28** 条 |
| 分词实测 | 同上探针 `cut(s,false)` | 空格与 `-`/`.` 均成独立词项；`机器学习`→`机器/学习`（关键，见 §0.3-3） |
| 夹具 | `fixtures/web/`、`fixtures/web/expected/` | 10 页（2,746–3,135 B）；每篇 20 条 `must_include` 整句；`fixtures/index/` 不存在 |
| sc-index 测试 | `crates/sc-index/tests/` | 不存在（无 support、无用例） |

### 0.3 由实测倒推出的三条硬约束（唯一可行解）

1. **入口只 `pub mod`，禁止 `pub use`**：`BUSINESS_KEYWORDS` 含 `"use "`，`pub use x::Y;` 行首非 `//` → `violations>0`。故公开类型放 `src/api.rs`，调用方写 `sc_index::api::Index`；`lib.rs` 仅 `pub mod`（§2.1.2）。与 `sc-parser`（同在骨架期集合、入口 15 行）做法一致。
2. **词表必须是 `.rs` 常量**：L1 只允许 `.rs`，故停用词/同义词写成 `rules.rs` 的 `&[&str]` / `&[(&str,&str)]`；`jieba` 词典由 `default-dict` 编译期内嵌。二者共同满足 `IDX-E-38`「内嵌、零运行时 IO」，且不反向依赖 `fixtures/`（L6、T-09 所有）。
3. **分词必须双通道**：实测 jieba 把空格当词项、把 `-`/`.` 拆开，`sc-index`/`T-16`/`1.0`/`node.js` 无法满足 `IDX-E-28`。故 CJK 段交 `cut(text,false)`，非 CJK 段走自写 ASCII 扫描（§2.4.2）。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 中文分词（`IDX-E-27`） | `cut(&self,s,false)` 精确模式 + 内嵌词典 | `jieba-rs-0.11.0/src/lib.rs:417,1018` | 100%（语言已具备，接入未做） |
| 并发只读分词（`E-13/58`） | `Jieba` 不可变 + `thread_local` scratch | 同上 `:174,367-396` | 100%（接入未做） |
| 领域上限常量（`E-19`） | `MAX_ALIAS_CHARS=100`、`MAX_TAGS=20`、`MAX_TAG_CHARS=50` | `crates/sc-core/src/knowledge.rs:9-23` | 75%（同值可引用，仍需自有 `Limits`） |
| 依赖边 `sc-index → sc-core` | 允许边表 + 实际 `Cargo.toml` | `workspace_skeleton/spec.md:283` | 100% |
| 消费者依赖边 `sc-tools → sc-index` | 已声明且在 21 条内 | `crates/sc-tools/Cargo.toml:12` | 100%（T-17 可直接调用） |
| 门禁基线（`E-69/70`） | 3 脚本 + 白名单 + deny 三段 | `scripts/**`、`deny.toml` | 100%（只登记，不改） |
| 确定性证据模式（`E-04/56`） | `format!("{x:?}")` 摘要 + 100 次/8 线程 | `sc-tools/tests/support/mod.rs:90-92`（T-15 先例） | 75%（需为 `SearchResult` 新增同形辅助） |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 对外 API（`E-16/59/64`） | 3 行 `//!`，零 API | 需 5 类公开类型 + `Index` 门面，入口不得含 `use `/`struct ` | 新增 6 个子模块；`lib.rs` 仅 6 行 `pub mod`（共 13 行） |
| 外部分词依赖（`E-27/68`） | 外部依赖 0 | 需唯一直接依赖 + 28 条传递登记 | `Cargo.toml` +1 行；`contracts.py` +28 条 |
| 测试目录（`E-67/74`） | `tests/` 不存在 | 需独立 support + 6 个 `idx_*.rs`，不复用 `sc-tools` | 新建，全部 `idx_` 前缀 |
| 召回夹具（`E-71`） | 只有 10 页 HTML | 需 5 篇派生 + 25 条金标，不得依赖 `sc-parser` | `fixtures/index/`（§2.6.4） |
| 归一等价（`E-29/30/37`） | T-15 有等价 `N(s)`，`sc-core::text` 为 `pub(crate)` | 需本 crate 重写 5 步 | `src/normalize.rs` + 等价断言 |

### 1.1.3 需要新增的功能（按模块分组）

| 组 | 功能 | 输入 → 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| G1 | 输入契约与上限校验 | `&[IndexDoc]`+选项 → `Result` | doc_id/text/terms/上限/重复 id 预校验（两阶段） | `rules`、`sc-core` 常量 |
| G2 | 双通道分词 + 停用词 | `&str` → 词项序列 | jieba 精确模式 + ASCII 扫描 + 停用词剔除 | `jieba-rs`、`rules` |
| G3 | 词元归一 + 术语归一 | 词项 → 归一键 | `N(s)` 5 步 + 短语 1–3 词窗口键化 | `rules` 词表 |
| G4 | 倒排构建与快照冻结 | `(key,field,tf)` 流 → `Index` | key 字节序排序 + SoA postings + `df/N/avg_len` | G1–G3、`score` |
| G5 | 查询召回与打分 | `&Query` → `SearchResult` | 二分查找 → 合并 → BM25 定点累加 → 全序排序 → top_k | `score`、G3 |
| G6 | 错误与降级 | 失败点 → `Err` / `warnings` | 6 码封闭 + `detail` 脱敏 | 无 |
| G7 | 词表与参数登记 | — → 只读常量 | 停用/同义/权重/BM25/上限/码，单点登记 | 无 |

## 1.2 存量功能详细分析

### 1.2.1 `jieba-rs` 契约与约束

| 维度 | 事实 | 影响 |
| --- | --- | --- |
| 接口 | `Jieba::new()`（需 `default-dict`）；`cut(&self,s,false)` 返回 `Token.word: &'a str` | 词项可直接借用原文，无需为分词分配新串 |
| 输出语义 | 空格、`-`、`.` 均成独立词项；HMM 会再切未登录词 | 必须自写 ASCII 通道；CJK 结果里的纯标点/空白词项丢弃 |
| 线程 | 无 `Mutex`/`RefCell` 字段，scratch 为 `thread_local` | `Arc<Jieba>` 共享安全，`Index: Send+Sync` 天然成立 |
| 资源 | 词典常驻约 30–40 MiB（`E-06` 不计入 64 MiB） | 一次构建一份 `Arc<dyn Tokenizer>`；测试用 `build_with` 共享 |
| feature | `default-dict` → `include-flate` → `zstd`/`libflate`（含 `zstd-sys` C 构建） | 首次构建需 C 工具链；传递依赖须登记（§2.7.2） |
| 确定性 | 词典/HMM 参数编译期固定，无随机源 | 满足 `E-32`，无时钟/环境依赖 |

### 1.2.2 `sc-core` 可复用面

1. **可复用**：`MAX_ALIAS_CHARS=100`（= `terms` 单项上限）、`MAX_TAGS=20`（= `terms` 项数上限）、`MAX_TAG_CHARS=50`（tag 字段参照）、`KpType`/`Difficulty`（仅语义参照，不构造实体）。
2. **不可复用**：`sc-core::text` 为 `pub(crate)` → 必须重写归一；不构造 `Kp`/`Source`、不生成 ID/hash（`E-23`）。
3. **引用方式**：`rules::Limits::{TERM_CHARS, TERMS_MAX}` 直接取上述常量，保证依赖边有真实使用点（`workspace_skeleton` §5.2.1-8 的 `unused_crate_dependencies`）。

### 1.2.3 门禁脚本的四个具体行为（决定实现形态）

| 行为 | 位置 | 结论 |
| --- | --- | --- |
| 入口体积/关键字 | `check_repo_hygiene.py:151-159` | ≤15 行；去 `//` 行后禁 `struct `/`enum `/`impl `/`trait `/`use `/`const `/`static ` → 只能 `pub mod` |
| 文件后缀 | `contracts.py:859-866` | `crates/**` 只能 `.rs`/`Cargo.toml` → 词表写成 `.rs` 常量 |
| 外部依赖 | `verify_deps.py:239-258` | 按 metadata **name** 集合比对 → 28 条须覆盖 37 包（含 target 超集） |
| dev/build 边 | `verify_deps.py:217-236` | 内部 dev/build 边 0 → 召回只能用派生夹具 |

### 1.2.4 测试与夹具现状

`crates/sc-index/tests/` 不存在；`sc-tools` 的 `support/mod.rs` 提供可参照模式但**不得复用**（`E-74`）。`fixtures/web/expected/*.json` 每篇 20 条 `must_include`，是 25 条金标唯一领域来源（`IDX-G-02/G-10`）。无分词人工金标（`IDX-G-07`）→ 只做固定样例 + 确定性断言，不声称准确率。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\nT-17 kp_match / T-20 / 测试桩" as UP
component "sc_index::api::Index\nbuild / build_with / query / len" as IDX
component "jieba_rs::Jieba\n(default-dict 内嵌词典)" as JB
component "sc_core::knowledge\n上限常量 / 类型语义" as CORE
database "fixtures/index/\n只读派生文本 + 查询金标" as FIX
UP --> IDX : IndexDoc[] / Query（同步、CPU 密集）
IDX --> JB : cut(&self) 精确模式
IDX --> CORE : 只读常量
IDX --> UP : Result<SearchResult, IndexError>
FIX ..> UP : 仅测试
note bottom of IDX : 零网络/零写盘/零模型/零时钟\n倒排仅内存，进程内全量重建\n不引用 sc-parser / sc-tools 类型
@enduml
```

### 2.1.2 组件总体架构与模块预算

```plantuml
@startuml
skinparam componentStyle rectangle
package "crate sc-index" {
  [api\n公开类型 + Index 门面] as API
  [rules\n词表/权重/上限/码] as RULES
  [normalize\nN(s) + 短语键化] as NORM
  [tokenize\nTokenizer + Jieba 适配 + ASCII] as TOK
  [inverted\n两阶段构建 + SoA postings] as INV
  [score\nidf_milli + BM25 + 全序] as SCORE
}
[jieba-rs] as JB
[sc-core] as CORE
API --> TOK
API --> NORM
API --> INV
API --> SCORE
TOK --> NORM
TOK --> RULES
NORM --> RULES
INV --> NORM
INV --> SCORE
SCORE --> RULES
TOK --> JB
API --> CORE
@enduml
```

| # | 文件 | 职责 | 预算 | 导出 |
| --- | --- | --- | --- | --- |
| M1 | `src/lib.rs` | 3 行 `//!` + 2 行属性 + 6 行 `pub mod`（**无 `pub use`**） | 13 | — |
| M2 | `src/api.rs` | 13 个公开类型 + `Index` 门面 + `IndexOutcome` + `IDX_CONTRACT_VERSION` | 165 | `pub mod api` |
| M3 | `src/rules.rs` | `Limits`、`STOPWORDS`、`SYNONYMS`、`FIELD_WEIGHTS`、BM25 参数、6+2 码、表校验 | 96 | `pub mod rules` |
| M4 | `src/normalize.rs` | `N(s)` 5 步、短语窗口键化、`truncate_chars` | 74 | `pub mod normalize` |
| M5 | `src/tokenize.rs` | `Tokenizer` trait、`JiebaTokenizer`、ASCII 扫描、管线 | 96 | `pub mod tokenize` |
| M6 | `src/inverted.rs` | 预校验、docs/lens、key 排序、SoA postings、`df/N/avg_len` | 96 | `mod inverted` |
| M7 | `src/score.rs` | `idf_milli`（整数 ln）、`norm_milli`、累加、全序比较、top_k | 58 | `mod score` |
| — | **合计** | | **598** | |

**配置项（单点登记在 `rules.rs`，`E-10`）**

| 项 | 默认 | 法定范围 | 越界 |
| --- | --- | --- | --- |
| `max_docs` | 100,000 | `1..=100,000` | `idx.invalid_option(max_docs)` |
| `max_tokens_per_doc` | 20,000 | `1..=20,000` | 同上 |
| `max_token_chars` | 64 | `1..=64` | 同上 |
| `max_query_tokens` | 64（固定） | 不可配置 | 截断 + `idx.query_truncated` |
| `top_k` | 20 | `1..=100` | `idx.invalid_option(top_k)` |
| `stopwords` / `synonyms` | 内置（≤128 / ≤256） | 项数 + 项长（32 / 64） | `invalid_option`；环 → `rules_invalid` |

> 预算纪律：任文件超预算只能从同文件压缩（合并同构分支/删临时变量），不得把业务写进 `lib.rs`；最终以 `wc -l crates/sc-index/src/**/*.rs` ≤600 复核（`E-72`）。

### 2.1.3 实现设计

**（a）构建：两阶段 + 全量重建（`E-21/42/45/47`）**

```plantuml
@startuml
start
:校验 BuildOptions（上限/词表规模/环/目标归一）;
if (非法?) then (是)
  :Err(invalid_option | rules_invalid); stop
endif
:阶段一 预校验 docs：doc_id / text / 重复 doc_id / docs 上限;
if (任一非法?) then (是)
  :Err（不装配任何 postings）; stop
endif
:阶段二 tokenize → 归一 → 聚合 (key,doc,field,tf);
:按 key 字节序排序并装配 SoA postings;
:计算 df / N / avg_len / total_tokens;
:冻结为不可变快照; :Ok(Index);
stop
@enduml
```

- **原子性**：`Err` 前不产生 `Index` 值（`E-45`）；旧快照由调用方持有，本 crate 从不修改（`E-13/47`）。
- **全量重建**：`build` 不接收旧索引、不提供 `&mut` 更新（`Q-15`）。
- **无 `Default`/`new`**：`Index` 只能由 `build`/`build_with` 产出（`E-64`）；`build(&[])` 是唯一空索引入口（`E-20`）。

**（b）查询：只读、无状态、确定性（`E-48/56/57/58`）**

```plantuml
@startuml
start
:校验 Query 结构 + top_k;
if (top_k 越界?) then (是) :Err(invalid_option); stop
endif
:text/terms → 归一 → 短语键化 → 停用词 → 去重 → 排序;
if (0 个查询键?) then (是) :Err(empty_query); stop
endif
:>64 则保前 64 + truncated + 警告;
if (docs_indexed == 0?) then (是) :Ok(hits=[], stats); stop
endif
:逐 key 二分倒排 → 合并 postings（doc_idx 序）;
:逐 key 升序累加 BM25 定点分;
:全序排序 → 截断 top_k; :Ok(SearchResult);
stop
@enduml
```

- 空索引走「Ok 空」（`E-50`）；非空索引无命中同样 `Ok(hits=[])` + 0 警告（`E-51`）。
- 空查询与空索引同时出现 → 先判 `idx.empty_query`（规格 §5.5 异常场景 ③）。
- `query(&self,&Query)` 无锁、无缓存、不写字段 → 并发与串行逐字节一致。

**（c）归一管线（两层：T-15 同构 + 新增短语层）**

```
raw token ──N(s)──▶ 归一词 ──短语窗口(1..=3, 去空格拼接)──▶ 归一键 ──停用词──▶ 倒排键
```

- `N(s)` 与 T-15 `design.md` §2.4.1 的 5 步逐字符等价（`Q-10`）。
- 短语层为本任务新增（`E-35`）：窗口内各词归一结果**去空格拼接**后查表（表左值同样去空格），命中则整窗替换并跳过 `w` 个词（3→2→1 最长优先）。
- 停用词在短语层之后：被整窗替换的词不再单独入键；未命中单词再查停用词表。
- 幂等：`N(N(x))==N(x)`；短语层只做一次（目标键不再作左值）→ `key(key(x))==key(x)`（`E-37`）。

## 2.2 接口设计

### 2.2.1 总体设计

| 分类 | 类型/入口 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| 输入 | `IndexDoc`、`Query`、`BuildOptions`、`Limits` | 稳定 | 无 `from_url`/`from_html`/`from_path`（`E-26`） |
| 输出 | `SearchResult`、`Hit`、`Fields`、`SearchStats`、`Warning`、`WarningCode` | 稳定 | 封闭字段（`E-54`）；新增须升 `IDX_CONTRACT_VERSION`（`E-12`） |
| 错误 | `IndexError`、`IndexErrorCode`、`Field` | 稳定 | 6 码封闭、自有类型（`E-59/60`） |
| 入口 | `Index::{build, build_with, query, len, is_empty, terms_indexed, contract_version}` | 稳定 | 无 `Default`/`new`（`E-64`） |
| 扩展点 | `tokenize::Tokenizer` | 实验 | 仅测试注入与将来换分词器 |
| 契约版本 | `api::IDX_CONTRACT_VERSION: u32 = 1` | 稳定 | 命中/查询/错误码变更时递增 |

### 2.2.2 接口清单

**I-1 输入类型**

```rust
pub struct IndexDoc<'a> { pub doc_id: &'a str, pub text: &'a str, pub terms: &'a [&'a str] }
impl<'a> IndexDoc<'a> { pub fn new(doc_id: &'a str, text: &'a str, terms: &'a [&'a str]) -> Self; }

pub struct Query<'a> { pub text: Option<&'a str>, pub terms: &'a [&'a str], pub top_k: u16 }
impl<'a> Query<'a> {
    pub fn new(text: &'a str, top_k: u16) -> Self;          // terms = &[]
    pub fn from_terms(terms: &'a [&'a str], top_k: u16) -> Self;
}

pub struct BuildOptions<'a> {
    pub limits: Limits,
    pub stopwords: Option<&'a [&'a str]>,
    pub synonyms: Option<&'a [(&'a str, &'a str)]>,
    pub tokenizer: Option<std::sync::Arc<dyn Tokenizer>>,
}
impl Default for BuildOptions<'_> { fn default() -> Self; }   // 内置表 + 默认 limits
```

- **业务**：`IndexDoc` 为借用视图（不复制正文，`doc_id` 各存一份）；`terms` 是「已抽取术语」，**整体归一不切分**。
- **前置**：`doc_id` 1–128 字符无控制字符；`text` 1–1,048,576 字符；`terms` ≤20 项、每项 1–100 字符。
- **后置**：无副作用；`IndexDoc` 不持有索引。**异常**：`idx.invalid_doc(doc_id|text)`；`terms` 非法走警告不整篇失败。
- **示例**：`Index::build(&[IndexDoc::new("tech_blog", text, &["倒排索引"])])`。

**I-2 输出类型**

```rust
pub struct Hit { pub doc_id: String, pub score: u32,
                 pub matched_terms: Vec<String>, pub fields: Fields }
pub struct Fields { pub text: bool, pub canonical: bool, pub alias: bool, pub tag: bool }
pub struct SearchStats { pub docs_indexed: u32, pub terms_indexed: u32,
                         pub query_tokens: u16, pub hits_out: u16 }
pub struct Warning { pub code: WarningCode, pub detail: String }
pub enum WarningCode { TermDropped, QueryTruncated }   // "idx.term_dropped" / "idx.query_truncated"
pub struct SearchResult { pub hits: Vec<Hit>, pub warnings: Vec<Warning>,
                          pub stats: SearchStats, pub truncated: bool }
```

- **业务**：文档级召回；`matched_terms` 回显**归一键**（非原文）；`fields` 固定顺序 `text→canonical→alias→tag`。
- **前置**：仅由 `Index::query` 产出。**后置**：`hits.len() ≤ top_k`；无命中 `vec![]`；`warnings ≤200`、按码升序同码保序。
- **异常**：结果侧不出现错误码。**示例**：`assert_eq!(hit.matched_terms, vec!["倒排","召回"]);`

**I-3 错误类型**

```rust
pub struct IndexError { pub code: IndexErrorCode, pub field: Option<Field>, pub detail: String }
pub enum IndexErrorCode { InvalidDoc, InvalidOption, EmptyQuery, DuplicateDoc, LimitExceeded, RulesInvalid }
pub enum Field { DocId, Text, Terms, TopK, Docs, Tokens, Memory, Stopwords, Synonyms }
impl IndexErrorCode { pub fn as_str(&self) -> &'static str; }   // "idx.invalid_doc" … "idx.rules_invalid"
pub type IndexOutcome = Result<SearchResult, IndexError>;
```

- **业务**：自有封闭类型；`Display` 手写，不引 `thiserror`（`C-7`）、不包第三方错误。
- **后置**：`detail ≤32 字符 + '…'`；`field` 为枚举（`as_str` ≤32）；`Err` 不含 `hits/stats/warnings`。
- **异常映射**：`InvalidDoc→doc_id/text`、`InvalidOption→top_k/max_*/stopwords`、`EmptyQuery→None`、`DuplicateDoc→doc_id`、`LimitExceeded→docs`、`RulesInvalid→synonyms/stopwords`。
- **示例**：`Err(IndexError{ code: EmptyQuery, field: None, detail: "query has no token".into() })`

**I-4 索引门面**

```rust
pub struct Index { /* 私有：docs, terms, avg_len, total_tokens, tokenizer */ }
impl Index {
    pub fn build(docs: &[IndexDoc<'_>]) -> Result<Index, IndexError>;
    pub fn build_with(docs: &[IndexDoc<'_>], options: &BuildOptions<'_>) -> Result<Index, IndexError>;
    pub fn query(&self, query: &Query<'_>) -> Result<SearchResult, IndexError>;
    pub fn len(&self) -> usize;             // = docs_indexed
    pub fn is_empty(&self) -> bool;
    pub fn terms_indexed(&self) -> usize;   // 归一键种类数
    pub const fn contract_version(&self) -> u32;
}
```

- **业务**：`build` = `build_with(docs, &BuildOptions::default())`；`build_with` 允许注入 `Tokenizer`（测试共享一个 `Jieba`）。
- **前置**：`docs` 全体合法、`options` 合法。**后置**：不可变快照；`Index: Send+Sync+'static`；不修改输入。
- **异常**：§2.5 六码表。**示例**：`let out = Index::build(&docs)?.query(&Query::new("倒排 召回", 20))?;`

**I-5 分词扩展点**

```rust
pub trait Tokenizer: Send + Sync + std::fmt::Debug {
    fn cut<'a>(&self, text: &'a str) -> Vec<&'a str>;   // 切片指向入参，不分配
    fn name(&self) -> &'static str;                      // <32 字符
}
pub struct JiebaTokenizer { /* Arc<Jieba> */ }
impl JiebaTokenizer { pub fn new() -> Self; }
impl Tokenizer for JiebaTokenizer { /* CJK→cut(s,false)；非CJK→ASCII 扫描 */ }
```

- **业务**：唯一可替换点；默认实现固定精确模式（不启搜索模式/新词发现，`E-27`）。
- **前置**：实现须确定性且 `Send+Sync`。**后置**：返回切片全部指向入参。**异常**：非法输入返回 0 词项（`E-33`）。
- **示例**：`let tk: Arc<dyn Tokenizer> = Arc::new(JiebaTokenizer::new());`

## 2.3 数据模型

### 2.3.1 设计目标

1. 0–100,000 文档、每文档 ≤20,000 词项、归一键 ≤64 字符、`top_k ≤100`。
2. 不保留原文（`E-39`），`doc_id` 每份只存一次；峰值额外内存 ≤64 MiB（不含 jieba 词典，`E-06`）。
3. 无持久化、无旧索引兼容负担（`E-24`）。
4. 一切遍历顺序由**字节序**决定，不依赖哈希迭代（`E-04`）。

### 2.3.2 模型实现

```plantuml
@startuml
class Index { docs : Vec<DocMeta>
  terms : Vec<TermEntry>
  avg_len : u32
  total_tokens : u64
  tokenizer : Arc<dyn Tokenizer> }
class DocMeta { doc_id : String
  len : u32 }
class TermEntry { key : Box<str>
  df : u32
  doc : Vec<u32>
  tf : Vec<u32>
  flags : Vec<u8> }
class SearchResult { hits : Vec<Hit>
  warnings : Vec<Warning>
  stats : SearchStats
  truncated : bool }
class Hit { doc_id : String
  score : u32
  matched_terms : Vec<String>
  fields : Fields }
Index "1" *-- "0..100000" DocMeta
Index "1" *-- "0..*" TermEntry
Index ..> SearchResult : query
SearchResult "1" *-- "0..100" Hit
@enduml
```

| 决策 | 选择 | 理由 |
| --- | --- | --- |
| 倒排容器 | **key 字节序排序的 `Vec<TermEntry>` + `binary_search_by`** | 无哈希序、天然确定；比 `HashMap` 紧凑；查询 O(log V)+df 扫描 |
| postings 布局 | **SoA**：`doc: Vec<u32>`、`tf: Vec<u32>`、`flags: Vec<u8>` | 9 B/posting；`flags` 位集（bit0 text/1 canonical/2 alias/3 tag） |
| `tf` 语义 | 存**字段加权后的 `tf_eff`**，类型 `u32` | 上限 20,000×10 = 200,000 **不饱和**、无 `as` 截断（消除 R-2） |
| 文档长度 | `DocMeta.len` = 进入倒排的词频总和（不含停用词/丢弃项） | 与 BM25 `|d|` 一致、可复算 |
| `avg_len` | `(total_tokens + N/2) / N`，N=0→0 | 整数四舍五入，无浮点 |
| 原文 | 不存 | `E-39`；`doc_id` 是唯一保留的输入字符串 |

**内存测算（10,000 文档 × ≤2,000 字符；9 B/posting）**

| 场景 | postings | 倒排 | key 表 | docs | 合计 | 判定 |
| --- | --- | --- | --- | --- | --- | --- |
| 中英混合（~500 词/条） | 5.0 M | 45.0 MiB | ~6 MiB | 0.5 MiB | **51.5 MiB** | ✅ ≤64 |
| 纯中文（~1,000 词/条） | 10.0 M | 90.0 MiB | ~8 MiB | 0.5 MiB | **98.5 MiB** | ❌ → R-4 |

> 性能语料取 `fixtures/index/*.txt` 循环拼接（真实中文约 600–800 词项/2,000 字符），落在第一行；若越过 64 MiB，按 `E-02` 登记并启用预留的 varint 扩展点（`doc` delta + `tf` 变长），不得改断言。

**生命周期**：`Index` 由 `build` 创建、`Drop` 释放；无全局状态、无 `OnceLock`、无 `static mut`（`E-13`）。`JiebaTokenizer` 可 `Arc` 跨 `Index` 共享，词典只占一份。

## 2.4 算法

### 2.4.1 倒排结构与常量（`E-39/41`）

1. 逐文档产出 `(key, field, tf_f)` 紧凑流（同 key 同 field 合并计数）。
2. 同文档内 `key` 的全部 field 合并为**一条** posting：`tf_eff = Σ w'_f·tf_f`，`flags` 位或。
3. 全局按 key 的 UTF-8 字节序排序（key 唯一 → 无相等分支，确定性成立）。
4. `df = postings.len()`；`N = docs.len()`；`total_tokens = Σ DocMeta.len`。

| 常量 | 值 | 依据 |
| --- | --- | --- |
| `MAX_DOCS` | 100,000 | 超出 → `limit_exceeded(docs)` |
| `MAX_TOKENS_PER_DOC` | 20,000 | 截断 + `term_dropped` + `truncated` |
| `MAX_TOKEN_CHARS` / `MAX_KEY_CHARS` | 64 / 64 | 超长丢弃（`E-34`） |
| `MAX_QUERY_TOKENS` | 64（固定） | 保前 64 + `query_truncated` |
| `MAX_TOP_K` | 100 | `top_k ∈ 1..=100` |
| `MAX_TERMS_PER_DOC` / `MAX_TERM_CHARS` | 20 / 100 | 复用 `sc_core::MAX_TAGS`/`MAX_ALIAS_CHARS` |
| `MAX_STOPWORDS` / `MAX_SYNONYMS` | 128 / 256 | `Q-17` |
| `MAX_WARNINGS` / `MAX_MATCHED_TERMS` | 200 / 8 | 超出丢尾部；取升序前 8（登记口径） |
| `SCORE_SCALE` / `SCORE_CEIL` | 1,000 / 1,000,000 | 定点单位；单条钳位 |

### 2.4.2 分词与归一（`E-27…38`）

| 输入段 | 处理 | 输出 |
| --- | --- | --- |
| CJK 段 | `jieba.cut(seg,false)`；丢弃纯空白/标点/符号词项 | 中文词 |
| 非 CJK 段 | ASCII 扫描：`[A-Za-z0-9]` 起头，词内允许 `+ # . _ - / &`，词尾裁掉非字母数字 | 英文/数字/版本号 |
| 其他（空白/标点/emoji/组合符/零宽） | 不产出词项 | 无 |

实测对照（宿主机 `jieba-rs 0.11.0` + 本设计扫描规则）：

| 输入 | jieba 原始切分 | 双通道词项 | 归一后 |
| --- | --- | --- | --- |
| `知识点抽取与倒排召回` | `知识点/抽取/与/倒排/召回` | 5 | 去停用词「与」→ `知识点, 抽取, 倒排, 召回`（4/4） |
| `sc-index T-16 1.0 node.js` | `sc/-/index/␣/T/-/16/␣/1/./0/␣/node/./js` | 4 | `sc-index, t-16, 1.0, node.js`（4/4 ≥3） |
| `机器学习 machine learning ML` | `机器/学习/␣/machine/␣/learning/␣/ML` | 5 | 短语层 → 3/3 同键 |
| `！？。` | 标点 | 0 | 0（`idx_tokenize_punct_only`） |

**`N(s)`（与 T-15 逐字符等价）**：`trim(collapse(keep(lower(collapse(fold_width(s))))))`
① 全半角（`U+FF01..=U+FF5E` 减 `0xFEE0`、`U+3000`→空格，不做 NFKC）；② 逐 `char::to_lowercase`；③ 空白折叠去首尾；④ 保留 `is_alphanumeric()` 与 `KEEP_SYMBOLS=['+','#','.','_','-','/','&']`，其余→空格；⑤ 再折叠去首尾（保证幂等）。

**术语归一（短语窗口，`E-35/37`）**

| 步骤 | 规则 |
| --- | --- |
| 窗口 | 归一后词序列取 `w=3,2,1`（最长优先） |
| 比较键 | 窗口各词 `N(word)` **去空格拼接**（中文无分隔、英文去空格） |
| 查表 | `SYNONYMS`（≤256 左值）建 `BTreeMap<Box<str>, &'static str>`，命中整窗替换 |
| 目标键 | 必须已归一、去空格、≤64 字符；否则 `idx.rules_invalid` |
| 环检测 | 目标键不得再作左值（等价「映射后不再改写」）→ 否则 `idx.rules_invalid` |
| `terms` 通道 | `IndexDoc.terms`/`Query.terms` 各自整体 `N(s)` → 去空格 → 查表（不切分、不走窗口） |

### 2.4.3 BM25 定点（`E-40`，`Q-08`）

数学式（`k1=1.2`、`b=0.75`）：

```
idf(t) = ln(1 + (N - df + 0.5)/(df + 0.5))
norm(d) = 1 - b + b·|d|/avg_len
score(d,q) = Σ_{t∈q∩d} idf(t)·tf_eff(t)·(k1+1) / (tf_eff(t) + k1·norm(d))
```

整数实现（Q1000，`u64`/`i128`，无浮点）：

| 步骤 | 公式（整除向下取整） |
| --- | --- |
| 有理数 | `x = (2N+2)/(2df+1)` |
| 规约 | `k = floor(log2 x)`；`f = x/2^k ∈ [1,2)`（Q30 定点） |
| 尾数 | `u = (f-1)/(f+1)`（Q30）；`ln f = 2(u + u³/3 + u⁵/5 + u⁷/7)`（`u≤1/3`，误差 <1e-5） |
| idf | `idf_milli = (k·744261205 + 2·series)·1000 / 2^30`（`ln2·2^30 = 744261205`） |
| 长度归一 | `norm_milli = 250 + 750·(|d|·1000/avg_len)/1000` |
| 词项贡献 | `part = idf_milli·(tf_eff·2200) / (tf_eff·1000 + 1200·norm_milli/1000)` |
| 合计 | `score = Σ part`（按 query key 升序累加），钳位 `0..=1_000_000` |

**可复算表（8 组，实现期直接写成断言）**

| # | 场景 | N | avg_len | `(df, tf_eff, |d|)` | idf_milli | norm_milli | denom | **score** |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| C1 | 单词/单文档/正文 | 1 | 10 | (1,1,10) | 287 | 1000 | 2200 | **287** |
| C2 | 三词同文档 | 3 | 20 | (1,1,20)(2,1,20)(1,1,20) | 980/470/980 | 1000 | 2200 | **2430** |
| C3 | 长文档 200 | 4 | 100 | (2,1,200) | 693 | 1750 | 3100 | **491** |
| C4 | 短文档 10 | 4 | 100 | (2,1,10) | 693 | 325 | 1390 | **1096** |
| C5 | alias `tf_eff=6` | 4 | 50 | (2,6,20) | 693 | 550 | 6660 | **1373** |
| C6 | canonical `tf_eff=10` | 4 | 50 | (2,10,20) | 693 | 550 | 10660 | **1430** |
| C7 | 高 df 5000/10000 | 10000 | 50 | (5000,1,50) | 693 | 1000 | 2200 | **693** |
| C8 | 两词异 df 1/3 | 9 | 30 | (1,1,30)(3,1,30) | 1897/1049 | 1000 | 2200 | **2946** |

逐步演算（C5）：`x=(2·4+2)/(2·2+1)=2` → `k=1,f=1.0` → `idf=ln2=693`；`norm=250+750·(20·1000/50)/1000=550`；`denom=6000+1200·550/1000=6660`；`part=693·13200/6660=1373`。

> 锚点纪律：`idx_score_recompute` 逐条断言 8 组并 100 次重算；常量一改本表必失败——故意设置的口径锁。

### 2.4.4 字段权重（`E-46`，`Q-16`）

| 字段 | `w_f` | `w'_f=w_f/5` | 语义 |
| --- | --- | --- | --- |
| `canonical` | 50 | 10 | 规范名（最高） |
| `alias` | 30 | 6 | 别名/同义写法 |
| `tag` | 15 | 3 | 标签 |
| `text` | 5 | 1 | 正文 |

- `tf_eff = Σ w'_f·tf_f`（同文档同 key 合并）；正文一次 = 1、规范名一次 = 10（C5 1373 < C6 1430 验证）。
- 权重以 `FIELD_WEIGHTS: [(&str,u16,u16);4]` 单点登记；禁止分支里写常数（`E-10`）。
- `text` 与 `terms` 产生同 key 时按上式相加，无额外加成（`E-46` 异常场景 ①）。

### 2.4.5 top_k 与排序（`E-55/56`）

**全序比较器（4 键，任意两条命中可分）**：① `score` 降序；② `doc_id` UTF-8 字节序升序；③ `matched_terms` 字典序升序；④ `doc_idx` 升序（兜底，`doc_id` 唯一故不触发）。

**`matched_terms` 选取**：命中 key >8 时按 key **码点升序取前 8**（简单、确定、可复算；不声称贡献最优，若改为贡献优先须升 `IDX_CONTRACT_VERSION`）。

**截断**：全量打分后 `sort_by(全序)` → `truncate(top_k)`；`hits_out = hits.len()`；命中不足不补空位。

**稳定性**：比较器为全序 → `sort_by`/`sort_unstable_by` 同结果（实现用 `sort_by`）；100 次单一摘要（`runs=100 identical=true`）。

## 2.5 错误与降级

### 2.5.1 失败码（6 码封闭，`E-59/60/61`）

| 码 | `field` | 触发 | 部分输出 |
| --- | --- | --- | --- |
| `idx.invalid_doc` | `doc_id`/`text` | `doc_id` 去空白空、>128 字符、含 `U+0000..=U+001F`/`U+007F`；`text` 去空白空、>1,048,576 字符 | 否（`docs_indexed=0`） |
| `idx.invalid_option` | `top_k`/`max_docs`/`max_tokens_per_doc`/`max_token_chars`/`stopwords`/`synonyms` | `top_k ∉1..=100`；`max_*` 越界；停用 >128 或项长 >32；同义 >256 或项长 >64 | 否 |
| `idx.empty_query` | `None` | `text` 与 `terms` 归一+停用后 0 键（含纯停用词） | 否 |
| `idx.duplicate_doc` | `doc_id` | 集合内重复（不覆盖、不合并） | 否 |
| `idx.limit_exceeded` | `docs` | 文档数 >100,000 | 否（词项超限不失败，见 §2.5.3） |
| `idx.rules_invalid` | `synonyms`/`stopwords` | 目标未归一/为空/>64；目标再作左值（环）；停用项归一后空 | 否（构建期） |

### 2.5.2 警告码（2 码，仅 `Ok`，`E-66`）

| 码 | 触发 | `detail` | `truncated` |
| --- | --- | --- | --- |
| `idx.term_dropped` | 词项归一后空；归一键 >64；`terms` 单项非法 | `"empty key dropped"` / `"key 65 chars"` | 超长/超量 → `true`（`E-34`） |
| `idx.query_truncated` | 查询键 >64，保前 64 | `"query keys 65>64"` | `true` |

约束：`Err.code` ∩ 警告码 = ∅；`warnings ≤200`；按 `as_str` 字典序（`idx.query_truncated` < `idx.term_dropped`），同码保产生顺序。

### 2.5.3 降级与边界（8 场景）

| # | 场景 | 行为 |
| --- | --- | --- |
| 1 | `build(&[])` | `Ok`，空快照，`docs_indexed=0`（`E-20`） |
| 2 | 空索引 + 合法查询 | `Ok(hits=[], docs_indexed=0)`（`E-50`） |
| 3 | 非空索引 + 无命中 | `Ok(hits=[])`、`warnings=[]`（`E-51`） |
| 4 | 空查询 + 空索引 | 先判 → `Err(idx.empty_query)` |
| 5 | 单文档词项 >20,000 | 保前 20,000（出现顺序）+ `truncated` + 1 条警告 |
| 6 | 归一键 >64 字符 | 丢弃 + `term_dropped` + `truncated=true` |
| 7 | `terms` 21 项 / 含非法项 | 保前 20 / 丢弃非法项 + 警告，文档仍入索引（`E-19`） |
| 8 | 同 key 来自 `text` 与 `terms` | 合并 `tf_eff` 相加，无额外加成 |

**不 panic 面（`E-05`）**：所有字符处理按 `char_indices()`/`chars().count()`；截断只用「第 n 个字符起始字节」；禁止 `&s[..n]`、`s.as_bytes()[..n]`、`String::truncate(n)`；`src/` 内 `unwrap/expect/panic!` 命中 0。

**脱敏（`E-09/63`）**：`detail` = 固定短语 + 数字/枚举，不拼正文、不拼完整 `doc_id`/词项；统一经 `clamp_detail()` 截 32 字符 + `…`。

## 2.6 测试设计

### 2.6.1 文件与预算（`tests ≤500`，`idx_` ≥24 → 实配 **36**）

| # | 文件 | 职责 | 预算 | 用例 |
| --- | --- | --- | --- | --- |
| T1 | `tests/support/mod.rs` | `fixtures_root()`/`read_text()`、`doc()`、`search_digest()`、`fake_tokenizer()` | 62 | — |
| T2 | `tests/idx_build.rs` | 空/幂等/重复/失败原子/df/重建/形状 | 82 | 7 |
| T3 | `tests/idx_norm.rs` | 全半角+大小写、符号+停用词、同义组、短语窗口、幂等、空丢弃 | 70 | 6 |
| T4 | `tests/idx_tokenize.rs` | 中文、英文+混合、纯标点、确定性、上限截断 | 56 | 5 |
| T5 | `tests/idx_search.rs` | 空查询、空索引+无命中、top_k、查询形状、命中字段、排序、分数、权重 | 96 | 8 |
| T6 | `tests/idx_contract.rs` | 输入非法、terms 上限、错误码+脱敏、互斥、警告命名、词表演单一来源 | 58 | 6 |
| T7 | `tests/idx_eval.rs` | 确定性 100、并发 8、召回 25、性能（`#[ignore]`） | 66 | 4 |
| — | **合计** | | **490** | **36** |

前缀 `idx_<能力>_<场景>`；`cargo test -p sc-index idx_`；不改 `tl_`(33)/`tlk_`(29)/`sc3_`/`sc4_`/`si_`/`im_`；不复用 `sc-tools/tests/support/kp.rs`（`E-67/74`）。

### 2.6.2 用例分配（36 例 ↔ 条款 ↔ 验收）

| # | 用例 | 条款 | 关键断言 |
| --- | --- | --- | --- |
| 1 | `idx_build_empty` | E-20 | `build(&[])` → `Ok`；`len()=0`；`query` → `Ok` 空 |
| 2 | `idx_build_idempotent` | E-42 | 100 次构建 → 单一 `Debug` 摘要 |
| 3 | `idx_build_duplicate_doc` | E-43 | `["a","a"]`/`["a","b","a"]` → `Err`；`docs_indexed=0` |
| 4 | `idx_build_failure_atomic` | E-45 | 末条非法 → `Err` 且无新快照（`partial_index=0`） |
| 5 | `idx_df_full_scan` | E-41 | 追加无关文档后重建 → `df` 只随新快照（`stale_df=0`） |
| 6 | `idx_rebuild_replaces` | E-21/47 | 旧快照结果不变；新快照反映新集合（`in_place_mutation=0`） |
| 7 | `idx_index_shape_closed` | E-39 | 条目字段固定；`raw_text_hits=0`；`terms_indexed` = key 种类 |
| 8 | `idx_norm_fullwidth_casefold` | E-29 | `ＡＢＣ１２３=abc123`；`Machine=machine`；`Türkçe=türkçe` |
| 9 | `idx_norm_symbols_stopwords` | E-30/31 | `C++/C#/node.js/A/B/R&D` 5/5；全角括号→空格；纯停用词 0 命中；表 ≤128 |
| 10 | `idx_norm_synonym_groups` | E-35 | `machine learning`/`机器学习`/`ML` → 同键 3/3；回显归一键 |
| 11 | `idx_norm_phrase_window` | E-35/36 | 1/2/3 词最长匹配；未命中保持自身键；非相邻不合并 |
| 12 | `idx_norm_idempotent_50` | E-37 | 50 样本二次归一相等（50/50） |
| 13 | `idx_norm_empty_dropped` | E-36 | `"（）"`/`"   "`/纯停用词 → `empty_key=0` + 3 警告 |
| 14 | `idx_tokenize_chinese` | E-27 | 固定 3 例；`zh_tokens=4/4`（去「与」） |
| 15 | `idx_tokenize_english_mixed` | E-28 | `sc-index T-16 1.0 node.js` → 4/4；中英混排 2 例 |
| 16 | `idx_tokenize_punct_only` | E-33 | `""`/空白/`"！？。"`/`"的 the of"` → 0 词项、`empty_key=0` |
| 17 | `idx_tokenize_deterministic_100` | E-32 | 同文本 100 次 → 单一序列摘要 |
| 18 | `idx_tokenize_limits_truncate` | E-34 | 20,001→20,000；65 字符丢弃；中文/emoji 4 组截断后合法 UTF-8 |
| 19 | `idx_search_empty_query` | E-49 | `text=""`/`terms=[]`/`text="的 the"` → `Err(empty_query)` |
| 20 | `idx_search_empty_index_no_hit` | E-50/51 | 空索引 → `Ok` 空；无害词 → `Ok` 空 + 0 警告 |
| 21 | `idx_search_topk_bounds` | E-52 | `0/101/u16::MAX` → `Err`；`1/100` → `Ok` 且 `hits ≤ top_k` |
| 22 | `idx_query_shape_truncate` | E-48/53 | 65 词 → 前 64 + `truncated` + `query_truncated`；`.*`/`[` 当普通标点 |
| 23 | `idx_hit_fields_closed` | E-54 | 4 字段穷尽解构；`matched_terms ≤8` 升序；`fields` 至少 1 项 |
| 24 | `idx_sort_rule_stable` | E-55/56 | 同分 `b/a/c` → `a,b,c`；100 次单序摘要 |
| 25 | `idx_score_recompute` | E-40 | §2.4.3 表 8 组逐条相等（`diff=0`）+ 100 次重算 |
| 26 | `idx_field_weight_order` | E-46 | canonical→alias→tag→text 严格递减（4/4） |
| 27 | `idx_doc_input_invalid` | E-17/18 | 空/空白/129 字符/`\u{0}`/`\u{7f}`/1,048,577 字符 → `Err(invalid_doc)` |
| 28 | `idx_terms_limit_warning` | E-19 | 21 项 → 20 + `truncated`；空项/101 字符 → 丢弃 + 2 警告，文档仍入索引 |
| 29 | `idx_error_code_detail_clamped` | E-09/60/63 | 6 码 ×2 例 → `unknown_code=0`；500 字符入参 → `detail` ≤33 码位 |
| 30 | `idx_outcome_exclusive` | E-59/62 | 失败用例 `mixed_state=0`；`ToolError/ParseFailure/anyhow` 引用 0 |
| 31 | `idx_warning_namespace` | E-66 | `Err.code` ∩ 警告码 = ∅；`warnings ≤200` 且有序 |
| 32 | `idx_rules_single_source` | E-10 | 词表一次读全；≤128/≤256；权重 4 行；无站点/夹具名 |
| 33 | `idx_determinism_100` | E-04 | 全流程 100 次 → `runs=100 identical=true` |
| 34 | `idx_concurrency_8` | E-13/58 | 8 线程 ×100 次与串行一致（`mismatch=0`、`panic=0`） |
| 35 | `idx_recall_fixture_25` | A-14 | `recall@3 ≥0.80`、`top1 ≥0.60`、`empty_hit=0` |
| 36 | `idx_perf_query_build`（`#[ignore]`） | E-01/06/15 | `query_p95 ≤20ms`、`build_p95 ≤2000ms`、`peak ≤64MiB` |

**验收落点**：`A-02`→1–4,27,28；`A-03`→14–16；`A-04`→8,9；`A-05`→10–13；`A-06`→1–7；`A-07`→19–23,30；`A-08`→24–26；`A-09`→18,21,29；`A-10`→17,33,34；`A-11`→36；`A-12/A-13`→静态（fmt/clippy/verify_deps/hygiene/计数/行数）；`A-14`→35。

### 2.6.3 测试支撑（`tests/support/mod.rs`，62 行）

1. `fixtures_root()` = `CARGO_MANIFEST_DIR/../../fixtures`（与 T-15 同构但独立实现）。
2. `read_text(rel) -> String`：只读，缺失即 panic（测试内允许）。
3. `doc(id, text)` / `doc_terms(id, text, terms)` → `IndexDoc`。
4. `search_digest(&SearchResult) -> String`：`format!("{r:?}")`（不引 `sha2`，沿用 `D-07`）。
5. `fake_tokenizer(&'static [&'static str]) -> Arc<dyn Tokenizer>`：按固定词表切分，**不依赖 jieba 词典**，使 8 组分数可精确复算。
6. 25 条金标读取：极简 JSON 子集解析（字符串/数组/三键对象），不引 `serde`。

### 2.6.4 夹具派生（`Q-13`，一次性、不入库脚本）

| 步骤 | 动作 | 产物 |
| --- | --- | --- |
| 1 | 一次性 `python3 -c` + `html.parser`：去标签 → 折叠空白 → 写 5 篇 | `fixtures/index/{tech_blog,indie_blog,media_column,forum_qna,wiki_entry}.txt` |
| 2 | 人工从每篇 20 句 `must_include` 挑 5 条 2–4 字术语 | `fixtures/index/expected/queries.json`（25 条） |
| 3 | 冻结并 `git add`，此后只读 | `git status --short fixtures/` 前后一致 |

**金标 schema**：`[{"query":"缓存穿透","expected_doc":"forum_qna"}, …]`；`expected_doc` = `doc_id` = 文件名（无扩展名）。
**派生纪律**：不新增 `scripts/**`（`E-69`）、不 dev-depend `sc-parser`（`dev_edges=0`）、派生脚本不入库。

### 2.6.5 召回与性能口径

| 口径 | 计算 | 门槛 | 未达 |
| --- | --- | --- | --- |
| `recall@3` | 25 条中 `expected_doc` 在 top-3 的比例 | ≥0.80（≥20/25） | 实测 + 「部分通过」，不改金标 |
| `top1` | `expected_doc` 为第 1 条的比例 | ≥0.60（≥15/25） | 同上 |
| `empty_hit` | 合法查询 0 命中条数 | 0 | 同上 |
| 排序稳定 | 25 条 ×4 次 | 顺序逐字节一致 | 同上 |
| 确定性 | 25 条 ×100 次 | 单一摘要 | 同上 |
| `query_p95_ms` | 10,000 条 × ≤2,000 字符，预热后，release | ≤20 ms | 按 `E-02` 登记 |
| `build_p95_ms` | 同集合一次构建 | ≤2,000 ms | 同上 |
| `peak_extra_mib` | 构建期 RSS 增量（不含 jieba 词典） | ≤64 MiB | 同上（R-4） |

> `fixtures/web/` 仅 10 页（2.7–3.1 KB/页）→ 召回结论须注明「代理语料」（`IDX-G-10`）；性能语料用 5 篇派生文本循环拼接至 10,000 条（每条裁到 ≤2,000 字符）。

## 2.7 依赖与门禁

### 2.7.1 `crates/sc-index/Cargo.toml` 草案

```toml
[dependencies]
sc-core = { workspace = true }
jieba-rs = { version = "=0.11.0", default-features = false, features = ["default-dict"] }
```

| 决策 | 理由 |
| --- | --- |
| `=0.11.0` 精确 pin | 词典/切分随版本漂移会改分数与召回（R-1） |
| `default-features=false` + 仅 `default-dict` | 关闭 `textrank`/`tfidf`（避免 `ordered-float`），保留内嵌词典（`Q-12`） |
| 不引 `serde`/`serde_json`/`anyhow`/`thiserror`/`sha2`/`regex` | `E-68` 的「唯一直接外部依赖」；错误 `Display` 手写、摘要用 `Debug` |
| 不加 `[dev-dependencies]`/`[features]` | `dev_edges=0`；夹具派生不依赖 `sc-parser` |

### 2.7.2 `contracts.py` 白名单登记（28 条新增，`owner_task="T-16"`）

**直接 1 条**：`jieba-rs 0.11.0 / MIT`。**传递 27 条**：

| 分组 | 条目（version / license） |
| --- | --- |
| jieba | `jieba-macros 0.11.0 / MIT` |
| 底座 | `bytecount 0.6.9 / Apache-2.0/MIT`、`dary_heap 0.3.9`、`hashbrown 0.16.1`、`allocator-api2 0.2.21`、`foldhash 0.2.0 / Zlib`、`equivalent 1.0.3`（均 `MIT OR Apache-2.0` 或 `Apache-2.0 OR MIT`） |
| 内嵌词典 | `include-flate 0.3.5`、`include-flate-codegen 0.3.5`、`include-flate-compress 0.3.5`（均 `Apache-2.0`）、`libflate 2.3.2 / MIT`、`libflate_lz77 2.3.0 / MIT`、`rle-decode-fast 1.0.3`、`adler32 1.2.0 / Zlib`、`no_std_io2 0.9.4` |
| zstd 链路 | `zstd 0.14.5`、`zstd-safe 8.4.0`、`zstd-sys 2.2.0+zstd.1.6.0 / BSD-3-Clause AND BSD-2-Clause`、`cc 1.11.3`、`jobserver 0.1.35`、`find-msvc-tools 0.1.15`、`pkg-config 0.3.34`、`shlex 2.0.1` |
| proc-macro | `proc-macro-error3 3.1.1`、`proc-macro-error-attr3 3.1.1` |
| target 超集 | `getrandom 0.4.3`、`r-efi 6.0.0 / MIT OR Apache-2.0 OR LGPL-2.1-or-later` |

**已登记、无需新增（9 个）**：`cfg-if`、`crc32fast`、`libc`(0.2.191)、`memchr`、`proc-macro2`、`quote`、`rustc-hash`(2.1.3)、`syn`(3.0.10)、`unicode-ident`。

**登记纪律**

1. 以 `cargo metadata` 的 **packages 全集**为准（含 `getrandom`/`r-efi` 这类 target 超集）；实测 tree 36 包 vs metadata 37 包——只按 tree 登记会 `unlisted>0`。
2. 直接依赖用 `=0.11.0` 式精确版本，传递用裸版本号（与既有条目一致）。
3. **只加不改**：现有 **115 条**（114 个不重名）不删不改，`syn` 两条并存的事实保留；登记后总计 143 条。
4. 期望：`python3 -B scripts/verify_deps.py` → `passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21`、`CONTRACT_SHA256` 不变。

### 2.7.3 许可证与 `deny.toml`

| 许可证 | 覆盖新增包 | 现状 | 结论 |
| --- | --- | --- | --- |
| MIT / Apache-2.0 / OR | 绝大多数 | allow 已含 | 通过 |
| BSD-3 / BSD-2 | `zstd`/`zstd-safe`/`zstd-sys` | allow 已含 | 通过 |
| Zlib | `adler32`、`foldhash` | allow 已含 | 通过 |
| `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | `r-efi` | 无 LGPL，但 OR 分支命中 MIT | 通过（报告说明未启用 LGPL 分支） |
| `Apache-2.0/MIT`（`/` 语义） | `bytecount` | allow 无此写法 | **R-6**：若 `cargo-deny` 报未知 SPDX，只加 1 条 `[[licenses.exceptions]]`（`name="bytecount"`, `allow=["Apache-2.0","MIT"]`） |

`deny.toml` 预期零改；除 R-6 的 1 条例外，不动 `allow`/`bans`/`advisories`。

### 2.7.4 离线与首次拉取（`IDX-G-03`）

1. 宿主机联网一次：`cargo fetch`/`cargo build -p sc-index`，把 `jieba-rs` 及 37 包写入 `~/.cargo`（实测原为 0 命中）。
2. 沙箱只编译：`cargo build -p sc-index --offline`（与偏好「沙箱只编译」一致）。
3. `zstd-sys` 需 `cc`（macOS clang / Linux gcc）；缺失属环境问题，记 `EXIT_ENV` 证据，不改代码。
4. 证据：`cargo tree -p sc-index --edges normal --depth 1` 外部直接依赖仅 `jieba-rs`。

### 2.7.5 零改动清单（`E-69`）

| 项 | 结论 |
| --- | --- |
| `scripts/**`（除 `contracts.py` 的 28 条） | 零 diff |
| workspace 根 `Cargo.toml` | 零 diff（9 成员、21 边不变） |
| `deny.toml` | 预期零 diff（仅 R-6 时 +1 条 exceptions） |
| `docs/specs/**`（除本文）/`docs/todo.md` | 零 diff |
| `fixtures/web/**` | 零 diff；只新增 `fixtures/index/` |

## 2.8 与 T-15 / T-17 / T-20 的边界

| 相邻任务 | 交界 | 本任务承诺 | 本任务不做 |
| --- | --- | --- | --- |
| T-15 `kp_extract` | 归一语义 | `N(s)` 5 步逐字符等价；8 对齐样例 + 50 样本幂等 | 不共享代码（`sc-core::text` 为 `pub(crate)`）、不复用 `tlk_`/`support/kp.rs`/`fixtures/kp/`；不写 `KpCandidate` |
| T-17 `kp_match` | 调用方 | 提供 `IndexDoc`/`Query`/`SearchResult`；依赖边已存在 | 不做三分类/合并/快照；不映射 `KpCandidate → IndexDoc` |
| T-20 运行时 | 间接使用 | 同步 CPU 组件，由上层 `spawn_blocking` 包裹；不建线程/超时（`E-65`） | 不做工具注册/`invoke`；不调模型/embedding |
| T-09/T-10/T-13 | 输入来源 | 只接已解析纯文本 | 不解析 HTML/PDF/DOCX/MD；不引 `sc-parser` 类型 |
| T-08 存储 | 持久化 | 仅内存、进程内全量重建 | 不落盘、不写 `redb`、不生成 `doc_id`/`hash` |

## 2.9 风险登记（10 项）

| # | 风险 | 触发 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **词典漂移** | `jieba-rs` 升版/换 feature | 词项、`df`、分数、召回全变，金标失效 | `=0.11.0` + `Cargo.lock`；固定 3 例分词断言；升版须重跑 25 条金标 |
| R-2 | **定点溢出** | `tf_eff` 上限 200,000 超出窄整数 | 分数低估、`as` 截断（已禁用） | `tf: u32` 无损（§2.3.2）；禁 `as`；C5/C6 断言；内存测算按 9 B/posting 复核 |
| R-3 | **重复 doc_id** | 调用方误传同 id | 静默丢文档、统计错 | 预校验 `BTreeSet<&str>` → `Err(duplicate_doc)`；`idx_build_duplicate_doc` |
| R-4 | **内存超 64 MiB** | 纯中文 1,000 词/条 → 98.5 MiB | `E-06` 未过 | SoA 9 B；语料用真实派生文本（~700 词/条）；预留 varint 扩展点；超预算按 `E-02` 登记 |
| R-5 | **top_k 排序不稳** | 比较器缺键或非全序 | 同分顺序随平台/插入序变化 | 4 键全序 + `sort_by`；同分 3 条断言 `a,b,c`；100 次摘要 |
| R-6 | **许可证/SPDX 异常** | `bytecount` 的 `/` 写法；`r-efi` 的 LGPL 分支 | `cargo deny` 失败 | 仅对 `bytecount` 加 1 条 exceptions；报告说明未启用 LGPL；不改 `allow` |
| R-7 | **同义词环** | A→B、B→A 或目标再作左值 | 无限展开、二次改写破坏幂等 | 构建期「目标是否作左值」检测 → `rules_invalid`；短语窗口用例断言 |
| R-8 | **召回不达标** | 代理语料小、同义表覆盖不足、中文短语被切碎 | `recall@3 <0.80` / `top1 <0.60` | 1–3 词短语窗口；召回与性能分列；未达「部分通过」+ 实测，不改金标 |
| R-9 | **与 T-15 归一漂移** | 两套实现各自演化 | 同术语键不同，召回漏 | 50 样本 + 8 对齐样例同值断言；公式与 `KEEP_SYMBOLS` 7 项逐字符对齐并集中登记 |
| R-10 | **缺 C 工具链/离线不可编译** | 沙箱无 `cc` 或无 `jieba-rs` 缓存 | 编译失败（非代码问题） | 宿主机先 `cargo fetch`；沙箱 `--offline`；`zstd-sys` 用系统 clang；失败记环境证据 |

## 2.10 回滚清单

| 层 | 回滚动作 | 校验 |
| --- | --- | --- |
| 依赖 | `crates/sc-index/Cargo.toml` 删 `jieba-rs` 行；`git restore Cargo.lock` | `cargo metadata` 无 `jieba` 系包 |
| 白名单 | `contracts.py` 删 28 条 `owner_task="T-16"` | `verify_deps` → `unlisted=0 stale=0`、指纹回基线 |
| 代码 | 删 `src/{api,rules,normalize,tokenize,inverted,score}.rs`；`git restore src/lib.rs` | `wc -l src/lib.rs` = 3 |
| 测试 | 删 `crates/sc-index/tests/`（7 文件） | `--list | grep -c '^idx_'` = 0 |
| 夹具 | 删 `fixtures/index/`；不触碰 `fixtures/web/` | `git status --short fixtures/` 干净 |
| 文档 | 删本 `design.md`；`todo.md` 第 71 行保持「未开始 0%」 | `git status` 一致 |
| 门禁 | 若加过 `bytecount` exceptions 则删除 | `cargo deny check licenses` 仍通过（无新包） |

**顺序**：先删依赖 → 再删白名单 → 后删代码/测试/夹具；否则 `stale>0` 会让 `verify_deps` 短暂失败。

## 2.11 需确认项

**0 项。** `IDX-Q-01…18` 全按推荐 A 落定（§0.1）。本文新增的 3 个实现细节（①入口只 `pub mod`、②词表用 `.rs` 常量、③分词双通道）均由实测门禁与 `jieba` 行为**倒推为唯一可行解**，非待裁决项；「`tf` 用 `u32`」已在 §2.3.2 定案（消除 R-2 的窄整数分支），不构成开放问题。