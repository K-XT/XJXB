# 需求规格 · sc-index 检索索引首个切片（T-16）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**IDX-Q-01…18 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**74 条**（`IDX-E-01…IDX-E-74`；类型分布见附录 A）
> 特性锚点：**F4**；对应 `docs/todo.md` 第 **71** 行 **T-16**「`sc-index`：`jieba-rs` 分词 + 术语归一 + 倒排召回」，crate `sc-index`（A8，未开始 0%）
> 上游基线：`docs/project-overview.md` §5 F4 / §10（F4 → A8 `sc-index` / A5 `sc-tools` → RT-05/RT-06）· `docs/architecture.md` §2 A8 / §3 ADR-04 / §7（倒排索引放内存、启动重建）· `docs/development.md` §4.2（`sc-index` 同步、CPU 密集、`spawn_blocking`）/ §7 RT-05、RT-06 · `docs/specs/workspace_skeleton/spec.md` §5.2.1-3（允许依赖边 `sc-index → sc-core`）/ §5.5.1-7（L1–L5 分层）· `docs/specs/sc_core_domain/spec.md` §6.1/§6.5（`Kp`/`Tag` 上限）· `docs/specs/sc_parser/spec.md` §6.3（`Block.text` 上限）/ §6.4（`ParseDocument`）· `docs/specs/sc_parser_docs/spec.md` §6/§7.3（七类块封闭、与 T-09 契约同构）· `docs/specs/sc_tools/kp_extract/spec.md` §1.4/§5.2/§6（T-15 边界与归一公式）· `docs/specs/sc_tools/kp_extract/design.md` §2.4.1（`N(s)` 归一公式）· `docs/specs/sc_tools/kp_extract/report.md`（T-15 预算与偏差教训）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`IDX-E-01…74`、`IDX-A-01…14`、`IDX-Q-01…18`、`IDX-G-01…10`。**不重定义** T-06/T-07/T-09/T-10/T-11/T-12/T-13/T-14/T-15 的任何既有编号。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`scripts/**`、`fixtures/**`、`deny.toml`；冲突只登记在附录 C，缺口只登记在附录 E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现、不引入依赖。
> 4. **不假设** T-15 代码、T-17 `kp_match`、T-20 运行时、T-08 存储已就位；调用方只以测试桩表达。
> 5. **冲突遵循上游**：依赖方向以 `workspace_skeleton` §5.2.1-3 为准（`sc-index` 只允许依赖 `sc-core`，**不可**引用 `sc-parser`/`sc-tools` 的类型）；类型/上限以 `sc-core` 为准；不持久化以 `architecture` §2/§7 为准；并行裁决项全部进附录 B，正文按推荐 A 起草。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-index/src/lib.rs` 仅 **3** 行 `//!`（职责/组件/本 crate 不做），无 `mod`、无任何可用 API；`crates/sc-index/Cargo.toml` 只有 1 条内部依赖 `sc-core`，**外部依赖 0**，无 `[features]`、无 `[dev-dependencies]`。
> - `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 为 **116** 条，**无 `jieba-rs`**、无 `jieba` 相关条目；`EXPECTED_MEMBER_COUNT=9`、`EXPECTED_ALLOWED_EDGE_COUNT=21`。
> - `scripts/verify_deps.py`：9 项检查；`check_dev_edges` 对 workspace 内部 dev/build 依赖边**直接判失败**（`dev_edges=0 build_edges=0`）。
> - `scripts/check_repo_hygiene.py:17` 的 `SKELETON_PHASE_CRATES = 9 成员 − {sc-core, sc-ingest, sc-tools}` ⇒ **含 `sc-index`**；入口 `crates/sc-index/src/lib.rs` 受 `ENTRY_MAX_LINES=15` 且去注释后不得出现 `struct `/`enum `/`impl `/`trait `/`use `/`const `/`static `（`BUSINESS_KEYWORDS`，2026-11-25 实测）。
> - 本机 `~/.cargo/registry/index/.../.cache` 与 `~/.cargo/registry/cache` **均无 `jieba-rs`**；仅缓存 `regex`/`regex-automata`/`regex-syntax`/`ordered-float`/`memmap2`/`serde` 等可见包 ⇒ 首次 `cargo fetch` 必须宿主机联网（`IDX-G-03`）。
> - `fixtures/web/` 10 页（2,746–3,135 B/页）+ `expected/`；`fixtures/index/` **不存在**；`fixtures/kp/` **不存在**；`crates/sc-index/tests/` **不存在**。
> - `sc-core::knowledge`：`MAX_CANONICAL_NAME_CHARS=200`、`MAX_DEFINITION_CHARS=4_000`、`MAX_ALIASES=20`、`MAX_ALIAS_CHARS=100`、`MAX_TAGS=20`、`MAX_TAG_CHARS=50`、`MAX_QUOTE_CHARS=2_000`；`KpType::{Concept,Method,Case,Tool}`、`Difficulty(1..=5)` 均 `pub`。
> - `sc-core::text` 为 **`pub(crate)`**（`crates/sc-core/src/lib.rs:11`）⇒ 跨 crate 不可复用，T-15 与 T-16 各有一套等价归一（`IDX-G-09`）。
> - `crates/sc-parser/src/api.rs`：`ParseDocument{blocks,text,metadata,confidence,warnings,stats}` 无 `doc_id`；`Block` 七类封闭；`Block.text` 0–1,048,576 字符（`docs/specs/sc_parser/spec.md` §6.3）。
> - T-15 `report.md` 实测：`src 621 > 450`、`tests 489 > 400` 判未通过；本规格把「预算未达」写成可复核条款（`IDX-E-72`），不沿用 T-15 的超预算。

> **范围**：只覆盖 `sc-index` 的**索引文档输入契约、中文/英文/混合分词、词元与术语归一、内存倒排构建、查询召回、分数与排序、截断与降级、错误语义、确定性/并发、依赖白名单、预算与召回验收**。**不含** HTML/PDF/DOCX/MD 解析（T-09/T-10/T-13）、知识点抽取（T-15）、跨源三分类/合并/快照（T-17）、落库与 ID（T-08）、树挂载（T-18/T-19）、模型调用与工具注册（T-20）、向量/embedding 检索（`architecture` §10 演进而非预建）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把已解析纯文本切分为词项、做术语归一并在内存倒排上召回候选文档，实现 F4「去重召回」的本地检索底座。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 索引文档集合 | 调用方（T-17 / 测试桩） | 0–100,000 条 `IndexDoc`：`doc_id`（1–128 字符）、`text`（1–1,048,576 字符）、`terms`（0–20 项、每项 1–100 字符） |
| I-2 | 查询 | 调用方 / 默认值 | `Query`：`text`（可选，1–4,096 字符）或 `terms`（0–20 项），`top_k`（默认 20，`1..=100`） |
| I-3 | 内置词表 | 本组件内部（只读） | 分词词典（`jieba-rs` 内嵌）、停用词表（≤128 项）、同义词/别名归一键表（≤256 项）、字段权重表（≤4 行）、分数参数 |
| I-4 | 夹具 | `fixtures/`（只读） | `fixtures/web/` 5–10 篇派生纯文本；`fixtures/index/expected/` 查询金标（实现期一次性冻结） |

> 本组件**不接收**原始字节、HTML、URL、`ParseDocument`、`KpCandidate`、`ToolResult`、模型/数据库句柄；**无**用户入口、定时任务、消息订阅；是**同步 CPU 组件**，并发与超时由调用方决定（`architecture` §2 A8、`development.md` §4.2）。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 检索结果 | 调用方 / 测试 | `IndexOutcome`：`Ok(SearchResult)` 或 `Err(IndexError)` |
| O-2 | 命中项 | 同上 | 每条 4 字段：`doc_id`、`score`、`matched_terms`、`fields` |
| O-3 | 统计 | 同上 | `docs_indexed`/`terms_indexed`/`query_tokens`/`hits_out`/`truncated`；**无时间字段、无正文** |
| O-4 | 证据 | 验收 / 评审 | 用例计数、召回指标、确定性/并发结果、依赖与门禁输出、行数 |

## 1.4 职责边界

**本组件负责**：①索引文档输入校验与规模上限；②中文/英文/混合分词与词元归一；③术语归一（同义词/别名 → 归一键）；④内存倒排构建与全量重建；⑤查询召回、分数、排序、截断；⑥错误与降级；⑦只读并发安全。

**本组件不做**：
1. **不重写 `sc-parser`**：不解析 HTML/PDF/DOCX/MD、不嗅探格式、不重排块、不改 `ParseDocument.text`/`confidence`/`stats`、不新增第 8 类块（`SC3-E-44`、`SC4-E-38`）。
2. **不重写 T-15 `kp_extract`**：不抽候选、不生成规范名/别名/类型/难度、不做同文档合并、不改 `KpCandidate` 8 字段（`TLK-E-42`）。
3. **不引用 `sc-parser`/`sc-tools` 类型**：依赖边只允许 `sc-index → sc-core`（`workspace_skeleton` §5.2.1-3）；`ParseDocument`/`KpCandidate` 均不可作为本 crate 的输入。
4. **不做 F4 的判定**：不做重复/补充/冲突三分类、不合并、不快照、不撤销、不生成 `decision_log`（T-17）。
5. **不生成实体与 ID**：不构造 `Kp`/`Source`、不生成 `KpId`/`SourceId`/ULID、不算 `content_hash`（T-08/T-17）。
6. **不联网、不调模型**：无网络客户端、无 prompt、无模型/embedding 客户端、无积分；不做向量检索（`architecture` §10）。
7. **不写盘、不持久化**：无文件、无 `redb`、无缓存、无日志文件；索引每次进程内重建（`architecture` §2 A8/§7）。
8. **不做工具注册**：`ToolName`/`ToolArgs`/`invoke` 归 T-14/T-20。

> 边界口径：凡「需理解语义、需外部知识、需跨文档判定」的工作（同义判定、三分类、重要度）都不属本组件；本组件只做「可分词 + 可复算 + 可重建」的倒排召回。

---

# 2. 领域术语

**索引文档（IndexDoc）**
: 调用方交给本组件建索引的一条只读记录，由文档标识、纯文本与可选检索术语组成；不等于 `ParseDocument`，也不等于 `KpCandidate`。

**文档标识（doc_id）**
: 调用方为一条 `IndexDoc` 提供的稳定标识，1–128 字符；本组件不生成、不改写、不校验其业务来源。

**词项（token）**
: 由正文或术语经分词、词元归一后得到的比较单位；同一词项可来自多个字段。

**归一键（normalized key）**
: 词项再做全半角统一、大小写折叠、空白折叠、符号白名单与术语映射后的字符串，**仅用于比较与倒排键**，不回写原文。

**词元归一（token normalize）**
: 与 T-15 `normalize` 逐字符等价的字符级变换（全半角、大小写、空白、符号白名单）；不含分词、不含同义词映射。

**术语归一（term canonicalization）**
: 在词元归一之上叠加「同义词/别名 → 归一键」映射，使同一对象的不同写法落到同一倒排键；是本组件新增能力，T-15 不做。

**停用词（stopword）**
: 不进入倒排键的高频虚词；仍计入分词与统计，但不得单独产生命中。

**倒排表（posting list）**
: 一个归一键到「文档标识 + 词频 + 字段来源」的映射；本组件只建一张倒排表，不建正排库。

**文档频率（df）**
: 含某归一键的索引文档数，按全量索引一次性计算；与文档总数一起决定分数。

**字段权重（field weight）**
: 同一归一键来自 `text`/`canonical`/`alias`/`tag` 四类字段时的固定加权系数，单点登记、可复算。

**命中（SearchHit）**
: 一条满足查询的索引文档结果，含文档标识、分数、命中的归一键（≤8）与字段来源集合。

**top_k**
: 调用方要求返回的最大命中数，`1..=100`，默认 20；与 `architecture` ADR-04 的 top-20 口径一致。

**只读快照（immutable snapshot）**
: 构建完成后不可增删改的索引；查询只借用快照，重建产生新快照，不修改旧快照。

**确定性（determinism）**
: 相同输入与相同词表下，词项序列、倒排、分数、排序与统计逐字节相同，不依赖哈希迭代顺序、随机数、线程调度或系统时钟。

**如实登记（honest logging）**
: 未达门槛写作「未通过」并附实测数值，不得改金标、改阈值或写作「基本满足」。

---

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（T-17 `kp_match` / 测试桩）**：提供 `IndexDoc` 集合与查询，消费命中项并负责后续三分类与落库。
2. **未来调用方（T-20 Agent 运行时）**：在工具循环中经 T-17 间接使用本组件；本任务不假设其已就位。
3. **测试与评审者**：构造文档/查询矩阵，执行 `idx_` 用例，核对召回、确定性与门禁证据。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| `sc-core`（A7） | 仅复用上限常量、`KpType`/`Difficulty` 的类型语义作字段校验参照；不调用 IO、不构造 `Kp` |
| `jieba-rs`（编译期依赖） | 运行期纯本地分词；词典随 crate 内嵌或只读加载，**不联网、不下载、不写盘** |
| `fixtures/`（只读） | `fixtures/web/` 派生纯文本、`fixtures/index/expected/` 查询金标；不写、不联网、不新增公开语料 |

> **不连**云服务、模型网关、数据库、扩展宿主；依赖树不得出现网络客户端、异步运行时、模型客户端、数据库客户端。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-17 / T-20 / 测试桩)" as UP
participant "sc-index\n检索索引 (T-16)" as I
participant "sc-core\n上限常量 / 类型语义" as C
participant "内置词表\n词典/停用词/同义词" as D
participant "fixtures\n只读纯文本与查询金标" as F
UP --> I : IndexDoc[] (doc_id, text, terms)\n+ Query(text|terms, top_k)
I --> C : 复用上限常量与类型语义
I --> D : 只读分词与归一
I --> F : 只读(测试)
I --> UP : Ok(SearchResult) | Err(IndexError)
note right of I : 零网络/零写盘/零模型\n索引仅内存，进程内重建\n不引用 sc-parser / sc-tools 类型
@enduml
```

