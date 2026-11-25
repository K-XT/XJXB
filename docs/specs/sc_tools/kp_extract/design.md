# 实现方案 · sc-tools 知识点抽取工具切片（T-15）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_tools/kp_extract/spec.md`（52 条 `TLK-E`、12 条 `TLK-A`、14 条 `TLK-Q` **全采信推荐 A**、11 条 `TLK-G`）
> 特性锚点：**F3**；crate `sc-tools`（A5 工具层）；`docs/todo.md` 第 **70** 行 T-15。
> 本文只做**设计**：不写任何 `.rs`、不写 `tasks.md`、不改 `docs/specs/**` 其他文件、不改 `docs/*.md`、不改 `crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`。
> 术语沿用需求规格 §2：**知识点候选**、**规范名**、**归一**、**别名**、**类型**、**难度**、**引用片段**、**块索引**、**结构信号**、**判定信号**、**候选合并**、**如实登记**。

---

## 0. 口径声明（先读）

### 0.1 `TLK-Q-01…14` 的落点（不重开裁决）

| 编号 | 裁决（全 A） | 本方案落点 |
| --- | --- | --- |
| TLK-Q-01/02 | `&ParseDocument`；类型严格四值 | 唯一入口见 §2.2.2；`kp_type: KpType`，无 `Fact`/`Formula`（§2.4.5） |
| TLK-Q-03/04 | 难度 `1..=5`；5 类结构信号 | `difficulty: Difficulty`（§2.4.6）；来源见 §2.4.2 |
| TLK-Q-05/06 | 保留 `+ # . _ - / &`；别名三来源 | `KEEP_SYMBOLS` 7 项（§2.4.1）；括号/引导词/缩写（§2.4.3） |
| TLK-Q-07/08 | 合并最小索引 + 并集；截断分级 | 分组见 §2.4.4；规范名丢弃、定义/引用截断、别名丢超出（§2.4.7） |
| TLK-Q-09/10 | 空文档 `Err`、无候选 `Ok`；复用 `ToolError` | `parse.empty_input` + `kp.no_candidate`（§2.4.8）；只借 `parse.*`（§2.2.2） |
| TLK-Q-11/12 | 独立结果类型；共享 `tests/support/kp.rs` | 不改 `ToolResult` 9 字段（§2.3）；`kp.rs` + `mod.rs` 1 行（§2.6） |
| TLK-Q-13/14 | 门禁零改；RT-04 门槛 + 人工独立 | `checked=6`（§2.7）；`recall≥0.60`/`precision≥0.70`/`alias≥0.50`（§2.6.4） |

### 0.2 只读事实基线（本轮实测）

| 事实 | 证据位置 | 实测 |
| --- | --- | --- |
| `sc-tools` 入口 | `crates/sc-tools/src/lib.rs` | 3 行 `//!` + 7 个 `mod` + `pub use`（18 行） |
| T-14 错误契约 | `crates/sc-tools/src/contract.rs:93-124` | `ToolError{code,source,detail,field,limit}`、`ToolErrorSource::{Parse,Image,Tool}` |
| T-14 工具契约 | `crates/sc-tools/src/contract.rs:1-92` | `ToolName` 三元素、`ToolArgs` 三变体、`ToolOutcome`、`ToolResult` 9 字段 |
| 解析产物 | `crates/sc-parser/src/api.rs:167-180` | `ParseDocument{blocks,text,metadata,confidence,warnings,stats}` |
| 七类块 | `crates/sc-parser/src/api.rs:213-256` | `Heading{level,text}`/`Paragraph`/`ListItem{ordered,text}`/`Quote`/`CodeBlock{lang,text}`/`Footnote`/`TableRow` |
| 解析入口 | `crates/sc-parser/src/pipeline.rs:38` | `pub fn parse(&ParseRequest<'_>) -> ParseOutcome` |
| 类型/难度 | `crates/sc-core/src/knowledge.rs:26,37-100` | `KpType::{Concept,Method,Case,Tool}`（`parse` 精确匹配）；`Difficulty(1..=5)` |
| 上限常量 | `crates/sc-core/src/knowledge.rs:9-23` | 200 / 4 000 / 20×100 / 2 000 |
| 归一无复用 | `crates/sc-core/src/lib.rs:11` | `pub(crate) mod text`，跨 crate 不可用（`TLK-G-03`） |
| 测试支撑 | `crates/sc-tools/tests/support/mod.rs` | 92 行：`fixtures_root()`/`read_fixture()`/`debug_digest()`/`MockVisionPort` |
| 门禁 | `scripts/check_repo_hygiene.py:17` | `SKELETON_PHASE_CRATES` 差集含 `sc-core/sc-ingest/sc-tools` → `checked=6` |
| 夹具 | `fixtures/web/`、`fixtures/docs/rt03/`、`fixtures/` | 5 篇代理语料存在；**无 `fixtures/kp/`** |
| 依赖边 | `crates/sc-tools/Cargo.toml` | 5 条内部边、0 外部包 |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 接收已解析文档（`TLK-E-13`） | `ParseDocument` 全部字段公开、可只读借用 | `crates/sc-parser/src/api.rs:167-180` | 100% |
| 按块遍历、保留块顺序（`TLK-E-14`） | `Vec<Block>` + 七类块，`Clone/PartialEq` | `api.rs:213-256` | 100% |
| 失败结构复用（`TLK-E-19`） | `ToolError`/`ToolErrorSource` 已公开，含 `source=Tool` | `crates/sc-tools/src/contract.rs:93-124` | 100% |
| 类型四值（`TLK-E-36`） | `KpType` 四变体 + `parse` 精确匹配 + `as_str` | `crates/sc-core/src/knowledge.rs:37-72` | 100% |
| 难度闭区间（`TLK-E-39`） | `Difficulty::new` 接受 `1..=5`，拒绝 0/6 | `knowledge.rs:74-100` | 100% |
| 字段上限（`TLK-E-44`） | `MAX_CANONICAL_NAME_CHARS`/`MAX_DEFINITION_CHARS`/`MAX_ALIASES`/`MAX_ALIAS_CHARS`/`MAX_QUOTE_CHARS` | `knowledge.rs:9-23` | 100% |
| 测试夹具定位（`TLK-E-51`） | `tests/support/mod.rs` 的 `fixtures_root()`/`read_fixture()` | `crates/sc-tools/tests/support/mod.rs:1-30` | 100% |
| 确定性证据辅助（`TLK-E-04`） | `support::debug_digest(&ToolOutcome)` 的 `Debug` 等价模式 | `support/mod.rs:90-92` | 75%（需为 `KpExtractOutcome` 新增同形辅助） |
| 入口可扩展（`TLK-E-11`） | `lib.rs` 既有 `mod` + `pub use` 结构 | `crates/sc-tools/src/lib.rs:5-18` | 100% |
| 骨架门禁已退出（`TLK-E-50`） | `sc-tools` 不在 `SKELETON_PHASE_CRATES` | `scripts/check_repo_hygiene.py:17` | 100% |
| 依赖边与零外依赖（`TLK-E-49`） | 5 条内部边、0 外部包，`sc-core`/`sc-parser` 已声明 | `crates/sc-tools/Cargo.toml:8-13` | 100% |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 入口导出 `kp_extract`（`TLK-E-11`） | `lib.rs` 仅导出 T-14 三工具与契约 | 无 `kp` 模块、无 T-15 符号 | 追加 `pub mod kp;` + `pub use kp::{...}`，保留原 3 行 `//!`（§2.1.2） |
| 测试支撑追加（`TLK-Q-12`） | `tests/support/mod.rs` 92 行，无 kp 辅助 | 缺文档构造器、`KpExtractOutcome` 摘要、JSON 子集读取 | 新增 `tests/support/kp.rs`；`mod.rs` 仅追加 `mod kp;` 1 行 |
| 归一能力（`TLK-E-20…26`） | `sc-core::text` 有 `fold_case`/`collapse_whitespace`/`trim`，但 `pub(crate)` | 语义接近但**跨 crate 不可复用**；且 T-15 需全半角与符号白名单 | 在 `src/kp/normalize.rs` 自实现等价归一；不声称复用；以 `tlk_norm_*` 约束语义（`TLK-G-03`） |
| 告警承载（`TLK-E-09`） | `ToolWarning{code: &'static str, detail}` | 码为字符串，无法保证 `kp.*` 封闭；T-15 需 7 码封闭 | 新增 `KpWarningCode` 枚举 + `KpExtractWarnings` 新类型（§2.3） |
| 结果承载（`TLK-Q-11`） | `ToolResult` 固定 9 字段、`ToolOutcome` 为 T-14 三工具服务 | 候选 8 字段与 `stats`/`warnings` 语义不同；扩 `ToolResult` 会破契约 | 新增 `KpExtractResult`/`KpExtractOutcome`，复用 `ToolError`（§2.3） |
| RT-04 金标（`TLK-E-51`） | `fixtures/` 无 `kp/`，只有解析金标 | 无法计算召回/精确/别名 | 实现期人工标注并冻结 `fixtures/kp/expected/*.json`（§2.6.4） |

