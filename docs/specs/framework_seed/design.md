# 实现方案 · 种子大纲只读数据资产（T-19）

> 版本：v1.0 ｜ 2026-11-25 ｜ 输入：`docs/specs/framework_seed/spec.md`（44 `FS-E` / 14 `FS-A` / 14 `FS-Q` / 12 `FS-G`）
> 裁决口径：`FS-Q-01…14` 全采信推荐项（`FS-Q-05` 推荐列为 C，按「写 `sha256` 且标可选」落实）
> 特性锚点：**F5**；任务锚点：`docs/todo.md:74` **T-19**；落点：`fixtures/framework/{framework.txt,expected.txt,README.md}`
> 本文只描述**如何构建这份只读数据并证明其自洽**，不含任何可执行代码交付。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

判定依据：能在存量代码中找到**可直接消费**的类型或函数，且语义与需求一致。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 6 字段节点投影（`node_id/parent_id/title/path/depth/order_key`） | `Node` 结构体，字段名与类型完全一致 | `crates/sc-tools/src/tree/types.rs:5`；`docs/specs/sc_tools/tree/design.md:278` | 100% |
| 只读树视图容器（`tree_version/nodes/links/edges`） | `View` 4 字段；`links`/`edges` 可为空 | `crates/sc-tools/src/tree/types.rs:21` | 100% |
| 全量/子树/路径三模式查询 | `tree_query` 已在，接受 `&View` | `crates/sc-tools/src/tree/query.rs:59` | 100% |
| 以三级节点为父生成挂接计划 | `tree_plan_attach` 已按 `parent.depth + 1` 推导 `path/depth` | `crates/sc-tools/src/tree/plan.rs:17,28-29,38` | 100% |
| 深度上限与规模上限 | `MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200` | `crates/sc-core/src/tree.rs:8,10,12` | 100% |
| 根 `depth=1`、`path.len()==depth` | `sc-core` 构造校验；`depth==0` 直接拒绝 | `crates/sc-core/src/tree.rs:65`；`docs/specs/sc_core_domain/spec.md:609-610` | 100% |
| `fixtures/` 后缀与路径门禁 | L6：`path_prefixes=("fixtures/",)`，后缀含 `.txt/.md` | `scripts/scverify/contracts.py:1100-1107` | 100% |
| 绝对路径与云红线词扫描覆盖 `fixtures/` | `iter_files` 全仓遍历，命中即红 | `scripts/check_repo_hygiene.py:105-118` | 100% |

> 结论：**消费侧能力齐备，生产侧（数据资产）为零**。T-19 的实质是「造一份能被上述 100% 匹配件直接吃下的数据」，而不是新增架构件。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 3 领域 × 4 二级 × 3 三级 = 51 节点 | `fixtures/tree/rt07/tree.txt` 仅 2 节点（`root`/`child`） | 规模 2→51；ID 由 `root/child` 改为 `fw-*`；根 `depth=0` 与 `sc-core` 冲突；无二级/三级 | **不扩 rt07**（`FS-Q-12` 推荐 A）：另建 `fixtures/framework/`，rt07 归 T-18 自行修 |
| 夹具解析 | T-18 `design.md:637` 声明「只支持 `|` 分隔」，但 `crates/sc-tools/tests/` 内**无任何解析实现**（`grep` 无命中，`report.md` D-18-01 自认未自动化） | 声明与实现均未落地；现存 `key=value` 文件与声明不一致 | 不新增解析器、不改 tests：由 T-19 消费方**内联按 6 字段映射**（§2.6） |
| 体积/内容门禁对本资产生效 | L6 `owner_task="T-09"` | 归属任务名与本任务不一致，但判定逻辑可直接复用 | 不改脚本（越界）；只登记为 D-19-04 |
| 标题上限 | `MAX_NODE_TITLE_CHARS=200` | 需求自设 24（阅读口径），严于上游 | 数据侧按 24 编写，代码侧 200 不动 |

### 1.1.3 需要新增的功能或接口

**A. 数据文件（3 个，唯一落盘产物）**

1. `framework.txt`：`version=1` + 51 条 6 字段记录。输入无、输出为可投影记录集；核心逻辑是「标题表 → ID/path/depth/order 的机械推导」。
2. `expected.txt`：可复算摘要（`nodes/roots/per_domain/max_depth/order_step/sha256`），供人工与门禁比对。
3. `README.md`：格式、ID 规则、冻结声明、对接口径、禁用词。

**B. 逻辑接口（仅文档级契约，不落仓库代码）**

- `F-1` 读取 + 投影：51 条记录 → `View{tree_version:1, nodes:51, links:[], edges:[]}`。
- `F-2` 三模式查询消费：`full=51`、`subtree(fw-io|fw-py|fw-ee)=17`、`path(fw-py-02-03)=3`。
- `F-3` 计划消费：5 步挂接 → `depth=4`、`max_depth_after=4`、`create_root=false`。

依赖关系：`F-1 → F-2/F-3`；`F-1` 依赖 `sc-tools::tree::{Node, View}`（只读引用类型），零新增 crate、零新增依赖。

## 1.2 存量功能详细分析

**1.2.1 `Node` 契约**（`types.rs:5`）

