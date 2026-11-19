# 需求规格 · sc-core 领域核心首个业务切片（T-07）

> 版本：v1.1 ｜ 2026-11-18 ｜ 状态：待用户确认 ｜ EARS 条款：**54 条**（`SC-E-01…SC-E-54`，连续编号；类型分布见附录 A）
> 特性锚点：**F3**（知识点原子化）、**F5**（知识树自动搭建与维护）；对应 `docs/todo.md` §2.1 的 T-07
> 关联：`docs/project-overview.md` §5/§8/§9/§10 · `docs/architecture.md` §2（A7）/ADR-03 · `docs/development.md` §1 §2 §4.2 §4.3 §4.5 §6
> 上游规格：`docs/specs/workspace_skeleton/spec.md` v1.2（44 条 EARS 基线 + N1/N2）
> **隔离声明（硬约束）**：
> 1. 本规格使用**独立编号空间**——EARS 条款 `SC-E-01…SC-E-50`、验收项 `SC-A1…SC-A14`、待确认项 `Q-1…Q-11`、跨规格约束 `C-1…C-5`，**不复用也不改写** T-06 的 `A1–A12`、44 条基线、N1/N2 与 `S-01…S-10` 台账。
> 2. 本规格**不得改动** `docs/specs/workspace_skeleton/` 与 `.codeartsdoer/specs/workspace_skeleton/` 下任何文件。落盘前基线（sha256）：`spec.md=49815440…a7aea4d8`、`design.md=bbc4cedc…ec2e570`、`tasks.md=db014f42…cc8bda6`，两侧副本逐字节一致；落盘后须复核不变。
> 3. 本规格**只描述"做什么"**，不创建、不修改任何工程源码；实现归后续编码阶段。
> 起始状态（2026-11-18 实测）：`crates/sc-core/src/lib.rs` 仅 3 行 `//!` 职责注释；`sc-core` 的 `Cargo.toml` 无 `[dependencies]`；`Cargo.lock` 仅 9 个 workspace 成员、**零第三方包**；本机 `rustc 1.99.1`、`cargo 1.99.1`、`python3 3.15.2` 可用；`rust-toolchain.toml` 锁定的 1.85.0 **未安装**（G-05）；`just` / `cargo-nextest` / `cargo-deny` 仍未安装。
> 范围：只覆盖"实体 + ID + 错误 + 纯函数校验"的最小切片；**不含**树挂载算法、去重合并、FSRS、持久化、Agent 工具。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责知识点与知识树的实体、实体 ID 与领域错误建模，并提供零 IO 的领域约束校验，为上层 crate 提供唯一可信的领域类型来源。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 实体构造入参 | `sc-parser` / `sc-tools` / `sc-agent` / `sc-cli` | 知识点规范名、定义、类型、难度、别名、标签、来源引用 |
| I-2 | 树结构入参 | `sc-tools` / `sc-agent` / `sc-store` | 节点 ID、父节点 ID、标题、排序键、根节点集合 |
| I-3 | ID 生成输入 | 同进程调用方 | 48 位毫秒时间戳、80 位随机值、生成器上一状态 |
| I-4 | ID 文本 | 云表回读 / UI 输入 / 测试向量 | 26 字符 ULID 文本（大小写混合或大写） |
| I-5 | 外部错误值 | 边界适配层（后续 crate） | 需要转换为领域错误的第三方错误 |

> 本组件**没有**用户操作、定时任务、消息订阅类输入——它不感知运行环境。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 领域实体值 | 上层 crate | `Kp` / `KnowledgeNode` / `KnowledgeTree` / `Source` / `Tag` 的校验通过值 |
| O-2 | 实体 ID 值 | 上层 crate | `KpId` / `NodeId` / `SourceId` 的 ULID 表示与比较结果 |
| O-3 | 领域错误值 | 上层 crate / UI 错误映射 | 单一 `DomainError` 枚举，含稳定错误码与定位信息 |
| O-4 | 校验结论 | 上层 crate / 验收 | 通过，或按确定顺序返回的领域错误集合 |
| O-5 | ID 文本 | 云表 / 日志 / 导出 | 26 字符大写 Crockford Base32 文本 |

## 1.4 职责边界

**本组件不做以下事项：**

1. **不做任何 IO**：不读写文件、不访问网络、不连接数据库、不调用系统进程、不读写环境变量。
2. **不做持久化映射**：不定义云表表名、列类型、索引、迁移；`sc-store` 负责 A9 存储访问。
3. **不做业务算法**：不做知识点抽取（F3 的模型调用）、去重合并三分类（F4）、挂载位置计算与增量重映射（F5）、缺口扫描（F6）、FSRS 排程（F7）。
4. **不做树操作副作用**：本切片只提供结构不变量校验与环检测判定，不提供"移动节点""删除子树""撤销快照"的可执行变更语义（见 Q-8）。
5. **不做序列化框架绑定**：只承诺字符串表示契约（生成、解析、比较），不承诺 JSON/数据库编码；`serde` 引入须先确认（Q-3）。
6. **不做时钟与随机源**：不读取系统时钟、不采集系统熵；时间与随机值由调用方注入（见 SC-E-47、SC-E-50）。
7. **不做界面展示**：错误文案的本地化、图标、颜色由 UI 层决定；本组件只给稳定错误码与结构化字段。
8. **不新增 crate、不改 workspace 成员**：仍为 9 个成员，`sc-core` 仍为出度 0 的叶子。

> 边界判定口径：凡是"需要触碰 crate 之外的世界（时间、文件、网络、数据库、模型）"的行为，一律不属于本切片。

---

# 2. 领域术语

**知识点（Knowledge Point，Kp）**
: 可独立存在的最小知识单元，具有规范名、定义、类型、难度，并可关联至少一条可回溯来源。

**规范名（canonical_name）**
: 知识点在去重与展示时使用的唯一名称字段；去除首尾空白后不得为空，长度按 Unicode 字符计数。

**别名（alias）**
: 与规范名指向同一知识点的其他写法；必须经过规范化且不得与规范名重复。

**知识树节点（Node）**
: 知识大纲中的一个位置，通过父节点关系形成层次结构，并承载知识点挂载关系。
: 备注：本切片只建模节点自身与父子结构，不建模挂载关系。

**知识树（KnowledgeTree）**
: 由一组节点与一个或多个根节点组成的结构整体；必须无重复 ID、无环、父子可达。

**根节点（root）**
: 父节点为空的节点；本切片允许一个知识树存在多个根节点（见 Q-4）。

**路径（path）**
: 从根节点到当前节点（含当前节点）的节点 ID 有序序列；根节点的路径长度为 1。

**排序键（order_key）**
: 同一父节点下用于稳定排序的显式整数键；相同时以节点 ID 升序作为次级排序依据。

**来源（Source）**
: 知识内容的原始出处，记录入口平台、可选链接、标题、作者、采集时间与内容指纹。

**溯源引用（quote）**
: 知识点在来源原文中的定位片段；必须非空且有长度上限，用于满足"每条知识点可回溯"的硬约束。

**标签（Tag）**
: 知识点的横向分类标记；以规范化后的名称作为业务键，本切片不引入独立标签 ID（见 Q-6）。

**ULID**
: 128 位标识符，由 48 位毫秒时间戳与 80 位随机值组成，以 26 字符 Crockford Base32 文本表示；字典序即时间序。

**Crockford Base32**
: ULID 使用的 32 字符编码表 `0123456789ABCDEFGHJKMNPQRSTVWXYZ`，不包含 `I`、`L`、`O`、`U`。

**Nil ULID**
: 128 位全零的 ULID，文本表示为 26 个 `0`；本切片禁止将其作为实体 ID（见 SC-E-36）。

**领域错误（DomainError）**
: 本组件对外暴露的唯一错误枚举，覆盖字段校验、ID 非法、父节点缺失、环检测等失败；每个变体有稳定错误码。

**纯函数（Pure Function）**
: 仅依赖入参、不读取或修改外部状态、相同输入必得相同输出的函数；本切片要求全部领域校验与树操作函数满足该性质。

**注入（Injection）**
: 由调用方把时间、随机值、外部错误等"环境相关值"作为参数传入，使本组件保持确定性。

**领域核心（A7）**
: `architecture.md` §2 定义的组件，对应 `sc-core` crate；职责为实体、树操作、FSRS、错误类型、ID 规则，明确不做任何 IO。

**验收证据**
: 可复现命令 + 真实退出码 + 真实计数；不接受"看起来正确""基本满足"等口头结论。

**待确认项（Q-n）**
: 本规格中必须由用户裁决后才能进入实现的取舍点；未裁决前按"默认口径"编写，但不得静默视为已确认。

---

# 3. 角色与边界

## 3.1 核心角色

