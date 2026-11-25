# 需求规格 · sc-tools 知识点匹配与合并工具切片（T-17）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**KPM-Q-01…18 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**66 条**（`KPM-E-01…KPM-E-66`；类型分布见附录 A）
> 特性锚点：**F4**；对应 `docs/todo.md` 第 **72** 行 **T-17**「工具：`kp_match` / `kp_resolve`（三分类 + 快照 + 可撤销），跑通 RT-05/06」，crate `sc-tools`（A5）
> 上游基线：`docs/project-overview.md` §5 F4（三分类：重复/补充/冲突；G2 口径；冲突识别召回 ≥70%）/ §10（F4 → A8 + A5 → RT-05/06）· `docs/development.md` §7 RT-05（同概念 3 来源 → 1 个 `kp` + 3 条 `kp_source` + `decision_log` 有理由）/ RT-06（对立观点 → 不合并 + `edge.type=conflicting`）· `docs/architecture.md` §2 A5 / §3 ADR-04（归一 → 倒排 top-20 → 一次模型调用三分类）/ §4.3（`kp`/`kp_source`/`edge`/`decision_log` 关系）/ §8（合并误判 → 强制确认 + 可撤销，快照 7 天）· `docs/agent.md` §6.1（有副作用的先写 `decision_log` 快照再改主表）· `docs/specs/sc_tools/spec.md`（T-14：`ToolError`、三工具名封闭、不新增 `tool.*`）· `docs/specs/sc_tools/kp_extract/{spec,design,report}.md`（T-15：`KpCandidate` 8 字段、归一语义、`src 621>450`/`tests 489>400` 预算教训）· `docs/specs/sc_index/{spec,design,report}.md`（T-16：`SearchHit` 仅 4 字段、召回未达正式金标口径）· `docs/specs/sc_core_domain/spec.md` §6.1/6.4（`Kp`/`Source`）· `docs/specs/workspace_skeleton/spec.md` §5.2.1-3（`sc-tools → sc-core/sc-parser/sc-index/sc-store/sc-gateway`）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`KPM-E-01…65`、`KPM-A-01…14`、`KPM-Q-01…18`、`KPM-G-01…12`。**不重定义** T-06/T-07/T-09…T-16 的任何既有编号。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`；冲突只登记附录 C，缺口只登记附录 E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现工具。
> 4. **不假设** T-15 代码之外的上游已就位：T-20 运行时、T-08 存储、T-18/T-19 树与大纲均不存在；调用方只以测试桩表达。
> 5. **冲突遵循上游**：类型上限以 `sc-core` 为准；失败结构复用 T-14 `ToolError`；依赖方向以 `workspace_skeleton` §5.2 为准；**不调模型**（本任务边界优先于 `architecture` ADR-04 的模型判定环节，登记 `KPM-Q-04`）；正文按「推荐 A」起草，裁决后回写附录 B。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-tools/src/`：T-14 七模块 + `kp/` 五文件；`src` 合计 **1,163** 行（其中 `kp/` 597：`mod 191`/`extract 296`/`normalize 52`/`difficulty 43`/`typemap 15`），`tests` 合计 **1,179** 行（`tlk.rs 400`、`tl_*.rs 679`、`support/ 100`）。**已超 T-15 自身预算（src 621>450、tests 489>400）**。
> - 全仓 `kp_match` / `kp_resolve` / `kpm_` 命中 **1 处**：仅 `docs/todo.md:72`；**无实现、无规格、无夹具**。
> - `crates/sc-tools/src/contract.rs:93-124`：`ToolError{code: &'static str, source, detail, field, limit}`、`ToolErrorSource::{Parse,Image,Tool}`；`ToolName` 三元素、`ToolResult` 9 字段（`kp_match`/`kp_resolve` **未注册**，注册归 T-20）。
> - `crates/sc-core/src/knowledge.rs`：`KpType::{Concept,Method,Case,Tool}`、`Difficulty(1..=5)`、`MAX_CANONICAL_NAME_CHARS=200`/`MAX_DEFINITION_CHARS=4_000`/`MAX_ALIASES=20`/`MAX_ALIAS_CHARS=100`/`MAX_QUOTE_CHARS=2_000`；`Kp` 的 `sources` 仅为 `Vec<SourceId>`。
> - **`sc-core` 无 `KpSource` / `Edge` / `EdgeType` / `DecisionLog` 类型**（`crates/sc-core/src` 仅 `error/id/knowledge/lib/text/tree/ulid`）；`sc-store` design 仅把 `kp_source`/`edge`/`decision_log` 列为 `TableId` 变体，无字段定义。
> - `sc-core::text` 为 **`pub(crate)`**（`lib.rs:11`）→ 跨 crate 不可复用；T-15 已自建等价归一，本任务为**第三处**等价实现（`KPM-G-04`）。
> - `fixtures/` 仅 `web/`（10 页）、`docs/`、`images/`；**无 `kp/`、无 `rt05/`、无 `rt06/`**。
> - `scripts/check_repo_hygiene.py:17` 的 `SKELETON_PHASE_CRATES` 为 **6** 项（不含 `sc-tools`）；`verify_deps` 实测 `allowed=21 actual=21`。

> **范围**：只覆盖 `kp_match` 的确定性匹配/三分类、`kp_resolve` 的合并/不合并决策、合并前快照与撤销、结果映射、错误降级、确定性/并发、预算与 RT-05/RT-06 验收。**不含**解析（T-09/T-10/T-13）、抽取（T-15）、分词/倒排/术语归一实现（T-16）、`Kp`/`Source` 实体构造与落库/ID（T-08）、树挂载（T-18/T-19）、模型调用与工具注册（T-20）、UI 并排展示（T-25）、向量检索（`architecture` §10）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把新抽取的知识点候选与调用方给定的现有知识点集合做确定性比对并给出封闭三分类，再据此产出合并/不合并决策与可撤销的合并前快照，实现 F4「去重、合并与冲突识别」的机器可复核部分。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 候选输入包集合 | 调用方（T-20 后续 / 测试桩） | 1–200 个 `CandidateInput{candidate, kp_id, source_id, quote}`；`candidate` 为 T-15 `KpCandidate`（8 字段只读） |
| I-2 | 现有知识点视图 | 调用方 | 0–1,000 条 `ExistingKp{kp_id, canonical_name, aliases, kp_type, difficulty, definition, source_ids, tags}`；只读，不由本组件构造 |
| I-3 | 匹配/解析选项 | 调用方 / 默认值 | `max_alternatives`（默认 5，`1..=20`）、`same_threshold`（默认 900）、`related_threshold`（默认 600）、`merge_enabled`（默认 `true`）、`snapshot_id`（调用方注入的 `u64`） |
| I-4 | 规则表 | 本组件内部（只读） | 分数权重（4 项）、对立标记表（≤16 项）、比较键符号白名单、理由码表、上限常量 |
| I-5 | 夹具 | `fixtures/kp/rt05`、`fixtures/kp/rt06`（实现期新建，只读） | 3 来源同概念；2 个对立观点 |

> 本组件**不接收**原始字节、`ParseDocument`、`ToolResult`、`SearchResult`、模型/数据库句柄；**无**用户入口、定时任务、消息订阅；是**同步 CPU 组件**，并发与超时由调用方决定。`source_id` 由调用方提供，本组件不生成。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 匹配结果 | 调用方 / 测试 | `KpMatchOutcome`：`Ok(KpMatchResult)` 或 `Err(ToolError)` |
| O-2 | 匹配判定 | 同上 | 每条 `MatchDecision`：5 字段 `candidate_index`/`kp_id`/`class`/`score`/`reason`（`alternatives` 至多 5 条） |
| O-3 | 解析结果 | 同上 | `KpResolveOutcome`：`Ok(ResolveResult{actions, snapshot, undo, stats, truncated})` 或 `Err(ToolError)` |
| O-4 | 合并前快照 + 撤销句柄 | 同上 | `PreMergeSnapshot{kps, sources, edges, decisions, version}`、`UndoHandle{snapshot_id}` |
| O-5 | 证据 | 验收 / 评审 | 用例计数、RT-05/06 断言、确定性/并发、行数与门禁输出 |

## 1.4 职责边界

**本组件负责**：①输入校验（候选输入包、现有视图、选项、ID 唯一性、类型/难度合法性）；②确定性比较键与分数；③三分类（`same`/`related`/`conflicting`/`new`）与理由；④合并/不合并决策与 `decision_log` 记录生成；⑤合并前快照与撤销；⑥结果映射、截断与降级。

**本组件不做**：
1. **不重写 T-15**：不抽候选、不改 `KpCandidate` 8 字段、不改归一规则表、不做同文档合并（`TLK-E-42`、`TLK-E-31`）。
2. **不重写 T-16**：不建索引、不分词、不做倒排召回、不引 `jieba`、不消费 `SearchResult` 作为必需输入（`IDX-E-57`）。
3. **不重写 `sc-core`**：不复制/扩展 `KpType`/`Difficulty`、不改上限常量、**不构造** `Kp`/`Source`、不调 `Kp::try_new`、不生成 `KpId`/`SourceId`/ULID/`content_hash`（`SC-E-14/15/39`）。
4. **不重写 T-14**：不改 `ToolResult` 9 字段、不改 `ToolOutcome`、不新增 `ToolName` 变体、不改三工具入口（`TL-E-15/17/18`）。
5. **不联网、不调模型**：无网络客户端、无 prompt、无模型/embedding 客户端、无积分；ADR-04 的「一次模型调用判定」**不在本切片**（`KPM-Q-04`）。
6. **不写盘、不持久化**：不写文件、不写 `redb`、不写缓存/日志文件、**不写云表**；`decision_log` 与快照只在内存中生成并由调用方决定落库（`KPM-Q-12`）。
7. **不做树操作**：不挂载节点、不算 `path`、不做大纲匹配（T-18/T-19）。
8. **不做 UI**：不做并排 diff、不做确认交互（T-25）；只提供可并排展示所需的两条独立 Kp。

> 边界口径：凡「需理解语义、需外部知识、需联网/模型」的判定（近义改写、隐含对立、重要度）都不属本组件；本组件只做「字面可复算 + 规则可解释 + 结果可撤销」的匹配与合并。

---

# 2. 领域术语

**知识点候选（KpCandidate）**
: T-15 输出的 8 字段值类型（`canonical_name`/`aliases`/`kp_type`/`difficulty`/`definition`/`quote`/`block_index`/`signals`）；本组件**只读消费**，不修改、不重新判定类型与难度。

**候选输入包（CandidateInput）**
: 调用方为每个候选附加来源与目标标识的只读包装：`candidate`、`kp_id`（仅 `new` 必填）、`source_id`、`quote`；本组件不生成 `kp_id`/`source_id`。

**现有知识点视图（ExistingKp）**
: 调用方提供的只读知识点投影：`kp_id`、`canonical_name`、`aliases`、`kp_type`、`difficulty`、`definition`、`source_ids`、`tags`；**不等于** `sc-core::Kp`，不含时间戳与版本。

**比较键（comparison key）**
: 与 T-15 `normalize` **逐字符等价**的确定性变换结果（全半角统一、大小写折叠、空白折叠、符号白名单），仅用于比较与打分，不回写原文。

