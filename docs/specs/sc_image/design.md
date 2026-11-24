# 实现方案 · sc-parser 图片预处理 + 多模态取文（T-13）

> **输入**：`docs/specs/sc_image/spec.md` v0.2（1267 行；`IM-E` 49 / `IM-A` 16 / `IM-Q` 15 / `IM-G` 12 / `IM-U` 15 / 冲突 C-1…C-14）。
> **版本**：v0.2（由 v0.1 回填，2026-11-24）。
> **状态**：IM-U-01…15 全部采信推荐 A；与 spec v0.2 对齐。
> **上游基线**：`workspace_skeleton/spec.md`（§4.5、§5.1.1、§5.2.1、§5.5.1）、`sc_parser/spec.md`（`SC3-E-56…71`、§6.3–§6.5）、`sc_parser/report.md`、`sc_parser_docs/spec.md`（`SC4-E-16`）、`sc_ingest/spec.md` §7.1/§7.3、`sc_extension/spec.md`（`EX-Q-05`）。
> **本文性质**：只写「怎么建」。不含实现代码、不生成 `tasks.md`、不运行构建/测试、不声称任何用例通过。
> **写入范围**：仅本文件（`docs/specs/sc_image/design.md`）；未修改 spec、`workspace_skeleton/**`、`sc_parser/**`（规格）、`sc_ingest/**`、`sc_extension/**`、`crates/**`、`scripts/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`。

## 0. 口径声明（先读）

### 0.1 `IM-Q` 与 `IM-U` 均已定稿（v0.2）

`IM-Q-01`=A 联网拉 `image` 并登记 · `IM-Q-02`=A PNG/JPEG/WebP/GIF 首帧 · `IM-Q-03`=A 24 MP · `IM-Q-04`=A JPEG q85 + 可选 PNG · `IM-Q-05`=A 默认白底 + 可选 alpha · `IM-Q-06`=A 面积平均 + half-up · `IM-Q-07`=A 缺 `confidence` 时 100 + 告警 · `IM-Q-08`=A 独立 `image.*` + `ImageOutcome` · `IM-Q-09`=A 仅库层字节 · `IM-Q-10`=A 不做截图/剪贴板 · `IM-Q-11`=A 不做本地 OCR · `IM-Q-12`=A 不做 PDF 栅格化 · `IM-Q-13`=A 只取首帧 · `IM-Q-14`=A 超 8 MiB 失败 · `IM-Q-15`=A 不支持 HEIC/AVIF。

> **已裁决**：`IM-Q-01…15` 全部 A，定稿见 `spec.md` §2.3；`IM-U-01…15` 全部 A，定稿见本文 §2.10。全文 `IM-Q-*`/`IM-U-*` 引用均为已定稿口径（不再有未定稿表述）。
> **仍属事实约束**：`image` 尚未实际拉取（`IM-G-01`）；依赖未拉取前 `cargo check --offline` 必然失败，这是**编译期阻断**（§2.5.3 A），不是运行期降级，也不是「依赖可缺省」。

### 0.2 只读事实基线（本轮核查，非推断）

| # | 事实 | 证据（只读命令/文件） |
| --- | --- | --- |
| F-1 | `sc-parser` 现有源码 20 个 `.rs`、4385 行；`internal/documents/` 已有 `docx/`(7 文件)、`markdown/`(3)、`pdf/`(10) 三个文档分支 | `wc -l crates/sc-parser/src/*.rs crates/sc-parser/src/internal/*.rs`；`ls crates/sc-parser/src/internal/documents/` |
| F-2 | 现有第三方依赖：`scraper =0.29.0`、`pulldown-cmark =0.13.0`、`quick-xml =0.37.5`、`flate2 =1.1.1`；**无任何图片库** | `crates/sc-parser/Cargo.toml` |
| F-3 | 格式嗅探只有 `Empty/Html/Pdf/Docx/Markdown/Unknown` 六态，**无图片态**；图片字节当前落到 `FormatDecision::Unknown` → `parse.no_content`（detail `unsupported_format`） | `internal/format.rs:34`、`internal/documents/mod.rs:28` |
| F-4 | 公开失败码 `FailureCode` 为 9 变体（8 解析码 + `InvalidOption`），`as_str()` 前缀 `parse.`；`WarningCode` 为 26 变体，无图片告警 | `api.rs:398`、`api.rs:421`、`api.rs:345` |
| F-5 | `Stats` 已含 15 个字段（10 项基线 + `strips`/`format`/`page_count`/`scan`/`docx_uncompressed_bytes`）；`OutputFormat` 为 4 变体（`Html/Pdf/Docx/Markdown`），**无 `Image`** | `api.rs:273`、`api_documents.rs:15` |
| F-6 | `ParseOptions` 为**公开结构体、无 `#[non_exhaustive]`**，含 20 个 `pub` 字段，`max_input_bytes` 默认 8,388,608 | `api.rs:20`、`api.rs:68` |
| F-7 | crate 级 `#![deny(missing_docs)]`、`#![forbid(unsafe_code)]`；workspace clippy `unwrap_used = "deny"` | `lib.rs:1`、`Cargo.toml` `[workspace.lints.clippy]` |
| F-8 | 测试支撑已有 `Counting` 全局分配器与 `reset_peak()/peak_bytes()`（可直接做峰值内存口径）、`fixture::read()`（以仓库根定位 `fixtures/`）、`sha256`、`json` | `tests/support/mod.rs:31/40/45`、`tests/support/fixture.rs:9` |
| F-9 | `fixtures/` 现有 `web/`、`docs/` 两个夹具域；`fixtures/images/` 尚不存在 | `ls fixtures/` |
| F-10 | `contracts.py` 的 L6 允许后缀 = `.html/.json/.md/.bin/.txt/.pdf/.docx/.doc`，`owner_task="T-09"`；`FROZEN_CONTRACT_SHA256 = 1a813c76…` | `scripts/scverify/contracts.py:786/737` |
| F-11 | `contract_sha256()` **只哈希 `workspace_skeleton/spec.md` 的 §5.2.1-3 允许依赖边表格块**；外部依赖白名单是 `contracts.py` 内的 Python 常量，**不进入该哈希** | `scripts/verify_deps.py:66–71` |
| F-12 | `check_external_deps` 的集合取自 `cargo metadata` 的**全 workspace `packages`**（非仅 `sc-parser`），按包名去重比对白名单，`unlisted>0` 或 `stale>0` 即红 | `scripts/verify_deps.py:239–258` |
| F-13 | `deny.toml` `[licenses].allow` = MIT / Apache-2.0 / Apache-2.0 WITH LLVM-exception / BSD-2-Clause / BSD-3-Clause / ISC / Unicode-3.0 / Zlib；`[bans].wildcards = "deny"`、`multiple-versions = "warn"` | `deny.toml:16–31` |
| F-14 | 工具链 `1.89.0`；workspace `edition 2024` / `rust-version 1.89` | `rust-toolchain.toml`、根 `Cargo.toml` |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 匹配度仅按「业务能力可复用程度」判定：100% 表示无需改动即可承载；75% 表示语义一致、需新增分支；50% 表示只复用了骨架/入口形态；25% 表示只有概念对应。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 魔数优先于声明的判定原则（`IM-E-18/20`） | `format::dispatch` 已按魔数先判 PDF/DOCX，并对 `content_type`/`format_hint` 做一致性标记 | `crates/sc-parser/src/internal/format.rs:34`（`Dispatch`/`declaration_mismatch`） | 75% |
| 失败集中、不返回半成品（`IM-E-44` 同构要求） | `documents::parse_document` 单点分派失败；`fail()` 统一构造 | `crates/sc-parser/src/internal/documents/mod.rs:19`、`:62` | 75% |
| 输入字节上限前置判定（`IM-E-30` 同构） | `parse_observed` 在解码前比对 `len > max_input_bytes` | `crates/sc-parser/src/pipeline.rs:47` | 50% |
| 选项越界即拒绝（`IM-E-16` 同构） | `ParseOptions::validate()` 返回首个越界字段名 | `crates/sc-parser/src/api.rs:95` | 50% |
| 七类块与块间 `\n` 渲染（`IM-E-41`） | `Block`/`BlockKind` 七变体 + `blocks::render` 渲染 | `crates/sc-parser/src/api.rs:214`、`:532`、`internal/blocks.rs:107` | 75% |
| 标题兜底「去后缀 + trim」（`IM-E-42` 的形态） | `metadata::select_title` 已实现 `strip_suffix` | `crates/sc-parser/src/internal/metadata.rs:35`、`:59` | 50% |
| 十项可复算统计装配（`IM-E-61` 口径） | `stats::build_stats` + `Stats` | `crates/sc-parser/src/internal/stats.rs:85`、`:107` | 25% |
| 同步、无全局状态的观察者端口（`IM-E-35` 同构） | `ParseObserver` + `NullObserver` + `ParseEvent` | `crates/sc-parser/src/api.rs:506`、`:524` | 75% |
| 零写盘/零网络/零时钟的 crate 级约束（`IM-E-07/08/03`） | `#![forbid(unsafe_code)]` + clippy `unwrap_used=deny` + 既有九项扫描 | `crates/sc-parser/src/lib.rs:1`、根 `Cargo.toml` | 100% |
| 峰值内存可测口径（`IM-E-06` 取证方式） | tests 支撑的 counting allocator | `crates/sc-parser/tests/support/mod.rs:31/40/45` | 100% |
| fixture 只读定位与 JSON/SHA-256 支撑（`IM-E-48` 取证） | `support::fixture::read`、`support::json`、`support::sha256` | `crates/sc-parser/tests/support/fixture.rs:9` | 100% |
| `.bin` 夹具后缀可行性（C-13） | L6 已允许 `.bin/.json/.md` | `scripts/scverify/contracts.py:786` | 100% |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 图片结果格式标识（`IM-E-40` 的 `stats.format`） | `OutputFormat` 4 变体 | 缺 `Image` 变体；`into_parse_document()` 无处表达「这是图片」 | 新增 `OutputFormat::Image`（影响 4 处内部构造、0 处外部使用；`api_documents.rs` 无 `#[non_exhaustive]`，仅注释提及「新增格式即主版本变更」，见 `IM-U-04=A`）；不允许拿 `Html` 顶替 |
| 图片告警（`mime_mismatch`/`trailing_bytes`/`exif_orientation_invalid`/`animated`/`confidence_absent`…） | `WarningCode` 26 变体封闭 | 图片告警码一个都不在集合内；扩 `WarningCode` 会破坏 T-09 的封闭口径与 22 处 match | 独立 `ImageWarningCode`（9 变体）+ `into_parse_document()` 时降级为 `WarningCode::Other`，`detail` 保留 `img:<code>`（见 `IM-U-03=A`） |
| 图片 17 项统计（`IM-E-61` 图片口径、§6.7） | `Stats` 15 字段 | 只有 `input_bytes`/`block_count`/`char_count`/`truncated` 能直接对上 | 独立 `ImageStats`（§6.7-1…17 + `preprocess_done`，21 字段）+ 转换时并列投影为 `Stats` 子集，并登记 7 组丢失（见 `IM-U-05=A`） |
| 图片规则集中登记（`IM-E-10`） | `rules.rs` 283 行，已有单一规则模块 | 缺魔数表、方向映射、图片默认上限、`image.*` 码字面、告警字面 | 在 `rules.rs` 追加 `IMAGE_*` 段（+≈80 行，上限 400），由 `image/mod.rs` 引用 |
| 文档分支目录（`internal/documents/`） | 已有 `pdf/`、`docx/`、`markdown/` 三个子模块 | 缺 `image/` | 新增 `internal/documents/image/` 五个文件（见 2.1.2） |
| 公开 API 面（`lib.rs` 只有 `api`/`api_documents`/`pipeline`） | 已有两个公开值类型模块 | 图片的公开类型若塞进 `api.rs`（603 行）会破 520 上限 | 新增 `src/api_image.rs`（≤420 行）+ 在 `lib.rs` 增加一行 `pub mod api_image;`（模块声明层面挂接，`IM-E-49` 允许） |