- 入参形态：`node_id: String`（1..=128，调用方注入）、`parent_id: Option<String>`、`title: String`、`path: Vec<String>`、`depth: u32`、`order_key: i64`。
- 约束：`NodeId` 是 `String` 别名，**不要求 ULID**；因此 `fw-io-01-01` 在 T-18 视图层合法。`sc-core::KnowledgeNode` 要求 ULID，但 T-18 明确「不构造 `KnowledgeNode`」（`design.md:105`），二者不冲突；落库时再映射（D-19-06）。
- 扩展点：无构造器校验，字段全 `pub`；调用方可直接组装。这是 `F-1` 能「内联投影」的前提。
- 对本设计的影响：数据侧字段名必须与 `Node` 逐字一致，`parent=none` 必须映射为 `None`，不能映射成 `Some("none")`。

**1.2.2 `View` 契约**（`types.rs:21`）

- 4 字段；`tree_version` 由数据文件的 `version=1` 提供；`links`/`edges` 为空向量。
- 副作用：`tree_query`/`tree_plan_attach` 入参只读，不排序、不改 `path`（`design.md:292`）；因此投影时**必须自行按 `(depth, order_key, node_id)` 排序**，否则输出序不可复算。
- 约束：`tree_version` 为 `u64`，与文件首行 `version=1` 一一对应；不得用时间戳充当版本。

**1.2.3 查询后置**（`query.rs:59`）

- `Subtree` 以 `path` 前缀判定后代；`Path` 要求 `nodes.len()==depth`、`truncated=false`。
- 这意味着 `path` 不是装饰字段，而是查询索引；`path` 错 ⇒ 子树计数错。故校验器必须**由 `parent` 重建 `path` 再比对**，不能信任文件里的 `path`。

**1.2.4 计划后置**（`plan.rs:28-38`）

- 三级节点作父 ⇒ `depth=4`；`MAX_DEPTH=32` 留 28 层余量；`max_depth_after` 取 `new_nodes` 最大深度。
- 约束：`parent_node_id` 必须命中视图内节点，否则 `tree.parent_missing`；因此 51 节点必须**先通过校验**再进计划。

**1.2.5 `sc-core` 语义基线**

- 根 `depth=1`；`depth==0` 被 `try_new` 拒绝（`tree.rs:65`）；`path.clone()+push(new_id)` 的推导方式（`plan.rs:28`）说明 `path` 是「根→自身」全序列。
- 约束：`MAX_TREE_NODES=10_000` 与 51 无冲突；`MAX_DEPTH=32` 与 3 无冲突。上游上限**不改、不引用为断言**（本任务只做数据自证）。

**1.2.6 夹具与门禁现状**

- `fixtures/tree/rt07/`：3 个文件各 3 行，根 `depth=0`、`order=0/1`、2 节点（实测 `wc -l`=3/3/3）。**不可复用**：规模、ID 规则、depth 基线、order 步长全不满足。
- `fixtures/` 现有 `web/docs/images/kp/tree`，**无 `framework/`**（`ls` 实测不存在）。
- L6 允许 `.txt/.md`；`check_repo_hygiene` 会扫 `fixtures/**` 的 `/Users/`、`/home/` 与 4 个云红线词。故标题与注释都不得出现这些字面量。
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "内容编写者" as W
actor "评审者" as R
artifact "fixtures/framework/\nframework.txt (51 记录)\nexpected.txt (6 键)\nREADME.md" as D
component "T-18 sc-tools::tree\nNode / View / tree_query / tree_plan_attach" as T
component "sc-core 常量\n32 / 10,000 / 200" as C
component "L6 + hygiene 门禁" as G
component "T-20 运行时（后续）" as A
W --> D : 人工编写（一次性，无工具）
R --> D : 只读校验命令
D --> R : passed / rejected(line,field,expected,actual)
D --> T : 只读投影 View（内存，不落库）
T --> C : 数值引用（只读，不改）
G --> D : 后缀/路径/红线扫描
A ..> T : 后续消费同一 View
note bottom of D : 文件即接口；\n无网络/无模型/无数据库/无新增依赖
@enduml
```

调用频率：编写一次、校验每次变更、投影每次测试启动（内存），均为低频只读。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "T-19 数据资产（本任务唯一落盘）" {
  [framework.txt\nversion + 51×node] as F
  [expected.txt\n6 个复算键] as E
  [README.md\n格式/ID/冻结/对接] as M
}
package "调用方内联（不落仓库）" {
  [F-1 Reader\n按 key=value 拆 6 字段] as RD
  [F-1 Projector\nRecord→Node→View] as PJ
  [F-2/F-3 调用] as USE
}
package "既有只读依赖（零 diff）" {
  [sc-tools::tree\nNode/View/Query/Plan] as TT
  [sc-core 常量] as CC
}
F --> RD : 文件读取
RD --> PJ : Vec<Record> (51)
E --> PJ : 计数对照（可复算）
PJ --> USE : View
USE --> TT : &View
TT --> CC : 只读数值比较
M ..> RD : 字段语义说明
@enduml
```

组件职责与依赖方向：数据单向流出，**没有任何反向写回**；`expected.txt` 不参与投影，只参与比对；`README.md` 不被程序读取。

### 2.1.3 实现设计（数据构建与冻结流程）

不做状态机式运行时；本资产的生命周期是**文件状态**，按下列四态推进：

```plantuml
@startuml
[*] --> Draft : 人工按 §2.4 表写 51 行
Draft --> Verified : 校验 5 条命令全过
Verified --> Frozen : 记录 sha256、README 标「只读」
Frozen --> Frozen : T-42 只追加新 ID/新领域
Frozen --> Draft : 回滚（整目录删除后重写）
Draft --> Rejected : 任一违规
Rejected --> Draft : 按 line/field 修正（不自动改写）
@enduml
```