**判定分数（match score）**
: 0–1000 的整数，由四项固定权重与整数运算复算得出；不来自模型、不来自浮点累加顺序。

**三分类（match class）**
: 封闭取值 `same` / `related` / `conflicting` / `new`；前三者对「与某条现有 Kp 的关系」给出判定，`new` 表示与全部现有 Kp 均不达阈值。

**对立标记（conflict marker）**
: 单点登记、≤16 项的封闭短语表；命中它**只是** `conflicting` 的必要条件之一，不得单独据此判定冲突。

**合并（merge）**
: 把 `same` 的候选并入某条现有 Kp：`sources` 取并集、`aliases` 取并集、保留原 `kp_id`，不新建 Kp。

**关联边（related edge）**
: `related` 时不合并所建立的关系，`edge_type=related`；**冲突边（conflicting edge）**同理，`edge_type=conflicting`，两侧 Kp 独立保留。

**决策记录（DecisionRecord）**
: 一条可解释记录：`seq`、`action_kind`、`target_kp_id`、`candidate_index`、`class`、`score`、`reason`、`snapshot_id`；本组件只生成，不落库。

**合并前快照（PreMergeSnapshot）**
: `kp_resolve` 在改内存结果**之前**生成的完整只读副本：`kps`、`sources`、`edges`、`decisions`、`version`；**无持久化**，只在本次调用的返回值内有效。

**撤销句柄（UndoHandle）**
: 指向一次 `kp_resolve` 的 `snapshot_id`；撤销即把结果回退到该快照，不产生新的 Kp 或新 ID。

**如实登记（honest logging）**
: 未达门槛写作「未通过」并附实测数值，不得改夹具、改阈值、改断言或写作「基本满足」。

---

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（Agent 运行时 T-20 / 测试桩）**：提供 `CandidateInput` 与 `ExistingKp` 视图、决定选项与 `snapshot_id`，消费判定与快照，负责落库（T-08）与 UI 展示（T-25）。
2. **人工确认者（后续 T-25）**：对 `same`/`conflicting` 结果做确认或改判；本组件只提供判定与证据，不实现交互。
3. **测试与评审者**：构造 RT-05/06 夹具、执行 `kpm_` 用例、核对 source 计数/edge 类型/决策理由/撤销与门禁证据。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| `sc-core`（A7） | 仅复用 `KpType`/`Difficulty` 的类型语义与上限常量做校验；`text::*` 不可复用（`pub(crate)`） |
| T-15 `sc-tools` | 仅复用 `KpCandidate` 只读结构与归一**语义**；不改其规则表与 8 字段 |
| T-14 `sc-tools` | 仅复用 `ToolError`/`ToolErrorSource`；不改 `ToolName`/`ToolResult` |
| `sc-index`（A8） | **不作为必需依赖**：本切片不调用召回（`KPM-Q-03`）；若未来接入，只消费 `SearchHit` 的 `doc_id`/`score` |
| `fixtures/`（只读） | `fixtures/kp/rt05`、`fixtures/kp/rt06`；不写、不联网、不新增公开语料 |

> **不连**云服务、模型网关、数据库、扩展宿主；依赖树不得出现网络客户端、模型客户端、数据库客户端。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩)" as UP
participant "sc-tools\nkp_match / kp_resolve (T-17)" as K
participant "T-15\nKpCandidate（只读）" as T15
participant "sc-core\nKpType / Difficulty / 上限" as C
participant "T-14\nToolError" as E
UP --> K : CandidateInput[] + ExistingKp[] + options
K --> T15 : 只读 8 字段
K --> C : 类型/难度校验（不构造 Kp）
K --> E : 参数/上限错误（kpm.*，KPM-Q-02）
K --> UP : KpMatchOutcome / KpResolveOutcome(+snapshot,undo)
note right of K : 零网络/零模型/零写盘/零持久化\n不生成 ID/hash/时间戳；快照仅内存
@enduml
```

图中不展示内部模块、`sc-index` 召回、`sc-store` 落库与 T-25 交互。

---

# 4. DFX 约束

> 本章 14 条（`KPM-E-01…14`）；预算为起草值，不可达时按 `KPM-E-02` 如实登记，不得把断言改成「只打印」。

## 4.1 性能 / 可靠性

1. **匹配与解析预算（KPM-E-01）**（普遍型）：The kp_match/kp_resolve shall 在 release、4 核/8 GB 上，对 `ExistingKp ≤1,000`、`CandidateInput ≤200`、每条定义/引用 ≤4,000 字符，把「比较键 + 打分 + 排序 + 决策 + 快照」自身开销控制在 p95 ≤ 25 ms。
   a. 验收条件：单次、默认选项、预热后 → `p95_ms ≤ 25`；证据：`cargo test -p sc-tools --release kpm_perf_ -- --ignored --nocapture` 打印 `kpm_match_p95_ms`；落点：`KPM-A-11`。
2. **超预算如实登记（KPM-E-02）**（异常型）：If 实测超预算，then the 报告 shall 记录实测值、样本量、profile、是否含构造，并判「未通过」。
   a. 验收条件：报告出现「实测/target/budget/verdict」四列且 verdict 非「通过」；证据：数字可被命令原文复核；落点：`KPM-A-11/14`。
3. **不读时钟（KPM-E-03）**（普遍型）：The kp_match/kp_resolve shall 不读系统时钟，不以 `Instant::now`/`SystemTime::now` 作业务、统计、排序或超时来源；计时仅在测试内。
   a. 验收条件：业务路径命中 0；证据：`grep -rn "Instant::now\|SystemTime::now" crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*`；落点：`KPM-A-10`。
4. **确定性（KPM-E-04）**（状态型）：While 输入（候选、现有视图、选项、`snapshot_id`）完全相同，the kp_match/kp_resolve shall 产生逐字节相同结果（判定顺序、class、score、reason、alternatives、actions、快照内容、统计）。
   a. 验收条件：重复 100 次 → 单一 `Debug` 摘要（`runs=100 identical=true`）；证据：`kpm_determinism_100`；不引 `sha2`、不自写哈希（沿用 T-14 `D-07`）；落点：`KPM-A-10`。
5. **失败面不 panic（KPM-E-05）**（普遍型）：The kp_match/kp_resolve shall 把错误表达为 `Err(ToolError)` 或「跳过该条 + 计数」，不得 `unwrap`/`expect`/`panic!`/`unreachable!`，不得因索引越界、字符边界或 `as` 截断 panic（测试断言除外）。
   a. 验收条件：≥500 组变异输入（空名、超长定义、emoji、组合符、越界索引、`kp_id` 重复）→ `panic_count=0`；证据：`grep -rnE "unwrap\(|expect\(|panic!|unreachable!" crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*` = 0 + 变异用例；落点：`KPM-A-09`。
6. **有界内存（KPM-E-06）**（状态型）：While 输入在上限内，the kp_match/kp_resolve shall 峰值额外内存 ≤ 8 MiB + 输出上限；快照最多 1 份，不得保留历史快照链，不得 OOM/abort。
   a. 验收条件：1,000×200 输入 → `peak_extra_mib ≤ 8`、`snapshots_held ≤ 1`、`oom=false`；证据：`kpm_perf_memory`（`#[ignore]`）；落点：`KPM-A-11`。
7. **零外访（KPM-E-07）**（普遍型）：The kp_match/kp_resolve shall 不含 `std::net`、HTTP 客户端、`TcpStream`、DNS、模型/embedding 客户端；不读环境变量与 locale。
   a. 验收条件：网络/模型关键字 0；证据：`grep -rnE "std::net|reqwest|ureq|TcpStream|lookup_host|model|embedding|cosine" crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*` + `cargo tree -p sc-tools`；落点：`KPM-A-14`。
8. **零写盘、零持久化（KPM-E-08）**（普遍型）：The kp_match/kp_resolve shall 在运行路径不创建/写入/删除任何文件，不用临时文件、不写缓存/日志文件、不调用 `sc-store`、不写云表。
   a. 验收条件：成功/失败/超限/撤销四类路径前后工作树（排除 `target/`）与 `$TMPDIR` 新增 0；证据：`grep -rnE "std::fs|File::|OpenOptions|tempfile|redb|db\." crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*` = 0 + `git status --short`；落点：`KPM-A-14`。
9. **错误/理由脱敏（KPM-E-09）**（普遍型）：The kp_match/kp_resolve shall 把 `ToolError.detail` 与 `DecisionRecord` 的文本注释截到 ≤32 个 Unicode 字符并追加 `…`；不得输出定义全文、引用全文、URL、堆栈或模型名。
   a. 验收条件：4,000 字符定义触发失败 → `detail` 码位 ≤33；证据：`kpm_error_detail_clamped`；落点：`KPM-A-09`。
10. **规则单点登记（KPM-E-10）**（普遍型）：The kp_match/kp_resolve shall 把分数权重、对立标记表、理由码、阈值默认值、上限常量集中在单一规则模块；不得散落在分支中，不得硬编码语料名、站点名或夹具名。
    a. 验收条件：规则表可被用例一次读全（`rules_item_count ≤64`）；证据：`kpm_rules_table_single_source`；落点：`KPM-A-03/05`。
11. **公共 API 文档（KPM-E-11）**（普遍型）：The kp_match/kp_resolve shall 为每个公共类型、常量与入口写 `///`，并写明「副作用/幂等/失败是否产生部分输出/是否持有全局状态」。
    a. 验收条件：`cargo clippy -p sc-tools --all-targets -- -D warnings` 与 `cargo fmt --all -- --check` 退出 0，公共项文档覆盖 100%；落点：`KPM-A-14`。
12. **契约版本（KPM-E-12）**（可选型）：Where 判定字段、动作字段、理由码或选项新增，the sc-tools shall 以 `KP_MATCH_CONTRACT_VERSION`（初始 `1`）标识；新增字段必须可选且有默认值；删除/改义须升主版本并登记。
    a. 验收条件：新增可选字段 → 旧调用方可编译，常量不变；证据：`grep -rn "KP_MATCH_CONTRACT_VERSION" crates/sc-tools/src`；落点：`KPM-A-12`。
13. **并发只读一致（KPM-E-13）**（状态型）：While 8 个线程对同一输入并发调用，the kp_match/kp_resolve shall 返回与串行逐字节相同的结果与统计，不产生数据竞争、不 panic、不持有全局可变状态（无 `static mut`/`OnceLock` 可变写入）。
    a. 验收条件：8 线程 × 20 次 → 与串行摘要一致（`concurrency_identical=true`、`panic_count=0`）；证据：`kpm_concurrency_8`；落点：`KPM-A-10`。
14. **不调模型、不做向量（KPM-E-14）**（普遍型）：The kp_match/kp_resolve shall 只使用字面比较键、封闭规则表与整数分数；不调用任何模型/embedding、不做余弦相似度、不读云端能力表。
    a. 验收条件：`gateway`/`chat`/`prompt`/`token_budget` 命中 0；证据：`grep -rnE "gateway|chat|prompt|token" crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*` = 0；落点：`KPM-A-04/14`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。`KPM-Q-01…18` 未裁决，正文按「推荐 A」执行；裁决后回写附录 B。

