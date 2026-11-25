# 需求规格 · sc-tools 知识树查询与增量挂载工具切片（T-18）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**TR-Q-01…16 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**67 条**（`TR-E-01…TR-E-67`；类型分布见附录 A）
> 特性锚点：**F5**；对应 `docs/todo.md` 第 **73** 行 **T-18**「工具：`tree_query` / `tree_plan_attach` / `tree_attach` / `tree_reorg`，跑通 RT-07」，crate `sc-tools`（A5）
> 上游基线：`docs/project-overview.md` §5 F5（种子大纲匹配 / 增量挂载 / 手动调整后自动重映射；新增内容不重建已有节点 ID；结构可回滚）/ §9 术语表（`node`、`framework`、`attach`=把知识点关联到树节点**不改节点 ID**、`merge`）/ §10（F5 → A7+A5 → RT-07）· `docs/development.md` §7 RT-07（已有 50 节点树上新增 5 个知识点；已有节点 ID 全部不变；新增节点有 `path`；总节点数增量 ≤ 5；断言 `id` 集合交集）/ §9 排障（「树节点 ID 变了」→ 必须走增量挂载，ADR-03）· `docs/architecture.md` §2 A5 / §3 ADR-03（邻接表 + 冗余 `path` + 内存树）/ §4.3（`node`、`kp_node`、`framework`、`edge` 关系）/ §8（多端改同一节点 → 乐观锁 = `updated_at` + 版本号）/ §8 合并误判（强制确认 + 可撤销）· `docs/agent.md` §6.1（有副作用先写 `decision_log` 快照再改主表）· `docs/specs/sc_tools/spec.md`（T-14：`ToolError{code,source,detail,field,limit}`、`ToolErrorSource::{Parse,Image,Tool}`、工具名封闭三元素、不新增 `tool.*`、零外访/零写盘）· `docs/specs/sc_tools/kp_extract/{spec,design,report}.md`（T-15：`src 621>450`、`tests 489>400` 预算教训）· `docs/specs/sc_tools/kp_match/{spec,design,report}.md`（T-17：`KpSnapshot`/`UndoHandle`/`kp_undo`、`EdgeType{Related,Conflicting}`、`kpm.*`、`snapshot_id` 由调用方注入、`tests 563>420` 偏差）· `docs/specs/sc_index/{spec,report}.md`（T-16：仅 `sc-core` 依赖、不持久化、召回未达金标）· `docs/specs/sc_core_domain/spec.md` §5.2/§6.2/§6.3（`KnowledgeNode`/`KnowledgeTree`、`MAX_DEPTH=32`、`MAX_TREE_NODES=10,000`、环/父缺失/自引用/路径一致/同级标题唯一）· `docs/specs/workspace_skeleton/spec.md` §5.2.1-3（`sc-tools → sc-core/sc-parser/sc-index/sc-store/sc-gateway`；不允许新增未登记边；`sc-agent` 不得依赖 `sc-store`）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`TR-E-01…67`、`TR-A-01…14`、`TR-Q-01…16`、`TR-G-01…12`。**不重定义** T-06/T-07/T-09…T-17 的任何既有编号。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`；冲突只登记附录 C，缺口只登记附录 E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现工具。
> 4. **不假设** T-19 种子大纲、T-08 存储、T-20 运行时已就位；树快照由调用方以只读投影提供，调用方只在测试桩中出现。
> 5. **冲突遵循上游**：深度 ≤32、节点数 ≤10,000 以 `sc-core` 为准；工具失败结构复用 T-14 `ToolError`；依赖方向以 `workspace_skeleton` §5.2 为准；**不调模型、不调召回、不写盘**；未裁决项全部进 `TR-Q`，正文按「推荐 A」起草。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-tools/src/`：T-14 七模块 + `kp/` 五文件 + `kpm/` 六文件；`src` 合计 **1,530** 行（`kpm/` 327、`kp/` 597、其余 606），`tests` 合计 **1,825** 行（`kpm.rs 563`、`tlk.rs 400`、`tl_*.rs 679`、`support/ 183`）。**T-15 与 T-17 均超自身预算**。
> - 全仓 `tree_query`/`tree_plan_attach`/`tree_attach`/`tree_reorg`/`tr_` 命中：**仅 `docs/todo.md:73`**；**无实现、无规格、无夹具**。
> - `crates/sc-core/src/tree.rs`：`KnowledgeNode`（6 字段全**私有**，仅 `try_new` 校验构造）、`KnowledgeTree`（`nodes` 私有；公开 `len`/`is_empty`/`get`/`roots`/`children_of`/`path_of`/`try_new`）、`MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200`。
> - `crates/sc-core/src`：**无** `EdgeType`/`Edge`/`KpNodeLink`/`Framework`/版本号类型；`DomainError` 已含 `ParentMissing`/`SelfParent`/`CycleDetected`/`DuplicateSiblingTitle`/`DuplicateId`/`PathMismatch`/`DepthExceeded`/`TreeTooLarge`。
> - `crates/sc-tools/src/kpm/types.rs`：`KpSnapshot{snapshot_id,kps,sources,edges,decisions}`、`UndoHandle{snapshot: Arc<KpSnapshot>, consumed: AtomicBool}`（字段 `pub(crate)`）、`kp_undo(&UndoHandle)`；`EdgeType` 仅 `{Related, Conflicting}`，**无 `prerequisite`**。
> - `crates/sc-tools/src/contract.rs`：`ToolName` 三元素（`source_ingest`/`source_parse`/`image_understand`）；`Tree*` 未注册，注册归 T-20。
> - `fixtures/`：`web/`、`docs/`、`images/`、`kp/{rt05,rt06}`；**无 `tree/`、无 `rt07/`、无 `framework/`**（T-19 未开始）。
> - `scripts/check_repo_hygiene.py:17`：`SKELETON_PHASE_CRATES` = **6** 项（不含 `sc-tools`）；`contracts.py`：`EXPECTED_MEMBER_COUNT=9`、`EXPECTED_ALLOWED_EDGE_COUNT=21`。

> **范围**：只覆盖四个树工具 → `tree_query`（读树/子树/路径）、`tree_plan_attach`（只读挂接计划）、`tree_attach`（执行挂接）、`tree_reorg`（移动/合并）的参数校验、树结构校验、计划与执行分离、快照与撤销、结果映射、错误降级、确定性/并发、预算与 RT-07 验收。**不含**：解析（T-09/T-10/T-13）、抽取（T-15）、匹配/合并语义判定（T-17）、种子大纲生成（T-19）、`Kp`/`Node` 落库与 ID（T-08）、工具注册与模型调用（T-20）、树视图 UI 拖拽（T-26）、前置缺口识别（F6/RT-08）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责在调用方给定的知识树只读快照上做确定性查询，并把「新增知识点挂载」与「结构重组」拆成「只读计划 → 受版本约束的执行」两阶段，实现 F5「增量挂载、不重建已有节点、结构可回滚」的机器可复核部分。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 树快照（`TreeView`） | 调用方（T-20 后续 / 测试桩 / T-19 未来大纲） | `tree_version` + `nodes`（0–10,000 条 `TreeNodeView`）+ `links`（0–20,000 条 `KpNodeLink`）+ `edges`（0–20,000 条 `EdgeRef`）；**只读**，本组件不构造、不落库 |
| I-2 | 查询参数（`QueryArgs`） | 调用方 | `kind ∈ {full, subtree, path}`；`node_id`（subtree/path 必填）；`max_depth`（默认 32，`1..=32`）；`max_nodes`（默认 200，`1..=2,000`） |
| I-3 | 挂接计划参数（`PlanAttachArgs`） | 调用方 | `tree_version`（回显校验用）、`plan_id: u64`、`attach_items`（1–200 条 `AttachItem{kp_id,parent_node_id,new_node_id,title,order_key}`）、`create_root`（默认 `false`） |
| I-4 | 执行参数（`AttachArgs`/`ReorgArgs`） | 调用方 | `plan: AttachPlan`（逐字段回传，不接受额外字段）、`snapshot_id: u64`；`ReorgArgs{tree_version, ops, snapshot_id}`，`ops` 为 1–200 条 `ReorgOp{kind ∈ {move, merge}, ...}` |
| I-5 | 规则表 | 本组件内部（只读） | 上限常量、失败码表、排序比较键、深度/规模上限（复用 `sc-core` 常量值）、`TREE_CONTRACT_VERSION` |
| I-6 | 夹具 | `fixtures/tree/rt07`（实现期新建，只读冻结） | 50 节点骨架 + 5 个待挂载知识点 + 期望树形状 |

> 本组件**不接收**原始字节、`ParseDocument`、`KpCandidate`、`SearchResult`、`ToolResult`、`KnowledgeTree` 句柄、存储句柄或模型句柄；**无**用户入口、定时任务、消息订阅；是**同步 CPU 组件**，并发与超时由调用方决定。所有 `node_id`/`kp_id`/`tree_version`/`plan_id`/`snapshot_id` 均由调用方提供。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 查询结果 | 调用方 / 测试 | `TreeOutcome::Ok(QueryResult{nodes, links, kind, truncated, stats})` 或 `Err(ToolError)` |
| O-2 | 挂接计划 | 调用方 | `AttachPlanOutcome::Ok(AttachPlan{plan_id, tree_version, steps, new_nodes, stats, truncated})`；**不改变任何树状态** |
| O-3 | 执行结果 | 调用方 | `AttachOutcome::Ok(AttachResult{nodes, links, edges, added_node_ids, added_link_count, snapshot, undo, stats, truncated})` 或 `Err(ToolError)` |
| O-4 | 重组结果 | 调用方 | `ReorgOutcome::Ok(ReorgResult{nodes, links, edges, moved_node_ids, merged_node_ids, same_state, snapshot, undo, stats})` |
| O-5 | 快照 + 撤销 | 调用方 | `TreeSnapshot{nodes, links, edges, tree_version, contract_version}`、`UndoHandle{snapshot_id}` |
| O-6 | 证据 | 验收 / 评审 | 用例计数、RT-07 断言、确定性/并发、行数与门禁输出 |

## 1.4 职责边界

**本组件负责**：①输入校验（树视图、查询参数、计划参数、执行参数、ID 唯一性、父子/深度/路径/环路一致性）；②查询（全树/子树/路径）与稳定排序；③只读挂接计划（含新节点草稿与目标父校验）；④计划到执行的版本绑定与过期检测；⑤增量挂载（新增节点 + 挂载链接，不改已有节点 ID）；⑥重组（移动/合并，重算后代 `path`/`depth`）；⑦内存快照与撤销；⑧结果映射、截断与降级。

**本组件不做**：
1. **不重写 T-15**：不抽候选、不改 `KpCandidate` 8 字段、不做类型/难度判定（`TLK-E-42`）。
2. **不重写 T-17**：不做重复/补充/冲突三分类、不合并 Kp、不改 `KpSnapshot`/`UndoHandle`/`EdgeType` 语义、不复用 `kpm.*` 失败码（`TR-Q-02/03`）。
3. **不重写 `sc-core`**：不复制/扩展 `KnowledgeNode`/`KnowledgeTree`、不改 `MAX_DEPTH`/`MAX_TREE_NODES`/`MAX_NODE_TITLE_CHARS`、不调 `KnowledgeTree::try_new` 之外的构造路径、不新增 `DomainError` 变体（`SC-E-21…30`）。
4. **不重写 T-14**：不改 `ToolResult` 9 字段、不改 `ToolOutcome`、不新增 `ToolName` 变体、不改三工具入口（`TL-E-15/17/18`）。
5. **不联网、不调模型、不调召回**：无网络客户端、无 prompt、无 embedding；**不调用** `sc-index::Index::query`（匹配归 T-17，召回归 T-16）。
6. **不写盘、不持久化**：不写文件、不写 `redb`、不写缓存/日志、**不写云表**；快照只在内存生成并由调用方决定落库（`TR-Q-03`）。
7. **不做 Kp 合并语义**：`tree_reorg` 的 `merge` 只迁移挂载链接与子树结构，不合并 Kp、不改 Kp 的别名/来源（T-17）。
8. **不做 UI**：不做拖拽、不做展开/选中（T-26）、不做确认交互（T-25）；只提供可驱动 UI 的稳定结构与 `tree_version`。
9. **不生成种子大纲**：`framework` 节点的产生归 T-19；本组件只消费调用方给出的树。