### 1.1.3 需要新增的功能或接口

**A. 公共契约（无上游对应）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 选项类型 | 调用方 | `KpExtractOptions` | 三字段 + `Default`（50 / 2000 / true） | 无 |
| 候选类型 | 抽取内部 | `KpCandidate` | 恰 8 字段，无 ID/hash/模型字段 | `KpType`/`Difficulty` |
| 警告类型 | 抽取内部 | `KpExtractWarnings` | `KpWarningCode` 七码封闭、≤200、按码升序 | 无 |
| 结果类型 | 抽取内部 | `KpExtractResult` | 候选/警告/统计/截断标记 | 无 |
| 外层结果 | 抽取内部 | `KpExtractOutcome` | `Ok(Result) \| Err(ToolError)` 互斥 | `ToolError` |
| 契约版本 | — | `KP_EXTRACT_CONTRACT_VERSION` | 初始 `1`，与 `TOOL_CONTRACT_VERSION` 独立 | 无 |

**B. 归一与索引（新增）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 全半角统一 | `&str` | `String` | `U+FF01..=U+FF5E` → 半角；`U+3000` → 空格 | 无 |
| 大小写折叠 | `&str` | `String` | 逐 `char::to_lowercase`；无 locale/`ß→ss` | 无 |
| 空白折叠 | `&str` | `String` | 连续空白折一、去首尾 | 无 |
| 符号白名单 | `&str` | `String` | 保留字母数字与 `+ # . _ - / &`，其余标点转空格 | 无 |
| 截断定位 | `&str` + 字符上限 | `&str` | `char_indices()` 定位，禁止字节下标 | 无 |

**C. 候选识别、别名与合并（新增）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 五类信号扫描 | `&[Block]` | 候选草稿列表 | 一块至多一候选，块索引来自 `enumerate` | `Block` |
| 规范名生成 | 块 + 信号类型 | `String` | 五类固定规则（§2.4.2） | 无 |
| 定义生成 | 块 + 后续至多 3 块 | `String` | `Heading` 拼接后续；其余取标记后/下一块 | `Block` |
| 别名抽取 | 原始块文本 | `Vec<String>` | 括号/引导词/全大写缩写，归一前去重 | 无 |
| 同文档合并 | 候选草稿列表 | 候选列表 + 计数 | 归一规范名分组；最小索引、并集 | 归一 |

**D. 类型与难度（新增）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 类型映射 | 归一规范名 + 定义前缀 + 来源 | `KpType` + 信号 | 6 行短路表（§2.4.5） | `KpType` |
| 兜底可见 | 无类型证据 | `Concept` + `type_defaulted` | 同时追加 `kp.type_defaulted` | 无 |
| 难度判据 | 块/列表上下文/文本 | `Difficulty` + 信号 | 基础 2，四项 ±1，夹到 1–5（§2.4.6） | `Difficulty` |
| 非法值丢弃 | 规则表原始输出 | 丢弃 + 警告 | `KpType::parse`/`Difficulty::new` 失败即丢 | 域错误 |

**E. 测试支撑与金标（新增）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 文档构造器 | 块/文本/元数据 | `ParseDocument` | 仅内存合成，不写盘 | `sc-parser` 类型 |
| 结果摘要 | `&KpExtractOutcome` | `String` | `format!("{outcome:?}")` | 无 |
| JSON 子集读取 | 只读 `.json` 文本 | 金标条目 | 固定 6 槽位数组，无 `serde` | 无 |
| RT-04 金标 | 5 篇代理语料 | 24 条人工记录 | 人工标注后冻结，测试只读 | `fixtures/web/` |

## 1.2 存量功能详细分析

### 1.2.1 `ParseDocument` 与 `Block`

**接口契约**：`ParseDocument` 为拥有型值，字段全 `pub`；`blocks` 成功时 ≥1，`text` ≥1 字符且等于块按块间 `\n` 渲染；`Block` 七变体，`Heading.level ∈ 1..=6`，`CodeBlock.lang` 可选且 ≤32 字符，`ListItem.ordered` 为布尔。

**对 T-15 的约束**：
1. 只能**借用** `&ParseDocument`，不得 `clone` 整份文档；不得 `sort`/`retain`/改写任何块（`TLK-E-14`）。
2. 定义生成需要“后续至多 3 个非 `Heading` 块”，必须用 `blocks.get(i)`，不得索引越界。
3. `Quote`/`ListItem` 文本可能为空？解析器保证非 `CodeBlock` 块去空白后非空；T-15 仍按“去空白后为空则丢弃”防御。
4. `CodeBlock.lang` 为 `None` 时不作候选来源，**不猜语言**（`TLK-E-27`）。

### 1.2.2 `ToolError` / `ToolErrorSource`

**接口契约**：`code: &'static str`、`source: ToolErrorSource`、`detail: Option<String>`、`field: Option<String>`、`limit: Option<u64>`；T-14 已把 `source=Tool` 用于工具层参数错误。

**对 T-15 的约束**：
1. 失败码只允许 `parse.invalid_option`、`parse.empty_input`；不得出现 `tool.*`、`kp.*` 失败码（`TLK-E-19`）。
2. `detail` 必须 ≤32 个 Unicode 字符 + `…`；`field` ≤32；不得写正文/规范名全文。
3. `Err` 分支不得携带 `candidates`/`warnings`/`stats`（`TLK-E-43`）。

### 1.2.3 `KpType` / `Difficulty` 与上限常量

**接口契约**：`KpType::parse(&str)` 精确匹配四值（区分大小写），`as_str()` 为稳定名；`Difficulty::new(u8)` 只接受 `1..=5`，`value()` 取原始值；上限常量为 `pub const`。

**对 T-15 的约束**：
1. 输出字段直接用 `KpType`/`Difficulty`，非法值在类型层不可表示；不得新增 `Fact`/`Formula`。
2. 规范名/定义/别名/引用上限直接复用 `sc-core` 常量，**不复制数值**（`TLK-E-44`）。
3. 不调用 `Kp::try_new`/`Kp::validate`，不生成 `KpId`/`SourceId`/ULID/`content_hash`（`TLK-E-46/47`）。

### 1.2.4 归一能力的不可复用性