## 5.1 输入契约与参数校验

1. **输入为只读视图（KPM-E-15）**（普遍型）：The kp_match shall 只接受 `&[CandidateInput]` 与 `&[ExistingKp]` 的只读切片，以及选项；不得接 `ToolResult`、`SearchResult`、`ParseDocument`、原始字节、模型句柄或存储句柄。
   a. 验收条件：入口形参只含两个切片引用 + 选项 → 出现 `ToolResult`/`&ParseDocument`/`&Index` 即失败；证据：`grep -n "pub fn kp_match" -A 6`、`grep -c "ToolResult\|ParseDocument" crates/sc-tools/src/kp/match_*.rs = 0`；落点：`KPM-A-02`。
2. **不重写 T-15（KPM-E-16）**（普遍型）：The kp_match/kp_resolve shall 只读 `KpCandidate` 的 8 个既有字段，不改其结构、不重算 `kp_type`/`difficulty`、不做同文档合并、不改 T-15 的归一规则表。
   a. 验收条件：`pub struct KpCandidate` 定义处 0 处改动（`git diff` 为空）；`KpType::parse`/`Difficulty::new` 仅用于**校验**既有值；证据：`git diff --stat crates/sc-tools/src/kp/mod.rs`；落点：`KPM-A-02/12`。
3. **选项封闭与越界拒绝（KPM-E-17）**（异常型）：If 选项含未登记字段、类型错误或越界（`max_alternatives ∉ 1..=20`、`same_threshold ∉ 0..=1000`、`related_threshold ∉ 0..=1000`、`related_threshold > same_threshold`、`merge_enabled` 非布尔、`snapshot_id` 缺失），then the kp_match/kp_resolve shall 返回参数错误并给出字段名，不进入匹配或解析。
   a. 验收条件：≥8 组越界/未知/类型错误/阈值倒置 → 全部命中参数错误，`decisions_out=0`；证据：`kpm_match_args_options_reject`，`field` 含字段名（≤32）；落点：`KPM-A-02`。
4. **空候选拒绝（KPM-E-18）**（异常型）：If `CandidateInput` 为空，then the kp_match shall 返回 `Err`（`code=kpm.empty_candidates`，`source=Tool`），不返回空判定成功。
   a. 验收条件：`candidates=[]` → `Err`，`decisions_out=0`；证据：`kpm_match_empty_candidates_reject`；落点：`KPM-A-02/09`。
5. **空现有集合合法（KPM-E-19）**（事件型）：When `ExistingKp` 为空且候选非空，the kp_match shall 返回 `Ok` 且每条判定 `class=new`、`kp_id=None`、`score=0`、`reason=new_no_existing`，`kp_resolve` 据此后全部走新建（不生成 ID）。
   a. 验收条件：`existing=[]`、3 候选 → 3 条 `new`、`Err=0`；证据：`kpm_match_empty_existing_all_new`；落点：`KPM-A-04`。
6. **重复 kp_id 拒绝（KPM-E-20）**（异常型）：If `ExistingKp` 中出现重复 `kp_id`，或 `CandidateInput` 的 `source_id` 在同一候选内重复，then the kp_match shall 返回 `Err`（`code=kpm.duplicate_id`，`field` 指明 `kp_id`/`source_id`），不进入匹配。
   a. 验收条件：重复 `kp_id`、重复 `source_id` 各 1 例 → `Err(duplicate_id)`；证据：`kpm_match_duplicate_kp_id_reject`；落点：`KPM-A-02/09`。
7. **非法类型/难度拒绝（KPM-E-21）**（异常型）：If 某条 `KpCandidate` 或 `ExistingKp` 的 `kp_type` 不在 `{Concept,Method,Case,Tool}`、`difficulty ∉ 1..=5`、`canonical_name` 去空白后为空或 >200 字符，then the kp_match shall 返回 `Err`（`code=kpm.invalid_value`，`field` 指明字段），不得静默映射为 `Concept`、不得夹取难度。
   a. 验收条件：`"Fact"`/`"concept"`/`0`/`6`/空名/201 字符 6 组 → 6/6 `Err(invalid_value)`；证据：`kpm_match_invalid_type_difficulty_reject`；落点：`KPM-A-02/09`。
8. **错误结构复用 T-14（KPM-E-22）**（普遍型）：The kp_match/kp_resolve shall 复用 `ToolError`/`ToolErrorSource`，不定义第二套错误结构、不改 `ToolErrorSource` 变体、不新增 `ToolName` 变体。
   a. 验收条件：失败类型 `=ToolError`；`enum KpMatchError` 计数 0；`ToolName` 变体数仍为 3；证据：`kpm_error_type_reuse` + `grep -c "enum ToolName" -A 5`；落点：`KPM-A-12`。

```plantuml
@startuml
participant "调用方" as UP
participant "kp_match" as M
participant "规则表" as R
participant "sc-core" as C
UP -> M : candidates + existing + options
M -> R : 阈值 / 权重 / 理由码 / 上限
alt 空候选 或 选项越界 或 重复 ID 或 非法值
  M --> UP : Err(ToolError: kpm.*)
else 合法
  alt existing 为空
    M --> UP : Ok(全 new + reason=new_no_existing)
  else 有现有 Kp
    M -> C : KpType/Difficulty 校验（只校验）
    M --> UP : Ok(MatchDecision[])
  end
end
note right of M : 无时钟/缓存/全局状态/IO/模型
@enduml
```

**异常场景**：①`max_alternatives=0` → `Err`，不返回空 alternatives；②定义 4,001 字符 → 比较键只取前 4,000 字符并置 `truncated=true`，不 `Err`；③`source_id` 为空串 → `Err(invalid_value, field="source_id")`。

## 5.2 比较键与召回边界

1. **比较键等价 T-15（KPM-E-23）**（普遍型）：The kp_match shall 用与 T-15 `normalize` **逐字符等价**的比较键（全半角统一、逐 `char::to_lowercase`、空白折叠、符号白名单 `+ # . _ - / &`），不得引入 NFKC 全表、形近字、locale 特例或 `ß→ss`。
   a. 验收条件：12 组等价样例（含 `Ｃ＋＋`/`C++`、`Machine Learning`/`machine learning`、`Türkçe`/`TÜRKÇE`）→ 比较键相等（`eq=12/12`）；证据：`kpm_match_compare_key_equivalence`；落点：`KPM-A-03`。
2. **集合比较规则（KPM-E-24）**（普遍型）：The kp_match shall 把 `canonical_name` 作为单元素集合、`aliases`/`tags` 各自归一后按码点升序去重成集合，再按 `name_exact`、`alias_jaccard_milli`、`definition_jaccard_milli` 三项比较；不做跨字段串接、不做子串包含判定。
   a. 验收条件：别名 `[`机器学习`,`ML`]` 与 `[`ml`,`机器学习`]` → 集合相等（`set_eq=true`）；证据：`kpm_match_alias_cross_hit`；落点：`KPM-A-03/05`。
3. **不重写 T-16（KPM-E-25）**（普遍型）：The kp_match shall 不建索引、不分词、不算 df/idf/BM25、不引 `jieba-rs`、不要求调用方提供 `SearchResult`；匹配范围严格等于调用方传入的 `ExistingKp` 切片。
   a. 验收条件：`jieba`/`Index::build`/`posting`/`idf` 命中 0；证据：`grep -rnE "jieba|Index::build|posting|idf|bm25" crates/sc-tools/src/kp/match_*` = 0；落点：`KPM-A-03`。
4. **定义重合用空白切分（KPM-E-26）**（普遍型）：The kp_match shall 把 `definition` 归一后按空白切分为词集合（每集合 ≤64 词，超出取前 64 并按码点排序），用交并比整千分比作定义重合度；不得调用分词器、不得用字符 n-gram、不得用词频权重。
   a. 验收条件：`"增量 学习 是 一种 方法"` 与 `"增量 学习 方法"` → `definition_jaccard_milli` 可逐词复算（`diff=0`）；证据：`kpm_match_definition_overlap`；落点：`KPM-A-05`。
5. **比较键幂等（KPM-E-27）**（状态型）：While 同一文本重复归一，the kp_match shall 满足 `key(key(x)) == key(x)`。
   a. 验收条件：50 个样本（中/英/混排/符号/emoji）二次归一相等 → `idempotent=50/50`；证据：`kpm_match_compare_key_idempotent`；落点：`KPM-A-03`。
6. **匹配域封闭（KPM-E-28）**（普遍型）：The kp_match shall 只在本次调用传入的 `ExistingKp` 内匹配；不读全局注册表、不跨调用复用状态、不合并上一次调用结果。
   a. 验收条件：两次调用（第二次 `existing` 少 1 条）互不影响；`static`/`lazy_static`/`OnceLock` 计数 0；证据：`kpm_match_scope_isolated`；落点：`KPM-A-03/10`。

**异常场景**：①比较键归一后为空（纯标点）→ 该条 `Err(invalid_value)`，不产空键参与比较；②别名 21 项 → 只取归一后前 20 项并置 `truncated=true`；③定义含 200 个空白分隔词 → 只取前 64 词，不改变分数算法。

## 5.3 `kp_match` 三分类

1. **分类封闭（KPM-E-29）**（普遍型）：The kp_match shall 只输出 `same`/`related`/`conflicting`/`new` 四值；**不得**输出 `duplicate`/`supplement`/`contradiction` 等同义别名或第五值。
   a. 验收条件：全用例 `class` 集合 ⊆ 四值（`unknown_class=0`），`class` 变体数 4；证据：`kpm_contract_fields_closed`；落点：`KPM-A-04/12`。
   > 与 F4 的映射：`same`=重复、`related`=补充、`conflicting`=冲突；`new` 是「与全部现有 Kp 均不达阈值」的判定结果，不是第四种语义关系（`KPM-Q-01`）。
2. **Same 判据（KPM-E-30）**（普遍型）：The kp_match shall 在 `conflict_marker=0` 且（`name_exact=1` 或 `score ≥ same_threshold`）时判 `same`，`reason` 取封闭值（`same_name_exact` 或 `same_score_high`）。
   a. 验收条件：`same` 用例 `name_exact=1`、`score ≥ 900`、`conflict_marker=0` 三项同时成立（`assert=3/3`）；证据：`kpm_match_class_same`；落点：`KPM-A-04`。
3. **Related 判据（KPM-E-31）**（普遍型）：The kp_match shall 在 `conflict_marker=0` 且 `related_threshold ≤ score < same_threshold` 且（`name_exact=1` 或 `alias_jaccard_milli ≥ 300` 或 `definition_jaccard_milli ≥ 300`）时判 `related`，`reason=related_partial`。
   a. 验收条件：别名交叉命中但名称不同 → `related`、`score ∈ [600,900)`；证据：`kpm_match_class_related`；落点：`KPM-A-04/05`。
4. **Conflicting 判据（KPM-E-32）**（普遍型）：The kp_match shall 在（`name_exact=1` 或 `alias_jaccard_milli ≥ 800`）且 `conflict_marker ≥ 1` 时判 `conflicting`，`reason` 取封闭值（`conflict_marker_hit`）；对立标记只从单点表（≤16 项）取，不扩表不猜同义。
   a. 验收条件：RT-06 夹具 → `conflicting`、`conflict_marker ≥1`、`reason` 命中封闭集；证据：`kpm_match_class_conflicting`；落点：`KPM-A-04/07`。