> 边界口径：凡「需理解语义、需跨文档判定、需重建整树」的行为都不属本组件；本组件只做「结构可校验 + 结果可复算 + 变更可撤销 + 旧 ID 不变」的树操作。

---

# 2. 领域术语

**知识树快照（TreeView）**
: 调用方提供的只读树投影：`tree_version`、`nodes`、`links`、`edges`；本组件不加载、不落库，不对外暴露可变句柄。

**树版本（tree_version）**
: 调用方注入的单调整数，代表该快照所处的修订；计划与执行均携带它，用于过期检测（`architecture` §8 乐观锁口径）。

**节点视图（TreeNodeView）**
: 树节点的只读投影：`node_id`、`parent_id`、`title`、`path`、`depth`、`order_key` 六字段；**不等于** `sc-core::KnowledgeNode`（后者字段私有）。

**挂载链接（KpNodeLink）**
: 知识点与节点之间的关联：`node_id` + `kp_id`；一个节点可承载多个知识点（`TR-Q-15`），同一 `(node_id, kp_id)` 只允许一条。

**挂接计划（AttachPlan）**
: `tree_plan_attach` 输出的只读草稿：`plan_id`、`tree_version`、有序 `steps`、`new_nodes`；不改变树、不建快照、不可直接视为已落库。

**计划步骤（AttachStep）**
: 一条待执行挂载：`seq`、`kp_id`、`parent_node_id`、`new_node_id`、`title`、`order_key`、`path`、`depth`；`path`/`depth` 为按父链推导的期望值。

**计划过期（plan stale）**
: 执行时 `plan.tree_version` 与 `AttachArgs.tree_version` 不一致；表示树在计划生成后已变更，必须重规划。

**增量挂载（incremental attach）**
: 只在树上新增节点与挂载链接，不修改任何既有节点的 `node_id`/`parent_id`/`path`/`order_key`/`title`。

**重组（reorg）**
: 对既有节点做 `move`（改父/排序，重算后代 `path`/`depth`）或 `merge`（把源节点的挂载链接与子树迁移到目标节点），节点 ID 不变。

**树快照（TreeSnapshot）**
: 变更前的完整只读副本：`nodes`、`links`、`edges`、`tree_version`、`contract_version`；无持久化。

**撤销句柄（UndoHandle）**
: 指向一次 `tree_attach`/`tree_reorg` 的 `snapshot_id`；撤销即把树恢复为该快照，不产生新节点或新 ID。

**如实登记（honest logging）**
: 未达门槛写作「未通过」并附实测数值；不得改夹具、改阈值、改断言或写作「基本满足」。

---

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（Agent 运行时 T-20 / 测试桩 / 未来 T-19 大纲装载）**：提供 `TreeView`、参数与全部注入 ID/版本；消费查询结果、计划与执行结果，负责落库（T-08）与 UI（T-26）。
2. **人工确认者（后续 T-25）**：对挂接计划与重组建��做确认或拒绝；本组件只提供计划、差异与撤销句柄。
3. **测试与评审者**：构造 `fixtures/tree/rt07` 与 `tr_` 用例，核对 ID 交集、`path`、增量、快照/撤销、确定性与门禁。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| `sc-core`（A7） | 仅复用 `MAX_DEPTH=32`/`MAX_TREE_NODES=10_000`/`MAX_NODE_TITLE_CHARS=200` 的**数值与语义**做校验；不改其类型与错误变体；`KnowledgeNode` 字段私有，不直接构造 |
| T-14 `sc-tools` | 仅复用 `ToolError`/`ToolErrorSource`；不改 `ToolName`/`ToolResult` |
| T-15/T-17 `sc-tools` | 只消费 `kp_id`（由调用方提供）；不读 `KpCandidate`、不调 `kp_match`/`kp_resolve` |
| `sc-index`（A8） | **不作为依赖使用**：本切片不调召回（`TR-Q-02` 关联项、`TR-E-14`） |
| `fixtures/`（只读） | `fixtures/tree/rt07`（实现期新建并冻结）；不写、不联网、不新增公开语料 |

> **不连**云服务、模型网关、数据库、扩展宿主；依赖树不得出现网络客户端、模型客户端、数据库客户端。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩 / T-19)" as UP
participant "sc-tools\ntree_query / tree_plan_attach\ntree_attach / tree_reorg (T-18)" as K
participant "sc-core\n上限常量与树语义" as C
participant "T-14\nToolError" as E
UP --> K : TreeView + QueryArgs / PlanAttachArgs / AttachArgs / ReorgArgs
K --> C : 只读上限（32 / 10,000 / 200）
K --> E : 结构/参数错误（tree.*, TR-Q-02）
K --> UP : QueryResult / AttachPlan / AttachResult / ReorgResult (+snapshot, undo)
note right of K : 零网络/零模型/零召回/零写盘/零持久化\n不生成 node_id/kp_id/tree_version/plan_id/snapshot_id
@enduml
```

图中不展示内部模块、`sc-store` 落库、`sc-index` 召回与 T-26 交互。

---

# 4. DFX 约束

> 本章 14 条（`TR-E-01…14`）；预算为起草值，不可达时按 `TR-E-02` 如实登记，不得把断言改成「只打印」。

## 4.1 性能 / 可靠性

1. **四个工具的运行预算（TR-E-01）**（普遍型）：The tree_query/tree_plan_attach/tree_attach/tree_reorg shall 在 release、4 核/8 GB 上：`tree_query` 对 10,000 节点全树 p95 ≤ 30 ms；`tree_plan_attach` 对 50 节点 + 5 步 p95 ≤ 10 ms；`tree_attach` 对 10,000 节点 + 200 步 p95 ≤ 60 ms；`tree_reorg` 对 10,000 节点 + 200 步 p95 ≤ 60 ms。
   a. 验收条件：四组单次、默认参数、预热后 → 各自 `p95_ms` 不超预算；证据：`cargo test -p sc-tools --release tr_perf_ -- --ignored --nocapture` 打印四项；落点：`TR-A-11`。
2. **超预算如实登记（TR-E-02）**（异常型）：If 实测超预算，then the 报告 shall 记录实测值、样本量、profile、是否含构造，并判「未通过」。
   a. 验收条件：报告出现「实测/target/budget/verdict」四列且 verdict 非「通过」；证据：数字可被命令原文复核；落点：`TR-A-11`。
3. **不读时钟（TR-E-03）**（普遍型）：The four tools shall 不读系统时钟，不以 `Instant::now`/`SystemTime::now` 作业务、统计、排序或过期判定来源；过期只由 `tree_version` 比较决定。
   a. 验收条件：业务路径命中 0；证据：`grep -rn "Instant::now\|SystemTime::now" crates/sc-tools/src/tree_*`；落点：`TR-A-10`。
4. **确定性（TR-E-04）**（状态型）：While 输入（`TreeView`、参数、注入 ID 与版本）完全相同，the four tools shall 产生逐字节相同结果（节点顺序、计划步骤、新增 ID 集合、快照内容、统计、错误码）。
   a. 验收条件：重复 100 次 → 单一 `Debug` 摘要（`runs=100 identical=true`）；证据：`tr_determinism_100`；不引 `sha2`、不自写哈希；落点：`TR-A-10`。
5. **失败面不 panic（TR-E-05）**（普遍型）：The four tools shall 把错误表达为 `Err(ToolError)` 或「跳过该条 + 计数」，不得 `unwrap`/`expect`/`panic!`/`unreachable!`，不得因索引越界、字符边界、整数溢出或 `as` 截断 panic（测试断言除外）。
   a. 验收条件：≥500 组变异输入（空 ID、超长标题、emoji、深度 33、环、重复 ID、篡改 path）→ `panic_count=0`；证据：`grep -rnE "unwrap\(|expect\(|panic!|unreachable!" crates/sc-tools/src/tree_*` = 0 + 变异用例；落点：`TR-A-09`。
6. **有界内存（TR-E-06）**（状态型）：While 输入在上限内，the four tools shall 峰值额外内存 ≤ 8 MiB + 输出上限；一次调用最多持有 1 份快照，不得保留历史快照链，不得 OOM/abort。
   a. 验收条件：10,000 节点 + 200 步 → `peak_extra_mib ≤ 8`、`snapshots_held ≤ 1`、`oom=false`；证据：`tr_perf_memory`（`#[ignore]`）；落点：`TR-A-11`。
7. **零外访（TR-E-07）**（普遍型）：The four tools shall 不含 `std::net`、HTTP 客户端、`TcpStream`、DNS、模型/embedding 客户端；不读环境变量与 locale。
   a. 验收条件：网络/模型关键字 0；证据：`grep -rnE "std::net|reqwest|ureq|TcpStream|lookup_host|model|embedding" crates/sc-tools/src/tree_*` + `cargo tree -p sc-tools`；落点：`TR-A-14`。
8. **零写盘、零持久化（TR-E-08）**（普遍型）：The four tools shall 在运行路径不创建/写入/删除任何文件，不用临时文件、不写缓存/日志，不调用 `sc-store`，不写云表。
   a. 验收条件：成功/失败/超限/撤销四类路径前后工作树（排除 `target/`）与 `$TMPDIR` 新增 0；证据：`grep -rnE "std::fs|File::|OpenOptions|tempfile|redb|db\." crates/sc-tools/src/tree_*` = 0 + `git status --short`；落点：`TR-A-14`。

## 4.2 安全性 / 可维护性 / 兼容性

1. **错误与标题脱敏（TR-E-09）**（普遍型）：The four tools shall 把 `ToolError.detail` 截到 ≤32 个 Unicode 字符并追加 `…`；不得输出节点标题全文（>32 字符时）、Kp 定义、来源 URL、堆栈或模型名。
   a. 验收条件：200 字符标题触发失败 → `detail` 码位 ≤33；证据：`tr_error_detail_clamped`；落点：`TR-A-09`。
2. **规则单点登记（TR-E-10）**（普遍型）：The four tools shall 把上限常量、失败码、排序比较键、默认参数集中在单一规则模块；不得散落在分支中，不得硬编码夹具名、领域名或站点名。
   a. 验收条件：规则表可被用例一次读全（`rules_item_count ≤48`）；证据：`tr_rules_table_single_source`；落点：`TR-A-03/12`。
3. **公共 API 文档（TR-E-11）**（普遍型）：The four tools shall 为每个公共类型、常量与入口写 `///`，并写明「副作用/幂等/失败是否产生部分输出/是否持有全局状态」。
   a. 验收条件：`cargo clippy -p sc-tools --all-targets -- -D warnings` 与 `cargo fmt --all -- --check` 退出 0，公共项文档覆盖 100%；落点：`TR-A-14`。
4. **契约版本（TR-E-12）**（可选型）：Where 计划字段、结果字段、失败码或参数新增，the sc-tools shall 以 `TREE_CONTRACT_VERSION`（初始 `1`）标识；新增字段必须可选且有默认值；删除/改义须升主版本并登记。
   a. 验收条件：新增可选字段 → 旧调用方可编译，常量不变；证据：`grep -rn "TREE_CONTRACT_VERSION" crates/sc-tools/src`；落点：`TR-A-12`。
