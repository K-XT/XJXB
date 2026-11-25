# 需求规格 · sc-tools 知识点抽取工具切片（T-15）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**TLK-Q-01…14 待裁决（正文按推荐 A 起草）；未进入设计** ｜ EARS 条款：**52 条**（`TLK-E-01…TLK-E-52`；类型分布见附录 A）
> 特性锚点：**F3**；对应 `docs/todo.md` 第 **70** 行 **T-15**「工具：`kp_extract`（规范化名 + 别名 + 类型 + 难度），跑通 RT-04」，crate `sc-tools`（A5）
> 上游基线：`docs/project-overview.md` §5 F3 / §10（F3 → `sc-tools` → RT-04）· `docs/development.md` §7 RT-04（5 篇领域文章；每篇 3–15 个；`canonical` 非空；`type` 在枚举内；无重复同义条目）· `docs/specs/sc_tools/spec.md`（T-14：`TL-E-*`、`ToolError`、只借用 `parse.*`、零写盘/零外访）· `docs/specs/sc_parser/spec.md` §6.2–6.6 · `docs/specs/sc_parser_docs/spec.md` §4.1/§7 · `docs/specs/sc_core_domain/spec.md` §5.1/§6.1（`SC-E-14` 四值、`SC-E-15` 1–5）· `docs/specs/workspace_skeleton/spec.md` §5.1.1/§5.2.1-3 · `docs/architecture.md` §2 A5/§6
> 上游方案依据：`docs/development.md` §4.1/§4.4/§6 · `docs/project-overview.md` §8 硬约束 1/4/5

> **隔离声明（硬约束）**
> 1. 独立编号空间：`TLK-E-01…52`、`TLK-A-01…12`、`TLK-Q-01…14`、`TLK-G-01…11`。**不重定义** T-06/T-07/T-09/T-10/T-11/T-12/T-13/T-14 的既有编号。
> 2. **不修改** `docs/specs/**` 既有文件、`docs/todo.md`、`docs/*.md`、`crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`；冲突只登记在附录 C/E。
> 3. **只描述「做什么」**：不写 `design.md`/`tasks.md`、不写任何 `.rs`、不运行 `cargo`、不实现工具。
> 4. **不假设** T-15 代码、T-20 运行时、T-19 大纲已就位；调用方只以测试桩与既有 `sc-parser` 存在。
> 5. **冲突遵循上游**：类型以 `sc-core` 四值为准（`SC-E-14`）、难度以 `1..=5` 为准（`SC-E-15`）、错误码沿用 T-14「只借用 `parse.*`、不新增 `tool.*`」（`TL-Q-03`）；与用户口头口径（「事实/公式」「难度 1–3」）的差异全部进 `TLK-Q-02/03`，正文按上游执行。

> **起始状态（2026-11-25 只读核对，实测）**
> - `crates/sc-tools/src/` 已有 T-14 七模块：`lib.rs` 18 行、`contract.rs` 157、`rules.rs` 61、`validate.rs` 136、`map.rs` 111、`ingest_reg.rs` 33、`delegate.rs` 79；`tests/` 771 行（33 例）。`ToolResult` 固定 **9** 字段；`ToolError{code,source,detail,field,limit}` 与 `ToolErrorSource{Parse,Image,Tool}` 已公开（`contract.rs:93-124`）。
> - `scripts/check_repo_hygiene.py:17` 的 `SKELETON_PHASE_CRATES` 已为 **6** 项（不含 `sc-tools`）。
> - `crates/sc-index/src/lib.rs` 仅 **3** 行空壳：**无分词/术语归一/倒排**可用（T-16 未开始）。
> - `sc-core::knowledge`：`KpType::{Concept,Method,Case,Tool}`（`parse` 精确匹配）、`Difficulty` `1..=5`、规范名 200 / 定义 4 000 / 别名 20×100 / 引用 2 000，均公开。
> - `sc-core::text` 为 **`pub(crate)`**（`lib.rs:11`）→ 跨 crate **不可复用**（`TLK-G-03`）。
> - `fixtures/`：`web/` 10 页 + `expected/`；`docs/rt03/` 4 文件；**无 `framework/`、无 `kp/`**。
> - 全仓 `kp_extract` 仅 `todo.md:70` 与 T-14 两处「划出」引用；**无实现、无规格、无金标**。
> - `tests/support/mod.rs`（92 行）已有 `fixtures_root()`/`read_fixture()`/`debug_digest()`；T-15 只能**追加**。

> **范围**：只覆盖 `kp_extract` 的参数校验、确定性候选识别、文本归一、别名归并、类型/难度判定、结果映射与截断，以及错误降级、确定性/并发、预算、RT-04 验收与夹具口径。**不含**解析（T-09/T-10）、分词/语义归一（T-16）、跨源去重（T-17）、落库与 ID（T-08）、模型调用（A3/T-20）、种子大纲（T-19）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把已解析正文按确定性结构规则切分为知识点候选，并给出规范名、别名、封闭类型与难度，实现 F3「知识点原子化」的机器可复核部分。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 已解析文档 | 调用方（T-20 后续）/ 测试桩 | 一份 `ParseDocument` 只读引用：`blocks`（七类）、`text`、`metadata`、`confidence`、`warnings`、`stats` |
| I-2 | 抽取选项 | 调用方 / 默认值 | `max_candidates`（默认 50）、`max_quote_chars`（默认 2 000）、`merge_duplicates`（默认 `true`） |
| I-3 | 语料与金标 | `fixtures/web/`、`fixtures/docs/rt03/`（只读） | 5 篇领域文章代理语料；**当前无 kp 金标**（`TLK-G-02`） |
| I-4 | 规则表 | 本组件内部 | 归一符号白名单、别名引导词、类型映射、难度判据；单点登记、可被用例读取 |

> 本组件**不接收**原始字节、HTML、URL、图片路径、`ToolResult`、模型/数据库句柄；**无**用户入口、定时任务、消息订阅；是**同步 CPU 组件**，并发与超时由调用方决定。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 抽取结果 | 调用方 / 测试 | `KpExtractOutcome`：`Ok(KpExtractResult{candidates,warnings,stats,truncated})` 或 `Err(ToolError)` |
| O-2 | 知识点候选 | 同上 | 每条 8 字段：`canonical_name`/`aliases`/`kp_type`/`difficulty`/`definition`/`quote`/`block_index`/`signals` |
| O-3 | 统计 | 同上 | `blocks_examined`/`candidates_out`/`candidates_dropped`/`aliases_out`/`duplicates_merged`/`chars_in`；**无时间字段、无正文** |
| O-4 | 证据 | 验收 / 评审 | 用例计数、RT-04 三项（结构/金标/人工）、确定性/并发结果、行数与门禁输出 |

## 1.4 职责边界

**本组件负责**：①输入校验（只接 `ParseDocument`，空文档/越界选项在抽取前拒绝）；②确定性候选识别（5 类结构信号，每候选绑定块索引）；③归一与别名归并（含同文档重名合并）；④类型与难度判定（写死的规则表）；⑤结果映射与降级（超限/无候选/截断/非法值落为警告或 `ToolError`）。

**本组件不做**：
1. **不重写 `sc-parser`**：不解析、不嗅探格式、不重排块、不改 `text`/`confidence`/`stats`、不新增第 8 类块（`SC3-E-44`、`SC4-E-10`）。
2. **不重写 `sc-core`**：不复制枚举、不改上限常量、不构造 `Kp`/`Source`、不生成 `KpId`/`SourceId`/ULID、不算 `content_hash`（`SC-E-14/15/39`）。
3. **不重写 T-14**：不改 `ToolResult` 9 字段、不改 `ToolOutcome`、不新增 `tool.*` 码、不改三工具入口（`TL-E-15/17/18`）。
4. **不做分词与语义归一**：不引入 `jieba`/词典/分词器，不做同义/近义判断（T-16/T-17）。
5. **不跨源去重**：不比 `content_hash`、不做三分类、不合并不同文档的候选（T-17）。
6. **不联网、不调模型**：无网络、无 prompt、无模型客户端、无积分；**不内置权重/大词表**（`TLK-E-25`）。
7. **不写盘、不持久化**（`TLK-E-08/46`）。
8. **不定义注册表**：工具 schema 与注册归 T-20（沿用 `TL-Q-07`）。

> 边界口径：凡「需理解语义、需外部知识、需跨文档比较」的判断（同义、近义、重要度、跨源合并）都不属本组件；本组件只做「结构可定位 + 规则可复算」的抽取。

---

# 2. 领域术语