### 1.1.3 需要新增的功能或接口

**（1）解码与头解析（`decode.rs`）**
- 输入：`&[u8]` + `&ImageOptions`；输出：`DecodedFrame { format, declared_w, declared_h, frame_count, pixels: PixelBuffer, trailing_bytes }`。
- 核心逻辑：四类魔数嗅探 → 自写头部解析（PNG `IHDR`、JPEG `SOFn`、GIF `LSD` + 块扫描计帧、WebP `VP8X/VP8L/VP8 ` + `ANMF` 计帧）→ 字节/像素/帧数三项前置判定 → `image` 解码首帧 → 解压累计上限中止 → 尾随字节检测。PNG 16-bit 取高字节降 8-bit、Adam7 交错交由解码器原生处理（`IM-U-10=A`）。
- 依赖：无（仅本模块）。

**（2）EXIF 方向（`exif.rs`）**
- 输入：原始字节 + `ExifOrientation` 选项；输出：`Option<u8>`（0 = 未应用）。
- 核心逻辑：只扫 JPEG `APP1`（`Exif\0\0`）→ TIFF 头（`II`/`MM`）→ IFD0 条目 → tag 0x0112 → 1..8 归一；损坏 IFD 一律视为缺失并告警，不抛错。
- 依赖：`decode` 的像素变换回调（见 `IM-D-07`）。

**（3）缩放与 alpha（`scale.rs`）**
- 输入：`PixelBuffer` + 目标长边 + alpha 模式 + 输出格式；输出：`EncodedPayload { bytes, out_w, out_h, alpha_present, scale_num, scale_den }`。
- 核心逻辑：尺寸计算（不放大 / half-up / clamp）→ 面积平均（预乘 alpha、整数累加）→ 白底合成或反预乘 → 编码（JPEG q85 或 PNG）→ 载荷体积上限判定。
- 依赖：`image` 的 JPEG/PNG encoder（`png`/`jpeg` feature）。

**（4）取文端口（`port.rs`）**
- 输入：`&NormalizedImage` + `&ImageMeta` + `Option<&dyn VisionPort>`；输出：`Result<PortResult, ImageFailure>`。
- 核心逻辑：未注入 → `image.vision_unavailable`；注入 → **调用 1 次**、无重试/无计时 → 4 类错误映射 → 文本清洗（CRLF/CR→LF、去 NUL、trim）→ 空/超长判定 → 标题/语言/confidence 兜底。
- 依赖：`mod.rs` 的告警装配（不得反向依赖 `decode`/`scale`）。

**（5）编排与文档组装（`mod.rs`）**
- 输入：`&[u8]` + `&ImageMeta` + `&ImageOptions` + `Option<&dyn VisionPort>`；输出：`ImageOutcome`。
- 核心逻辑：11 步顺序判定（见 `IM-D-13`）→ 调 `decode`→`exif`→`scale`→`port` → 块映射（只产 `Paragraph`）→ `Metadata`/`confidence`/`ImageStats`/`ImageWarning` 装配 → `ImageDocument → ParseDocument` 转换。
- 依赖：上述四模块 + `crate::api::{Block, Metadata, ParseDocument, Stats}`。

**（6）公开契约面（`api_image.rs`）**
- `ImageOptions`、`ImageMeta`、`SourceFormat`、`OutputImageFormat`、`AlphaMode`、`ExifOrientation`、`NormalizedImage`、`ImageDocument`、`ImageStats`、`ImageWarning`/`ImageWarningCode`、`ImageFailure`/`ImageFailureCode`/`ImagePartialStats`、`ImageOutcome`、`VisionPort`/`VisionText`/`VisionError`/`IMAGE_CONTRACT_VERSION`。
- 依据：`IM-E-11`（每个公共项 `///` 文档注释，写明副作用/幂等/部分输出/全局状态）；`IM-E-12`（`image_contract_version = 1`）。

**（7）测试与夹具（不在 `src/`）**
- `fixtures/images/{input,expected}/`（`.bin` + `.json` + `REVIEW.md`）；`crates/sc-parser/tests/im_*.rs`；`tests/support/imagefix.rs`（fixture 定位、金标读取、确定性桩）。

## 1.2 存量功能详细分析

### 1.2.1 `format::dispatch`（分派入口）

- **接口契约**：`dispatch(bytes, &ParseOptions, content_type) -> Dispatch`；纯函数、无副作用、无全局状态；对 0 字节返回 `Empty`，对未知返回 `Unknown`，**不返回错误**。
- **业务规则**：`%PDF-` → PDF；`PK\x03\x04` → DOCX；OLE 头 → `Unknown`（下游转 `NoContent`）；声明含 `markdown`/`.md` → Markdown；声明含 `html`/`.htm` 或前 4096 字节出现 `<字母`/`<!`/`</` → HTML；否则 UTF-8 文本再按 Markdown 特征判；其余 `Unknown`。
- **扩展点**：`Dispatch` 是 `pub(crate)` 结构体、`FormatDecision` 是 `pub(crate)` 枚举，**新增图片态会影响 `documents::parse_document` 的穷尽 match**（`internal/documents/mod.rs:26`）。
- **约束**：`dispatch` 必须在任何解码前完成；它不认识 `image`；`parse_options.max_input_bytes` 默认 8 MiB，与图片 20 MiB 不同。
- **结论**：图片**不进入** `format::dispatch`（`IM-D-19`/`IM-U-09=A`），否则 `pipeline::parse()` 的行为会变（T-09 的 `unsupported_format` 用例、`Stats.format` 语义都被牵动），与 `IM-E-49` 隔离要求冲突。

### 1.2.2 公开契约面（`api.rs` / `api_documents.rs`）

- **`FailureCode`**：9 变体，`as_str()` 前缀固定 `parse.`；`Display` 直接输出 `as_str()`。**不能被图片复用**（`SC3-E-58` 封闭 + `report.md`「9 变体」）；图片若扩它，`SC3-A3` 的「枚举变体计数 = 8」与 `api.rs:581` 的计数用例直接失败。
- **`ParseOptions`**：公开结构体、20 个 `pub` 字段、实现了 `Default`、**无 `#[non_exhaustive]`**。任何新增 `pub` 字段都会让 `sc-tools`/`sc-cli`/tests 里的结构体字面量构造失效（编译期破坏），且 Rust 无「可选字段」机制，无法满足 `IM-E-12`「新增字段必须可选且有默认值」。
- **`Block`**：七变体枚举，`Paragraph { text }` 可直接承载取文分段；`Block` 的变体字段都是 `String`，无图片专用载荷（不存字节）。
- **`Metadata`**：`title: String`（成功时非空）、`byline/published_at: Option<String>`、`language: String`。图片的 `byline`/`published_at` 恒 `None`、`language` 取端口值或 `und`，**可直接复用**。
- **`Stats`**：15 字段；`format: OutputFormat`、`strips: Vec<StripRecord>`、`metadata_sources` 是必填。图片 17 项中 `source_format`、`declared_*`、`frame_count`、`animated`、`alpha_present`、`vision_used`、`decode_aborted`、`payload_bytes` 等无落点。
- **`OutputFormat`**：4 变体，`#[default] Html`；注释明确「新增变体属破坏性变更」，但**无 `#[non_exhaustive]` 属性**（仅注释提及）。图片需要第 5 变体（`IM-U-04=A`）：仅 `into_parse_document` 路径构造，4 处内部构造点、0 处 crate 外使用点。
- **`WarningCode`**：26 变体，`Other` 存在但 `detail: Option<String>` 只有 32 字符预算，只能塞短标签。

### 1.2.3 失败与统计装配（`documents::parse_document` / `stats::build_stats`）

- **失败集中**：`parse_document` 按 `FormatDecision` 分派，`Unknown` 分支把「OLE 容器」「非 UTF-8」「其它」三分，分别返回 `NoContent`/`InvalidEncoding`/`NoContent`；失败一律经 `fail()`，`detail` 只在 32 字符内。
- **可复用点**：图片失败也应「单点集中」——设计为 `image::mod` 内单一 `fail_image(code, detail, stats)`，避免 5 个模块各自拼 `ImageFailure`。
- **不可复用点**：`documents::fail` 返回 `ParseOutcome`（T-09 码），图片必须返回 `ImageOutcome`（`image.*` 码）；两者只在类型层面并列，不互相 `From`。
- **统计装配**：`build_stats` 依赖 `ParseOptions` 与 `StripLog`，字段名与图片口径不同；图片必须独立的 `ImageStats::build`，但**取值口径**（`block_count = blocks.len()`、`text_chars = text.chars().count()`）沿用。

### 1.2.4 测试支撑（`tests/support`）

- **可用**：`fixture::path/read`（以 `CARGO_MANIFEST_DIR` 上两级为仓库根）、`sha256`、`json`、`normalize`、`occurrences`、counting allocator（`reset_peak`/`peak_bytes`）。
- **边界**：`fixture::read` 用 `std::fs::read`，**只允许出现在 `tests/`**；`src/` 内仍须零文件访问（`IM-E-08`）。
- **沉淀**：`support::imagefix` 新增时不得修改 `support::mod` 的 allocator 语义（性能用例依赖它）。

### 1.2.5 存量约束清单（设计必须服从）

