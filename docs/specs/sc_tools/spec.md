# 需求规格 · sc-tools 来源接入/解析/图片理解工具切片（T-14）

> 版本：v0.1 ｜ 2026-11-24 ｜ 状态：**TL-Q-01…15 已裁决（全采信推荐）；待进入设计** ｜ EARS 条款：**48 条**（`TL-E-01…TL-E-48`，连续编号；类型分布见附录 A）
> 特性锚点：**F1 F2**；对应 `docs/todo.md` 第 69 行 **T-14**「工具：`source_ingest` / `source_parse` / `image_understand`」，crate 为 `sc-tools`（A5 工具层）
> 上游基线：`docs/specs/workspace_skeleton/spec.md`（§5.1.1 `sc-tools`=A5「15 个工具」、§5.2.1-3 允许依赖边、§4.5 兼容性、§5.5.1-7 L1 分层）· `docs/specs/sc_parser/spec.md`（`SC3-E-*`、`ParseRequest`/`ParseOptions`/`ParseOutcome`/`FailureCode`）· `docs/specs/sc_parser_docs/spec.md`（`SC4-E-*`、T-10 统一入口）· `docs/specs/sc_image/spec.md`（`IM-E-*`、`api_image::{preprocess, extract, VisionPort}`）· `docs/specs/sc_ingest/spec.md`（`SI-E-*`、`take_payload`、`ingest.*`）· `docs/specs/sc_extension/spec.md`（`EX-E-*`、`{url, html}` 与 5 MiB）
> 上游方案依据：`docs/architecture.md` §2 A5「工具层：15 个工具的 schema 与实现，副作用与幂等声明；不直连云服务」· §4.1 数据流 · §6 上下文预算（工具观察 55%、禁止截断 JSON）· `docs/development.md` §1.1（业务语言 Rust）· §4.1（`XxxError`、禁裸 `unwrap`）· §4.4（工具调用产出 `run_id`/`step`/`tool`/`duration_ms`/`credit`/`ok`）· §6（测试策略）· `docs/project-overview.md` §8 硬约束 4/5

> **隔离声明（硬约束）**
> 1. 本规格使用**独立编号空间**：EARS `TL-E-01…TL-E-48`、验收项 `TL-A-01…TL-A-12`、问题与裁决 `TL-Q-01…TL-Q-15`、缺口 `TL-G-01…TL-G-12`。**不重定义** T-06 的 `A1–A12`/`I-1…I-4`、T-07 的 `SC-E-*`、T-09 的 `SC3-E-*`/`SC3-A*`、T-10 的 `SC4-E-*`/`SC4-A-*`、T-11 的 `SI-E-*`/`SI-A-*`/`SI-Q-*`/`SI-G-*`、T-12 的 `EX-E-*`/`EX-A-*`/`EX-Q-*`/`EX-G-*`、T-13 的 `IM-E-*`/`IM-A-*`/`IM-Q-*`/`IM-G-*`。
> 2. 本规格**不修改** `docs/specs/**` 的任何既有文件、`docs/todo.md`、`docs/architecture.md`、`docs/development.md`、`docs/project-overview.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`。发现冲突只在附录 C/E 登记，不回写上游。
> 3. 本规格**只描述「做什么」**：不写 `design.md`、不写 `tasks.md`、不创建或修改任何 `.rs`、不运行 `cargo`/测试、不实现工具。
> 4. 本规格**不假设**已有 T-14 代码、已有 15 工具注册表、已有 Agent 运行时（T-20）与宿主（T-01）。工具调用方在 T-14 内只以测试桩形式存在。
> 5. 本规格的 15 项关键口径已由用户在 2026-11-24 全采信推荐（附录 B）；正文按该裁决执行，不再保留「未裁决」口径。

> **起始状态（2026-11-24 只读核对，命令输出为实测）**
> - `crates/sc-tools/src/lib.rs` 为 **3 行** `//!`（职责 / 组件 / 本 crate 不做），**无任何公开入口**；`crates/sc-tools/src/` 下另有 `bin/gen_docs.rs`（T-10 遗留的离线夹具生成器，使用 `sc-parser` 的 `fixture-gen` feature 并写盘）。
> - `crates/sc-tools/Cargo.toml` 依赖：`sc-core`、`sc-parser`（`features = ["fixture-gen"]`）、`sc-index`、`sc-store`、`sc-gateway`，**无任何外部依赖**；与 `workspace_skeleton/spec.md` §5.2.1-3 的 5 条允许边一致。
> - `sc-tools` **仍在** `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 内（实测集合 7 项：`sc-agent/sc-cli/sc-gateway/sc-index/sc-parser/sc-store/sc-tools`），入口受 `ENTRY_MAX_LINES=15` 与业务关键字（`use `/`struct `/`enum `/`impl `/`trait `/`const `/`static `）限制。
> - `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 实测 **115 条**，`owner_task` 分布：`T-09` 51、`T-11` 38、`T-13` 17、`T-10` 7、`T-08` 2；**无 `T-14` 条目**。
> - `sc-parser` 公开面实测：`api::{ParseRequest, ParseOptions, ParseOutcome, ParseDocument, ParseFailure, FailureCode}`、`pipeline::{parse, parse_observed}`、`api_image::{preprocess, extract, VisionPort, ImageOptions, ImageMeta, IMAGE_CONTRACT_VERSION}`（`api_image` 通过 `pub use` 暴露 `preprocess`/`extract`）；`ParseOptions` 含 `format_hint: Option<String>`（T-10 规格 §7.1 把它写在 `ParseRequest`，实测在 `ParseOptions`，见 `TL-G-06`）。
> - `sc-ingest` 公开面（T-11 报告）：`bootstrap`/`IngestConfig`/`Bootstrap`/`SecretToken`/`IngestServer`/`IngestStats`/`BootstrapError`；`IngestServer::take_payload()` 为容量 1 的取走动作；成功码 `202 + ingest.accepted`。
> - `fixtures/` 实测：`web/`（10 页 + `edge/` + `expected/`）、`docs/`（`edge/`、`expected/`、`gen/`、`rt03/`）、`images/`（**仅 `README.md`**，无 `input/`/`expected/`，T-13 的 `IM-A-14` 未成立）。
> - 工具链实测：`rust-toolchain.toml` = `1.89.0`；根 `Cargo.toml` = `rust-version = "1.89"`；`docs/specs/workspace_skeleton/spec.md` §4.5-1 仍写「MSRV 1.85」（既有口径不一致，`TL-G-10`）。
> - 全仓检索 `source_ingest`/`source_parse`/`image_understand`：**除 `docs/todo.md` 第 69 行与上游规格的引用外，没有任何实现或规格**；`docs/specs/sc_tools/` 在本次创建前不存在。

> **范围**：只覆盖三个工具在 `sc-tools` 内的**参数校验、对既有能力的编排委派、结果映射**，以及与之配套的错误码边界、截断、幂等/并发、日志脱敏、测试与 fixture 口径。**不含** HTTP 接收实现（T-11）、扩展投递（T-12）、正文/文档解析算法（T-09/T-10）、图片解码/缩放/取文实现（T-13）、知识点抽取（T-15）、去重（T-17）、落库（T-08）、Agent 循环与上下文预算（T-20）、UI（T-24）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把三个 Agent 工具调用规范化为对既有解析/图片能力的受控委派，实现工具层的最小编排与结果映射。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 工具调用 | Agent 运行时（T-20 后续）/ 测试桩 | 工具名 + 参数；参数形态见 §6；不含模型调用细节 |
| I-2 | 来源载荷 | 调用方 / T-11 接收服务（可选，见 `TL-Q-01`） | `url` 必填；`html` 或 `bytes`（二选一，默认口径）；`content_type`/`format_hint` 可选 |
| I-3 | 解析请求 | 调用方 | 待解析字节 + `url`/`content_type`/`ParseOptions`；**格式由 `sc-parser` 判定**，工具层不分派 |
| I-4 | 图片字节与元信息 | 调用方（宿主/UI 采集后传入） | 单张图片完整字节 + `file_name`/`source_url`/`declared_mime`/`locale_hint`；**不接受路径或 URL** |
| I-5 | 注入句柄 | 调用方 | `Option<&dyn VisionPort>`（图片取文端口）；`Option<&IngestServer>`（仅 `TL-Q-01` 选 B 时）；**工具层只读使用** |
| I-6 | 截断与观测参数 | 调用方 / 默认值 | `max_observation_chars`、`max_observation_blocks`；默认值见 `TL-Q-06` |
| I-7 | 金标与夹具 | `fixtures/web/`、`fixtures/docs/`、`fixtures/images/`（只读） | 解析金标与图片金标；图片金标当前缺失（`TL-G-02`） |

> 本组件**没有**用户直接操作入口、定时任务、消息订阅；它是**同步 CPU/编排组件**，由 Agent 运行时或宿主决定并发、超时与重试（`development.md` §4.2 对 CPU 密集组件的要求同样适用于其委派目标）。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 工具结果 | Agent 运行时 / 测试 | `ToolOutcome`：成功为 `ToolResult`（字段见 §6.5），失败为 `ToolError`（码 + 来源 + 截断 detail） |
| O-2 | 来源登记结果 | 同上 | `source_ingest` 的接受长度、内容类型、格式提示、可解析性、告警；**不含 ID/hash/持久化** |
| O-3 | 解析映射结果 | 同上 | `source_parse` 的 blocks/text/metadata/confidence/warnings/stats 映射（按 `TL-E-19` 截断） |
| O-4 | 图片理解映射结果 | 同上 | `image_understand` 的 blocks/text/metadata/confidence/warnings/stats 映射（按 `TL-E-19` 截断） |
| O-5 | 观测计数 | 调用方注入的观察者 / 测试 | 委派次数、输入字节、输出字符、块数、截断标记；**不含时间字段、不含正文** |
| O-6 | 依赖与门禁证据 | 验收 / 评审 | 依赖树、白名单双向差集、零外访/零写盘/日志检索结果、骨架期集合状态 |

## 1.4 职责边界

**本组件负责：**

1. **参数校验**：工具名、字段集合、类型、取值范围、互斥组合的封闭校验（`TL-E-15`/`TL-E-16`），校验失败不进入委派。
2. **编排委派**：把 `source_ingest` 的载荷整理为来源登记映射，把 `source_parse` 委派给 `sc_parser::pipeline::parse`，把 `image_understand` 委派给 `sc_parser::api_image::extract`；**每个工具只有一个委派点**（`TL-E-31`/`TL-E-37`）。
3. **结果映射**：把 `ParseDocument`/`ImageDocument` 映射为工具结果字段，按 `TL-E-19` 做结构完整、字段内截断。
4. **错误映射边界**：按 `TL-Q-03`（采信 A）只透传上游失败码并标注来源，不新增 `tool.*` 码（`TL-E-18`）。

**本组件不做以下事项：**

1. **不重写 `sc-parser`（T-09/T-10）**：不做格式嗅探、不按格式分支、不做 HTML/PDF/DOCX/Markdown 解析、不修改 blocks/text/metadata/confidence/stats（`SC3-E-64`、`SC4-E-07`…）。
2. **不重写 `sc-image`（T-13）**：不做图片解码、EXIF、缩放、alpha、编码、尺寸上限判定、图片失败码定义；只调用 `api_image::extract` 并透传结果（`IM-E-14`…`IM-E-45`）。
3. **不重写 `sc-ingest`（T-11）**：不启动监听、不生成/校验/消费 token、不做 Host/Origin/Content-Type 校验、不新增 `ingest.*` 码（`SI-E-36`/`SI-E-37`）。
4. **不联网、不调用模型**：不包含 `std::net`/HTTP 客户端/DNS；不实现 `VisionPort`、不构造 prompt、不持有模型客户端、不消费积分（`SC3-E-65`、`IM-E-34`、`architecture.md` §2 A5）。
5. **不写盘**：三个工具运行路径不创建/写入/删除任何文件（`TL-E-08`）；`gen_docs` 离线夹具生成器不在该条款约束内（`TL-G-05`）。
6. **不落库、不生成领域实体**：不生成 `SourceId`/`KpId`/ULID、不构造 `sc-core::Source`/`Kp`、不计算 `content_hash`、不做去重（`SC3-E-64/67`、`SI-E-37`、`IM-E-14`）。
7. **不做知识点抽取**：`kp_extract` 属 T-15，本任务不产出 `Kp`、不判断难度/类型。
8. **不定注册表**：不定义 15 工具的全局 schema/registry 归属；本任务只提供三个工具入口，registry 与工具循环归 T-20（`TL-Q-07`）。