**知识点候选（KpCandidate）**
: 由正文某块或其邻接块推出的、尚未落库的知识单元描述；**不等于** `sc-core::Kp`。

**规范名（canonical_name）**
: 候选主名称，取原文主题短语，保留原文大小写与内部空格；去首尾空白后 1–200 字符。

**归一（normalize）**
: 只用于**比较与去重**的确定性变换：全半角统一、大小写折叠、空白折叠、非白名单标点转空格；**不改变**输出原文。

**别名（alias）**
: 与规范名同一对象、但不作主名称的写法；来源限于括号注记、引导词短语、全大写缩写。

**类型（kp_type）**
: 候选的封闭分类，恰为 `Concept`/`Method`/`Case`/`Tool`（与 `SC-E-14` 一致，区分大小写）。

**难度（difficulty）**
: 候选的理解门槛，整数 `1..=5`（1 最易、5 最难），由固定判据表复算，不来自模型。

**引用片段（quote）**
: 候选所依据的原文片段，去空白后 1–2 000 字符，必须来自 `block_index` 指向的块。

**块索引（block_index）**
: 候选所依据块在输入 `blocks` 中的 0 基下标；必须 `< blocks.len()`，合并后取最小值。

**结构信号（structural signal）**
: 块类型、块级层级、定义句式、列表项数、代码/公式标记等**不依赖语义知识**的可判定特征。

**判定信号（signals）**
: 输出中解释类型/难度结论的封闭标签集合（如 `heading_level_2`、`definition_pattern`、`type_defaulted`）。

**候选合并（candidate merge）**
: 同一文档内归一规范名相同的多条候选合为一条；**不跨文档**。

**如实登记（honest logging）**
: 未达门槛写作「未通过」并附实测数值，不得改金标、改阈值或写作「基本满足」。

---

# 3. 角色与边界

## 3.1 核心角色

1. **调用方（Agent 运行时 T-20 / 测试桩）**：持有完整 `ParseDocument`、决定选项、消费候选并负责后续 `kp_match`（T-17）与落库（T-08）。
2. **人工评分者**：按 RT-04 抽检候选，记录接受/拒绝/缺失，用于「人工评分」项。
3. **测试与评审者**：构造块矩阵、执行 `tlk_` 用例、核对金标指标与门禁证据。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| `sc-parser`（A6） | 仅消费 `ParseDocument`/`Block`/`Metadata`/`Stats` 类型；**不调用**任何解析入口 |
| `sc-core`（A7） | 仅复用 `KpType`/`Difficulty` 与上限常量；`text::*` 不可复用（`TLK-G-03`） |
| T-14 `sc-tools` | 仅复用 `ToolError`/`ToolErrorSource` 与 `parse.invalid_option` 借用口径 |
| `fixtures/`（只读） | `web/`、`docs/rt03/`；不写、不联网、不新增语料 |

> **不连**云服务、模型网关、数据库、扩展宿主；依赖树不得出现网络客户端、分词器、模型客户端。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩)" as UP
participant "sc-tools\nkp_extract (T-15)" as K
participant "sc-parser\nParseDocument" as P
participant "sc-core\nKpType / Difficulty" as C
participant "sc-tools\nToolError (T-14)" as E
UP --> K : document: &ParseDocument + options
K --> P : 只读 blocks/text/metadata/confidence
K --> C : 类型/难度构造与最终校验
K --> E : 参数错误借用 parse.invalid_option
K --> UP : KpExtractOutcome
note right of K : 零网络/零写盘/零模型/零分词\n不生成 ID/hash；候选必绑定 block_index
@enduml
```

图中不展示内部模块、`sc-parser` 内部结构与 T-17/T-08。

---

# 4. DFX 约束

> 本章 12 条（`TLK-E-01…12`）；预算为起草值，不可达时按 `TLK-E-02` 记录实测，不得把断言改成「只打印」。

## 4.1 性能 / 可靠性

1. **单篇抽取预算（TLK-E-01）**（普遍型）：The kp_extract shall 在 release、4 核/8 GB 上，对 `text ≤ 50,000` 字符、`blocks ≤ 400` 的文档，把「校验+识别+归一+合并+映射」自身开销控制在 p95 ≤ 30 ms。
   a. 验收条件：单次、默认选项、不含 `ParseDocument` 构造 → `p95_ms ≤ 30`；证据：`cargo test -p sc-tools --release tlk_perf_ -- --ignored --nocapture` 打印 `kp_extract_p95_ms`；落点：`TLK-A-10`。
2. **超预算如实登记（TLK-E-02）**（异常型）：If 实测超预算，then the 报告 shall 记录实测值、样本量、profile、是否含文档构造，并判「未通过」。
   a. 验收条件：报告出现「实测/target/budget/verdict」四列且 verdict 非「通过」；证据：每个数字可被命令原文复核；落点：`TLK-A-10/12`。
3. **不读时钟（TLK-E-03）**（普遍型）：The kp_extract shall 不读系统时钟，不以 `Instant::now`/`SystemTime::now` 作业务、统计或超时来源；计时仅在测试内。
   a. 验收条件：业务路径命中 0；证据：`grep -rn "Instant::now\|SystemTime::now" crates/sc-tools/src`；落点：`TLK-A-09`。
4. **确定性（TLK-E-04）**（状态型）：While 输入文档与选项完全相同，the kp_extract shall 产生逐字节相同结果（候选顺序、别名顺序、类型、难度、警告顺序、统计），不依赖哈希迭代顺序、随机数或线程调度。
   a. 验收条件：重复 100 次 → 单一 `Debug` 摘要（`runs=100 identical=true`）；证据：`tlk_determinism_*`；不引 `sha2`、不自写 sha256（沿用 T-14 `D-07`）；落点：`TLK-A-09`。
5. **失败面不 panic（TLK-E-05）**（普遍型）：The kp_extract shall 把错误表达为 `Err(ToolError)` 或「丢弃候选+警告」，不得 `unwrap`/`expect`/`panic!`/`unreachable!`，不得因索引越界、字符边界或 `as` 截断 panic（测试断言除外）。
   a. 验收条件：1,000 组变异输入（空块、超长块、单字符、emoji、组合符、越界索引）→ `panic_count=0`；证据：`grep -rnE "unwrap\(|expect\(|panic!|unreachable!" crates/sc-tools/src` = 0；落点：`TLK-A-08`。
6. **有界资源（TLK-E-06）**（状态型）：While 输入在上限内，the kp_extract shall 不复制第二份与 `text` 等长的缓冲，峰值额外内存 ≤ 4 MiB + 输出上限，不得 OOM/abort。
   a. 验收条件：50,000 字符×400 块 → `peak_extra_mib ≤ 4`、`oom=false`；证据：`tlk_perf_no_second_buffer`（`#[ignore]`）；落点：`TLK-A-10`。

## 4.2 安全性 / 可维护性 / 兼容性

7. **零外访（TLK-E-07）**（普遍型）：The kp_extract shall 不含 `std::net`、HTTP 客户端、`TcpStream`、DNS、远程加载；URL 只作字符串透传。
   a. 验收条件：网络关键字 0；证据：`grep -rnE "std::net\|reqwest\|ureq\|TcpStream\|lookup_host" crates/sc-tools/src/*kp*` + `cargo tree`；落点：`TLK-A-12`。
8. **零写盘（TLK-E-08）**（普遍型）：The kp_extract shall 在运行路径不创建/写入/删除任何文件，不用临时文件、不写缓存、不写日志文件。
   a. 验收条件：成功/失败/超限/无候选四类路径前后工作树（排除 `target/`）与 `$TMPDIR` 新增 0；证据：`grep -rnE "std::fs\|File::\|OpenOptions\|tempfile" crates/sc-tools/src/*kp*` = 0；落点：`TLK-A-12`。
9. **错误/警告脱敏（TLK-E-09）**（普遍型）：The kp_extract shall 把 `ToolError.detail`、`warnings[].detail` 与统计摘要中的文本截到 ≤32 个 Unicode 字符并追加 `…`；不得输出正文全文、规范名全文、URL 全文、堆栈或模型名。
   a. 验收条件：500 字符入参触发失败 → `detail` 码位 ≤33；证据：`tlk_error_detail_clamped` + 关键字 `grep` 0；落点：`TLK-A-08`。
10. **规则单点登记（TLK-E-10）**（普遍型）：The kp_extract shall 把归一符号白名单、别名引导词、类型映射、难度判据、上限常量与警告码集中在单一规则模块；不得散落在分支中，不得硬编码站点/设备/模型名。
    a. 验收条件：规则表可被用例一次读全；证据：`tlk_rules_table_single_source`；落点：`TLK-A-03/06`。
