# 实现方案 · sc-tools 知识树查询与增量挂载工具切片（T-18）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_tools/tree/spec.md`（**67 条 `TR-E`**、14 条 `TR-A`、**16 条 `TR-Q` 全采信推荐 A**、12 条 `TR-G`）
> 特性锚点：**F5**；crate `sc-tools`（A5）；`docs/todo.md` 第 **73** 行 T-18。
> 本文只做**设计**：不写任何 `.rs`、不写 `tasks.md`、不改 `docs/specs/**` 其他文件、不改 `docs/*.md`、不改 `crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`。术语沿用需求规格 §2（知识树快照/树版本/节点视图/挂载链接/挂接计划/计划步骤/计划过期/增量挂载/重组/树快照/撤销句柄/如实登记）。

## 0. 口径声明（先读）

### 0.1 `TR-Q-01…16` 落点（全 A，不重开）

| 编号 | 裁决（全 A）→ 本方案落点 |
| --- | --- |
| Q-01 | attach 新增 1 个叶子节点 + 1 条链接 → `PlanAction` 每步同时产出节点草稿与链接（§2.4.4） |
| Q-02 | 独立 `tree.*` 15 码、`source=Tool` → §2.6.1；`ToolError` 原样复用 |
| Q-03 | 本地 `TreeSnapshot`/`UndoHandle`，不复用 T-17 → `tree/snapshot.rs`（§2.5） |
| Q-04 | 只做 `move`+`merge`；`split`/`rename`/`delete` 不定义 → `ReorgOp` 两变体（§2.2.2） |
| Q-05 | merge 源节点保留、链接与子节点迁移 → §2.4.5 |
| Q-06 | `new_node_id` 由调用方注入，不生成 ULID/哈希/序号 → §2.4.3 |
| Q-07 | 工具侧 `KpNodeLink{node_id,kp_id}`，不改 `sc-core` → I-2 |
| Q-08 / Q-09 | `tree_version`/`plan_id`/`snapshot_id` 全为调用方注入整数 → 全部入口形参 |
| Q-10 | 一次计划可跨多个父（每步自带 `parent_node_id`）→ §2.4.3 |
| Q-11 | `max_depth ∈ 1..=32`，越界 `invalid_option` → V-Q-1 |
| Q-12 | 只读投影 `View`，不接 `&KnowledgeTree` → TR-E-15 |
| Q-13 | `tree_reorg` 不进 RT-07 主断言，仅用例 #28–#33 覆盖 |
| Q-14 | 空树根草稿需显式 `create_root=true`；非空树带该开关 → `invalid_option` |
| Q-15 | 一节点可挂多个 Kp，唯一键 `(node_id,kp_id)` → §2.4.3/§2.4.5 |
| Q-16 | 只消费调用方树、不生成 `framework`；新增 `tests/support/tr.rs`，只计本任务行数 |

### 0.2 只读事实基线（2026-11-25 实测）

| 事实 | 证据位置 | 实测 |
| --- | --- | --- |
| `sc-tools` 入口 | `crates/sc-tools/src/lib.rs` | **29 行**：10 `mod`（含 `pub mod kp;`/`pub mod kpm;`）+ 5 组 `pub use` |
| 错误契约 | `src/contract.rs:100-124` | `ToolError{code,source,detail,field,limit}`（`Debug+Clone+PartialEq+Eq`）；`ToolErrorSource::{Parse,Image,Tool}`；`ToolName` 3 变体 |
| 树上限 | `sc-core/src/tree.rs:8-12` | `MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200`（均 `pub const`） |
| 树实体 | `sc-core/src/tree.rs:33-216` | `KnowledgeNode` 6 字段**全私有**；`KnowledgeTree` 仅 `len/is_empty/get/roots/children_of/path_of/try_new` |
| 树校验语义 | `tree.rs:218-330` | 重复 ID / 父缺失 / 环 / 深度 / path 一致 / 同级归一标题唯一（**语义可对齐，代码不可复用**） |
| 标题折叠 | `sc-core/src/lib.rs:11` | `pub(crate) mod text` → 跨 crate **不可用** |
| T-17 快照手法 | `kpm/types.rs:92-96`、`kpm/snapshot.rs:8-26` | `UndoHandle{snapshot: Arc<KpSnapshot>, consumed: AtomicBool}`，字段 `pub(crate)`；`compare_exchange` 单次生效 |
| T-17 压缩手法 | `kpm/types.rs` 全文件 | `#[rustfmt::skip]` 单行结构体 + `#[derive(Debug,Clone,PartialEq,Eq)]`；`rules.rs` 常量单点 |
| 名称比较键 | `kp/extract.rs:289` | `kp_normalize` 已 `pub` 并导出（全半角/小写/空白/符号白名单） |
| 测试支撑 | `tests/support/mod.rs` | **94 行**：`fixtures_root()`/`read_fixture()`/`debug_digest()`/`MockVisionPort` |
| 存量用例 | `tests/` | `tl_` **33**、`tlk_` **29**、`kpm_` **30**；**无 `tr_`** |
| 依赖边 | `crates/sc-tools/Cargo.toml:10-14` | 内部 5 边（`sc-core/parser/index/store/gateway`），外部 0 |
| 门禁 | `scripts/check_repo_hygiene.py:17` | `SKELETON_PHASE_CRATES` = 9 − `{sc-core,sc-ingest,sc-tools}` → **`checked=6`**；`ENTRY_MAX_LINES=15` **不适用 `sc-tools`** |
| 夹具 | `fixtures/` | `web/`、`docs/`、`images/`、`kp/{rt05,rt06}`；**无 `tree/`** |
| 树工具存在性 | `grep -rn "tree_query\|tree_attach\|tree_reorg\|tr_" crates docs/todo.md` | 仅 `todo.md:73` 一处 |

### 0.3 三条由实测倒推的落地口径（详见 §2.10）

1. **标题比较键不复用 `kp_normalize`（D-18-01）**：`kp_normalize` 剔除 ASCII 符号（`C++`→`c`、`C#`→`c`），会把同父下 `C++` 与 `C` 判成 `duplicate_sibling_title`。树侧新增本地 `title_key = trim + to_lowercase + 空白折叠`（保留符号），语义对齐 `sc-core::text::fold_case`，不复制其实现。
2. **`TreeError`/`TreeErrorCode` 不是第二套错误结构（D-18-02）**：`pub type TreeError = ToolError;`、`pub struct TreeErrorCode;` 仅承载 15 个 `&'static str` 关联常量；`enum TreeError` 计数 0，`ToolName` 仍 3，满足 TR-E-22。
3. **`tree_undo` 不是第五个工具（D-18-03）**：它是 T-17 `kp_undo` 的对称撤销入口，只消费 `UndoHandle`；工具注册仍只有 4 个（`tree_query`/`tree_plan_attach`/`tree_attach`/`tree_reorg`），归 T-20。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 失败结构复用（TR-E-22） | `ToolError` 5 字段 + `ToolErrorSource::Tool` 已公开 | `src/contract.rs:100-124` | 100% |
| 深度/规模/标题上限（TR-E-16） | `MAX_DEPTH`/`MAX_TREE_NODES`/`MAX_NODE_TITLE_CHARS` 均 `pub const` | `sc-core/src/tree.rs:8-12` | 100%（仅数值比较） |
| 树结构校验语义（TR-E-19/20/21） | 重复 ID / 父缺失 / 自引用 / 环 / 深度 / path / 同级标题 | `tree.rs:218-330` | 50%（**语义对齐、代码不可复用**，字段私有且 `text` 为 `pub(crate)`） |
| 单份快照 + 单次撤销（TR-E-43/45/47） | `UndoHandle{Arc,AtomicBool}` + `compare_exchange` | `kpm/types.rs:92-96`、`kpm/snapshot.rs:8-26` | 75%（**手法复用、类型不复用**，T-17 快照绑定 `KpSnapshot`） |
| 夹具定位（TR-E-65） | `fixtures_root()`/`read_fixture()` | `tests/support/mod.rs:17-25` | 100% |
| 确定性摘要（TR-E-04） | `format!("{outcome:?}")` | `tests/support/mod.rs:90-92` | 75%（需为 4 个 Outcome 各写同形辅助） |
| 门禁已在集合外（TR-E-64） | `sc-tools ∉ SKELETON_PHASE_CRATES` | `check_repo_hygiene.py:17` | 100% |
| 依赖零新增（TR-E-63） | 内部 5 边、外部 0 | `Cargo.toml:10-14` | 100% |
| 目录式模块与单点规则表（TR-E-10） | `src/kpm/{mod,types,rules,...}.rs` 布局 | `src/kpm/` | 100%（**照搬布局，不复用类型**） |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 入口导出（TR-E-55） | `lib.rs` 已导出 `kp::*`/`kpm::*` | 无 `tree` 模块 | 追加 `pub mod tree;` + 1 组 `pub use tree::{...}`（**+4 行**，保留 3 行 `//!`） |
| 全树结构校验（TR-E-15/19/20/21） | `KnowledgeTree::try_new` 可校验，但入参为 `NodeInput`/`NodeId` ULID | 工具只拿到 `&View`（String ID），不能构造 `KnowledgeNode`、不能调 `try_new` | 新建只读校验 `tree/query.rs::validate`，按 `sc-core` **语义**逐条重述，用 `tree.*` 码 |
| 同级标题比较（TR-E-21） | `sc-core::text::fold_case` 为 `pub(crate)` | 跨 crate 不可调用；`kp_normalize` 符号剔除过强 | 本地 `title_key`（`rules.rs`，8 行） |
| 快照与撤销（TR-E-43…47） | T-17 `UndoHandle` 字段 `pub(crate)`、固定 `Arc<KpSnapshot>` | 树状态是 nodes+links+edges+version，类型不匹配 | 本地 `TreeSnapshot`/`UndoHandle`；复用 `Arc`+`AtomicBool` 手法 |
| 测试支撑（TR-E-67） | `support/mod.rs` 94 行；`support/kp.rs` 面向文档 | 缺 4 个 Outcome 构造器、夹具读取与摘要 | 新增 `tests/support/tr.rs`；`mod.rs` **仅 +1 行** |
| 夹具（TR-E-65） | `fixtures/kp/{rt05,rt06}` | 无 50 节点树 | 新增 `fixtures/tree/rt07/{tree,attach,expected}.txt`（人工冻结、只读） |

