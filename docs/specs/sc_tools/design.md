# 实现方案 · sc-tools 来源接入/解析/图片理解工具切片（T-14）

> 版本：v0.1 ｜ 2026-11-24 ｜ 状态：**待用户确认** ｜ 上游需求：`docs/specs/sc_tools/spec.md`（v0.1，48 条 `TL-E`、12 条 `TL-A`、15 条 `TL-Q` 全采信推荐、12 条 `TL-G`）
> 特性锚点：**F1 F2**；crate `sc-tools`（A5 工具层）；`docs/todo.md` 第 69 行 T-14。
> 本文只做**设计**：不写任何 `.rs`、不写 `tasks.md`、不改 `docs/specs/sc_tools/spec.md` 与任何上游文档、不改 `crates/**`、`Cargo.toml`、`Cargo.lock`。
> 术语沿用上游：**工具层**、**被委派能力**、**观察截断**、**登记结果**、**注入句柄**（与 `spec.md` §2 一致）。

---

## 0. 口径声明（先读）

### 0.1 `TL-Q-01…15` 已裁决口径在本方案中的落点

本方案**不重新打开**任何裁决，逐条落点如下（右列即实现期唯一口径）。

| 编号 | 裁决（A 组，采信推荐） | 本方案落点 |
| --- | --- | --- |
| TL-Q-01 | 显式参数 `{url, html\|bytes}`，不注入 `IngestServer` | `SourceIngestArgs` 只含 `url` + `SourcePayload`；`invoke` 无 `IngestServer` 形参（§2.2.2） |
| TL-Q-02 | 不生成 `SourceId` | `SourceRegistration` 无 ID/hash 字段（§2.3.2） |
| TL-Q-03 | 不新增 `tool.*` 码，只透传 + `source` 标注 | `ToolError.code: &'static str` 取自上游 `as_str()`；参数错误**借用**同域内既有 `invalid_option`（§2.4，见需确认项 D-1） |
| TL-Q-04 | base64 一律非法 | `ImageUnderstandArgs.image_bytes: &[u8]` 无 `String` 重载；`data:image`/`base64` 字面量在 `src` 命中 0 |
| TL-Q-05 | `VisionPort` 由 Agent 运行时注入 | `image_understand(args, limits)` 的 `args.vision_port: Option<&'a dyn VisionPort>`，工具层只读透传（§2.2.2） |
| TL-Q-06 | 截断 20,000 字符 / 200 块 | `DEFAULT_MAX_OBSERVATION_CHARS = 20_000`、`DEFAULT_MAX_OBSERVATION_BLOCKS = 200`（§2.1.3-c） |
| TL-Q-07 | 只提供函数入口，不引 `serde` | 无序列化实现、无 schema 常量导出、`Cargo.toml` 不变（§2.5） |
| TL-Q-08 | `tool_contract_version = 1` | `pub const TOOL_CONTRACT_VERSION: u32 = 1`（§2.2.2） |
| TL-Q-09 | 不设幂等键 | 三个 `Args` 无 `idempotency_key`；工具无状态、不缓存（§2.1.3-a） |
| TL-Q-10 | 允许单点修改 `check_repo_hygiene.py` 移出 `sc-tools` | 改 `scripts/check_repo_hygiene.py:17` 一行差集，保留断言本体（§2.5-1） |
| TL-Q-11 | `gen_docs` 写盘例外 | `src/bin/gen_docs.rs` **不修改**；零写盘检索显式排除该文件（§2.5-3） |
| TL-Q-12 | 统一 `pipeline::parse` | `source_parse` 唯一委派点即 `sc_parser::pipeline::parse`；无 `api_documents::*` 直呼（§2.4） |
| TL-Q-13 | 各沿用上游上限 | 工具层**不设**解析/图片字节上限；仅 `source_ingest`（无上游）判 5,242,880 B（§2.1.3-b） |
| TL-Q-14 | `src ≤ 600`、`tests ≤ 500`、用例 ≥ 24、前缀 `tl_` | 本方案预算 592 / 498 / 33 例（§2.1.2、§2.6） |
| TL-Q-15 | 工具层只返回计数，日志由 Agent 产出 | `ToolStats` 无时间字段；无 `tracing`/`log` 依赖；观测字段封闭（§2.3.2） |

`TL-Q-03` 的**参数错误码归属**在裁决策略内仍有一处未写死（「借用 `parse.invalid_option` 的风险需裁决」），本方案给出可实现的选择并列入 §2.8 待确认项 D-1；在确认前按 §2.4 表执行。

### 0.2 只读事实基线（本轮实测，非推断）

| 事实 | 证据位置 | 实测结果 |
| --- | --- | --- |
| `sc-tools` 入口 | `crates/sc-tools/src/lib.rs` | 3 行 `//!`（职责/组件/本 crate 不做），无公开入口 |
| `sc-tools` 夹具生成器 | `crates/sc-tools/src/bin/gen_docs.rs` | 29 行；`std::fs` 写 `fixtures/docs/edge/`；用 `fixture-gen` feature |
| `sc-tools` 依赖 | `crates/sc-tools/Cargo.toml` | 5 条内部边（`sc-core`/`sc-parser`(带 `fixture-gen`)/`sc-index`/`sc-store`/`sc-gateway`），0 外部包 |
| 工作区 lint | `Cargo.toml:33-34` | 仅 `unwrap_used = "deny"`；**未启用** `unused_crate_dependencies` |
| 解析统一入口 | `crates/sc-parser/src/pipeline.rs:38,43` | `parse(&ParseRequest) -> ParseOutcome`；`parse_observed` 供观察者 |
| 解析请求契约 | `crates/sc-parser/src/api.rs:7-16` | `html_bytes: &'a [u8]` + `url` + `content_type` + `options: ParseOptions`（owned） |
| 解析选项 | `crates/sc-parser/src/api.rs:20-63` | 21 字段，含 `format_hint: Option<String>`（与 T-10 规格 §7.1 位置不一致，`TL-G-06`） |
| 解析成功产物 | `crates/sc-parser/src/api.rs:167-180` | `blocks: Vec<Block>`、`text: String`、`metadata`、`confidence: u8`、`warnings: Vec<Warning>`、`stats: Stats` |
| 解析失败码 | `crates/sc-parser/src/api.rs:397-439` | `FailureCode` 9 变体：`empty_input`/`not_html`/`invalid_encoding`/`too_large`/`too_deep`/`title_missing`/`no_content`/`extraction_below_threshold`/`invalid_option` |
| 块模型 | `crates/sc-parser/src/api.rs:213-256` | 七类：`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow` |
| 图片入口 | `crates/sc-parser/src/api_image.rs:7` → `internal/documents/image/mod.rs:32` | `extract(&[u8], &ImageMeta, &ImageOptions, Option<&dyn VisionPort>) -> ImageOutcome` |
| 图片选项 | `crates/sc-parser/src/api_image.rs:32-53` | 10 字段，`Default` 为规格值（20 MiB / 24 MP / 长边 1600） |
| 图片成功/失败产物 | `crates/sc-parser/src/api_image.rs:385-418` | `ImageDocument{blocks,text,metadata,confidence,warnings: Vec<ImageWarning>,stats: ImageStats}`、`ImageFailure{code,detail,stats}` |
| 图片失败码 | `docs/specs/sc_image/spec.md:745` | 15 码封闭集合（`image.*`） |
| `VisionPort` | `crates/sc-parser/src/api_image.rs:374-381` | `Send + Sync`；`extract(&self, &NormalizedImage, &ImageMeta) -> Result<VisionText, VisionError>`；crate 内实现数 0 |
| 骨架期门禁 | `scripts/check_repo_hygiene.py:16-18` | `ENTRY_MAX_LINES=15`；`SKELETON_PHASE_CRATES = set(EXPECTED_MEMBER_NAMES) - {"sc-core","sc-ingest"}` → 7 项（含 `sc-tools`） |
| 卫生检查项数 | `scripts/check_repo_hygiene.py:225-240` | 8 条断言 → `passed=8` |
| 契约指纹 | `scripts/verify_deps.py:66-72`；`scripts/scverify/contracts.py:856` | `contract_sha256()` 只哈希 `workspace_skeleton/spec.md` §5.2.1-3 表格块；`FROZEN_CONTRACT_SHA256=1a813c76…5dcdc9` |
| 外依赖白名单 | `scripts/scverify/contracts.py:31…` | 115 条，`owner_task` 分布 T-09 51 / T-11 38 / T-13 17 / T-10 7 / T-08 2；**无 T-14** |
| 允许依赖边 | `docs/specs/workspace_skeleton/spec.md:279-289` | `sc-tools` → `sc-core, sc-parser, sc-index, sc-store, sc-gateway`（5 条，与 `Cargo.toml` 一致） |
| 夹具 | `fixtures/web/`（10 页 + `edge/` + `expected/`）、`fixtures/docs/rt03/`（PDF/DOCX/MD + `expected/`）、`fixtures/images/`（仅 `README.md`） | 图片无输入/金标（`TL-G-02`） |
| 工具链 | `rust-toolchain.toml` / 根 `Cargo.toml` | 1.89.0 / `edition = "2024"` / `rust-version = "1.89"` |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