- **开发者**：在 `crates/sc-core` 内实现本规格，按 SC-A 清单自检，不越界实现 F3/F4/F5 的算法。
- **AI 协作者**：先读本规格再改代码；触碰依赖、第三方 crate、公开 API 形态前先给方案等确认。
- **评审者**：核对是否引入 IO、第三方 crate、`sc-*` 依赖，是否把 F3/F5 的算法塞进本切片，是否改动 T-06 基线文件。

## 3.2 外部系统

- **下游业务 crate（`sc-parser` / `sc-index` / `sc-gateway` / `sc-store` / `sc-tools` / `sc-agent` / `sc-ingest` / `sc-cli`）**：单向依赖 `sc-core`，消费实体类型、ID 类型与 `DomainError`；`sc-core` 不反向依赖任何一个。
- **Rust 工具链（rustup / cargo / rustfmt / clippy）**：编译、格式化、静态检查与执行单元测试；版本由 `rust-toolchain.toml` 锁定 1.85.0。
- **Python 3 校验器（`scripts/*.py`）**：依赖方向与仓库分层校验的既有实现，用于 T-07 的跨规格证据（只调用，不修改）。
- **GitHub Actions**：执行 CI 门禁；本轮不假设已取得 CI 结果（用户已提交，但本地不可读取）。

> `sc-core` **没有上游系统**：它不接收任何运行时外部调用，只接收进程内函数入参。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor 开发者 as Dev
actor "AI 协作者" as AI
actor 评审者 as Rev

rectangle "sc-core（A7 领域核心）" as Core {
}

node "sc-parser\nsc-index\nsc-gateway" as Lower
node "sc-store\nsc-tools\nsc-agent\nsc-ingest\nsc-cli" as Upper
node "Rust 工具链\nrustc / cargo / clippy" as Toolchain
node "Python 3 校验器\nverify_deps / check_repo_hygiene" as Scripts
node "GitHub Actions" as CI

Dev --> Core : 实现 / 自检
AI --> Core : 实现 / 自检
Lower --> Core : 消费实体、ID、DomainError
Upper --> Core : 消费实体、ID、DomainError
Core --> Toolchain : 编译 / 测试（仅构建期）
Toolchain --> Core : 编译结论
Scripts --> Core : 只读扫描依赖与分层
CI --> Toolchain : 调用门禁
Rev --> Core : 边界复核
@enduml
```

图中只画 crate 与外部的交互，不画 `sc-core` 内部模块；不出现数据库、缓存、消息队列。

---

# 4. DFX 约束

> 本章 6 条均为 EARS 条款（SC-E-01…SC-E-06），验收落点见 §5.6。

## 4.1 性能

1. **单实体校验时延（SC-E-01）**：The sc-core shall 在 release 构建、8 核 / 16 GB 参考机上，单次知识点校验的 p95 时延不超过 1 毫秒，单次 10,000 节点知识树结构校验不超过 50 毫秒。
   a. 验收条件：`SC-A12` → 以固定语料重复 1000 次取 p95；超限即判该项不通过并记录实测值。
2. **超限判定（SC-E-02）**：If 任一时延指标超过 SC-E-01 的上限，then 验收报告 shall 记录实测数值、样本量与构建 profile，并将该项判为"未通过"，不得写"基本满足"。
   a. 验收条件：`SC-A12` → 报告中存在 `p95_ms=<实测>` 与 `budget_ms=1/50` 两列；缺失即判失败。

## 4.2 可靠性

3. **确定性（SC-E-03）**：While 输入相同且未注入新的时间或随机值，the sc-core shall 对同一输入产生逐字节相同的错误序列与相同顺序。
   a. 验收条件：`SC-A10` → 同一输入重复 100 次，输出序列的 sha256 必须为单一值。
4. **错误不丢失（SC-E-04）**：The sc-core shall 在一次校验中发现的所有违规项全部返回，不得"发现第一个错误就提前返回"而遗漏后续字段。
   a. 验收条件：`SC-A9` → 构造同时含 3 个违规的实体，返回错误数必须为 3。

## 4.3 安全性

5. **原文最小暴露（SC-E-05）**：The sc-core shall 在错误消息与 `Display` 输出中，把用户原始输入截断到不超过 32 个 Unicode 字符并追加 `…`，不得输出完整正文、完整 URL 或完整定义。
   a. 验收条件：`SC-A9` → 输入 500 字符的非法值，错误消息中该值片段长度 ≤ 33 字符。
6. **无凭据面（SC-E-06）**：The sc-core shall 不包含任何 API Key、Token、云服务 endpoint、账号字段与网络地址字面量。
   a. 验收条件：`SC-A6` → 禁用词与 URL 字面量扫描命中数为 0。

## 4.4 可维护性

7. **公共 API 文档（SC-E-07）**：The sc-core shall 为每个公共类型、公共常量和公共校验入口提供 `///` 文档注释，并显式写明"纯函数 / 无副作用 / 是否可能返回多个错误"。
   a. 验收条件：`SC-A7` → `cargo clippy -p sc-core --all-targets -- -D warnings` 通过，且 `#![deny(missing_docs)]` 生效后无告警。
8. **稳定错误码（SC-E-08）**：The sc-core shall 为 `DomainError` 的每个变体提供形如 `domain.<snake_case>` 的稳定 `code()`，同一变体在后续版本中不得重命名。
   a. 验收条件：`SC-A9` → 对每个变体断言 `code()` 前缀为 `domain.`，且变体集合与规格 §5.4 清单一一对应。

## 4.5 兼容性

9. **工具链一致（SC-E-09）**：The sc-core shall 保持 `edition = "2024"`、MSRV 1.85，且不启用任何 nightly-only feature 或 `#![feature(...)]`。
   a. 验收条件：`SC-A7` → `cargo clippy` 在锁定的 1.85.0 下通过（本机 1.85.0 未安装，实测以 1.99.1 验证；CI 以 1.85.0 验证）；`grep -rn "#!\[feature" crates/sc-core/src` 命中 0。
10. **分层合规（SC-E-10）**：The sc-core shall 只新增 `crates/sc-core/src/**/*.rs` 源文件，不新增 `.py/.js/.ts/.css/.sh` 等 L1 层外文件。
    a. 验收条件：`SC-A6` → 新增文件清单中非 `.rs` 数量为 0。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。每条规则后的 `SC-Ax` 为验收落点。

## 5.1 知识点建模

### 5.1.1 业务规则

1. **规范名非空（SC-E-11）**：If 规范名为空字符串或仅含空白字符，then the sc-core shall 返回 `DomainError::EmptyField { field: "kp.canonical_name" }`。
   a. 验收条件：`SC-A9-1` → 输入 `""`、`"   "`、`"\t\n"` 三种取值，均返回同一变体与字段名。
2. **规范名长度上限（SC-E-12）**：If 规范名去除首尾空白后的 Unicode 字符数大于 200，then the sc-core shall 返回 `DomainError::FieldTooLong { field: "kp.canonical_name", max: 200, actual }`。
   a. 验收条件：`SC-A9-2` → 输入 200 字符通过、201 字符失败；`actual` 必须等于真实计数。
3. **定义必填（SC-E-13）**：The sc-core shall 要求知识点定义去除首尾空白后非空，空定义返回 `DomainError::EmptyField { field: "kp.definition" }`。
   a. 验收条件：`SC-A9-1` → 空定义与空白定义均失败；非空定义通过。
4. **类型枚举封闭（SC-E-14）**：If 知识点类型不在 `{Concept, Method, Case, Tool}` 四个取值内，then the sc-core shall 返回 `DomainError::InvalidEnumValue { field: "kp.kp_type" }`，且不得把未知值静默降级为 `Concept`。
   a. 验收条件：`SC-A9-3` → 4 个合法值全部通过；`""`、`"概念"`（非枚举）、`"Other"` 全部失败。
5. **难度范围（SC-E-15）**：If 难度不在闭区间 `1..=5` 内，then the sc-core shall 返回 `DomainError::InvalidEnumValue { field: "kp.difficulty" }`。
   a. 验收条件：`SC-A9-3` → `1`、`5` 通过；`0`、`6`、`-1` 失败。
6. **别名规范化（SC-E-16）**：When 接收别名列表，the sc-core shall 依次执行"去除首尾空白 → 丢弃空值 → 大小写折叠 → 去重 → 按 Unicode 码点升序排序"，并保证结果中不含与规范名（同样归一后）相同的别名；若出现则返回 `DomainError::AliasEqualsCanonical { alias }`。
   a. 验收条件：`SC-A9-4` → 输入 `[" 增长 ", "GROWTH", "growth", ""]`，输出恰为 `["growth", "增长"]`（按码点排序）；把规范名本身放入别名列表时返回指定变体。
