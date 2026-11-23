# 实现方案 · sc-parser 文档格式解析切片（T-10）

> 版本：**v1.1（U-03 修订轮）** ｜ 日期：**2026-11-22** ｜ 状态：**待用户确认** ｜ 类型：增量架构设计（HOW）
> 修订记录：v1.0（sha256 `249d8194…5bd1d8`，1,956 行）→ v1.1：按用户 **2026-11-21 裁决**把 U-03 改为 **`SC4-Q-09` 默认口径**（空用户密码可解密则继续解析，否则返回失败）；§0.2/§0.4/§0.5、§2.1.4/§2.1.6、§2.3.2、§2.5.2、§2.6.3、§2.8.2、§2.9、§2.10.1、§2.11、§2.12 同步改写。**v1.0 其余结论（U-01/U-02/U-04…U-07、依赖净增量、文件计数）不变。**
> 本文档**只回答“怎么做”**：不创建/修改任何 `.rs`、`Cargo.toml`、`Cargo.lock`，不生成 `tasks.md`，不写逐行实现代码。
> 上游需求：`docs/specs/sc_parser_docs/spec.md`（**834 行 / sha256 `b08a05d10b872ab9acd646e717dc1a3ef25de127824fb9db95d137789e5f9b12`**；EARS **45 条** `SC4-E-01…45`；验收 **12 项** `SC4-A-01…12`；开放问题 **13 项** `SC4-Q-01…13`；缺口 **8 项** `SC4-G-01…08`）
> 上游规格（只读）：`docs/specs/sc_parser/{spec,design,tasks,report}.md`（T-09）· `docs/specs/workspace_skeleton/{spec,design}.md`（T-06）
> 工程背景：`docs/architecture.md` §2 A6（第 57 行，`sc-parser` **不调用模型**）· `docs/development.md` §1（MSRV 1.89）、§4.2（`spawn_blocking`）、§7 RT-03（第 172 行）· `docs/user-guide.md` §3.3（第 61–67 行，本地文件导入）
> 编号空间隔离：本文档使用 `SC4-D-01…24`（方案内决策，索引见 §0.5）与 `SC4-R-01…12`（风险）；**沿用** `SC4-E-*` / `SC4-A-*` / `SC4-Q-*` / `SC4-G-*` 的已有编号，**不新增、不改写、不重编号**；**不定义也不改写** T-09 的 `SC3-E-*` / `SC3-A*` / `Q-*` / `C-*` / `G-*` 与 T-06 的 `A1–A12`。

> **已确认的规格裁决（设计不得推翻）**
> 1. 扫描件 PDF：只检测“无可用文本层”，返回 `needs_ocr=true` + `scanned_page_count` + `text` 为空；**不 OCR、不调模型、不联网**。
> 2. 依赖：允许引入 PDF/DOCX/Markdown 解析库；**设计阶段实测候选并给推荐**，**不得写入 `Cargo.toml`**；必须给 K、传递依赖、许可证、MSRV、纯 Rust/unsafe、deny 兼容证据；无外网项标“未验证”并给可复制探针命令。
> 3. Markdown：复用 T-09 的 `Block` 七类型，**不新增块类型、不引入渲染**。
> 4. 默认**不新增 `FailureCode`**；若必须新增，只能列为开放问题并说明对 T-09 9 变体与 `SC3-E-58` 的破坏。

---

## 0. 事实基线（本文档全部结论的证据起点）

### 0.1 本轮实测（2026-11-22，命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| F-1 | `find crates -name '*.rs' \| wc -l` | `64` | 0 |
| F-2 | `find crates/sc-parser -name '*.rs' \| wc -l`；`wc -l crates/sc-parser/src/*.rs crates/sc-parser/src/internal/*.rs` | `16` 个 src 文件、`3,613` 行（api 506 / pipeline 478 / rules 235 / lib 11 / internal 13+294+70+438+189+420+130+359+314+120+170+67） | 0 |
| F-3 | `find crates/sc-parser/tests -name '*.rs' \| wc -l`；`wc -l crates/sc-parser/tests/*.rs crates/sc-parser/tests/support/*.rs` | `8` 个测试文件、`1,477` 行（rt01 299 / boundary 290 / determinism 94 / perf 103 / support 136+187+56+111） | 0 |
| F-4 | `cat crates/sc-parser/Cargo.toml` | 依赖 **2**：`sc-core`（path）+ `scraper = "=0.29.0"`；无 `[dev-dependencies]` | 0 |
| F-5 | `python3 -B scripts/verify_deps.py` | `SUMMARY passed=9 failed=0`；`packages=62 external=53 whitelisted=52 unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9` | **0** |
| F-6 | `python3 -B scripts/check_repo_hygiene.py` | `SUMMARY passed=8 failed=0`；`I-1 rust_sources=64`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`；`check_skeleton_size :: entries=9 checked=8 violations=0` | **0** |
| F-7 | `python3 -B scripts/check_ci_contract.py` | `SUMMARY passed=7 failed=0`；`verify_tasks=6 violations=0` | **0** |
| F-8 | `wc -l crates/sc-parser/src/lib.rs` | `11`（≤15 硬上限，`check_skeleton_size` 覆盖） | 0 |
| F-9 | `ls fixtures`；`ls fixtures/docs` | `fixtures/` 只有 `web/`（含 `expected/`、`edge/`）；`fixtures/docs` → `No such file or directory` | 1 |
| F-10 | `grep -n 'rust-version' Cargo.toml`；`cat rust-toolchain.toml` | workspace `rust-version = "1.89"`；toolchain `channel = "1.89.0"` | 0 |
| F-11 | `grep -c 'ExternalDependency(' scripts/scverify/contracts.py` | `54` 条白名单条目（`external=53`、`whitelisted=52` 为 name 去重，口径见 F-5） | 0 |
| F-12 | `cat deny.toml` | allow **8 项**（`MIT`/`Apache-2.0`/`Apache-2.0 WITH LLVM-exception`/`BSD-2-Clause`/`BSD-3-Clause`/`ISC`/`Unicode-3.0`/`Zlib`）+ 4 条 `MPL-2.0` 包级例外（`cssparser`/`cssparser-macros`/`dtoa-short`/`selectors`） | 0 |
| F-13 | `grep -rn 'ParseRequest {' crates/` | **6** 处字面量构造（`tests/determinism.rs:11,74`、`tests/perf.rs:7`、`tests/boundary.rs:18`、`tests/rt01.rs:75`、`src/api.rs:494`），**全部列全 4 个字段、无 `..`** | 0 |
| F-14 | `grep -rn 'ParseOptions {' crates/` | 字面量 2 处均写作 `..ParseOptions::default()`（`tests/boundary.rs:11`、`tests/determinism.rs:68`）；其余 3 处直接 `ParseOptions::default()`（`internal/{decode,blocks,precheck}.rs`） | 0 |
| F-15 | `grep -rn 'Stats {' crates/sc-parser` | 仅 1 处构造（`internal/stats.rs:94`，`build_stats`）；`test_stats_ten_fields`（`stats.rs:114-145`）**只断言既有字段值、不断言字段总数** | 0 |
| F-16 | `grep -n 'impl WarningCode\|impl StripReason' crates/sc-parser/src/api.rs` | **0 处**（两者无 `as_str`/`Display`，无穷尽 `match`；全仓仅 `==` 比较） | 0 |
| F-17 | `curl -m 8 https://crates.io/api/v1/crates/pulldown-cmark`；`cargo search pulldown-cmark` | HTTP `000`；`Couldn't resolve host name (Could not resolve host: crates.io)` | 1/101 |
| F-18 | `ls ~/.cargo/registry/src/*/` 过滤候选；`find ~/.cargo/registry/index -name …` | 命中 `pulldown-cmark-0.13.0`、`quick-xml-0.37.5`、`flate2-1.1.1`、`miniz_oxide-0.8.8`、`crc32fast-1.4.2`；index 缓存仅 `pulldown-cmark`、`quick-xml`；**无** `pdf-extract`/`lopdf`/`docx-rs`/`zip`/`roxmltree`/`comrak` | 0 |
| F-19 | （`/tmp/sc4probe`）`cargo metadata --offline` 含 `pulldown-cmark=0.13.0`（`default-features=false`）+ `quick-xml=0.37.5`（`default-features=false`） | `third_party_count=5`：`bitflags 2.13.2`、`memchr 2.8.3`、`pulldown-cmark 0.13.0`、`quick-xml 0.37.5`、`unicase 2.8.1`；exit 0 | **0** |
| F-20 | （`/tmp/sc4probe`）同 crate 追加 `flate2 = "=1.1.1"` 后再跑 `cargo metadata --offline` | `third_party_count=10`：新增 `adler2 2.0.0`、`cfg-if 1.0.5`、`crc32fast 1.4.2`、`flate2 1.1.1`、`miniz_oxide 0.8.8`；exit 0 | **0** |
| F-21 | `wc -l docs/specs/sc_parser_docs/spec.md`；`shasum -a 256`；`cmp` 镜像 | `834`；`b08a05d1…e5f9b12`（两侧同值）；`cmp_exit=0` | 0 |
| F-22 | `grep -cE '^\| SC4-E-[0-9]+ '`；`^\| SC4-A-[0-9]+ `；`SC4-Q`；`SC4-G` | `45` / `12` / `13` / `8` | 0 |
| F-23 | `shasum -a 256 docs/specs/sc_parser/{spec,design,tasks}.md` | `55171745…a9ae17c`（spec）/ `c036114c…c2cdc2e`（design）/ `6dadbdaf…c82cbef6`（tasks） | 0 |

**由 F-13/F-14 得出的硬口径（决定接口落点）**：
`ParseRequest` 的 6 处构造**不含 `..`**，新增字段会让 5 个 T-09 测试文件与 `api.rs` 的内联用例**编译失败**；而 `ParseOptions` 的既有构造点全部走 `Default` 或 `..Default::default()`，新增字段**不破坏编译**。因此：**`ParseRequest` 零改动；T-10 的 9 个新选项（8 个阈值 + `format_hint`）全部加到 `ParseOptions`**（见 `SC4-D-02`、`SC4-D-20`）。这条口径同时满足 `SC4-E-07`（请求载体复用且字段名不变）与 `SC4-E-40`（不改写 T-09 用例）。

**由 F-15/F-16 得出的硬口径（契约扩展的爆炸半径）**：
- `Stats` 只在 `stats.rs:94` 一处构造，`test_stats_ten_fields` 只读值 ⇒ 给 `Stats` **追加 4 个新字段**只需改 `api.rs` 定义与 `stats.rs` 构造点，**不触及任何 T-09 用例断言**。
- `WarningCode`/`StripReason` **无 `impl`、无穷尽 `match`** ⇒ 追加变体不会造成编译错误，也不会改变既有断言。

**由 F-17/F-18 得出的硬口径**：沙箱**无外网**（`crates.io` DNS 失败）。可用证据只有**本地 registry 缓存**：`pulldown-cmark 0.13.0`、`quick-xml 0.37.5`、`flate2 1.1.1` 三项可离线解析并读出 `license`/`rust-version`/传递闭包；**PDF/DOCX 专用库（`pdf-extract`/`lopdf`/`docx-rs`/`comrak`）一律“未验证”**，本文档不预填其版本、K、SPDX（`SC4-E-44`、`SC4-Q-13`）。

**由 F-19/F-20 得出的硬口径（依赖净增量）**：离线闭包 10 包中，`bitflags 2.13.2`、`memchr 2.8.3`、`cfg-if 1.0.5` 已在白名单（F-11，`owner_task="T-09"`；`contracts.py:61`）⇒ **净新增 7 条**：`pulldown-cmark`、`quick-xml`、`flate2`、`unicase`、`adler2`、`crc32fast`、`miniz_oxide`。

### 0.2 用户裁决的落点（逐条可追溯，不静默扩权）

| 裁决 | 本文档落点 | 直接受影响条款 |
| --- | --- | --- |
| 扫描件只检测、不 OCR/不调模型/不联网 | §2.1.7（`scan.rs`）、§2.6.3（失败语义）、§2.11 追溯 | `SC4-E-16`、`SC4-E-42`、`SC4-A-05`、`SC4-G-03` |
| **U-03（2026-11-21 裁决）：加密 PDF 空用户密码可解密则继续；否则失败** | §2.1.6「加密子层」、§2.6.3（失败语义）、§2.8.2（两例）、§2.10.1（`SC4-R-05`） | `SC4-E-17`、`SC4-A-06`、`SC4-Q-09`、`SC4-D-09` |
| 允许引库、设计阶段实测、不写 `Cargo.toml` | §2.4 全章、§2.12 未验证项 | `SC4-E-44`、`SC4-A-12`、`SC4-Q-13`、`SC4-G-04/05` |
| Markdown 复用七类块、不做渲染 | §2.1.8、§2.6.1 块映射表 | `SC4-E-38`、`SC4-E-29…37` |
| 默认不新增 `FailureCode` | §2.6.3 映射表（9 变体全覆盖，零新增） | `SC4-E-45`、`SC4-Q-06`、`SC4-G-06` |
| RT-03 第 2 条改为“返回 OCR 信号” | §2.7.2（fixture 期望列）、§2.9.2 | `SC4-A-05`、`SC4-G-03`（`development.md` 原文未回写，不在本轮） |

### 0.3 术语口径（与 `spec.md` §2 严格对齐，不另造词）

| 术语 | 本文档用法 |
| --- | --- |
| 正文、正文块、正文根、块序列、`text` 渲染、置信度、strip、`ParseOutcome` 互斥、文本层、扫描件、阅读顺序、栏、页眉/页脚/页码、跨页段落、标题层级、解压炸弹、金标、格式嗅探 | 沿用 `spec.md` §2 定义，不改写 |
| **格式分派（dispatch）** | 在任一解析分支之前，按“魔数 > `content_type` > 提示”产出 `FormatDecision` 的单一函数；它是 `SC4-E-08` 的可执行形态 |
| **文档分支（document branch）** | PDF / DOCX / Markdown 三条实现路径的统称；与 T-09 的 HTML 分支并列，共用 `Block`/`Metadata`/`Stats`/`FailureCode` |
| **glyph run** | PDF 内容流一次文本显示操作产生的连续字形序列（含近似位置 `x`/`y` 与字号）；是行重建的输入单元 |
| **文本覆盖率（coverage）** | 页内文本行覆盖的纵向高度 ÷ 页面高度，用**万分比整数** `coverage_bp ∈ 0..=10000` 表示；阈值 `min_text_coverage` 在比较时乘以 10000（`SC4-D-06`） |
| **净新增依赖** | 相对 F-5 白名单（54 条）的增量；已被 T-09 登记过的传递依赖**不计入** |

### 0.4 本文档待确认项（U-03 已裁决；其余仍需用户裁决，不静默采纳）

> **状态**：U-03 已于 **2026-11-21** 裁决，采纳 `spec.md` §9 `SC4-Q-09` 默认口径；其余 U-01/U-02/U-04…U-07 维持 v1.0 的“待确认/按默认执行”状态。

| 编号 | 取舍 | 本文档采用 | 若否决的影响面 |
| --- | --- | --- | --- |
| **U-01（T-10）** | `format_hint` 的放置位置：`spec.md` §7.1-3 把它列为**请求**字段，但 F-13 证明加到 `ParseRequest` 会破坏 6 处 T-09 构造 | 放入 **`ParseOptions.format_hint: Option<String>`**（新增、默认 `None`、≤255） | 若坚持在 `ParseRequest`：必须改 5 个 T-09 测试文件与 `api.rs` 内联用例 ⇒ 违反 `SC4-E-40`，且 `SC4-A-12` 的“T-09 用例未改”失效 |
| **U-02（T-10）** | PDF 是否自建解析器：无外网、无 PDF 库缓存（F-18） | **自建最小子集 PDF 解析器 + `flate2`**（§2.1.6） | 若要求引 `pdf-extract`/`lopdf`：需联网实测许可/MSRV/K（`SC4-Q-13`），本轮**无法验证**，T-10 阻塞 |
| **U-03（T-10）** | `SC4-Q-09`（空密码可解密则继续）的实现成本 | **已裁决（2026-11-21）：采纳 `spec.md` §9 `SC4-Q-09` 默认口径**——空用户密码可解密（仅权限/owner password 加密）则继续正常解析；需非空用户密码则失败（复用 `no_content + encrypted_document`，`detail=encrypted`），`partial_on_fail=0`。**不做密码暴力尝试、不引外部解密库、不联网**，解密原语在本 crate 内自建（§2.1.6） | 若退回“只检测并失败”：`SC4-E-17` 前提“无空密码可解密”被无视，仅权限加密的论文无法解析（即 v1.0 的偏差） |
| **U-04（T-10）** | Markdown front matter 在 `enable_md_front_matter=false` 时的行为：`spec.md` §9 `SC4-Q-08` 写“按普通文本处理（建议剥离）”，两种说法并存 | **不识别、原文保留为普通文本**（产生 1–3 个噪声 `Paragraph`，不静默剥离） | 若要求剥离：需在 `markdown/mod.rs` 加 `---` 首块识别（约 30 行），并在金标里把 front matter 行计入 `stripped_regions`；两种口径都要改金标 |
| **U-05（T-10）** | `Stats` 字段名：`spec.md` §7.5-1 写 `stats.format`（必填） | `Stats.format: OutputFormat`（新增必填字段，T-09 路径固定 `Html`） | 若不接受新增必填字段：只能改成 `Option<OutputFormat>`，则 `SC4-A-02` 的“三格式各 1 例断言 format”需改写 |
| **U-06（T-10）** | `SC4-E-14` 要求剥离记录含“页码”，但 `StripRecord` 无 `page` 字段（F-15 口径未覆盖）；新增字段会扩契约 | 页码写进 `path_summary`（形如 `p3.header`），**不新增字段** | 若要求结构化页码：给 `StripRecord` 加 `page: Option<u32>`（新增可选字段，需同步 `stats.rs:94` 构造点与 `test_strip_cap_2000` 的断言面） |
| **U-07（T-10）** | `api.rs` 行数上限：T-09 裁决 `api ≤520`（`design.md` §2.9.5），本轮契约扩展必然超 | 调到 **`api ≤640`**，并把 T-10 独立类型拆到新文件 `api_documents.rs` | 若坚持 520：必须把 `WarningCode`/`StripReason` 的新变体也搬到新文件 ⇒ 枚举无法跨文件扩展，只能改用“独立枚举 + 包装字段”，破坏 `Warning.code` 的单一性 |

### 0.5 方案内决策索引（`SC4-D-01…24`，全部可回查）

| 编号 | 决策 | 落点 | 性质 |
| --- | --- | --- | --- |
| `SC4-D-01` | 入口**不新建** `documents::parse` 公共函数；在 `pipeline::parse_observed` 前置 3 行分派，文档分支在 `internal/documents/mod.rs` | §2.1.5 | 方案选择 |
| `SC4-D-02` | `ParseRequest` 零改动；`format_hint` 放 `ParseOptions`（F-13/F-14） | §2.2.2 | 偏差（U-01） |
| `SC4-D-03` | 分派顺序：魔数 > `content_type` > 提示；冲突追加 `format_declaration_mismatch` | §2.1.5 | 规格落点 |
| `SC4-D-04` | 未知格式/`.doc`/RTF/ODT/EPUB → `NoContent` + `unsupported_format`（**不用** `NotHtml`） | §2.6.3 | 口径选择 |
| `SC4-D-05` | PDF 自建最小子集解析器（xref/对象流/内容流/字体映射）+ `flate2` 解压；不引 PDF 专用库 | §2.1.6、§2.4.3 | 方案选择（U-02） |
| `SC4-D-06` | 文本覆盖率用万分比整数 `coverage_bp`，与 `min_text_coverage` 比较时 ×10000 | §2.1.7 | 实现口径 |
| `SC4-D-07` | 双栏判定：中部空隙 ≥4% 页宽 + 两侧字符各 ≥35%；通栏块（宽 >60% 页宽）先行 | §2.1.6 | 算法 |
| `SC4-D-08` | 页眉/页脚/页码用“区域 + 重复 + 形态”三条件，禁止全局删数字 | §2.1.6 | 算法 |
| `SC4-D-09` | 加密 PDF：先做**一次**空用户密码校验；通过则按 `/StmF`/`/StrF` 解密并继续解析，不通过则 `no_content + encrypted_document`（`detail=encrypted`）；不暴力、不交互、不联网 | §2.1.6「加密子层」、§2.6.3 | 规格落点（U-03，2026-11-21 裁决） |
| `SC4-D-10` | 跨页合并：末行无句末标点 ∨ 下页首字符小写/连接词，且两段同为 `Paragraph` | §2.1.6 | 算法 |
| `SC4-D-11` | DOCX 用“自建只读 ZIP + `quick-xml`”，不用 `docx-rs` | §2.1.7、§2.4.3 | 方案选择 |
| `SC4-D-12` | 解压限额在中央目录**预检** + 解压中**累计复检**（防伪造 `uncompressed size`） | §2.1.7 | 安全 |
| `SC4-D-13` | 标题层级优先级：显式样式名 > `outlineLvl` > `numbering ilvl`；结果 clamp 到 `1..=6` | §2.1.7 | 算法 |
| `SC4-D-14` | 修订/批注：`w:del`/`w:delText` 跳过、`w:ins` 保留文本、`comments.xml` 不读 | §2.1.7 | 规格落点 |
| `SC4-D-15` | Markdown 用 `pulldown-cmark 0.13.0`（`default-features=false` + `ENABLE_TABLES/FOOTNOTES/STRIKETHROUGH`） | §2.1.8、§2.4.3 | 方案选择 |
| `SC4-D-16` | Markdown 内嵌 HTML 用**自建 200 行剥离器**，不经 `scraper`（避免 `<script>` 文本进入 DOM 文本） | §2.1.8 | 安全 |
| `SC4-D-17` | front matter `false` 时按普通文本保留（U-04） | §2.1.8 | 偏差（U-04） |
| `SC4-D-18` | `Stats` 追加 4 字段（`format`/`page_count`/`scan`/`docx_uncompressed_bytes`），`build_stats` 签名不变 | §2.3.2 | 契约扩展 |
| `SC4-D-19` | `WarningCode` +12 变体、`StripReason` +6 变体；`CONTRACT_VERSION` **保持 1** | §2.3.2 | 契约扩展 |
| `SC4-D-20` | `ParseOptions` +9 字段（8 阈值 + `format_hint`），全部带默认；`validate` 追加分支 | §2.2.2 | 契约扩展 |
| `SC4-D-21` | 失败码**零新增**，全部映射到 T-09 的 8 + 1 变体 | §2.6.3 | 规格落点 |
| `SC4-D-22` | T-10 用例前缀 `sc4_`，落在 `tests/sc4_*.rs`；`--list` 计数 = 115 + N | §2.8 | 隔离 |
| `SC4-D-23` | fixture 用 Python 标准库脚本**合成**（PDF/DOCX 均可手写字节），生成物入库、脚本入 `fixtures/docs/gen/` 供审计 | §2.7 | 流程 |
| `SC4-D-24` | 性能只保留 `spec.md` §5.1 单阈值（不引入 T-09 的“目标/门限”双阈值） | §2.8.5 | 口径 |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：`spec.md` §7 的数据约束与 T-09 `design.md` §2.2/§2.3 的契约逐项比对；“匹配度”以“字段/语义/不变量是否可直接复用”为口径，不以“是否有同名函数”为口径。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 统一请求载体（`SC4-E-07`） | `ParseRequest { html_bytes, url, content_type, options }`，字节为 `&[u8]` 零拷贝 | `crates/sc-parser/src/api.rs:5-14` | 100% |
| 七类块封闭（`SC4-E-38`） | `Block` 枚举 7 变体（`Heading{level,text}` 等），无第 8 类 | `src/api.rs:159-201` | 100% |
| `text` 线性渲染（`SC4-E-10`） | 块间单个 `\n`；`TableRow` 用 `cells.join(" \| ")`；`Heading` 不加 `#` | `src/internal/blocks.rs:185`（渲染）+ `src/internal/blocks.rs:200-232`（内联文本、脚注编号、alt 判定） | 100% |
| 元数据结构（`SC4-E-39`） | `Metadata { title, byline, published_at, language }` | `src/api.rs:205-214` | 100% |
| 成功/失败互斥（`SC4-E-11`） | `enum ParseOutcome { Ok, Err }`；`ParseFailure` 不含 `blocks`/`text` | `src/api.rs:103-146` | 100% |
| 失败码集合（`SC4-E-45`） | `FailureCode` 9 变体（8 解析码 + `InvalidOption`）+ `as_str()` | `src/api.rs:311-346` | 75%（缺 T-10 语义映射，集合本身可复用） |
| 阈值校验机制（`SC4-E-44` 的 `invalid_option` 口径） | `ParseOptions::validate()` 返回首个越界字段名，不夹取 | `src/api.rs:66-98` | 75%（需追加 9 字段校验分支） |
| 统计十项（`SC4-E-10`/`-61` 的 T-09 口径） | `Stats` 10 字段 + `strips`；`build_stats` 单点构造 | `src/api.rs:218-241`、`src/internal/stats.rs:84-110` | 75%（需追加 4 字段） |
| BOM/换行/UTF-8/实体归一 | `decode::decode`：BOM 去除、CRLF→LF、UTF-8 严格校验、FFFD 比率、charset 冲突告警 | `src/internal/decode.rs:1-100`（`declares_non_utf8` 在 82-95） | 75%（Markdown/DOCX 文本可复用；PDF 走独立路径） |
| 装饰 alt 词表（`SC4-E-26`/`-37`） | `DECORATIVE_ALT = ["logo","icon","avatar","banner","decoration"]` | `src/rules.rs:215` | 50%（T-10 需扩 `image`/`photo`/`图片`/`配图`，见 §2.1.7） |
| 32 字符截断（`SC4-E-43`） | `text::truncate32` 供 `detail`/`path_summary` 使用 | `src/internal/text.rs`（`truncate32`） | 100% |
| 确定性手法（`SC4-E-03`） | `Vec`/`BTreeMap` + 整数权重 + 无时钟 + 无 `HashMap` 迭代序 | 全 crate（T-09 `design.md` §2.6.5） | 100% |
| 测试工具（零 dev 依赖） | 最小 JSON 读取器 + 自实现 SHA-256（NIST 向量）+ 只读 fixture 加载 | `tests/support/{json,sha256,fixture}.rs` | 100%（可直接被 `sc4_*` 复用） |
| 只读 fixture 基准路径 | `CARGO_MANIFEST_DIR/../../fixtures`（O-1 = B 裁决） | `tests/support/fixture.rs` | 75%（需扩 `fixtures/docs` 子路径） |
| 源码/门禁零违规基线 | `hygiene passed=8`、`verify_deps passed=9`、`cic passed=7` | F-5/F-6/F-7 | 100%（作为 T-10 的回归锚点） |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| `ParseOptions` 的 T-10 阈值（`spec.md` §7.4） | 12 字段（`max_input_bytes`…`reference_year`） | 缺 `max_pdf_pages`/`max_chars_per_page`/`min_text_layer_chars_per_page`/`min_text_coverage`/`max_docx_uncompressed_bytes`/`max_docx_compression_ratio`/`max_docx_entries`/`enable_md_front_matter`/`format_hint` | 追加 9 个带默认字段（F-14 证明既有构造点全部走 `Default`）；`validate` 追加 8 段范围判定 + `format_hint.len() ≤ 255` |
| `Stats` 的 T-10 扩展（`spec.md` §7.5） | 10 字段 + `strips` | 缺 `format`/`page_count`/`scan`/`docx_uncompressed_bytes` | 追加 4 字段；`build_stats` 固定 `Html`/`0`/`None`/`None`，T-10 分支用 `with_document_stats` 覆盖（F-15 证明不触用例） |
| 告警码（`SC4-E-08`/`-12`/`-14`/`-16`/`-17`/`-18`/`-28`/`-33`/`-34`） | `WarningCode` 12 变体（含 `Other`） | 缺 `format_declaration_mismatch`/`unmapped_glyph`/`running_header`/`running_footer`/`page_number`/`scanned_pdf`/`encrypted_document`/`corrupt_document`/`empty_document`/`unsupported_format`/`unclosed_fence`/`table_column_mismatch` | 追加 12 变体（F-16 证明无 `impl`、无穷尽 `match`，编译面安全） |
| 剥离原因（`SC4-E-14`/`-27`） | `StripReason` 9 变体 | 缺 `RunningHeader`/`RunningFooter`/`PageNumber`/`Comment`/`RevisionDeleted`/`HiddenText` | 追加 6 变体；页码写 `path_summary`（`p3.header`，U-06） |
| 流水线入口（`SC4-E-08`） | `pipeline::parse_observed` 直接进入 `decode → precheck → dom`（`pipeline.rs:41-58`） | 无格式分派 | 在最前面插 3 行 `documents::dispatch`；命中 PDF/DOCX/MD 即转文档分支并 `return`；HTML 保持原路径 |
| 置信度（`spec.md` §1.3 O-4） | 5 特征整数加权（DOM 专用，`internal/confidence.rs`） | 文档格式无 DOM 特征（无链接密度、无标签数） | 新增 `documents::confidence`：4 特征（块完整性、正文占比、结构块比、未映射字形比），仍用 0..=10000 整数；HTML 路径不动 |
| fixture 基准路径（`SC4-A-03…A-09`） | `tests/support/fixture.rs` 只认 `fixtures/web` | 无 `fixtures/docs` | 追加 `docs_path()` 与 `expected_docs_path()` 两个函数，**不改** `web` 侧行为 |