> 边界判定口径：凡是「读业务字段后作出业务判断（格式、正文、知识点、去重、积分）」的行为，都不属于本组件；本组件只判断「这次工具调用是否被允许，以及把既有能力的结果装进工具结果」。

---

# 2. 领域术语

**工具（tool）**
: Agent 可调用的原子能力；本任务只包含 `source_ingest`、`source_parse`、`image_understand` 三个。

**工具调用（tool invocation）**
: 一次「工具名 + 参数 + 注入句柄」的同步调用；工具层对它做校验、委派与映射，不承担重试与超时。

**工具调用方**
: 发起工具调用的上层，正常形态为 Agent 运行时（T-20），T-14 阶段以测试桩与宿主替身代替。

**被委派能力**
: 工具层调用但不实现的既有能力：`sc-parser` 的 `pipeline::parse`（T-09/T-10 统一入口）与 `api_image::extract`（T-13 图片取文入口）；可选包含 `sc-ingest` 的 `take_payload`（仅当 `TL-Q-01` 选 B）。

**来源登记（source ingest）**
: `source_ingest` 对一份来源载荷做字段校验并返回登记结果的动作；**不是** HTTP 接收、**不是**落库、**不是**去重。

**来源载荷**
: `source_ingest` 的参数对象；默认口径为 `{url, html}` 或 `{url, bytes}`，字段语义与上限对齐 T-11 §7.1（5,242,880 B）。

**解析委派（parse delegation）**
: `source_parse` 把字节与选项原样交给 `sc_parser::pipeline::parse` 的单次调用；工具层不做格式分派。

**图片理解委派（image delegation）**
: `image_understand` 把单张图片字节、元信息、选项与可选 `VisionPort` 原样交给 `sc_parser::api_image::extract` 的单次调用。

**观察截断（observation truncation）**
: 工具结果进入 Agent 上下文前，对 `text` 与 `blocks` 按上限做的**结构完整、字段内截断**；禁止把 JSON 截半（`architecture.md` §6）。

**工具结果（ToolResult）**
: 成功时返回的封闭字段集合：`blocks`/`text`/`metadata`/`confidence`/`warnings`/`stats`/`truncated`；不含原始字节、不含端口/凭据。

**工具错误（ToolError）**
: 失败时返回的封闭结构：被委派能力码或工具参数码 + `source` 标注 + `detail`（≤32 字符）；不含正文、base64、token、堆栈。

**注入句柄（injected handle）**
: 调用方以引用形式传入、工具层只读使用的对象：`Option<&dyn VisionPort>`、必要时 `Option<&IngestServer>`；工具层不得持有、缓存或消费它。

**裁决口径（采信推荐）**
: 附录 B 的「默认口径」列即 2026-11-24 用户全采信推荐的最终裁决；正文按此执行。

---

# 3. 角色与边界

## 3.1 核心角色

1. **工具调用方（Agent 运行时 T-20 / 测试桩）**：发起工具调用、提供参数与注入句柄、决定重试/超时/并发、消费工具结果。
2. **宿主进程（T-01 后续）**：采集页面与图片字节、持有 `IngestServer` 与 `VisionPort` 实现、决定是否把句柄注入工具。
3. **测试与评审者**：构造参数矩阵、执行 `tl_` 用例、核对错误码/截断/门禁证据。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| `sc-parser`（A6，已实现） | 进程内函数调用：`pipeline::parse` / `api_image::extract`；工具层不访问其内部模块 |
| `sc-ingest`（A1 局部，已实现） | 仅当 `TL-Q-01` 选 B 时调用 `take_payload`（只读交付）；不调用监听/token 能力 |
| `VisionPort` 实现（crate 之外，由宿主/Agent 注入） | 工具层只透传引用；网络与模型发生在实现侧，不在本组件 |
| 测试夹具（只读） | `fixtures/web/`、`fixtures/docs/`、`fixtures/images/`；不写、不联网 |

> 本组件**不连**云服务、**不连**模型网关、**不连**数据库；依赖树中不得出现网络客户端与模型客户端。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor "工具调用方\n(Agent T-20 / 测试桩)" as UP
participant "sc-tools\nsource_ingest / source_parse / image_understand" as T
participant "sc-parser\npipeline::parse (T-09/T-10)" as P
participant "sc-parser\napi_image::extract (T-13)" as I
participant "sc-ingest\nIngestServer (T-11, 可选)" as G
participant "VisionPort 实现\n(注入方，crate 之外)" as VP

UP --> T : tool + args(+ 注入句柄)
T --> T : 参数校验 → 委派 → 结果映射
T --> P : parse(&ParseRequest) 恰 1 次
P --> T : ParseOutcome
T --> I : extract(bytes, meta, options, port?) 恰 1 次
I --> VP : 取文（仅在 port 注入时）
VP --> I : VisionText / VisionError
I --> T : ImageOutcome
T --> G : take_payload()（仅 TL-Q-01 选 B，只读）
G --> T : Option<Payload>
T --> UP : ToolOutcome
note right of T
  零网络、零写盘、零模型
  不持有全局状态
  错误码只透传 + 标注来源
end note
@enduml
```

图中不展示工具层内部模块划分，不展示 `sc-parser` 内部结构，不展示模型调用细节。

---

# 4. DFX 约束

> 本章 13 条均为 EARS 条款（`TL-E-01…TL-E-13`），验收落点见 §7。数值为预算值；若实现期确认不可达，必须按 `TL-E-02` 记录实测并申请修订，不得把测试改成「只打印不断言」。

## 4.1 性能

1. **工具自身开销预算（TL-E-01）**（普遍型）：The sc-tools shall 在 release 构建、4 核 / 8 GB 参考机上，把「参数校验 + 结果映射」的工具自身开销控制在 p95 ≤ 5 ms/次；`source_parse` 与 `image_understand` 的计时区间**不含**被委派能力的耗时与 `VisionPort` 取文耗时。
   a. 触发条件：单次工具调用、默认参数、不含 fixture 首次读入。
   b. 系统行为：三个工具均以借用方式传递字节，不复制第二份与输入等长的缓冲；结果只保留截断后的字符串。
   c. 可复核证据：`cargo test -p sc-tools --release tl_perf_ -- --ignored --nocapture` 打印 `tool_overhead_p95_ms`，任一 > 5 即该项不通过。
   d. 验收落点：`TL-A-04`、`TL-A-05`、`TL-A-06`。

2. **超预算如实登记（TL-E-02）**（异常型）：If 任一工具自身开销超过 `TL-E-01` 的预算，then the 验收报告 shall 记录实测值、样本量、构建 profile、是否含 fixture 文件 IO，并把该项判为「未通过」，不得写「接近预算」「基本满足」。
   a. 触发条件：任一预算超限。
   b. 系统行为：报告分「实测 / target / budget / verdict」四列，不修改预算以凑绿。
   c. 可复核证据：报告中每个性能数字都能由命令原文复核；缺任一列即判失败。
   d. 验收落点：`TL-A-11`。

3. **计时不由组件内部承担（TL-E-03）**（普遍型）：The sc-tools shall 不读取系统时钟、不使用 `Instant::now`/`SystemTime::now` 作为业务逻辑、统计或超时来源；耗时测量只允许出现在 `#[cfg(test)]` 或 `tests/` 内。
   a. 触发条件：任何源码审查。
   b. 系统行为：工具统计只包含可复算的字节/字符/块数计数，不包含时间字段。
   c. 可复核证据：`grep -rn "Instant::now\|SystemTime::now" crates/sc-tools/src` → 命中 0（排除 `#[cfg(test)]` 段，且逐处说明）。
   d. 验收落点：`TL-A-09`。

## 4.2 可靠性

4. **确定性（TL-E-04）**（状态型）：While 工具名、参数、注入句柄与被委派能力的返回完全相同，the sc-tools shall 产生逐字节相同的工具结果（含错误码、截断标记与统计），不得依赖哈希容器迭代顺序、随机数、线程调度或系统时间。
   a. 触发条件：同一输入重复执行 100 次。
   b. 系统行为：映射使用有序结构；无可变全局状态；注入桩返回值固定。
   c. 可复核证据：`sha256` 单一；`runs=100`；错误场景的码与 detail 恒等。
   d. 验收落点：`TL-A-09`。

5. **失败面不 panic（TL-E-05）**（普遍型）：The sc-tools shall 把全部错误路径表达为 `ToolOutcome::Err(ToolError)`，不得使用 `unwrap()`/`expect()`/`panic!`/`unreachable!`/`unimplemented!`，不得因索引越界、整数除法或 `as` 截断而 panic（测试模块内断言除外）。
   a. 触发条件：任何截断参数、非法 UTF-8、超限输入、注入句柄缺失、上游返回错误。
   b. 系统行为：错误落到封闭结果；不返回半成品。
   c. 可复核证据：`grep` 源码命中 0；1,000 个确定性变异参数后 `panic_count=0`、`abort_count=0`。
   d. 验收落点：`TL-A-08`。

6. **有界资源（TL-E-06）**（状态型）：While 输入字节不超过被委派能力的上限（T-09 8 MiB、T-10 见 `SC4-E-20`/§7.4、T-13 20 MiB），the sc-tools shall 不额外分配与输入等长的第二份缓冲，工具层峰值额外内存 ≤ 1 MiB + 截断上限；不得因资源耗尽 abort 或 OOM。
   a. 触发条件：上限内输入、默认参数。
   b. 系统行为：只借用 `&[u8]`；结果按 `TL-E-19` 截断后保留。
   c. 可复核证据：24 MP 图片 + 8 MiB HTML 用例 `peak_extra_mb ≤ 1`；`oom=false`。
   d. 验收落点：`TL-A-11`。

## 4.3 安全性

7. **零外访（TL-E-07）**（普遍型）：The sc-tools shall 不包含 `std::net`、HTTP 客户端、`TcpStream`、DNS 查询、远程 URL 加载；工具参数中的 `url`/`source_url` 只作字符串透传，不解析、不请求。
   a. 触发条件：任何构建与运行。
   b. 系统行为：依赖树无网络客户端；源码无网络关键字。
   c. 可复核证据：`grep -rn "std::net\|reqwest\|ureq\|TcpStream\|lookup_host\|ToSocketAddrs" crates/sc-tools/src` → 0；`cargo tree -p sc-tools` 中网络客户端命中 0。
   d. 验收落点：`TL-A-10`。

8. **零写盘（TL-E-08）**（普遍型）：The sc-tools 的三个工具**运行路径** shall 不创建、不写入、不删除任何文件或目录；不使用临时文件、不写缓存、不写日志文件、不回写 EXIF。`gen_docs` 离线夹具生成器不属于本条款约束对象（`TL-G-05`）。
   a. 触发条件：任何工具运行阶段（成功、失败、超限、端口缺失）。
   b. 系统行为：全部缓冲驻留内存；日志只经调用方观察者或标准流。
   c. 可复核证据：`grep -rn "std::fs\|File::\|OpenOptions\|create_dir\|tempfile" crates/sc-tools/src` 在**非 `bin/gen_docs.rs`** 路径命中 0；运行前后工作树（排除 `target/`）与 `$TMPDIR` 新增条目 0。
   d. 验收落点：`TL-A-10`。