`sc-core::text` 为 `pub(crate)`（`lib.rs:11`），其 `fold_case`/`collapse_whitespace` 语义与 T-15 接近但不能跨 crate 调用。本方案在 `src/kp/normalize.rs` 自实现，且只用于**比较键**；输出保留原文。为降低“两套归一语义”风险：
1. `tlk_norm_*` 用成对等价、幂等 50 样本约束；
2. 归一公式在 §2.4.1 写死，规则表单点登记；
3. 不把归一结果写回 `ParseDocument.text`。

### 1.2.5 测试支撑、门禁与夹具

1. `tests/support/mod.rs` 已有 `fixtures_root()`；T-15 的 `support/kp.rs` 只调用它，不复制路径拼接逻辑。
2. `check_repo_hygiene.py:17` 已把 `sc-tools` 移出骨架期集合；新增 `src/kp/**` 不触发入口 15 行约束，脚本零 diff。
3. `fixtures/web/` 5 篇代理语料存在；`fixtures/kp/` 不存在，金标必须实现期新建并冻结。
4. 工作区 `unwrap_used = "deny"`；T-15 错误路径全部用 `match`/`if let`/`.get()`，不 `unwrap`/`expect`/`panic!`。

**存量约束清单（设计必须服从）**：
1. `sc-tools` 只能依赖 5 条内部边；T-15 不新增依赖、不改 `Cargo.toml`/`Cargo.lock`。
2. 不新增外部包 → 不使用 `serde`/`regex`/`jieba`/`sha2`。
3. `sc-tools` 入口不再受 15 行限制，但必须保留 3 行 `//!`（职责/组件/本 crate 不做）。
4. T-14 的 `ToolName`/`ToolArgs`/`ToolOutcome`/`ToolResult` 保持原样。
5. T-14 的 33 个 `tl_` 用例与 `tests/support/mod.rs` 既有符号不得改动（仅追加 1 行）。
6. 夹具只读；测试运行期不写任何文件。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩)" as UP
component "sc-tools\nkp_extract (T-15)" as K
component "sc-parser\nParseDocument" as P
component "sc-core\nKpType / Difficulty" as C
component "sc-tools\nToolError (T-14)" as E
UP --> K : document: &ParseDocument + &KpExtractOptions\n[同进程同步调用，每次 1 份文档]
K --> P : 只读 blocks/text/metadata/confidence/stats\n[不调用任何解析入口]
K --> C : KpType::parse / Difficulty::new\n[仅最终校验，不构造实体]
K --> E : 参数/空文档错误\n[parse.invalid_option / parse.empty_input]
K --> UP : KpExtractOutcome
note right of K : 零网络/零写盘/零模型/零分词\n无 ID/hash；候选必绑 block_index
@enduml
```

**通信协议与频率**：全部同进程函数调用，无 IPC、无序列化、无队列、无缓存。每次调用对上游解析器调用次数为 **0**（只消费已解析文档）；对 `sc-core` 仅做类型构造/校验。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "crates/sc-tools/src/kp" {
  [mod.rs\n公开类型 + 规则表\n(单一规则模块)] as M
  [normalize.rs\n归一/截断] as N
  [extract.rs\n入口/校验/扫描/合并/装配] as X
  [typemap.rs\n类型映射] as T
  [difficulty.rs\n难度判据] as D
}
[lib.rs\nmod kp + pub use] as L
L --> M
X --> N : 比较键
X --> T : 规范名+定义前缀
X --> D : 块/列表/文本
T --> M : 关键词表
D --> M : 判据表
N --> M : 符号白名单
@enduml
```

**模块清单与行数预算**（T-15 **新增**行；T-14 既有 595 行不计入）

| # | 文件（相对 `crates/sc-tools/`） | 动作 | 职责 | 预算（行） |
| --- | --- | --- | --- | --- |
| M-1 | `src/lib.rs` | **追加 4 行** | `pub mod kp;` + `pub use kp::{...}`；保留原 3 行 `//!` | +4 |
| M-2 | `src/kp/mod.rs` | 新增 | 公开类型（选项/候选/警告/统计/结果/外层/信号/警告码）+ `pub mod rules` 单一规则表 + 常量 | 155 |
| M-3 | `src/kp/normalize.rs` | 新增 | 全半角、大小写、空白、符号白名单、字符边界截断 | 50 |
| M-4 | `src/kp/extract.rs` | 新增 | 入口、校验顺序、五类扫描、规范名/定义/别名、合并、字段降级、统计/警告装配 | 160 |
| M-5 | `src/kp/typemap.rs` | 新增 | 6 行类型短路表 + `type_defaulted` + 非法类型丢弃 | 40 |
| M-6 | `src/kp/difficulty.rs` | 新增 | 基础 2 + 四项调整 + 夹取 + 非法难度丢弃 | 30 |
| **合计（T-15 新增 src）** | | | | **439 ≤ 450** |

**性能落点**（`TLK-E-01` p95 ≤ 30 ms）：单次线性扫描 `blocks`（≤400）；每块文本扫描窗口 ≤2 000 字符；规范名定位最多看 201 字符；不整篇归一、不复制 `document.text`、不排序全量候选（生成顺序即块索引升序）。

### 2.1.3 实现设计文档

#### （a）无状态、幂等、单次调用

```plantuml
@startuml
[*] --> Checked : kp_extract(document, options)
Checked --> Rejected : 选项越界 / 空文档
Checked --> Scanned : 校验通过
Scanned --> NoCandidate : 0 条结构信号
Scanned --> Built : ≥1 条候选草稿
Built --> Merged : 合并/字段降级
Merged --> Assembled : 截断 + 统计 + 警告排序
NoCandidate --> [*] : Ok(空 + kp.no_candidate)
Assembled --> [*] : Ok(KpExtractResult)
Rejected --> [*] : Err(ToolError)
note bottom of Scanned
  无重试 / 无超时 / 无时钟 / 无全局状态
  候选顺序 = 块索引升序
end note
@enduml
```

1. **无状态**：无 `static mut`/`OnceLock`/`lazy_static`/全局 `RefCell`；所有结构局部构造。
2. **幂等**：同文档 + 同选项 → `Debug` 逐字节相同（候选、别名、信号、警告、统计）。
3. **不产生部分输出**：`Err` 只构造 `ToolError`，不携带任何候选/统计。
4. **不读时钟**：业务路径无 `Instant::now`/`SystemTime::now`；计时仅在 `tlk_perf_*` 测试内。

#### （b）校验顺序（契约的一部分）

| 序 | 检查 | 失败码 | `source` | `field` | `limit` | 备注 |
| --- | --- | --- | --- | --- | --- | --- |
| V-1 | `max_candidates ∈ 1..=200` | `parse.invalid_option` | `Tool` | `max_candidates` | `200` | 0/201/`usize::MAX` 同码 |
| V-2 | `max_quote_chars ∈ 1..=2_000` | `parse.invalid_option` | `Tool` | `max_quote_chars` | `2000` | 复用 `MAX_QUOTE_CHARS` |
| V-3 | `merge_duplicates` 为布尔 | — | — | — | — | Rust `bool` 在类型层保证；无运行期分支 |
| V-4 | `blocks` 非空且 `text.trim()` 非空 | `parse.empty_input` | `Tool` | `None` | `None` | `detail="empty_document"` |

**短路规则**：V-1 → V-2 → V-4；同一输入同时越界且空文档时返回 `parse.invalid_option`。V-1/V-2 失败时**不进入** `blocks.iter()`，故 `blocks_examined=0`（`Err` 不携带统计，以“入口提前返回”与测试断言取证）。

> **Rust 类型面说明**：`KpExtractOptions` 是具名结构体，未登记字段与类型错误在**编译期**被拒；运行期只可能越界。因此 `TLK-E-15` 的“未登记字段/类型错误”以类型层保证，测试用 8 组越界/组合值覆盖。

#### （c）候选扫描顺序