5. **New 判据（KPM-E-33）**（普遍型）：The kp_match shall 在 `score < related_threshold` 或 `ExistingKp` 为空时判 `new`（`kp_id=None`），`reason` 取 `new_below_threshold` 或 `new_no_existing`。
   a. 验收条件：无关候选 → `new`、`kp_id=None`、`score < 600`；证据：`kpm_match_class_new`；落点：`KPM-A-04`。
6. **分数可复算（KPM-E-34）**（普遍型）：The kp_match shall 按单点公式输出 0–1000 整数：`score = 600×name_exact + (250×alias_jaccard_milli + 150×definition_jaccard_milli) / 1000`（整数除法向下取整，先加后除），不引入浮点累计、不按来源数/类型/难度加权。
   a. 验收条件：8 组固定输入逐条与手算相等（`diff=0`），同输入重算相等；证据：`kpm_match_score_recompute`；落点：`KPM-A-05`。
7. **优先级（KPM-E-35）**（普遍型）：The kp_match shall 按 `conflicting > same > related > new` 取唯一分类：同一候选对多条现有 Kp 命中时，先按分类优先级、再按 `score` 降序、再按 `kp_id` 字节序升序确定主判定。
   a. 验收条件：构造「高分 related + 低分 conflicting」→ 主判定为 `conflicting`；证据：`kpm_match_class_priority`；落点：`KPM-A-04/05`。
8. **禁止猜测冲突（KPM-E-36）**（普遍型）：The kp_match shall 不得在无对立标记时判 `conflicting`，不得把「不同类型/不同难度/来源数多」当作冲突证据，不得因候选与现有定义不完全相同就判冲突。
   a. 验收条件：同概念不同表述、无标记 → `same` 或 `related`（`spurious_conflict=0`）；证据：`kpm_match_no_marker_no_conflict`；落点：`KPM-A-04`。
9. **理由码封闭（KPM-E-37）**（普遍型）：The kp_match shall 为每条判定输出恰 1 个 `reason`，取值封闭于 `{same_name_exact, same_score_high, related_partial, conflict_marker_hit, new_below_threshold, new_no_existing}`；不得输出自由文本、不得输出多个理由、不得空。
   a. 验收条件：全用例 `reason` ⊆ 6 值（`unknown_reason=0`）；证据：`kpm_contract_fields_closed`；落点：`KPM-A-04/12`。
10. **判定稳定与备选（KPM-E-38）**（状态型）：While 同一候选在同一 `ExistingKp` 集合上重复匹配，the kp_match shall 输出逐字节相同的 `class`/`score`/`reason` 与 `alternatives` 顺序（`score` 降序、同分 `kp_id` 升序、至多 `max_alternatives` 条）。
    a. 验收条件：5 次重复 → 摘要一致；`alternatives.len() ≤ 5` 且顺序可复算；证据：`kpm_match_alternatives_top5`、`kpm_match_ordering_deterministic`；落点：`KPM-A-05/10`。

```plantuml
@startuml
start
:输入合法（候选≥1、existing≥0）;
if (existing 为空?) then (是)
  :全部 class=new / reason=new_no_existing;
  stop
endif
:对每条候选 × 每条 existing 计算
name_exact / alias_jaccard / definition_jaccard / score;
if (name 或 alias≥800) then (是)
  if (conflict_marker ≥1?) then (是)
    :conflicting;
  else (否)
    :same（name_exact 或 score≥900）;
  endif
else (否)
  if (conflict_marker=0 且 600≤score<900 且 部分命中?) then (是)
    :related;
  else (否)
    :new;
  endif
endif
:按优先级+score+kp_id 选主判定;
:alternatives ≤ max_alternatives;
stop
@enduml
```

**异常场景**：①同一候选同时命中 2 条现有时 `conflicting` 优先，`alternatives` 仍列另一条；②两条 `existing` 归一规范名相同（历史脏数据）→ 不 `Err`，按 `kp_id` 升序取第一条为主判定并置 `truncated=true`；③候选 `aliases` 全等于 `canonical_name` → 集合退化为 1 项，不报错。

## 5.4 `kp_resolve` 合并、快照与撤销

1. **Same 合并（KPM-E-39）**（普遍型）：The kp_resolve shall 对 `same` 判定把候选并入该 `ExistingKp`：`kp_id` 不变、`sources` 取并集、`aliases` 取并集（归一后去重、码点升序）、`definition` 保留既有值（不覆盖、不拼接）、不新建 Kp。
   a. 验收条件：1 候选 + 1 现有 → `kps_delta=0`、`kp_id` 不变、别名并集；证据：`kpm_resolve_rt05_merge_three_sources`（前缀断言）；落点：`KPM-A-06`。
2. **保留多来源（KPM-E-40）**（普遍型）：The kp_resolve shall 在 `same` 合并后使该 Kp 的 `sources` 恰等于「既有 `source_ids` ∪ 各候选 `source_id`」，同一 `source_id` 只保留 1 条，逐条带 `quote`（1–2,000 字符）；3 个不同来源 → 3 条。
   a. 验收条件：RT-05 → `sources.len()=3`、`source_ids` 互不相同、`quote` 非空（`kp_source_count=3`）；证据：`kpm_resolve_rt05_merge_three_sources`；落点：`KPM-A-06`。
3. **决策理由必填（KPM-E-41）**（普遍型）：The kp_resolve shall 为每个动作生成 ≥1 条 `DecisionRecord`，含 `seq`（0 基、按 `candidate_index` 升序）、`action_kind`、`target_kp_id`、`class`、`score`、`reason`、`snapshot_id`；`same` 动作的 `reason` 必须非空且来自封闭集。
   a. 验收条件：RT-05 → `decisions.len() ≥3` 且每条 `reason` 非空（`empty_reason=0`）；证据：`kpm_resolve_decision_log_reason`；落点：`KPM-A-06/08`。
4. **Related 不合并建边（KPM-E-42）**（普遍型）：The kp_resolve shall 对 `related` 判定不合并，`kps_delta=0`，生成 1 条 `edge{from_kp, to_kp, edge_type=related}`（有向：现有 → 候选所对应的目标 Kp），并在决策记录写 `reason=related_partial`。
   a. 验收条件：`related` 用例 → `kps_delta=0`、`edge_type=related`、`edges_delta=1`；证据：`kpm_resolve_related_edge`；落点：`KPM-A-06/07`。
5. **Conflicting 不合并、建冲突边（KPM-E-43）**（普遍型）：The kp_resolve shall 对 `conflicting` 判定不合并：两侧 Kp 各自独立（`kps_delta=+1`，新建侧沿用调用方提供的 `kp_id`），生成 1 条 `edge{edge_type=conflicting}`，决策记录 `reason=conflict_marker_hit`；不得把冲突两侧塞进同一 Kp 的 `sources`。
   a. 验收条件：RT-06 → `kps_delta=1`、`edge_type=conflicting`、两 Kp 的 `source_ids` 互不混合；证据：`kpm_resolve_rt06_conflicting_edge`；落点：`KPM-A-07`。
6. **New 新建不生成 ID（KPM-E-44）**（普遍型）：The kp_resolve shall 对 `new` 判定生成 1 条新 Kp 草稿（`kp_id` 由调用方提供、`sources=[source_id]`、其余字段取候选），不生成 `KpId`/`SourceId`/ULID/时间戳/`content_hash`；`kp_id` 缺失时返回 `Err(kpm.missing_kp_id)`。
   a. 验收条件：`new` 用例 `generated_ids=0`；缺 `kp_id` → `Err`；证据：`kpm_no_id_hash_persist`；落点：`KPM-A-12`。
7. **快照内容（KPM-E-45）**（普遍型）：The kp_resolve shall 使 `PreMergeSnapshot` 恰含 `kps`、`sources`、`edges`、`decisions`、`version` 五字段：`kps` 为动作前的现有 Kp 投影、`sources` 为动作前来源链接、`edges` 为动作前边、`decisions` 为空、`version=KP_MATCH_CONTRACT_VERSION`；不得含候选原文全文、原始块、模型字段。
   a. 验收条件：字段计数 5（`extra_field=0`）；快照 `decisions.is_empty()`；证据：`kpm_resolve_snapshot_before_change`；落点：`KPM-A-08/12`。
8. **先快照后改（KPM-E-46）**（状态型）：While 一次 `kp_resolve` 执行，the kp_resolve shall 先完成快照再应用动作；任一步失败则返回 `Err` 且**不产生部分结果**（不返回半成品 `actions`/`snapshot`）；同一输入先失败后成功不得污染状态。
   a. 验收条件：注入第 2 个候选失败 → `Err` 且 `partial_actions=0`、`mixed_state=0`；证据：`kpm_resolve_snapshot_before_change`；落点：`KPM-A-08/09`。
9. **撤销句柄（KPM-E-47）**（普遍型）：The kp_resolve shall 在成功结果中返回 `UndoHandle{snapshot_id}`，`snapshot_id` 等于调用方注入值（不自行生成、不读时钟）；撤销入口接受该句柄并返回 `UndoResult{kps, sources, edges}`，其内容**逐字节等于**快照（`decisions` 不恢复）。
   a. 验收条件：撤销后 `kps/sources/edges` 与快照相等（`restore_eq=true`）、`snapshot_id` 回显一致；证据：`kpm_resolve_undo_restore`；落点：`KPM-A-08`。
10. **二次撤销明确失败（KPM-E-48）**（异常型）：If 同一 `UndoHandle` 被第二次提交，then the kp_resolve shall 返回 `Err(code=kpm.undo_exhausted, source=Tool)`，且**不改变**任何数据（不重复回滚、不产生反向动作），不得静默返回成功。
    a. 验收条件：连续两次撤销 → 第 1 次 `Ok`、第 2 次 `Err(undo_exhausted)`，第二次前后摘要一致（`state_unchanged=true`）；证据：`kpm_resolve_undo_twice_exhausted`；落点：`KPM-A-08/09`。
11. **撤销不重复回滚（KPM-E-49）**（状态型）：While 撤销被重复触发（含跨线程并发），the kp_resolve shall 只允许 1 次生效，其余返回 `undo_exhausted`；不得因并发产生两次回滚或半回滚。
    a. 验收条件：2 线程同时撤销同一句柄 → 恰 1 个 `Ok`、1 个 `Err`，结果状态等于快照（`double_rollback=0`）；证据：`kpm_resolve_undo_idempotent_state`；落点：`KPM-A-08/10`。
12. **无持久化与内存边界（KPM-E-50）**（普遍型）：The kp_resolve shall 不持久化快照、不写 `decision_log` 表、不保留历史快照链；一次调用最多持有 1 份快照，容量上限 `kps ≤1,000`、`sources ≤5,000`、`edges ≤5,000`、`decisions ≤1,000`，超限返回 `Err(kpm.snapshot_limit, field, limit)`。
    a. 验收条件：超限 4 组 → 4/4 `Err(snapshot_limit)`；`fs`/`redb`/`db.` 命中 0；证据：`kpm_degrade_limits_truncate`；落点：`KPM-A-09/14`。