9. **日志与错误最小暴露（TL-E-09）**（普遍型）：The sc-tools shall 在 `ToolError.detail`、`warnings[].detail`、结果摘要与调用方观测字段中把文本、URL、文件名截断到不超过 32 个 Unicode 字符并追加 `…`；不得输出正文全文、图片字节、base64 片段、token、端口、模型名或堆栈。
   a. 触发条件：任何错误、告警或观测输出。
   b. 系统行为：只输出失败码、字段名、上限值、长度与哈希前 8 字节；观测字段集合封闭。
   c. 可复核证据：500 字符输入触发失败时 `detail` 内片段长度 ≤ 33；`base64`/`data:image`/`token`/`X-Ingest-Token` 关键字在源码与结果中命中 0。
   d. 验收落点：`TL-A-08`。

## 4.4 可维护性

10. **schema 与错误映射集中登记（TL-E-10）**（普遍型）：The sc-tools shall 把三个工具的名称、参数 schema、上限默认值、结果字段与错误映射集中在单一规则模块内，不得散落在分支中；不得出现站点名、设备名、模型名硬编码。
    a. 触发条件：源码审查。
    b. 系统行为：规则表可被单元用例读取；工具名集合恰为三元素。
    c. 可复核证据：`rules_table_found=true`；工具名字面量计数 = 3；设备名/站点名/模型名命中 0。
    d. 验收落点：`TL-A-03`。

11. **公共 API 契约文档（TL-E-11）**（普遍型）：The sc-tools shall 为每个公共类型、公共常量与公共工具入口提供 `///` 文档注释，并写明「是否有副作用、是否幂等、失败时是否已产生部分输出、是否持有全局状态」。
    a. 触发条件：`cargo clippy -p sc-tools --all-targets -- -D warnings`。
    b. 系统行为：文档逐项存在；是否启用 `#![deny(missing_docs)]` 见 `TL-Q-07`，但未启用也必须逐项写。
    c. 可复核证据：`cargo fmt --all -- --check` 与上述 clippy 均退出 0；公共项文档覆盖率 100%。
    d. 验收落点：`TL-A-12`。

## 4.5 兼容性

12. **工具契约版本（TL-E-12）**（可选型）：Where 工具参数或结果结构新增字段，the sc-tools shall 以 `tool_contract_version` 常量标识（初始值见 `TL-Q-08`），新增字段必须可选且有默认值；删除或改义字段必须提升主版本并在本规格登记。
    a. 触发条件：后续任务扩展工具参数或结果。
    b. 系统行为：旧调用方不传新字段仍可编译运行；默认值写明。
    c. 可复核证据：`grep -rn "tool_contract_version" crates/sc-tools/src` → 常量存在且与 §6 字段表一致。
    d. 验收落点：`TL-A-03`。

13. **工具链与 MSRV（TL-E-13）**（普遍型）：The sc-tools shall 使用 workspace 统一的 `edition = "2024"` 与 `rust-version`（仓库实测 1.89）；新增依赖的 MSRV 不得高于仓库实测工具链 `1.89.0`。
    a. 触发条件：引入任何新依赖。
    b. 系统行为：依赖选型记录实测 MSRV；不满足即不引入。
    c. 可复核证据：`rustc --version`；`cargo metadata` 中 `rust-version`；新依赖 MSRV 实测行。
    d. 验收落点：`TL-A-10`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。本章规则均为**业务口径**；`TL-Q` 已裁决处按附录 B 的采信推荐口径执行，并保留问题编号以便追溯。

## 5.1 通用工具契约

### 5.1.1 业务规则

1. **只做校验/编排/映射（TL-E-14）**（普遍型）：The sc-tools shall 只执行「工具名与参数校验 → 委派既有能力 → 结果映射」三步；不得实现正文抽取、格式解码、图片解码/缩放/取文、HTTP 接收、去重、落库或积分记账。
   a. 触发条件：任何工具调用。
   b. 系统行为：三个工具各只有一处委派点；无重复算法实现、无复制上游失败码枚举定义。
   c. 可复核证据：委派点计数 = 3；`decode`/`resize`/`exif`/`token`/`content_hash` 等算法关键字命中 0；`cargo tree -p sc-tools` 不出现新增外部依赖。
   d. 验收落点：`TL-A-03`、`TL-A-04`、`TL-A-05`、`TL-A-06`。

2. **工具名封闭（TL-E-15）**（普遍型）：The sc-tools shall 只暴露 `source_ingest`、`source_parse`、`image_understand` 三个工具名；本任务不新增第 4 个工具名或别名。
   a. 触发条件：工具分派或规则表读取。
   b. 系统行为：名称集合封闭；未知工具名 → 参数错误（字段 `tool`）。
   c. 可复核证据：工具名字面量计数 = 3；未知名称用例 1 个命中参数错误。
   d. 验收落点：`TL-A-03`。

3. **未知字段与越界参数拒绝（TL-E-16）**（异常型）：If 工具参数含未登记字段、类型错误或取值越界，then the sc-tools shall 返回参数错误并给出字段名，**不进入委派**。
   a. 触发条件：逐字段越界（≥10 组）、未知字段、类型错误、互斥组合冲突。
   b. 系统行为：字段名进入 `detail`（≤32 字符）；委派计数为 0；不返回部分结果。
   c. 可复核证据：全部用例命中参数错误；`delegate_calls=0`；`detail` 含字段名。
   d. 验收落点：`TL-A-03`。

4. **结果统一类型（TL-E-17）**（普遍型）：The sc-tools shall 以单一 `ToolOutcome = Ok(ToolResult) | Err(ToolError)` 表达结果；成功与失败互斥；不得用「空字段 + 布尔标记」表达失败。
   a. 触发条件：任何调用结束。
   b. 系统行为：类型层互斥；`Err` 不携带正文/块/元数据。
   c. 可复核证据：`mixed_state=0`；`partial_on_fail=0`。
   d. 验收落点：`TL-A-07`。

5. **错误码命名空间边界（TL-E-18）**（普遍型）：The sc-tools shall 按 `TL-Q-03`（采信 A）**不定义新的 `tool.*` 失败码**，只透传被委派能力的既有码（`parse.*`、`image.*`），并在结果中以 `source` 字段标注来源（`parse`/`image`/`tool`）；不得把 `ingest.*` 码用于工具层。
   a. 触发条件：任何失败。
   b. 系统行为：错误码集合 ⊆ `parse.* ∪ image.*`（+ 裁决后的 `tool.*`）；参数错误使用 `tool.` 命名空间的前提是 `TL-Q-03` 已裁决。
   c. 可复核证据：码集合与上游差集为空；`ingest.` 在 sc-tools 源码与结果中命中 0；`unknown_code=0`。
   d. 验收落点：`TL-A-07`。

6. **结果截断（TL-E-19）**（普遍型）：The sc-tools shall 按 `max_observation_chars`（默认值见 `TL-Q-06`）截断 `text` 字段并置 `truncated=true`；`blocks` 截断为前 `max_observation_blocks` 块（默认值见 `TL-Q-06`）且保持块类型与顺序；**不得截断 JSON 结构**，不得把截断伪装为完整结果。
   a. 触发条件：结果字符数或块数超限。
   b. 系统行为：结构完整、字段内截断；不新增第 8 类块；`truncated` 与 `stats` 同步。
   c. 可复核证据：超限用例 `truncated=true`、JSON 可解析；块类型 ⊆ 七类；`char_count` 为截断后值。
   d. 验收落点：`TL-A-08`。

7. **幂等（TL-E-20）**（状态型）：While 同一工具名、参数与注入句柄重复调用，the sc-tools shall 产生相同结果；不得记忆调用历史、不得缓存、不得消费一次性凭据。
   a. 触发条件：同一调用重复 100 次。
   b. 系统行为：无状态；不修改注入句柄；不写缓存。
   c. 可复核证据：`sha256` 单一；注入桩状态前后相等。
   d. 验收落点：`TL-A-09`。

8. **不重试/不超时/不取消（TL-E-21）**（普遍型）：The sc-tools shall 对被委派能力只调用一次，不实现重试、退避、超时计时或取消；重试/超时由 Agent 运行时（T-20）或调用方负责。
   a. 触发条件：被委派能力返回错误或变慢。
   b. 系统行为：委派调用次数恒为 1；不读时钟、不 sleep。
   c. 可复核证据：桩计数 `delegate_calls=1`（错误场景亦然）；`sleep`/`retry` 关键字命中 0。
   d. 验收落点：`TL-A-09`。

9. **并发安全（TL-E-22）**（状态型）：While 多个工具调用并发执行，the sc-tools shall 不持有可变全局状态、不使用 `static mut`/`OnceLock` 缓存结果；同一进程可并发调用不同工具（注入句柄的线程安全由调用方保证）。
   a. 触发条件：并发 8 个工具调用。
   b. 系统行为：无全局可变状态；句柄以 `&` 借用；结果局部构造。
   c. 可复核证据：`static mut`/`lazy_static`/`OnceLock` 命中 0；并发用例 `panic_count=0` 且结果与串行一致。
   d. 验收落点：`TL-A-09`。

10. **注入句柄只读使用（TL-E-23）**（普遍型）：The sc-tools shall 对注入的 `VisionPort`/`IngestServer` 只读使用，不改变其状态、不消费 token、不预检积分、不记账；端口号与凭据不得进入工具结果或观测字段。
    a. 触发条件：任何注入调用。
    b. 系统行为：只调用只读/取走类方法（`take_payload` 属取走，仅在 `TL-Q-01` 选 B 时允许）；不调用 `shutdown` 等控制面方法。
    c. 可复核证据：注入桩状态前后相等；`token`/`port`/`credit` 关键字在结果与观测中命中 0。
    d. 验收落点：`TL-A-08`、`TL-A-09`。

### 5.1.2 交互流程

```plantuml
@startuml
participant "工具调用方" as UP
participant "sc-tools\n(sc_ingest / sc_parse / image_understand)" as T
participant "规则表" as R
participant "被委派能力" as D

UP -> T : tool + args + 注入句柄
T -> R : 工具名封闭校验 + 参数 schema 校验
alt 未登记工具 / 未知字段 / 越界
  T --> UP : Err(参数错误 + 字段名)
else 通过
  T -> D : 委派恰 1 次
  alt 上游失败
    T --> UP : Err(上游码 + source + detail)
  else 上游成功
    T -> T : 结果映射 + 截断（结构完整）
    T --> UP : Ok(ToolResult)
  end
end
note right of T : 无重试、无计时、无缓存、无全局状态
@enduml
```

### 5.1.3 异常场景

1. **未登记工具名**
   a. 触发条件：调用 `source_ingest_v2` 等未登记名称。
   b. 系统行为：参数错误，字段 `tool`；不委派。
   c. 用户感知：稳定参数错误码 + 字段名。
2. **参数同时提供互斥字段**
   a. 触发条件：`source_ingest` 同时给 `html` 与 `bytes`；`image_understand` 同时给字节与 base64。
   b. 系统行为：参数错误，字段为冲突项；不委派（`TL-Q-04` 采信 A：base64 一律视为非法）。
   c. 用户感知：稳定参数错误码。
3. **上游返回超长 detail**
   a. 触发条件：被委派能力返回 200 字符 detail。
   b. 系统行为：按 `TL-E-09` 截断到 ≤32 字符 + `…`；不改变失败码。
   c. 用户感知：可诊断码 + 截断 detail。

---

## 5.2 source_ingest：来源接入与登记

### 5.2.1 业务规则

1. **来源输入形态（TL-E-24）**（普遍型）：The sc-tools shall 以**显式参数**接收来源作为 `TL-Q-01`（采信 A）的唯一形态：`url` 必填；`html` 或 `bytes` 二选一；可选 `content_type`/`format_hint`。不得在工具内部启动 HTTP 监听、绑定端口或读取网络。
   a. 触发条件：任何 `source_ingest` 调用。
   b. 系统行为：参数校验后进入来源登记映射；不调用 `sc-ingest` 的 `bootstrap`/`bind`。
   c. 可复核证据：参数签名只含 `url`/`html`/`bytes`/`content_type`/`format_hint`；`bind`/`listen`/`TcpListener` 在 sc-tools 源码命中 0。
   d. 验收落点：`TL-A-04`。