图中不展示内部模块、倒排结构、`jieba-rs` 内部实现与 T-17/T-08。

---

# 4. DFX 约束

> 本章 15 条（`IDX-E-01…15`）；预算为起草值，不可达时按 `IDX-E-02` 记录实测，不得把断言改成「只打印」。

## 4.1 性能 / 可靠性

1. **查询性能预算（IDX-E-01）**（普遍型）：The sc-index shall 在 release、4 核/8 GB 上，对 10,000 条索引文档（每条 `text ≤ 2,000` 字符）、查询 `≤64` 个词项、`top_k=20`，把「归一+倒排查找+排序」自身开销控制在 p95 ≤ 20 ms。
   a. 验收条件：单次查询、预热后、不含索引构建 → `p95_ms ≤ 20`；证据：`cargo test -p sc-index --release idx_perf_query -- --ignored --nocapture` 打印 `query_p95_ms`；落点：`IDX-A-11`。
2. **超预算如实登记（IDX-E-02）**（异常型）：If 实测超预算，then the 报告 shall 记录实测值、样本量、profile、是否含索引构建，并判「未通过」。
   a. 验收条件：报告出现「实测/target/budget/verdict」四列且 verdict 非「通过」；证据：每个数字可被命令原文复核；落点：`IDX-A-11/14`。
3. **不读时钟（IDX-E-03）**（普遍型）：The sc-index shall 不读系统时钟，不以 `Instant::now`/`SystemTime::now` 作业务、统计或超时来源；计时仅在测试内。
   a. 验收条件：业务路径命中 0；证据：`grep -rnE "Instant::now|SystemTime::now" crates/sc-index/src` = 0；落点：`IDX-A-10`。
4. **确定性（IDX-E-04）**（状态型）：While 索引文档、查询、词表完全相同，the sc-index shall 产生逐字节相同结果（词项序列、倒排键序、命中顺序、分数、统计），不依赖哈希迭代顺序、随机数或线程调度。
   a. 验收条件：重复 100 次 → 单一 `Debug` 摘要（`runs=100 identical=true`）；证据：`idx_determinism_100`；不引 `sha2`、不自写 sha256（沿用 T-14 `D-07`）；落点：`IDX-A-10`。
5. **失败面不 panic（IDX-E-05）**（普遍型）：The sc-index shall 把错误表达为 `Err(IndexError)` 或「丢弃词项+警告」，不得 `unwrap`/`expect`/`panic!`/`unreachable!`，不得因字符边界、索引越界或 `as` 截断 panic（测试断言除外）。
   a. 验收条件：1,000 组变异输入（空串、超长、emoji、组合符、NUL、超 top_k）→ `panic_count=0`；证据：变异用例 + `grep -rnE "unwrap\(|expect\(|panic!|unreachable!" crates/sc-index/src` = 0；落点：`IDX-A-09`。
6. **有界内存（IDX-E-06）**（状态型）：While 索引在 `IDX-E-25` 上限内，the sc-index shall 峰值额外内存 ≤ 64 MiB（不含 `jieba-rs` 常驻词典），不得复制第二份与全部 `text` 等长的缓冲，不得 OOM/abort。
   a. 验收条件：10,000 条 × 2,000 字符 → `peak_extra_mib ≤ 64`、`oom=false`；证据：`idx_perf_build`（`#[ignore]`）；落点：`IDX-A-11`。
7. **构建性能预算（IDX-E-15）**（异常型）：If 对 `IDX-E-25` 上限内的索引文档集合执行构建，then the sc-index shall 在 release、4 核/8 GB 上把「分词+归一+倒排装配」控制在 p95 ≤ 2,000 ms（10,000 条 × ≤2,000 字符）。
   a. 验收条件：`build_p95_ms ≤ 2,000` 且 `docs_indexed=10,000`；超预算按 `IDX-E-02` 登记；证据：`idx_perf_build --ignored --nocapture`；落点：`IDX-A-11`。

## 4.2 安全性 / 可维护性 / 兼容性

1. **零外访（IDX-E-07）**（普遍型）：The sc-index shall 不含 `std::net`、HTTP 客户端、`TcpStream`、DNS、远程加载；`doc_id`/术语只作字符串处理。
   a. 验收条件：网络关键字命中 0；证据：`grep -rnE "std::net|reqwest|ureq|TcpStream|lookup_host" crates/sc-index/src` + `cargo tree -p sc-index`；落点：`IDX-A-12`。
2. **运行路径零写盘（IDX-E-08）**（普遍型）：The sc-index shall 在运行路径不创建/写入/删除任何文件，不用临时文件、不写缓存、不写日志文件。
   a. 验收条件：构建/查询/失败/超限四类路径前后工作树（排除 `target/`）与 `$TMPDIR` 新增 0；证据：`grep -rnE "std::fs|File::|OpenOptions|tempfile" crates/sc-index/src` = 0；落点：`IDX-A-12`。
3. **错误/警告脱敏（IDX-E-09）**（普遍型）：The sc-index shall 把 `IndexError.detail` 与 `warnings[].detail` 截到 ≤32 个 Unicode 字符并追加 `…`；不得输出正文全文、`doc_id` 全文、词项全文、堆栈或模型名。
   a. 验收条件：500 字符入参触发失败 → `detail` 码位 ≤33；证据：`idx_error_detail_clamped` + 关键字 `grep` 0；落点：`IDX-A-09`。
4. **词表与权重单点登记（IDX-E-10）**（普遍型）：The sc-index shall 把停用词表、同义词/别名归一键表、字段权重、分数参数、上限常量与警告码集中在单一规则模块；不得散落在分支中，不得硬编码站点/夹具名。
   a. 验收条件：词表可被用例一次读全，项数在 `IDX-E-31/35` 上限内；证据：`idx_rules_single_source`；落点：`IDX-A-04/05`。
5. **公共 API 文档与门禁（IDX-E-11）**（普遍型）：The sc-index shall 为每个公共类型、常量与入口写 `///`，并写明「副作用/幂等/失败是否产生部分输出/是否持有全局状态/是否只读」。
   a. 验收条件：`cargo fmt -p sc-index -- --check` 与 `cargo clippy -p sc-index --all-targets -- -D warnings` 退出 0，公共项文档覆盖 100%；落点：`IDX-A-12`。
6. **契约版本（IDX-E-12）**（可选型）：Where 命中字段、查询选项或错误码新增，the sc-index shall 以 `IDX_CONTRACT_VERSION`（初始 `1`）标识；新增字段必须可选且有默认值；删除/改义须升主版本并登记。
   a. 验收条件：新增可选字段 → 旧调用方可编译，常量不变；证据：`grep -rn "IDX_CONTRACT_VERSION" crates/sc-index/src`；落点：`IDX-A-02`。
7. **不可变快照与只读并发（IDX-E-13）**（状态型）：While 多个查询共享同一索引快照，the sc-index shall 只允许 `&self` 查询、不修改快照；快照须可跨线程共享（`Send + Sync`），并发查询结果与串行一致。
   a. 验收条件：8 线程 × 100 次查询 → 结果与串行逐字节一致、`panic_count=0`、无 `static mut`/`OnceLock` 可变全局；证据：`idx_concurrency_8`；落点：`IDX-A-10`。
8. **不读环境与区域设置（IDX-E-14）**（普遍型）：The sc-index shall 不读环境变量、系统语言、locale、当前目录或用户配置决定分词/归一/排序行为；行为只由输入、内置词表与常量决定。
   a. 验收条件：`std::env::var`/`locale`/`LANG`/`current_dir` 命中 0；证据：`grep -rnE "env::var|current_dir|locale|LANG" crates/sc-index/src` = 0；落点：`IDX-A-10`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。`IDX-Q-01…18` 未裁决，正文按「推荐 A」执行；裁决后回写附录 B。

## 5.1 输入契约与索引生命周期

1. **输入为自有 IndexDoc（IDX-E-16）**（普遍型）：The sc-index shall 只接受 `&[IndexDoc]`（`IDX-Q-01` 推荐 A）作为建索引输入、`&Query` 作为查询输入；不得接受 `ParseDocument`、`KpCandidate`、`ToolResult`、原始字节或 URL——后两者分别属 `sc-parser`/`sc-tools`，引用即违反依赖矩阵。
   a. 验收条件：公共入口形参只含 `IndexDoc`/`Query`/选项 → 出现 `ParseDocument`/`KpCandidate`/`ToolResult`/`&[u8]` 即失败；证据：`grep -n "pub fn" -A 6 crates/sc-index/src` + `cargo tree -p sc-index` 不含 `sc-parser`/`sc-tools`；落点：`IDX-A-02`。
2. **doc_id 规则（IDX-E-17）**（异常型）：If `doc_id` 去首尾空白后为空、长度不在 `1..=128` 字符、含控制字符（`U+0000..=U+001F`、`U+007F`），then the sc-index shall 拒绝整次构建并返回 `idx.invalid_doc`（`field="doc_id"`），不跳过该条继续。
   a. 验收条件：空串、纯空白、129 字符、含 `\u{0}`、含 `\u{7f}` 各 1 例 → 全部 `Err`，`docs_indexed=0`；证据：`idx_doc_id_invalid`；落点：`IDX-A-02`。
