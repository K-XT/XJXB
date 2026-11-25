# 需求规格 · 种子大纲只读数据资产（T-19）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**FS-Q-01…14 待裁决（正文按推荐 A 起草）；未进入设计**
> EARS 条款：**44 条**（`FS-E-01…FS-E-44`；类型分布见附录 A）｜验收项 `FS-A-01…14`｜待裁决 `FS-Q-01…14`｜冲突与缺口 `FS-G-01…12`
> 特性锚点：**F5**；对应 `docs/todo.md` 第 **74** 行 **T-19**「种子大纲：3 个领域（互联网运营 / Python / 考研英语）三级目录」，落点 `fixtures/framework`
> 上游基线：`docs/project-overview.md` §5 F5（种子大纲匹配 / 增量挂载 / 新增内容不重建已有节点 ID）/ §4 目标用户（考证考研 → 大纲贴合考试科目；职场 → 覆盖通用岗位）/ §9 术语表（**种子大纲 `framework` = 人工整理的领域三级目录，Agent 的挂载目标**；`node` = 大纲中的一个位置）/ §10（F5 → A7+A5 → RT-07）· `docs/architecture.md` §3 ADR-03（邻接表 + 冗余 `path` + 内存树）/ §4.3（`framework ||--o{ node`）/ §7（业务实体落云 Database）· `docs/development.md` §2（`fixtures/` = 语料含期望输出）/ §7 RT-07（已有 50 节点树上新增 5 个知识点；已有节点 ID 全部不变；新增节点有 `path`；增量 ≤ 5）/ §9 排障（「树节点 ID 变了」→ 必须走增量挂载）· `docs/specs/sc_core_domain/spec.md` §5.2/§6.2/§6.3（`KnowledgeNode` 6 字段、`depth` 根=1、`path.len()==depth`、`MAX_DEPTH=32`、`MAX_TREE_NODES=10,000`、`MAX_NODE_TITLE_CHARS=200`、同级归一标题唯一、无环、多根）· `docs/specs/sc_tools/tree/spec.md`（T-18：`TreeView`/`TreeNodeView` 6 字段、`tree_query` 三模式、`tree_plan_attach` 只读计划、`tree.*` 15 码、`TR-Q-16` 明确「不生成 `framework`」）· `docs/specs/sc_tools/tree/design.md` §2.2.2 I-1（`Node{node_id,parent_id,title,path,depth,order_key}`）/ §2.7.1（夹具读取器只支持 `|` 分隔与 `#` 注释）/ §0.2（`fixtures/` 无 `framework/`）· `docs/specs/workspace_skeleton/spec.md` §5.5.1-7（L1–L6 语言层；L6 = `fixtures/`）· `scripts/scverify/contracts.py`（L6 `allowed_source_suffixes = (.html,.json,.md,.bin,.txt,.pdf,.docx,.doc)`；`CLOUD_KEYWORDS`；`FORBIDDEN_ARTIFACT_PATTERNS`）/ `scripts/check_repo_hygiene.py`（`check_abs_path`、`check_cloud_keyword` 对 `fixtures/` 全量扫描）