| # | 约束 | 来源 | 对设计的影响 |
| --- | --- | --- | --- |
| K-1 | `src/` 零写盘、零网络、零时钟、零环境变量 | `IM-E-07/08/03`、`SC3-E-66` | 解码/编码只走内存 `Vec<u8>`；不读 fixture 路径；不 `Instant::now` |
| K-2 | 不用 `unwrap/expect/panic/unreachable/unimplemented`；不因索引/除法/`as` 截断 panic | `IM-E-05`、clippy `unwrap_used=deny` | 全部 `match`/`get()`/饱和运算；整数用 `u64` 中间量 |
| K-3 | 公共项必须有 `///`，写副作用/幂等/部分输出/全局状态 | `IM-E-11`、`#![deny(missing_docs)]` | `api_image.rs` 每个类型/字段/函数都带文档 |
| K-4 | `sc-parser` 只能依赖 `sc-core`（workspace 内）；不得依赖 `sc-agent/sc-tools` | `workspace_skeleton` §5.2.1-3、`SC3-E-64` | `VisionPort` 定义在本 crate，实现方在上层；不引入反向依赖 |
| K-5 | 依赖必须精确版本、先实测后登记 | `IM-E-46`、`deny.toml` `wildcards=deny` | `image = "=0.25.x"`；白名单按 `cargo metadata` 实测条目写入 |
| K-6 | fixture 只能用 `.bin/.json/.md` | `contracts.py` L6、`IM-E-48` | `fixtures/images/**/*.bin`，禁止 `.png/.jpg/.webp/.gif` |
| K-7 | T-09/T-10 用例与 fixture 不改；只允许模块声明层面挂接 | `IM-E-49`、C-8 | 新增文件为主；`lib.rs`/`internal/mod.rs`/`documents/mod.rs` 各加 1 行声明 |

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle

actor "用户" as U
node "宿主 / UI\n(T-01 / T-24 / T-34)" as HOST
node "上层调用方\nsc-tools(T-14 image_understand) / sc-agent / sc-cli" as UP
component "sc-parser\nimage::preprocess / image::extract" as P
interface "VisionPort\n(实现方在 crate 之外)" as VP

U --> HOST : 截图 / 选图 / 粘贴
HOST --> UP : 图片字节 + 来源元数据（内存，不经 HTTP）
UP --> P : &[u8] + ImageMeta + ImageOptions\n（同步调用，spawn_blocking 由上层决定）
P --> UP : NormalizedImage / ImageOutcome
P --> VP : VisionPort::extract(&NormalizedImage, &ImageMeta)\n同步 1 次 / 无重试 / 不计时
VP --> P : VisionText / VisionError
note right of P
  零网络（无 std::net / HTTP 客户端）
  零写盘（只操作 Vec<u8>）
  无线程池（不启用 rayon）
  无时钟（stats 不含时间字段）
end note
note bottom of VP
  网络与模型只发生在注入实现侧；
  本 crate 源码与依赖树仍为 0
end note
@enduml
```

**说明**：图中不出现 `sc-ingest`——图片**不经** `{url, html}` 5 MiB 入口（C-6）；不出现模型节点——`sc-parser` 不持有客户端（C-1/C-4）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle

package "crates/sc-parser/src" {
  component "api_image.rs\n公开契约（值类型 + 入口 + trait）" as API
  component "rules.rs\nIMAGE_* 规则段（+80 行）" as R
  package "internal/documents/image/" {
    component "mod.rs\n编排 / 顺序判定 / 装配 / 转换" as MOD
    component "decode.rs\n魔数 + 头解析 + 解码首帧 + 上限" as DEC
    component "exif.rs\nAPP1 + IFD0 0x0112 + 8 方向" as EXIF
    component "scale.rs\n尺寸 / 面积平均 / alpha / 编码" as SCALE
    component "port.rs\n端口调用 / 错误映射 / 文本清洗" as PORT
  }
  component "internal/blocks.rs（既有）" as BLK
  component "internal/stats.rs（既有，不改）" as ST
}

API --> MOD
MOD --> DEC
MOD --> EXIF
MOD --> SCALE
MOD --> PORT
DEC --> R
EXIF --> R
SCALE --> R
PORT --> R
MOD --> BLK : 复用 Paragraph 渲染口径
MOD --> ST : 仅参考口径，不改其类型
API ..> MOD : 仅类型依赖（无循环）
@enduml
```

**模块清单与行数上限（含内联 `#[cfg(test)]`）**

| # | 文件（相对 `crates/sc-parser/src/`） | 职责 | 上限（行） |
| --- | --- | --- | --- |
| M-1 | `internal/documents/image/mod.rs` | 唯一编排入口；11 步顺序；`fail_image` 单点；告警/统计装配；`into_parse_document` | 260 |
| M-2 | `internal/documents/image/decode.rs` | 四类魔数；PNG/JPEG/GIF/WebP 头解析（声明宽高、帧数）；`Limits` 解码首帧；解压累计上限；尾随字节 | 420 |
| M-3 | `internal/documents/image/exif.rs` | JPEG APP1 TIFF IFD0 扫描 0x0112；8 方向像素变换（含转置）；非法值/损坏 IFD | 260 |
| M-4 | `internal/documents/image/scale.rs` | 尺寸计算（不放大/half-up/clamp）；面积平均（预乘 alpha、整数累加）；白底合成；JPEG/PNG 编码；载荷上限 | 420 |
| M-5 | `internal/documents/image/port.rs` | `VisionPort` 调用 1 次；4 类错误映射；文本清洗/分段；标题/语言/confidence 兜底 | 320 |
| **合计（内部 5 文件）** | | | **1680** |
| M-6 | `api_image.rs` | 公开值类型、15 码枚举、`ImageOutcome`、`VisionPort`、两个入口、`IMAGE_CONTRACT_VERSION` | 420 |
| M-7 | `rules.rs`（追加段） | `IMAGE_MAGIC`/`IMAGE_EXIF_ORIENTATION`/`IMAGE_DEFAULTS`/`IMAGE_FAILURE_CODES`/`IMAGE_WARNINGS` | +80（文件上限 400） |
| **合计（新增可编译行）** | | | **2180** |
| T-1 | `tests/support/imagefix.rs` | fixture 定位、金标读取、确定性 `StubPort`、四角抽样 | 160 |
| T-2 | `tests/im_preprocess.rs` | 格式/尺寸/EXIF/alpha/动画（含 `im_` 前缀用例） | 420 |
| T-3 | `tests/im_limits.rs` | 字节/像素/炸弹/帧数/变异 | 320 |
| T-4 | `tests/im_vision.rs` | 端口注入/错误映射/文本/元数据/转换 | 380 |
| T-5 | `tests/im_perf.rs` | `#[ignore]` 性能与峰值内存 | 200 |
| **合计（测试 5 文件）** | | | **1480** |

**与同类预算的比较**：`internal/documents/pdf/` 现为 3534 行 / 10 文件，`docx/` 为 843 行 / 7 文件；图片内部 1680 行低于 PDF 分支，且单文件上限均低于 `pdf/stream.rs`（939）与 `pdf/object.rs`（840）。`api.rs` 603 行已超 T-09 报告登记的 520 上限（既有偏差，不在本轮修），故图片公开面**另开文件**而不是继续膨胀 `api.rs`。

### 2.1.3 实现设计文档

#### （a）预处理状态机（单图、纯内存）

```plantuml
@startuml
[*] --> Checked : 入口校验
Checked --> Rejected : 空输入 / 选项越界 / 字节超限
Checked --> Sniffed : 魔数命中四类
Checked --> Rejected : 魔数未命中
Sniffed --> HeadParsed : 读声明宽高 / 帧数
HeadParsed --> Rejected : 声明像素超限 / 帧数超限
HeadParsed --> Decoding : 进入解码（Limits）
Decoding --> Rejected : 解压累计超限 / 结构非法
Decoding --> Decoded : 首帧像素缓冲
Decoded --> Oriented : EXIF 1..8（或原样）
Oriented --> Scaled : 长边 > max_long_edge
Oriented --> Encoded : 长边 <= max_long_edge（不放大）
Scaled --> Encoded : 面积平均 + alpha 处理
Encoded --> Rejected : payload_bytes > max_output_bytes
Encoded --> Normalized : NormalizedImage
Normalized --> [*]
Rejected --> [*] : Err(ImageFailure) + partial stats
@enduml
```

**说明**：状态图覆盖 `preprocess()` 全路径；`extract()` 在 `Normalized` 之后追加「端口调用 → 文本清洗 → 文档装配 → `ImageOutcome`」四步（下节活动图）。

#### （b）取文编排活动图

```plantuml
@startuml
start
:preprocess(bytes, meta, options) → NormalizedImage;
if (端口 == None) then (是)
  :返回 Err(image.vision_unavailable)
   + 完整预处理统计;
  stop
endif
:构造 VisionMeta（file_name/source_url/locale_hint/declared_mime 的合法子集）;
:调用 VisionPort::extract 恰 1 次;
if (VisionError) then (四类之一)
  :映射为 image.vision_unavailable / rejected / timeout / failed;
  stop
endif
:文本清洗（CRLF/CR→LF、去 NUL、trim）;
if (text 为空) then (是)
  :image.vision_empty;
  stop
endif
if (chars > max_output_chars) then (是)
  :image.text_too_long;
  stop
endif
:空行分段 → 逐段 Paragraph 块;
:text = 块序列渲染（块间 \n、块内软换行）;
:metadata：title = 端口 title → file_name 去扩展名 → image.title_missing;
:confidence = 端口值（<=100）或 100 + confidence_absent;
:ImageStats / ImageWarning 装配;
:Ok(ImageDocument);
stop
@enduml
```

#### （c）判定顺序（`IM-D-13`，实现必须严格按此顺序短路）

| 步 | 判定 | 失败码 | 依据 |
| --- | --- | --- | --- |
| 1 | 选项范围与组合（`Preserve`+`Jpeg` 冲突） | `image.invalid_option` | `IM-E-16` |
| 2 | `len == 0` | `image.empty_input` | `IM-E-15` |
| 3 | `len > max_input_bytes`（默认 20 MiB） | `image.too_large_bytes` | `IM-E-30` |
| 4 | 魔数白名单（PNG/JPEG/WebP/GIF） | `image.unsupported_format` | `IM-E-18/19` |
| 5 | 头解析：声明宽高（饱和乘法）、帧数 | `image.too_large_pixels` / `image.too_many_frames` | `IM-E-31/33` |
| 6 | 解码首帧 + 解压累计上限 | `image.too_large_pixels`（PNG/GIF）/ `image.decode_failed`（结构非法） | `IM-E-32/21` |
| 7 | EXIF 转正（非法值只告警） | — | `IM-E-22/23` |
| 8 | 缩放（不放大 / half-up / area） | — | `IM-E-26/27/28` |
| 9 | alpha 合成/保留 → 编码 | — | `IM-E-24/29` |
| 10 | `payload_bytes > max_output_bytes`（默认 8 MiB） | `image.payload_too_large` | `IM-E-29` |
| 11 | 端口（可选）→ 文本长度 | `image.vision_*` / `image.text_too_long` | `IM-E-34…39` |

> **关于「24 MP 与 8 MiB 判定顺序」的明确回答**：24 MP 是**解码前**的声明像素判定（步 5），8 MiB 是**编码后**的载荷体积判定（步 10）；二者不在同一阶段，不存在「先判哪个」的二选一。若用户希望 8 MiB 提前到解码前（用声明像素 × 4 估算），那属于预判优化，会改变失败码优先级，需另立裁决。

#### （d）设计决策表（`IM-D-01…24`）