3. **text 规则（IDX-E-18）**（异常型）：If `text` 去空白后为空、或字符数 > 1,048,576（与 `Block.text` 上限一致），then the sc-index shall 拒绝整次构建并返回 `idx.invalid_doc`（`field="text"`）；不得截断正文后静默建索引。
   a. 验收条件：空串、`" \n\t"`、1,048,577 字符各 1 例 → 全部 `Err`，不产生部分索引；证据：`idx_text_invalid`；落点：`IDX-A-02`。
4. **terms 规则（IDX-E-19）**（异常型）：If `terms` 超过 20 项、单项去空白后为空或 >100 字符，then the sc-index shall 丢弃该非法项并追加 `idx.term_dropped` 警告；超过 20 项时保留前 20 项并置 `truncated=true`；**不得**因单个非法词项拒绝整篇文档。
   a. 验收条件：21 项 → 20 项 + `truncated`；空项/101 字符项 → 丢弃 2 项 + 2 条警告，文档仍建索引；证据：`idx_terms_limit`；落点：`IDX-A-02/09`。
5. **空索引合法（IDX-E-20）**（普遍型）：The sc-index shall 接受 0 条 `IndexDoc` 并返回可用索引；对空索引查询返回 `Ok(hits=[])`，不得把空索引用作错误或 panic。
   a. 验收条件：`build(&[])` → `Ok`；`search` → `Ok(hits=0, docs_indexed=0)`；证据：`idx_build_empty`、`idx_search_empty_index`；落点：`IDX-A-06/07`。
6. **全量重建替换（IDX-E-21）**（状态型）：While 调用方需要更新索引，the sc-index shall 只提供「全量重建 → 新快照」路径；旧快照在 `IDX-E-13` 下保持只读可用，不得原地增删改（增量更新见 `IDX-Q-15`）。
   a. 验收条件：旧快照在重建后查询结果不变、新快照反映新文档集；`in_place_mutation=0`；证据：`idx_rebuild_replaces`；落点：`IDX-A-06`。
7. **不重写解析产物（IDX-E-22）**（普遍型）：The sc-index shall 不解析格式、不重排输入文本、不改写 `text`、不重算块结构、不按来源格式分支；只把 `text`/`terms` 当字符数据处理。
   a. 验收条件：输入 `text` 在构建前后逐字节相同（`text_mutated=0`）；证据：`grep -rnE "sc_parser|html|pdf|docx|markdown" crates/sc-index/src` = 0；落点：`IDX-A-02`。
8. **不生成 ID/hash（IDX-E-23）**（普遍型）：The sc-index shall 不生成 `KpId`/`SourceId`/ULID、不算 `content_hash`、不构造 `Kp`/`Source`；`doc_id` 由调用方提供并原样返回。
   a. 验收条件：`Ulid`/`KpId`/`SourceId`/`content_hash`/`hash` 命中 0；证据：`grep -rnE "Ulid|KpId|SourceId|content_hash" crates/sc-index/src` = 0；落点：`IDX-A-02/12`。
9. **索引仅内存、无跨进程恢复（IDX-E-24）**（状态型）：While 进程存活，the sc-index shall 只在内存持有索引；进程退出即失效，不落盘、不写 `redb`、不提供「从磁盘恢复索引」入口（`architecture` §2 A8/§7）。
   a. 验收条件：`std::fs`/`redb`/`db.`/序列化写盘命中 0；运行前后无持久化副作用；证据：`grep -rnE "redb|db\.|serde" crates/sc-index/src` = 0；落点：`IDX-A-12`。
10. **规模上限（IDX-E-25）**（异常型）：If 索引文档数 >100,000，then the sc-index shall 返回 `idx.limit_exceeded`（`field="docs"`）并拒绝整次构建，不得部分构建、不得丢文档后继续；If 单文档分词后词项数 >20,000，then shall 保留前 20,000 项并置 `truncated=true`（不整次失败）；If 单个归一键 >64 字符，then shall 丢弃该词项并追加 `idx.term_dropped`（`IDX-Q-07` 待裁决取值）。
    a. 验收条件：100,001 条 → `Err` 且 `docs_indexed=0`；20,001 词项 → 20,000 + `truncated`；65 字符词项 → 丢弃 + 警告；证据：`idx_limit_exceeded`；落点：`IDX-A-09`。
11. **调用方提供已解析文本（IDX-E-26）**（普遍型）：The sc-index shall 要求调用方传入已解析纯文本或已抽取术语；本组件不提供「URL/HTML/文件 → 文本」重载，不内置正文抽取，不猜编码。
    a. 验收条件：入口只有 `IndexDoc`/`Query`，无 `from_url`/`from_html`/`from_path`；证据：`grep -c "from_url\|from_html\|from_path" crates/sc-index/src` = 0；落点：`IDX-A-02`。

```plantuml
@startuml
participant "调用方" as UP
participant "sc-index" as I
participant "jieba-rs" as J
participant "词表/权重表" as R
UP -> I : IndexDoc[]
alt 文档数/字段越界
  I --> UP : Err(idx.limit_exceeded | idx.invalid_doc)
else 合法
  I -> J : 分词（纯本地）
  I -> R : 停用词 / 同义词 / 权重
  I -> I : 词元归一 → 术语归一 → 倒排装配
  I --> UP : Ok(Index snapshot)
end
UP -> I : Query(text | terms, top_k)
alt 空查询 / top_k 越界
  I --> UP : Err(idx.empty_query | idx.invalid_option)
else 合法
  I -> I : 归一 + 倒排查找 + 分数 + 排序 + 截断
  I --> UP : Ok(SearchResult)
end
note right of I : 无时钟/无缓存/无全局状态/无 IO
@enduml
```

**异常场景**：①传入 `ParseDocument`/`KpCandidate` → 类型层不可引用（依赖矩阵阻断）；②`IndexDoc` 列表为空 → `Ok` 空索引；③单文档 20,001 词项 → 截断 + 标记，不整次失败。

## 5.2 分词与归一

1. **中文分词（IDX-E-27）**（普遍型）：The sc-index shall 用 `jieba-rs` 精确模式对中文文本分词；不启用搜索引擎模式、不启用自定义新词发现；分词结果只用于建索引与查询，不回写原文。
   a. 验收条件：中文样例「知识点抽取与倒排召回」→ 词项切分与固定期望表一致（`zh_tokens=N/N`）；证据：`idx_tokenize_chinese`；落点：`IDX-A-03`。
2. **英文/数字/混合（IDX-E-28）**（普遍型）：The sc-index shall 把连续 ASCII 字母/数字/下划线/连字符/点号保留为英文词项，中文与英文相邻时按各自规则切分；混合文本不得整段丢弃或整段当一个词。
   a. 验收条件：`sc-index T-16 1.0 node.js` → 至少含 `sc-index`、`t-16`（或 `t`/`16` 的固定规则结果）、`1.0`、`node.js` 中 ≥3 项；英文句与中英混排各 2 例；证据：`idx_tokenize_english`、`idx_tokenize_mixed`；落点：`IDX-A-03`。
3. **词元归一：全半角与大小写（IDX-E-29）**（普遍型）：The sc-index shall 对词项执行与 T-15 `normalize` 逐字符等价的全半角统一（`U+FF01..=U+FF5E` 减 `0xFEE0`、`U+3000` → 空格）与逐 `char::to_lowercase` 大小写折叠；不做全量 NFKC、不做 locale 特例、不做形近字转换。
   a. 验收条件：`ＡＢＣ１２３`=`abc123`；`Machine`=`machine`；`Türkçe`=`türkçe`；证据：`idx_norm_fullwidth`、`idx_norm_casefold`；落点：`IDX-A-04/05`。
4. **词元归一：空白与符号白名单（IDX-E-30）**（普遍型）：The sc-index shall 把连续空白（空格、制表、换行、NBSP、全角空格）折为单半角空格并去首尾；保留字母、数字与 `+ # . _ - / &` 七符号，其余标点转单个空格；该白名单须与 T-15 `KEEP_SYMBOLS` 完全一致。
   a. 验收条件：`C++`/`C#`/`node.js`/`A/B`/`R&D` 各 1 例不被拆散（`symbols=5/5`）；全角括号转空格；证据：`idx_symbols_whitelist`；落点：`IDX-A-04`。
5. **停用词（IDX-E-31）**（普遍型）：The sc-index shall 用内置中英停用词表（合计 ≤128 项、单点登记）过滤倒排键；停用词仍计入 `query_tokens` 与文档词项统计，但不得单独产生命中；表内容不得含站点名、夹具名或业务专名。
   a. 验收条件：查询仅「的/是/the/of」→ `hits=0`；含停用词与实词的查询 → 只由实词召回；表项数 ≤128；证据：`idx_stopwords`；落点：`IDX-A-04`。
6. **分词确定性（IDX-E-32）**（状态型）：While 同一文本与同一词表，the sc-index shall 产生相同的词项序列（含顺序与重复次数），不依赖哈希迭代顺序或线程调度。
   a. 验收条件：同一文本 100 次分词 → 单一序列摘要（`runs=100 identical=true`）；证据：`idx_tokenize_deterministic`；落点：`IDX-A-10`。
7. **空文本/纯标点（IDX-E-33）**（异常型）：If 文本去空白后为空或只含标点/停用词，then the sc-index shall 产出 0 个倒排词项并正常返回 `Ok`；不得 `Err`、不得 panic、不得插入空键。
   a. 验收条件：`""`、`"   "`、`"！？。"`、`"的 the of"` 各 1 例 → `tokens=0`、`empty_key=0`；证据：`idx_tokenize_punct_only`；落点：`IDX-A-03`。
8. **词项上限与截断（IDX-E-34）**（异常型）：If 单文档词项数 >20,000 或单个词项（归一键）>64 字符，then the sc-index shall 对前者保留前 20,000 项、对后者丢弃该词项，均置 `truncated=true` 并追加 `idx.term_dropped`；截断只在 `char` 标量边界，禁止字节切片。
   a. 验收条件：20,001 词项 → 20,000；65 字符词项 → 丢弃；中文/emoji/组合符 4 组截断后输出合法 UTF-8；证据：`idx_token_limit`、`grep -nE "&text\[\.\.|as_bytes\(\)\[|String::truncate" crates/sc-index/src` = 0；落点：`IDX-A-09`。
9. **术语归一（IDX-E-35）**（普遍型）：The sc-index shall 在词元归一之后叠加「同义词/别名 → 归一键」映射（表 ≤256 项、单点登记、映射目标必须是已归一的键）；同一对象的不同写法必须落到同一归一键，并在 `matched_terms` 中回显归一键而非原文。
   a. 验收条件：`machine learning`/`机器学习`/`ML` 三条映射到同一键（`synonym_groups=3/3`）；未登记词保持自身键；证据：`idx_norm_synonym`；落点：`IDX-A-05`。
10. **归一为空则丢弃（IDX-E-36）**（异常型）：If 词项或术语归一后为空（纯标点、纯停用词、全被映射移除），then the sc-index shall 丢弃该词项并追加 `idx.term_dropped`；不得生成空归一键、不得用原文兜底。
    a. 验收条件：`"（）"`、`"   "`、纯停用词 3 例 → `empty_key=0`，警告 3 条；证据：`idx_norm_empty_dropped`；落点：`IDX-A-05`。
11. **归一幂等（IDX-E-37）**（状态型）：While 同一词项重复归一再归一，the sc-index shall 满足 `norm(norm(x)) == norm(x)`；术语映射不得产生二次改写。
    a. 验收条件：50 个样本（中/英/混排/符号/术语）二次归一相等（`idempotent=50/50`）；证据：`idx_norm_idempotent`；落点：`IDX-A-05`。