1. 按 `document.blocks.iter().enumerate()` 顺序遍历；**一块至多产出一条候选草稿**（避免单块爆炸）。
2. 块类型到信号：
   - `Heading{level,..}` → 候选来源；`level ∈ {1,2}` 追加 `heading_level_1/2` 信号；
   - `Paragraph` → 仅当命中定义句式时产候选，追加 `definition_pattern`；
   - `ListItem{..}` → 候选来源，追加 `list_item`；
   - `Quote{..}` → 候选来源，追加 `quote_block`；
   - `CodeBlock{lang: Some(..),..}` → 候选来源，追加 `code_block`；
   - `CodeBlock{lang: None}`/`Footnote`/`TableRow` → 不产候选。
3. 规范名/定义/别名/引用均基于**该块原文**；定义需要邻接块时只“向后看至多 3 块”，遇到任意 `Heading` 停止。
4. 候选草稿携带 `block_index`（`enumerate` 下标）、`source_signal`、`list_run_len`（连续 `ListItem` 长度）。
5. 合并、字段降级、候选数截断、警告排序、统计装配按 §2.4.4/§2.4.7/§2.4.8 执行。

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 分类 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `kp_extract` | 抽取入口 | 稳定（`KP_EXTRACT_CONTRACT_VERSION=1`） | 唯一公开入口；同步、无副作用 |
| `KpExtractOptions` | 值类型 | 稳定 | 三字段；新增字段须可选且有默认值 |
| `KpCandidate` | 值类型 | 稳定 | 恰 8 字段；新增字段须可选 |
| `KpExtractWarnings`/`KpExtractWarning`/`KpWarningCode` | 值类型 | 稳定 | `kp.*` 七码封闭 |
| `KpExtractResult`/`KpExtractStats`/`KpExtractOutcome` | 值类型 | 稳定 | 结果/错误互斥 |
| `KpSignal` | 值类型 | 稳定 | 9 个封闭判定信号 |
| `kp::rules::*` | 规则表 | 稳定（只读） | 单一规则模块；测试可一次读全 |
| `kp_extract_validate_outputs`/`kp_extract_validate_index` | **测试缝（`#[doc(hidden)]`）** | 不稳定 | 仅供 `tlk_` 用例验证“非法值/越界丢弃”分支；正常路径不调用 |

**版本与变更策略**：新增**可选**字段/选项 → 保持 `KP_EXTRACT_CONTRACT_VERSION` 并登记默认值；删除字段、改字段语义、改 5 类信号/6 行类型表/难度公式 → 升主版本并回写 `spec.md`。`KpExtractOutcome` 不设 `#[non_exhaustive]`：穷尽 `match` 是契约护栏。

### 2.2.2 接口清单

```rust
pub const KP_EXTRACT_CONTRACT_VERSION: u32 = 1;
pub const DEFAULT_MAX_CANDIDATES: usize = 50;
pub const DEFAULT_MAX_QUOTE_CHARS: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KpExtractOptions {
    pub max_candidates: usize,   // 1..=200，默认 50
    pub max_quote_chars: usize,  // 1..=2000，默认 2000
    pub merge_duplicates: bool,  // 默认 true
}
impl Default for KpExtractOptions { /* 50 / 2000 / true */ }

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KpSignal {
    CodeBlock,
    DefinitionPattern,
    DifficultyBoost,
    DifficultyReduce,
    HeadingLevel1,
    HeadingLevel2,
    ListItem,
    QuoteBlock,
    TypeDefaulted,
}
impl KpSignal { pub fn as_str(self) -> &'static str; }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpCandidate {
    pub canonical_name: String,
    pub aliases: Vec<String>,
    pub kp_type: sc_core::knowledge::KpType,
    pub difficulty: sc_core::knowledge::Difficulty,
    pub definition: String,
    pub quote: String,
    pub block_index: usize,
    pub signals: Vec<KpSignal>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum KpWarningCode {
    CandidateLimit,
    FieldDropped,
    InvalidDifficulty,
    InvalidType,
    NoCandidate,
    TypeDefaulted,
    WarningLimit,
}
impl KpWarningCode { pub fn as_str(self) -> &'static str; }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractWarning {
    pub code: KpWarningCode,
    pub detail: Option<String>, // Some 时 ≤32 + '…'
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractWarnings { /* private items: Vec<KpExtractWarning> */ }
impl KpExtractWarnings {
    pub fn items(&self) -> &[KpExtractWarning];
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractStats {
    pub blocks_examined: usize,
    pub candidates_out: usize,
    pub candidates_dropped: usize,
    pub aliases_out: usize,
    pub duplicates_merged: usize,
    pub chars_in: usize,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KpExtractResult {
    pub candidates: Vec<KpCandidate>,
    pub warnings: KpExtractWarnings,
    pub stats: KpExtractStats,
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KpExtractOutcome {
    Ok(KpExtractResult),
    Err(ToolError),
}

/// 知识点抽取：只读消费已解析文档，返回确定性候选。
///
/// - 副作用：无（不写盘、不联网、不调模型、不生成 ID/hash）。
/// - 幂等：是（同文档同选项逐字节相同）。
/// - 失败部分输出：无（Err 不携带候选/统计）。
/// - 全局状态：不持有。
pub fn kp_extract(document: &ParseDocument, options: &KpExtractOptions) -> KpExtractOutcome;

#[doc(hidden)]
pub fn kp_extract_validate_outputs(
    raw_type: &str,
    raw_difficulty: u8,
) -> Result<(sc_core::knowledge::KpType, sc_core::knowledge::Difficulty), KpWarningCode>;

#[doc(hidden)]
pub fn kp_extract_validate_index(
    blocks_len: usize,
    block_index: usize,
) -> Result<(), KpWarningCode>;
```

**接口语义**：

| 项 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- |
| `kp_extract` | 选项合法；文档非空 | `Ok`：候选按 `block_index` 升序、别名按归一键升序、信号按 `as_str` 升序、警告按码升序 | V-1/V-2 → `parse.invalid_option`；V-4 → `parse.empty_input` |
| `KpExtractOptions::default` | — | `{50, 2000, true}` | — |
| `KpExtractWarnings::items` | — | 只读切片，长度 ≤200 | — |
| `kp_extract_validate_outputs` | 测试缝 | 合法 → `Ok((KpType, Difficulty))`；非法 → `Err(InvalidType/InvalidDifficulty)` | 不产生 `ToolError` |
| `kp_extract_validate_index` | 测试缝 | `index < len` → `Ok(())`；否则 `Err(FieldDropped)` | 不产生 `ToolError` |

**调用形态**：`sc_tools::kp_extract(&document, &KpExtractOptions::default())`。

## 2.3 数据模型

### 2.3.1 设计目标