11. **公共 API 文档（TLK-E-11）**（普遍型）：The kp_extract shall 为每个公共类型、常量与入口写 `///`，并写明「副作用/幂等/失败是否产生部分输出/是否持有全局状态」。
    a. 验收条件：`cargo clippy -p sc-tools --all-targets -- -D warnings` 与 `cargo fmt --all -- --check` 退出 0，公共项文档覆盖 100%；落点：`TLK-A-12`。
12. **契约版本（TLK-E-12）**（可选型）：Where 候选字段或选项新增，the sc-tools shall 以 `KP_EXTRACT_CONTRACT_VERSION`（初始 `1`）标识；新增字段必须可选且有默认值；删除/改义须升主版本并登记。
    a. 验收条件：新增可选字段 → 旧调用方可编译，常量不变；证据：`grep -rn "KP_EXTRACT_CONTRACT_VERSION" crates/sc-tools/src`；落点：`TLK-A-07`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。`TLK-Q-01…14` 未裁决，正文按「推荐 A」执行；裁决后回写附录 B。

## 5.1 输入契约与参数校验

1. **输入为 ParseDocument（TLK-E-13）**（普遍型）：The kp_extract shall 只接受 `&ParseDocument`（`TLK-Q-01` 推荐 A），只读使用 `blocks`/`text`/`metadata`/`confidence`/`warnings`/`stats`；不得接 `ToolResult`、原始字节或 URL。
   a. 验收条件：入口形参只含文档引用与选项 → 出现 `ToolResult`/`&[u8]`/文档 `&str` 即失败；证据：`grep -n "pub fn kp_extract" -A 6`、`grep -c "ToolResult" crates/sc-tools/src/kp_*.rs = 0`；落点：`TLK-A-02`。
2. **不重写解析产物（TLK-E-14）**（普遍型）：The kp_extract shall 不重排块、不改 `text`、不重算 `confidence`/`stats`、不新增块类型、不按格式分支；块按输入顺序遍历。
   a. 验收条件：抽取后原文对象不变（`document_mutated=false`）；证据：`grep -rnE "sort_by|blocks\.sort|confidence =" crates/sc-tools/src/kp_*.rs` = 0；落点：`TLK-A-02`。
3. **选项封闭与越界拒绝（TLK-E-15）**（异常型）：If 选项含未登记字段、类型错误或越界（`max_candidates ∉ 1..=200`、`max_quote_chars ∉ 1..=2_000`、`merge_duplicates` 非布尔），then the kp_extract shall 返回参数错误并给出字段名，不进入抽取。
   a. 验收条件：≥8 组越界/未知/类型错误 → 全部命中参数错误，`blocks_examined=0`；证据：`tlk_args_*`，`detail`/`field` 含字段名（≤32）；落点：`TLK-A-02`。
4. **空输入拒绝（TLK-E-16）**（异常型）：If `blocks` 为空，或 `text` 去空白后为空，then the kp_extract shall 返回借用 `parse.empty_input` 的 `ToolError`（`source=Tool`），不返回空候选成功。
   a. 验收条件：`blocks=[]` 与 `text=" \n\t"` 各 1 例 → `Err(code="parse.empty_input")`；证据：`tlk_empty_document_rejected`；落点：`TLK-A-02/07`。
5. **无候选不等于失败（TLK-E-17）**（事件型）：When 文档非空但未命中任何结构信号，the kp_extract shall 返回 `Ok` 且 `candidates=[]`、`candidates_out=0`、含 1 条 `kp.no_candidate` 警告。
   a. 验收条件：纯导航文本 → `Ok` 空列表 + 1 条该警告，不得 `Err`；证据：`tlk_no_candidate_ok_empty`；落点：`TLK-A-08`。
6. **调用方须传未截断文档（TLK-E-18）**（状态型）：While 调用方持有的是 T-14 `ToolResult`（`blocks`/`text` 已按观察上限截断），the kp_extract shall 视为无有效输入并拒绝——本组件**不提供**从 `ToolResult` 还原文档的重载。
   a. 验收条件：`from_tool_result`/`From<ToolResult>` 计数 0，文档注释写明约束；证据：`grep -c "from_tool_result\|From<ToolResult>" crates/sc-tools/src` = 0；落点：`TLK-A-02`。
7. **错误结构复用 T-14（TLK-E-19）**（普遍型）：The kp_extract shall 复用 `ToolError`/`ToolErrorSource`，不定义第二套错误结构、不改 `ToolErrorSource` 变体、不新增 `tool.*` 码。
   a. 验收条件：失败类型 `=ToolError`，`enum KpExtractError` 计数 0，码集合 ⊆ `parse.*`；证据：`tlk_error_type_reuse`、`grep -rn "tool\." crates/sc-tools/src/kp_*.rs = 0`；落点：`TLK-A-07`。

```plantuml
@startuml
participant "调用方" as UP
participant "kp_extract" as K
participant "规则表" as R
participant "sc-core" as C
UP -> K : document + options
K -> R : 上限 / 白名单 / 类型映射 / 难度判据
alt 空文档 或 选项越界
  K --> UP : Err(parse.empty_input | parse.invalid_option)
else 合法
  K -> K : 结构信号 → 归一 → 别名 → 合并 → 类型/难度
  K -> C : KpType::parse / Difficulty::new
  alt 候选全被丢弃
    K --> UP : Ok(空列表 + kp.no_candidate)
  else 有候选
    K --> UP : Ok(≤max_candidates)
  end
end
note right of K : 无时钟/缓存/全局状态/IO
@enduml
```

**异常场景**：①传入 `ToolResult` → 类型层不可构造，出现转换函数即越界；②仅有 `title` 无正文 → 定义不足丢弃，全丢则 `Ok` 空列表；③单块超 1 MiB → 只扫前 2 000 字符定信号，`quote` 截断、`truncated=true`。

## 5.2 文本归一化

1. **全半角统一（TLK-E-20）**（普遍型）：The kp_extract shall 把全角 ASCII（`U+FF01..=U+FF5E`）映为半角、`U+3000` 映为半角空格；不做全量 NFKC、不做形近字转换。
   a. 验收条件：`ＡＢＣ１２３`/`（括号）`/全角空格 → 与小写半角形式归一相同（`cf=0`）；证据：`tlk_norm_fullwidth_halfwidth`；落点：`TLK-A-03`。
2. **大小写折叠（TLK-E-21）**（普遍型）：The kp_extract shall 以逐 `char::to_lowercase` 作比较键，不做 locale 特例与 `ß→ss` 全表折叠；输出保留原文。
   a. 验收条件：`Machine Learning`=`machine learning`；`Türkçe`=`TÜRKÇE`；证据：`tlk_norm_case_fold`；落点：`TLK-A-03/05`。
3. **空白折叠（TLK-E-22）**（普遍型）：The kp_extract shall 把连续空白（空格、制表、换行、NBSP、全角空格）折为单半角空格并去首尾。
   a. 验收条件：`"增长 \t\n 黑客"`=`"增长 黑客"`；证据：`tlk_norm_whitespace`；落点：`TLK-A-03`。
4. **归一幂等（TLK-E-23）**（状态型）：While 同一文本重复归一，the kp_extract shall 满足 `normalize(normalize(x)) == normalize(x)`。
   a. 验收条件：50 个样本（中/英/混排/符号）二次归一相等 → `idempotent=50/50`；证据：`tlk_norm_idempotent`；落点：`TLK-A-03`。
5. **语义符号白名单（TLK-E-24）**（普遍型）：The kp_extract shall 归一时保留 `+ # . _ - / &`、字母与数字；其余标点转单个空格。**别名抽取在归一之前完成**，避免括号信息丢失。
   a. 验收条件：`C++`/`C#`/`node.js`/`A/B`/`R&D` 不被打散；`（English）` 先抽别名再归一（`symbols=5/5`）；证据：`tlk_norm_symbol_whitelist`；落点：`TLK-A-03/04`。
6. **禁止内置词表与权重（TLK-E-25）**（普遍型）：The kp_extract shall 不内置模型权重、embedding、分词词典或超过 64 项的字符串常量表；规则词表合计 ≤64 项且集中在规则模块。
   a. 验收条件：仓库无 `*.bin`/`*.onnx`/`*.gguf`/词典文件（命中 0），规则项数 ≤64；证据：非 `.rs` 文件清单 + `tlk_rules_table_single_source`；落点：`TLK-A-03/12`。