12. **词典与词表只读、随包内嵌（IDX-E-38）**（普遍型）：The sc-index shall 使用随 crate 内嵌或只读加载的词典/停用词/同义词表；不得运行时下载、不得读用户目录、不得写回词表、不得依赖外部文件路径（`IDX-Q-12` 待裁决内嵌 vs 外部只读）。
    a. 验收条件：`include_str!`/内嵌资源存在；`std::fs::read`/网络/写盘命中 0；证据：`grep -rnE "fs::read|download|http" crates/sc-index/src` = 0；落点：`IDX-A-12`。

**异常场景**：①未配对全角括号 → 归一为空格后可能空洞，丢弃词项不报错；②零宽字符/emoji → 零宽视为非白名单转空格，emoji 不进倒排键；③同义词表出现环（A→B、B→A）→ 构建期检测环并 `Err`，不得无限展开（`IDX-A-05` 追加用例）。

## 5.3 倒排索引构建

1. **倒排结构封闭（IDX-E-39）**（普遍型）：The sc-index shall 只产出「归一键 → 文档标识 + 词频 + 字段来源集合」的倒排表；不建正排库、不存原文、不存位置偏移、不存模型向量。
   a. 验收条件：倒排条目字段计数固定（`extra_field=0`）；`text` 在索引中不可检索（`raw_text_hits=0`）；证据：`idx_index_shape`；落点：`IDX-A-06`。
2. **分数可复算（IDX-E-40）**（普遍型）：The sc-index shall 用单一固定公式（`IDX-Q-08` 推荐 BM25，参数 `k1`/`b` 单点登记）把「词频、文档频率、文档长度、字段权重」合成非负整数定点分数；同输入同索引必须得到同分，不得用浮点平台相关结果或随机扰动。
   a. 验收条件：固定 6 组（单/多词、长/短文档、别名/正文）→ 与期望分逐条相等（`diff=0`）；同输入重算 100 次相等；证据：`idx_score_recompute`；落点：`IDX-A-08`。
3. **df/idf 全量计算（IDX-E-41）**（普遍型）：The sc-index shall 在构建期对全量索引一次性计算每个归一键的 `df` 与文档总数 `N`；查询期不得增量修改 `df`，不得使用「已返回结果」影响后续分数。
   a. 验收条件：同一查询在索引前/后追加无关文档（重建）时 `df` 只随新索引变化；`stale_df=0`；证据：`idx_df_full_scan`；落点：`IDX-A-06`。
4. **构建幂等（IDX-E-42）**（状态型）：While 同一 `IndexDoc` 集合与词表，the sc-index shall 构建出等价的倒排快照（键集合、postings 顺序、df、N 逐字节一致）。
   a. 验收条件：重复构建 100 次 → 单一摘要（`runs=100 identical=true`）；证据：`idx_build_idempotent`；落点：`IDX-A-06`。
5. **重复 doc_id 拒绝（IDX-E-43）**（异常型）：If 输入集合出现重复 `doc_id`，then the sc-index shall 返回 `idx.duplicate_doc`（`field="doc_id"`）并拒绝整次构建；不得后者覆盖、不得合并、不得静默跳过（`IDX-Q-06` 待裁决）。
   a. 验收条件：`["a","a"]` → `Err`，`docs_indexed=0`；`["a","b","a"]` 同；证据：`idx_build_duplicate_doc`；落点：`IDX-A-06`。
6. **构建零 IO（IDX-E-44）**（普遍型）：The sc-index shall 在构建期不读文件、不联网、不查数据库、不写日志；所有输入来自调用方与内嵌词表。
   a. 验收条件：构建路径 IO 关键字命中 0；证据：`grep -rnE "fs::|std::net|redb" crates/sc-index/src` = 0；落点：`IDX-A-12`。
7. **构建失败不返回半成品（IDX-E-45）**（异常型）：If 构建在校验或装配阶段失败，then the sc-index shall 返回 `Err` 且不暴露部分倒排；调用方旧快照不受影响；不得「部分文档可用 + 失败码」混合。
   a. 验收条件：任一非法文档 → `Err` 且无新快照句柄；`partial_index=0`；证据：`idx_build_failure_atomic`；落点：`IDX-A-06`。
8. **字段权重固定（IDX-E-46）**（普遍型）：The sc-index shall 用单点登记的字段权重表（`text`/`canonical`/`alias`/`tag` 四类，合计固定）计算分数；同一归一键在多个字段出现时按固定规则合并，不得按插入顺序或哈希顺序加权。
   a. 验收条件：同一词项分别只在正文/别名 → 分数严格有序且与权重表一致（`weight_order=N/N`）；证据：`idx_field_weight`；落点：`IDX-A-08`。
9. **构建后只读快照（IDX-E-47）**（状态型）：While 快照已返回，the sc-index shall 不再修改其倒排、计数或分数；任何更新都产生新快照。
   a. 验收条件：查询 1,000 次前后快照摘要不变（`snapshot_mutated=0`）；证据：`idx_snapshot_immutable`；落点：`IDX-A-10`。

**异常场景**：①`terms` 与 `text` 产生同一归一键 → 词频按固定规则合并（不重复计分两次）；②词表同义词映射到不存在的目标 → 构建期 `Err`（`idx.rules_invalid`）；③空索引 → 空倒排 + `N=0`，查询返回空。

## 5.4 查询与召回

1. **查询输入封闭（IDX-E-48）**（普遍型）：The sc-index shall 只接受 `Query{text?, terms, top_k}`；`text` 与 `terms` 至少一项非空；查询词项与索引词项走同一归一与停用词过滤；不得接受 SQL/DSL/正则/通配符。
   a. 验收条件：入口字段固定（`extra_field=0`）；正则元字符 `.*`/`[` 按普通标点处理，不解释为模式；证据：`idx_query_shape`；落点：`IDX-A-07`。
2. **空查询拒绝（IDX-E-49）**（异常型）：If `text` 去空白后为空且 `terms` 为空，或两者归一/停用词过滤后 0 个词项，then the sc-index shall 返回 `idx.empty_query`；不得返回「全量命中」或空 `Ok`（`IDX-Q-04` 待裁决）。
   a. 验收条件：`text=""`、`terms=[]`、`text="的 the"` 各 1 例 → `Err(idx.empty_query)`；证据：`idx_search_empty_query`；落点：`IDX-A-07`。
3. **空索引返回空命中（IDX-E-50）**（普遍型）：The sc-index shall 对 0 文档索引执行合法查询时返回 `Ok(hits=[], docs_indexed=0)`，不得 `Err`、不得 panic。
   a. 验收条件：空索引 + 合法查询 → `Ok` 空；证据：`idx_search_empty_index`；落点：`IDX-A-07`。
4. **无命中语义（IDX-E-51）**（事件型）：When 合法查询在非空索引中未命中任何文档，the sc-index shall 返回 `Ok(hits=[])`、`hits_out=0`，不追加警告（`IDX-Q-05` 待裁决是否加 `idx.no_hit`）。
   a. 验收条件：索引 `["a"]` + 查询「完全无关词」→ `Ok` 空、`warnings=0`；证据：`idx_search_no_hit`；落点：`IDX-A-07`。
5. **top_k 越界拒绝（IDX-E-52）**（异常型）：If `top_k` 不在 `1..=100`，then the sc-index shall 返回 `idx.invalid_option`（`field="top_k"`），不进入查询；默认 20。
   a. 验收条件：`0`/`101`/`u16::MAX` 各 1 例 → `Err`；`1`/`100` → `Ok` 且命中数 ≤ `top_k`；证据：`idx_search_topk_bounds`；落点：`IDX-A-07/09`。
6. **查询词项超限截断（IDX-E-53）**（异常型）：If 查询归一后词项数 >64，then the sc-index shall 保留前 64 项（按输入顺序）、置 `truncated=true` 并追加 `idx.query_truncated`；不得 `Err`、不得按分数挑选。
   a. 验收条件：65 个不同词 → 只前 64 参与召回，`truncated=true`；证据：`idx_query_truncate`；落点：`IDX-A-09`。
7. **命中字段封闭（IDX-E-54）**（普遍型）：The sc-index shall 使每条 `SearchHit` 恰含 `doc_id`、`score`、`matched_terms`（0–8 项、按归一键升序）、`fields`（`{text, canonical, alias, tag}` 子集、固定顺序）；不得含原文、位置、模型字段、内部 postings。
   a. 验收条件：字段计数 4（`extra_field=0`）；`matched_terms` ≤8 且升序；证据：`idx_hit_fields_closed`；落点：`IDX-A-07`。
8. **排序规则（IDX-E-55）**（普遍型）：The sc-index shall 按 `score` 降序、同分按 `doc_id` 的 UTF-8 字节序升序、再同按 `matched_terms` 升序；不得按插入顺序、哈希顺序或未登记权重排序。
   a. 验收条件：同分 3 条 `doc_id=b/a/c` → 顺序 `a,b,c`；证据：`idx_sort_rule`；落点：`IDX-A-08`。
9. **排序稳定（IDX-E-56）**（状态型）：While 同一查询在同一索引重复执行，the sc-index shall 返回逐字节相同的命中顺序与分数（含 `top_k` 截断边界）。
   a. 验收条件：100 次 → 单一序列摘要（`runs=100 identical=true`）；证据：`idx_sort_stable`；落点：`IDX-A-08`。
10. **只做倒排召回（IDX-E-57）**（普遍型）：The sc-index shall 只用倒排与归一键召回；不做向量/embedding、不做模型重排、不做同义判定（除登记的同义词表）、不做跨文档合并。
    a. 验收条件：`embedding`/`vector`/`model`/`cosine` 命中 0；证据：`grep -rnE "embedding|vector|cosine|model" crates/sc-index/src` = 0；落点：`IDX-A-07`。
11. **并发查询一致（IDX-E-58）**（状态型）：While 8 个线程对同一快照并发查询，the sc-index shall 返回与串行相同的结果与统计，不产生数据竞争或 panic。
    a. 验收条件：8 线程 × 100 次 → 串行/并发摘要一致（`concurrent_mismatch=0`）；证据：`idx_concurrency_8`；落点：`IDX-A-10`。

```plantuml
@startuml
participant "调用方" as UP
participant "sc-index" as I
UP -> I : Query(text|terms, top_k)
I -> I : 归一 + 停用词 + 术语映射
alt 0 个词项
  I --> UP : Err(idx.empty_query)
else top_k 越界
  I --> UP : Err(idx.invalid_option)
else 合法
  I -> I : 倒排查找 → 合并 postings → 分数
  I -> I : score 降序 + doc_id 升序 + top_k 截断
  alt 无命中
    I --> UP : Ok(hits=[], truncated=false)
  else 有命中
    I --> UP : Ok(≤top_k)
  end
end
note right of I : 只读快照；无模型/无向量/无 IO
@enduml
```

**异常场景**：①查询词全部被停用词过滤 → `Err(idx.empty_query)`（不返回全量）；②索引 1 条、`top_k=100` → 返回 1 条，不补空位；③同分同 `doc_id`（不可能，因 `doc_id` 唯一）→ 不触发。

## 5.5 错误与降级

1. **自有封闭错误类型（IDX-E-59）**（普遍型）：The sc-index shall 以 `IndexOutcome = Ok(SearchResult) | Err(IndexError)` 表达结果；`IndexError` 为自有封闭类型（码 + `field` + 截断 `detail`），不向上泄漏第三方类型、不复用 `ToolError`/`ParseFailure`；是否使用 `thiserror` 属实现选择（附录 C-7），但不得因此新增未登记外部包。
   a. 验收条件：失败类型 `=IndexError`；`ToolError`/`ParseFailure`/`anyhow` 命中 0；证据：`idx_error_type`、`grep -rnE "ToolError|ParseFailure|anyhow" crates/sc-index/src` = 0；落点：`IDX-A-12`。