| 编号 | 决策 | 选择与理由 |
| --- | --- | --- |
| `IM-D-01` | 依赖与 feature 集（`IM-Q-01=A` 定稿） | `image = { version = "=0.25.x", default-features = false, features = ["png","jpeg","gif","webp"] }`。必须关默认 features（否则带 `rayon` 与 `default-formats`，拉入 avif/tiff/bmp/exr 等）；WebP 只需解码（本任务不做 WebP 编码）；既有 `flate2 =1.1.1` **优先不动**（`IM-U-12=A`），仅当 `image` 明确要求更高补丁才升级并同步 T-10 白名单行 |
| `IM-D-02` | 版本与 MSRV 实测（`IM-U-11=A` 定稿） | 候选 `0.25.x`；补丁号取**满足 MSRV ≤ 1.89 的最高可用**：联网后由 `cargo metadata` 读 `image` 的 `rust-version`、由 `Cargo.lock` 读实际补丁号，二者同时满足才写死为 `=0.25.z`。若最高补丁 MSRV > 1.89，则逐级下退同 minor 补丁；同 minor 全不满足才另立裁决（不默认退 `0.24.x`，其 feature 名与解码入口需重写） |
| `IM-D-03` | 解码入口 | **不用** `image::open`（会读文件系统）。用 `image::ImageReader::new(Cursor::new(bytes))` + `with_guessed_format()` + `decoder.set_limits(Limits)` + `decoder.read_image()`（对 GIF/动画 WebP 即首帧）。`Limits` 设 `max_alloc`（按 4×max_pixels+8 MiB）与 `max_image_width/height`（`max_long_edge` 上限 8192 的整幅约束不适用，改为 `max_pixels` 派生上界）。**降位与交错口径（`IM-U-10=A`）**：PNG 16-bit 取高字节降 8-bit；Adam7 交错由解码器原生支持，不新增失败码，实现期在报告登记（`IM-G-09`） |
| `IM-D-04` | 魔数与声明不一致 | 只认魔数；`declared_mime` / `file_name` 扩展名与嗅探不一致 → `mime_mismatch` 告警，**不做二次解码尝试**（`IM-E-20`） |
| `IM-D-05` | 头部预判自写 | 不依赖 `image` 的 header reader（其 API 不保证「解码前判像素」的时序与帧数）；自写四格式最小头解析，只读声明字段，不读像素数据；饱和运算防溢出（`IM-E-31`） |
| `IM-D-06` | EXIF 解析方式（`IM-U-15=A` 定稿） | **自写** JPEG `APP1` + TIFF IFD0（150–250 行，见 spec 附录 F.3），**不引入** `kamadak-exif`（只为一个标签，且会多一条白名单）；**只读 JPEG APP1（`Exif\0\0`）**，PNG `eXIf` 块、WebP `EXIF` 块不读，缺口登记到 `IM-G-09`（不得静默声称四格式方向全支持） |
| `IM-D-07` | EXIF 8 方向映射（`IM-U-14=A` 定稿） | 在 `rules.rs` 登记 1..8 → 变换矩阵（源坐标 → 目标坐标），1=恒等、2=水平翻转、3=180°、4=垂直翻转、5=主对角转置、6=顺 90°、7=副对角转置、8=逆 90°；**先转正、后计算长边**；90°/270° 交换宽高。**峰值口径**：1–4 可流式缩放；5–8（转置）用整幅缓冲，峰值单独登记 **≤124 MiB**（§2.7 已按此口径核算） |
| `IM-D-08` | EXIF 非法值与开关 | 缺失/0/>8 一律按 1 并置 `exif_orientation_invalid`；`Ignore` 时**不读标签**（输出与方向 1 逐字节一致）；不回写 EXIF（`IM-E-23`） |
| `IM-D-09` | 尺寸计算（不放大 + half-up） | `long = max(w,h)`；`long <= max_long_edge` → 原尺寸、`scale = 1/1`、跳过滤波；否则 `short' = ((short as u64 * target as u64 + long as u64 / 2) / long as u64)`，再 `clamp(1, target)`；长边恒等于 `target`。全程整数，无浮点（`IM-E-27`、`IM-E-04`） |
| `IM-D-10` | 缩放算法 | **自写面积平均**（`imageops::resize` 无 area/box 滤波，只有 Nearest/Triangle/CatmullRom/Gaussian/Lanczos3，直接用会偏离金标容差）：按目标像素覆盖的源矩形做面积权重累加，`u32` 累加（上界 `255 × 源行数 ≤ 255×10000 < 2^32`），最后 half-up `(sum*2 + w) / (2*w)`；alpha 在**预乘空间**加权（`IM-E-24/28`）。缩放前**不保留源 RGB 副本**、不额外 `to_rgba8()` 扩容（§2.7 峰值口径依赖此条）；1–4 走流式，5–8 走整幅（`IM-D-07`） |
| `IM-D-11` | 透明白底合成 | `FlattenWhite`：缩放（预乘）→ 反预乘 → `out = round_half_up(src × a / 255 + 255 × (255 − a) / 255)`，输出 RGB8；`Preserve`：缩放（预乘）→ 反预乘 → RGBA8，**强制 PNG**；`Preserve`+`Jpeg` → `image.invalid_option`（`IM-E-16/24`） |
| `IM-D-12` | 首帧策略与帧数 | 只解首帧（`read_image` 语义）；`frame_count` 由**容器头/块扫描**得出（GIF：`LSD` + 遍历子块计 `0x21F9` 图像描述符；WebP：`VP8X` + 遍历 `ANMF` 计数），**不用** `AnimationDecoder` 全量解帧（否则 1000 帧会爆内存）；`frame_count > max_frames` 在解码前拒绝；`animated` 告警（`IM-E-25/33`） |
| `IM-D-13` | 判定顺序 | 见 §2.1.3(c) 表，11 步固定；任何实现若调换步 3/4 或 5/6 的顺序，`IM-A-07/08/11` 的码命中会漂移 |
| `IM-D-14` | 结果类型 | 独立 `pub enum ImageOutcome { Ok(ImageDocument), Err(ImageFailure) }`；`ImageFailure { code: ImageFailureCode, detail: Option<String>, stats: Option<ImagePartialStats> }`；**不实现** `From<ImageFailure> for ParseFailure`（C-2） |
| `IM-D-15` | 块映射 | 只产 `Block::Paragraph { text }`；分段口径「连续非空行成段、空行分段」；段内保留软换行；块间 `\n`；单段 ≤ 1,048,576 字符；不识别 Markdown（`IM-E-41`） |
| `IM-D-16` | 与 `ParseDocument` 衔接（`IM-U-03/04/05=A` 定稿） | `ImageDocument::into_parse_document(self) -> ParseDocument`：`blocks/text/metadata/confidence` 逐字段复制（4/4 相等）；`warnings` 降级为 `WarningCode::Other` + `detail="img:<code>"`，完整码保留在 `ImageDocument.warnings`（`IM-U-03=A`）；`stats.format = OutputFormat::Image`（`IM-U-04=A`：4 处内部构造、0 处 crate 外使用、`api_documents.rs` 无 `#[non_exhaustive]`，只注释提及主版本变更）；`ImageStats` 与 `Stats` **并列**：真实回填 4 个基线字段（`input_bytes`/`block_count`/`char_count`/`truncated`）+ `format=Image`，其余 10 个基线/文档字段取零值/`None`/空集合，7 组图片专有字段在 `Stats` 无落点并逐组登记（`IM-U-05=A`，见 §2.3.2 登记表） |
| `IM-D-17` | `VisionPort` 签名（`IM-U-13=A` 定稿） | `pub trait VisionPort: Send + Sync { fn extract(&self, image: &NormalizedImage, meta: &ImageMeta<'_>) -> Result<VisionText, VisionError>; }`。`&self` 不可变、`Send + Sync` 支撑并发不同实现（`IM-E-35`）；不设 `&mut self`（会让上层被迫串行化）。**端口 panic 不捕获**：不用 `catch_unwind`、不映射为 `image.vision_failed`、不要求 `UnwindSafe`；panic 属实现方契约违约（`IM-E-39`、R-6） |
| `IM-D-18` | 注入点（`IM-U-08/06=A` 定稿） | **独立入口**，不塞 `ParseOptions`：`preprocess(bytes, meta, options)` 与 `extract(bytes, meta, options, port: Option<&dyn VisionPort>)`。`ParseOptions` 无 `#[non_exhaustive]`，新增 `pub` 字段是编译期破坏（`IM-U-08=A`）；且 `ParseOptions.max_input_bytes` 默认 8 MiB 与图片 20 MiB 冲突。**不提供**「复用已归一化载荷」的公开入口（无 `extract_normalized`；`IM-U-06=A`），代价是上层复用需重复预处理 |
| `IM-D-19` | 不改 `format::dispatch`/`pipeline::parse`（`IM-U-09=A` 定稿） | 图片不进入 `FormatDecision`；`pipeline::parse` 对 PNG/JPEG 仍返回 `parse.no_content`（detail `unsupported_format`），保持 T-09 行为不变（`IM-E-49`） |
| `IM-D-20` | 未注入端口的行为（`IM-U-07=A` 定稿） | **失败**，不降级：`image.vision_unavailable`，`blocks/text` 为空，`stats.vision_used=false`，`stats.preprocess_done=true`（`IM-E-36`）。不返回空成功、不转 OCR（`IM-Q-11=A`） |
| `IM-D-21` | 端口错误与文本 | 4 类错误一一映射；`detail` 截断 32；只调 1 次、不重试、不计时（`IM-E-37/39`）；文本清洗后空 → `image.vision_empty`；超 `max_output_chars` → `image.text_too_long`（`IM-E-38`） |
| `IM-D-22` | 元数据与置信度 | `title`：端口 title（trim 非空）→ `file_name` 去扩展名 → `image.title_missing`；`byline/published_at` 恒 `None`；`language` 端口值或 `und`；`confidence` 端口值（>100 → `image.vision_failed`），缺省 100 + `confidence_absent`（`IM-E-42/43`） |
| `IM-D-23` | 失败码独立 | 新建 `pub enum ImageFailureCode` 15 变体，`as_str()` 返回 `image.*` 字面；**不改** `FailureCode`（9 变体），不新增 `ingest.*`，不产生 HTTP 状态常量（`IM-E-44/45`） |
| `IM-D-24` | 规则集中与实现纪律 | 魔数表、方向矩阵、默认上限、15 个码字面、告警字面全部进 `rules.rs` 的 `IMAGE_*` 段；实现侧：无 `HashMap` 迭代（用 `BTreeMap`/索引）、无浮点、无 `unsafe`、无 `unwrap`、无 `SystemTime/Instant`、无 `std::fs`/`std::net`（`IM-E-03/04/05/07/08/10`） |

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 分类 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `image::preprocess` | 预处理入口 | 稳定 | 仅归一化，不依赖端口（`IM-E-17`） |
| `image::extract` | 取文入口 | 稳定 | 预处理 + 端口 + 文档装配；`port=None` 时稳定失败 |
| `VisionPort` | 上层实现契约 | 稳定（实现方在 crate 外） | 本 crate 只定义，不实现、不注册、不缓存 |
| `VisionText` / `VisionError` | 端口返回契约 | 稳定 | 4 类错误封闭；文本/标题/语言/置信度 |
| `ImageDocument::into_parse_document` | 兼容转换 | **实验**（`IM-U-03/04/05=A` 已定稿；因告警降级与统计投影有损，稳定化需另立版本） | `warnings → Other`、`stats` 7 组丢失 |
| `ImageFailureCode` | 失败码 | 稳定（15 码封闭） | 新增码即主版本变更 |
| `IMAGE_CONTRACT_VERSION` | 契约版本 | 稳定 | 初始 `1`（`IM-E-12`） |