13. **批内同概念合并（KPM-E-66）**（普遍型）：While 一次 `kp_resolve` 内多条候选均判 `new`，the kp_resolve shall 先用与 `same` 相同的比较键与阈值对批内候选做一次确定性归并：首条按其 `kp_id` 建 Kp，其余同概念候选并入该 Kp（`sources`/`aliases` 取并集），不得为同一概念建多个 Kp，也不得为批内关系建 `related` 边。
    a. 验收条件：空 `existing` + 3 个同概念候选 → `kps_delta=1`、`sources.len()=3`、`decisions` 含 1 条 `create` + 2 条 `merge`；证据：`kpm_resolve_rt05_merge_three_sources`；落点：`KPM-A-06`。

```plantuml
@startuml
actor "调用方" as UP
participant "kp_match" as M
participant "kp_resolve" as R
UP -> M : candidates + existing
M --> UP : MatchDecision[]
UP -> R : decisions + existing + options(snapshot_id)
R -> R : 先建 PreMergeSnapshot（kps/sources/edges）
alt 任一步失败
  R --> UP : Err(ToolError)，无部分结果
else 成功
  R -> R : same→合并 / related→边 / conflicting→边+新建 / new→新建
  R --> UP : Ok(ResolveResult{actions, snapshot, undo, stats})
end
UP -> R : undo(UndoHandle)
alt 首次
  R --> UP : Ok(UndoResult = 快照 kps/sources/edges)
else 二次
  R --> UP : Err(kpm.undo_exhausted)（状态不变）
end

@enduml
```

**异常场景**：①`snapshot_id` 与上次相同 → 不视为错误，仍各自独立快照（不与历史链关联）；②`same` 合并后别名 >20 → 只保留归一后前 20 并置 `truncated=true`；③`same` 合并后来源 >50 → 返回 `Err(kpm.limit_exceeded, field="sources")`，不静默截断。

## 5.5 输出契约、截断与降级

1. **判定与动作字段封闭（KPM-E-51）**（普遍型）：The kp_match shall 使每条 `MatchDecision` 恰含 `candidate_index`、`kp_id`（`Option`）、`class`、`score`、`reason` 5 字段，`alternatives` 作为结果级列表单列；`ResolveAction` 恰含 `seq`、`action_kind`、`target_kp_id`、`candidate_index`、`added_source_ids` 5 字段（`merged_aliases` 为可选第 6 字段）；不得含原文、别名全文、模型字段。
   a. 验收条件：`MatchDecision` 5 字段、`ResolveAction` 5/6 字段（`extra_field=0`）；证据：`kpm_contract_fields_closed`；落点：`KPM-A-12`。
2. **确定性排序（KPM-E-52）**（普遍型）：The kp_match/kp_resolve shall 按固定全序输出：判定按 `candidate_index` 升序；`alternatives` 按 `score` 降序、同分 `kp_id` 字节序升序；动作按 `seq` 升序；`kps`/`sources`/`edges` 按各自 ID 字节序升序；不得按哈希迭代顺序、插入顺序或未登记权重。
   a. 验收条件：排序用例 3 组（同分不同 id、逆序输入、重复执行）逐条相等；证据：`kpm_match_ordering_deterministic`；落点：`KPM-A-05`。
3. **结果与错误互斥（KPM-E-53）**（普遍型）：The kp_match/kp_resolve shall 以 `Ok(..) | Err(ToolError)` 表达结果；`Err` 不携带判定、动作、快照或统计。
   a. 验收条件：全部失败用例 `partial_on_fail=0`、`mixed_state=0`；证据：`kpm_error_type_reuse`；落点：`KPM-A-09/12`。
4. **截断与标记（KPM-E-54）**（异常型）：If `alternatives` 超过 `max_alternatives`、定义超过 4,000 字符、别名超过 20 项或引用超过 2,000 字符，then the kp_match/kp_resolve shall 按登记口径截断并置结果级 `truncated=true`；不得截断后冒充完整、不得静默丢弃判定。
   a. 验收条件：5 组（21 alternatives、4,001 定义、21 别名、2,001 引用、65+ 定义词）逐条命中并置 `truncated=true`；`1,001 existing` 走上限拒绝、不属截断；证据：`kpm_degrade_limits_truncate`；落点：`KPM-A-09`。
5. **数量上限（KPM-E-55）**（状态型）：While `CandidateInput >200`、`ExistingKp >1,000` 或 `ExistingKp.source_ids >50/条`，the kp_match shall 返回 `Err(kpm.limit_exceeded, field, limit)`，不进入匹配、不做部分匹配。
   a. 验收条件：201 候选、1,001 现有、51 来源 3 组 → 3/3 `Err`；证据：`kpm_degrade_limits_truncate`；落点：`KPM-A-09`。
6. **输入不被修改（KPM-E-56）**（普遍型）：The kp_match/kp_resolve shall 不修改调用方传入的候选、现有视图与选项（不排序入参、不就地改写 `aliases`、不追加 `source_id`）。
   a. 验收条件：调用前后入参 `Debug` 摘要一致（`input_mutated=false`）；证据：`kpm_resolve_input_immutable`；落点：`KPM-A-12`。
7. **不生成实体、ID 与持久化副作用（KPM-E-57）**（普遍型）：The kp_match/kp_resolve shall 不构造 `sc-core::Kp`/`Source`、不调 `Kp::try_new`/`Kp::validate`、不生成 `KpId`/`SourceId`/ULID/`content_hash`、不写盘、不调 `sc-store`。
   a. 验收条件：`Kp::try_new`/`Kp::validate`/`Ulid`/`content_hash`/`redb`/`db.` 命中 0；证据：`grep -rnE "Ulid|KpId::new|SourceId::new|content_hash|redb|db\.|Kp::try_new" crates/sc-tools/src/kp/match_* crates/sc-tools/src/kp/resolve*` = 0；落点：`KPM-A-12/14`。
8. **只生成决策记录对象（KPM-E-58）**（普遍型）：The kp_resolve shall 把 `DecisionRecord` 作为返回值的一部分（供调用方交给 T-08/T-20 落库），本组件不写 `decision_log`、不写快照表、不打印日志文件。
   a. 验收条件：`decision_log` 表写入/`Store` 调用命中 0，`decisions` 在返回值内可读（`decisions_out ≥1`）；证据：`kpm_resolve_decision_log_reason`；落点：`KPM-A-06/14`。

**异常场景**：①`Err` 时调用方仍持有原视图 → 不产生「残留半快照」；②`max_alternatives=20` 且 25 条同分 → 取前 20（`kp_id` 升序）并 `truncated=true`；③撤销失败（句柄已耗尽）→ 快照不二次返回，调用方须重新 `kp_resolve`。

## 5.6 工程边界与门禁

1. **用例前缀与隔离（KPM-E-59）**（普遍型）：The T-17 测试 shall 用独立前缀 `kpm_`，不改 `tl_`/`tlk_`/`idx_`/`sc3_`/`sc4_`/`si_`/`im_` 用例，不改 T-14 的 33 例与 T-15 的 29 例。
   a. 验收条件：`--list | grep -c '^kpm_' ≥24`，`tl_` 仍 33、`tlk_` 仍 29；证据：计数命令 + `git diff --stat crates/sc-tools/tests`；落点：`KPM-A-13`。
2. **不新增依赖（KPM-E-60）**（普遍型）：The sc-tools shall 不新增外部依赖、不新增内部依赖边（保持 5 条：`sc-core`/`sc-parser`/`sc-index`/`sc-store`/`sc-gateway`）；本次**不实际调用** `sc-index`/`sc-store`/`sc-gateway`（`KPM-Q-03`）。
   a. 验收条件：`cargo tree -p sc-tools --edges normal --depth 1` 内部 5 条、外部 0；`verify_deps` 差集为空；证据：`python3 -B scripts/verify_deps.py`；落点：`KPM-A-14`。
3. **门禁零改动（KPM-E-61）**（普遍型）：The T-17 shall 不改 `scripts/check_repo_hygiene.py`、不改 `contracts.py`：`sc-tools` 已在骨架期集合外（`checked=6`），新增模块不触发入口 15 行约束。
   a. 验收条件：两脚本零 diff，输出 `passed=8 failed=0 checked=6 violations=0`；证据：`git diff --stat scripts/` 空 + 复跑；落点：`KPM-A-14`。
4. **夹具只读冻结（KPM-E-62）**（普遍型）：The T-17 测试 shall 只读 `fixtures/kp/rt05`、`fixtures/kp/rt06`；夹具为实现期一次性人工构造并冻结的只读物，测试不得写夹具、不得由被测实现生成、不得联网新增语料。
   a. 验收条件：测试前后 `fixtures/` 无新增/修改（`fixtures_delta=0`），测试内无 `fs::write`/`File::create`；证据：`git status --short fixtures/` + `grep`；落点：`KPM-A-13/14`。
5. **预算（KPM-E-63）**（普遍型）：The T-17 shall 使**本任务新增** `src ≤500` 行、`tests ≤420` 行、`kpm_` 用例 ≥24；`src` 行数不含 T-14/T-15 既有 1,163 行，`tests` 行数不含既有 1,179 行；超预算必须判 `KPM-A-13` 未通过并如实登记（吸取 T-15 `src 621>450`、`tests 489>400`）。
   a. 验收条件：`wc -l` 新增文件合计 `src ≤500`、`tests ≤420`；用例计数 ≥24；证据：`git diff --stat` 与 `wc -l` 原文；落点：`KPM-A-13`。
6. **RT-05/RT-06 断言口径（KPM-E-64）**（普遍型）：The T-17 验收 shall 分别以「合并断言」（`kp` 数、`sources` 计数、`decisions[].reason`、快照/撤销）与「冲突断言」（不合并、`edge_type=conflicting`、两侧 `source_ids` 不混）自证 RT-05/RT-06，并追加确定性 100 次与 8 线程并发。
   a. 验收条件：RT-05 四项 + RT-06 三项 + 确定性/并发各 1 项，逐项有命令与数字；证据：`cargo test -p sc-tools kpm_resolve_rt05_ kpm_resolve_rt06_ kpm_determinism_ kpm_concurrency_`；落点：`KPM-A-06/07/10`。
7. **证据口径（KPM-E-65）**（普遍型）：The T-17 验收 shall 把 F4「冲突识别召回 ≥70%」与「G2 口径」单列为**未验证**（本切片无金标、无模型），不得用夹具结果冒充召回率，不得写「基本满足」。
   a. 验收条件：报告出现「召回/金标/人工」三项且召回项 verdict=「未验证」；证据：报告与 `cargo test` 输出交叉核对；落点：`KPM-A-01/14`。

**异常场景**：①为提升冲突召回扩标记表或引入模型 → 违反 `KPM-E-10/14`；②`kpm_*.rs` 合计 >420 行 → 判 `KPM-A-13` 未通过；③为过 RT-05 改夹具或改阈值 → `git diff fixtures/` 非空即判失败。

---

# 6. 数据约束