7. **UTF-8 边界安全（TLK-E-26）**（状态型）：While 任意文本做截断，the kp_extract shall 只在 `char` 标量边界切分，禁止字节下标切片与 `String::truncate(n)` 字节语义；不保证字素簇完整，须在统计口径中如实反映。
   a. 验收条件：中文/emoji/组合符/ZWJ 4 组截断后仍合法（`utf8_valid=4/4`、`panic_count=0`）；证据：`tlk_truncate_utf8_groups` + `grep -nE "&text\[\.\.|as_bytes\(\)\[|String::truncate"` = 0；落点：`TLK-A-08`。

**异常场景**：①未配对括号 → 不抽别名、按标点转空格，不报错；②零宽字符/emoji → 零宽视为非白名单转空格，emoji 不进规范名，`char_count` 按标量计；③归一后为空 → 丢弃 + `kp.field_dropped`，不产出空规范名。

## 5.3 候选识别、别名与去重

1. **候选来源限定结构信号（TLK-E-27）**（普遍型）：The kp_extract shall 只从 5 类信号定位候选：`Heading`、定义句式（`X 是/是指/指的是/定义为/称为/means/is defined as`）、`ListItem`（≥1 项）、`Quote`、带 `lang` 的 `CodeBlock`；不得用词频、TF-IDF、关键词库或重要度打分。
   a. 验收条件：块类型→候选映射表 5 行，`tf`/`idf`/`keyword_score` 命中 0；证据：`tlk_candidate_sources_five`；落点：`TLK-A-04`。
2. **规范名生成（TLK-E-28）**（普遍型）：The kp_extract shall 按固定规则取规范名：`Heading` 取整块；定义句式取句首主语（到首个 `是/是指/指的是/定义为/称为/means/指` 前）；`ListItem` 取首句到首个 `：`/`:`/`，`/`。`/`(` 前；`Quote` 取首句；`CodeBlock` 取 `lang`；去首尾空白后 1–200 字符。
   a. 验收条件：5 类信号各 2 例与规则表逐字一致，长度 200/201 各 1 例；证据：`tlk_canonical_rules_five`；落点：`TLK-A-04`。
3. **别名抽取（TLK-E-29）**（普遍型）：The kp_extract shall 从三类信号抽别名：成对括号注记、引导词（`aka`/`又称`/`简称`/`亦称`/`即`/`英文为`/`also known as`）后短语、连续 ≥2 个全大写 ASCII 字母缩写；每别名 1–100 字符，单候选 ≤20 个。
   a. 验收条件：三信号各 2 例 → 别名集合一致；>20 项保留前 20 + 告警；证据：`tlk_alias_signals`；落点：`TLK-A-04/08`。
4. **别名=规范名则丢弃（TLK-E-30）**（异常型）：If 别名归一后与规范名相同，或别名之间归一相同，then the kp_extract shall 丢弃该别名，不报错、不产生重复项。
   a. 验收条件：`机器学习（Machine Learning）` 保留英文别名；`增长（增长）` 丢弃；`aliases` 归一后严格升序无重复；证据：`tlk_alias_not_equal_canonical`；落点：`TLK-A-05`。
5. **同文档合并（TLK-E-31）**（普遍型）：The kp_extract shall 把同文档内归一规范名相同的候选合并为 1 条：保留最小 `block_index` 的原文规范名/类型/难度，别名取并集（归一后排序去重），`quote` 取首次，`signals` 取并集（字典序）。
   a. 验收条件：同一术语 3 处 → 1 条、`duplicates_merged=2`、别名并集、索引最小；`merge_duplicates=false` 时输出 3 条；证据：`tlk_merge_same_document`；落点：`TLK-A-05`。
6. **不跨文档、不做语义合并（TLK-E-32）**（普遍型）：The kp_extract shall 只在一份文档内合并；不比不同文档候选、不判近义/同义、不读 `content_hash`。
   a. 验收条件：两次独立调用互不影响；`深度学习` 与 `Deep Learning` 不合并；证据：`tlk_no_cross_document_merge`、`content_hash` 命中 0；落点：`TLK-A-05`。
7. **引用定位必填（TLK-E-33）**（普遍型）：The kp_extract shall 为每条候选输出 `block_index`（0 基、`< blocks.len()`）与 `quote`（1–2 000 字符、取自该块、去空白后非空）。
   a. 验收条件：全部候选 `block_index` 合法、`quote` 非空（`orphan=0`）；越界合成用例 → 丢弃+警告；证据：`tlk_candidate_block_index_valid`；落点：`TLK-A-04/08`。
8. **候选数量上限（TLK-E-34）**（状态型）：While 候选数超过 `max_candidates`（默认 50），the kp_extract shall 按 `block_index` 升序保留前 N，置 `truncated=true`，追加 1 条 `kp.candidate_limit`。
   a. 验收条件：60 条 + 默认 50 → 输出 50、顺序为前 50 个索引、警告 1 条；`max_candidates=1`/`200` 各 1 例；证据：`tlk_candidate_limit_truncation`；落点：`TLK-A-08`。
9. **定义生成（TLK-E-35）**（普遍型）：The kp_extract shall 生成 `definition`：`Heading` 取其后至多 3 个非 `Heading` 块拼接（块间单空格）；其余取同块标记后文本或紧邻下一块；去空白后 1–4 000 字符；不足 1 字符则丢弃该候选。
   a. 验收条件：`Heading` 后紧跟 2 段 → 两段拼接；后接同层 `Heading` → 丢弃；`definition` 为空候选计数 0；证据：`tlk_definition_generation`；落点：`TLK-A-04`。

**异常场景**：①同一术语出现 30 次 → 1 条、`duplicates_merged=29`；②列表 200 项全是候选 → 取前 50 + 截断标记；③`CodeBlock` 无 `lang` → 不作候选来源，不猜语言。

## 5.4 类型与难度判定

1. **类型封闭四值（TLK-E-36）**（普遍型）：The kp_extract shall 只输出 `Concept`/`Method`/`Case`/`Tool`（精确大小写，与 `SC-E-14` 一致）；不新增 `Fact`/`Formula` 等枚举值。
   a. 验收条件：输出类型集合 ⊆ 四值（`unknown_type=0`），枚举变体 4；证据：`tlk_type_closed_four` + `grep -c "Fact\|Formula" crates/sc-tools/src/kp_*.rs = 0`；落点：`TLK-A-06`。
2. **类型判定映射（TLK-E-37）**（普遍型）：The kp_extract shall 按单点表把结构信号映射到四值：含「方法/步骤/流程/算法/如何/教程」→`Method`；含「案例/示例/例子/实战/复盘」→`Case`；含「工具/软件/库/框架/命令/平台/产品」→`Tool`；带 `lang` 的 `CodeBlock`→`Tool`；其余命中→`Concept`。
   a. 验收条件：映射表 6 行、每行 2 例（`map_match=12/12`），规则项数 ≤64；证据：`tlk_type_mapping_table`；落点：`TLK-A-06`。
3. **无信号兜底可解释（TLK-E-38）**（异常型）：If 候选无任何类型信号，then the kp_extract shall 输出 `Concept` 并追加 `type_defaulted` 信号与 1 条 `kp.type_defaulted` 警告；不得静默输出。
   a. 验收条件：无关键词普通段落 → `kp_type="Concept"`、`signals` 含 `type_defaulted`、警告 1 条；证据：`tlk_type_defaulted_visible`；落点：`TLK-A-06`。
4. **难度闭区间 1–5（TLK-E-39）**（普遍型）：The kp_extract shall 输出整数难度 `1..=5`（`SC-E-15`），不得输出 0、6 或区间外值。
   a. 验收条件：全部候选 ∈ {1,2,3,4,5}（`out_of_range=0`），边界 1/5 各 1 例；证据：`tlk_difficulty_range`；落点：`TLK-A-06`。
5. **难度判据可复算（TLK-E-40）**（普遍型）：The kp_extract shall 按固定表计算难度：基础 2；`Heading.level ∈ {1,2}` +1；块内含代码/公式标记 +1；`ListItem` ≥3 项 +1；含「进阶/高级/深入/复杂/难」+1；含「入门/基础/简单/概述/科普」−1；夹到 `1..=5`；每条输出所用信号。
   a. 验收条件：固定 6 组输入 → 期望难度逐条相等（`diff=0`），同输入重算相等；证据：`tlk_difficulty_rules_recompute`；落点：`TLK-A-06`。