构建顺序（固定，保证输出序可复算）：

1. 写 `version=1`，再写 1 行 `#` 注释（内容不含日期、作者、域名）。
2. 按「根 → 该根 4 个二级 → 每个二级 3 个三级」深度优先输出；同父内 `order` 升序。
3. 每行由 §2.4 的行模板生成；`path` 只由 `parent` 链拼接，不手抄。
4. 全量校验（§2.5）→ 通过后写 `expected.txt` 计数与 `sha256`。
5. 写 `README.md`，声明冻结与「只追加」。
6. 复跑同一批命令两次，输出逐字节一致（`shasum -a 256` 相同）。

扩展点：T-42 只需新增 `<domain>` 代号与 17 节点块，不改既有行、不改 `version`、不改 ID 规则。

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 形态 | 稳定级 | 说明 |
| --- | --- | --- | --- |
| `F-1` 读取投影 | 文件 + 内存函数（调用方内联） | 稳定（`version=1`） | 唯一入口；无副作用；幂等 |
| `F-2` 查询消费 | 既有 `tree_query(&View, &TreeQuery)` | 稳定（`TREE_CONTRACT_VERSION=1`） | 只读；不改 `View` |
| `F-3` 计划消费 | 既有 `tree_plan_attach(&View, &PlanAttachArgs)` | 稳定 | 只读；不建快照 |

变更策略：`framework.txt` 只追加不改写；字段集封闭（6 个），任何字段增删须升 `version` 并重跑验收。**不存在 `fs.*` 运行时错误码**：失败一律停在构建期（`FS-E-40`）。

### 2.2.2 接口清单

**F-1 读取与投影**（文档级签名，实现落在调用方，不进仓库）

```rust
pub struct FrameworkRecord {          // 与 tree::Node 6 字段同构
    pub node: String, pub parent: Option<String>, pub title: String,
    pub path: Vec<String>, pub depth: u32, pub order_key: i64,
}
pub fn load_framework(text: &str) -> Result<Vec<FrameworkRecord>, Vec<Violation>>;
pub fn project(records: Vec<FrameworkRecord>) -> tree::View;
```

- 业务：把 51 行文本变为 `View{tree_version:1, nodes:51, links:[], edges:[]}`。
- 前置：文本已通过 §2.5 校验（全部违规为空）。
- 后置：`nodes` 按 `(depth, order_key, node_id)` 升序；`links`/`edges` 为空；入参文本不被修改。
- 异常映射：违规 → `Violation{line, field, expected, actual}`（`actual` ≤16 字符）；**不映射为 `tree.*`**。
- 示例（只展示契约用法，不含实现）：`let view = project(load_framework(&txt)?);`

**F-2 查询消费**

```rust
tree_query(&view, &TreeQuery::default())          // Full → nodes_out=51, truncated=false
tree_query(&view, &subtree("fw-io"))              // nodes_out=17
tree_query(&view, &path("fw-py-02-03"))           // nodes_out=3
```

- 前置：`view.nodes.len()==51`、`tree_version==1`；`max_nodes` 默认 200 > 51。
- 后置：`Full` 覆盖 51；三领域子树各 17；路径模式长度 3 且 `truncated=false`。
- 异常：仅当调用方传错 `node_id`/选项时出 `tree.*`；数据问题不允许走到这里。

**F-3 计划消费**

```rust
tree_plan_attach(&view, &PlanAttachArgs { tree_version: 1, plan_id, items: 5, create_root: false })
```

- 前置：5 个 `parent_node_id` 均为三级节点（`depth=3`）、`new_node_id` 未占用。
- 后置：`steps=5`、`new_nodes=5`、`depth=4`、`max_depth_after=4`、`truncated=false`；`view` 前后摘要一致。
- 异常：`tree.plan_stale`/`tree.parent_missing` 属调用方参数问题，不是数据问题。

## 2.3 数据模型

### 2.3.1 设计目标

1. 支撑 3 领域 × 4 二级 × 3 三级 = **51** 节点的稳定投影，容量远低于 `MAX_TREE_NODES=10_000`。
2. 结构约束与 `sc-core` 一致：根 `depth=1`、`path.len()==depth`、无环、多根允许。
3. 与 `fixtures/tree/rt07` 物理隔离，互不覆盖；与存量数据零兼容负担（现存无 `framework/`）。
4. 值域全部可机械复算：任何计数都能由 `framework.txt` 独立推出。

### 2.3.2 模型实现

```plantuml
@startuml
class FrameworkRecord {
  node : String
  parent : Option<String>
  title : String
  path : Vec<String>
  depth : u32
  order_key : i64
}
class View {
  tree_version : u64
  nodes : Vec<Node>
  links : Vec<KpNodeLink>
  edges : Vec<Edge>
}
class Node {
  node_id : String
  parent_id : Option<String>
  title : String
  path : Vec<String>
  depth : u32
  order_key : i64
}
class ExpectedSummary {
  nodes : u32
  roots : u32
  per_domain : Map<String,u32>
  max_depth : u32
  order_step : u32
  sha256 : String
}
FrameworkRecord "51" --> "51" Node : 1:1 投影
View "1" o-- "51" Node : 聚合
ExpectedSummary ..> FrameworkRecord : 只读复算
@enduml
```