7. **标签规范化（SC-E-17）**：When 接收标签列表，the sc-core shall 执行"去除首尾空白 → 内部连续空白折叠为单个空格 → 大小写折叠 → 去重 → 按码点升序排序"，并把空标签视为 `DomainError::EmptyField { field: "kp.tags[]" }`。
   a. 验收条件：`SC-A9-4` → 输入 `[" AI ", "ai", "  ", "Machine  Learning"]`，空标签触发错误；无空标签时输出 `["ai", "machine learning"]`。
8. **来源下限（SC-E-18）**：The sc-core shall 要求每个知识点至少关联 1 条来源，来源数为 0 时返回 `DomainError::EmptyCollection { field: "kp.sources" }`。
   a. 验收条件：`SC-A9-5` → 空来源列表失败；1 条来源通过。
9. **引用片段长度（SC-E-19）**：If 溯源引用去除首尾空白后的长度为 0 或大于 2,000 个 Unicode 字符，then the sc-core shall 返回 `DomainError::FieldLengthOutOfRange { field: "kp.sources[].quote", min: 1, max: 2000, actual }`。
   a. 验收条件：`SC-A9-5` → 长度 1 与 2000 通过；长度 0 与 2001 失败；`actual` 等于真实计数。
10. **来源引用唯一（SC-E-20）**：If 同一知识点内出现重复的 `SourceId`，then the sc-core shall 返回 `DomainError::DuplicateReference { field: "kp.sources", id }`，不得静默去重。
    a. 验收条件：`SC-A9-5` → 两个相同 `SourceId` 的引用返回该变体，且错误中 `id` 等于重复值；两条不同来源通过。

### 5.1.2 交互流程

```plantuml
@startuml
actor "上层 crate" as Caller
participant "sc-core\n知识点校验" as Core

Caller -> Core : 提交知识点字段（规范名/定义/类型/难度/别名/标签/来源）
Core -> Core : 逐字段校验并收集全部错误
Core --> Caller : 通过：知识点值
Core --> Caller : 失败：按固定顺序排列的 DomainError 集合
@enduml
```

图中不出现内部模块、不出现数据库或缓存；"按固定顺序"由 §4.2 与 SC-E-42 约束。

### 5.1.3 异常场景

1. **规范名为纯空白（SC-E-11）**
   a. 触发条件：`canonical_name` 为空格、制表符或换行组合。
   b. 系统行为：不进入后续字段校验的短路；继续收集其他字段错误（SC-E-04）。
   c. 用户感知：`domain.empty_field` + `field="kp.canonical_name"`。
2. **类型值伪装成合法（SC-E-14）**
   a. 触发条件：传入中文"概念"或大小写变体 `concept`。
   b. 系统行为：判定为非法枚举值，不做同义词映射。
   c. 用户感知：`domain.invalid_enum_value` + 允许值清单。
3. **来源充足但引用为空（SC-E-19）**
   a. 触发条件：来源存在，但 `quote` 为空串。
   b. 系统行为：判定来源不可回溯，返回长度越界错误。
   c. 用户感知：指向 `kp.sources[i].quote` 的定位信息。

## 5.2 知识树节点建模

### 5.2.1 业务规则

1. **标题非空（SC-E-21）**：The sc-core shall 要求节点标题去除首尾空白后非空，否则返回 `DomainError::EmptyField { field: "node.title" }`。
   a. 验收条件：`SC-A9-6` → `""` 与 `"  "` 失败；`"增长"` 通过。
2. **根节点父为空（SC-E-22）**：The sc-core shall 要求根节点的父节点为 `None`；根节点携带父 ID 时返回 `DomainError::RootHasParent { node_id }`。
   a. 验收条件：`SC-A9-6` → 根节点带父 ID 失败；根节点父为空通过。
3. **父节点存在（SC-E-23）**：If 非根节点的父节点 ID 不在同一知识树中，then the sc-core shall 返回 `DomainError::ParentMissing { node_id, parent_id }`。
   a. 验收条件：`SC-A9-7` → 构造 3 节点、其中 1 个父 ID 不存在，返回恰 1 条该变体，且两个 ID 均出现在错误中。
4. **禁止自引用（SC-E-24）**：If 节点的父节点 ID 等于自身 ID，then the sc-core shall 返回 `DomainError::SelfParent { node_id }`，且本次校验不得产生任何"部分通过"结果。
   a. 验收条件：`SC-A9-8` → 单节点自引用返回该变体；校验返回值为 `Err`，不得同时返回 `Ok`。
5. **环检测（SC-E-25）**：If 挂载或结构校验使节点成为自身祖先（含 2 节点互指与多节点间接环），then the sc-core shall 返回 `DomainError::CycleDetected { node_id, ancestor_id, path }`，`path` 为从 `node_id` 出发回到自身的 ID 序列。
   a. 验收条件：`SC-A9-8` → 自环、A↔B 互指、A→B→C→A 三种图均被检出；`path` 首尾元素相同。
6. **兄弟标题唯一（SC-E-26）**：If 同一父节点下存在两个标题在"去除首尾空白 + 大小写折叠"后相同的子节点，then the sc-core shall 返回 `DomainError::DuplicateSiblingTitle { parent_id, title }`。
   a. 验收条件：`SC-A9-7` → 同父下 `"Python"` 与 `" python "` 返回该变体；不同父下同名通过。
7. **路径一致（SC-E-27）**：The sc-core shall 要求节点 `path` 等于"从根到该节点（含自身）"的 ID 序列，且与逐级父链完全一致；长度必须等于深度。
   a. 验收条件：`SC-A9-7` → 人为篡改 `path` 中间一项或长度，返回 `DomainError::PathMismatch { node_id }`。
8. **深度上限（SC-E-28）**：If 节点深度大于 32，then the sc-core shall 返回 `DomainError::DepthExceeded { node_id, depth, max: 32 }`。
   a. 验收条件：`SC-A9-6` → 深度 32 通过；深度 33 失败（上限值待确认，见 Q-5）。
9. **子节点稳定顺序（SC-E-29）**：When 同一父节点下有多个子节点，the sc-core shall 按 `order_key` 升序返回；`order_key` 相同时按 `NodeId` 的 ULID 字节序升序返回。
   a. 验收条件：`SC-A10` → 同一输入重复 100 次，子节点顺序序列 sha256 单一；相同 `order_key` 的两个节点顺序确定。
10. **重复节点 ID（SC-E-30）**：If 构建知识树时出现重复 `NodeId`，then the sc-core shall 返回 `DomainError::DuplicateId { entity: "node", id, occurrences }`，`occurrences` 为实际出现次数。
    a. 验收条件：`SC-A9-7` → 同一 ID 出现 2 次返回该变体且 `occurrences=2`；唯一 ID 通过。

### 5.2.2 交互流程

```plantuml
@startuml
actor "调用方" as Caller
participant "sc-core\n知识树校验" as Core

Caller -> Core : 提交节点集合 + 根节点集合
Core -> Core : 检测重复 ID
Core -> Core : 校验父节点存在性与自引用
Core -> Core : 沿父链做环检测与路径一致性校验
Core -> Core : 校验同级标题唯一与深度上限
Core --> Caller : 通过：知识树值
Core --> Caller : 失败：DomainError 集合（按实体与字段稳定排序）
@enduml
```

### 5.2.3 异常场景

1. **父节点缺失且同时存在环（SC-E-23 / SC-E-25）**
   a. 触发条件：一个节点父 ID 不存在，另一个子图存在环。
   b. 系统行为：两类错误都返回，不因父缺失而跳过环检测。
   c. 用户感知：错误集合中含 `domain.parent_missing` 与 `domain.cycle_detected`。
2. **自引用被当成根节点（SC-E-24）**
   a. 触发条件：调用方把 `parent_id = 自身` 的节点同时放进根集合。
   b. 系统行为：先判定"根节点父为空"失败，再判定自引用失败；两条均保留。
   c. 用户感知：`domain.root_has_parent` + `domain.self_parent`。
3. **超深树（SC-E-28）**
   a. 触发条件：连续 33 层单链。
   b. 系统行为：返回第 33 层节点的深度越界错误，不栈溢出、不递归到崩溃。
   c. 用户感知：`domain.depth_exceeded` + `depth=33`。

## 5.3 实体 ID 规则（ULID）

### 5.3.1 业务规则

1. **生成契约（SC-E-31）**：When 给定 48 位毫秒时间戳与 80 位随机值，the sc-core shall 生成 26 字符大写 Crockford Base32 ULID，且对该文本重新解析后得到的 128 位值必须与输入逐位相等。
   a. 验收条件：`SC-A11` → 32 组固定向量（含时间戳 `0`、`2^48-1`、随机值全 0、全 1）往返一致。
2. **长度校验（SC-E-32）**：If ULID 文本长度不等于 26，then the sc-core shall 返回 `DomainError::InvalidId { kind: "length", actual }`，不得截断或补零。
   a. 验收条件：`SC-A9-9` → 空串（0）、25 字符、27 字符均失败且 `actual` 正确。