工具层本身**零实现**；可复用的只有「被委派能力」与「契约类型」。二者的匹配关系如下（匹配度指「该需求点能否直接由存量满足」）。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| `source_parse` 的解析委派（`TL-E-31`） | `pipeline::parse(&ParseRequest) -> ParseOutcome` | `crates/sc-parser/src/pipeline.rs:38` | 100% |
| 解析的格式判定（HTML/PDF/DOCX/MD 统一入口，`TL-E-27/32`） | `format::dispatch` + `documents::parse_document`（`pipeline::parse_observed:51-54` 内部分派） | `crates/sc-parser/src/pipeline.rs:51` | 100% |
| 解析选项校验与体积闸门（`TL-E-33`，不复制阈值） | `ParseOptions::validate`（`api.rs:95-152`）+ `html_bytes.len() > max_input_bytes → TooLarge`（`pipeline.rs:47-49`） | `crates/sc-parser/src/api.rs:95` | 100% |
| `image_understand` 的取文委派（`TL-E-37`） | `api_image::extract(&[u8], &ImageMeta, &ImageOptions, Option<&dyn VisionPort>)` | `crates/sc-parser/src/internal/documents/image/mod.rs:32` | 100% |
| 图片预处理（解码/EXIF/缩放/编码，`TL-E-40`） | `extract` 内部 `run()` 10 步；`preprocess` 独立入口 | `.../image/mod.rs:23,56` | 100%（工具层不直调，经 `extract`） |
| 端口缺失语义（`TL-E-38`） | `None` → `port::call` 产 `image.vision_unavailable`，`preprocess_done=true` | `crates/sc-parser/src/api_image.rs:36,43`；`.../image/port.rs` | 100% |
| 图片失败码透传（`TL-E-42`） | `ImageFailureCode` 15 变体 + `as_str()` | `crates/sc-parser/src/api_image.rs:280-336` | 100% |
| 解析失败码透传（`TL-E-35`） | `FailureCode` 9 变体 + `as_str()` | `crates/sc-parser/src/api.rs:397-439` | 100% |
| 结果块模型（七类，`TL-E-34/43`） | `api::Block`（七变体，`PartialEq`） | `crates/sc-parser/src/api.rs:213-256` | 100% |
| 元数据/置信度/统计字段 | `Metadata`（4 字段）、`Stats`（15 字段）、`ImageStats`（21 字段） | `api.rs:260-304`、`api_image.rs:165-208` | 100% |
| 告警结构与码 | `Warning{code,detail}` + `WarningCode::as_str`；`ImageWarning{code,detail}` + `ImageWarningCode::as_str`（9 变体） | `api.rs:334-360`、`api_image.rs:231-275` | 100%（两域结构不同，需统一投影） |
| 5 MiB 载荷上限的口径来源（`TL-E-26`） | T-11 §7.1 的 5,242,880 B 约束（`sc_ingest/spec.md`） | `docs/specs/sc_ingest/spec.md` §7.1 | 75%（`source_ingest` 无上游可委派，需工具层自判） |
| 依赖边与白名单（`TL-E-45`） | 5 条内部边 + 0 外部包；白名单 115 条 | `crates/sc-tools/Cargo.toml`、`scripts/scverify/contracts.py:31` | 100%（无需变更） |
| 骨架期门禁的可退出机制（`TL-E-46`） | `check_skeleton_size` 已支持「从集合移除即退出作用域」，断言本体不删 | `scripts/check_repo_hygiene.py:135-162` | 75%（需一处集合差集修改） |
| 契约指纹稳定性（`TL-A-10` 前提） | `contract_sha256()` 只哈希 §5.2.1-3 表格块，Python 常量不计入 | `scripts/verify_deps.py:66-72` | 100%（不改上游表格即不变） |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 工具入口导出（`TL-E-15/17`） | `crates/sc-tools/src/lib.rs` 3 行 `//!`，无 `mod`/`pub use` | 入口无任何可用符号；且入口一旦出现 `use `/`pub struct` 即触发 `check_skeleton_size` 红 | 改写 `lib.rs` 为「3 行 `//!` 保留 + `mod` 声明 + `pub use`」，同时按 `TL-Q-10` 从 `SKELETON_PHASE_CRATES` 移除 `sc-tools`（§2.5-1） |
| 告警统一投影（`TL-E-34/43`） | 两套告警类型：`api::Warning{code: WarningCode, detail}` 与 `api_image::ImageWarning{code: ImageWarningCode, detail}` | 结构不同、码枚举不同；工具结果要求**单一** `warnings` 字段 | 引入工具侧 `ToolWarning{code: &'static str, detail: Option<String>}`，`code` 取上游 `as_str()`，`detail` 统一压到 ≤32 字符（§2.3.2） |
| 骨架期集合（`TL-E-46`） | `SKELETON_PHASE_CRATES` 由差集表达式生成，含 `sc-tools` | 集合生成式无法「只移除一个成员」而不动其它 | 仅把差集字面量改为 `{"sc-core","sc-ingest","sc-tools"}`，`checked` 7→6，断言本体与其它 crate 约束保留 |
| 零写盘检索口径（`TL-E-08` / `TL-Q-11`） | `src/bin/gen_docs.rs` 使用 `std::fs::create_dir_all`/`fs::write` | 检索 `std::fs` 会命中该文件，属离线夹具生成器 | 验收检索命令显式排除 `src/bin/gen_docs.rs`（`grep --exclude`），并在报告中注明排除理由；文件本身不改 |
| 确定性证据口径（`TL-E-04/20`） | 上游无共享的 `sha256` 辅助（`sc-parser/tests/support/sha256.rs` 属 T-09 的 integration target，不可跨 crate 复用） | 工具结果需「逐字节相同」证据；自写 sha256 约 80–110 行，会挤占 500 行测试预算 | 以 `format!("{:?}", outcome)` 的字符串逐字节相等 + `runs=100` 作为等价证据，并在报告登记为偏差（§2.6.1、需确认项 D-5） |

### 1.1.3 需要新增的功能或接口

按业务模块分组；每组给出输入、输出与核心逻辑，并标注依赖。

**A. 工具契约（新增，无上游对应）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 工具名封闭与分派 | `&str` / `ToolName` | `ToolName` 或参数错误 | 三元素封闭；未知名 → 参数错误，字段 `tool` | 无 |
| 参数校验（三工具） | 三个 `Args` | `Ok(())` 或 `Err(ToolError)` | 字段集合/类型/长度/互斥/控制字符；**不复制**上游阈值 | 无 |
| 结果统一类型 | — | `ToolOutcome` | 成功/失败互斥，失败不携带正文 | `sc_parser::api::Block` |
| 观察截断 | `&str` 或 `&[Block]` + limits | 截断值 + 布尔 | 字符级 / 块级，UTF-8 边界安全 | 无 |
| 统计装配 | 上游 `Stats`/`ImageStats` + 截断结果 | `ToolStats` | 只读投影，不重算上游字段 | 上游统计类型 |

**B. `source_ingest`（新增，无委派）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 登记映射 | `url` + `SourcePayload` + 可选 `content_type`/`format_hint` | `SourceRegistration` | 长度/类型/提示/`parseable`/告警；不生成 ID/hash、不落库、不去重 | 无 |
| 载荷上限 | 载荷字节 | 参数错误（超限） | 5,242,880 B 恰好通过、+1 拒绝；`detail` 带上限值 | 无（T-11 口径对齐） |
| 一次登记观测 | 登记结果 | `ToolStats.source_ingest` 计数 | 字段封闭：来源长度/内容类型/格式提示/结果码 | 无 |

**C. `source_parse`（新增，委派 1 次）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 解析委派 | 字节 + `url`/`content_type` + `Option<&ParseOptions>` | `ParseOutcome` | 组 `ParseRequest`（`options` 缺省 `default()`），恰 1 次 `pipeline::parse` | `sc-parser` |
| 成功映射 | `ParseDocument` | `ToolResult` | 六字段一一映射 + 截断；块/文本/元数据不改写 | `api::Block` 等 |
| 失败映射 | `ParseFailure` | `ToolError` | `code.as_str()` 逐字透传 + `detail` 压 32 + `source=Parse` | `FailureCode` |

**D. `image_understand`（新增，委派 1 次）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 取文委派 | 单图字节 + `ImageMeta` + `Option<&ImageOptions>` + `Option<&dyn VisionPort>` | `ImageOutcome` | 恰 1 次 `api_image::extract`；端口原样透传 | `sc-parser` + 注入方 |
| 成功映射 | `ImageDocument` | `ToolResult` | 六字段映射 + 截断；不写 EXIF、不落库 | `api::Block` 等 |
| 失败映射 | `ImageFailure` | `ToolError` | `code.as_str()` 逐字透传 + `source=Image` | `ImageFailureCode` |

**边界确认**：本方案**不新增**第 4 个工具名、不新增 `tool.*` 码、不新增外部依赖、不新增内部依赖边、不定义全局 registry、不实现 `VisionPort`、不做格式嗅探/图片解码/HTTP 接收。

## 1.2 存量功能详细分析

### 1.2.1 `sc_parser::pipeline::parse`

**接口契约**：入参 `&ParseRequest<'_>`，`html_bytes` 为**借用**切片（不复制）；出参 `ParseOutcome::{Ok(ParseDocument), Err(ParseFailure)}`；无副作用、无全局状态、单次调用、不重试、不计时。

**业务规则（调用方必须知道的顺序）**：
1. `options.validate()` → 首个越界字段名 → `parse.invalid_option`（`detail=字段名`）；
2. `html_bytes.len() > options.max_input_bytes` → `parse.too_large`（`detail=input_bytes`）；
3. 之后才进入格式分派与解析。

