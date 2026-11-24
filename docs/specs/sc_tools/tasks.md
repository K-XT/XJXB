# T-14 任务清单（`source_ingest` / `source_parse` / `image_understand`）

> 输入：`docs/specs/sc_tools/spec.md`（48 `TL-E` / 12 `TL-A` / 15 `TL-Q` 全采信推荐 / 12 `TL-G`）、`docs/specs/sc_tools/design.md`（820 行；`D-1…D-6` 默认）。
> 只读上游：`sc_image/{spec,design,report}.md`、`sc_parser/spec.md`、`sc_parser_docs/spec.md`、`sc_ingest/spec.md`、`workspace_skeleton/spec.md`、`docs/{project-overview,architecture,development,todo}.md`。
> 本文只做**任务规划**：不写实现代码、不改 `spec.md`/`design.md`、不改任何上游文档与既有 crate。
> 规模：**5 组 / 24 步 / ≤260 行**；`src 592≤600`、`tests 498≤500`、用例 **33**（12/7/6/6/2）。

## 0. 执行口径

### 0.1 允许 / 禁止改动

| 类别 | 路径 | 约束 |
| --- | --- | --- |
| 允许新增 | `src/{contract,rules,validate,map,ingest_reg,delegate}.rs`、`tests/{support/mod.rs,tl_contract,tl_ingest,tl_parse,tl_image,tl_perf}.rs` | 行数见 0.2 |
| 允许改写 | `src/lib.rs` | 保留原 3 行 `//!`（职责 / 组件 / 本 crate 不做）；≤32 行 |
| 允许单点改 | `scripts/check_repo_hygiene.py` **第 17 行** | 仅差集字面量追加 `"sc-tools"`；`ENTRY_MAX_LINES`/`BUSINESS_KEYWORDS`/函数体不动 |
| 允许新增 | `docs/specs/sc_tools/report.md` | 组 5 验收报告 |
| 允许回填 | `docs/todo.md` **第 69 行** | 仅状态与进度列 |
| 禁止 | `src/bin/gen_docs.rs`、`crates/sc-tools/Cargo.toml`、`Cargo.lock`、根 `Cargo.toml` | `gen_docs` 29 行不改；5 条内部边、0 外部包 |
| 禁止 | `scripts/scverify/contracts.py`、`docs/specs/workspace_skeleton/**`、本目录 `spec.md`/`design.md`、`fixtures/**`、其它 crate | 白名单无 `T-14` 条目；`CONTRACT_SHA256` 不变；发现冲突只登记 |
| 禁止引入 | `serde`/`serde_json`/`sha2`/`thiserror`/`tracing`/`reqwest`/`tempfile` | 含 dev-dependencies |

### 0.2 预算（硬）

- **`src` 592 ≤ 600**：`lib 32 + contract 150 + rules 70 + validate 115 + map 110 + ingest_reg 60 + delegate 55`；不含 `bin/gen_docs.rs`；单文件 ≤200。
- **`tests` 498 ≤ 500**：`support 95 + tl_contract 125 + tl_ingest 85 + tl_parse 85 + tl_image 80 + tl_perf 28`。
- **用例 33 = 12/7/6/6/2**：全部 `tl_` 前缀；`tl_perf` 2 例 `#[ignore]`，仅 `--release` 手工执行。

### 0.3 固化口径（6 条，唯一表）

| 项 | 口径 |
| --- | --- |
| `invoke` 形参 | `invoke(args: ToolArgs<'_>, limits: ObservationLimits)`，**无 `ToolName` 形参**；未知名只由 `ToolName::from_name` 覆盖 |
| `source_truncated` | **只在 `ToolStats`**；`ToolResult` 固定 9 字段 |
| 参数码 | 按域借用：`source_ingest`/`source_parse` → `parse.invalid_option`；`image_understand` → `image.invalid_option`；`source=Tool` + `field` |
| `parseable` | `SourceRegistration.parseable` 恒 `None`，不做字符串匹配、不嗅探 |
| 载荷 | `SourcePayload::{Html, Bytes}` 均接受，同 5,242,880 B 上限 |
| p95 | 只打印实测，用例内**不硬断言** ≤5 ms |

### 0.4 组链、中间态与门

1. 组链固定：组 0 → 组 1 → 组 2 → 组 3 → 组 4 → 组 5，不跳组、不并行改写同一文件。
2. 组 1–3 **每个写码步骤**以 `cargo check -p sc-tools --all-targets` 退出 0 为门；`mod` 随文件所属组追加（组 1：`contract`/`rules`；组 2：`validate`/`map`/`ingest_reg`；组 3：`delegate` + 三入口 `pub use`）。
3. 组 1–4 `check_repo_hygiene` **预期红**（`lib.rs` >15 行且含 `pub use`），不据此判失败、不提前改脚本；组 5.1 单点修订后回绿（`checked` 7→6）。
4. 组 2–3 `dead_code` **预期存在**（`validate`/`map`/`ingest_reg` 未接线），组 3.3 后 `never used=0`；不得用 `#[allow(dead_code)]` 掩盖。

## 1. 组 0 · 前置只读（1 步）

组判据：三条基线命令输出与卡内一致并记入执行记录；0 行改动。