> 只定义逻辑约束（语义、取值、格式、必填/唯一、字段关系），不定义内存布局、序列化与表结构。

## 6.1 候选输入包（CandidateInput）

1. **candidate**：必填；T-15 `KpCandidate` 只读引用；8 字段语义不变；本组件不修改。
2. **kp_id**：可选；`class=new` 时必填、1–128 字符、非空、本次调用内唯一；其余为 `None`；本组件不生成。
3. **source_id**：必填；来自调用方；1–128 字符、同一候选内唯一、非空；本组件不生成、不校验其业务来源。
4. **quote**：必填；去空白后 1–2,000 字符；超限截断并置 `truncated=true`。
5. **关联约束**：同一 `source_id` 可出现在多个候选（不同 Kp），但同一候选内不得重复；`source_id` 全集合 ≤5,000。

## 6.2 现有知识点视图（ExistingKp）

1. **kp_id**：必填；1–128 字符、非空、集合内唯一；重复 → `kpm.duplicate_id`。
2. **canonical_name**：必填；去首尾空白后 1–200 字符；归一后非空。
3. **aliases**：可选；0–20 项、每项 1–100 字符；归一后与 `canonical_name` 及其他别名互不相同；按码点升序。
4. **kp_type**：必填；∈ `{Concept, Method, Case, Tool}`（精确大小写）。
5. **difficulty**：必填；整数 `1..=5`。
6. **definition**：必填；去空白后 1–4,000 字符（比较时超限截到 4,000）。
7. **source_ids**：必填；1–50 项、每项 1–128 字符、集合内唯一、码点升序。
8. **tags**：可选；0–20 项、每项 1–50 字符；归一后唯一。
9. **禁止字段**：时间戳、`version`、原始块、路径、模型名、`content_hash`（`ExistingKp` 不含，亦不得推导）。

## 6.3 匹配判定（MatchDecision）

1. **candidate_index**：必填；0 基；`< candidates.len()`。
2. **kp_id**：可选；`class=new` 时必须为 `None`，其余必须为某条 `ExistingKp.kp_id`。
3. **class**：必填；∈ `{same, related, conflicting, new}`。
4. **score**：必填；整数 `0..=1000`；`class=new` 时为 `0`（无现有可匹配）或 `<related_threshold`。
5. **reason**：必填；∈ 6 值封闭集（§5.3.9）。
6. **alternatives**：结果级；0–`max_alternatives` 条；每项 `{kp_id, score}`；`score` 降序、同分 `kp_id` 升序。

## 6.4 解析结果（ResolveResult）

1. **actions**：必填；0–`candidates.len()` 条；按 `seq` 升序；每项 `{seq, action_kind, target_kp_id, candidate_index, merged_aliases?, added_source_ids}`。
2. **snapshot**：必填；`PreMergeSnapshot`；字段封闭五元。
3. **undo**：必填；`UndoHandle{snapshot_id}`；`snapshot_id` 来自调用方注入。
4. **stats**：必填；`candidates_in`、`existing_in`、`same_out`、`related_out`、`conflicting_out`、`new_out`、`sources_added`、`edges_added`、`decisions_out`、`kps_delta`；**无时间字段、无正文**。
5. **truncated**：必填；任一截断为真。
6. **互斥**：`Err` 分支不含上述任一字段。

## 6.5 快照与决策记录

1. **PreMergeSnapshot.kps**：0–1,000 条；每项为 `ExistingKp` 投影（不含 `decisions`）；按 `kp_id` 升序。
2. **PreMergeSnapshot.sources**：0–5,000 条；每项 `{kp_id, source_id, quote}`；按 `(kp_id, source_id)` 升序。
3. **PreMergeSnapshot.edges**：0–5,000 条；每项 `{from_kp, to_kp, edge_type}`；`edge_type ∈ {related, conflicting}`（本切片只产出两值，`prerequisite` 归 T-18，`KPM-Q-08`）；按 `(from_kp, to_kp, edge_type)` 升序。
4. **PreMergeSnapshot.decisions**：快照内恒为空（决策属于「本次动作」，不属于「动作前状态」）。
5. **PreMergeSnapshot.version**：必填；等于 `KP_MATCH_CONTRACT_VERSION`。
6. **DecisionRecord**：`seq`（0 基、连续无空洞）、`action_kind ∈ {merge, attach_related, record_conflict, create}`、`target_kp_id`、`candidate_index`、`class`、`score`、`reason`、`snapshot_id`；`reason` 非空。

## 6.6 失败码与边界

1. **失败码（推荐 A，`KPM-Q-02`）**：`kpm.empty_candidates`、`kpm.invalid_option`、`kpm.invalid_value`、`kpm.duplicate_id`、`kpm.missing_kp_id`、`kpm.limit_exceeded`、`kpm.snapshot_limit`、`kpm.undo_exhausted`；`source=Tool`；不新增 `tool.*`。
2. **不引用**：`parse.*`/`image.*`/`ingest.*`/`idx.*`/`domain.*` 在 kp 匹配路径命中 0（错误只来自本组件校验）。
3. **不定义**：`kp.*` 成功/警告命名空间沿用 T-15 的**警告**语义，本组件不新增 `kp.*` 警告码。
4. **脱敏**：`detail` ≤32 字符 + `…`；不含定义全文、引用全文、候选名全文。

## 6.7 明确未定义项（不得自行编造）

1. **近义/同义判定**：未定义；字面不等即不判 `same`（除别名交叉）。
2. **隐含对立识别**：未定义；无标记不判 `conflicting`。
3. **合并后 `definition`/`difficulty` 取舍**：仅「保留既有」；多来源择优未定义（`KPM-Q-14`）。
4. **`KpId`/`SourceId` 生成**：未定义（T-08）。
5. **快照保留 7 天**：未定义（本组件无持久化，`KPM-Q-11`）。
6. **`decision_log` 表结构**：未定义（`sc-core`/`sc-store` 均无字段定义，`KPM-G-02`）。
7. **冲突识别召回率**：未定义（无金标，`KPM-Q-05`）。
8. **`prerequisite` 边**：未定义（T-18）。
9. **模型判定/embedding**：未定义（T-20 / `architecture` §10）。

---

# 7. 验收口径