> **隔离声明（硬约束）**
> 1. 独立编号空间：`FS-E-01…44`、`FS-A-01…14`、`FS-Q-01…14`、`FS-G-01…12`。**不重定义** T-06/T-07/T-09…T-18 的任何既有编号；不引用 `SC-E`/`TR-E` 编号作为本规格条款。
> 2. **只写本文件**：不修改 `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.toml`/`Cargo.lock`、`scripts/**`，**不写 `fixtures/**`**（数据落盘归实现阶段）；冲突只登记附录 C，缺口只登记附录 E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`/`.py`/`.sh`、不运行 `cargo`。本规格的产物是**内容**（只读数据），不是程序。
> 4. **不假设** T-08 存储、T-20 运行时已就位；不假设 T-18 的 RT-07 夹具可复用（实测其为 2 节点玩具夹具，见 §0.2）。
> 5. **冲突遵循上游**：`depth` 根=1、`path.len()==depth`、节点标题 ≤200、同级归一标题唯一、无环、`MAX_DEPTH=32` 以 `sc-core` 为准；文件类型以 L6 白名单为准；未裁决项全部进 `FS-Q`，正文按「推荐 A」起草。

> **起始状态（2026-11-25 只读核对，实测）**
> - `fixtures/framework/`：**不存在**。`fixtures/` 现有 `web/`、`docs/`、`images/`、`kp/{rt05,rt06}`、`tree/rt07`。
> - `fixtures/tree/rt07/tree.txt`：**3 行**（`version=1` + 2 条 `node=` 记录；根 `depth=0`）。`attach.txt`/`expected.txt` 各 3 行（`ids_intersection=2`、`new_nodes=2`、`depth_max=2`）；与 T-18 spec §7.2 声称的「50 节点 / 5 步 / 55 节点」**不符**（T-18 report D-18-01 已自认未自动化）。
> - `crates/sc-core/src/tree.rs`：`MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200`；`depth` 根=1，`path.len()==depth`；`KnowledgeTree` 允许多根。
> - `crates/sc-store/src/registry.rs:54`：`TableId::Framework => "framework"`；`crates/sc-core/src` **无** `Framework` 实体类型、无 `framework_id` 规则。
> - `scripts/scverify/contracts.py:1100-1107`：L6 `path_prefixes=("fixtures/",)`、`allowed_source_suffixes` 含 `.txt/.md/.json`，**不含 `.yaml/.yml/.csv`**；`owner_task="T-09"`。
> - `scripts/check_repo_hygiene.py:105-118`：`check_cloud_keyword`/`check_abs_path` 走 `iter_files`（含 `fixtures/`），命中即红。
> - `docs/todo.md:125`：T-42「种子大纲扩充，从 3 个扩到 30 个领域」→ 本格式须可扩展。

> **范围**：只覆盖 `fixtures/framework` 的**只读种子大纲数据**——文件格式、目录层级（3 级）、三领域节点与标题、稳定 ID、父路径、`order_key`、唯一性、内容口径与禁用词、与 T-18 树投影的 1:1 映射、构建期校验与失败行为、体积预算与 L6 白名单、验收命令。**不含**：任何代码（`.rs/.py/.sh`）、联网抓取、模型生成、落库与 `framework` 表写入（T-08）、大纲匹配算法与自动挂载（F5 后续）、前置缺口识别（F6/RT-08）、`tree_*` 工具任何改动（T-18）、UI 展示（T-26）、第 4–30 个领域（T-42）。

---

# 1. 组件定位

## 1.1 核心职责

本组件是**只读静态数据资产**（不是可执行程序）：提供 3 个领域、每个三级的人工种子大纲，作为 F5 挂载目标的唯一初始内容来源。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 领域与目录草案 | 人工编写（本规格 §5.1 表） | 3 个领域根、12 个二级标题、36 个三级标题 |
| I-2 | 结构约束 | `sc-core` §6.2/§6.3、T-18 §6.2 | `depth` 根=1、`path.len()==depth`、标题 ≤200、同级唯一、无环、`MAX_DEPTH=32` |
| I-3 | 文件类型白名单 | L6（`contracts.py:1100-1107`） | 仅 `.txt/.md/.json/...`；`.yaml/.csv/.yml` 不允许 |
| I-4 | 内容红线 | `check_repo_hygiene.py:105-118`；`CLOUD_KEYWORDS` | 无绝对路径、无云红线词、无 URL |
| I-5 | 体积预算 | 本规格 §4.1 | 3 文件、≤200 行、≤12 KiB |

> 本组件**没有**运行时输入：不被程序调用、不接收参数、不订阅事件；数据在仓库内静态存在，由调用方（T-18 测试桩 / 未来 T-20）以只读方式解析。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | `framework.txt` | T-18 调用方 / 评审者 | 1 行版本 + 51 条 `node=` 记录（6 字段） |
| O-2 | `expected.txt` | 验收 / T-18 | 期望摘要：节点数、根数、每领域层数与节点数、最大深度、ID 与排序摘要 |
| O-3 | `README.md` | 人工 / 后续 T-42 | 字段顺序、ID 规则、冻结与变更流程、禁用词清单 |
| O-4 | 可投影的 `View` | T-18 `tree_query`/`tree_plan_attach` | `tree_version=1`、51 个 `Node`、`links=[]`、`edges=[]` |
| O-5 | 校验结论 | 评审 | 通过，或「行号 + 字段 + 期望/实际」的违规清单 |

## 1.4 职责边界

1. **不写代码**：不新增 `.rs`/`.py`/`.sh`/`.js`，不改 `Cargo.toml`/`Cargo.lock`/`scripts/**`；校验只用既有门禁与一次性只读命令。
2. **不联网、不调模型、不做检索**：不含任何抓取、prompt、embedding、分词逻辑；内容由人工编写并冻结。
3. **不持久化**：不写 `redb`、不写云表、不调用 `sc-store`；`framework` 表落库归 T-08。
4. **不重写 T-18 树工具**：不新增/修改 `tree_query`/`tree_plan_attach`/`tree_attach`/`tree_reorg`，不新增 `tree.*` 码，不改 T-18 的 `View`/`Node` 类型。
5. **不生成知识点与挂接**：`links=[]`、`edges=[]`；不做 `kp` 抽取（T-15）、匹配（T-17）、挂载（T-18）。
6. **不定义 `node_id` 生成算法**：ID 是**人工指定的稳定字面量**，不是 ULID 派生（`NodeId`/ULID 生成归 T-08/T-07）。
7. **不做大纲匹配算法**：F5 的「种子大纲匹配」「手动调整后自动重映射」不在本任务；本组件只提供目标树。
8. **不摘录受版权保护内容**：不含真题原文、教材段落、付费课程讲义；只写标题级目录（≤24 字符）。
9. **不新增错误码**：失败是**构建期/评审期判定**（整份数据视为未通过），不产出 `fs.*` 运行时错误。

> 边界口径：凡「需要运行、需要 IO、需要模型、需要改代码」的行为都不属本组件；本组件只做「内容可校验 + 结构可投影 + 计数可复算」。

---

# 2. 领域术语

**种子大纲（`framework`）**
: 人工整理的领域三级目录，是 Agent 挂载知识点的目标位置集合；本任务产出其初始内容，不产出挂载结果。

**领域根（domain root）**
: 种子大纲中代表一个学习领域的根节点；本任务恰有 3 个（互联网运营 / Python / 考研英语），`parent=none`、`depth=1`。

**三级目录（3-level outline）**
: 由根（第 1 级）、二级主题（第 2 级）、三级条目（第 3 级）构成的固定三层结构；第 4 级及更深不在本任务。

**节点记录（node record）**
: `framework.txt` 中的一条 `node=` 行，含 `node`、`parent`、`title`、`depth`、`order`、`path` 6 个字段。

**稳定 ID（stable ID）**
: 人工指定的节点标识字面量，形如 `fw-io`/`fw-io-01`/`fw-io-01-01`；一经冻结，后续扩领域只追加、不改写。

**父路径（path）**
: 从领域根到当前节点（含两端）的 ID 有序序列，以 `>` 连接；根节点 `path` 等于自身 ID。

**排序键（`order_key`）**
: 同一父下用于显式排序的整数；本任务按 10、20、30… 步进，为后续插入预留空位。

**归一标题（title key）**
: 标题去除首尾空白并做大小写折叠后的比较键；同级内必须唯一。

**投影（projection）**
: 把节点记录转换为 T-18 `Node{node_id,parent_id,title,path,depth,order_key}` 的只读映射动作；不落库、不改 T-18 类型。

**构建期拒绝（build-time rejection）**
: 校验在评审/构建期一次性完成；任一违规即整份数据判未通过，不进入 T-18 输入，不产生运行时 `Err`。

**冻结（freeze）**
: 数据文件一经通过验收即进入只读状态；后续变更须走 T-42 或新增任务，并保持既有 `node_id` 不变。

**如实登记（honest logging）**
: 未达门槛写作「未通过」并附实测数字；不得改阈值、改标题、改计数或写「基本满足」。

---

# 3. 角色与边界

## 3.1 核心角色

- **内容编写者**：按 §5.1 表撰写 51 条节点记录，标题只用标题级用语，不摘录正文。
- **评审者**：核对三领域覆盖、层级、计数、ID 唯一、`path`/`depth` 一致、禁用词、体积预算。
- **AI 协作者**：先读本规格再落数据；不改上游文档与任何代码；数据落盘前先给文件清单与计数。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| T-18 `sc-tools::tree`（只读消费方） | 读取 `framework.txt` 并投影为 `View`；本任务不改其任何类型与行为 |
| `sc-core`（约束来源） | 只读引用 `MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200` 与 `depth/path` 语义 |
| L6 门禁（`scripts/scverify/contracts.py`） | 判定文件后缀与路径前缀；本任务不改脚本 |
| `check_repo_hygiene.py` | 扫描红线词与绝对路径；`fixtures/**` 在扫描范围内 |
| T-08 `sc-store`（后续） | 若需落 `framework` 表，由 T-08 读取本数据；本任务不写库 |

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "内容编写者" as W
actor "评审者" as R
artifact "fixtures/framework\nframework.txt\nexpected.txt\nREADME.md\n(T-19 只读数据)" as F
participant "T-18 sc-tools::tree\ntree_query / tree_plan_attach" as T
participant "sc-core\n上限与树语义" as C
participant "L6 门禁\ncontracts.py / check_repo_hygiene.py" as G
W --> F : 编写 51 条节点记录（人工）
R --> F : 核对计数 / 结构 / 禁用词
F --> T : 只读投影 View（51 Node, links=[], edges=[]）
T --> C : 只读数值比较（32 / 10,000 / 200）
G --> F : 后缀与红线扫描（只读）
note right of F : 零代码/零网络/零模型/零持久化\n不被运行时加载，只被读取
@enduml
```

图中不展示 `sc-store` 落库、T-20 运行时、T-26 UI 与内部文件切分。

---

# 4. DFX 约束

> 本章 9 条（`FS-E-01…09`）。预算为起草值；不足时按 `FS-E-02` 如实登记，不得把断言改成「只打印」。

## 4.1 体积与预算

1. **FS-E-01 文件与体积上限**（普遍型）：The `fixtures/framework` shall 恰含 3 个文件（`framework.txt`、`expected.txt`、`README.md`），合计 ≤200 行且 ≤12 KiB（12,288 字节）。
   a. 验收：`FS-A-01` → `find fixtures/framework -type f | wc -l` = 3；`cat fixtures/framework/* | wc -l` ≤ 200；`wc -c` 合计 ≤ 12,288。
2. **FS-E-02 超预算如实登记**（异常型）：If 任一体积指标超限，then the T-19 验收 shall 记录实测值、文件清单与超限字节数，并判「未通过」。
   a. 验收：`FS-A-01/FS-A-13` → 报告含「target / budget / actual / verdict」四列，verdict 非「通过」时不得标完成。

## 4.2 确定性与可维护性

3. **FS-E-03 内容确定性**（普遍型）：The 数据文件 shall 不含时间戳、随机数、作者名、机器名、绝对路径与生成器版本号；同一份内容重复提交产生逐字节相同文件。
   a. 验收：`FS-A-12` → 全文件 sha256 单一；`grep -rnE '20[0-9]{2}-[0-9]{2}-[0-9]{2}|/Users/|/home/|random|uuid' fixtures/framework` = 0。
4. **FS-E-04 零外访零模型零持久化**（普遍型）：The T-19 shall 不在运行路径调用网络、模型、检索、数据库，不写 `redb`/云表/日志；内容全部来自人工编写。
   a. 验收：`FS-A-10` → 数据内无 `http://`/`https://`/`api_key`/`apiKey`/`createWorkBuddyCloud`/`/.cloud/llm/`；仓库内本任务新增文件后缀集合 ⊆ `{.txt, .md}`。
5. **FS-E-05 零代码产出**（普遍型）：The T-19 shall 只新增 `fixtures/framework/` 下的 `.txt` 与 `.md`，不新增 `.rs`/`.py`/`.sh`/`.js`/`.json`，不改 `Cargo.toml`/`Cargo.lock`/`scripts/**`。
   a. 验收：`FS-A-13` → `git status --short` 仅 3 个数据文件；`git diff --stat Cargo.toml Cargo.lock scripts/` 为空。

## 4.3 合规性

6. **FS-E-06 L6 白名单合规**（普遍型）：The 数据文件 shall 位于 `fixtures/` 前缀下且后缀 ∈ `{.txt, .md, .json, .bin, .html, .pdf, .docx, .doc}`；本任务实际只使用 `.txt` 与 `.md`。
   a. 验收：`FS-A-11` → `python3 -B scripts/check_repo_hygiene.py` 退出 0，`passed=8 failed=0`；无「未归层 / 后缀越界」条目。
7. **FS-E-07 内容红线为零**（普遍型）：The 数据文件 shall 不含绝对路径标记（`/Users/`、`/home/`）与云红线词（`CLOUD_KEYWORDS` 四项），不含任何 URL。
   a. 验收：`FS-A-10` → `grep -cE '/Users/|/home/' fixtures/framework/*` = 0；红线词命中 0。
8. **FS-E-08 编码与行尾**（状态型）：While 数据文件被提交，the 文件 shall 为 UTF-8 无 BOM、LF 行尾、以单个换行结尾，且不含制表符与全角空格。
   a. 验收：`FS-A-12` → `file` 报告 `UTF-8 text`；`grep -c $'\r'` = 0；`grep -c $'\t'` = 0；末尾换行存在。
9. **FS-E-09 术语与上游统一**（普遍型）：The 文件内术语 shall 与 `project-overview` §9 一致——`framework`（种子大纲）、`node`（节点）、`depth`、`path`、`order_key`（文件中字段名为 `order`）、`title`；不引入「章节/知识点/卡片」等同义替换词作为字段名。
   a. 验收：`FS-A-14` → 字段名集合 == `{node, parent, title, depth, order, path}`；`README.md` 与 §2 术语一一对应。

---

# 5. 核心能力

## 5.1 三领域三级目录骨架

### 5.1.1 业务规则

1. **FS-E-10 恰好三个领域根**（普遍型）：The `framework.txt` shall 恰含 3 个 `parent=none` 的根节点，`title` 依次为 `互联网运营`、`Python`、`考研英语`，`order` 为 `10`/`20`/`30`，`depth=1`、`path` 等于自身 ID。
   a. 验收：`FS-A-02` → `grep -c 'parent=none'` = 3；三个标题集合相等。
2. **FS-E-11 每领域四个二级**（普遍型）：The 每个领域根 shall 恰有 4 个二级子节点，`depth=2`，`order` 为 `10/20/30/40`，`path = 根ID + ">" + 自身ID`。
   a. 验收：`FS-A-02` → 二级总数 = 12；每根的子节点数 `[4,4,4]`。
3. **FS-E-12 每个二级三个三级**（普遍型）：The 每个二级节点 shall 恰有 3 个三级子节点，`depth=3`，`order` 为 `10/20/30`，全树节点总数恰为 **51**（3 + 12 + 36）。
   a. 验收：`FS-A-02` → `grep -c '^node='` = 51；三级总数 = 36；`FS-A-03` → 每二级子节点数 `[3×12]`。
4. **FS-E-13 深度恰为 1–3**（普遍型）：The 全树 `depth` shall 只取 `{1,2,3}`，且根=1、子=父+1；不得出现第 4 级或 `depth=0`。
   a. 验收：`FS-A-06` → `cut` 统计 `depth` 值集合 == `{1,2,3}`；无 `depth=0`、无 `depth=4`。
5. **FS-E-14 根数量异常拒绝**（异常型）：If 根节点数 ≠ 3、根标题集合不等于 §5.1.2 表、或任一领域缺二级/三级，then 整份数据 shall 判未通过并列出缺失项。
   a. 验收：`FS-A-02` → 构造缺 1 根/多 1 根的负向样本，校验判 `rejected`；不写「部分可用」。

### 5.1.2 内容口径（唯一标题源，逐条可复算）

| 领域根（ID / order） | 二级（order） | 三级（order 10/20/30） |
| --- | --- | --- |
| 互联网运营（`fw-io` / 10） | 用户增长（10） | 增长模型、渠道投放、留存召回 |
| | 内容运营（20） | 选题策划、内容分发、效果复盘 |
| | 活动运营（30） | 活动设计、执行排期、复盘归档 |
| | 数据运营（40） | 指标体系、漏斗分析、归因分析 |
| Python（`fw-py` / 20） | 基础语法（10） | 变量与类型、流程控制、异常处理 |
| | 数据结构（20） | 列表与元组、字典与集合、字符串处理 |
| | 函数与模块（30） | 函数参数、作用域与闭包、包与导入 |
| | 并发与异步（40） | 线程与锁、进程与队列、协程与事件循环 |
| 考研英语（`fw-ee` / 30） | 词汇（10） | 词根词缀、高频词义、熟词僻义 |
| | 长难句（20） | 句子主干、从句识别、特殊结构 |
| | 阅读理解（30） | 题型分类、定位技巧、选项排除 |
| | 写作（40） | 应用文格式、图表描述、议论文结构 |

> 表中标题为**冻结值**；ID 由 §5.2 规则机械推导（`fw-io-01` … `fw-io-04-03` 等），不另行命名。

6. **FS-E-15 标题长度**（普遍型）：The 每个 `title` shall 为 1–24 个 Unicode 字符（宽于 `sc-core` 的 200 字符硬上限，属本任务自设的阅读口径）；不含 ASCII 空格。
   a. 验收：`FS-A-14` → 逐条 `len(title)` ∈ `1..=24`；`title` 内 ASCII 空格命中 0。
7. **FS-E-16 标题非法拒绝**（异常型）：If `title` 为空、纯空白、>24 字符、含 ASCII 空格或含 `>`/`|`/`=`/换行，then 整份数据 shall 判未通过并给出行号。
   a. 验收：`FS-A-14` → 5 组负向样本各命中 1 条违规，报告含 `line=<n> field=title`。
8. **FS-E-17 内容覆盖面**（普遍型）：The 三领域标题 shall 满足：互联网运营覆盖增长/内容/活动/数据四类通用岗位能力；Python 覆盖语法/数据结构/函数与模块/并发四层递进；考研英语覆盖词汇/长难句/阅读/写作四类考试题型；不出现具体机构、讲师、课程品牌。
   a. 验收：`FS-A-02` → 12 个二级标题集合等于上表；`FS-A-10` → 机构/品牌词命中 0。
9. **FS-E-18 禁用词清单**（普遍型）：The 全文件 shall 不含：任何 URL 与域名、`api_key`/`apiKey`/`createWorkBuddyCloud`/`/.cloud/llm/`、绝对路径、emoji、控制字符、全角空格、真题原文片段、付费课程讲义段落、具体机构与讲师名、竞品产品名。
   a. 验收：`FS-A-10` → 禁用词与符号扫描命中 0；`FS-A-11` → 门禁 `check_cloud_keyword`/`check_abs_path` 绿。
10. **FS-E-19 禁用词命中拒绝**（异常型）：If 任一禁用词出现，then 整份数据 shall 判未通过，报告含行号、命中的词类别与上下文 ≤16 字符，不得输出整行以外内容。
    a. 验收：`FS-A-10` → 3 组注入样本（URL、红线词、机构名）各命中 1 条并给出 `line=`。

### 5.1.3 交互流程

```plantuml
@startuml
actor "内容编写者" as W
participant "framework.txt\n51 条记录" as F
participant "构建期校验\n(只读)" as V
participant "评审者" as R
W -> F : 按 §5.1.2 表写 3 根 / 12 二级 / 36 三级
W -> F : 按 §5.2 规则填 ID / parent / path / depth / order
F -> V : 提交全量记录
V -> V : 计数 → 父存在 → 深度 → path → 唯一性 → 无环 → 标题 → 禁用词 → 体积
alt 任一违规
  V --> R : 判未通过（行号 + 字段 + 期望/实际），不产部分文件
else 全部通过
  V --> R : 通过（51 / 3 / 12 / 36 / depth≤3）
end
@enduml
```

### 5.1.4 异常场景

1. **领域数不足**
   a. 触发条件：只写 2 个领域根。
   b. 系统行为：判未通过，指出缺失的领域标题，不自动补齐。
   c. 用户感知：`rejected roots=2 expected=3`。
2. **层级塌陷**
   a. 触发条件：某二级下直接挂 3 个三级但漏了另一二级，使某领域只有 3 个二级。
   b. 系统行为：判未通过并按领域列出二级计数 `[4,3,4]`。
   c. 用户感知：`siblings per domain` 明细行。
3. **标题越界**
   a. 触发条件：为求完整把三级标题写成 30 字符长句。
   b. 系统行为：判未通过，给出该行标题实际字符数与上限 24。
   c. 用户感知：`line=37 field=title actual=30 max=24`。

## 5.2 节点记录、稳定 ID 与唯一性

### 5.2.1 业务规则

1. **FS-E-20 记录字段封闭**（普遍型）：The `framework.txt` 的每条记录 shall 恰含 6 个 `key=value` 字段，顺序固定为 `node`、`parent`、`title`、`depth`、`order`、`path`；首行为 `version=1`，`#` 开头为注释。
   a. 验收：`FS-A-14` → 用 `awk` 逐行统计 `key` 集合，全集 == 6 字段；字段顺序逐行一致。
2. **FS-E-21 字段缺失或多余拒绝**（异常型）：If 任一条记录缺字段、多字段、字段乱序、`key` 重复，then 整份数据 shall 判未通过并给出行号与字段名。
   a. 验收：`FS-A-14` → 4 组负向样本（缺 `path`、多 `note`、乱序、重复 `node`）各命中 1 条。
3. **FS-E-22 ID 规则**（普遍型）：The `node` 值 shall 满足 `fw-<domain>`（根）/ `fw-<domain>-NN`（二级）/ `fw-<domain>-NN-NN`（三级），其中 `<domain> ∈ {io, py, ee}`、`NN` 为两位十进制 `01..04` / `01..03`；字符集仅小写字母、数字、连字符；长度 4–14。
   a. 验收：`FS-A-04` → 正则 `^fw-(io|py|ee)(-[0-9]{2}){0,2}$` 覆盖 51/51；非匹配 0。
4. **FS-E-23 全树 ID 唯一**（普遍型）：The 51 个 `node` 值 shall 全树唯一，且后续扩容（T-42）只追加新 ID、不改写既有 ID。
   a. 验收：`FS-A-04` → `sort | uniq -d` 输出空；唯一计数 = 51。
5. **FS-E-24 重复 ID 拒绝**（异常型）：If 出现重复 `node`，then 整份数据 shall 判未通过，报告含该 ID 与出现次数。
   a. 验收：`FS-A-04` → 复制 1 条记录 → `rejected duplicate_id=<id> occurrences=2`。
6. **FS-E-25 父引用合法**（普遍型）：The `parent` shall 为 `none`（仅 3 个根）或同一文件内已存在的 `node`；不得等于自身；不得引用未定义 ID。
   a. 验收：`FS-A-06` → 51/51 父引用可解析；`parent=<自��>` 命中 0。
7. **FS-E-26 父引用非法拒绝**（异常型）：If `parent` 指向不存在 ID、等于自身、或根节点带非 `none` 父，then 整份数据 shall 判未通过并给出行号。
   a. 验收：`FS-A-06` → 3 组负向样本各命中 1 条（`parent_missing`/`self_parent`/`root_has_parent`）。
8. **FS-E-27 path 与父链一致**（普遍型）：The `path` shall 等于「领域根 → 自身」的 `node` 序列以 `>` 连接，`split('>').len()` 等于 `depth`，首元素为所在领域根、末元素等于自身 ID。
   a. 验收：`FS-A-06` → 51/51 满足 `len(path)==depth`；首尾元素校验 0 违规。
9. **FS-E-28 path 不一致拒绝**（异常型）：If `path` 长度 ≠ `depth`、首元素非根、末元素非自身、或相邻元素非父子，then 整份数据 shall 判未通过。
   a. 验收：`FS-A-06` → 4 组篡改样本（改中间项、删末项、改首项、长度 +1）各命中 1 条。
10. **FS-E-29 全树无环**（普遍型）：The 父链 shall 从头可达某个领域根且不重复访问节点；51 个节点全部可达、无环、无孤立子图。
    a. 验收：`FS-A-06` → 上溯步数 ≤3 且终止于 `parent=none`；`unreachable=0`、`cycle=0`。
11. **FS-E-30 同级标题归一唯一**（普遍型）：The 同一 `parent` 下 `title` 在「去除首尾空白 + 大小写折叠」后 shall 唯一；跨领域/跨父允许同名。
    a. 验收：`FS-A-05` → 按 `(parent, title_key)` 分组计数全为 1；无双胞胎。
12. **FS-E-31 同级重名拒绝**（异常型）：If 同一父下出现归一后同名的两个子节点，then 整份数据 shall 判未通过并给出 `parent` 与 `title`。
    a. 验收：`FS-A-05` → 把 `列表与元组` 复制为 `列表与元组` 两次 → `rejected duplicate_sibling_title`。
13. **FS-E-32 排序键规则**（普遍型）：The `order` shall 为同级内互不相同的非负整数，按 `10/20/30(/40)` 步进 10；根为 `10/20/30`；不得重复、不得为 0 或负数。
    a. 验收：`FS-A-05` → 每父下 `order` 集合等于 `{10,20,30}` 或 `{10,20,30,40}`；重复 0。
14. **FS-E-33 同级稳定输出序**（状态型）：While 任一父的子节点被枚举，the 顺序 shall 为 `order` 升序；`order` 相同时以 `node` 字节序升序（本任务不应出现相同 `order`）。
    a. 验收：`FS-A-05` → 对 3 个根与 12 个二级分别排序，结果与文件内出现顺序一致；重复运行顺序不变。

### 5.2.2 交互流程

`framework.txt` → 结构校验（只读）：字段封闭 → ID 规则 → ID 唯一 → 父存在/非自引用 → 全树无环 → `path`/`depth` 一致 → 同级标题唯一 → `order` 互异。任一步失败即整份拒绝并给出行号与字段；全部通过则输出「51 节点结构合法」，不产生中间产物。

### 5.2.3 异常场景

1. **ID 前缀被当成父子关系**
   a. 触发条件：实现方用「ID 前缀」判父子，而不读 `parent`。
   b. 系统行为：判为违规实现（本规格要求父子只由 `parent` 决定）；用 `parent` 复算后若与 `path` 不符即失败。
   c. 用户感知：`path_mismatch` 明细。
2. **order 用连续 1..N**
   a. 触发条件：写成 `1/2/3`。
   b. 系统行为：判未通过（违反步进 10 口径），并给出期望值。
   c. 用户感知：`order=1 expected=10`。
3. **跨领域同名误判**
   a. 触发条件：把「同级唯一」误扩为「全树唯一」，与两个领域都有「数据分析」类标题冲突。
   b. 系统行为：`FS-E-30` 只约束同父；跨父同名不判失败，但需在 `README.md` 说明。
   c. 用户感知：报告中「跨父同名」列为提示项而非失败项。

## 5.3 与 T-18 树投影的对接

### 5.3.1 业务规则

1. **FS-E-34 1:1 字段投影**（普遍型）：The 节点记录 shall 按固定映射投影为 T-18 `Node`：`node→node_id`、`parent→parent_id`（`none` 映射为 `None`，其余 `Some(String)`）、`title→title`、`depth→depth`（`u32`）、`order→order_key`（`i64`）、`path→path`（按 `>` 拆分为 `Vec<String>`）；不得增删字段或改名。
   a. 验收：`FS-A-07` → 投影后逐条 6 字段相等（51/51）；字段名集合与 T-18 design §2.2.2 I-1 一致。
2. **FS-E-35 视图元数据**（事件型）：When 投影为 `View`，the 调用方 shall 取 `tree_version=1`、`links=[]`、`edges=[]`，因为本任务不产知识点、挂接与前置边。
   a. 验收：`FS-A-07` → `links.len()=0`、`edges.len()=0`、`tree_version=1`；`README.md` 显式声明该口径。
3. **FS-E-36 全量投影与 depth 基线**（普遍型）：The 投影 shall 覆盖全部 51 个节点（不抽样、不截断），`depth` 以**根=1**为基线（与 `sc-core` 一致），不得沿用 `fixtures/tree/rt07/tree.txt` 的 `depth=0`。
   a. 验收：`FS-A-07` → `nodes.len()=51`；根 `depth=1`；与 rt07 的 `depth=0` 差异在 `FS-G-02` 登记。
4. **FS-E-37 可被三模式查询消费**（事件型）：When `tree_query` 以 `full`/`subtree`/`path` 消费该视图，the 结果 shall 可复算：`full`=51；`subtree(fw-io)`=17、`subtree(fw-py)`=17、`subtree(fw-ee)`=17；`path(fw-py-02-03)` 长度=3。
   a. 验收：`FS-A-08` → 三种模式节点数与手工集合逐条相等；`truncated=false`（`max_nodes` 默认 200 > 51）。
5. **FS-E-38 可作挂接计划的输入树**（普遍型）：The 视图 shall 支持 `tree_plan_attach` 以三级节点为 `parent_node_id` 生成计划：推导 `depth=4 ≤32`、`create_root=false`（树非空）、`new_node_id`/`kp_id`/`plan_id` 全由调用方注入。
   a. 验收：`FS-A-09` → 5 步计划 `depth=4`、`steps=5`、`max_depth_after=4`、树状态前后不变。
6. **FS-E-39 不触碰 T-18 与依赖**（普遍型）：The T-19 shall 不新增/修改 `crates/sc-tools/src/tree/**`、不改 `View`/`Node`/`TreeView` 类型、不新增 crate 依赖、不改 `tests/support/tr.rs`，也不改 T-18 的 `fixtures/tree/rt07`。
   a. 验收：`FS-A-13` → `git diff --stat crates/` 与 `Cargo.toml`/`Cargo.lock` 为空；T-18 的 `tr_` 用例计数不变。
7. **FS-E-40 投影失败即构建期拒绝**（异常型）：If 投影后出现 `depth`/`path`/`parent` 不一致或节点数 ≠51，then 数据 shall 判未通过并停在构建期，**不得**由 T-18 工具在运行时返回 `tree.*` 错误来暴露。
   a. 验收：`FS-A-07` → 人为把 1 条 `depth` 改为 4 → 校验判 `rejected`；T-18 工具侧零改动、零新增错误码。

### 5.3.2 交互流程

```plantuml
@startuml
participant "调用方\n(T-18 测试桩 / T-20)" as UP
participant "framework.txt\n(只读)" as F
participant "投影\n(调用方内联)" as P
participant "tree_query /\ntree_plan_attach" as T
UP -> F : 读取 51 条记录
UP -> P : 按 §5.3.1-1 映射
P --> UP : View{tree_version=1, nodes=51, links=[], edges=[]}
UP -> T : &View + 参数（全由调用方注入）
T --> UP : QueryResult / AttachPlan（tree.* 仅用于调用方参数问题）
note right of P : 数据问题在构建期被拒\n不进入运行时 Err 路径
@enduml
```

### 5.3.3 异常场景

1. **根 depth 写成 0**
   a. 触发条件：照抄 `fixtures/tree/rt07/tree.txt` 的 `depth=0`。
   b. 系统行为：投影后 `path.len()!=depth` 且根判断失败，判未通过。
   c. 用户感知：`line=<n> field=depth actual=0 expected=1`。
2. **把 links 预填知识点**
   a. 触发条件：为「看起来完整」在数据里塞 `kp_id`。
   b. 系统行为：违 `FS-E-35`（`links=[]`）与 `FS-E-20`（字段封闭），判未通过。
   c. 用户感知：`unexpected_field=kp_id`。
3. **用 T-18 工具「兜底」**
   a. 触发条件：数据有错但指望 `tree_query` 返回 `tree.path_mismatch`。
   b. 系统行为：判为违反 `FS-E-40`；数据必须先自证合法。
   c. 用户感知：验收报告「运行期兜底=0」。

## 5.4 构建期校验与失败行为

### 5.4.1 业务规则

1. **FS-E-41 一次性全量校验**（普遍型）：The 校验 shall 一次扫描全部 51 条记录并收集**全部**违规项，不因首个错误短路；判定顺序固定为：字段封闭 → 计数 → ID 规则 → ID 唯一 → 父存在 → 无环 → `path`/`depth` → 同级标题 → `order` → 禁用词 → 体积。
   a. 验收：`FS-A-14` → 构造同时含 3 类违规的样本，返回违规数 = 3（不少于）。
2. **FS-E-42 整份拒绝无部分产物**（异常型）：If 任一违规，then 整份数据 shall 判未通过，不产出「可用子集」、不跳过坏行、不自动改写标题。
   a. 验收：`FS-A-14` → `rejected` 时可用节点计数 = 0；文件不被静默修正（`git status` 无自动变更）。
3. **FS-E-43 违规可定位**（普遍型）：The 每条违规 shall 携带 `line`、`field`、`expected`、`actual` 四要素；`actual` 截断到 ≤16 个 Unicode 字符。
   a. 验收：`FS-A-14` → 抽样 10 条违规，四要素齐全率 100%。
4. **FS-E-44 校验只读**（普遍型）：The 校验命令 shall 不创建/修改/删除仓库文件（不用临时文件、不写缓存），只读 `fixtures/framework` 与 `scripts/scverify`。
   a. 验收：`FS-A-13` → 校验前后 `git status --short` 相同；`$TMPDIR` 无新增。

### 5.4.2 交互流程

评审者触发只读校验 → 读取 `framework.txt`/`expected.txt` → 按 §5.4.1-1 顺序全量扫描 → 有违规则返回 `rejected`（逐条 `line/field/expected/actual`），否则 `passed`（51/3/12/36/depth≤3/≤12 KiB）。全程不写文件、不联网、不调模型。

### 5.4.3 异常场景

1. **只报第一个错误**
   a. 触发条件：校验器遇首个失败即返回。
   b. 系统行为：违反 `FS-E-41`，判校验器不合格，需重跑全量。
   c. 用户感知：3 违规样本只得到 1 条。
2. **自动「修正」数据**
   a. 触发条件：校验器顺手 trim 标题并回写文件。
   b. 系统行为：违反 `FS-E-44`，判未通过。
   c. 用户感知：`git status` 出现未授权变更。
3. **校验依赖第三方库**
   a. 触发条件：用 `yaml`/`pandas` 解析。
   b. 系统行为：违反零依赖与 L2 约束；只能使用 Python 3 标准库或 shell 只读命令。
   c. 用户感知：`ImportError` 或门禁红。

---

# 6. 数据约束

> 只定义逻辑约束（业务含义、取值范围、格式、字段关系、必填/唯一），不定义存储方式、表结构、索引。

## 6.1 种子大纲文件（`fixtures/framework/framework.txt`）

1. **首行**：必填；`version=1`；后续若格式升版须改此值并登记。
2. **注释行**：可选；以 `#` 开头；不参与计数。
3. **记录行**：必填；51 行；每行 6 个 `key=value`，以单个 ASCII 空格分隔，顺序固定。
4. **`node`**：必填；`^fw-(io|py|ee)(-[0-9]{2}){0,2}$`；4–14 字符；全树唯一。
5. **`parent`**：必填；`none`（恰 3 行）或已存在的 `node`；不得等于自身。
6. **`title`**：必填；1–24 个 Unicode 字符；不含 ASCII 空格、`>`、`|`、`=`、控制字符；同父下归一唯一。
7. **`depth`**：必填；整数 `1..=3`；根=1；子=父+1。
8. **`order`**：必填；同级互异的非负整数，`10/20/30(/40)`。
9. **`path`**：必填；`node` 以 `>` 连接；`len==depth`；首元素为领域根、末元素为自身。
10. **文件级**：≤8 KiB；≤60 行；UTF-8 无 BOM、LF、末尾单换行。

## 6.2 期望摘要（`fixtures/framework/expected.txt`）

1. **`nodes`**：必填；`51`。
2. **`roots`**：必填；`3`。
3. **`per_domain`**：必填；形如 `io=17 py=17 ee=17`（每领域含根）。
4. **`max_depth`**：必填；`3`。
5. **`order_step`**：必填；`10`。
6. **`sha256`**：可选；`framework.txt` 的内容指纹（若填写必须与实测一致，见 `FS-Q-05`）。
7. **约束**：≤1 KiB；≤10 行；不含时间戳与作者；数值必须可由 `framework.txt` 复算。

## 6.3 说明文档（`fixtures/framework/README.md`）

1. **格式说明**：必填；字段顺序、`none` 约定、`>` 含义、注释规则。
2. **ID 规则**：必填；三段式与领域代号 `io/py/ee`。
3. **冻结声明**：必填；「只读、人工维护、扩容只追加」。
4. **对接口径**：必填；`tree_version=1`、`links=[]`、`edges=[]`、`depth` 根=1、投影字段映射。
5. **禁用词清单**：必填；与 `FS-E-18` 同构。
6. **约束**：≤3 KiB；≤40 行；`docs/` 之外不引用（不用相对链接指向 `docs/specs/**`，避免路径失效）。

---

# 7. 验收口径

> **本轮只判 `FS-A-01` 与 `FS-A-02` 的「口径自洽」**；其余为实现/评审阶段判据，不得写成「已验证」。所有命令只读、可原文复核。

## 7.1 验收清单

| # | 命令（草案，本机可执行形态） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| `FS-A-01` | `find fixtures/framework -type f \| sort; wc -l -c fixtures/framework/*` | 恰 3 文件；合计 ≤200 行、≤12,288 字节 | 文件清单 + 两列计数 |
| `FS-A-02` | `grep -c '^node=' fixtures/framework/framework.txt`；`grep -c 'parent=none'`；按领域分组 `grep -c '^node=fw-io'` 等 | `nodes=51 roots=3 io=17 py=17 ee=17` | 五行计数 |
| `FS-A-03` | 按 `parent` 分组统计子数（`awk` 或 `python3 -c` 内联） | 每二级 3 个三级（12×3=36）；每根 4 个二级 | `siblings=[4,4,4] / [3×12]` |
| `FS-A-04` | `grep -o '^node=[^ ]*' … \| sort \| uniq -d`；正则核对 | 重复 0；51/51 匹配 `^fw-(io\|py\|ee)(-[0-9]{2}){0,2}$` | `dup=0 regex_ok=51` |
| `FS-A-05` | 按 `(parent, title_lower)` 分组计数；按 `(parent, order)` 核对 | 同父标题唯一；`order` 集合 `{10,20,30}`/`{10,20,30,40}` | `dup_title=0 dup_order=0` |
| `FS-A-06` | 内联复算：上溯父链、比对 `path`/`depth`、深度集合 | `path_len_eq_depth=51`；`depth={1,2,3}`；`cycle=0 unreachable=0` | 三行计数 |
| `FS-A-07` | 投影对照：51 条记录 → `Node` 6 字段；`View{tree_version=1,links,edges}` | 51/51 字段相等；`links=0 edges=0 version=1` | 对照表 + 差异 0 |
| `FS-A-08` | `cargo test -p sc-tools tr_query_`（以投影视图为输入；若测试桩未接入则记「未验证」） | `full=51`；三领域 `subtree=17`；`path=3`；`truncated=false` | 用例名 + 计数 |
| `FS-A-09` | `cargo test -p sc-tools tr_plan_`（同上口径） | 5 步计划 `depth=4`、`max_depth_after=4`、树摘要前后一致 | 用例名 + 计数 |
| `FS-A-10` | `grep -cE '/Users/\|/home/\|https?://\|api_key\|apiKey\|createWorkBuddyCloud\|/\.cloud/llm/' fixtures/framework/*` | 命中 0 | `hits=0` |
| `FS-A-11` | `python3 -B scripts/check_repo_hygiene.py` | 退出 0；`passed=8 failed=0`；无未归层/后缀越界 | 门禁输出 |
| `FS-A-12` | `sha256sum fixtures/framework/*`；`file`；`grep -c $'\r'`；`grep -c $'\t'` | 指纹两次一致；`UTF-8 text`；CR/TAB 各 0；末尾换行存在 | 指纹行 + 4 项 |
| `FS-A-13` | `git status --short`；`git diff --stat crates/ Cargo.toml Cargo.lock scripts/` | 仅 3 个数据文件新增；其余空 | 两段输出 |
| `FS-A-14` | 内联全量校验（§5.4.1-1 顺序）：字段封闭、计数、标题长度、禁用符号、四要素 | 正样本 `passed`；3 组负样本各命中 ≥1 且含 `line/field/expected/actual` | `passed=1 rejected=3` |

## 7.2 测试/校验命名与命令口径

1. **命名**：本任务**只产数据**，不新增 Rust 用例；若后续在 `sc-tools`/`sc-core` 补用例，前缀用 **`fs_`**（如 `fs_framework_counts`、`fs_framework_projection`、`fs_framework_checksum`），且不得与 `tr_`/`tl_`/`tlk_`/`kpm_`/`idx_`/`si_`/`im_` 冲突（`FS-Q-13`）。
2. **本轮可执行命令**：`FS-A-01/02/04/05/06/10/12/13` 全部为**只读 shell + 内联 `python3 -c`**，不落脚本文件（受 `FS-E-05` 约束）。
3. **内联校验器口径**：单条 `python3 -c` 命令，只用标准库（`re`/`sys`/`pathlib`），输入 `fixtures/framework/framework.txt`，输出 `passed` 或逐条 `line=<n> field=<f> expected=<e> actual=<a>`；不得写临时文件。
4. **不得代跑**：报告须区分「命令原文」「退出码」「实测计数」；未执行写「未验证」。

## 7.3 通过定义

1. **实现阶段必过**：`FS-A-01…07`、`FS-A-10…14` 全通过，方可判 T-19 达成；`FS-A-08/09` 依赖 T-18 测试桩接入，未接入按「未验证」登记。
2. **本轮判据**：只判条款计数（附录 A = 44）与本规格结构自洽；不改 `docs/todo.md` 第 74 行状态。
3. **不得提前标完成**：任一项未通过或未验证，T-19 状态保持「未开始/进行中」。
4. **不得改上游**：不得为过验收改 `sc-core` 上限、改 T-18 夹具、改 `scripts/**` 或改 L6 白名单。
5. **计数真实性**：报告中每个数字必须能由命令原文复核；条款数由附录 A 行数复核（`grep -c '^| FS-E-'` = 44）。

## 7.4 异常场景

1. **工具缺失**
   a. 触发条件：`sha256sum` 在 macOS 上不存在（替代为 `shasum -a 256`）。
   b. 系统行为：记「本地等价调用」，注明替代命令，不写成「经 sha256sum 验证」。
   c. 用户感知：命令原文 + 替代说明。
2. **T-18 测试桩未接入**
   a. 触发条件：`tr_` 用例仍只读 `fixtures/tree/rt07`。
   b. 系统行为：`FS-A-08/09` 记「未验证」，不推测通过。
   c. 用户感知：明确区分「数据合法」与「工具已消费」。
3. **门禁因其他任务新文件报红**
   a. 触发条件：`check_repo_hygiene` 报出的条目不在 `fixtures/framework` 内。
   b. 系统行为：只登记，不修改他人文件、不关闭门禁。
   c. 用户感知：区分「本任务命中 0」与「全仓非绿」。

---

# 附录 A EARS 条款索引（唯一计数口径：44 条）

| 编号 | 类型 | 摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| FS-E-01 | 普遍 | 3 文件 / ≤200 行 / ≤12 KiB | §4.1 | A-01 |
| FS-E-02 | 异常 | 超预算如实登记判未通过 | §4.1 | A-01/A-13 |
| FS-E-03 | 普遍 | 内容确定性、无时间戳与绝对路径 | §4.2 | A-12 |
| FS-E-04 | 普遍 | 零外访/零模型/零持久化 | §4.2 | A-10 |
| FS-E-05 | 普遍 | 只产 `.txt/.md`，零代码 | §4.2 | A-13 |
| FS-E-06 | 普遍 | L6 白名单合规 | §4.3 | A-11 |
| FS-E-07 | 普遍 | 无绝对路径与云红线词 | §4.3 | A-10 |
| FS-E-08 | 状态 | UTF-8 无 BOM / LF / 末尾换行 | §4.3 | A-12 |
| FS-E-09 | 普遍 | 术语与上游统一 | §4.3 | A-14 |
| FS-E-10 | 普遍 | 恰好 3 个领域根 | §5.1 | A-02 |
| FS-E-11 | 普遍 | 每领域 4 个二级 | §5.1 | A-02 |
| FS-E-12 | 普遍 | 每二级 3 个三级、共 51 节点 | §5.1 | A-02/A-03 |
| FS-E-13 | 普遍 | 深度恰为 1–3 | §5.1 | A-06 |
| FS-E-14 | 异常 | 根数/层级异常整份拒绝 | §5.1 | A-02 |
| FS-E-15 | 普遍 | 标题 1–24 字符、无 ASCII 空格 | §5.1 | A-14 |
| FS-E-16 | 异常 | 标题非法拒绝并给行号 | §5.1 | A-14 |
| FS-E-17 | 普遍 | 三领域内容覆盖面 | §5.1 | A-02/A-10 |
| FS-E-18 | 普遍 | 禁用词清单 | §5.1 | A-10/A-11 |
| FS-E-19 | 异常 | 命中禁用词拒绝 | §5.1 | A-10 |
| FS-E-20 | 普遍 | 记录 6 字段封闭 | §5.2 | A-14 |
| FS-E-21 | 异常 | 字段缺失/多余/乱序拒绝 | §5.2 | A-14 |
| FS-E-22 | 普遍 | 三段式稳定 ID 规则 | §5.2 | A-04 |
| FS-E-23 | 普遍 | 全树 ID 唯一且只追加 | §5.2 | A-04 |
| FS-E-24 | 异常 | 重复 ID 拒绝 | §5.2 | A-04 |
| FS-E-25 | 普遍 | 父引用合法 | §5.2 | A-06 |
| FS-E-26 | 异常 | 父缺失/自引用/根带父拒绝 | §5.2 | A-06 |
| FS-E-27 | 普遍 | path 与父链一致 | §5.2 | A-06 |
| FS-E-28 | 异常 | path 不一致拒绝 | §5.2 | A-06 |
| FS-E-29 | 普遍 | 全树无环且可达根 | §5.2 | A-06 |
| FS-E-30 | 普遍 | 同级归一标题唯一 | §5.2 | A-05 |
| FS-E-31 | 异常 | 同级重名拒绝 | §5.2 | A-05 |
| FS-E-32 | 普遍 | order 步进 10 且互异 | §5.2 | A-05 |
| FS-E-33 | 状态 | 同级按 (order, node) 稳定枚举 | §5.2 | A-05 |
| FS-E-34 | 普遍 | 6 字段 1:1 投影到 `Node` | §5.3 | A-07 |
| FS-E-35 | 事件 | 投影为 `View`：version=1、links/edges 空 | §5.3 | A-07 |
| FS-E-36 | 普遍 | 51 节点全量投影、depth 根=1 | §5.3 | A-07 |
| FS-E-37 | 事件 | 可被 `tree_query` 三模式消费 | §5.3 | A-08 |
| FS-E-38 | 普遍 | 可作 `tree_plan_attach` 输入（depth=4） | §5.3 | A-09 |
| FS-E-39 | 普遍 | 不触碰 T-18 与依赖 | §5.3 | A-13 |
| FS-E-40 | 异常 | 投影失败即构建期拒绝 | §5.3 | A-07 |
| FS-E-41 | 普遍 | 一次性全量校验、固定顺序 | §5.4 | A-14 |
| FS-E-42 | 异常 | 整份拒绝、无部分产物 | §5.4 | A-14 |
| FS-E-43 | 普遍 | 违规四要素可定位、actual ≤16 | §5.4 | A-14 |
| FS-E-44 | 普遍 | 校验只读、不写仓库 | §5.4 | A-13 |

**类型分布（合计 44）**：普遍型（The）**30**：01,03,04,05,06,07,09,10,11,12,13,15,17,18,20,22,23,25,27,29,30,32,34,36,38,39,41,43,44 =29 + 36？校验：01,03,04,05,06,07,09（7）、10,11,12,13,15,17,18（7→14）、20,22,23,25,27,29,30,32（8→22）、34,36,38,39（4→26）、41,43,44（3→29）→ **29**；异常型（If）**11**：02,14,16,19,21,24,26,28,31,40,42；状态型（While）**2**：08,33；事件型（When）**2**：35,37。校验：29+11+2+2 = 44 ✓。

---

# 附录 B 问题台账（FS-Q-01…14，待裁决）

> 本轮未获裁决；正文按「推荐」起草。进入落数据前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **FS-Q-01** | 节点总数取 50 还是 51？ | A 51（3 领域 × 17 = 3 根 + 12 二级 + 36 三级，结构自洽）；B 50（T-18 spec §7.2 的近似值，需某领域少 1 个三级，破坏「每二级 3 个」）；C 其他（须重算全部计数） | **A** |
| **FS-Q-02** | 文件格式用行式 `key=value` 还是 `\|` 分隔或 JSON？ | A `key=value` 单空格分隔（与现存 `fixtures/tree/rt07/tree.txt` 同构、无依赖、`grep`/`awk` 可核）；B `\|` 分隔（与 T-18 design §2.7.1 声明的读取器一致，但与现存文件不一致）；C JSON（L6 允许，但 Rust 侧无 `serde_json`，须新增依赖，违反 `FS-E-39`） | **A** |
| **FS-Q-03** | 根节点 `depth` 取 1 还是 0？ | A 1（与 `sc-core` §6.2-5 和 T-18 `Node.depth` 一致）；B 0（沿用 rt07 夹具，但 `path.len()==depth` 立刻失效）；C 双写（数据歧义） | **A** |
| **FS-Q-04** | 标题长度上限取 24 还是 200？ | A 24（本任务自设的阅读口径，硬上限仍 200）；B 200（只贴 `sc-core`，易写出长句，不利 UI）；C 无上限（不可校验） | **A** |
| **FS-Q-05** | `expected.txt` 是否写 `sha256`？ | A 写（内容指纹可防静默改动，但每次改标题都要重算）；B 不写（只写计数，由 `FS-A-12` 现场取证）；C 写但标「可选」 | **C** |
| **FS-Q-06** | 是否产 `README.md`（第 3 个文件）？ | A 产（格式/ID/冻结/对接口径需要单一说明点）；B 不产（说明只留在本 spec，消费方需读 `docs/`）；C 合并进 `expected.txt`（`#` 注释，混杂） | **A** |
| **FS-Q-07** | 考研英语是否需要「完形填空/新题型」？ | A 不需要（当前 4 二级覆盖词汇/长难句/阅读/写作，与三级目录粒度匹配）；B 需要（改为 5 二级，节点数变 3+13+39=55，需重算）；C 作为三级挂到「阅读理解」下（会挤掉现有 3 个三级） | **A** |
| **FS-Q-08** | Python 是否加「标准库/工程实践」？ | A 不加（4 二级为语言能力递进，工程实践属应用层）；B 加（二级变 5，总数变 55）；C 并入「函数与模块」的三级（挤占） | **A** |
| **FS-Q-09** | 互联网运营是否加「私域/社群」？ | A 不加（「用户增长」的「留存召回」已含社群召回语义）；B 加到「用户增长」三级（替换「增长模型」）；C 新增二级（总数变 55） | **A** |
| **FS-Q-10** | 是否提供 1–2 条 `kp` 挂接示例？ | A 不提供（`links=[]`，`FS-E-35`；示例会引入 `kp_id` 与字段越界）；B 提供注释示例（仍不满足字段封闭）；C 另建 `sample_attach.txt`（超出 3 文件预算） | **A** |
| **FS-Q-11** | 是否需要与 `framework` 云表字段对齐？ | A 不在此任务（`framework` 表字段未定义，落库归 T-08；本任务只产 `node` 记录）；B 现在就加 `framework_id`/`version` 列（`sc-core` 无该类型，属设计）；C 预留列名（空值噪声） | **A** |
| **FS-Q-12** | 是否替换/补齐 `fixtures/tree/rt07`？ | A 不替换（T-18 夹具归 T-18；本任务另建 `fixtures/framework`，并在 `README.md` 声明二者关系）；B 用 51 节点覆盖 rt07（改他人夹具，违反隔离声明）；C 复制到 rt07（重复真相） | **A** |
| **FS-Q-13** | 校验落成脚本还是只用一次性命令？ | A 只用一次性只读命令（本任务禁止改 `scripts/**`、禁止新增 `.py`）；B 在 `scripts/tests/` 加 unittest（需另开任务并改 `scripts/**`，越界）；C 在 Rust 侧加 `fs_` 用例（需改 `crates/**`，越界） | **A** |
| **FS-Q-14** | 是否为第 4–30 领域预留槽位？ | A 预留 ID 段（`fw-<domain>` 的 `<domain>` 采用 2 字母代号，新增领域只需分配新代号，不改既有 ID）；B 现在就写 4 个空根（虚假内容、计数失真）；C 用数字领域码（可读性差） | **A** |

---

# 附录 C 冲突与缺口清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **FS-G-01** | RT-07 规模 | T-18 spec §7.2「50 节点 / 5 步 / 55 节点」↔ 实测 `fixtures/tree/rt07/tree.txt` 仅 2 节点、`attach.txt` 仅 2 步 | `wc -l fixtures/tree/rt07/*` = 3/3/3；`expected.txt` 为 `ids_intersection=2` | T-19 取 51 节点自洽口径；T-18 的 50/55 视为起草值 | FS-Q-01；T-18 实现阶段重算断言 |
| **FS-G-02** | `depth` 基线 | `sc-core` §6.2-5「根=1，`path.len()==depth`」↔ rt07 `tree.txt` 根 `depth=0` | `sc-core/src/tree.rs` 语义；rt07 第 2 行 | 以 `sc-core` 为准（根=1）；rt07 偏差登记不改 | FS-Q-03；T-18 修夹具 |
| **FS-G-03** | 夹具分隔符 | 现存 rt07 用空格 `key=value` ↔ T-18 design §2.7.1 声明读取器为 `\|` 分隔 | `tree.txt` 实际文本；`design.md:637` | T-19 沿用现存 `key=value`（实际文件优先）；读取器差异登记 | FS-Q-02；T-18 统一 |
| **FS-G-04** | 夹具目录归属 | L6 `owner_task="T-09"` ↔ `fixtures/framework` 属 T-19 | `contracts.py:1106` | 只登记；不改 `owner_task`（改脚本越界） | 后续门禁维护任务 |
| **FS-G-05** | `framework` 实体 | `sc-store` 有 `TableId::Framework` ↔ `sc-core` 无 `Framework` 类型与 ID 规则 | `crates/sc-store/src/registry.rs:54`；`crates/sc-core/src` 无命中 | 本任务只出文件数据，不造实体类型 | FS-Q-11；T-08 |
| **FS-G-06** | `framework` 字段 | `architecture` §4.3 有 `framework ||--o{ node` ↔ 无字段级定义 | `architecture.md:169` | 不臆造 `framework_id`/版次；只给 `node` 记录 | T-08 定义表 |
| **FS-G-07** | 扩容路线 | `todo.md:125` T-42「3 → 30 个领域」↔ 当前仅 3 领域、格式未定 | `docs/todo.md:125` | 采用可扩展 ID 段与「只追加」冻结规则 | FS-Q-14 |
| **FS-G-08** | RT-07 未自动化 | T-18 report `D-18-01` 自认「50/50 ID 与 5 path 未自动化」↔ T-18 记 95% | `tree/report.md:11,35` | T-19 提供 51 节点后，T-18 需新写解析脚本才能消费 | T-18 收口前处理 |
| **FS-G-09** | 校验载体 | 用户要求「不写代码、不联网」↔ 校验通常需脚本 | 本任务隔离声明 2/3 | 只用一次性只读命令与既有门禁；不落脚本 | FS-Q-13 |
| **FS-G-10** | 内容权威性 | 目标用户要「大纲贴合考试科目」↔ 无上游考试大纲依据、禁止摘录真题 | `project-overview.md:50` | 只写题型/能力级标题，不写考点细节与真题 | 内容评审人工把关 |
| **FS-G-11** | 允许后缀 | L6 允许 `.json/.txt/.md`，不允许 `.yaml/.yml/.csv` | `contracts.py:1104` | 选 `.txt` + `.md`；不用 CSV/YAML | FS-Q-02 |
| **FS-G-12** | 内容红线扫描 | `fixtures/` 在 `check_abs_path`/`check_cloud_keyword` 扫描范围内 ↔ 大纲标题可能出现 `api` 等词 | `check_repo_hygiene.py:105-118`；`CLOUD_KEYWORDS` | 标题禁用词清单含红线词；验收 `FS-A-10` 归零 | 内容编写时自查 |

---

# 附录 D 不在本任务范围

任何代码与 `Cargo.*`/`scripts/**` 变更；大纲匹配算法与自动挂载；`kp` 抽取/匹配/合并（T-15/T-17）、挂接执行（T-18）、前置缺口（F6/RT-08）；`framework` 表结构与落库（T-08）；工具注册与模型调用（T-20）；树视图 UI（T-26）；第 4–30 个领域扩充（T-42）；`design.md`/`tasks.md`。