5. **并发一致（TR-E-13）**（状态型）：While 8 个线程对同一输入并发调用，the four tools shall 返回与串行逐字节相同的结果与统计，不产生数据竞争、不 panic、不持有全局可变状态（无 `static mut`/可变 `OnceLock`）；写冲突由调用方以 `tree_version` 协调，本组件只报 `tree.plan_stale`。
   a. 验收条件：8 线程 × 20 次 → 与串行摘要一致（`concurrency_identical=true`、`panic_count=0`）；证据：`tr_concurrency_8`；落点：`TR-A-10`。
6. **不调模型、不做召回、不做向量（TR-E-14）**（普遍型）：The four tools shall 只使用调用方提供的树与封闭规则；不调用 `sc-index::Index::query`、不建索引、不调模型/embedding、不做余弦相似度。
   a. 验收条件：`gateway`/`chat`/`prompt`/`jieba`/`Index::query`/`cosine` 命中 0；证据：`grep -rnE "gateway|chat|prompt|jieba|Index::query|cosine" crates/sc-tools/src/tree_*` = 0；落点：`TR-A-04/14`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。`TR-Q-01…16` 未裁决，正文按「推荐 A」执行；裁决后回写附录 B。

## 5.1 输入契约与参数校验

1. **输入为只读投影（TR-E-15）**（普遍型）：The four tools shall 只接受 `&TreeView`、`&[TreeNodeView]`、`&[KpNodeLink]`、`&[EdgeRef]`、参数与计划等只读引用；不得接 `KnowledgeTree` 句柄、`ToolResult`、`SearchResult`、`ParseDocument`、原始字节、存储句柄或模型句柄。
   a. 验收条件：入口形参只含上述引用与参数 → 出现 `&KnowledgeTree`/`ToolResult`/`&ParseDocument` 即失败；证据：`grep -n "pub fn tree_" -A 4`；落点：`TR-A-02`。
2. **不重写 sc-core 树类型与上限（TR-E-16）**（普遍型）：The four tools shall 不复制/扩展 `KnowledgeNode`/`KnowledgeTree`、不新增 `DomainError` 变体、不改 `MAX_DEPTH=32`/`MAX_TREE_NODES=10_000`/`MAX_NODE_TITLE_CHARS=200`；对既有值的校验只做**数值比较**。
   a. 验收条件：`crates/sc-core/src/tree.rs` 零 diff；本组件常量与 `sc-core` 值相等（32/10_000/200）；证据：`git diff --stat crates/sc-core` 空 + `tr_limits_align_core`；落点：`TR-A-02/12`。
3. **选项封闭与越界拒绝（TR-E-17）**（异常型）：If 参数含未登记字段、类型错误或越界（`kind` 非三值、`max_depth ∉ 1..=32`、`max_nodes ∉ 1..=2,000`、`attach_items` 为空或 >200、`ops` 为空或 >200、`create_root` 非布尔、缺失 `tree_version`/`plan_id`/`snapshot_id`），then the respective tool shall 返回参数错误并给出字段名，不进入查询/计划/执行。
   a. 验收条件：≥10 组越界/未知/类型错误 → 全部命中 `tree.invalid_option`，输出计数为 0；证据：`tr_query_scope_limits`、`tr_plan_steps_fields_closed`，`field` ≤32 字符；落点：`TR-A-02`。
4. **空树合法（TR-E-18）**（事件型）：When `TreeView.nodes` 为空，the tree_query shall 返回 `Ok`（`nodes=[]`、`truncated=false`）；the tree_plan_attach/tree_attach shall 仅在 `create_root=true` 时允许把 `parent_node_id=None` 的条目作为根节点草稿，否则返回 `tree.parent_missing`。
   a. 验收条件：空树 query → `Ok` 且 `nodes_out=0`；空树 attach 无 `create_root` → `Err(parent_missing)`；带 `create_root` → 计划含 1 条根草稿（`depth=1`）；证据：`tr_empty_tree_query_ok`；落点：`TR-A-02/05`。
5. **重复 node_id 拒绝（TR-E-19）**（异常型）：If `nodes` 中出现重复 `node_id`，then the four tools shall 返回 `Err(code=tree.duplicate_node_id, source=Tool, field="node_id")`，不进入查询或执行，不做「取第一条」兼容。
   a. 验收条件：同一 `node_id` 出现 2 次 → `Err(duplicate_node_id)`，`nodes_out=0`；证据：`tr_duplicate_node_id_reject`；落点：`TR-A-02/09`。
6. **父引用非法拒绝（TR-E-20）**（异常型）：If 存在 `parent_id` 指向不存在的节点、`parent_id == node_id`、根节点（`parent_id=None`）带 `depth>1`/非空 `path`、或 `path` 与父链不一致（长度 ≠ `depth`、首元素非根、末元素非自身、相邻非父子），then the four tools shall 返回对应错误（`tree.parent_missing`/`tree.self_parent`/`tree.path_mismatch`），不返回部分结果。
   a. 验收条件：父缺失、自引用、根带 path、path 篡改 4 组 → 4/4 命中对应码；证据：`tr_plan_depth_and_parent_reject`；落点：`TR-A-02/09`。
7. **字段非法拒绝（TR-E-21）**（异常型）：If 节点/链接字段非法（`title` 去空白后为空或 >200 字符、`depth ∉ 1..=32`、`order_key` 缺失、`kp_id` 为空或 >128 字符、`node_id` 为空或 >128 字符、同一 `(node_id,kp_id)` 出现 2 次），then the respective tool shall 返回 `Err(tree.invalid_value, field, limit)`，不得静默夹取、不得跳过整棵树。
   a. 验收条件：4,000 字符标题、`depth=0`、`depth=33`、空 `kp_id`、重复链接 5 组 → 5/5 `Err`；证据：`tr_invalid_fields_reject`；落点：`TR-A-02/09`。
8. **错误结构复用 T-14（TR-E-22）**（普遍型）：The four tools shall 复用 `ToolError`/`ToolErrorSource`，不定义第二套错误结构、不改 `ToolErrorSource` 变体、不新增 `ToolName` 变体（`tree_*` 四个工具名只在 T-20 注册）。
   a. 验收条件：失败类型 `=ToolError`；`enum TreeError` 计数 0；`ToolName` 变体数仍为 3；证据：`tr_contract_fields_closed` + `grep -c "enum ToolName" -A 5`；落点：`TR-A-12`。

```plantuml
@startuml
participant "调用方" as UP
participant "tree_* 校验" as V
participant "规则表" as R
UP -> V : TreeView + args
V -> R : 上限 / 失败码 / 排序键
alt nodes 空
  V --> UP : query: Ok(空)；plan/attach: 视 create_root 决定
else 存在重复 ID / 父非法 / 字段非法 / 参数越界
  V --> UP : Err(ToolError: tree.*)，无部分输出
else 合法
  V --> UP : 进入查询 / 计划 / 执行
end
note right of V : 无时钟/缓存/全局状态/IO/模型/召回
@enduml
```

**异常场景**：①`max_nodes=0` → `Err(invalid_option)`，不返回空切片冒充成功；②节点数 10,001 → `Err(tree.limit_exceeded, field="nodes", limit=10000)`；③`edges` 中出现自环 → `Err(tree.cycle_detected)`，不静默丢弃该边。

## 5.2 `tree_query`（读树 / 子树 / 路径）

1. **查询模式封闭（TR-E-23）**（普遍型）：The tree_query shall 只接受 `kind ∈ {full, subtree, path}` 三值；`full` 返回全树，`subtree`/`path` 必须提供 `node_id`；**不得**新增 `ancestors`/`search`/`filter` 等第四种模式。
   a. 验收条件：全用例 `kind` 集合 ⊆ 三值（`unknown_kind=0`）；`node_id` 缺失且 `kind≠full` → `Err(invalid_option)`；证据：`tr_query_full_tree`、`tr_query_subtree`、`tr_query_path`；落点：`TR-A-03`。
2. **子树语义（TR-E-24）**（普遍型）：The tree_query shall 把 `subtree` 定义为「以 `node_id` 为根、沿 `parent_id` 可达的全部后代（含根自身）」，以 DFS 按 `(order_key, node_id)` 升序展开；不得混入兄弟节点或其它根的分支。
   a. 验收条件：三层夹具 → 子树节点集合恰等于手工集合（`set_eq=true`），兄弟节点 0 条；证据：`tr_query_subtree`；落点：`TR-A-03`。
3. **路径语义（TR-E-25）**（普遍型）：The tree_query shall 把 `path` 定义为「根 → 目标节点（含两端）的 `node_id` 序列」，逐元素等于逐级父链，长度 = `depth`；`kind=path` 只返回这 1 条序列，不返回整棵子树。
   a. 验收条件：深度 4 节点 → `path.len()=4`、首元素 `parent_id=None`、末元素为目标；证据：`tr_query_path`；落点：`TR-A-03`。
4. **查询只读（TR-E-26）**（普遍型）：The tree_query shall 不修改入参、不产生新节点/链接/边、不生成快照与撤销句柄、不写盘；同一调用不改变调用方持有的任何数据。
   a. 验收条件：调用前后 `TreeView` 的 `Debug` 摘要一致（`input_mutated=false`）、`snapshot_out=0`；证据：`tr_query_full_tree`；落点：`TR-A-03/12`。
5. **稳定排序（TR-E-27）**（普遍型）：The tree_query shall 按全序输出：`nodes` 先按 `depth` 升序、同深度按 `(order_key, node_id)` 升序；`links` 按 `(node_id, kp_id)` 升序；`edges` 按 `(from_node, to_node, edge_type)` 升序；不得按哈希迭代顺序或插入顺序。
   a. 验收条件：逆序输入 3 组 → 逐条相等；证据：`tr_query_full_tree`、`tr_determinism_100`；落点：`TR-A-03/10`。
6. **查询节点不存在（TR-E-28）**（异常型）：If `kind ∈ {subtree, path}` 的 `node_id` 不在 `nodes` 中，then the tree_query shall 返回 `Err(code=tree.node_missing, field="node_id")`，不返回空结果冒充成功。
   a. 验收条件：不存在 ID、`node_id` 为空串 2 组 → 2/2 `Err(node_missing)`；证据：`tr_query_node_missing`；落点：`TR-A-03/09`。
7. **查询范围上限（TR-E-29）**（异常型）：If `max_depth > 32`、`max_nodes > 2,000` 或请求节点所在层级使返回节点数超过 `max_nodes`，then the tree_query shall 前者返回 `tree.invalid_option`、后者按 `max_nodes` 截断并置 `truncated=true`（按稳定全序取前 N）；不得无界展开。
   a. 验收条件：`max_depth=33` → `Err`；3,000 节点子树 + `max_nodes=200` → `nodes_out=200`、`truncated=true`；证据：`tr_query_scope_limits`；落点：`TR-A-03/09`。

**异常场景**：①`kind=full` 时仍传 `node_id` → 忽略但置 `truncated=false`，不报错（宽松口径，登记 `TR-Q-11`）；②`path` 请求根节点 → 返回长度 1 的序列；③子树跨越 32 层上限（脏数据）→ `Err(tree.depth_exceeded)`，不截断冒充完整。

## 5.3 `tree_plan_attach`（只读挂接计划）

1. **计划只读（TR-E-30）**（普遍型）：The tree_plan_attach shall 只读取树与参数，返回计划草稿；不新增/移动/删除节点、不改挂载链接、不生成快照、不写盘、不调存储；调用前后树状态逐字节不变。
   a. 验收条件：计划调用前后 `TreeView` 摘要一致（`tree_unchanged=true`）、`snapshot_out=0`；证据：`tr_plan_readonly_tree_unchanged`；落点：`TR-A-04`。