> **本轮只判 `KPM-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `KPM-A-01` | `grep -cE '^\| KPM-E-' docs/specs/sc_tools/kp_match/spec.md` | 条款 **66**；分布 **普遍 49 / 异常 7 / 状态 8 / 事件 1 / 可选 1** |
| `KPM-A-02` | `cargo test -p sc-tools kpm_match_args_ kpm_match_empty_ kpm_match_duplicate_ kpm_match_invalid_`；`grep -n "pub fn kp_match" -A 6` | 输入为 `&[CandidateInput]` + `&[ExistingKp]`；≥8 组选项越界 + 空候选 + 空现有 + 重复 + 非法值全部命中 |
| `KPM-A-03` | `cargo test -p sc-tools kpm_match_compare_key_ kpm_match_alias_ kpm_match_scope_` | 键等价 12/12；幂等 50/50；`jieba`/`Index::build` 命中 0 |
| `KPM-A-04` | `cargo test -p sc-tools kpm_match_class_` | 四值封闭；same/related/conflicting/new 各 1 例；优先级 1 例；无标记不冲突 1 例 |
| `KPM-A-05` | `cargo test -p sc-tools kpm_match_score_ kpm_match_ordering_` | 分数 8/8 手算一致；排序 3 组逐条相等；`alternatives ≤5` |
| `KPM-A-06` | `cargo test -p sc-tools kpm_resolve_rt05_ kpm_resolve_decision_` | 3 来源 → 1 Kp + 3 `sources` + `decisions ≥3` 且理由非空 |
| `KPM-A-07` | `cargo test -p sc-tools kpm_resolve_rt06_ kpm_resolve_related_` | 对立 → `kps_delta=1`、`edge_type=conflicting`、来源不混；related → `edge_type=related` |
| `KPM-A-08` | `cargo test -p sc-tools kpm_resolve_snapshot_ kpm_resolve_undo_` | 快照 5 字段；撤销还原逐字节相等；二次撤销 `Err(undo_exhausted)` 且状态不变；并发只 1 次生效 |
| `KPM-A-09` | `cargo test -p sc-tools kpm_match_args_ kpm_degrade_ kpm_error_` | 8 类异常逐条命中；`Err` 无部分结果；`detail ≤33` |
| `KPM-A-10` | `cargo test -p sc-tools kpm_determinism_100 kpm_concurrency_8` | 100 次逐字节相同；8 线程与串行一致；`panic_count=0`；无时钟 |
| `KPM-A-11` | `cargo test -p sc-tools --release kpm_perf_ -- --ignored --nocapture` | `kpm_match_p95_ms ≤ 25`；`peak_extra_mib ≤ 8`；`snapshots_held ≤ 1` |
| `KPM-A-12` | `cargo test -p sc-tools kpm_contract_ kpm_no_id_hash_persist kpm_resolve_input_immutable` | 判定 5 字段；`Err` 互斥；`Kp::try_new`/`Ulid`/`content_hash`/`redb`/`db.` 命中 0；入参未变 |
| `KPM-A-13` | `--list` 计数；`wc -l`；`git status --short fixtures/` | 用例 ≥**24**；新增 `src ≤500`、`tests ≤420`；夹具无新增 |
| `KPM-A-14` | `fmt --check`；`clippy -D warnings`；`verify_deps`；`check_repo_hygiene`；四条 `grep` | 两条退出 0；`unlisted=0 stale=0`；`checked=6`；网络/模型/写盘/持久化检索 0 |

## 7.2 RT-05 / RT-06 可执行验收映射

**夹具（实现期新建、一次性冻结、只读）**

| 夹具 | 内容 | 期望 |
| --- | --- | --- |
| `fixtures/kp/rt05/` | 3 个 `CandidateInput` 指向同一概念：A `canonical="增量学习"`、`kp_id=k-1`、`source_id=s-1`；B `canonical="持续学习"`、`aliases=["增量学习"]`、`source_id=s-2`；C `canonical="incremental learning"`、`aliases=["增量学习"]`、`source_id=s-3`；`ExistingKp=[]` | 1 个 Kp（`k-1`）；`sources.len()=3`；`decisions[].reason` 非空；`kps_delta=1` |
| `fixtures/kp/rt06/` | 2 个候选：A `canonical="刻意练习"`、定义含「有效/必须」；B `canonical="刻意练习"`、`aliases=["刻意练习"]`、定义含「但是/并非/反例」；`source_id` 不同 | 不合并；`kps_delta=1`；`edge_type=conflicting`；两侧 `source_ids` 不混 |

| RT 口径 | 拆解 | 判定 |
| --- | --- | --- |
| RT-05「合并为 1 个 kp」 | `resolve.stats.kps_delta=1` 且目标 `kp_id=k-1` 唯一 | 断言 |
| RT-05「保留 3 条 kp_source」 | 目标 Kp 的 `sources.len()==3`、`source_id` 互异 | 断言（`kp_source_count=3`） |
| RT-05「批内合并」 | 3 条均 `new` 时 `decisions` 含 1 `create` + 2 `merge`（`KPM-E-66`） | 断言 |
| RT-05「decision_log 有理由」 | `decisions.len() ≥3`、每条 `reason` 非空且在封闭集 | 断言（`empty_reason=0`） |
| RT-06「不合并」 | `kps_delta=1`、两侧 `kp_id` 不同、`source_ids` 无交集 | 断言 |
| RT-06「edge.type=conflicting」 | `edges` 中恰 1 条 `edge_type=conflicting` 连接两侧 | 断言 |
| 快照/撤销 | 撤销后 `kps/sources/edges` 逐字节等于快照；二次撤销 `Err` | 断言 |
| 确定性 100 | 100 次单一 `Debug` 摘要 | 断言（`runs=100 identical=true`） |
| 并发 | 8 线程 × 20 次与串行一致、`panic_count=0` | 断言 |

**判定纪律**：①F4「冲突识别召回 ≥70%」**不在本切片判定**，报告写「未验证（无金标、无模型）」；②不得为凑 RT-05/06 改夹具、改阈值、改 `class` 集合；③并排展示只做结构交付，不冒充 UI 验收。

## 7.3 通过定义

1. **实现阶段必过**：`KPM-A-02…14` 全通过、`KPM-A-01` 计数自洽，方可判 T-17 达成。
2. **本轮判据**：只判 `KPM-A-01`；其余标「未开始」。
3. **不得提前标完成**：本规格不改 `docs/todo.md`；T-17 状态由实现阶段回填第 72 行。
4. **预算**：本任务新增 `src ≤500`、`tests ≤420`、用例 ≥24；与 T-15 共享 `tests/support` 时只计本任务新增行（`KPM-Q-15`）。
5. **计数真实性**：报告中每个数字必须可由命令原文复核；条款数由附录 A 行数复核。

---

# 附录 A EARS 条款索引（唯一计数口径：66 条）

| 编号 | 类型 | 摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| KPM-E-01 | 普遍 | 匹配+解析 p95 ≤ 25 ms | §4.1 | A-11 |
| KPM-E-02 | 异常 | 超预算如实登记并判未通过 | §4.1 | A-11/14 |
| KPM-E-03 | 普遍 | 不读时钟 | §4.1 | A-10 |
| KPM-E-04 | 状态 | 同输入同结果逐字节一致 | §4.1 | A-10 |
| KPM-E-05 | 普遍 | 失败面不 panic | §4.1 | A-09 |
| KPM-E-06 | 状态 | 有界内存、快照 ≤1 份 | §4.1 | A-11 |
| KPM-E-07 | 普遍 | 零外访、无模型客户端 | §4.1 | A-14 |
| KPM-E-08 | 普遍 | 零写盘零持久化 | §4.1 | A-14 |
| KPM-E-09 | 普遍 | 错误/理由脱敏 ≤32+`…` | §4.1 | A-09 |
| KPM-E-10 | 普遍 | 规则单点登记（≤64 项） | §4.1 | A-03/05 |
| KPM-E-11 | 普遍 | 公共 API 契约文档 | §4.1 | A-14 |
| KPM-E-12 | 可选 | 契约版本与新增字段兼容 | §4.1 | A-12 |
| KPM-E-13 | 状态 | 8 线程并发一致、无全局可变 | §4.1 | A-10 |
| KPM-E-14 | 普遍 | 不调模型、不做向量 | §4.1 | A-04/14 |
| KPM-E-15 | 普遍 | 输入为只读切片视图 | §5.1 | A-02 |
| KPM-E-16 | 普遍 | 不重写 T-15（8 字段不变） | §5.1 | A-02/12 |
| KPM-E-17 | 异常 | 选项封闭与越界拒绝 | §5.1 | A-02 |
| KPM-E-18 | 异常 | 空候选 → Err | §5.1 | A-02/09 |
| KPM-E-19 | 事件 | 空现有 → 全 new | §5.1 | A-04 |
| KPM-E-20 | 异常 | 重复 kp_id/source_id 拒绝 | §5.1 | A-02/09 |
| KPM-E-21 | 异常 | 非法类型/难度/名长拒绝 | §5.1 | A-02/09 |
| KPM-E-22 | 普遍 | 复用 T-14 ToolError、不新增 ToolName | §5.1 | A-12 |
| KPM-E-23 | 普遍 | 比较键与 T-15 逐字符等价 | §5.2 | A-03 |
| KPM-E-24 | 普遍 | 集合比较规则（不串接/不子串） | §5.2 | A-03/05 |
| KPM-E-25 | 普遍 | 不重写 T-16（无索引/分词/idf） | §5.2 | A-03 |
| KPM-E-26 | 普遍 | 定义重合用空白切分 | §5.2 | A-05 |
| KPM-E-27 | 状态 | 比较键幂等 | §5.2 | A-03 |
| KPM-E-28 | 普遍 | 匹配域封闭于入参 | §5.2 | A-03/10 |
| KPM-E-29 | 普遍 | 分类封闭四值 | §5.3 | A-04/12 |
| KPM-E-30 | 普遍 | Same 判据 | §5.3 | A-04 |
| KPM-E-31 | 普遍 | Related 判据 | §5.3 | A-04/05 |
| KPM-E-32 | 普遍 | Conflicting 判据（标记表 ≤16） | §5.3 | A-04/07 |
| KPM-E-33 | 普遍 | New 判据 | §5.3 | A-04 |
| KPM-E-34 | 普遍 | 分数整数可复算 | §5.3 | A-05 |
| KPM-E-35 | 普遍 | 分类优先级与主判定 | §5.3 | A-04/05 |
| KPM-E-36 | 普遍 | 无标记不得判冲突 | §5.3 | A-04 |
| KPM-E-37 | 普遍 | 理由码封闭 6 值 | §5.3 | A-04/12 |
| KPM-E-38 | 状态 | 判定稳定 + alternatives 排序 | §5.3 | A-05/10 |
| KPM-E-39 | 普遍 | Same 合并（kp_id 不变、并集） | §5.4 | A-06 |
| KPM-E-40 | 普遍 | 保留多来源、3 来源 3 条 | §5.4 | A-06 |
| KPM-E-41 | 普遍 | 决策记录理由必填 | §5.4 | A-06/08 |
| KPM-E-42 | 普遍 | Related 不合并建 related 边 | §5.4 | A-06/07 |
| KPM-E-43 | 普遍 | Conflicting 不合并建 conflicting 边 | §5.4 | A-07 |
| KPM-E-44 | 普遍 | New 新建不生成 ID | §5.4 | A-12 |
| KPM-E-45 | 普遍 | 快照五字段封闭 | §5.4 | A-08/12 |
| KPM-E-46 | 状态 | 先快照后改、失败无部分结果 | §5.4 | A-08/09 |
| KPM-E-47 | 普遍 | 撤销句柄与还原等值 | §5.4 | A-08 |
| KPM-E-48 | 异常 | 二次撤销明确失败 | §5.4 | A-08/09 |
| KPM-E-49 | 状态 | 撤销只生效一次 | §5.4 | A-08/10 |
| KPM-E-50 | 普遍 | 快照无持久化 + 容量上限 | §5.4 | A-09/14 |
| KPM-E-51 | 普遍 | 判定 5 字段封闭 | §5.5 | A-12 |
| KPM-E-52 | 普遍 | 确定性全序输出 | §5.5 | A-05 |
| KPM-E-53 | 普遍 | 结果与错误互斥 | §5.5 | A-09/12 |
| KPM-E-54 | 异常 | 截断与 truncated 标记 | §5.5 | A-09 |
| KPM-E-55 | 状态 | 候选/现有/来源数量上限 | §5.5 | A-09 |
| KPM-E-56 | 普遍 | 输入不被修改 | §5.5 | A-12 |
| KPM-E-57 | 普遍 | 不构造实体/ID/hash | §5.5 | A-12/14 |
| KPM-E-58 | 普遍 | 只生成 DecisionRecord 不落库 | §5.5 | A-06/14 |
| KPM-E-59 | 普遍 | `kpm_` 前缀与隔离 | §5.6 | A-13 |
| KPM-E-60 | 普遍 | 不新增依赖/依赖边 | §5.6 | A-14 |
| KPM-E-61 | 普遍 | 门禁零改动、`checked=6` | §5.6 | A-14 |
| KPM-E-62 | 普遍 | 夹具只读冻结 | §5.6 | A-13/14 |
| KPM-E-63 | 普遍 | 预算 src ≤500 / tests ≤420 / 用例 ≥24 | §5.6 | A-13 |
| KPM-E-64 | 普遍 | RT-05/06 断言口径 | §5.6 | A-06/07/10 |
| KPM-E-65 | 普遍 | 召回率单列未验证、不冒充 | §5.6 | A-01/14 |
| KPM-E-66 | 普遍 | 批内同概念合并（RT-05 前置） | §5.4 | A-06 |

**类型分布（合计 66）**：普遍型（The）**49**：01,03,05,07,08,09,10,11,14,15,16,22,23,24,25,26,28,29,30,31,32,33,34,35,36,37,39,40,41,42,43,44,45,47,50,51,52,53,56,57,58,59,60,61,62,63,64,65,66 ｜ 异常型（If）**7**：02,17,18,20,21,48,54 ｜ 状态型（While）**8**：04,06,13,27,38,46,49,55 ｜ 事件型（When）**1**：19 ｜ 可选型（Where）**1**：12。校验：49+7+8+1+1=66。

---

# 附录 B 问题台账（KPM-Q-01…18，待裁决）

> 本轮**未获裁决**；正文按「推荐」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **KPM-Q-01** | 分类集合是四值还是严格三值？ | A `same/related/conflicting/new`（F4 三分类 + 新建状态）；B `same/related/new`（无法表达 RT-06 冲突）；C `same/related/conflicting`（无法表达新建） | **A** |
| **KPM-Q-02** | 失败码用 `kpm.*` 还是只借 `parse.*`？ | A `kpm.*` 新命名空间（语义准确，不碰 `tool.*`）；B 全借 `parse.invalid_option`/`parse.empty_input`（语义错配）；C 新增 `tool.*`（违反 `TL-E-18`） | **A** |
| **KPM-Q-03** | `kp_match` 是否内部调 `sc-index` 召回？ | A 不调，匹配域=调用方给的 `ExistingKp`（确定、可复算）；B 调 `Index::query` 取 top-20 再判定（引入 token 依赖与未达金标口径）；C 双入口 | **A** |
| **KPM-Q-04** | ADR-04「一次模型调用做三分类」是否在本任务落地？ | A 不落地（本任务确定性规则；模型判定归 T-20）；B 落地（违反「不调模型」边界）；C 以 trait 抽象但无实现 | **A** |
| **KPM-Q-05** | 冲突判定是否接受「标记表」并接受召回不足？ | A 标记表 ≤16 项，RT-06 夹具必过；F4 召回 ≥70% 记「未验证」；B 引入模型判冲突（禁止）；C 不判冲突（违反 RT-06） | **A** |
| **KPM-Q-06** | `KpCandidate` 无来源引用，如何满足 RT-05「3 来源」？ | A 调用方提供 `CandidateInput{candidate, source_id, quote}` 包装（不改 T-15）；B 扩展 `KpCandidate` 加 `source_id`（破 8 字段，需升 T-15 版本）；C 用 `block_index` 冒充来源（语义错误） | **A** |
| **KPM-Q-07** | `KpSource`/`Edge`/`DecisionLog` 类型归属？ | A 本组件定义**工具侧逻辑视图**（`KpSourceLink`/`EdgeDraft`/`DecisionRecord`），不改 `sc-core`；B 先改 `sc-core` 新增类型（跨 T-07）；C 直接用 `TableId` 字符串（无类型安全） | **A** |
| **KPM-Q-08** | `EdgeType` 值集合？ | A `{related, conflicting}`（本切片），`prerequisite` 留给 T-18；B 直接三值（越界）；C 用字符串自由取值（不可封闭） | **A** |
| **KPM-Q-09** | 快照 ID 如何生成？ | A 调用方注入 `snapshot_id: u64`（确定性、不读时钟）；B 自生成 ULID（需时间源，违反 E-03/57）；C 内容哈希（需引哈希，违反 T-14 `D-07`） | **A** |
| **KPM-Q-10** | 二次撤销语义？ | A 首次 `Ok`、二次 `Err(kpm.undo_exhausted)` 且状态不变（显式失败）；B 二次 `Ok` 幂等（调用方易误判已回滚）；C 二次重新建快照（不可控） | **A** |
| **KPM-Q-11** | `architecture` §8「快照保留 7 天」如何落地？ | A 本组件不持久化，保留期归 T-08/T-20（登记缺口）；B 本组件写盘（违反边界）；C 忽略该要求（不登记） | **A** |
| **KPM-Q-12** | `decision_log` 由谁写？ | A 本组件只生成对象，T-08/T-20 落库（符合「不写盘」）；B 本组件直写云表（越界且引入 IO）；C 由 `sc-core` 写（`sc-core` 无 IO） | **A** |
| **KPM-Q-13** | 阈值 900/600 是否可裁决为金标值？ | A 起草值，实现期以 RT-05/06 夹具校准并冻结到规则表；B 固定不可变（可能不匹配真实语料）；C 由调用方每次传入（结果不可复现） | **A** |
| **KPM-Q-14** | 合并后 `definition`/`difficulty`/`kp_type` 取舍？ | A 保留既有（不覆盖），多来源择优未定义；B 取最长定义 + 最高难度（引入未登记规则）；C 拼接全部定义（破 4,000 上限） | **A** |
| **KPM-Q-15** | 与 T-15 `tests/support` 如何共享？ | A 新增 `tests/support/kpm.rs` + `mod.rs` 追加 1 行；B 复制 `fixtures_root`（重复）；C 全内联（膨胀，预算更紧） | **A** |
| **KPM-Q-16** | RT-05/06 夹具从哪来？ | A 实现期人工构造 `fixtures/kp/rt05`、`fixtures/kp/rt06` 并冻结；B 由被测实现生成（自证循环）；C 复用 `fixtures/web/`（无法表达 3 来源/对立） | **A** |
| **KPM-Q-17** | `sc-tools` 是否实际使用 `sc-index` 依赖边？ | A 声明但不用（矩阵已允许，`KPM-Q-03`）；B 实际调用（需先达 T-16 金标口径）；C 删除该边（改依赖矩阵，越界） | **A** |
| **KPM-Q-18** | 合并时保留哪条 `kp_id`、新 Kp 的 `kp_id` 谁给？ | A 全由调用方提供（`ExistingKp.kp_id` 保留、`new` 侧 `CandidateInput.kp_id` 必填）；B 本组件生成（违反 E-57）；C 复用 `source_id` 派生（语义错误） | **A** |

---

# 附录 C 冲突与对齐清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **C-1** | 分类集合 | F4「三分类（重复/补充/冲突）」↔ RT-06 `edge.type=conflicting` ↔ 新建需求 | `project-overview.md:64`；`development.md:174-175` | 四值封闭（`same/related/conflicting/new`），`new` 为判定状态而非第四种语义关系 | Q-01 |
| **C-2** | 判定实现 | `architecture` ADR-04「倒排 top-20 → 一次模型调用三分类」↔ 本任务「不调模型」 | `architecture.md:91-93` | 本切片只做确定性规则；模型判定归 T-20；召回归调用方/T-16 | Q-03/04 |
| **C-3** | 输入来源 | T-15 `KpCandidate` 8 字段无 `source_id` ↔ RT-05 需 3 条 `kp_source` | `kp_extract/design.md:345-354`；`development.md:174` | 新增调用方侧 `CandidateInput` 包装，不改 T-15 | Q-06 |
| **C-4** | 实体类型 | `architecture` §4.3 有 `kp_source`/`edge`/`decision_log` ↔ `sc-core` 无对应类型 | `architecture.md:160-177`；`sc-core/src` 无 Edge | 本组件定义逻辑视图，不改 `sc-core`；不落库 | Q-07/12 |
| **C-5** | 错误码 | T-14「不新增 `tool.*`」↔ 匹配语义需独立码 | `TL-E-18`；`TL-Q-03` | `kpm.*` 仅用于本组件失败，`source=Tool` | Q-02 |
| **C-6** | 快照保留 | `architecture` §8「快照 7 天」↔ 本任务「不持久化」 | `architecture.md:245` | 内存 1 份；保留期与落库归 T-08/T-20 | Q-11 |
| **C-7** | 写日志顺序 | `agent.md` §6.1「先写 `decision_log` 快照再改主表」↔ 本组件不写盘 | `agent.md:119` | 本组件先建内存快照并返回 `DecisionRecord`，落库由调用方按该顺序执行 | Q-12 |
| **C-8** | 召回口径 | T-16 `SearchHit` 仅 4 字段、正式金标未建 ↔ 本任务若要召回需 `doc_id` | `sc_index/spec.md:52`；`sc_index/report.md:24-27` | 本切片不调召回（Q-03），只用 `kp_id`/名称/别名/定义 | Q-03/17 |
| **C-9** | 冲突召回 | F4「冲突识别召回 ≥70%」↔ 无金标、无模型 | `project-overview.md:64`；`fixtures/kp` 不存在 | 以 RT-06 夹具断言代替，召回写「未验证」 | Q-05/16 |
| **C-10** | 归一实现 | `sc-core::text` `pub(crate)` ↔ T-15/T-16 已各一套 ↔ 本任务需第三套 | `sc-core/src/lib.rs:11` | 与 T-15 逐字符等价并加等价用例，不声称复用 | G-04 |
| **C-11** | 预算 | T-15 实测 `src 621>450`、`tests 489>400` ↔ T-17 更紧（500/420） | `kp_extract/report.md:34-37, 53` | 预算只计**本任务新增行**；超支即判 `KPM-A-13` 未通过 | Q-15 |

---

# 附录 D 不在本任务范围

1. 正文/文档解析（T-09/T-10/T-13）；2. 知识点抽取（T-15）；3. 分词/倒排/术语归一实现（T-16）；4. `Kp`/`Source` 实体构造、ID 生成、落库、`decision_log` 表写入（T-08）；5. 树挂载与大纲（T-18/T-19）；6. 模型调用、积分、工具注册（T-20）；7. UI 并排 diff 与人工确认（T-25）；8. 向量/embedding 检索（`architecture` §10）；9. 快照 7 天保留策略（T-08/T-20）；10. 实现与设计（不产出 `design.md`/`tasks.md`/`.rs`）。

---

# 附录 E 缺口登记（KPM-G-01…12，如实列出）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **KPM-G-01** | 无既有实现/规格/夹具 | 全仓仅 `todo.md:72` 一处引用；无 `kpm_` 用例 | 本文件为首版；实现须另起设计与任务 |
| **KPM-G-02** | `sc-core` 无 `KpSource`/`Edge`/`EdgeType`/`DecisionLog` | `crates/sc-core/src` 五模块无对应类型；`sc-store` 仅有 `TableId` 名 | RT-05/06 只能以工具侧逻辑视图表达，字段语义待 `sc-core` 后续定义 |
| **KPM-G-03** | `KpCandidate` 无 `source_id` | T-15 8 字段封闭 | 需调用方 `CandidateInput` 包装（Q-06） |
| **KPM-G-04** | 归一实现第三套 | `sc-core::text` `pub(crate)`；T-15 已有一套 | 存在语义漂移风险，须以 12 组等价用例约束 |
| **KPM-G-05** | T-15 预算已超 | `src 621>450`、`tests 489>400` | 共享 support 与预算归属需明确（Q-15） |
| **KPM-G-06** | 冲突召回无金标 | `fixtures/kp` 不存在 | F4 召回 ≥70% 无法计算，只能记「未验证」 |
| **KPM-G-07** | 无真实调用方 | T-20/T-08 未开始 | 当前只能由测试桩直接调用；`kp_id`/`source_id` 全由桩提供 |
| **KPM-G-08** | 快照保留期与「不持久化」矛盾 | `architecture.md:245` 要 7 天 | 本切片只能提供内存快照；保留期需 T-08/T-20 承接 |
| **KPM-G-09** | 无 RT-05/06 夹具 | `fixtures/` 仅 web/docs/images | 需实现期人工构造并冻结（Q-16） |
| **KPM-G-10** | T-16 召回未达正式口径 | `sc_index/report.md`：金标与 `recall@3` 未验证 | 若未来接入召回，需先补 T-16 金标 |
| **KPM-G-11** | 工具未注册 | `ToolName` 三元素 | `kp_match`/`kp_resolve` 进注册表归 T-20 |
| **KPM-G-12** | 无领域冲突语料 | 无「对立观点」真实语料 | 冲突判据仅能以构造夹具验证，泛化能力未知 |

---

# 附录 F 编写期核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测 |
| --- | --- | --- |
| T-17 锚点 | `sed -n '72p' docs/todo.md` | 第 **72** 行，F4，`sc-tools`，未开始 0% |
| RT-05/06 口径 | `sed -n '174,175p' docs/development.md` | 1 Kp + 3 `kp_source` + `decision_log` 理由；不合并 + `edge.type=conflicting` |
| T-15 交付 | `wc -l crates/sc-tools/src/kp/*.rs crates/sc-tools/tests/tlk.rs` | `kp/` 597、`tlk.rs` 400；`src` 合计 1,163、`tests` 合计 1,179 |
| `kp_match` 存在性 | `grep -rn "kp_match\|kp_resolve\|kpm_" crates docs/todo.md` | 仅 `todo.md:72` 一处 |
| 错误契约 | `sed -n '93,124p' crates/sc-tools/src/contract.rs` | `ToolError{code,source,detail,field,limit}`；`ToolName` 三元素 |
| `sc-core` 实体 | `ls crates/sc-core/src` + `grep "Edge"` | 无 `Edge`/`KpSource`/`DecisionLog` |
| 上限常量 | `crates/sc-core/src/knowledge.rs` | 200 / 4 000 / 20×100 / 2 000；`KpType` 四值；`Difficulty 1..=5` |

| 夹具 | `ls fixtures` | `docs/`、`images/`、`web/`；无 `kp/`、`rt05/`、`rt06/` |
| 本轮写入范围 | `git status --short` | 仅新增本文件；未改上游与任何 `.rs` |