2. **来源必填与上限（TL-E-25）**（异常型）：If `url` 缺失、为空、含控制字符或超 2,048 字符，或 `html`/`bytes` 二者皆缺、二者同时提供、去空白后为空，then the sc-tools shall 返回参数错误并给出字段名，不进入登记。
   a. 触发条件：6 类非法输入（缺 url、空 url、控制字符、超长 url、缺载荷、载荷为空）。
   b. 系统行为：`detail` 含字段名（≤32 字符）；不委派、不登记。
   c. 可复核证据：6/6 命中参数错误；`delegate_calls=0`。
   d. 验收落点：`TL-A-04`。

3. **与 T-11 载荷契约对齐（TL-E-26）**（普遍型）：Where `source_ingest` 接收 `{url, html}`，the sc-tools shall 遵守 T-11 §7.1 的字段语义与 5,242,880 B 上限：只接受 `url` + `html` 两个来源字段，未知字段拒绝；**不得**复制 T-11 的 token/Host/Origin/Content-Type 校验，也不得新增 `ingest.*` 码。
   a. 触发条件：`{url, html}` 输入。
   b. 系统行为：复用 T-11 的字段约束与体积上限；工具层不做 HTTP 判定。
   c. 可复核证据：未知字段用例 1；上限恰好/上限+1 用例各 1；`X-Ingest-Token`/`Host`/`Origin` 关键字在 sc-tools 源码命中 0。
   d. 验收落点：`TL-A-04`。

4. **格式判定衔接（TL-E-27）**（普遍型）：The sc-tools shall 把来源字节与 `content_type`/`format_hint` 原样交给 `sc-parser` 的格式判定；不在工具层嗅探魔数、不按扩展名分支、不决定 T-09/T-10 入口。
   a. 触发条件：`source_ingest` 登记后需要判定可解析性。
   b. 系统行为：只透传字段；工具层无魔数表、无格式枚举分支。
   c. 可复核证据：魔数字面量（`89 50 4E 47`/`%PDF-`/`PK` 等）在 sc-tools 源码命中 0；格式判定调用点 0；透传字段计数 = 3。
   d. 验收落点：`TL-A-04`、`TL-A-05`。

5. **登记结果不含持久化（TL-E-28）**（普遍型）：The sc-tools shall 返回的来源登记结果只含：接受的字段长度、内容类型、格式提示、是否可解析、告警；不得生成 `SourceId`/`KpId`/ULID、不构造 `sc-core::Source`、不计算 `content_hash`、不落库（是否生成 `SourceId` 见 `TL-Q-02`）。
   a. 触发条件：成功登记。
   b. 系统行为：结果字段封闭；无 ID/hash/DB 调用。
   c. 可复核证据：结果字段集合 = §6.2 登记表；`Ulid`/`content_hash`/`db.`/`redb` 命中 0。
   d. 验收落点：`TL-A-04`。

6. **登记事件（TL-E-29）**（事件型）：When 来源登记成功，the sc-tools shall 产生一次登记观测，字段封闭为「来源长度、内容类型、格式提示、结果码」，且不含 URL 全文与正文片段；不得改动 T-11 的 `received_count` 或 token。
   a. 触发条件：成功登记。
   b. 系统行为：观测计数 +1；T-11 状态不变。
   c. 可复核证据：事件计数 = 1；T-11 桩 `received_count` 前后相等；观测字段检索 URL 全文命中 0。
   d. 验收落点：`TL-A-04`、`TL-A-08`。

7. **不去重（TL-E-30）**（可选型）：Where 同一来源重复登记，the sc-tools shall 每次独立返回结果，不做去重、不比较 `content_hash`、不写缓存（去重归 T-17）。
   a. 触发条件：同一 `{url, html}` 登记 2 次。
   b. 系统行为：两次结果独立；无缓存与历史。
   c. 可复核证据：`duplicate_suppressed=0`；两次结果 `sha256` 相同但计数为 2。
   d. 验收落点：`TL-A-04`。

### 5.2.2 交互流程

```plantuml
@startuml
participant "工具调用方" as UP
participant "sc-tools\nsource_ingest" as T
participant "sc-ingest\n(take_payload, 仅选 B)" as G

UP -> T : url + (html | bytes) + content_type? + format_hint?
T -> T : 字段封闭校验 / 互斥校验 / 上限校验
alt 非法
  T --> UP : Err(参数错误 + 字段名)
else 合法
  opt TL-Q-01 选 B
    T -> G : take_payload()（只读）
    G --> T : Option<Payload>
  end
  T -> T : 登记映射（长度/类型/提示/可解析性/告警）
  T --> UP : Ok(SourceRegResult) + 一次登记观测
end
note right of T : 不启动监听、不校验 token、不落库、不去重
@enduml
```

### 5.2.3 异常场景

1. **来源是图片或二进制**
   a. 触发条件：`bytes` 为 PNG/JPEG 字节。
   b. 系统行为：`source_ingest` 只登记来源，不做图片判定；若调用方想取文应改用 `image_understand`（`TL-Q-13` 采信 A：不自动改道）。
   c. 用户感知：登记成功 + 格式提示为 `None` 或声明值；不产生图片失败码。
2. **`html` 超过 5 MiB**
   a. 触发条件：5,242,881 B。
   b. 系统行为：参数错误（`detail` 含上限值）；不登记、不委派。
   c. 用户感知：稳定参数错误 + 上限值。
3. **从 T-11 取载荷为空**
   a. 触发条件：`TL-Q-01` 选 B 且 `take_payload()` 返回 `None`。
   b. 系统行为：返回「无待登记载荷」类错误（码命名空间见 `TL-Q-03`）；不登记。
   c. 用户感知：可诊断错误，不伪造空载荷成功。

---

## 5.3 source_parse：解析委派

### 5.3.1 业务规则

1. **单一入口委派（TL-E-31）**（普遍型）：The sc-tools shall 只调用 `sc_parser::pipeline::parse(&ParseRequest)`（或 `parse_observed`）作为解析委派入口；不得调用 `sc-parser` 内部模块，不得复制 T-09/T-10 的解析逻辑。
   a. 触发条件：任何 `source_parse` 调用。
   b. 系统行为：委派点唯一；参数为借用字节 + `url` + `content_type` + `options`。
   c. 可复核证据：委派点计数 1；`internal::` 引用在 sc-tools 源码命中 0；桩计数 `delegate_calls=1`。
   d. 验收落点：`TL-A-05`。

2. **不做二次格式分派（TL-E-32）**（普遍型）：The sc-tools shall 不按格式选择 T-09/T-10 入口、不读取魔数、不覆盖 `ParseOptions` 之外的判定；格式由 `sc-parser` 内部按魔数优先分派（是否支持「按格式选择入口」见 `TL-Q-12`）。
   a. 触发条件：HTML/PDF/DOCX/Markdown 各 1 例。
   b. 系统行为：四次调用同一入口；工具层无格式分支。
   c. 可复核证据：入口计数 4/4；魔数关键字 0。
   d. 验收落点：`TL-A-05`。

3. **透传 ParseOptions（TL-E-33）**（普遍型）：The sc-tools shall 把调用方给出的 `ParseOptions` 原样透传；未给出时使用 `ParseOptions::default()`；不得在工具层夹取或改写选项。
   a. 触发条件：默认选项与显式选项各 1 例。
   b. 系统行为：透传后结果与直接调用 `sc-parser` 相同。
   c. 可复核证据：`option_variance=0`；`sha256` 相等。
   d. 验收落点：`TL-A-05`。

4. **结果映射（TL-E-34）**（普遍型）：The sc-tools shall 把 `ParseDocument` 映射为工具结果：`blocks`（七类子集）、`text`（截断后）、`metadata`（`title`/`byline`/`published_at`/`language`）、`confidence`、`warnings`（`code` + `detail` ≤32）、`stats`（可复算子集）；不得新增第 8 类块，不得改写字段语义。
   a. 触发条件：成功解析。
   b. 系统行为：字段一一映射；截断只作用于 `text`/`blocks`。
   c. 可复核证据：字段集合 = §6.5 映射表；`unknown_block_kinds=0`。
   d. 验收落点：`TL-A-05`。

5. **失败码透传（TL-E-35）**（异常型）：If `sc-parser` 返回 `ParseFailure`，then the sc-tools shall 原样透传 `parse.*` 失败码与 `detail`（≤32 字符），不映射为 `tool.*`、不吞掉失败、不返回部分正文。
   a. 触发条件：8 个 `parse.*` 失败码各 1 例。
   b. 系统行为：码与上游逐字相等；`Err` 不携带正文。
   c. 可复核证据：8/8 命中；`partial_on_fail=0`。
   d. 验收落点：`TL-A-05`、`TL-A-07`。

6. **不修改 ParseDocument（TL-E-36）**（普遍型）：The sc-tools shall 不修改、不重排、不重新计算 `sc-parser` 的 `blocks`/`text`/`metadata`/`confidence`/`stats`；只允许按 `TL-E-19` 做截断与摘要。
   a. 触发条件：任何成功解析。
   b. 系统行为：未截断时映射结果与直接调用一致。
   c. 可复核证据：未截断用例 `transform_loss=0`；`sha256` 与直接调用相等。
   d. 验收落点：`TL-A-05`。

### 5.3.2 交互流程

```plantuml
@startuml
participant "工具调用方" as UP
participant "sc-tools\nsource_parse" as T
participant "sc-parser\npipeline::parse" as P

UP -> T : bytes + url? + content_type? + options?
T -> T : 参数校验（必填/上限/选项越界）
alt 非法
  T --> UP : Err(参数错误 + 字段名)
else 合法
  T -> P : parse(&ParseRequest) 恰 1 次
  alt ParseFailure
    P --> T : Err(parse.*)
    T --> UP : Err(parse.* + source=parse + detail)
  else ParseDocument
    P --> T : Ok(ParseDocument)
    T -> T : 字段映射 + 截断（结构完整）
    T --> UP : Ok(ToolResult)
  end
end
@enduml
```

### 5.3.3 异常场景

1. **格式声明与字节冲突**
   a. 触发条件：`content_type=text/markdown` 而字节为 `%PDF-`。
   b. 系统行为：由 `sc-parser` 按魔数判定并产生 `format_declaration_mismatch` 告警；工具层只透传。
   c. 用户感知：成功结果 + 1 条告警（`SC4-E-08`）。
2. **扫描件 PDF**
   a. 触发条件：`needs_ocr=true`。
   b. 系统行为：透传 `parse.no_content` + `scanned_pdf` 告警与 `stats.scan`；工具层不 OCR。
   c. 用户感知：失败码 + 明确「需上层多模态」的信号（`SC4-E-16`、`IM-G-10`）。
3. **结果超过截断上限**
   a. 触发条件：`text` 超过 `max_observation_chars`。
   b. 系统行为：字段内截断并置 `truncated=true`；`blocks` 截断为前 N 块。
   c. 用户感知：结构完整的结果 + 截断标记。

---

## 5.4 image_understand：图片理解委派

### 5.4.1 业务规则

1. **调用 extract（TL-E-37）**（普遍型）：The sc-tools shall 只调用 `sc_parser::api_image::extract(image_bytes, &ImageMeta, &ImageOptions, port)` 作为图片理解入口；不得调用 `sc-parser` 内部 `decode`/`scale`/`exif`/`port` 模块。
   a. 触发条件：任何 `image_understand` 调用。
   b. 系统行为：委派点唯一；参数以借用方式传递。
   c. 可复核证据：委派点计数 1；`internal::` 引用 0；桩计数 `delegate_calls=1`。
   d. 验收落点：`TL-A-06`。