2. **计划步骤字段封闭（TR-E-31）**（普遍型）：The tree_plan_attach shall 使每条 `AttachStep` 恰含 `seq`、`kp_id`、`parent_node_id`（`Option`，仅根草稿为 `None`）、`new_node_id`、`title`、`order_key`、`path`、`depth` 8 字段；`seq` 0 基连续；`path`/`depth` 为推导值；不得含 Kp 定义、来源、模型字段。
   a. 验收条件：字段计数 8（`extra_field=0`）、`seq` 连续无空洞；证据：`tr_plan_steps_fields_closed`；落点：`TR-A-04/12`。
3. **目标父与深度校验（TR-E-32）**（普遍型）：The tree_plan_attach shall 要求每个 `parent_node_id` 存在于 `nodes`（或为 `None` 且 `create_root=true`）、`parent_node_id != new_node_id`、推导 `depth = parent.depth + 1 ≤ 32`；违反分别返回 `tree.parent_missing`/`tree.self_parent`/`tree.depth_exceeded`，且不给任何步骤。
   a. 验收条件：父不存在、父=自身、父深度 32 3 组 → 3/3 `Err` 且 `steps_out=0`；证据：`tr_plan_depth_and_parent_reject`；落点：`TR-A-04/09`。
4. **新节点 ID 由调用方提供（TR-E-33）**（普遍型）：The tree_plan_attach shall 使用调用方给出的 `new_node_id`，要求非空、1–128 字符、与全树既有 `node_id` 不重复、且在本次计划内互不重复；**不得**生成 ULID/哈希/序号派生 ID。
   a. 验收条件：重复 `new_node_id`、与既有 ID 冲突 2 组 → `Err(tree.duplicate_node_id)`；`Ulid`/`NodeId::new`/`content_hash` 命中 0；证据：`tr_plan_steps_fields_closed`、`tr_no_id_hash_persist`；落点：`TR-A-04/12`。
5. **重复挂接检测（TR-E-34）**（异常型）：If 某 `kp_id` 已通过 `links` 挂在该 `parent_node_id` 下，或计划内出现同一 `(parent_node_id, kp_id)` 两次，then the tree_plan_attach shall 返回 `Err(code=tree.duplicate_link, field="kp_id")`，不生成「同一父下重复挂同一知识点」的步骤。
   a. 验收条件：既有链接重复、计划内重复 2 组 → 2/2 `Err(duplicate_link)`；不同父下同一 `kp_id` → `Ok`（允许）；证据：`tr_plan_duplicate_link_reject`；落点：`TR-A-04/09`。
6. **计划绑定树版本与规模（TR-E-35）**（普遍型）：The tree_plan_attach shall 把入参 `tree_version` 原样写入计划，并要求 `steps.len() ≤ 200`、`nodes.len()+steps.len() ≤ 10,000`、计划内新增后的全树最大深度 ≤ 32；超限返回 `tree.limit_exceeded`，不截断计划。
   a. 验收条件：201 步、9,900 节点 + 200 步 2 组 → 2/2 `Err(limit_exceeded)`；计划 `tree_version` 回显一致；证据：`tr_plan_bound_to_tree_version`；落点：`TR-A-04/09`。
7. **计划确定性与不落库（TR-E-36）**（普遍型）：The tree_plan_attach shall 按 `attach_items` 的入参顺序生成 `seq`，输出 `new_nodes` 按 `(depth, order_key, new_node_id)` 升序；同输入 100 次逐字节相同；`plan_id` 由调用方注入，不回写树、不写 `decision_log`。
   a. 验收条件：100 次单一摘要（`identical=true`）、`plan_id` 回显一致、`fs`/`redb` 命中 0；证据：`tr_plan_deterministic_100`；落点：`TR-A-04/10`。

```plantuml
@startuml
actor "调用方" as UP
participant "tree_plan_attach" as P
participant "TreeView（只读）" as T
UP -> P : tree_version + plan_id + attach_items
P -> T : 读取 nodes / links / 父链与深度
alt 父缺失 / 自引用 / 深度超限 / 重复链接 / ID 冲突 / 规模超限
  P --> UP : Err(ToolError: tree.*)，steps_out=0
else 合法
  P --> UP : Ok(AttachPlan{plan_id,tree_version,steps,new_nodes})
end
note right of P : 不新增节点、不建快照、不写盘\nplan.tree_version = 入参 tree_version
@enduml
```

**异常场景**：①`attach_items` 指向同一父节点且标题归一化后重名（与既有兄弟冲突）→ `Err(tree.duplicate_sibling_title)`（复用 `sc-core` 语义），不自动改名；②计划中的 `path` 与推导值不一致（调用方手填）→ `Err(tree.path_mismatch)`；③`create_root=true` 但树非空 → `Err(tree.invalid_option)`，不允许在非空树上新增第二个根（登记 `TR-Q-14`）。

## 5.4 `tree_attach`（执行挂接）

1. **只执行计划（TR-E-37）**（普遍型）：The tree_attach shall 只接受 `AttachPlan` 与 `tree_version`/`snapshot_id`，逐字段执行计划；不得接受计划外的新增/移动/删除参数，不得自行补步骤或改目标父。
   a. 验收条件：入口形参只含 `&AttachPlan` + `AttachArgs`；执行后新增节点集合恰等于 `plan.new_nodes`（`set_eq=true`）；证据：`tr_attach_rt07_five_kps`；落点：`TR-A-05`。
2. **计划过期拒绝（TR-E-38）**（异常型）：If `plan.tree_version != AttachArgs.tree_version`，then the tree_attach shall 返回 `Err(code=tree.plan_stale, source=Tool, field="tree_version")`，不执行任何一步、不生成快照。
   a. 验收条件：版本 +1、版本 -1 2 组 → 2/2 `Err(plan_stale)`、`nodes_delta=0`；证据：`tr_attach_plan_stale_reject`；落点：`TR-A-06/09`。
3. **计划完整性校验（TR-E-39）**（异常型）：If 计划被篡改（`seq` 不连续、步数与 `new_nodes` 不一致、`new_node_id` 已存在于当前树、`path`/`depth` 与当前父链推导不符），then the tree_attach shall 返回 `Err(tree.plan_invalid 或 tree.path_mismatch / tree.duplicate_node_id)`，不执行部分步骤。
   a. 验收条件：seq 跳号、步数不符、ID 已占用、path 篡改 4 组 → 4/4 `Err`、`nodes_delta=0`；证据：`tr_attach_plan_tampered_reject`；落点：`TR-A-06/09`。
4. **既有节点不变（TR-E-40）**（普遍型）：The tree_attach shall 使执行后所有既有 `node_id` 的 `node_id`/`parent_id`/`title`/`path`/`depth`/`order_key` 逐字段等于执行前值；只允许新增节点与新增链接。
   a. 验收条件：RT-07 夹具 → 既有 50 个 ID 的字段摘要 `unchanged=50/50`、增量仅 5 节点；证据：`tr_attach_keeps_existing_ids`；落点：`TR-A-05`。
5. **新节点 path/depth 推导（TR-E-41）**（普遍型）：The tree_attach shall 令每个新节点的 `path = parent.path + [new_node_id]`、`depth = parent.depth + 1`（根草稿 `path=[new_node_id]`、`depth=1`），且与计划中登记的 `path`/`depth` 逐元素相等；不得出现空 `path` 或长度 ≠ `depth`。
   a. 验收条件：RT-07 → 5/5 新节点 `path.len()==depth`、首元素为所在根、末元素为自身；证据：`tr_attach_new_nodes_have_path`；落点：`TR-A-05`。
6. **增量有界（TR-E-42）**（普遍型）：The tree_attach shall 使节点增量与新增链接数均 ≤ `steps.len()`，同一 `(node_id,kp_id)` 只写入 1 条，不重复写；执行后全树节点数 ≤ 10,000、`node_id` 唯一、无环、深度 ≤ 32、同级归一标题唯一。
   a. 验收条件：RT-07 → `nodes_delta=5`、`links_delta=5`、全树 `nodes=55`、`cycle=0`、`duplicate_id=0`；证据：`tr_attach_delta_bounded`；落点：`TR-A-05`。
7. **先快照后改、失败无部分结果（TR-E-43）**（状态型）：While 一次 `tree_attach` 执行，the tree_attach shall 先完成 `TreeSnapshot` 再应用步骤；任一步失败则返回 `Err` 且不返回半成品 `nodes`/`links`/`snapshot`/`undo`；同一输入先失败后成功不得污染状态。
   a. 验收条件：注入第 3 步失败 → `Err`、`partial_nodes=0`、`snapshot_out=0`；证据：`tr_attach_snapshot_before_change`；落点：`TR-A-07/09`。
8. **快照内容（TR-E-44）**（普遍型）：The tree_attach/tree_reorg shall 使 `TreeSnapshot` 恰含 `nodes`、`links`、`edges`、`tree_version`、`contract_version`、`snapshot_id` 6 字段：前五项为**变更前**值、`snapshot_id` 为调用方注入值；不得含计划、Kp 定义、模型字段。
   a. 验收条件：字段计数 6（`extra_field=0`）、快照 `nodes` 等于执行前树、`snapshot_id` 回显一致；证据：`tr_attach_snapshot_before_change`；落点：`TR-A-07/12`。
9. **撤销等值还原（TR-E-45）**（普遍型）：The tree_attach/tree_reorg shall 在成功结果中返回 `UndoHandle{snapshot_id}`；撤销入口接受该句柄并返回 `UndoResult{nodes, links, edges, tree_version}`，其内容**逐字节等于**快照（不含计划字段）。
   a. 验收条件：撤销后 `nodes/links/edges/tree_version` 与快照相等（`restore_eq=true`）；证据：`tr_attach_undo_restore`；落点：`TR-A-07`。
10. **二次撤销明确失败（TR-E-46）**（异常型）：If 同一 `UndoHandle` 被第二次提交，then the tree tool shall 返回 `Err(code=tree.undo_exhausted, source=Tool)`，且**不改变**任何数据；不得静默返回成功。
    a. 验收条件：连续两次撤销 → 第 1 次 `Ok`、第 2 次 `Err(undo_exhausted)`，第二次前后摘要一致（`state_unchanged=true`）；证据：`tr_attach_undo_twice_exhausted`；落点：`TR-A-07/09`。
11. **撤销只生效一次（TR-E-47）**（状态型）：While 撤销被重复触发（含跨线程并发），the tree tool shall 只允许 1 次生效，其余返回 `undo_exhausted`；不得因并发产生两次回滚或半回滚。
    a. 验收条件：2 线程同时撤销同一句柄 → 恰 1 个 `Ok`、1 个 `Err`，结果状态等于快照（`double_rollback=0`）；证据：`tr_concurrency_8`；落点：`TR-A-07/10`。

```plantuml
@startuml
actor "调用方" as UP
participant "tree_attach" as A
participant "TreeView" as T
UP -> A : AttachPlan + tree_version + snapshot_id
A -> T : 校验版本一致 + 计划完整性
alt 版本不一致
  A --> UP : Err(tree.plan_stale)，无快照
else 计划被篡改
  A --> UP : Err(tree.plan_invalid)，无部分结果
else 合法
  A -> A : 先建 TreeSnapshot（nodes/links/edges）
  A -> A : 新增节点 + 挂载链接（不改既有节点）
  A --> UP : Ok(AttachResult{nodes,links,added_ids,snapshot,undo})
end
UP -> A : undo(UndoHandle)
alt 首次
  A --> UP : Ok(UndoResult = 快照)
else 二次/并发
  A --> UP : Err(tree.undo_exhausted)（状态不变）
end
@enduml
```

**异常场景**：①计划中 5 步但第 3 步目标父已在树上另有同名子节点 → `Err(tree.duplicate_sibling_title)`，整单失败；②`snapshot_id` 与上次相同 → 不视为错误，仍各自独立快照（不与历史链关联）；③执行后同步校验发现深度 33（计划被绕过）→ `Err(tree.depth_exceeded)`，不落半棵树。