### 1.1.3 需要新增的功能或接口

> 按业务模块分组；每个功能点给“输入 → 输出 / 核心逻辑”，并标注依赖关系（`→` 为“被谁调用”）。

#### G1 · 格式嗅探与分派（对应 `SC4-E-07…11`）

| 功能点 | 输入 | 输出 / 核心逻辑 | 依赖 |
| --- | --- | --- | --- |
| `sniff(bytes, content_type, hint)` | 字节前 4 KiB、`content_type`、提示 | `FormatDecision { format, mismatch, reason }`：`%PDF-` → PDF；`PK\x03\x04` + ZIP 中央目录含 `[Content_Types].xml` 与 `word/document.xml` → DOCX；文本特征 → Markdown；否则 `Unknown` | → `dispatch` |
| `dispatch(bytes, options, content_type)` | 全字节 + 选项 | 空字节 → `EmptyInput`；超 `max_input_bytes` → `TooLarge`；`Unknown` → `NoContent + unsupported_format` | → `pipeline::parse_observed` |

#### G2 · PDF 解析（对应 `SC4-E-12…20`）

| 功能点 | 输入 | 输出 / 核心逻辑 | 依赖 |
| --- | --- | --- | --- |
| 对象层（lexer/xref/objstm） | 原始字节 | 对象表 + 根/页树引用；损坏 → `corrupt_document` | → page/font/content |
| 流解码 | `/Filter` + 原始流 | `FlateDecode`（`flate2`）、`ASCIIHexDecode`、`ASCII85Decode`；未知 Filter → 跳过并计告警 | → content |
| 字体映射 | `/Font` 资源 + ToUnicode CMap | `char_code → String`；不可映射计数 | → content |
| 内容流解释 | 页面 `/Contents` | `Vec<GlyphRun { text, x, y, size, width }>` | → layout |
| 版式重建 | glyph runs + MediaBox | 行 → 块 → 栏序 → 页眉页脚剥离 → 跨页合并 | → emit |
| 扫描件判定 | 每页字符数 + 覆盖率 | `needs_ocr`/`scanned_page_count`/`text_layer_chars` | → stats |
| 元数据 | `/Info` + XMP | `title`/`byline`/`published_at`/`language` | → metadata |

#### G3 · DOCX 解析（对应 `SC4-E-21…28`）

| 功能点 | 输入 | 输出 / 核心逻辑 | 依赖 |
| --- | --- | --- | --- |
| 只读 ZIP | 包字节 | 条目目录 + 按需解压（中央目录预检限额） | → docx/* |
| XML 事件层 | `word/document.xml` 流 | 自有事件（`StartPara`/`Run`/`EndPara`/…）；`quick-xml` 唯一 `use` 点 | → body/table |
| 样式层 | `styles.xml`/`numbering.xml` | `styleId → (name, outlineLvl)`；`numId+ilvl → ordered` | → body |
| 正文层 | `w:body` 先序 | `Paragraph`/`Heading`/`ListItem`/`TableRow`/`Footnote` | → emit |
| 元数据层 | `core.xml` + 首个 Heading + 文件名主干 | `Metadata` | → metadata |

#### G4 · Markdown 解析（对应 `SC4-E-29…37`）

| 功能点 | 输入 | 输出 / 核心逻辑 | 依赖 |
| --- | --- | --- | --- |
| 事件解析 | UTF-8 文本（复用 `decode` 的 BOM/换行归一） | `pulldown-cmark` 事件流（表格/脚注/删除线开启） | → 块发射 |
| 块映射 | 事件流 | 七类块（映射表见 §2.6.1） | → emit |
| 内联文本化 | 链接/图片/强调/行内代码/HTML 片段 | 纯文本 + alt `Paragraph`；HTML 剥标签保文本 | → emit |
| 脚注编号 | `[^id]` 引用与定义 | 引用重编 `[n]`，定义为 `Footnote` 块 | → emit |

#### G5 · 文档统计与外置公共类型（对应 `SC4-E-10`、`SC4-E-16`）

| 功能点 | 输入 | 输出 | 依赖 |
| --- | --- | --- | --- |
| `OutputFormat` / `ScanStats` / `DocumentStats` | — | 新增公共类型，落 `api_documents.rs` | → `api` |
| `with_document_stats(stats, doc)` | T-09 `Stats` + 文档统计 | 覆盖 4 个新字段的 `Stats` | → `documents/mod.rs` |

#### G6 · fixture 与 RT-03（对应 `SC4-A-03…A-10`）

| 功能点 | 输入 | 输出 | 依赖 |
| --- | --- | --- | --- |
| `fixtures/docs/rt03/` 四个样例 | 合成字节 | PDF×2（双栏/扫描）、DOCX、MD | → `tests/sc4_*` |
| `fixtures/docs/expected/*.json` | 人工金标 | 块序列摘要 + 阅读顺序锚点 + 扫描信号 | → `tests/sc4_*` |
| `fixtures/docs/gen/*.py` | 生成脚本（标准库） | 可复现样例 + `README` | → 审计 |

#### G7 · 依赖治理（对应 `SC4-E-44`、`SC4-Q-13`）

| 功能点 | 输入 | 输出 | 依赖 |
| --- | --- | --- | --- |
| 候选实测记录 | `/tmp` 临时 crate、本地 registry 缓存 | 版本/license/MSRV/K/unsafe 证据表 | → §2.4 |
| 增量白名单提案 | 净新增 7 条 | `contracts.py` 追加条目（**实现阶段才落**） | → `verify_deps` |

#### G8 · 验收与隔离（对应 `SC4-A-01…A-12`）

| 功能点 | 输入 | 输出 | 依赖 |
| --- | --- | --- | --- |
| `sc4_` 用例族 | fixture + 内联最小样例 | N ≥ 12 的登记用例（本设计给 **38**） | → `--list` |
| 隔离断言 | T-09 文件 sha256 + 用例计数 | 113 例基线不变、镜像一致 | → `SC4-A-12` |

## 1.2 存量功能详细分析

### 1.2.1 `sc-parser` 现状（16 src + 8 tests = 24 文件，5,090 行）

| 面 | 现状（F-2/F-3/F-4） | T-10 的关系 |
| --- | --- | --- |
| 入口 `lib.rs` | 11 行：`#![deny(missing_docs)]`、`#![forbid(unsafe_code)]`、4 条 `mod` 声明 | T-10 只追加 `pub mod api_documents;`（12 行，仍 ≤15） |
| 公共面 | `api.rs` 506 行、`pipeline.rs` 478 行、`rules.rs` 235 行 | 扩展（新增字段/变体/分派），**不改既有语义** |
| 内部面 | `internal/` 11 模块 + `mod.rs` 13 行，共 2,375 行 | HTML 路径**不动**；新增 `internal/documents/**` 与 `internal/format.rs` |
| 测试面 | 8 文件 1,477 行（113 例 + canary + mutation + 4 个 `#[ignore]` 性能用例） | **不改**；新增 `tests/sc4_*.rs`（6 文件） |
| 依赖 | `sc-core`（path）+ `scraper = "=0.29.0"`；第三方 53 包（含 `scraper` 的 K=51） | 净新增 7 条白名单；`scraper` 保持（HTML 路径仍用） |

### 1.2.2 契约与不变量（T-10 必须保持的既有语义）

| 项 | 既有实现 | 不变量 | 位置 |
| --- | --- | --- | --- |
| 请求 | `html_bytes: &'a [u8]` | 零拷贝；`ParseRequest` 字段集**不可变**（F-13） | `api.rs:5-14` |
| 选项 | 12 字段 + `validate` | 越界 → `invalid_option(detail=字段名)`；`store_raw` 恒 `false` | `api.rs:18-98` |
| 结果 | `ParseOutcome` 单值枚举 | 成功 ≥1 块；失败 `blocks`/`text` 为空（`partial_on_fail=0`） | `api.rs:103-146` |
| 块 | `Block` 7 变体 | 无第 8 类；`Heading.level ∈ 1..=6`；`TableRow.cells ∈ 1..=64` | `api.rs:159-201` |
| 统计 | `Stats` 10 字段 + `strips` | `block_count == blocks.len()`、`char_count == text.chars().count()` | `api.rs:218-241`、`stats.rs:94-110` |
| 失败 | `FailureCode` 9 变体 | 封闭集合；`InvalidOption` 不计入 8 个解析码 | `api.rs:311-346` |
| 告警 | `Warning { code, detail, count }` | `detail ≤ 32 字符 + …`；同码相邻合并；总数 ≤200 + `Other` 聚合桶 | `api.rs:271-307`、`stats.rs:40-80` |
| 流水线 | `parse_observed` | 闸门串行 = 失败优先级；`parse ≡ parse_observed(…, &NullObserver)` | `pipeline.rs:36-44` |
| 渲染 | `blocks::render` | 块间 `\n`；`TableRow` `cells.join(" \| ")`；`Heading` 不加 `#` | `blocks.rs:185` |

### 1.2.3 门禁契约（T-10 必须逐条核对）

| 门禁 | 现状（F-5/F-6/F-7） | T-10 的影响 | 处置 |
| --- | --- | --- | --- |
| `check_external_deps` | `external=53 whitelisted=52 unlisted=0 stale=0` | 净新增 7 条 → `external=60`、`whitelisted=59`（name 去重） | **只追加白名单数据**，判定不改；同一提交完成“依赖 + 白名单” |
| `check_dev_edges` | `dev_edges=0 build_edges=0` | 新依赖必须写 `[dependencies]` | 不写 `[dev-dependencies]`（测试仍零第三方） |
| `check_no_cycle` / `check_edge_set` | 8 节点、无环；`sc-parser` 非成员边集 | 无变化 | 不改 |
| `check_file_whitelist`（hygiene） | `passed=8`；`I-1=64` | 新增 `.rs`（L1 允许）；`fixtures/docs/**` 的 `.pdf`/`.docx`/`.md`/`.json`/`.py` **不在 L1–L5** | **必须追加 L6 测试夹具层**（T-09 已提案，尚未落盘；T-10 落 `fixtures/` 前必须先落 L6） |
| `check_cloud_keyword` / `check_abs_path` | `I-4 forbidden_hits=0` | fixture 字节同样被扫 | fixture 内容不得含红线词与 `/Users/`、`/home/` |
| `check_skeleton_size` | `entries=9 checked=8 violations=0`；入口 11 行 | 入口 +1 行 = 12 | 保持 ≤15 |
| `check_ci_contract` | `passed=7`；`verify_tasks=6` | 不改 CI | 性能用例走 `#[ignore]`，不进 CI 必需步骤 |
| `deny.toml` | allow 8 项 + 4 条 MPL 例外 | 新 8 包许可证均落在 allow 的 OR 分支内（F-19/F-20 + §2.4.4） | **静态判定**（未跑 `cargo deny`，无工具/无网络），登记为未验证 |
| `CONTRACT_SHA256` | `1a813c76…dcdc9` | 不变（不改 `workspace_skeleton/spec.md`） | 不改 |

### 1.2.4 存量约束与设计红线（T-10 的 12 条不可协商项）

| # | 红线 | 依据 | 对 T-10 的约束 |
| --- | --- | --- | --- |
| R-1 | 入口 ≤15 行、无 `pub use` | `check_skeleton_size`（F-6） | 新增模块声明只放在 `internal/mod.rs` 与新增的 `api_documents.rs` 之上 |
| R-2 | `#![forbid(unsafe_code)]` | `lib.rs:6` | 自建 PDF/ZIP/HTML 剥离器全部纯安全 Rust；引用 unsafe 的候选（`pulldown-cmark` 的 `simd` feature）**不启用** |
| R-3 | 零网络/零文件写/零模型/零时钟 | `SC4-E-42`、T-09 `SC3-E-66` | 解析路径不 `std::fs`、不 `std::net`、不 `Instant::now`；fixture 读取只在 `tests/` |
| R-4 | 不返回半成品 | `SC4-E-11` | 文档分支所有失败点集中在 `documents/mod.rs` 的 `fail()` |
| R-5 | 七类块封闭 | `SC4-E-38` | PDF/DOCX/MD 的每个结构都必须映射到 7 变体之一（§2.6.1） |
| R-6 | 失败码封闭（9 变体） | `SC4-E-45` | 零新增；新增码只在 `SC4-Q-06` 开放问题里出现 |
| R-7 | 日志截断 ≤32 字符 | `SC4-E-43` | 所有 `detail`/`path_summary` 走 `text::truncate32` |
| R-8 | 确定性与整数运算 | `SC4-E-03` | 栏聚类/评分/覆盖率全整数；禁用 `f32`/`f64` 参与排序键 |
| R-9 | 依赖白名单双向差集 | T-08 机制（F-5） | 依赖与白名单同一提交；`unlisted=0 stale=0` |
| R-10 | 不调模型 | `architecture.md:57` | 扫描件只出信号；源码扫描 `llm`/`prompt` 命中 0 |
| R-11 | 不改 T-09 用例/验收口径 | `SC4-E-40` | 只允许**追加**字段/变体；不允许改断言与用例计数 |
| R-12 | 24 文件口径是 T-09 的评审红线，T-10 可扩但必须登记 | T-09 `design.md` §2.9.5（TQ-11 = A） | 新增文件数逐条登记，`.rs` 总数 `64 → 97`（§2.1.4） |

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam shadowing false

actor "学生 / 研究者" as USER
component "sc-ingest\n(A1 本地接收)" as ING
component "sc-tools\nsource_parse (A5→A6)" as TOOL
component "sc-cli\n(无头调试, 本切片不含子命令)" as CLI
component "测试 / 评审者\n(cargo test -p sc-parser)" as TEST

component "sc-parser (A6)\n格式分派 + 文档分支" as P
component "flate2\n(DEFLATE, 纯 Rust 后端)" as ZLIB
component "quick-xml\n(DOCX XML 流)" as QXML
component "pulldown-cmark\n(Markdown CommonMark/GFM)" as PCM
database "fixtures/docs\n(只读合成金标)" as FX
cloud "网络 / 模型 / 存储 / 时钟" as NONE

USER --> ING : 拖拽 PDF/DOCX/MD
ING --> P : ParseRequest + ParseOptions
TOOL --> P : ParseRequest + ParseOptions
CLI --> P : 本地字节（后续任务）
TEST --> P : sc4_* 用例
P --> ZLIB : inflate(ZIP 条目 / PDF 流)
P --> QXML : Reader::from_reader
P --> PCM : Parser::new_ext
P --> ING : ParseOutcome(doc)
P ..> FX : 测试期只读
P -[hidden]-> NONE
note bottom of NONE
  本组件不触碰：DNS / HTTP / 文件写 / DB / 模型 / 系统时钟
  扫描件只返回 needs_ocr 信号，多模态由上层负责（SC4-E-16）
end note
@enduml
```

**通信属性**

| 边 | 协议 | 频率 | 说明 |
| --- | --- | --- | --- |
| `sc-ingest → sc-parser` | 进程内函数调用（`spawn_blocking` 内） | 每文档 1 次 | 同步 CPU 组件（`development.md` §4.2） |
| `sc-tools → sc-parser` | 进程内函数调用 | 每次 `source_parse` 1 次 | 工具层组装 `Source`，本组件只出 `Metadata` + `text` |
| `sc-parser → flate2` | 进程内 crate 调用 | PDF 每个 Flate 流 1 次；DOCX 每个压缩条目 1 次 | 纯 CPU，无 IO |
| `sc-parser → quick-xml` | 进程内 crate 调用 | DOCX 每个 XML 部件 1 次 | 只读事件流，不建 DOM |
| `sc-parser → pulldown-cmark` | 进程内 crate 调用 | Markdown 1 次 | 拉取式事件迭代 |
| `sc-parser → fixtures/docs` | 只读文件系统（**仅测试二进制**） | 每 fixture 1 次 | 生产路径零文件访问 |
| `sc-parser → 网络/模型/存储` | **无** | 0 | `SC4-E-42` |

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam shadowing false

package "sc-parser 公共面" {
  [api.rs\nT-09 契约 + 4 字段/12 告警/6 剥离原因] as API
  [api_documents.rs\nOutputFormat / ScanStats / DocumentStats] as APID
  [pipeline.rs\nparse() 编排 + 3 行分派] as PIPE
  [rules.rs\nT-09 规则表 + CONTRACT_VERSION] as RULES
}

package "internal（HTML 路径, 不改）" {
  [decode / precheck / dom] as HTML1
  [candidate / strip / signature] as HTML2
  [blocks / metadata / confidence / text / stats] as HTML3
}

package "internal/documents（T-10 新增）" {
  [format.rs\nsniff + dispatch] as FMT
  [documents/mod.rs\n编排 + fail + 统计装配] as DMOD
  [documents/emit.rs\n块归一 + 单元格限制] as EMIT
  [documents/confidence.rs\n4 特征整数加权] as DCONF
  [documents/metadata.rs\n三格式兜底与来源] as DMETA
  [documents/zip.rs\n只读 ZIP] as ZIP
  [documents/docx/*\n7 文件] as DOCX
  [documents/markdown/*\n3 文件] as MD
  [documents/pdf/*\n10 文件] as PDF
}

[flate2] as ZL
[quick-xml] as QX
[pulldown-cmark] as PC

API <-- PIPE
APID <-- DMOD
PIPE --> FMT
FMT --> DMOD
DMOD --> EMIT
DMOD --> DCONF
DMOD --> DMETA
DMOD --> ZIP
DMOD --> DOCX
DMOD --> MD
DMOD --> PDF
ZIP --> ZL
PDF --> ZL
DOCX --> QX
MD --> PC
EMIT --> HTML3
PIPE --> HTML1
@enduml
```

**模块职责与依赖方向（严格单向，无环）**

| 模块 | 职责 | 允许依赖 | 禁止 |
| --- | --- | --- | --- |
| `api` | T-09 公共类型 + T-10 的字段/变体扩展；**不含逻辑** | `std` | 依赖 internal |
| `api_documents` | T-10 独立公共类型（`OutputFormat`/`ScanStats`/`DocumentStats`） | `std` | 依赖 internal |
| `pipeline` | 编排：选项校验 → `dispatch` → HTML 原路径 / 文档分支 | `api`、`internal` | 直接 `use quick_xml`/`use pulldown_cmark`/`use flate2` |
| `internal/format` | 魔数嗅探、声明冲突、未知格式判定 | `api`、`api_documents` | 解析任何格式 |
| `internal/documents/mod` | 文档分支编排、失败汇聚、统计装配、置信度阈值判定 | `api`、`api_documents`、各子模块 | 触碰 HTML DOM |
| `internal/documents/emit` | 块归一（去空白、丢弃空块）、`cells` 上限、`lang` 截断 | `api`、`internal/text` | 决定块顺序 |
| `internal/documents/zip` | 只读 ZIP：EOCD、中央目录、local header、stored/deflate | `flate2`、`api` | 写文件、解压到磁盘 |
| `internal/documents/docx/xml` | **唯一** `use quick_xml` 点 | `quick-xml`、`api` | 把 `quick_xml` 类型暴露给兄弟模块 |
| `internal/documents/docx/*` | OOXML 语义（样式/正文/表格/脚注/元数据） | `docx::xml`、`emit`、`api` | 直接 `use quick_xml` |
| `internal/documents/markdown/*` | 事件 → 七类块；内联文本化；HTML 片段剥离 | `pulldown-cmark`、`emit` | 渲染 HTML/Markdown、加载远程资源 |
| `internal/documents/pdf/*` | 对象/流/字体/内容/版式/扫描件/元数据；标准安全处理器的**空用户密码**解密（`SC4-D-09`） | `flate2`、`emit`、`internal/text` | 栅格化页面、OCR、密码暴力/字典/交互、owner 密码破解、通用加密 API、数字签名校验 |

### 2.1.3 依赖方向图（数据流）

```plantuml
@startuml
skinparam shadowing false
left to right direction

[字节 + content_type + hint] --> [format::sniff]
[format::sniff] --> [FormatDecision]
[FormatDecision] --> [pdf::mod]
[FormatDecision] --> [docx::mod]
[FormatDecision] --> [markdown::mod]
[pdf::mod] --> [pdf::lexer/object/stream/page]
[pdf::lexer/object/stream/page] --> [pdf::font/content]
[pdf::font/content] --> [pdf::layout]
[pdf::layout] --> [pdf::scan]
[pdf::layout] --> [emit::blocks]
[docx::mod] --> [zip]
[zip] --> [docx::xml]
[docx::xml] --> [docx::style/body/table/footnote]
[docx::style/body/table/footnote] --> [emit::blocks]
[markdown::mod] --> [pulldown-cmark]
[pulldown-cmark] --> [markdown::inline]
[markdown::inline] --> [markdown::htmlfrag]
[markdown::inline] --> [emit::blocks]
[emit::blocks] --> [text 渲染]
[text 渲染] --> [ParseDocument]
[pdf::scan] --> [Stats.scan]
@enduml
```

### 2.1.4 目录与文件清单

**入口与模块声明（行数受 `check_skeleton_size` 约束）**

| 文件 | 变更 | 行数上限 | 内容 |
| --- | --- | --- | --- |
| `src/lib.rs` | 追加 1 行 | **≤15（11 → 12）** | 追加 `pub mod api_documents;`；**不新增 `pub use`** |
| `src/internal/mod.rs` | 追加 2 行 | ≤40（13 → 15） | 追加 `pub(crate) mod documents;`、`pub(crate) mod format;` |

**新增 `src` 文件（27 个）**

| # | 文件 | 可见性 | 行数上限 | 职责 |
| --- | --- | --- | --- | --- |
| 1 | `src/api_documents.rs` | `pub` | 220 | `OutputFormat`（4 变体）、`ScanStats`、`DocumentStats`、文档统计常量 |
| 2 | `src/internal/format.rs` | `pub(crate)` | 200 | 魔数嗅探、声明冲突、`FormatDecision`、未知格式判定 |
| 3 | `src/internal/documents/mod.rs` | `pub(crate)` | 260 | 文档分支编排、`fail()`、统计装配、置信度阈值 |
| 4 | `src/internal/documents/emit.rs` | `pub(crate)` | 200 | 块归一、空块丢弃、`cells ≤64`/每格 ≤4096、`lang ≤32` |
| 5 | `src/internal/documents/confidence.rs` | `pub(crate)` | 140 | 4 特征整数加权（Σ=10000） |
| 6 | `src/internal/documents/metadata.rs` | `pub(crate)` | 180 | 三格式标题兜底、来源登记、`title_missing` 判定 |
| 7 | `src/internal/documents/zip.rs` | `pub(crate)` | 360 | 只读 ZIP（EOCD/中央目录/local header/stored+deflate）、限额 |
| 8 | `src/internal/documents/docx/mod.rs` | `pub(crate)` | 180 | DOCX 编排（部件清单、必需件校验） |
| 9 | `src/internal/documents/docx/xml.rs` | `pub(crate)` | 240 | **唯一** `use quick_xml`；自有事件类型 |
| 10 | `src/internal/documents/docx/style.rs` | `pub(crate)` | 260 | `styles.xml`/`numbering.xml` 解析与标题层级决议 |
| 11 | `src/internal/documents/docx/body.rs` | `pub(crate)` | 380 | `w:body` 先序：段落/运行/换行/制表/修订/域/隐藏 |
| 12 | `src/internal/documents/docx/table.rs` | `pub(crate)` | 200 | `w:tbl`/`w:tr`/`w:tc`，合并单元格去重 |
| 13 | `src/internal/documents/docx/footnote.rs` | `pub(crate)` | 170 | `footnotes.xml`/`endnotes.xml` 与引用重编号 |
| 14 | `src/internal/documents/docx/meta.rs` | `pub(crate)` | 150 | `core.xml`（标题/作者/时间/语言） |
| 15 | `src/internal/documents/markdown/mod.rs` | `pub(crate)` | 240 | 事件循环、块级映射、front matter 开关 |
| 16 | `src/internal/documents/markdown/inline.rs` | `pub(crate)` | 280 | 链接/图片/强调/行内代码/硬换行文本化 |
| 17 | `src/internal/documents/markdown/htmlfrag.rs` | `pub(crate)` | 220 | HTML 片段剥离（脚本段跳过 + 标签剥离 + 实体解码） |
| 18 | `src/internal/documents/pdf/mod.rs` | `pub(crate)` | 220 | PDF 编排（加密判定与空用户密码解密调度、损坏/页数/扫描件聚合） |
| 19 | `src/internal/documents/pdf/lexer.rs` | `pub(crate)` | 320 | PDF 词法：数字/名字/字符串/数组/字典/引用/操作符 |
| 20 | `src/internal/documents/pdf/object.rs` | `pub(crate)` | **660** | 经典 xref 表、xref 流、`/Prev` 链、ObjStm；`/Encrypt` 字典、标准安全处理器密钥派生（算法 2/2.A/2.B）、空用户密码 `/U` 校验（`SC4-D-09`） |
| 21 | `src/internal/documents/pdf/stream.rs` | `pub(crate)` | **560** | 解密（RC4、AES-128-CBC、AES-256-CBC）后再 `FlateDecode`/`ASCIIHexDecode`/`ASCII85Decode`、`/DecodeParms`；MD5/SHA-2/AES/RC4 原语 |
| 22 | `src/internal/documents/pdf/page.rs` | `pub(crate)` | 240 | 页树遍历、`/Resources`/`/MediaBox` 继承 |
| 23 | `src/internal/documents/pdf/font.rs` | `pub(crate)` | 360 | 字体资源、ToUnicode CMap（`bfchar`/`bfrange`）、预定义编码 |
| 24 | `src/internal/documents/pdf/content.rs` | `pub(crate)` | 380 | 内容流状态机（`BT/ET/Tf/Td/TD/Tm/T*/TL/Tj/TJ/'/"`）→ glyph runs |
| 25 | `src/internal/documents/pdf/layout.rs` | `pub(crate)` | 460 | 行重建、块聚类、双栏排序、页眉页脚页码、跨页合并 |
| 26 | `src/internal/documents/pdf/scan.rs` | `pub(crate)` | 160 | 每页字符数/覆盖率、`needs_ocr` 聚合 |
| 27 | `src/internal/documents/pdf/meta.rs` | `pub(crate)` | 220 | `/Info` 字典与 XMP 的标题/作者/时间/语言 |