**变更策略**：`ImageOptions`/`ImageStats`/`NormalizedImage` 新增字段必须可选且有默认（§6.2 表为准），删除或改义提升 `IMAGE_CONTRACT_VERSION` 主版本；`VisionPort` 方法签名变更同步提升版本并在本文件登记。

### 2.2.2 接口清单

#### （1）`image::preprocess`

```rust
pub fn preprocess(
    image_bytes: &[u8],
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
) -> Result<NormalizedImage, ImageFailure>
```

- **业务说明**：把单张图片字节归一化为可投喂载荷；不取文、不产生 `blocks/text`。
- **前置条件**：`image_bytes` 非空且 ≤ `options.max_input_bytes`；`options` 字段在 §6.2 范围内且组合合法。
- **后置条件**：成功时 `NormalizedImage` 满足 `max(width,height) <= max_long_edge`、`bytes.len() <= max_output_bytes`、`long_edge == min(max_long_edge, 转正长边)`；失败时不返回任何像素/载荷。
- **异常映射**：`image.empty_input` / `image.invalid_option` / `image.too_large_bytes` / `image.unsupported_format` / `image.too_large_pixels` / `image.too_many_frames` / `image.decode_failed` / `image.payload_too_large`。
- **副作用/幂等**：无副作用；同输入同选项结果逐字节相同（`IM-E-04`）。
- **调用形态**：`let normalized = image::preprocess(bytes, &meta, &ImageOptions::default())?;`

#### （2）`image::extract`

```rust
pub fn extract(
    image_bytes: &[u8],
    meta: &ImageMeta<'_>,
    options: &ImageOptions,
    port: Option<&dyn VisionPort>,
) -> ImageOutcome
```

- **业务说明**：预处理 + 取文 + 文档装配的一次调用形态；`port=None` 用来表达「上层未配置模型能力」。
- **前置条件**：同 `preprocess`。
- **后置条件**：`Ok` 时 `blocks` 非空、`text` = 块序列渲染、`stats.vision_used=true`；`Err` 时 `blocks/text` 必空、`stats` 尽量回填。
- **异常映射**：`preprocess` 的 8 码 + `image.vision_unavailable` / `image.vision_rejected` / `image.vision_timeout` / `image.vision_failed` / `image.vision_empty` / `image.text_too_long` / `image.title_missing`。
- **副作用/幂等**：端口可能联网/计费（属实现方），本 crate 无副作用；`vision_calls` 恒为 1（错误场景亦然）。
- **调用形态**：`let outcome = image::extract(bytes, &meta, &opts, Some(&port));`

#### （3）`VisionPort`

```rust
pub trait VisionPort: Send + Sync {
    fn extract(
        &self,
        image: &NormalizedImage,
        meta: &ImageMeta<'_>,
    ) -> Result<VisionText, VisionError>;
}
```

- **业务说明**：上层（`sc-agent`/`sc-tools`）注入的取文能力；本 crate **不自带实现**、不持全局实例、不缓存返回。
- **前置条件**：实现方保证不 panic（契约责任；本 crate 不用 `catch_unwind` 包装、不捕获端口 panic，见 `IM-U-13=A`）；`NormalizedImage.bytes` 是唯一允许的图片形态。
- **后置条件**：本 crate 只消费返回值，不观察实现内部状态。
- **异常映射**：`Unavailable→image.vision_unavailable`、`Rejected→image.vision_rejected`、`Timeout→image.vision_timeout`、`Failed→image.vision_failed`（`IM-E-37`）。
- **约束**：实现方不得把模型名/端点/密钥/堆栈塞进 `detail`（本 crate 仍会截断到 32 字符）。

#### （4）`ImageDocument::into_parse_document`

```rust
impl ImageDocument {
    pub fn into_parse_document(self) -> ParseDocument
}
```

- **业务说明**：给已按 T-09 消费路径编程的调用方一个零改动的落点。
- **前置条件**：仅 `Ok(ImageDocument)` 可调用（`ImageFailure` 没有该方法）。
- **后置条件**：`blocks.len()/text/metadata.title/confidence` 四项与源对象相等（`IM-A-10` 的 4/4）；`warnings` 降级为 `WarningCode::Other`、`ImageStats` 并列投影并登记 7 组丢失（见 `IM-U-03/05=A`，明细在 §2.3.2）。
- **异常映射**：不产生失败（纯转换）。

#### （5）公开类型最小面（字段级说明见 2.3）

`ImageOptions`（10 字段，默认值取 §6.2）、`ImageMeta<'a>`（4 个 `Option<&'a str>`）、`SourceFormat`（4+`Unknown`）、`OutputImageFormat`（2）、`AlphaMode`（2）、`ExifOrientation`（2）、`NormalizedImage`（10 字段；`pixel_count()` 为派生方法、不存字段，`IM-U-02=A`）、`ImageStats`（§6.7-1…17 + `preprocess_done`，21 字段）、`ImageWarning{code,detail}`、`ImagePartialStats`（6+`preprocess_done`）。

## 2.3 数据模型

### 2.3.1 设计目标

1. **与 spec 术语一一对齐**：`NormalizedImage` / `ImageDocument` / `ImageStats` / `VisionText` 的字段名与 §6.4/§6.6/§6.7 同名同义。
2. **不复制像素**：`NormalizedImage` 只持编码后字节与派生尺寸，不持整幅像素缓冲（否则峰值内存与确定性都难保证）。
3. **可复算**：`ImageStats` 每项都能由输入字节、选项与输出复算；不含时间字段（`IM-E-03`）。
4. **失败可诊断**：`ImageFailure.stats` 在失败路径尽量给 `input_bytes/declared_*/source_format/decode_aborted`。
5. **与存量兼容**：不修改 `api.rs` 任何既有类型定义；只在 `api_documents.rs` 增 1 个 `OutputFormat` 变体 `Image`（`IM-U-04=A` 定稿：4 处内部构造、0 处 crate 外使用；`api_documents.rs` 无 `#[non_exhaustive]`，仅注释提及「新增格式即主版本变更」）。

### 2.3.2 模型实现

```plantuml
@startuml
class ImageOptions {
  max_input_bytes: usize
  max_pixels: u64
  max_long_edge: u32
  max_frames: u32
  max_output_chars: usize
  max_output_bytes: usize
  output_format: OutputImageFormat
  alpha_mode: AlphaMode
  exif_orientation: ExifOrientation
  max_warnings: usize
}
class ImageMeta {
  file_name: Option<str>
  source_url: Option<str>
  declared_mime: Option<str>
  locale_hint: Option<str>
}
class NormalizedImage {
  bytes: Vec<u8>
  format: OutputImageFormat
  width: u32
  height: u32
  source_format: SourceFormat
  scale_numerator: u32
  scale_denominator: u32
  alpha_present: bool
  frame_count: u32
  exif_orientation_applied: u8
  pixel_count(): u64
}
class ImageDocument {
  blocks: Vec<Block>
  text: String
  metadata: Metadata
  confidence: u8
  warnings: Vec<ImageWarning>
  stats: ImageStats
  into_parse_document(): ParseDocument
}
class ImageStats {
  input_bytes: usize
  source_format: SourceFormat
  declared_width: u32
  declared_height: u32
  declared_pixels: u64
  out_width: u32
  out_height: u32
  out_pixels: u64
  scale_numerator: u32
  scale_denominator: u32
  frame_count: u32
  animated: bool
  exif_orientation_applied: u8
  alpha_present: bool
  payload_bytes: usize
  vision_used: bool
  block_count: usize
  text_chars: usize
  decode_aborted: bool
  truncated: bool
  preprocess_done: bool
}
class ImageFailure {
  code: ImageFailureCode
  detail: Option<String>
  stats: Option<ImagePartialStats>
}
class VisionText {
  text: String
  title: Option<String>
  language: Option<String>
  confidence: Option<u8>
  warnings: Vec<ImageWarning>
}
class VisionError {
  kind: VisionErrorKind
  detail: Option<String>
}
class ImageWarning {
  code: ImageWarningCode
  detail: Option<String>
}

ImageOptions --> OutputImageFormat
ImageOptions --> AlphaMode
ImageOptions --> ExifOrientation
ImageDocument "1" *-- "1" ImageStats
ImageDocument "1" *-- "1..*" ImageWarning
ImageDocument "1" o-- "1..*" Block
ImageDocument "1" *-- "1" Metadata
ImageFailure "1" *-- "0..1" ImagePartialStats
VisionText "1" *-- "0..*" ImageWarning
@enduml
```

**生命周期与持久化**

1. `NormalizedImage` 是**值对象**：`preprocess` 创建、调用方持有；不缓存、不跨进程、不落盘（`IM-E-08`）。
2. `ImageDocument` 由 `extract` 一次性创建；被 `into_parse_document(self)` 消费后即失效（不 Clone 复制大字串）。
3. `ImageWarning` 累积受 `max_warnings` 约束，超限置 `stats.truncated=true`。
4. 无持久化：不构造 `Source`/`Kp`/ULID、不算 `content_hash`（`SC3-E-64/67`、`IM-G-03`）。

**字段与 §6.4 的差异（登记，不静默）**

| 差异 | spec 字面 | 设计选择 | 处置 |
| --- | --- | --- | --- |
| `pixels` | §6.4-6「pixel_count() 派生方法，不是字段」 | 不存字段，改 `pixel_count()` 实时派生（`width × height`） | `IM-U-02=A` 已定稿；spec v0.2 §6.4-6 已同步 |
| `source_bytes` | 未列 | 不新增（`extract` 只收原始字节，统计自然完整） | 不提供「仅复用载荷」的公开入口（`IM-U-06=A`） |
| `preprocess_done` | §6.6/§6.7 未列 | `ImageStats`/`ImagePartialStats` 各加 1 个 `bool`（可选、默认 `false`） | `IM-U-07=A` 已定稿 |

**统计并列与投影登记（`IM-D-16`/`IM-U-05=A`）**