1. 结果与错误在类型层互斥；`Err` 不携带候选/统计。
2. 候选字段封闭为 8 项；非法类型/难度不可表示。
3. 警告码封闭为 7 个 `kp.*`；不会出现 `tool.*`/`ingest.*`。
4. 统计可复算：`occurrences = candidates_out + candidates_dropped + duplicates_merged`。
5. 所有值在单次调用内构造/释放；无全局状态、无持久化。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0
class KpExtractOutcome <<enum>> {
  Ok(KpExtractResult)
  Err(ToolError)
}
class KpExtractResult {
  candidates: Vec<KpCandidate>
  warnings: KpExtractWarnings
  stats: KpExtractStats
  truncated: bool
}
class KpCandidate {
  canonical_name: String
  aliases: Vec<String>
  kp_type: KpType
  difficulty: Difficulty
  definition: String
  quote: String
  block_index: usize
  signals: Vec<KpSignal>
}
class KpExtractWarnings {
  items: Vec<KpExtractWarning>
}
class KpExtractWarning {
  code: KpWarningCode
  detail: Option<String>
}
class KpExtractStats {
  blocks_examined: usize
  candidates_out: usize
  candidates_dropped: usize
  aliases_out: usize
  duplicates_merged: usize
  chars_in: usize
}
KpExtractOutcome --> KpExtractResult : Ok 1
KpExtractOutcome --> ToolError : Err 1
KpExtractResult *-- "0..*" KpCandidate
KpExtractResult *-- "1" KpExtractWarnings
KpExtractResult *-- "1" KpExtractStats
KpExtractWarnings *-- "0..*" KpExtractWarning
@enduml
```

| 结构 | 字段 | 取值/来源 | 约束 |
| --- | --- | --- | --- |
| `KpExtractOptions` | `max_candidates`/`max_quote_chars`/`merge_duplicates` | 调用方或 `Default` | 1..=200 / 1..=2000 / bool |
| `KpCandidate.canonical_name` | 原文主题短语 | 五类规则（§2.4.2） | 去首尾空白 1–200；归一后非空 |
| `KpCandidate.aliases` | 原文别名 | 三来源（§2.4.3） | ≤20 项；每项 1–100；归一后升序且不等于规范名 |
| `KpCandidate.kp_type` | `KpType` 四值 | 6 行映射（§2.4.5） | 精确大小写 |
| `KpCandidate.difficulty` | `Difficulty` | 公式（§2.4.6） | 1..=5 |
| `KpCandidate.definition` | 定义文本 | 规则（§2.4.2） | 去空白 1–4000；超限截断 |
| `KpCandidate.quote` | 候选块原文 | 该块文本 | 1–`max_quote_chars`；超限截断 |
| `KpCandidate.block_index` | 0 基块下标 | `enumerate`/合并最小值 | `< blocks.len()` |
| `KpCandidate.signals` | 9 个封闭标签 | 来源/类型/难度 | 去重、按 `as_str` 升序、0–9 项 |
| `KpExtractWarning.code` | `KpWarningCode` | 7 码 | 只在 `warnings` 出现，绝不出现在 `Err` |
| `KpExtractWarning.detail` | 固定短语/字段名 | 生成点 | ≤32 + `…` |
| `KpExtractStats` | 6 个计数 | 装配点 | 无时间字段、无正文 |
| `KpExtractResult.truncated` | 布尔 | 候选/字段/警告截断 | 三类截断任一为真 |

> `signals` 的封闭集合恰为 9 个变体；需求 §6.2-8 写“0–8 项”是早期计数，实际最多 9 项。本方案以 `KpSignal` 变体为准，登记为口径差（不影响 `kp.*`/字段封闭）。

## 2.4 规则与可复算口径（规则词表 59 项 ≤64）

### 2.4.1 归一（比较键，不改变输出）

**公式与顺序**（严格按序执行）：

```
N(s) = trim(collapse(keep(lower(collapse(fold(fullwidth(s)))))))
```

1. **全半角**：`U+FF01..=U+FF5E` 逐字符减 `0xFEE0`；`U+3000` → `U+0020`；不做全量 NFKC、不做形近字转换。
2. **大小写**：逐 `char::to_lowercase`；不处理 locale，不做 `ß→ss`。
3. **空白折叠**：Unicode White_Space（含 NBSP、全角空格）连续段 → 单个半角空格；去首尾。
4. **符号白名单**：保留 `char::is_alphanumeric()` 与 `KEEP_SYMBOLS = ['+','#','.','_','-','/','&']`；其余字符转单个空格。
5. **再次折叠 + 去首尾**：保证 `N(N(s)) == N(s)`。

**别名先于归一**：括号注记、引导词、全大写缩写在**原始文本**上抽取，避免 `（）` 被转空格后丢失（`TLK-E-24`）。

**截断**：`truncate_chars(s, n)` 用 `char_indices().nth(n)` 定位第 `n` 个字符的起始字节，取 `&s[..offset]`；**禁止** `&s[..n]`、`s.as_bytes()[..n]`、`String::truncate(n)`。组合符/ZWJ 可能被切在标量边界，统计按 `char` 计，不声称字素完整。

### 2.4.2 五类来源与规范名/定义/引用

| 来源 | 规范名 | 定义 | 引用 |
| --- | --- | --- | --- |
| `Heading` | 整块文本 | 后续至多 3 个非 `Heading` 块拼接（块间单空格）；遇任意 `Heading` 停止；为空则丢弃候选 | 该 `Heading` 文本 |
| 定义句式（仅 `Paragraph`） | 句首主语，截止到**最早**出现的谓词（同起点取最长谓词） | 谓词后文本；为空则取下一非 `Heading` 块；仍为空则丢弃 | 该 `Paragraph` 文本 |
| `ListItem` | 首句到最早 `：`/`:`/`，`/`。`/`(` 前 | 该标记后文本；为空则取下一非 `Heading` 块；仍为空则用整项文本 | 该 `ListItem` 文本 |
| `Quote` | 首句（`。！？.!?` 最早者前） | 该句号后文本；为空则取下一非 `Heading` 块；仍为空则用整段文本 | 该 `Quote` 文本 |
| `CodeBlock(lang=Some)` | `lang` 去空白 | 代码块正文 | 该 `CodeBlock` 文本 |

**定义句式谓词表（最长优先，8 项）**：`is defined as`、`指的是`、`定义为`、`是指`、`称为`、`means`、`指`、`是`。匹配位置取所有命中中的最小字节起点；同起点取最长谓词，避免 `是指` 被 `是` 截断。ASCII 谓词大小写不敏感。

**规范名后处理**：去首尾空白；字符数 `1..=200`；若 `N(canonical)` 为空或字符数 >200 → **丢弃候选**（不截断冒充），追加 `kp.field_dropped`（`detail="canonical"`），`candidates_dropped += 1`。

**引用后处理**：取该块原文去首尾空白；为空 → 丢弃候选；字符数 > `max_quote_chars` → 从 `char` 边界截断到 `max_quote_chars`，`truncated=true`。引用必须来自 `block_index` 指向的块（定义可来自邻块，引用不来自邻块）。

**定义后处理**：去首尾空白；为空 → 丢弃候选（`detail="definition"`）；字符数 >4 000 → 截断到 4 000，`truncated=true`。

### 2.4.3 别名三来源

| 序 | 来源 | 识别规则 | 终止/上限 |
| --- | --- | --- | --- |
| A-1 | 成对括号注记 | 原文中成对 `(...)`/`（...）`，取括号内文本 | 不嵌套；内容 1–100 字符 |
| A-2 | 引导词后短语 | `aka`/`又称`/`简称`/`亦称`/`即`/`英文为`/`also known as` 后的短语（ASCII 引导词大小写不敏感） | 到 `，,。.；;：:、！!？?）)` 或文本尾；1–100 字符 |
| A-3 | 全大写缩写 | 连续 ≥2 个 ASCII 大写字母的 run（前后非大写字母为边界） | 1–100 字符 |

**抽取顺序与去重**：A-1 → A-2 → A-3，各来源内按左到右；每条候选只看**候选块原文**与“定义所用邻块原文”（最多 2 块，扫描窗口 2 000 字符）。别名按 `N(alias)` 去重；若 `N(alias) == N(canonical)` 或与已保留别名相同 → 丢弃。保留前 20 项；单项 >100 或超 20 → 丢弃超出项，`truncated=true`，追加 `kp.field_dropped`（`detail="aliases"`）。

**输出顺序**：别名保留原文（去首尾空白），最终按 `N(alias)` 升序；归一键相同已被去重，故无并列。

### 2.4.4 同文档合并

1. 分组键 `K = N(canonical_name)`；只在一份文档内分组，不比 `content_hash`、不比跨文档候选。
2. `merge_duplicates=true`：每组保留**最小 `block_index`** 的候选作为主记录：
   - `canonical_name`：主记录原文；
   - `kp_type`/`difficulty`：主记录值；
   - `definition`/`quote`：主记录值；
   - `aliases`：组内并集，按 `N` 排序去重；
   - `signals`：组内并集，按 `as_str` 升序去重；
   - `block_index`：组内最小值；
   - `duplicates_merged += 组大小 - 1`。
3. `merge_duplicates=false`：不分组，每条草稿独立输出（仍按块索引升序）。
4. 不合并语义近义（`深度学习` 与 `Deep Learning` 不合并），不做同义/近义词判断。

### 2.4.5 类型映射（6 行，短路）

**输入 haystack**：`H = N(canonical_name) + " " + truncate_chars(N(definition), 200)`；关键词用子串匹配。按行序短路，先命中先返回。

| 序 | 条件 | 输出 | 信号 | 例子（2/行） |
| --- | --- | --- | --- | --- |
| T-1 | `H` 含 `案例/示例/例子/实战/复盘` | `Case` | 无额外 | 案例复盘 / 示例讲解 |
| T-2 | `H` 含 `方法/步骤/流程/算法/如何/教程` | `Method` | 无额外 | 操作步骤 / 算法流程 |
| T-3 | `H` 含 `工具/软件/库/框架/命令/平台/产品` | `Tool` | 无额外 | 开源框架 / 命令行工具 |
| T-4 | 来源为带 `lang` 的 `CodeBlock` | `Tool` | `code_block` | python / rust |
| T-5 | 来源为定义句式（无关键词） | `Concept` | `definition_pattern` | “X 是指 Y” |
| T-6 | 其余（无类型证据） | `Concept` | `type_defaulted` + 1 条 `kp.type_defaulted` | 普通标题 / 引用 |

**优先级**：T-1 > T-2 > T-3 > T-4 > T-5 > T-6（与需求异常场景 `Case>Method>Tool>Concept` 一致）。T-3 与 T-4 都输出 `Tool`，但 T-3 优先；T-5 的定义句式视为“概念证据”，**不**追加兜底警告；T-6 必须可见兜底。

**非法类型丢弃**：`typemap` 先产出原始类型字符串，再调用 `KpType::parse`；失败则丢弃候选、`candidates_dropped += 1`、追加 `kp.invalid_type`（`detail` 为原始值截断 ≤32）。规则表本身封闭，该分支为防御性；测试通过 `kp_extract_validate_outputs` 注入 `"Fact"`/`"concept"` 验证。

### 2.4.6 难度判据（可复算）

**公式**：

```
d = 2
+1 if source is Heading with level in {1,2}
+1 if candidate block is CodeBlock OR raw block text contains any FORMULA_MARKER
+1 if candidate block is ListItem and its contiguous ListItem run length >= 3
+1 if first matching difficulty term is a BOOST term
-1 if first matching difficulty term is a REDUCE term
difficulty = clamp(d, 1, 5)
```

**判据表**：

| 项 | 取值 | 信号 |
| --- | --- | --- |
| 基础 | 2 | — |
| 标题层级 | `Heading.level 1/2` +1 | `heading_level_1`/`heading_level_2` |
| 代码/公式 | `CodeBlock` 或原文含 `$ = ∑ ∫ √ ≈ ≠ ≤ ≥` 任一 +1 | `code_block`（公式标记不额外加信号） |
| 列表规模 | 连续 `ListItem ≥3` +1 | `list_item` |
| 提升词 | `进阶/高级/深入/复杂/难` 首次命中 +1 | `difficulty_boost` |
| 降低词 | `入门/基础/简单/概述/科普` 首次命中 -1 | `difficulty_reduce` |

**首次命中规则**：在 `N(canonical) + " " + N(definition)` 中按字节位置找所有提升/降低词的最早出现；同位置按表序（提升词先）；**只应用一次**，不累加。`入门` 与 `深入` 同时出现时，文本中先出现者决定方向（需求异常场景②）。

**信号说明**：结构因素由 `heading_level_*`/`code_block`/`list_item` 记录；`difficulty_boost`/`difficulty_reduce` 只记录词表调整。信号不参与二次计算，只在装配时去重排序。

**6 组复算样例**（实现测试逐条相等）：

| 组 | 输入特征 | 期望 |
| --- | --- | --- |
| G1 | 普通定义段落，无因素 | 2 |
| G2 | `Heading.level=1` | 3 |
| G3 | `Heading.level=2` + 原文含 `$` | 4 |
| G4 | `ListItem` 连续 3 项 + 原文含 `$` + `进阶` | 5 |
| G5 | 普通段落含 `入门`（且 `深入` 在后） | 1 |
| G6 | `Heading.level=2` + `基础` | 2 |

**非法难度丢弃**：`Difficulty::new` 失败 → 丢弃候选、追加 `kp.invalid_difficulty`；测试注入 `0`/`6`。

### 2.4.7 上限、丢弃与截断

| 字段/集合 | 上限 | 超限行为 | 警告/标记 |
| --- | --- | --- | --- |
| `canonical_name` | 200（`sc-core`） | 丢弃候选（不截断） | `kp.field_dropped` + `candidates_dropped++` |
| 归一规范名为空 | — | 丢弃候选 | `kp.field_dropped` |
| `definition` | 4 000 | 字符边界截断 | `truncated=true` |
| `quote` | `max_quote_chars`（≤2 000） | 字符边界截断 | `truncated=true` |
| `aliases` | 20 项 / 每项 100 | 丢弃超出项 | `truncated=true` + `kp.field_dropped` |
| 候选数 | `max_candidates`（≤200） | 按 `block_index` 升序保留前 N | `truncated=true` + `kp.candidate_limit` |
| 警告数 | 200 | 保留前 199 + `kp.warning_limit` | `truncated=true` |
| 非法类型/难度 | — | 丢弃候选 | `kp.invalid_type`/`kp.invalid_difficulty` |
| `block_index` 越界（防御） | `< blocks.len()` | 丢弃候选 | `kp.field_dropped`（`detail="block_index"`） |

**统计不变量**：令 `occurrences` 为合并前候选草稿数，则

```
occurrences = candidates_out + candidates_dropped + duplicates_merged
aliases_out = Σ output_candidates[i].aliases.len()
chars_in    = document.text.chars().count()
blocks_examined = document.blocks.len()
```

候选数截断导致的“未输出”计入 `candidates_dropped`；`duplicates_merged` 只计合并消除的重复。

### 2.4.8 警告码、排序与降级语义

**警告码（7 个，封闭）**：`kp.candidate_limit`、`kp.field_dropped`、`kp.invalid_difficulty`、`kp.invalid_type`、`kp.no_candidate`、`kp.type_defaulted`、`kp.warning_limit`。`KpWarningCode` 变体声明顺序即 `as_str()` 字典序，便于稳定排序。

| 场景 | 结果 | 警告 |
| --- | --- | --- |
| 空 `blocks` 或 `text` 去空白为空 | `Err(parse.empty_input)` | 无（`Err` 不携带 warnings） |
| 选项越界 | `Err(parse.invalid_option)` | 无 |
| 文档非空、0 条结构信号 | `Ok` 空候选、`candidates_out=0` | 恰 1 条 `kp.no_candidate` |
| 有候选但全部被字段规则丢弃 | `Ok` 空候选、`candidates_dropped=N` | 逐次 `kp.field_dropped`/`kp.invalid_*`；**不**补 `kp.no_candidate` |
| 类型无证据 | `Concept` | 每条 1 条 `kp.type_defaulted`（`detail=None`） |
| 候选数超限 | 前 N 条 | 1 条 `kp.candidate_limit` |
| 警告超 200 | 前 199 + limit | 1 条 `kp.warning_limit` |

**排序**：警告先按 `KpWarningCode` 升序（同码保持产生顺序，稳定排序）；超过 200 时先截到 199、再追加 `kp.warning_limit`（该码字典序最后，顺序仍成立）。`Err.detail` 用固定的 `empty_document`/字段名，字符数 ≤32 + `…`。

## 2.5 与 T-14 的集成

**结论：不把 `kp_extract` 加入 `ToolName`/`ToolArgs`/`invoke`。** 登记如下：

| 项 | 结论 | 理由 | 后续归属 |
| --- | --- | --- | --- |
| `ToolName` | 不新增 `KpExtract` 变体 | `ToolName` 是公开穷尽枚举；新增变体会让 T-14 调用方 `match` 编译失败，需升 `TOOL_CONTRACT_VERSION` 主版本并改 T-14 规格（越界） | T-20 注册表 |
| `ToolArgs` | 不新增变体 | `KpExtract` 入参是 `&ParseDocument`，与 `ToolArgs` 的“借用字节/元信息”形态不同；放入会导致 `ToolArgs` 语义混杂 | T-20 适配层 |
| `invoke` | 不分派 `kp_extract` | `invoke` 返回 `ToolOutcome`，`kp_extract` 返回 `KpExtractOutcome`；强转需破坏 `ToolResult` 9 字段契约（`TLK-Q-11`） | T-20 适配层 |
| 公开入口 | `sc_tools::kp_extract` + `sc_tools::kp::*` | 独立函数入口，零改 T-14 三工具与 `ToolResult` | T-20 直接调用/注册 |
| 契约版本 | `KP_EXTRACT_CONTRACT_VERSION = 1` | 与 `TOOL_CONTRACT_VERSION` 独立；新增可选字段不升主版本 | 本文档 |
| `lib.rs` | 追加 `pub mod kp;` + `pub use` | 不触碰 `ToolName`/`ToolArgs`/`invoke`/`ToolResult` | T-15 |

**兼容性**：T-14 的 `tl_` 33 例、`ToolOutcome`、`ToolResult` 9 字段、`TOOL_CONTRACT_VERSION=1` 均不变；T-20 可在自己的注册表中把 `"kp_extract"` 映射到本入口，并在适配层把 `KpExtractOutcome` 投影为 Agent 需要的形状。

## 2.6 测试设计

### 2.6.1 测试文件与预算（`tests` 新增合计 **396 ≤ 400**；用例 **29 ≥ 20**）

| # | 文件 | 职责 | 预算（行） | 用例数 |
| --- | --- | --- | --- | --- |
| T-1 | `tests/support/kp.rs` | 文档构造器（七类块）、`kp_digest`、JSON 子集读取、连续列表构造 | 65 | — |
| T-2 | `tests/tlk_args.rs` | 8 组选项越界 + 2 组空文档 | 30 | 2 |
| T-3 | `tests/tlk_norm.rs` | 全半角、大小写/空白、符号白名单（别名先抽）、幂等 50 | 34 | 4 |
| T-4 | `tests/tlk_candidate.rs` | 5 类来源、规范名 5 类、别名三来源、块索引/引用 | 42 | 4 |
| T-5 | `tests/tlk_merge.rs` | 同文档合并开/关、跨文档不合并、别名胜出 | 28 | 2 |
| T-6 | `tests/tlk_type.rs` | 4/4 封闭、6 行映射 12/12、兜底可见、非法 2 组 | 32 | 3 |
| T-7 | `tests/tlk_difficulty.rs` | 1–5、6 组复算、非法 0/6 | 24 | 2 |
| T-8 | `tests/tlk_degrade.rs` | 无候选 `Ok`、字段超限、截断统计、1000 组不 panic | 36 | 4 |
| T-9 | `tests/tlk_outcome.rs` | `Err` 互斥、`detail≤33`、候选 8 字段穷尽解构 | 22 | 2 |
| T-10 | `tests/tlk_determinism.rs` | 100 次逐字节、8 线程一致 | 22 | 2 |
| T-11 | `tests/tlk_rt04.rs` | 5 篇结构断言、金标召回/精确/别名 | 38 | 2 |
| T-12 | `tests/tlk_perf.rs` | p95 ≤30、峰值额外内存 ≤4 MiB（`#[ignore]`） | 22 | 2 |
| — | `tests/support/mod.rs` | **仅追加 `mod kp;` 1 行** | +1 | — |
| **合计** | | | **396** | **29** |

