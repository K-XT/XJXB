# T-18 任务清单（`tree_query` / `tree_plan_attach` / `tree_attach` / `tree_reorg`）

> 输入：`docs/specs/sc_tools/tree/spec.md`（687 行；67 `TR-E` / 14 `TR-A` / 16 `TR-Q` 全采信推荐 A / 12 `TR-G`）、`design.md`（780 行；`src 490≤500`、`tests 420≤420`、38 例、`src/tree/{mod,types,rules,query,plan,attach,reorg,snapshot}.rs`、夹具 `fixtures/tree/rt07/{tree,attach,expected}.txt`）。
> 只读上游：`kp_match/tasks.md`（任务卡模式）、`sc_index/tasks.md`（预算余量纪律）、`sc_core_domain/spec.md` §6.2/6.3、`docs/development.md:176` RT-07、`docs/todo.md:73`、`crates/sc-tools/{src/lib.rs,src/contract.rs,src/kpm/**}`。
> 本文只做**任务规划**：不写 `.rs`、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate。
> 规模：**组 0 前置 + 实质 5 组 / 20 步 / ≤300 行**；`src 490≤500`、`tests 420≤420`、用例 **38**（非 ignore **37≥24**，前缀 `tr_`）。

## 0. 执行口径

### 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `crates/sc-tools/src/tree/{mod,types,rules,query,plan,attach,reorg,snapshot}.rs` | 行数见 0.2；**只 8 个文件**，不得加第 9 个（尤其不得新建第 2 套归一/错误模块） |
| 允许追加 | `crates/sc-tools/src/lib.rs` | **+4 行**：`mod tree;` → `pub mod tree;` + 1 行 `pub use tree::{…}`；3 行 `//!` 与 T-14/T-15/T-17 的 5 组 `pub use` 不动 |
| 允许新增 | `crates/sc-tools/tests/tree.rs`、`tests/support/tr.rs` | 行数见 0.2；单一测试文件承载 38 例 |
| 允许追加 | `crates/sc-tools/tests/support/mod.rs` | **仅 1 行** `pub mod tr;`，其余 94 行不动 |
| 允许新增 | `fixtures/tree/rt07/{tree,attach,expected}.txt` | 人工一次性冻结、运行期只读；**仅此 3 个文件** |
| 允许新增 | `docs/specs/sc_tools/tree/tasks.md`、`report.md` | 本文与组 5 报告 |
| 允许回填 | `docs/todo.md` 第 **73** 行 | 仅状态与进度列 |
| 禁止 | `crates/sc-tools/Cargo.toml`、根 `Cargo.toml`、`Cargo.lock` | 零 diff；内部 5 边 / 外部 0 |
| 禁止 | `scripts/**`（`check_repo_hygiene.py`、`verify_deps.py`、`scverify/contracts.py`） | 零 diff；`CONTRACT_SHA256` 不变；`checked=6` |
| 禁止 | `crates/sc-core/**`、`src/{contract.rs,rules.rs,kp/**,kpm/**}` | `tree.rs` 零 diff；`ToolName` 3、`ToolResult` 9、`KpCandidate` 8、`kp_normalize` 不改 |
| 禁止 | `tests/{tl_*.rs,tlk.rs,kpm.rs,support/{kp,kpm}.rs}`、`fixtures/{web,docs,images,kp}` | `tl_`=33、`tlk_`=29、`kpm_`=30 不变 |
| 禁止引入 | `serde`/`regex`/`sha2`/`jieba`/`anyhow`/`thiserror`/`uuid`/`ulid` | 含 dev-dependencies；摘要用 `format!("{outcome:?}")` |

### 0.2 预算（硬）

- **`src` 490 ≤ 500**：`lib +4` + `mod 20 + types 112 + rules 48 + query 74 + plan 70 + attach 68 + reorg 60 + snapshot 34 = 486`；合计 **490**。存量 `src 1,530` 不计入。
- **`tests` 420 ≤ 420**：`support/tr 66 + tree.rs 353 + support/mod +1`；**零余量**，每步写完即 `wc -l` 核对。存量 `tests 1,825` 不计入。
- **用例 38**：契约 3 / 查询 8 / 计划 6 / 执行 10 / 重组 6 / 降级不变 2 / 确定并发性能 3（1 `#[ignore]`）；非 ignore **37 ≥ 24**。
- **压缩纪律**（T-15 `src 621>450`、T-17 `tests 563>420` 先例）：超限只能**同文件压缩**——`#[rustfmt::skip]` 单行结构体（照 `kpm/types.rs:92`）、合并同构分支、删临时变量、把逐条 `///` 降为模块级说明；**不得删断言、不得改阈值、不得改夹具、不得把业务塞进 `mod.rs`/`lib.rs`**；实测超限即判 **`TR-A-13` 未通过**并如实登记。

### 0.3 固化口径（唯一表）

| 项 | 口径 |
| --- | --- |
| 入口 | `tree_query(&View,&TreeQuery)`、`tree_plan_attach(&View,&PlanAttachArgs)`、`tree_attach(&View,&AttachPlan,&AttachArgs)`、`tree_reorg(&View,&ReorgArgs)`、`tree_undo(&UndoHandle)`（撤销**非**第五工具） |
| 输入 | 只读投影 `View{tree_version,nodes,links,edges}`；不接 `&KnowledgeTree`/`ToolResult`/`SearchResult`/`ParseDocument`/字节/存储句柄 |
| 失败结构 | `pub type TreeError = ToolError;` + `TreeErrorCode` 15 个 `&'static str`；`source=Tool`；`enum TreeError` 计 0；`ToolName` 仍 3 |
| 契约版本 | `pub const TREE_CONTRACT_VERSION: u32 = 1` |
| 上限 | 只引用 `sc_core::tree::{MAX_DEPTH,MAX_TREE_NODES,MAX_NODE_TITLE_CHARS}`（32/10_000/200），**不写重复字面量** |
| 标题键 | 本地 `title_key` = trim + 小写 + 空白折叠，**保留符号**、**不调 `kp_normalize`** |
| ID/版本 | `node_id`/`kp_id`/`tree_version`/`plan_id`/`snapshot_id` 全由调用方注入；不生成、不哈希、不读时钟 |
| 快照 | 本地 `TreeSnapshot` 6 字段 + `UndoHandle{Arc,AtomicBool}`；`Arc` 恰 1 份、`compare_exchange` 单次生效 |
| 用例隔离 | `tr_` 前缀；`tl_`=33、`tlk_`=29、`kpm_`=30；不复用 `support/{kp,kpm}.rs` |