**新增 `tests` 文件（6 个）**

| # | 文件 | 行数上限 | 职责 |
| --- | --- | --- | --- |
| 1 | `tests/sc4_entry.rs` | 260 | 分派、魔数优先、来源不变性、三格式统一契约 |
| 2 | `tests/sc4_pdf.rs` | 420 | 文本层/双栏/页眉页脚/跨页/扫描件/加密/损坏/超限 |
| 3 | `tests/sc4_docx.rs` | 420 | 标题层级/列表/表格/脚注/alt/噪声/解压炸弹 |
| 4 | `tests/sc4_md.rs` | 380 | 标题/段落/列表/引用/代码/表格/脚注/链接/图片/HTML |
| 5 | `tests/sc4_nf.rs` | 240 | 确定性、零网络/零写/零模型扫描、日志截断、性能打印 |
| 6 | `tests/support/docsfix.rs` | 180 | `fixtures/docs` 只读加载 + 金标读取（复用 `support/{json,sha256}.rs`） |

**总量与口径影响（必须登记）**

| 指标 | T-09 现状（F-1/F-2/F-3） | T-10 后 | 说明 |
| --- | --- | --- | --- |
| `src` 文件数 | 16 | **43**（+27） | T-09 的“24 文件口径”是 T-09 的评审红线，**T-10 允许新增并在此登记** |
| `tests` 文件数 | 8 | **14**（+6） | 用例前缀 `sc4_`，与 T-09 的 `test_` 不混用 |
| `.rs` 总数（`I-1`） | **64**（F-1） | **97**（+33） | `check_repo_hygiene` 的 `I-1 rust_sources` 会从 64 变 97，属**数据变化**，判定不改 |
| `src` 行数上限合计 | 3,613 | ≤ **7,500**（27 文件上界之和 **7,460**） | 上界是**评审红线**；`api.rs` 由 520 调到 640（U-07）；U-03 采纳空用户密码解密后 `pdf/object.rs` 400→660、`pdf/stream.rs` 200→560（+620），合计由 v1.0 清单求和的 6,840 升至 7,460（v1.0 正文误写 6,870，差 30，本次按清单重算） |
| `tests` 行数上限合计 | 1,477 | ≤ 3,377（+1,900） | 全部零第三方（不引 `insta`/`serde_json`/`sha2`） |
| 入口行数 | 11 | **12** | 仍 ≤15 |
| `internal/mod.rs` | 13 | **15** | 仍 ≤40 |

> **为什么 PDF 拆 10 个文件**：PDF 是本切片唯一的“自建解析器”（U-02），lexer/对象层/流/页/字体/内容/版式各自有独立失败面；合并会让单文件超过 600 行且测试无法按层定位。相较“引 `lopdf` 后仍要自建版式”，自建的**净新增依赖更少**（只有 `flate2` + 其 2 个传递依赖，见 §2.4.3）。U-03 采纳空用户密码解密后，解密原语（MD5/SHA-2/AES/RC4 与密钥派生）**分别落在既有的 `object.rs`（派生于 `/Encrypt`）与 `stream.rs`（解密应用）**，**不新增第 28 个 `src` 文件**；两文件上限由此上调，总数仍 33 个新增文件（27 + 6）、`.rs` 总数仍 `64 → 97`。

### 2.1.5 入口与分派（`SC4-D-01…-04`）

**结论**：不新建 `documents::parse` 公共函数。`ParseRequest` 仍是唯一请求载体（`SC4-E-07`），`pipeline::parse` 仍是唯一公共入口；分派发生在 `pipeline::parse_observed` 的**第一段**，3 行接入。

| 问题 | 决策 | 依据 |
| --- | --- | --- |
| `ParseRequest` 如何承载 PDF/DOCX/MD 字节 | **复用 `html_bytes`**，语义扩展为“待解析文档原始字节”，字段名与类型不变 | `SC4-E-07`；F-13（改字段会破 6 处构造） |
| `html_bytes` 复用还是新增字段 | **复用**。新增 `document_bytes` 会让 5 个 T-09 测试文件编译失败 | F-13 |
| 格式提示放哪 | `ParseOptions.format_hint: Option<String>`（新增、默认 `None`、≤255） | F-14；`SC4-D-02`；U-01 |
| 分派顺序 | 魔数优先 → `content_type` → 提示；魔数与声明冲突时**以魔数为准**并追加 `format_declaration_mismatch` | `SC4-E-08`、`SC4-E-09` |
| 与 T-09 `pipeline::parse` 的关系 | **同函数分派**：`parse_observed` 内 `match dispatch(...)`；HTML 分支原样保留，文档分支 `return` | 最小改动面；入口行数不变 |
| 未知格式 | `NoContent` + `unsupported_format`（**不用** `NotHtml`） | `SC4-E-08`/`SC4-E-45`、`SC4-D-04` |

**分派矩阵（可执行形态）**

| 字节特征 | `content_type` | 提示 | `FormatDecision` | 冲突告警 | 解析分支 |
| --- | --- | --- | --- | --- | --- |
| 空（0 字节 / 仅 ASCII 空白） | 任意 | 任意 | `Empty` | 无 | `EmptyInput`（**先于一切**） |
| 前 5 B = `%PDF-` | `application/pdf` | 任意 | `Pdf` | 无 | PDF |
| 前 5 B = `%PDF-` | `text/markdown` / 其他 | 任意 | `Pdf` | `format_declaration_mismatch` | PDF |
| `PK\x03\x04` 且中央目录含 `[Content_Types].xml` + `word/document.xml` | 任意 | 任意 | `Docx` | 声明非 docx 时追加 | DOCX |
| `PK\x03\x04` 但缺 `word/document.xml` | 任意 | `.docx` | `Unknown`（或 `LegacyDoc`） | `unsupported_format` | `NoContent` |
| 无魔数、UTF-8 文本、含 Markdown 块级特征（`#`/`-`/`>`/围栏/表格分隔行） | `text/markdown` 或空 | `.md` 或空 | `Markdown` | 无 | Markdown |
| 无魔数、文本但无 Markdown 特征 | 空 | `.txt` | `Unknown` | `unsupported_format` | `NoContent` |
| 其他（随机字节、`.doc` OLE `D0CF11E0`、**加密 DOCX 的 OLE 容器**、RTF `{\rtf`） | 任意 | 任意 | `Unknown` | `unsupported_format` | `NoContent` |

**决策函数与判据（`format.rs`）**

| 判据 | 取值 | 说明 |
| --- | --- | --- |
| PDF 魔数 | 前 5 字节等于 `%PDF-` | 只在偏移 0 判定；允许前导 UTF-8 BOM（先剥 BOM 再判） |
| ZIP 魔数 | 前 4 字节等于 `PK\x03\x04`，或 `PK\x05\x06`（空包）/`PK\x07\x08`（spanned） | 后两者直接 `Unknown` |
| DOCX 必需件 | ZIP 中央目录含 `[Content_Types].xml` **且** `word/document.xml` | 只读中央目录文件名，**不解压**（`SC4-E-28` 的“解压前拒绝”） |
| Markdown 文本特征 | UTF-8 合法 ∧（`^#{1,6}\s` ∨ `^[-*+]\s` ∨ `^>` ∨ 围栏 ∨ 表格分隔行 ∨ Setext 下划线）至少 1 项 | 只看前 4 KiB，避免全量扫描 |
| 非 UTF-8 文本 | `invalid_encoding` | 与 T-09 的 UTF-8 严格口径一致（Q-2） |
| OLE 复合文档 | 前 8 字节 `D0CF11E0A1B11AE1` | **不解析 OLE 目录**；`.doc` 与“加密 DOCX 的 `EncryptedPackage` 容器”一律判 `Unknown`（`no_content + unsupported_format`，`detail=ole_container`），本切片不为 DOCX 做解密 |

**流水线接入（`pipeline.rs` 只加 3 行）**

```text
parse_observed:
  1  options.validate() → invalid_option            （既有，第 42-44 行）
  2  documents::dispatch(...) → 文档分支则 return    （新增 3 行）
  3  decode → precheck → dom → candidate → …        （既有，第 46 行起，原样）
```

**时序（文档分支）**

```plantuml
@startuml
participant "调用方" as C
participant "pipeline" as P
participant "format" as F
participant "documents/mod" as D
participant "pdf|docx|md" as B

C -> P : parse(&ParseRequest)
P -> P : options.validate()
P -> F : dispatch(bytes, content_type, hint, options)
F --> P : FormatDecision
alt Empty / Unknown / 超限
  P --> C : Err(EmptyInput | TooLarge | NoContent)
else Pdf / Docx / Markdown
  P -> D : parse_document(bytes, decision, options, url)
  D -> B : 格式分支
  B --> D : BlockDraft 序列 / 失败点
  D -> D : emit → stats → confidence → metadata
  D --> P : ParseOutcome
  P --> C : Ok(ParseDocument) 或 Err(ParseFailure)
else Html（既有）
  P -> P : decode → dom → …（T-09 原路径）
end
@enduml
```

**边界判定（与 T-09 的关系）**

1. `dispatch` **只做判定**，不解析；返回 `FormatDecision` 后由 `documents/mod.rs` 决定失败码（保证失败优先级集中）。
2. HTML 分支的 `NotHtml` 语义**不变**：只有在 `content_type` 声明为 HTML 或提示为 `.html` 时才可能走到 `decode` 的 `NotHtml`；无任何 HTML 声明的随机字节在 `dispatch` 阶段即判 `Unknown`（走 `NoContent + unsupported_format`）。这条差异登记在 §2.12.2（与 T-09 的 `NotHtml` 并存）。
3. `url` 只透传给 `metadata::extract` 做兜底来源，**不参与分派**（`SC4-E-09`）。

### 2.1.6 PDF 算法（`SC4-D-05…-10`）

**分层与失败面**

| 层 | 输入 | 输出 | 失败 → 码 | 上限 |
| --- | --- | --- | --- | --- |
| L1 对象层 | 字节 | 对象表 + `Root`/`Pages` 引用 | `no_content + corrupt_document`（xref 不可恢复）；`no_content + encrypted_document`（需非空用户密码）；`too_deep`（对象嵌套 > `max_depth`） | 解析对象数 ≤ `min(max_nodes, 4×页数×16)` |
| L2 页树 | `Root` | `Vec<PageHandle>` | `no_content + corrupt_document`（页树缺失）；`too_large(detail=page_count)` | `max_pdf_pages`（默认 500） |
| L3 流 | `/Contents` | 解码后字节 | 未知 Filter → 跳过该流 + `unmapped_glyph` 同族告警 | 单流 ≤ 16 MiB |
| L4 字体 | `/Font` | `char_code → String` | 无 ToUnicode → 计 `unmapped_glyph_count` | 每页字形 ≤ `max_chars_per_page` |
| L5 内容 | 流字节 | `Vec<GlyphRun>` | 截断流 → 保留已解析 run + `corrupt_document` | 单页字符 ≤ `max_chars_per_page`（200,000） |
| L6 版式 | runs + `MediaBox` | 块序列 | 无 | 输出字符 ≤ `max_output_chars`（复用 T-09） |

**L1 对象层（`lexer.rs` / `object.rs`）**

| 步骤 | 规则 | 说明 |
| --- | --- | --- |
| 尾查找 | 从文件尾向前找 `startxref`，读偏移；失败则从头扫描 `N G obj`（恢复模式） | 交叉引用表损坏时用恢复模式，仍失败 → `corrupt_document` |
| 经典 xref | `xref` 表 + `trailer`；`/Prev` 链按偏移升序应用（后出现的条目覆盖先出现的） | 增量更新只取最后一次定义 |
| xref 流 | `/Type /XRef` + `/W [w1 w2 w3]` + `/Index` | 需要 `FlateDecode` |
| 对象流 | `/Type /ObjStm` + `/N` + `/First` | 解出 `objNum offset` 对后按偏移切分 |
| 加密 | `trailer` 有 `/Encrypt` → 解析标准安全处理器，**只用空用户密码校验一次**：通过则按 `/StmF`/`/StrF` 解密后继续；不通过 → 失败（`no_content + encrypted_document`，`detail=encrypted`） | `SC4-D-09`；U-03；见下方「加密子层」 |
| 页数闸门 | 先数 `Pages` 树的 `Count`（若可信）；不可信则遍历计数后再判 | 避免“先解 501 页再拒” |

**加密子层（`SC4-D-09`，U-03 采纳 `SC4-Q-09` 默认口径）**

> 术语**空用户密码（empty user password）**：PDF 标准安全处理器中“用户密码为空串”的情形——文档只设了权限密码（owner password）或 `/P` 受限但允许打开。本文档自述统一用该词；**引用 `SC4-Q-09`/`SC4-E-17` 原文时保留其“空密码”措辞**（同义）。

| 步 | 动作 | 规则 / 判据 | 失败 → 码 |
| --- | --- | --- | --- |
| 1 | 读 `/Encrypt` | `trailer`（或其 `/XRef` 流的 trailer 字典）的 `/Encrypt` 若是间接引用则解析该对象；必须为字典 | `no_content + corrupt_document`（`detail=encrypt_dict`） |
| 2 | 识别处理器 | 仅支持 `/Filter /Standard`；`/V ∈ {1,2,4,5}`、`/R ∈ {2,3,4,5,6}`、`/Length ∈ {40,128,256}` | 不支持 → `no_content + encrypted_document`（`detail=encrypted`） |
| 3 | 派生文件密钥 | R2/R3/R4 用算法 2（MD5 迭代，空用户密码 + `/O` + `/P` + 首元素 ID）；R5 用算法 2.A（SHA-256）；R6 用算法 2.B（hardened hash） | 长度/字段缺失 → 同上 |
| 4 | **空用户密码校验** | R2 用算法 4、R3/R4 用算法 5 比对 `/U`（前 16 字节）；R5/R6 用算法 10 比对 `/U` 的 48 字节 | **不匹配 → `no_content + encrypted_document`（`detail=encrypted`）**，`partial_on_fail=0` |
| 5 | 选择 Crypt Filter | `/StmF`/`/StrF` 指向 `/CF` 中的过滤器（`/V2` RC4、`/AESV2` AES-128、`/AESV3` AES-256、`/Identity` 原样）；参数继承 `defaultCryptFilter` | 引用缺失 → `corrupt_document`（`detail=crypt_filter`） |
| 6 | 应用解密 | 每个间接对象的**字符串**与**流**按 `(obj_num, gen_num)` 派生对象密钥后解密；**解密先于 Filter 解码**（先 RC4/AES-CBC，再 `FlateDecode` 等） | 解密输出长度非块整数倍/填充非法 → `corrupt_document`（`detail=decrypt`） |
| 7 | 排除项 | `/Encrypt` 字典自身、xref 流、`/ID` **不参与解密**；`/Metadata` 流按 `/StrF` 解密后仅用于元数据 | — |

| 支持矩阵（最小子集） | 参数 | 原语（自建，纯安全 Rust） | 说明 |
| --- | --- | --- | --- |
| R2 | `/V 1`、`/Length 40` | MD5 + RC4-40 | 老论文常见 |
| R3 | `/V 2`、`/Length 40..=128` | MD5 + RC4 | — |
| R4 | `/V 4`、`/CF /V2` 或 `/AESV2` | MD5 + RC4 / AES-128-CBC | AES 的 IV 取流/字符串前 16 字节，不随机生成 |
| R5 | `/V 5`、`/R 5` | SHA-256 + AES-256-CBC | 算法 2.A |
| R6 | `/V 5`、`/R 6` | SHA-256/384/512 + AES-256-CBC | 算法 2.B（hardened hash） |

**硬约束（安全面）**

1. **只尝试空用户密码一次**：不生成候选密码、不做字典/暴力、不读配置文件、不请求密码、不联网（`SC4-E-42`）。
2. **不泄漏密码材料**：`detail` 恒为常量 `encrypted`；`/O`、`/U`、`/OE`、`/UE`、派生密钥、解密中间值**绝不**进入 `detail`/`Warning`/`ParseObserver`/`Stats`。
3. **解密失败不 panic**：所有长度/边界检查前置；不 `unwrap`、不索引越界；解密异常一律转 `corrupt_document` 或 `encrypted_document`。
4. **限额不被绕过**：解密后仍走原有闸门（`max_pdf_pages`/`max_chars_per_page`/`max_output_chars`），不因“已解密”而放宽；解密输出计入内存峰值预算。
5. **原语不对外**：MD5/SHA-2/AES/RC4 只作为 `pub(crate)` 的 PDF 解密实现，不进入 `api.rs`/`api_documents.rs`，不提供加密（只提供解密）方向。
6. **确定性**：密钥派生与 CBC 解密为纯函数；AES 的 IV 来自输入字节而非随机源；同一字节必得同一结果（`SC4-E-03`）。

**失败映射（唯一新增语义的是“成功路径”，失败口径不变）**

| 情形 | 结果 | 与 `SC4-E-17` 的关系 |
| --- | --- | --- |
| `/Encrypt` 不存在 | 正常解析 | 不适用 |
| 加密但**空用户密码校验通过** | **继续解析**，`stats.format=Pdf`，产出 `blocks ≥ 1` | 字面“无空密码可解密”不成立 → 不触发失败 |
| 加密且 `/U` 校验失败（需非空用户密码） | `no_content + encrypted_document`、`detail=encrypted`、`blocks`/`text` 为空 | 完全贴合 |
| `/Encrypt` 不可解析/不支持的 `/V`·`/R` | 同上（按“无法在无交互下解密”处理） | 保守取向：不猜、不降级读明文 |

> **不做的降级**：不允许“忽略 `/Encrypt` 直接读明文字节”。加密对象的内容流是密文，解出的会是乱码正文，比稳定失败更糟（会产生伪正文与错误的 `confidence`）。**未验证**：R2–R6 五个版本的兼容性没有真实样本（`§2.12.2 V-13`）；fixture 由脚本按各版本参数合成（§2.7.1）。

**加密原语 KAT 与密钥卫生（评审补充，2026-11-21）**

- **已知答案测试（KAT）**：`sc4_pdf_encrypted_empty_password` 必须在解析 fixture 前先断言四组公开向量：MD5（RFC 1321 A.5）、AES-128/256-CBC（NIST SP 800-38A F.2.1/F.2.5）、RC4（RFC 6229）、SHA-256/384/512（FIPS 180-4 示例）。向量作为 `#[cfg(test)]` 常量内联，**不新增 fixture 文件、不新增用例数**（仍计在 40 个 `sc4_` 内）。
- **常量时间比较**：`/U` 校验必须用固定长度、无提前返回的 XOR 累加比较；禁止用 `==` 或短路比较密钥派生结果。
- **密钥卫生**：派生密钥与中间密钥只存在于栈上局部变量；不得写入 `detail`、日志、`Stats` 或告警；返回前用安全 Rust 的覆盖写清零（不引 `unsafe`、不新增依赖）。
- **失败路径**：任何解密或 KAT 失败均返回 `no_content + encrypted_document`，`detail` 恒为 `encrypted`，不得 panic。
- 若后续允许引入 `subtle`/`zeroize`，可替换手写实现；本轮不新增依赖，白名单仍为 7 条。

**L4 字体映射（`font.rs`）**

| 项 | 规则 | 可复核证据 |
| --- | --- | --- |
| ToUnicode | 解析 `/ToUnicode` CMap 的 `beginbfchar`/`beginbfrange`；目标为 UTF-16BE | 每页 `mapped/umapped` 计数进 `stats.scan.unmapped_glyph_count` |
| 预定义编码 | `WinAnsiEncoding`（CP1252 子集）、`MacRomanEncoding`（子集）、`StandardEncoding` | 只覆盖 ASCII + Latin-1 常用区；其余计 unmapped |
| 无 ToUnicode 且非预定义编码 | **不伪造字符**：该字形计 `unmapped`，不输出 `\u{FFFD}` | `SC4-E-12`“不得伪造字符” |
| 复合字体 | `Type0` + `Identity-H`：必须依赖 ToUnicode；缺失 → 全部 unmapped | 双栏论文 fixture 使用 `Identity-H` + ToUnicode |
| 告警 | `unmapped_glyph_count > 0` → 1 条 `unmapped_glyph`（`detail` 为计数，≤32） | 同码合并 |

**L5 内容流（`content.rs`）**

| 算子 | 处理 |
| --- | --- |
| `BT` / `ET` | 文本对象边界；`ET` 后刷新当前行 |
| `Tf` | 字号 + 字体资源名 → 绑定映射表 |
| `Td` / `TD` / `Tm` / `T*` | 更新文本矩阵（只保留平移与字号缩放，忽略旋转/斜切的精确矩阵） |
| `TL` | 行距（用于 `T*` 的 y 位移） |
| `Tj` / `TJ` / `'` / `"` | 产出 glyph run；`TJ` 内的负调整量（`> -200`）视为“词间空格”，更大位移视为“新行候选” |
| 其他算子 | 忽略（不执行、不解释 JavaScript，`SC4-E-42`） |

> **坐标近似**：只使用 `Tm`/`Td`/`T*` 的平移分量与 `Tf` 的字号，不做 CTM 全矩阵乘（`cm` 只累计缩放因子）。这会让旋转文本的 y 排序退化，但对“论文/报告/讲义”三类目标文档足够；偏差登记在 §2.12.1（`SC4-D-05` 的实现约束）。