## 5.5 `tree_reorg`（移动 / 合并）

1. **动作封闭（TR-E-48）**（普遍型）：The tree_reorg shall 只接受 `kind ∈ {move, merge}` 两值；**不定义** `split`/`rename`/`delete`；`split` 未裁决前不得实现（`TR-Q-04`、§6.7）。
   a. 验收条件：全用例 `kind` 集合 ⊆ 两值（`unknown_op=0`）；`split` 输入 → `Err(tree.invalid_option, field="kind")`；证据：`tr_reorg_move_recomputes_path`；落点：`TR-A-08`。
2. **移动语义（TR-E-49）**（普遍型）：The tree_reorg shall 在 `move` 时把目标节点改挂到 `new_parent_id`（或为根）、更新 `order_key`，并**重算该节点与全部后代的 `path`/`depth`**；`node_id` 不变、`title` 不变、挂载链接不变。
   a. 验收条件：移动带 2 层子树的节点 → 迁移后 3 个节点 `node_id` 集合不变、`path` 全部更新、`depth` 分别 -1；证据：`tr_reorg_move_recomputes_path`；落点：`TR-A-08`。
3. **合并语义（TR-E-50）**（普遍型）：The tree_reorg shall 在 `merge` 时把源节点的挂载链接并入目标节点（去重 `(node_id,kp_id)`）、把源节点的子节点改挂到目标节点下，源节点本身保留（`node_id` 不变）且清空挂载；不合并 Kp、不改 Kp 字段、不删除节点。
   a. 验收条件：源 2 链接 + 目标 1 链接 → 目标链接去重后 3 条、源链接 0 条、`nodes_delta=0`；证据：`tr_reorg_merge_links`；落点：`TR-A-08`。
4. **禁止移入自身或后代（TR-E-51）**（异常型）：If `move` 的 `new_parent_id` 等于自身或位于自身子树内，then the tree_reorg shall 返回 `Err(code=tree.cycle_detected, field="new_parent_id")`，不执行任何操作。
   a. 验收条件：移动到自身、移动到孙节点、A↔B 互移 3 组 → 3/3 `Err(cycle_detected)`、树结构摘要不变；证据：`tr_reorg_move_into_descendant_reject`；落点：`TR-A-08/09`。
5. **深度超限拒绝（TR-E-52）**（异常型）：If 移动后任一受影响节点 `depth > 32`，then the tree_reorg shall 返回 `Err(tree.depth_exceeded, field="depth", limit=32)`，不部分应用（整批回退）。
   a. 验收条件：32 层子树移入 1 层节点下 → `Err(depth_exceeded)`、`nodes_delta=0`、`path_changed=0`；证据：`tr_reorg_depth_exceeded_reject`；落点：`TR-A-08/09`。
6. **幂等 no-op（TR-E-53）**（状态型）：While 同一组 `ops` 在已是目标状态的重组结果上再次执行，the tree_reorg shall 返回 `Ok` 且 `same_state=true`、`nodes_delta=0`、`path_changed=0`，并**不新建快照**（`snapshot_out=0`）；不得产生等价但不同的结构。
   a. 验收条件：同 `ops` 连续两次 → 第 1 次 `same_state=false`、第 2 次 `same_state=true` 且无快照；证据：`tr_reorg_idempotent_noop`；落点：`TR-A-08`。
7. **重组受版本约束并可撤销（TR-E-54）**（普遍型）：The tree_reorg shall 与 `tree_attach` 同口径：`ReorgArgs.tree_version` 与输入树版本不一致 → `tree.plan_stale`；成功时先快照后改、返回 `undo`、支持单次撤销（二次 `tree.undo_exhausted`）。
   a. 验收条件：stale 1 例 + 撤销还原等值 1 例 + 二次撤销 `Err` 1 例；证据：`tr_reorg_move_recomputes_path`；落点：`TR-A-07/08`。

**异常场景**：①`merge` 的源与目标相同 → `Err(tree.invalid_option, field="target_node_id")`；②`move` 的目标父 `order_key` 相同 → 允许，按 `node_id` 升序作为次级键，不报错；③`merge` 后源节点无子且无链接 → 仍保留源节点（不自动删除，删除未定义）。

## 5.6 输出契约、截断与降级

1. **输出字段封闭（TR-E-55）**（普遍型）：The four tools shall 使 `TreeNodeView` 恰含 6 字段、`KpNodeLink` 恰含 2 字段、`QueryResult` 恰含 `nodes`/`links`/`kind`/`truncated`/`stats` 5 字段、`AttachResult` 恰含 `nodes`/`links`/`edges`/`added_node_ids`/`added_link_count`/`snapshot`/`undo`/`stats`/`truncated` 9 字段；不得含定义、来源 URL、模型字段。
   a. 验收条件：各类型字段计数与上表一致（`extra_field=0`）；证据：`tr_contract_fields_closed`；落点：`TR-A-12`。
2. **确定性全序（TR-E-56）**（普遍型）：The four tools shall 按固定全序输出：`nodes` 按 `(depth, order_key, node_id)`、`links` 按 `(node_id, kp_id)`、`added_node_ids` 按 `node_id` 字节序、计划 `steps` 按 `seq`；不得按哈希顺序或未登记权重。
   a. 验收条件：排序用例 3 组（同分不同 ID、逆序输入、重复执行）逐条相等；证据：`tr_determinism_100`；落点：`TR-A-10`。
3. **结果与错误互斥（TR-E-57）**（普遍型）：The four tools shall 以 `Ok(..) | Err(ToolError)` 表达结果；`Err` 不携带节点、链接、计划、快照或统计。
   a. 验收条件：全部失败用例 `partial_on_fail=0`、`mixed_state=0`；证据：`tr_contract_fields_closed`；落点：`TR-A-09/12`。
4. **截断与标记（TR-E-58）**（异常型）：If 查询结果超过 `max_nodes`、标题超过 200 字符或 `detail` 超过 32 字符，then the respective tool shall 按登记口径截断并置结果级 `truncated=true`（`detail` 只截断不置位）；不得截断后冒充完整、不得静默丢弃节点。
   a. 验收条件：3 组（3,000 节点子树、201 字符标题、4,000 字符 detail）逐条命中；证据：`tr_degrade_limits_truncate`；落点：`TR-A-09`。
5. **数量上限（TR-E-59）**（异常型）：If `nodes > 10,000`、`links > 20,000`、`edges > 20,000`、步骤/操作 > 200 或 `path` 长度 > 32，then the four tools shall 返回 `Err(tree.limit_exceeded, field, limit)`，不进入业务逻辑、不做部分处理。
   a. 验收条件：10,001 节点、20,001 链接、201 步 3 组 → 3/3 `Err(limit_exceeded)`；证据：`tr_degrade_limits_truncate`；落点：`TR-A-09`。
6. **输入不被修改（TR-E-60）**（普遍型）：The four tools shall 不修改调用方传入的 `TreeView`/切片/参数/计划（不排序入参、不就地改写 `path`、不追加链接）。
   a. 验收条件：调用前后入参 `Debug` 摘要一致（`input_mutated=false`）；证据：`tr_inputs_immutable`；落点：`TR-A-12`。
7. **不构造实体、ID 与持久化副作用（TR-E-61）**（普遍型）：The four tools shall 不构造 `sc-core::KnowledgeNode`/`KnowledgeTree`/`Kp`/`Source`、不调 `KnowledgeTree::try_new`（除校验语义外）、不生成 `NodeId`/`KpId`/ULID/`content_hash`、不写盘、不调 `sc-store`/`sc-index`。
   a. 验收条件：`NodeId::new`/`Ulid`/`content_hash`/`redb`/`db.`/`Index::query` 命中 0；证据：`tr_no_id_hash_persist`；落点：`TR-A-12/14`。

**异常场景**：①`Err` 时调用方仍持有原树 → 不产生「残留半快照」；②`added_link_count` 与 `links` 实际增量不一致 → 判契约错误；③撤销失败（句柄已耗尽）→ 快照不二次返回，调用方须重新生成计划。

## 5.7 工程边界与门禁

1. **用例前缀与隔离（TR-E-62）**（普遍型）：The T-18 测试 shall 用独立前缀 `tr_`，不改 `tl_`/`tlk_`/`kpm_`/`idx_`/`sc3_`/`sc4_`/`si_`/`im_` 用例，不改 T-14 的 33 例、T-15 的 29 例、T-17 的 30 例。
   a. 验收条件：`--list | grep -c '^tr_' ≥24`，`tl_` 仍 33、`tlk_` 仍 29、`kpm_` 仍 30；证据：计数命令 + `git diff --stat crates/sc-tools/tests`；落点：`TR-A-13`。
2. **不新增依赖（TR-E-63）**（普遍型）：The sc-tools shall 不新增外部依赖、不新增内部依赖边（保持 5 条：`sc-core`/`sc-parser`/`sc-index`/`sc-store`/`sc-gateway`）；本次**不实际调用** `sc-index`/`sc-store`/`sc-gateway`。
   a. 验收条件：`cargo tree -p sc-tools --edges normal --depth 1` 内部 5 条、外部 0；`verify_deps` 差集为空；证据：`python3 -B scripts/verify_deps.py`；落点：`TR-A-14`。
3. **门禁零改动（TR-E-64）**（普遍型）：The T-18 shall 不改 `scripts/check_repo_hygiene.py`、不改 `scripts/scverify/contracts.py`：`sc-tools` 已在骨架期集合外（`checked=6`），新增 `tree_` 模块不触发入口体积约束。
   a. 验收条件：两脚本零 diff，输出 `passed=8 failed=0 checked=6 violations=0`；证据：`git diff --stat scripts/` 空 + 复跑；落点：`TR-A-14`。
4. **夹具只读冻结（TR-E-65）**（普遍型）：The T-18 测试 shall 只读 `fixtures/tree/rt07`；夹具为实现期一次性人工构造并冻结的只读物，测试不得写夹具、不得由被测实现生成期望树、不得联网新增语料。
   a. 验收条件：测试前后 `fixtures/` 无新增/修改（`fixtures_delta=0`），测试内无 `fs::write`/`File::create`；证据：`git status --short fixtures/` + `grep`；落点：`TR-A-13/14`。
5. **预算（TR-E-66）**（普遍型）：The T-18 shall 使**本任务新增** `src ≤500` 行、`tests ≤420` 行、`tr_` 用例 ≥24；行数不含 T-14/T-15/T-17 既有代码；超预算必须判 `TR-A-13` 未通过并如实登记（吸取 T-15 `src 621>450`、`tests 489>400` 与 T-17 `tests 563>420`）。
   a. 验收条件：`wc -l` 新增文件合计 `src ≤500`、`tests ≤420`；用例计数 ≥24；证据：`git diff --stat` 与 `wc -l` 原文；落点：`TR-A-13`。
6. **RT-07 断言口径（TR-E-67）**（普遍型）：The T-18 验收 shall 以四项断言自证 RT-07：①既有节点 `id` 集合交集 = 执行前集合（50/50）；②5 个新节点均有非空 `path` 且 `len==depth`；③总节点数增量 ≤ 5；④执行后全树无环/无重复 ID/深度 ≤32；并追加计划只读、执行后快照、撤销还原、确定性 100、并发 8 五项。
   a. 验收条件：四项 + 五项逐项有命令与数字；证据：`cargo test -p sc-tools tr_attach_rt07_ tr_attach_keeps_existing_ids tr_attach_new_nodes_have_path tr_attach_delta_bounded tr_plan_readonly_ tr_attach_snapshot_ tr_attach_undo_ tr_determinism_100 tr_concurrency_8`；落点：`TR-A-05/07/10`。