`Stats` 15 字段在转换后**全部有确定值**，但只有 5 个承载图片信息（`input_bytes`/`block_count`/`char_count`/`truncated` 真实回填、`format = OutputFormat::Image`）；其余 10 个（`node_count`/`max_depth_seen`/`stripped_region_count`/`stripped_char_count`/`unknown_entity_count`/`metadata_sources`/`strips`/`page_count`/`scan`/`docx_uncompressed_bytes`）取零值、空集合或 `None`，属中性占位。`ImageStats` 与 `Stats` **并列存在**（原对象不删字段），转换后下列 7 组共 17 个字段无 `Stats` 落点，只能回 `ImageDocument.stats` 查：

| 组 | 丢失字段 | 为何在 `Stats` 无落点 | 查询位置 |
| --- | --- | --- | --- |
| L1 | `declared_width`、`declared_height`、`declared_pixels` | `Stats` 无「声明尺寸」概念 | `ImageDocument.stats`、`ImageFailure.stats` |
| L2 | `out_width`、`out_height`、`out_pixels` | `Stats` 无「输出尺寸」概念（`page_count` 是 PDF 语义） | 同上 |
| L3 | `scale_numerator`、`scale_denominator` | 无缩放比例字段 | 同上 |
| L4 | `frame_count`、`animated` | 无帧概念 | 同上 |
| L5 | `exif_orientation_applied`、`alpha_present` | 无方向/alpha 字段 | 同上 |
| L6 | `source_format`、`payload_bytes` | `format` 只表达「Image」，不含四格式与载荷体积 | 同上 |
| L7 | `vision_used`、`decode_aborted`、`preprocess_done` | 无取文/中止/阶段完成字段 | 同上 + `ImagePartialStats` |

> 计数校验：`ImageStats` 共 21 字段 = 4 项投影（`input_bytes`/`block_count`/`text_chars→char_count`/`truncated`）+ 17 项丢失（L1…L7）。`IM-U-05=A` 的「登记 7 项丢失」按**组**计，组内成对/三元字段共同丢失。

## 2.4 失败码表

**总则**：`image.*` 15 码是**独立枚举**（`IM-D-23`）。`FailureCode` 保持 9 变体不动；`ImageFailure` 不实现到 `ParseFailure` 的 `From`；`ingest.*` 与 HTTP 状态常量在本 crate 命中 0（`IM-E-45`）。C-2 的处置：**并列不合并**，上层（T-14/T-24）负责 `ImageFailure → 业务错误/HTTP` 的映射表（`IM-G-04`/`IM-G-11`）。

| # | 码 | 触发条件 | `ImageOutcome` | 统计回填 | 告警/备注 |
| --- | --- | --- | --- | --- | --- |
| 1 | `image.invalid_option` | 任一选项越界或 `Preserve`+`Jpeg` | `Err`；`detail` = 字段名（≤32） | `input_bytes` | 不进入解码；`vision_calls=0` |
| 2 | `image.empty_input` | `len == 0` | `Err` | `input_bytes=0` | 不解码、不调端口 |
| 3 | `image.too_large_bytes` | `len > max_input_bytes` | `Err` | `input_bytes` | 先判长度后嗅探；不复制第二份等长缓冲 |
| 4 | `image.unsupported_format` | 魔数不在四类白名单（含 BMP/HEIC/AVIF/TIFF/SVG/PDF） | `Err` | `input_bytes`、`source_format=Unknown` | `detail` = 8 字节 hex 前缀；不做扩展名/MIME 兜底 |
| 5 | `image.too_large_pixels` | 声明 `w×h > max_pixels`，或解码中解压累计超限（PNG/GIF） | `Err` | `declared_*`、`decode_aborted=true` | 解码前判定时不分配像素缓冲 |
| 6 | `image.too_many_frames` | 容器声明帧数 > `max_frames` | `Err` | `frame_count`、`animated=true` | 不遍历全部帧 |
| 7 | `image.decode_failed` | 头部合法但解码失败（截断/CRC/非法 Huffman/越界索引/损坏帧）；WebP/JPEG 解压异常 | `Err` | `declared_*`、`decode_aborted=true` | `partial_output=false` |
| 8 | `image.payload_too_large` | 编码后 `payload_bytes > max_output_bytes`（默认 8 MiB） | `Err` | `out_*`、`payload_bytes` | **不自动降质、不再缩**（`IM-Q-14`=A） |
| 9 | `image.text_too_long` | 清洗后字符数 > `max_output_chars` | `Err` | — | 不截断伪装成功 |
| 10 | `image.title_missing` | 端口 `title=None` 且 `file_name` 不可用/为空 | `Err` | — | 禁止固定字符串「image」兜底 |
| 11 | `image.vision_unavailable` | `port=None`，或 `VisionError::Unavailable` | `Err` | `vision_used=false`、`preprocess_done=true` | 不降级为空文本 + 告警（`IM-D-20`） |
| 12 | `image.vision_rejected` | `VisionError::Rejected` | `Err` | `vision_used=true` | `detail` ≤32 |
| 13 | `image.vision_timeout` | `VisionError::Timeout` | `Err` | `vision_used=true` | 本 crate 不计时、不重试 |
| 14 | `image.vision_failed` | `VisionError::Failed`，或端口 `confidence > 100` | `Err` | `vision_used=true` | 不透出实现内部错误串 |
| 15 | `image.vision_empty` | 清洗后 `text` 全空白 | `Err` | `vision_used=true` | 与「端口成功但无内容」区分 |

**告警码（`ImageWarningCode`，9 变体）**：`mime_mismatch`、`trailing_bytes`、`file_name_invalid`、`url_invalid`、`exif_orientation_invalid`、`animated`、`confidence_absent`、`vision_detail`（端口告警透传，detail 截断）、`warnings_truncated`。

## 2.5 依赖治理

### 2.5.1 依赖落地清单

> 定稿依据：`IM-Q-01=A`（联网拉取 `image` 并登记）+ `IM-U-11/12=A`（补丁按 MSRV 取最高、`flate2` 优先不动）。本节结论取代 v0.1 的未定稿口径。

| 项 | 值 | 备注 |
| --- | --- | --- |
| crate | `image` | `IM-Q-01=A` 已裁决（v0.2 定稿） |
| 版本写法 | `=0.25.x`（精确，`deny` 要求 `=`） | 补丁号按 `IM-U-11=A`：取**满足 MSRV ≤ 1.89 的最高可用补丁**；联网后 `cargo metadata` + `Cargo.lock` 实测后写死；**本文不臆造具体补丁号** |
| features | `default-features = false`, `features = ["png","jpeg","gif","webp"]` | 关 `rayon`、`default-formats`、`avif`、`tiff`、`bmp`、`exr`、`ico`、`pnm`、`qoi`、`tga`、`hdr`、`dds`、`ff`（`IM-E-47`） |
| 编码能力 | JPEG（q85，RGB8）+ PNG（RGBA8/RGB8） | WebP 只解码；GIF 只解码 |
| 许可证（候选，待核验） | `image` = `MIT OR Apache-2.0` | 传递依赖的 SPDX 必须从 `cargo metadata` 逐条实测，不得抄 spec 附录 F.2 的「待核验」行 |
| MSRV | 需 ≤ `1.89`（实测 `rust-version` 字段） | `IM-U-11=A`：选满足 ≤1.89 的最高补丁；同 minor 无满足补丁才另立裁决（不默认退 `0.24.x`） |
| 白名单 | `scripts/scverify/contracts.py` → `EXTERNAL_DEPENDENCY_WHITELIST`，每条 `owner_task="T-13"`、`kind="direct"/"transitive"` | 条数 = 实测外部包数；**先实测后登记**，多登记一条即 `stale>0`；与 spec §2.3-1 定稿一致 |
| `deny.toml` | **默认不改**；若实测出现 allow 外许可证 → 单包 `[[licenses.exceptions]]` | 不得放宽全局 `allow` 列表；不新增 `bans.deny` |
| `flate2` | **优先保持 `=1.1.1`**（`IM-U-12=A`） | 仅当 `image` 明确要求更高补丁才升级，并同步 T-10 白名单行（跨任务依赖变更，不静默） |
| `CONTRACT_SHA256` | **不受影响**（`IM-Q-01=A` 定稿后仍成立） | `contract_sha256()` 只哈希 `workspace_skeleton/spec.md` §5.2.1-3 表；`sc-parser` 的 workspace 依赖边仍只有 `sc-core`，表不变；白名单是 Python 常量，不进哈希（F-11） |

### 2.5.2 前置命令（必须由用户在有网环境执行）

> `IM-Q-01=A` 定稿后本节命令不变；依赖仍未实际拉取（`IM-G-01`），以下四步是 W1 的唯一入口，沙箱不代执行。

```text
# 1) 依赖预热（二选一，推荐手写精确版本）
cargo add image@0.25.x -p sc-parser --no-default-features --features png,jpeg,gif,webp
#   或直接编辑 crates/sc-parser/Cargo.toml：
#   image = { version = "=0.25.x", default-features = false, features = ["png","jpeg","gif","webp"] }

# 2) 拉取与锁定
cargo fetch

# 3) 取证（依赖树 / 许可证 / MSRV）
cargo tree -p sc-parser
cargo metadata --format-version 1

# 4) 登记白名单（按上一步实测条目逐条写入，owner_task="T-13"）后：
python3 -B scripts/verify_deps.py          # 期望 unlisted=0 stale=0
cargo deny --offline check                 # 期望退出 0
```

### 2.5.3 未拉取时的阻断策略（编译期，不做运行期降级）

| 方案 | 行为 | 结论 |
| --- | --- | --- |
| **A（采用）硬依赖** | `image` 是非可选依赖；未拉取时 `cargo check -p sc-parser --offline` 直接失败（`no matching package named image found` / `failed to load source`），T-13 代码无法进入构建 | **采用**：状态唯一，不存在「能编译但功能静默缺失」的假绿 |
| B feature 开关 | `image` 设为 optional + `#[cfg(feature="image")]`；未启用时返回 `image.vision_unavailable` | 拒绝：会把「依赖缺失」伪装成业务失败码，违反 `IM-E-44` 的可诊断性 |
| C 运行期探测 | 启动时试解码，失败再报 `unsupported_format` | 拒绝：错误码语义被污染，且需要一次无效解码 |

**登记顺序（回滚时同样顺序）**：先加 `Cargo.toml` 依赖 → `cargo fetch` → 实测 → 登记白名单；反向操作会先 `unlisted>0` 再 `stale>0`。回滚顺序相反：先删依赖 → 再删白名单条目。

### 2.5.4 `image` 体积与传递依赖风险

- `image` 关闭默认 features 后仍会拉入 `png`、`zune-jpeg`（或该版本实际 JPEG 后端）、`gif`、`weezl`、`image-webp`、`byteorder-lite`、`flate2`（可能复用既有 `=1.1.1`）；`moxcms` 是否入树取决于 0.25 补丁号，**必须实测**。
- **`flate2` 处置（`IM-U-12=A` 定稿）**：优先保持既有 `flate2 = "=1.1.1"`（T-10，白名单 `owner_task="T-10"`）不动；仅当 `image` 明确要求 `≥ 1.1.2` 才升级，并同步修改 T-10 白名单版本行——属跨任务依赖变更，**不得静默执行**。
- `cargo tree -p sc-parser` 中 `rav1e/ravif/nasm/libheif/libde265/rayon` 必须命中 0（`IM-E-47`）。