**L6 版式（`layout.rs`）**

| 阶段 | 规则 | 阈值 |
| --- | --- | --- |
| 行重建 | 同页内按 `y` 降序（PDF 原点在左下）聚类，容差 `0.3 × 中位字号`；同 `y` 内按 `x` 升序 | 容差用整数“千分之一页高”表示，避免浮点排序键 |
| 块聚类 | 行间距 > `1.6 × 中位字号` → 新块；行首缩进 > `2 × 空格宽` → 新段候选 | 同块行合并为 1 个 `Paragraph`，行间插单个空格 |
| 栏判定 | 页内字符 `x` 直方图（64 桶）；在中部 20%–80% 区间找最宽空谷；谷宽 ≥ `4%` 页宽 **且** 左右两侧字符各 ≥ `35%` → 2 栏 | `SC4-E-13`；`interleave=0` |
| 栏内排序 | 左栏全部（自上而下）→ 右栏全部（自上而下） | 跨栏不交错 |
| 通栏块 | 块宽度 > `60%` 页宽 → 归“通栏流”，按 `y` 输出在左右栏之前 | 论文标题、作者、摘要（`spec.md` §4.2.3-2） |
| 页眉/页脚 | 顶部/底部 `12%` 页高区域内、单行、字符 ≤80，且（跨页重复 ≥2 次 ∨ 形态为页码）→ 剥离 | `SC4-E-14` |
| 页码形态 | 纯数字、罗马数字（`i/v/x/l/c/d/m`）、`第 N 页`、`Page N of M`、`- N -` | 只在该区域内判定，**禁止全局删数字** |
| 跨页合并 | 上页末块与下页首块同为 `Paragraph`，且（末行无 `。．.!?！？；;` ∨ 下页首字符为小写字母/连接词）→ 合并，合并处插单个空格 | `SC4-E-15`；标题/列表/代码/表格不合并 |
| 剥离记录 | `StripRecord { reason, path_summary="p{n}.header", chars, count }` | 页码进 `path_summary`（U-06） |

**扫描件判定（`scan.rs`，`SC4-D-06`）**

| 项 | 计算 | 阈值 | 说明 |
| --- | --- | --- | --- |
| 每页可还原字符 | `page_chars = Σ glyph_run.text.chars().count()`（只计成功映射的字形） | `< min_text_layer_chars_per_page`（默认 20） | 单页判 `scanned_page` |
| 文本覆盖率 | `coverage_bp = 文本行纵向高度之和 ÷ 页高 × 10000`（去重叠） | `< min_text_coverage × 10000`（默认 `0.02 → 200`） | 可复算；整数 |
| 页面判扫描件 | 上述任一条件成立 | — | 计入 `scanned_page_count` |
| 全文判扫描件 | `scanned_page_count == page_count` **且** 无任何可映射字符 | — | `needs_ocr=true` + `text` 为空 + `no_content + scanned_pdf` |
| 混合文档 | 部分页扫描件 | 有正文页则**成功返回**，`stats.scan.needs_ocr=true`、`scanned_page_count < page_count` | 上层可对缺页走多模态 |
| 不做的 | 不栅格化、不 OCR、不调模型、不联网、不读图像 XObject 像素 | — | `SC4-E-16`、`SC4-E-42` |

**元数据（`meta.rs`，`SC4-E-19`）**

| 优先级 | 来源 | 字段 |
| --- | --- | --- |
| 1 | `/Info` 字典（`/Title`/`/Author`/`/CreationDate`/`/Lang`） | 全部 4 项 |
| 2 | XMP（`dc:title`/`dc:creator`/`dc:date`/`dc:language`） | 全部 4 项 |
| 3 | 文件名主干（去扩展名、去首尾空白） | 仅 `title` |
| 失败 | 三者全空 | `title_missing` |

- `CreationDate` 支持 `D:YYYYMMDDHHmmSS±HH'MM'`；不可解析 → `None` + `published_at_invalid`（复用 T-09 告警码）。
- `language` 复用 T-09 的 BCP-47 子集校验；非法 → `und` + `language_invalid`。

**PDF 上限（`SC4-E-20`）**

| 项 | 默认 | 越界 | `detail` |
| --- | --- | --- | --- |
| `max_pdf_pages` | 500 | `too_large` | `page_count` |
| `max_chars_per_page` | 200,000 | `too_large` | `page_chars` |
| `max_output_chars` | 2,000,000（复用 T-09） | `too_large` | `output_chars` |
| 输入字节 | `max_input_bytes` 8 MiB（复用 T-09） | `too_large` | `input_bytes` |

> **不静默截断**：超限一律失败（`truncated=false`），与 `SC4-E-20` 的“不得静默截断后返回成功”一致。

### 2.1.7 DOCX 算法（`SC4-D-11…-14`）

**只读 ZIP（`zip.rs`）**

| 步骤 | 规则 | 限额（默认） |
| --- | --- | --- |
| EOCD 定位 | 从尾部向前找 `PK\x05\x06`（最多 64 KiB 回扫） | — |
| 中央目录 | 逐条读 `name`/`compressed_size`/`uncompressed_size`/`method`/`crc32` | 条目数 ≤ `max_docx_entries`（10,000） |
| **预检** | `Σ uncompressed_size ≤ max_docx_uncompressed_bytes`（64 MiB）；`uncompressed ÷ max(compressed,1) ≤ max_docx_compression_ratio`（100:1） | 超限 → `too_large(detail=uncompressed_bytes)`，**不解压任何条目** |
| 解压 | `method=0`（stored）或 `8`（deflate → `flate2::Decompress`）；其余方法 → `no_content + unsupported_format` | — |
| **解压中复检** | 每条目输出累计计数，超过预检值 → 立即中止并 `too_large` | 防伪造 `uncompressed_size`（`SC4-D-12`） |
| 必需件 | `[Content_Types].xml` 与 `word/document.xml` 必须存在；`word/document.xml` 必须能作为 XML 起始 | 缺失 → `no_content + corrupt_document` |
| 不做的 | 不落临时文件、不写磁盘、不执行宏（`vbaProject.bin` 忽略）、不解析外部关系（`TargetMode="External"` 忽略） | `SC4-E-06`/`SC4-E-42` |

**XML 事件层（`docx/xml.rs`，唯一 `use quick_xml`）**

| 自有事件 | 来源 | 说明 |
| --- | --- | --- |
| `StartElement(local, attrs)` | `quick_xml::events::Event::Start` | 只保留本地名（去命名空间前缀）与必要属性（`w:val`、`w:type`、`r:id`） |
| `EndElement(local)` | `Event::End` | — |
| `Text(raw)` | `Event::Text` | 由 `BytesText::unescape` 解码实体；非法 UTF-8 → `invalid_encoding` |
| `EmptyElement(local, attrs)` | `Event::Empty` | 自闭合（`w:br`/`w:tab`/`w:drawing` 引用） |

- **不使用 `quick_xml` 的 serde 特性**（`default-features=false`，不加 `serialize`），避免把 `serde` 拉进依赖闭包。
- 深度：`w:tbl` 嵌套 > `max_depth`（256）→ `too_deep`（`detail=depth`）；嵌套表只保留最内层文本。

**样式与标题层级（`style.rs`，`SC4-D-13`）**

| 优先级 | 信号 | 映射 |
| --- | --- | --- |
| 1 | 段落 `w:pStyle w:val` → `styles.xml` 的 `w:name w:val` | `Heading 1..6`、`heading 1..6`、`标题 1..6`、`Title`（→1）→ `Heading.level = 1..6` |
| 2 | `styles.xml` 的 `w:pPr/w:outlineLvl w:val`（0..5） | `level = val + 1` |
| 3 | `numbering.xml` 的 `ilvl`（0..8）且样式带 `w:numPr` | `level = min(ilvl + 1, 6)` |
| 冲突 | 三者都存在 | 按 1 > 2 > 3 取值；**不叠加** |
| 缺失 | 无样式/无大纲/无编号，仅有加粗大字 | 输出 `Paragraph`，**不猜测标题**（`spec.md` §4.3.3-1） |
| 越界 | 任何来源给出 0 或 >6 | **clamp 到 `1..=6` 并静默**（`SC4-D-13` 注）：`SC4-E-22` 只要求“不得产生 `level=0` 或 `level>6`”，未要求告警；不新增第 13 个 `WarningCode` 变体 |

**正文层（`body.rs`）**

| OOXML 元素 | 输出 | 规则 |
| --- | --- | --- |
| `w:p` | 块边界 | 段落内所有 `w:r/w:t` 拼接；`w:br` → `\n`（硬换行）；`w:tab` → `\t`（归一为一个空格） |
| `w:r/w:t` | 文本 | `xml:space="preserve"` 时保留首尾空格；否则按 T-09 的 `collapse` 规则折叠 |
| `w:del` / `w:delText` | **跳过整棵子树** | `SC4-D-14`；计 `StripReason::RevisionDeleted` |
| `w:ins` | **保留子文本、丢标记** | `SC4-E-27` 的“保留插入文本但去掉标记” |
| `w:vanish` | 跳过该 run | `StripReason::HiddenText` |
| `w:commentReference` / `w:commentRangeStart` | 删除标记、不输出内容 | 批注正文在 `comments.xml`，**不读** |
| `w:fldSimple` / `w:instrText` | 丢弃域代码；`w:fldSimple` 的显示文本保留 | 页码域不进入正文 |
| `w:hyperlink` | 保留子文本、丢弃 `r:id` | 与 Markdown 链接同口径（只留文本） |
| `w:sectPr` / `w:headerReference` | 忽略（页眉页脚不读） | `SC4-E-27` |
| `w:drawing` / `wp:docPr` | `descr` 或 `title` → alt；装饰词丢弃 | 见下表 |
| `w:tbl` | 转 `table.rs` | — |

**列表（`SC4-E-23`）**

| 信号 | 判定 | 输出 |
| --- | --- | --- |
| `w:numPr` 存在且 `w:numId` 指向的 `numbering.xml` 抽象编号 `w:numFmt` ≠ `bullet` | 有序 | `ListItem { ordered: true }` |
| `w:numFmt = bullet` | 无序 | `ListItem { ordered: false }` |
| 嵌套 `ilvl > 0` | 不新增块类型 | 文本前加 `2 × ilvl` 个空格，`ordered` 取该层 `numFmt` |
| 无 `w:numPr` 但 `w:pStyle` 为 `ListParagraph` | **不猜** | 输出 `Paragraph`（`SC4-E-23` 只要求“带项目符号或编号属性”） |

**表格（`table.rs`，`SC4-E-24`）**

| 项 | 规则 |
| --- | --- |
| 行 | 每个 `w:tr` → 1 个 `TableRow` |
| 单元格 | `w:tc` 文本 `trim` 后进 `cells`；`w:gridSpan` 展开为**多个相同文本**？→ **不展开**：合并单元格只输出 1 个格 |
| `w:vMerge`（纵向合并） | 延续格（`w:val="continue"`）**输出空串**，避免重复文本（`cell_dup=0`） |
| 上限 | `cells ≤ 64`（超出截断 + `table_cells_truncated`）；每格 ≤4096 |
| 嵌套表 | 只取最内层 `w:tbl`，外层该 `w:tc` 的文本拼接为 1 个单元格 |

**脚注（`footnote.rs`，`SC4-E-25`）**

| 项 | 规则 |
| --- | --- |
| 引用 | `w:footnoteReference w:id` 按**文档出现顺序**重编为 1..N，行内保留 `[n]` |
| 定义 | `footnotes.xml` 的 `w:footnote`（`w:type="normal"`）按源顺序输出 `Footnote` 块；`separator`/`continuationSeparator` 跳过 |
| 尾注 | `endnotes.xml` 同规则，编号接在脚注之后 |
| 未引用的定义 | 仍输出为 `Footnote`（不丢内容），但不占引用编号 |

**图片替代文本（`SC4-E-26`）**

| 项 | 规则 |
| --- | --- |
| 取值 | `wp:docPr@descr` 优先，其次 `@title`；空 → 丢弃 |
| 装饰词 | 扩 T-09 的 `DECORATIVE_ALT`：新增 `image`/`photo`/`picture`/`graphic`/`图片`/`配图`/`icon`/`logo`（小写整词匹配） |
| 输出 | 非装饰 → 独立 `Paragraph` 插在原位置；不读图片二进制、不联网 |

**元数据（`meta.rs`）**

| 字段 | 来源优先级 |
| --- | --- |
| `title` | `docProps/core.xml` 的 `dc:title` > 首个 `Heading` > 文件名主干 → 全空则 `title_missing` |
| `byline` | `dc:creator` > `cp:lastModifiedBy` > `None` |
| `published_at` | `dcterms:created` > `dcterms:modified` > `None`（保留原偏移） |
| `language` | `dc:language` > `und` |

### 2.1.8 Markdown 算法（`SC4-D-15…-17`）

**解析配置**

| 项 | 取值 | 理由 |
| --- | --- | --- |
| crate | `pulldown-cmark = "=0.13.0"`（`default-features = false`） | 关掉 `getopts`（CLI 二进制）与 `html`（渲染器），只留解析器；实测 MIT / MSRV 1.71.1 / 默认 `forbid(unsafe_code)`（§2.4.3） |
| 开启选项 | `ENABLE_TABLES`、`ENABLE_FOOTNOTES`、`ENABLE_STRIKETHROUGH` | `SC4-E-34`/`-35` 需要 GFM 表格与脚注；`~~` 需删除线 |
| 不开启 | `ENABLE_SMART_PUNCTUATION`、`ENABLE_HEADING_ATTRIBUTES`、task list、math | 避免改变原文标点，避免产生第 8 类语义 |
| 输入 | `decode::decode` 的文本（BOM 已剥、CRLF→LF、UTF-8 严格） | 复用 T-09（`internal/decode.rs:1-100`） |
| 不做的 | 不渲染 HTML、不解析 front matter（默认）、不请求远程资源、不执行脚本 | `SC4-E-36`、`SC4-E-42` |

**块级映射（`markdown/mod.rs`）**

| 事件 | 输出 | 规则 |
| --- | --- | --- |
| `Start(Heading{level})` + 内联 + `End` | `Heading { level }` | `level ∈ 1..=6`（pulldown-cmark 保证）；ATX 与 Setext 同路径 |
| `Start(Paragraph)` … `End` | `Paragraph` | 软换行折叠为 1 个空格；硬换行（`HardBreak` 事件）→ `\n` |
| `Start(List(ordered))` + `Start(Item)` | `ListItem { ordered }` | 嵌套 item 按源顺序展开，文本前加缩进空格；不新增块类型 |
| `Start(BlockQuote)` | `Quote` | 连续引用行合并为 1 个 `Quote`；嵌套 `>>` 不新增类型，文本去前缀 |
| `Start(CodeBlock(kind))` … `End` | `CodeBlock { lang }` | `lang` 取围栏信息串首个词（≤32，超出截断）；缩进/空格/空行逐字保留；**未闭合围栏**到文末 + `unclosed_fence` 告警 |
| `Start(Table)` + `Start(TableHead)`/`Start(TableRow)` | `TableRow { cells }` | 分隔行不产生块；每行单元格数按实际输出；与表头列数不一致 → `table_column_mismatch` 告警（不补空列、不失败） |
| `FootnoteReference(id)` | 行内 `[n]` | 按引用出现顺序重编 1..N |
| `Start(FootnoteDefinition(id))` | `Footnote` | 定义顺序按源文档顺序；未引用的定义仍输出 |
| `Html` / `InlineHtml` | 见 `htmlfrag.rs` | 剥标签保文本；`script`/`style`/`iframe`/`object`/`embed` 连内容一起丢 |
| `Rule` | **不产生块** | 分隔线不是正文；计入 `stripped_char_count`？→ 不计（无文本） |
| `TaskListMarker` | 文本前缀 `[ ]`/`[x]` 剥离 | 不新增块类型 |

**行内文本化（`markdown/inline.rs`，`SC4-E-37`）**

| 语法 | 处理 |
| --- | --- |
| `[text](url)` / `![alt](url)` 的链接部分 | 只输出 `text`，**丢弃 URL**（`url_leak=0`） |
| 图片 | `alt` 非装饰 → 独立 `Paragraph`（插原位）；装饰/空 → 丢弃 |
| `*`/`_`/`~~` 强调 | 剥离标记，保留文本 |
| `` `code` `` | 去反引号，保留文本（不折叠空白） |
| `\` 转义 | `/` 还原为字面字符 |
| 自动链接 `<url>` | 只保留 URL 文本？→ **丢弃**（与链接同口径，避免 `http://` 字面量进入输出 → 便于 `SC4-E-42` 的源码/输出扫描） |

**HTML 片段（`htmlfrag.rs`，`SC4-D-16`）**

| 步骤 | 规则 | 说明 |
| --- | --- | --- |
| 1 | 识别 `<script`/`<style`/`<iframe`/`<object`/`<embed` 开标签，跳到对应闭标签（不嵌套匹配，遇到 `>` 后继续找 `</...>`） | 内容整段丢弃（`script_leak=0`） |
| 2 | 其余标签逐字符跳过 `<...>`（处理 `<` 后非字母的情况为字面 `<`） | `SC4-E-36` |
| 3 | 实体解码：`&amp;`/`&lt;`/`&gt;`/`&quot;`/`&#NN;`/`&#xNN;` | 非法实体保留字面（与 T-09 的 `U-10` 双保险口径一致） |
| 4 | 剩余文本若全空白 → 不产生块；否则作为当前块的内联文本 | `<div>正文</div>` → `Paragraph("正文")` |
| 5 | 不解析属性、不加载 `src`/`href`、不解析 DTD/外部实体 | 纯字符扫描，无网络面 |

**front matter（`SC4-D-17`，U-04）**

| 开关 | 行为 |
| --- | --- |
| `enable_md_front_matter = false`（默认） | **不识别**，`---` 首块按普通文本解析（产生 `Paragraph("---")` 等 1–3 个噪声块） |
| `enable_md_front_matter = true` | **本轮不实现**：识别与剥离需要新增第 7 个 `StripReason` 变体（`FrontMatter`），本切片把变体数控制在 6 个；`validate` **不拒绝**该值（与 `spec.md` §7.4 的允许范围一致），实现时按 `false` 处理并追加 1 条 `other`（`detail=front_matter_unsupported`） |

> **取舍说明（`SC4-D-17` 注）**：front matter 的“解析/剥离/保留”三态由 `SC4-Q-08` 裁决；本设计只锁定默认态（不识别、原文保留），`true` 分支留待裁决后另开一轮，避免在本切片引入新的剥离原因与新的金标口径。

## 2.2 接口设计

### 2.2.1 总体设计

| 组 | 接口 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| E-1 入口 | `pipeline::parse` / `parse_observed` | **稳定** | 签名不变；内部前置分派 |
| E-2 请求与选项 | `ParseRequest`（不变）/ `ParseOptions`（+9 字段）/ `validate` | **稳定** | 新增字段全部 `Option`/有默认；`ParseRequest` 零改动 |
| E-3 结果 | `ParseOutcome` / `ParseDocument` / `ParseFailure` | **稳定** | 不变 |
| E-4 块/元数据/统计 | `Block`（不变）/ `Metadata`（不变）/ `Stats`（+4 字段） | **稳定** | 新字段有默认；T-09 路径填 `Html`/`0`/`None`/`None` |
| E-5 告警与失败码 | `WarningCode`（+12）/ `FailureCode`（不变） | **稳定** | `CONTRACT_VERSION` 保持 1（`SC4-D-19`） |
| E-6 规则表 | `rules::DOC_LIMITS`（新增只读常量） | **稳定** | 文档阈值集中登记，防散落 |
| E-7 新增公共类型 | `api_documents::{OutputFormat, ScanStats, DocumentStats}` | **稳定** | 与 `api.rs` 分离，控制单文件行数（U-07） |
| E-8 内部端口 | `internal::format::dispatch` / `internal::documents::parse_document` | **`pub(crate)`** | 不对外暴露，避免扩大公共面 |

**版本策略**：`rules::CONTRACT_VERSION` 保持 **1**。理由：`Stats` 新增字段全部有默认、`WarningCode`/`StripReason` 新增变体但无 `impl`、`FailureCode` 零新增；`test_contract_version_is_one`（`api.rs:457-460`）必须继续通过（`SC4-E-40`）。`spec.md` §5.5-9 的“新增可选字段提升次版本”在单值 `u16` 下无法表达，登记为偏差（§2.12.1）。

### 2.2.2 接口清单

**E-1 · 入口（签名不变）**

```rust
/// 解析文档字节（HTML/PDF/DOCX/Markdown）为正文块序列与元数据。
///
/// # 副作用
/// 无。不写文件、不联网、不读写数据库、不读环境变量、不读系统时钟。
/// # 幂等性
/// 幂等。同一份 `html_bytes`/`url`/`content_type`/`options` 必产生逐字节相同输出。
/// # 失败时的部分输出
/// 不产生。`Err` 时不含 `blocks`/`text`。
/// # 全局状态
/// 不持有。
pub fn parse(request: &ParseRequest<'_>) -> ParseOutcome;
pub fn parse_observed(request: &ParseRequest<'_>, observer: &dyn ParseObserver) -> ParseOutcome;
```

| 项 | 内容 |
| --- | --- |
| 前置条件 | `options` 可含 T-10 新字段；`parse` 内部先 `validate()` |
| 后置条件 | `Ok`：`blocks ≥ 1`、`text` 非空、`confidence ∈ 0..=100`、`stats.format` 为其一；`Err`：`code` 在 9 变体内、`stats` 为 `PartialStats` |
| 异常映射 | 全部映射到 `FailureCode`；不泄漏 `flate2`/`quick_xml`/`pulldown_cmark` 的类型 |
| 变化 | 仅新增内部前置分派；HTML 路径行为不变 |

**E-2 · 请求与选项（`ParseOptions` +9 字段）**

```rust
pub struct ParseOptions {
    // —— T-09 既有 12 字段（语义不变）——
    pub max_input_bytes: usize,
    pub max_nodes: usize,
    pub max_depth: u16,
    pub max_output_chars: usize,
    pub min_text_chars: usize,
    pub min_confidence: u8,
    pub link_density_threshold: u8,
    pub keep_tables: bool,
    pub keep_image_alt: bool,
    pub keep_footnotes: bool,
    pub store_raw: bool,
    pub reference_year: Option<u16>,
    // —— T-10 新增 9 字段（全部有默认）——
    pub max_pdf_pages: usize,                    // 500，1..=2_000
    pub max_chars_per_page: usize,               // 200_000，1..=1_000_000
    pub min_text_layer_chars_per_page: usize,    // 20，0..=10_000
    pub min_text_coverage: u16,                  // 2（万分比），0..=10_000
    pub max_docx_uncompressed_bytes: u64,        // 67_108_864，1..=268_435_456
    pub max_docx_compression_ratio: u16,         // 100，1..=1_000
    pub max_docx_entries: usize,                 // 10_000，1..=100_000
    pub enable_md_front_matter: bool,            // false
    pub format_hint: Option<String>,             // None，≤255
}
```

| 项 | 内容 |
| --- | --- |
| 类型安全 | 全部标量 + `Option<String>`；`min_text_coverage` 以**万分比整数**表达（`SC4-D-06`），与 `spec.md` §7.4 的浮点语义等价且可复算；文档注释写明“万分比” |
| 默认值 | `Default` 实现追加 9 行；`min_text_coverage = 2`（等价 0.02） |
| 校验 | `validate()` 追加 8 段范围判定 + `format_hint.as_ref().map_or(true, \|h\| h.len() <= 255)`；`enable_md_front_matter` 是 `bool`，无越界 |
| 越界 | `invalid_option(detail=字段名)`，与 T-09 一致 |
| 兼容 | F-14 证明既有 5 处构造点走 `Default`/`..Default::default()` ⇒ 追加字段不破坏编译 |

**E-3 · 结果（不变）**：`ParseOutcome`/`ParseDocument`/`ParseFailure` 与 T-09 `api.rs:103-146` 完全一致，无新增/删除字段。

**E-4 · 块/元数据/统计（`Stats` +4 字段）**

```rust
pub struct Stats {
    // —— T-09 既有 ——
    pub input_bytes: usize,
    pub node_count: usize,
    pub max_depth_seen: u16,
    pub block_count: usize,
    pub char_count: usize,
    pub stripped_region_count: usize,
    pub stripped_char_count: usize,
    pub unknown_entity_count: usize,
    pub truncated: bool,
    pub metadata_sources: MetadataSources,
    pub strips: Vec<StripRecord>,
    // —— T-10 新增 4 字段 ——
    pub format: OutputFormat,                 // Html | Pdf | Docx | Markdown
    pub page_count: usize,                    // PDF 必填；其他 0
    pub scan: Option<ScanStats>,              // 非 PDF 为 None
    pub docx_uncompressed_bytes: Option<u64>, // 非 DOCX 为 None
}
```

| 项 | 内容 |
| --- | --- |
| T-09 路径取值 | `format=Html`、`page_count=0`、`scan=None`、`docx_uncompressed_bytes=None`（`build_stats` 内固定） |
| 构造点 | 只改 `stats.rs:94` 的 `Stats { … }` 字面量（+4 行）；`test_stats_ten_fields` 只读既有字段，**不受影响**（F-15） |
| 语义复算 | `page_count` = 页树页数；`scan.text_layer_chars` = 成功映射字形字符数；`scan.scanned_page_count` = 判扫描件的页数；`docx_uncompressed_bytes` = 实际解压总量 |