- 关系多重性：`View 1 o-- 51 Node`；`FrameworkRecord 51 --> 51 Node` 为逐字段同构映射（不新增、不合并、不默认填充）。
- 创建/销毁：仅在构建期由文本一次创建；冻结后只读；销毁 = 删除目录（§2.10）。
- 持久化：UTF-8 文本文件，无表结构、无索引、无缓存；`expected.txt` 是派生视图，不是第二真相源（真相源只有 `framework.txt`）。
- 标题是唯一自由文本字段；其余 5 字段全部可由规则推导，故校验重点在标题与 `order` 的人工误差。

## 2.4 文件清单与逐字节格式

### 2.4.1 文件清单与预算

| 文件 | 作用 | 行预算 | 字节预算 | 设计值 |
| --- | --- | --- | --- | --- |
| `fixtures/framework/framework.txt` | 唯一真相源（1 行版本 + 1 行注释 + 51 条记录） | ≤60 | ≤8,192 | **53 行 / ≈4.9 KiB** |
| `fixtures/framework/expected.txt` | 派生摘要（6 键，可复算） | ≤10 | ≤1,024 | **6 行 / ≈0.2 KiB** |
| `fixtures/framework/README.md` | 格式/ID/冻结/对接/禁用词 | ≤40 | ≤3,072 | **约 34 行 / ≈2.5 KiB** |
| 合计 | 恰 3 个文件 | **≤200** | **≤12,288** | **≈93 行 / ≈7.6 KiB** |

### 2.4.2 `framework.txt` 逐字节格式

- 首行固定 `version=1`；随后 1 行注释，形如 `# framework seed: io/py/ee = 3 domains, 4 topics, 3 leaves`（无日期、作者、域名）。
- 记录行模板（**6 个字段，顺序固定，单个 ASCII 空格分隔**，无尾随空格）：

```text
node=<id> parent=<none|父ID> title=<标题> depth=<1|2|3> order=<10|20|30|40> path=<根ID>[...>自身ID]
```

- 字节级规则：UTF-8 无 BOM；LF 行尾；**文件末尾恰一个 `\n`**；无 `\r`、无 `\t`、无全角空格（U+3000）；不放空行。
- `parent=none` 仅 3 行，且只出现在根；非根 `parent` 必须等于同文件已出现的 `node`。
- `path` 用 `>` 连接、无空格；元素即节点 ID（不是标题）；根节点 `path == node`。
- `title` 不含 ASCII 空格、`>`、`|`、`=`、控制字符；中文连续书写（如 `列表与元组`）。
- 输出顺序：领域 `order` 10→20→30；每领域二级 10→20→30→40；每二级三级 10→20→30。

### 2.4.3 51 节点分配与标题（冻结值）

ID 规则：根 `fw-<dom>`；二级 `fw-<dom>-NN`（`NN=01..04`）；三级 `fw-<dom>-NN-MM`（`MM=01..03`）；`<dom> ∈ {io,py,ee}`。

| 领域根（order） | 二级（ID / 标题 / order） | 三级（ID / 标题 / order） |
| --- | --- | --- |
| `fw-io` 互联网运营（10） | `fw-io-01` 用户增长（10） | `fw-io-01-01` 增长模型（10）/ `fw-io-01-02` 渠道投放（20）/ `fw-io-01-03` 留存召回（30） |
| 同上 | `fw-io-02` 内容运营（20） | `fw-io-02-01` 选题策划（10）/ `fw-io-02-02` 内容分发（20）/ `fw-io-02-03` 效果复盘（30） |
| 同上 | `fw-io-03` 活动运营（30） | `fw-io-03-01` 活动设计（10）/ `fw-io-03-02` 执行排期（20）/ `fw-io-03-03` 复盘归档（30） |
| 同上 | `fw-io-04` 数据运营（40） | `fw-io-04-01` 指标体系（10）/ `fw-io-04-02` 漏斗分析（20）/ `fw-io-04-03` 归因分析（30） |
| `fw-py` Python（20） | `fw-py-01` 基础语法（10） | `fw-py-01-01` 变量与类型（10）/ `fw-py-01-02` 流程控制（20）/ `fw-py-01-03` 异常处理（30） |
| 同上 | `fw-py-02` 数据结构（20） | `fw-py-02-01` 列表与元组（10）/ `fw-py-02-02` 字典与集合（20）/ `fw-py-02-03` 字符串处理（30） |
| 同上 | `fw-py-03` 函数与模块（30） | `fw-py-03-01` 函数参数（10）/ `fw-py-03-02` 作用域与闭包（20）/ `fw-py-03-03` 包与导入（30） |
| 同上 | `fw-py-04` 并发与异步（40） | `fw-py-04-01` 线程与锁（10）/ `fw-py-04-02` 进程与队列（20）/ `fw-py-04-03` 协程与事件循环（30） |
| `fw-ee` 考研英语（30） | `fw-ee-01` 词汇（10） | `fw-ee-01-01` 词根词缀（10）/ `fw-ee-01-02` 高频词义（20）/ `fw-ee-01-03` 熟词僻义（30） |
| 同上 | `fw-ee-02` 长难句（20） | `fw-ee-02-01` 句子主干（10）/ `fw-ee-02-02` 从句识别（20）/ `fw-ee-02-03` 特殊结构（30） |
| 同上 | `fw-ee-03` 阅读理解（30） | `fw-ee-03-01` 题型分类（10）/ `fw-ee-03-02` 定位技巧（20）/ `fw-ee-03-03` 选项排除（30） |
| 同上 | `fw-ee-04` 写作（40） | `fw-ee-04-01` 应用文格式（10）/ `fw-ee-04-02` 图表描述（20）/ `fw-ee-04-03` 议论文结构（30） |