6. **非法类型/难度丢弃（TLK-E-41）**（异常型）：If 规则表产出非法类型字符串或难度越界，then the kp_extract shall 丢弃该候选并追加 `kp.invalid_type`/`kp.invalid_difficulty`，不得夹取为合法值、不得静默映射为 `Concept`。
   a. 验收条件：注入 `"Fact"`/`"concept"`/`0`/`6` 4 组 → 丢弃 4/4 + 对应警告；证据：`tlk_invalid_type_difficulty_dropped`；落点：`TLK-A-06/08`。

**异常场景**：①同时含「方法」与「案例」→ 优先级 `Case>Method>Tool>Concept`，`signals` 记两枚；②「入门」+「深入」冲突 → 取首次命中（不累加），结果仍在 1–5；③纯叙述文档 100% 兜底 → 全 `Concept` + `type_defaulted`，分布提示「无类型信号」。

## 5.5 输出契约、截断与降级

1. **候选字段封闭（TLK-E-42）**（普遍型）：The kp_extract shall 使 `KpCandidate` 恰含 8 字段：`canonical_name`、`aliases`、`kp_type`、`difficulty`、`definition`、`quote`、`block_index`、`signals`；不得含 ID、hash、来源实体、模型字段、原始块引用。
   a. 验收条件：字段计数 8（`extra_field=0`），`KpId`/`SourceId`/`content_hash`/`Ulid` 命中 0；证据：`grep -n "pub struct KpCandidate" -A 12` + `tlk_candidate_fields_closed`；落点：`TLK-A-07`。
2. **结果与错误互斥（TLK-E-43）**（普遍型）：The kp_extract shall 以 `KpExtractOutcome = Ok(KpExtractResult) | Err(ToolError)` 表达结果；`Err` 不携带候选、警告或统计。
   a. 验收条件：全部失败用例 `partial_on_fail=0`、`mixed_state=0`；证据：`tlk_outcome_exclusive`；落点：`TLK-A-07`。
3. **字段超限降级（TLK-E-44）**（异常型）：If 规范名 >200 或归一后为空，then the kp_extract shall 丢弃该候选；若 `definition` >4 000 则截断并置 `truncated`；若 `quote` >2 000 则截断并置 `truncated`；若别名 >20 项或单项 >100 则丢弃超出项。**不得**用截断后的规范名冒充候选。
   a. 验收条件：200/201、4 000/4 001、2 000/2 001、21 别名、101 字符别名 5 组行为逐条一致；证据：`tlk_field_limit_degrade`；落点：`TLK-A-08`。
4. **截断与统计同步（TLK-E-45）**（状态型）：While 候选数或任一字段被截断，the kp_extract shall 置结果级 `truncated=true`，并在 `stats` 分列 `candidates_out`/`candidates_dropped`/`aliases_out`/`duplicates_merged`/`chars_in`/`blocks_examined`；统计不得含时间字段与正文。
   a. 验收条件：截断用例 6 项统计与期望相等（`stats_match=6/6`）；证据：`tlk_truncation_stats_sync` + `grep -c "duration\|elapsed" crates/sc-tools/src/kp_*.rs = 0`；落点：`TLK-A-08`。
5. **不生成实体与持久化（TLK-E-46）**（普遍型）：The kp_extract shall 不生成 `KpId`/`SourceId`/ULID、不构造 `Kp`/`Source`、不算 `content_hash`、不调存储、不做去重快照。
   a. 验收条件：`Ulid`/`KpId`/`SourceId`/`content_hash`/`redb`/`db.` 命中 0，运行前后无持久化副作用；证据：`grep -rnE "Ulid|KpId|SourceId|content_hash|redb|db\." crates/sc-tools/src/kp_*.rs = 0`；落点：`TLK-A-07/12`。
6. **只复用类型不构造实体（TLK-E-47）**（普遍型）：The kp_extract shall 只复用 `sc_core::knowledge::{KpType,Difficulty}` 与上限常量做最终校验，不调用 `Kp::try_new`（要求 ID 与时间戳，属 T-08/T-17）。
   a. 验收条件：`Kp::try_new`/`Kp::validate` 调用 0，`KpType::parse`/`Difficulty::new` 各 ≥1 处；证据：`grep -n "Kp::try_new\|Kp::validate" crates/sc-tools/src = 0`；落点：`TLK-A-07`。

```plantuml
@startuml
participant "合法候选" as C
participant "上限/截断" as L
participant "结果装配" as A
participant "调用方" as UP
C -> L : 规范名/定义/引用/别名/候选数
L --> A : 截断或丢弃 + 标记
A -> A : stats 分列 + warnings 按码升序
A --> UP : Ok(KpExtractResult)
note right of A : 结构完整；字段内截断；Err 不携带候选
@enduml
```

**异常场景**：①50 条候选规范名全 >200 → `Ok` 空列表 + `candidates_dropped=50` + `kp.field_dropped`，不返回 `Err`；②警告 >200 → 按码升序取前 200 + `truncated=true` + `kp.warning_limit`；③`Heading` 后紧跟同层 `Heading` → 丢弃该候选并计入 `candidates_dropped`。

## 5.6 工程边界与门禁

1. **用例前缀与隔离（TLK-E-48）**（普遍型）：The T-15 测试 shall 用独立前缀 `tlk_`，不改 `tl_`/`sc3_`/`sc4_`/`si_`/`im_` 用例，不改 T-14 的 33 例与既有夹具金标。
   a. 验收条件：`--list | grep -c '^tlk_'` ≥20 且 `tl_` 仍为 33；证据：计数命令 + `git diff --stat crates/sc-tools/tests`；落点：`TLK-A-11/12`。
2. **不新增依赖（TLK-E-49）**（普遍型）：The sc-tools shall 不新增外部依赖、不新增内部依赖边（保持 5 条）；确需新增须先裁决并登记 `owner_task="T-15"`，保证 `unlisted=0 stale=0`。
   a. 验收条件：`cargo tree -p sc-tools --edges normal --depth 1` 内部 5 条、外部 0；`verify_deps` 差集为空；证据：`python3 -B scripts/verify_deps.py`；落点：`TLK-A-12`。
3. **门禁保持（TLK-E-50）**（普遍型）：The T-15 shall 不改 `scripts/check_repo_hygiene.py`：`sc-tools` 已在骨架期集合外（实测 `checked=6`），新增模块不触发入口 15 行约束。
   a. 验收条件：脚本零 diff，输出 `passed=8 failed=0 entries=9 checked=6 violations=0`；证据：`git diff --stat scripts/check_repo_hygiene.py` 空 + 复跑；落点：`TLK-A-12`。
4. **测试只读夹具（TLK-E-51）**（普遍型）：The T-15 测试 shall 只读 `fixtures/web/`、`fixtures/docs/rt03/`；文档由 `sc_parser::pipeline::parse` 现算或内存合成；不得写夹具、不联网、不新增语料；kp 金标若新建须单独登记为只读冻结物。
   a. 验收条件：测试前后 `fixtures/` 无新增（`fixtures_delta=0`），测试内无 `fs::write`/`File::create`；证据：`git status --short fixtures/` + `grep`；落点：`TLK-A-11`。
5. **证据口径（TLK-E-52）**（普遍型）：The T-15 验收 shall 以 `tlk_` 用例与 `TLK-A-01…12` 自证，并把 RT-04 拆为「结构断言/金标召回精确/人工评分」三项；人工评分未执行必须写「未验证」，不得用规则结果冒充。
   a. 验收条件：报告三项分列，每条「通过」均有命令原文与数字；缺列即失败；证据：报告与 `cargo test` 输出交叉核对；落点：`TLK-A-01/12`。

**异常场景**：①为提升召回引入词典/分词 → 违反 `TLK-E-25/49`（`dict_hits>0` 或依赖差集非空）；②`tlk_*.rs` 合计 >400 行 → 判 `TLK-A-11` 未通过并如实登记（T-14 已有 `tests 771>500`，`TLK-G-04`）；③为过 RT-04 改金标 → `git diff fixtures/` 非空即判失败。

---

# 6. 数据约束

> 只定义逻辑约束（语义、取值、格式、必填/唯一、字段关系），不定义内存布局与序列化。

## 6.1 抽取参数（KpExtractArgs）

1. **document**：必填；`ParseDocument` 只读引用；`blocks` 非空、`text` 去空白后非空，否则参数错误。
2. **options.max_candidates**：可选；整数 `1..=200`；默认 **50**；越界 → `parse.invalid_option`（字段 `max_candidates`）。
3. **options.max_quote_chars**：可选；整数 `1..=2_000`；默认 **2 000**；越界 → 同上。
4. **options.merge_duplicates**：可选；布尔；默认 `true`；类型错误 → 同上。
5. **字段关联**：`options` 不得含未知字段；`options` 不覆盖文档；同一输入重复调用结果一致（`TLK-E-04`）。