**E-5 · 告警与失败码**

```rust
pub enum WarningCode {
    // —— T-09 既有 12 变体（不变）——
    EncodingDeclarationMismatch, UnknownEntity, AuthorMissing, BylineTruncated,
    PublishedAtInvalid, LanguageInvalid, HighLinkDensity, TableDropped,
    TableCellsTruncated, TableRowNoise, FootnotesDropped, Other,
    // —— T-10 新增 12 变体 ——
    FormatDeclarationMismatch,  // 魔数与 content_type 冲突
    UnsupportedFormat,          // .doc/RTF/ODT/EPUB/未知
    EncryptedDocument,          // 加密且空用户密码不可解密
    CorruptDocument,            // 损坏/截断/缺件
    EmptyDocument,              // 无页/全空且无图像
    ScannedPdf,                 // 扫描件信号
    UnmappedGlyph,              // 未映射字形
    RunningHeader,              // 页眉被剥离
    RunningFooter,              // 页脚被剥离
    PageNumber,                 // 页码被剥离
    UnclosedFence,              // Markdown 未闭合围栏
    TableColumnMismatch,        // Markdown/表格列数不一致
}
// FailureCode 完全不变（9 变体，SC4-D-21）
```

| 项 | 内容 |
| --- | --- |
| 合并规则 | 沿用 T-09：同码**相邻**合并累加 `count`；总数 >200 → 前 199 + `Other`，`truncated=true` |
| `detail` | ≤32 字符 + `…`（`text::truncate32`）；页码/页数/计数写十进制 |
| 影响面 | F-16 证明无 `impl`、无穷尽 `match` ⇒ 追加变体不破坏编译；T-09 的 `test_warning_cap_200` 只使用 `UnknownEntity`/`Other`，不受影响 |

**E-6 · 规则表（`rules.rs` 追加只读常量）**

```rust
/// 文档格式阈值（只读；ParseOptions 的默认值来源）。
pub const DOC_LIMITS: DocLimits = DocLimits { /* 8 个标量 */ };
/// 扫描件判定的万分比阈值上界。
pub const COVERAGE_BP_SCALE: u32 = 10_000;
/// 页码与页眉页脚形态（正则不可用，用前缀/数字判定函数代替）。
pub const PAGE_NUMBER_FORMS: &[&str] = &["第 ", "Page "];
```

| 项 | 内容 |
| --- | --- |
| 集中登记 | 所有文档阈值与形态词只出现在 `rules.rs`，PDF/DOCX/MD 模块只读 |
| 禁止 | 不写域名、不写 URL、不写正文词表 |

**E-7 · 新增公共类型（`api_documents.rs`）**

```rust
/// 输出格式；未知格式不会出现在成功结果中。
pub enum OutputFormat { Html, Pdf, Docx, Markdown }

/// 扫描件信号与文本层统计；仅 PDF 有值。
pub struct ScanStats {
    pub needs_ocr: bool,
    pub scanned_page_count: usize,
    pub text_layer_chars: usize,
    pub unmapped_glyph_count: usize,
}

/// 文档格式的汇总统计（供 Stats 的 3 个可选字段组合使用）。
pub struct DocumentStats {
    pub page_count: usize,
    pub scan: Option<ScanStats>,
    pub docx_uncompressed_bytes: Option<u64>,
}
```

| 项 | 内容 |
| --- | --- |
| 稳定性 | 稳定；`OutputFormat` 新增变体属破坏性（调用方 `match` 会失效），因此**不设 `#[non_exhaustive]`**，改为在 `CONTRACT_VERSION` 文档里登记“新增格式即主版本变更” |
| 副作用 | 纯值类型，无副作用、无全局状态 |

**E-8 · 内部端口（`pub(crate)`，不对外）**

```rust
// internal/format.rs
pub(crate) enum FormatDecision { Empty, Html, Pdf, Docx, Markdown, Unknown }
pub(crate) fn dispatch(bytes: &[u8], options: &ParseOptions, content_type: Option<&str>) -> Dispatch;

// internal/documents/mod.rs
pub(crate) fn parse_document(
    bytes: &[u8], decision: FormatDecision, options: &ParseOptions,
    content_type: Option<&str>, url: Option<&str>,
) -> ParseOutcome;
```

| 项 | 内容 |
| --- | --- |
| 前置 | `dispatch` 已校验 `max_input_bytes`；`bytes` 非空 |
| 后置 | 返回 `ParseOutcome`；失败时 `blocks`/`text` 为空 |
| 异常映射 | 文档分支内部错误一律转 `FailureCode`；**不透出第三方错误类型** |

**调用示例（调用方视角，`tests/` 内可编译）**

```rust
use sc_parser::api::{ParseOptions, ParseOutcome, ParseRequest};
use sc_parser::pipeline::parse;

let bytes = std::fs::read("fixtures/docs/rt03/notes.md").expect("fixture 存在");
let mut options = ParseOptions::default();
options.format_hint = Some("notes.md".to_owned());
let request = ParseRequest { html_bytes: &bytes, url: None,
    content_type: Some("text/markdown"), options };
match parse(&request) {
    ParseOutcome::Ok(doc) => {
        assert_eq!(doc.stats.format.as_str(), "markdown");
        assert_eq!(doc.stats.block_count, doc.blocks.len());
    }
    ParseOutcome::Err(failure) => eprintln!("{}", failure.code),
}
```

> 说明：示例中的 `fixtures/docs/...` 是**实现阶段目标路径**（当前不存在，F-9）；URL/路径字面量只在 `tests/`，不违反 `SC4-E-42` 的 `crates/sc-parser/src` 扫描范围。
## 2.3 数据模型

### 2.3.1 设计目标

1. **与 `spec.md` §7 的术语一一对应**：`ParseRequest`/`ParseOptions`/`ParseDocument`/`Block`/`Metadata`/`Stats`/`FailureCode` 七个概念不新增同义词；T-10 只追加**字段与变体**。
2. **成功与失败互斥**：由 `enum` 保证，不引入“空字段 + ok 标志”。
3. **零拷贝输入、全 owned 输出**：输入仍是 `&'a [u8]`；输出 owned（可跨线程送回 `sc-ingest`）。
4. **可复算**：`stats` 的 10 个既有项 + 4 个新增项都能由“输入 + 输出 + 中间计数”重算，不需要额外上下文。
5. **不使用技术字段**：不引入 `id`/`created_at`/`version`；`sc-parser` 不生成实体。
6. **兼容策略**：只做“新增可选字段 + 新增枚举变体 + 零失败码新增”，因此不存在数据迁移；唯一的兼容风险是调用方对 `WarningCode`/`OutputFormat` 的穷尽 `match`（§2.2.2 E-5/E-7）。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam shadowing false
skinparam classAttributeIconSize 0

class ParseRequest {
  html_bytes : &[u8]
  url : Option<&str>
  content_type : Option<&str>
  options : ParseOptions
}

class ParseOptions {
  max_input_bytes : usize
  .. T-09 既有 12 字段 ..
  max_pdf_pages : usize
  max_chars_per_page : usize
  min_text_layer_chars_per_page : usize
  min_text_coverage : u16
  max_docx_uncompressed_bytes : u64
  max_docx_compression_ratio : u16
  max_docx_entries : usize
  enable_md_front_matter : bool
  format_hint : Option<String>
  validate() : Result
}

class Stats {
  .. T-09 既有 11 字段（含 strips） ..
  format : OutputFormat
  page_count : usize
  scan : Option<ScanStats>
  docx_uncompressed_bytes : Option<u64>
}

class OutputFormat <<enum>> {
  Html
  Pdf
  Docx
  Markdown
}

class ScanStats {
  needs_ocr : bool
  scanned_page_count : usize
  text_layer_chars : usize
  unmapped_glyph_count : usize
}

class DocumentStats {
  page_count : usize
  scan : Option<ScanStats>
  docx_uncompressed_bytes : Option<u64>
}

class ParseOutcome <<enum>> {
  Ok(ParseDocument)
  Err(ParseFailure)
}

class ParseDocument {
  blocks : Vec<Block>
  text : String
  metadata : Metadata
  confidence : u8
  warnings : Vec<Warning>
  stats : Stats
}

class Block <<enum>> {
  Heading
  Paragraph
  ListItem
  Quote
  CodeBlock
  Footnote
  TableRow
}

class WarningCode <<enum>> {
  .. T-09 12 变体 ..
  FormatDeclarationMismatch
  UnsupportedFormat
  EncryptedDocument
  CorruptDocument
  EmptyDocument
  ScannedPdf
  UnmappedGlyph
  RunningHeader
  RunningFooter
  PageNumber
  UnclosedFence
  TableColumnMismatch
}

ParseRequest "1" *-- "1" ParseOptions
ParseOutcome "1" *-- "0..1" ParseDocument
ParseDocument "1" *-- "1..*" Block
ParseDocument "1" *-- "1" Stats
ParseDocument "1" *-- "1" Metadata
ParseDocument "1" *-- "0..*" Warning
Stats "1" *-- "0..1" ScanStats
Stats "1" *-- "1" OutputFormat
Stats "1" *-- "0..1" DocumentStats
Warning "1" *-- "1" WarningCode
@enduml
```

**契约扩展清单（全部可回查，含对 T-09 的影响面）**

| 对象 | 变更 | 默认/取值 | T-09 影响 | 证据 |
| --- | --- | --- | --- | --- |
| `ParseRequest` | **无** | — | 6 处构造点不动 | F-13 |
| `ParseOptions` | +9 字段 | 见 §2.2.2 E-2 | 5 处构造点走 `Default`/`..`，不破编译 | F-14 |
| `validate` | +8 段判定 + `format_hint` 长度 | 越界 → `invalid_option` | `test_options_default_matches_spec` 仍通过（默认值合法） | `api.rs:463-470` |
| `Stats` | +4 字段 | `Html`/`0`/`None`/`None` | `test_stats_ten_fields` 只读值，仍通过 | F-15 |
| `WarningCode` | +12 变体 | — | 无 `impl`/无穷尽 `match`，不破编译 | F-16 |
| `StripReason` | +6 变体（`RunningHeader`/`RunningFooter`/`PageNumber`/`Comment`/`RevisionDeleted`/`HiddenText`） | — | `test_strip_cap_2000` 只用 `Structural`，不破 | `stats.rs:148-158` |
| `FailureCode` | **无** | — | `test_failure_codes_unique` 仍 8+1 | `api.rs:472-490` |
| `CONTRACT_VERSION` | 保持 **1** | — | `test_contract_version_is_one` 仍通过 | `api.rs:457-460` |
| `Block` / `Metadata` | **无** | — | 零影响 | — |

**生命周期与所有权**

| 对象 | 创建时机 | 销毁 | 所有权 |
| --- | --- | --- | --- |
| `ParseRequest<'a>` | 调用方 | 调用返回 | 借用 |
| `ParseOptions`（21 字段） | 调用方（`Default`） | 随请求 | 值；`Clone` 含 1 个 `String` 但仍廉价 |
| `ParseDocument` | `documents/mod.rs` 末段 / T-09 流水线末段 | 调用方 | 独占（`Vec`/`String` owned） |
| `Stats` / `ScanStats` | 统计装配阶段 | 随文档 | 独占；`scan` 仅 PDF |
| `ParseFailure` | 任一失败点（`documents::fail`） | 调用方 | 独占；`stats` 为 `PartialStats` |

**文档分支状态流转（决定失败优先级）**

```plantuml
@startuml
[*] --> Sniff
Sniff --> Empty : 0 字节
Sniff --> TooLarge : > max_input_bytes
Sniff --> Unknown : 无特征
Sniff --> Pdf : %PDF-
Sniff --> Docx : PK + 必需件
Sniff --> Markdown : 文本特征
Pdf --> PdfOpen : 读 xref
PdfOpen --> Encrypted : /Encrypt 且空用户密码校验失败（需非空用户密码）
PdfOpen --> PdfDecrypt : /Encrypt 且空用户密码校验通过
PdfOpen --> Corrupt : xref/页树不可恢复
PdfOpen --> PageLoop : 未加密且页数 ≤ 上限
PdfDecrypt --> Corrupt : 解密/Crypt Filter 失败
PdfDecrypt --> PageLoop : 解密成功且页数 ≤ 上限
PageLoop --> Scanned : 全部页判扫描件
PageLoop --> Layout : 有正文
Layout --> EmitPdf : 栏序 + 跨页合并
Docx --> ZipPrecheck
ZipPrecheck --> TooLargeZip : 条目/体积/压缩比超限
ZipPrecheck --> DocxCorrupt : 非 ZIP/缺件
ZipPrecheck --> DocxBody : 解压 + 事件流
DocxBody --> EmitDocx
Markdown --> EmitMd
EmitPdf --> Confidence
EmitDocx --> Confidence
EmitMd --> Confidence
Confidence --> Ok : confidence ≥ min_confidence
Confidence --> BelowThreshold : confidence < min_confidence
Empty --> Err
TooLarge --> Err
TooLargeZip --> Err
Unknown --> Err
Encrypted --> Err
Corrupt --> Err
DocxCorrupt --> Err
Scanned --> Err
BelowThreshold --> Err
Err --> [*]
Ok --> [*]
@enduml
```

### 2.3.3 与 `sc-core::Source` 的字段映射（沿用 T-09 的 `U-01` 结论）

| `Metadata` / 输出字段 | `sc-core::Source` 实际字段 | 状态 |
| --- | --- | --- |
| `title` | `title: Option<String>` | 可映射 |
| `byline` | `author: Option<String>` | 可映射（字段名不同，语义一致） |
| `published_at` | **不存在** | 缺口（T-09 `U-01`，非本轮范围） |
| `language` | **不存在** | 缺口（同上） |
| `text` | **不存在**（无 `content_text`） | 缺口（同上） |

**结论**：`mapping_ok = 2/5`，与 T-09 `design.md` §2.3.3 完全一致。T-10 **不修改** `sc-core`，也不在 `sc-parser` 内造 `Source`；三格式共用同一 `Metadata`，因此 `SC4-E-39`（元数据结构统一）由类型系统保证。

## 2.4 依赖选型（`SC4-E-44`、`SC4-Q-13`）

> **口径**：本节所有“实测”均指**本机离线 registry 缓存 + `cargo metadata --offline`**（F-18/F-19/F-20，探针在 `/tmp/sc4probe`）。**未命中缓存且无外网**的候选一律标“**未验证**”，不写版本、不写 K、不写 SPDX，并给出可复制探针命令。**本节不写 `Cargo.toml`。**

### 2.4.1 候选清单（PDF / DOCX / MD 各 ≥3）

| 领域 | 候选 | 定位 | 本轮证据等级 |
| --- | --- | --- | --- |
| PDF | `pdf-extract` | 文本抽取（高层） | **未验证**（无缓存、无网络） |
| PDF | `lopdf` | 低层对象/内容流 | **未验证** |
| PDF | `pdfium-render` | C 绑定渲染/取文 | **不适用**：非纯 Rust，与 `#![forbid(unsafe_code)]` 及“纯 Rust 优先”冲突 |
| PDF | **自建最小子集 + `flate2`** | 对象层/字体/内容/版式全自建；标准安全处理器的空用户密码解密（`SC4-D-09`） | **部分实测**（`flate2 1.1.1` 离线解析成功，F-20） |
| DOCX | `docx-rs` | OOXML 读写 | **未验证** |
| DOCX | `zip` + `quick-xml` | 解压 + XML | **部分实测**（`quick-xml 0.37.5` 离线解析成功；`zip` 未验证） |
| DOCX | **自建只读 ZIP + `quick-xml`** | 中央目录/解压自建 | **部分实测**（`quick-xml` + `flate2`，F-19/F-20） |
| DOCX | `roxmltree` + `zip` | 只读 XML | **未验证** |
| MD | **`pulldown-cmark 0.13.0`** | CommonMark + GFM 拉取式 | **实测**（F-19：MIT / MSRV 1.71.1 / 默认 `forbid(unsafe_code)`） |
| MD | `comrak` | CommonMark + GFM + 渲染 | **未验证** |
| MD | `markdown`（markdown-rs） | CommonMark | **未验证** |
| MD | 自写 CommonMark 子集 | 零依赖 | **不推荐**：约 1,500 行，且表格/脚注/HTML 边界易错 |

### 2.4.2 实测证据（三包 + 传递闭包，全部来自本地缓存）

| 包 | 版本 | SPDX（`cargo metadata` 的 `license` 字段） | MSRV（`rust-version`） | 纯 Rust / unsafe | 直接依赖 | 证据 |
| --- | --- | --- | --- | --- | --- | --- |
| `pulldown-cmark` | **0.13.0** | `MIT` | **1.71.1** | 纯 Rust；`src/lib.rs:76-77` 在**未启用 `simd`** 时 `#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]` | `bitflags ^2`、`memchr ^2.5`、`unicase ^2.6`（`getopts`/`pulldown-cmark-escape` 为 optional，**不启用**） | F-19；`~/.cargo/registry/src/*/pulldown-cmark-0.13.0/Cargo.toml:18-43,80-118` |
| `quick-xml` | **0.37.5** | `MIT` | **1.56** | 纯 Rust；`src/lib.rs:47` `#![forbid(unsafe_code)]`（其余 7 处 `unsafe` 命中均为注释） | `memchr ^2.1`（`serde`/`tokio`/`encoding_rs`/`arbitrary` 为 optional，**不启用**） | F-19；`…/quick-xml-0.37.5/Cargo.toml:17-46,70-100` |
| `flate2` | **1.1.1** | `MIT OR Apache-2.0` | **1.67.0** | 纯 Rust（`default = ["rust_backend"]` → `miniz_oxide`；`libz-sys`/`libz-ng-sys`/`cloudflare-zlib-sys` 为 optional，**不启用**，无 C 绑定） | `crc32fast ^1.2`、`miniz_oxide ^0.8.5`（feature `with-alloc`） | F-20；`…/flate2-1.1.1/Cargo.toml:14,42,57-72,207-232` |
| `unicase` | **2.8.1** | `MIT OR Apache-2.0` | **未声明**（`rust_version: null`） | 纯 Rust（随 `pulldown-cmark` 传递） | 无 | F-19 |
| `bitflags` | **2.13.2** | `MIT OR Apache-2.0` | 1.56.0 | 纯 Rust | 无 | F-19/F-20；**已在白名单**（T-09） |
| `memchr` | **2.8.3** | `Unlicense OR MIT` | 1.61 | 纯 Rust | 无 | F-19/F-20；**已在白名单**（T-09） |
| `crc32fast` | **1.4.2** | `MIT OR Apache-2.0` | **未声明** | 纯 Rust | `cfg-if` | F-20 |
| `cfg-if` | **1.0.5** | `MIT OR Apache-2.0` | 1.32 | 纯 Rust | 无 | F-20 |
| `miniz_oxide` | **0.8.8** | `MIT OR Zlib OR Apache-2.0` | **未声明** | 纯 Rust；`src` 有 **4** 处 `unsafe`（内部优化，非 C 绑定） | `adler2` | F-20；`…/miniz_oxide-0.8.8/Cargo.toml:15,42,46-48` |
| `adler2` | **2.0.0** | `0BSD OR MIT OR Apache-2.0` | **未声明** | 纯 Rust | 无 | F-20 |

**离线闭包的 K 口径**

| 组合 | 三方包数（含直接依赖自身） | 相对 T-09 白名单的净新增 |
| --- | --- | --- |
| MD only（`pulldown-cmark` + `quick-xml`） | **5**（`bitflags`、`memchr`、`pulldown-cmark`、`quick-xml`、`unicase`） | **3**（`pulldown-cmark`、`quick-xml`、`unicase`） |
| 全量（+ `flate2`） | **10**（上表 10 包） | **7**（+ `flate2`、`crc32fast`、`miniz_oxide`、`adler2`、`pulldown-cmark`、`quick-xml`、`unicase`；`cfg-if` 已在 T-09） |

> **K 的定义与边界**：`spec.md` 第 4 项准则要求“传递依赖数量 K 必须实测”。本文档的 K 是**“新增依赖闭包内的三方包数量”**（含 3 个直接依赖），不含 `sc-core`（path 依赖、非第三方），不含 T-09 已有的 `scraper` 闭包。净新增 = 7；`external` 将从 **53 → 60**（`whitelisted` 按 name 去重为 **59**，与 T-09 的 53/52 同型差异）。

**未能取得的证据（明确标注）**

| 项 | 状态 | 可复制探针命令 |
| --- | --- | --- |
| `pdf-extract`/`lopdf`/`docx-rs`/`zip`/`roxmltree`/`comrak`/`markdown` 的版本/K/许可证/MSRV | **未验证** | `cargo add --dry-run <crate> -p sc-parser`；`cargo metadata --format-version 1`；`cargo tree -p sc-parser --edges normal` |
| `cargo deny check licenses` 的实际判定 | **未验证**（无 `cargo-deny`、无网络） | `cargo deny check licenses`（需 `cargo install cargo-deny`） |
| `quick_xml`/`pulldown-cmark` 与 **MSRV 1.89** 的实际编译 | **未验证**（未在临时 crate 里 `cargo build`） | `cd /tmp/sc4probe && cargo build --offline`（需先补 `src/lib.rs` 中的真实调用） |
| 三包的 advisory 历史 | **未验证**（无 `cargo audit`/无网络） | `cargo audit` 或 `cargo deny check advisories` |

### 2.4.3 七项准则打分与推荐

> 打分口径：`2` = 满足；`1` = 部分满足/未验证；`0` = 不满足。**“未验证”一律记 1，不计满**。总分只用于比较，不作为“已验证”的替代表述。

**PDF**

| 候选 | 功能覆盖 | 许可证 | MSRV | K | 纯 Rust | 活跃度 | 安全面 | 合计 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `pdf-extract` | 1（未验证双栏） | 1 | 1 | 1 | 1 | 1 | 1 | 7 | 备选（联网后再评） |
| `lopdf` | 1（需自建版式） | 1 | 1 | 1 | 2 | 1 | 1 | 8 | **回退组合** |
| `pdfium-render` | 2 | 1 | 1 | 0 | **0**（C 绑定） | 1 | 0 | 5 | **排除** |
| **自建 + `flate2`** | 2（覆盖本切片定义的子集） | **2**（`MIT OR Apache-2.0`） | **2**（1.67 ≤ 1.89） | **2**（+3 传递） | **2**（无 C 绑定） | 2（本仓库代码） | **1**（含标准安全处理器的**空用户密码**解密面，见 §2.1.6；无密钥管理/无交互/无网络） | **13** | **推荐** |

> **打分变化（U-03）**：v1.0 记 14 分（安全面 2 = 不含解密实现）；采纳空用户密码解密后安全面降为 1（多了解密实现面），总分 13，仍高于回退项 `lopdf` 的 8 分，推荐结论不变。

**DOCX**

| 候选 | 功能覆盖 | 许可证 | MSRV | K | 纯 Rust | 活跃度 | 安全面 | 合计 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `docx-rs` | 1（读侧能力未验证） | 1 | 1 | 1 | 1 | 1 | 1 | 7 | 备选 |
| `zip` + `quick-xml` | 2 | 1（`zip` 未验证） | 2（`quick-xml` 1.56） | 1 | 1（`zip` 默认用 `flate2`） | 1 | 1 | 9 | 备选 |
| `roxmltree` + `zip` | 1（无流式） | 1 | 1 | 1 | 2 | 1 | 1 | 8 | 备选 |
| **自建 ZIP + `quick-xml`** | 2 | **2**（`MIT`） | **2**（1.56） | **2**（+1 传递 `unicase` 由 MD 共用） | **2**（`forbid(unsafe_code)`） | 2 | **2**（预检 + 解压中复检） | **14** | **推荐** |

**Markdown**

| 候选 | 功能覆盖 | 许可证 | MSRV | K | 纯 Rust | 活跃度 | 安全面 | 合计 | 结论 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **`pulldown-cmark 0.13.0`** | 2（表格/脚注/删除线全支持） | **2**（`MIT`） | **2**（1.71.1） | **2**（+2 传递，其中 `bitflags`/`memchr` 已在白名单） | **2**（不开 `simd` 即 `forbid(unsafe_code)`） | 1（未取 issue 数据） | **2**（无网络/无文件/无渲染） | **13** | **推荐** |
| `comrak` | 2 | 1 | 1 | 1 | 1 | 1 | 1（自带渲染器，本切片不用） | 8 | 备选 |
| `markdown` | 1（GFM 扩展需实测） | 1 | 1 | 1 | 1 | 1 | 1 | 7 | 备选 |
| 自写子集 | 1 | 2 | 2 | 2 | 2 | — | 1（边界易错） | 10 | 不推荐 |

**推荐组合（`SC4-D-05`/`-11`/`-15`）**

| 领域 | 推荐 | 直接依赖（新增） | 传递（新增） | 许可证集合 | 关键理由 |
| --- | --- | --- | --- | --- | --- |
| PDF | 自建最小子集 + `flate2` | `flate2 = "=1.1.1"` | `crc32fast`、`cfg-if`、`miniz_oxide`、`adler2` | `MIT OR Apache-2.0` / `MIT OR Zlib OR Apache-2.0` / `0BSD OR MIT OR Apache-2.0` | 无 C 绑定、仅空用户密码解密（§2.1.6）、零渲染/零 JS；可精确控制“扫描件只检测” |
| DOCX | 自建只读 ZIP + `quick-xml` | `quick-xml = "=0.37.5"` | `memchr`（已在白名单） | `MIT` | `forbid(unsafe_code)`；流式读取大文档；解压限额可控 |
| MD | `pulldown-cmark` | `pulldown-cmark = "=0.13.0"`（`default-features = false`） | `bitflags`（已在）、`unicase` | `MIT` / `MIT OR Apache-2.0` | 拉取式事件流天然适配七类块；关掉 `html`/`getopts` 后依赖面最小 |