2. **参数错误码（IDX-E-60）**（异常型）：If `doc_id`/`text`/`terms`/`top_k`/查询结构非法，then the sc-index shall 返回下列封闭码之一：`idx.invalid_doc`、`idx.invalid_option`、`idx.empty_query`、`idx.duplicate_doc`；不得新增未登记码、不得用 `parse.*`/`tool.*`/`kp.*` 冒充（`IDX-Q-03` 待裁决命名空间）。
   a. 验收条件：5 类参数错误各 2 例 → 码集合 ⊆ 上述 4 码（`unknown_code=0`）；`detail ≤33`；证据：`idx_error_codes`；落点：`IDX-A-02/07`。
3. **资源上限错误码（IDX-E-61）**（异常型）：If 文档数/词项数/内存超过 `IDX-E-25`/`IDX-E-06` 上限，then the sc-index shall 返回 `idx.limit_exceeded`（`field` 指明 `docs`/`tokens`/`memory`）或按 `IDX-E-25` 截断规则处理；不得 abort、不得 OOM 后继续。
   a. 验收条件：100,001 文档 → `Err`；20,001 词项 → 截断；`abort=0`；证据：`idx_limit_exceeded`；落点：`IDX-A-09`。
4. **结果与错误互斥（IDX-E-62）**（普遍型）：The sc-index shall 保证 `Err` 不携带命中、统计或警告，`Ok` 不携带错误码；不得「空命中 + 失败码」混合。
   a. 验收条件：全部失败用例 `mixed_state=0`、`partial_on_fail=0`；证据：`idx_outcome_exclusive`；落点：`IDX-A-07`。
5. **错误脱敏（IDX-E-63）**（普遍型）：The sc-index shall 把 `detail` 截到 ≤32 个 Unicode 字符 + `…`，`field` ≤32；不得输出正文、完整 `doc_id`、完整词项或堆栈。
   a. 验收条件：500 字符 `doc_id`/词项触发失败 → `detail` 码位 ≤33；证据：`idx_error_detail_clamped`；落点：`IDX-A-09`。
6. **未构建状态不可表示（IDX-E-64）**（异常型）：If 调用方试图在未构建状态下查询，then 类型层 shall 不存在该状态（索引只能由构建入口返回，不提供 `Default`/空构造）；若提供空索引，则按 `IDX-E-50` 返回 `Ok` 空。
   a. 验收条件：`impl Default for Index`/`Index::new()` 计数 0；证据：`grep -cE "impl Default for Index|Index::new" crates/sc-index/src` = 0；落点：`IDX-A-02`。
7. **不内置超时（IDX-E-65）**（普遍型）：The sc-index shall 不创建线程、不设超时、不异步等待；超时与并发策略由调用方（`spawn_blocking`/上层）负责。
   a. 验收条件：`std::thread`/`tokio`/`sleep`/`timeout` 命中 0；证据：`grep -rnE "std::thread|tokio|sleep|timeout" crates/sc-index/src` = 0；落点：`IDX-A-11`。
8. **警告码边界（IDX-E-66）**（可选型）：Where 降级产生警告，the sc-index shall 只在 `warnings[].code` 使用 `idx.term_dropped`/`idx.query_truncated`，不得把警告码用于 `Err`；警告按码升序、同码保持产生顺序，最多 200 条。
   a. 验收条件：`Err.code` 集合与警告码集合交集为空；警告 ≤200 且有序；证据：`idx_warning_namespace`；落点：`IDX-A-07`。

**异常场景**：①同义词表自环 → `idx.rules_invalid`（构建期，不进入查询）；②`top_k=0` → `idx.invalid_option`；③空查询与空索引同时出现 → 先判空查询（`idx.empty_query`），不返回空命中。

## 5.6 工程边界与门禁

1. **用例前缀与隔离（IDX-E-67）**（普遍型）：The T-16 测试 shall 用独立前缀 `idx_`，不改 `tl_`/`tlk_`/`sc3_`/`sc4_`/`si_`/`im_` 用例，不改其他 crate 的测试与夹具金标。
   a. 验收条件：`cargo test -p sc-index -- --list | grep -c '^idx_'` ≥24；其他 crate 用例计数不变；证据：计数命令 + `git diff --stat crates/*/tests`；落点：`IDX-A-13`。
2. **依赖白名单登记（IDX-E-68）**（普遍型）：The T-16 shall 把 `jieba-rs` 作为**唯一直接外部依赖**登记到 `EXTERNAL_DEPENDENCY_WHITELIST`（`owner_task="T-16"`、`kind="direct"`），并把 `cargo tree -p sc-index` 实测出的必需传递依赖按 `kind="transitive"` 一并登记；不得引入 `serde`/`serde_json`/`anyhow`/`thiserror`/`sha2`/`tokio`/`reqwest` 等额外直接依赖。
   a. 验收条件：`python3 -B scripts/verify_deps.py` → `passed=9 failed=0`、`unlisted=0 stale=0`；`cargo tree -p sc-index --edges normal --depth 1` 外部直接依赖仅 `jieba-rs`；证据：命令原文 + 白名单 diff；落点：`IDX-A-12`。
3. **门禁零改动（IDX-E-69）**（普遍型）：The T-16 shall 不改 `scripts/**`、`deny.toml`、`Cargo.toml` 的 workspace 依赖边；`sc-index` 依赖边保持 `sc-index → sc-core` 1 条（全仓 21 条不变）。
   a. 验收条件：`git diff --stat scripts/ deny.toml Cargo.toml` 空；`verify_deps` 输出 `allowed=21 actual=21 unexpected=0`；`check_repo_hygiene` 输出 `passed=8 failed=0 checked=6 violations=0`；落点：`IDX-A-12`。
4. **入口体积与关键字（IDX-E-70）**（普遍型）：The sc-index shall 保持 `src/lib.rs` ≤15 行且去注释后不含 `struct `/`enum `/`impl `/`trait `/`use `/`const `/`static `；业务实现放 `src/` 子模块，入口只用模块声明暴露（因 `sc-index` 仍在骨架期集合，`IDX-Q-14` 待裁决是否移出）。
   a. 验收条件：`wc -l crates/sc-index/src/lib.rs ≤15`；`grep -nE "struct |enum |impl |trait |use |const |static "`（去 `//` 行）= 0；证据：`check_repo_hygiene` 的 `violations=0` + 手工 grep；落点：`IDX-A-12`。
5. **只读夹具（IDX-E-71）**（普遍型）：The T-16 测试 shall 只读 `fixtures/web/` 派生纯文本与 `fixtures/index/expected/`；不得写夹具、不联网、不新增公开语料；金标一次性冻结，禁止由被测实现生成或修改。
   a. 验收条件：测试前后 `fixtures/` 无新增（`fixtures_delta=0`）；`fs::write`/`File::create` 命中 0；证据：`git status --short fixtures/` + `grep`；落点：`IDX-A-13`。
6. **预算（IDX-E-72）**（普遍型）：The T-16 shall 把新增 `src` 控制在 ≤600 行、新增 `tests` 控制在 ≤500 行、`idx_` 用例 ≥24 例；超预算须按 `IDX-E-02` 如实登记并判未通过，不得删断言凑行数。
   a. 验收条件：`wc -l crates/sc-index/src/**/*.rs` ≤600（含 `lib.rs`）；`wc -l crates/sc-index/tests/**/*.rs` ≤500；`idx_` ≥24；证据：行数与计数命令；落点：`IDX-A-13`。
7. **证据口径（IDX-E-73）**（普遍型）：The T-16 验收 shall 以 `idx_` 用例与 `IDX-A-01…14` 自证，每条「通过」附命令原文与数字；召回率、确定性、性能三项分列，未执行写「未验证」，不得用实现输出冒充金标。
   a. 验收条件：报告含「命令/实测/budget/verdict」四列，缺列即失败；证据：报告与命令输出交叉核对；落点：`IDX-A-01/14`。
8. **与 T-15 测试隔离（IDX-E-74）**（普遍型）：The T-16 shall 不与 `sc-tools` 共享测试模块或前缀；不复用 `tlk_`/`tl_` 用例、`tests/support/kp.rs`、`fixtures/kp/`；`sc-index` 的测试支撑若需共享，只能新增 `crates/sc-index/tests/support/` 并单独计行。
   a. 验收条件：`sc-index` 测试不引用 `sc-tools`/`sc-parser`；`tlk_` 仍 29、`tl_` 仍 33；`crates/sc-index/tests/support/` 行数计入 `IDX-E-72`；证据：`cargo tree -p sc-index` + 计数命令；落点：`IDX-A-13`。

**异常场景**：①为提升召回引入 `serde`/向量库 → 违反 `IDX-E-68`（`unlisted>0`）；②把业务结构写进 `lib.rs` → `check_repo_hygiene` 报 `violations>0`；③为过召回改金标 → `git diff fixtures/` 非空即失败。

---

# 6. 数据约束

> 只定义逻辑约束（语义、取值、格式、必填/唯一、字段关系），不定义内存布局、数据库字段类型与序列化。

## 6.1 索引文档（IndexDoc）

1. **doc_id**：必填；去首尾空白后 1–128 个 Unicode 字符；非空、非纯空白；不得含控制字符（`U+0000..=U+001F`、`U+007F`）；同一构建集合内唯一；由调用方提供，本组件不改写。
2. **text**：必填；去空白后非空；1–1,048,576 个 Unicode 字符；按原样参与分词，不截断、不改写。
3. **terms**：可选；0–20 项；每项去首尾空白后 1–100 个 Unicode 字符；归一后去重；非法项丢弃 + `idx.term_dropped`；超过 20 项保留前 20 项 + `truncated=true`。
4. **字段关系**：`doc_id` 唯一；`text` 与 `terms` 至少一项产生 ≥1 个归一键（否则该文档仍可索引但零词项，统计 `terms_indexed` 不增加）；`terms` 与 `text` 产生的同一归一键按固定规则合并词频。

## 6.2 构建选项（IndexBuildOptions）

1. **max_docs**：可选；整数 `1..=100,000`；默认 100,000；越界 → `idx.invalid_option`（`field="max_docs"`）。
2. **max_tokens_per_doc**：可选；整数 `1..=20,000`；默认 20,000；越界 → `idx.invalid_option`（`field="max_tokens_per_doc"`）。
3. **max_token_chars**：可选；整数 `1..=64`；默认 64；越界 → 同上。
4. **stopwords**：可选；默认使用内置表；自定义表 ≤128 项、每项 1–32 字符，归一后去重；超限 → `idx.invalid_option`（`field="stopwords"`）。
5. **synonyms**：可选；默认使用内置表；自定义表 ≤256 项、每项 1–64 字符、映射单向且目标已归一；出现环 → `idx.rules_invalid`。

## 6.3 查询（Query）

1. **text**：可选；1–4,096 个 Unicode 字符；与 `terms` 至少一项产生 ≥1 个归一键，否则 `idx.empty_query`。
2. **terms**：可选；0–20 项；每项 1–100 个 Unicode 字符；归一后去重。
3. **top_k**：可选；整数 `1..=100`；默认 20；越界 → `idx.invalid_option`（`field="top_k"`）。
4. **max_query_tokens**：内部固定 64；超出按输入顺序保留前 64 项 + `truncated=true` + `idx.query_truncated`。
5. **字段关系**：`text` 与 `terms` 分别归一后取并集去重；停用词过滤发生在并集之后；查询不得指定字段、权重、正则或通配符（`IDX-E-57`）。

## 6.4 命中（SearchHit）