3. **字符集校验（SC-E-33）**：If ULID 文本包含 Crockford 字符集之外的字符（含 `I`、`L`、`O`、`U` 与任何符号），then the sc-core shall 返回 `DomainError::InvalidId { kind: "charset", position }`。
   a. 验收条件：`SC-A9-9` → 含 `I/L/O/U`、`-`、空格的样本全部失败；`position` 为 0 基索引。
4. **溢出校验（SC-E-34）**：If ULID 文本首字符大于 `7`，then the sc-core shall 返回 `DomainError::InvalidId { kind: "overflow", actual }`，因为 26×5 位超出 128 位可表示范围。
   a. 验收条件：`SC-A9-9` → 首字符 `8`、`9`、`Z` 失败；首字符 `0`、`7` 通过。
5. **大小写与规范化（SC-E-35）**：When 解析 ULID 文本，the sc-core shall 接受大小写混合输入，并在输出时统一规范化为大写 26 字符。
   a. 验收条件：`SC-A11` → 同一值的小写、混合大小写输入解析结果相等，`to_text()` 输出大写且长度为 26。
6. **比较语义（SC-E-36）**：The sc-core shall 使两个 ULID 的 `Ord` 比较等价于其 128 位无符号整数值比较，并保证该顺序与 `Display` 文本的字典序一致；`Eq` 与 `Hash` 必须与 `Ord` 一致。
   a. 验收条件：`SC-A11` → 32 组向量两两比较，整数序、文本字典序、`Ord` 序三者一致；相同值的 `Eq=true` 且 `Hash` 相等。
7. **同毫秒单调（SC-E-37）**：While 在同一毫秒内连续生成，the sc-core shall 保证后生成值严格大于先生成值；80 位随机部分耗尽时，必须进位到时间戳，不得回绕为更小值。
   a. 验收条件：`SC-A11` → 同一时间戳连续生成 1,000 个，序列严格递增；把随机值置为 `2^80-1` 后再次生成，时间戳必须 +1。
8. **时钟回拨（SC-E-38）**：If 注入的时间戳小于生成器已发出的最大时间戳，then the sc-core shall 返回 `DomainError::ClockWentBackwards { last_ms, injected_ms }`，不得生成小于既有值的 ID。
   a. 验收条件：`SC-A11` → 先注入 1000ms 再注入 999ms，返回该变体；错误中两个时间戳均出现。
9. **ID 类型隔离（SC-E-39）**：The sc-core shall 使 `KpId` 与 `NodeId` 成为互不兼容的独立类型；把 `NodeId` 直接赋给 `KpId` 的代码必须编译失败。
   a. 验收条件：`SC-A13` → `trybuild` 风格的负向编译用例（或等价的 `compile_fail` doctest）必须失败；正向赋值通过。若本机无该工具，登记为"未验证"（见 §5.6 注 3）。
10. **禁止 Nil ID（SC-E-40）**：If 全零 ULID 被用作持久化实体 ID，then the sc-core shall 返回 `DomainError::NilIdForbidden { entity }`。
    a. 验收条件：`SC-A9-9` → `KpId`/`NodeId` 的 26 个 `0` 构造业务实体失败；作为"未初始化占位"的显式 API（若提供）必须带独立名称且不得进入实体。

### 5.3.2 交互流程

```plantuml
@startuml
actor "调用方" as Caller
participant "sc-core\nID 模块" as Ids

Caller -> Ids : 注入时间戳 + 随机值 / 传入 ID 文本
Ids -> Ids : 编码或解码 26 字符 Crockford Base32
Ids -> Ids : 校验长度、字符集、128 位溢出、Nil
Ids -> Ids : 比较（128 位整数序）与规范化（大写）
Ids --> Caller : 通过：ID 值 / 26 字符文本
Ids --> Caller : 失败：DomainError::InvalidId 等
@enduml
```

### 5.3.3 异常场景

1. **空串与超长串（SC-E-32）**
   a. 触发条件：云表回读字段为空或混入前后空白导致长度 27。
   b. 系统行为：直接返回长度错误，不做 trim 后再解析（trim 由调用方决定）。
   c. 用户感知：`domain.invalid_id` + `kind="length"`。
2. **易混淆字符（SC-E-33）**
   a. 触发条件：ULID 中含 `O` 或 `I`（常见 OCR/手抄错误）。
   b. 系统行为：严格拒绝，不做 `O→0`、`I→1` 的容错。
   c. 用户感知：`kind="charset"` + 出错位置。
3. **时钟回拨（SC-E-38）**
   a. 触发条件：系统时间被手动调整或 NTP 回拨。
   b. 系统行为：生成失败并保留已发出的最大时间戳，不由本组件"等待重试"。
   c. 用户感知：`domain.clock_went_backwards` + 两个时间戳。

## 5.4 领域错误类型

### 5.4.1 业务规则

1. **单一错误枚举（SC-E-41）**：The sc-core shall 用单一 `DomainError` 枚举表达全部领域校验失败，不返回 `String` 错误、不返回 `anyhow::Error`、不向上传递第三方错误类型。
   a. 验收条件：`SC-A9` → `grep -rn "anyhow" crates/sc-core/src` 命中 0；所有校验入口的返回类型只含 `DomainError`。
2. **稳定错误码（SC-E-42）**：The sc-core shall 为每个变体提供形如 `domain.<snake_case>` 的稳定 `code()`，且规格 §5.4.3 的变体清单与代码中的变体集合一一对应。
   a. 验收条件：`SC-A9` → 每个变体 `code()` 以 `domain.` 开头；清单差集为空。
3. **可定位（SC-E-43）**：The sc-core shall 让每个错误至少携带一个字段名或实体 ID；不得只含自由文本。
   a. 验收条件：`SC-A9` → 对每个变体断言"字段名非空"或"实体 ID 非 Nil"至少一项成立。
4. **多错误稳定排序（SC-E-44）**：If 一次校验产生多个错误，then the sc-core shall 按"实体类型 → 字段名 → 实体 ID 字节序"升序排序后一次性返回。
   a. 验收条件：`SC-A10` → 构造乱序输入，重复 100 次输出 sha256 单一。
5. **边界转换（SC-E-45）**：If 领域入口接收到来自外部的错误值，then the sc-core shall 在边界把它转换为 `DomainError`，不得把第三方类型暴露到公共 API。
   a. 验收条件：`SC-A9` → 公共 API 签名扫描中不出现外部错误类型（本切片预期无此类入口，扫描结果应为 0）。
6. **Display 契约（SC-E-46）**：The sc-core shall 实现 `std::error::Error` 与 `Display`；`Display` 输出为单行、不含堆栈、不含换行符，且满足 SC-E-05 的截断规则。
   a. 验收条件：`SC-A9` → 对每个变体断言 `Display` 不含 `\n`；`source()` 返回 `None`。
7. **可选：thiserror（SC-E-47）**：Where 用户批准引入 `thiserror`，the sc-core shall 仅用它派生 `Display` 与 `Error`，保持 `code()` 与变体集合不变。
   a. 验收条件：`SC-A9` → 引入前后变体清单与 `code()` 完全一致；未获批准时本条款不适用，按零第三方实现。**(待确认 Q-2)**

**§5.4.3 变体清单（错误码与定位字段）**

| 变体 | 稳定错误码 | 定位字段 | 触发来源 |
| --- | --- | --- | --- |
| `EmptyField` | `domain.empty_field` | `field` | 规范名、定义、标签、标题 |
| `FieldTooLong` | `domain.field_too_long` | `field`, `max`, `actual` | 规范名 |
| `FieldLengthOutOfRange` | `domain.field_length_out_of_range` | `field`, `min`, `max`, `actual` | 引用片段 |
| `InvalidEnumValue` | `domain.invalid_enum_value` | `field`, `allowed` | 类型、难度 |
| `EmptyCollection` | `domain.empty_collection` | `field` | 来源列表 |
| `DuplicateReference` | `domain.duplicate_reference` | `field`, `id` | 知识点来源 |
| `AliasEqualsCanonical` | `domain.alias_equals_canonical` | `alias` | 别名 |
| `RootHasParent` | `domain.root_has_parent` | `node_id` | 根节点 |
| `ParentMissing` | `domain.parent_missing` | `node_id`, `parent_id` | 树结构 |
| `SelfParent` | `domain.self_parent` | `node_id` | 树结构 |
| `CycleDetected` | `domain.cycle_detected` | `node_id`, `ancestor_id`, `path` | 树结构 |
| `DuplicateSiblingTitle` | `domain.duplicate_sibling_title` | `parent_id`, `title` | 树结构 |
| `DuplicateId` | `domain.duplicate_id` | `entity`, `id`, `occurrences` | 树结构 |
| `PathMismatch` | `domain.path_mismatch` | `node_id` | 树结构 |
| `DepthExceeded` | `domain.depth_exceeded` | `node_id`, `depth`, `max` | 树结构 |
| `InvalidId` | `domain.invalid_id` | `kind`, `position`/`actual` | ID 解析 |
| `NilIdForbidden` | `domain.nil_id_forbidden` | `entity` | ID 使用 |
| `ClockWentBackwards` | `domain.clock_went_backwards` | `last_ms`, `injected_ms` | ID 生成 |