**回退组合（若联网实测发现推荐组合的 MSRV/许可/编译不可行）**

| 优先级 | 回退 | 触发条件 | 影响 |
| --- | --- | --- | --- |
| 1 | PDF 改用 `lopdf`，仅借用其对象层/流层，版式仍自建 | 自建对象层的 fixture 通过率不足（如 xref 流/ObjStm 覆盖不够） | 净新增依赖 +1 + lopdf 的传递闭包；`pdf/mod.rs` 与 `lexer/object/stream` 可删，`font/content/layout` 保留 |
| 2 | DOCX 改用 `zip` + `quick-xml` | 自建 ZIP 对“带 data descriptor / ZIP64”的真实文档失败率过高 | 净新增 +1（`zip`）+ `zip` 的传递依赖（默认 `flate2` 已在内） |
| 3 | MD 改用 `comrak` | `pulldown-cmark` 的 GFM 表格/脚注事件与七类块对不齐（实测发现语义缺口） | 依赖面显著变大（含渲染器与 `syntect` 等），需重新裁决 |
| 4 | 全部回退到“零新增依赖” | 用户否决 §2.4 的推荐 | PDF/DOCX/MD 只能实现“嗅探 + 失败口径”，`SC4-A-03…A-10` 全部记“未开始” |

### 2.4.4 `deny.toml` 与白名单影响

| 检查 | 现状（F-5/F-12） | T-10 后 | 结论 |
| --- | --- | --- | --- |
| `deny.toml` allow（8 项） | `MIT`/`Apache-2.0`/`Apache-2.0 WITH LLVM-exception`/`BSD-2-Clause`/`BSD-3-Clause`/`ISC`/`Unicode-3.0`/`Zlib` | **无需扩 allow**：8 个新包的表达式均含 `MIT` 或 `Apache-2.0` 分支（`adler2` 为 `0BSD OR MIT OR Apache-2.0`，`miniz_oxide` 为 `MIT OR Zlib OR Apache-2.0`） | **静态判定**：`cargo-deny` 对 SPDX `OR` 表达式取“任一分支满足即通过”；该语义已由 T-09 的 `Unlicense OR MIT`（`memchr`）与 `(MIT OR Apache-2.0) AND Unicode-3.0` 两例在本仓库通过验证（T-09 `report.md` 第 2 节）。**未跑 `cargo deny`，标未验证** |
| `[licenses].exceptions`（4 条 MPL） | `cssparser`/`cssparser-macros`/`dtoa-short`/`selectors` | 不变 | 新包无 MPL |
| `[bans] multiple-versions = "warn"` | 已有 `syn` 双版本（T-09 报告） | 新增 `memchr 2.8.3` 与既有 `memchr` **同版本**（2.8.3，F-5 白名单已登记） | 不新增重复版本 |
| `EXTERNAL_DEPENDENCY_WHITELIST` | 54 条（`external=53 whitelisted=52`） | **+7 条**（`owner_task="T-10"`） | `external=60 whitelisted=59 unlisted=0 stale=0`（**预期，未实测**） |
| `check_dev_edges` | `dev_edges=0` | 仍 0 | 新依赖全部进 `[dependencies]` |

**落地顺序（沿用 T-09 §2.8.2 的“实测 → 空白名单 → 改判定 → mutation → 加依赖”五步，删除不适用项）**

| 步 | 动作 | 完成后门禁 | 备注 |
| --- | --- | --- | --- |
| 1 | 联网/缓存实测：`cargo add --dry-run`、`cargo metadata`、`cargo tree`、`cargo deny check licenses` | 仓库零变更，门禁仍绿 | 本设计已用离线缓存完成 3 包实测；其余候补仍“未验证” |
| 2 | 确认白名单判定不变（T-08 已是双向差集） | 仍绿 | 不改脚本判定 |
| 3 | mutation 负向：白名单缺条 → `unlisted>0`；留条但无依赖 → `stale>0` | `verify-self` 绿 | 沿用 T-08 的 M-17…M-20 同型 |
| 4 | 同一提交写 `Cargo.toml`（3 个 `=x.y.z`）+ 回填 7 条白名单 | `external=60 unlisted=0 stale=0` | **唯一允许改依赖清单的任务** |
| 5 | 落 L6 夹具层（T-09 提案）后再建 `fixtures/docs/` | `hygiene` 绿 | 顺序颠倒会让 `check_file_whitelist` 立刻红 |

## 2.5 上限矩阵与恶意输入防护

### 2.5.1 上限矩阵（与 `spec.md` §7.4 一一对应）

| 字段 | 默认 | 允许范围 | 越界 | 生效闸门 |
| --- | --- | --- | --- | --- |
| `max_input_bytes`（T-09） | 8,388,608 | 1..=16,777,216 | `invalid_option` | `dispatch`（解码/嗅探前） |
| `max_output_chars`（T-09） | 2,000,000 | 1..=10,000,000 | `invalid_option` | `emit` 后 |
| `min_confidence`（T-09） | 30 | 0..=100 | `invalid_option` | 文档分支置信度判定 |
| `max_pdf_pages` | 500 | 1..=2,000 | `invalid_option` | PDF 页数闸门 |
| `max_chars_per_page` | 200,000 | 1..=1,000,000 | `invalid_option` | 单页内容流 |
| `min_text_layer_chars_per_page` | 20 | 0..=10,000 | `invalid_option` | `scan.rs` |
| `min_text_coverage` | 2（万分比） | 0..=10,000 | `invalid_option` | `scan.rs` |
| `max_docx_uncompressed_bytes` | 67,108,864 | 1..=268,435,456 | `invalid_option` | ZIP 中央目录预检 |
| `max_docx_compression_ratio` | 100 | 1..=1,000 | `invalid_option` | ZIP 中央目录预检 |
| `max_docx_entries` | 10,000 | 1..=100,000 | `invalid_option` | ZIP 中央目录预检 |
| `enable_md_front_matter` | `false` | 布尔 | 类型错误即拒绝 | Markdown 前置 |
| `format_hint` | `None` | ≤255 字节 | `invalid_option` | `dispatch`（只作提示） |
| `store_raw`（T-09） | `false` | 仅 `false` | 置真 → `invalid_option` | 分支入口 |
| `max_depth`（T-09 复用） | 256 | 1..=4,096 | `invalid_option` | PDF 对象嵌套 / DOCX 表嵌套 |

### 2.5.2 恶意输入防护

| 攻击面 | 输入形态 | 防护 | 验证落点 |
| --- | --- | --- | --- |
| ZIP 炸弹（高压缩比） | 64 MiB 零字节 deflate（ratio 1000:1） | 中央目录**预检** `Σ uncompressed ≤ 64 MiB` 且 `ratio ≤ 100:1`；解压中**复检** | `sc4_docx_failure_bomb` + `tmp_writes=0` |
| ZIP 条目爆炸 | 100,000 个空条目 | `max_docx_entries` 预检（先读中央目录条目数） | 同上 |
| 伪造 `uncompressed_size` | 声称 1 KiB、实际 1 GiB 的 deflate 流 | 解压中累计输出计数，超预检值立即中止 | 同上 |
| 深嵌套 XML | 10,000 层 `w:tbl`/`w:p` | `max_depth` 闸门 + 显式栈（不递归） | `sc4_docx_failure_deep` |
| 恶意 PDF（对象环） | `/Pages` 指向自身 | 页树遍历带 `visited` 位集（长度 = 对象数），命中环 → `corrupt_document` | `sc4_pdf_failure_corrupt` |
| 恶意 PDF（超大 `Count`） | `/Count 99999999` 但实际 1 页 | 以**实际遍历数**为准；`Count` 只用于提前拒绝 | 同上 |
| 内容流截断 | `Tj` 后流结束 | 保留已解析 glyph run；标记 `corrupt_document`；不 panic | `sc4_pdf_failure_corrupt` |
| 字体无 ToUnicode | `Identity-H` + 无 CMap | 不伪造字符；计 `unmapped_glyph_count` | `sc4_pdf_text_unmapped` |
| 扫描件误判（正常页字符很少） | 封面/图册 | 双阈值（字符数 **或** 覆盖率）；`min_text_coverage=0` 可关闭覆盖率判定 | `sc4_pdf_scan_threshold` |
| 双栏误排 | 单栏但中间有大空白（表格/公式） | 两侧各 ≥35% **且** 谷宽 ≥4% **且** 通栏块先行；单栏 fallback 不变 | `sc4_pdf_layout_two_column` / `interleave=0` |
| Markdown 深层引用 | 1,000 层 `>` | 逐行去前缀；不递归、不建树；`Quote` 文本长度受 `max_output_chars` 限制 | `sc4_md_quote_nested` |
| HTML 片段爆炸 | 1 MB `<div>` 嵌套 | 字符扫描 + 标签跳过；不建 DOM；输出受 `max_output_chars` 限制 | `sc4_md_html_script` |
| 实体炸弹（XXE） | `<!ENTITY>` / 外部 DTD | 不支持 DTD/外部实体：`quick-xml` 不做 DTD 解析；PDF 不解析 JS；Markdown 只做 5 种命名实体 + 数字实体 | `sc4_nf_zero_network` |
| 加密 PDF（空用户密码可解密） | `/Encrypt` + 空用户密码 `/U` 通过 | **成功解析**；解密后再走页数/字符/输出限额；`/O`/`/U`/密钥不入日志 | `sc4_pdf_encrypted_empty_password` |
| 加密 PDF（需非空用户密码） | `/Encrypt` + 空用户密码 `/U` 失败 | 失败，不尝试破解、不请求密码、不联网、不泄漏密码材料、解密失败不 panic | `sc4_pdf_failure_encrypted` |
| 二进制冒充文本 | 8 MiB 随机字节 | `dispatch` 无魔数 → `Unknown → no_content`；或 UTF-8 校验失败 → `invalid_encoding` | `sc4_entry_unknown` |

> **不做 1,000 变异语料**：T-09 的 `mutation_1000_deterministic` 只覆盖 HTML；T-10 不新增同类大语料（`spec.md` 未要求），但每个格式至少 1 个畸形输入用例（上表最后两列）。
## 2.6 输出契约与失败语义

### 2.6.1 七类块映射总表（`SC4-E-38` 的可执行形态）

| 目标块 | PDF 来源 | DOCX 来源 | Markdown 来源 | 不变量 |
| --- | --- | --- | --- | --- |
| `Heading { level, text }` | 字号 ≥ 正文 1.15 倍且行数 ≤ 2 且短行（≤80 字符）的块 → 按字号分档映射到 1..=6 | `w:pStyle` 名 / `outlineLvl` / `numPr ilvl`（`SC4-D-13`） | `Heading{level}` 事件（ATX/Setext） | `level ∈ 1..=6` |
| `Paragraph { text }` | 普通行块、跨页合并块、图片 alt | `w:p`（无标题/无列表/无表格） | `Paragraph` 事件、图片 alt、HTML 片段文本 | 去空白后非空 |
| `ListItem { ordered, text }` | 行首为 `•`/`‣`/`▪`/`-`/`1.`/`(1)` 且缩进一致 | `w:numPr`（`numFmt`） | `List(ordered)` + `Item` | `ordered` 仅此处有 |
| `Quote { text }` | 左侧竖线/缩进块（行首 `>` 或整块缩进 ≥ 3 空格且字号一致） | `w:pStyle` 名含 `Quote`/`引用` | `BlockQuote` | 连续行合并为 1 块 |
| `CodeBlock { lang, text }` | 等宽字体（`Courier`/`Mono`/`Consolas`）块 | `w:pStyle` 名含 `Code`/`Preformatted` | 围栏/缩进代码块 | `lang ≤32`；保留空白 |
| `Footnote { text }` | 页脚区中的脚注定义（`/Note` 不支持 → 不产出） | `footnotes.xml`/`endnotes.xml` | `FootnoteDefinition` | 编号按引用顺序 1..N |
| `TableRow { cells }` | 表格结构**不重建**（PDF 无表格语义）→ 退化为 `Paragraph` | `w:tr` | GFM 表格行 | `cells ∈ 1..=64`，每格 ≤4096 |

**关键取舍**

| 取舍 | 决策 | 理由 |
| --- | --- | --- |
| PDF 表格 | **不产出 `TableRow`**，按行文本输出 `Paragraph` | PDF 无表格语义；强行推断会产生误报。`spec.md` 未要求 PDF 表格（`SC4-E-24` 只针对 DOCX） |
| PDF 脚注 | **不产出 `Footnote`**（脚注区文本随页脚一起处理） | `SC4-E-25` 只针对 DOCX；PDF 脚注无标准标记 |
| PDF 标题 | 用“字号 + 短行 + 行数”启发式；失败则全部 `Paragraph` | `SC4-E-19` 只要求标题元数据兜底，未要求 PDF 正文标题层级 |
| DOCX 编号层级 | 不新增块类型，用缩进空格表达 | `SC4-E-23`“层级信息不新增块类型” |
| Markdown 分隔线/任务列表标记 | 不产生块 / 前缀剥离 | 保持七类封闭 |

### 2.6.2 `text` 渲染与快照规范

| 规则 | 内容 | 证据 |
| --- | --- | --- |
| 块间分隔 | 单个 `\n` | `SC4-E-10`；T-09 `blocks.rs:185` 的渲染函数直接复用 |
| 块内软换行 | 保留（PDF 行合并已插空格；DOCX `w:br` → `\n`；MD 硬换行 → `\n`） | `SC4-E-30` |
| `TableRow` | `cells.join(" \| ")` | `SC4-E-10` |
| `Heading` | 纯文本，不加 `#` | `SC4-E-29` 的口径 |
| `CodeBlock` | 保留内部 `\n` 与空行，不加围栏 | `SC4-E-33` |
| 空块 | 删除（不产生 `text=""`） | T-09 不变量 |
| 一致性 | `stats.block_count == blocks.len()`、`stats.char_count == text.chars().count()` | `SC4-E-10` 验收条件 |

**块序列指纹（复用 T-09 `design.md` §2.6.2 的规范化字节串，T-10 只增加 `format` 前缀）**

```text
per_block = kind \x1f text \x1f level \x1f ordered \x1f lang \x1f cells.join(\x1e)
sequence  = join(per_block, "\x1d")
digest    = SHA-256( ("fmt:" + format + "\x1c" + sequence) as UTF-8 )
```

- `format` 取 `html`/`pdf`/`docx`/`markdown`；`kind` 取 7 类名的小写；缺失字段写空串；`ordered` 写 `0`/`1`；`level` 写十进制。
- **HTML 分支的指纹与 T-09 完全一致**（不拼 `fmt:` 前缀）——否则 T-09 的 `sha256=4ef54c8a…b68fe2`（`report.md` §3）会漂移。实现上：T-09 的渲染函数不变，T-10 的指纹函数在 `tests/sc4_*.rs` 内**新增**并在序列中拼 `fmt:`。
- 该指纹与 goldens 的 `expected_block_sha256` 一一对应（§2.7.3）。

### 2.6.3 失败语义总表（`SC4-E-45`：零新增失败码）

| 场景 | 码（T-09 既有 9 变体） | 附加信号 | `blocks`/`text` | `detail` | 证据 |
| --- | --- | --- | --- | --- | --- |
| 0 字节 / 仅 ASCII 空白 | `parse.empty_input` | 无 | 空 | 无 | `SC4-E-07` 异常 3 |
| 输入字节超限 | `parse.too_large` | 无 | 空 | `input_bytes` | `SC4-E-04` |
| PDF 页数超限 | `parse.too_large` | 无 | 空 | `page_count` | `SC4-E-20` |
| PDF 单页字符超限 | `parse.too_large` | 无 | 空 | `page_chars` | `SC4-E-20` |
| 输出字符超限 | `parse.too_large` | 无 | 空 | `output_chars` | `SC4-E-20` |
| DOCX 解压体积/压缩比/条目超限 | `parse.too_large` | 无 | 空 | `uncompressed_bytes`/`compression_ratio`/`entries` | `SC4-E-28` |
| 未知/不支持格式（`.doc`/RTF/ODT/EPUB/随机字节） | `parse.no_content` | `unsupported_format` | 空 | `unsupported_format` | `SC4-E-08` 异常 2；`SC4-D-04` |
| 加密 PDF（空用户密码校验通过） | **不进入失败表**（成功路径） | 无新增告警；`stats.format=Pdf`、`blocks ≥ 1` | **非空** | 无 | `SC4-E-17` 前提不成立；§2.1.6「加密子层」 |
| 加密 PDF（需非空用户密码）| `parse.no_content` | `encrypted_document` | 空 | `encrypted` | `SC4-E-17` |
| 加密 DOCX（OLE `EncryptedPackage`） | `parse.no_content` | `unsupported_format` | 空 | `ole_container` | 与 `.doc` 同口径（OLE 容器不区分）；`SC4-E-17` 只约束 PDF |
| 损坏 PDF（xref/页树/流截断） | `parse.no_content` | `corrupt_document` | 空 | `corrupt` | `SC4-E-18` |
| 非法 ZIP / 缺 `word/document.xml` | `parse.no_content` | `corrupt_document` | 空 | `zip`/`missing_document` | `SC4-E-28` |
| PDF 全空且无图像 | `parse.no_content` | `empty_document` | 空 | `empty_document` | `SC4-E-18` |
| 扫描件 PDF（无可用文本层） | `parse.no_content` | `scanned_pdf`；`stats.scan.needs_ocr=true` | 空 | `scanned_pdf` | `SC4-E-16`；**不 OCR/不调模型** |
| Markdown/DOCX XML 非法 UTF-8 | `parse.invalid_encoding` | 无 | 空 | 首错偏移或 `fffd_ratio` | `SC4-E-42` 的编码面 |
| 标题全部候选为空 | `parse.title_missing` | 无 | 空 | 无 | `SC4-E-19`/`SC4-E-39` |
| `confidence < min_confidence` | `parse.extraction_below_threshold` | 无 | 空 | `confidence` | 沿用 T-09 |
| 选项越界 | `parse.invalid_option` | 无 | 空 | 字段名（≤32） | `SC4-E-44` |
| 对象/表嵌套超深 | `parse.too_deep` | 无 | 空 | `depth` | `SC4-E-04` |

**`partial_on_fail = 0` 的实现保证**

1. 文档分支的所有产出先收集到 `Vec<BlockDraft>`（内部类型，**不暴露**），只有走到 `emit → confidence ≥ min_confidence → metadata 非空` 才转换为 `ParseDocument`。
2. 任一失败点调用 `documents::fail(code, detail, partial)`，`partial` 只含计数（`PartialStats`），**不携带 draft**。
3. `ParseFailure` 没有 `blocks`/`text` 字段（T-09 类型本身就排除半成品）。
4. **加密成功路径同样受此约束**：解密只把密文还原为可解析字节，不直接产出块；解密后的块仍需过 `emit → confidence → metadata`，任一步失败即丢弃全部 draft（`partial_on_fail=0`）。

**失败优先级（与状态机一致，`SC4-E-11`）**

```text
invalid_option → empty_input → too_large(input) → unknown_format
→ pdf: encrypted（仅空用户密码校验失败）→ decrypt/corrupt → page_count → page_chars
→ docx: zip_limit → corrupt/missing → depth
→ (解析) → title_missing → no_content(scan/empty) → too_large(output) → below_threshold
```

### 2.6.4 `stats` 的可复算公式

| 字段 | 复算方式 | 断言 |
| --- | --- | --- |
| `input_bytes` | `html_bytes.len()`（剥 BOM 前） | 等于 fixture 字节数 |
| `node_count` | HTML：元素节点数；**文档格式：0** | 文档格式 `== 0`（无 DOM） |
| `max_depth_seen` | HTML：深度；PDF：对象嵌套深度；DOCX：XML 元素深度；MD：0 | ≤ `max_depth` |
| `block_count` | `blocks.len()` | 相等 |
| `char_count` | `text.chars().count()` | 相等 |
| `stripped_region_count` | `strips.len()`（聚合后） | ≤2000 |
| `stripped_char_count` | `Σ(chars × count)` | 与逐条重算一致 |
| `unknown_entity_count` | MD/DOCX 的非法实体数；PDF 为 0 | 与 `unknown_entity` 告警 `count` 之和一致 |
| `truncated` | `strips.len()==2000 ∨ warnings.len()==200` | 布尔 |
| `metadata_sources` | 四键信号名或 `none` | 四键齐全 |
| `format` | 分派结果 | 与 `FormatDecision` 一致 |
| `page_count` | PDF 页树页数；其他 0 | `scan.scanned_page_count ≤ page_count` |
| `scan.text_layer_chars` | `Σ 成功映射字形字符数` | 与逐页重算一致 |
| `scan.scanned_page_count` | 判扫描件的页数 | `≤ page_count` |
| `scan.unmapped_glyph_count` | 未映射字形数 | 与 `unmapped_glyph` 告警 `count` 一致 |
| `docx_uncompressed_bytes` | 实际解压输出总量 | ≤ `max_docx_uncompressed_bytes` |

### 2.6.5 确定性契约（`SC4-E-03`）

| 面 | 手段 |
| --- | --- |
| 栏聚类 | 直方图桶数固定 64；`Vec` + `(key, index)` 排序；无 `HashMap` 迭代 |
| 块排序 | 阅读顺序由整数 `(page, column, y, x, seq)` 五元组决定；`y`/`x` 用千分之一页高/宽的整数 |
| 告警 | `Vec` 相邻合并；顺序 = 产生顺序 |
| 权重 | 全整数（`u32`/`u64`）；**禁 `f32`/`f64` 参与排序键与阈值比较** |
| 时间/随机/线程 | 零引用（`SystemTime`/`Instant`/`rand` 不在 `src`） |
| 依赖 | `flate2`/`quick_xml`/`pulldown-cmark` 的迭代结果必须是确定的（三者都无并行/无哈希序输出；`quick_xml` 的事件顺序由输入决定） |
| 解密 | 密钥派生（算法 2/2.A/2.B）、RC4、AES-CBC 均为纯函数；IV 取自输入字节（不取随机源）；同一密文必得同一明文（`SC4-D-09`） |

### 2.6.6 日志最小暴露（`SC4-E-43`）

| 出口 | 规则 | 证据 |
| --- | --- | --- |
| `ParseFailure.detail` | 只放码名/字段名/计数；若放内容片段 → `truncate32` | `text::truncate32` 复用 |
| `Warning.detail` | 同上 | 同上 |
| `StripRecord.path_summary` | `p{n}.{region}` 或 `tag.class1.class2`；≤64 | T-09 口径 |
| `ParseObserver` 事件 | 只含阶段名与计数（无正文/URL/标题） | T-09 `ParseEvent` 复用 |

## 2.7 fixture 与 RT-03（`SC4-G-02`/`SC4-G-07`）

### 2.7.1 目录结构（实现阶段目标，当前不存在，F-9）

```text
fixtures/
├── web/                       # T-09，不改
└── docs/
    ├── rt03/
    │   ├── paper_two_column.pdf   # 双栏论文（2 页，含通栏标题、页眉、页脚、页码、跨页段落）
    │   ├── scanned.pdf            # 3 页，仅图像 XObject（无文本层）
    │   ├── course_notes.docx      # 标题 1/2/3/2/1、有序/无序/嵌套列表、3×3 表、2 脚注、1 alt、批注/修订
    │   └── notes.md               # 6 级 ATX + Setext、段落硬换行、列表、引用、围栏、3×3 表、2 脚注、链接/图片、HTML 片段
    ├── edge/
    │   ├── encrypted_owner_only.pdf    # /Encrypt R4+AESV2，仅 owner 密码（空用户密码可解密 → 成功）
    │   ├── encrypted_user_password.pdf # /Encrypt R4+AESV2，用户密码非空（无交互不可解密 → 失败）
    │   ├── encrypted_r6.pdf            # /Encrypt R6+AESV3，空用户密码（算法 2.B 覆盖样例）
    │   ├── corrupt.pdf            # xref 偏移错误 + 页树缺失
    │   ├── deep_objects.pdf       # 10,000 层嵌套数组
    │   ├── pages_501.pdf          # 501 页（最小页对象）
    │   ├── zip_bomb.docx          # 64 MiB 零字节 deflate
    │   ├── missing_document.docx  # 只有 [Content_Types].xml
    │   ├── legacy.doc             # OLE 头 D0CF11E0
    │   ├── invalid_utf8.md        # 手工非法序列
    │   └── front_matter.md        # `---` 首块的默认口径样例
    ├── expected/
    │   ├── paper_two_column.json
    │   ├── scanned.json
    │   ├── course_notes.json
    │   ├── notes.md.json
    │   └── REVIEW.md              # 人工签署（4 行 + 边界 2 行）
    └── gen/
        ├── make_pdf.py            # 纯标准库：写 xref/对象/内容流/ToUnicode CMap；加密样例按 R2/R4/R6 参数合成
        ├── make_docx.py           # 纯标准库：zipfile + 手写 OOXML
        ├── make_md.py             # 纯标准库：写 notes.md 与 front_matter.md
        └── README.md              # 生成命令、sha256 基线、不可联网说明
```

### 2.7.2 四类样例与合成方式（`SC4-D-23`）