**扩展点**：`parse_observed(request, observer)` 接受 `&dyn ParseObserver`。本方案**不使用**它：`TL-Q-15` 已裁决「工具层只返回计数、日志由 Agent 产出」，引入观察者会把 T-20 的职责提前到工具层（并可能引入跨层依赖）。

**约束**：`ParseOptions` 为 owned（`clone` 一次是可接受的，选项不是等长缓冲）；`format_hint` 在 `ParseOptions` 而非 `ParseRequest`（`TL-G-06`），工具层**不得**另设同义字段。

### 1.2.2 `sc_parser::api_image::extract`

**接口契约**：`extract(image_bytes: &[u8], meta: &ImageMeta<'_>, options: &ImageOptions, port: Option<&dyn VisionPort>) -> ImageOutcome`。全部参数借用；返回拥有型文档/失败。

**内部顺序（决定工具层的错误面）**：
1. `options` 校验失败 → `image.invalid_option`；
2. `image_bytes.is_empty()` → `image.empty_input`；
3. 字节上限 → `image.too_large_bytes`；
4. 魔数嗅探 → `image.unsupported_format`；
5. 声明像素/帧数 → `image.too_large_pixels`/`image.too_many_frames`；
6. 解码/缩放/编码 → `image.decode_failed`/`image.payload_too_large`；
7. 端口取文：`port=None` → `image.vision_unavailable`（且 `stats.preprocess_done=true`）；端口 4 类错误 → `vision_rejected`/`vision_timeout`/`vision_failed`/`vision_empty`。

**扩展点**：`preprocess` 是独立入口（只到第 6 步）。工具层**不直接调用** `preprocess`——`extract` 内部已复用同一 `run()`，重复调用会翻倍 CPU 且违反「每工具一个委派点」。

**约束**：`VisionPort: Send + Sync`，端口线程安全由注入方保证；`extract` 只调用端口 1 次；端口 panic 不被捕获（`sc_image/report.md` D-9），属契约责任。

### 1.2.3 公开类型面（工具层直接复用，不复制定义）

| 类型 | 字段要点 | 工具层用法 |
| --- | --- | --- |
| `api::Block` | 七变体；`PartialEq`（便于确定性断言与截断后比对） | `ToolResult.blocks: Option<Vec<Block>>`，原样搬运 |
| `api::Metadata` | `title`/`byline`/`published_at`/`language` | 原样搬运 |
| `api::Stats` | 15 字段（`input_bytes`/`node_count`/`block_count`/`char_count`/`truncated`/`format`/`page_count`/`scan`/…） | 只读投影到 `ToolStats`，**不重算** |
| `api::Warning`/`WarningCode` | `code: WarningCode`（12 变体）+ `detail: Option<String>` | `code.as_str()` → `ToolWarning.code` |
| `api_image::ImageStats` | 21 字段（`source_format`/`frame_count`/`animated`/`vision_used`/`preprocess_done`/…） | 只读投影 |
| `api_image::ImageWarning`/`ImageWarningCode` | 9 变体 + `detail` | 同上 |
| `api::FailureCode` | 9 变体 | `as_str()` 逐字透传 |
| `api_image::ImageFailureCode` | 15 变体 | `as_str()` 逐字透传 |
| `ImageMeta<'a>` | 4 个 `Option<&'a str>` 提示 | 参数区直接接受，**工具层不重校验**（除长度上限与路径分隔符禁用，见 §2.1.3-b） |
| `ParseOptions`/`ImageOptions` | owned，`Clone`，带 `Default` | `Option<&T>` 透传；`None` → `T::default()` |

### 1.2.4 门禁脚本的既有行为

1. **`check_skeleton_size`**：只对 `SKELETON_PHASE_CRATES` 成员断言「入口 `crates/<c>/src/lib.rs` 或 `src/main.rs` ≤ 15 行且无 7 个业务关键字」。注释行不参与关键字判定。入口之外的 `src/**` 与 `tests/**` 不受该断言约束（这是 `sc-parser` 已在业务态仍能通过的原因）。
2. **`entries`**：`crates/*/src/lib.rs`（8 个）+ `crates/*/src/main.rs`（`sc-cli`，1 个）= 9；`sc-tools` 无 `main.rs`，`bin/gen_docs.rs` 不参与。
3. **`check_crate_header`**：要求每个入口含「职责」「本 crate 不做」声明；`sc-tools` 改写后必须保留原 3 行 `//!`。
4. **`contract_sha256`**：取 `workspace_skeleton/spec.md` 中 `| crate | 允许依赖的 workspace crate |` 起至下一个空行前的整块做 SHA-256。因此**任何**对该表格的改动都会改变指纹；反过来说，只要不动该表（本方案不动），`CONTRACT_SHA256` 恒为 `1a813c76…5dcdc9`。
5. **`check_external_deps`**：比较 `cargo metadata` 全量外部包名集合与白名单名字集合的双向差集。本方案不新增包 → `unlisted=0 stale=0`，白名单**无需** T-14 条目。

### 1.2.5 存量约束清单（设计必须服从）

1. `sc-tools` 只能依赖 `sc-core`、`sc-parser`、`sc-index`、`sc-store`、`sc-gateway` 五条边；本方案只用 `sc-parser`（其余四边保留声明，不改 `Cargo.toml`）。
2. 工作区仅 deny `unwrap_used`；错误路径不得 `unwrap`/`expect`/`panic!`。
3. 上游 `ParseFailure.detail` 已压到 32 字符，`ImageFailure.detail` 上限 200 字符 → **工具层必须再压一次**到 32（`TL-E-09`）。
4. 上游 `Stats.truncated` 表示「解析器自身输出截断」，与工具层 `ToolResult.truncated`（观察截断）**语义不同**，必须分列，不得互相覆盖。
5. `ImageDocument.blocks` 只含 `Paragraph`；`ParseDocument.blocks` 可为七类。工具层不合并、不重排。
6. `ImageStats.truncated` 表示「告警被截断」，同样不等价于观察截断。
7. `extract` 在 `port=None` 时**先完成**预处理再失败；因此 `Err` 场景的 `stats.preprocess_done` 对调用方有意义，工具层不丢弃上游部分统计（仅忽略，见 D-6）。
8. `source_ingest` 无上游可委派：其体积上限、URL 长度、`file_name` 路径分隔符禁用必须工具层自判。
9. `source_parse`/`image_understand` **不得**自判字节上限（`TL-Q-13`），否则产生第二套上限来源。
10. 所有 `pub` 项必须带 `///` 文档，并写明「副作用 / 幂等 / 失败时是否已产生部分输出 / 是否持有全局状态」（`TL-E-11`）。
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor "工具调用方\n(Agent T-20 / 测试桩)" as UP
component "sc-tools\n三个入口 (T-14)" as T
component "sc-parser::pipeline::parse\n(T-09/T-10 统一入口)" as P
component "sc-parser::api_image::extract\n(T-13)" as I
component "VisionPort 实现\n(注入方，crate 之外)" as VP

UP --> T : tool + args + limits(+ Option<&dyn VisionPort>)\n[进程内同步调用，每轮 1 次]
T --> P : parse(&ParseRequest)\n[恰 1 次/调用；借用字节]
T --> I : extract(bytes, &meta, &options, port)\n[恰 1 次/调用；借用字节]
I --> VP : extract(&NormalizedImage, &ImageMeta)\n[仅 port=Some；同步 1 次]
note right of T
  无网络 / 无写盘 / 无模型 / 无 DB
  无全局状态、无缓存、无重试、无计时
  错误码只透传 + source 标注
end note
@enduml
```

**通信协议与频率**：全部为同进程函数调用，无 IPC、无序列化、无队列。每次工具调用对上游的调用次数恒为 1（`TL-E-21`），参数校验失败时为 0（`TL-E-16`）。**不注入** `IngestServer`（`TL-Q-01` 裁决 A），因此上下文视图无 `sc-ingest` 节点。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle

package "crates/sc-tools/src" {
  [lib.rs\n入口导出] as L
  [contract.rs\n公开类型与常量] as C
  [rules.rs\n规则表] as R
  [validate.rs\n参数校验] as V
  [map.rs\n映射 + 截断 + 统计] as M
  [ingest_reg.rs\n登记映射] as G
  [delegate.rs\n委派 + 分派] as D
  [bin/gen_docs.rs\n离线夹具生成器\n(T-10 遗留，不改)] as X
}

L --> C
L --> D
D --> V : 先校验
V --> R : 上限/字段名
D --> M : 上游结果 → ToolResult
D --> G : source_ingest 无委派路径
C --> R
@enduml
```

**模块清单与行数预算**（`src` 合计 **592 ≤ 600**；`bin/gen_docs.rs` 不计入预算，也不修改）