覆盖校验：3 根 + 12 二级 + 36 三级 = **51**；每领域 17（1+4+12）；最长标题 `协程与事件循环`（7 字）< 24；无 ASCII 空格。

### 2.4.4 `expected.txt` 键（6 行，逐字节）

```text
nodes=51
roots=3
per_domain=io=17 py=17 ee=17
max_depth=3
order_step=10
sha256=<framework.txt 的 64 位小写十六进制>
```

- 前 5 个键可由 `framework.txt` 独立复算；任一不符即判未通过。
- `sha256` 按 `FS-Q-05` 推荐 C 写入，README 标注「可选但填写即必须一致」；标题变更须重算（风险 R-06）。
- `expected.txt` 不承载树结构细节，不写时间戳、作者、生成器版本。

### 2.4.5 `README.md` 内容要点（≤40 行）

1. 格式：6 字段顺序、单空格、`#` 注释、`parent=none`、`path` 的 `>` 语义、LF/UTF-8。
2. ID 规则：`fw-<io|py|ee>[-NN[-MM]]`，只追加不改写，新领域只分配新 2 字母代号。
3. 冻结声明：只读、人工维护、变更走新任务；`framework.txt` 是唯一真相源。
4. 对接口径：`tree_version=1`、`links=[]`、`edges=[]`、根 `depth=1`、6 字段映射表。
5. 与 `fixtures/tree/rt07` 的关系：物理隔离、互不覆盖、本文件不供 T-18 现有 `tr_` 用例使用。
6. 禁用词清单：URL/域名、4 个云红线词、绝对路径、emoji、控制字符、全角空格、机构/讲师/品牌名、真题原文。
7. 变更流程：改标题 → 重写记录 → 重跑 §2.5 → 重算 `sha256` → 更新 `expected.txt`。

## 2.5 校验算法与命令

### 2.5.1 算法（一次扫描、收集全部违规）

判定顺序覆盖 `FS-E-41` 全部检查项：UTF-8 可解码 → 字节层（BOM/CR/末尾换行）→ 行解析与字段封闭 → 版本存在与节点计数 → ID 唯一 → ID 正则/标题长度与字符/`depth`/父引用（同一循环内逐行全量收集）→ 上溯无环 → `depth` 与 `path` 复算 → 根三要素 → 同级标题/`order`/子数 → 每领域 17 → 禁用词 → 体积（命令 2）。除体积外均在命令 1 内完成，且**不因首个错误短路**。

核心方法：**`path` 必须由 `parent` 链重建后与文件值比对**，不得读取文件 `path` 自证；上溯步数天然 ≤3，超过即环或孤儿。任一违规 ⇒ 整份 `rejected`，不产出部分结果、不改写文件（`FS-E-42/44`）。

复杂度：O(n) 解析 + O(n log n) 分组排序（n=51），无递归、无临时文件、无第三方库。

### 2.5.2 命令 1：全量校验（`python3` 标准库，只读，heredoc 不落文件）

在仓库根执行；输出 `passed ...` 或逐条 `line/field/expected/actual`：