| 样例 | 结构要点 | 合成方式（**合成，非真实文档抓取**） |
| --- | --- | --- |
| `paper_two_column.pdf` | 第 1 页：通栏标题 + 作者 → 左栏 3 段 → 右栏 3 段；顶部页眉 `Journal of ...`、底部 `- 1 -`；第 2 页：左栏末段延续到右栏首段（跨页） | `make_pdf.py` 手写未压缩内容流（`Tj`/`TJ`/`Td`），字体用 Helvetica + **ToUnicode CMap**；每段固定字符，便于计算 `order_hits` |
| `scanned.pdf` | 3 页，每页 1 个 `/Subtype /Image` XObject（1×1 DeviceRGB，Flate 压缩）+ `Do` 指令，**无 `Tj`** | `make_pdf.py` 生成图像 XObject（不需要真实 JPEG；`/DCTDecode` 不用） |
| `course_notes.docx` | `styles.xml` 定义 `Heading 1..3` + `标题 1..3`；`numbering.xml` 定义 `numFmt=decimal` 与 `bullet`；`document.xml` 含 3×3 表、`w:gridSpan` 合并、`w:ins`/`w:del`、`w:vanish`、`w:commentReference`、`wp:docPr descr="增长漏斗示意图"` 与 `descr="logo"`；`footnotes.xml` 2 条；`word/header1.xml` 含页眉文本 | `make_docx.py` 用 `zipfile` 写入 6 个必需/按需部件（**deflate 压缩**，ratio 远低于 100:1） |
| `notes.md` | 见 §2.8.2 的九组语法；HTML 片段含 `<script>alert(1)</script>` 与 `<b>粗体</b>` | `make_md.py` 直接写 UTF-8 文本（NFC） |

**边界加密样例（§2.1.6「加密子层」的可复核输入）**

| 样例 | 结构要点 | 合成方式 |
| --- | --- | --- |
| `encrypted_owner_only.pdf` | `/V 4` + `/R 4` + `/CF /StdCF /AESV2`；**用户密码为空**、owner 密码非空；内容流 AES-128-CBC 密文 | `make_pdf.py` 按算法 2/5 计算 `/O`/`/U`，用固定 IV 加密内容流；生成物入库，脚本可复算 |
| `encrypted_r6.pdf` | `/V 5` + `/R 6` + `/AESV3`；**用户密码为空**；内容流 AES-256-CBC 密文 | 同上，密钥派生走算法 2.B（hardened hash）；覆盖 R6 分支 |
| `encrypted_user_password.pdf` | `/V 4` + `/R 4` + `/AESV2`；**用户密码非空** | `/U` 按非空用户密码生成，使空用户密码校验必然失败 |

> 三个样例均为**合成**字节，不含任何真实文档内容；`gen/README.md` 记录生成命令与 sha256 基线。**未验证**：真实 R2–R6 加密文档的兼容性（V-13）。

**金标期望（与 `spec.md` 附录 B 对齐）**

| 样例 | 主验收 | 关键期望 |
| --- | --- | --- |
| `paper_two_column.pdf` | `SC4-A-03` | `text` 去空白后与金标相等；阅读顺序锚点 `N/N`；`interleave=0`；页眉/页脚/页码命中 0；跨页段落 `merged_blocks=1`；`title` 与金标相等 |
| `scanned.pdf` | `SC4-A-05` | `needs_ocr=true`、`scanned_page_count=3=page_count`、`text` 空、`blocks` 空；`net_hits=0`、`model_hits=0` |
| `course_notes.docx` | `SC4-A-07`/`A-08` | `heading_levels=[1,2,3,2,1]`；`ListItem.ordered` 序列与金标相等；3 个 `TableRow`×3 格；`cell_dup=0`；脚注 2 块 `[1]`/`[2]`；`alt_kept=1 alt_dropped=1`；批注/删除修订/页眉命中 0、`insert_kept=1` |
| `notes.md` | `SC4-A-09`/`A-10` | 九组语法块序列 `sha256` 与金标一致；脚本片段命中 0；`net_hits=0` |

> **RT-03 原文第 2 条的回写缺口**：`docs/development.md:172` 仍写“扫描件走多模态且返回正文”，与 `architecture.md:57`“不调用模型”冲突。本设计按用户裁决只返回信号；`development.md` 的修订**由主线后续回写**（`SC4-G-03`），本文档不改该文件。

### 2.7.3 金标格式（`expected/*.json`）

| 键 | 类型 | 说明 |
| --- | --- | --- |
| `format` | string | `pdf`/`docx`/`markdown` |
| `page_count` | number | PDF 页数；其他 0 |
| `scan` | object/null | `{needs_ocr, scanned_page_count, text_layer_chars, unmapped_glyph_count}` |
| `metadata` | object | `title`/`byline`/`published_at`/`language` 的期望值（`null` 表示允许缺失） |
| `block_kinds` | array | 期望块类型序列（只到类型，不逐字） |
| `block_count` | number | 期望块数 |
| `order_anchors` | array | 阅读顺序锚点（每项为“块序号 + 前 8 字”），用于 `order_hits` |
| `must_exclude` | array | 不得出现在 `text` 的片段（页眉/页脚/页码/批注/脚本/删除修订） |
| `heading_levels` | array | DOCX 专用，如 `[1,2,3,2,1]` |
| `list_ordered` | array | `ListItem.ordered` 序列 |
| `expected_block_sha256` | string | 按 §2.6.2 计算；**由实现产出 + 人工核对后写入**（沿用 T-09 `D-17`，不是“实现自证”） |

### 2.7.4 RT-03 四条映射（与 `spec.md` 附录 B 一致）

| RT-03 原文（`development.md:172`） | 本设计口径 | 主验收 | 支撑 |
| --- | --- | --- | --- |
| 双栏论文 PDF → 双栏阅读顺序正确 | 先左后右、`interleave=0`；页眉/页脚/页码剥离；跨页合并 | `SC4-A-03` | `SC4-A-04`、`SC4-A-06` |
| 扫描件 PDF → “走多模态且返回正文” | **改为** `needs_ocr=true` + 统计；不 OCR/不调模型/不联网 | `SC4-A-05` | `SC4-A-11` |
| DOCX → 保留标题层级 | `Heading.level = 1..6`；列表/表格/脚注/alt 一并验收 | `SC4-A-07` | `SC4-A-08` |
| MD → 快照 | 九组语法 + 块序列 `sha256` + HTML 安全边界 | `SC4-A-09` | `SC4-A-10` |

### 2.7.5 `REVIEW.md`（人工签署）

| 行 | 内容 | 签署人/日期 |
| --- | --- | --- |
| 1 | `paper_two_column.pdf`：左栏末块后无右栏块再回左栏 | 待签 |
| 2 | `paper_two_column.pdf`：页眉/页脚/页码不在 `text` 中 | 待签 |
| 3 | `scanned.pdf`：确为“无可用文本层”，不是解析失败 | 待签 |
| 4 | `course_notes.docx`：标题序列 `[1,2,3,2,1]` 与原文一致 | 待签 |
| 5 | `notes.md`：九组语法与原文一致 | 待签 |
| 6 | 边界样例：`encrypted_owner_only` 成功且 `blocks` 非空；`encrypted_user_password` 失败码为 `no_content + encrypted_document` | 待签 |

> 签署前 `SC4-A-03…A-10` 一律记“未开始”，**不得**用内联最小样例替代真实文档口径（`spec.md` §8.4-4）。

## 2.8 测试设计（`SC4-E-41`、`SC4-D-22`）

### 2.8.1 三层组织

| 层 | 位置 | 例数 | 依赖 |
| --- | --- | --- | --- |
| 内联单测 | 新增 `src/internal/documents/**` 的 `#[cfg(test)]` | 约 60 | 仅 `std` + 本 crate + 三个新依赖 |
| 集成测试 | `tests/sc4_{entry,pdf,docx,md,nf}.rs` | **40**（设计登记数） | 仅 `std` + 本 crate + 只读 fixture |
| RT-03 驱动 | `tests/sc4_{pdf,docx,md}.rs` | 含在 40 内 | 只读 `fixtures/docs/` |

**计数口径（`SC4-E-41`）**：所有 T-10 用例名以 `sc4_` 开头；T-09 用例保持 `test_` 前缀。

```bash
cargo test -p sc-parser -- --list | grep -c 'sc4_'          # 期望 40（实现阶段回填）
cargo test -p sc-parser -- --list | grep -c '^test_[a-z]'   # 期望 115（T-09 基线不变）
```

| 计数 | 基线 | T-10 后（预期） |
| --- | --- | --- |
| `sc4_` 登记数 | 0 | **40** |
| `test_` 计数（T-09） | **115**（113 登记 + canary + mutation） | **115**（不变） |
| `--list` 总数 | **115** | **155** |

> `155` 与 `40` 都是**设计登记数/预期值**，实现阶段必须用 `--list` 实测回填；本设计**不预填实测值**。

### 2.8.2 用例清单（`SC4-A-01…A-12` 的落点，共 40）

| 文件 | 用例 | 数量 | 覆盖条款/验收 |
| --- | --- | --- | --- |
| `tests/sc4_entry.rs` | `sc4_entry_pdf_dispatch` / `sc4_entry_docx_dispatch` / `sc4_entry_md_dispatch` / `sc4_entry_magic_over_declaration` / `sc4_entry_source_invariance` | 5 | `SC4-E-07/08/09/10`、`SC4-A-02` |
| `tests/sc4_pdf.rs` | `sc4_pdf_text_single_column` / `sc4_pdf_text_unmapped` / `sc4_pdf_layout_two_column` / `sc4_pdf_layout_header_footer` / `sc4_pdf_layout_cross_page` / `sc4_pdf_scan_all_pages` / `sc4_pdf_meta_title_priority` / `sc4_pdf_encrypted_empty_password` / `sc4_pdf_failure_encrypted` / `sc4_pdf_failure_corrupt` / `sc4_pdf_failure_limits` | 11 | `SC4-E-12…20`、`SC4-A-03/04/05/06` |
| `tests/sc4_docx.rs` | `sc4_docx_body_text` / `sc4_docx_heading_levels` / `sc4_docx_heading_outline` / `sc4_docx_list_ordered` / `sc4_docx_table_3x3` / `sc4_docx_table_merged` / `sc4_docx_footnote_order` / `sc4_docx_alt_kept_dropped` / `sc4_docx_noise_revision` / `sc4_docx_failure_zip_bomb` / `sc4_docx_failure_legacy_and_missing` | 11 | `SC4-E-21…28`、`SC4-A-06/07/08` |
| `tests/sc4_md.rs` | `sc4_md_heading_atx_setext` / `sc4_md_paragraph_hardbreak` / `sc4_md_list_ordered` / `sc4_md_quote_nested` / `sc4_md_code_fence` / `sc4_md_table_3x3` / `sc4_md_footnote` / `sc4_md_link_image` / `sc4_md_html_script_and_entity` | 9 | `SC4-E-29…37`、`SC4-A-09/10` |
| `tests/sc4_nf.rs` | `sc4_nf_determinism_sha256` / `sc4_nf_zero_network_write_model` / `sc4_nf_contract_closed` / `sc4_nf_perf_budget`（`#[ignore]`） | 4 | `SC4-E-01…06`、`SC4-E-38/40/42/43`、`SC4-A-01/11/12` |
| **合计** | — | **40** | — |

**各用例的关键断言**

| 用例 | 断言（可复核） |
| --- | --- |
| `sc4_entry_pdf_dispatch` | PDF 字节 + `content_type=text/markdown` → `stats.format=Pdf` **且** 含 `format_declaration_mismatch` |
| `sc4_entry_docx_dispatch` | DOCX 字节 + `format_hint="x.pdf"` → `stats.format=Docx`（提示不覆盖魔数） |
| `sc4_entry_md_dispatch` | UTF-8 + `# 标题` → `stats.format=Markdown` |
| `sc4_entry_magic_over_declaration` | 同一字节改 `url`/提示 → `blocks`/`text`/`metadata`/`confidence` 的 `sha256` 相同（`source_variance=0`） |
| `sc4_entry_source_invariance` | 三格式各 1 例：`stats.block_count == blocks.len()`、`stats.char_count == text.chars().count()`、`text` 可由块重算 |
| `sc4_pdf_text_single_column` | `text` 去空白 == 金标；`unmapped_glyph_count` 与输入复核一致 |
| `sc4_pdf_text_unmapped` | 无 ToUnicode 字体 → `unmapped_glyph_count > 0` 且 `text` 中无 `\u{FFFD}` |
| `sc4_pdf_layout_two_column` | `order_hits=N/N`、`interleave=0`、通栏标题在左栏之前 |
| `sc4_pdf_layout_header_footer` | 页眉/页脚/页码在 `text` 中命中 0；`strips` 含三类 `reason` 各 ≥1 |
| `sc4_pdf_layout_cross_page` | 跨页段落块数 1（`merged_blocks=1`）；标题块数不减少 |
| `sc4_pdf_scan_all_pages` | `needs_ocr=true`、`scanned_page_count==page_count`、`text` 空、`blocks` 空 |
| `sc4_pdf_meta_title_priority` | `/Info` > XMP > 文件名主干；无 Info 时用文件名主干 |
| `sc4_pdf_encrypted_empty_password` | 仅 owner 密码（R4+AESV2）与 R6+AESV3 两个 fixture **均成功**：`Ok`、`blocks ≥ 1`、`text` 非空、`stats.format=Pdf`、`encrypted_document` 命中 0 |
| `sc4_pdf_failure_encrypted` | 需非空用户密码：`no_content`、`detail=encrypted`、`encrypted_document` 命中 1、`blocks`/`text` 空、`partial_on_fail=0` |
| `sc4_pdf_failure_corrupt` | 不 panic、失败、`partial_on_fail=0` |
| `sc4_pdf_failure_limits` | 501 页 → `too_large(detail=page_count)`；500 页 → `Ok`；单页 > 200,000 → `too_large(detail=page_chars)` |
| `sc4_docx_heading_levels` | `heading_levels == [1,2,3,2,1]`；所有 `level ∈ 1..=6` |
| `sc4_docx_heading_outline` | 仅 `outlineLvl` 无样式名 → 仍产出 `Heading`（优先级 2 生效） |
| `sc4_docx_table_merged` | `cell_dup=0`（纵向合并延续格为空串） |
| `sc4_docx_noise_revision` | 批注/删除修订/页眉页脚命中 0；`insert_kept=1`；`w:vanish` 文本命中 0 |
| `sc4_docx_failure_zip_bomb` | `too_large` + `tmp_writes=0`（执行后工作目录无新增文件） |
| `sc4_docx_failure_legacy_and_missing` | `.doc` → `no_content + unsupported_format`；加密 DOCX 的 OLE 容器同口径（`detail=ole_container`）；缺 `document.xml` → `no_content + corrupt_document` |
| `sc4_md_heading_atx_setext` | 6 级 ATX + 2 级 Setext 序列与金标相等 |
| `sc4_md_paragraph_hardbreak` | 三段 → 3 个 `Paragraph`；硬换行块内含 `\n` |
| `sc4_md_code_fence` | `lang=Some("rust")`；缩进/空行逐字保留；未闭合 → `unclosed_fence` |
| `sc4_md_table_3x3` | 3 个 `TableRow`、每块 3 格；分隔行不产生块 |
| `sc4_md_footnote` | 引用 `[1]`/`[2]`；`Footnote` 2 块，顺序 1,2 |
| `sc4_md_link_image` | `url_leak=0`；`alt_kept=1 alt_dropped=1`；强调/行内代码标记命中 0 |
| `sc4_md_html_script_and_entity` | `alert(1)` 命中 0；`<b>粗体</b>` → `粗体`；`&amp;` 解码；`net_hits=0` |
| `sc4_nf_contract_closed` | 全部 fixture 的块类型 ⊆ 7（`unknown_block_kinds=0`）；失败码 ⊆ 9（`unknown_code=0`） |
| `sc4_nf_zero_network_write_model` | 源码扫描：`std::net`/`reqwest`/`http://`/`File::create`/`OpenOptions`/`std::fs::write`/`llm`/`prompt`/`Instant::now` 命中 0 |
| `sc4_nf_truncate32` | 500 字符失败输入 → `detail` 长度 ≤33；`api_key`/`token` 命中 0 |
| `sc4_nf_perf_budget` | 打印 `pdf_p95_ms`/`docx_p95_ms`/`md_p95_ms`/`peak_mem_mb` 与预算，逐项判定 |

### 2.8.3 性能预算（`SC4-E-01`/`SC4-E-02`，`SC4-D-24`）

| 项 | 预算（`spec.md` §5.1-1） | 样本 | 计时区间 |
| --- | --- | --- | --- |
| PDF p95 | ≤ **2 s**（≤50 页，release） | `paper_two_column.pdf` × 20 次 | 不含首次文件读取 |
| DOCX p95 | ≤ **500 ms**（≤10 MB） | `course_notes.docx` × 20 次 | 不含首次文件读取 |
| MD p95 | ≤ **200 ms**（≤1 MB） | `notes.md` × 20 次 | 不含首次文件读取 |
| 峰值内存 | ≤ `12 × 输入字节 + 32 MiB` | 三类各 1 次 | 进程 RSS 峰值采样 |

- **参考机**：`spec.md` §5.1-1 的“8 核 / 16 GB”；本机实测环境另记（T-09 `report.md` 记录为 10 核 arm64 / 24 GiB）。两项**并列报告**，不得混用。
- **profile**：`--release`；`#[ignore]` 只在手动/CI 性能步执行。
- **超限处置**：如实登记实测值、样本量、profile、是否含 fixture IO，并判“未通过”（`SC4-E-02`）；**不写“接近预算”**。

### 2.8.4 本机可跑 vs 仅 CI

| 类别 | 判据 | 现状依据 |
| --- | --- | --- |
| 本机可跑（确定） | `cargo check/test -p sc-parser --all-targets`、`cargo fmt`、`cargo clippy`、`cargo metadata --offline`、`python3 -B scripts/*` | F-5/F-6/F-7 全绿；T-09 `report.md` 记录 `nextest 264 passed` |
| 本机可跑（很可能） | `cargo test -p sc-parser sc4_` | T-09 的 113 例已在本机跑通（`report.md` §3 `SC3-A2`） |
| 本机不可执行 | 任何需要 `crates.io` 的 `cargo add`/`cargo fetch`/`cargo deny` | F-17 |
| 仅 CI | `cargo nextest --workspace`、`cargo deny check` | 缺 `cargo-nextest`/`cargo-deny`（T-09 `F-12`） |

> 新增依赖的**编译**在本机不可验证（`Cargo.toml` 未改、`cargo build` 需要把依赖写进清单）。实现阶段第一步必须做 canary：先加 3 个依赖 + `test_canary_document_smoke`，`cargo check -p sc-parser` exit 0 后继续。

## 2.9 验收命令与 `SC4-A-01…A-12` 落点

| # | 命令（本机等价形态） | 期望 | 落点 | 本轮可判 |
| --- | --- | --- | --- | --- |
| `SC4-A-01` | `grep -cE '^\| SC4-E-[0-9]+ ' spec.md`；`grep -cE '^\| SC4-A-[0-9]+ '`；`cargo test -p sc-parser sc4_nf_contract_closed` | `45` / `12`；`unknown_block_kinds=0`、`unknown_code=0` | §2.6.1、§2.8.2 | **部分**（条款计数已实测 = 45/12，F-22） |
| `SC4-A-02` | `cargo test -p sc-parser sc4_entry_` | 5 例全过；`format_declaration_mismatch` 命中 1；`source_variance=0` | §2.8.2 | 否（实现后） |
| `SC4-A-03` | `cargo test -p sc-parser sc4_pdf_`（`text_*`/`layout_two_column`/`meta_*`） | `text_match=true`、`order_hits=N/N`、`interleave=0` | §2.1.6、§2.8.2 | 否 |
| `SC4-A-04` | `cargo test -p sc-parser sc4_pdf_layout_` | 页眉/页脚/页码命中 0；三类 `reason` 各 ≥1；`merged_blocks=1` | §2.1.6 | 否 |
| `SC4-A-05` | `cargo test -p sc-parser sc4_pdf_scan_` | `needs_ocr=true`、`scanned_page_count==page_count`、`text` 空 | §2.1.6、§2.7.2 | 否 |
| `SC4-A-06` | `cargo test -p sc-parser sc4_pdf_encrypted_ sc4_pdf_failure_ sc4_docx_failure_` | 加密两态：空用户密码**成功**且 `blocks` 非空；非空用户密码稳定失败（`partial_on_fail=0`）；损坏/超页数/zip 炸弹各自稳定失败；`tmp_writes=0` | §2.1.6、§2.6.3、§2.5.2 | 否 |
| `SC4-A-07` | `cargo test -p sc-parser sc4_docx_heading_` | `heading_levels==[1,2,3,2,1]`；`level ∈ 1..=6` | §2.1.7 | 否 |
| `SC4-A-08` | `cargo test -p sc-parser sc4_docx_` | 列表/表格/脚注/alt/噪声五组通过；批注/删除修订/页眉页脚命中 0 | §2.1.7 | 否 |
| `SC4-A-09` | `cargo test -p sc-parser sc4_md_` | 九组语法通过；`url_leak=0`；`alt_kept=1 alt_dropped=1` | §2.1.8 | 否 |
| `SC4-A-10` | `cargo test -p sc-parser sc4_md_html_` | `alert(1)` 命中 0；标签剥离保留文本；`net_hits=0` | §2.1.8 | 否 |
| `SC4-A-11` | `cargo test -p sc-parser sc4_nf_`；`grep`/`cargo tree` 分项 | 确定性 `sha256` 单一；`panic_count=0`；零网络/零写/零模型；四项性能实测 | §2.8.3、§2.6.5 | 否 |
| `SC4-A-12` | `shasum -a 256 docs/specs/sc_parser/{spec,design,tasks}.md`；`cmp` 镜像；`--list` 计数；`verify_deps` | T-09 三份文档 sha256 不变（F-23）；镜像一致；`test_` 计数 115 不变；`sc4_` = 40；白名单 3+5 条已登记 | §2.8.2、§2.4.4 | **部分**（T-09 sha256 已实测；其余实现后） |
## 2.10 风险与回滚

### 2.10.1 风险清单（`SC4-R-01…12`）

| # | 风险 | 现状 | 影响 | 缓解 | 触发后的处置 |
| --- | --- | --- | --- | --- | --- |
| `SC4-R-01` | 新依赖许可证不在 `deny.toml` allow | **静态判定通过**（8 包表达式均含 `MIT`/`Apache-2.0` 分支）；`cargo deny` **未跑** | CI 第 7 步红 | 用 `cargo metadata` 的 `license` 字段逐条比对 8 项 allow；`adler2` 的 `0BSD` 走 `MIT` 分支 | 若 `cargo deny` 仍红 → 需用户裁决扩 `deny.toml`（属 T-06 文件），**不得** `--allow` 绕过 |
| `SC4-R-02` | 依赖 MSRV > 1.89 | 实测 `pulldown-cmark 1.71.1`、`quick-xml 1.56`、`flate2 1.67`（F-19/F-20）；**未实际编译** | 编译失败 | 选 `=` 锁版本；实现第一步 canary | 降版本；若最低版本仍 >1.89 → 升 MSRV（属 T-06，需裁决） |
| `SC4-R-03` | 自建 PDF 覆盖不足（xref 流/ObjStm/ZIP64 变体/字体变体） | 未实现 | `SC4-A-03`/`A-05`/`A-06` 不达标 | 分层失败面（§2.1.6）+ 恢复模式（正向扫描 `N G obj`）；fixture 覆盖三类结构 | 回退到 `lopdf` 借用对象层（§2.4.3 回退 1），`layout`/`font`/`content` 保留 |
| `SC4-R-04` | 解压炸弹绕过（伪造 `uncompressed_size`） | 设计已加“解压中复检” | OOM/超时 | 中央目录预检 + 累计输出复检 + 单条目上限 | 若仍可绕过 → 降低 `max_docx_uncompressed_bytes` 或在解压前拒绝 `ratio` 异常条目 |
| `SC4-R-05` | 恶意 PDF 导致 panic/OOM（**含空用户密码解密路径**） | 未实现；解密原语为自建（U-03），R2–R6 兼容性**未验证**（V-13） | `SC4-E-05`/`SC4-E-04` 红；崩溃或内存放大 | 对象数/深度/字符数闸门；页树 `visited` 位集；无 `unwrap`；解密前做长度与块对齐校验；解密输出计入峰值内存预算；**解密失败不 panic、不泄漏密码材料**（`detail` 恒为 `encrypted`，`/O`·`/U` 与派生密钥不入日志） | 若某版本解密不兼容 → 收窄支持矩阵并登记，**不得**降级读明文；用 fixture 锁定失败码 |
| `SC4-R-06` | 字体缺 ToUnicode 导致正文被误判扫描件 | 设计已“不伪造字符 + 计 unmapped” | 成功正文被判 `needs_ocr` | 双阈值 + `unmapped_glyph_count` 进 `stats.scan`；可配置 `min_text_layer_chars_per_page=0` | 若真实文档普遍缺 CMap → 增加预定义编码覆盖（WinAnsi/MacRoman 已计）并重算阈值 |
| `SC4-R-07` | 双栏误排（单栏含大空白） | 设计用三条件 | 块序错 | 两侧各 ≥35% + 谷宽 ≥4% + 通栏块先行；单栏 fallback | 调整谷宽阈值（`rules.rs` 常量），不改算法结构 |
| `SC4-R-08` | 扫描误判（封面/图册正常但字符少） | 双阈值 | 误 `needs_ocr` | `min_text_coverage` 可配置；默认 0.02 | 用户侧调阈值；或在报告登记“该类文档需上调阈值” |
| `SC4-R-09` | 契约扩展破坏 T-09 用例/基线 | F-13…F-16 已证据化 | `SC4-E-40` 红 | `ParseRequest` 零改；`ParseOptions` 只加默认字段；`Stats` 单构造点；`WarningCode`/`StripReason` 无穷尽 `match` | 若 `--list` 的 `test_` 计数从 115 变化 → 立即回滚对应字段 |
| `SC4-R-10` | `fixtures/docs/**` 触发 `check_file_whitelist` 红 | T-09 已提案 L6，**尚未落盘** | `hygiene` 红，`SC4-A-12` 不达成 | 先落 L6（`contracts.py` 数据），再建 fixture | 未落 L6 前不得提交 fixture |
| `SC4-R-11` | PDF 性能不达标（50 页 p95 > 2 s） | 未实现 | `SC4-E-01` 未通过 | 逐页流式（不缓存整本文本）；单页字符上限；`String` 预分配 | 如实登记实测值并判“未通过”（`SC4-E-02`），不得改预算 |
| `SC4-R-12` | `format_hint` 位置与 `spec.md` §7.1 不一致 | 已知（U-01） | 需用户裁决 | 设计选“`ParseOptions`”以保 T-09 用例 | 若要求改回 `ParseRequest` → 需改 6 处构造点，`SC4-A-12` 的“T-09 用例未改”失效 |