## 6.2 知识点候选（KpCandidate）

1. **canonical_name**：必填；保留原文；去首尾空白后 1–200 字符；归一后非空；同文档内归一唯一（合并后）。
2. **aliases**：可选；0–20 项；每项 1–100 字符；归一后与规范名及其他别名互不相同；按归一值升序。
3. **kp_type**：必填；∈ `{Concept, Method, Case, Tool}`（精确大小写）。
4. **difficulty**：必填；整数 `1..=5`。
5. **definition**：必填；去空白后 1–4 000 字符（超限截断）。
6. **quote**：必填；1–2 000 字符（超限截断）；必须来自 `block_index` 指向的块。
7. **block_index**：必填；0 基整数；`< document.blocks.len()`。
8. **signals**：可选；0–8 项；∈ 封闭集 `{heading_level_1, heading_level_2, definition_pattern, list_item, quote_block, code_block, type_defaulted, difficulty_boost, difficulty_reduce}`；字典序升序；**不参与**类型/难度二次计算。
9. **禁止字段**：`KpId`/`SourceId`/`content_hash`/ULID/`Source`/模型名/原始块/路径。

## 6.3 抽取结果（KpExtractResult）

1. **candidates**：必填；0–`max_candidates` 条；按 `block_index` 升序；无候选为空数组（非 `null`）。
2. **warnings**：必填；0–200 条；含 `code` + `detail`（≤32+`…`）；码 ∈ `{kp.no_candidate, kp.candidate_limit, kp.field_dropped, kp.invalid_type, kp.invalid_difficulty, kp.type_defaulted, kp.warning_limit}`；按码升序，同码保持产生顺序。
3. **stats**：必填；`blocks_examined`（=`blocks.len()`）、`candidates_out`、`candidates_dropped`、`aliases_out`、`duplicates_merged`、`chars_in`（=`text.chars().count()`）；**无时间字段**。
4. **truncated**：必填；候选数、`definition`/`quote` 或警告被截断时为 `true`。
5. **互斥**：`Err` 分支不含上述任一字段（`TLK-E-43`）。

## 6.4 失败码与警告码边界

1. **失败码**：只借用 `parse.invalid_option`（参数/选项非法）与 `parse.empty_input`（空文档）；`source=Tool`；**不新增 `tool.*`**，**不新增 `kp.*` 失败码**。
2. **警告码**：`kp.*` 七个，属**警告命名空间**，只出现在 `warnings[].code`，不得用于 `Err`。
3. **不引用**：`ingest.*`/`image.*`/`tool.*` 在 kp 路径命中 0。
4. **脱敏**：`detail` ≤32 字符 + `…`；不含正文全文与规范名全文。

## 6.5 明确未定义项（不得自行编造）

1. **重要度/排序权重**：未定义；输出按块索引，不按重要度排序。
2. **同义/近义词词典**：未定义（T-16/T-17）。
3. **跨文档去重与合并**：未定义（T-17）。
4. **落库、ID、时间戳**：未定义（T-08）。
5. **`Fact`/`Formula` 类型**：未定义；四值封闭，扩展须先改 `sc-core` 并裁决（`TLK-Q-02`）。
6. **难度 1–3 标度**：未定义；统一 1–5（`TLK-Q-03`）。
7. **RT-04 人工评分自动化**：未定义；不得用模型评分（不联网）。
8. **多文档批量抽取**：未定义；一次一份文档。
9. **`ToolResult` → `ParseDocument` 还原**：未定义（`TLK-E-18`）。

---

# 7. 验收口径

> **本轮只判 `TLK-A-01`**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 |
| --- | --- | --- |
| `TLK-A-01` | `grep -cE '^\| TLK-E-' docs/specs/sc_tools/kp_extract/spec.md` | 条款 **52**；分布 **普遍 36 / 异常 7 / 状态 7 / 事件 1 / 可选 1** |
| `TLK-A-02` | `cargo test -p sc-tools tlk_args_ tlk_empty_`；`grep -n "pub fn kp_extract" -A 6` | 输入为 `&ParseDocument`；≥8 组选项越界 + 2 组空文档全部命中参数码；`blocks_examined=0` |
| `TLK-A-03` | `cargo test -p sc-tools tlk_norm_ tlk_rules_` | 四类归一成对等价；幂等 50/50；符号 5/5；规则项 ≤64 |
| `TLK-A-04` | `cargo test -p sc-tools tlk_candidate_ tlk_alias_` | 5 类信号各 2 例；规范名 5 类逐字一致；别名 6/6；`block_index` 合法 100% |
| `TLK-A-05` | `cargo test -p sc-tools tlk_merge_` | 同文档合并计数正确；别名胜出去重；跨文档不合并 |
| `TLK-A-06` | `cargo test -p sc-tools tlk_type_ tlk_difficulty_` | 类型 4/4、映射 12/12、兜底可见；难度 1–5、判据 6/6、非法 4/4 丢弃；分布打印 |
| `TLK-A-07` | `cargo test -p sc-tools tlk_outcome_ tlk_fields_` | 候选 8 字段；`Err` 无候选（`partial_on_fail=0`）；码 ⊆ `parse.*`；`Kp::try_new` 0 |
| `TLK-A-08` | `cargo test -p sc-tools tlk_degrade_ tlk_truncate_` | 空输入/无候选/超长/重复/非法类型/难度/截断 7 类逐条命中；`detail ≤33` |
| `TLK-A-09` | `cargo test -p sc-tools tlk_determinism_ tlk_concurrency_` | 100 次逐字节相同；8 线程 `panic_count=0` 且与串行一致；无 `OnceLock`/`static mut` |
| `TLK-A-10` | `cargo test -p sc-tools --release tlk_perf_ -- --ignored --nocapture` | `kp_extract_p95_ms ≤ 30`；`peak_extra_mib ≤ 4`；`oom=false` |
| `TLK-A-11` | `--list` 计数；`wc -l`；`git status --short fixtures/` | 用例 ≥**20**；`src ≤ 450`、`tests ≤ 400`；夹具无新增 |
| `TLK-A-12` | `fmt --check`；`clippy -D warnings`；`verify_deps`；`check_repo_hygiene`；四条 `grep` | 两条退出 0；`unlisted=0 stale=0`；`checked=6`；网络/写盘/时钟/ID 检索 0 |

## 7.2 RT-04 可执行验收映射

**夹具**：`fixtures/web/{tech_blog, indie_blog, media_column, forum_qna, wiki_entry}.html` 5 篇（当前唯一「5 篇领域文章」代理；无领域专用语料，`TLK-G-09`）。文档由 `sc_parser::pipeline::parse` 现算，**不使用 `ToolResult`**。
**期望候选**：新增只读金标 `fixtures/kp/expected/*.json`（实现阶段人工标注、一次性冻结）：`canonical_name`/`aliases`/`kp_type`/`difficulty`/`block_index`/`quote_prefix`。金标**禁止**由被测实现生成或修改（`TLK-E-51`）。

| RT-04 口径 | 拆解 | 门槛（起草，`TLK-Q-14`） |
| --- | --- | --- |
| 每篇 3–15 个 | `candidates_out ∈ 3..=15` | `per_doc_in_range=5/5` |
| `canonical` 非空 | 全部规范名非空 | `empty_canonical=0` |
| `type` 在枚举内 | 全部 ∈ 四值 | `unknown_type=0` |
| 无重复同义条目 | 同文档归一唯一；别名≠规范名（跨文档归 T-17） | `dup_in_doc=0` |
| （追加）召回 | 金标被命中：归一规范名相等或命中输出别名 | `recall ≥ 0.60` |
| （追加）精确 | 输出候选中命中金标比例 | `precision ≥ 0.70` |
| （追加）别名 | 金标别名被覆盖比例 | `alias_hit ≥ 0.50` |
| （追加）类型/难度分布 | 5 篇合并后类型 ≥3 类非零、难度覆盖 ≥3 个取值 | 打印分布 |
| 快照 + 人工评分 | 结构 + 金标指标；抽检 5 篇 × ≥20 条记录接受/拒绝 | 接受率 ≥80%（原口径） |

**判定纪律**：①召回/精确/别名任一未达 → RT-04「部分通过」并附实测；②人工评分未执行 → 写「未验证」，不得以金标替代；③不得改金标或门槛凑绿（`TLK-E-52`）。

## 7.3 通过定义