## 2.6 测试策略

### 2.6.1 fixture 设计（`.bin` 承载，C-13）

**路径**：`fixtures/images/input/img_<case>.bin`、`fixtures/images/expected/img_<case>.json`、`fixtures/images/REVIEW.md`；**禁止** `.png/.jpg/.jpeg/.webp/.gif`（L6 会红）。

| 组 | 用例（`img_` 前缀） | 数量 | 必含特征 | 金标要点 |
| --- | --- | --- | --- | --- |
| PNG | `png_rgb`、`png_rgba`、`png_palette`、`png_16bit`、`png_interlace` | 5 | 8-bit RGB/RGBA、调色板 + tRNS、16-bit、Adam7 | 解码像素摘要、输出尺寸、16-bit 降位口径、`interlace_supported` |
| JPEG | `jpeg_base`、`jpeg_progressive`、`jpeg_gray` | 3 | 基线/渐进/灰度 | 解码摘要、尺寸、色差容差 |
| EXIF 方向 | `exif_o1` … `exif_o8` | 8 | 四角色块 + `Orientation=1..8` | 四角颜色位置、90°/270° 宽高交换、`orientation_expected` |
| EXIF 异常 | `exif_invalid_zero`、`exif_invalid_nine`、`exif_missing`、`exif_ignore` | 4 | 0 / 9 / 无标签 / Ignore 开关 | 不转正 + 告警；Ignore 与方向 1 一致 |
| WebP | `webp_lossy`、`webp_lossless`、`webp_anim` | 3 | 有损/无损/动画（≥3 帧） | 尺寸、首帧一致、`frame_count` |
| GIF | `gif_static`、`gif_alpha`、`gif_anim` | 3 | 静态/透明/动画 | 首帧一致、`frame_count`、`animated` |
| 负例 | `bad_truncated_png`、`bad_crc_png`、`bomb_png`、`bomb_gif` | 4 | 截断/CRC/解压炸弹（声明 1024×1024、IDAT 解压 > 8 MiB） | `decode_failed` / `too_large_pixels`、峰值上限 |
| 边界/不支持 | `limit_declared_pixels`、`unsupported_bmp`、`unsupported_heic` | 3 | 声明 100000×100000（200 字节）；BMP/HEIC 魔数 | 失败码 + 耗时上限 |
| **合计** | | **33**（≥ spec 要求的 24） | | |

**生成方式（不得用被测实现自证）**：PNG/GIF/JPEG/WebP 的二进制由**一次性本地生成器**（`image` feature 或外部工具）产出，人工核对 `logical_format`/尺寸/四角颜色后提交；生成器**不入 `src/`、不落测试运行期写盘**；`decode_pixel_sha256` 由参考实现产出后人工写入（spec §7.2 第 9 条）。沙箱**不运行**生成器。

### 2.6.2 `im_` 用例清单（不写代码，只登记名称与期望）

| 文件 | 用例名（`im_` 前缀） | 期望 |
| --- | --- | --- |
| `tests/im_preprocess.rs` | `im_format_png_ok` / `im_format_jpeg_ok` / `im_format_webp_ok` / `im_format_gif_ok` | 4/4 成功，`source_format` = 嗅探值 |
| | `im_format_unsupported_bmp` / `_heic` / `_svg` / `_pdf_magic` | 4/4 `image.unsupported_format`；`detail` ≤32 |
| | `im_format_mime_mismatch` / `im_format_trailing_bytes` | 成功 + 对应告警各 1 |
| | `im_scale_no_upscale_800x600` / `_1600x900` | 尺寸不变、`scale=1/1` |
| | `im_scale_4000x3000` / `_4000x2999` / `_3000x4000` / `_1601x1600` / `_5000x1` | `1600×1200` / `1600×1200` / `1200×1600` / `1600×1599` / `1600×1` |
| | `im_scale_area_uniform_8x8` / `im_scale_half_up_rounding` | 四角均色差 ≤2、全图平均 ≤1；取整符合 half-up |
| | `im_exif_o1` … `im_exif_o8` | 8/8 四角位置与金标一致；`stats.exif_orientation_applied` = 1..8 |
| | `im_exif_invalid_zero` / `_nine` / `_missing` / `im_exif_ignore_equals_o1` | 不失败 + 告警 1 次；Ignore 输出 == 方向 1 |
| | `im_alpha_flatten_fully_transparent` / `im_alpha_flatten_half_gray` / `im_alpha_preserve_png` / `im_alpha_preserve_conflict_jpeg` | 全白；`(191,191,191)`±1；alpha 摘要一致；`image.invalid_option` |
| | `im_anim_gif_first_frame` / `im_anim_webp_first_frame` / `im_anim_frame_count` / `im_anim_too_many_frames` | 首帧一致；`frame_count≥2`；`animated` 告警；1001 帧 → `too_many_frames` |
| `tests/im_limits.rs` | `im_limit_bytes_exact` / `im_limit_bytes_plus_one` | 恰好通过 / `image.too_large_bytes` |
| | `im_limit_declared_pixels` | `image.too_large_pixels`，声明 100000×100000 在 10 ms 内拒绝 |
| | `im_limit_bomb_png` / `im_limit_bomb_gif` | 命中失败码、`decode_aborted=true`、峰值 ≤64 MiB |
| | `im_limit_output_bytes` | `image.payload_too_large`，不降质 |
| | `im_limit_mutation_1000`（`#[ignore]`） | 1000 个确定性变异：`panic_count=0 abort_count=0 oom=false` |
| `tests/im_vision.rs` | `im_vision_unavailable` / `im_vision_ok` / `im_vision_calls_once` | `vision_unavailable` + `preprocess_done=true`；成功；`vision_calls=1` |
| | `im_vision_error_unavailable` / `_rejected` / `_timeout` / `_failed` | 4/4 映射正确 |
| | `im_vision_two_ports` / `im_vision_no_global_state` | 两个桩得到不同文本；无静态注册 |
| | `im_vision_empty_text` / `im_vision_text_too_long` / `im_vision_confidence_absent` / `im_vision_confidence_over_100` | 4 个对应码/值 |
| | `im_link_title_from_port` / `_from_file_name` / `_missing` | 3/3 兜底链 |
| | `im_link_paragraph_blocks` / `im_link_block_kinds_closed` / `im_link_into_parse_document` / `im_link_stats_projection` | 只出现 `Paragraph`；块数 = 空行分段数；4/4 字段相等；7 项降级登记 |
| | `im_code_variant_count_15` / `im_code_no_ingest_prefix` / `im_code_no_http_constants` / `im_code_no_partial_output` | 15 变体；`ingest.`/HTTP 常量 0；失败时 blocks 空 |
| | `im_rule_table_present` / `im_rule_no_device_names` | 规则表可读；设备名/站点名 0 |
| | `im_determinism_100` | `sha256` 单一；尺寸恒等；`runs=100` |
| `tests/im_perf.rs` | `im_perf_png_1mp_p95` / `im_perf_jpeg_10mp_p95` / `im_perf_jpeg_24mp_p95` / `im_perf_peak_mem_24mp`（均 `#[ignore]`） | 三 p95 与峰值见 2.7 |

> 计数口径：`cargo test -p sc-parser -- --list | grep -c '^im_'` 得到 T-13 登记数；不修改 T-09 的 115 基线与 T-10 的 `sc4_` 前缀（`IM-E-49`）。

### 2.6.3 沙箱边界（只编译，不运行）

| 阶段 | 允许 | 不允许 |
| --- | --- | --- |
| 依赖未拉取（当前） | 只读 `cargo metadata`（改动前基线）、`python3 -B scripts/verify_deps.py`（现状）、文件级 `grep` | `cargo check`（必然失败）、`cargo test`、fixture 生成 |
| 依赖已拉取（用户执行后） | `cargo check -p sc-parser --offline` 与 `cargo check -p sc-parser --all-targets --offline`（编译期验收） | `cargo test`、`--ignored` 性能、bench、运行期 fixture 写盘 |
| 实现阶段（用户本机） | 由用户执行 `cargo test -p sc-parser im_ --offline` 并把原文回填报告 | 不得由沙箱代跑；不得声称通过 |

**编译期自检建议命令（供用户执行）**：

```text
cargo check -p sc-parser --offline
cargo clippy -p sc-parser --all-targets --offline -- -D warnings
cargo fmt --all -- --check
python3 -B scripts/verify_deps.py
python3 -B scripts/check_repo_hygiene.py
```

## 2.7 性能预算

| 指标 | target（期望） | budget（`IM-E-01`/`IM-E-06`） | 可测口径 |
| --- | --- | --- | --- |
| 1 MP PNG「解码+EXIF+缩放+编码」 | ≤ 40 ms p95 | ≤ 60 ms p95 | `--release`，样本 ≥ 30 次，计时在 `tests/` 内用 `Instant`；不含 fixture 首次读取 |
| 10 MP JPEG | ≤ 170 ms p95 | ≤ 250 ms p95 | 同上；`max_long_edge=1600`、默认选项 |
| 24 MP JPEG | ≤ 550 ms p95 | ≤ 800 ms p95 | 同上 |
| 24 MP 峰值内存（整幅路径） | ≤ 100 MiB | ≤ 144 MiB（`4×24M + 2×20MiB + 8MiB ≈ 144`） | `tests/support` counting allocator：`reset_peak()` → `preprocess()` → `peak_bytes()`；**不含** fixture 字节读入（读入在 reset 之前） |
| 24 MP 峰值内存（流式路径） | ≤ 70 MiB | ≤ 144 MiB | 同上 |
| 声明 100000×100000 拒绝耗时 | ≤ 5 ms | ≤ 10 ms | 解码前判定，`peak_mem < 32 MiB` |
| 解压炸弹 | `decode_aborted=true` | `peak_mem ≤ 64 MiB` | 中止后立即释放缓冲 |

**内存构成（设计口径，写入报告时必须分项）**：输入字节（≤20 MiB）+ 解码像素缓冲（整幅 RGBA8：24 MP = 96 MiB；RGB8 = 72 MiB）+ 目标缓冲（1600×1067×4 ≈ 6.5 MiB）+ 编码输出（≤8 MiB）+ 累加器（流式：目标行 × 目标宽 × 4 × 4 B ≈ 41 MiB；整幅：0）。

> 结论：**整幅路径 + 24 MP 会在「输入 20 MiB」时逼近 144 MiB 上限**（96+20+8+6.5 ≈ 130.5 MiB，留 13.5 MiB 余量）；若 `image` 的解码器额外复制一份源缓冲（RGB8→RGBA8 扩容），则会超。因此 `IM-D-10` 要求缩放前**不保留源 RGB 副本**，并在报告逐项列出峰值构成。**EXIF 5–8（转置）分支（`IM-U-14=A`）**：无法流式，改用整幅缓冲，峰值单独登记 **≤124 MiB**（24 MP RGBA 96 MiB + 输入 20 MiB + 输出 8 MiB ≈ 124 MiB，不含源副本）；1–4 分支仍按 144 MiB 总上限。两条分支的实测峰值必须在报告分列，不得只报一个数。