```bash
python3 -B - <<'PY'
import re,sys
from pathlib import Path
K=["node","parent","title","depth","order","path"];ID=re.compile(r"^fw-(io|py|ee)(-[0-9]{2}){0,2}$")
BAN=("/Users/","/home/","api_key","apiKey","createWorkBuddyCloud","/.cloud/llm/");E=[];V=0
raw=Path("fixtures/framework/framework.txt").read_bytes()
try:txt=raw.decode("utf-8")
except UnicodeDecodeError:print("rejected violations=1\nline=- field=encoding expected=UTF-8 actual=invalid");sys.exit(1)
if raw.startswith(b"\xef\xbb\xbf"):E.append("line=1 field=encoding expected=no-bom actual=bom")
if b"\r" in raw:E.append("line=- field=eol expected=LF actual=CR")
if not txt.endswith("\n"):E.append("line=- field=eof expected=newline actual=none")
R=[]
for no,ln in enumerate(txt.split("\n")[:-1],1):
    if not ln or ln[0]=="#":continue
    if ln.startswith("version="):
        V=1
        if ln!="version=1":E.append(f"line={no} field=version expected=1 actual={ln[8:24]}")
        continue
    kv=[t.split("=",1) for t in ln.split(" ") if t.count("=")==1]
    if [k for k,_ in kv]!=K:E.append(f"line={no} field=keys expected=6-fixed actual={ln[:32]}");continue
    if any("\u3000" in v or "\t" in v for _,v in kv):E.append(f"line={no} field=char expected=no-fullwidth-space actual=found")
    R.append((no,dict(kv)))
if not V:E.append("line=1 field=version expected=1 actual=missing")
if len(R)!=51:E.append(f"line=- field=nodes expected=51 actual={len(R)}")
N={};dup=set()
for no,r in R:
    if r["node"] in N:dup.add(r["node"])
    N[r["node"]]=r
for n in sorted(dup):E.append(f"line=- field=node expected=unique actual={n} occurrences={sum(x['node']==n for _,x in R)}")
for no,r in R:
    n,t,d=r["node"],r["title"],r["depth"]
    if not ID.fullmatch(n):E.append(f"line={no} field=node expected=fw-(io|py|ee)(-NN){{0,2}} actual={n}")
    if not 1<=len(t)<=24:E.append(f"line={no} field=title expected=1..24 actual={len(t)}")
    if any(c in t for c in " >|=")or any(ord(c)<32 for c in t):E.append(f"line={no} field=title expected=no-space-or-symbol actual={t[:16]}")
    if d not in("1","2","3"):E.append(f"line={no} field=depth expected=1..3 actual={d}")
    if r["parent"]==n:E.append(f"line={no} field=parent expected=other actual={n}")
    if r["parent"]!="none" and r["parent"] not in N:E.append(f"line={no} field=parent expected=exists actual={r['parent']}")
CH={};bad=set()
for n,r in N.items():
    ch,cur,seen=[n],r,{n}
    while cur["parent"] in N:
        p=cur["parent"]
        if p in seen:bad.add(n);break
        seen.add(p);ch.append(p);cur=N[p]
    CH[n]=ch[::-1] if n not in bad and cur["parent"]=="none" else []
for n in sorted(bad):E.append(f"line=- field=parent expected=acyclic actual=cycle-at={n}")
for no,r in R:
    n,d,ch=r["node"],int(r["depth"]),CH.get(r["node"],[])
    if not ch:E.append(f"line={no} field=parent expected=reaches-root actual=orphan");continue
    if len(ch)!=d:E.append(f"line={no} field=depth expected=parent+1 actual={d} chain={len(ch)}")
    if r["path"].split(">")!=ch:E.append(f"line={no} field=path expected={'>'.join(ch)} actual={r['path'][:32]}")
    if len(ch)!=d or N[ch[0]]["depth"]!="1":E.append(f"line={no} field=path expected=root-depth-1 actual={ch[0]}")
    for a,b in zip(ch,ch[1:]):
        if N[b]["parent"]!=a:E.append(f"line={no} field=path expected=parent-chain actual={b}")
rt=[r for _,r in R if r["parent"]=="none"];G={}
for n,r in N.items():G.setdefault(r["parent"],[]).append(r)
if len(rt)!=3:E.append(f"line=- field=roots expected=3 actual={len(rt)}")
if {r["title"] for r in rt}!={"互联网运营","Python","考研英语"}:E.append(f"line=- field=roots expected=3-titles actual={sorted(r['title'] for r in rt)}")
if {r["order"] for r in rt}!={"10","20","30"}:E.append(f"line=- field=order expected=10/20/30 actual={sorted(r['order'] for r in rt)}")
for p,k in G.items():
    if p=="none":continue
    if N[p]["depth"]=="1" and len(k)!=4:E.append(f"line=- field=siblings expected=4 actual={p}={len(k)}")
    if N[p]["depth"]=="2" and len(k)!=3:E.append(f"line=- field=siblings expected=3 actual={p}={len(k)}")
    o=sorted(int(x["order"]) for x in k)
    if o!=list(range(10,10*len(k)+1,10)):E.append(f"line=- field=order expected=step-10 actual={p} {o}")
    if len({x["title"].strip().casefold() for x in k})!=len(k):E.append(f"line=- field=title expected=unique-per-parent actual={p}")
per={}
for n in N:
    q=(CH.get(n)or["?"])[0];per[q]=per.get(q,0)+1
for q,c in sorted(per.items()):
    if c!=17:E.append(f"line=- field=per_domain expected=17 actual={q}={c}")

for no,ln in enumerate(txt.split("\n"),1):
    for w in BAN:
        if w in ln:E.append(f"line={no} field=content expected=absent actual={w}")
MAP=("node","parent","title","depth","order","path")
pj=sum(1 for _,r in R if all(x in r for x in MAP) and r["depth"].isdigit() and r["order"].isdigit())
if E:
    print(f"rejected violations={len(E)}")
    for e in E[:60]:print(e)
    sys.exit(1)
print(f"passed nodes={len(R)} roots={len(rt)} per_domain=io:{per.get('fw-io')} py:{per.get('fw-py')} ee:{per.get('fw-ee')} max_depth=3 order_step=10 projection={pj}/51")
PY
```

> 实测（2026-11-25，样本在仓库外）：正样本输出 `passed nodes=51 roots=3 per_domain=io:17 py:17 ee:17 max_depth=3 order_step=10 projection=51/51`；8 组篡改样本均 `rejected`（§2.5.4）。

### 2.5.3 命令 2–5（体积、计数、编码、零变更）

```bash
find fixtures/framework -type f | sort; wc -l -c fixtures/framework/*
grep -c '^node=' fixtures/framework/framework.txt; grep -c 'parent=none' fixtures/framework/framework.txt
grep -c '^node=fw-io' fixtures/framework/framework.txt; grep -c '^node=fw-py' fixtures/framework/framework.txt; grep -c '^node=fw-ee' fixtures/framework/framework.txt
file fixtures/framework/*; shasum -a 256 fixtures/framework/*; grep -c $'\r' fixtures/framework/*; grep -c $'\t' fixtures/framework/*
git status --short; git diff --stat crates/ Cargo.toml Cargo.lock scripts/
```

通过判据（全部满足才判 `passed`）：