1. **实现阶段必过**：`TLK-A-02…12` 全通过、`TLK-A-01` 计数自洽，方可判 T-15 达成。
2. **本轮判据**：只判 `TLK-A-01`；其余标「未开始」。
3. **不得提前标完成**：本规格不改 `docs/todo.md`；T-15 状态由实现阶段回填第 70 行。
4. **预算**：`src ≤ 450`、`tests ≤ 400`、用例 ≥20；与 T-14 共享 `tests/support` 时只计本任务新增行（`support/mod.rs` 的 1 行追加计入 T-15，`TLK-Q-12`）。
5. **计数真实性**：报告中每个数字必须可由命令原文复核；条款数由附录 A 行数复核。

---

# 附录 A EARS 条款索引（唯一计数口径：52 条）

| 编号 | 类型 | 摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| TLK-E-01 | 普遍 | 单篇 p95 ≤ 30 ms | §4.1 | A-10 |
| TLK-E-02 | 异常 | 超预算如实登记并判未通过 | §4.1 | A-10/12 |
| TLK-E-03 | 普遍 | 不读时钟 | §4.1 | A-09 |
| TLK-E-04 | 状态 | 同输入同结果逐字节一致 | §4.1 | A-09 |
| TLK-E-05 | 普遍 | 失败面不 panic | §4.1 | A-08 |
| TLK-E-06 | 状态 | 有界资源、无第二份等长缓冲 | §4.1 | A-10 |
| TLK-E-07 | 普遍 | 零外访 | §4.2 | A-12 |
| TLK-E-08 | 普遍 | 运行路径零写盘 | §4.2 | A-12 |
| TLK-E-09 | 普遍 | 错误/警告脱敏 ≤32+`…` | §4.2 | A-08 |
| TLK-E-10 | 普遍 | 规则单点登记 | §4.2 | A-03/06 |
| TLK-E-11 | 普遍 | 公共 API 契约文档 | §4.2 | A-12 |
| TLK-E-12 | 可选 | 契约版本与新增字段兼容 | §4.2 | A-07 |
| TLK-E-13 | 普遍 | 输入为 `&ParseDocument` | §5.1 | A-02 |
| TLK-E-14 | 普遍 | 不重写解析产物 | §5.1 | A-02 |
| TLK-E-15 | 异常 | 选项封闭与越界拒绝 | §5.1 | A-02 |
| TLK-E-16 | 异常 | 空文档拒绝 | §5.1 | A-02/07 |
| TLK-E-17 | 事件 | 无候选 → Ok 空列表 + 警告 | §5.1 | A-08 |
| TLK-E-18 | 状态 | 不提供 ToolResult 还原 | §5.1 | A-02 |
| TLK-E-19 | 普遍 | 复用 T-14 `ToolError` | §5.1 | A-07 |
| TLK-E-20 | 普遍 | 全半角统一（不全量 NFKC） | §5.2 | A-03 |
| TLK-E-21 | 普遍 | 大小写折叠（无 locale 特例） | §5.2 | A-03/05 |
| TLK-E-22 | 普遍 | 空白折叠 | §5.2 | A-03 |
| TLK-E-23 | 状态 | 归一幂等 | §5.2 | A-03 |
| TLK-E-24 | 普遍 | 语义符号白名单、别名先于归一 | §5.2 | A-03/04 |
| TLK-E-25 | 普遍 | 禁权重/大词表（≤64 项） | §5.2 | A-03/12 |
| TLK-E-26 | 状态 | 截断只在 char 标量边界 | §5.2 | A-08 |
| TLK-E-27 | 普遍 | 候选来源限定 5 类结构信号 | §5.3 | A-04 |
| TLK-E-28 | 普遍 | 规范名生成规则 | §5.3 | A-04 |
| TLK-E-29 | 普遍 | 别名三信号与上限 | §5.3 | A-04/08 |
| TLK-E-30 | 异常 | 别名=规范名则丢弃 | §5.3 | A-05 |
| TLK-E-31 | 普遍 | 同文档合并（最小索引、并集） | §5.3 | A-05 |
| TLK-E-32 | 普遍 | 不跨文档、不做语义合并 | §5.3 | A-05 |
| TLK-E-33 | 普遍 | 引用定位必填 | §5.3 | A-04/08 |
| TLK-E-34 | 状态 | 候选数上限截断 + 警告 | §5.3 | A-08 |
| TLK-E-35 | 普遍 | 定义生成规则 | §5.3 | A-04 |
| TLK-E-36 | 普遍 | 类型封闭四值 | §5.4 | A-06 |
| TLK-E-37 | 普遍 | 类型判定映射表 | §5.4 | A-06 |
| TLK-E-38 | 异常 | 无信号兜底可见 | §5.4 | A-06 |
| TLK-E-39 | 普遍 | 难度闭区间 1–5 | §5.4 | A-06 |
| TLK-E-40 | 普遍 | 难度判据可复算 + 信号 | §5.4 | A-06 |
| TLK-E-41 | 异常 | 非法类型/难度丢弃 | §5.4 | A-06/08 |
| TLK-E-42 | 普遍 | 候选 8 字段封闭 | §5.5 | A-07 |
| TLK-E-43 | 普遍 | 结果与错误互斥 | §5.5 | A-07 |
| TLK-E-44 | 异常 | 字段超限降级 | §5.5 | A-08 |
| TLK-E-45 | 状态 | 截断标记与统计同步 | §5.5 | A-08 |
| TLK-E-46 | 普遍 | 不生成 ID/hash、不落库 | §5.5 | A-07/12 |
| TLK-E-47 | 普遍 | 只复用类型不构造 `Kp` | §5.5 | A-07 |
| TLK-E-48 | 普遍 | `tlk_` 前缀与隔离 | §5.6 | A-11/12 |
| TLK-E-49 | 普遍 | 不新增依赖/依赖边 | §5.6 | A-12 |
| TLK-E-50 | 普遍 | 门禁零改动、`checked=6` | §5.6 | A-12 |
| TLK-E-51 | 普遍 | 只读夹具、金标冻结 | §5.6 | A-11 |
| TLK-E-52 | 普遍 | RT-04 三项分列、不冒充 | §5.6 | A-01/12 |

**类型分布（合计 52）**：普遍型（The）**36**：01,03,05,07,08,09,10,11,13,14,19,20,21,22,24,25,27,28,29,31,32,33,35,36,37,39,40,42,43,46,47,48,49,50,51,52 ｜ 异常型（If）**7**：02,15,16,30,38,41,44 ｜ 状态型（While）**7**：04,06,18,23,26,34,45 ｜ 事件型（When）**1**：17 ｜ 可选型（Where）**1**：12。校验：36+7+7+1+1=52。

---

# 附录 B 问题台账（TLK-Q-01…14，待裁决）

> 本轮**未获裁决**；正文按「推荐」起草。进入设计前请一次性确认或改选；改选后回写正文与附录 A 落点。

| 编号 | 问题 | 选项（A/B/C） | 推荐 |
| --- | --- | --- | --- |
| **TLK-Q-01** | 输入用 `ParseDocument` 还是 `ToolResult`？ | A `&ParseDocument`（未截断）；B `ToolResult`（已被观察截断，召回受限）；C 双入口 | **A** |
| **TLK-Q-02** | 类型四值还是扩「事实/公式」六值？ | A 严格四值，事实/公式由映射表落到 `Concept`/`Method`；B 扩六值（须改 `sc-core`，越界）；C 工具侧自定义（与实体不一致，落库失败） | **A** |
| **TLK-Q-03** | 难度 1–5 还是 1–3？ | A `1..=5`（`SC-E-15`）；B `1..=3` 二次映射到 1/3/5；C 由调用方传标度 | **A** |
| **TLK-Q-04** | 候选来源是否就这 5 类信号？ | A 5 类；B 去掉 `Quote`（4 类）；C 加「段落首句含术语」（需词表，违反 E-25） | **A** |
| **TLK-Q-05** | 归一保留哪些符号？ | A `+ # . _ - / &`；B 仅字母数字（`C++`/`C#` 被打散）；C 保留全部（噪声进比较键） | **A** |
| **TLK-Q-06** | 别名来源是否限于三类？ | A 括号/引导词/全大写缩写；B 加斜体/加粗（块模型无字重，不可行）；C 不抽别名 | **A** |
| **TLK-Q-07** | 同文档合并字段取舍？ | A 最小索引的规范名/类型/难度 + 并集；B 末次覆盖；C 取最新块 | **A** |
| **TLK-Q-08** | 候选数/字段超限怎么处理？ | A 候选截断前 N + 标记；规范名超限丢弃、定义/引用截断、别名丢超出项；B 全部截断（造假名）；C 全部丢弃（召回骤降） | **A** |
| **TLK-Q-09** | 空文档与无候选语义？ | A 空文档 `Err(parse.empty_input)`；无候选 `Ok` 空列表 + 警告；B 都 `Err`；C 都 `Ok` | **A** |
| **TLK-Q-10** | 失败码与错误结构？ | A 复用 `ToolError`，借用 `parse.*`，不新增 `tool.*`；B 新增 `tool.*`；C 新增 `kp.*` 失败码 | **A** |
| **TLK-Q-11** | 结果外层用 `ToolResult` 还是新类型？ | A 新增 `KpExtractResult`/`KpExtractOutcome`，复用 `ToolError`；B 扩 `ToolResult`（破 9 字段、需升版本）；C 只返 `Vec<KpCandidate>`（丢警告/统计） | **A** |
| **TLK-Q-12** | 与 T-14 `tests/support` 如何共享？ | A 新增 `tests/support/kp.rs` + `mod.rs` 追加 1 行；B 复制 `fixtures_root`（重复）；C 全内联（膨胀） | **A** |
| **TLK-Q-13** | 是否动门禁脚本？ | A 不动（`sc-tools` 已在集合外，`checked=6`）；B 重新加入（倒退）；C 新增 kp 专用检查（不必要） | **A** |
| **TLK-Q-14** | RT-04 门槛与人工评分处置？ | A 门槛 `recall≥0.60`/`precision≥0.70`/`alias≥0.50`，人工评分独立记「未执行=未验证」；B 只做结构断言；C 模型评分（禁止） | **A** |