| # | 文件（相对 `crates/sc-tools/`） | 动作 | 职责 | 预算（行） |
| --- | --- | --- | --- | --- |
| M-1 | `src/lib.rs` | **改写** | 保留原 3 行 `//!`（职责/组件/本 crate 不做）；`mod` 声明；`pub use` 导出三个入口与公开类型 | 32 |
| M-2 | `src/contract.rs` | 新增 | `ToolName`/`ToolArgs`/`SourceIngestArgs`/`SourceParseArgs`/`ImageUnderstandArgs`/`SourcePayload`/`ObservationLimits`/`ToolOutcome`/`ToolResult`/`ToolError`/`ToolErrorSource`/`ToolStats`/`ToolWarning`/`SourceRegistration`/`TOOL_CONTRACT_VERSION`/两个默认值常量 | 150 |
| M-3 | `src/rules.rs` | 新增 | 单点规则表：三工具名、默认 limits、载荷上限 5,242,880、URL/content_type/format_hint/file_name/source_url/declared_mime/locale_hint 长度上限、参数错误借用的码名 | 70 |
| M-4 | `src/validate.rs` | 新增 | 三工具字段级校验 + 固定校验顺序；不做魔数嗅探、不判解析/图片字节上限 | 115 |
| M-5 | `src/map.rs` | 新增 | `ParseDocument`/`ImageDocument` → `ToolResult`；字符/块截断；`ToolStats` 只读投影；告警统一投影 | 110 |
| M-6 | `src/ingest_reg.rs` | 新增 | `source_ingest` 登记映射（长度/类型/提示/`parseable`/告警）+ 一次登记观测计数 | 60 |
| M-7 | `src/delegate.rs` | 新增 | `source_parse`/`image_understand` 的委派与错误映射；`invoke` 分派 | 55 |
| — | `src/bin/gen_docs.rs` | **不改** | T-10 离线夹具生成器（写盘，`TL-Q-11` 已排除） | 29（既有） |
| **合计（src，不含 bin）** | | | | **592 ≤ 600** |

**性能预算落点**（`TL-E-01` p95 ≤ 5 ms）：工具自身开销只由「校验 + `Vec` 搬运 + 截断 + 统计投影」构成；字节全程借用，唯一复制是 `text.to_owned()` 的截断结果（≤ 20,000 字符）。`map.rs` 不做 `sort`/`hash`/`format!` 大字符串拼接。

### 2.1.3 实现设计文档

#### （a）无状态、幂等、单次调用

```plantuml
@startuml
[*] --> Checked : invoke / 单工具入口
Checked --> Rejected : 工具名/limits/字段非法
Checked --> Delegated : 校验通过
Delegated --> Failed : 上游 Err
Delegated --> Mapped : 上游 Ok
Mapped --> [*] : Ok(ToolResult)
Failed --> [*] : Err(ToolError)（source=parse|image）
Rejected --> [*] : Err(ToolError)（source=tool, field=…）
note bottom of Delegated
  上游调用次数恒为 1
  无重试 / 无超时 / 无取消 / 不读时钟
end note
@enduml
```

1. **无状态**：无 `static mut`、无 `OnceLock`、无 `lazy_static`、无 `RefCell` 全局；全部结果为局部构造。同一进程可并发调用不同工具（`TL-E-22`）。
2. **幂等**：同 `args` + 同 `limits` + 同注入句柄 → 逐字节相同结果（`TL-E-04/20`）。不记忆调用历史、不缓存、不消费凭据、不修改注入句柄。
3. **单次调用、不重试**：`delegate.rs` 内每个工具**只有一个**上游调用表达式；无循环、无 `retry`、无 `sleep`、无 `Instant`（`TL-E-21/03`）。
4. **不产生部分输出**：`Err` 分支只构造 `ToolError`，不携带 `blocks`/`text`/`metadata`（`TL-E-17`）。
5. **不设幂等键**：三个 `Args` 无 `idempotency_key` 字段（`TL-Q-09`）。

#### （b）参数校验顺序（与上游 `parse.*`/`image.*` 的职责映射）

校验顺序是**契约的一部分**（同一非法输入必须稳定命中同一字段），实现必须严格按此顺序短路。

**公共前置（`invoke` 层，先于具体工具）**

| 序 | 检查 | 失败字段 | 归属 |
| --- | --- | --- | --- |
| P-1 | 工具名 ∈ 三元素 | `tool` | 工具层 |
| P-2 | `limits.max_chars ∈ 1..=10_000_000` | `limits` | 工具层 |
| P-3 | `limits.max_blocks ∈ 1..=10_000` | `limits` | 工具层 |

**`source_ingest`（无委派，全部自判）**

| 序 | 检查 | 失败字段 | 说明 |
| --- | --- | --- | --- |
| I-1 | `url` trim 后 `1..=2048` 字符 | `url` | 空/超长同码 |
| I-2 | `url` 无 `char::is_control()` | `url` | 控制字符含 `\r`/`\n`/`\t` |
| I-3 | 载荷 trim 后非空 | `payload` | `Html` 用 `trim_ascii` 判空；`Bytes` 用 `is_empty` |
| I-4 | 载荷 `≤ 5_242_880` B | `payload` | 恰好通过、+1 拒绝；`limit=5_242_880` |
| I-5 | `content_type ≤ 128` 字符 | `content_type` | 仅提示透传 |
| I-6 | `format_hint ≤ 255` 字符 | `format_hint` | 仅提示，不决定格式 |

> `html`/`bytes` 的互斥由 `SourcePayload` 枚举在**类型层**保证（不存在「同时提供」或「都不提供」的取值），无需运行期分支；`spec.md` §5.1.3-2 的互斥场景在 Rust API 下不可构造，测试改用「构造 `SourcePayload` 之外的调用形态」覆盖（见 §2.6.1）。

**`source_parse`（字节上限与选项校验交给上游）**

| 序 | 检查 | 失败字段 | 归属 |
| --- | --- | --- | --- |
| S-1 | `url` 存在时 `≤ 2048` 字符 | `url` | 工具层（上游不校验该字段长度） |
| S-2 | `content_type` 存在时 `≤ 128` 字符 | `content_type` | 工具层 |
| — | 字节空 → `parse.empty_input` | — | **上游**（不复制判定） |
| — | 字节 > `options.max_input_bytes` → `parse.too_large` | — | **上游** |
| — | `options` 越界 → `parse.invalid_option` | — | **上游**（`ParseOptions::validate`） |

**`image_understand`（字节上限、像素、解码交给上游）**