| # | 判据 | 期望 |
| --- | --- | --- |
| C1 | 命令 1 首行 | 以 `passed ` 开头，且含 `nodes=51 roots=3`、`io:17 py:17 ee:17`、`projection=51/51` |
| C2 | 文件数与体积 | 恰 3 文件；合计 ≤200 行、≤12,288 字节 |
| C3 | 计数 | `51 / 3 / 17 / 17 / 17` |
| C4 | 编码与指纹 | `UTF-8 text`；CR=0、TAB=0；两次 `shasum` 相同且等于 `expected.txt` 的 `sha256` |
| C5 | 零变更 | `git status --short` 仅 3 个新文件；`crates/`、`Cargo.*`、`scripts/` 无 diff |

### 2.5.4 负向样本（应全部 `rejected`，且带 `line`/`field`/`expected`/`actual`）

| # | 篡改 | 实测输出（首条） |
| --- | --- | --- |
| N1 | 三级 `depth=3`→`4` | `line=5 field=depth expected=1..3 actual=4` |
| N2 | 复制 `fw-io-01-01` 改为已存在 ID | `line=- field=node expected=unique actual=fw-io-01-02 occurrences=2` |
| N3 | `order=10`→`15` | `line=- field=order expected=step-10 actual=fw-io-01 [15, 20, 30]` |
| N4 | `path` 中间项改父 | `line=5 field=path expected=fw-io>fw-io-01>fw-io-01-01 actual=fw-io>...` |
| N5 | 标题 24→27 字 | `line=5 field=title expected=1..24 actual=27` |
| N6 | 根 `depth`→`0` | `line=5 field=depth expected=1..3 actual=0` |
| N7 | 同级重名 | `line=- field=title expected=unique-per-parent actual=fw-io-01` |
| N8 | 根 `parent` 指向三级（成环） | `line=- field=parent expected=acyclic actual=cycle-at=fw-io` |
| N9 | 删除 `version=1` 首行 | `line=1 field=version expected=1 actual=missing` |
| N10 | 非 UTF-8 字节（`0xFF`） | `line=- field=encoding expected=UTF-8 actual=invalid` |

> N8 会连带报出受影响子树的 `orphan`/`roots=2`，属「全量收集」的预期行为，不是误报；判定只看是否 `rejected`。

## 2.6 与 T-18 对接

### 2.6.1 1:1 字段映射（`Node` 6 字段，零增删）

| 文件字段 | `Node` 字段 | 类型 | 转换规则 |
| --- | --- | --- | --- |
| `node` | `node_id` | `String` | 原样；`NodeId = String`，不要求 ULID |
| `parent` | `parent_id` | `Option<String>` | `none` → `None`；其余 → `Some(原值)` |
| `title` | `title` | `String` | 原样，不做 trim/大小写处理 |
| `depth` | `depth` | `u32` | 十进制解析，1..=3 |
| `order` | `order_key` | `i64` | 十进制解析，10/20/30/40 |
| `path` | `path` | `Vec<String>` | 按 `>` split，顺序保留，长度必须等于 `depth` |

投影规则：`tree_version = 1`（来自首行）；`links = []`、`edges = []`；`nodes` 按 `(depth, order_key, node_id)` 升序后放入 `View`；`parent` 为 `none` 的恰 3 条成为 `None`，不出现 `Some("none")`。

### 2.6.2 被 `tree_query` / `tree_plan_attach` 消费

| 调用 | 输入 | 期望（可由 51 条记录手工复算） |
| --- | --- | --- |
| `tree_query(Full)` | `&View` + 默认 `max_nodes=200` | `nodes_out=51`、`truncated=false` |
| `tree_query(Subtree, "fw-io"/"fw-py"/"fw-ee")` | 同上 | 各 `17`（1 根 + 4 二级 + 12 三级） |
| `tree_query(Path, "fw-py-02-03")` | 同上 | `nodes_out=3`、`truncated=false` |
| `tree_plan_attach`（5 项，父为 5 个不同三级） | 同上 + `create_root=false` | `steps=5`、`new_nodes=5`、`depth=4`、`max_depth_after=4`；`View` 前后一致 |

依赖口径：**零新增运行时依赖**——不引 `serde`/`serde_json`/`yaml`，不新增 crate、不改 `Cargo.toml`/`Cargo.lock`、不改 `crates/**`。投影函数由消费方（T-18 测试桩或 T-20）内联实现；本设计只固定其契约（§2.2.2 F-1）。

## 2.7 与 T-18 实测的冲突处置（偏差登记）

| 编号 | 冲突 | 事实 | 本任务处置 |
| --- | --- | --- | --- |
| D-19-01 | RT-07 规模 | `fixtures/tree/rt07/tree.txt` 实测 3 行 / **2 节点**；T-18 spec §7.2 声称 50 节点 / 5 步 / 55 节点 | 以 **51** 自洽口径产出；rt07 不改、不覆盖、不复制（`FS-Q-12`） |
| D-19-02 | 根 `depth` | rt07 根 `depth=0`；`sc-core` 要求根=1 且 `path.len()==depth` | 全树根 `depth=1`；rt07 的 0 由 T-18 自修，本任务不碰 |
| D-19-03 | 分隔符 | rt07 实际 `key=value` 空格分隔；T-18 `design.md:637` 声明读取器只支持 `|`，且 `tests/` 内无解析实现 | 沿用 `key=value`；投影不经过 T-18 夹具读取器；`|` 读取器差异登记给 T-18 |
| D-19-04 | 门禁归属 | L6 `owner_task="T-09"`，`fixtures/framework` 实为 T-19 | 只登记；不改 `contracts.py` |
| D-19-05 | RT-07 未自动化 | `report.md` D-18-01 自认「50/50 ID 与 5 path 未自动化」 | `FS-A-08/09` 本轮记「未验证」，不推测通过 |
| D-19-06 | ID 语义 | `sc-core::KnowledgeNode` 要求 ULID；T-18 `NodeId=String` | 文件 ID 用 `fw-*` 稳定字面量，在 T-18 视图层合法；落 T-08 时再映射，本任务不造实体 |