### 2.10.2 回滚序列（按逆序，每步可独立回滚）

| 序 | 动作 | 回滚后状态 | 前提/顺序约束 |
| --- | --- | --- | --- |
| 1 | 删除 `tests/sc4_*.rs` 与 `tests/support/docsfix.rs` | 测试仍可编译；`--list` 回到 115 | 无 |
| 2 | 删除 `fixtures/docs/` | `fixtures/` 回到只有 `web/` | 先删 fixture 再删 L6，否则 `files` 变化但 L6 仍在 |
| 3 | 删除 `contracts.py` 的 L6 层与 7 条 T-10 白名单 | `hygiene`/`verify_deps` 回到 F-5/F-6 基线 | 白名单必须在删依赖**之后**删，否则 `stale>0` |
| 4 | `Cargo.toml` 去掉 3 个依赖；`git checkout Cargo.lock` | `external=53` 恢复 | 需 `Cargo.lock` 备份；无外网时用 `git checkout` |
| 5 | 删除 `src/internal/documents/**`、`src/internal/format.rs`、`src/api_documents.rs` | 编译失败（`pipeline` 与 `lib.rs` 仍引用） | 必须先改 `pipeline`/`lib.rs`/`internal/mod.rs` |
| 6 | 回退 `api.rs`/`stats.rs`/`pipeline.rs`/`lib.rs`/`internal/mod.rs` 的扩展（`git checkout` 五个文件） | 回到 T-09 代码基线（`.rs` 64 个） | 最后一步；回滚后 `test_` 115 与 `api.rs` 506 行恢复 |
| 7 | 回退 L6 与依赖 | 见第 3–4 步 | — |

**最小回滚（推荐）**：只回退第 4–6 步（依赖 + 新增模块 + 契约扩展），保留 fixture 与 `sc4_` 用例（它们可对“未知格式 → no_content”做回归），并把 `SC4-A-03…A-10` 记“未开始”。

## 2.11 `SC4-E-01…45` 映射矩阵（45 条全覆盖）

> 计数口径：本表行数必须为 **45**，与 `spec.md` 附录 A 一一对应。`落点` 指本文档章节；`实现模块` 指 `crates/sc-parser/src` 的相对路径。

| 条款 | 类型 | 章节 | 本文档落点 | 实现模块 | 备注 |
| --- | --- | --- | --- | --- | --- |
| SC4-E-01 | 普遍型 | §5.1 | §2.8.3 | `tests/sc4_nf.rs` | 单阈值（`SC4-D-24`） |
| SC4-E-02 | 异常型 | §5.1 | §2.8.3 | `tests/sc4_nf.rs` | 超限即判未通过 |
| SC4-E-03 | 状态型 | §5.2 | §2.6.5 | 全部文档模块 | 整数 + 固定桶 |
| SC4-E-04 | 普遍型 | §5.2 | §2.5.1/§2.5.2 | `documents/*` | 闸门串行 |
| SC4-E-05 | 异常型 | §5.2 | §2.6.3 | `documents/mod.rs` | 零 `unwrap` |
| SC4-E-06 | 普遍型 | §5.3 | §2.1.6/§2.1.7 | `pdf/*`、`zip.rs` | 不落盘 |
| SC4-E-07 | 普遍型 | §4.1 | §2.1.5、§2.2.2 | `pipeline.rs`、`api.rs` | `format_hint` 入 Options（U-01） |
| SC4-E-08 | 状态型 | §4.1 | §2.1.5 | `internal/format.rs` | 魔数优先 |
| SC4-E-09 | 状态型 | §4.1 | §2.1.5 | `internal/format.rs` | 不看 URL/文件名 |
| SC4-E-10 | 普遍型 | §4.1 | §2.6.1/§2.6.2 | `documents/emit.rs` | 三格式统一 |
| SC4-E-11 | 异常型 | §4.1 | §2.6.3 | `documents/mod.rs` | 互斥 |
| SC4-E-12 | 普遍型 | §4.2 | §2.1.6 | `pdf/content.rs`、`pdf/font.rs` | 不伪造字符 |
| SC4-E-13 | 普遍型 | §4.2 | §2.1.6 | `pdf/layout.rs` | 双栏 |
| SC4-E-14 | 普遍型 | §4.2 | §2.1.6 | `pdf/layout.rs` | 页眉页脚页码 |
| SC4-E-15 | 事件型 | §4.2 | §2.1.6 | `pdf/layout.rs` | 跨页合并 |
| SC4-E-16 | 异常型 | §4.2 | §2.1.6/§2.5.2 | `pdf/scan.rs` | 只检测 |
| SC4-E-17 | 异常型 | §4.2 | §2.1.6（加密子层）/§2.6.3 | `pdf/object.rs`、`pdf/stream.rs` | 空用户密码可解则继续，否则失败 |
| SC4-E-18 | 异常型 | §4.2 | §2.6.3 | `pdf/object.rs`、`pdf/mod.rs` | 损坏/空页 |
| SC4-E-19 | 可选型 | §4.2 | §2.1.6 | `pdf/meta.rs` | 优先级 + 兜底 |
| SC4-E-20 | 异常型 | §4.2 | §2.1.6/§2.5.1 | `pdf/mod.rs` | 上限 |
| SC4-E-21 | 普遍型 | §4.3 | §2.1.7 | `docx/body.rs` | 正文提取 |
| SC4-E-22 | 普遍型 | §4.3 | §2.1.7 | `docx/style.rs` | 1..6 |
| SC4-E-23 | 普遍型 | §4.3 | §2.1.7 | `docx/style.rs`、`docx/body.rs` | 列表 |
| SC4-E-24 | 普遍型 | §4.3 | §2.1.7 | `docx/table.rs` | 表格 |
| SC4-E-25 | 可选型 | §4.3 | §2.1.7 | `docx/footnote.rs` | 脚注 |
| SC4-E-26 | 可选型 | §4.3 | §2.1.7 | `docx/body.rs`、`rules.rs` | alt |
| SC4-E-27 | 普遍型 | §4.3 | §2.1.7 | `docx/body.rs` | 噪声 |
| SC4-E-28 | 异常型 | §4.3 | §2.1.7/§2.5.2 | `zip.rs`、`docx/mod.rs` | 包安全 |
| SC4-E-29 | 事件型 | §4.4 | §2.1.8 | `markdown/mod.rs` | ATX/Setext |
| SC4-E-30 | 普遍型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 段落/硬换行 |
| SC4-E-31 | 普遍型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 列表 |
| SC4-E-32 | 普遍型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 引用 |
| SC4-E-33 | 事件型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 围栏 |
| SC4-E-34 | 普遍型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 表格 |
| SC4-E-35 | 可选型 | §4.4 | §2.1.8 | `markdown/mod.rs` | 脚注 |
| SC4-E-36 | 异常型 | §4.4 | §2.1.8 | `markdown/htmlfrag.rs` | HTML 安全 |
| SC4-E-37 | 普遍型 | §4.4 | §2.1.8 | `markdown/inline.rs` | 文本化 |
| SC4-E-38 | 普遍型 | §4.5 | §2.6.1 | `documents/emit.rs` | 七类封闭 |
| SC4-E-39 | 普遍型 | §4.5 | §2.3.3 | `documents/metadata.rs` | 统一 Metadata |
| SC4-E-40 | 普遍型 | §4.5 | §0.1（F-13…F-16）、§2.8.2 | 全部扩展点 | T-09 用例零改 |
| SC4-E-41 | 普遍型 | §4.5 | §2.8.1 | `tests/sc4_*.rs` | `sc4_` 前缀 |
| SC4-E-42 | 普遍型 | §4.5 | §2.5.2/§2.6.5 | 全部文档模块 | 零网络/写/模型/时钟 |
| SC4-E-43 | 普遍型 | §4.5 | §2.6.6 | `internal/text.rs` | 32 字符截断 |
| SC4-E-44 | 可选型 | §4.5 | §2.4 全章 | `Cargo.toml`（实现阶段） | 七项准则 + 实测 |
| SC4-E-45 | 普遍型 | §4.5 | §2.6.3 | `api.rs`（不变） | 零新增码 |

**计数核对**：本表 **45** 行；类型分布沿用 `spec.md` 附录 A（25/9/3/3/5）。

**有偏差的条款（6 条）**：`SC4-E-07`（`format_hint` 入 Options，U-01/`SC4-D-02`）、`SC4-E-35`（front matter 开关只实现 `false`，U-04/`SC4-D-17`）、`SC4-E-10`（`Stats` 新增 4 字段，U-05/`SC4-D-18`）、`SC4-E-14`（页码进 `path_summary`，U-06）、`SC4-E-22`（越界 clamp 静默，`SC4-D-13` 注）、`SC4-E-01`（单阈值，`SC4-D-24`）。其余 **39 条**无偏差。

> **修订说明（U-03，2026-11-21 裁决）**：v1.0 曾把 `SC4-E-17` 误记为 `SC4-E-16` 并列为“加密解密口径”的偏差（7 条）。`spec.md` 的 `SC4-E-17` 字面为“**若 PDF 被加密且无空密码可解密** → 失败”，与本轮“空密码可解密则继续”完全一致，故该偏差**消失**：偏差条数 **7 → 6**（原 7 条 = `SC4-E-07/17/35/10/14/22/01`；新 6 条 = `SC4-E-07/35/10/14/22/01`，清单顺序按条款编号重排）。`SC4-E-16`（扫描件只检测）自始无偏差。45 条口径与类型分布（25/9/3/3/5）不变。

## 2.12 未验证项、实现偏差与覆盖缺口（如实登记，不修饰）

### 2.12.1 实现偏差（设计与 `spec.md` 字面不一致，须用户裁决）

| 编号 | 条款 | `spec.md` 字面 | 本文档做法 | 理由 |
| --- | --- | --- | --- | --- |
| `SC4-D-02` | `SC4-E-07`、§7.1-3 | `format_hint` 是**请求**字段 | 放 `ParseOptions`（`Option<String>`） | F-13：加到 `ParseRequest` 会破坏 6 处 T-09 构造，违反 `SC4-E-40` |

| `SC4-D-17` | `SC4-Q-08`、`SC4-E-35` | `false` 时“按普通文本处理（建议剥离）” | **原文保留**（产生噪声块）；`true` 分支不实现 | 避免新增第 7 个 `StripReason` 变体；U-04 |
| `SC4-D-18` | §7.5 | `stats.format` 等 4 字段 | `Stats` 追加 4 字段（`format` 必填） | 贴合字面；F-15 证明不破 T-09 用例 |
| `SC4-D-19` | §5.5-9 | 新增可选字段提升**次版本** | `CONTRACT_VERSION` 保持 **1** | `u16` 单值无法表达主/次；且 `test_contract_version_is_one` 不可改（`SC4-E-40`） |
| `SC4-D-13`（注） | `SC4-E-22` | 不得产生 `level=0` 或 `>6` | 越界 **clamp 到 1..=6 并静默** | 避免第 13 个 `WarningCode` 变体；规格未要求告警 |
| `SC4-D-24` | `SC4-E-01` | 只有单阈值 | 只保留单阈值 | 不引入 T-09 的“目标/门限”双阈值，避免判据歧义 |

> **偏差表由 7 行收敛为 6 行（U-03，2026-11-21 裁决）**：原 `SC4-D-09`（“只检测并失败”）一行已删除。`spec.md` 的 `SC4-E-17` 前提是“加密**且无空密码可解密**”，修订后设计与该字面一致，**不再构成偏差**。`SC4-D-09` 本身保留（决策编号不变），性质由“偏差”改为“规格落点”（§0.5）。

> **与 T-09 的 `NotHtml` 并存**：随机字节无任何 HTML 声明时，T-10 走 `NoContent + unsupported_format`（`SC4-D-04`），而 T-09 的 `NotHtml` 仍只在“声明 HTML 但无特征”时触发。两个码并存不冲突（`FailureCode` 不变）。

### 2.12.2 未验证项（本轮无法取证）

| 编号 | 项 | 现状 | 需要什么才能验证 |
| --- | --- | --- | --- |
| V-01 | `pdf-extract`/`lopdf`/`docx-rs`/`zip`/`roxmltree`/`comrak`/`markdown` 的版本/K/SPDX/MSRV | **未验证**（无缓存、无外网，F-18） | 联网 `cargo add --dry-run` + `cargo metadata` + `cargo tree` |
| V-02 | `cargo deny check licenses` 对 8 个新包的实际判定 | **未验证** | `cargo install cargo-deny && cargo deny check licenses` |
| V-03 | 3 个新依赖在 MSRV 1.89 下真实编译 | **未验证** | 实现第一步 canary：写 `Cargo.toml` 后 `cargo check -p sc-parser` |
| V-04 | 自建 PDF 对真实论文的覆盖率 | 未实现 | `fixtures/docs/rt03/` + 人工抽检 |
| V-05 | 双栏判定在真实双栏论文上的误判率 | 未实现 | 同上；`order_hits` 统计 |
| V-06 | 文档分支性能四值 | 未实现 | `cargo test --release sc4_nf_perf_budget -- --ignored` |
| V-07 | `SC4-A-03…A-11` 的实际结果 | 未开始 | 实现 + fixture + 金标 |
| V-08 | `check_repo_hygiene` 在 L6 + `fixtures/docs` 就位后的结果 | **未验证**（L6 尚未落盘） | 落 L6 后跑 `python3 -B scripts/check_repo_hygiene.py` |
| V-09 | `--list` 的 `test_` 计数在契约扩展后仍为 115 | **未验证**（`Cargo.toml` 未改、未编译） | 实现第一步 `cargo test -p sc-parser -- --list \| grep -c '^test_'` |
| V-10 | `pulldown-cmark` 的 GFM 表格/脚注事件与七类块完全对齐 | **未验证**（未编译） | 内联最小 MD + 事件打印（实现阶段） |
| V-11 | `quick-xml` 对 10 MiB DOCX 的内存峰值 | **未验证** | 大 DOCX fixture + RSS 采样 |
| V-12 | `adler2`/`miniz_oxide`/`crc32fast`/`unicase`/`cfg-if` 的 advisory 历史 | **未验证** | `cargo audit`/`cargo deny check advisories` |
| V-13 | 空用户密码解密对 R2/R3/R4/R5/R6 的真实兼容性（含 AES-256 hardened hash） | **未验证**（无真实加密样本；仅设计 + 合成 fixture，U-03） | `fixtures/docs/edge/encrypted_{owner_only,r6}.pdf` 实跑；若取得真实带权限密码的论文，补 1 例人工核对 |

### 2.12.3 覆盖缺口（沿用 `spec.md` 的 `SC4-G-01…08`，不重编号）

| 编号 | 缺口 | 本文档的处置 |
| --- | --- | --- |
| `SC4-G-01` | T-10 无设计/任务文档 | 本文档是首版设计；`tasks.md` 由后续 `spec-task-agent` 生成 |
| `SC4-G-02` | `fixtures/docs/` 不存在（F-9） | §2.7 给出完整目录与合成脚本；未建前 `SC4-A-03…A-10` 记“未开始” |
| `SC4-G-03` | RT-03 第 2 条与 A6 冲突 | 用户已裁决只返回信号；`docs/development.md:172` 原文未回写（不在本轮） |
| `SC4-G-04` | 解析库未选型/未实测 | §2.4 给出 3 包实测 + 6 候选未验证 + 推荐/回退；`Cargo.toml` 未写 |
| `SC4-G-05` | 库的 MSRV 未知 | 3 包 MSRV 已实测（1.71.1/1.56/1.67 ≤ 1.89）；未编译验证（V-03）。**注意**：`workspace_skeleton/spec.md:184` 仍写“MSRV 固定 1.85”，与 `Cargo.toml`/`development.md` 的 1.89 不一致，属跨规格不一致，登记但不回写 |
| `SC4-G-06` | 扫描件/加密/损坏无专用失败码 | 默认复用 `no_content` + 12 个新告警；**空用户密码可解密的加密 PDF 走成功路径、不产生失败码**（U-03）；新增码只在 `SC4-Q-06` |
| `SC4-G-07` | 真实文档覆盖为零 | §2.7.2 明确“合成 fixture”，**不得**声称“实测真实文档” |
| `SC4-G-08` | T-10 扩展可能影响 T-09 的 113 例 | F-13…F-16 逐项证据化；`SC4-A-12` 用 `--list` 与 sha256 拦截 |

**补充观察（不新增编号，仅登记）**

1. `workspace_skeleton/spec.md:184` 的“MSRV 固定 1.85”与 `Cargo.toml` 的 `rust-version = "1.89"`、`rust-toolchain.toml` 的 `1.89.0` 不一致（F-10）。T-10 按 1.89 设计；该不一致的修订属 T-06 范围。
2. `Stats` 实际有 **11** 个字段（10 项 + `strips`，`api.rs:239-240`），而 `spec.md` §7.5-5 写“十项统计”。T-10 不改变该字段，仅在文档中如实标注。
3. `verify_deps.py` 的输出标签仍为“无外部依赖 (check_external_deps)”，但数据是 `external=53`。这是标签文案与数据的偏差（T-09 遗留），T-10 不改脚本。
4. PDF 的 `TableRow` 与 `Footnote` 在本切片中不产出（§2.6.1），这意味着 `SC4-E-38` 的“七类块”对 PDF 只用到 5 类；`spec.md` 未要求 PDF 表格/脚注，故不构成缺口的放宽，但需在报告中如实写“PDF 覆盖 5/7 类”。

### 2.12.4 开放问题的处理结论（`SC4-Q-01…13`）

| 编号 | 问题摘要 | 本设计结论 | 是否需用户裁决 |
| --- | --- | --- | --- |
| `SC4-Q-01` | 入口复用 `html_bytes` 还是新增字段 | **复用 `html_bytes`**；`format_hint` 进 `ParseOptions` | **需**（位置，U-01） |
| `SC4-Q-02` | 扫描件信号形态 | `no_content + scanned_pdf + stats.scan`（不是“成功空正文”） | 否（采纳默认） |
| `SC4-Q-03` | DOCX 修订/批注 | 排除删除、保留插入、批注不入正文（`SC4-D-14`） | 否 |
| `SC4-Q-04` | 双栏验收强度 | 2 栏 + 阅读顺序锚点 + 块序列 `sha256`；3 栏不做 | 否（采纳默认） |
| `SC4-Q-05` | 解压炸弹上限 | 64 MiB / 100:1 / 10,000 条目 + 解压中复检 | 否 |
| `SC4-Q-06` | 是否新增 4 个失败码 | **不新增**（`SC4-D-21`） | 否（采纳默认） |
| `SC4-Q-07` | Markdown HTML 片段 | 剥标签保文本；脚本段整体丢（`SC4-D-16`） | 否 |
| `SC4-Q-08` | front matter | 默认不识别、原文保留；`true` 分支不实现 | **需**（U-04） |
| `SC4-Q-09` | 空密码可解密的 PDF | **空用户密码可解密则继续；否则失败**（`SC4-D-09`；失败复用 `no_content + encrypted_document`） | 否（2026-11-21 已裁决，采纳默认） |
| `SC4-Q-10` | 标题缺失兜底 | 文件名主干兜底；主干为空才 `title_missing` | 否 |
| `SC4-Q-11` | PDF 上限数值 | 认可 500 页 / 200,000 / 2,000,000 | 否 |
| `SC4-Q-12` | DOCX 脚注编号 | 按引用顺序重编 1..N | 否 |
| `SC4-Q-13` | 依赖选型/版本/许可/MSRV/K | 3 包实测 + 推荐组合 + 回退；其余未验证 | **需**（确认推荐组合与 U-02） |

### 2.12.5 待确认项汇总（按阻塞程度排序）

| 优先级 | 编号 | 一句话 | 不裁决的后果 |
| --- | --- | --- | --- |
| **P0（阻塞实现）** | U-02 | PDF 是否自建（无外网/无 PDF 库缓存） | 不自建则 PDF 分支无法落地，`SC4-A-03…A-06` 全为“未开始” |
| **P0（阻塞实现）** | U-01 | `format_hint` 放 `ParseOptions` 是否接受 | 不接受则需改 6 处 T-09 构造，`SC4-A-12` 的隔离项失效 |
| **P0（阻塞实现）** | U-07 | `api.rs` 上限调到 640 | 坚持 520 会迫使枚举跨文件，破坏 `Warning.code` 单一性 |
| **P1（影响接口）** | U-05 | `Stats.format` 必填还是可选 | 可选则 `SC4-A-02` 的 format 断言改写 |
| **P1（影响接口）** | U-06 | 页码进 `path_summary` 还是新增 `page` 字段 | 新增字段会扩 `StripRecord` 契约 |
| **P1（影响精度）** | U-04 | front matter 默认口径 | 两种口径都要改金标（1–3 个噪声块） |
| **P2（证据）** | `SC4-R-01/R-02` | `cargo deny` 与编译未验证 | 实现第一步 canary 才能关闭 |

> **U-03 已不在待确认清单**：用户于 **2026-11-21** 裁决采纳 `SC4-Q-09` 默认口径（空用户密码可解密则继续，否则失败），落点见 §0.2/§0.4/§2.1.6/§2.6.3/§2.8.2。

---

## 结论（供快速评审）

1. **入口与分派**：`ParseRequest` **零改动**，`html_bytes` 复用为“待解析字节”，`format_hint` 放进 `ParseOptions`（F-13/F-14 的证据驱动）；`pipeline::parse` 仍是唯一公共入口，前置 3 行分派，HTML 路径原样保留（`SC4-D-01/02/03`）。
2. **模块与文件**：新增 **27 个 `src` + 6 个 `tests`**，`.rs` 总数 `64 → 97`（`I-1` 数据变化）；PDF 拆 10 文件（解密原语落在既有 `object.rs`/`stream.rs`，**不新增文件**），DOCX 7 文件，MD 3 文件，入口仍 12 行（`SC4-E-40` 与 `check_skeleton_size` 同时满足）。
3. **PDF 算法**：自建对象层/流/字体/内容/版式（`flate2` 解压），双栏三条件判定、页眉页脚三条件剥离、跨页启发式合并、扫描件双阈值；**加密 PDF 只用空用户密码尝试一次**——可解密则继续解析、否则稳定失败（自建 MD5/SHA-2/AES/RC4 原语，不引外挂库）；**不 OCR、不联网、不暴力、不交互**（`SC4-D-05…10`）。
4. **DOCX 算法**：自建只读 ZIP + `quick-xml` 事件流；中央目录预检 + 解压中复检；标题层级三级优先；`w:del`/`w:ins`/批注/隐藏/域代码按规格排除（`SC4-D-11…14`）。
5. **Markdown 算法**：`pulldown-cmark 0.13.0`（`default-features=false` + 表格/脚注/删除线）；自建 HTML 片段剥离器（不引渲染、不执行脚本）；七类块映射表逐项可查（`SC4-D-15…17`）。
6. **契约与兼容**：只做“+9 选项字段、+4 统计字段、+12 告警、+6 剥离原因、+3 新公共类型”，失败码**零新增**，`CONTRACT_VERSION` 保持 1；T-09 的 113 例与 RT-01 由 F-13…F-16 + `--list` 计数 + sha256 三重拦截。
7. **依赖选型（实测/未验证分列）**：`pulldown-cmark 0.13.0`（MIT / 1.71.1）、`quick-xml 0.37.5`（MIT / 1.56 / `forbid(unsafe_code)`）、`flate2 1.1.1`（MIT OR Apache-2.0 / 1.67 / 纯 Rust 后端）**离线实测**；净新增 **7** 条白名单、`external 53 → 60`；PDF/DOCX 专用库**未验证**，附可复制探针命令。
8. **诚实缺口**：PDF 专用库未验证（V-01）、`cargo deny` 未跑（V-02）、3 包未编译（V-03）、真实文档覆盖为零（`SC4-G-07`）、RT-03 原文未回写（`SC4-G-03`）、MSRV 文档不一致（补充观察 1）、PDF 只用 5/7 类块（补充观察 4）、**空用户密码解密的 R2–R6 兼容性未验证（V-13）**——全部登记，未做修饰。
9. **本轮可判**：`SC4-A-01` 的条款计数（45/12，F-22）、`SC4-A-12` 的 T-09 文档 sha256（F-23）、依赖闭包的 8 包许可证字段（F-19/F-20）；其余按实现阶段判定，**不得**写成“已验证”。
10. **不改的东西**：`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`、`.github/**`、`docs/specs/sc_parser/**`、`docs/todo.md`、`docs/development.md`、`docs/architecture.md`、`docs/user-guide.md`、`docs/specs/sc_parser_docs/spec.md`——本轮全部只读。