### 0.1 基线只读核对（0 行改动）
- 文件 / 上限：只读 `docs/specs/sc_tools/{spec,design}.md`、`crates/sc-tools/{src/lib.rs,src/bin/gen_docs.rs,Cargo.toml}`、`scripts/{check_repo_hygiene.py,scverify/contracts.py}`、`fixtures/images`、`docs/todo.md`；0 行。
- 职责：锁定 HEAD/工作区/文档 sha256、入口 3 行、`gen_docs` 29 行、5 条内部边 0 外部包、`tests/` 不存在、白名单 115/成员 9/允许边 21、骨架期集合第 17 行为 7 项含 `sc-tools`、图片夹具仅 `README.md`。
- 关键签名：无（本次不写代码）。
- 验证命令：`git log --oneline -3`；`git status --short`；`shasum -a 256 docs/specs/sc_tools/spec.md docs/specs/sc_tools/design.md`；`wc -l crates/sc-tools/src/lib.rs crates/sc-tools/src/bin/gen_docs.rs`；`sed -n '15,18p' scripts/check_repo_hygiene.py`；`ls fixtures/images`；`grep -c 'T-14' scripts/scverify/contracts.py`。
- 判据：HEAD `e455add`（或用户确认的等价基线）；`lib.rs=3`、`gen_docs.rs=29`；白名单 115、成员 9、边 21、`T-14` 命中 0；第 17 行 7 项含 `sc-tools`、`ENTRY_MAX_LINES=15`；`fixtures/images` 仅 `README.md`；`tests/` 不存在。

## 2. 组 1 · contract + rules + lib（4 步）