### 1.1.3 需要新增的功能或接口（按模块分组）

| 组 | 功能点 | 输入 → 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| G1 | 契约类型（投影/参数/计划/结果/快照/句柄） | 调用方/内部 → 值类型 | 25 个类型（7 枚举：`QueryKind`/`EdgeKind`/`ReorgOp`/`Outcome` 等） | `ToolError` |
| G2 | 规则表（≤48 项） | — → 只读常量 | 上限 9、默认 4、排序键 4、15 码、`title_key` | 无 |
| G3 | 全树校验（10 步） | `&View` → `Result<(), TreeError>` | 规模→字段→唯一→父→环/深度→path→标题→链接→边 | G2、`sc-core` 数值 |
| G4 | 查询（3 模式） | `&View`+`&TreeQuery` → `Outcome<QueryResult>` | 索引 + DFS/父链 + 全序 + 截断 | G3 |
| G5 | 计划（只读） | `&View`+`&PlanAttachArgs` → `Outcome<AttachPlan>` | 父/深度/环/重复边/ID/规模/标题 | G3 |
| G6 | 执行（原子） | `&View`+`&AttachPlan`+`&AttachArgs` → `Outcome<AttachResult>` | 版本绑定→计划完整性→快照→应用→后置校验 | G5、G7 |
| G7 | 快照与撤销 | 变更前状态 → `TreeSnapshot`/`UndoHandle` | `Arc` 单份 + `AtomicBool` 单次 | 无 |
| G8 | 重组（move/merge） | `&View`+`&ReorgArgs` → `Outcome<ReorgResult>` | 环/深度→应用→后代 path 重算→幂等判定 | G7 |
| G9 | 错误与降级 | 失败点 → `Err`/`truncated` | 15 码封闭 + `detail ≤32+…` | G2 |

## 1.2 存量功能详细分析

**1.2.1 `ToolError`**：`code: &'static str`、`source: ToolErrorSource`、`detail: Option<String>`、`field: Option<String>`、`limit: Option<u64>`；`Display` 只印 `code` 与 `source`。约束：树路径只允许 15 个 `tree.*`（`source=Tool`）；不新增 `ToolName` 变体、不改 `ToolResult` 9 字段（TR-E-22）；`detail` 截到 ≤32 Unicode 字符并追加 `…`（TR-E-09）；`Err` 不携带节点/链接/计划/快照/统计（TR-E-57）。

**1.2.2 `sc-core` 上限与树语义**：上限为 `pub const`，可直接引用；`KnowledgeNode` 6 字段全私有，只能经 `try_new` 构造，工具无法从 `&View` 反构造；`KnowledgeTree` 的 `children_of` 用 `(order_key, NodeId)` 升序，与需求 §5.2-5 一致；`collect_structure_errors` 的父链上溯上限为 `MAX_DEPTH+1`，可作为本地环/深度检测的界。约束：**不构造** `KnowledgeNode`/`KnowledgeTree`、**不调** `try_new`、**不新增** `DomainError` 变体、`crates/sc-core/src/tree.rs` **零 diff**（TR-E-16）；`domain.*` 语义以 `tree.*` 重新表达，不直接透传（TR-E-22、§6.6-2）。

**1.2.3 T-17 快照与撤销手法**：`UndoHandle` 内部 `Arc<KpSnapshot>` + `AtomicBool`，`kp_undo` 用 `compare_exchange(false,true,SeqCst,SeqCst)` 保证单次生效；`KpSnapshot` 含 `kps/sources/edges/decisions`，无法承载节点/链接/树版本。约束：**不复用** `KpSnapshot`/`UndoHandle`/`kp_undo`、不改 T-17 契约（TR-Q-03）；只复用 **分配 1 份 `Arc` + 单次 CAS** 的手法。

**1.2.4 `kp_normalize` 的适用边界**：实现为「全半角→小写→空白折叠→剔除 ASCII 非字母数字且非 `KEEP_SYMBOLS` 字符→trim」。约束：**不用于节点标题比较**（D-18-01）；树侧只用它做 `kp_id`/`node_id` 的非空与长度判定，不参与排序（排序用 UTF-8 字节序）。

**1.2.5 测试支撑与门禁**：`fixtures_root()`/`read_fixture()` 可复用；`debug_digest` 只接受 `ToolOutcome`，需为树侧另写 `tr_digest`；`support/kp.rs` 面向 `ParseDocument` 不复用。`sc-tools` 已在骨架期集合外，`lib.rs` **不受 15 行入口约束**，但**不得改脚本**（TR-E-64）；`fixtures/tree/` 不存在 → 实现期人工构造并冻结（TR-E-65）。

**存量约束清单（设计必须服从）**：①依赖 5 内边/0 外部，不改 `Cargo.toml`/`Cargo.lock`；②不引 `serde`/`regex`/`sha2`/`jieba`；③不改 T-14 的 `ToolName`/`ToolArgs`/`ToolOutcome`/`ToolResult`/`invoke`；④不改 `KpCandidate`/`kp_normalize`/`kpm::*`、不改 `tl_`(33)/`tlk_`(29)/`kpm_`(30)；⑤`support/mod.rs` 仅 +1 行；⑥夹具只读，运行期零写盘/零持久化/零网络/零模型/零召回；⑦业务路径不读时钟，过期只看 `tree_version`。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩 / T-19)" as UP
component "sc-tools\ntree::tree_query / tree_plan_attach\ntree_attach / tree_reorg / tree_undo" as K
component "sc-core\nMAX_DEPTH / MAX_TREE_NODES / 标题上限" as C
component "sc-tools\nToolError（T-14）" as E
UP --> K : View + TreeQuery / PlanAttachArgs / AttachPlan+AttachArgs / ReorgArgs\n[同进程同步，CPU 密集]
K --> C : 只读数值比较（32 / 10,000 / 200）
K --> E : tree.* 15 码（source=Tool）
K --> UP : QueryResult / AttachPlan / AttachResult / ReorgResult / UndoResult\n(+ TreeSnapshot, UndoHandle)
note right of K : 零网络/零模型/零召回/零写盘/零持久化/零时钟\n不生成 node_id/kp_id/tree_version/plan_id/snapshot_id
@enduml
```

**通信与频率**：全部同进程函数调用，无 IPC/序列化/队列/缓存。对 `sc-index`/`sc-store`/`sc-gateway` 调用 **0** 次；对 `sc-core` 只读常量 **0 次实际调用**（编译期常量内联）；对 `kp_normalize` **0** 次。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "crates/sc-tools/src/tree" {
  [mod.rs\nre-export + 契约版本] as M
  [types.rs\n25 类型 / 7 枚举 / Default] as T
  [rules.rs\n上限 / 15 码 / title_key / 排序键] as R
  [query.rs\nvalidate + 三模式查询] as Q
  [plan.rs\n只读挂接计划] as P
  [attach.rs\n版本绑定 + 原子执行] as A
  [reorg.rs\nmove + merge + 幂等] as G
  [snapshot.rs\n快照 + tree_undo] as S
}
[lib.rs\npub mod tree + pub use] as L
[contract::ToolError（T-14）] as E
L --> M
M --> T
Q --> R
Q --> T
P --> Q
A --> P
A --> S
G --> Q
G --> S
S --> T
T --> E
@enduml
```

| # | 文件（相对 `crates/sc-tools/`） | 动作 | 职责 | 预算 |
| --- | --- | --- | --- | --- |
| M-1 | `src/lib.rs` | 追加 **4** 行 | `pub mod tree;` + `pub use tree::{...}`（只导出 4 入口 + `TREE_CONTRACT_VERSION` + `View`/`Outcome`/`TreeError`；其余经 `sc_tools::tree::*` 访问） | +4 |
| M-2 | `src/tree/mod.rs` | 新增 | re-export、`TREE_CONTRACT_VERSION`、默认值、模块级 `//!` | 20 |
| M-3 | `src/tree/types.rs` | 新增 | 25 个公开类型（7 枚举）+ `Default` + `as_str` | 112 |
| M-4 | `src/tree/rules.rs` | 新增 | 上限 9、默认 4、排序键 4、`TreeErrorCode` 15、`title_key` | 48 |
| M-5 | `src/tree/query.rs` | 新增 | `validate` 10 步、索引、full/subtree/path、全序、截断 | 74 |
| M-6 | `src/tree/plan.rs` | 新增 | 参数校验、父/深度/ID/重复链接/标题、计划装配 | 70 |
| M-7 | `src/tree/attach.rs` | 新增 | 版本绑定、计划完整性、快照先建、应用、后置校验 | 68 |
| M-8 | `src/tree/reorg.rs` | 新增 | move/merge、环/深度、后代 path 重算、幂等 no-op | 60 |
| M-9 | `src/tree/snapshot.rs` | 新增 | `TreeSnapshot` 单份 `Arc`、`tree_undo` CAS | 34 |
| **合计（T-18 新增 src）** | | | | **490 ≤ 500** |

> **预算纪律**：超支只能在**同文件内**压缩（`#[rustfmt::skip]` 单行结构体、合并同构分支、删临时变量、把逐条 `///` 降为模块级说明），不得把业务塞进 `mod.rs`/`lib.rs`，不得删断言；实测 >500 即按 TR-E-66/TR-A-13 判**未通过**（T-15 `src 621>450`、T-17 `tests 563>420` 为先例）。

**性能落点（TR-E-01）**：`tree_query` 对 10,000 节点全树——一次 O(n log n) 建索引 + O(n log n) 排序，不做逐节点父链重算（`path` 已校验，直接用它做深度与祖先判定）；`tree_plan_attach` 50 节点 + 5 步——O((n+k) log n)；`tree_attach` 10,000 + 200——O(n log n + k log n)；`tree_reorg` 同上，move 只重算受影响子树。