**前缀与隔离**：全部用例 `tlk_<能力>_<场景>`；过滤 `cargo test -p sc-tools tlk_`；不改 `tl_`/`sc3_`/`sc4_`/`si_`/`im_` 任何用例；不改 T-14 的 33 例。

### 2.6.2 用例分配

| 验收 | 用例 | 断言要点 |
| --- | --- | --- |
| `TLK-A-02` | `tlk_args_option_bounds_rejected` | 8 组越界/组合全部 `parse.invalid_option` + 字段名；`tlk_args_empty_document_rejected` 覆盖 `blocks=[]` 与 `text=" \n\t"` |
| `TLK-A-03` | `tlk_norm_fullwidth_halfwidth`、`tlk_norm_case_whitespace`、`tlk_norm_symbol_whitelist`、`tlk_norm_idempotent_50` | 成对等价、`C++/C#/node.js/A/B/R&D` 5/5、幂等 50/50 |
| `TLK-A-04` | `tlk_candidate_five_sources`、`tlk_candidate_canonical_rules`、`tlk_candidate_alias_signals`、`tlk_candidate_block_index_quote` | 5 类各 2 例；规范名 5/5；别名 6/6；`block_index < len` 100% |
| `TLK-A-05` | `tlk_merge_same_document`、`tlk_merge_disabled_no_cross` | 3 处 → 1 条、`duplicates_merged=2`；`false` → 3 条；两次调用互不影响 |
| `TLK-A-06` | `tlk_type_closed_mapping`、`tlk_type_defaulted_visible`、`tlk_type_invalid_dropped`、`tlk_difficulty_range_rules`、`tlk_difficulty_invalid_dropped` | 4/4、12/12、兜底警告、1–5、6/6、4/4 丢弃 |
| `TLK-A-07` | `tlk_outcome_err_exclusive`、`tlk_outcome_fields_closed_eight` | `Err` 无候选；8 字段穷尽解构；码 ⊆ `parse.*` |
| `TLK-A-08` | `tlk_degrade_no_candidate_ok`、`tlk_degrade_field_limits`、`tlk_degrade_truncation_stats`、`tlk_degrade_no_panic_matrix` | 7 类降级逐条；`detail≤33`；1000 组 `panic_count=0` |
| `TLK-A-09` | `tlk_determinism_100_runs`、`tlk_determinism_8_threads` | `runs=100 identical=true`；8 线程一致且无 panic |
| `TLK-A-10` | `tlk_perf_p95_budget`、`tlk_perf_no_second_buffer`（均 `#[ignore]`） | `p95_ms≤30`、`peak_extra_mib≤4`、`oom=false` |
| `TLK-A-11` | 静态 | `--list` 计数 29；`src 439`/`tests 396`；夹具运行期无新增 |
| `TLK-A-12` | 静态 | `fmt`/`clippy` 退出 0；`verify_deps` `unlisted=0 stale=0`；`checked=6`；四条检索 0 |