依赖组 0；预算 252（150+70+32）；组判据：四步各自 `cargo check` 退出 0，`src` ≤252，`src` 内 `impl VisionPort for`=0。
### 1.1 `src/rules.rs`（新增，≤70 行）
- 文件 / 上限：`crates/sc-tools/src/rules.rs`；≤70（单文件硬上限 200）。
- 职责：单点规则表——三工具名、默认 limits、载荷/长度上限、参数借用码、登记结果码、`OutputFormat` 5 臂与 `WarningCode` **24 臂**投影。
- 关键签名：`pub fn tool_names() -> [&'static str; 3]`；`pub fn output_format_str(OutputFormat) -> &'static str`；`pub fn warning_code_str(WarningCode) -> &'static str`；常量 `DEFAULT_MAX_OBSERVATION_CHARS=20_000`、`DEFAULT_MAX_OBSERVATION_BLOCKS=200`、`LIMITS_MAX_CHARS=10_000_000`、`LIMITS_MAX_BLOCKS=10_000`、`MAX_SOURCE_PAYLOAD_BYTES=5_242_880`、`URL_MAX_CHARS=2_048`、`CONTENT_TYPE_MAX_CHARS=128`、`FORMAT_HINT_MAX_CHARS=255`、`FILE_NAME_MAX_CHARS=255`、`SOURCE_URL_MAX_CHARS=2_048`、`DECLARED_MIME_MAX_CHARS=128`、`LOCALE_HINT_MAX_CHARS=64`、`PARAM_CODE_PARSE="parse.invalid_option"`、`PARAM_CODE_IMAGE="image.invalid_option"`、`REGISTERED_CODE="registered"`。
- 验证命令：`wc -l crates/sc-tools/src/rules.rs`；`grep -c 'WarningCode::' …/rules.rs`；`grep -c 'OutputFormat::' …/rules.rs`；`grep -oE 'source_ingest|source_parse|image_understand' …/rules.rs | sort | uniq -c`；`cargo check -p sc-tools --all-targets`。
- 判据：≤70；`WarningCode::` **24**（D-7：上游 `WarningCode` 无 `as_str()`，此处为唯一投影点，不复制枚举）、`OutputFormat::` **5**；三工具名各 1；时钟/序列化关键字 0；无站点/设备/模型名硬编码；check 退出 0。
### 1.2 `src/contract.rs`（新增，≤150 行）
- 文件 / 上限：`crates/sc-tools/src/contract.rs`；≤150（单文件硬上限 200）。
- 职责：公开类型与常量；`ToolOutcome` 类型层互斥；`ToolResult` 9 字段、`ToolStats` 15 字段（含 `source_truncated`）、`SourceRegistration` 7 字段。
- 关键签名：`pub enum ToolName`（`from_name(&str) -> Result<Self, ToolError>`、`as_str(self) -> &'static str`）、`pub enum ToolArgs<'a>`、`pub struct SourceIngestArgs<'a>`、`pub struct SourceParseArgs<'a>`、`pub struct ImageUnderstandArgs<'a>`、`pub enum SourcePayload<'a>{Html,Bytes}`、`pub struct ObservationLimits`（`Default`=20_000/200，引 `rules` 常量）、`pub enum ToolOutcome`、`pub struct ToolResult`、`pub struct ToolError`（手写 `Display`/`Error`）、`pub enum ToolErrorSource{Parse,Image,Tool}`、`pub struct ToolStats`、`pub struct ToolWarning`、`pub struct SourceRegistration`、`pub const TOOL_CONTRACT_VERSION: u32 = 1`。
- 验证命令：`wc -l …/contract.rs`；`grep -nE 'pub struct|pub enum|pub const|pub fn' …/contract.rs`；`grep -n 'source_truncated' …/contract.rs`；`grep -nE 'idempotency_key|serde|sha2' …/contract.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：≤150；公开项 ≥17 且每个 `///` 写明「副作用 / 幂等 / 失败是否已产生部分输出 / 是否持有全局状态」；`ToolResult` 恰 9、`ToolStats` 恰 15；`source_truncated` 只在 `ToolStats`；`idempotency_key`/serde/sha2 命中 0；check 退出 0。
### 1.3 `src/lib.rs` 首次接线（改写，≤32 行）
- 文件 / 上限：`crates/sc-tools/src/lib.rs`；≤32（本步约 20）。
- 职责：保留原 3 行 `//!` 原文；追加 `mod contract; mod rules;` 与 `pub use contract::{…}; pub use rules::{DEFAULT_MAX_OBSERVATION_CHARS, DEFAULT_MAX_OBSERVATION_BLOCKS};`；不启用 `#![deny(missing_docs)]`；不提前声明后续模块。
- 关键签名：本步只导出类型与两个默认常量、`TOOL_CONTRACT_VERSION`；三工具入口留给组 3 收口。
- 验证命令：`wc -l crates/sc-tools/src/lib.rs`；`grep -n '^//! ' …/lib.rs`；`grep -n '^mod \|^pub use ' …/lib.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：前 3 行与基线逐字节相同；≤32；`mod contract`/`mod rules` 各 1；`mod validate|map|ingest_reg|delegate` 命中 0；check 退出 0。
### 1.4 组 1 编译门
- 文件 / 上限：`crates/sc-tools/src/{lib,contract,rules}.rs`；`src` 累计 ≤252。
- 职责：确认公开面自洽并做静态检索。
- 关键签名：无新增。
- 验证命令：`cargo check -p sc-tools --all-targets`；`wc -l crates/sc-tools/src/{lib,contract,rules}.rs | tail -1`；`grep -rn 'impl VisionPort for' crates/sc-tools/src`；`grep -rnE 'std::net|std::fs|Instant::now|unwrap\(|expect\(|panic!' crates/sc-tools/src`。
- 判据：check 退出 0；≤252；`impl VisionPort for`/网络/写盘/时钟/失败面检索均 0 行（`unwrap` 等无例外）；`check_repo_hygiene` 预期红（0.4-3），不计失败。

## 3. 组 2 · validate + map + ingest_reg（5 步）

依赖组 1；预算 285（115+110+60）；组判据：五步各自 `cargo check` 退出 0，`src` 累计 ≤537，截断原语唯一，无字节下标切片。
### 2.1 `src/validate.rs`（新增，≤115 行）
- 文件 / 上限：`crates/sc-tools/src/validate.rs`；≤115。
- 职责：三工具字段级校验 + 固定短路顺序；公共前置 P-1…P-3 由 `delegate`/`invoke` 调用本模块的 `validate_limits`。
- 关键签名：`pub fn validate_limits(&ObservationLimits) -> Result<(), ToolError>`；`pub fn validate_source_ingest(&SourceIngestArgs<'_>) -> Result<(), ToolError>`（I-1…I-6）；`pub fn validate_source_parse(&SourceParseArgs<'_>) -> Result<(), ToolError>`（S-1…S-2）；`pub fn validate_image_understand(&ImageUnderstandArgs<'_>) -> Result<(), ToolError>`（G-1…G-6）。
- 验证命令：`wc -l …/validate.rs`；`grep -c 'fn validate_' …/validate.rs`；`grep -nE 'data:|base64:|http://|https://|file://' …/validate.rs`；`grep -nE '89 50 4E 47|%PDF-|max_input_bytes|\.validate\(\)' …/validate.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：4 个 `validate_` 函数；5 个文本前缀字面量各 1（仅**字符串形态**拒绝，不读魔数、不判格式）；魔数/上游阈值/`ParseOptions::validate` 命中 0（不复制上游判定）；不写「`html` 与 `bytes` 同时提供」运行期分支（类型层不存在，近似用空载荷覆盖）；失败一律 `source=Tool` + 域内借用码 + `field`；`X-Ingest-Token`/`Host`/`Origin` 命中 0；无 `unwrap`/`expect`/`panic!`；check 退出 0。
### 2.2 `src/map.rs`（新增，≤110 行）
- 文件 / 上限：`crates/sc-tools/src/map.rs`；≤110。
- 职责：UTF-8 安全截断、告警/统计只读投影、`ParseDocument`/`ImageDocument` → `ToolResult`；不改写上游产物。
- 关键签名：`pub fn truncate_text(&str, usize) -> (String, bool)`；`pub fn truncate_blocks(Vec<Block>, usize) -> (Vec<Block>, bool)`；`pub fn clamp_32(Option<&str>) -> Option<String>`；`pub fn map_parse(ParseDocument, ObservationLimits) -> ToolResult`；`pub fn map_image(ImageDocument, ObservationLimits) -> ToolResult`；内部 `project_parse_stats`/`project_image_stats`/`project_parse_warnings`/`project_image_warnings`。
- 验证命令：`grep -n 'char_indices().nth' …/map.rs`；`grep -nE '&text\[\.\.|as_bytes\(\)\[|String::truncate|text\.truncate' …/map.rs`；`grep -n 'source_truncated' …/map.rs`；`grep -nE 'sort|HashMap|format!\(|WarningCode::|count' …/map.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：`char_indices().nth` 恰 1 处，无字节下标/`String::truncate`；`source_truncated` 只出现在 `ToolStats` 构造；告警码只调 `rules::warning_code_str`（D-7，不复制 `WarningCode` 枚举），`ImageWarning.code.as_str()` 直用；`api::Warning.count` **不投影**（D-8，只留 `code`/`detail`）；`sort`/`HashMap`/`format!` 命中 0；`truncated = text_truncated || blocks_truncated`；图片 `format=Some("image")`；块类不新增；9/15 字段齐备；`delegate_calls=1`；check 退出 0。
### 2.3 `src/ingest_reg.rs`（新增，≤60 行）
- 文件 / 上限：`crates/sc-tools/src/ingest_reg.rs`；≤60。
- 职责：`source_ingest` 登记映射（长度/类型/提示/可解析性/告警）+ 一次登记观测计数；无委派。
- 关键签名：`pub fn register(args: SourceIngestArgs<'_>, limits: ObservationLimits) -> ToolResult`。
- 验证命令：`wc -l …/ingest_reg.rs`；`grep -n 'parseable: None' …/ingest_reg.rs`；`grep -nE 'delegate_calls: 0|format: None|source_truncated: None' …/ingest_reg.rs`；`grep -nE 'Ulid|content_hash|db\.|redb|SourceId|bind|listen|TcpListener|ingest\.' …/ingest_reg.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：≤60；`url_chars`（trim 后 `chars().count()`）、`payload_bytes`、`content_type_len`、`format_hint_len`、`parseable=None`、`warning_count=0`、`result_code=REGISTERED_CODE` 共 7 字段；`blocks/text/metadata/confidence=None`；`truncated=false`；`delegate_calls=0`；ID/hash/DB/监听/`ingest.` 命中 0；观测字段不含 URL 全文与正文；check 退出 0。
### 2.4 `src/lib.rs` 二次接线（≤32 行）
- 文件 / 上限：`crates/sc-tools/src/lib.rs`；≤32。
- 职责：追加 `mod validate; mod map; mod ingest_reg;`；暂不 `pub use` 内部函数（入口由组 3 的 `delegate` 统一导出）。
- 关键签名：无新增公开入口；仅三条 `mod` 声明。
- 验证命令：`grep -n '^mod ' crates/sc-tools/src/lib.rs`；`wc -l crates/sc-tools/src/lib.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：三个 `mod` 各 1；`mod delegate` 仍 0；lib ≤32；check 退出 0；`dead_code` 可存在（组 3.3 消失）；hygiene 仍预期红。
### 2.5 组 2 编译门
- 文件 / 上限：`crates/sc-tools/src/{validate,map,ingest_reg}.rs` + `lib.rs`；`src` 累计 ≤537。
- 职责：编译并检索截断/确定性/禁用关键字。
- 关键签名：无新增。
- 验证命令：`cargo check -p sc-tools --all-targets`；`wc -l crates/sc-tools/src/{lib,contract,rules,validate,map,ingest_reg}.rs | tail -1`；`grep -n 'source_truncated' crates/sc-tools/src`；`grep -nE 'sort|HashMap|Instant|std::fs|std::net' crates/sc-tools/src/map.rs crates/sc-tools/src/ingest_reg.rs`。
- 判据：check 退出 0；≤537；`source_truncated` 仅 `contract.rs`（定义）与 `map.rs`（构造）两处；检索 0 行；`dead_code` 可存在。

## 4. 组 3 · delegate + invoke + 编译闭合（3 步）

依赖组 2；预算 55；组判据：每步 `cargo check` 退出 0，委派点恰 3，`src` ≤592，`never used=0`。
### 3.1 `src/delegate.rs` 两个委派（新增，≤40 行）
- 文件 / 上限：`crates/sc-tools/src/delegate.rs`；本步 ≤40（合计 ≤55）。
- 职责：`source_parse` 委派 `pipeline::parse`、`image_understand` 委派 `api_image::extract`，各恰 1 次；错误码逐字透传 + `source` 标注 + `detail` 压 32。
- 关键签名：`pub fn source_parse(args: SourceParseArgs<'_>, limits: ObservationLimits) -> ToolOutcome`；`pub fn image_understand(args: ImageUnderstandArgs<'_>, limits: ObservationLimits) -> ToolOutcome`。
- 验证命令：`grep -c 'pipeline::parse' …/delegate.rs`；`grep -c 'api_image::extract' …/delegate.rs`；`grep -nE 'api_documents::|internal::|parse_observed|api_image::preprocess|impl VisionPort for' …/delegate.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：`pipeline::parse`=1、`api_image::extract`=1；禁用引用均 0；`options` 缺省走 `ParseOptions::default()`/`ImageOptions::default()`（owned `clone()` 一次可接受），`meta` 以 `&args.meta` 传入，`vision_port` 原样透传不缓存；失败 `ToolError{code: code.as_str(), source: Parse|Image, detail: clamp_32(...), field: None, limit: None}`；失败路径不构造 `ToolStats`——`preprocess_done` 由直调 `extract` 的 `ImageFailure.stats` 取证（D-9，报告注明）；check 退出 0。
### 3.2 `source_ingest` + `invoke` + `lib.rs` 收口（≤55 / ≤32）
- 文件 / 上限：`src/delegate.rs`（合计 ≤55）、`src/lib.rs`（≤32）。
- 职责：`source_ingest` 先 `validate_source_ingest` 通过后调 `ingest_reg::register`；`invoke` 按 `ToolArgs` 三变体直接分派；`lib.rs` 导出三入口 + `invoke`。
- 关键签名：`pub fn source_ingest(args: SourceIngestArgs<'_>, limits: ObservationLimits) -> ToolOutcome`；`pub fn invoke(args: ToolArgs<'_>, limits: ObservationLimits) -> ToolOutcome`；`lib.rs` 追加 `pub use delegate::{source_ingest, source_parse, image_understand, invoke};`。
- 验证命令：`grep -n 'fn invoke' -A 10 …/delegate.rs`；`grep -n 'ToolName' …/delegate.rs`；`grep -nE 'retry|sleep|Instant::now|unreachable!|panic!' …/delegate.rs`；`grep -n 'pub use delegate' …/lib.rs`；`cargo check -p sc-tools --all-targets`。
- 判据：`invoke` 恰 3 分支、**无 `ToolName` 形参**、无 `unreachable!`；`source_ingest` 校验失败即返回、通过则 `delegate_calls=0`；无重试/计时；`lib.rs` ≤32 且三入口 + `invoke` 均 `pub use`；check 退出 0。
### 3.3 组 3 编译闭合
- 文件 / 上限：`crates/sc-tools/src/**`；`src` 合计 ≤592。
- 职责：全量编译 + 失败面/死代码/端口检索，确认接线完整。
- 关键签名：无新增。
- 验证命令：`cargo check -p sc-tools --all-targets`；`cargo check -p sc-tools --all-targets 2>&1 | grep -c 'never used'`；`grep -rnE 'unwrap\(|expect\(|panic!|unreachable!|unimplemented!' crates/sc-tools/src`；`grep -rn 'impl VisionPort for' crates/sc-tools/src`；`wc -l crates/sc-tools/src/{lib,contract,rules,validate,map,ingest_reg,delegate}.rs | tail -1`。
- 判据：check 退出 0；`never used`=0；失败面检索 0；`impl VisionPort for`=0；`src` ≤592；hygiene 仍预期红（0.4-3）。

## 5. 组 4 · 测试支撑与 33 例（6 步）

依赖组 3；预算 498 / 33 例；组判据：`cargo test -p sc-tools --no-run` 退出 0，31 passed / 0 failed / 2 ignored，`--list` 33，`tests` ≤498。
### 4.1 `tests/support/mod.rs`（新增，≤95 行）
- 文件 / 上限：`crates/sc-tools/tests/support/mod.rs`；≤95。
- 职责：fixture 定位（`CARGO_MANIFEST_DIR` + `../..`）、最小样本常量（1×1 PNG、BMP/WEBP 魔数、17 字节占位、8 MiB HTML 构造器）、`MockVisionPort`（`AtomicUsize` 计数 + 成功/`VisionError` 两模式）、`debug_digest(&ToolOutcome) -> String`、`count_*` 辅助。
- 关键签名：`pub fn fixtures_root() -> PathBuf`；`pub fn read_fixture(rel: &str) -> Vec<u8>`；`pub struct MockVisionPort`；`impl VisionPort for MockVisionPort`（**仅在 tests**）；`pub fn debug_digest(&ToolOutcome) -> String`。
- 验证命令：`grep -c 'impl VisionPort for' crates/sc-tools/tests/support/mod.rs`；`grep -nE 'tempfile|std::fs::write|File::create|TcpStream|reqwest' crates/sc-tools/tests`；`cargo test -p sc-tools --no-run`。
- 判据：`impl VisionPort for` 恰 1（只在 tests，`src` 为 0）；写盘/网络关键字 0；`VisionPort: Send + Sync` 由 `AtomicUsize` 满足；`std::fs::read` 属读，允许；编译通过。
### 4.2 `tests/tl_contract.rs`（新增，≤125 行 / 12 例）
- 文件 / 上限：`crates/sc-tools/tests/tl_contract.rs`；≤125 / 12。
- 职责：通用契约用例 `tl_contract_tool_name_closed`、`_contract_version`、`_limits_chars_bounds`、`_limits_blocks_bounds`、`_param_rejection_no_delegate`、`_determinism_runs_100`、`_concurrency_8_threads`、`_detail_redacted_32`、`_truncate_utf8_three_groups`、`_no_ingest_namespace`、`_delegate_calls_accounting`、`_err_has_no_body`。
- 关键签名：`#[test] fn tl_contract_*(…)`；断言辅助用 `support::debug_digest`。
- 验证命令：`cargo test -p sc-tools --offline --test tl_contract`；`cargo test -p sc-tools --offline --test tl_contract -- --list | grep -c '^tl_contract_'`。
- 判据：12 passed / 0 failed；未知名 `field="tool"`/`code="parse.invalid_option"`/`source=Tool`；`TOOL_CONTRACT_VERSION==1`；`limits` 0 与上界+1 被拒；≥10 组越界 `delegate_calls=0`；100 次 `Debug` 逐字节相同（`runs=100 identical=true`，不引 sha2/不自写 sha256）；8 线程 `panic_count=0` 且与串行一致；500 字符 detail → ≤33 码位；中文/emoji/组合符 3 组截断后合法；结果无 `ingest.`；`Err` 不含 `blocks/text/metadata`；9/15 字段。
### 4.3 `tests/tl_ingest.rs`（新增，≤85 行 / 7 例）
- 文件 / 上限：`crates/sc-tools/tests/tl_ingest.rs`；≤85 / 7。
- 职责：`tl_ingest_url_missing_or_blank`、`_url_control_chars`、`_url_too_long`、`_payload_blank`、`_payload_limit_boundary`、`_registration_fields_closed`、`_repeat_no_dedup`。
- 关键签名：`#[test] fn tl_ingest_*(…)`；空载荷近似「缺载荷」（类型层不可构造，注释注明）。
- 验证命令：`cargo test -p sc-tools --offline --test tl_ingest`；`cargo test -p sc-tools --offline --test tl_ingest -- --list | grep -c '^tl_ingest_'`。
- 判据：7 passed / 0 failed；6 类非法（空 url、trim 后空、控制字符、2,049、空载荷、超限）均 `parse.invalid_option` + `source=Tool` + 字段名；5,242,880 恰好通过、+1 拒绝且 `limit=Some(5_242_880)`；登记 7 字段、`parseable==None`、`format==None`、无 ID/hash；`delegate_calls==0`；两次登记独立且计数 2；`content_type=129`/`format_hint=256` 并入字段封闭例；不写 fixture。
### 4.4 `tests/tl_parse.rs`（新增，≤85 行 / 6 例）
- 文件 / 上限：`crates/sc-tools/tests/tl_parse.rs`；≤85 / 6。
- 职责：`tl_parse_four_formats_single_entry`、`_failure_codes_passthrough`、`_options_default_equivalence`、`_options_explicit_passthrough`、`_document_mapping_fields`、`_text_blocks_truncation`。
- 关键签名：`#[test] fn tl_parse_*(…)`；样本 `fixtures/web/tech_blog.html`、`fixtures/docs/rt03/{paper_two_column.pdf,course_notes.docx,notes.md}`、`fixtures/web/wechat_long.html`。
- 验证命令：`cargo test -p sc-tools --offline --test tl_parse`；`cargo test -p sc-tools --offline --test tl_parse -- --list | grep -c '^tl_parse_'`。
- 判据：6 passed / 0 failed；4 格式 **4/4** 同入口（`delegate_calls==1`，无格式分支）；9 个 `parse.*` 码 **9/9** 逐字透传、`source=Parse`、`partial_on_fail=0`；`options=None` 与 `Some(&default())` 的 `Debug` 相等（`option_variance=0`）；显式非默认选项与直调 `pipeline::parse` 逐字节等价（`transform_loss=0`）；`ToolStats.source_truncated=Some(doc.stats.truncated)`；`max_chars=1000` → `text_truncated=true`、`chars_out=1000`、`truncated=true`；不比对 `expected/*.json`、不写 fixture。
### 4.5 `tests/tl_image.rs`（新增，≤80 行 / 6 例）
- 文件 / 上限：`crates/sc-tools/tests/tl_image.rs`；≤80 / 6。
- 职责：`tl_image_invalid_shapes_five`、`_port_none_unavailable`、`_failure_codes_sampled`、`_mock_port_mapping`、`_options_not_clamped`、`_meta_field_validation`。
- 关键签名：`#[test] fn tl_image_*(…)`；`ImageOptions{max_input_bytes:16}` + 17 字节；`MockVisionPort` 成功/失败两模式。
- 验证命令：`cargo test -p sc-tools --offline --test tl_image`；`cargo test -p sc-tools --offline --test tl_image -- --list | grep -c '^tl_image_'`。
- 判据：6 passed / 0 failed；5 类非法形态 **5/5**、`delegate_calls=0`；`port=None` → `image.vision_unavailable`（直调 `extract` 另断言 `ImageFailure.stats.preprocess_done=true`，D-9；工具层只断言码）；8 码抽样逐字透传、`source=Image`；`MockVisionPort` 成功 → `vision_calls==1`、六字段齐备、`vision_used/preprocess_done=Some(true)`；17 字节 + 16 B 上限 → `too_large_bytes`（证明不夹取选项）；`file_name` 含 `\`、`source_url` 超长、`declared_mime=129`、`locale_hint=65` → `image.invalid_option` + 字段名；报告记「图片金标未验证」；`src` 内 `impl VisionPort for`=0。
### 4.6 `tests/tl_perf.rs`（新增，≤28 行 / 2 例）+ 组 4 全量门
- 文件 / 上限：`crates/sc-tools/tests/tl_perf.rs`；≤28 / 2；`tests` 累计 ≤498。
- 职责：`tl_perf_tool_overhead_p95`（`#[ignore]`，N=200，打印 `tool_overhead_p95_ms`，**不硬断言** ≤5 ms）；`tl_perf_no_second_buffer`（`#[ignore]`，8 MiB HTML 一次，断言 `input_bytes==8_388_608` 且不 OOM，不采样子进程 RSS）。
- 关键签名：`#[test] #[ignore] fn tl_perf_*(…)`；`Instant` 仅出现在 tests。
- 验证命令：`cargo test -p sc-tools --no-run`；`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^tl_'`；`wc -l crates/sc-tools/tests/{support/mod.rs,tl_contract.rs,tl_ingest.rs,tl_parse.rs,tl_image.rs,tl_perf.rs} | tail -1`。
- 判据：`--no-run` 退出 0；**31 passed / 0 failed / 2 ignored**；`--list` **33**；`tests` ≤498；`--list` 中 2 例标 `ignored`；既有 `sc4_`/`si_`/`im_` 计数不减（与组 0 基线相等）；fixture 无新增。

## 6. 组 5 · 门禁、验收与报告（5 步）

依赖组 4；预算脚本 **1 行**，`src`/`tests` 不变（592/498），报告约 120 行（不占代码预算）；组判据：G-01…G-11 + A-01…A-03 全满足，`checked` 7→6。
### 5.1 单点修订 `scripts/check_repo_hygiene.py`（第 17 行）
- 文件 / 上限：`scripts/check_repo_hygiene.py`；1 行改动。
- 职责：第 17 行差集字面量 `{"sc-core", "sc-ingest"}` → `{"sc-core", "sc-ingest", "sc-tools"}`；`ENTRY_MAX_LINES`/`BUSINESS_KEYWORDS`/`check_skeleton_size` 函数体与 docstring 不动。
- 关键签名：不改 Python 函数签名；不改 `contracts.py`/`Cargo.toml`/`Cargo.lock`/`workspace_skeleton/**`。
- 验证命令：`git diff --stat scripts/check_repo_hygiene.py`；`sed -n '17p' scripts/check_repo_hygiene.py`；`git diff --stat -- scripts/scverify/contracts.py Cargo.toml Cargo.lock docs/specs/workspace_skeleton/`；`python3 -B scripts/check_repo_hygiene.py | tail -3`。
- 判据：diff = `1 insertion(+), 1 deletion(-)`；第 17 行含 `"sc-tools"`；禁止路径零 diff；`passed=8 failed=0`、`entries=9 checked=6 violations=0`、集合不含 `sc-tools`（组 1–4 的预期红在此回绿）。
### 5.2 格式门与 clippy（G-01 / G-02）
- 文件 / 上限：`crates/sc-tools/{src,tests}/**`；0 行改动。
- 职责：执行 workspace 格式检查与 `sc-tools` 全 target 的 `-D warnings`。
- 关键签名：无新增。
- 验证命令：`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`。
- 判据：两条均退出 0、无 diff；无 `dead_code`/`unwrap_used` 警告；`rules::warning_code_str`/`output_format_str`、`validate`/`map`/`ingest_reg` 均已被使用。
### 5.3 全量测试与性能取证（G-03 / G-04 / G-05）
- 文件 / 上限：无文件改动；0 行。
- 职责：跑全量、统计 `tl_`、手工执行 2 个 `#[ignore]` 性能例。
- 关键签名：无。
- 验证命令：`cargo test -p sc-tools --offline`；`cargo test -p sc-tools --offline -- --list | grep -c '^tl_'`；`cargo test -p sc-tools --release tl_perf_ -- --ignored --nocapture`。
- 判据：**31 passed / 0 failed / 2 ignored**；`tl_` **33**（12/7/6/6/2）；2 例执行并打印 `tool_overhead_p95_ms`；数值原样进报告，不据此判 `TL-E-01` 达标。
### 5.4 依赖、卫生、脚本自测与静态取证（G-06…G-11 + A-01 / A-02）
- 文件 / 上限：无文件改动；0 行。
- 职责：依赖白名单/契约指纹、卫生检查、`scripts/tests` unittest、四条静态检索、行数/依赖树、禁止路径零改动、spec 条款计数与工作区基线。
- 关键签名：无。
- 验证命令：`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`；`cd scripts && python3 -m unittest discover -s tests -v`；`grep -rnE 'std::net|reqwest|ureq|TcpStream|lookup_host|ToSocketAddrs' crates/sc-tools/src`；`grep -rnE 'std::fs|File::|OpenOptions|create_dir|tempfile' crates/sc-tools/src | grep -v 'src/bin/gen_docs.rs'`；`grep -rnE 'Instant::now|SystemTime::now' crates/sc-tools/src`；`grep -rnE 'ingest\.|impl VisionPort for|content_hash|Ulid|redb' crates/sc-tools/src`；`wc -l`（src/tests 汇总）+ `cargo tree -p sc-tools --edges normal --depth 1`；`git diff --stat -- Cargo.toml Cargo.lock crates/sc-tools/Cargo.toml scripts/scverify/contracts.py docs/specs/workspace_skeleton/ crates/sc-tools/src/bin/gen_docs.rs fixtures/`；`grep -cE '^\| TL-E-' docs/specs/sc_tools/spec.md`；`git status --short`。
- 判据：`verify_deps` `passed=9 failed=0`、`external=115 whitelisted=114 unlisted=0 stale=0`、`CONTRACT_SHA256=1a813c76…5dcdc9`；hygiene `passed=8 failed=0`、`entries=9 checked=6 violations=0`；unittest 全绿；四条检索 0 行（第 2 条排除 `gen_docs.rs` 并在报告注明）；src 592≤600、tests 498≤500，`cargo tree` 内部 5 条 / 外部 0；禁止路径空 diff；`TL-E` 48 条（34/6/4/1/3）；工作区仅允许清单内改动。
### 5.5 `report.md`、`todo.md` 第 69 行与终验复跑（A-03）
- 文件 / 上限：`docs/specs/sc_tools/report.md`（新增约 120 行）；`docs/todo.md` 第 69 行（1 行）；0 行代码。
- 职责：按 `sc_image/report.md` 结构写报告（结论 / 门禁与基线 / 交付物与行数 / `TL-A-01…12` 逐项 / 偏差登记含 D-7/D-8/D-9 / 验收口径 / 回滚 / 状态）；回填 todo 状态与进度；复跑 G-01…G-11。
- 关键签名：无。
- 验证命令：`grep -n '| T-14 |' docs/todo.md`；`git diff -- docs/todo.md`；G-01…G-11 复跑。
- 判据：每条「通过」均有命令原文与数字；「本机实测 / 仅静态断言 / 未验证」三类分列；`TL-E-01` 用「实测 / target / budget / verdict」四列；T-14 行仍在**第 69 行**且 `git diff` 仅该行；复跑结果与 5.1–5.4 一致；无允许清单外新增文件。

## 7. 验收口径（不阻塞交付）

1. **参考机 p95**：本机非 4 核 / 8 GB 参考机，`tl_perf_tool_overhead_p95` 只打印实测，不据此判 `TL-E-01` 达标；报告按四列如实登记（`N-1`）。
2. **图片金标**：`fixtures/images/` 仅 `README.md`，端到端金标依赖 T-13 的 `IM-A-14`；`TL-A-06` 的金标部分记「未验证」，不合成假金标（`N-2`）。
3. **24 MP RSS**：沿用 T-13 `report.md` 的 `D-3`（`rss_kib=0`，进程内采样受限）；T-14 只断言不 OOM 与计数，不采样子进程（`N-3`）。

## 8. 验收命令清单（14 条 + 2 条回滚）

| 编号 | 命令 | 期望 |
| --- | --- | --- |
| G-01 | `cargo fmt --all -- --check` | 退出 0 |
| G-02 | `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| G-03 | `cargo test -p sc-tools --offline` | 31 passed / 0 failed / 2 ignored |
| G-04 | `cargo test -p sc-tools --offline -- --list \| grep -c '^tl_'` | 33（12/7/6/6/2） |
| G-05 | `cargo test -p sc-tools --release tl_perf_ -- --ignored --nocapture` | 2 例执行并打印 |
| G-06 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`unlisted=0 stale=0`、指纹不变 |
| G-07 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`、`checked=6 entries=9 violations=0` |
| G-08 | `cd scripts && python3 -m unittest discover -s tests -v` | 全部通过 |
| G-09 | 四条 `grep`（网络/写盘/时钟/禁用关键字） | 命中均 0 行 |
| G-10 | `wc -l`（src/tests）+ `cargo tree -p sc-tools --edges normal --depth 1` | 592/498；内部 5 条、外部 0 |
| G-11 | `git diff --stat -- Cargo.toml Cargo.lock crates/sc-tools/Cargo.toml scripts/scverify/contracts.py docs/specs/workspace_skeleton/ crates/sc-tools/src/bin/gen_docs.rs fixtures/` | 空输出 |
| A-01 | `grep -cE '^\| TL-E-' docs/specs/sc_tools/spec.md` | 48；34/6/4/1/3 |
| A-02 | `git status --short` + 上游 `shasum -a 256` | 仅允许清单内改动 |
| A-03 | 5.5 报告与 G-03/G-04 输出交叉核对 | 报告数字 = 命令输出 |
| R-01 | `git restore scripts/check_repo_hygiene.py && python3 -B scripts/check_repo_hygiene.py` | `checked=7`、`passed=8` |
| R-02 | 删除实现后 `cargo test -p sc-tools -- --list \| grep -c '^tl_'` | 0 |

> 计数口径：实现门禁 **11 条**（G-01…G-11）+ 验收取证 **3 条**（A-01…A-03）= **14 条**；回滚 **2 条**（R-01/R-02）单列。

## 9. 回滚步骤

| 层 | 动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `src/{contract,rules,validate,map,ingest_reg,delegate}.rs` 与 `tests/`；`git restore crates/sc-tools/src/lib.rs` | `wc -l crates/sc-tools/src/lib.rs` = 3；R-02 计数 0 |
| 门禁 | `git restore scripts/check_repo_hygiene.py` | R-01 → `checked=7`、`passed=8` |
| 依赖 / 夹具 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`contracts.py` 未改；未写 fixture） | G-11 空输出；`git status --short fixtures/` 为空 |
| 文档 | 删除 `docs/specs/sc_tools/report.md`；`docs/todo.md` 第 69 行回「未开始 `[□□□□□□□□□□]` 0%」 | `git diff -- docs/todo.md` 为空 |

## 待用户确认：无