### 2.1.3 实现设计文档

**（a）无状态、幂等、无部分输出**：①无 `static mut`/`OnceLock`/`lazy_static`，工作结构全部局部构造、不跨调用缓存（TR-E-13）；②同入参 + 同注入 ID/版本 → 四个 `Outcome` 的 `Debug` 逐字节相同（TR-E-04）；③`Err` 只构造 `ToolError`，工作副本全部丢弃（TR-E-43/57）；④业务路径不读时钟，计时仅 `tr_perf_*`（TR-E-03）；⑤入参只借用，不排序、不改写 `path`、不追加链接（TR-E-60）。

**（b）全树校验顺序（契约的一部分，首错即返）**

| 序 | 检查 | 失败码 | `field` | `limit` | 适用 |
| --- | --- | --- | --- | --- | --- |
| V-1 | 工具参数（见 V-Q/V-P/V-A/V-R） | `tree.invalid_option` | 参数名 | 见 §2.6.1 | 四工具 |
| V-2 | `nodes ≤10,000`、`links ≤20,000`、`edges ≤20,000` | `tree.limit_exceeded` | `nodes`/`links`/`edges` | 10000/20000 | 四工具 |
| V-3 | 节点字段：`node_id` 1–128、`title` trim 后 1–200、`depth ∈1..=32`、`path` 非空且 `len==depth` | `tree.invalid_value` | 字段名 | 128/200/32 | 四工具 |
| V-4 | `node_id` 全树唯一 | `tree.duplicate_node_id` | `node_id` | — | 四工具 |
| V-5 | `parent_id` 存在且 `≠ node_id`；根（`None`）`depth==1` 且 `path.len()==1` | `tree.parent_missing`/`tree.self_parent`/`tree.path_mismatch` | `parent_id`/`node_id`/`path` | — | 四工具 |
| V-6 | 沿父链上溯 ≤33 步无重复 → 无环；实深 ≤32 | `tree.cycle_detected`/`tree.depth_exceeded` | `node_id`/`depth` | 32 | 四工具 |
| V-7 | `path` 逐元素等于父链反序、首元素为根、末元素为自身、相邻父子 | `tree.path_mismatch` | `path` | — | 四工具 |
| V-8 | 同父下 `title_key` 唯一 | `tree.duplicate_sibling_title` | `title` | — | 四工具 |
| V-9 | 链接：`node_id` 存在、`kp_id` 1–128、`(node_id,kp_id)` 唯一 | `tree.node_missing`/`tree.invalid_value`/`tree.duplicate_link` | `node_id`/`kp_id` | 128 | 四工具 |
| V-10 | 边：两端存在、`edge_kind` 两值、无自环 | `tree.node_missing`/`tree.invalid_value`/`tree.cycle_detected` | `from_node`/`to_node`/`edge_kind` | — | 四工具 |

**工具专属参数（V-1 展开）**

| 工具 | 检查 | 失败码 / `field` |
| --- | --- | --- |
| `tree_query` | `kind` 三值；`kind≠Full ⇒ node_id` 必填；`max_depth ∈1..=32`；`max_nodes ∈1..=2,000` | `invalid_option` / `kind`/`node_id`/`max_depth`/`max_nodes` |
| `tree_plan_attach` | `items.len() ∈1..=200`；`create_root` 布尔（类型层）；`items` 每项 `kp_id/new_node_id/title` 非空 | `invalid_option`/`invalid_value` |
| `tree_attach` | `plan.steps.len() ∈1..=200`；`plan.tree_version` 存在 | `invalid_option`/`plan_invalid` |
| `tree_reorg` | `ops.len() ∈1..=200`；每个 `ReorgOp` 变体封闭 | `invalid_option`/`kind` |

**（c）执行时序（事务边界 = 单次调用）**

```plantuml
@startuml
start
:V-1…V-10 校验 View;
if (view 非法?) then (是) :Err(ToolError); stop
endif
if (plan.tree_version ≠ args.tree_version?) then (是) :Err(tree.plan_stale); stop
endif
:计划完整性（seq 连续/ID 未占用/path·depth 可复算）;
if (篡改?) then (是) :Err(tree.plan_invalid / path_mismatch / duplicate_node_id); stop
endif
:构造 TreeSnapshot（变更前 nodes/links/edges/version）;
:工作副本 = 入参 clone（排序后）;
:按 seq 应用：append 新节点 + append 链接;
:后置全树校验（ID/环/深度/标题/规模）;
if (后置失败?) then (是) :Err（丢弃副本与快照）; stop
endif
:装配 AttachResult（nodes/links/edges/added_ids/snapshot/undo/stats）;
stop
@enduml
```

**为什么「先快照、后改副本」而不是「改一半回滚」**：所有写只落在局部 `Vec`，快照在任何写之前完成；任一步 `Err` 直接返回、副本释放。这样「半成功」在类型上不可表示（TR-E-43），也避免反向动作污染。

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 分类 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `tree_query` / `tree_plan_attach` / `tree_attach` / `tree_reorg` | 入口 | 稳定（`TREE_CONTRACT_VERSION=1`） | 同步；无副作用；无全局状态 |
| `tree_undo` | 撤销入口 | 稳定 | 只消费句柄一次；非第五个工具 |
| `View` / `Node` / `NodeId` / `KpNodeLink` / `Edge` | 输入值类型 | 稳定 | 新增字段须可选且有默认值（TR-E-12） |
| `TreeQuery` / `QueryKind` / `EdgeKind` / `PlanAttachArgs` / `AttachArgs` / `ReorgArgs` / `ReorgOp` | 输入值类型 | 稳定 | 枚举不加 `#[non_exhaustive]` |
| `QueryResult` / `AttachPlan` / `PlanAction` / `AttachResult` / `ReorgResult` / `UndoResult` | 输出 | 稳定 | 与 `Err` 互斥 |
| `TreeSnapshot` / `UndoHandle` / `Outcome<T>` | 输出 | 稳定 | 快照 6 字段封闭；`UndoHandle` 字段私有 |
| `TreeError` / `TreeErrorCode` | 错误 | 稳定 | 类型别名 + 15 个常量，**不新增枚举** |

**命名对照（全文统一，TR-E 术语不变）**

| 需求规格 §2 / §1.2 | 本方案 Rust 名 | 说明 |
| --- | --- | --- |
| `TreeView` | `View`（`pub type TreeView = View;`） | 只读投影，4 字段 |
| `TreeNodeView` | `Node`（`pub type TreeNodeView = Node;`） | 6 字段 |
| `QueryArgs` | `TreeQuery` | 3 模式 + 范围上限 |
| `AttachStep` | `PlanAction` | 8 字段 |
| `EdgeRef` | `Edge` | 3 字段（`from_node`/`to_node`/`edge_kind`） |
| `ToolError` | `TreeError`（`pub type TreeError = ToolError;`） | 不定义第二套错误结构 |
| `tree.*` 码 | `TreeErrorCode`（关联常量） | 15 个 `&'static str` |

**变更策略**：新增可选字段 → 保持主版本并登记默认值；删字段、改枚举语义、改校验顺序或失败码 → 升主版本并回写 `spec.md`。

### 2.2.2 接口清单

**I-1 输入投影**

```rust
pub type NodeId = String;              // 1..=128；调用方注入，不生成
pub struct Node { pub node_id: NodeId, pub parent_id: Option<NodeId>, pub title: String,
                  pub path: Vec<NodeId>, pub depth: u32, pub order_key: i64 }   // 6 字段
pub struct KpNodeLink { pub node_id: NodeId, pub kp_id: String }                 // 2 字段
pub enum EdgeKind { Prerequisite, Related }
pub struct Edge { pub from_node: NodeId, pub to_node: NodeId, pub edge_kind: EdgeKind }
pub struct View { pub tree_version: u64, pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>,
                  pub edges: Vec<Edge> }                                        // 4 字段
pub type TreeView = View;
pub type TreeNodeView = Node;
```

- **业务**：`View` 是调用方提供的只读树投影，本组件**不构造、不落库、不暴露可变句柄**（TR-E-15/TR-Q-12）。
- **前置**：V-2…V-10。**后置**：入参不被修改（不排序、不改 `path`、不追加链接，TR-E-60）。
- **异常**：V-2…V-10 的 9 个 `tree.*` 码。

**I-2 查询参数与结果**

```rust
pub enum QueryKind { Full, Subtree, Path }
pub struct TreeQuery { pub kind: QueryKind, pub node_id: Option<NodeId>,
                       pub max_depth: u32, pub max_nodes: usize }
impl Default for TreeQuery { /* Full / None / 32 / 200 */ }
pub struct QueryStats { pub nodes_in: usize, pub nodes_out: usize, pub links_out: usize }
pub struct QueryResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>,
                         pub kind: QueryKind, pub truncated: bool, pub stats: QueryStats }  // 5 字段
```

- **后置**：`nodes` 按 `(depth, order_key, node_id)`；`links` 按 `(node_id, kp_id)`；`nodes.len() ≤ max_nodes`；`Path` → `nodes.len()==depth`、`truncated=false`；`Full` → `truncated = nodes_in > max_nodes`。
- **示例**：`let r = tree_query(&view, &TreeQuery::default());`（结果在 `Outcome::Ok` 内）。

**I-3 计划输入与输出**

```rust
pub struct AttachItem { pub kp_id: String, pub parent_node_id: Option<NodeId>,
                        pub new_node_id: NodeId, pub title: String, pub order_key: i64 }
pub struct PlanAttachArgs { pub tree_version: u64, pub plan_id: u64,
                            pub items: Vec<AttachItem>, pub create_root: bool }
pub struct PlanAction { pub seq: u32, pub kp_id: String, pub parent_node_id: Option<NodeId>,
                        pub new_node_id: NodeId, pub title: String, pub order_key: i64,
                        pub path: Vec<NodeId>, pub depth: u32 }                  // 8 字段
pub struct PlanStats { pub items_in: usize, pub steps_out: usize,
                       pub new_nodes_out: usize, pub max_depth_after: u32 }
pub struct AttachPlan { pub plan_id: u64, pub tree_version: u64, pub steps: Vec<PlanAction>,
                        pub new_nodes: Vec<Node>, pub stats: PlanStats, pub truncated: bool }
```