**异常场景**：①为过 RT-07 改夹具或改深度上限 → `git diff fixtures/` 非空或 `tr_limits_align_core` 失败即判未通过；②`tree_*.rs` 合计 >500 行 → 判 `TR-A-13` 未通过；③把挂载实现成「整树重建」→ `tr_attach_keeps_existing_ids` 失败（ID 交集 ≠ 50）。

---

# 6. 数据约束

> 只定义逻辑约束（语义、取值、格式、必填/唯一、字段关系），不定义内存布局与表结构。

## 6.1 树快照（TreeView）

1. **tree_version**：必填；调用方注入的整数（≥0）；计划与执行必须一致；不由本组件生成或推导。
2. **nodes**：必填；0–10,000 条；`node_id` 唯一；`nodes` 为空视为空树（`TR-E-18`）。
3. **links**：必填；0–20,000 条；`(node_id, kp_id)` 唯一；`node_id` 必须存在于 `nodes`。
4. **edges**：可选；0–20,000 条；每项 `{from_node, to_node, edge_type}`；`edge_type ∈ {prerequisite, related}`（`prerequisite` 由调用方给出，本组件不推演，`TR-Q-02`）；两端节点必须存在。
5. **关联约束**：`nodes` 必须满足 §6.2 全部结构约束；不满足即 `Err`，不做「尽量修好」。

## 6.2 节点视图（TreeNodeView）

1. **node_id**：必填；1–128 字符、非空、全树唯一；不得由本组件生成。
2. **parent_id**：根节点必须为 `None`；非根必须指向同一树内已存在的 `node_id`；不得等于自身。
3. **title**：必填；去首尾空白后 1–200 字符；同一父节点下归一化（trim + 大小写折叠）后唯一。
4. **path**：必填；元素为 `node_id`；长度 = `depth`；首元素为根、末元素等于自身；相邻元素必须为父子。
5. **depth**：必填；整数 `1..=32`；根为 1；子 = 父 + 1。
6. **order_key**：必填；有符号整数；同父下允许重复，重复时以 `node_id` 升序为次级排序键。
7. **禁止字段**：定义全文、来源 URL、模型名、`content_hash`、时间戳（树投影不含，亦不得推导）。

## 6.3 挂载链接（KpNodeLink）

1. **node_id**：必填；必须存在于 `nodes`；1–128 字符。
2. **kp_id**：必填；1–128 字符、非空；同一 `node_id` 下唯一（一节点可挂多个不同 Kp，`TR-Q-15`）。
3. **关联约束**：`links` 总数 ≤20,000；新增链接只允许指向本次新增节点或既有节点（`merge` 场景）。

## 6.4 挂接计划（AttachPlan）

1. **plan_id**：必填；调用方注入的 `u64`；回显于结果，不参与结构。
2. **tree_version**：必填；等于生成时的入参版本；执行时必须相等。
3. **steps**：必填；1–200 条、`seq` 0 基连续；每项 8 字段（§5.3.2）。
4. **new_nodes**：必填；0–200 条；等于 `steps` 的节点投影，按 `(depth, order_key, new_node_id)` 升序。
5. **stats/truncated**：必填；统计只含计数（`items_in`/`steps_out`/`new_nodes_out`/`max_depth_after`），无时间字段。
6. **互斥**：`Err` 分支不含 `steps`/`new_nodes`。

## 6.5 执行/重组结果与快照

1. **AttachResult.nodes**：执行后的完整节点集合；按 `(depth, order_key, node_id)` 升序；0–10,000 条。
2. **AttachResult.added_node_ids**：恰等于新增 `node_id` 集合；按字节序升序；长度 ≤ `steps.len()`。
3. **AttachResult.added_link_count**：等于新增 `(node_id,kp_id)` 条数；≤ `steps.len()`。
4. **ReorgResult.moved_node_ids / merged_node_ids**：被移动/合并的节点 ID 集合；按字节序升序；无重复。
5. **TreeSnapshot**：`nodes`/`links`/`edges` 为变更前值、`tree_version` 为变更前版本、`contract_version=TREE_CONTRACT_VERSION`、`snapshot_id` 为注入值；字段封闭 6 项。
6. **UndoHandle**：仅含 `snapshot_id`；首次撤销返回 `UndoResult{nodes, links, edges, tree_version}`，二次 `Err(tree.undo_exhausted)`。
7. **stats**：`nodes_in`/`nodes_out`/`links_in`/`links_out`/`steps_in`/`nodes_delta`/`links_delta`/`path_changed`；**无时间字段、无正文**。

## 6.6 失败码与边界

1. **失败码（推荐 A，`TR-Q-02`）**：`tree.invalid_option`、`tree.invalid_value`、`tree.duplicate_node_id`、`tree.parent_missing`、`tree.self_parent`、`tree.cycle_detected`、`tree.depth_exceeded`、`tree.path_mismatch`、`tree.duplicate_sibling_title`、`tree.node_missing`、`tree.duplicate_link`、`tree.plan_stale`、`tree.plan_invalid`、`tree.limit_exceeded`、`tree.undo_exhausted`；`source=Tool`；不新增 `tool.*`。
2. **不引用**：`parse.*`/`image.*`/`ingest.*`/`idx.*`/`kpm.*`/`domain.*` 在树工具路径命中 0（错误只来自本组件校验；`domain.*` 语义以 `tree.*` 重新表达，不直接透传，`TR-Q-02`）。
3. **不定义**：`kp.*` 成功/警告命名空间不新增；`tree.*` 只用于失败，不产出警告码。
4. **脱敏**：`detail` ≤32 字符 + `…`；不含标题全文（>32）、Kp 定义、URL、堆栈。

## 6.7 明确未定义项（不得自行编造）

1. **`split`（拆分）语义**：未定义（`TR-Q-04`）；不得实现。
2. **`delete`/`rename`**：未定义；不属本切片。
3. **种子大纲匹配算法**：未定义（T-19）；本组件只消费树。
4. **前置缺口推演（`prerequisite` 边的产生）**：未定义（F6/T-19）；本组件只读消费 `edges`。
5. **`NodeId`/`KpId` 生成**：未定义（T-08）；全部由调用方注入。
6. **树落库与冲突合并策略**：未定义（T-08）；乐观锁只在 `tree_version` 层面表达。
7. **快照 7 天保留**：未定义（本组件无持久化，`TR-Q-03`）。
8. **自动重映射算法（F5「手动调整后自动重映射」）**：未定义；本切片只提供 `reorg` 的确定性执行，不提供「自动选择目标父」的启发式。
9. **模型判定与 embedding**：未定义（T-20 / `architecture` §10）。

---

# 7. 验收口径