### 0.4 组链与中间态

1. 组链固定：0 → 1 → 2 → 3 → 4 → 5，不跳组、不并行改写同一文件。
2. **入口随步增长**：1.1 即在 `lib.rs` 加 `mod tree;`（+1，真实编译）；1.3 升级 `pub mod tree;` + `pub use`（净 +3，累计 +4）。
3. 组 2/3 每步在 `tree/mod.rs` 追加 `mod <file>;` 与 re-export，使 `cargo check` 真实编译该文件（杜绝「未接线空转」）。
4. 组 1–3 **每步** `cargo check -p sc-tools --all-targets` 退出 0；1.1–3.3 允许 `dead_code`/`never used`，3.4 后必须归零，**不得用 `#[allow(dead_code)]` 掩盖**。

## 1. 组 0 · 前置只读（1 步）

组判据：基线输出与卡内一致并记入执行记录；**0 行改动**。

### 0.1 基线只读核对

- **文件**：只读 `tree/{spec,design}.md`、`src/{lib.rs,contract.rs}`、`src/kpm/{mod,types,rules,snapshot}.rs`、`tests/support/mod.rs`、`crates/sc-core/src/tree.rs`、`Cargo.toml`、`scripts/{check_repo_hygiene.py,verify_deps.py}`、`fixtures/`、`docs/todo.md:73`。
- **职责**：锁定 HEAD/工作区、入口 29 行、`support/mod.rs` 94 行、三类前缀计数、`ToolError` 5 字段、`sc-core` 三上限、内部 5 边、`checked=6`、`fixtures/tree` 缺失、T-18 未开始。
- **关键签名**：无（本步不写代码）。
- **行数上限**：0 行改动。
- **验证**：`git rev-parse --short HEAD`；`git status --short`；`wc -l crates/sc-tools/src/lib.rs crates/sc-tools/tests/support/mod.rs`；`grep -n 'pub const MAX_DEPTH\|pub const MAX_TREE_NODES\|pub const MAX_NODE_TITLE_CHARS' crates/sc-core/src/tree.rs`；`grep -n 'pub struct ToolError' -A 5 crates/sc-tools/src/contract.rs`；`cargo test -p sc-tools --offline -- --list | grep -c '^kpm_'`（同 `'^tlk_'`、`'^tl_'`）；`ls fixtures/tree 2>/dev/null || echo absent`；`sed -n '17p' scripts/check_repo_hygiene.py`；`python3 -B scripts/verify_deps.py`；`sed -n '73p' docs/todo.md`。
- **判据**：`lib.rs=29`、`support/mod.rs=94`、`kpm_=30`、`tlk_=29`、`tl_=33`；三上限 **32/10_000/200**；`ToolError{code,source,detail,field,limit}` 5 字段、`ToolName` 3 变体；`allowed=21 actual=21`、`checked=6`；`fixtures/tree` 不存在；第 73 行为 T-18「未开始 0%」；工作区仅本 `tasks.md` 未提交。

## 2. 组 1 · 类型与规则（3 步）

依赖组 0；本组预算 180（`mod 20 + types 112 + rules 48`）+ `lib +4`；组判据：三步各 `cargo check -p sc-tools --all-targets` 退出 0，三文件 ≤180，`lib.rs ≤33`。

### 1.1 `src/tree/mod.rs`（≤20）+ `src/tree/types.rs`（≤112）

- **文件**：`crates/sc-tools/src/tree/mod.rs`（新增）、`src/tree/types.rs`（新增）、`src/lib.rs`（+1 行 `mod tree;`）。
- **职责**：`mod.rs` 承载模块 `//!`、`TREE_CONTRACT_VERSION`、`mod types;` 与 `pub use types::*;` 骨架（`mod rules;` 由 1.2 追加）；`types.rs` 承载 25 个公开类型（7 枚举）+ `Default` + `as_str`，字段封闭。
- **关键签名**：`Node{node_id:NodeId,parent_id:Option<NodeId>,title:String,path:Vec<NodeId>,depth:u32,order_key:i64}`（6 字段，`pub type TreeNodeView = Node;`）；`KpNodeLink{node_id,kp_id}`（2）；`EdgeKind{Prerequisite,Related}`/`Edge{from_node,to_node,edge_kind}`；`View{tree_version:u64,nodes,links,edges}`（`pub type TreeView = View;`）；`QueryKind{Full,Subtree,Path}`/`TreeQuery{kind,node_id,max_depth,max_nodes}`（`Default`=32/200）；`AttachItem{kp_id,parent_node_id,new_node_id,title,order_key}`/`PlanAttachArgs{tree_version,plan_id,items,create_root}`；`PlanAction{seq,kp_id,parent_node_id,new_node_id,title,order_key,path,depth}`（8）；`QueryResult{nodes,links,kind,truncated,stats}`（5）；`AttachArgs{tree_version,snapshot_id}`/`AttachResult{nodes,links,edges,added_node_ids,added_link_count,snapshot,undo,stats,truncated}`（9）；`ReorgOp{Move{node_id,new_parent_id,order_key},Merge{source_node_id,target_node_id}}`/`ReorgArgs{tree_version,snapshot_id,ops}`/`ReorgResult{…,same_state,snapshot:Option,undo:Option}`；`TreeSnapshot{…}`（6）/`UndoHandle{snapshot:Arc<TreeSnapshot>,consumed:AtomicBool}`（字段私有）/`UndoResult{nodes,links,edges,tree_version}`；`Outcome<T>{Ok(T),Err(crate::ToolError)}`（`TreeError` 别名由 1.2 建立）。
- **行数上限**：`mod.rs ≤20`、`types.rs ≤112`（本步 ≤132）。
- **验证**：`wc -l crates/sc-tools/src/tree/{mod,types}.rs`；`grep -c 'pub struct\|pub enum\|pub type\|pub const' crates/sc-tools/src/tree/types.rs`；`grep -nE 'KnowledgeNode|KnowledgeTree|ToolResult|SearchResult|ParseDocument|serde|ulid|content_hash|Instant::now' crates/sc-tools/src/tree`；`cargo check -p sc-tools --all-targets`。
- **判据**：`types.rs` 公开项 **25**、枚举 **7**；字段计数 `Node`=6/`PlanAction`=8/`QueryResult`=5/`AttachResult`=9/`TreeSnapshot`=6；`TreeError` 仅为别名、`enum TreeError` 命中 0；`UndoHandle` 字段全私有；每个 `pub` 项 `///` 写明副作用/幂等/部分输出/全局状态；禁用类型与关键字 0；`lib.rs=30`；check 退出 0。