### 5.4.2 交互流程

```plantuml
@startuml
participant "校验入口" as Validator
participant "错误收集器" as Collector
actor "调用方 / UI 错误映射" as Caller

Validator -> Collector : 追加错误（含字段名与实体 ID）
Collector -> Collector : 去重 + 按稳定键排序
Collector --> Caller : DomainError 集合
Caller -> Caller : 读取 code() 做 UI 映射
@enduml
```

### 5.4.3 异常场景

1. **只返回第一个错误（SC-E-04）**
   a. 触发条件：实现采用 `?` 提前返回。
   b. 系统行为：判为违反多错误聚合条款，验收失败。
   c. 用户感知：`SC-A9` 的多违规用例只得到 1 条错误。
2. **错误码漂移（SC-E-42）**
   a. 触发条件：重命名变体导致 `code()` 变化。
   b. 系统行为：判为破坏兼容性，验收失败。
   c. 用户感知：错误码差集非空。
3. **错误泄漏原文（SC-E-05）**
   a. 触发条件：把 500 字符定义直接拼进错误消息。
   b. 系统行为：验收失败。
   c. 用户感知：错误消息长度超过 33 字符的原文片段。

## 5.5 纯函数与依赖边界

### 5.5.1 业务规则

1. **叶子约束（SC-E-48）**：The sc-core shall 不依赖任何 `sc-*` crate，`cargo tree -p sc-core` 中 `sc-*` 命中数必须为 0（自身除外）。
   a. 验收条件：`SC-A4` → `cargo tree -p sc-core` 输出行数等于 1，且不含第二个 `sc-` 包名。
2. **第三方依赖为零（SC-E-49）**：The sc-core 的直接与传递第三方依赖数 shall 为 0；任何新增第三方 crate（含 `ulid`、`thiserror`、`serde`、`rand`）必须先在 Q-1/Q-2/Q-3 获准。
   a. 验收条件：`SC-A5` → `cargo metadata --no-deps` 中 `sc-core` 的 `dependencies` 长度为 0；`Cargo.lock` 中非 workspace 包数为 0。
3. **无 IO 面（SC-E-50）**：The sc-core shall 不引用 `std::fs`、`std::net`、`std::process`、`std::env`、`reqwest`、`tokio`、`tauri`、`anyhow`。
   a. 验收条件：`SC-A6` → 上述符号的源码命中数为 0。
4. **纯函数（SC-E-51）**：The 全部领域校验与树操作函数 shall 只依赖入参；不得读取系统时钟、环境变量、随机源，不得写入全局可变状态。
   a. 验收条件：`SC-A6` → `SystemTime::now`、`Instant::now`、`std::env`、`rand`、`static mut` 命中数为 0。
5. **稳定遍历（SC-E-52）**：When 同一逻辑集合被多次遍历，the sc-core shall 输出稳定顺序（使用有序集合或显式排序），不得依赖哈希容器的迭代顺序。
   a. 验收条件：`SC-A10` → 重复 100 次输出的 sha256 单一。
6. **测试无副作用（SC-E-53）**：While 执行 `cargo test -p sc-core`，the 测试 shall 不联网、不读写文件、不依赖外部进程。
   a. 验收条件：`SC-A2` → 测试全部通过；`SC-A6` → 测试代码中 IO 符号命中 0。
7. **注入式适配（SC-E-54）**：Where 未来需要真实时间或随机熵，the sc-core shall 通过调用方注入的 trait 或值获取，不在本 crate 内实现 IO 适配。
   a. 验收条件：`SC-A6` → 生产适配实现不出现在 `crates/sc-core/src`；时间/随机值只作为参数或生成器状态出现。**(待确认 Q-10)**

> 本节共 7 条，编号 SC-E-48…SC-E-54；全文档 EARS 总数为 **54 条**，附录 A 为唯一计数口径。

### 5.5.2 交互流程

```plantuml
@startuml
actor "调用方" as Caller
participant "sc-core\n领域函数" as Core
participant "调用方注入\n时间/随机/外部错误" as Env

Caller -> Env : 读取时钟 / 生成随机值（在 sc-core 之外）
Env --> Caller : 时间戳 + 随机值
Caller -> Core : 传入实体字段 + 时间/随机值
Core --> Caller : 纯函数结果（值或 DomainError）
@enduml
```

图中明确"环境读取发生在 sc-core 之外"，`sc-core` 只接收注入值。

### 5.5.3 异常场景

1. **顺手引入 `ulid` crate（SC-E-49）**
   a. 触发条件：为实现 ULID 在 `Cargo.toml` 添加 `ulid`。
   b. 系统行为：在 Q-1 未获批准前判为越界，验收失败。
   c. 用户感知：`SC-A5` 的依赖计数从 0 变为 1。
2. **用 `HashMap` 迭代顺序输出（SC-E-52）**
   a. 触发条件：错误集合或子节点顺序不稳定。
   b. 系统行为：确定性用例间歇性失败，判为缺陷。
   c. 用户感知：100 次输出出现多个 sha256。
3. **在 `sc-core` 内读系统时间（SC-E-51）**
   a. 触发条件：为方便直接调用 `SystemTime::now()`。
   b. 系统行为：违反纯函数约束，验收失败。
   c. 用户感知：`SC-A6` 命中数非 0。

## 5.6 T-07 验收口径

> 本节为**验收口径**，不新增 EARS 条款；SC-A1…SC-A14 为 T-07 的通过判据。严格按"命令 + 退出码 + 计数"取证，不接受口头结论。

### 5.6.1 验收清单

| # | 命令（草案，均为本机可执行形态） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| SC-A1 | 统计附录 A 的条款行（`grep -c '^| SC-E-'` 或等价脚本） | 条款数 = **54**；类型分布 = **事件型 5 / 状态型 3 / 异常型 20 / 可选型 2 / 普遍型 24** | 计数行 `ears=54 event=5 state=3 unwanted=20 optional=2 ubiquitous=24` |
| SC-A2 | `cargo test -p sc-core` | 退出码 0；`test result: ok. N passed; 0 failed` | 测试计数行 |
| SC-A3 | `cargo test -p sc-core -- --list` | 用例数 = 实现阶段登记数；四个边界类别各 ≥ 1 | 用例名清单 + 总数 |
| SC-A4 | `cargo tree -p sc-core` | 输出仅 `sc-core v0.1.0` 一行；`sc-` 第二命中 = 0 | 行数 1 + 命中 0 |
| SC-A5 | `cargo metadata --no-deps --format-version 1` 解析 `sc-core.dependencies` | 长度为 0；`Cargo.lock` 非 workspace 包数 = 0 | `deps=0 lock_third_party=0` |
| SC-A6 | `grep -rnE 'std::fs|std::net|std::process|std::env|SystemTime::now|Instant::now|reqwest|tokio|tauri|anyhow|static mut' crates/sc-core/src` | 命中数 = 0 | `hits=0` |
| SC-A7 | `cargo fmt --all -- --check && cargo clippy -p sc-core --all-targets -- -D warnings` | 退出码 0 | 两条命令摘要 |
| SC-A8 | `grep -rn '#!\[feature' crates/sc-core/src` | 命中数 = 0 | `hits=0` |
| SC-A9 | 边界用例专项（见 §5.6.2） | 9 组用例全部断言正确变体 | 用例名 + 断言计数 |
| SC-A10 | 确定性用例：同一输入重复 100 次，输出序列做 sha256 | 单一 sha256 | `sha256=<hex> runs=100` |
| SC-A11 | ULID 向量用例：32 组固定向量 + 1000 次同毫秒生成 + 时钟回拨 | 往返/单调/回拨全通过 | `vectors=32 monotonic=1000 backwards=ok` |
| SC-A12 | `cargo test -p sc-core --release perf_ -- --nocapture` | `p95_ms<=1`、`tree_10k_ms<=50` | 两行实测数值 |
| SC-A13 | 类型隔离负向编译用例（`compile_fail` doctest 或 `trybuild`） | 负向必须失败、正向必须通过 | 用例计数；无工具时记"未验证" |
| SC-A14 | `python3 -B scripts/verify_deps.py` | 退出码 0；`allowed=21 actual=21`；`sc-core` 出度 0 | `SUMMARY passed=9 failed=0` + `edges=21` |

### 5.6.2 边界用例最低覆盖（SC-A9 明细）