### 2.6.3 测试支撑 `tests/support/kp.rs`

1. `doc_from_blocks(Vec<Block>) -> ParseDocument`：文本按块间 `\n` 渲染；`metadata.title` 固定 `"t"`；`confidence=80`；`warnings=[]`；`stats` 用 `Default`/零值填充（T-15 不读上游 `stats` 字段，仅读 `blocks`/`text`）。
2. 块构造器：`h(level, text)`、`p(text)`、`li(text)`、`q(text)`、`code(Some(lang), text)`、`code(None, text)`；不写盘、不联网。
3. `kp_digest(&KpExtractOutcome) -> String`：`format!("{outcome:?}")`，用于 100 次/并发逐字节比较；不引 `sha2`、不自写 sha256。
4. **JSON 子集读取**：金标为“数组套数组、固定 6 槽位”：
   `["canonical_name", ["别名1","别名2"], "Concept", 3, 12, "引用前缀"]`。
   仅支持 `\"`/`\\` 转义、整数、字符串数组、顶层数组；无对象/浮点/null；解析失败即测试失败。不引 `serde`。
5. 连续列表构造：`li_run(n, text)` 返回 n 个 `ListItem`，用于难度 `list_item` 判据。

### 2.6.4 RT-04 验收（5 篇 + ≥20 条金标）