### 1.2 `src/tree/rules.rs`（≤48）

- **文件**：`crates/sc-tools/src/tree/rules.rs`（新增）、`src/tree/mod.rs`（追加 `mod rules;`）。
- **职责**：上限 9、默认值 4、排序键 4、15 个失败码、`title_key`、`clamp_detail` 的**单点**登记 + 表长自检。
- **关键签名**：`pub const MAX_NODES: usize = sc_core::tree::MAX_TREE_NODES;`、`MAX_LINKS/MAX_EDGES: usize = 20_000`、`MAX_STEPS: usize = 200`、`MAX_TITLE_CHARS = sc_core::tree::MAX_NODE_TITLE_CHARS`、`MAX_ID_CHARS = 128`、`MAX_QUERY_NODES = 2_000`、`DEFAULT_MAX_DEPTH = sc_core::tree::MAX_DEPTH`、`DEFAULT_MAX_NODES = 200`、`MAX_DETAIL_CHARS = 32`；`pub const ORDER_NODES/ORDER_LINKS/ORDER_EDGES/ORDER_STEPS`；`pub struct TreeErrorCode;` + 15 个 `pub const INVALID_OPTION: &str = "tree.invalid_option";`（…`UNDO_EXHAUSTED`）；`pub(crate) fn title_key(s:&str)->String`；`pub(crate) fn clamp_detail(s:&str)->String`；`pub(crate) fn rules_item_count()->usize`；`pub type TreeError = crate::ToolError;`（仅别名，不新增枚举/变体）。
- **行数上限**：≤48。
- **验证**：`wc -l crates/sc-tools/src/tree/rules.rs`；`grep -c 'pub const' crates/sc-tools/src/tree/rules.rs`；`grep -nE '32|10_000|200' crates/sc-tools/src/tree/rules.rs`；`grep -nE 'kp_normalize|KEEP_SYMBOLS|fn normalize' crates/sc-tools/src/tree/rules.rs`；`grep -n 'title_key' -A 8`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤48 且规则项 **≤48**；15 码齐、`source=Tool`、无 `tool.*`/`kpm.*`；三上限经 `sc_core::tree::…` 引用、**无重复字面量**；`title_key("C++") != title_key("C")`（保留符号）；`clamp_detail` ≤32 码位 + `…`；`kp_normalize`/`KEEP_SYMBOLS` 命中 0；check 退出 0。

### 1.3 `src/lib.rs` 接线

- **文件**：`crates/sc-tools/src/lib.rs`（29 → **33**）。
- **职责**：`mod tree;` 升级为 `pub mod tree;`，追加 1 行 `pub use tree::{…}`；T-14 的 `pub use contract/delegate/rules` 与 T-15/T-17 的 `kp`/`kpm` 组不动。
- **关键签名**：`pub use tree::{TREE_CONTRACT_VERSION, TreeError, View, Outcome, tree_query, tree_plan_attach, tree_attach, tree_reorg, tree_undo};`（其余经 `sc_tools::tree::*` 访问）。
- **行数上限**：`lib.rs ≤33`（净 +4，折行允许至 +4）。
- **验证**：`git diff crates/sc-tools/src/lib.rs`；`wc -l crates/sc-tools/src/lib.rs`；`grep -n '^pub mod tree;\|^pub use tree' crates/sc-tools/src/lib.rs`；`grep -nE 'ToolName|ToolResult|invoke' crates/sc-tools/src/lib.rs`；`cargo check -p sc-tools --all-targets`。
- **判据**：`lib.rs=33`；diff 仅 `tree` 相关 2 处；`TREE_CONTRACT_VERSION` 可从 crate 根访问；`ToolName`/`ToolResult`/`invoke` 行数与基线一致；check 退出 0（**首轮真实编译 `tree`**）。

## 3. 组 2 · 查询与计划（3 步）

依赖组 1；本组预算 144（`query 74 + plan 70`）；组判据：三步各 `cargo check` 退出 0，`src/tree` ≤324，无哈希迭代序、无 panic 面关键字。

### 2.1 `src/tree/query.rs`（≤74）