| 编号 | 边界 | 输入 | 期望 |
| --- | --- | --- | --- |
| SC-A9-1 | 空值 | `""`、`"   "`、`"\t\n"` 作为规范名/定义/标题 | `EmptyField`，字段名正确 |
| SC-A9-2 | 长度边界 | 规范名 200 / 201 字符 | 200 通过、201 `FieldTooLong` |
| SC-A9-3 | 枚举边界 | 类型 4 合法值 + 4 非法值；难度 `1,5,0,6,-1` | 合法通过，非法 `InvalidEnumValue` |
| SC-A9-4 | 规范化 | 别名/标签含空白、大小写重复、空值 | 输出有序去重；空值报错；别名等于规范名报错 |
| SC-A9-5 | 来源边界 | 0 条来源；引用长度 0/1/2000/2001；重复 `SourceId` | `EmptyCollection` / `FieldLengthOutOfRange` / `DuplicateReference` |
| SC-A9-6 | 根与深度 | 根节点带父；深度 32/33 | `RootHasParent` / `DepthExceeded` |
| SC-A9-7 | 重复 ID 与父缺失 | 同一 `NodeId` 出现 2 次；父 ID 不存在；同父同名；篡改 `path` | `DuplicateId` / `ParentMissing` / `DuplicateSiblingTitle` / `PathMismatch` |
| SC-A9-8 | 自引用与环 | `parent=self`；A↔B；A→B→C→A | `SelfParent` / `CycleDetected`（`path` 首尾相同） |
| SC-A9-9 | 非法 ULID | 空串、25/27 字符、含 `I/L/O/U`、首字符 `8/9/Z`、26 个 `0` | `InvalidId`（`kind` 正确）/ `NilIdForbidden` |

### 5.6.3 通过定义

1. **全部必过**：SC-A1…SC-A12、SC-A14 全部通过，方可判定 T-07 达成；SC-A13 在无编译负向测试工具时按"未验证"登记（见注 3）。
2. **不得提前标完成**：任一项未通过或未验证，T-07 状态必须保持"未开始/进行中"，不得写"完成"。
3. **与 T-06 的状态隔离**：本规格的验收**不改变** T-06 的 75% 进度；T-06 是否完成由 `docs/specs/workspace_skeleton/spec.md` §5.6 的 12 项独立判定。**本轮不得把 T-06 标为完成**。
4. **命令等价口径**：本机若 `just` 仍缺失，允许直接调用 `justfile` 中等价的 `python3 -B …` 与 `cargo …` 命令，但必须在报告中注明"本地等价调用"，不得写成"经 just 验证"。
5. **计数真实性**：报告中每个数字必须能由命令原文复核；`docs/specs/sc_core_domain/spec.md` 的条款数由附录 A 行数复核。

### 5.6.4 异常场景

1. **工具缺失**
   a. 触发条件：`cargo-nextest`、`cargo-deny`、`just`、`trybuild` 未安装。
   b. 系统行为：该项记"未验证"并列出补齐命令；不得用 `cargo test` 冒充 `nextest` 结果。
   c. 用户感知：缺口清单 + 安装命令。
2. **CI 结果不可读**
   a. 触发条件：用户已提交但本地无法读取 GitHub Actions 结论。
   b. 系统行为：只报告本地实测；CI 项记"未取得结果"，不推测绿/红。
   c. 用户感知：明确区分"本地通过"与"CI 未知"。
3. **跨规格计数漂移**
   a. 触发条件：T-07 新增 `.rs` 文件后，T-06 A10 的 `I-1 rust_sources=9` 不再是当前值。
   b. 系统行为：在报告中记录新的 `I-1` 实测值，并注明"T-06 的 9 为 T-06 时点基线"；不修改 T-06 文件。
   c. 用户感知：两行计数（`T-06 基线 9` / `T-07 实测 N`）。

---

# 6. 数据约束

> 本章只定义**逻辑约束**（业务含义、取值范围、格式、字段间关联、必填/唯一性）。**不定义**数据库列类型、存储方式、索引、外键。

## 6.1 知识点（Kp）

1. **kp_id**：必填，`KpId`，ULID 128 位；不得为 Nil；同一知识点集合内唯一。
2. **canonical_name**：必填；去除首尾空白后 1–200 个 Unicode 字符；不得为空串；大小写与内部空格保留原样（规范化由 F4 的去重流程决定，本切片不做全局唯一断言，见 Q-7）。
3. **definition**：必填；去除首尾空白后 1–4,000 个 Unicode 字符；不得为空。
4. **kp_type**：必填；取值只能为 `Concept` / `Method` / `Case` / `Tool` 四者之一。
5. **difficulty**：必填；整数 1–5（1 最易、5 最难），不得为 0 或负数。
6. **aliases**：可选；0–20 项；每项去除首尾空白后 1–100 个 Unicode 字符；去重后不得包含与 `canonical_name` 归一化相同的值；输出按码点升序。
7. **tags**：可选；0–20 项；每项规范化后 1–50 个 Unicode 字符；同一知识点内唯一；输出按码点升序。
8. **sources**：必填；1–50 项；每项引用一个 `SourceId`；同一知识点内 `SourceId` 唯一。
9. **created_at_ms**：必填；48 位毫秒时间戳，由调用方注入；不得为负、不得超过 ULID 时间戳上限 `2^48-1`。
10. **updated_at_ms**：必填；不得小于 `created_at_ms`。
11. **version**：必填；非负整数；用于后续乐观锁，本切片只校验非负，不做递增语义。

**字段间约束**

- `aliases` 与 `canonical_name` 归一后不得相等（SC-E-16）。
- `sources` 中每个 `quote` 必须非空且 ≤ 2,000 字符（SC-E-19）。
- `updated_at_ms >= created_at_ms`，违反返回 `DomainError::TimestampOrder { field }`（新增变体，错误码 `domain.timestamp_order`）。

## 6.2 知识树节点（KnowledgeNode）

1. **node_id**：必填，`NodeId`，ULID 128 位；不得为 Nil；同一知识树内唯一。
2. **parent_id**：根节点必须为空；非根节点必须指向同一知识树内已存在的 `NodeId`；不得等于 `node_id`。
3. **title**：必填；去除首尾空白后 1–200 个 Unicode 字符；同一父节点下归一化（trim + 大小写折叠）后唯一。
4. **path**：必填；元素为 `NodeId`；长度 = `depth`；首元素为根节点 ID；末元素等于 `node_id`；相邻元素必须满足"后者是前者的子节点"。
5. **depth**：必填；整数 1–32；根节点为 1；子节点 = 父节点 + 1。
6. **order_key**：必填；有符号整数；同一父节点下允许重复，重复时以 `node_id` 字节序为次级排序依据。
7. **is_root**：必须与 `parent_id` 为空严格等价；不得出现"标记为根但带父"或"父为空但未标记根"。

## 6.3 知识树（KnowledgeTree）

1. **nodes**：必填；以 `node_id` 为业务键的节点集合；至少 1 个节点；`node_id` 唯一。
2. **root_ids**：必填；至少 1 个；每个元素必须存在于 `nodes` 且 `parent_id` 为空；`root_ids` 内不得重复。
3. **可达性**：每个非根节点必须能沿 `parent_id` 链到达某个根节点；不得存在不可达子图。
4. **无环**：不得存在任何长度的有向环（含自环）。
5. **规模边界**：单棵树节点数 ≤ 10,000（性能验收口径，见 SC-E-01）；超出时返回 `DomainError::TreeTooLarge { count, max }`。
6. **多根**：允许 `root_ids` 长度 > 1，用于并列领域大纲（见 Q-4）。

## 6.4 来源（Source）

1. **source_id**：必填，`SourceId`，ULID 128 位；不得为 Nil；同一来源集合内唯一。
2. **platform**：必填；取值只能为 `BrowserExtension` / `MobileShare` / `LocalFile` / `Screenshot` 四者之一，对应 F1 的四入口。
3. **url**：可选；存在时必须为 `http://` 或 `https://` 开头，长度 1–2,048；`LocalFile` 与 `Screenshot` 允许为空。
4. **title**：可选；0–300 个 Unicode 字符；去除首尾空白后为空时按"未提供"处理，不报错。
5. **author**：可选；0–100 个 Unicode 字符。
6. **captured_at_ms**：必填；48 位毫秒时间戳，由调用方注入；不得为负。
7. **content_hash**：必填；去除首尾空白后 1–128 个字符；用于重复投递去重（RT-02 口径）；本切片只校验格式，不计算哈希。

## 6.5 标签（Tag）

1. **name**：必填；规范化（trim → 内部空白折叠 → 大小写折叠）后 1–50 个 Unicode 字符；同一知识点内唯一。
2. **业务键**：以规范化 `name` 作为唯一业务键；本切片不引入 `TagId`（见 Q-6）。
3. **禁止项**：不得把空串、纯空白、仅由标点组成的名称视为合法标签。