---

# 附录 C 冲突与对齐清单（只登记，不自行裁决）

| # | 主题 | 冲突双方 | 事实 | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **C-1** | 输入契约 | T-14 `ToolResult`（已按 200 块/2 万字截断）↔ 抽取需完整正文 | `contract.rs:94-104`；`TL-Q-06` | E-13/18 选 `ParseDocument`；Q-01 待裁决 | T-20 保留未截断文档，或 T-14 后续提供完整句柄 |
| **C-2** | 块模型 | 七类块 + `text` 为块渲染 ↔ 需句级边界 | `sc_parser/spec.md` §6.3/6.4 | 按块遍历，块内按标点/标记切句，不改块与 `text`（E-14） | 需句级偏移须改 `sc-parser`（跨任务，本任务不做） |
| **C-3** | 错误码 | T-14「不新增 `tool.*`、借用 `parse.invalid_option`」↔ 本任务需 `kp.*` 警告 | `TL-E-18`；`TL-Q-03` | 失败码只借 `parse.*`；`kp.*` 仅警告码（§6.4） | Q-10 确认「警告码≠失败码命名空间」 |
| **C-4** | 类型集合 | `SC-E-14` 四值 ↔ F3 四类 ↔ 用户「事实/公式」 | `knowledge.rs:26,37-72`；`project-overview.md:63` | E-36 四值封闭；E-37 映射归一 | Q-02；如需六值须先改 `sc-core` 并升 `SC-E-14` |
| **C-5** | 难度 | `SC-E-15` 1–5 ↔ 用户 1–3 | `knowledge.rs:74-100` | E-39 1–5 | Q-03；1–3 只能作展示档位 |
| **C-6** | 门禁 | T-14 `TL-E-46` 已移出骨架期 ↔ 本任务可能重复改 | `check_repo_hygiene.py:17` 已 6 项 | E-50 不改脚本 | Q-13；若回退到 7 项由 T-14 修复 |
| **C-7** | 测试支撑与预算 | `support/mod.rs` 共享 ↔ T-14 `tests 771>500` | `report.md:43`；support 92 行 | Q-12 推荐 A，只计 T-15 新增行 | T-14 后续压缩测试恢复 500 行 |
| **C-8** | 归一能力复用 | 期望复用 `sc-core` 归一 ↔ `text` 为 `pub(crate)` | `sc-core/src/lib.rs:11` | 自实现等价归一，不声称复用（G-03） | T-07 后续可提为 `pub`（本任务不做） |
| **C-9** | 实体与 ID | `Kp::try_new` 需 `KpId`/`SourceId`/时间 ↔ 本任务不生成 ID | `knowledge.rs:139-162,344` | E-46/47 只复用类型 | `SourceId` 由 T-08/T-17 提供；`quote` 可直接映射 |
| **C-10** | RT-04 与金标 | RT-04 要「快照+人工评分」↔ 无 kp 金标、无评分流水 | `fixtures/` 无 `kp/` | §7.2 拆三项，人工记未验证 | 实现阶段先建 5 篇人工金标（≥20 条）再冻结 |

---

# 附录 D 不在本任务范围

1. 正文/文档解析（T-09/T-10）；2. 图片取文（T-13）；3. 分词与语义归一（T-16）；4. 跨源去重/合并/冲突（T-17）；5. 树挂载与大纲（T-18/T-19）；6. 持久化与 ID（T-08）；7. 模型调用与积分（A3/T-20）；8. 工具注册表与 `kp_match`（T-17/T-20）；9. UI 与评分工具（T-24）；10. 实现与设计（不产出 `design.md`/`tasks.md`/`.rs`）。

---

# 附录 E 缺口登记（TLK-G-01…11，如实列出）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **TLK-G-01** | 无既有实现/规格 | 全仓仅 3 处引用（todo:70 + T-14 两处划出） | 本文件为首版；实现须另起设计与任务 |
| **TLK-G-02** | 无 kp 金标 | `fixtures/` 无 `kp/`，仅有解析金标 | RT-04 召回/精确/别名在实现前无法计算 |
| **TLK-G-03** | `sc-core` 归不可复用 | `lib.rs:11` `pub(crate) mod text` | 存在「两套归一语义」风险，须以等价用例约束 |
| **TLK-G-04** | T-14 测试预算已破 | `report.md:43`：`tests 771 > 500` | 共享 support 会加重；需明确行数归属 |
| **TLK-G-05** | 无真实调用方与文档持有者 | T-20/T-01 未开始；T-14 未暴露 `ParseDocument` 句柄 | 当前只能由测试桩直接调用 |
| **TLK-G-06** | 观察截断造成信息损失 | `TL-Q-06` 20 000 字符/200 块 | 误用 `ToolResult` 会长文召回显著下降 |
| **TLK-G-07** | 类型口径不一致 | `SC-E-14` 四值 ↔ 用户「事实/公式」 | 坚持六值须先改 `sc-core`（跨 T-07） |
| **TLK-G-08** | RT-04 人工可接受率无法自证 | 不联网、不调模型 | 只能以金标 + 人工抽检；未执行即未验证 |
| **TLK-G-09** | 无领域专用语料 | 无 `framework/`，以 `fixtures/web/` 5 页代理 | 结论须注明「代理语料」 |
| **TLK-G-10** | 规则抽取与语义抽取的能力差 | 无法识别隐含知识、同义改写、跨段指代 | 召回门槛 0.60 为起草值，可能偏乐观 |
| **TLK-G-11** | 白名单无 T-15 条目 | `contracts.py` 115 条，无 `T-15`；本 crate 零外部依赖 | 引入任何外部包须先裁决并登记 |

---

# 附录 F 编写期核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测 |
| --- | --- | --- |
| T-15 锚点 | `grep -n "T-15" docs/todo.md` | 第 **70** 行，F3，`sc-tools`，未开始 0% |
| T-14 交付 | `wc -l crates/sc-tools/{src,tests}/*.rs` | src 7 模块（lib 18）；tests 771（support 92） |
| 门禁 | `sed -n '10,20p' scripts/check_repo_hygiene.py` | 差集含 `sc-core/sc-ingest/sc-tools` → 6 项 |
| `sc-index` | `ls crates/sc-index/src` | 仅 `lib.rs` 3 行（空壳） |
| 类型/难度 | `knowledge.rs:26,37-100` | 四值封闭；1–5；200/4 000/20×100/2 000 |
| 归一可复用性 | `sc-core/src/lib.rs:11`、`text.rs` | `pub(crate) mod text` → 跨 crate 不可用 |
| 输入契约 | T-14 报告 §2 + `sc_parser/spec.md` §6.4 | `ParseDocument{blocks,text,metadata,confidence,warnings,stats}`；七类块 |
| 夹具 | `ls fixtures fixtures/web fixtures/docs/rt03` | 无 `framework/`、无 `kp/`；web 10 页、rt03 4 文件 |
| 本轮写入范围 | `git status --short` | 仅新增本文件；未改上游与任何 `.rs` |