- **文件**：`crates/sc-tools/src/tree/query.rs`（新增）、`src/tree/mod.rs`（追加 `mod query;` + `pub use query::tree_query;`）。
- **职责**：V-1…V-10 全树校验（规模→字段→唯一→父→环/深度→path→标题→链接→边，首错即返）；`BTreeMap`/`BTreeSet` 索引；三模式查询；全序；截断。
- **关键签名**：`pub fn tree_query(view:&View, query:&TreeQuery)->Outcome<QueryResult>`；内部 `validate(&View)->Result<(),TreeError>`、`by_id`/`children`/`link_set`、`run_full`/`run_subtree`/`run_path`。
- **行数上限**：≤74。
- **验证**：`wc -l`；`grep -n 'pub fn tree_query' -A 6`；`grep -n 'fn validate'`；`grep -nE 'HashMap|HashSet' crates/sc-tools/src/tree/query.rs`；`grep -nE 'unwrap\(|expect\(|panic!|unreachable!|&s\[\.\.|as u32'`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤74；10 步顺序固定、首错即返；空树 → `Ok(nodes=[])`；`Subtree` 沿 `children` DFS 按 `(order_key,node_id)`、只展开相对深度 ≤`max_depth`；`Path` 上溯 ≤33 步且 `len==depth`；`node_id` 不存在 → `node_missing`（不返回空）；`truncated` = 超 `max_nodes` 取前 N；`HashMap/HashSet` 命中 0；无 `unwrap/expect/panic!`；check 退出 0。

### 2.2 `src/tree/plan.rs`（≤70）

- **文件**：`crates/sc-tools/src/tree/plan.rs`（新增）、`src/tree/mod.rs`（追加 `mod plan;` + `pub use plan::tree_plan_attach;`）。
- **职责**：P-1…P-10（参数→字段→ID 唯一→父/深度→父前于子→`path`/`depth` 推导→重复挂接→同级标题→规模→输出装配）；只读，不建快照。
- **关键签名**：`pub fn tree_plan_attach(view:&View, args:&PlanAttachArgs)->Outcome<AttachPlan>`；内部 `validate_items`/`step_of`/`assemble`。
- **行数上限**：≤70。
- **验证**：`wc -l`；`grep -n 'pub fn tree_plan_attach' -A 6`；`grep -n 'fn step_of'`；`grep -nE 'Ulid|NodeId::new|content_hash|std::fs|redb|db\.'`；`grep -nE 'unwrap\(|expect\(|panic!'`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤70；`steps` 按入参顺序 `seq` 0 基连续；`new_nodes` 按 `(depth,order_key,new_node_id)`；`create_root` 仅在空树允许根草稿（`depth=1`、`path=[id]`），非空树带开关 → `invalid_option`；`(parent_node_id,kp_id)` 去重；`plan.tree_version` 原样回显；不产生快照/不写盘；check 退出 0。

### 2.3 组 2 编译门

- **文件**：`src/tree/**`、`src/lib.rs`；**行数上限**：0 行改动。
- **职责**：编译门、`src` 预算核对、五条禁令检索。
- **关键签名**：无新增。
- **行数上限**：0 行改动。
- **验证**：`cargo check -p sc-tools --all-targets`；`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`（允许 >0，记数值）；`wc -l crates/sc-tools/src/tree/*.rs | tail -1`；`grep -rnE 'std::net|reqwest|ureq|TcpStream|gateway|chat|prompt|Index::query|cosine' crates/sc-tools/src/tree`；`grep -rnE 'std::fs|File::|OpenOptions|tempfile|redb|db\.' crates/sc-tools/src/tree`；`grep -rnE 'Instant::now|SystemTime::now' crates/sc-tools/src/tree`；`grep -rnE 'Ulid|NodeId::new|content_hash|serde' crates/sc-tools/src/tree`。
- **判据**：check 退出 0；`src/tree` = **324 ≤500**；五条检索均 0 行；`never used` 数值记入执行记录（不掩盖、不清理）。

## 4. 组 3 · 执行 / 重组 / 快照（4 步）

依赖组 2；本组预算 162（`attach 68 + reorg 60 + snapshot 34`）；组判据：四步各 `cargo check` 退出 0，`src` 合计 **490**、`never used=0`。

### 3.1 `src/tree/attach.rs`（≤68）

- **文件**：`crates/sc-tools/src/tree/attach.rs`（新增）、`src/tree/mod.rs`（追加 `mod attach;` + `pub use attach::tree_attach;`）。
- **职责**：版本绑定 → 计划完整性 6 项 → **先建快照** → 只写局部副本 → 后置全树校验 → 结果装配；任一步失败丢弃副本与快照。
- **关键签名**：`pub fn tree_attach(view:&View, plan:&AttachPlan, args:&AttachArgs)->Outcome<AttachResult>`；内部 `check_plan`/`apply_steps`/`post_validate`/`assemble`；`build_snapshot`/`make_handle` 来自 `snapshot`。
- **行数上限**：≤68。
- **验证**：`wc -l`；`grep -n 'pub fn tree_attach' -A 6`；`grep -n 'fn check_plan\|fn post_validate'`；`grep -nE 'plan_stale|plan_invalid'`；`grep -nE 'unwrap\(|expect\(|panic!'`；`grep -nE 'std::fs|redb|Instant::now'`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤68；`plan.tree_version != args.tree_version` → `plan_stale` 且 `nodes_delta=0`、`snapshot_out=0`；篡改 4 类（seq 跳号/步数不符/ID 已占用/path·depth 不符）全部 `Err` 零改动；既有节点 6 字段逐字段不变；`added_node_ids` 字节序、`added_link_count ≤ steps.len()`；`Err` 不含半成品；check 退出 0。

### 3.2 `src/tree/reorg.rs`（≤60）