## 6.6 不变量与检查复杂度

| # | 不变量 | 检查方式（逻辑） | 复杂度上限 |
| --- | --- | --- | --- |
| 1 | 实体 ID 非 Nil | 逐实体判定 | O(n) |
| 2 | 节点 ID 唯一 | 集合计数与实体数比较 | O(n log n) |
| 3 | 父节点存在 | 逐节点查父 ID | O(n log n) |
| 4 | 无自环 | 逐节点比较父子 ID | O(n) |
| 5 | 无间接环 | 沿父链上溯并记录访问集 | O(n·d)，d ≤ 32 |
| 6 | 路径与父链一致 | 逐节点比对 `path` 与上溯结果 | O(n·d) |
| 7 | 可达根 | 逐节点上溯到根或判定失败 | O(n·d) |
| 8 | 同级标题唯一 | 按 `(parent_id, 归一标题)` 分组计数 | O(n log n) |
| 9 | 深度上限 | 逐节点比较 `depth` 与 32 | O(n) |
| 10 | 规模上限 | 节点总数比较 | O(1) |

> 复杂度上限用于支撑 SC-E-01 的 10,000 节点 / 50 ms 预算；不规定具体数据结构（属实现自由度）。

---

# 附录 A EARS 条款索引（唯一计数口径：54 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| SC-E-01 | 普遍型 | 单实体与 1 万节点树的时延上限 | §4.1 | SC-A12 |
| SC-E-02 | 异常型 | 超时须记录实测并判未通过 | §4.1 | SC-A12 |
| SC-E-03 | 状态型 | 相同输入输出逐字节确定 | §4.2 | SC-A10 |
| SC-E-04 | 普遍型 | 一次性返回全部违规项 | §4.2 | SC-A9 |
| SC-E-05 | 普遍型 | 错误原文截断至 32 字符 | §4.3 | SC-A9 |
| SC-E-06 | 普遍型 | 无凭据、无 endpoint、无 URL 字面量 | §4.3 | SC-A6 |
| SC-E-07 | 普遍型 | 公共 API 必须有 `///` 文档 | §4.4 | SC-A7 |
| SC-E-08 | 普遍型 | 变体错误码稳定 | §4.4 | SC-A9 |
| SC-E-09 | 普遍型 | edition 2024 / MSRV 1.85 / 无 nightly | §4.5 | SC-A7/SC-A8 |
| SC-E-10 | 普遍型 | 只新增 L1 层 `.rs` 文件 | §4.5 | SC-A6 |
| SC-E-11 | 异常型 | 规范名为空 → `EmptyField` | §5.1 | SC-A9-1 |
| SC-E-12 | 异常型 | 规范名 > 200 → `FieldTooLong` | §5.1 | SC-A9-2 |
| SC-E-13 | 普遍型 | 定义必填非空 | §5.1 | SC-A9-1 |
| SC-E-14 | 异常型 | 类型枚举封闭 | §5.1 | SC-A9-3 |
| SC-E-15 | 异常型 | 难度 1–5 | §5.1 | SC-A9-3 |
| SC-E-16 | 事件型 | 别名规范化为有序去重集合 | §5.1 | SC-A9-4 |
| SC-E-17 | 事件型 | 标签规范化为有序去重集合 | §5.1 | SC-A9-4 |
| SC-E-18 | 普遍型 | 至少 1 条来源 | §5.1 | SC-A9-5 |
| SC-E-19 | 异常型 | 引用片段 1–2000 字符 | §5.1 | SC-A9-5 |
| SC-E-20 | 异常型 | 同一 Kp 内 `SourceId` 唯一 | §5.1 | SC-A9-5 |
| SC-E-21 | 普遍型 | 节点标题非空 | §5.2 | SC-A9-6 |
| SC-E-22 | 普遍型 | 根节点父为空 | §5.2 | SC-A9-6 |
| SC-E-23 | 异常型 | 父节点必须存在 | §5.2 | SC-A9-7 |
| SC-E-24 | 异常型 | 禁止自引用父节点 | §5.2 | SC-A9-8 |
| SC-E-25 | 异常型 | 环检测含间接环与环路径 | §5.2 | SC-A9-8 |
| SC-E-26 | 异常型 | 同级标题归一后唯一 | §5.2 | SC-A9-7 |
| SC-E-27 | 普遍型 | `path` 与父链、深度一致 | §5.2 | SC-A9-7 |
| SC-E-28 | 异常型 | 深度 > 32 拒绝 | §5.2 | SC-A9-6 |
| SC-E-29 | 事件型 | 子节点按 `order_key` + ID 稳定排序 | §5.2 | SC-A10 |
| SC-E-30 | 异常型 | 重复 `NodeId` 返回出现次数 | §5.2 | SC-A9-7 |
| SC-E-31 | 事件型 | ULID 生成与往返一致 | §5.3 | SC-A11 |
| SC-E-32 | 异常型 | 长度 ≠ 26 → `InvalidId(length)` | §5.3 | SC-A9-9 |
| SC-E-33 | 异常型 | 非 Crockford 字符 → `InvalidId(charset)` | §5.3 | SC-A9-9 |
| SC-E-34 | 异常型 | 首字符 > `7` → `InvalidId(overflow)` | §5.3 | SC-A9-9 |
| SC-E-35 | 事件型 | 大小写不敏感解析、大写输出 | §5.3 | SC-A11 |
| SC-E-36 | 普遍型 | `Ord` = 128 位整数序 = 文本字典序 | §5.3 | SC-A11 |
| SC-E-37 | 状态型 | 同毫秒严格单调、随机耗尽进位 | §5.3 | SC-A11 |
| SC-E-38 | 异常型 | 时钟回拨拒绝生成 | §5.3 | SC-A11 |
| SC-E-39 | 普遍型 | `KpId`/`NodeId` 类型隔离 | §5.3 | SC-A13 |
| SC-E-40 | 异常型 | Nil ULID 禁止作为实体 ID | §5.3 | SC-A9-9 |
| SC-E-41 | 普遍型 | 单一 `DomainError` 枚举 | §5.4 | SC-A9 |
| SC-E-42 | 普遍型 | `domain.*` 稳定错误码 | §5.4 | SC-A9 |
| SC-E-43 | 普遍型 | 错误必须可定位 | §5.4 | SC-A9 |
| SC-E-44 | 异常型 | 多错误按稳定键排序 | §5.4 | SC-A10 |
| SC-E-45 | 异常型 | 外部错误在边界转换 | §5.4 | SC-A9 |
| SC-E-46 | 普遍型 | `Display` 单行、无堆栈、无换行 | §5.4 | SC-A9 |
| SC-E-47 | 可选型 | 获批准才可用 `thiserror` | §5.4 | SC-A9 |
| SC-E-48 | 普遍型 | `sc-core` 零 `sc-*` 依赖 | §5.5 | SC-A4 |
| SC-E-49 | 普遍型 | 零第三方依赖 | §5.5 | SC-A5 |
| SC-E-50 | 普遍型 | 禁止 IO/网络/运行时符号 | §5.5 | SC-A6 |
| SC-E-51 | 普遍型 | 领域函数只依赖入参、不读环境 | §5.5 | SC-A6 |
| SC-E-52 | 普遍型 | 集合遍历输出顺序稳定 | §5.5 | SC-A10 |
| SC-E-53 | 状态型 | 测试不联网、不读写文件、不依赖外部进程 | §5.5 | SC-A2/SC-A6 |
| SC-E-54 | 可选型 | 时间/随机熵由调用方注入 | §5.5 | SC-A6 |

**类型分布（合计 54）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 事件驱动型（When） | 5 | SC-E-16, SC-E-17, SC-E-29, SC-E-31, SC-E-35 |
| 状态驱动型（While） | 3 | SC-E-03, SC-E-37, SC-E-53 |
| 异常型（If） | 20 | SC-E-02, SC-E-11, SC-E-12, SC-E-14, SC-E-15, SC-E-19, SC-E-20, SC-E-23, SC-E-24, SC-E-25, SC-E-26, SC-E-28, SC-E-30, SC-E-32, SC-E-33, SC-E-34, SC-E-38, SC-E-40, SC-E-44, SC-E-45 |
| 可选型（Where） | 2 | SC-E-47, SC-E-54 |
| 普遍型（The） | 24 | SC-E-01, SC-E-04, SC-E-05, SC-E-06, SC-E-07, SC-E-08, SC-E-09, SC-E-10, SC-E-13, SC-E-18, SC-E-21, SC-E-22, SC-E-27, SC-E-36, SC-E-39, SC-E-41, SC-E-42, SC-E-43, SC-E-46, SC-E-48, SC-E-49, SC-E-50, SC-E-51, SC-E-52 |

> 计数校验：5 + 3 + 20 + 2 + 24 = 54，与附录 A 的 54 行一一对应。

---