2. **端口注入（TL-E-38）**（可选型）：Where 调用方注入 `VisionPort`，the sc-tools shall 把该引用原样传给 `extract`；未注入（`None`）时由 `extract` 返回 `image.vision_unavailable`，工具层不得降级为 OCR 或空成功。
   a. 触发条件：`Some(port)` 与 `None` 各 1 例。
   b. 系统行为：透传引用；`None` 时仍完成预处理并返回可诊断失败（`IM-E-36`）。
   c. 可复核证据：`vision_calls=1`；`None` 用例码命中 `image.vision_unavailable`；`preprocess_done=true`。
   d. 验收落点：`TL-A-06`。

3. **不内嵌端口实现（TL-E-39）**（普遍型）：The sc-tools shall 不实现 `VisionPort`（`impl VisionPort for` 在 sc-tools 命中 0）、不持有全局端口、不缓存取文结果、不构造 prompt、不调用模型。
   a. 触发条件：任何构建。
   b. 系统行为：只定义参数与透传。
   c. 可复核证据：`impl VisionPort for` 计数 0；`prompt`/`llm`/`model`/`api_key` 关键字命中 0。
   d. 验收落点：`TL-A-06`。

4. **不重写预处理（TL-E-40）**（普遍型）：The sc-tools shall 不做图片解码、缩放、EXIF、alpha、编码或尺寸上限判定；不得复制 T-13 的 15 个 `image.*` 失败码定义，只透传。
   a. 触发条件：任何图片调用。
   b. 系统行为：只透传字节、元信息与选项。
   c. 可复核证据：解码/缩放/EXIF 关键字在 sc-tools 源码命中 0；`ImageFailureCode` 定义（`enum`）计数 0，引用允许。
   d. 验收落点：`TL-A-06`。

5. **图片参数形态（TL-E-41）**（异常型）：If 图片参数不是单个图片的完整字节（如文件路径、URL、多图数组，或未经 `TL-Q-04` 裁决的 base64 字符串），then the sc-tools shall 返回参数错误，不进入 `extract`。
   a. 触发条件：5 类非法形态。
   b. 系统行为：字段名 `detail`（≤32 字符）；不打开文件、不发起请求；`delegate_calls=0`。
   c. 可复核证据：5/5 命中参数错误；`std::fs`/`File::open`/URL 打开关键字命中 0。
   d. 验收落点：`TL-A-06`。

6. **错误码透传（TL-E-42）**（异常型）：If `extract` 返回 `ImageFailure`，then the sc-tools shall 原样透传 `image.*` 码与 `detail`（≤32 字符），不映射为 `tool.*`、不吞掉失败、不返回部分结果。
   a. 触发条件：`image.*` 15 码抽样 ≥8 例。
   b. 系统行为：码与上游逐字相等；`Err` 不携带 blocks/text。
   c. 可复核证据：`code_match=N/N`；`partial_on_fail=0`。
   d. 验收落点：`TL-A-06`、`TL-A-07`。

7. **结果映射与不落库（TL-E-43）**（普遍型）：The sc-tools shall 把 `ImageDocument` 映射为工具结果（`blocks`/`text`/`metadata`/`confidence`/`warnings`/`stats` 子集）；不得生成 `SourceId`/`content_hash`、不落库、不写 EXIF、不做多尺寸导出。
   a. 触发条件：成功取文。
   b. 系统行为：字段映射；截断按 `TL-E-19`。
   c. 可复核证据：字段集合 = §6.5 映射表；`Ulid`/`content_hash`/`db.` 命中 0。
   d. 验收落点：`TL-A-06`。

### 5.4.2 交互流程

```plantuml
@startuml
participant "工具调用方" as UP
participant "sc-tools\nimage_understand" as T
participant "sc-parser\napi_image::extract" as I
participant "VisionPort 实现" as VP

UP -> T : image_bytes + meta? + options? + port?
T -> T : 参数校验（单图字节/上限/元信息）
alt 非法
  T --> UP : Err(参数错误 + 字段名)
else 合法
  T -> I : extract(bytes, meta, options, port) 恰 1 次
  opt port = Some
    I -> VP : 取文（同步 1 次）
    VP --> I : VisionText / VisionError
  end
  alt ImageFailure
    I --> T : Err(image.*)
    T --> UP : Err(image.* + source=image + detail)
  else ImageDocument
    I --> T : Ok(ImageDocument)
    T -> T : 字段映射 + 截断（结构完整）
    T --> UP : Ok(ToolResult)
  end
end
note right of VP : 网络与模型只在实现侧；本组件不持有实现
@enduml
```

### 5.4.3 异常场景

1. **调用方只给图片 URL**
   a. 触发条件：`image_bytes` 位置传入 URL 字符串。
   b. 系统行为：参数错误（非字节形态）；不下载、不解析 URL。
   c. 用户感知：稳定参数错误 + 「请由宿主下载后传字节」的边界说明（`IM-E-14`）。
2. **未注入端口**
   a. 触发条件：`port=None`。
   b. 系统行为：透传后得到 `image.vision_unavailable`；`preprocess_done=true`。
   c. 用户感知：可诊断失败 + 预处理已完成（可复用 `preprocess`）。
3. **动画图片**
   a. 触发条件：GIF/WebP 动画。
   b. 系统行为：由 T-13 只取首帧并记 `animated` 告警；工具层透传，不额外处理。
   c. 用户感知：成功结果 + 首帧 + `frame_count`。

---

## 5.5 工程边界与门禁

### 5.5.1 业务规则

1. **用例前缀与隔离（TL-E-44）**（普遍型）：The T-14 测试 shall 使用独立前缀 `tl_`，不修改既有 `test_`/`sc4_`/`si_`/`im_` 用例；不得改写 T-09/T-10/T-11/T-13 的 fixture 与金标。
   a. 触发条件：实现阶段测试。
   b. 系统行为：用例名 `tl_<能力>_<场景>`；既有前缀计数不减。
   c. 可复核证据：`cargo test -p sc-tools -- --list | grep -c '^tl_'` = N（实现阶段回填）；`sc4_`/`si_`/`im_` 计数不减。
   d. 验收落点：`TL-A-11`、`TL-A-12`。

2. **依赖与白名单（TL-E-45）**（普遍型）：The sc-tools shall 不新增外部依赖；若确需新增（如 JSON schema 序列化），必须先在 `TL-Q-07` 裁决并按 `EXTERNAL_DEPENDENCY_WHITELIST` 逐条登记 `owner_task="T-14"`，保证 `unlisted=0 stale=0`；不得新增内部依赖边（现有 5 条 workspace 边不变）。
   a. 触发条件：任何依赖变更。
   b. 系统行为：先实测后登记；`cargo tree` 内部成员边保持既有 5 条。
   c. 可复核证据：`verify_deps` → `unlisted=0 stale=0`；`owner_task="T-14"` 条数 = 实测外部包数；`cargo tree -p sc-tools --edges normal --depth 1` 内部仅既有 5 项。
   d. 验收落点：`TL-A-10`。

3. **骨架期门禁同步（TL-E-46）**（普遍型）：When T-14 实现落地，the 实现 shall 把 `sc-tools` 从 `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 移除（`checked` 7→6），并保留入口 `//!` 职责注释与「本 crate 不做」声明；是否允许在本任务改脚本见 `TL-Q-10`。
   a. 触发条件：T-14 实现阶段开始。
   b. 系统行为：移除集合成员；断言本体与其它 crate 约束保留。
   c. 可复核证据：`check_repo_hygiene` → `passed=8`、`checked=6`、`entries=9`、`violations=0`；`grep -n "SKELETON_PHASE_CRATES" -A 1 scripts/check_repo_hygiene.py` 不含 `sc-tools`。
   d. 验收落点：`TL-A-10`。

4. **测试只读夹具（TL-E-47）**（普遍型）：The T-14 测试 shall 只读既有 `fixtures/web/`、`fixtures/docs/`、`fixtures/images/`；不得写夹具、不得联网抓取、不得向夹具层新增图片扩展名；图片 fixture 缺失时按 `TL-G-02` 记「未验证」，不得用假数据冒充金标。
   a. 触发条件：实现阶段测试。
   b. 系统行为：路径以 `CARGO_MANIFEST_DIR` 定位；内存合成仅作补充。
   c. 可复核证据：测试前后 fixture 目录无新增条目；`.png/.jpg/.jpeg/.webp/.gif` 在 `fixtures/**` 命中 0（沿用 `IM-E-48` 的 `.bin` 口径）。
   d. 验收落点：`TL-A-11`。

5. **证据口径与无专属 RT（TL-E-48）**（普遍型）：The T-14 验收 shall 以 `tl_` 用例与 `TL-A-01…TL-A-12` 自证；不得新增 RT 编号，不得声称 RT-01/RT-03 由 T-14 通过（它们属 T-09/T-10/T-12）；必须区分「本机实测 / 仅静态断言 / 未验证」。
   a. 触发条件：验收报告。
   b. 系统行为：三项等级分列；未执行项显式标注。
   c. 可复核证据：报告中不存在无命令支撑的「通过」；`RT-01`/`RT-03` 只以「上游归属」出现。
   d. 验收落点：`TL-A-01`、`TL-A-12`。

### 5.5.2 交互流程

```plantuml
@startuml
participant "实现者" as DEV
participant "cargo / scripts" as G
participant "白名单 / 卫生" as W

DEV -> G : cargo check / fmt / clippy（sc-tools）
DEV -> W : verify_deps（unlisted/stale 双向差集）
DEV -> W : check_repo_hygiene（骨架期集合、入口注释）
W --> DEV : 通过 / 逐条违规
DEV -> G : cargo test -p sc-tools tl_
G --> DEV : 用例计数 + 退出码
note right of W : 不改 T-09/T-10/T-11/T-13 的脚本与用例
@enduml
```

### 5.5.3 异常场景

1. **顺手把工具算法写进 sc-tools**
   a. 触发条件：为方便而复制一段 HTML 解析或图片缩放。
   b. 系统行为：违反 `TL-E-14`/`TL-E-31`/`TL-E-37`，验收失败。
   c. 用户感知：委派点计数 > 3 或算法关键字命中 > 0。
2. **骨架期检查未同步**
   a. 触发条件：`lib.rs` 出现 `use `/`struct ` 或超 15 行但未移出集合。
   b. 系统行为：`check_repo_hygiene` 红；T-14 不得判完成。
   c. 用户感知：违规项含行数与关键字。
3. **为测试新增 dev 依赖**
   a. 触发条件：为构造 HTTP 或 JSON 测试加 `dev-dependencies`。
   b. 系统行为：违反 `workspace_skeleton` 的 dev 边口径（沿用 `SI-E-41`），门禁红。
   c. 用户感知：`dev_edges>0`。

---

# 6. 数据约束

> 本章只定义**逻辑约束**（字段语义、取值、格式、必填/唯一、字段间关系），不定义内存布局、序列化格式与 Rust 结构体。

## 6.1 工具调用（ToolInvocation）

1. **tool**：必填；取值 ∈ `{source_ingest, source_parse, image_understand}`；其他值 → 参数错误（字段 `tool`）。
2. **args**：必填；按 `tool` 选择 §6.2/§6.3/§6.4 之一；未知字段一律拒绝。
3. **vision_port**：可选；仅 `image_understand` 使用；缺省 `None` → 由 `extract` 返回 `image.vision_unavailable`。
4. **ingest_handle**：可选；仅当 `TL-Q-01` 选 B 时 `source_ingest` 使用；`None` 且选 B → 「无待登记载荷」类错误。
5. **observation_limits**：可选；`max_observation_chars` 与 `max_observation_blocks`；缺省取默认值（`TL-Q-06`）。
6. **幂等性**：同一 `ToolInvocation` 重复执行结果一致（`TL-E-20`）；本组件不缓存、不记忆调用历史。

## 6.2 来源登记参数（SourceIngestArgs）