## 2.8 任务拆解边界（只给工作包骨架，不写 `tasks.md`）

| 包 | 内容 | 依赖 | 完成判据（可验证的静态/编译项） |
| --- | --- | --- | --- |
| W1 | **依赖预热**：`cargo add`/手写 `image` + `cargo fetch` + 白名单登记 | `IM-Q-01=A` 已裁决 + `IM-U-11/12=A`、有网（依赖仍未拉取） | `cargo tree` 记录包清单；`verify_deps` `unlisted=0 stale=0`；`deny` 退出 0 |
| W2 | **规则与公开面**：`rules.rs` `IMAGE_*` 段 + `api_image.rs`（类型/15 码/trait/两入口签名）+ `lib.rs`/`internal/mod.rs`/`documents/mod.rs` 三行声明 | W1 | `cargo check --offline` 通过；`#![deny(missing_docs)]` 无告警 |
| W3 | **解码与头解析**：`decode.rs`（魔数/头/帧数/Limits/解压中止/尾随字节） | W2 | 单测编译通过；无 `unwrap`/`unsafe`/`fs`/`net` |
| W4 | **EXIF + 缩放/alpha/编码**：`exif.rs` + `scale.rs` | W3 | 8 方向矩阵与 half-up 公式可被单测读取 |
| W5 | **端口与编排**：`port.rs` + `mod.rs`（11 步顺序/装配/`into_parse_document`） | W4 | 15 码枚举变体计数 = 15（编译期/单测） |
| W6 | **夹具与金标**：`fixtures/images/**`（33 `.bin` + 33 `.json` + `REVIEW.md`）、`tests/support/imagefix.rs` | W5 | `check_repo_hygiene` `violations=0`；无图片扩展名 |
| W7 | **用例与性能**：`tests/im_*.rs`（按 2.6.2）、`im_perf_*`（`#[ignore]`） | W6 | 由用户本机运行回填；沙箱只编译 |
| W8 | **报告与门禁**：`verify_deps`、`hygiene`、`fmt`、`clippy`、性能四列（实测/target/budget/verdict） | W7 | 全部退出 0 且计数可复核 |

**边界声明**：W1 属「依赖前置」，不由编码代理自动执行（离线不可得，`IM-G-01`）；W6 的二进制生成不在沙箱运行；`tasks.md` 由 `spec-task-agent` 产出，本文件只给上表骨架。

## 2.9 风险与回滚

| # | 风险 | 触发表现 | 缓解（设计侧） | 回滚（逆序、可独立） |
| --- | --- | --- | --- | --- |
| R-1 | 依赖离线不可得（`IM-G-01`） | `cargo add --offline` / `cargo check --offline` 报 `could not be found` | 硬依赖 + 前置命令（2.5.2）；未拉取即阻断（2.5.3 A） | 删 `Cargo.toml` 依赖 → 删 `image` 模块声明 → 删白名单条目（顺序不可反） |
| R-2 | `image` 体积/编译时长 | 测试编译时间显著上升；依赖树出现 avif/rayon | `default-features=false` + 四 feature；`cargo tree` 校验；`multiple-versions=warn` 不阻断 | 回滚需另立 `IM-Q-02` 修订（v0.2 不采用） |
| R-3 | EXIF 方向错（最常见 5–8） | 8 方向四角金标不符、宽高未交换 | 方向矩阵集中登记；先转正后缩放；转置分支独立用例 | 选项 `exif_orientation=Ignore` 作为运行期兜底（不改默认） |
| R-4 | 透明合成暗边 | alpha 边缘色差 > 2 | 预乘空间缩放 + 反预乘 + 白底；专用 alpha fixture | 回滚需另立 `IM-Q-05` 修订（v0.2 不采用） |
| R-5 | 首帧取错 | 动画输出与「首帧单独导出」不符 | `read_image` 首帧语义；帧数只读容器头 | 回滚需另立 `IM-Q-13` 修订（v0.2 不采用） |
| R-6 | `VisionPort` 注入失败/panic | 端口实现 panic 或返回不可用 | 契约文档 + 4 类错误映射；**不捕获端口 panic**（`IM-U-13=A`，不用 `catch_unwind`、不要求 `UnwindSafe`） | 上层改为 `None` 路径（稳定 `vision_unavailable`） |
| R-7 | `flate2` 版本冲突 | `cargo tree` 出现两个 `flate2` 或精确版本冲突 | 优先复用 `=1.1.1`（`IM-U-12=A`）；确需升级则同步 T-10 白名单，不静默 | 回退 `image` 补丁（`IM-U-11=A`） |
| R-8 | 峰值内存超预算 | 24 MP 用例 `peak_mem_mb > 144` | 不保留源副本；流式累加；EXIF 分支单独登记 | 降 `max_pixels` 默认值（需 spec 修订，不得静默） |
| R-9 | 与 T-09 类型冲突（`OutputFormat`/`WarningCode`） | 编译期穷尽 match 失败或语义错 | 独立 `ImageWarningCode` + 转换降级（`IM-U-03=A`）；`OutputFormat::Image` 单变体（`IM-U-04=A`） | 回滚需另立 `IM-E-40` 修订（v0.2 不采用） |

## 2.10 IM-U 裁决定稿（v0.2）

> 用户裁决：`IM-U-01…IM-U-15` **全部采信推荐 A**。下列 15 行为唯一定稿口径；v0.1 的「选项 B/C + 推荐」不再保留，回滚需另立修订（见 §2.9 各 R-*）。
> 编号说明：`IM-U-xx` 是**设计侧问题编号**，与 `IM-D-xx`（设计决策编号）不是同一序列；下表「影响的 `IM-D`」给出本文 v0.2 表内实际命中项（`IM-D-01…24` 编号未增删）。

| 编号 | 裁决 | 影响的 `IM-D` | 影响条款 | 落地要点 |
| --- | --- | --- | --- | --- |
| `IM-U-01` | A | `IM-D-09`（尺寸计算） | `IM-A-04`、spec §5.4.3-1-14c | 以 `IM-E-26`「不放大」为准：`1001×1000 → 1001×1000`；`1601×1600 → 1600×1599`（spec v0.2 已改） |
| `IM-U-02` | A | `IM-D-16`、§2.3.2 字段差异 | spec §6.4-6、`IM-E-12` | `NormalizedImage` 不存 `pixels` 字段，改 `pixel_count()` 派生（`width × height`）；spec v0.2 已同步 |
| `IM-U-03` | A | `IM-D-16`、`IM-D-23` | `IM-E-40`、`IM-A-10` | 独立 `ImageWarningCode`（9 变体）；转换时降级 `WarningCode::Other` + `detail="img:<code>"`，完整码留在原对象 |
| `IM-U-04` | A | `IM-D-16` | `IM-E-40`、`api_documents.rs` | 新增 `OutputFormat::Image`（4 处内部构造、0 处 crate 外使用；无 `#[non_exhaustive]`，仅注释提及主版本变更） |
| `IM-U-05` | A | `IM-D-16`、§2.3.2 登记表 | `IM-A-10`、spec §6.7 | `ImageStats` 与 `Stats` 并列；转换只真实回填 4 基线字段 + `format=Image`，7 组（17 字段）丢失逐组登记 |
| `IM-U-06` | A | `IM-D-18` | `IM-E-17`、`IM-E-12` | 不提供「复用已归一化载荷」入口（无 `extract_normalized`）；`extract` 只收原始字节，统计完整 |
| `IM-U-07` | A | `IM-D-20`、§2.3.2 字段差异 | `IM-E-36`、spec §6.6-10/§6.7 | `ImageStats`/`ImagePartialStats` 各加 `preprocess_done: bool`（可选、默认 `false`），用于表达「预处理已完成但取文失败」 |
| `IM-U-08` | A | `IM-D-18` | `IM-E-12`、`api.rs:20` | 独立 `ImageOptions` + 独立入口；`ParseOptions` 0 改动（无 `#[non_exhaustive]`，加字段即编译期破坏） |
| `IM-U-09` | A | `IM-D-19` | `IM-E-49`、`IM-A-07` | 不改 `format::dispatch`/`pipeline::parse`；PNG/JPEG 仍走 `parse.no_content`（detail `unsupported_format`） |
| `IM-U-10` | A | `IM-D-03`、`IM-D-05` | spec §6.8-2/3、`IM-G-09` | Adam7 交错由解码器原生支持、不新增失败码；PNG 16-bit 取高字节降 8-bit；实现期在报告登记口径 |
| `IM-U-11` | A | `IM-D-02`、§2.5.1 | `IM-E-13`、`IM-E-46` | `image` 补丁取满足 MSRV 1.89 的最高可用；`cargo metadata`+`Cargo.lock` 双证据后写死 `=0.25.z` |
| `IM-U-12` | A | `IM-D-01`、§2.5.4 | `IM-E-46`、T-10 白名单 | 优先不动既有 `flate2 =1.1.1`；确需升级才同步 T-10 白名单版本（跨任务、不静默） |
| `IM-U-13` | A | `IM-D-17`、R-6 | `IM-E-39` | 端口 panic 不捕获：无 `catch_unwind`、不映射 `vision_failed`、不要求 `UnwindSafe` |
| `IM-U-14` | A | `IM-D-07`、`IM-D-10`、§2.7 | `IM-E-06`、`IM-A-13` | EXIF 5–8 用整幅转置，峰值单独登记 ≤124 MiB；1–4 走流式，总上限 144 MiB |
| `IM-U-15` | A | `IM-D-06`、`IM-G-09` | spec §5.3-9 | EXIF 仅读 JPEG `APP1`；PNG `eXIf`/WebP `EXIF` 不读，作为缺口登记，不得声称四格式方向全支持 |

**定稿后的残留缺口（如实登记，不算通过）**

1. `image` 依赖尚未实际拉取（`IM-G-01`）；`Cargo.toml`/`Cargo.lock`/白名单条目均为 0 改动，`unlisted/stale` 未取证。
2. `image` 具体补丁号、传递依赖清单、SPDX、`rust-version` 均未实测；`moxcms`/`flate2` 是否入树未知（`IM-U-11/12=A` 的结论依赖实测，实测前不得宣称已满足）。
3. 19 个 `IM-G-*` 缺口与 33 个 fixture 全部未生成；`im_*` 用例 0 条存在，任何「通过」声明都不成立。
4. `ImageStats` 7 组丢失是**设计取舍**而非缺陷修复；上层若需 `out_*`/`source_format`，只能读 `ImageDocument.stats`。
5. `OutputFormat::Image` 是 T-09 类型的**新增变体**（主版本语义变更）；T-09 的穷尽 `match` 若在 crate 外存在，需由该调用方补齐分支（本仓库内实测 0 处外部使用）。