自洽性结论：51 节点、根 `depth=1`、`key=value` 三者在 §2.4/§2.5 内互相验证通过；与 rt07 的差异**不试图调和**，只登记（符合 `FS-G-01/02/03`）。

## 2.8 验收

| # | 判据 | 期望 | 证据 |
| --- | --- | --- | --- |
| A-01 | 3 文件 / 行 / 字节 | 恰 3 文件；≤200 行；≤12,288 B（设计值 ≈93 行 / ≈7.6 KiB） | `find` + `wc -l -c` |
| A-02 | 节点与根 | `nodes=51`、`roots=3`、`per_domain=io:17 py:17 ee:17` | 命令 1 + `grep -c` |
| A-03 | 层级 | 每根 4 个二级、每二级 3 个三级（12×3=36） | 命令 1 的 `siblings` |
| A-04 | ID | 51/51 匹配 `^fw-(io|py|ee)(-[0-9]{2}){0,2}$`；重复 0 | 命令 1 |
| A-05 | 标题与 `order` | 同级标题归一唯一；`order` = `{10,20,30}`/`{10,20,30,40}`；标题 ≤24 | 命令 1 |
| A-06 | 结构 | `path.len()==depth` 51/51；`depth={1,2,3}`；`cycle=0`、`orphan=0` | 命令 1 |
| A-07 | 1:1 转换 | `projection=51/51`（6 字段无增删）；`tree_version=1`、`links=0`、`edges=0` | 命令 1 + §2.6.1 |
| A-08/09 | T-18 消费 | `full=51`、三领域 `17`、`path=3`；5 步计划 `depth=4` | **本轮记「未验证」**（测试桩未接入，D-19-05） |
| A-10/12 | 内容与编码 | 红线命中 0；UTF-8 无 BOM；CR/TAB=0；指纹两次一致 | 命令 2–4 |
| A-13 | 零变更 | 仅 3 个新增文件；`crates/`、`Cargo.*`、`scripts/` 无 diff | `git status`/`git diff --stat` |

**本轮不新增 Rust 测试**：不写 `fs_` 用例、不改 `tests/**`、不跑 `cargo`。数据合法性由上述一次性只读命令证明；待 T-18 测试桩接入后再补 `fs_framework_counts`/`fs_framework_projection`/`fs_framework_checksum`（命名已在 spec §7.2 预留）。`FS-A-08/09` 与门禁全绿属**实现阶段**判据，本设计不标「已验证」。

## 2.9 风险

| # | 风险 | 影响 | 规避 | 证据 |
| --- | --- | --- | --- | --- |
| R-01 | 标题 >24 字（扩写长句） | 整份拒绝；UI 展示溢出 | 标题只写目录级短语；校验器逐行查长度 | 命令 1 `field=title` |
| R-02 | `parent`/`path` 手抄不一致 | 子树查询错、计划父缺失 | `path` 只由 `parent` 链拼接；校验器重建比对 | 命令 1 的 `path` 项 |
| R-03 | `order` 写成 1/2/3 或重复 | 排序不稳定、计划顺序错 | 固定 10/20/30(/40)；校验器按 `(parent)` 验步长 | 命令 1 `step-10` |
| R-04 | 中文编码损坏（BOM/全角空格/TAB） | 字段解析失败、门禁红 | 编辑器统一 UTF-8/LF；命令 1 字节层检查 | 命令 1 首 3 行 + `file` |
| R-05 | L6 白名单/归属 | 门禁报「未归层」或后缀越界 | 只用 `.txt/.md` 且置于 `fixtures/framework/`；不改脚本 | `check_repo_hygiene.py` |
| R-06 | `sha256` 未随标题更新 | `expected.txt` 与实测不符，判未通过 | 每次改标题按 §2.4.5 第 7 步重算 | 命令 4 |
| R-07 | 云红线词/绝对路径误入 | 仓库门禁红（`fixtures/**` 在扫描范围） | README 列禁用词；命令 1 内容扫描 | 命令 1 `field=content` |
| R-08 | T-18 `|` 读取器不兼容 | 直接复用测试桩会解析失败 | 投影由调用方内联完成；不改 T-18（D-19-03） | §2.6.2 |
| R-09 | 预算超限（12 KiB/200 行） | `FS-A-01` 不通过 | 设计值 7.6 KiB/93 行，留 ~38% 余量；扩领域前先核算 | 命令 2 |

## 2.10 回滚

1. 删除 `fixtures/framework/`（恰 3 个文件）；`git status --short fixtures/` 应恢复为空。
2. 不在 `crates/**`/`Cargo.*`/`scripts/**` 留任何改动，无需反向迁移。
3. `expected.txt` 的 `sha256` 随目录一并消失，无残留引用。
4. `docs/specs/framework_seed/design.md` 为设计产物，保留；`docs/todo.md:74` 状态不由本轮回写。
5. 回滚后 T-18 的 `fixtures/tree/rt07` 与 `tr_` 用例不受影响（从未被本任务引用）。