1. **doc_id**：必填；与输入 `IndexDoc.doc_id` 逐字符相同；不得重写、截断或哈希。
2. **score**：必填；非负整数定点标量（建议 `0..=1_000_000`）；由固定公式与固定舍入规则产生；同输入同索引可复算。
3. **matched_terms**：必填；0–8 项；每项为归一键（非原文）；按 Unicode 码点升序；去重。
4. **fields**：必填；`{text, canonical, alias, tag}` 的子集；按该固定顺序输出；至少 1 项。
5. **禁止字段**：原文、位置偏移、内部 postings、模型名、向量、`KpId`/`SourceId`/`content_hash`。

## 6.5 结果（SearchResult）

1. **hits**：必填；0–`top_k` 条；按 `IDX-E-55` 排序；无命中为空数组（非 `null`）。
2. **warnings**：可选；0–200 条；含 `code` + `detail`（≤32+`…`）；码 ∈ `{idx.term_dropped, idx.query_truncated}`；按码升序，同码保持产生顺序。
3. **stats**：必填；`docs_indexed`、`terms_indexed`、`query_tokens`、`hits_out`；**无时间字段、无正文、无 doc_id 列表**。
4. **truncated**：必填；词项、查询词项或命中被截断时为 `true`。
5. **互斥**：`Err` 分支不含上述任一字段（`IDX-E-62`）。

## 6.6 失败码与警告码边界

1. **失败码（推荐 B，`IDX-Q-03` 待裁决）**：`idx.invalid_doc`、`idx.invalid_option`、`idx.empty_query`、`idx.duplicate_doc`、`idx.limit_exceeded`、`idx.rules_invalid`，固定 6 码；`field` 指明 `doc_id`/`text`/`terms`/`top_k`/`docs`/`tokens`/`memory`/`stopwords`/`synonyms`。
2. **警告码**：`idx.term_dropped`、`idx.query_truncated`，固定 2 码；只出现在 `warnings[].code`，不得用于 `Err`。
3. **不复用**：`parse.*`/`image.*`/`ingest.*`/`tool.*`/`kp.*` 在本组件源码与结果中命中 0；若裁决改为复用 `parse.*`（`IDX-Q-03` 选项 B），只允许 `parse.invalid_option`/`parse.empty_input` 两码并回写本条。
4. **脱敏**：`detail` ≤32 字符 + `…`；不含正文、完整 `doc_id`、完整词项或堆栈。

## 6.7 明确未定义项（不得自行编造）

1. **持久化/跨进程恢复**：未定义；索引仅内存（`IDX-E-24`），持久化属 T-08/T-17。
2. **增量增删改**：未定义（`IDX-Q-15`）；当前只全量重建。
3. **向量/embedding/模型重排**：未定义；`architecture` §10 列为演进项。
4. **三分类/合并/冲突/快照**：未定义；属 T-17。
5. **实体 ID/hash/时间戳**：未定义；属 T-08/T-17。
6. **多语言扩展（日/韩等）**：未定义；当前只覆盖中/英/混合。
7. **同义词表权威来源**：未定义；内置表为代理（`IDX-G-06`），不联网抓取。
8. **`KpCandidate`/`ParseDocument` 直接入参**：未定义且禁止（依赖矩阵，`IDX-E-16`）。
9. **top_k >100、文档数 >100,000**：未定义；超出即 `idx.limit_exceeded`/`idx.invalid_option`。

---

# 7. 验收口径