- **文件**：`crates/sc-tools/src/tree/reorg.rs`（新增）、`src/tree/mod.rs`（追加 `mod reorg;` + `pub use reorg::tree_reorg;`）。
- **职责**：动作封闭（`move`/`merge`）；环/深度判定；move 改父与 `order_key` 并重算后代 `path`/`depth`；merge 链接并集去重 + 子节点迁移 + 源节点保留清空；幂等 no-op 判定；版本与撤销。
- **关键签名**：`pub fn tree_reorg(view:&View, args:&ReorgArgs)->Outcome<ReorgResult>`；内部 `apply_move`/`apply_merge`/`recompute_subtree`/`is_noop`。
- **行数上限**：≤60。
- **验证**：`wc -l`；`grep -n 'pub fn tree_reorg' -A 6`；`grep -n 'fn apply_move\|fn apply_merge\|fn is_noop'`；`grep -nE 'BTreeSet'`；`grep -nE 'unwrap\(|expect\(|panic!'`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤60；`move` 移入自身/后代 → `cycle_detected`、深度 >32 → `depth_exceeded` 且整批回退；move 后受影响节点 `node_id` 不变、`path` 全更新；merge 用 `BTreeSet` 并集（目标优先、源补差）、源链接 0、源节点保留、`nodes_delta=0`；`same_state=true ⇒ snapshot=None && undo=None && path_changed=0`；check 退出 0。

### 3.3 `src/tree/snapshot.rs`（≤34）+ `tree_undo`

- **文件**：`crates/sc-tools/src/tree/snapshot.rs`（新增）、`src/tree/mod.rs`（追加 `mod snapshot;` + `pub use snapshot::tree_undo;`）。
- **职责**：变更前 6 字段快照（`nodes/links/edges/tree_version/contract_version/snapshot_id`）；`Arc<TreeSnapshot>` 恰 1 份；`AtomicBool::compare_exchange` 单次生效；`tree_undo` 首次 `Ok`、二次 `Err(undo_exhausted)` 且不改数据。
- **关键签名**：`pub(crate) fn build_snapshot(view:&View, snapshot_id:u64)->Arc<TreeSnapshot>`；`pub(crate) fn make_handle(snapshot:&Arc<TreeSnapshot>)->UndoHandle`；`pub fn tree_undo(handle:&UndoHandle)->Outcome<UndoResult>`。
- **行数上限**：≤34。
- **验证**：`wc -l`；`grep -n 'pub fn tree_undo' -A 5`；`grep -nE 'compare_exchange|AtomicBool|strong_count'`；`grep -nE 'Instant::now|SystemTime::now|std::fs|File::|tempfile|redb'`；`cargo check -p sc-tools --all-targets`。
- **判据**：≤34；快照 6 字段、`contract_version=TREE_CONTRACT_VERSION`、前四字段为**变更前**值；`Arc::strong_count ≤2`（结果 + 句柄各 1）；`UndoResult` 四字段与快照逐字节相等；二次 `Err` 且状态不变、无反向动作；无时钟/写盘/持久化；check 退出 0。

### 3.4 组 3 编译门

- **文件**：`src/tree/**`、`src/lib.rs`；**行数上限**：0 行改动。
- **职责**：编译门、`never used` 归零、`src` 预算终核、五条禁令 + 复用边界检索。
- **关键签名**：无新增。
- **行数上限**：0 行改动。
- **验证**：`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`；`wc -l crates/sc-tools/src/{lib.rs,tree/*.rs}`；`cargo doc -p sc-tools --no-deps 2>&1 | grep -c 'missing documentation'`；五条 grep（同 2.3）；`grep -rnE 'KpSnapshot|kp_undo|kpm::|EdgeType' crates/sc-tools/src/tree`；`git diff --stat crates/sc-core crates/sc-tools/Cargo.toml Cargo.lock`。
- **判据**：check 退出 0、`never used=0`（无 `#[allow(dead_code)]` 掩盖）；`src` 合计 **490 ≤500**、`lib.rs=33`；`missing documentation=0`；五条检索 0；`KpSnapshot`/`kp_undo`/`kpm::`/`EdgeType` 命中 0（不复用 T-17 类型）；`sc-core`/`Cargo.*` 零 diff。

## 5. 组 4 · 测试（5 步）

依赖组 3；本组预算 420 / 38 例；组判据：`cargo test -p sc-tools --no-run --offline` 退出 0，最终 **123 passed / 0 failed / 7 ignored**（基线 86/6 + 新增 37/1），`--list` 中 `tr_`=**38**、`kpm_`=30、`tlk_`=29、`tl_`=33。

### 4.1 `tests/support/tr.rs`（≤66）+ `support/mod.rs`（+1）

- **文件**：`crates/sc-tools/tests/support/tr.rs`（新增）、`tests/support/mod.rs`（**仅 1 行** `pub mod tr;`）。
- **职责**：节点/视图/查询/计划参数构造器、四个 `Outcome` 的 `Debug` 摘要、`|` 分隔行式夹具读取（`#` 注释、`path` 用 `>`）、复用 `fixtures_root()`。
- **关键签名**：`pub fn node(id:&str,parent:Option<&str>,title:&str,path:&[&str],depth:u32,key:i64)->Node`；`pub fn view(version:u64,nodes:Vec<Node>,links:Vec<KpNodeLink>,edges:Vec<Edge>)->View`；`pub fn query(kind:QueryKind,id:Option<&str>,max_depth:u32,max_nodes:usize)->TreeQuery`；`pub fn plan_args(items:Vec<AttachItem>,version:u64,plan_id:u64)->PlanAttachArgs`；`pub fn tr_digest<T:std::fmt::Debug>(v:&T)->String`；`pub fn rt07()->(View,Vec<AttachItem>,Vec<(String,String)>)`。
- **行数上限**：`support/tr.rs ≤66`、`support/mod.rs +1`。
- **验证**：`wc -l crates/sc-tools/tests/support/tr.rs`；`git diff crates/sc-tools/tests/support/mod.rs`；`grep -nE 'serde|serde_json|sha2|std::fs::write|File::create|tempfile|reqwest' crates/sc-tools/tests/support/tr.rs`；`cargo test -p sc-tools --no-run --offline`。
- **判据**：≤66；`mod.rs` 仅 1 行新增且内容为 `pub mod tr;`；摘要只用 `format!("{v:?}")`；无写盘/网络/第三方解析；`rt07()` 只读夹具、缺文件返回空而非 panic；`--no-run` 退出 0。