1. **url**：必填；去首尾空白后 1–2,048 字符；不含控制字符；只作字符串透传；**不**判 `http/https` 业务合法性（`SI-Q-10`）。
2. **html**：与 `bytes` 二选一；去空白后非空；UTF-8 字节长度 ≤ 5,242,880 B（`SI-E-25`）；未知字段拒绝。
3. **bytes**：与 `html` 二选一；非空；长度 ≤ 5,242,880 B；用于二进制来源（是否允许见 `TL-Q-13`）。
4. **content_type**：可选；长度 ≤ 128 字符；只作提示透传。
5. **format_hint**：可选；长度 ≤ 255 字符；只作提示透传，不决定格式（`SC4-E-09`）。
6. **字段关联**：`html` 与 `bytes` 必须恰有一个；两者都缺或都提供 → 参数错误。

## 6.3 解析参数（SourceParseArgs）

1. **bytes**：必填；非空；上限由 `sc-parser` 的 `ParseOptions.max_input_bytes`（默认 8,388,608）判定；工具层不复制该阈值判定逻辑（只透传，`TL-E-33`）。
2. **url**：可选；长度 ≤ 2,048 字符；仅作元数据（`SC3-E-12`）。
3. **content_type**：可选；长度 ≤ 128 字符；仅用于一致性告警。
4. **options**：可选；缺省 `ParseOptions::default()`；类型与范围由 `sc-parser` 校验；工具层不夹取（`TL-E-33`）。
5. **字段关联**：`format_hint` 由 `options` 承载（实测位置，`TL-G-06`）；工具层不得另设同义字段。

## 6.4 图片理解参数（ImageUnderstandArgs）

1. **image_bytes**：必填；单个图片文件的完整字节；长度由 `ImageOptions.max_input_bytes`（默认 20,971,520）判定；**不接受路径、URL、多图数组**。
2. **file_name**：可选；1–255 字符；不含路径分隔符；仅用于标题兜底（`IM-E-42`）。
3. **source_url**：可选；0–2,048 字符；仅作端口提示与统计，不解析、不请求。
4. **declared_mime**：可选；0–128 字符；仅用于一致性告警，不参与格式判定。
5. **locale_hint**：可选；BCP-47 子集；仅作端口提示，不参与语言判定。
6. **options**：可选；缺省 `ImageOptions::default()`；工具层不夹取、不复制其校验。
7. **vision_port**：可选；见 §6.1-3。

## 6.5 工具结果（ToolResult）

1. **tool**：必填；三工具之一，用于调用方分派。
2. **blocks**：可选；成功且解析/取文成功时 ≥1 块；类型 ⊆ T-09 七类；按 `TL-E-19` 截断为前 N 块。
3. **text**：可选；成功时 ≥1 字符；按 `TL-E-19` 截断；等于块序列渲染结果（未截断时）。
4. **metadata**：可选；字段与 T-09 `Metadata` 一致（`title`/`byline`/`published_at`/`language`）。
5. **confidence**：可选；0–100 整数。
6. **warnings**：可选；0–200 条；每条含 `code` 与 `detail`（≤32 字符）。
7. **stats**：可选；可复算子集：`input_bytes`、`block_count`、`char_count`、`truncated`，以及被委派能力的格式/页数/扫描件/图片统计（只读投影，不重算）。
8. **truncated**：必填；布尔；任一字段被截断时为 `true`。
9. **source_registration**：仅 `source_ingest`；字段见 §6.2 的登记结果（长度/类型/提示/可解析性/告警）。
10. **禁止字段**：不得包含原始字节、base64 片段、token、端口、模型名、堆栈、完整 URL 与正文全文。

## 6.6 工具错误（ToolError）

1. **code**：必填；`TL-Q-03` 采信 A：∈ `parse.* ∪ image.*`；参数错误不新增 `tool.*`。
2. **source**：必填；∈ `{parse, image, tool}`；用于标注码的来源。
3. **detail**：可选；≤32 字符 + `…`；不得含正文、URL 全文、图片字节、base64、token、堆栈。
4. **field**：可选；参数错误时的字段名；长度 ≤ 32 字符。
5. **limit**：可选；超限时的上限值；整数。
6. **互斥**：`Err` 不携带 `ToolResult` 的正文/块/元数据（`TL-E-17`）。

## 6.7 工具统计与观测（ToolStats / Observation）

1. **delegate_calls**：必填；每次调用恒为 1（成功/失败/超限均计）；参数校验失败时为 0。
2. **input_bytes**：必填；被委派字节的长度。
3. **output_chars / block_count**：必填；截断后的值。
4. **truncated**：必填；与 `ToolResult.truncated` 一致。
5. **observation**：可选；字段封闭为「来源长度、内容类型、格式提示、结果码」；不含 URL 全文与正文。
6. **时间字段**：**不属于**统计；耗时只能由测试外部计时（`TL-E-03`）。

## 6.8 明确未定义项（不得自行编造）

1. **工具 schema 的序列化格式（JSON Schema / 自定义）**：不提供；`TL-Q-07` 采信 A：不引入序列化依赖。
2. **15 工具全局注册表归属**：未定义；本任务只提供三个入口，registry 归 T-20。
3. **`source_ingest` 的载荷来源**：`TL-Q-01` 采信 A（显式参数）。
4. **`source_ingest` 是否生成 `SourceId`**：`TL-Q-02` 采信 A：不生成。
5. **base64 图片参数**：`TL-Q-04` 采信 A：一律视为非法形态。
6. **`tool.*` 失败码集合**：`TL-Q-03` 采信 A：不定义。
7. **截断默认值**：`TL-Q-06` 采信 A：20,000 字符 / 200 块。
8. **积分/配额**：本组件不预检、不记账、不透传余额；取文消耗属端口实现方（`architecture.md` §2 A3/A5）。
9. **工具结果的缓存与重放**：明确不做（`TL-E-20`）。
10. **多图/多文档批量**：明确不做；一次调用一个载荷/一张图。

---

# 7. 验收口径