> **本轮只判 `IDX-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `IDX-A-01` | `grep -cE '^\| IDX-E-' docs/specs/sc_index/spec.md` | 条款 **74**；分布 **普遍 43 / 异常 17 / 状态 11 / 事件 1 / 可选 2** |
| `IDX-A-02` | `cargo test -p sc-index idx_doc_input_invalid idx_terms_limit idx_query_shape_truncate idx_error_codes_detail` | `IndexDoc`/`Query` 入口；`doc_id`/`text` 非法拒绝；`terms` 截断；无 `ParseDocument`/`KpCandidate` 引用；`unknown_code=0` |
| `IDX-A-03` | `cargo test -p sc-index idx_tokenize_` | 中文 1 例、英文 1 例、混合 1 例、纯标点 1 例；`panic_count=0` |
| `IDX-A-04` | `cargo test -p sc-index idx_stopwords_symbols idx_norm_fullwidth_casefold` | 停用词不单独命中；7 符号 5/5；全半角/大小写成对等价 |
| `IDX-A-05` | `cargo test -p sc-index idx_norm_` | 同义词 3/3；幂等 50/50；空键 0；映射环报 `idx.rules_invalid` |
| `IDX-A-06` | `cargo test -p sc-index idx_build_ idx_index_shape idx_df_` | 空/幂等/重复/失败原子；倒排 4 字段；df 全量 |
| `IDX-A-07` | `cargo test -p sc-index idx_search_ idx_hit_ idx_outcome_` | 命中/空查询/空索引/无命中/top_k 边界；命中 4 字段；`mixed_state=0` |
| `IDX-A-08` | `cargo test -p sc-index idx_score_ idx_sort_ idx_field_weight` | 分数 6/6 可复算；同分 `doc_id` 升序；权重序 4/4 |
| `IDX-A-09` | `cargo test -p sc-index idx_limit_exceeded idx_error_codes_detail` | 100k/20k/64 截断；`abort=0`；`detail ≤33` |
| `IDX-A-10` | `cargo test -p sc-index idx_determinism_100 idx_concurrency_8 idx_rebuild_replaces` | 100 次逐字节相同；8 线程一致；快照不可变；无时钟/环境读取 |
| `IDX-A-11` | `cargo test -p sc-index --release idx_perf_ -- --ignored --nocapture` | `query_p95_ms ≤ 20`；`build_p95_ms ≤ 2,000`；`peak_extra_mib ≤ 64` |
| `IDX-A-12` | `fmt --check`；`clippy -D warnings`；`verify_deps`；`check_repo_hygiene`；四条 `grep` | 两命令退出 0；`unlisted=0 stale=0`；`checked=6 violations=0`；网络/写盘/ID/模型检索 0 |
| `IDX-A-13` | `--list` 计数；`wc -l`；`git status --short fixtures/` | `idx_` ≥**24**；`src ≤600`、`tests ≤500`；夹具无新增；不引用 `sc-tools`/`sc-parser` |
| `IDX-A-14` | `cargo test -p sc-index idx_recall_` + 报告 | `recall@3 ≥ 0.80`、`top1 ≥ 0.60`；未达附实测并判部分通过 |

## 7.2 召回与夹具口径（F4 代理验收）

**夹具**：`fixtures/web/{tech_blog, indie_blog, media_column, forum_qna, wiki_entry}.html` 5 篇（当前唯一「5 篇领域文章」代理，`IDX-G-10`）；实现期由人工/一次性脚本派生只读纯文本 `fixtures/index/{同名}.txt`，`sc-index` **不依赖 `sc-parser`**（依赖矩阵阻断，`IDX-Q-13`）。
**查询金标**：`fixtures/index/expected/queries.json`（一次性冻结）：每篇 5 条，共 25 条，取自 `fixtures/web/expected/*.json` 的 `must_include` 片段中连续 2–4 字术语；字段 `query` + `expected_doc`。金标**禁止**由被测实现生成或修改。

| 口径 | 拆解 | 门槛（起草，`IDX-Q-18`） |
| --- | --- | --- |
| 召回 | 25 条查询的 `expected_doc` 出现在 `top-3` | `recall@3 ≥ 0.80` |
| 首条 | `expected_doc` 为第 1 条 | `top1_doc_accuracy ≥ 0.60` |
| 无空结果 | 合法查询不得 0 命中 | `empty_hit=0` |
| 排序稳定 | 25 条查询 × 4 次重复 | 顺序逐字节一致 |
| 确定性 | 全流程 100 次 | 单一摘要 |

### 7.2.1 建议用例清单（`idx_`，最终 ≥24）

> 下表为实现阶段的**建议分配**，同族可合并为 1 例多断言；硬门槛只有两条：`idx_` 用例数 ≥24、`tests` 行数 ≤500（`IDX-E-72`）。

| # | 用例 | 覆盖条款 |
| --- | --- | --- |
| 1 | `idx_doc_input_invalid` | E-17/18/60 |
| 2 | `idx_terms_limit` | E-19 |
| 3 | `idx_build_empty` | E-20 |
| 4 | `idx_rebuild_replaces` | E-21/47 |
| 5 | `idx_index_shape_duplicate` | E-39/43 |
| 6 | `idx_build_idempotent` | E-42 |
| 7 | `idx_df_full_scan` | E-41 |
| 8 | `idx_build_failure_atomic` | E-45 |
| 9 | `idx_tokenize_chinese` | E-27 |
| 10 | `idx_tokenize_english_mixed` | E-28 |
| 11 | `idx_tokenize_punct_only` | E-33 |
| 12 | `idx_tokenize_deterministic` | E-32 |
| 13 | `idx_stopwords_symbols` | E-30/31 |
| 14 | `idx_norm_fullwidth_casefold` | E-29 |
| 15 | `idx_norm_idempotent` | E-37 |
| 16 | `idx_norm_synonym` | E-35 |
| 17 | `idx_norm_empty_dropped` | E-36 |
| 18 | `idx_search_empty_query` | E-49 |
| 19 | `idx_search_empty_index_no_hit` | E-50/51 |
| 20 | `idx_search_topk_bounds` | E-52 |
| 21 | `idx_query_shape_truncate` | E-48/53 |
| 22 | `idx_hit_fields_closed` | E-54 |
| 23 | `idx_score_recompute` | E-40 |
| 24 | `idx_sort_rule_stable` | E-55/56 |
| 25 | `idx_field_weight` | E-46 |
| 26 | `idx_limit_exceeded` | E-25/61 |
| 27 | `idx_error_codes_detail` | E-09/60/63 |
| 28 | `idx_outcome_exclusive_type` | E-59/62 |
| 29 | `idx_warning_namespace` | E-66 |
| 30 | `idx_determinism_100` | E-04 |
| 31 | `idx_concurrency_8` | E-13/58 |
| 32 | `idx_perf_query` | E-01 |
| 33 | `idx_perf_build` | E-06/15 |
| 34 | `idx_recall_fixture` | A-14/§7.2 |
| 35 | `idx_rules_single_source` | E-10 |
| 36 | `idx_dep_whitelist` | E-68 |

**判定纪律**：①任一指标未达 → 记「部分通过」并附实测；②金标未冻结 → 写「未验证」，不得以索引输出冒充；③不得改金标或门槛凑绿（`IDX-E-73`）。

## 7.3 通过定义

1. **实现阶段必过**：`IDX-A-02…14` 全通过、`IDX-A-01` 计数自洽，方可判 T-16 达成。
2. **本轮判据**：只判 `IDX-A-01`；其余标「未开始」。
3. **不得提前标完成**：本规格不改 `docs/todo.md`；T-16 状态由实现阶段回填第 71 行。
4. **预算**：`src ≤600`、`tests ≤500`、用例 ≥24；超预算按 `IDX-E-02` 登记，不得删断言凑数。
5. **计数真实性**：报告中每个数字必须可由命令原文复核；条款数由附录 A 行数复核。

---

# 附录 A EARS 条款索引（唯一计数口径：74 条）

| 编号 | 类型 | 摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| IDX-E-01 | 普遍型 | 查询 p95 ≤ 20 ms | §4.1 | A-11 |
| IDX-E-02 | 异常型 | 超预算如实登记并判未通过 | §4.1 | A-11/14 |
| IDX-E-03 | 普遍型 | 不读时钟 | §4.1 | A-10 |
| IDX-E-04 | 状态型 | 同输入同结果逐字节一致 | §4.1 | A-10 |
| IDX-E-05 | 普遍型 | 失败面不 panic | §4.1 | A-09 |
| IDX-E-06 | 状态型 | 峰值额外内存 ≤ 64 MiB | §4.1 | A-11 |
| IDX-E-07 | 普遍型 | 零外访 | §4.2 | A-12 |
| IDX-E-08 | 普遍型 | 运行路径零写盘 | §4.2 | A-12 |
| IDX-E-09 | 普遍型 | 错误/警告脱敏 ≤32+`…` | §4.2 | A-09 |
| IDX-E-10 | 普遍型 | 词表/权重单点登记 | §4.2 | A-04/05 |
| IDX-E-11 | 普遍型 | 公共 API 文档 + fmt/clippy | §4.2 | A-12 |
| IDX-E-12 | 可选型 | 契约版本与新增字段兼容 | §4.2 | A-02 |
| IDX-E-13 | 状态型 | 不可变快照 + 只读并发 | §4.2 | A-10 |
| IDX-E-14 | 普遍型 | 不读环境与 locale | §4.2 | A-10 |
| IDX-E-15 | 异常型 | 构建 p95 ≤ 2,000 ms | §4.1 | A-11 |
| IDX-E-16 | 普遍型 | 输入为自有 `IndexDoc`/`Query` | §5.1 | A-02 |
| IDX-E-17 | 异常型 | `doc_id` 规则 | §5.1 | A-02 |
| IDX-E-18 | 异常型 | `text` 规则 | §5.1 | A-02 |
| IDX-E-19 | 异常型 | `terms` 规则与截断 | §5.1 | A-02/09 |
| IDX-E-20 | 普遍型 | 空索引合法 | §5.1 | A-06/07 |
| IDX-E-21 | 状态型 | 全量重建替换 | §5.1 | A-06 |
| IDX-E-22 | 普遍型 | 不重写解析产物 | §5.1 | A-02 |
| IDX-E-23 | 普遍型 | 不生成 ID/hash | §5.1 | A-02/12 |
| IDX-E-24 | 状态型 | 索引仅内存、无跨进程恢复 | §5.1 | A-12 |
| IDX-E-25 | 异常型 | 规模上限与截断 | §5.1 | A-09 |
| IDX-E-26 | 普遍型 | 调用方提供已解析文本 | §5.1 | A-02 |
| IDX-E-27 | 普遍型 | 中文 `jieba-rs` 精确模式 | §5.2 | A-03 |
| IDX-E-28 | 普遍型 | 英文/数字/混合分词 | §5.2 | A-03 |
| IDX-E-29 | 普遍型 | 全半角与大小写折叠 | §5.2 | A-04/05 |
| IDX-E-30 | 普遍型 | 空白折叠与符号白名单 | §5.2 | A-04 |
| IDX-E-31 | 普遍型 | 停用词 ≤128 项 | §5.2 | A-04 |
| IDX-E-32 | 状态型 | 分词确定性 | §5.2 | A-10 |
| IDX-E-33 | 异常型 | 空/纯标点 → 0 词项 | §5.2 | A-03 |
| IDX-E-34 | 异常型 | 词项/词长超限截断 | §5.2 | A-09 |
| IDX-E-35 | 普遍型 | 术语归一（同义词 → 归一键） | §5.2 | A-05 |
| IDX-E-36 | 异常型 | 归一为空丢弃 | §5.2 | A-05 |
| IDX-E-37 | 状态型 | 归一幂等 | §5.2 | A-05 |
| IDX-E-38 | 普遍型 | 词典/词表只读内嵌 | §5.2 | A-12 |
| IDX-E-39 | 普遍型 | 倒排结构封闭 | §5.3 | A-06 |
| IDX-E-40 | 普遍型 | 分数可复算 | §5.3 | A-08 |
| IDX-E-41 | 普遍型 | df/idf 全量计算 | §5.3 | A-06 |
| IDX-E-42 | 状态型 | 构建幂等 | §5.3 | A-06 |
| IDX-E-43 | 异常型 | 重复 `doc_id` 拒绝 | §5.3 | A-06 |
| IDX-E-44 | 普遍型 | 构建零 IO | §5.3 | A-12 |
| IDX-E-45 | 异常型 | 构建失败无半成品 | §5.3 | A-06 |
| IDX-E-46 | 普遍型 | 字段权重固定 | §5.3 | A-08 |
| IDX-E-47 | 状态型 | 构建后只读快照 | §5.3 | A-10 |
| IDX-E-48 | 普遍型 | 查询输入封闭 | §5.4 | A-07 |
| IDX-E-49 | 异常型 | 空查询拒绝 | §5.4 | A-07 |
| IDX-E-50 | 普遍型 | 空索引 → Ok 空 | §5.4 | A-07 |
| IDX-E-51 | 事件型 | 无命中 → Ok 空 | §5.4 | A-07 |
| IDX-E-52 | 异常型 | `top_k` 越界拒绝 | §5.4 | A-07/09 |
| IDX-E-53 | 异常型 | 查询词项超限截断 | §5.4 | A-09 |
| IDX-E-54 | 普遍型 | 命中 4 字段封闭 | §5.4 | A-07 |
| IDX-E-55 | 普遍型 | 排序规则（分数 + doc_id） | §5.4 | A-08 |
| IDX-E-56 | 状态型 | 排序稳定 | §5.4 | A-08 |
| IDX-E-57 | 普遍型 | 只做倒排召回 | §5.4 | A-07 |
| IDX-E-58 | 状态型 | 并发查询一致 | §5.4 | A-10 |
| IDX-E-59 | 普遍型 | 自有封闭错误类型 | §5.5 | A-12 |
| IDX-E-60 | 异常型 | 参数错误码封闭 | §5.5 | A-02/07 |
| IDX-E-61 | 异常型 | 资源上限错误码 | §5.5 | A-09 |
| IDX-E-62 | 普遍型 | 结果与错误互斥 | §5.5 | A-07 |
| IDX-E-63 | 普遍型 | `detail` 脱敏 | §5.5 | A-09 |
| IDX-E-64 | 异常型 | 未构建状态不可表示 | §5.5 | A-02 |
| IDX-E-65 | 普遍型 | 不内置超时/线程 | §5.5 | A-11 |
| IDX-E-66 | 可选型 | 警告码边界 | §5.5 | A-07 |
| IDX-E-67 | 普遍型 | `idx_` 前缀与隔离 | §5.6 | A-13 |
| IDX-E-68 | 普遍型 | 依赖白名单登记 | §5.6 | A-12 |
| IDX-E-69 | 普遍型 | 门禁零改动 | §5.6 | A-12 |
| IDX-E-70 | 普遍型 | 入口 15 行、无业务关键字 | §5.6 | A-12 |
| IDX-E-71 | 普遍型 | 只读夹具、金标冻结 | §5.6 | A-13 |
| IDX-E-72 | 普遍型 | 预算 src ≤600 / tests ≤500 / ≥24 | §5.6 | A-13 |
| IDX-E-73 | 普遍型 | 证据口径四列 | §5.6 | A-01/14 |
| IDX-E-74 | 普遍型 | 与 T-15 测试隔离 | §5.6 | A-13 |

**类型分布（合计 74）**：普遍型（The）**43**：01,03,05,07,08,09,10,11,14,16,20,22,23,26,27,28,29,30,31,35,38,39,40,41,44,46,48,50,54,55,57,59,62,63,65,67,68,69,70,71,72,73,74 ｜ 异常型（If）**17**：02,15,17,18,19,25,33,34,36,43,45,49,52,53,60,61,64 ｜ 状态型（While）**11**：04,06,13,21,24,32,37,42,47,56,58 ｜ 事件型（When）**1**：51 ｜ 可选型（Where）**2**：12,66。校验：43+17+11+1+2=74。

---

# 附录 B 问题台账（IDX-Q-01…18，待裁决）

> 本轮**未获裁决**；正文按「推荐」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **IDX-Q-01** | 建索引输入用什么？ | A 自有 `IndexDoc{doc_id,text,terms}`（依赖矩阵允许，调用方从 T-15 结果/解析文本映射）；B `KpCandidate` 列表（`sc-index` 不能依赖 `sc-tools`，不可编译）；C `&ParseDocument`（`sc-index` 不能依赖 `sc-parser`，不可编译） | **A** |
| **IDX-Q-02** | 输出粒度与模式？ | A 文档级召回（`doc_id` + score + matched_terms），术语级仅作查询入口；B 只返回术语命中（无 doc）；C 双索引（文档 + 术语各一份，内存翻倍） | **A** |
| **IDX-Q-03** | 失败码命名空间与错误类型？ | A 复用 `parse.*`（只 `invalid_option`/`empty_input`，但语义是解析域）；B 独立 `idx.*` 6 码 + 自有 `IndexError`（封闭、与 T-14 不冲突）；C 复用 `ToolError`（跨 crate 且 `sc-index` 不能依赖 `sc-tools`） | **B** |
| **IDX-Q-04** | 空查询语义？ | A `Err(idx.empty_query)`；B `Ok(hits=[])`；C 返回全量（危险，禁止） | **A** |
| **IDX-Q-05** | 无命中是否加警告？ | A `Ok` 空 + 0 警告；B `Ok` 空 + `idx.no_hit`；C `Err` | **A** |
| **IDX-Q-06** | 重复 `doc_id` 如何处置？ | A 拒绝整次构建（`idx.duplicate_doc`，避免静默覆盖）；B 后者覆盖；C 合并词频（语义混淆） | **A** |
| **IDX-Q-07** | 规模上限取值？ | A 100,000 文档 / 20,000 词项 / 64 字符词长 / 64 查询词 / top_k 100；B 10,000 / 5,000 / 32 / 32 / 20（偏保守）；C 不设上限（OOM 风险） | **A** |
| **IDX-Q-08** | 分数公式与参数？ | A BM25（`k1=1.2`、`b=0.75`）转整数定点；B tf-idf；C 纯词频（无 idf，长文档偏置） | **A** |
| **IDX-Q-09** | 同分如何裁决？ | A `doc_id` UTF-8 字节序升序；B 插入顺序；C 随机/哈希序（破坏确定性） | **A** |
| **IDX-Q-10** | 与 T-15 `normalize` 的差异边界？ | A 字符级完全对齐 + 术语级同义词映射为本任务新增（两层，差异登记）；B 完全复用 T-15（`sc-index` 不能依赖 `sc-tools`，不可行）；C 各写一套不做对齐（两套语义风险） | **A** |
| **IDX-Q-11** | `jieba-rs` 版本/feature/许可证与传递依赖？ | A pin 单一版本、`default-features=false` + 仅 `default-dict`、关闭 `mmap`/`serde`，按 `cargo tree` 实测登记传递依赖（`regex` 族等）；B 用默认 feature（引入 `mmap`/`serde` 风险）；C 换其他分词库（违反 T-16 任务口径） | **A** |
| **IDX-Q-12** | 词典内嵌还是外部只读文件？ | A 内嵌（`default-dict`，零外部路径、零写盘）；B 外部只读文件（部署依赖、路径可变）；C 运行时下载（禁止联网） | **A** |
| **IDX-Q-13** | 召回夹具如何取得纯文本？ | A 新建只读 `fixtures/index/{5 篇}.txt`（实现期一次性派生并冻结）；B tests 内联 5 篇文本（膨胀 tests 预算）；C `sc-index` dev-depend `sc-parser`（违反 `dev_edges=0`） | **A** |
| **IDX-Q-14** | `sc-index` 是否移出骨架期集合？ | A 不移（`lib.rs` 只模块声明，`checked=6` 不变）；B 移出并改 `check_repo_hygiene.py`（T-15 口径禁止改脚本）；C 保留空壳、业务放独立 crate（新增成员，越界） | **A** |
| **IDX-Q-15** | 增量更新还是全量重建？ | A 只全量重建（与 `architecture` §7 一致）；B 内存增量增删（复杂度与一致性风险）；C 持久化增量（属 T-08，越界） | **A** |
| **IDX-Q-16** | 字段权重取值？ | A `canonical=50 / alias=30 / tag=15 / text=5`（术语优先）；B 全等权 25；C 正文优先（与去重目标相反） | **A** |
| **IDX-Q-17** | 停用词/同义词表来源与规模？ | A 内置（停用 ≤128、同义 ≤256），单点登记、不联网；B 外部文件可配（部署依赖）；C 运行时抓取（禁止） | **A** |
| **IDX-Q-18** | 召回门槛与金标口径？ | A 25 条查询（5 篇 × 5）、`recall@3 ≥ 0.80`、`top1 ≥ 0.60`；B 只做结构断言（无召回门槛）；C 用模型评分（禁止） | **A** |

> 说明：**持久化不在选项内**——`architecture` §2 A8/§7 明确「倒排索引放内存、启动重建」；若后续要求落盘，须新开 `IDX-Q` 并先改 `architecture`，不在本任务自行决定。

---

# 附录 C 冲突与对齐清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **C-1** | 输入契约与依赖方向 | 任务口头「`KpCandidate` 列表？」↔ 允许依赖边 `sc-index → sc-core` | `workspace_skeleton/spec.md` §5.2.1-3；`crates/sc-tools/src/kp/mod.rs:72` `KpCandidate` 在 `sc-tools`；`crates/sc-parser/src/api.rs:167` `ParseDocument` 在 `sc-parser` | `IDX-E-16` 选自有 `IndexDoc`；`IDX-Q-01` 确认 | 调用方（T-17）负责把候选/文档映射为 `IndexDoc`；不得反向依赖 |
| **C-2** | 归一语义 | T-15 `normalize`（比较键）↔ T-16 术语归一 | `kp_extract/spec.md` §5.2、`design.md` §2.4.1（`N(s)` 公式、`KEEP_SYMBOLS` 7 项）；T-15 明确「不做分词与语义归一（T-16）」 | `IDX-E-29/30` 字符级完全对齐；`IDX-E-35` 同义词映射为本任务新增；两层差异登记（`IDX-Q-10`） | 两套代码不共享（`sc-core::text` 为 `pub(crate)`），须以等价用例约束 |
| **C-3** | 外部依赖 | 任务「`jieba-rs` 为直接外部依赖」↔ 任务「禁止其他外部包（serde/regex 等）」↔ 白名单 116 条无 `jieba` | `scripts/scverify/contracts.py` 实测；`jieba-rs` 传递依赖通常含 `regex` 族、`ordered-float`、`fxhash` 等 | `IDX-E-68` 只允许 `jieba-rs` 为唯一**直接**外部依赖，传递依赖按实测登记（`IDX-Q-11`） | 「禁止 serde/regex」应解释为「禁止**直接**新增」；`regex` 作为 `jieba-rs` 传递依赖不可避免，须登记而非隐藏 |
| **C-4** | 离线可构建性 | 任务「`cargo fetch` 需宿主机联网」↔ 沙箱无外网/本机无缓存 | `~/.cargo/registry/index/.../.cache` 无 `jieba`；`cache` 无 `jieba-rs` | `IDX-E-68` 要求登记；`IDX-G-03` 记缺口 | 实现阶段先在宿主机联网 `cargo fetch`，再回沙箱 `--offline` 编译（与本机偏好「沙箱只编译」一致） |
| **C-5** | 门禁体积 | `sc-index` 在骨架期集合 ↔ 需要业务实现 | `check_repo_hygiene.py:16-18,135-161`：`ENTRY_MAX_LINES=15`、`BUSINESS_KEYWORDS` 含 `use ` | `IDX-E-70` 要求入口只模块声明、业务放子模块；`IDX-Q-14` 确认 | 不改脚本（沿用 T-15 `IDX-E-69` 口径）；若必须 `pub use`，只能裁决移出集合并同步脚本 |
| **C-6** | 测试依赖 | 召回需解析 HTML ↔ `verify_deps.py` `check_dev_edges` 禁止 workspace dev 边 | `check_dev_edges` 实测逻辑：`dev != 0` 即失败；`sc-index` 不可 dev-depend `sc-parser` | `IDX-E-71`/§7.2 用派生的只读纯文本夹具；`IDX-Q-13` 确认 | 派生 `fixtures/index/`，不引入 dev 依赖 |
| **C-7** | 错误类型实现 | `development.md` §4.1「每个 crate 用 `thiserror`」↔ `sc-index` 只允许 `sc-core`、任务禁止额外外部包 | `docs/development.md:107`；`workspace_skeleton` 允许边表 | `IDX-E-59` 只要求自有封闭类型、不泄漏第三方类型；是否 `thiserror` 留设计 | 推荐手写枚举 + `Display`，不引 `thiserror`；如要引须先登记白名单（跨任务） |
| **C-8** | 错误码命名空间 | T-14 `TL-E-18`「不新增 `tool.*`、只透传 `parse.*`/`image.*`」↔ 本任务参数错误 | `sc_tools/spec.md` §5.1/§6.4；`ToolError` 在 `sc-tools` | `IDX-E-60` 起草独立 `idx.*` 6 码；`IDX-Q-03` 待裁决 | `sc-index` 是底层库，`idx.*` 不与工具域冲突；若统一为 `parse.*`，需确认语义可接受 |
| **C-9** | 文档标识 | `ParseDocument` 无 `doc_id` ↔ 索引需要稳定键 | `sc-parser/src/api.rs:167-180`；T-15 `KpCandidate` 无 `doc_id` | `IDX-E-16/23` 由调用方提供；本组件不生成 | T-17/T-08 需把 `SourceId`/`content_hash` 映射为 `doc_id`（跨任务） |
| **C-10** | 语料形态 | `fixtures/web/` 为 HTML ↔ `sc-index` 不能解析 | `fixtures/web/*.html` 2.7–3.1 KB；`sc-index` 只依赖 `sc-core` | §7.2 派生纯文本并冻结；`IDX-Q-13` | 实现期一次性派生，测试只读 |
| **C-11** | 分层口径 | 任务口头「L1–L6」↔ 上游规格「L1–L5」 | `workspace_skeleton/spec.md` §2/§5.5.1-7 实为 **L1–L5**（`L1` 业务实现…`L5` 平台绑定） | 本规格按 L1–L5；`sc-index` 属 L1、源码仅 `*.rs` | 以规格为准；若确需第 6 层，须先改 T-06 规格（跨任务） |
| **C-12** | 回归锚点 | 任务「F4」↔ RT-05/RT-06 属 T-17 | `project-overview.md:126`（F4 → A8/A5 → RT-05/RT-06）；`todo.md:72` T-17 | 本任务不声称跑通 RT-05/06；只做 `recall@3` 代理（`IDX-A-14`） | RT-05/06 由 T-17 判；T-16 的召回指标只作前置证据 |

---

# 附录 D 不在本任务范围

1. 正文/文档解析（T-09/T-10）；2. 图片取文（T-13）；3. 知识点抽取、规范名/别名/类型/难度（T-15）；4. 三分类、合并、冲突、快照、撤销（T-17）；5. 树挂载与大纲（T-18/T-19）；6. 持久化、ID、时间戳（T-08）；7. 模型调用、embedding、工具注册与运行时（T-20）；8. UI 与评分（T-24）；9. 实现与设计（不产出 `design.md`/`tasks.md`/`.rs`）。

---

# 附录 E 缺口登记（IDX-G-01…10，如实列出）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **IDX-G-01** | 无既有实现/规格 | `crates/sc-index/src/lib.rs` 仅 3 行；全仓无 `sc-index` 规格 | 本文件为首版；实现须另起设计与任务 |
| **IDX-G-02** | 无索引夹具与查询金标 | `fixtures/index/` 不存在；`fixtures/kp/` 不存在 | 召回率、top1 在实现前无法计算 |
| **IDX-G-03** | `jieba-rs` 未缓存、未登记 | 本机 registry 无 `jieba-rs`；白名单 116 条无 `jieba` | 首次拉取需宿主机联网；沙箱只能编译已缓存依赖 |
| **IDX-G-04** | 无真实调用方 | T-17/T-20 未开始；`sc-index` 无外部使用点 | 只能以测试桩调用；接口形状待 `IDX-Q-01/02` 确认 |
| **IDX-G-05** | 无 F4 直接回归锚点 | RT-05/06 属 T-17 | T-16 只能以 `recall@3` 代理，不能声称跑通 RT-05/06 |
| **IDX-G-06** | 同义词表无权威来源 | 不联网、无词表资产 | 内置表为代理；跨领域覆盖有限，召回门槛可能偏乐观 |
| **IDX-G-07** | 分词质量无人工金标 | 无中文分词金标 | 只能以固定样例 + 确定性约束，不声称分词准确率 |
| **IDX-G-08** | 性能参考机未固定 | 未测 p95；本机/CI 配置差异 | 预算为起草值；超预算按 `IDX-E-02` 登记 |
| **IDX-G-09** | 归一代码不可复用 | `sc-core::text` 为 `pub(crate)` | T-15/T-16 两套等价实现，存在语义漂移风险（`C-2`） |
| **IDX-G-10** | 语料规模偏小 | `fixtures/web/` 10 页（2.7–3.1 KB/页），无领域专用语料 | 10,000 文档性能场景只能合成；召回结论须注明「代理语料」 |

---

# 附录 F 编写期核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测 |
| --- | --- | --- |
| T-16 锚点 | `grep -n "T-16" docs/todo.md` | 第 **71** 行，F4，`sc-index`，未开始 0% |
| `sc-index` 骨架 | `wc -l crates/sc-index/src/lib.rs`；`cat crates/sc-index/Cargo.toml` | 3 行；仅 `sc-core` 1 条内部依赖，外部 0 |
| 白名单 | `grep -c "ExternalDependency(" scripts/scverify/contracts.py`；`grep -n "jieba"` | **116** 条；`jieba` 命中 **0** |
| 依赖矩阵 | `docs/specs/workspace_skeleton/spec.md` §5.2.1-3；`contracts.py` | `sc-index → sc-core`；`EXPECTED_ALLOWED_EDGE_COUNT=21` |
| 门禁 | `scripts/check_repo_hygiene.py:16-18`；`verify_deps.py` `check_dev_edges` | `ENTRY_MAX_LINES=15`；`SKELETON_PHASE_CRATES` 含 `sc-index`；`dev_edges` 必须 0 |
| 外部依赖缓存 | `find ~/.cargo/registry -iname "*jieba*"` | 命中 **0**；`regex`/`memmap2`/`ordered-float` 有缓存 |
| 类型/上限 | `crates/sc-core/src/knowledge.rs:9-23,37-100` | 四值封闭；`Difficulty(1..=5)`；200/4,000/20×100/20×50/2,000 |
| 归一公式 | `docs/specs/sc_tools/kp_extract/design.md` §2.4.1 | `N(s)=trim(collapse(keep(lower(collapse(fold(fullwidth(s)))))))`；`KEEP_SYMBOLS` 7 项 |
| 块模型 | `crates/sc-parser/src/api.rs:167-256`；`sc_parser/spec.md` §6.3 | `ParseDocument` 无 `doc_id`；七类块；`text ≤1,048,576` |
| 夹具 | `ls fixtures/web/*.html`；`ls fixtures/index` | 10 页；`fixtures/index` 不存在 |
| 架构口径 | `docs/architecture.md` §2 A8、§3 ADR-04、§7 | 分词/归一/倒排/相似度；top-20；内存启动重建 |
| 本轮写入范围 | `git status --short` | 仅新增本文件；未改上游与任何 `.rs` |