> **本轮只判 `TR-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `TR-A-01` | `grep -cE '^\| TR-E-' docs/specs/sc_tools/tree/spec.md` | 条款 **67**；分布 **普遍 44 / 异常 15 / 状态 6 / 事件 1 / 可选 1** |
| `TR-A-02` | `cargo test -p sc-tools tr_query_scope_limits tr_empty_tree_query_ok tr_duplicate_node_id_reject tr_plan_depth_and_parent_reject tr_limits_align_core` | 10 组选项越界 + 空树 + 重复 ID + 父非法/自引用/path 篡改 + 上限与 core 对齐全部命中 |
| `TR-A-03` | `cargo test -p sc-tools tr_query_`；`tr_rules_table_single_source` | 三模式封闭；子树集合相等；path 长度=depth；不存在 → `node_missing`；截断标记；排序 3 组 |
| `TR-A-04` | `cargo test -p sc-tools tr_plan_` | 计划只读（树摘要不变）；8 字段封闭；父/深度/ID/重复链接拒绝；版本回显；100 次一致 |
| `TR-A-05` | `cargo test -p sc-tools tr_attach_rt07_five_kps tr_attach_keeps_existing_ids tr_attach_new_nodes_have_path tr_attach_delta_bounded` | 既有 50 ID 不变；5 新节点有 `path`；`nodes_delta=5`、`links_delta=5`；无环/无重复/深度 ≤32 |
| `TR-A-06` | `cargo test -p sc-tools tr_attach_plan_stale_reject tr_attach_plan_tampered_reject` | 版本不一致 → `plan_stale` 且零改动；篡改 4 组 → `Err` 且零改动 |
| `TR-A-07` | `cargo test -p sc-tools tr_attach_snapshot_ tr_attach_undo_` | 快照 6 字段；撤销逐字节等值；二次撤销 `Err(undo_exhausted)` 且状态不变；并发只 1 次生效 |
| `TR-A-08` | `cargo test -p sc-tools tr_reorg_` | move 重算后代 path/depth 且 ID 不变；merge 链接迁移去重；移入后代/超深拒绝；幂等 no-op |
| `TR-A-09` | `cargo test -p sc-tools tr_plan_ tr_attach_plan_ tr_degrade_ tr_error_detail_ tr_reorg_` | 15 个失败码可触发；`Err` 无部分结果；`detail ≤33`；变异 500 组 `panic=0` |
| `TR-A-10` | `cargo test -p sc-tools tr_determinism_100 tr_concurrency_8` | 100 次逐字节相同；8 线程与串行一致；无时钟；`panic_count=0` |
| `TR-A-11` | `cargo test -p sc-tools --release tr_perf_ -- --ignored --nocapture` | 四项 `p95_ms` 达标；`peak_extra_mib ≤ 8`；`snapshots_held ≤ 1` |
| `TR-A-12` | `cargo test -p sc-tools tr_contract_fields_closed tr_no_id_hash_persist tr_inputs_immutable tr_limits_align_core` | 字段封闭；`ToolName` 仍 3；`NodeId::new`/`Ulid`/`content_hash`/`redb`/`db.`→0；入参未变 |
| `TR-A-13` | `--list` 计数；`wc -l`；`git status --short fixtures/` | `tr_` ≥**24**；新增 `src ≤500`、`tests ≤420`；夹具无新增 |
| `TR-A-14` | `fmt --check`；`clippy -D warnings`；`verify_deps`；`check_repo_hygiene`；四条 `grep` | 两条退出 0；`unlisted=0 stale=0`；`checked=6`；网络/模型/召回/写盘/持久化检索 0 |

## 7.2 RT-07 可执行验收映射

**夹具（实现期新建、一次性冻结、只读）**

| 夹具 | 内容 | 期望 |
| --- | --- | --- |
| `fixtures/tree/rt07/tree.txt` | 50 节点骨架：3 个根（互联网运营 / Python / 考研英语），各三级目录（1 根 + 4 二级 + 12 三级 ×3 ≈ 50），`node_id=n-001…n-050`，`path`/`depth`/`order_key` 按 `sc-core` 规则填满 | 结构合法：无环、深度 ≤3、同级标题唯一 |
| `fixtures/tree/rt07/attach.txt` | 5 个待挂载项：`kp_id=k-001…k-005`、`new_node_id=n-051…n-055`、各自 `parent_node_id` 指向第 3 层节点、`title` 为知识点规范名、`order_key=1…5` | 5 步计划；父均存在、深度 4 ≤32 |
| `fixtures/tree/rt07/expected.txt` | 期望结果摘要：55 节点、5 条新链接、新节点 `path` 列表 | 与实现输出逐条相等 |

| RT 口径 | 拆解 | 判定 |
| --- | --- | --- |
| RT-07「已有节点 ID 全部不变」 | `nodes_before.id ∩ nodes_after.id == nodes_before.id`（50/50），且 50 个既有节点六字段摘要不变 | 断言 `tr_attach_keeps_existing_ids` |
| RT-07「新增节点有 `path`」 | 5/5 新节点 `path` 非空、`len==depth`、首元素为所在根、末元素为自身 | 断言 `tr_attach_new_nodes_have_path` |
| RT-07「总节点数增量 ≤5」 | `nodes_after.len() - nodes_before.len() == 5` 且 ≤ `steps.len()` | 断言 `tr_attach_delta_bounded` |
| 计划只读 | `tree_plan_attach` 前后 `TreeView` 摘要一致、无快照 | 断言 `tr_plan_readonly_tree_unchanged` |
| 执行后快照 | 快照 `nodes` = 执行前 50 节点、`snapshot_id` 回显 | 断言 `tr_attach_snapshot_before_change` |
| 撤销 | 撤销后 50 节点、逐字节等于快照；二次 `Err` | 断言 `tr_attach_undo_restore` |
| 确定性 100 | 100 次单一 `Debug` 摘要 | 断言 `tr_determinism_100` |
| 并发 | 8 线程 × 20 次（query + attach 纯函数）与串行一致、`panic=0`；撤销句柄恰 1 次生效 | 断言 `tr_concurrency_8` |

**判定纪律**：①F5 成功指标（7 日内挂树 ≥60%、整理采纳率 ≥80%）**不在本切片判定**，报告写「未验证（无真实用户与 run 数据）」；②不得为凑 RT-07 改夹具、改深度上限或改成「整树重建」；③`tree_reorg` 的 move/merge 只用用例覆盖，不列入 RT-07 主断言（`TR-Q-13`）。

## 7.3 通过定义

1. **实现阶段必过**：`TR-A-02…14` 全通过、`TR-A-01` 计数自洽，方可判 T-18 达成。
2. **本轮判据**：只判 `TR-A-01`；其余标「未开始」。
3. **不得提前标完成**：本规格不改 `docs/todo.md`；T-18 状态由实现阶段回填第 73 行。
4. **预算**：本任务新增 `src ≤500`、`tests ≤420`、用例 ≥24；与 T-15/T-17 共享 `tests/support` 时只计本任务新增行（`TR-Q-16`）。
5. **计数真实性**：报告中每个数字必须可由命令原文复核；条款数由附录 A 行数复核。

---

# 附录 A EARS 条款索引（唯一计数口径：67 条）

| 编号 | 类型 | 摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| TR-E-01 | 普遍 | 四工具运行预算（30/10/60/60 ms） | §4.1 | A-11 |
| TR-E-02 | 异常 | 超预算如实登记并判未通过 | §4.1 | A-11 |
| TR-E-03 | 普遍 | 不读时钟，过期只看 tree_version | §4.1 | A-10 |
| TR-E-04 | 状态 | 同输入同结果逐字节一致 | §4.1 | A-10 |
| TR-E-05 | 普遍 | 失败面不 panic | §4.1 | A-09 |
| TR-E-06 | 状态 | 有界内存、快照 ≤1 份 | §4.1 | A-11 |
| TR-E-07 | 普遍 | 零外访、无模型客户端 | §4.1 | A-14 |
| TR-E-08 | 普遍 | 零写盘零持久化 | §4.1 | A-14 |
| TR-E-09 | 普遍 | 错误/标题脱敏 ≤32+`…` | §4.2 | A-09 |
| TR-E-10 | 普遍 | 规则单点登记（≤48 项） | §4.2 | A-03/12 |
| TR-E-11 | 普遍 | 公共 API 契约文档 | §4.2 | A-14 |
| TR-E-12 | 可选 | 契约版本与新增字段兼容 | §4.2 | A-12 |
| TR-E-13 | 状态 | 8 线程并发一致、无全局可变 | §4.2 | A-10 |
| TR-E-14 | 普遍 | 不调模型、不调召回、不做向量 | §4.2 | A-04/14 |
| TR-E-15 | 普遍 | 输入为只读投影，不接句柄 | §5.1 | A-02 |
| TR-E-16 | 普遍 | 不重写 sc-core 树类型与上限 | §5.1 | A-02/12 |
| TR-E-17 | 异常 | 选项封闭与越界拒绝 | §5.1 | A-02 |
| TR-E-18 | 事件 | 空树合法、根草稿需显式开关 | §5.1 | A-02/05 |
| TR-E-19 | 异常 | 重复 node_id 拒绝 | §5.1 | A-02/09 |
| TR-E-20 | 异常 | 父引用非法拒绝（缺失/自引用/路径） | §5.1 | A-02/09 |
| TR-E-21 | 异常 | 字段非法拒绝（标题/深度/链接） | §5.1 | A-02/09 |
| TR-E-22 | 普遍 | 复用 T-14 ToolError、不新增 ToolName | §5.1 | A-12 |
| TR-E-23 | 普遍 | 查询模式封闭三值 | §5.2 | A-03 |
| TR-E-24 | 普遍 | 子树语义（含根、全部后代） | §5.2 | A-03 |
| TR-E-25 | 普遍 | 路径语义（根→节点、len=depth） | §5.2 | A-03 |
| TR-E-26 | 普遍 | 查询只读、不产快照 | §5.2 | A-03/12 |
| TR-E-27 | 普遍 | 稳定全序排序 | §5.2 | A-03/10 |
| TR-E-28 | 异常 | 查询节点不存在 → node_missing | §5.2 | A-03/09 |
| TR-E-29 | 异常 | 查询范围越界拒绝/截断 | §5.2 | A-03/09 |
| TR-E-30 | 普遍 | 计划只读、树状态不变 | §5.3 | A-04 |
| TR-E-31 | 普遍 | 步骤 8 字段封闭、seq 连续 | §5.3 | A-04/12 |
| TR-E-32 | 普遍 | 目标父存在与深度 ≤32 | §5.3 | A-04/09 |
| TR-E-33 | 普遍 | 新节点 ID 调用方提供且唯一 | §5.3 | A-04/12 |
| TR-E-34 | 异常 | 重复挂接检测 → duplicate_link | §5.3 | A-04/09 |
| TR-E-35 | 普遍 | 计划绑定版本与规模上限 | §5.3 | A-04/09 |
| TR-E-36 | 普遍 | 计划确定性、不写盘不落库 | §5.3 | A-04/10 |
| TR-E-37 | 普遍 | 只执行计划、不补步骤 | §5.4 | A-05 |
| TR-E-38 | 异常 | 计划过期 → plan_stale、零改动 | §5.4 | A-06/09 |
| TR-E-39 | 异常 | 计划篡改 → 拒绝、零改动 | §5.4 | A-06/09 |
| TR-E-40 | 普遍 | 既有节点六字段不变 | §5.4 | A-05 |
| TR-E-41 | 普遍 | 新节点 path/depth 推导一致 | §5.4 | A-05 |
| TR-E-42 | 普遍 | 节点/链接增量 ≤ 步数、全树合法 | §5.4 | A-05 |
| TR-E-43 | 状态 | 先快照后改、失败无部分结果 | §5.4 | A-07/09 |
| TR-E-44 | 普遍 | 快照 6 字段封闭 | §5.4 | A-07/12 |
| TR-E-45 | 普遍 | 撤销句柄与等值还原 | §5.4 | A-07 |
| TR-E-46 | 异常 | 二次撤销明确失败 | §5.4 | A-07/09 |
| TR-E-47 | 状态 | 撤销只生效一次 | §5.4 | A-07/10 |
| TR-E-48 | 普遍 | 重组动作封闭 move/merge | §5.5 | A-08 |
| TR-E-49 | 普遍 | move 语义 + 后代 path/depth 重算 | §5.5 | A-08 |
| TR-E-50 | 普遍 | merge 语义（链接迁移、源节点保留） | §5.5 | A-08 |
| TR-E-51 | 异常 | 禁止移入自身/后代 → cycle | §5.5 | A-08/09 |
| TR-E-52 | 异常 | 深度超限拒绝且无部分结果 | §5.5 | A-08/09 |
| TR-E-53 | 状态 | 同 ops 幂等 no-op | §5.5 | A-08 |
| TR-E-54 | 普遍 | 重组受版本约束并可撤销 | §5.5 | A-07/08 |
| TR-E-55 | 普遍 | 输出类型字段封闭 | §5.6 | A-12 |
| TR-E-56 | 普遍 | 确定性全序输出 | §5.6 | A-10 |
| TR-E-57 | 普遍 | 结果与错误互斥 | §5.6 | A-09/12 |
| TR-E-58 | 异常 | 截断与 truncated 标记 | §5.6 | A-09 |
| TR-E-59 | 异常 | 数量上限拒绝 | §5.6 | A-09 |
| TR-E-60 | 普遍 | 输入不被修改 | §5.6 | A-12 |
| TR-E-61 | 普遍 | 不构造实体/ID/hash、不落库 | §5.6 | A-12/14 |
| TR-E-62 | 普遍 | `tr_` 前缀与隔离 | §5.7 | A-13 |
| TR-E-63 | 普遍 | 不新增依赖/依赖边 | §5.7 | A-14 |
| TR-E-64 | 普遍 | 门禁零改动、checked=6 | §5.7 | A-14 |
| TR-E-65 | 普遍 | 夹具只读冻结 | §5.7 | A-13/14 |
| TR-E-66 | 普遍 | 预算 src ≤500 / tests ≤420 / 用例 ≥24 | §5.7 | A-13 |
| TR-E-67 | 普遍 | RT-07 四项断言 + 五项追加 | §5.7 | A-05/07/10 |

**类型分布（合计 67）**：普遍型（The）**44**：01,03,05,07,08,09,10,11,14,15,16,22,23,24,25,26,27,30,31,32,33,35,36,37,40,41,42,44,45,48,49,50,54,55,56,59,60,61,62,63,64,65,66,67 ｜ 异常型（If）**15**：02,17,19,20,21,28,29,34,38,39,46,51,52,57,58 ｜ 状态型（While）**6**：04,06,13,43,47,53 ｜ 事件型（When）**1**：18 ｜ 可选型（Where）**1**：12。校验：44+15+6+1+1=67。

---

# 附录 B 问题台账（TR-Q-01…16，待裁决）

> 本轮**未获裁决**；正文按「推荐」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **TR-Q-01** | `tree_attach` 的「挂载」是新增节点还是仅建链接？ | A 每个知识点在目标父下新增 1 个叶子节点并建链接（满足 RT-07「新增节点有 `path`」「增量 ≤5」）；B 只建 `kp_node` 链接、不新增节点（RT-07 两条期望无法成立）；C 由调用方选择但默认 B（口径不稳） | **A** |
| **TR-Q-02** | 失败码用 `tree.*` 还是复用 `kpm.*`？ | A 独立 `tree.*` 命名空间（语义准确、不碰 `tool.*`、不与 T-17 混淆）；B 复用 `kpm.*`（语义错配：树错误不是匹配错误）；C 新增 `tool.*`（违反 `TL-E-18`） | **A** |
| **TR-Q-03** | 快照与撤销复用 T-17 `KpSnapshot`/`UndoHandle` 还是本地定义？ | A 本地 `TreeSnapshot`/`UndoHandle{snapshot_id}`（T-17 快照含 `ExistingKp`/`KpSourceLink`，无法承载节点；`UndoHandle` 字段 `pub(crate)` 且固定 `Arc<KpSnapshot>`）；B 泛型化 T-17 `UndoHandle`（改动 T-17 契约）；C 复用 `KpSnapshot` 塞入节点（类型错配） | **A** |
| **TR-Q-04** | `tree_reorg` 是否包含 `split`（拆分）？ | A 只做 `move` + `merge`；`split` 未定义、不得实现；B 同时实现 `split`（上游无语义、RT-07 无覆盖）；C 只做 `move`（F5「手动调整」缺合并能力） | **A** |
| **TR-Q-05** | `merge` 的源节点如何处置？ | A 源节点保留（`node_id` 不变）、挂载链接与子节点迁移到目标、源节点清空（符合「不改节点 ID」）；B 删除源节点（破坏 ID 稳定性、需级联）；C 源节点与目标互换 ID（破 RT-07） | **A** |
| **TR-Q-06** | 新 `NodeId` 由谁提供？ | A 调用方注入（确定性、不引 ULID/时间源，沿用 T-17 `E-57`）；B 本组件生成 ULID（需时间源，违反 `TR-E-03/61`）；C 用序号派生（可能与既有冲突） | **A** |
| **TR-Q-07** | 挂载链接类型归属？ | A 本组件定义工具侧 `KpNodeLink{node_id,kp_id}`，不改 `sc-core`；B 先改 `sc-core` 新增类型（跨 T-07 裁决）；C 用 `(String,String)` 元组（无类型安全） | **A** |
| **TR-Q-08** | `tree_version` 如何产生？ | A 调用方注入整数（乐观锁口径、可复现）；B 内容哈希派生（违反 T-14 `D-07`、需引哈希）；C 时间戳（违反 `TR-E-03`） | **A** |
| **TR-Q-09** | `plan_id`/`snapshot_id` 如何产生？ | A 调用方注入 `u64`（沿用 T-17 `KPM-Q-09`）；B 本组件自增（需全局状态，违反 `TR-E-13`）；C 内容派生（同上） | **A** |
| **TR-Q-10** | 一次计划能否跨多个父节点？ | A 允许（每步自带 `parent_node_id`，覆盖「一篇文章挂多个章节」）；B 仅单父（需多次调用，步数膨胀）；C 按父分组多次计划（不必要） | **A** |
| **TR-Q-11** | 查询 `max_depth` 上限？ | A 固定 ≤32（与 `sc-core` 一致，越界 `invalid_option`）；B 允许 >32（与领域上限冲突）；C 忽略参数（不可控） | **A** |
| **TR-Q-12** | 输入树用投影还是 `&KnowledgeTree`？ | A 只读投影 `TreeView`（`KnowledgeNode` 字段私有、无法跨 crate 读取；调用方可来自 T-08/T-19）；B 传 `&KnowledgeTree`（只能读到公开只读 API，无法覆盖 `links`/`edges`/版本）；C 传 JSON 字符串（引入序列化依赖） | **A** |
| **TR-Q-13** | `tree_reorg` 是否纳入 RT-07 主断言？ | A 不纳入，仅用例覆盖（RT-07 只描述新增知识点）；B 纳入（改写 RT-07 口径，越界）；C 完全不做（F5「手动调整」缺能力） | **A** |
| **TR-Q-14** | 空树 `attach` 能否创建根？ | A 允许但需显式 `create_root=true`；非空树带 `create_root` → `invalid_option`；B 一律禁止（无法初始化空树）；C 一律允许（可能造出多根未登记） | **A** |
| **TR-Q-15** | 一个节点能挂多个 Kp 吗？ | A 允许，唯一键 `(node_id,kp_id)`（大纲节点常承载多个知识点）；B 一节点仅 1 Kp（与「节点=位置、知识点挂在节点上」多对一语义冲突）；C 不限制但不去重（产生重复链接） | **A** |
| **TR-Q-16** | 与 T-19 种子大纲、`tests/support` 的边界？ | A T-18 只消费调用方给的树、不生成 `framework`；新增 `tests/support/tr.rs` 并只计本任务行数；B T-18 顺带生成种子大纲（T-19 越界）；C 复制 `support` 工具（重复、预算更紧） | **A** |

---

# 附录 C 冲突与对齐清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **C-1** | attach 语义 | `project-overview` §9「attach = 把知识点关联到树节点，不改节点 ID」↔ RT-07「新增节点有 `path`；总节点数增量 ≤5」 | `project-overview.md:109`；`development.md:176` | 解释为「新增承载节点、既有节点 ID 全不变」；两种读法进 `TR-Q-01` | Q-01 |
| **C-2** | 工具数量 | `architecture` §2 A5 / `workspace_skeleton` §5.1.1「15 个工具」↔ T-18 只做 4 个 | `architecture.md:56`；`workspace_skeleton/spec.md:210` | 本切片只提供 4 个入口；全局 registry 归 T-20 | G-08 |
| **C-3** | 快照复用 | T-17 已有 `KpSnapshot`/`UndoHandle`/`kp_undo` ↔ 树状态是节点+链接+边，不是 Kp 集合 | `kpm/types.rs:92-102` | 本地 `TreeSnapshot`/独立 `UndoHandle`；不改 T-17 契约 | Q-03 |
| **C-4** | 错误码 | T-14「不新增 `tool.*`」↔ T-17 已有 `kpm.*` ↔ 树语义需独立码 | `TL-E-18`、`kpm/rules.rs:38-45` | 独立 `tree.*`，`source=Tool`；不直接透传 `domain.*` | Q-02 |
| **C-5** | 树类型复用 | `sc-core` 有 `KnowledgeNode`/`KnowledgeTree` 与全部结构校验 ↔ 但字段私有、无 `links`/`edges`/版本 | `crates/sc-core/src/tree.rs:15-40`、`136-200` | 工具侧只读投影 + 数值对齐（32/10,000/200），不重写校验语义 | Q-12、G-03 |
| **C-6** | reorg 语义 | F5「手动调整后自动重映射」↔ 上游无 move/merge/split 的字段级定义 | `project-overview.md:65` | 只定义 move/merge 的确定性语义；split/自动选择目标父一律未定义 | Q-04、G-04 |
| **C-7** | 依赖矩阵 | `sc-tools → sc-index` 已登记 ↔ T-18 不调召回 | `workspace_skeleton/spec.md:286` | 声明但不用；不新增边；不改矩阵 | Q-02 关联、G-07 |
| **C-8** | 存储与版本 | `architecture` §8 乐观锁「`updated_at` + 版本号」↔ 本组件不写盘、不读时间 | `architecture.md:245` | 只表达 `tree_version` 整数比较；`updated_at` 归 T-08 | Q-08、G-06 |
| **C-9** | 快照保留 | `architecture` §8「合并前快照保留 7 天」↔ 本组件零持久化 | `architecture.md:245` | 内存 1 份；保留期与落库归 T-08/T-20 | Q-03、G-09 |
| **C-10** | 预算 | T-15 `src 621>450`/`tests 489>400`、T-17 `tests 563>420` ↔ T-18 预算 500/420 | `kp_extract/report.md`、`kp_match/report.md:11/36` | 预算只计本任务新增行；超支即判 `TR-A-13` 未通过 | Q-16 |
| **C-11** | 前置边 | `architecture` §4.3 `edge`「前置/关联」↔ T-17 `EdgeType` 仅 `{Related, Conflicting}` | `architecture.md:167`；`kpm/types.rs:80-88` | T-18 只读消费调用方的 `edges`（`prerequisite` 由调用方给出），不产出 | G-11 |

---

# 附录 D 不在本任务范围

1. 解析与抽取（T-09/T-10/T-13/T-15）；2. 知识点匹配/合并语义（T-17）；3. 种子大纲生成与前置缺口识别（T-19/F6）；4. `Kp`/`Node`/`Source` 实体构造、ID 生成、落库、`decision_log` 写入（T-08）；5. 模型调用、积分、工具注册（T-20）；6. 树视图 UI（展开/选中/拖拽/键盘，T-26）；7. 确认卡与并排 diff（T-25）；8. 向量/embedding 检索（`architecture` §10）；9. 快照 7 天保留策略（T-08/T-20）；10. 实现与设计（不产出 `design.md`/`tasks.md`/`.rs`）。

---

# 附录 E 缺口登记（TR-G-01…12，如实列出）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **TR-G-01** | 无既有实现/规格/夹具 | 全仓仅 `todo.md:73` 一处引用；无 `tr_` 用例 | 本文件为首版；实现须另起设计与任务 |
| **TR-G-02** | `sc-core` 无 `EdgeType`/`Edge`/`KpNodeLink`/`Framework` | `crates/sc-core/src` 仅 `error/id/knowledge/lib/text/tree/ulid` | 树链接与前置边只能以工具侧逻辑视图表达 |
| **TR-G-03** | `KnowledgeNode` 字段全私有 | 仅 `try_new` 校验构造 + `KnowledgeTree` 只读访问器 | 工具无法直接投影节点，需调用方提供 `TreeNodeView` |
| **TR-G-04** | 无树版本/修订类型 | `architecture` §8 只有「`updated_at` + 版本号」文字 | `tree_version` 只能约定为调用方注入整数 |
| **TR-G-05** | 无 `fixtures/framework`、无 `fixtures/tree` | `fixtures/` 仅 web/docs/images/kp | RT-07 夹具需实现期人工构造并冻结 |
| **TR-G-06** | 无真实调用方 | T-20/T-08 未开始 | 当前只能由测试桩直接调用；全部 ID/版本由桩提供 |
| **TR-G-07** | T-17 预算已超 | `tests 563>420`；`src 327≤500` | 共享 `tests/support` 时预算归属需明确（Q-16） |
| **TR-G-08** | 工具未注册 | `ToolName` 三元素 | `tree_query`/`tree_plan_attach`/`tree_attach`/`tree_reorg` 进注册表归 T-20 |
| **TR-G-09** | 快照保留期与「不持久化」矛盾 | `architecture.md:245` 要 7 天 | 本切片只能提供内存快照；保留期需 T-08/T-20 承接 |
| **TR-G-10** | F5 成功指标无数据来源 | 整理采纳率 ≥80%、7 日内挂树 ≥60% | 无 run/user 数据，只能记「未验证」 |
| **TR-G-11** | `prerequisite` 边未定义 | `kpm::EdgeType` 仅两值；无前置语义 | T-18 只读消费，不推演、不产出 |
| **TR-G-12** | 无 50 节点树金标 | 无 `fixtures/tree/rt07` | RT-07 只能以构造夹具 + 断言验证 |

---

# 附录 F 编写期核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测 |
| --- | --- | --- |
| T-18 锚点 | `sed -n '73p' docs/todo.md` | 第 **73** 行，F5，`sc-tools`，未开始 0% |
| RT-07 口径 | `sed -n '176p' docs/development.md` | 50 节点树新增 5 个知识点；ID 全不变；新节点有 `path`；增量 ≤5；断言 ID 交集 |
| T-15 交付 | `wc -l crates/sc-tools/src/kp/*.rs` | `kp/` 597（`mod 191`/`extract 296`/`normalize 52`/`difficulty 43`/`typemap 15`） |
| T-17 交付 | `wc -l crates/sc-tools/src/kpm/*.rs crates/sc-tools/tests/kpm.rs` | `kpm/` 327、`kpm.rs 563`；`KpSnapshot`/`UndoHandle`/`kp_undo` 已实现 |
| 树工具存在性 | `grep -rn "tree_query\|tree_plan_attach\|tree_attach\|tree_reorg\|tr_" crates docs/todo.md` | 仅 `todo.md:73` 一处 |
| `sc-core` 树能力 | `sed -n '1,200p' crates/sc-core/src/tree.rs` | `MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200`；`KnowledgeTree` 六个只读方法 |
| `sc-core` 实体 | `grep -rn "Edge\|KpNodeLink\|Framework" crates/sc-core/src` | 无命中 |
| 错误契约 | `sed -n '93,124p' crates/sc-tools/src/contract.rs` | `ToolError{code,source,detail,field,limit}`；`ToolName` 三元素 |
| 门禁 | `sed -n '17p' scripts/check_repo_hygiene.py`；`grep EXPECTED_* scripts/scverify/contracts.py` | 骨架期 6 crate；成员 9；允许边 21 |
| 夹具 | `find fixtures -maxdepth 2 -type d` | `web/`、`docs/`、`images/`、`kp/`；无 `tree/`、无 `framework/` |
| 本轮写入范围 | `git status --short` | 仅新增本文件；未改上游与任何 `.rs` |