### 4.2 夹具 `fixtures/tree/rt07/{tree,attach,expected}.txt`（人工冻结，0 行 Rust）

- **文件**：`fixtures/tree/rt07/tree.txt`（50 行数据 + `#` 注释）、`attach.txt`（5 行）、`expected.txt`（`key=value`，7 行 = 2 汇总 + 5 `new_path`）。
- **职责**：`tree.txt` 三根（互联网运营 / Python / 考研英语）各 1 根 + 4 二级 + 12 三级 ≈50，`node_id=n-001…n-050`；`attach.txt` `kp_id\|new_node_id\|parent_node_id\|title\|order_key` 5 行（`k-001…k-005`→`n-051…n-055`，父指向第 3 层 5 个不同节点）；`expected.txt` `nodes=55`、`links_added=5` + 5 条 `new_path`。
- **关键签名**：无代码；纯数据文件（`|` 分隔、`path` 用 `>`）。
- **行数上限**：0 行 Rust。
- **验证**：`ls fixtures/tree/rt07`；`grep -c '|' fixtures/tree/rt07/{tree,attach}.txt`；`grep -c '^new_path=' fixtures/tree/rt07/expected.txt`；`git status --short fixtures/`；`git diff --stat -- fixtures/{web,docs,images,kp}`。
- **判据**：三文件齐；`tree.txt` 恰 50 条、ID 唯一、根 `parent` 为空且 `depth=1`、`path.len()==depth`、深度 ≤3、同级 `title_key` 唯一；`attach.txt` 5 条、父均存在且 `depth=3`（新节点 `depth=4`）；`expected.txt` `nodes=55`/`links_added=5`/5 条 `new_path`；仅此 3 文件新增，其余 `fixtures/` 零 diff；**不得由被测实现生成、不得为凑断言改夹具/深度上限**。

### 4.3 `tests/tree.rs` 契约 / 查询 / 计划 17 例（≤190）

- **文件**：`crates/sc-tools/tests/tree.rs`（新增，本步写入前 17 例）。
- **职责**：契约 3 / 查询 8 / 计划 6。
- **关键签名**：契约 `tr_limits_align_core`、`tr_rules_table_single_source`、`tr_contract_fields_closed`；查询 `tr_empty_tree_query_and_root_plan`、`tr_duplicate_node_id_reject`、`tr_invalid_fields_reject`、`tr_query_full_tree_kind_closed`、`tr_query_subtree`、`tr_query_path`、`tr_query_node_missing`、`tr_query_scope_limits`；计划 `tr_plan_readonly_inputs_immutable`、`tr_plan_steps_fields_closed`、`tr_plan_depth_and_parent_reject`、`tr_plan_duplicate_link_reject`、`tr_plan_bound_to_tree_version`、`tr_plan_deterministic_100`。
- **行数上限**：≤190（累计 ≤190）。
- **验证**：`cargo test -p sc-tools --offline --test tree tr_`（libtest 只接受 1 个过滤器，本步应 **17 passed**）；`cargo test -p sc-tools --offline --test tree -- --list | grep -c '^tr_'`；`wc -l crates/sc-tools/tests/tree.rs`。
- **判据**：17 passed；三上限与 `sc-core` 逐值相等；规则项 ≤48；字段计数 6/2/8/5/9/6、`ToolName` 仍 3；空树 `Ok(nodes=0)` + 无 `create_root` → `parent_missing` + 带开关 1 条 `depth=1`；`duplicate_node_id`/`invalid_fields` 5/5；查询 set_eq/len==depth/`node_missing` 2/2/`max_depth=33` Err + 3,000→200 `truncated=true`；计划摘要不变 + `snapshot_out=0`、8 字段穷尽解构、3/3 拒绝、2/2 `duplicate_link`、2/2 `limit_exceeded`、100 次 `identical=true`。

### 4.4 `tests/tree.rs` 执行 / 重组 / 降级 21 例（累计 ≤353）

- **文件**：`crates/sc-tools/tests/tree.rs`（追加）。
- **职责**：执行 10（含 RT-07 四项 + 快照/撤销/并发）、重组 6、降级不变 2、确定并发性能 3。
- **关键签名**：执行 `tr_attach_rt07_five_kps`、`tr_attach_keeps_existing_ids`、`tr_attach_new_nodes_have_path`、`tr_attach_delta_bounded`、`tr_attach_plan_stale_reject`、`tr_attach_plan_tampered_reject`、`tr_attach_snapshot_before_change`、`tr_attach_undo_restore`、`tr_attach_undo_twice_exhausted`、`tr_attach_undo_concurrent_once`；重组 `tr_reorg_move_recomputes_path`、`tr_reorg_merge_links`、`tr_reorg_move_into_descendant_reject`、`tr_reorg_depth_exceeded_reject`、`tr_reorg_idempotent_noop`、`tr_reorg_stale_and_undo`；降级 `tr_degrade_limits_truncate_detail`、`tr_no_id_hash_persist`；确定 `tr_determinism_100`、`tr_concurrency_8`、`#[ignore] tr_perf_budget_and_memory`。
- **行数上限**：累计 ≤353（本步 ≤163）。
- **验证**：`cargo test -p sc-tools --offline --test tree`；`cargo test -p sc-tools --offline --test tree -- --list | grep -c '^tr_'`；`grep -c '#\[ignore\]' crates/sc-tools/tests/tree.rs`；`wc -l crates/sc-tools/tests/tree.rs`。
- **判据**：21 passed / 1 ignored（本文件合计 **38 = 37 + 1**）；RT-07 四项：50/50 ID 交集、5/5 新节点 `path.len()==depth`、`nodes_delta=5`/`links_delta=5`/55 节点、`cycle=0`/`duplicate_id=0`/深度 ≤32；stale 2/2 零改动、tampered 4/4；快照 6 字段 + `nodes=50` + `snapshot_id` 回显、第 3 步失败无半成品；撤销 `restore_eq=true` + 二次 `Err(undo_exhausted)` 状态不变 + 2 线程 1 `Ok`/1 `Err`；reorg 3 ID 不变/目标 3 条源 0 条/3/3 `cycle_detected`/`depth_exceeded`/`same_state` 两次 false→true 且无快照；`detail ≤33`；`runs=100 identical=true`、`concurrency_identical=true`、`panic_count=0`。