- **业务**：`tree_plan_attach` 只读；`steps` 按入参顺序（`seq` 0 基连续）；`new_nodes` 按 `(depth, order_key, new_node_id)` 升序（TR-E-36）。
- **后置**：`plan.tree_version == args.tree_version`；`steps.len()==new_nodes.len()`；`truncated=false`；**不建快照**（TR-E-30）。

**I-4 执行输入与结果**

```rust
pub struct AttachArgs { pub tree_version: u64, pub snapshot_id: u64 }
pub struct AttachStats { pub nodes_in: usize, pub nodes_out: usize, pub links_in: usize,
                         pub links_out: usize, pub steps_in: usize,
                         pub nodes_delta: usize, pub links_delta: usize, pub path_changed: usize }
pub struct AttachResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>,
                          pub added_node_ids: Vec<NodeId>, pub added_link_count: usize,
                          pub snapshot: Arc<TreeSnapshot>, pub undo: UndoHandle,
                          pub stats: AttachStats, pub truncated: bool }          // 9 字段
```

- **前置**：V-1…V-10 + 计划完整性（seq 连续、步数与 `new_nodes` 一致、`new_node_id` 未占用、`path`/`depth` 可复算）。**后置**：既有节点 6 字段不变（TR-E-40）；`added_node_ids` 按字节序；`added_link_count ≤ steps.len()`（TR-E-41/42）。
- **异常**：`plan_stale`/`plan_invalid`/`path_mismatch`/`duplicate_node_id`/`duplicate_sibling_title`/`depth_exceeded`。

**I-5 重组输入与结果**

```rust
pub enum ReorgOp {
    Move { node_id: NodeId, new_parent_id: Option<NodeId>, order_key: Option<i64> },
    Merge { source_node_id: NodeId, target_node_id: NodeId },
}
pub struct ReorgArgs { pub tree_version: u64, pub snapshot_id: u64, pub ops: Vec<ReorgOp> }
pub struct ReorgStats { pub ops_in: usize, pub nodes_delta: isize,
                        pub links_delta: isize, pub path_changed: usize }
pub struct ReorgResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>,
                         pub moved_node_ids: Vec<NodeId>, pub merged_node_ids: Vec<NodeId>,
                         pub same_state: bool, pub snapshot: Option<Arc<TreeSnapshot>>,
                         pub undo: Option<UndoHandle>, pub stats: ReorgStats }
```

- **后置**：`moved_node_ids`/`merged_node_ids` 字节序升序；`same_state=true ⇒ snapshot=None && undo=None`（TR-E-53）；首次成功 `same_state=false` 且必有快照/句柄。

**I-6 快照与撤销**

```rust
pub struct TreeSnapshot { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>, pub edges: Vec<Edge>,
                          pub tree_version: u64, pub contract_version: u32,
                          pub snapshot_id: u64 }                                 // 6 字段
pub struct UndoHandle { /* 私有：snapshot: Arc<TreeSnapshot>, consumed: AtomicBool */ }
// 对外仅提供只读访问器 `snapshot_id() -> u64`（spec §6.5-6「仅含 snapshot_id」）
pub struct UndoResult { pub nodes: Vec<Node>, pub links: Vec<KpNodeLink>,
                        pub edges: Vec<Edge>, pub tree_version: u64 }
```

- **业务**：`snapshot` 与 `undo` 共享**同一** `Arc<TreeSnapshot>`（分配 1 份）；`UndoResult` 由快照 clone 四字段 → 与快照逐字节相等（TR-E-45）。
- **后置**：首次 `Ok`；后续恒 `Err(tree.undo_exhausted)` 且状态不变（TR-E-46/47）。

**I-7 入口与契约版本**

```rust
pub type TreeError = crate::ToolError;
pub enum Outcome<T> { Ok(T), Err(TreeError) }
pub struct TreeErrorCode;   // 15 个 &'static str 关联常量（§2.6.1）
pub const TREE_CONTRACT_VERSION: u32 = 1;

pub fn tree_query(view: &View, query: &TreeQuery) -> Outcome<QueryResult>;
pub fn tree_plan_attach(view: &View, args: &PlanAttachArgs) -> Outcome<AttachPlan>;
pub fn tree_attach(view: &View, plan: &AttachPlan, args: &AttachArgs) -> Outcome<AttachResult>;
pub fn tree_reorg(view: &View, args: &ReorgArgs) -> Outcome<ReorgResult>;
pub fn tree_undo(handle: &UndoHandle) -> Outcome<UndoResult>;
```

**公开契约文档（TR-E-11）**：每个公共项须写 `///`，并声明「副作用/幂等/失败是否产生部分输出/是否持有全局状态」——`tree_query`：无副作用、幂等、无部分输出、不持有；`tree_plan_attach`：无副作用、幂等、无部分输出、不持有；`tree_attach`：只写内存副本、幂等、无部分输出、不持有；`tree_reorg`：同上、无变更时 `same_state=true`；`tree_undo`：只消费句柄、非幂等（二次 `Err`）、无部分输出、不持有。

## 2.3 数据模型

### 2.3.1 设计目标