> 本节为**验收口径**，不新增 EARS 条款。`TL-A-01…TL-A-12` 为通过判据；严格按「命令 + 退出码 + 计数」取证。**本轮（只写规格）仅 `TL-A-01`、`TL-A-02` 的静态部分可判**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| `TL-A-01` | `grep -cE '^\| TL-E-' docs/specs/sc_tools/spec.md` | 条款数 = **48**；类型分布 = **普遍型 34 / 异常型 6 / 状态型 4 / 事件型 1 / 可选型 3** | 计数行 `ears=48 ubiquitous=34 unwanted=6 state=4 event=1 optional=3` |
| `TL-A-02` | 隔离核对：上游 spec sha256；镜像 `cmp`；`git status --short` | 上游文件 sha256 与落盘前一致；镜像逐字节一致；仅本文件新增 | sha256 清单 + `mirror=cmp-identical` |
| `TL-A-03` | `cargo test -p sc-tools --offline tl_schema_`；规则表检索 | 工具名计数 = 3；未知工具/未知字段/越界各 ≥1；`tool_contract_version` 存在（若 `TL-Q-08` 已裁决） | `cases=<n> ok=true` + 名称集合 |
| `TL-A-04` | `cargo test -p sc-tools --offline tl_ingest_` | 6 类非法输入命中参数错误；`{url,html}` 上限 ±1；未知字段 1；`delegate_calls` 正确；登记结果无 ID/hash | 逐类计数 |
| `TL-A-05` | `cargo test -p sc-tools --offline tl_parse_` | 4 格式各 1 例走同一入口；8 个 `parse.*` 码透传 8/8；`option_variance=0`；映射字段齐全 | 用例计数 + 码表 |
| `TL-A-06` | `cargo test -p sc-tools --offline tl_image_` | 5 类非法形态；`None` → `vision_unavailable`；`image.*` 抽样 ≥8 透传；`impl VisionPort for` 0 | 用例计数 + 码表 |
| `TL-A-07` | `cargo test -p sc-tools --offline tl_code_` | `Err` 无正文；`mixed_state=0`；`partial_on_fail=0`；`ingest.` 命中 0；`unknown_code=0` | 五行计数 |
| `TL-A-08` | `cargo test -p sc-tools --offline tl_redact_`；分项 `grep` | `detail` ≤33；token/base64/正文全文命中 0；截断后 JSON 可解析 | 六行 `hits=0` |
| `TL-A-09` | `cargo test -p sc-tools --offline tl_determinism_ tl_concurrency_` | `sha256` 单一、`runs=100`；并发 8 线程 `panic_count=0`；无 `OnceLock`/`static mut` | 两行计数 |
| `TL-A-10` | `cargo tree -p sc-tools`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py` | 内部仅既有 5 条；`unlisted=0 stale=0`；`checked=6`、`entries=9`、`violations=0`；网络/文件写检索 0 | 三类证据行 |
| `TL-A-11` | `cargo test -p sc-tools --offline tl_ -- --list`；`wc -l`；fixture 快照 | 用例数 = 实测 N；`src ≤ 600`、`tests ≤ 500`；fixture 目录无新增 | 计数 + 行数表 |
| `TL-A-12` | `cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`；既有前缀计数 | 两条退出码 0；`sc4_`/`si_`/`im_` 计数不减；公共项文档 100% | 退出码 + 计数对照 |

## 7.2 测试预算与 fixture 口径（建议值，`TL-Q-14` 待认可）

**预算（建议）**

1. `crates/sc-tools/src/**`（不含 `bin/gen_docs.rs`）合计 ≤ **600** 行；单文件 ≤ 200 行。
2. `crates/sc-tools/tests/**` 合计 ≤ **500** 行；用例 ≥ **24**（三工具各 ≥6，通用契约 ≥6）。
3. 用例前缀 `tl_`；过滤命令 `cargo test -p sc-tools tl_`。
4. 性能用例 `tl_perf_*` 使用 `#[ignore]`，仅在 `--release` 手工执行。

**fixture 口径（硬）**

1. `source_parse`：只读 `fixtures/web/`（10 页 + `edge/`）与 `fixtures/docs/rt03/`（PDF/DOCX/MD）；金标以 `expected/*.json` 为准，不得由被测实现自动生成。
2. `image_understand`：只读 `fixtures/images/input|expected`；**当前仅 `README.md`**（`TL-G-02`），因此首版可用内存合成 BMP/PNG 等最小样本验证参数形态与错误透传，**不得声称图片金标通过**。
3. 不得在测试中联网、不得写夹具、不得向夹具层新增 `.png/.jpg/.jpeg/.webp/.gif`；图片夹具统一 `.bin`（沿用 `IM-E-48`）。
4. 内联最小样本只用于纯映射/参数校验用例；端到端/金标用例必须用文件夹具。

## 7.3 通过定义

1. **实现阶段必过**：`TL-A-02…TL-A-12` 全部通过，`TL-A-01` 计数自洽通过，方可判定 T-14 达成。
2. **本轮判据**：只判 `TL-A-01`（条款计数与类型分布）与 `TL-A-02`（隔离与镜像）；其余标「未开始」。
3. **不得提前标完成**：本规格**不修改** `docs/todo.md`；T-14 状态由实现阶段回填。
4. **命令等价口径**：本机缺 `just`/`cargo-nextest`/`cargo-deny` 时，允许直接调用等价 `cargo …` / `python3 -B …`，但必须在报告中注明「本地等价调用」。
5. **计数真实性**：报告中每个数字必须能由命令原文复核；条款数由附录 A 行数复核。
6. **裁决项按附录 B 收口**：`TL-Q-01…15` 已全采信推荐；实现与报告按该口径，未验证项仍不得写成「已定稿」。

---

# 附录 A EARS 条款索引（唯一计数口径：48 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| TL-E-01 | 普遍型 | 工具自身开销 p95 ≤ 5 ms | §4.1 | TL-A-04/05/06 |
| TL-E-02 | 异常型 | 超预算如实登记并判未通过 | §4.1 | TL-A-11 |
| TL-E-03 | 普遍型 | 组件内不读时钟 | §4.1 | TL-A-09 |
| TL-E-04 | 状态型 | 同输入同句柄结果逐字节一致 | §4.2 | TL-A-09 |
| TL-E-05 | 普遍型 | 错误路径不 panic | §4.2 | TL-A-08 |
| TL-E-06 | 状态型 | 上限内不 OOM、无第二份等长缓冲 | §4.2 | TL-A-11 |
| TL-E-07 | 普遍型 | 零外访 | §4.3 | TL-A-10 |
| TL-E-08 | 普遍型 | 三工具运行路径零写盘 | §4.3 | TL-A-10 |
| TL-E-09 | 普遍型 | 错误/观测脱敏与 32 字符截断 | §4.3 | TL-A-08 |
| TL-E-10 | 普遍型 | schema/上限/错误映射单点登记 | §4.4 | TL-A-03 |
| TL-E-11 | 普遍型 | 公共 API 契约文档 | §4.4 | TL-A-12 |
| TL-E-12 | 可选型 | 工具契约版本与新增字段兼容 | §4.5 | TL-A-03 |
| TL-E-13 | 普遍型 | edition/MSRV 与工具链一致 | §4.5 | TL-A-10 |
| TL-E-14 | 普遍型 | 只做校验/编排/映射，不重写能力 | §5.1 | TL-A-03/04/05/06 |
| TL-E-15 | 普遍型 | 工具名封闭为三元素 | §5.1 | TL-A-03 |
| TL-E-16 | 异常型 | 未知字段/越界参数拒绝且不委派 | §5.1 | TL-A-03 |
| TL-E-17 | 普遍型 | ToolOutcome 成功失败互斥 | §5.1 | TL-A-07 |
| TL-E-18 | 普遍型 | 错误码命名空间边界（只透传+标注来源） | §5.1 | TL-A-07 |
| TL-E-19 | 普遍型 | 结果截断结构完整、字段内截断 | §5.1 | TL-A-08 |
| TL-E-20 | 状态型 | 幂等、不缓存、不消费凭据 | §5.1 | TL-A-09 |
| TL-E-21 | 普遍型 | 不重试/不超时/不取消 | §5.1 | TL-A-09 |
| TL-E-22 | 状态型 | 并发安全、无可变全局状态 | §5.1 | TL-A-09 |
| TL-E-23 | 普遍型 | 注入句柄只读、不记账、不泄露端口凭据 | §5.1 | TL-A-08/09 |
| TL-E-24 | 普遍型 | 来源以显式参数接收、不起监听 | §5.2 | TL-A-04 |
| TL-E-25 | 异常型 | 来源必填/互斥/上限校验 | §5.2 | TL-A-04 |
| TL-E-26 | 普遍型 | 与 T-11 `{url,html}` 与 5 MiB 对齐 | §5.2 | TL-A-04 |
| TL-E-27 | 普遍型 | 格式判定交给 sc-parser，工具层不嗅探 | §5.2 | TL-A-04/05 |
| TL-E-28 | 普遍型 | 登记结果不含 ID/hash/落库 | §5.2 | TL-A-04 |
| TL-E-29 | 事件型 | 登记成功产生一次封闭字段观测 | §5.2 | TL-A-04/08 |
| TL-E-30 | 可选型 | 重复登记不去重 | §5.2 | TL-A-04 |
| TL-E-31 | 普遍型 | 解析只委派 pipeline::parse 单点 | §5.3 | TL-A-05 |
| TL-E-32 | 普遍型 | 不做二次格式分派 | §5.3 | TL-A-05 |
| TL-E-33 | 普遍型 | ParseOptions 原样透传 | §5.3 | TL-A-05 |
| TL-E-34 | 普遍型 | ParseDocument → 工具结果映射 | §5.3 | TL-A-05 |
| TL-E-35 | 异常型 | parse.* 失败码透传、不返回半成品 | §5.3 | TL-A-05/07 |
| TL-E-36 | 普遍型 | 不修改/不重算 ParseDocument | §5.3 | TL-A-05 |
| TL-E-37 | 普遍型 | 图片只委派 api_image::extract 单点 | §5.4 | TL-A-06 |
| TL-E-38 | 可选型 | VisionPort 原样注入；None → vision_unavailable | §5.4 | TL-A-06 |
| TL-E-39 | 普遍型 | 不内嵌端口实现、不调模型 | §5.4 | TL-A-06 |
| TL-E-40 | 普遍型 | 不重写图片预处理与失败码定义 | §5.4 | TL-A-06 |
| TL-E-41 | 异常型 | 图片参数必须是单图完整字节 | §5.4 | TL-A-06 |
| TL-E-42 | 异常型 | image.* 失败码透传、不吞掉 | §5.4 | TL-A-06/07 |
| TL-E-43 | 普遍型 | ImageDocument 映射且不落库 | §5.4 | TL-A-06 |
| TL-E-44 | 普遍型 | tl_ 前缀与既有用例隔离 | §5.5 | TL-A-11/12 |
| TL-E-45 | 普遍型 | 不新增外部/内部依赖边；白名单双向差集 | §5.5 | TL-A-10 |
| TL-E-46 | 普遍型 | 骨架期集合同步移除 sc-tools | §5.5 | TL-A-10 |
| TL-E-47 | 普遍型 | 测试只读 fixture、图片夹具 .bin | §5.5 | TL-A-11 |
| TL-E-48 | 普遍型 | 证据口径、无专属 RT、三项等级分列 | §5.5 | TL-A-01/12 |

**类型分布（合计 48）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 34 | TL-E-01, 03, 05, 07, 08, 09, 10, 11, 13, 14, 15, 17, 18, 19, 21, 23, 24, 26, 27, 28, 31, 32, 33, 34, 36, 37, 39, 40, 43, 44, 45, 46, 47, 48 |
| 异常型（If） | 6 | TL-E-02, 16, 25, 35, 41, 42 |
| 状态型（While） | 4 | TL-E-04, 06, 20, 22 |
| 事件型（When） | 1 | TL-E-29 |
| 可选型（Where） | 3 | TL-E-12, 30, 38 |

> 计数校验：34 + 6 + 4 + 1 + 3 = 48，与附录 A 的 48 行一一对应。

---

# 附录 B 问题台账（TL-Q-01…TL-Q-15，全部已裁决：采信推荐）

> 本表是 T-14 的**唯一裁决台账**。2026-11-24 用户对 15 项全采信推荐；「默认口径」列即最终裁决，正文按此执行。

| 编号 | 问题 | 选项（A / B / C） | 裁决（采信推荐） | 影响 |
| --- | --- | --- | --- | --- |
| **TL-Q-01** | `source_ingest` 的载荷从哪里来？ | A 显式参数 `{url, html|bytes}`；B 从注入的 `IngestServer::take_payload()` 取；C 两者都支持（参数优先，缺省取句柄） | **A**（显式参数），不注入 `IngestServer` | `TL-E-24/29`；决定是否依赖 T-11 句柄与容量 1 的约束 |
| **TL-Q-02** | `source_ingest` 是否生成 `SourceId`/登记句柄？ | A 不生成（只返回登记结果）；B 用 `sc-core` 生成 `SourceId` 并返回；C 交由 T-08/T-17 生成 | **A**（不生成） | `TL-E-28`；与 `SC3-E-64/67`、`SI-E-37` 的「不生成实体」边界 |
| **TL-Q-03** | 工具层是否新增 `tool.*` 失败码？ | A 不新增，只透传 `parse.*`/`image.*` 并标注 `source`；B 新增 `tool.*` 封装层（参数错误、无载荷、截断等）；C 参数错误复用 `parse.invalid_option` | **A**（只透传；参数错误暂用 `parse.invalid_option` 的风险需裁决） | `TL-E-16/18`；决定 `TL-A-07` 的码集合 |
| **TL-Q-04** | 图片参数是否允许 base64 字符串？ | A 只允许原始字节；B 允许 `base64:` 前缀并在工具内解码（需新增依赖/自写解码）；C 允许但仍要求调用方先解码 | **A**（只允许原始字节） | `TL-E-41`；与 `IM-E-14`「只接字节」一致 |
| **TL-Q-05** | `VisionPort` 由谁传给 `image_understand`？ | A Agent 运行时（T-20）注入 `&dyn VisionPort`；B 宿主把端口装入工具上下文；C T-14 定义端口工厂（禁止内嵌实现） | **A**（调用方注入） | `TL-E-38/39`；T-13 明确「不自带实现、不持全局实例」 |
| **TL-Q-06** | 结果截断默认值？ | A `max_observation_chars=20,000`、`max_observation_blocks=200`；B 10,000 / 100；C 由调用方必填、无默认 | **A**（建议值） | `TL-E-19`、`TL-A-08` |
| **TL-Q-07** | 是否提供工具 schema/registry 与序列化依赖？ | A 只提供函数入口，不提供 JSON Schema，不引入 `serde`；B 提供 `serde` JSON Schema（需白名单 + 裁决）；C registry 归 T-20，本任务只提供 schema 常量 | **A**（只提供函数入口） | `TL-E-10/12`、`TL-E-45`、`TL-G-03/TL-G-11` |
| **TL-Q-08** | `tool_contract_version` 初始值？ | A `1`；B 与 `sc-parser` 的 `contract_version` 对齐；C 不引入该常量 | **A**（`1`） | `TL-E-12` |
| **TL-Q-09** | 幂等键是否作为工具参数？ | A 不设，工具天然幂等（`TL-E-20`）；B 设可选 `idempotency_key` 仅回填统计；C 设必填并由 Agent 生成 | **A**（不设） | `TL-E-20`；与 `SC3-E-11` 的「调用方幂等键」口径 |
| **TL-Q-10** | 是否允许 T-14 修改 `scripts/check_repo_hygiene.py` 移除 `sc-tools`？ | A 允许（与 T-12 的 `EX-Q-10` 同口径，单点修订）；B 不允许，T-14 只能把业务放子模块、入口保持 ≤15 行；C 另立门禁脚本 | **A**（允许，单点修订 + 保留断言） | `TL-E-46`、`TL-A-10`、`TL-G-04` |
| **TL-Q-11** | `gen_docs` 离线夹具生成器与「零写盘」的边界？ | A 明确排除（仅约束三工具运行路径）；B 删除 `gen_docs`（会破坏 T-10 夹具生成）；C 把 `gen_docs` 移到独立 crate（新增成员，禁止） | **A**（排除） | `TL-E-08`、`TL-G-05` |
| **TL-Q-12** | `source_parse` 是否要「按格式选择 T-09/T-10 入口」？ | A 不选择，统一走 `pipeline::parse`（实际实现）；B 在工具层按魔数选择（与 T-10 冲突）；C 新增两个入口（需改 sc-parser 公开面） | **A**（统一入口） | `TL-E-31/32`、`TL-G-06` |
| **TL-Q-13** | 三套上限（T-11 5 MiB / T-09 8 MiB / T-13 20 MiB）如何统一？ | A 各工具沿用各自上游上限，不设工具级统一值；B 工具层统一取最小值 5 MiB；C 工具层统一取最大值 20 MiB | **A**（沿用上游） | `TL-E-06/25/26`；避免工具层成为第二套上限来源 |
| **TL-Q-14** | 测试预算与 `tl_` 前缀是否认可？ | A `src ≤ 600`、`tests ≤ 500`、用例 ≥ 24、前缀 `tl_`；B `src ≤ 400`、`tests ≤ 400`、用例 ≥ 18；C 不设行数预算 | **A**（建议值） | §7.2、`TL-A-11` |
| **TL-Q-15** | 工具观测由谁产出？ | A 工具层只返回计数，日志由 Agent（T-20）按 `development.md` §4.4 产出；B 工具层引入 `tracing`（需白名单）；C 由调用方注入观察者端口（沿用 `ParseObserver` 风格） | **A**（工具层只返回计数） | `TL-E-09/23`、`TL-G-03` |

---

# 附录 C 与 T-11 / T-12 / T-13 的冲突、缺口与建议

> 本表只登记，不自行裁决；处置结论见 `TL-Q`。

| # | 主题 | 冲突双方 | 事实（证据） | 本规格处理 | 建议 |
| --- | --- | --- | --- | --- | --- |
| **C-1** | 载荷交付形态 | `sc_ingest/spec.md` `SI-E-35`/§7.4（`take_payload()` 容量 1、同进程句柄） ↔ T-14 工具需要一份来源 | T-11 只交付载荷、不入队、不定义 `IngestJob`（`SI-Q-11`）；句柄由宿主持有 | `TL-Q-01` 默认 A（显式参数），B 为可选 | 若 Agent 需要「从接收队列取」，应在 T-20 层实现适配器，不在 T-14 复制 T-11 状态 |
| **C-2** | 失败码三套并列 | T-09 `parse.*`（9 变体）· T-13 `image.*`（15 码）· T-11 `ingest.*`（20 码） ↔ T-14 需要自己的参数错误 | `SC3-E-58`、`IM-E-44`、`SI-E-31` 都是封闭集合；`IM-E-45` 明确「不复用 `ingest.*`」 | `TL-E-18` 只透传 + 标注 `source`；`TL-Q-03` 待裁决 | 建议 A（不新增 `tool.*`），参数错误用独立 `ToolError.source=tool` + 借用 `parse.invalid_option` 需谨慎 |
| **C-3** | 三套体积上限 | T-11 5 MiB · T-09 8 MiB（`ParseOptions.max_input_bytes`） · T-13 20 MiB | `SI-E-25`、`SC3-E-17`、`IM-E-30` 各自定义，未统一 | `TL-Q-13` 默认 A（各沿用上游） | 不建议在工具层再设一套上限；如需统一，必须修订上游三者 |
| **C-4** | 端口注入 | T-13 `IM-E-34/35`（只定义契约、实现方在上层、无全局实例） ↔ T-14 也是「上层」之一 | `api_image::extract` 接受 `Option<&dyn VisionPort>`；`impl VisionPort for` 在 sc-parser 为 0 | `TL-E-38/39` 只透传；`TL-Q-05` 默认 A（Agent 注入） | 由 T-20 持有端口实例并在工具调用时注入；T-14 不得保存端口 |
| **C-5** | 图片/二进制来源通道 | T-12 `EX-E-22`（载荷严格 `{url, html}`、5 MiB） ↔ T-14 可能需要图片字节 | `EX-E-22`/`SI-E-30` 拒绝第三字段；图片不经 T-11（`IM-Q-09`/`IM-E-14`） | `source_ingest` 默认只接 `{url, html}`；`bytes` 是否允许见 `TL-Q-13` | 图片必须走 `image_understand`，不得塞进 `source_ingest` 的 `html`/`bytes` |
| **C-6** | 格式判定位置 | `sc_parser_docs/spec.md` §7.1 把 `format_hint` 写在 `ParseRequest` ↔ 实测在 `ParseOptions` | 实测 `crates/sc-parser/src/api.rs`：`ParseRequest` 4 字段，`ParseOptions` 含 `format_hint` | `TL-E-27/32` 只透传；`TL-G-06` 登记偏差 | 以实测实现为准；建议 T-10 规格在后续修订回写，不由 T-14 改 |
| **C-7** | 骨架期门禁 | `workspace_skeleton/spec.md` §5.1.1（`sc-tools` 是 9 成员之一） ↔ `check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 含 `sc-tools`（入口 ≤15 行） | 实测 `skeleton_includes_sc_tools=True`、`ENTRY_MAX_LINES=15` | `TL-E-46` 要求实现阶段移出；`TL-Q-10` 待裁决是否允许改脚本 | 建议 A（单点修订，保留断言本体），与 T-12 `EX-Q-10` 同口径 |
| **C-8** | 零写盘边界 | `TL-E-08`（三工具运行路径零写盘） ↔ 既有 `bin/gen_docs.rs` 写 `fixtures/docs/edge/` | `gen_docs.rs` 使用 `fixture-gen` 并 `fs::write`；属离线夹具生成器 | `TL-E-08` 明确排除；`TL-Q-11` 默认 A | 验收检索需排除 `src/bin/gen_docs.rs`，并在报告注明 |
| **C-9** | 无专属回归编号 | `development.md` §7 的 RT-01 属 T-09/T-12、RT-03 属 T-10 | RT 清单无 T-14；T-11/T-12/T-13 均有同类缺口 | `TL-E-48` 只以 `tl_` 自证；`TL-G-07` | 不新增 RT；端到端「来源→解析→图片」由后续 T-20 编排验证 |
| **C-10** | 15 工具 vs 3 工具 | `workspace_skeleton/spec.md` §5.1.1 与 `architecture.md` §2 A5 均写「15 个工具」 ↔ T-14 只做 3 个 | `docs/todo.md` 第 69/71/72/73 行把工具拆为 T-14/T-15/T-17/T-18 | 本任务只提供 3 个入口；registry 归 T-20（`TL-Q-07`） | 建议 T-20 负责注册表与 schema 汇总；T-14 不定义全局 registry |

---

# 附录 D 不在本任务范围（明确划出）

1. **HTTP 接收与来源校验**：监听、随机端口、一次性 token、Host/Origin/Content-Type、限额（T-11，已实现）。
2. **扩展采集与投递**：MV3、DOM 提取、`{url, html}` 投递（T-12，已实现）。
3. **正文/文档解析**：HTML 正文抽取、PDF/DOCX/Markdown 解析、扫描件信号（T-09/T-10，已实现）。
4. **图片预处理与取文**：解码、EXIF、缩放、alpha、编码、`VisionPort` 实现（T-13，已实现；端口实现属宿主/Agent）。
5. **知识点抽取**：`kp_extract`、规范名/别名/类型/难度（T-15）。
6. **去重与合并**：三分类、`content_hash`、`Source` 构造（T-08/T-17）。
7. **落库与积分**：云表读写、`credit_ledger`、余额预检与记账（T-08/gateway）。
8. **Agent 运行时**：计划、工具循环、上下文预算、检查点、重试/超时（T-20）。
9. **UI 与宿主**：Tauri、Leptos、采集交互（T-01/T-24）。
10. **工具 schema/registry 与模型调用**：JSON Schema 归属、prompt、模型网关（T-20/A3）。
11. **多图/多文档批处理**：一次调用一个载荷/一张图。
12. **实现与设计**：本任务不产出 `design.md`、`tasks.md`、任何 `.rs` 代码。

---

# 附录 E 缺口登记（TL-G-01…TL-G-12，如实列出）

| 编号 | 缺口 | 现状（实测/引用） | 影响 |
| --- | --- | --- | --- |
| **TL-G-01** | T-14 无任何既有实现/规格 | `docs/specs/sc_tools/` 之前不存在；`crates/sc-tools/src/lib.rs` 3 行；无 `source_ingest`/`source_parse`/`image_understand` 实现 | 本文件为首版规格；实现阶段须另起设计与任务拆解 |
| **TL-G-02** | `fixtures/images/` 未就位 | 实测仅 `README.md`，无 `input/`/`expected/`；T-13 的 `IM-A-14` 未成立 | `image_understand` 无图片金标；只能验证参数形态与错误透传，不得声称金标通过 |
| **TL-G-03** | 白名单无 T-14 条目、sc-tools 零外部依赖 | 实测 115 条，`owner_task` 分布无 T-14；`crates/sc-tools/Cargo.toml` 无外部依赖 | 若 `TL-Q-07` 选 B（serde/schema），须新增白名单条目与裁决 |
| **TL-G-04** | `sc-tools` 仍在骨架期集合 | `check_repo_hygiene.py` 实测 `skeleton_includes_sc_tools=True`、`ENTRY_MAX_LINES=15` | 实现一落 `use `/`struct ` 即红；必须按 `TL-E-46` 同提交移除（`TL-Q-10`） |
| **TL-G-05** | `gen_docs` 写盘与工具运行期零写盘口径需分列 | `src/bin/gen_docs.rs` 使用 `std::fs::write` 写 `fixtures/docs/edge/` | 验收检索须排除该文件；`TL-Q-11` 待裁决 |
| **TL-G-06** | `format_hint` 位置与 T-10 规格不一致 | T-10 spec §7.1 写 `ParseRequest.format_hint`；实测在 `ParseOptions.format_hint` | 工具层只能按实测透传；建议 T-10 规格后续修订 |
| **TL-G-07** | 无 T-14 专属回归编号 | `development.md` §7 的 RT-01 属 T-09/T-12、RT-03 属 T-10；T-11/T-12/T-13 均有同类缺口 | 只能以 `tl_` 用例与 `TL-A-*` 自证；端到端归 T-20 |
| **TL-G-08** | T-11 载荷容量 1、一次性 token | `sc_ingest/spec.md` §7.4-8、`SI-Q-03`/`U-09`；`take_payload()` 取走即腾空 | `TL-Q-01` 选 B 时，工具层同一时刻只能处理一条载荷；并发取多条不成立 |
| **TL-G-09** | T-13 fixture/签署未完成 | `sc_image/report.md` §1/§6：`IM-A-14` 未成立；`fixtures/images` 无输入/金标 | `image_understand` 端到端无法取证；只能记「未验证」 |
| **TL-G-10** | MSRV 口径不一致 | `workspace_skeleton/spec.md` §4.5-1 写 1.85；实测 `rust-version=1.89`、toolchain 1.89.0 | 依赖选型以 1.89 为准；上游未改，`TL-E-13` 按实测记录 |
| **TL-G-11** | 工具 schema 序列化能力未定 | `sc-tools` 无 `serde`；白名单无 T-14；`TL-Q-07` 采信 A | 不提供 JSON Schema/序列化；若变更须重新裁决 |
| **TL-G-12** | 无真实调用方（Agent/宿主未实现） | T-20/T-01 未开始；T-14 只能以测试桩调用 | 工具调用形态（注入、并发、重试）只能以桩验证；端到端未成立 |

---

# 附录 F 编写期事实核查留痕（只读，未改任何文件）

| 核对项 | 方法 | 实测结果 |
| --- | --- | --- |
| `sc-tools` 入口 | `wc -l crates/sc-tools/src/*.rs`；`cat crates/sc-tools/src/lib.rs` | `lib.rs` 3 行；无公开入口；另有 `src/bin/gen_docs.rs` |
| `sc-tools` 依赖 | `cat crates/sc-tools/Cargo.toml` | workspace 内 5 条（`sc-core`/`sc-parser`/`sc-index`/`sc-store`/`sc-gateway`），无外部依赖；`sc-parser` 带 `fixture-gen` feature |
| 白名单条目 | `python3 -B -c '…contracts.EXTERNAL_DEPENDENCY_WHITELIST…'` | 115 条；`T-09` 51 / `T-11` 38 / `T-13` 17 / `T-10` 7 / `T-08` 2 |
| 骨架期集合 | `python3 -B -c '…check_repo_hygiene.SKELETON_PHASE_CRATES…'` | 7 项，含 `sc-tools`；`ENTRY_MAX_LINES=15` |
| `sc-parser` 公开面 | `grep "pub struct ParseRequest"`；`sed -n` 读取 `api.rs`/`api_image.rs` | `ParseRequest` 4 字段；`ParseOptions` 含 `format_hint`；`api_image` 以 `pub use` 暴露 `preprocess`/`extract`/`VisionPort`/`ImageOptions`/`ImageMeta` |
| 工具名检索 | `grep -rn "source_ingest\|source_parse\|image_understand"` | 除 `docs/todo.md` 第 69 行与上游规格引用外，无实现/规格 |
| fixture 现状 | `ls fixtures`；`ls fixtures/images` | `web/`、`docs/`、`images/`；`images/` 仅 `README.md` |
| 工具链 | `cat rust-toolchain.toml`；`grep rust-version Cargo.toml` | `channel=1.89.0`；`rust-version=1.89` |
| 本轮写入范围 | `git status --short`（落盘前） | 仅新增 `docs/specs/sc_tools/spec.md`；未改上游文档、未写代码、未运行 `cargo` 测试 |