### 4.5 组 4 全量门

- **文件**：无改动；**行数上限**：0 行。
- **职责**：全量编译/运行、四类前缀计数、`tests` 预算、夹具只读核对、T-14/T-15/T-17 测试零 diff。
- **关键签名**：无。
- **行数上限**：0 行改动。
- **验证**：`cargo test -p sc-tools --no-run --offline`；`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^tr_'`（同 `'^kpm_'`、`'^tlk_'`、`'^tl_'`）；`wc -l crates/sc-tools/tests/{support/mod.rs,support/tr.rs,tree.rs}`；`git status --short fixtures/`；`git diff --stat -- crates/sc-tools/tests/{tl_*.rs,tlk.rs,kpm.rs,support/kp.rs,support/kpm.rs}`。
- **判据**：`--no-run` 与全量均退出 0；**123 passed / 0 failed / 7 ignored**；`tr_`=**38**（非 ignore **37**）、`kpm_`=30、`tlk_`=29、`tl_`=33；新增 `tests` **420 ≤420**（`support/mod.rs` 只计 +1）；`fixtures/` 仅 `tree/rt07` 3 文件新增；存量测试文件零 diff。

## 6. 组 5 · 验收（4 步）

依赖组 4；代码预算不变（490/420）；组判据：`TR-A-02…A-14` 全满足或如实登记未通过项。

### 5.1 格式门、clippy 与全量回归