**语料**：`fixtures/web/{tech_blog, indie_blog, media_column, forum_qna, wiki_entry}.html` 5 篇；由 `sc_parser::pipeline::parse` 现算，**不使用** `ToolResult`。

**金标**：`fixtures/kp/expected/<name>.json` 5 份，实现期人工标注后冻结，**测试只读、不得生成/修改**；每份 4–6 条，合计 **24 条 ≥20**。字段：`canonical_name`、`aliases`、`kp_type`、`difficulty`、`block_index`、`quote_prefix`。金标创建是“一次性人工交付物”，不属于测试运行期写盘。

| 口径 | 计算 | 门槛 |
| --- | --- | --- |
| 每篇 3–15 个 | `candidates_out ∈ 3..=15` | `per_doc_in_range=5/5` |
| 规范名非空 | 全部 `canonical_name` 非空 | `empty_canonical=0` |
| 类型在枚举 | 全部 `KpType` 四值 | `unknown_type=0` |
| 同文档无重复 | 归一规范名唯一；别名 ≠ 规范名 | `dup_in_doc=0` |
| 召回 | 微平均：命中金标数 / 金标总数；命中 = `N(canonical)` 相等或命中输出别名 | `recall ≥ 0.60` |
| 精确 | 微平均：命中输出的候选数 / 输出总数 | `precision ≥ 0.70` |
| 别名 | 金标别名被输出别名/规范名覆盖的比例 | `alias_hit ≥ 0.50` |
| 分布 | 5 篇合并后类型 ≥3 类非零、难度 ≥3 个取值 | 打印，不硬断言 |

**判定纪律**：任一指标未达 → 报告写「部分通过」+ 实测；人工评分未执行 → 写「未验证」；不得改金标/门槛凑绿。

## 2.7 门禁与回滚

### 2.7.1 零改动门禁

| 项 | 结论 | 取证 |
| --- | --- | --- |
| `crates/sc-tools/Cargo.toml` | **零 diff** | 内部 5 边、外部 0；不新增 feature |
| `Cargo.lock` | **零 diff** | 无新增包 |
| `scripts/scverify/contracts.py` | **零 diff** | 无外部依赖、无新依赖边、无新 crate |
| `scripts/check_repo_hygiene.py` | **零 diff** | `sc-tools` 已在集合外；`checked=6` |
| `scripts/verify_deps.py` | **零 diff** | `unlisted=0 stale=0`、`CONTRACT_SHA256` 不变 |
| `docs/specs/**`（除本文件） | **零 diff** | 不改上游规格 |
| `fixtures/**` | 仅新增 `fixtures/kp/expected/*.json`（人工冻结）；运行期零写 | `git status --short fixtures/` 在测试前后一致 |

**允许改动**：`crates/sc-tools/src/lib.rs`（追加 4 行）、`crates/sc-tools/src/kp/**`（新增）、`crates/sc-tools/tests/tlk_*.rs`（新增）、`tests/support/kp.rs`（新增）、`tests/support/mod.rs`（追加 1 行）、`docs/specs/sc_tools/kp_extract/design.md`（本文件）。

### 2.7.2 回滚清单

| 层 | 回滚动作 |
| --- | --- |
| 代码 | 删除 `crates/sc-tools/src/kp/`；`git restore crates/sc-tools/src/lib.rs`（回到 T-14 18 行） |
| 测试 | 删除 `crates/sc-tools/tests/tlk_*.rs`、`tests/support/kp.rs`；`git restore crates/sc-tools/tests/support/mod.rs` |
| 夹具 | 删除 `fixtures/kp/`（若已加入）；不触碰 `fixtures/web/`、`fixtures/docs/rt03/` |
| 门禁/依赖 | 无需回滚：`Cargo.toml`/`Cargo.lock`/`contracts.py`/`check_repo_hygiene.py` 均未改 |
| 文档 | 删除本 `design.md`；`docs/todo.md` 第 70 行保持/回「未开始 0%」 |

**回滚后一致性**：`python3 -B scripts/check_repo_hygiene.py` → `checked=6 passed=8`；`verify_deps` 指纹不变；`cargo test -p sc-tools -- --list | grep -c '^tlk_'` = 0。

## 2.8 风险登记（8 项）

| 编号 | 风险 | 触发条件 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **类型漂移** | 后续把 `Fact/Formula` 塞入映射，或大小写变体 `concept` | 输出类型非法/落库失败 | `KpCandidate.kp_type: KpType` 类型层封闭；`KpType::parse` 精确匹配；`tlk_type_*` 断言 4/4 与 12/12 |
| R-2 | **难度漂移** | 用户口头 1–3 与 `SC-E-15` 1–5 混用；提升/降低词冲突 | 难度不可比 | 只用 `Difficulty(1..=5)`；首次命中规则；6 组复算表 + `tlk_difficulty_range_rules` |
| R-3 | **别名循环/膨胀** | 括号别名互相指向、别名与另一候选规范名相同 | 合并键不稳定、候选重复 | 别名只在**本候选**做一层抽取，不递归展开；按 `N(alias)` 去重；别名不作规范名；`aliases≤20` |
| R-4 | **块索引越界** | 定义邻块/合并取最小值时索引计算错误 | panic 或引用错块 | `enumerate` 生成索引；邻块用 `blocks.get()`；合并取 `min`；`kp_extract_validate_index` 防御；`tlk_candidate_block_index_quote` 断言 100% |
| R-5 | **候选爆炸** | 200 项列表、400 块全命中 | 内存/耗时超预算 | 一块至多一候选；`max_candidates≤200` 截断；扫描窗口 2 000 字符；`tlk_perf_*` |
| R-6 | **金标不可得/不可信** | `fixtures/kp/` 需人工新建；无领域专用语料 | RT-04 召回/精确/别名无法计算或偏差 | 实现期人工标注 24 条并冻结；只读；报告「代理语料」；未执行写「未验证」 |
| R-7 | **归一破坏偏移** | 用归一后字符串的下标去切原文 | 引用/定义错位或 panic | 归一结果**只作比较键**；截断/切片一律在原文上做；`tlk_norm_*` + `tlk_degrade_field_limits` |
| R-8 | **性能/内存超预算** | 整篇归一、二次缓冲、逐候选复制全文 | p95>30 ms、峰值>4 MiB | 单遍扫描；规范名看 201 字符、定义看 4001、引用看 2001；不复制 `document.text`；`tlk_perf_*` 打印实测 |

## 2.9 需确认项

**0 项。** `TLK-Q-01…14` 全 A 已落点；本文只在裁决留白处给出可实现默认（`KP_EXTRACT_CONTRACT_VERSION=1`、JSON 子集金标格式、`#[doc(hidden)]` 测试缝），不重开任何裁决。实现阶段若发现 RT-04 金标无法人工完成，按 `TLK-E-52` 记「未验证」，不改门槛。