| 序 | 检查 | 失败字段 | 归属 |
| --- | --- | --- | --- |
| G-1 | `image_bytes` 不以 `data:`/`base64:` 开头 | `image_bytes` | 工具层（`TL-Q-04`） |
| G-2 | `image_bytes` 不是 `http://`/`https://`/`file://` 开头的文本 | `image_bytes` | 工具层（`TL-E-41` 非法形态） |
| G-3 | `meta.file_name` 存在时 trim 后非空、`≤255` 字符、不含 `/` 或 `\` | `file_name` | 工具层（`IM-E-42` 形态口径） |
| G-4 | `meta.source_url` 存在时 `≤2048` 字符 | `source_url` | 工具层 |
| G-5 | `meta.declared_mime` 存在时 `≤128` 字符 | `declared_mime` | 工具层 |
| G-6 | `meta.locale_hint` 存在时 `≤64` 字符 | `locale_hint` | 工具层 |
| — | 空字节 → `image.empty_input` | — | **上游** |
| — | 字节 > `options.max_input_bytes` → `image.too_large_bytes` | — | **上游** |
| — | 魔数不识别 → `image.unsupported_format` | — | **上游** |
| — | `options` 越界 → `image.invalid_option` | — | **上游** |

> G-1/G-2 是**字符串形态**拒绝，不读图片魔数、不判格式，因此不违反 `TL-E-27/32`（禁魔数嗅探）。G-3 的规则与 `image/port.rs::valid_name` 同源，但用途不同：上游那处只决定「标题是否可用 file_name 兜底」，工具层这处决定「参数是否被允许」（`TL-E-41` 要求不进入 `extract`）；不复制任何 `image.*` 码定义。

#### （c）观察截断算法（字符 / 块，UTF-8 边界）

**字符截断（`text`）**

1. 计数单位：**Unicode 标量值**（Rust `char`），不做字素簇（grapheme cluster）切分、不做 NFC/NFD 归一。组合符与 ZWJ 序列可能被切断在标量边界上，这是「不破坏 UTF-8 合法性」的下界，须在 `ToolStats` 中如实反映。
2. 边界定位：`text.char_indices().nth(max_chars)` 取**第 `max_chars` 个字符的起始字节偏移**；命中 `Some((offset, _))` 时取 `text[..offset]`，否则原样保留。**禁止**任何 `&text[..n]`、`text.as_bytes()[..n]`、`String::truncate(n)` 形式的字节下标（会切在 `char` 中间导致 panic 或返回 `Err`）。
3. 结果：`(截断后文本, text_truncated: bool)`；`text_truncated = 存在第 max_chars+1 个字符`。
4. `max_chars = 0` 被 P-2 拒绝，因此不存在「返回空串但未截断」的歧义。

**块截断（`blocks`）**

1. `blocks.truncate(max_blocks)`：保留前 N 块，**顺序与块类型不变**，不新增第 8 类块。
2. `blocks_truncated = original_len > max_blocks`。
3. `text` 与 `blocks` **各自独立**截断，不重算 `text` 由块渲染的结果（重算等于改写上游产物，违反 `TL-E-36`）。

**标记与统计同步**：`ToolResult.truncated = text_truncated || blocks_truncated`；`ToolStats.chars_out = 截断后 chars().count()`、`blocks_out = 截断后 len()`、`text_truncated`/`blocks_truncated` 分列。上游 `Stats.truncated`（解析器自身截断）与 `ImageStats.truncated`（告警截断）**不并入**工具层标记，只在 `ToolStats.source_truncated` 中只读投影。

**结果结构完整性**：截断只发生在字段内部，`ToolOutcome` 的枚举形状、字段集合、`blocks` 元素结构始终完整；不存在「半个 JSON」的状态（`architecture.md` §6）。

#### （d）设计决策表

| 编号 | 决策 | 备选 | 选择理由 |
| --- | --- | --- | --- |
| T14-D-01 | 三个入口**各自公开** + 一个 `invoke` 分派 | 只给 `invoke` | `TL-E-15` 要求工具名封闭，但调用方（T-20）通常已知工具名；直调可省一次分支，`invoke` 保留字符串入口以覆盖「未知工具名」用例 |
| T14-D-02 | `blocks` 复用 `sc_parser::api::Block` | 定义工具侧 `ToolBlock` | 零转换即零改写（`TL-E-34/36`）；类型层天然封闭为七类，`unknown_block_kinds` 不可能 >0 |
| T14-D-03 | `warnings` 统一为 `ToolWarning{code: &'static str, detail}` | 保留两套上游告警类型 | `spec.md` §6.5-6 要求单一 `warnings` 字段；`as_str()` 已是稳定码串，不需要复制枚举 |
| T14-D-04 | `parseable: Option<bool>` 恒为 `None` | 用魔数/扩展名判 | 工具层禁嗅探（`TL-E-27`）；不委派解析就没有判定依据，谎报 `true` 比 `None` 更糟（见 D-2） |
| T14-D-05 | 参数错误**按目标域**借用 `invalid_option` | 统一借 `parse.invalid_option` / 新增 `tool.*` | `image_understand` 的参数错误落在 `image.invalid_option` 与调用方对「图片域」的预期一致；不新增命名空间（`TL-Q-03`） |
| T14-D-06 | `ToolStats` 增 `text_truncated`/`blocks_truncated` | 只留一个 `truncated` | 调用方需知道是「文本被砍」还是「块被砍」；均为可选新字段，符合 `TL-E-12` 兼容规则 |
| T14-D-07 | 确定性证据用 `Debug` 逐字节等价 | 自写 sha256 / 引 `sha2` | 不新增依赖（`TL-E-45`）、不挤占 500 行测试预算（见 D-5） |
| T14-D-08 | `source_parse` 的 `ParseOptions` 由 `delegate.rs` `clone()` 一次 | 要求调用方传 owned | `ParseRequest` 需要 owned `options`；`Option<&ParseOptions>` 对调用方更友好，选项不是等长缓冲（`TL-E-06` 不受影响） |
| T14-D-09 | `source_ingest` 接受 `Bytes` 载荷 | 只接 `Html` | `spec.md` §6.2-3 保留 `bytes`；`TL-E-26` 正文只写 `{url, html}` 属措辞窄化（见 D-3） |
| T14-D-10 | 不调用 `parse_observed` | 传 `NullObserver` / 自建观察者 | `TL-Q-15`：工具层只返回计数，日志归 T-20；引观察者会把 T-20 职责提前 |
| T14-D-11 | 不调用 `api_image::preprocess` | 先 `preprocess` 再 `extract` | `extract` 内部已 `run()`；二次调用翻倍 CPU 且新增第二个委派点 |
| T14-D-12 | `ToolError` 手写 `Display`/`Error` | 引 `thiserror` | 木 crate 零外部依赖（`TL-E-45`）；与 `sc-core` 的 `SC-E-47`（不批准 thiserror）同口径 |
| T14-D-13 | `observation` 以 `ToolStats` 字段承载 | 单独观测事件结构 | `TL-Q-15` 要求字段封闭且只有计数；并入 `stats` 可少一个公开类型 |
| T14-D-14 | 拒绝对 `image_bytes` 做魔数预检 | 预检 PNG/JPEG 首字节 | 预检等于嗅探（`TL-E-27/40`）；只有 G-1/G-2 的**文本形态**判断属参数合法性 |

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 分类 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `source_ingest` | 工具入口 | 稳定（`tool_contract_version=1`） | 无委派；登记映射 |
| `source_parse` | 工具入口 | 稳定 | 委派 `pipeline::parse` |
| `image_understand` | 工具入口 | 稳定 | 委派 `api_image::extract` |
| `invoke` | 工具入口（按名分派） | 稳定 | 覆盖未知工具名 |
| `ToolName::from_name` / `as_str` | 值类型方法 | 稳定 | 名称封闭 |
| `TOOL_CONTRACT_VERSION` | 公共常量 | 稳定 | `1` |
| `DEFAULT_MAX_OBSERVATION_CHARS` / `DEFAULT_MAX_OBSERVATION_BLOCKS` | 公共常量 | 稳定 | `20_000` / `200` |

**版本与变更策略**：新增**可选**字段或参数 → 保持 `TOOL_CONTRACT_VERSION` 并登记默认值；删除字段、改字段语义、新增第 4 个工具名、变更截断默认值 → 提升主版本并回写 `spec.md`（`TL-E-12`）。本方案不设 `#[non_exhaustive]`：`ToolName`/`ToolErrorSource` 穷尽 `match` 是有意为之，新增变体即编译期破坏，作为契约护栏。

### 2.2.2 接口清单

#### （1）`source_ingest`

```rust
/// 来源接入与登记：校验 `{url, html|bytes}` 并返回登记结果。
///
/// - 副作用：无（不监听、不落库、不写盘、不联网、不生成 ID）。
/// - 幂等：是（同参数同结果；不去重、不缓存）。
/// - 失败部分输出：无（`Err` 不携带任何登记字段）。
/// - 全局状态：不持有。
pub fn source_ingest(args: SourceIngestArgs<'_>, limits: ObservationLimits) -> ToolOutcome;
```

- **入参**：`SourceIngestArgs { url: &'a str, payload: SourcePayload<'a>, content_type: Option<&'a str>, format_hint: Option<&'a str> }`；`SourcePayload::{ Html(&'a [u8]), Bytes(&'a [u8]) }`。
- **出参**：`ToolOutcome::Ok(ToolResult)`，其中 `blocks/text/metadata/confidence` 均为 `None`，`source_registration: Some(..)`；失败 `Err(ToolError)`。
- **前置条件**：见 §2.1.3-b 的 I-1…I-6。
- **后置条件**：不产生任何持久化或全局状态变化；`ToolStats.delegate_calls = 0`。
- **异常映射**：I-1…I-6 → `code = parse.invalid_option`、`source = Tool`、`field = <字段名>`、`limit = <上限值：仅超限时>`。

#### （2）`source_parse`

```rust
/// 解析委派：把字节与选项原样交给 `sc_parser::pipeline::parse`，并映射为工具结果。
///
/// - 副作用：无（纯 CPU；不写盘、不联网、无全局状态）。
/// - 幂等：是（上游确定性 → 结果确定性）。
/// - 失败部分输出：无（`Err` 不携带 blocks/text/metadata）。
/// - 全局状态：不持有。
pub fn source_parse(args: SourceParseArgs<'_>, limits: ObservationLimits) -> ToolOutcome;
```

- **入参**：`SourceParseArgs { bytes: &'a [u8], url: Option<&'a str>, content_type: Option<&'a str>, options: Option<&'a ParseOptions> }`（`ParseOptions` 来自 `sc_parser::api`）。
- **出参**：六字段映射的 `ToolResult`（`source_registration: None`）。
- **前置条件**：S-1/S-2 通过；`options` 为 `None` 时等价于 `ParseOptions::default()`。
- **后置条件**：`ToolStats.delegate_calls = 1`；`ToolResult.source_truncated = Some(stats.truncated)`。
- **异常映射**：上游 `FailureCode` 9 变体 → `code = code.as_str()`、`source = Parse`、`detail` 再压 32 字符；工具层 S-1/S-2 → `parse.invalid_option` + `source = Tool` + `field`。

#### （3）`image_understand`

```rust
/// 图片理解委派：把单图字节、元信息、选项与可选端口原样交给 `api_image::extract`。
///
/// - 副作用：无（不写 EXIF、不落库、不下载、不调模型）。
/// - 幂等：是（端口由调用方保证确定性）。
/// - 失败部分输出：无（`Err` 不携带 blocks/text）。
/// - 全局状态：不持有；注入句柄只读使用。
pub fn image_understand(args: ImageUnderstandArgs<'_>, limits: ObservationLimits) -> ToolOutcome;
```

- **入参**：`ImageUnderstandArgs { image_bytes: &'a [u8], meta: ImageMeta<'a>, options: Option<&'a ImageOptions>, vision_port: Option<&'a dyn VisionPort> }`（`ImageMeta`/`ImageOptions`/`VisionPort` 来自 `sc_parser::api_image`）。
- **出参**：六字段映射的 `ToolResult`；端口未注入时 `Err(image.vision_unavailable)`。
- **前置条件**：G-1…G-6 通过；`options = None` → `ImageOptions::default()`。
- **后置条件**：`ToolStats.delegate_calls = 1`；`ToolStats.vision_used/preprocess_done` 为上游只读投影（失败时也可有值）。
- **异常映射**：上游 `ImageFailureCode` 15 变体 → `source = Image`；G-1…G-6 → `image.invalid_option` + `source = Tool` + `field`。

#### （4）`invoke`（按名分派）

```rust
/// 按工具名分派三个入口；未知名称返回参数错误（`field="tool"`）。
///
/// - 副作用：与被分派入口相同。
/// - 幂等：是。
/// - 失败部分输出：无。
/// - 全局状态：不持有。
pub fn invoke(args: ToolArgs<'_>, limits: ObservationLimits) -> ToolOutcome;
```

```rust
/// 工具参数（三选一，类型层互斥）。
pub enum ToolArgs<'a> {
    SourceIngest(SourceIngestArgs<'a>),
    SourceParse(SourceParseArgs<'a>),
    ImageUnderstand(ImageUnderstandArgs<'a>),
}

impl ToolName {
    /// 从稳定名称解析；未登记名称返回参数错误（`field="tool"`）。
    pub fn from_name(name: &str) -> Result<Self, ToolError>;
    /// 稳定名称（`source_ingest`/`source_parse`/`image_understand`）。
    pub fn as_str(self) -> &'static str;
}
```

> `invoke` 只做「名称 → `ToolArgs` 变体」的一致性检查：若 `ToolName` 与 `ToolArgs` 变体不匹配（分派层不变量），返回 `parse.invalid_option` + `source=Tool` + `field="tool"`。正常路径下该分支不可达，但不得用 `unreachable!()`（`TL-E-05`）。

**调用示例**（典型场景，来自调用方视角）：

```rust
let outcome = sc_tools::source_parse(
    sc_tools::SourceParseArgs {
        bytes: &html_bytes,
        url: Some("https://example.test/a"),
        content_type: Some("text/html; charset=utf-8"),
        options: None,
    },
    sc_tools::ObservationLimits::default(),
);
```

```rust
let outcome = sc_tools::image_understand(
    sc_tools::ImageUnderstandArgs {
        image_bytes: &png_bytes,
        meta: sc_parser::api_image::ImageMeta { file_name: Some("shot.bin"), ..Default::default() },
        options: None,
        vision_port: Some(port.as_ref()),   // 由 Agent/宿主提供实现
    },
    sc_tools::ObservationLimits::default(),
);
```

## 2.3 数据模型

### 2.3.1 设计目标

1. 结果与错误**在类型层互斥**，调用方无需检查布尔标记即可分支（`TL-E-17`）。
2. 字段集合**封闭**：不含原始字节、base64、token、端口、模型名、堆栈、完整 URL、正文全文（`spec.md` §6.5-10）。
3. 与 `spec.md` §2 术语一致：登记结果、观察截断、注入句柄。
4. 所有计数字段**可复算**：`input_bytes`/`blocks_out`/`chars_out` 均可由结果自身推出；无时间字段（`TL-E-03`）。
5. 与存量数据无兼容负担：本 crate 不持久化任何数据，模型只在内存中存活于单次调用。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0

class ToolOutcome <<enum>> {
  Ok(ToolResult)
  Err(ToolError)
}

class ToolResult {
  tool: ToolName
  blocks: Option<Vec<Block>>
  text: Option<String>
  metadata: Option<Metadata>
  confidence: Option<u8>
  warnings: Vec<ToolWarning>
  stats: ToolStats
  truncated: bool
  source_registration: Option<SourceRegistration>
}

class ToolError {
  code: &'static str
  source: ToolErrorSource
  detail: Option<String>
  field: Option<String>
  limit: Option<u64>
}

class ToolWarning {
  code: &'static str
  detail: Option<String>
}

class ToolStats {
  input_bytes: usize
  delegate_calls: u8
  blocks_out: usize
  chars_out: usize
  truncated: bool
  text_truncated: bool
  blocks_truncated: bool
  source_truncated: Option<bool>
  format: Option<&'static str>
  page_count: Option<usize>
  needs_ocr: Option<bool>
  frame_count: Option<u32>
  animated: Option<bool>
  vision_used: Option<bool>
  preprocess_done: Option<bool>
}

class SourceRegistration {
  url_chars: usize
  payload_bytes: usize
  content_type_len: Option<usize>
  format_hint_len: Option<usize>
  parseable: Option<bool>
  warning_count: usize
  result_code: &'static str
}

class SourceIngestArgs {
  url: &'a str
  payload: SourcePayload<'a>
  content_type: Option<&'a str>
  format_hint: Option<&'a str>
}

class SourceParseArgs {
  bytes: &'a [u8]
  url: Option<&'a str>
  content_type: Option<&'a str>
  options: Option<&'a ParseOptions>
}

class ImageUnderstandArgs {
  image_bytes: &'a [u8]
  meta: ImageMeta<'a>
  options: Option<&'a ImageOptions>
  vision_port: Option<&'a dyn VisionPort>
}

class ObservationLimits {
  max_chars: usize
  max_blocks: usize
}

ToolOutcome --> ToolResult : Ok 1
ToolOutcome --> ToolError : Err 1
ToolResult *-- "1" ToolStats
ToolResult *-- "0..*" ToolWarning
ToolResult *-- "0..1" SourceRegistration
@enduml
```

| 结构 | 字段 | 取值/来源 | 约束 |
| --- | --- | --- | --- |
| `ToolName` | `SourceIngest`/`SourceParse`/`ImageUnderstand` | 封闭三元素 | `as_str()` 为稳定名 |
| `ObservationLimits` | `max_chars`/`max_blocks` | 默认 20,000 / 200 | 1..=10,000,000 / 1..=10,000 |
| `ToolResult.blocks` | `Option<Vec<api::Block>>` | `ParseDocument.blocks` / `ImageDocument.blocks` 截断后 | 七类子集；`source_ingest` 为 `None` |
| `ToolResult.text` | `Option<String>` | 上游 `text` 截断后 | 未截断时与上游逐字节相等 |
| `ToolResult.metadata` | `Option<api::Metadata>` | 原样搬运 | `title` 成功时非空 |
| `ToolResult.confidence` | `Option<u8>` | 原样搬运 | 0..=100 |
| `ToolResult.warnings` | `Vec<ToolWarning>` | `code.as_str()` + `detail` 压 32 | 上限继承上游（≤200） |
| `ToolResult.stats` | `ToolStats` | 见下 | 必填 |
| `ToolResult.truncated` | `bool` | `text_truncated \|\| blocks_truncated` | 必填 |
| `ToolResult.source_registration` | `Option<SourceRegistration>` | 仅 `source_ingest` | `source_parse`/`image_understand` 为 `None` |
| `ToolError.code` | `&'static str` | 上游 `as_str()` 或借用 `invalid_option` | ∈ `parse.* ∪ image.*`，无 `tool.*`、无 `ingest.*` |
| `ToolError.source` | `ToolErrorSource::{Parse, Image, Tool}` | 由失败位置决定 | 必填 |
| `ToolError.detail` | `Option<String>` | 上游 detail 再压 32 + `…` | ≤33 码位（含省略号） |
| `ToolError.field` | `Option<String>` | 参数错误字段名 | ≤32 字符 |
| `ToolError.limit` | `Option<u64>` | 超限值 | 仅超限时 `Some` |
| `ToolStats.delegate_calls` | `u8` | 0（校验失败）/1（其余） | `TL-A-09` 断言 `=1` |
| `ToolStats.source_truncated` | `Option<bool>` | 上游 `Stats.truncated`/`ImageStats.truncated` 只读投影 | 与工具层 `truncated` 分列 |
| `ToolStats.format` | `Option<&'static str>` | `OutputFormat` 5 变体 → 小写字面量 | 工具层做标签投影，不新增枚举 |
| `SourceRegistration.parseable` | `Option<bool>` | 恒 `None` | 见 T14-D-04 / D-2 |
| `SourceRegistration.result_code` | `&'static str` | 成功登记为 `"registered"`（非失败码，仅观测字段） | 失败路径不构造该结构 |

**生命周期**：全部值在单次调用内构造与释放，无 `Arc`/`Rc`/全局单例；借用生命周期 `'a` 不逃出函数作用域（结果只含 `'static` 码串与拥有型字符串）。
## 2.4 与上游的接口表（码透传与 `source` 标注）

| 上游 | 入口 | 码集合（封闭） | 工具层处理 | 结果 `source` | 禁止动作 |
| --- | --- | --- | --- | --- | --- |
| T-09/T-10 `sc-parser` | `pipeline::parse` | `parse.*` × 9：`empty_input`/`not_html`/`invalid_encoding`/`too_large`/`too_deep`/`title_missing`/`no_content`/`extraction_below_threshold`/`invalid_option` | `code.as_str()` **逐字透传**；`detail` 再压 32；不包装、不替换、不吞掉 | `Parse` | 不重定义枚举、不改写码串、不返回部分正文 |
| T-13 `sc-parser` | `api_image::extract` | `image.*` × 15：`empty_input`/`unsupported_format`/`decode_failed`/`too_large_bytes`/`too_large_pixels`/`too_many_frames`/`payload_too_large`/`text_too_long`/`title_missing`/`vision_unavailable`/`vision_rejected`/`vision_timeout`/`vision_failed`/`vision_empty`/`invalid_option` | 同上 | `Image` | 不重定义、不自行构造 `vision_*` |
| T-11 `sc-ingest` | （不调用） | `ingest.*` × 20 | **完全不引用**：字符串常量、`use`、依赖、注释中均不出现 `ingest.` | — | 不启动监听、不校验 token、不调 `take_payload` |
| 工具层自有参数校验 | `validate.rs` | 借用 `parse.invalid_option`（`source_ingest`/`source_parse`）或 `image.invalid_option`（`image_understand`） | 附 `field` + 可选 `limit` | `Tool` | 不新增 `tool.*` |

**不复制上游状态**：
1. 不持有 `ParseObserver`、不持有 `IngestServer`、不持有 `VisionPort` 实例（只借用 `&dyn VisionPort`）。
2. 不缓存 `ParseDocument`/`ImageDocument`；不跨调用记忆任何内容。
3. 不重写解析/图片/接收：`decode`/`resize`/`exif`/`scale`/`sniff`/`format::dispatch`/`token`/`content_hash` 在 `sc-tools/src` 命中 0。

**码集合的封闭性论证**：工具层能产生的失败码 = 上游两集合 ∪ {`parse.invalid_option`, `image.invalid_option`}，后者已属于上游集合，故 `code ⊆ parse.* ∪ image.*` 恒成立，`unknown_code = 0`（`TL-A-07`）。

## 2.5 门禁改动

### 2.5.1 `scripts/check_repo_hygiene.py`（单点修订，`TL-Q-10` 裁决 A）

| 项 | 现状 | 改动 | 结果 |
| --- | --- | --- | --- |
| 第 17 行集合表达式 | `set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core", "sc-ingest"}` → 7 项 | 差集字面量追加 `"sc-tools"` → 6 项 | `checked=6` |
| `ENTRY_MAX_LINES` | 15 | **不变** | 其余 6 个骨架 crate 仍受 15 行约束 |
| `BUSINESS_KEYWORDS` | 7 个关键字 | **不变** | `sc-tools` 退出作用域后不再受限 |
| `check_skeleton_size` 函数体 | 遍历 + 判定 + 违规收集 | **不改**（含 docstring） | 断言本体保留，避免「废除 T-06 骨架约束」 |
| `check_crate_header` | 要求「职责」「本 crate 不做」 | **不改** | `lib.rs` 改写后保留原 3 行 `//!` |

**验收判据**：`python3 -B scripts/check_repo_hygiene.py` → `passed=8`、`failed=0`、`entries=9`、`checked=6`、`violations=0`；`grep -n "SKELETON_PHASE_CRATES" -A 1` 的集合中不含 `sc-tools`；`scripts/tests/test_repo_hygiene.py` 全部用例仍绿（该用例通过 `add`/`discard` 动态改集合，不依赖具体成员）。

### 2.5.2 `scripts/scverify/contracts.py`（T-14 白名单条目 = 0）

| 项 | 结论 | 前提 |
| --- | --- | --- |
| `EXTERNAL_DEPENDENCY_WHITELIST` | **不新增任何 `owner_task="T-14"` 条目** | `cargo metadata` 的外部包集合不变（`sc-tools` 零外部依赖） |
| `EXPECTED_MEMBER_NAMES` / `EXPECTED_MEMBER_COUNT` | 不变（9） | 不新增 crate |
| `EXPECTED_ALLOWED_EDGE_COUNT` | 不变（21） | `sc-tools` 的 5 条边不增不减 |
| `FROZEN_CONTRACT_SHA256` | 不变（`1a813c76…5dcdc9`） | **前提**：不修改 `docs/specs/workspace_skeleton/spec.md` §5.2.1-3 的允许依赖边表格块（`verify_deps.py:66-72` 只哈希该块） |

**若未来引入外部依赖**（本方案明确不做）：须先获裁决（`TL-Q-07` 已否 `serde`），再逐条登记 `owner_task="T-14"`，并保证 `unlisted=0 stale=0`；白名单是 Python 常量、不参与 `CONTRACT_SHA256`。

### 2.5.3 `Cargo.toml` / `Cargo.lock` / 检索口径

| 项 | 是否变化 | 说明 |
| --- | --- | --- |
| `crates/sc-tools/Cargo.toml` | **不变** | 5 条内部边、`sc-parser` 的 `fixture-gen` feature 均保留；本方案只使用 `sc-parser`，其余四边作为允许边保留声明（`check_edge_set` 比对的是声明边集合，删边会让 `missing>0`） |
| `Cargo.lock` | **不变** | 无新增包 → `cargo metadata` 不产生锁文件变更 |
| 根 `Cargo.toml` lints | **不变** | 无需新增 lint；`unwrap_used = "deny"` 已覆盖错误路径 |
| 零写盘检索 | 命令需排除 `src/bin/gen_docs.rs` | `grep -rn "std::fs\|File::\|OpenOptions\|create_dir\|tempfile" crates/sc-tools/src --exclude=gen_docs.rs` → 0；`gen_docs.rs` 属 T-10 遗留的离线夹具生成器（`TL-Q-11` 裁决 A） |
| 零外访检索 | `crates/sc-tools/src` 全域 | `grep -rn "std::net\|reqwest\|ureq\|TcpStream\|lookup_host\|ToSocketAddrs"` → 0 |
| 时钟检索 | `crates/sc-tools/src`（排除 `#[cfg(test)]` 段） | `grep -rn "Instant::now\|SystemTime::now"` → 0 |

## 2.6 测试设计

### 2.6.1 测试文件与预算（`tests` 合计 **498 ≤ 500**；用例 **33 ≥ 24**）

| # | 文件 | 职责 | 预算（行） | 用例数 |
| --- | --- | --- | --- | --- |
| T-1 | `tests/support/mod.rs` | fixture 定位（`CARGO_MANIFEST_DIR` + `../..`）、最小样本常量（1×1 PNG、BMP 魔数、超限占位）、`MockVisionPort`、`Debug` 等价摘要辅助、`count_` 计数辅助 | 95 | — |
| T-2 | `tests/tl_contract.rs` | 通用契约：工具名封闭、`limits` 越界、未知字段（枚举形态）、确定性 100 次、并发 8 线程、脱敏 32、截断 UTF-8、无 `ingest.`、`delegate_calls` | 125 | 12 |
| T-3 | `tests/tl_ingest.rs` | `source_ingest` 6 类非法 + 上限 ±1 + 登记结果字段封闭 + 不去重 + 一次观测 | 85 | 7 |
| T-4 | `tests/tl_parse.rs` | `source_parse` 4 格式单入口 + 9 码透传 + 选项透传等价 + 映射字段 + 截断 | 85 | 6 |
| T-5 | `tests/tl_image.rs` | `image_understand` 5 类非法形态 + `None → vision_unavailable` + 8 码抽样透传 + `MockVisionPort` 成功映射 | 80 | 6 |
| T-6 | `tests/tl_perf.rs` | 工具自身开销 p95（`#[ignore]`，`--release` 手工） | 28 | 2 |
| **合计** | | | **498** | **33** |

**前缀与隔离**（`TL-E-44`）：全部用例名 `tl_<能力>_<场景>`，过滤命令 `cargo test -p sc-tools tl_`；不改 `test_`/`sc4_`/`si_`/`im_` 任一用例，不改任何 fixture。

**无网络 / 无写盘**：测试只用文件读取（`std::fs::read` 读 fixture 属**读**，不在 `TL-E-08` 的「创建/写入/删除」范围内）；无 `TcpStream`、无 HTTP 客户端、无 `tempfile`；不写任何路径。

**`MockVisionPort`**：仅在 `tests/support/mod.rs` 内 `impl VisionPort for`（`src` 内命中 0，满足 `TL-E-39`），返回固定 `VisionText{ text, title }`，并通过 `Cell<u32>`/`AtomicU32` 计数证明 `vision_calls=1`；另提供「返回 `VisionError{ kind: Unavailable, .. }`」的变体用于映射断言。注意 `VisionPort: Send + Sync`，计数器用 `AtomicUsize`。

**确定性证据**（`TL-E-04/20`）：`format!("{:?}", outcome)` 的字符串在 100 次调用后逐字节相等，打印 `runs=100 identical=true digest_len=<n>`。**不引 `sha2`、不自写 sha256**（见 T14-D-07 与偏差 D-5）——`sc-parser/tests/support/sha256.rs` 属 T-09 的 integration target，跨 crate 无法复用。

### 2.6.2 10 份网页/图片 fixture 的复用方式

`fixtures/web/` 共 10 页 + `edge/` + `expected/`；`fixtures/docs/rt03/` 4 份 + `expected/`。**T-14 不重复断言金标**（金标比对属 T-09 的 RT-01 与 T-10 的 RT-03，`TL-E-48` 明确不得声称其通过）；T-14 只断言「经工具层与直调上游**逐字节等价**」（`TL-E-36` `transform_loss=0`），因此只需代表样本。

| 用途 | fixture | 断言要点 |
| --- | --- | --- |
| HTML 正例（单入口 4/4 之一） | `fixtures/web/tech_blog.html` | `parse` 直调结果 `Debug` 与工具结果六字段一致；`format=Some("html")` |
| 长文本 → 触发 `text` 截断 | `fixtures/web/wechat_long.html` | `max_chars=1000` 时 `text_truncated=true`、`chars_out=1000`、`truncated=true` |
| 空白 → `parse.empty_input` | `fixtures/web/edge/whitespace.txt`、`edge/empty.bin` | 码透传、`source=Parse`、`partial_on_fail=0` |
| 登录墙 → `parse.no_content` | `fixtures/web/edge/login_wall.html` | 码透传；无正文 |
| PDF 正例 | `fixtures/docs/rt03/paper_two_column.pdf` | `format=Some("pdf")`、`page_count=Some(n)` |
| PDF 超页数 → `parse.too_large` | `fixtures/docs/edge/pages_501.pdf` | 码透传 |
| DOCX 正例 | `fixtures/docs/rt03/course_notes.docx` | `format=Some("docx")` |
| Markdown 正例 | `fixtures/docs/rt03/notes.md` | `format=Some("markdown")` |

其余 6 份（`news_portal`/`media_column`/`wiki_entry`/`docs_site`/`forum_qna`/`gov_notice`/`product_page` 等）**不纳入 T-14**：其金标由 T-09/T-10 自证，T-14 复用会重复劳动且不增加工具层证据；不删除、不修改。

**图片**：`fixtures/images/` 仅 `README.md`（`TL-G-02`），**无输入与金标**。因此：
1. 参数形态与错误透传：用**内存合成**最小字节（1×1 PNG 常量、`b"BM…"`、`b"RIFF…WEBP"`、截断字节），不写入夹具目录。
2. 字节上限：用 `ImageOptions{ max_input_bytes: 16, ..Default::default() }` 让 17 字节命中 `image.too_large_bytes`，**避免分配 20 MiB 缓冲**（同时证明工具层不夹取 options）。
3. 报告中显式记「图片端到端金标未验证（`TL-G-02`）」，不得声称 `TL-A-06` 的金标部分通过。

### 2.6.3 `TL-A-01…12` 逐项映射

| 验收项 | 覆盖用例（前缀） | 断言要点 |
| --- | --- | --- |
| `TL-A-01` | 静态（`grep -cE '^\| TL-E-' spec.md`） | 48 条、类型分布 34/6/4/1/3；**本轮已成立，不重复** |
| `TL-A-02` | 静态（上游 sha256、`cmp`、`git status`） | 本方案只新增 `design.md`，上游零改动 |
| `TL-A-03` | `tl_contract_` | 工具名计数 3；未知工具名 1 例；`limits` 越界 2 例；`TOOL_CONTRACT_VERSION == 1`；规则表可读（`rules.rs` 单点） |
| `TL-A-04` | `tl_ingest_` | 6 类非法命中 `parse.invalid_option`+`field`；5,242,880 恰好通过 / +1 拒绝；登记结果无 ID/hash；`delegate_calls=0`；两次登记计数 2 |
| `TL-A-05` | `tl_parse_` | 4 格式各 1 例同入口（委派计数 4/4）；9 码透传 9/9；`options=None` 与显式 `default()` 结果 `Debug` 相等（`option_variance=0`）；字段集合完整 |
| `TL-A-06` | `tl_image_` | 5 类非法形态；`port=None → image.vision_unavailable` 且 `preprocess_done=true`；8 码抽样；`impl VisionPort for` 仅 tests |
| `TL-A-07` | `tl_contract_`/`tl_parse_`/`tl_image_` | `Err` 无正文；`mixed_state=0`；`partial_on_fail=0`；`ingest.` 命中 0；`unknown_code=0` |
| `TL-A-08` | `tl_contract_`/`tl_ingest_`/`tl_parse_` | `detail` ≤33 码位；token/base64/正文全文命中 0；截断后结果结构完整（`Debug` 可完整渲染） |
| `TL-A-09` | `tl_contract_`/`tl_perf_` | 100 次一致；并发 8 线程 `panic_count=0`；`delegate_calls=1`；无 `OnceLock`/`static mut` |
| `TL-A-10` | 静态命令 | `cargo tree -p sc-tools` 内部 5 条；`verify_deps` `unlisted=0 stale=0`；`hygiene` `checked=6 entries=9 violations=0`；网络/写盘检索 0 |
| `TL-A-11` | 静态（`--list` + `wc -l`） | `tl_` 用例 33；`src ≤ 600`（592）、`tests ≤ 500`（498）；fixture 目录无新增 |
| `TL-A-12` | 静态命令 | `cargo fmt --all -- --check` 退出 0；`clippy -p sc-tools --all-targets -- -D warnings` 退出 0；`sc4_`/`si_`/`im_` 计数不减；公共项 `///` 覆盖率 100% |

## 2.7 风险与回滚

### 2.7.1 风险登记（8 项）

| 编号 | 风险 | 触发条件 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **`parse.*` 码集合被语义借用** | 参数错误返回 `parse.invalid_option`（`source=tool`） | 调用方可能误判为「解析选项非法」 | `source=Tool` + `field` 双字段消歧；`ToolError` 文档写明借用关系；列 D-1 等待确认 |
| R-2 | **`VisionPort` 注入缺失** | 调用方传 `None` | `image.vision_unavailable`，调用方可能以为是工具层故障 | 码来自上游（`IM-E-36`），`ToolStats.preprocess_done=true` 表明预处理已完成、可复用；文档写明「端口由 Agent/宿主注入」 |
| R-3 | **截断破坏 UTF-8** | `text` 含多字节字符/emoji/组合符 | 若用字节切片会 panic 或产生非法串 | 强制 `char_indices().nth(n)` 定位边界；`src` 检索禁止 `&text[..` / `as_bytes()[..`；`tl_contract_` 含中文/emoji/组合符 3 组用例 |
| R-4 | **门禁例外过宽** | 修改 `SKELETON_PHASE_CRATES` | 若删掉断言本体，其余 6 个骨架 crate 失去保护 | 只改差集字面量（一行），函数体/docstring 不动；`scripts/tests/test_repo_hygiene.py` 的 `test_skeleton_phase_crate_can_exit_scope` 仍可复现「退出作用域」语义 |
| R-5 | **`gen_docs` 写盘被误判为零写盘违规** | 检索未排除 `src/bin/gen_docs.rs` | 门禁/评审误报 | 验收命令固定带 `--exclude=gen_docs.rs` 并在报告注明；文件本身不改（`TL-Q-11`） |
| R-6 | **`parseable` 无法真实判定** | `source_ingest` 登记 | 字段恒 `None`，调用方可能期望布尔 | `Option<bool>` 语义即「未判定」；文档与 D-2 明示；不嗅探（`TL-E-27`）优先于「字段有值」 |
| R-7 | **确定性证据不含 sha256** | `TL-A-09` 逐字节相同 | 报告数字与 spec 字面「sha256」不一致 | 以 `Debug` 逐字节等价 + `runs=100` 取证，作为偏差 D-5 如实登记，不写「sha256 单一」 |
| R-8 | **图片无金标** | `fixtures/images/` 仅 `README.md` | `TL-A-06` 的端到端部分无法取证 | 只验证参数形态与错误透传；报告记「未验证」；不合成假金标 |

### 2.7.2 回滚

| 层 | 回滚动作 |
| --- | --- |
| 代码 | 删除 `crates/sc-tools/src/{contract,rules,validate,map,ingest_reg,delegate}.rs` 与 `crates/sc-tools/tests/`；`git restore crates/sc-tools/src/lib.rs`（回到 3 行骨架） |
| 门禁 | `git restore scripts/check_repo_hygiene.py`（`checked` 回 7） |
| 依赖 | 无需回滚：`Cargo.toml`/`Cargo.lock`/`contracts.py` 均未改 |
| 夹具 | 无需回滚：未写入任何 fixture（含 `fixtures/images/`） |
| 文档 | 删除本 `design.md`；`docs/todo.md` 回「未开始 0%」 |

**回滚后一致性检查**：`check_repo_hygiene` → `checked=7`、`passed=8`；`verify_deps` → `CONTRACT_SHA256` 不变；`cargo test -p sc-tools` 无 `tl_` 用例。

## 2.8 需用户确认的设计选择

以下 6 项**不重新打开 `TL-Q` 裁决**，只在裁决留白处给出可实现的默认选择；未确认前按表中「默认」执行。不涉及任务规划。

| 编号 | 选择 | 默认（本方案采用） | 备选 | 影响面 |
| --- | --- | --- | --- | --- |
| D-1 | 参数错误借用的码 | 按目标域就近借用：`source_ingest`/`source_parse` → `parse.invalid_option`；`image_understand` → `image.invalid_option` | 全部统一借 `parse.invalid_option` | `TL-A-03/04/06/07` 的码断言；调用方错误处理分支 |
| D-2 | `SourceRegistration.parseable` 取值 | 恒 `None`（未判定） | 由 `content_type`/`format_hint` 的字符串匹配给 `Some(true/false)` | `TL-E-28`「是否可解析」字段是否「有值」；若需真值须允许工具层做字符串匹配（不含魔数/扩展名分支） |
| D-3 | `source_ingest` 是否接受 `bytes` 载荷 | 接受（`SourcePayload::{Html, Bytes}`），两者同 5,242,880 B 上限 | 只接受 `html`（严格按 `TL-E-26` 正文措辞） | `spec.md` §6.2-3 与 `TL-E-26` 的措辞窄化；`TL-A-04` 的输入矩阵 |
| D-4 | 告警统一形状 | `ToolWarning{code: &'static str, detail: Option<String>}`（码来自上游 `as_str()`） | 保留两套上游告警类型（工具结果字段为泛型/枚举） | `spec.md` §6.5-6「单一 `warnings`」；类型安全性 |
| D-5 | 确定性证据 | `Debug` 逐字节等价 + `runs=100`（不引 `sha2`、不自写 sha256） | 自写 1 个最小 SHA-256（约 80–110 行，挤占 `tests ≤ 500` 预算） | `TL-A-09` 报告口径；测试预算 |
| D-6 | `ToolStats` 是否增两个截断细分字段 | 增 `text_truncated`/`blocks_truncated`（可选、有默认） | 只保留单一 `truncated` | `TL-E-12` 兼容规则；调用方能否区分「文本被砍」与「块被砍」 |

**已知偏差（须在实现期报告中如实登记，不在此处修饰）**：

1. `TL-E-01` 的 p95 预算在本机（aarch64 macOS，非 4 核/8 GB 参考机）不可直接判「达标」，只能以隔离口径打印实测值。
2. `TL-A-06` 的图片金标部分**未验证**（`TL-G-02`）。
3. `TL-E-36` 的 `transform_loss=0` 以「与直调上游的 `Debug` 等价」证明，非与 `expected/*.json` 逐字段比对（不引 `serde`）。
4. `TL-G-06`：`format_hint` 在 `ParseOptions` 而非 `ParseRequest`，工具层按实测透传，不改上游规格。
5. T-14 无专属 RT 编号（`TL-G-07`），仅以 `tl_` 用例与 `TL-A-*` 自证，不声称 RT-01/RT-03 通过。