- **文件**：`crates/sc-tools/{src,tests}/**`；**行数上限**：0 行改动。
- **职责**：workspace 格式、`sc-tools` 全 target `-D warnings`、全量测试、两道脚本门。
- **关键签名**：无新增。
- **验证**：`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`；`cargo test -p sc-tools --offline`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`。
- **判据**：五条退出 0；**123 passed / 0 failed / 7 ignored**；无 `dead_code`/`missing_docs`/`unwrap_used` 警告；`verify_deps` `passed=9 failed=0 unlisted=0 stale=0 allowed=21 actual=21`；hygiene `passed=8 failed=0 checked=6 violations=0`。

### 5.2 用例计数与行数预算

- **文件**：无改动；**行数上限**：0 行。
- **职责**：`--list` 四类前缀计数、`src`/`tests`/`lib.rs` 行数核对、单文件上限核验。
- **关键签名**：无。
- **验证**：`cargo test -p sc-tools --offline -- --list | grep -c '^tr_'`（同 `'^kpm_'`、`'^tlk_'`、`'^tl_'`）；`wc -l crates/sc-tools/src/{lib.rs,tree/*.rs}`；`wc -l crates/sc-tools/src/{lib.rs,tree/*.rs} | tail -1`；`wc -l crates/sc-tools/tests/{support/mod.rs,support/tr.rs,tree.rs} | tail -1`；`grep -c '#\[ignore\]' crates/sc-tools/tests/tree.rs`。
- **判据**：`tr_`=**38**（非 ignore 37 ≥24）、`kpm_`=30、`tlk_`=29、`tl_`=33；新增 `src` **490 ≤500**（含 `lib.rs +4`）、`tests` **420 ≤420**；单文件不超各卡上限（`mod 20/types 112/rules 48/query 74/plan 70/attach 68/reorg 60/snapshot 34/support 66/tree.rs 353`）。

### 5.3 RT-07 四项主断言与五项追加取证

- **文件**：只读 `fixtures/tree/rt07`；**行数上限**：0 行代码。
- **职责**：四项主断言 + 计划只读/执行后快照/撤销/确定性 100/并发 8 逐项取证；性能例手工执行并按「命令/实测/target/verdict」四列记录。
- **关键签名**：无。
- **验证**：`cargo test -p sc-tools --offline --test tree tr_ -- --nocapture`（38 例全跑，含 RT-07 四项与五项追加）；`cargo test -p sc-tools --release tr_perf_ -- --ignored --nocapture`；`git status --short fixtures/`。
- **判据**：①既有 50 ID 交集 **50/50** 且六字段摘要不变；②5/5 新节点 `path` 非空、`len==depth`、首元素为根、末元素为自身；③`nodes_after − nodes_before = **5 ≤ 5**`；④全树 `cycle=0`/`duplicate_id=0`/深度 ≤32；五项：计划前后 `tree_unchanged=true` 且 `snapshot_out=0`、快照 `nodes=50`+`snapshot_id` 回显、撤销 `restore_eq=true`+二次 `Err`、`runs=100 identical=true`、8 线程 `concurrency_identical=true`/`panic_count=0`/撤销恰 1 次生效；`tr_perf_` 四项 `p95_ms ≤30/10/60/60`、`peak_extra_mib ≤8`、`snapshots_held ≤1`（参考机非 4 核/8 GB 则只打印并按 `TR-E-02` 四列如实登记，**不据此判通过**）。

### 5.4 `report.md`、`todo.md` 第 73 行与终验复跑

- **文件**：`docs/specs/sc_tools/tree/report.md`（新增）、`docs/todo.md` 第 **73** 行（1 行）；**行数上限**：0 行代码。
- **职责**：按 T-17/T-16 `report.md` 结构写（结论 / 门禁 / 交付物与行数 / `TR-A-01…14` 逐项 / 偏差 / 验收口径 / 回滚 / 状态）；回填 T-18 状态与进度；复跑 G-01…G-14。
- **关键签名**：无。
- **行数上限**：`report.md` ≈110 行、`todo.md` 1 行。
- **验证**：`grep -n '| T-18 |' docs/todo.md`；`git diff -- docs/todo.md`；`wc -l docs/specs/sc_tools/tree/report.md`；G-01…G-14 复跑；`git status --short`。
- **判据**：T-18 仍在**第 73 行**且 diff 仅该行；报告每条「通过」附命令原文与数字，按「本机实测 / 仅静态断言 / 未验证」分列；`TR-A-11` 用四列；`TR-A-13` 明写 `src 490≤500`、`tests 420≤420`、`tr_ 38`（非 ignore 37）；偏差至少登记 `D-18-01`（本地 `title_key` 不剔除符号）、`D-18-02`（`TreeError` 为别名）、`D-18-03`（`tree_undo` 非第五工具）、`D-18-12`（spec §7.1 草案 4 个用例短名与 design §2.7.2 命名不一致，见 §7.5）；F5 成功指标写「未验证（无 run/user 数据）」；复跑与 5.1–5.3 一致；无允许清单外新增文件。

## 7. 验收口径（不阻塞交付）

1. **参考机 p95**：本机非 4 核/8 GB，`tr_perf_*` 只打印实测，`TR-A-11` 按四列如实登记，不据此判「通过」。
2. **F5 成功指标**（7 日内挂树 ≥60%、整理采纳率 ≥80%）：无真实用户与 run 数据 → 报告写「未验证」，不得用 RT-07 夹具结果冒充。
3. **夹具冻结**：`fixtures/tree/rt07` 三文件一次性冻结；`git diff fixtures/` 非空即失败，不得由被测实现生成期望树。
4. **预算纪律**：`src >500` 或 `tests >420` 或 `tr_` 非 ignore <24 → 判 **`TR-A-13` 未通过**并附实测；只能同文件压缩（`#[rustfmt::skip]` 单行结构体、合并同构分支），**不得删断言、不得改阈值、不得改夹具、不得把业务塞进 `mod.rs`/`lib.rs`**。
5. **用例命名偏差**：spec §7.1 草案的 `tr_empty_tree_query_ok`、`tr_error_detail_clamped`、`tr_inputs_immutable`、`tr_plan_readonly_tree_unchanged` 4 个短名在 design §2.7.2 的 38 例表中不存在；验收统一用族前缀（`tr_query_`/`tr_plan_`/`tr_attach_`/`tr_reorg_`/`tr_degrade_`/`tr_no_id_`/`tr_limits_`/`tr_rules_`/`tr_contract_`/`tr_determinism_100`/`tr_concurrency_8`），对应关系见 4.3/4.4，报告登记 `D-18-12`。
6. **`tree_reorg` 不进 RT-07 主断言**（`TR-Q-13`），仅由 6 例覆盖。
7. **存量预算**：`sc-tools` 存量 `src 1,530`/`tests 1,825` 不在本任务修复范围；只判 T-18 新增 490/420。

## 8. 验收命令清单（14 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-tools --offline` | 123 passed / 0 failed / 7 ignored |
| G-04 | `--list \| grep -c '^tr_'`；`kpm_`/`tlk_`/`tl_` | 38（非 ignore 37）；30/29/33 |
| G-05 | `wc -l`（`src/{lib,tree/*}`、`tests/{support/mod,support/tr,tree.rs}`） | 490≤500、420≤420、lib 33 |
| G-06 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、`allowed=21 actual=21` |
| G-07 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0 checked=6 violations=0` |
| G-08 | 五条 `grep`（网络/模型、写盘/持久化、时钟、ID/hash、召回） | 均 0 行 |
| G-09 | `cargo tree -p sc-tools --edges normal --depth 1`；禁止路径 `git diff --stat` | 内部 5 / 外部 0；空输出 |
| G-10 | `cargo test -p sc-tools --release tr_perf_ -- --ignored --nocapture` | 四项 p95 / peak / snapshots 打印 |
| G-11 | `cargo test -p sc-tools --offline --test tree tr_attach_ -- --nocapture` | 10 例全过；RT-07 四项 4/4 |
| G-12 | `cargo test -p sc-tools --offline --test tree tr_ -- --nocapture` | 38 例全过；五项追加 5/5 |
| G-13 | `ls fixtures/tree/rt07`；`git status --short fixtures/` | 3 个 txt；仅 `tree/` 新增 |
| G-14 | 报告数字与 G-03/G-04/G-05 输出交叉核对 | 完全一致 |
| R-01 | 删 `src/tree/`；`git restore crates/sc-tools/src/lib.rs`；`cargo check -p sc-tools` | `lib.rs=29`；`pub mod tree` 命中 0；check 退出 0 |
| R-02 | 删 `tests/tree.rs`、`tests/support/tr.rs`、`fixtures/tree/`；`git restore tests/support/mod.rs` | `tr_`=0；`tl_`=33、`tlk_`=29、`kpm_`=30；`fixtures/` 干净 |

> 计数口径：验收门禁 **14 条**（G-01…G-14）；回滚 **2 条**（R-01/R-02）单列。回滚顺序：先删测试/夹具 → 再删代码与 `lib.rs`。

## 9. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `crates/sc-tools/src/tree/`；`git restore crates/sc-tools/src/lib.rs` | `wc -l src/lib.rs`=29；`grep -c 'pub mod tree'`=0；check 退出 0 |
| 测试 | 删除 `tests/tree.rs`、`tests/support/tr.rs`；`git restore tests/support/mod.rs` | `--list \| grep -c '^tr_'`=0；`tl_`=33、`tlk_`=29、`kpm_`=30 |
| 夹具 | 删除 `fixtures/tree/`（仅本任务新增） | `git status --short fixtures/` 干净；`fixtures/{web,docs,images,kp}` 未动 |
| 依赖/门禁 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`scripts/**` 均零改） | G-06/G-07 指纹不变；`checked=6` |
| 文档 | 删除 `report.md`；`docs/todo.md` 第 73 行回「未开始 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无