1. 结果与错误类型层互斥，`Err` 不携带节点/链接/计划/快照/统计（TR-E-57）。
2. `Node` 6 字段、`KpNodeLink` 2 字段、`PlanAction` 8 字段、`QueryResult` 5 字段、`AttachResult` 9 字段、`TreeSnapshot` 6 字段封闭（TR-E-31/44/55）。
3. 快照分配恰 1 份、引用 2 处（结果 + 句柄），无历史快照链（TR-E-06）。
4. 遍历顺序全部由显式全序决定，不依赖哈希序/插入序（TR-E-27/56）。
5. 值全部在单次调用内构造/释放；无全局状态、无持久化、无外部句柄（TR-E-08/61）。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0
class View { tree_version  nodes  links  edges }
class Node { node_id  parent_id  title  path  depth  order_key }
class KpNodeLink { node_id  kp_id }
class Edge { from_node  to_node  edge_kind }
class TreeQuery { kind  node_id  max_depth  max_nodes }
class AttachPlan { plan_id  tree_version  steps  new_nodes  stats  truncated }
class PlanAction { seq  kp_id  parent_node_id  new_node_id  title  order_key  path  depth }
class TreeSnapshot { nodes  links  edges  tree_version  contract_version  snapshot_id }
class UndoHandle { snapshot  consumed }
class Outcome <<enum>> { Ok(T)  Err(TreeError) }
View *-- "0..10000" Node
View *-- "0..20000" KpNodeLink
View *-- "0..20000" Edge
AttachPlan *-- "1..200" PlanAction
Outcome --> AttachPlan : Ok 1
Outcome --> TreeSnapshot : Ok 1
UndoHandle ..> TreeSnapshot : 共享同一 Arc
@enduml
```

| 结构 | 关键约束 | 生命周期 |
| --- | --- | --- |
| `View` / `Node` / `KpNodeLink` / `Edge` | 见 §2.1.3 V-2…V-10；入参借用不复制整包 | 借用入参；快照内 clone 一次 |
| `PlanAction` | 8 字段；`seq` 0 基连续；`path.len()==depth` | 随 `AttachPlan` |
| `TreeSnapshot` | 6 字段；`nodes/links/edges/version` 为变更前值；`contract_version=1` | `Arc` 单份，随结果与句柄 |
| `UndoHandle` | `consumed: AtomicBool` 初始 `false`；drop 即释放 | 随结果 |
| `AttachResult` | 9 字段；`added_node_ids` 字节序；`snapshot`/`undo` 共享同一 `Arc` | 单次调用内装配 |

**内存测算（10,000 节点 + 20,000 链接 + 200 步）**：工作副本 `nodes` ≈1.6 MiB、`links` ≈1.0 MiB；快照同量 1 份 ≈2.6 MiB；计划/结果索引 ≈0.3 MiB → **峰值额外 ≈4.5 MiB ≤ 8 MiB**（TR-E-06）。三条边界：①快照只在 `tree_attach`/`tree_reorg` 成功路径构造一次；②不 clone 入参两次（先校验、后单次 clone）；③不建 10,000×200 矩阵。
## 2.4 算法

### 2.4.1 索引与全序（四工具共用）

| 索引 | 构造 | 用途 | 复杂度 |
| --- | --- | --- | --- |
| `by_id: BTreeMap<&str, &Node>` | 一次遍历 `nodes` | 父存在、节点查找、ID 唯一 | O(n log n) |
| `children: BTreeMap<Option<&str>, Vec<&Node>>` | 一次遍历后按 `(order_key, node_id)` 排序 | 子树 DFS、同级标题、图输出 | O(n log n) |
| `link_set: BTreeSet<(&str,&str)>` | 一次遍历 `links` | `(node_id,kp_id)` 唯一、重复挂接 | O(m log m) |

**全序（TR-E-27/56，禁止哈希序/插入序）**：`nodes` 按 `(depth, order_key, node_id)`；`links` 按 `(node_id, kp_id)`；`edges` 按 `(from_node, to_node, edge_kind)`；`PlanAction` 按 `seq`；`added_node_ids`/`moved_node_ids`/`merged_node_ids` 按 UTF-8 字节序。排序键全部登记在 `rules.rs`，用例只读一次全表（TR-E-10）。

### 2.4.2 查询（三模式）

| 模式 | 节点集合 | 展开方式 | 截断 | `truncated` |
| --- | --- | --- | --- | --- |
| `Full` | 全部 `nodes` | 直接全序排序 | 取前 `max_nodes` | `nodes_in > max_nodes` |
| `Subtree(id)` | `id` 及其全部后代（含自身） | 从 `id` 沿 `children` DFS，只展开相对深度 ≤ `max_depth` | 取前 `max_nodes`（稳定全序） | 有节点被裁剪/超深裁剪 |
| `Path(id)` | 根→`id` 的 1 条序列 | 沿 `parent_id` 上溯至根后反转 | 不截断（`len=depth ≤32`） | `false` |

**判定顺序**：①`validate(view)`；②`kind` 分支；③`Subtree`/`Path` 的 `node_id` 不在 `by_id` → `tree.node_missing`（**不返回空结果**，TR-E-28）；④`Path` 上溯步数 >32 → `tree.depth_exceeded`（脏数据兜底，不截断冒充完整）；⑤links 过滤为 `node_id ∈ 结果节点集`；⑥装配 `QueryStats{nodes_in, nodes_out, links_out}`。

**`Full` 传 `node_id`**：忽略该字段、不报错（登记 §2.10 D-18-04，spec §5.2 异常①已给宽松口径）。**`max_depth` 语义**：`Subtree` 下为相对查询根的展开层数；`Full`/`Path` 只做参数合法性校验，不裁剪（D-18-05）。

**只读**：不 clone 入参、不改 `View`、不生成快照/句柄/文件（TR-E-26）。

### 2.4.3 计划（`tree_plan_attach`）

**逐条判定（`seq` = 入参下标，0 基）**

| 序 | 检查 | 失败码 | `field` |
| --- | --- | --- | --- |
| P-1 | `items.len() ∈1..=200`；`create_root` 为布尔（类型层） | `invalid_option` | `items`/`create_root` |
| P-2 | `attach_items` 每项 `kp_id`/`new_node_id` 1–128、`title` trim 后 1–200 | `invalid_value` | `kp_id`/`new_node_id`/`title` |
| P-3 | `new_node_id` 不在既有 `nodes`、计划内不重复 | `duplicate_node_id` | `new_node_id` |
| P-4 | `parent_node_id`：`Some` 存在且 ≠ 自身；`None` 仅 `create_root=true` 且树空 | `parent_missing`/`self_parent`/`invalid_option` | `parent_node_id`/`create_root` |
| P-5 | 父为本批新增节点时，必须在该步之前已定义（父前于子） | `plan_invalid` | `attach_items` |
| P-6 | 推导 `depth = parent.depth+1`（根 1）≤32；`path = parent.path ++ [id]`（根 `[id]`） | `depth_exceeded`/`path_mismatch` | `depth`/`path` |
| P-7 | `(parent_node_id, kp_id)` 不在既有 `link_set`、计划内不重复；不同父可同 `kp_id` | `duplicate_link` | `kp_id` |
| P-8 | 同父下 `title_key` 与既有子节点不冲突、计划内不冲突 | `duplicate_sibling_title` | `title` |
| P-9 | `steps ≤200`、`nodes.len()+steps.len() ≤10,000`、`max_depth_after ≤32` | `limit_exceeded` | `steps`/`nodes`/`depth` |
| P-10 | 输出：`steps` 按 `seq`、`new_nodes` 按 `(depth, order_key, new_node_id)` | — | — |

**`create_root` 口径（TR-Q-14）**：空树 + `true` → 允许 `parent_node_id=None`，草稿 `path=[new_node_id]`、`depth=1`；非空树 + `true` → `invalid_option`（不允许第二个根，E-18 异常③）。

**计划绑定版本**：`AttachPlan.tree_version = args.tree_version` 原样写入，不比较（比较发生在 `tree_attach`）；`plan_id` 原样回显（TR-E-33/35/36）。

**RT-07 计划演算（50 节点 + 5 步）**

| `seq` | `kp_id` | `parent_node_id` | `new_node_id` | `depth` | `path` |
| --- | --- | --- | --- | --- | --- |
| 0 | `k-001` | `n-004`（第 3 层） | `n-051` | 4 | `n-001 > n-002 > n-004 > n-051` |
| 1 | `k-002` | `n-009` | `n-052` | 4 | `n-001 > n-005 > n-009 > n-052` |
| 2 | `k-003` | `n-014` | `n-053` | 4 | `n-002 > n-006 > n-014 > n-053` |
| 3 | `k-004` | `n-027` | `n-054` | 4 | `n-003 > n-010 > n-027 > n-054` |
| 4 | `k-005` | `n-040` | `n-055` | 4 | `n-003 > n-011 > n-040 > n-055` |

结果：`steps=5`、`new_nodes=5`、`max_depth_after=4`、`truncated=false`；树摘要前后逐字节不变（TR-E-30）。

### 2.4.4 执行（`tree_attach`）

**计划完整性（TR-E-39，任何一项失败 → 零改动）**：①`steps.len()` 与 `new_nodes.len()` 相等且均 ∈1..=200；②`seq == 0..n` 连续；③每个 `new_node_id` 不在当前 `by_id`；④`parent_node_id` 存在（或 `None` 且 `create_root` 语义成立）；⑤`path == parent.path ++ [new_node_id]`、`depth == parent.depth+1`；⑥`title`/`kp_id` 字段合法。违反分别 `plan_invalid`/`duplicate_node_id`/`path_mismatch`/`invalid_value`。

**应用顺序（确定性）**：按 `seq` 升序逐条 `push` 新节点到 `nodes_after`、`push` 链接到 `links_after`；因 P-5 保证父前于子，不需要二次拓扑排序。`edges` 不因 attach 改变（原样排序输出）。

**后置全树校验**：节点数 ≤10,000、`node_id` 唯一、无环、深度 ≤32、同父 `title_key` 唯一；任一失败 → `Err` 并**丢弃**工作副本与快照（TR-E-42/43）。

**结果装配**：`nodes` 按全序、`links` 按全序、`edges` 按全序；`added_node_ids = steps.map(new_node_id)` 字节序；`added_link_count = 去重后的新链接数`（≤ `steps.len()`）；`stats.nodes_delta = steps.len()`、`links_delta = added_link_count`；`path_changed = 0`（既有节点不变）。

### 2.4.5 重组（`tree_reorg`）

**move 语义（TR-E-49）**

| 步 | 动作 | 可复算 |
| --- | --- | --- |
| M-1 | `node_id` 存在、`new_parent_id` 存在或 `None` | `by_id` 查找 |
| M-2 | `new_parent_id == node_id` 或 `new_parent.path.contains(node_id)` → 环 | `cycle_detected, field="new_parent_id"` |
| M-3 | 新深度 = `new_parent.depth+1`（根 1）；子树高度 = `max(后代.path.len()) - node.path.len()` | 新最大深度 ≤32 否则 `depth_exceeded, limit=32` |
| M-4 | 改 `parent_id`/`order_key`（`None` 表示保留原值） | — |
| M-5 | 对 `node` 及全部后代重算 `path = 新父.path ++ [自身]`、`depth = path.len()` | 逐层下推 |
| M-6 | 不变：`node_id`/`title`/链接 | — |

**merge 语义（TR-E-50，TR-Q-05）**

| 步 | 动作 | 可复算 |
| --- | --- | --- |
| G-1 | 源/目标存在且 `source ≠ target` | `node_missing`/`invalid_option` |
| G-2 | 目标不得在源子树内（否则成环） | `cycle_detected, field="target_node_id"` |
| G-3 | 源链接 `(source,kp)` → `(target,kp)`；目标已有同 `kp_id` → 丢弃该条（去重） | `links_delta = 新增去重后的净条数（≤0）` |
| G-4 | 源的子节点 `parent_id` 改为 `target`，重算其子树 `path`/`depth` | `path_changed += 迁移子树节点数` |
| G-5 | 源节点保留、链接清零、`parent_id`/`path`/`depth`/`title` 不变 | `nodes_delta=0` |
| G-6 | 合并后全树校验（含同级标题）：目标下 `title_key` 冲突 → `duplicate_sibling_title` | 整批失败、零改动 |

**幂等 no-op（TR-E-53）**：逐 op 计算「是否产生状态差异」——move 差异 = `parent_id != new_parent || order_key != new_order`；merge 差异 = 源仍有链接或子节点可迁移。全部 op 无差异 → `Ok(ReorgResult{same_state:true, snapshot:None, undo:None, nodes_delta:0, path_changed:0})`，**不建快照**；存在差异 → 先快照后应用、`same_state=false`。同 ops 连续两次：第 1 次 `false`、第 2 次 `true` 且 `snapshot_out=0`。

**版本与撤销（TR-E-54）**：`args.tree_version != view.tree_version` → `tree.plan_stale`、零改动；成功 → 快照 + `undo`；`tree_undo` 单次生效、二次 `undo_exhausted`。

### 2.4.6 可复算表（用例逐条复算）

| # | 量 | 公式 | 用例 |
| --- | --- | --- | --- |
| C1 | 查询节点数 | `Full: min(n, max_nodes)`；`Subtree: min(|desc|, max_nodes)`；`Path: depth` | #7–#11 |
| C2 | 查询截断 | `truncated = 存在节点被裁剪` | #11 |
| C3 | 计划深度 | `depth(s) = parent.depth + 1`（根 1） | #13/#14 |
| C4 | 计划 path | `path(s) = parent.path ++ [new_node_id]` | #13/#20 |
| C5 | 计划规模 | `steps ≤200`、`n + steps ≤10,000`、`max_depth_after ≤32` | #16 |
| C6 | 执行增量 | `nodes_delta = steps.len()`；`links_delta = 唯一 (new_node_id,kp_id) 数` | #18/#21 |
| C7 | 既有不变 | 50 个既有 ID 的 6 字段摘要 `unchanged=50` | #19 |
| C8 | move 路径 | 受影响节点 `path_changed = |子树|`；`Δdepth = 新父.depth+1 − 原.depth` | #28 |
| C9 | merge 链接 | 目标链接数 = `|目标原有 ∪ 源 (改为 target)|`；源链接 0 | #29 |
| C10 | 撤销等值 | `UndoResult{nodes,links,edges,tree_version} == TreeSnapshot 前四字段` | #25 |

## 2.5 快照与撤销

### 2.5.1 快照六元（TR-E-44）

| 字段 | 内容 | 来源 | 排序/边界 |
| --- | --- | --- | --- |
| `nodes` | 变更前全部节点 | 入参 `view.nodes` clone（全序） | `(depth, order_key, node_id)`；≤10,000 |
| `links` | 变更前全部链接 | `view.links` clone | `(node_id, kp_id)`；≤20,000 |
| `edges` | 变更前全部边 | `view.edges` clone | `(from_node, to_node, edge_kind)`；≤20,000 |
| `tree_version` | 变更前版本 | `view.tree_version` | 调用方注入 |
| `contract_version` | `TREE_CONTRACT_VERSION` | 常量 | 恒 1 |
| `snapshot_id` | 调用方注入 `u64` | `AttachArgs`/`ReorgArgs` | 回显；不参与结构 |

**不含**：计划、`PlanAction`、Kp 定义、来源 URL、模型字段、时间戳、`content_hash`（TR-E-44/61）。

### 2.5.2 ID 注入与内存边界

- `tree_version`/`plan_id`/`snapshot_id`：全部调用方注入，本组件不生成、不推导、不读时钟（TR-Q-08/09、TR-E-03）。
- `node_id`/`kp_id`：全由调用方提供；不生成 `NodeId::new`/`KpId::new`/ULID/`content_hash`（TR-E-61）。工具侧 `NodeId` 是 `String` 别名，**不是** `sc-core::id::NodeId`。
- 分配份数：`Arc<TreeSnapshot>` **恰 1 份**，`AttachResult.snapshot` 与 `UndoHandle.snapshot` 各持 1 个引用（`strong_count ≤2`），无历史链（TR-E-06）。
- 同一 `snapshot_id` 连续两次调用 → 各自独立快照，不关联历史、不视为错误（spec §5.4 异常②）。

### 2.5.3 撤销语义（首次 / 二次 / 并发）

| 场景 | 判定 | 返回 | 数据状态 |
| --- | --- | --- | --- |
| 首次撤销 | `consumed.compare_exchange(false,true,SeqCst,SeqCst)` 成功 | `Ok(UndoResult)` = 快照前四字段 | 回退到快照 |
| 二次撤销 | 交换失败 | `Err(tree.undo_exhausted)` | **不变**（不重复回滚、不产生反向动作） |
| 2 线程并发 | 恰 1 个交换成功 | 1 个 `Ok` + 1 个 `Err` | 等于快照一次 |
| 句柄已 drop | 类型层不可表示（字段私有） | — | 只能重新生成计划/重组取新句柄 |

**「快照缺失」不可表示**：`tree_undo` 唯一入参是 `UndoHandle`，内部必然携带 `Arc<TreeSnapshot>`；不存在「有句柄无快照」的构造路径。撤销**不重放**：只按快照内容返回，不回滚主表、不写 `decision_log`、不落库（TR-E-08）。

## 2.6 错误与降级

### 2.6.1 `tree.*` 15 码（封闭，`source=Tool`）

| 码（`TreeErrorCode`） | 触发条件 | `field` | `limit` | 输入样例 |
| --- | --- | --- | --- | --- |
| `INVALID_OPTION` | `kind` 非三值；`node_id` 缺失；`max_depth ∉1..=32`；`max_nodes ∉1..=2,000`；`items`/`ops` 空或 >200；非空树带 `create_root` | 参数名 | 32/2000/200 | `max_depth=33`、`kind=Search` |
| `INVALID_VALUE` | 标题空/超 200；`depth ∉1..=32`；`kp_id`/`node_id` 空或 >128；`edge_kind` 非两值 | 字段名 | 128/200/32 | `title=""`、`depth=0` |
| `DUPLICATE_NODE_ID` | `nodes` 内 `node_id` 重复；计划内 `new_node_id` 重复或与既有冲突 | `node_id` | — | 两条 `n-001` |
| `PARENT_MISSING` | `parent_id` 指向不存在节点；计划父不存在；`create_root=false` 时 `parent=None` | `parent_id` | — | `n-999` |
| `SELF_PARENT` | `parent_id == node_id`；计划 `parent == new_node_id` | `node_id` | — | 自引用 |
| `CYCLE_DETECTED` | 父链成环；边自环；move 移入自身/后代；merge 目标在源子树内 | `node_id`/`new_parent_id`/`target_node_id` | — | A↔B |
| `DEPTH_EXCEEDED` | 节点 `depth>32`；计划推导深度 >32；move 后受影响节点 >32 | `depth` | 32 | 32 层子树下移 |
| `PATH_MISMATCH` | `path` 长度 ≠ depth、首元素非根、末元素非自身、相邻非父子；计划 path 与推导不符 | `path` | — | 篡改 path |
| `DUPLICATE_SIBLING_TITLE` | 同父下 `title_key` 重复（既有/计划内/merge 后） | `title` | — | `Python` / `python` |
| `NODE_MISSING` | 查询 `node_id` 不存在；链接 `node_id` 不存在；转组/边端点不存在 | `node_id`/`from_node`/`to_node` | — | `n-999` |
| `DUPLICATE_LINK` | `(node_id,kp_id)` 重复（既有/计划内） | `kp_id` | — | 同父同 kp 两条 |
| `PLAN_STALE` | `plan.tree_version != args.tree_version`；reorg 版本不一致 | `tree_version` | — | 版本 +1/−1 |
| `PLAN_INVALID` | seq 不连续；步数与 `new_nodes` 不符；父前于子被违反；计划字段被篡改 | `plan`/`attach_items` | — | seq 跳号 |
| `LIMIT_EXCEEDED` | `nodes>10,000`；`links>20,000`；`edges>20,000`；`steps/ops>200` | `nodes`/`links`/`edges`/`steps` | 10000/20000/200 | 10,001 节点 |
| `UNDO_EXHAUSTED` | 句柄已消费（含并发失败者） | `snapshot_id` | — | 连续两次撤销 |

**纪律**：不新增 `tool.*`；不引用 `parse.*`/`image.*`/`ingest.*`/`idx.*`/`kpm.*`/`domain.*`（TR-E-22、§6.6-2）；`detail` 经 `clamp_detail`（≤32 Unicode 字符 + `…`），只写固定短语 + 字段名/数字，不写标题全文/定义/URL/堆栈（TR-E-09）。

### 2.6.2 降级与边界矩阵

| # | 场景 | 行为 | 标记 |
| --- | --- | --- | --- |
| 1 | 空树 + `tree_query` | `Ok`、`nodes=[]`、`links=[]`、`truncated=false` | — |
| 2 | 空树 + `tree_plan_attach` 且 `create_root=false` | `Err(parent_missing)` | — |
| 3 | 空树 + `create_root=true` | 计划 1 条根草稿（`depth=1`、`path=[id]`） | — |
| 4 | `node_id` 不存在 | `Err(node_missing)`，**不返回空结果** | — |
| 5 | 父越界/不存在 | `Err(parent_missing)`，无部分输出 | — |
| 6 | 深度 33（脏数据/计划/move） | `Err(depth_exceeded, limit=32)` | — |
| 7 | 环/自引用 | `Err(cycle_detected/self_parent)` | — |
| 8 | 重复 ID/链接/边 | `Err(duplicate_node_id/duplicate_link)` | — |
| 9 | 计划过期 | `Err(plan_stale)`、零改动、无快照 | — |
| 10 | 撤销越界 | `Err(undo_exhausted)`、状态不变 | — |
| 11 | 规模超限 | `Err(limit_exceeded)`（**拒绝，不截断**） | — |
| 12 | 查询超 `max_nodes` | 按稳定全序取前 N | `truncated=true` |
| 13 | 标题 >200 / `detail` >32 | 标题 `Err(invalid_value)`；`detail` 截断 | `detail` 只截断不置位 |
| 14 | 查询 `Full` 传 `node_id` | 忽略，不报错 | `truncated=false` |

**无 panic 面（TR-E-05）**：字符处理用 `chars().count()`/`char_indices()`；切片只用「第 n 个字符起始字节」；`src/tree/**` 内 `unwrap`/`expect`/`panic!`/`unreachable!` 命中 0；`as` 转换仅限已验证范围（`usize→u32` 前先钳位）。

## 2.7 测试设计

### 2.7.1 测试文件与预算（`tr_` 用例 **38**；`tests` 新增 **420 ≤ 420**）

| # | 文件 | 职责 | 预算 | 用例数 |
| --- | --- | --- | --- | --- |
| T-1 | `tests/support/tr.rs` | `node()`/`view()`/`query()`/`plan_args()` 构造器、`tr_digest()`、RT-07 夹具读取（`\|` 分隔行式） | 66 | — |
| T-2 | `tests/tree.rs` | 38 个用例（契约 3 / 查询 8 / 计划 6 / 执行 10 / 重组 6 / 降级不变 2 / 确定并发性能 3） | 353 | 38 |
| T-3 | `tests/support/mod.rs` | **仅追加 `pub mod tr;` 1 行** | +1 | — |
| — | **合计** | | **420 ≤ 420** | **38** |

**前缀与隔离（TR-E-62）**：全部用例 `tr_<能力>_<场景>`；过滤 `cargo test -p sc-tools tr_`；不改 `tl_`(33)/`tlk_`(29)/`kpm_`(30)。幂等/并发用 `format!("{outcome:?}")` 摘要（沿用 T-14 `D-07`，不引 `sha2`、不自写哈希）；夹具读取器只支持 `|` 分隔与 `#` 注释（无 `serde`）。

### 2.7.2 用例分配（38 例，`--list | grep -c '^tr_'` = 38 ≥24）

| # | 用例 | 条款/验收 | 关键断言 |
| --- | --- | --- | --- |
| 1 | `tr_limits_align_core` | E-16 / A-02 | 本地 `MAX_DEPTH=32`/`MAX_TREE_NODES=10_000`/`MAX_TITLE=200` 与 `sc-core` 逐值相等；`sc-core` 零 diff |
| 2 | `tr_rules_table_single_source` | E-10 / A-03 | `rules` 项数 ≤48；15 码/排序键/默认值一次读全；无夹具名/站点名 |
| 3 | `tr_contract_fields_closed` | E-22/55/57 / A-12 | `Node`=6、`KpNodeLink`=2、`PlanAction`=8、`QueryResult`=5、`AttachResult`=9、`TreeSnapshot`=6；`ToolName` 仍 3；`Err` 无部分输出 |
| 4 | `tr_empty_tree_query_and_root_plan` | E-18 / A-02/05 | 空树 query → `Ok(nodes=0)`；plan 无 `create_root` → `parent_missing`；带开关 → 1 条 `depth=1` 草稿 |
| 5 | `tr_duplicate_node_id_reject` | E-19 / A-02 | 两条 `n-001` → `duplicate_node_id`、`nodes_out=0` |
| 6 | `tr_invalid_fields_reject` | E-21 / A-02/09 | 4,000 字符标题、`depth=0`、`depth=33`、空 `kp_id`、重复链接 5/5 `Err` |
| 7 | `tr_query_full_tree_kind_closed` | E-23/26/27 / A-03 | 全树节点数 = `nodes_in`；`kind` 集合 ⊆ 三值；入参 `Debug` 前后一致 |
| 8 | `tr_query_subtree` | E-24 / A-03 | 三层夹具子树集合 = 手工集合（`set_eq=true`）；兄弟节点 0 条 |
| 9 | `tr_query_path` | E-25 / A-03 | 深度 4 → `path.len()=4`、首元素根、末元素目标 |
| 10 | `tr_query_node_missing` | E-28 / A-03/09 | 不存在 ID、空串 2/2 → `node_missing`，非空结果 |
| 11 | `tr_query_scope_limits` | E-17/29 / A-02/03 | `max_depth=33` → `invalid_option`；3,000 节点子树 + `max_nodes=200` → `nodes_out=200`、`truncated=true` |
| 12 | `tr_plan_readonly_inputs_immutable` | E-30/60 / A-04/12 | 计划前后 `View` 摘要一致；`snapshot_out=0`；入参未排序 |
| 13 | `tr_plan_steps_fields_closed` | E-31/33 / A-04/12 | 8 字段穷尽解构；`seq` 连续；`new_nodes` 按 `(depth,order_key,new_node_id)` |
| 14 | `tr_plan_depth_and_parent_reject` | E-20/32 / A-04/09 | 父不存在、父=自身、父深度 32 三组 3/3 `Err`、`steps_out=0` |
| 15 | `tr_plan_duplicate_link_reject` | E-34 / A-04/09 | 既有重复、计划内重复 → `duplicate_link`；不同父同 `kp_id` → `Ok` |
| 16 | `tr_plan_bound_to_tree_version` | E-35 / A-04/09 | 201 步、9,900+200 两组 → `limit_exceeded`；`plan.tree_version` 回显一致 |
| 17 | `tr_plan_deterministic_100` | E-36 / A-04/10 | 100 次单一摘要（`identical=true`）；`plan_id` 回显；`fs`/`redb` 命中 0 |
| 18 | `tr_attach_rt07_five_kps` | E-37/67 / A-05 | 新增集合 = `plan.new_nodes`；`added_node_ids` 5 个 |
| 19 | `tr_attach_keeps_existing_ids` | E-40/67 / A-05 | 既有 50 个 ID 的 6 字段摘要 `unchanged=50/50`；ID 交集 = 执行前集合 |
| 20 | `tr_attach_new_nodes_have_path` | E-41/67 / A-05 | 5/5 新节点 `path.len()==depth`、首元素为根、末元素为自身 |
| 21 | `tr_attach_delta_bounded` | E-42/67 / A-05 | `nodes_delta=5`、`links_delta=5`、全树 55、`cycle=0`、`duplicate_id=0`、深度 ≤32 |
| 22 | `tr_attach_plan_stale_reject` | E-38 / A-06/09 | 版本 +1/−1 两组 → `plan_stale`、`nodes_delta=0` |
| 23 | `tr_attach_plan_tampered_reject` | E-39 / A-06/09 | seq 跳号、步数不符、ID 已占用、path 篡改 4/4 `Err`、零改动 |
| 24 | `tr_attach_snapshot_before_change` | E-43/44 / A-07/12 | 快照 6 字段；`snapshot.nodes` = 执行前 50 节点；`snapshot_id` 回显；注入第 3 步失败 → 无半成品 |
| 25 | `tr_attach_undo_restore` | E-45 / A-07 | 撤销后 `nodes/links/edges/tree_version` 与快照逐字节相等（`restore_eq=true`） |
| 26 | `tr_attach_undo_twice_exhausted` | E-46 / A-07/09 | 第 1 次 `Ok`、第 2 次 `Err(undo_exhausted)`、第二次前后摘要一致 |
| 27 | `tr_attach_undo_concurrent_once` | E-47 / A-07/10 | 2 线程同撤 → 恰 1 `Ok`+1 `Err`、`double_rollback=0`、状态=快照 |
| 28 | `tr_reorg_move_recomputes_path` | E-48/49/54 / A-07/08 | 移动带 2 层子树 → 3 个 ID 不变、`path` 全更新、`depth` 各 −1；stale 1 例 |
| 29 | `tr_reorg_merge_links` | E-50 / A-08 | 源 2 链接 + 目标 1 链接 → 目标去重 3 条、源 0 条、`nodes_delta=0` |
| 30 | `tr_reorg_move_into_descendant_reject` | E-51 / A-08/09 | 移到自身、移到孙节点、A↔B 3/3 `cycle_detected`、结构摘要不变 |
| 31 | `tr_reorg_depth_exceeded_reject` | E-52 / A-08/09 | 32 层子树移入 1 层 → `depth_exceeded`、`nodes_delta=0`、`path_changed=0` |
| 32 | `tr_reorg_idempotent_noop` | E-53 / A-08 | 同 ops 两次：第 1 次 `same_state=false`、第 2 次 `true` 且 `snapshot_out=0` |
| 33 | `tr_reorg_stale_and_undo` | E-54 / A-07/08 | 版本不一致 → `plan_stale`；撤销等值；二次 `undo_exhausted` |
| 34 | `tr_degrade_limits_truncate_detail` | E-58/59/09 / A-09 | 3,000 子树/201 标题/4,000 `detail` 逐条命中；10,001 节点、20,001 链接、201 步 3/3 `limit_exceeded`；`detail ≤33` |
| 35 | `tr_no_id_hash_persist` | E-61/08 / A-12/14 | 全用例 `generated_ids=0`；`NodeId::new`/`Ulid`/`content_hash`/`redb`/`db.`/`Index::query` 命中 0 |
| 36 | `tr_determinism_100` | E-04 / A-10 | 100 次 → `runs=100 identical=true`（query + plan + attach + reorg 四路） |
| 37 | `tr_concurrency_8` | E-13 / A-10 | 8 线程 × 20 次与串行一致（`concurrency_identical=true`、`panic_count=0`） |
| 38 | `tr_perf_budget_and_memory`（`#[ignore]`） | E-01/06 / A-11 | 四项 `p95_ms ≤30/10/60/60`；`peak_extra_mib ≤8`；`snapshots_held ≤1`；`oom=false` |

> 计数口径：`--list | grep -c '^tr_'` = **38**（含 1 `#[ignore]`），非 ignore **37 ≥ 24**。`tl_` 仍 33、`tlk_` 仍 29、`kpm_` 仍 30。

### 2.7.3 夹具（`fixtures/tree/rt07/`，实现期人工冻结、只读）

行式格式（`#` 注释、`|` 分隔、`path` 用 `>` 分隔），无 `serde`：

| 夹具 | 格式 | 内容 | 期望 |
| --- | --- | --- | --- |
| `tree.txt` | `node_id\|parent_id\|title\|path\|depth\|order_key` | 50 节点：3 根（互联网运营 / Python / 考研英语），各 1 根 + 4 二级 + 12 三级 ×3 ≈50；`n-001…n-050`；`path`/`depth`/`order_key` 按 `sc-core` 规则填满 | 结构合法：无环、深度 ≤3、同级 `title_key` 唯一 |
| `attach.txt` | `kp_id\|new_node_id\|parent_node_id\|title\|order_key` | 5 行：`k-001…k-005`、`n-051…n-055`、父指向第 3 层 5 个不同节点 | 5 步计划；父均存在、`depth=4 ≤32` |
| `expected.txt` | `key=value` 行 | `nodes=55`、`links_added=5`、`new_path=n-051:n-001>n-002>n-004>n-051`…（5 行） | 与实现输出逐条相等 |

**冻结节律（TR-E-65）**：夹具为实现期一次性人工交付物，测试只读；`git status --short fixtures/` 在测试前后一致；不得由被测实现生成期望树、不得为凑断言改夹具/深度上限（RT-07 判定纪律）。

### 2.7.4 RT-07 断言映射与证据口径

| RT 口径 | 断言 | 用例 |
| --- | --- | --- |
| RT-07「已有节点 ID 全部不变」 | `nodes_before.id ∩ nodes_after.id == nodes_before.id`（50/50）+ 6 字段摘要不变 | #19 |
| RT-07「新增节点有 `path`」 | 5/5 `path` 非空、`len==depth`、首元素为根、末元素为自身 | #20 |
| RT-07「总节点数增量 ≤5」 | `nodes_after − nodes_before == 5` 且 ≤ `steps.len()` | #21 |
| RT-07「全树合法」 | 无环/无重复 ID/深度 ≤32/同级标题唯一 | #21 |
| 计划只读 | `tree_plan_attach` 前后 `View` 摘要一致、无快照 | #12 |
| 执行后快照 | 快照 `nodes` = 执行前 50 节点、`snapshot_id` 回显 | #24 |
| 撤销 | 撤销后 50 节点、逐字节等于快照；二次 `Err` | #25/#26 |
| 确定性 100 | 100 次单一 `Debug` 摘要 | #36 |
| 并发 8 | 8 线程 × 20 次与串行一致、`panic=0`；撤销句柄恰 1 次生效 | #37/#27 |

**验收命令**：`cargo test -p sc-tools tr_`；`cargo test -p sc-tools --release tr_perf_ -- --ignored --nocapture`；`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`。

**判定纪律**：①F5 成功指标（7 日内挂树 ≥60%、整理采纳率 ≥80%）**不在本切片判定**；②不得为凑 RT-07 改夹具、改深度上限或改成「整树重建」；③`tree_reorg` 的 move/merge 只用 #28–#33 覆盖，不进 RT-07 主断言（TR-Q-13）。

## 2.8 边界、门禁与回滚

### 2.8.1 与相邻任务的边界

| 相邻 | 交界 | 本任务承诺 | 本任务不做 |
| --- | --- | --- | --- |
| `sc-core` | `MAX_DEPTH`/`MAX_TREE_NODES`/`MAX_NODE_TITLE_CHARS`、树结构语义 | 只读数值比较 + **语义**重述 | 不复制/扩展 `KnowledgeNode`/`KnowledgeTree`、不调 `try_new`、不新增 `DomainError` 变体、`tree.rs` 零 diff |
| T-14 | `ToolError`/`ToolErrorSource` | 原样复用（`TreeError` 为别名） | 不新增 `ToolName` 变体、不改 `ToolResult`/`invoke` |
| T-15 | `KpCandidate`/`kp_normalize` | 只消费 `kp_id`；`kp_normalize` **0 调用** | 不抽候选、不改类型/难度、不借 `kp_normalize` 做标题比较 |
| T-17 | `KpSnapshot`/`UndoHandle`/`kp_undo`/`kpm::EdgeType` | 只复用「`Arc` 单份 + `AtomicBool` 单次」手法 | 不复用其类型、不改 `EdgeType` 语义、不复用 `kpm.*` 码 |
| T-16 `sc-index` | 召回 | **不用**（TR-E-14） | 不建索引、不分词、不调 `Index::query`、不引 `jieba` |
| T-08 / T-19 / T-20 | 落库、种子大纲、工具注册 | 只返回内存快照与稳定结构 | 不持久化、不生成 `framework`、不注册工具、不调模型 |

**本地类型与 `sc-core` 的漂移边界**：`View`/`Node`/`KpNodeLink`/`Edge` 为**工具侧只读投影**，字段名与 `architecture` §4.3 四表语义对齐但不共用类型；`sc-core` 后续若定义同名类型，本组件须以显式投影 + 升主版本接入，不得静默改名（R-8）。

### 2.8.2 门禁（零改动）

| 项 | 结论 | 取证 |
| --- | --- | --- |
| `sc-tools` 骨架期状态 | **已移出**（`checked=6` 不变） | `check_repo_hygiene.py:17`；`ENTRY_MAX_LINES=15` 不适用 |
| `crates/sc-tools/Cargo.toml` | **零 diff** | 内部 5 边、外部 0、无新 feature |
| `Cargo.lock` | **零 diff** | 无新增包 |
| `scripts/**`（含 `contracts.py`） | **零 diff** | `passed=8 failed=0 checked=6 violations=0` |
| `docs/specs/**`（除本文件）/`docs/*.md`/`docs/todo.md` | **零 diff** | 不改上游规格与 todo |
| `fixtures/**` | 仅新增 `fixtures/tree/rt07/{tree,attach,expected}.txt`（人工冻结） | 测试前后 `git status --short fixtures/` 一致 |
| **允许改动** | `src/lib.rs`(+4)、`src/tree/**`(新增 8 文件)、`tests/tree.rs`、`tests/support/tr.rs`、`tests/support/mod.rs`(+1)、本文件 | — |

### 2.8.3 回滚清单

| 层 | 回滚动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `crates/sc-tools/src/tree/`；`git restore crates/sc-tools/src/lib.rs` | `wc -l src/lib.rs` = **29**；`grep -c "pub mod tree"` = 0 |
| 测试 | 删除 `tests/tree.rs`、`tests/support/tr.rs`；`git restore tests/support/mod.rs` | `--list \| grep -c '^tr_'` = 0；`tl_`=33、`tlk_`=29、`kpm_`=30 |
| 夹具 | 删除 `fixtures/tree/`（仅本任务新增） | `git status --short fixtures/` 空；`fixtures/kp/`、`fixtures/web/` 未动 |
| 门禁/依赖 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`scripts/**` 均零改） | `verify_deps` 指纹不变；`checked=6` |
| 文档 | 删除本 `design.md`；`docs/todo.md` 第 73 行保持「未开始 0%」 | `git status --short docs/` 仅剩规格目录 |

## 2.9 风险登记（8 项）

| # | 风险 | 触发 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **深度/环漏检** | 沿父链上溯未设界、只用 `path` 未复核父链、脏数据 `path` 自洽但父链成环 | 生成非法树、栈溢出、无限循环 | V-6 上溯 ≤33 步 + 访问集；V-7 逐元素比对；`tr_invalid_fields_reject` + `tr_reorg_move_into_descendant_reject` 双向锁 |
| R-2 | **计划过期误判** | 执行时不比 `tree_version`、或用时钟/哈希派生版本 | 在已变更树上套用旧计划，重复挂载 | 只做整数相等比较（TR-E-03/38）；`tr_attach_plan_stale_reject` + `tr_reorg_stale_and_undo` |
| R-3 | **批量 attach 半成功** | 边校验边写、失败未丢弃工作副本 | 树处于半挂状态、后续不可复算 | 先全量校验 → 先快照 → 只写局部副本 → 后置校验；`tr_attach_snapshot_before_change` 注入第 3 步失败 |
| R-4 | **merge 丢边** | 链接迁移用 `Vec` 覆盖、`(target,kp)` 去重误删源独有链接 | 知识点从树上消失 | 用 `BTreeSet` 做并集（目标优先、源补差）；`tr_reorg_merge_links` 断言目标 3 条/源 0 条 |
| R-5 | **撤销重放** | 反复提交同一句柄或并发提交 | 重复回滚、状态倒退 | `AtomicBool::compare_exchange` 单次生效；二次 `Err`；`tr_attach_undo_twice_exhausted` + `tr_attach_undo_concurrent_once` |
| R-6 | **预算超额** | 校验分支/夹具解析/类型膨胀（T-15 `src 621>450`、T-17 `tests 563>420` 先例） | `TR-A-13` 未通过、T-18 无法标 100% | 逐文件上限（src 490 / tests 420）；只在同文件内压缩；超支如实判未通过 |
| R-7 | **树版本漂移** | 调用方不推进 `tree_version`、多端并发写同一树 | 两个计划都通过版本校验，后写覆盖前写 | 本组件只报 `plan_stale`，不自行合并；文档要求调用方每次提交后 `tree_version+1`；`tr_attach_plan_stale_reject` 锁版本 +1/−1 |
| R-8 | **本地投影与 sc-core 漂移** | `sc-core` 后续定义 `Edge`/`Framework`/树版本类型 | 两套字段语义分叉、落库错位 | 字段名与 `architecture` §4.3 对齐；后续接入以显式投影 + 升主版本；本任务不声称等价 |

## 2.10 偏差与待确认项

| # | 偏差 | 事实 | 本设计处理 | 需确认 |
| --- | --- | --- | --- | --- |
| D-18-01 | spec §6.2-3「归一化（trim + 大小写折叠）」 | `sc-core::text` 为 `pub(crate)`；`kp_normalize` 会剔除 `+`/`#`/`.` 等符号 | 本地 `title_key`（trim + `to_lowercase` + 空白折叠），不剔除符号 | 否 |
| D-18-02 | 用户签名清单要求 `TreeError`/`TreeErrorCode` | TR-E-22 禁止第二套错误结构 | `type TreeError = ToolError` + `TreeErrorCode` 关联常量；`enum TreeError` 计数 0 | 否 |
| D-18-03 | spec §5.4 要求「撤销入口」但未命名 | `kp_undo` 为 T-17 既有对称入口 | 新增 `tree_undo`；工具仍只有 4 个，注册归 T-20 | 否 |
| D-18-04 | spec §5.2 异常①「`Full` 传 `node_id` 忽略」 | 无正式条款 | 忽略字段、不报错、`truncated=false` | 否 |
| D-18-05 | spec 未定义 `max_depth` 对 `Full`/`Path` 的语义 | 仅规定上限 32 | `Subtree` 为相对层数；`Full`/`Path` 只校验不裁剪 | 否 |
| D-18-06 | spec 未定义计划内「父为新节点」的顺序 | TR-E-35 要求计划后深度 ≤32 | 允许，但要求父前于子（`seq` 更小），否则 `plan_invalid` | 否 |
| D-18-07 | spec §5.5 未定义 merge 的环检测 | 子节点挂到目标可能成环 | merge 同样要求目标不在源子树内，否则 `cycle_detected` | 否 |
| D-18-08 | spec §5.5 未定义 merge 后同级标题冲突 | 源的子节点迁入目标后可能与既有子同名 | 后置全树校验 → `duplicate_sibling_title`、整批回退 | 否 |
| D-18-09 | spec §6.1-4 `edges` 的 `edge_type` 两值 | T-17 `kpm::EdgeType{Related,Conflicting}` 语义不同（Kp 之间 vs 节点之间） | 树侧 `EdgeKind{Prerequisite,Related}`，**不复用** T-17 枚举 | 否 |
| D-18-10 | spec I-1 写 `EdgeRef`；用户清单写 `Edge` | 同一结构两个名字 | Rust 主名 `Edge`，文档注明 `EdgeRef` 为只读语义 | 否 |
| D-18-11 | spec O-4 的 `ReorgResult` 未标 `Option` 快照/句柄 | TR-E-53 要求 no-op 时 `snapshot_out=0` | `ReorgResult.snapshot`/`undo` 为 `Option`，`same_state=true` 时为 `None` | 否 |

**需确认项：0**（`TR-Q-01…16` 全采信推荐 A；以上 10 项均为实测事实或落地推导，不改变需求语义与验收条款）。