# 附录 B 待确认项（必须由用户裁决，不得静默采纳）

| 编号 | 问题 | 默认口径（未裁决时按此编写） | 影响 |
| --- | --- | --- | --- |
| **Q-1** | **是否允许新增第三方 crate `ulid` 用于 ULID 编解码与生成？** | **不允许**。零第三方实现 Crockford Base32 编解码、128 位比较与单调生成；时间/随机由调用方注入。 | 若批准：`Cargo.toml` 增加 1 个第三方依赖，SC-E-49 与 SC-A5 的 `deps=0` 期望需同步修订；SC-E-31/36/37 可直接复用成熟实现。 |
| **Q-2** | 是否允许 `thiserror`？`development.md` §4.1 要求每个 crate 用它定义错误，与本切片"零第三方"冲突。 | **不允许**。手写 `Display` + `std::error::Error`，保持 `code()` 与变体集合。 | 若批准：新增 1 个依赖；SC-E-47 生效；需在文档登记与 development.md 的一致性说明。 |
| **Q-3** | 是否允许 `serde`（为实体提供 JSON 序列化）？ | **不允许**。本切片只承诺字符串表示与比较；JSON 编码由 `sc-store` 后续引入并登记。 | 若批准：新增依赖，`Cargo.toml` 与 SC-A5 期望变化。 |
| **Q-4** | 知识树是否支持多根（`root_ids` 长度 > 1）？ | **支持**。理由：F5 的 3 个领域种子大纲并列，单根需额外虚拟根。 | 若改为单根：§6.3-2/-6 与 SC-E-22 需改写，测试用例需调整。 |
| **Q-5** | 节点深度上限是否为 32？ | **32**（防御性上限，覆盖"三级目录 + 若干扩展"的常见形态）。 | 若改为其他值：SC-E-28 与 §6.2-5 同步修改。 |
| **Q-6** | `SourceId` 是否也采用 ULID newtype？`Tag` 是否引入独立 ID？ | `SourceId` **采用** ULID（与 Kp/Node 同一底层类型）；`Tag` **不引入** ID，以规范化名称为业务键。 | 若 Tag 需要 ID：新增 `TagId` 与相应条款。 |
| **Q-7** | 规范名是否在本切片做全局唯一性判定？ | **不做**。唯一性属于 F4 去重合并流程；本切片只做单字段与非空校验。 | 若要求全局唯一：需引入"知识点集合"上下文与冲突错误，切片范围扩大。 |
| **Q-8** | 节点删除 / 移动 / 撤销是否在本切片实现？ | **不实现**。只提供结构校验与环检测判定；变更语义与快照属 F5/T-18/T-36。 | 若要求实现：新增变更 API、级联策略与撤销语义，范围显著扩大。 |
| **Q-9** | T-06 的 `A10` 期望 `I-1 rust_sources=9`，T-07 新增 `.rs` 后计数必然增大，如何处理？ | **不改 T-06 文件**。T-07 报告中同时记录"T-06 基线 9"与"T-07 实测 N"；`check_repo_hygiene.py` 本身是动态计数，不会因此变红。 | 若要求 T-06 文件同步：需用户明确授权修改冻结基线，并重算 T-06 的 A10 证据。 |
| **Q-10** | 时间/随机注入的形态：`trait Clock` + `trait Entropy`，还是直接传值？ | **优先直接传值**（时间戳 `u64`、随机值 `[u8; 10]`）；需要连续生成时由调用方持有生成器状态。Trait 仅在确需抽象时引入。 | 若改为 trait：需定义对象安全边界与测试替身，增加公共 API 面。 |
| **Q-11** | 是否在本轮启用 T-06 §5.2.1-8 要求的 `unused_crate_dependencies` lint？ | **不启用**。该 lint 是 workspace 级，启用会让 `sc-cli` 的 8 条预声明依赖产生 warning，超出 `sc-core` 切片。 | 若启用：需同时处理 `sc-cli` 的 8 条依赖或逐条 `#[allow]`，属于跨 crate 变更。 |

> **Q-1 必须显式回答**：本规格**不默认引入** `ulid` crate；若用户希望引入，请在确认时明确写出"允许 ulid"或"允许第三方 crate"。

---

# 附录 C 跨规格约束与已知冲突（如实登记，不修饰）

| 编号 | 冲突/约束 | 证据 | 本规格处理 |
| --- | --- | --- | --- |
| **C-1** | T-06 的 `check_skeleton_size` 要求 crate 入口 ≤ 15 行且代码中不得出现 `use `、`struct `、`enum `、`impl `、`trait `、`const `、`static `（`scripts/check_repo_hygiene.py:16-17`）。T-07 需要在入口声明模块，若使用 `pub use` 会命中 `use ` 而判红。 | 源码常量 `ENTRY_MAX_LINES = 15`、`BUSINESS_KEYWORDS` 含 `"use "`。 | 实现期入口只允许 `pub mod …;` 形式（不触发关键字），或先提出修订该校验器的申请；**本规格不修改脚本**。 |
| **C-2** | T-06 `A10` 的证据期望 `I-1 rust_sources=9`，T-07 必然新增 `.rs` 文件。 | T-06 spec §5.6.2 A10；`scripts/check_repo_hygiene.py:164-177` 动态计数。 | 不改 T-06 文件；T-07 报告记录新计数（Q-9）。脚本不会因此变红，但"9"不再是当前值。 |
| **C-3** | `development.md` §4.1 要求 `thiserror`，与本切片"零第三方"冲突。 | `docs/development.md:110`。 | 列为 Q-2；未批准前手写 `Display`/`Error`，并在 T-07 报告中登记"与 development.md 的已知偏差"。 |
| **C-4** | 子代理初稿误记"本机实测 1.85.0"，与事实不符。 | 2026-11-18 复核实测：`rustc 1.99.1 (58cf8f9c3 2026-10-13)`、`cargo 1.99.1 (5f94df478 2026-08-27)`；`rust-toolchain.toml` 锁定的 1.85.0 未安装（G-05）。 | 本机以 1.99.1 验证，CI 以 1.85.0 验证；报告中并列记录两者，不得把 1.85.0 写成已实测。 |
| **C-5** | T-06 §5.2.1-8 声明"T-07 起必须启用 `unused_crate_dependencies`"，但启用会波及 `sc-cli`。 | T-06 spec 第 300–301 行；design G-10。 | 列为 Q-11；默认不在本切片启用，避免跨 crate 变更。 |

---

# 附录 D 修订台账（编写期自检留痕）

| 编号 | 版本 | 问题（如实记录） | 修正动作 | 状态 |
| --- | --- | --- | --- | --- |
| **D-1** | v1.0 初稿 | 正文 §5.5 有 7 条（SC-E-48…SC-E-54），但附录 A 只登记到 SC-E-50，缺 SC-E-51…SC-E-54 四行；同时"普遍型 19"系手工数错（实际应为 24）。 | 见 D-2 | 已修正 |
| **D-2** | v1.1 | —— | 附录 A 补齐 SC-E-51…SC-E-54；类型分布重算为 `事件型 5 / 状态型 3 / 异常型 20 / 可选型 2 / 普遍型 24 = 54`；SC-A1 的期望计数同步为 54 与 `5/3/20/2/24`；§5.5 末尾的错误勘误段替换为正确说明。 | 已修正（2026-11-18 落盘内完成） |

**自检结论（当前版）**：

1. 条款编号为 `SC-E-01…SC-E-54` **连续无缺口**，附录 A 行数 = 54。
2. 类型分布四项相加 = 54，与附录 A 行数一致。
3. 数字可复核：`grep -c '^| SC-E-' docs/specs/sc_core_domain/spec.md` 应输出 54（第 1 列为条款编号的表格行）。
4. 本台账保留初稿缺陷，用于证明"计数经过真实核对"，而不是事后修饰。

---

# 附录 E 与前序基线的隔离核对清单

| 核对项 | 期望 | 取证方式 |
| --- | --- | --- |
| 未修改 `docs/specs/workspace_skeleton/` | 3 个文件 sha256 与落盘前一致 | `shasum -a 256` 前后对比 |
| 未修改 `.codeartsdoer/specs/workspace_skeleton/` | 3 个文件 sha256 与落盘前一致，且与权威目录逐字节一致 | 同上 |
| 新规格目录独立 | 仅存在 `docs/specs/sc_core_domain/spec.md` 与 `.codeartsdoer/specs/sc_core_domain/spec.md` | `ls` + `shasum` |
| 未创建源码 | `crates/` 下文件数与 9 个 crate 的入口不变 | `glob crates/**/*.rs` |
| 编号空间隔离 | 不含 `A1–A12`、`N1/N2`、`S-01…S-10` 的复用 | `grep` 计数 |
| T-06 进度不变 | `docs/todo.md` T-06 仍为 75% | `grep` T-06 行 |