# 实现方案 · sc-parser 网页正文抽取首个切片（T-09）

> 版本：**v1.0** ｜ 日期：**2026-11-19** ｜ 状态：**已按用户 2026-11-21 裁决回写（TQ-11…TQ-15 = A、TQ-2 = B、O-1 = B）**
> 类型：增量架构设计（HOW）｜本文档**只回答"怎么做"**：不创建、不修改任何 Rust 源码，不生成 `tasks.md`，不写逐行实现代码。
> 上游需求：`docs/specs/sc_parser/spec.md` v1.0（**1044 行 / 94,463 B / sha256 `55171745ba9e6c225edfeab9190dd96d6292c20712d6d73a56fcd1284a9ae17c`**；EARS **71 条** `SC3-E-01…71`；验收 **16 项** `SC3-A1…A16`；待确认 **13 项** `Q-1…Q-13`；跨规格约束 **12 项** `C-1…C-12`；缺口 **8 项** `G-1…G-8`）
> 上游基线（本轮**只读**）：`docs/specs/workspace_skeleton/{spec,design,tasks}.md` · `docs/specs/sc_core_domain/{spec,design,report}.md` · `docs/specs/sc_store/{spec,design,report}.md`
> 工程背景：`docs/architecture.md` §2 A6 / §4.1 / §5 · `docs/development.md` §1.2 §2 §3.1 §4.1–§4.5 §6 §7（RT-01）· `docs/project-overview.md` §5 F2、§8 硬约束 3/4/5、§10
> 用户裁决落点：**Q-1 = A（引入 `scraper`，CSS 选择器 + html5ever 容错）**；Q-2 不支持 GBK；Q-3 不解析 JSON-LD；Q-4 作者可空、fixture 保证作者信号；Q-5 fixture 为仓库内最小 HTML、不联网；Q-6 块序列 + 纯文本；Q-13 单页 ≤ 50 ms 为本轮新增的**更严**目标；其余 Q 按 `spec.md` 默认口径。
> 编号空间隔离：本文档使用 `D-05…D-19`（方案内决策，索引见 §0.5）、`U-01…U-11`（本文档待确认项）、`R-1…R-12`（存量约束）、`RK-1…RK-10`（风险）；**不定义也不改写** `SC3-E-*`、`SC3-A*`、`Q-*`、`C-*`、`G-*`，也不改写 T-06 的 `A1–A12`/`N1/N2`、T-07 的 `SC-E-*`/`SC-A*`、T-08 的 `SC2-E-*`/`SC2-A*`。

---

## 0. 事实基线（本文档全部结论的证据起点）

### 0.1 本轮实测（2026-11-19，命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| F-1 | `find crates -name '*.rs' \| wc -l` | `41` | 0 |
| F-2 | `cat crates/sc-parser/Cargo.toml` / `wc -l crates/sc-parser/src/lib.rs` | 仅 `sc-core = { workspace = true }`；`lib.rs` **3 行** `//!` | 0 |
| F-3 | `python3 -B -c` 解析 `Cargo.lock` | `lock_packages=11`：`libc redb` + 9 个成员 | 0 |
| F-4 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；**`packages=11 external=2 whitelisted=2 unlisted=0 stale=0`**；`CONTRACT_SHA256=1a813c76…5dcdc9` | **0** |
| F-5 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`files=75`；`I-1 rust_sources=41`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`；`check_skeleton_size` → `entries=9 checked=8 violations=0` | **0** |
| F-6 | `cargo check -p sc-parser` | `Finished dev profile … in 0.08s` | **0** |
| F-7 | `cargo test -p sc-parser` | `running 0 tests` / `test result: ok. 0 passed` | **0** |
| F-8 | `cargo test -p sc-core` | `error: the compiler unexpectedly panicked`（rustc 1.85.0 doctest 阶段 ICE） | **101** |
| F-9 | `cargo test -p sc-store` | `test result: FAILED. 70 passed; 6 failed`（`cache/*` 4 项、`codec` 1 项、`ledger` 1 项） | **101** |
| F-10 | `cargo add scraper --dry-run -p sc-parser` | `Couldn't resolve host name (index.crates.io)` / `download of config.json failed` | **101** |
| F-11 | `ls fixtures` | `No such file or directory` | **1** |
| F-12 | `command -v just / cargo-nextest / cargo-deny` | 三者**均无输出**（未安装） | 1 |
| F-13 | `grep -n 'skipped' .github/workflows/ci.yml` | 第 14 步为 `[skipped][T-09] 快照校验`，注释 `启用时改为：cargo insta test --check` | 0 |
| F-14 | `sed -n '473,540p' crates/sc-core/src/knowledge.rs` | `Source` 实际字段：`id`/`platform`/`url`/`title`/`author`/`captured_at_ms`/`content_hash`；**无 `published_at`/`language`/`content_text`** | 0 |
| F-15 | `python3 -B -c` 读 `LANGUAGE_LAYER_RULES` | 允许后缀集合为 `.rs`/`.py`/`.toml,.lock,.yml,.yaml,.gitignore`/`.md`/`.js,.swift,.kt,.css`；**`.html`/`.json`/`.bin` 不在任何层** | 0 |

**由 F-7 与 F-8/F-9 得出的硬口径（与任务描述不一致，必须如实登记）**：
"本机 `cargo test` 因链接器不可用 exit 101" 这一表述**已被本轮实测推翻**。`sc-store` 能链接并运行 **70 个 `#[test]`**（失败 6 项是 T-08 功能问题，不是链接问题）；`sc-core` 的 101 来自 **doctest 阶段 rustc ICE**；`sc-parser` 的 0 来自"没有任何测试"。
因此本文档的口径是：**本机具备运行 `#[test]` 的能力（F-9 证据）；但 T-09 的测试能否在本机整体通过尚未证明（F-7 为 0 用例），实现阶段第一步必须做一次 canary（§2.9.4）**。设计不把"仅 CI"当作先验结论，但**验收证据仍以 CI 为主**（用户要求 + CI 第 8 步已覆盖 workspace）。

**由 F-10 得出的硬口径**：沙箱无外网。`scraper` 的**版本、传递依赖数 K、SPDX 许可证、MSRV 全部未实测**。本文档凡涉及这四项，一律写"**未实测**"，**不估算 K、不预填版本号**（`SC3-E-69` 明确要求实测）。

**由 F-14 得出的硬口径**：`SC3-A16` 的 `mapping_ok=true` 在当前 `sc-core` 上**不可达**。`spec.md` §6.2 的 5 个字段名中只有 `title`、`byline→author` 能在 `Source` 找到对应；`published_at`/`language`/`content_text` **不存在**。登记为 `U-01`，不得写成"已验证"。

**由 F-15 得出的硬口径**：`fixtures/` 一旦建立，`check_repo_hygiene.py` 的 `check_file_whitelist` **必红**（`.html`/`.json`/`.bin` 未归入 L1–L5）。这是 `spec.md` 未登记的跨规格影响，本文档在 §2.10.2 给出最小修订方案（新增 L6 测试夹具层），并登记 `U-02`。

### 0.2 用户裁决的落点（逐条可追溯，不静默扩权）

| 裁决 | 本文档落点 | 直接受影响条款 |
| --- | --- | --- |
| **Q-1 = A：引入 `scraper`** | §2.1.4.3（DOM 构建）、§2.4（集成边界）、§2.8（白名单扩展顺序） | `SC3-E-68`（裁决前零依赖）→ **失效**；`SC3-E-69` 生效；`SC3-E-71` 由"禁止"转为"未登记即红" |
| Q-2：不支持 GBK | §2.1.4.2（UTF-8 严格校验）、§2.5 | `SC3-E-15`/`-18`/`-54` 与 `SC3-A11-6` 保持"可诊断失败" |
| Q-3：不解析 JSON-LD | §2.1.4.7（元数据信号表不含 `application/ld+json`） | `SC3-E-23`/`-25` 的候选集固定为 5 + 4 个 HTML 信号 |
| Q-4：作者可空、fixture 保证作者信号 | §2.1.4.7、§2.7.2 | `SC3-E-24` 原样；RT-01 `byline=10/10` 由 fixture 设计保证 |
| Q-5：fixture 为仓库内最小 HTML、不联网 | §2.7（目录结构、标注格式、人工签署） | `SC3-A8…A10` 的成立前提；`SC3-E-66` 不受影响 |
| Q-6：块序列 + 纯文本 | §2.6（输出契约）、§2.1.4.8 | `SC3-E-44`…`-53`；不产出 Markdown |
| **Q-13 单页 ≤ 50 ms（本轮收紧）** | §2.10.1、§2.11.3、`U-03` | **与 `spec.md` §4.1 的 p95 ≤ 200 ms 冲突**；按本文档 `D-05` 处理：50 ms 为**目标值**、200/400 ms 为**验收门限**，两者并列报告，不把门限改成 50 ms |
| 其余 Q 按默认 | Q-7 保留表格与 alt；Q-8 认可默认阈值；Q-9 允许只读 fixture；Q-10 不移除 `SKELETON_PHASE_CRATES`；Q-11 不做 CLI；Q-12 不引 `thiserror`/`tracing`/`insta` | 见 §2.12 逐条映射 |

### 0.3 术语口径（与 `spec.md` §2 严格对齐，不另造词）

| 术语 | 本文档用法 |
| --- | --- |
| 正文、正文块、候选容器、剥离区域、链接密度、文本密度、置信度、登录墙、软换行、金标、召回率、残留率、站点硬编码 | 沿用 `spec.md` §2 定义 |
| **正文根（content root）** | 评分选中并最终承载块序列的容器；`stripped_regions` 与置信度均以它为基准。`spec.md` §5.3 已使用该词，本文档起统一为"正文根"（不再用"正文候选根"） |
| **元素路径摘要（path summary）** | 剥离记录的定位串：`标签` + 前 3 个 class 词，如 `div.sidebar.hot-list` |
| **闸门（gate）** | 位于流水线前段、**按失败优先级串行**执行的判定步骤；闸门顺序即 `SC3-E-60` 的优先级顺序 |
| **规则表（rules table）** | `rules.rs` 中集中登记的常量集合：区域词表、选择器、分隔符、阈值、评分权重、置信度权重、标点集、装饰 alt 词、实体清单 |
| **canary** | 实现阶段第一步写入的 1 个最小 `#[test]`，用于实测"本机能否运行 T-09 的测试"（F-7 为 0 用例，尚不能证明） |
| **未实测** | 本文档对"版本/K/许可证/MSRV/性能"的强制标注；出现该词即表示**不得**在 `Cargo.toml`、白名单或报告中填入估算值 |

**命名禁区（硬）**：`SC3-E-64` 的验收要求 `crates/sc-parser/src` 中 `KpId`/`NodeId`/`Ulid`/`canonical_name` 命中 **0**。因此本组件的内部树节点句柄**不得**命名为 `NodeId`，统一使用 `Elem`/`NodeHandle`（`u32` 索引 newtype）。同理 `SC3-E-65` 要求 `prompt`/`llm`/`chat`/`tool_call`/`kp_extract` 命中 0，`SC3-E-66` 要求 `std::net`/`std::env`/`SystemTime::now`/`Instant::now`/`db.`/`redb` 命中 0——**测试代码不受此限（扫描范围仅 `src`），但实现代码必须逐条自检**。

### 0.4 本文档待确认项（必须由用户裁决，不静默采纳）

| 编号 | 取舍 | 本文档采用 | 若否决的影响面 |
| --- | --- | --- | --- |
| **U-01** | `spec.md` §6.2 的 5 字段映射与 `sc-core::Source` 实际字段不一致（F-14 缺 `published_at`/`language`/`content_text`） | 按**语义映射**产出 5 个逻辑字段，报告中写 `mapping_ok=2/5`，并列出缺字段 | `SC3-A16` 的 `mapping_ok=true` 不可达；需 T-07 扩展 `Source` 或本规格修订映射表（两者都不在本轮范围） |
| **U-02** | `fixtures/` 的 `.html`/`.json`/`.bin` 会被 `check_file_whitelist` 判红（F-15） | 新增 **L6 测试夹具层**（`contracts.py` 一条 `LayerRule`），保留内容扫描面 | 若改用"把 `fixtures` 加入 `SCAN_EXCLUDED_DIRS`"，则 fixture 内容逃逸云红线词/绝对路径扫描，属削弱门禁，不推荐 |
| **U-03** | 用户 Q-13 的"单页 ≤ 50 ms"与 `spec.md` §4.1 的 p95 ≤ 200 ms 冲突 | **双阈值并列**：50 ms 为目标、200/400 ms 为门限；报告两列都写，超 50 ms 但 ≤ 200 ms 时判"达标（未达目标）" | 若要求 50 ms 成为**门限**，必须修订 `SC3-E-01`/`SC3-A13`，并重新确认参考机与是否含 fixture 文件 IO |
| **U-04** | `SC3-E-26` 需"当前年份 + 1"上界，而 `SC3-E-66` 禁止读系统时钟 | `ParseOptions` 增可选字段 `reference_year: Option<u16>`（默认 `None`）；`None` 时上界用常量 `PUBLISHED_AT_MAX_YEAR = 2100` | 需在 `spec.md` §6.5 登记该字段（属新增可选字段，符合 `SC3-E-08`；未登记则该选项被 `SC3-E-20` 拒绝） |
| **U-05** | `SC3-E-27` 只要求"小写透传"，§6.2 又要求 BCP-47 子集 | `<html lang>` 小写后若不符合 `2–3 字母 + 可选 -2–8 位` → 写 `und` + `language_invalid` warning | 若要求原样透传（不校验），需删除 `language_invalid` warning 并放宽 §6.2 |
| **U-06** | `SC3-A8`/`A10` 要求比较前做 **Unicode NFC**，而 Rust 标准库无归一化 | **不实现 NFC**；fixture 建库规范强制 NFC（人工保证），报告写 `nfc=not_applied`（fixture 已约束） | 若必须运行时归一化，需引入 `unicode-normalization`（新增外部依赖 + 白名单 + 裁决），或自实现（约 600 行，不建议） |
| **U-07** | DOM 节点数超 `max_nodes` 时无登记失败码（8 码中无 `too_many_nodes`） | 返回 `too_large`（`detail=node_count`），与"资源超限"语义一致 | 若要求归 `too_deep`，需在 `spec.md` 明确"深度与节点数共用 too_deep"，否则 `SC3-A3` 的 8 码断言会松动 |
| **U-08** | `spec.md` §2 的"文本密度 = 非链接非空白字符数 / 容器**字节规模**"在 scraper 上不可取值（不暴露源字节区间） | 改用可复算口径：`plain / (total_text + element_count)`（§2.1.4.4） | 若坚持"字节规模"，需保留源字节偏移映射（scraper 不提供，需自建 tokenizer，等于方案 E） |
| **U-09** | `spec.md` §5.1 SC3-E-19 写 `metadata.sources`，SC3-E-29 写 `stats.metadata_sources` | 统一为 **`stats.metadata_sources`**；`SC3-E-19` 的"回填"按同一字段理解 | 若要求两处并存，需新增 `ParseDocument.metadata_sources` 字段（属新增可选字段） |
| **U-10** | `SC3-E-50` 要求"未知实体字面保留"，但解码由 html5ever 完成，其行为需实测 | 双保险：非法**数字**实体在构建前替换为私有区占位符、构建后还原为字面；命名实体按 HTML5 规范保留字面，并用 fixture 验证 | 若实测发现 html5ever 输出 U+FFFD 而非字面，需扩大占位符替换范围（仍在 `decode.rs` 内闭环） |
| **U-11** | CI 第 14 步注释指向 `cargo insta test --check`（F-13），与 Q-12"不引 insta"冲突 | **保留第 14 步的 `[skipped][T-09]` marker 原样**（`check_ci_contract` 要求其存在）；RT-01 由第 8 步 `just test` 内的 `tests/rt01.rs` 覆盖；新增 sc-parser 性能步 | 若要求"启用第 14 步"，则 `check_ci_skipped_steps` 必红，需同步改 `CI_SKIPPED_MARKERS`（属 T-06 文件） |

### 0.5 方案内决策索引（`D-05…D-19`，全部可回查）

| 编号 | 决策 | 落点 | 性质 |
| --- | --- | --- | --- |
| D-05 | 性能双阈值：50 ms 为目标、200/400 ms 为门限 | §2.11.3 | 偏差（U-03） |
| D-06 | 构建前预检"宽进严出"（深度上界 ×4，仅止损不判失败） | §2.1.4.3 | 偏差 |
| D-07 | 节点数超限返回 `too_large(detail=node_count)` | §2.1.4.3 | 偏差（U-07） |
| D-08 | 文本密度分母用"文本量 + 标签数"替代"字节规模" | §2.1.4.4 | 偏差（U-08） |
| D-09 | 剥离记录超限不新增 `other`，累加末条 `count` | §2.1.4.5 | 偏差 |
| D-10 | 作者 `class` 用整词匹配而非子串 | §2.1.4.7 | 偏差 |
| D-11 | `table_row_noise` 的可复算触发口径 | §2.1.4.8 | 补空 |
| D-12 | `ParseOptions` 不用 `#[non_exhaustive]` | §2.2.1 | 方案选择 |
| D-13 | `Block` 用 `enum` 而非"统一结构 + kind" | §2.3.2 | 类型安全 |
| D-14 | `TableRow.cells` 保存单元格数组而非拼好的字符串 | §2.3.2 | 可断言性 |
| D-15 | `metadata_sources` 用 4 个 `String` 而非 `enum` | §2.3.2 | 向前兼容 |
| D-16 | 失败时用 `Option<PartialStats>` 而非完整 `Stats` | §2.3.2 | 防误读 |
| D-17 | `expected_block_sha256` 可"实现产出 + 人工核对" | §2.7.3 | 流程 |
| D-18 | 首个测试为 canary（验证本机能否跑 `#[test]`） | §2.9.4 | 流程（V-8） |
| D-19 | `FailureCode::InvalidOption` 单列，不计入 8 个解析码 | §2.1.4.1、§2.2.2 | 偏差（SC3-E-58） |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

> 判定依据：代码/配置中存在**可复用的契约载体**（类型、常量、校验器、依赖边、CI 步骤），且与需求条款语义一致。匹配度不足 100% 的项**必须写明差异**，不得四舍五入为"已实现"。匹配度四档：100% / 75% / 50% / 25%。

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| `SC3-E-11` 请求四字段的类型载体（`html_bytes`/`url`/`content_type`/`options`） | 无任何类型；`sc-parser` 公共 API 面为空 | `crates/sc-parser/src/lib.rs:1-3` | 0%（仅注释） |
| `SC3-E-07` 入口三要素注释（职责/组件/不做） | `//!` 三行齐备，且 `check_crate_header` 断言存在 | `crates/sc-parser/src/lib.rs:1-3`；`scripts/check_repo_hygiene.py:96-107` | 100%（原文保留，后续仅在子模块追加） |
| `SC3-E-64` "不生成领域实体"的**前置条件**：`sc-parser` 无 `sc-core` 实体依赖 | `Cargo.toml` 只有 `sc-core`（用于未来的字段映射注释），无实体构造调用 | `crates/sc-parser/Cargo.toml:8-9` | 75%（依赖边在，调用面为 0；需靠命名禁区维持） |
| `SC3-E-69`/`-71` 的**登记基础设施**：外部依赖白名单 + 双向差集判定 | 已由 T-08 落地：`EXTERNAL_DEPENDENCY_WHITELIST`（2 条）+ `unlisted/stale` 判定 | `scripts/scverify/contracts.py:31-46`；`scripts/verify_deps.py:231-250` | 100%（机制可复用，T-09 只需追加条目） |
| `SC3-E-68` 裁决前零第三方依赖的**现状** | `cargo tree` 等价证据：`Cargo.lock` 11 包 = 9 成员 + `redb` + `libc`，`external=2` | `Cargo.lock`；F-3/F-4 | 100%（当前即满足；Q-1=A 后转为失效） |
| `SC3-E-04`/`-10` "不 panic"的**门禁前置** | workspace 级 `clippy::unwrap_used = "deny"` | `Cargo.toml:31-32` | 75%（只拦 `unwrap`，不拦 `panic!`/索引越界；需 §2.5 的额外自检） |
| `SC3-E-08` 契约版本常量 | 无；`sc-parser` 尚无常量 | — | 0% |
| 性能预算的**可复制范式** | CI 第 12/13 步已有的 `--release perf_ -- --ignored --nocapture` 形态 | `.github/workflows/ci.yml:72-78` | 75%（范式可复制；sc-parser 步尚未建） |
| `SC3-A13` 的 release 取证通道 | 同上；且 `cargo test --release` 在本机可链接（F-9 证明 `#[test]` 能跑） | `.github/workflows/ci.yml:72-78`；F-9 | 75%（通道在；fixture 与测试未建） |
| `SC3-A6` 红线词扫描的**执行面** | `check_repo_hygiene.py` 的 `check_cloud_keyword`/`check_abs_path` 覆盖全仓（含未来 `crates/sc-parser/src`） | `scripts/check_repo_hygiene.py:80-93` | 100%（工具就位；被扫对象未写） |
| `SC3-A15` 的跨规格门禁 | `verify_deps` 9 断言、`check_repo_hygiene` 8 断言、`check_ci_contract` 7 断言，本轮全绿（F-4/F-5） | `scripts/*.py` | 100%（当前绿；T-09 会改变 `I-1` 与外部依赖计数） |

**结论**：`sc-parser` 的**抽取能力实现为 0 项**。上表 12 项全部是"载体/门禁就位、能力未实现"；**不得**据此声明任何 `SC3-E-30…-57` 已满足。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| `SC3-E-69`/`-71` 引入 `scraper` 后逐条登记 | 白名单现有 2 条（`redb` 直连 + `libc` 传递），判定为 `unlisted==0 && stale==0` | **新增语义不变、条目增加**；`external` 从 2 变为 `2+K`，K 未实测 | 追加 1 条 `direct` + K 条 `transitive`，`owner_task="T-09"`；不改判定逻辑（§2.8） |
| `SC3-E-07` 公共 API 文档 | 现仅 3 行注释、零公共项 | 需 `#![deny(missing_docs)]` + 每个 `pub` 项 `///`，且入口仍 ≤15 行 | 入口只放属性与 `pub mod`；公共类型全在 `api.rs`（§2.1.3） |
| `SC3-A6` 的 `domain_hits=0` | 现有工具能扫全仓，但**无 `sc-parser` 专属规则** | 需新增"域名/站点名/协议字面量"检索项，且不得误伤 `rules.rs` 的选择器字符串 | `rules.rs` 只登记语义选择器（`article`/`main`/`[itemprop=author]`），**不登记任何 URL 形态**；断言见 §2.4.4 |
| `SC3-A8…A10` 的 RT-01 | `fixtures/` **不存在**（F-11） | 无样例即无 RT-01；且 fixture 会触发 `check_file_whitelist` 红（F-15） | 建 10 页 + 10 份金标 + `REVIEW.md`；先落 L6 层（U-02），再落 fixture（§2.7） |
| `SC3-A13` 性能取证 | CI 只有 sc-core / sc-store 两步 | sc-parser 需独立步骤；且 Q-13 目标 50 ms 与门限 200 ms 并存 | 新增第 15 步（§2.10.3）；报告并列 target/budget |
| `check_skeleton_size` 的 `checked=` 证据 | 现 `entries=9 checked=8`（`sc-parser` 在集合内） | T-09 后 `sc-parser` **仍在集合内**（Q-10 不移除），入口必须 ≤15 行且无业务关键字 | 入口 11 行布局（§2.1.3）；`checked` 保持 8 |
| `I-1 rust_sources` 计数 | 现 `41`（F-5） | 新增 src + tests 文件后必然变化 | **不改脚本**；报告并列"T-06 基线 9 / T-07 23 / T-08 41 / T-09 N"（§2.10.4） |

### 1.1.3 需要新增的功能或接口

按 `spec.md` 的 6 组能力划分。每组给出输入、输出、核心逻辑与依赖关系；**这些是"能力接口"，不是代码实现**。

#### G1 · 输入闸门与解码（对应 `spec.md` §5.1）

| 项 | 内容 |
| --- | --- |
| 新增物 | `decode`（字节闸门、BOM、换行、UTF-8、charset 冲突、实体占位）、`precheck`（标签数/深度预检） |
| 输入 | `&[u8]` + `content_type: Option<&str>` + `ParseOptions` |
| 输出 | `DecodedDocument { text, warnings, input_bytes }` 或 `ParseFailure` |
| 核心逻辑 | 闸门**严格按失败优先级串行**：`empty_input` → `too_large(bytes)` → `invalid_encoding` → `not_html` → `too_deep(预检)`；每步都在"分配与输入等量结构"之前返回 |
| 依赖 | G6（失败码）、`rules.rs`（阈值） |

#### G2 · DOM 构建与资源护栏（对应 `spec.md` §4.2）

| 项 | 内容 |
| --- | --- |
| 新增物 | `dom`（唯一 `use scraper` 点）、`precheck`（构建前上界估计） |
| 输入 | 归一化后的 `&str` |
| 输出 | `Dom { tree, nodes, max_depth, index }`；超限 → `too_large(detail=node_count)` / `too_deep` |
| 核心逻辑 | 构建前：`<` 计数 > `max_nodes` 即必然超限（每标签至少 1 元素节点，**无误差**）；构建后：精确遍历统计 `node_count`/`max_depth_seen` |
| 依赖 | `scraper`（html5ever 容错树）、G1 |

#### G3 · 候选评分与正文根选择（对应 `spec.md` §5.3.1-1/2）

| 项 | 内容 |
| --- | --- |
| 新增物 | `candidate`（5 特征评分）、`signature`（同构签名） |
| 输入 | `Dom` + `min_text_chars` + `rules` 权重 |
| 输出 | `ContentRoot { handle, score, plain_chars }` 或"无候选" |
| 核心逻辑 | `article`/`main`/`[itemprop=articleBody]` 若 plain 达标则**直接胜出**（`SC3-E-31`）；否则按 §2.1.4.4 的整数评分取最高，平局取 DOM 先序 |
| 依赖 | G2、`rules.rs` |

#### G4 · 区域剥离流水线（对应 `spec.md` §5.3.1-3…14）

| 项 | 内容 |
| --- | --- |
| 新增物 | `strip`（编排）、`stats`（剥离记录） |
| 输入 | `Dom` + `ContentRoot` |
| 输出 | `StripOutcome { blocks_source, records, stripped_chars }`；登录墙 → `no_content` |
| 核心逻辑 | 8 阶段固定顺序：`structural` → `wordlist` → `link_density` → `repeated` → `comment` → `ad` → `author_bio` → `hidden` 复核；每阶段只处理上阶段留下的子树快照 |
| 依赖 | G3、`rules.rs`（词表/阈值） |

#### G5 · 块序列化与元数据（对应 `spec.md` §5.2、§5.4）

| 项 | 内容 |
| --- | --- |
| 新增物 | `blocks`（七类块 + 空白 + 实体 + 脚注 + 表格 + alt）、`metadata`（标题/作者/时间/语言） |
| 输入 | 剥离后的正文根 + `Metadata` 信号 |
| 输出 | `Vec<Block>` + `Metadata` + `metadata_sources` |
| 核心逻辑 | 先序显式栈遍历；块类型由"标签 + 是否块级 + 是否脚注区"三维判定；空白折叠与 `pre` 保留的边界由 `in_pre` 布尔驱动 |
| 依赖 | G4、`rules.rs` |

#### G6 · 置信度与失败语义（对应 `spec.md` §5.5）

| 项 | 内容 |
| --- | --- |
| 新增物 | `confidence`（5 特征加权）、`api::ParseFailure`（8 码）、`api::Warning`（登记枚举） |
| 输入 | 评分结果 + 剥离统计 + `min_confidence` |
| 输出 | `confidence: u8` 或 `extraction_below_threshold` |
| 核心逻辑 | 万分比整数加权 + 四舍五入（`(sum + 50) / 100`）；权重表 Σ=10000；闸门顺序 = 失败优先级 |
| 依赖 | G3/G4 |

#### G7 · fixture 与 RT-01 工具（对应 `spec.md` §5.7.2/§5.7.4）

| 项 | 内容 |
| --- | --- |
| 新增物 | `fixtures/web/**`、`tests/support/{fixture,expected,json,sha256}.rs` |
| 输入 | 只读文件系统（`env!("CARGO_MANIFEST_DIR")` 宏，不用 `std::env`） |
| 输出 | 召回/残留/hits 计数 + 块序列 `sha256` |
| 核心逻辑 | 归一化（空白折叠 + 小写；**不做 NFC**，U-06）；`must_include`/`must_exclude` 由人工核定 |
| 依赖 | 无第三方；**测试代码不得读环境变量、不得写文件** |

#### G8 · 依赖治理与验收证据（对应 `spec.md` §5.6）

| 项 | 内容 |
| --- | --- |
| 新增物 | `Cargo.toml` 的 `scraper = "=X.Y.Z"`（X 未实测）、白名单条目、CI 性能步 |
| 输入 | 联网实测结果（当前**阻塞**，F-10） |
| 输出 | `transitive=K`、`external=2+K`、SPDX、MSRV 四项登记 |
| 核心逻辑 | 落地顺序见 §2.8.2（实测 → 空白名单 → 改判定 → mutation → 加依赖） |
| 依赖 | G1–G7 的完成不依赖它；但 **G2 的编译依赖它** |

## 1.2 存量功能详细分析

### 1.2.1 `sc-parser` 现状（3 行 + 1 条依赖）

- **接口契约**：无公共类型、无公共函数、无错误类型。`pub` 面为空。任何"复用现有解析能力"的说法都不成立。
- **业务规则**：无。
- **扩展点**：`lib.rs` 的 `//!` 三行由 `check_crate_header` 断言必须包含 `//!` 与 `不做`，**只能追加、不能改写**（改写会使"职责/组件/不做"三要素语义漂移，虽不红但破坏可读性）。
- **约束**：
  1. 入口 ≤ **15 行**，去注释后不得出现 `struct `/`enum `/`impl `/`trait `/`use `/`const `/`static `（`check_skeleton_size`，`scripts/check_repo_hygiene.py:110-136`）。→ `pub mod` 允许，`pub use` **禁止**。
  2. `SKELETON_PHASE_CRATES` 含 `sc-parser`（Q-10 不移除），故 `checked=8` 保持不变。
  3. 依赖只有 `sc-core`；`sc-core` 是叶子（`check_leaf_purity` 断言 `core_sc_deps=0`），故 `scraper` **只能挂在 `sc-parser`**。
  4. `sc-core::text` 是 `pub(crate)`（`crates/sc-core/src/text.rs`），**不可跨 crate 复用**；`trim`/`char_count`/`collapse_whitespace`/`truncate_display` 需在 `sc-parser` 内部自写一份（语义相同，代码独立）。

### 1.2.2 门禁契约（`verify_deps` / `check_repo_hygiene` / `check_ci_contract`）

| 检查 | 函数 | 当前证据（F-4/F-5） | T-09 的关系 |
| --- | --- | --- | --- |
| 成员集合精确为 9 | `check_member_set` | `members=9` | **不变**（不加成员） |
| 依赖边双向差集 | `check_edge_set` | `allowed=21 actual=21` | **不变**（`scraper` 非 `sc-*`，不进边集） |
| 无反向/同级依赖 | `check_reverse_edges` | `ranks=9 violations=0` | **不变** |
| `sc-core` 为叶子 | `check_leaf_purity` | `core_sc_deps=0` | **不变**（`scraper` 挂 `sc-parser`） |
| `sc-agent` 不依赖 `sc-store` | `check_agent_no_store` | `tree_hits=0` | **不变** |
| 依赖图无环 | `check_no_cycle` | `nodes=8 cycles=0` | **不变** |
| 无 dev/build 边 | `check_dev_edges` | `dev_edges=0 build_edges=0` | **必须保持 0**：测试零 dev 依赖（Q-12），`scraper` 必须写 `[dependencies]` |
| 外部依赖白名单 | `check_external_deps` | `external=2 whitelisted=2 unlisted=0 stale=0` | **T-09 唯一必须改数据的检查**：`external` → `2+K`，白名单 → `2+K` 条（§2.8） |
| 文件类型 L1–L5 | `check_file_whitelist` | `files=75 violations=0` | **新增 `.rs` 全部归 L1（允许）；`fixtures/**` 会违规（U-02）** |
| 禁止产物计数 | `check_forbidden_artifacts` | `hits=0` | **不变**（`.html`/`.json`/`.bin` 不在禁止模式；但 `fixtures` 内**不得**出现 `.js` 独立文件） |
| 云红线词 | `check_cloud_keyword` | `hits=0` | **fixture 内容也会被扫**：不得出现 `api_key`/`apiKey` 等 4 词 |
| 无绝对路径 | `check_abs_path` | `hits=0` | **fixture 内容也会被扫**：不得出现 `/Users/`、`/home/` |
| 入口注释含职责与不做 | `check_crate_header` | `entries=9 violations=0` | **不变**（保留 3 行 `//!`） |
| 入口体积与业务关键字 | `check_skeleton_size` | `entries=9 checked=8 violations=0` | **必须保持**：入口 11 行（§2.1.3） |
| 脚本仅标准库 | `check_script_stdlib_only` | `scripts=16 violations=0` | **不变**（不新增脚本） |
| pyproject 零第三方 | `check_py_deps_empty` | `dependencies=[]` | **不变** |
| CI 7 条静态断言 | `check_ci_contract` | `passed=7 failed=0` | **必须保持**：第 14 步 marker 原样（U-11）；新增步骤不得含 `continue-on-error`/`|| true`/`set +e` |

### 1.2.3 `sc-core` 可复用面（单向依赖的边界）

| 能力 | 位置 | 可用性 | 本文档处置 |
| --- | --- | --- | --- |
| `DomainError` + 稳定 `code()` | `crates/sc-core/src/error.rs` | 公开 | **不使用**：`sc-parser` 需要自己的 8 码 `ParseFailure`（`SC3-E-58`），映射 `domain.*` 会污染失败码集合 |
| `Source` 字段与 `try_new` | `crates/sc-core/src/knowledge.rs:492` | 公开 | **不构造**（`SC3-E-64`）；只提供字段映射说明（§2.3.3） |
| `text` 归一化原语 | `crates/sc-core/src/text.rs` | `pub(crate)` | **不可用**，自写（§1.2.1-4） |
| `Ulid` | `crates/sc-core/src/ulid.rs` | 公开 | **禁止引用**（`SC3-E-64` 的 `Ulid` 命中 0） |
| `MAX_DEPTH` 等树常量 | `crates/sc-core/src/tree.rs:8` | 公开 | **不复用**：那是知识点树深度，与 DOM 深度（256）语义不同，复用会造成"同一常量两义" |

### 1.2.4 存量约束与不可协商项（设计红线）

| 编号 | 约束 | 证据 | 设计处置 |
| --- | --- | --- | --- |
| **R-1** | 入口 ≤15 行、无业务关键字、禁 `pub use` | `check_repo_hygiene.py:16-23,110-136` | 11 行布局（§2.1.3） |
| **R-2** | 测试零 dev 依赖 | `check_dev_edges`；Q-12 | `scraper` 写 `[dependencies]`；测试只用 `std` |
| **R-3** | `sc-core` 保持叶子 | `check_leaf_purity` | `scraper` 只挂 `sc-parser` |
| **R-4** | 不新增 workspace 成员、不改依赖边矩阵 | `EXPECTED_MEMBER_COUNT=9`、`EXPECTED_ALLOWED_EDGE_COUNT=21` | 不加 crate、不加边 |
| **R-5** | 云红线词 4 个、绝对路径 2 个全仓命中 0 | `contracts.py:139-144,19` | 源码与 fixture 双重自检 |
| **R-6** | 不写文件、不读写库、不联网、不读时钟、不读环境变量 | `SC3-E-06/66` | `src` 内零 `std::fs` 写、零 `std::net`、零 `std::env`；测试用 `env!` 宏 |
| **R-7** | 失败码封闭为 8 个 | `SC3-E-58` | `api::FailureCode` 枚举 8 变体，`#[non_exhaustive]` **禁止**（会允许扩展） |
| **R-8** | 块类型封闭为 7 个 | `SC3-E-44` | `api::Block` 枚举 7 变体，同上 |
| **R-9** | 域名/站点名/协议字面量 0 | `SC3-E-34/70` | `rules.rs` 只放语义选择器；断言 §2.4.4 |
| **R-10** | 禁止 `NodeId`/`KpId`/`Ulid`/`canonical_name` 标识符 | `SC3-E-64` | 内部句柄命名 `Elem`/`NodeHandle`（§0.3 命名禁区） |
| **R-11** | 禁止 `prompt`/`llm`/`chat`/`tool_call`/`kp_extract` | `SC3-E-65` | 注释与标识符双重自检 |
| **R-12** | 外部依赖未登记即红 | `SC3-E-71`；`check_external_deps` | 落地顺序强制"先登记后加依赖"（§2.8.2） |
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam shadowing false

actor "测试/评审者" as REV
component "sc-ingest\n(A1 本地接收)" as ING
component "sc-tools\nsource_parse (A6 调用方)" as TOOL
component "sc-cli\n(无头调试, Q-11 不含 parse)" as CLI
component "sc-extension\n(浏览器投递, 远端)" as EXT

component "sc-parser\n(A6 网页正文抽取)" as P
component "scraper + html5ever\n(唯一外部依赖)" as SCR
database "fixtures/web\n(只读金标, 仓库内)" as FX
cloud "网络 / 模型 / 数据库" as NONE

REV --> FX : 维护 HTML 与 expected/*.json
REV --> P : cargo test -p sc-parser（RT-01 执行）
ING --> P : ParseRequest(html_bytes, url, content_type, options)
TOOL --> P : ParseRequest + ParseOptions（同步调用）
CLI --> P : 本地字节（只读，后续任务）
EXT ..> ING : 投递（不经本组件）
P --> SCR : Html::parse_document（进程内，CPU）
P --> TOOL : ParseOutcome(blocks/text/metadata/confidence/stats)
P ..> FX : 测试期只读（env! 基准路径）
P -[hidden]-> NONE
note bottom of NONE
  本组件不触碰：DNS / HTTP / 代理 / 文件写 / 数据库 / 模型 / 系统时钟
end note
@enduml
```

**通信属性**

| 边 | 协议 | 频率 | 说明 |
| --- | --- | --- | --- |
| `sc-ingest → sc-parser` | 进程内函数调用（`spawn_blocking` 内） | 每篇 1 次 | 同步 CPU 组件，`development.md` §4.2 |
| `sc-tools → sc-parser` | 进程内函数调用 | 每个 `source_parse` 1 次 | 工具层负责 `Source` 组装（`SC3-E-64`） |
| `sc-parser → scraper` | 进程内 crate 调用 | 每篇 1 次（DOM 构建） | 纯 CPU，无 IO |
| `sc-parser → fixtures` | 只读文件系统（**仅测试二进制**） | 每页 1 次 | 生产路径不读文件（`SC3-E-66`） |
| `sc-parser → 网络/DB/模型` | **无** | 0 | `SC3-E-09/66` |

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
skinparam shadowing false

package "sc-parser（公共面）" {
  [api.rs\nParseRequest / ParseOptions\nParseOutcome / Block / Warning] as API
  [pipeline.rs\nparse() 编排] as PIPE
  [rules.rs\n规则表 + contract_version] as RULES
}

package "internal（pub(crate)）" {
  [decode.rs\n闸门 + 解码] as DEC
  [precheck.rs\n标签/深度预检] as PRE
  [dom.rs\n唯一 use scraper] as DOM
  [candidate.rs\n5 特征评分] as CAND
  [strip.rs\n8 阶段剥离] as STRIP
  [signature.rs\n同构签名 FNV-1a] as SIG
  [blocks.rs\n七类块序列化] as BLK
  [metadata.rs\n标题/作者/时间/语言] as META
  [confidence.rs\n5 特征加权] as CONF
  [text.rs\n空白/截断/渲染] as TXT
  [stats.rs\n十项统计 + 剥离记录] as STAT
}

[scraper] as SCR
[std] as STD

API --> PIPE
PIPE --> DEC
DEC --> PRE
PRE --> DOM
DOM --> SCR
PIPE --> CAND
CAND --> RULES
CAND --> SIG
PIPE --> STRIP
STRIP --> RULES
STRIP --> STAT
PIPE --> BLK
BLK --> TXT
PIPE --> META
PIPE --> CONF
CONF --> RULES
PIPE --> API
TXT --> STD
@enduml
```

**模块职责与依赖方向（严格单向，无环）**

| 模块 | 职责 | 允许依赖 | 禁止 |
| --- | --- | --- | --- |
| `api` | 公共类型与公共枚举；**不含逻辑** | `std` | 依赖任何 internal 模块 |
| `pipeline` | 编排：闸门顺序、阶段调用、失败汇聚 | `api`、internal 全部 | 直接 `use scraper` |
| `rules` | 全部常量：选择器、词表、阈值、权重、标点集、装饰词、实体清单、`contract_version` | `std` | 任何逻辑分支、任何域名 |
| `decode` | 字节闸门与文本归一 | `rules`、`api` | 读文件/环境/时钟 |
| `precheck` | 构建前上界估计 | `rules` | 构建 DOM |
| `dom` | `use scraper` 唯一位置；自有句柄与显式栈游标 | `scraper`、`api` | 输出 `scraper` 类型给其他模块 |
| `candidate` | 5 特征评分与正文根选择 | `dom`、`rules`、`text` | `use scraper` |
| `strip` | 8 阶段剥离编排 | `dom`、`signature`、`rules`、`stats` | `use scraper` |
| `signature` | 结构签名（FNV-1a 64）与分组 | `dom` | 输出顺序依赖哈希容器迭代 |
| `blocks` | 七类块与空白/实体/脚注/表格/alt | `dom`、`rules`、`text` | `use scraper` |
| `metadata` | 4 类元数据与投票 | `dom`、`rules`、`text` | 解析 JSON-LD（Q-3） |
| `confidence` | 5 特征加权 | `rules` | 随机数/时钟 |
| `text` | 修剪/折叠/字符计数/32 字符截断/渲染 | `std` | `sc-core::text`（不可跨 crate） |
| `stats` | 十项统计与剥离记录（上限 2000） | `api` | 全局状态 |

### 2.1.3 目录与文件清单

**入口 `lib.rs`（11 行，硬上限 15）**

```text
 1  //! 职责：网页正文抽取（HTML → 块序列 / 元数据 / 置信度）；PDF/DOCX/MD/图片归 T-10/T-13。
 2  //! 组件：A6 解析层。
 3  //! 本 crate 不做：不调用模型、不访问网络、不写入存储、不生成领域实体。
 4
 5  #![deny(missing_docs)]
 6  #![forbid(unsafe_code)]
 7
 8  pub mod api;
 9  pub mod pipeline;
10  pub mod rules;
11  pub(crate) mod internal;
```

- 去注释后为 **6 行代码 + 2 个空行**：`#![deny(...)]`、`#![forbid(...)]`、`pub mod api;`、`pub mod pipeline;`、`pub mod rules;`、`pub(crate) mod internal;`（3 行注释 + 6 行代码 + 2 空行 = **11 行**，满足 ≤15）。
- **无 `pub use`**（`use ` 关键字会触发 `check_skeleton_size`）。
- `contract_version` 常量**不放入口**（`const ` 是业务关键字），放 `rules.rs`。
- `#![deny(missing_docs)]` 与 `#![forbid(unsafe_code)]` 不含业务关键字，允许。

**文件清单与行数上限**

| # | 文件 | 可见性 | 行数上限 | 内容 |
| --- | --- | --- | --- | --- |
| 1 | `src/lib.rs` | 公共入口 | **15（实际 11）** | 见上 |
| 2 | `src/api.rs` | `pub` | 340 | `ParseRequest`/`ParseOptions`/`ParseOutcome`/`ParseDocument`/`ParseFailure`/`Block`/`BlockKind`/`Metadata`/`Warning`/`WarningCode`/`Stats`/`StripRecord`/`StripReason`/`FailureCode` |
| 3 | `src/pipeline.rs` | `pub`（仅 `parse`） | 220 | 闸门顺序、阶段编排、失败汇聚、`stored_raw=false` 断言 |
| 4 | `src/rules.rs` | `pub` | 420 | `CONTRACT_VERSION=1`、`SELECTORS`、`REGION_WORDS`、`REGION_EXEMPTIONS`、`SEPARATORS`、`GATE_THRESHOLDS`、`SCORE_WEIGHTS`、`CONFIDENCE_WEIGHTS`、`SEMANTIC_WEIGHTS`、`PUNCT_SET`、`DECORATIVE_ALT`、`ENTITY_NAMES`、`LOGIN_PHRASES`、`TITLE_SUFFIX_MAX=30` |
| 5 | `src/internal/mod.rs` | `pub(crate)` | 40 | 子模块声明，无逻辑 |
| 6 | `src/internal/decode.rs` | `pub(crate)` | 300 | 闸门 1–4、BOM、换行、UTF-8、charset 冲突、实体占位 |
| 7 | `src/internal/precheck.rs` | `pub(crate)` | 160 | `<` 计数、括号式深度上界 |
| 8 | `src/internal/dom.rs` | `pub(crate)` | 320 | **唯一 `use scraper`**；`Dom`/`Elem`/`NodeHandle`；显式栈遍历；`node_count`/`max_depth_seen` |
| 9 | `src/internal/candidate.rs` | `pub(crate)` | 300 | 5 特征、整数评分、正文根选择 |
| 10 | `src/internal/strip.rs` | `pub(crate)` | 380 | 8 阶段剥离、登录墙判定 |
| 11 | `src/internal/signature.rs` | `pub(crate)` | 200 | 结构签名、分组、文档序输出 |
| 12 | `src/internal/blocks.rs` | `pub(crate)` | 440 | 七类块、`in_pre`、实体、脚注、表格、alt |
| 13 | `src/internal/metadata.rs` | `pub(crate)` | 320 | 标题投票、作者规范化、时间解析、语言、来源登记 |
| 14 | `src/internal/confidence.rs` | `pub(crate)` | 180 | 5 特征整数加权 |
| 15 | `src/internal/text.rs` | `pub(crate)` | 240 | `trim`/`collapse`/`char_count`/`truncate32`/`render_text` |
| 16 | `src/internal/stats.rs` | `pub(crate)` | 200 | 十项统计、剥离记录上限、`truncated` |
| 17 | `tests/support/mod.rs` | 测试 | 80 | 路径基准、断言辅助 |
| 18 | `tests/support/fixture.rs` | 测试 | 140 | 只读加载 fixture 与金标 |
| 19 | `tests/support/json.rs` | 测试 | 220 | **最小 JSON 读取器**（零依赖） |
| 20 | `tests/support/sha256.rs` | 测试 | 200 | **自实现 SHA-256**（测试向量） |
| 21 | `tests/rt01.rs` | 测试 | 300 | 10 页召回/残留/元数据/块序列指纹 |
| 22 | `tests/boundary.rs` | 测试 | 320 | SC3-A11 的 12 组边界 |
| 23 | `tests/determinism.rs` | 测试 | 160 | 100 次重复 + 来源不变性 |
| 24 | `tests/perf.rs` | 测试 | 120 | 4 项 `#[ignore]` 性能用例 |

**总量上界**：`src` ≤ **4,100 行**（16 文件），`tests` ≤ **1,540 行**（8 文件）；新增 `.rs` = **24**（41 → **65**，与 §2.10.4 的 `I-1` 登记一致）。上限是**评审红线**，不是估算值；超出即需在实现报告中说明理由。

**为什么内部模块集中到 `internal/`**：入口只需 4 条 `mod` 声明（`api`/`pipeline`/`rules`/`internal`），既满足 15 行限制，又避免"每个模块一条声明挤满入口"。`internal/mod.rs` 承载 11 条子模块声明，其 40 行上限留足余量。

### 2.1.4 实现设计文档

#### 2.1.4.1 流水线总览

```plantuml
@startuml
start
:ParseRequest
（url/content_type 仅元数据）;
if (options 校验) then (越界)
  :Err(invalid_option)*;
  stop
endif
if (html_bytes.len()==0 或仅空白) then (是)
  :Err(empty_input);
  stop
endif
if (len > max_input_bytes) then (是)
  :Err(too_large / input_bytes);
  stop
endif
:去 BOM + 换行归一;
if (非 UTF-8) then (是)
  :Err(invalid_encoding);
  stop
endif
if (U+FFFD 占比 > 1%) then (是)
  :Err(invalid_encoding);
  stop
endif
if (前 4096 B 无 HTML 特征) then (是)
  :Err(not_html);
  stop
endif
:预检：标签数 / 深度上界;
if (预检超限) then (是)
  :Err(too_deep 或 too_large);
  stop
endif
:Html::parse_document（scraper）;
:精确统计 node_count / max_depth_seen;
if (精确超限) then (是)
  :Err(too_deep 或 too_large);
  stop
endif
:元数据投票（标题为空则提前失败）;
if (标题为空) then (是)
  :Err(title_missing);
  stop
endif
:8 阶段剥离;
if (登录墙 / 正文为空) then (是)
  :Err(no_content);
  stop
endif
:块序列化 + text 渲染;
if (output_chars > max_output_chars) then (是)
  :Err(too_large / output_chars);
  stop
endif
:置信度 5 特征;
if (confidence < min_confidence) then (是)
  :Err(extraction_below_threshold)\n（保留 confidence 与 stats）;
  stop
endif
:Ok(ParseDocument);
stop
@enduml
```

**闸门顺序即失败优先级**（`SC3-E-60`）：`empty_input > too_large > invalid_encoding > not_html > too_deep > title_missing > no_content > extraction_below_threshold`。实现上**不做"收集多个错误再排序"**，而是**串行短路**——因为串行顺序天然等于优先级，且避免"多错误同时成立时依遍历顺序抖动"的非确定性。

**唯一的例外**：`invalid_option` 不在 8 码之内，它是**参数错误**而非解析失败，发生在闸门之前。`spec.md` §6.5 明确要求"越界即 `invalid_option`"，与 `SC3-E-58` 的 8 码列表存在张力：本文档的处理是把 `invalid_option` 视为**调用方契约错误**，由 `pipeline::parse` 返回 `Err(ParseFailure { code: FailureCode::InvalidOption })`，`FailureCode` 枚举因此为 **9 变体**，但 `SC3-A3` 的"八类失败码"断言只统计**解析类** 8 个（`InvalidOption` 单列，不计入）。**登记为偏差**（`SC3-E-58` 字面要求"只使用 8 个失败码"），见 §2.13。

#### 2.1.4.2 输入闸门与解码

**闸门清单（顺序固定）**

| 序 | 条件 | 判定位置 | 返回 | `detail` | 备注 |
| --- | --- | --- | --- | --- | --- |
| G-0 | 任一 `ParseOptions` 字段越界或未登记 | `pipeline` 首行 | `InvalidOption` | 字段名（≤32） | 不夹取、不继续 |
| G-1 | `len == 0`，或全部为 ASCII 空白（`0x20/0x09/0x0D/0x0A`） | 解码前 | `empty_input` | `None` | BOM-only 在去 BOM 后命中 |
| G-2 | `len > max_input_bytes` | 解码前 | `too_large` | `input_bytes` | `SC3-E-17`：不得先解码 |
| G-3 | `std::str::from_utf8` 失败 | 解码时 | `invalid_encoding` | 首错字节偏移（十进制） | 拒绝孤立续字节/截断/超长/代理区 |
| G-4 | `U+FFFD` 占非空白字符 > 1% | 解码后 | `invalid_encoding` | `fffd_ratio`（如 `0.021`） | `SC3-E-54`；合法 UTF-8 下只有源文本本身含 FFFD 才触发 |
| G-5 | 前 4,096 字节无 `<`+字母，且无 `doctype`/`html`/`head`/`body`/`meta`（大小写不敏感） | 解码后 | `not_html` | `None` | 滑窗按字符边界推进，避免切开多字节 |
| G-6 | 标签数上界 > `max_nodes`，或深度上界 > `max_depth × 4` | 构建前 | `too_large`/`too_deep` | `node_upper`/`depth_upper` | 见 §2.1.4.3 |
| G-7 | 精确 `node_count > max_nodes` | 构建后 | `too_large` | `node_count` | **U-07** |
| G-8 | 精确 `max_depth_seen > max_depth` | 构建后 | `too_deep` | `max_depth_seen` | `SC3-A11-4` |
| G-9 | 标题四候选去空白后全空 | 元数据后 | `title_missing` | `None` | `SC3-E-22` |
| G-10 | 正文可见文本 < `min_text_chars` 且命中登录短语；或剥离后可见文本为 0 | 剥离后 | `no_content` | 命中的短语（截断）或 `empty_root` | `SC3-E-38/43` |
| G-11 | 归一化正文字符数 > `max_output_chars` | 序列化后 | `too_large` | `output_chars` | `SC3-E-53`：不静默截断 |
| G-12 | `confidence < min_confidence` | 最后 | `extraction_below_threshold` | `confidence` | 保留 `confidence`（`PartialStats.confidence`，TQ-13 = A）与 `stats` |

**BOM 与换行**

- 仅在**开头** `EF BB BF` 时去除，且只去一次（连续两个 BOM 只去第一个）。
- 换行归一：`\r\n` → `\n`，孤立 `\r` → `\n`。**`pre` 内也归一**（`SC3-E-47` 允许"除换行归一"）。
- 字符计数口径：Unicode 标量值（`chars().count()`），归一不影响计数。

**charset 声明冲突（`SC3-E-18`）**

| 来源 | 上限 | 取值 |
| --- | --- | --- |
| `content_type` 的 `charset=` | 128 字符 | 解析到 `;` 或末尾，去引号、小写 |
| `<meta charset>` / `<meta http-equiv=content-type>` | 前 1,024 字节内 | 同上 |

- 两者任一存在且**非 `utf-8`**，而字节又是合法 UTF-8 → 成功 + `encoding_declaration_mismatch` warning。
- **不猜测编码**：不建编码探测表、不引入 `encoding_rs`（Q-2）。
- 两者均为 `utf-8` 或均缺失 → 无 warning。

**实体处理（`SC3-E-49/50`）**

| 情形 | 处理 | 责任方 |
| --- | --- | --- |
| 命名实体（19 个登记名 + HTML5 全集） | 由 html5ever 按规范解码 | `scraper` |
| 十进制/十六进制数字实体（码点合法） | 由 html5ever 解码 | `scraper` |
| 数字实体码点非法（`D800–DFFF`、`> 0x10FFFF`、负值） | **构建前**替换为占位符 `U+E000 + 序号`（私有区），构建后还原为原始字面 | `decode`（自实现） |
| 未登记命名实体（如 `&foo;`） | 按 HTML5 规范保留字面；同时 `unknown_entity_count += 1` | `scraper` + `decode` 预扫描计数 |

- `unknown_entity` 的**计数口径**：预扫描源文本中形如 `&[A-Za-z][A-Za-z0-9]{1,31};` 且名称**不在 `ENTITY_NAMES` 登记清单**内的出现次数。该计数是**保守估计**（html5ever 可能已解码其中少数），设计已在 `U-10` 登记；`SC3-A11-8` 的 `unknown_entity_count=2` 由 `&foo;` + `&#xD800;` 两个输入保证。
- 占位符区间 `U+E000..=U+F8FF` 在输出前必须被清空：若还原后仍有占位符残留（说明源文本本身含私有区字符），保留原字符并记 `unknown_entity`；**不得**把占位符泄漏到 `text`（由 `blocks` 阶段的 `debug_assert` 与集成用例双重拦截）。

#### 2.1.4.3 DOM 构建与资源护栏

**构建**

- 唯一调用：`Html::parse_document(&decoded_text)`（`scraper`，底层 html5ever 容错树，含隐式闭合、foster parenting、SVG/MathML 命名空间）。
- `dom.rs` 对外只暴露自有句柄：`NodeHandle(u32)`、`Elem<'d>`（持 `&'d Dom` + 索引）；**其他模块看不到 `scraper::ElementRef`**。这是"只在单一模块 `use scraper`"的可检验形态（§2.4）。

**资源护栏三层**

| 层 | 时机 | 判据 | 结果 | 依据 |
| --- | --- | --- | --- | --- |
| L1 字节 | 解码前 | `len > max_input_bytes` | `too_large(input_bytes)` | `SC3-E-17` |
| L2 预检 | 构建前 | `<` 计数 > `max_nodes` → **必然**超限（每个起始标签至少 1 元素节点）；括号式深度上界 > `max_depth × 4` → **疑似**超深 | `too_large(node_upper)` / `too_deep(depth_upper)` | 本文档 `D-06`；**无误差**只对节点数成立 |
| L3 精确 | 构建后 | 显式栈遍历统计 `node_count`、`max_depth_seen`；**`node_count` = 元素节点数（不含文本节点）**，`max_depth_seen` 以 `html` 为 **0**（TQ-14 = A） | `too_large(node_count)` / `too_deep(max_depth_seen)` | `SC3-E-04`；`U-07` |

**为什么必须有 L2**：`scraper`/html5ever **不提供构建期预算回调**，10,000 层嵌套会先被完整构建再被 L3 发现——这与"不得因资源耗尽 OOM"（`SC3-E-04`）冲突。L2 用**一次线性扫描**（约 1 遍字节）换取"超深输入在构建前止损"。深度上界是**启发式**（忽略 void 元素与隐式闭合），故阈值取 `max_depth × 4` 的宽松倍数，**只用于提前止损，不用于判失败**——真正的 `too_deep` 判定仍以 L3 为准。这一"宽进严出"策略登记为 `D-06`。

**显式栈遍历**

- `Vec<Frame>` 显式栈，`Frame { handle, child_index }`；禁止递归（10,000 层会爆栈）。
- 遍历顺序：**DOM 先序**（父 → 子按文档序 → 兄弟）。所有下游输出（块、剥离记录、同构分组）都以此顺序为准，保证 `SC3-E-03` 的逐字节确定性。
- 遍历中不分配与节点数等量的 `Vec`（除 `node_count` 计数器与剥离记录），峰值内存目标 ≤ `12 × 输入字节 + 4 MiB`（`SC3-E-01`）。

**`node_count` 定义（TQ-14 = A，已裁决）**：**元素节点数**（不含文本节点；注释同样不计）。`max_depth_seen` 以 `html` 为深度 **0**。理由：`SC3-E-61` 只要求"可由输入重新计算"，未约束必须含文本；元素口径与 L2 的 `<` 计数上界同构，便于交叉校验。**历史口径（v1.0，已被本裁决取代）**：原文为"元素节点 + 文本节点，注释计入；`max_depth_seen` 以 `html` 为 1"，保留于此仅用于追溯，不再是验收口径。

> **实现回写（v1.1，2026-11-21｜DV-4 / TQ-14，已裁决 A）**
> 实测实现与旧 L3 口径不一致：`internal/dom.rs:149-161` 的 `walk_stats` 只遍历 `ElementRef`（**仅计元素节点**），根 `html` 深度为 **0**；`internal/dom.rs:164-166` 的 `build` 同以 0 起。已登记的 4 个内联用例按此口径断言：`test_node_count_exact = 6`（`html/head/body/div/p/span`）、`test_max_depth_seen = 4`（`dom.rs:394-405`）。
> **裁决结论（用户 2026-11-21 确认）**：采用 **A**——本节口径改为"`node_count` = 元素节点数、`max_depth_seen` 以 `html` 为 0"，4 个内联用例一字不改；备选 B（改实现 + 同步 4 例断言值）已被否决，若日后改判须同步改断言并重跑。**本节注记不增删任何用例，对 113 例口径影响 = 0**；裁决记录在 `tasks.md` 4A/DV-4。

#### 2.1.4.4 候选容器评分

**特征定义（全部整数、可复算）**

设容器 `C`：
- `total` = `C` 下全部文本字符数（含链接文本、含空白）
- `link` = `C` 下 `<a>` 后代的文本字符数
- `plain` = `total − link − 空白字符数`
- `tags` = `C` 下元素节点数（不含 `C` 自身）
- `blocks` = `C` 的**直接子元素**中块级标签数（`p div li section article h1..h6 blockquote pre table tr ul ol figure`）
- `punct` = `plain` 中命中 `PUNCT_SET` 的字符数
- `sem` = `SEMANTIC_WEIGHTS[C.tag]`（0..10000）

| 特征 | 公式 | 归一化上限 | 说明 |
| --- | --- | --- | --- |
| `f_text` | `plain × 10000 / max(1, total + tags)` | 10000 | **U-08**：以"文本量 + 标签数"替代"字节规模" |
| `f_link` | `10000 − min(10000, link × 10000 / max(1, total))` | 10000 | 链接密度越低分越高 |
| `f_punct` | `min(10000, punct × 10000 / max(1, plain) × 10000 / PUNCT_REF)`，`PUNCT_REF=800`（8% 为满分） | 10000 | 标点密度反映"成句" |
| `f_blocks` | `min(10000, blocks × 10000 / BLOCK_REF)`，`BLOCK_REF=20` | 10000 | 块级子节点数 |
| `f_sem` | `SEMANTIC_WEIGHTS[tag]` | 10000 | `article=10000`、`main=9000`、`section=6000`、`div=4000`、`td=2000`、其他=1000；`role=main/article` +1000（封顶 10000）；`itemprop=articleBody` +2000（封顶） |

**合成**

```text
score(C) = (f_text×W_TEXT + f_link×W_LINK + f_punct×W_PUNCT + f_blocks×W_BLOCKS + f_sem×W_SEM) / 10000
W_TEXT=3000, W_LINK=2500, W_PUNCT=1500, W_BLOCKS=1000, W_SEM=2000   → Σ=10000
```

**选择规则（顺序固定）**

1. **语义优先**：若存在 `article` / `main` / `[itemprop=articleBody]` 且其 `plain ≥ min_text_chars`，取**文档序第一个**作为正文根（`SC3-E-31`）。语义容器**不豁免剥离**——后续 8 阶段仍在其内部执行。
2. **评分兜底**：否则对所有 `plain ≥ min_text_chars` 的候选按 `score` 降序取第一；**平局取文档序最早**（禁止依赖 `HashMap` 迭代序）。
3. **body 兜底**：若无候选达标且 `body` 的 `plain ≥ min_text_chars`，取 `body` 并记 `high_link_density`（若其链接密度超阈）；否则进入 G-10 判定。

**平局与确定性**：排序键为 `(-score, 文档先序号)`，`sort_unstable_by_key` 在**唯一次级键**下是确定的。所有候选存在 `Vec`（按先序追加），不用 `HashMap` 存候选。

#### 2.1.4.5 区域剥离流水线（8 阶段）

```plantuml
@startuml
skinparam shadowing false
start
:阶段1 structural\nscript/style/noscript/template/注释/\niframe/object/embed/svg/canvas/form/hidden/display:none;
:阶段2 wordlist\nclass/id/role/aria-label 整词匹配;
:阶段3 link_density\n候选根内超阈子树;
:阶段4 repeated\n同构兄弟 ≥3 且各自链接密度 >30;
:阶段5 comment\n同构 ≥3 且含作者+时间样式\n或 role/itemprop=comment;
:阶段6 ad\nins.adsbygoogle/[data-ad]/整词 ad/advert/sponsor;
:阶段7 author_bio\n正文根内整词 author 且文本 <300;
:阶段8 hidden 复核\n剥离后仍可见性为 hidden 的残留;
:登录墙判定（不剥离、直接失败）;
:记录 stripped_regions（上限 2000）;
stop
@enduml
```

| 阶段 | `reason` | 判定条件（全部为"且"） | 例外（不剥离） |
| --- | --- | --- | --- |
| 1 | `structural` | 标签 ∈ `{script,style,noscript,template,iframe,object,embed,svg,canvas,form}`；HTML 注释；`hidden` 属性；内联 `style` 含 `display:none`/`visibility:hidden` | 无（无条件剥离） |
| 2 | `wordlist` | `class`/`id`/`role`/`aria-label` 按 `空白 - _ .` 切分后**逐词**命中 `REGION_WORDS`（25 词） | `header` **作为 `class`/`id`/`role` 词在任何位置都不剥**（避免误剥页头导航与文章标题区；TQ-15 = A）；仅 `header` **标签**在 `article`/`main` 外按结构性剥离。`footer` 在 `article` 内部**剥离**（文档页脚与文章页脚均视为非正文） |
| 3 | `link_density` | 候选根内某子树的链接密度 > `link_density_threshold`（默认 50） | 该子树是**唯一**通过 `min_text_chars` 的候选 → 保留 + `high_link_density` warning（`SC3-E-35`） |
| 4 | `repeated` | 同父下 ≥3 个兄弟的结构签名相同，且各自链接密度 > 30 | 该父节点**被选为正文根** → 整段保留（`SC3-E-40`） |
| 5 | `comment` | 同父下 ≥3 个同构兄弟，每块含"作者样式节点 + 时间样式节点"；或 `role=comment` / `itemprop=comment` | 块内出现 `h1..h6`，或块文本 > 2,000 字符 → 不判评论（降低误判） |
| 6 | `ad` | `ins.adsbygoogle`；`[data-ad]`；整词 `ad`/`advert`/`sponsor`；"外链图 + 赞助词"组合块 | `figure > figcaption` 保留；正文内普通外链引用/参考文献链接/图注**不剥离**（`SC3-E-37`） |
| 7 | `author_bio` | 正文根内 `class`/`id` 整词含 `author` 且可见文本 < 300 字符 | 无；剥离前先尝试用其文本补全 `byline`（`SC3-E-41`） |
| 8 | `hidden` | 剥离后再复核：`aria-hidden=true`、`style` 再解析后仍 hidden 的残留 | 无 |

**整词匹配算法（`SC3-E-33` 的核心）**

1. 取属性值 → 小写 → 以 `[空白] ∪ {-} ∪ {_} ∪ {.}` 切分为词序列。
2. 逐词与 `REGION_WORDS` 做**相等比较**，**禁止 `contains`**。
3. 单元用例（`SC3-A3` 必含）：
   - `class="header"` → 分词 `[header]`，`ad` 不命中 → **不剥**
   - `class="ad-slot"` → `[ad, slot]`，`ad` 命中 → **剥**
   - `class="reading"` → `[reading]`，`ad` 不命中 → **不剥**
   - `class="advertorial"` → `[advertorial]`，`ad`/`advert` 均不命中 → **不剥**（登记为"整词边界"的负向用例）

**同构签名（`signature.rs`）**

```text
sig(block) = FNV1a64( tag_sequence_join("\x1f") + "\x1e" + sorted_class_words_join("\x1f") )
```

- `tag_sequence`：块内**前 3 层**元素的标签名先序序列（超过 3 层截断，避免长列表签名过长）。
- `sorted_class_words`：块内所有元素 class 词的**并集**、去重、**字典序排序**（保证与 DOM 顺序无关）。
- `FNV1a64` 自实现（10 行），**不用 `std::hash::DefaultHasher`**（其算法跨 Rust 版本不保证稳定 → 违反 `SC3-E-03`）。
- 分组用 `BTreeMap<u64, Vec<usize>>`，输出按 `usize`（文档序）排序；**禁止**用 `HashMap` 的迭代序决定输出。

**登录墙（`SC3-E-38`）**

- 触发：正文根 `plain < min_text_chars` **且** 页面可见文本归一后命中 `LOGIN_PHRASES`（`login`、`sign in`、`register`、`subscribe`、`paywall`、`登录后阅读`、`付费`、`订阅`）。
- 短语匹配：**不分词**（`sign in` 含空格），小写 + 空白折叠后做 `contains`。这与"区域词表禁裸子串"不冲突：登录短语是**多词短语**，不是单词区域词。
- 结果：`no_content`，`detail` 为命中的短语（截断 32 字符），`blocks`/`text` 为空（`SC3-E-59`）。

**剥离记录（`SC3-E-42`，上限 2000）**

| 字段 | 类型 | 约束 |
| --- | --- | --- |
| `reason` | `StripReason`（**9 变体 = 8 个阶段语义 + `LayoutTable`（D-11）**） | 已裁决 A（TQ-12）：阶段 2 `wordlist` 复用 `structural`，**不单列变体**；不新增第 10 个值 |
| `path_summary` | `String` | `标签` + 前 3 个 class 词，≤ 64 字符 |
| `char_count` | `u32` | 该子树可见文本字符数 |
| `count` | `u32` | 同 `reason` + 同 `path_summary` 的聚合条数 |

- **超出 2000 条时不新增 `other`**（`spec.md` §5.3.1-13 写"聚合为 other"，与"`StripReason` 为 9 变体"冲突）：改为把剩余记录**累加到最后一条同名 `reason` 的 `count`**，并置 `stats.truncated=true`。这是本文档 `D-09`，登记为偏差（§2.13）。
- `stripped_char_count` = 所有记录 `char_count × count` 之和（含被聚合的部分）。

> **实现回写（v1.1，2026-11-21｜DV-2 / DV-5 / DV-6）**
> **DV-2（TQ-12，已裁决 A）**：`StripReason` 实为 **9 个变体**（`api.rs:366-385`）——`Structural`/`Ad`/`Comment`/`Login`/`Duplicate`/**`LayoutTable`**/`LinkDensity`/`AuthorBio`/`Hidden`。按裁决，上表与 `D-09` 已同步为"**9 变体 = 8 个阶段语义 + `LayoutTable`（布局表，`D-11`）**"；**不存在 `Wordlist` 变体**：阶段 2 `wordlist()` 命中即返回 `StripReason::Structural`（`internal/strip.rs:158-179`），即"词表剥离并入 `structural`，不单列变体"。`spec.md` 字面列有 `wordlist` 名的命名偏差由 `tasks.md` 5.5 / `report.md` §8.4 登记，**本轮不改 `spec.md`**。
> **DV-5（TQ-15，已裁决 A）**：阶段 2 例外已补全——`header` 作为 **`class`/`id`/`role` 词在任何位置都不剥**（`internal/strip.rs:172` 对 `header` 词 `continue`），只有 `header` **标签**在 `article`/`main` 外才剥离（`:162-167`）；已登记用例 `test_wordlist_ad_not_in_header` 断言 `wordlist(div class="header") == None`（`strip.rs:302-304`）**保留不改**。备选 B（改写用例）已被否决。
> **DV-6（登记即结，转 `tasks.md` 4A.7 TD-1…TD-4）**：四处尚未接线——① 行内 `sup` → `[n]`（`SC3-E-48`）；② 嵌套 `li` 父子文本重复计入块（`SC3-E-44/46`）；③ 剥离记录 `char_count` 用子树 `total`（含空白与链接文本）而非严格 `plain`（`SC3-E-42/61`，`strip.rs:61`）；④ `author_bio` 剥离前未回填 `byline`，元数据阶段仅用 `[class~="bio"]` 信号（`SC3-E-41`，`strip.rs:250-256`/`metadata.rs:18,69`）。
> 上述注记**均不增删用例**，**对 113 例口径影响 = 0**；完整登记见 `tasks.md` 4A。

#### 2.1.4.6 同构块去重与评论识别的关系

| 判据 | `repeated`（阶段 4） | `comment`（阶段 5） |
| --- | --- | --- |
| 兄弟数 | ≥3 | ≥3 |
| 结构签名 | **必须相同** | **必须相同** |
| 链接密度 | 各自 > 30 | 不限 |
| 额外信号 | 无 | 每块含"作者样式 + 时间样式"，或 `role/itemprop=comment` |
| 剥离范围 | 该兄弟组 + 各自子树 | 该兄弟组 + 各自子树（**含子回复**） |

**顺序理由**：先 `repeated` 后 `comment`，使"评论区的推荐卡片"先被 `repeated` 剥掉，避免评论判定把推荐卡片当成评论（推荐卡片通常无作者+时间）。反序会导致 `reason` 分布漂移，`SC3-A8` 的 `reason=comment ≥1` 与 `reason=repeated ≥1` 可能只有一个成立。

#### 2.1.4.7 元数据识别（标题 / 作者 / 时间 / 语言）

**标题投票（`SC3-E-21`）**

| 优先级 | 信号 | 选择器（登记于 `rules.rs`） | 备注 |
| --- | --- | --- | --- |
| 1 | `og:title` | `meta[property="og:title"]` 的 `content` | 显式元数据最高 |
| 2 | 唯一 `h1` | 页面内 `h1` 恰 1 个时取其文本 | 多个 `h1` → 跳过 |
| 3 | `title` | `title` 元素文本 | 需剥离站点名后缀 |
| 4 | `article h1` | `article h1` 首个 | 兜底 |
| — | 缺失 | 全空 | `title_missing` |

**站点名后缀剥离（无站点清单）**

- 分隔符集：`| - — – · _`（`SEPARATORS`）。
- 从右向左扫描**最后一个合格分隔符**；"合格"定义为：
  1. 分隔符右侧后缀长度 1..=30；
  2. 后缀**不含**任何分隔符（防止把 `A - B - C` 剥成 `A`）；
  3. 若分隔符是 `-`/`—`/`–`，其**左侧或右侧至少一侧为空白**（排除 `2024-11-19` 这类日期）。
- 剥离后主体去空白；为空则**不剥离**（回退原值），避免把纯站点名当标题主体。
- 单元用例：`"标题 - 站点 - 栏目"` → 只剥 `栏目`，得 `"标题 - 站点"`（`SC3-A10` 的"两个分隔符"用例）。

**作者（`SC3-E-23/24/41`）**

| 序 | 信号 | 取值 | 来源标记 |
| --- | --- | --- | --- |
| 1 | `meta[name=author]` | `content` | `meta[name=author]` |
| 2 | `meta[property="article:author"]` | `content` | `meta[property=article:author]` |
| 3 | `[rel=author]` | 可见文本 | `rel=author` |
| 4 | `[itemprop=author]` | 可见文本（优先 `[itemprop=author] [itemprop=name]`） | `itemprop=author` |
| 5 | `[class*=author]` / `[class*=byline]`（**整词**，非子串） | 可见文本 | `class=author` / `class=byline` |
| 6 | 阶段 7 的 `author_bio` 块 | 可见文本 | `author_bio` |

- **注意**：`spec.md` 写 `[class*=author]`（子串），与 `SC3-E-33` 的"禁裸子串"张力。本文档采用**整词匹配**（`class` 分词后含 `author`/`byline`），登记为 `D-10`；理由是"子串会命中 `authority`/`coauthor`"。
- 规范化流水线（顺序固定）：去首尾空白 → 内部连续空白折叠 → 去前缀（`By `、`by `、`作者：`、`作者:`、`文/`、`撰文`，**仅当**前缀位于首部且其后紧跟非空白字符）→ 去首尾空白 → 截到 100 字符（超长时截断并记 `byline_truncated` warning）。
- 验收：`byline` 中 `"By "` 命中 0；长度 1..=100；不得为 `"匿名"`、站点名、URL 片段（`SC3-E-24`）。
- 全缺失 → `byline=None` + `author_missing` warning，**不伪造**。

**时间（`SC3-E-25/26`）**

| 序 | 信号 | 取值 |
| --- | --- | --- |
| 1 | `meta[property="article:published_time"]` | `content` |
| 2 | `meta[name=pubdate]` / `meta[name=date]` | `content` |
| 3 | `time[datetime]` | `datetime`（缺失则取可见文本，但仅当文本能解析） |
| 4 | `[itemprop=datePublished]` | `content` 或 `datetime` |

- 解析器手写，只接受两种形态：`YYYY-MM-DD`、`YYYY-MM-DDTHH:MM:SS(Z|±HH:MM)`；秒可省略（`YYYY-MM-DDTHH:MM`）。
- **保留原偏移**，不做时区换算（`+08:00` 不得变 `Z`）。
- 范围校验：年份 ∈ `1970..=PUBLISHED_AT_MAX_YEAR`。`PUBLISHED_AT_MAX_YEAR` 的取值见 `U-04`：`ParseOptions.reference_year` 存在时为 `reference_year + 1`，否则为常量 `2100`。
- 非法/超范围 → `published_at=None` + `published_at_invalid` warning。
- **不读系统时钟**（`SC3-E-66`）：相对时间（"3 天前"）不推算。

**语言（`SC3-E-27`）**

- `html[lang]` → 小写 → 若符合 `^[a-z]{2,3}(-[a-z0-9]{2,8})*$` 则写入；否则或缺失 → `und`（非法时 + `language_invalid` warning，`U-05`）。
- **不做语言识别**、不按字符集猜语言。

**来源登记（`SC3-E-29`）**

`stats.metadata_sources` 四键：`title`/`byline`/`published_at`/`language`，值为**信号名字符串**（上表的"来源标记"）或 `"none"`。四键恒存在（`SC3-A10` 断言"四个键齐全"）。

#### 2.1.4.8 块序列化（七类块 + 边界）

**块类型判定表**

| 条件（按序判定，命中即停） | 块 | 附加字段 |
| --- | --- | --- |
| 处于 `pre` 内，或 `code` 是 `pre` 的**唯一**元素子节点 | `CodeBlock` | `lang`（`class="language-x"` 或 `data-lang`，≤32） |
| 标签 ∈ `h1..h6` | `Heading` | `level` = 1..6 |
| 标签 ∈ `li` | `ListItem` | `ordered` = 父为 `ol` |
| 标签 ∈ `blockquote` | `Quote` | — |
| 标签 ∈ `tr` | `TableRow` | `cells`（1..64，每格 ≤4096） |
| 处于脚注定义区（`role=doc-endnotes` 或整词 `footnote`/`footnotes`/`endnotes`） | `Footnote` | — |
| 其他块级标签（`p`/`div`/`section`/`article`/`td`/`figure`…） | `Paragraph` | — |

- **未知标签降级**：行内标签（`span`/`em`/`strong`/`a`/`b`/`i`/`u`/`small`/`mark`）并入当前块文本；未知块级标签按 `Paragraph`；**不新增第 8 类**（`SC3-E-44`）。
- `<br>` → 当前块内单个 `\n`（软换行），**不拆块**（`SC3-E-45`）。
- `p` → 结束当前块并开新块；无块级子节点的 `div` → 同上；`li`/`blockquote`/`h*`/`tr` 同理。

**空白（`SC3-E-46/47`）**

| 区域 | 规则 |
| --- | --- |
| 非 `pre` | 连续空白（空格、`\t`、`\n`、`\u{00A0}` 等 `char::is_whitespace`）→ 单空格；块首尾 `trim`；折叠后为空的块**删除** |
| `pre`/`code` | 只做换行归一（已在 `decode` 完成）+ 删行尾空白；保留行首缩进、内部连续空格、空行、`\t`；除实体解码外不改写 |

**脚注（`SC3-E-48`）**

- 引用：`sup` 内纯数字、`[n]` 形态、`role=doc-noteref` → 行内保留为 `[n]`。
- 定义区：`role=doc-endnotes` 或整词 `footnote`/`footnotes`/`endnotes` 的容器 → 每个定义（`li` 或 `p` 或 `div`）输出一个 `Footnote` 块。
- **编号与顺序**：按 DOM 先序，不重排、不重新编号；`SC3-A11-10` 断言 `1,2`。
- `keep_footnotes=false` → 引用与定义均剥离 + `footnotes_dropped` warning。

**表格（`SC3-E-51`）**

- `keep_tables=true`（默认）：每个 `tr` → `TableRow`；单元格文本去空白后以 `" | "` 连接进 `text`；`th` 行原样保留（不区分表头）。
- `keep_tables=false`：整表剥离 + `table_dropped` warning（1 条/页，不按行计）。
- 单元格数 > 64 → 截到 64 + `table_cells_truncated` warning；每格 > 4096 → 截断 + 同一 warning 的 `count` 累加。
- 布局表噪声：`table` 无 `th` 且 `tr` 数 > 20 且平均格数 ≤ 1 → `table_row_noise` warning（`spec.md` §5.4.3 提到该词但未定口径，本文档 `D-11` 给出可复算定义）。

**图片 alt（`SC3-E-52`）**

- `keep_image_alt=true` 且 `alt` 去空白后非空、且**整词**不命中 `DECORATIVE_ALT`（`image`/`photo`/`图片`/`配图`/`logo`/`icon`）→ 独立 `Paragraph` 插入原位。
- 纯装饰 → 丢弃（不产生块，也不产生 warning）。
- `alt` 文本 > 4096 → 截断。

**渲染（`text`）**

- `text = blocks.iter().map(render).collect::<Vec<_>>().join("\n")`。
- `CodeBlock` 内部保留 `\n`；`TableRow` 渲染为 `cells.join(" | ")`；`Heading` **不加** `#` 前缀（Q-6：不产出 Markdown）。
- 块内软换行 `\n` 原样保留。
- `char_count = text.chars().count()`（`SC3-E-61` 可复算）。

#### 2.1.4.9 置信度与失败优先级

**置信度 5 特征（万分比，Σ=10000）**

| 特征 | 公式 | 权重 |
| --- | --- | --- |
| `c_coverage` | `min(10000, root_plain × 10000 / max(1, page_plain))` | 3000 |
| `c_link` | `10000 − min(10000, root_link_ratio × 10000 / 100)` | 2000 |
| `c_structure` | `min(10000, block_count × 10000 / 25)`，有 `Heading` 则 `+2000`（封顶） | 2000 |
| `c_clean` | `10000 − min(10000, stripped_chars × 10000 / max(1, root_plain + stripped_chars))` | 1500 |
| `c_sem` | 正文根的 `SEMANTIC_WEIGHTS[tag]` | 1500 |

```text
weighted = Σ(feature_i × weight_i)            // 0..=10000_0000
confidence = (weighted / 10000 + 50) / 100     // 四舍五入到 0..=100
```

- 全程 `u64` 整数运算，**无浮点**（避免跨平台浮点差异；`SC3-E-03` 的逐字节一致要求）。
- `CONFIDENCE_WEIGHTS` 与 `SCORE_WEIGHTS` 均在 `rules.rs`，各自 Σ=10000（等价于 Σw=1.0，误差 0）。`SC3-A3` 的 `weights_in_one_module=true` 由"两个常量都在 `rules.rs`"满足。
- `confidence` 一律钳在 `0..=100`（理论上公式已保证，仍加 `min`）。

**失败优先级实现**

| 优先级 | 码 | 闸门 |
| --- | --- | --- |
| 1 | `empty_input` | G-1 |
| 2 | `too_large` | G-2 / G-6 / G-7 / G-11 |
| 3 | `invalid_encoding` | G-3 / G-4 |
| 4 | `not_html` | G-5 |
| 5 | `too_deep` | G-6 / G-8 |
| 6 | `title_missing` | G-9 |
| 7 | `no_content` | G-10 |
| 8 | `extraction_below_threshold` | G-12 |

- **同一字节可命中多个码时，串行闸门保证返回序号最小者**（`SC3-A3` 的 8 组两两冲突用例）。
- 例：8 MiB+1 字节的纯 JSON → `too_large`（G-2 先于 G-5），不是 `not_html`。
- 例：合法 UTF-8 但无标题的纯文本 → `not_html`（G-5 先于 G-9），不是 `title_missing`。
- 失败时 `blocks`/`text` **必须为空**（`SC3-E-59`）；`stats` 尽量带 `input_bytes`/`node_count`/`max_depth_seen`（`spec.md` §6.4-8）。
## 2.2 接口设计

### 2.2.1 总体设计

| 组 | 接口 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| E-1 入口 | `parse` / `parse_observed` | **稳定** | 唯一解析入口；纯函数，无全局状态 |
| E-2 请求与选项 | `ParseRequest` / `ParseOptions` / `ParseOptions::validate` | **稳定** | 字段新增须可选 + 默认（`SC3-E-08`） |
| E-3 结果 | `ParseOutcome` / `ParseDocument` / `ParseFailure` | **稳定** | 单值枚举，成功失败互斥（`SC3-E-63`） |
| E-4 块与元数据 | `Block` / `BlockKind` / `Metadata` / `Stats` | **稳定** | 七类块封闭（`SC3-E-44`） |
| E-5 告警与失败码 | `Warning` / `WarningCode` / `FailureCode` | **稳定** | 失败码封闭；告警码新增须登记 |
| E-6 规则表 | `contract_version` / `rules::*` 只读常量 | **稳定** | `SC3-E-62`/`-70` 的单一登记点 |
| E-7 观察者端口 | `ParseObserver` / `ParseEvent` | **实验** | 可选；不影响结果（`C-3`） |

**版本策略（`SC3-E-08`）**：`rules::CONTRACT_VERSION: u16 = 1`。新增字段必须 `Option<T>` 且有默认；删除或改义字段必须提升主版本并在 `spec.md` 登记。`ParseOptions` 的 `#[non_exhaustive]` **不使用**（会让调用方无法用结构体字面量构造，反而迫使 `Default` + 逐字段赋值）；改用 `Default` + 全部字段 `pub`，新增字段不破坏既有构造（因为既有调用方用 `ParseOptions::default()` 或 `..Default::default()`）。**该取舍登记为 `D-12`**。

### 2.2.2 接口清单

#### E-1 · 入口

```rust
/// 解析 HTML 字节为正文块序列与元数据。
///
/// # 副作用
/// 无。不写文件、不联网、不读写数据库、不读环境变量、不读系统时钟。
///
/// # 幂等性
/// 幂等。相同 `html_bytes`/`url`/`content_type`/`options` 必产生逐字节相同的输出。
///
/// # 失败时的部分输出
/// 不产生。`Err` 时 `ParseFailure` 不含 `blocks`/`text`，调用方不会拿到半成品。
///
/// # 全局状态
/// 不持有。所有状态在调用栈上；无 `static mut`、无 `OnceLock` 缓存。
pub fn parse(request: &ParseRequest<'_>) -> ParseOutcome;

/// 与 `parse` 结果完全一致，额外把阶段事件发给调用方观察者。
pub fn parse_observed(request: &ParseRequest<'_>, observer: &dyn ParseObserver) -> ParseOutcome;
```

| 项 | 内容 |
| --- | --- |
| 前置条件 | `request.options` 已通过 `validate()`（`parse` 内部会再校验一次，调用方无需预校验） |
| 后置条件 | `Ok(doc)`：`doc.blocks.len() ≥ 1`、`doc.text` 非空、`doc.confidence ∈ 0..=100`；`Err(f)`：`f.code ∈ FailureCode`，且 `f.stats` 只含计数字段 |
| 异常映射 | 所有失败都映射为 `ParseFailure.code`（8 个解析码 + `invalid_option`），**不透出任何三方类型**（`scraper` 的类型不出现在签名中） |
| 调用示例 | 见下 |

```rust
use sc_parser::{parse, ParseOptions, ParseOutcome, ParseRequest};

let bytes = std::fs::read("fixtures/web/news_portal.html").expect("fixture 由测试保证存在");
let request = ParseRequest {
    html_bytes: &bytes,
    url: Some("https://example.invalid/news/2024/05/12"),
    content_type: Some("text/html; charset=utf-8"),
    options: ParseOptions::default(),
};
match parse(&request) {
    ParseOutcome::Ok(doc) => {
        assert!(doc.confidence >= 30);
        assert_eq!(doc.stats.char_count, doc.text.chars().count());
        assert_eq!(doc.stats.block_count, doc.blocks.len());
    }
    ParseOutcome::Err(failure) => {
        // failure.code 是封闭枚举；failure.detail 已截断到 32 字符
        eprintln!("parse failed: {}", failure.code);
    }
}
```

> 说明：上一段示例中的 URL 属于**调用方**代码（`tests/`），不在 `crates/sc-parser/src`，因此不违反 `SC3-E-09/34` 的源码扫描（扫描范围仅 `src`）。

#### E-2 · 请求与选项

```rust
/// 一次解析请求。`html_bytes` 借用调用方内存，零拷贝。
#[derive(Debug, Clone)]
pub struct ParseRequest<'a> {
    /// 原始 HTML 字节；1..=max_input_bytes。
    pub html_bytes: &'a [u8],
    /// 来源 URL；仅作元数据回填，不发起任何网络访问。
    pub url: Option<&'a str>,
    /// 内容类型声明；只读取 charset 片段用于一致性告警。
    pub content_type: Option<&'a str>,
    /// 解析选项；缺省用 Default。
    pub options: ParseOptions,
}

/// 全部阈值与开关。默认值即 spec §6.5 的值。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseOptions {
    pub max_input_bytes: usize,        // 8_388_608
    pub max_nodes: usize,              // 200_000
    pub max_depth: u16,                // 256
    pub max_output_chars: usize,       // 2_000_000
    pub min_text_chars: usize,         // 120
    pub min_confidence: u8,            // 30
    pub link_density_threshold: u8,    // 50
    pub keep_tables: bool,             // true
    pub keep_image_alt: bool,          // true
    pub keep_footnotes: bool,          // true
    pub store_raw: bool,               // 恒 false；置 true 即 invalid_option
    pub reference_year: Option<u16>,   // None；U-04
}

/// 校验选项范围。越界返回首个越界字段名（≤32 字符），不夹取。
pub fn validate(&self) -> Result<(), &'static str>;
```

| 项 | 内容 |
| --- | --- |
| 副作用 / 幂等 / 部分输出 / 全局状态 | `ParseRequest` 是值类型，无副作用；`validate` 是纯函数；无全局状态 |
| 异常映射 | `validate` 返回 `Err(&'static str)`，由 `parse` 转成 `ParseFailure { code: InvalidOption, detail: 字段名 }` |
| 越界表 | `max_input_bytes ∈ 1..=16_777_216`；`max_nodes ∈ 1..=1_000_000`；`max_depth ∈ 1..=4_096`；`max_output_chars ∈ 1..=10_000_000`；`min_text_chars ∈ 1..=100_000`；`min_confidence ∈ 0..=100`；`link_density_threshold ∈ 0..=100`；`store_raw` 仅允许 `false`；`reference_year ∈ 1970..=9999` |

```rust
let mut options = ParseOptions::default();
options.min_confidence = 101;
assert_eq!(options.validate(), Err("min_confidence"));
```

#### E-3 · 结果

```rust
/// 解析结果。成功与失败互斥，没有"空字段 + ok 标志"的混合形态。
#[derive(Debug, Clone)]
pub enum ParseOutcome {
    /// 成功：正文块序列、纯文本、元数据、置信度、告警与统计齐全。
    Ok(ParseDocument),
    /// 失败：封闭失败码 + 可选 detail + 尽量完整的统计。
    Err(ParseFailure),
}

/// 一次成功解析的完整产物。
#[derive(Debug, Clone)]
pub struct ParseDocument {
    pub blocks: Vec<Block>,          // ≥ 1
    pub text: String,                // ≥ 1 字符；块间 "\n"
    pub metadata: Metadata,
    pub confidence: u8,              // 0..=100
    pub warnings: Vec<Warning>,      // 0..=200
    pub stats: Stats,
}

/// 一次失败解析的诊断信息。不含 blocks/text。
#[derive(Debug, Clone)]
pub struct ParseFailure {
    pub code: FailureCode,
    pub detail: Option<String>,      // ≤ 200 字符，且不含正文/URL 全文
    pub stats: Option<PartialStats>,
}
```

| 项 | 内容 |
| --- | --- |
| 副作用 / 幂等 / 全局状态 | 纯值类型；`Clone` 不改变语义 |
| 前置 / 后置 | 构造只由 `parse` 产生（字段 `pub` 便于调用方读，但**不提供**公开构造器，避免伪造"成功"） |
| 异常映射 | `FailureCode` 见 E-5；`detail` 由 `text::truncate32` 截断（`SC3-E-05`） |

> **实现回写（v1.1，2026-11-21｜DV-3 / TQ-13，已裁决 A）**
> 现状：已落地 `PartialStats` 只有 **3 个字段**——`input_bytes: usize`、`node_count: Option<usize>`、`max_depth_seen: Option<u16>`（`api.rs:243-250`），**没有 `confidence`**；G-12 触发时仅返回 `detail=Some("confidence")`（`pipeline.rs:142-145`），故 `SC3-E-57` 的"阈值下保留 confidence 与 stats"**当前不可达**。
> **裁决结论（用户 2026-11-21 确认）**：采用 **A**——`PartialStats` 定为"**三计数 + 新增可选 `confidence: Option<u8>`**"，G-12 填 `Some(value)`；该变更是**新增可选字段**，符合 §2.2.1 的版本策略（"新增可选字段不提升 `CONTRACT_VERSION`"），既有字段、8 个解析码与 `ParseOutcome` 互斥性均不变，属向后兼容的 api 扩展，需在 `report.md` 登记。**实现待补（本轮不改代码）**。备选 B（把 `SC3-E-57` 降级为"`detail` 记 confidence"）已被否决。**对 113 例口径影响 = 0**。

#### E-4 · 块、元数据与统计

```rust
/// 七类正文块之一。类型封闭：不新增第 8 类。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    ListItem { ordered: bool, text: String },
    Quote { text: String },
    CodeBlock { lang: Option<String>, text: String },
    Footnote { text: String },
    TableRow { cells: Vec<String> },
}

/// 四类元数据。标题成功时必非空；其余可空。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Metadata {
    pub title: String,                 // 1..=500
    pub byline: Option<String>,        // 1..=100
    pub published_at: Option<String>,  // YYYY-MM-DD[THH:MM:SS(Z|±HH:MM)]
    pub language: String,              // BCP-47 子集或 "und"
}

/// 十项可复算统计（SC3-E-61）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stats {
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
}

/// 元数据来源（四键恒存在，值为信号名或 "none"）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetadataSources {
    pub title: String,
    pub byline: String,
    pub published_at: String,
    pub language: String,
}
```

**块不变量（`spec.md` §6.3 的可执行形态）**

| 不变量 | 判定 | 违反时的处理 |
| --- | --- | --- |
| `Heading.level ∈ 1..=6`，其他变体无 `level` | 枚举结构保证 | 编译期 |
| `ListItem.ordered` 仅 `ListItem` 有 | 枚举结构保证 | 编译期 |
| `CodeBlock.lang` 仅 `CodeBlock` 有，≤32 | `metadata`/`blocks` 截断 | 截断 + warning |
| `TableRow.cells ∈ 1..=64`，每格 ≤4096 | 序列化时校验 | 截断 + `table_cells_truncated` |
| 非 `CodeBlock` 的 `text` 去空白后非空 | 序列化时删除空块 | 空块不产生 |
| 块顺序 = 剥离后 DOM 先序 | 遍历器保证 | 单测断言 |

#### E-5 · 告警与失败码

```rust
/// 解析失败码。8 个解析码 + 1 个参数码（见 §2.1.4.1 的偏差登记）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureCode {
    EmptyInput,                  // parse.empty_input
    NotHtml,                     // parse.not_html
    InvalidEncoding,             // parse.invalid_encoding
    TooLarge,                    // parse.too_large
    TooDeep,                     // parse.too_deep
    TitleMissing,                // parse.title_missing
    NoContent,                   // parse.no_content
    ExtractionBelowThreshold,    // parse.extraction_below_threshold
    InvalidOption,               // parse.invalid_option（参数错误，不计入 8 码）
}

impl FailureCode {
    /// 稳定的对外码（`parse.*`），不随 Display 文案变化。
    pub fn as_str(self) -> &'static str;
}

impl std::fmt::Display for FailureCode { /* 手写，零依赖 */ }
impl std::error::Error for ParseFailure { /* 手写 */ }
```

| 告警码 | 触发条件 | 计入 `stats` |
| --- | --- | --- |
| `encoding_declaration_mismatch` | charset 声明非 utf-8 但字节合法 UTF-8 | 否 |
| `unknown_entity` | 未登记命名实体 / 非法数字实体 | `unknown_entity_count` |
| `author_missing` | 全部作者信号缺失 | 否 |
| `byline_truncated` | 作者文本 > 100 字符 | 否 |
| `published_at_invalid` | 时间不可解析或超范围 | 否 |
| `language_invalid` | `lang` 不符合 BCP-47 子集（U-05） | 否 |
| `high_link_density` | 唯一候选超链接密度阈值 | 否 |
| `table_dropped` | `keep_tables=false` | 否 |
| `table_cells_truncated` | 单元格数/长度超限 | 否 |
| `table_row_noise` | 布局表特征命中（D-11） | 否 |
| `footnotes_dropped` | `keep_footnotes=false` | 否 |
| `other` | 告警数 > 200 时的聚合桶 | 否 |

- `Warning { code: WarningCode, detail: Option<String>, count: u32 }`；`detail ≤ 32 字符 + …`（`SC3-E-05`）。
- 告警按**产生顺序**追加，同码相邻合并为一条并累加 `count`（确定性；不允许 `HashMap` 聚合）。
- 总数 > 200 → 保留前 199 条 + 1 条 `other`，`stats.truncated = true`。

#### E-6 · 规则表（只读）

```rust
/// 契约版本。新增可选字段不提升；删除/改义提升主版本。
pub const CONTRACT_VERSION: u16 = 1;

/// 区域词表（25 词，整词匹配）。
pub const REGION_WORDS: &[&str] = &["nav", "menu", /* … */ "pagination"];

/// 语义权重表（0..=10000）。
pub const SEMANTIC_WEIGHTS: &[(&str, u32)] = &[("article", 10_000), /* … */];

/// 评分权重（Σ=10000）与置信度权重（Σ=10000）。
pub const SCORE_WEIGHTS: ScoreWeights = ScoreWeights { /* 五个 u32 */ };
pub const CONFIDENCE_WEIGHTS: ConfidenceWeights = ConfidenceWeights { /* 五个 u32 */ };
```

| 项 | 内容 |
| --- | --- |
| 副作用 / 幂等 / 全局状态 | 常量，无副作用；不可变，无全局可变状态 |
| 稳定性 | **稳定**。`SC3-E-62/70` 要求全部规则集中在本模块；调用方可读取阈值做诊断，但**不得**在外部改写（均为 `const`，无 `pub static mut`） |

#### E-7 · 观察者端口（实验）

```rust
/// 调用方注入的日志端口。本组件不自带日志框架（C-3）。
pub trait ParseObserver {
    /// 接收阶段事件。`event` 只含阶段名与计数，**不含任何用户内容**。
    fn on_event(&self, event: &ParseEvent<'_>);
}

/// 阶段事件。字段均为计数或登记枚举，无正文/URL/标题片段。
pub struct ParseEvent<'a> {
    pub stage: Stage,
    pub nodes: usize,
    pub chars: usize,
    pub note: &'a str,   // 仅登记枚举名，如 "structural"
}
```

| 项 | 内容 |
| --- | --- |
| 副作用 | 副作用**只发生在调用方**实现的 `on_event` 中；本组件不写日志 |
| 幂等性 | 事件序列只依赖输入，可重放 |
| 对结果的影响 | **零**。`parse` ≡ `parse_observed(req, &NullObserver)`，单测断言两者 `sha256` 相同 |
| 稳定性 | **实验**（`Stage` 枚举可能新增） |

## 2.3 数据模型

### 2.3.1 设计目标

1. **与 `spec.md` §6 的术语一一对应**：`ParseRequest`/`ParseOptions`/`ParseOutcome`/`ParseFailure`/`Block`/`Metadata`/`Stats` 七个概念不新增同义词。
2. **成功与失败互斥**：由 `enum` 保证，而不是布尔标志（`SC3-E-63`）。
3. **零拷贝输入、全 owned 输出**：输入借用调用方字节（8 MiB 不复制），输出 owned（可跨线程送回 `sc-ingest`）。
4. **可复算**：`stats` 十项都能由"输入 + 输出"重算，不需要额外上下文（`SC3-E-61`）。
5. **不使用技术字段**：模型中没有 `id`/`created_at`/`version` 之类；`sc-parser` 不生成实体（`SC3-E-64`）。
6. **与存量数据的兼容策略**：`sc-parser` 不读写任何存量数据（无 DB、无文件），因此不存在迁移；唯一的"兼容"是**字段映射**（§2.3.3）。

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
  max_nodes : usize
  max_depth : u16
  max_output_chars : usize
  min_text_chars : usize
  min_confidence : u8
  link_density_threshold : u8
  keep_tables : bool
  keep_image_alt : bool
  keep_footnotes : bool
  store_raw : bool
  reference_year : Option<u16>
  validate() : Result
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

class ParseFailure {
  code : FailureCode
  detail : Option<String>
  stats : Option<PartialStats>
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

class Metadata {
  title : String
  byline : Option<String>
  published_at : Option<String>
  language : String
}

class Warning {
  code : WarningCode
  detail : Option<String>
  count : u32
}

class Stats {
  input_bytes : usize
  node_count : usize
  max_depth_seen : u16
  block_count : usize
  char_count : usize
  stripped_region_count : usize
  stripped_char_count : usize
  unknown_entity_count : usize
  truncated : bool
  metadata_sources : MetadataSources
}

class StripRecord {
  reason : StripReason
  path_summary : String
  char_count : u32
  count : u32
}

ParseRequest "1" *-- "1" ParseOptions
ParseOutcome "1" *-- "0..1" ParseDocument
ParseOutcome "1" *-- "0..1" ParseFailure
ParseDocument "1" *-- "1..*" Block
ParseDocument "1" *-- "0..*" Warning
ParseDocument "1" *-- "1" Metadata
ParseDocument "1" *-- "1" Stats
Stats "1" *-- "0..*" StripRecord
ParseFailure "1" *-- "0..1" PartialStats
@enduml
```

**生命周期与所有权**

| 对象 | 创建时机 | 销毁 | 所有权 |
| --- | --- | --- | --- |
| `ParseRequest<'a>` | 调用方 | 调用返回 | 借用（`'a` = 调用方字节/字符串生命周期） |
| `ParseOptions` | 调用方（`Default`） | 随请求 | 值（`Clone` 廉价，12 个标量） |
| `ParseDocument` | `pipeline::parse` 末段 | 调用方 | 独占（`Vec`/`String` 全 owned） |
| `Block` | `blocks` 阶段 | 随文档 | 独占；`TableRow.cells` 为 `Vec<String>` |
| `Stats` / `StripRecord` | `stats` 阶段逐步累加 | 随文档 | 独占；剥离记录上限 2000 |
| `ParseFailure` | 任一闸门或阶段 | 调用方 | 独占；`stats` 为 `PartialStats`（三计数 + 可选 `confidence`） |

**关键结构决策**

| 决策 | 内容 | 理由 |
| --- | --- | --- |
| `D-13` | `Block` 用 `enum` 而非"统一结构 + kind 字段 + 可选字段" | 可选字段组合会让"`level` 出现在 `Paragraph` 上"成为合法状态；`enum` 在类型层排除（`SC3-E-44` 的"封闭"） |
| `D-14` | `TableRow.cells: Vec<String>` 而不是把 `" \| "` 拼好的 `String` | `SC3-A11-11` 要断言"每块 3 个单元格分隔符"，拼好的字符串无法区分"单元格内含竖线"与"分隔符" |
| `D-15` | `Stats.metadata_sources` 用 4 个 `String` 而非 `enum Signal` | 信号名要**原样回填**供人工核对（`SC3-E-29`）；`enum` 会迫使穷举，新增信号即破坏兼容 |
| `D-16` | `ParseFailure.stats: Option<PartialStats>` 而非完整 `Stats` | 失败时没有 `block_count`/`char_count`（无块），给完整 `Stats` 只能填 0，会被误读为"真的是 0 块"；TQ-13 = A 在该结构上新增可选 `confidence`，仍不返回完整 `Stats` |

> **实现回写（v1.1，2026-11-21｜DV-3 / TQ-13，已裁决 A）**
> 现状：生命周期表旧文"`stats` 为 `PartialStats`（**只含三计数**）"与实测一致（`api.rs:243-250`），但与 `SC3-E-57`"保留 confidence 与 stats"冲突：失败结果里**没有承载 confidence 的字段**，G-12 只能把 confidence 放进 `detail` 字符串（`pipeline.rs:144`）。
> **裁决结论（用户 2026-11-21 确认）**：采用 **A**——生命周期表改为"**三计数 + 可选 `confidence`**"，`D-16` 的理由不变（仍不返回完整 `Stats`），且**不提升 `CONTRACT_VERSION`**；实现待补（本轮不改代码）。备选 B（维持三字段并降级 `SC3-E-57`）已被否决。**对 113 例口径影响 = 0**（不增删用例）。

**剥离记录的状态流转**

```plantuml
@startuml
[*] --> Collecting : 阶段 1 开始
Collecting --> Collecting : 追加记录（< 2000）
Collecting --> Aggregating : 记录数 == 2000
Aggregating --> Aggregating : 同 reason 末条 count += 1
Aggregating --> Aggregating : truncated = true
Collecting --> Finalized : 阶段 8 结束
Aggregating --> Finalized : 阶段 8 结束
Finalized --> [*]
@enduml
```

### 2.3.3 与 `sc-core::Source` 的字段映射（`SC3-E-67`，如实标注缺口）

| `Metadata` / 输出字段 | `sc-core::Source` 实际字段（F-14） | 状态 |
| --- | --- | --- |
| `title` | `title: Option<String>` | **可映射**（本组件给 `String`，调用方包 `Some`） |
| `byline` | `author: Option<String>` | **可映射**（字段名不同，语义一致） |
| `published_at` | **不存在** | **缺口**（`U-01`） |
| `language` | **不存在** | **缺口**（`U-01`） |
| `text` | **不存在**（无 `content_text`） | **缺口**（`U-01`） |
| —（不产出） | `id: SourceId` | 调用方生成（ULID，`sc-core` 校验） |
| —（不产出） | `url: Option<String>` | 调用方回填 |
| —（不产出） | `content_hash: String` | 调用方对原始字节计算 |
| —（不产出） | `platform: SourcePlatform` | 调用方按入口填写 |
| —（不产出） | `captured_at_ms: u64` | 调用方填写 |

**结论**：`mapping_ok = 2/5`。`SC3-A16` 的 `mapping_ok=true` **当前不可达**。本文档**不修改** `sc-core`（不在本轮范围），只提供映射说明并登记 `U-01`。若后续 T-07 扩展 `Source`（新增 `published_at`/`language`/`content_text`），本表 5/5 自动成立，`sc-parser` 代码**无需改动**（它只产出 `Metadata` + `text`，不做组装）。
## 2.4 `scraper` 集成边界

### 2.4.1 唯一 `use` 点（可检验形态）

| 项 | 规则 | 检验命令（实现阶段） | 期望 |
| --- | --- | --- | --- |
| `use scraper` 出现次数 | **仅** `src/internal/dom.rs` | `grep -rn 'use scraper' crates/sc-parser/src` | 恰 **1** 行，且路径为 `internal/dom.rs` |
| `scraper::` 路径引用 | 仅 `dom.rs` | `grep -rn 'scraper::' crates/sc-parser/src` | 全部命中行都在 `dom.rs` |
| 公共签名泄漏 | `api.rs`/`rules.rs` 不得出现 `scraper` 类型 | `grep -n 'scraper' crates/sc-parser/src/api.rs crates/sc-parser/src/rules.rs` | 0 |
| 类型别名出口 | `dom.rs` 只用 `pub(crate) struct Elem<'d>` / `NodeHandle(u32)` 对外 | `grep -n 'pub type' crates/sc-parser/src/internal/dom.rs` | 0（禁止 `type X = scraper::…`） |

**为什么不用 `pub(crate) type Elem<'a> = scraper::ElementRef<'a>`**：类型别名会把 `scraper` 的类型名带进其他模块的签名与错误信息，一旦升级 `scraper` 大版本，编译错误会扩散到 `candidate`/`strip`/`blocks`/`metadata` 四个模块。自有 `Elem` 包装把"依赖变更的爆炸半径"限制在 `dom.rs` 一个文件内。

### 2.4.2 选择器常量集中登记（`rules.rs`）

| 常量 | 条目数 | 示例 | 用途 |
| --- | --- | --- | --- |
| `SELECTORS_TITLE` | 4 | `meta[property="og:title"]`、`title`、`h1`、`article h1` | 标题投票 |
| `SELECTORS_AUTHOR` | 6 | `meta[name="author"]`、`meta[property="article:author"]`、`[rel="author"]`、`[itemprop="author"]`、`[class~="author"]`、`[class~="byline"]` | 作者 |
| `SELECTORS_TIME` | 4 | `meta[property="article:published_time"]`、`meta[name="pubdate"]`、`time[datetime]`、`[itemprop="datePublished"]` | 时间 |
| `SELECTORS_ROOT` | 3 | `article`、`main`、`[itemprop="articleBody"]` | 语义根优先 |
| `SELECTORS_REGION_ATTR` | 4 | `[class]`、`[id]`、`[role]`、`[aria-label]` | 词表剥离的取值面 |
| `SELECTORS_AD` | 3 | `ins.adsbygoogle`、`[data-ad]`、`[data-ad-slot]` | 广告 |
| `SELECTORS_COMMENT` | 2 | `[role="comment"]`、`[itemprop="comment"]` | 评论 |
| `SELECTORS_FOOTNOTE` | 2 | `[role="doc-endnotes"]`、`[role="doc-noteref"]` | 脚注 |
| `SELECTORS_ALT` | 1 | `img[alt]` | 图片替代文本 |

- 全部为 `&'static str` 字面量，**不含域名、不含 `http`、不含站点名**。
- `dom.rs` 在 `Dom::new` 时把登记表编译为 `Vec<Selector>`，编译失败的条目**跳过**（`if let Ok(sel) = Selector::parse(..)`），**不得 `unwrap`/`expect`**（`SC3-E-10`）。生产路径不可能走到失败分支，因为 `tests/selector_smoke.rs` 会对每条登记断言 `Selector::parse(..).is_ok()`。
- `class` 的整词匹配**不依赖 CSS**：`[class~="author"]` 的 `~=` 本身是"空白分隔整词"，但我们的分词还要处理 `-`/`_`/`.`，因此 `wordlist` 走**手写分词**（§2.1.4.5），CSS 选择器只用于"取属性值"。

### 2.4.3 版本与特性开关（全部未实测）

| 项 | 本文档写法 | 原因 |
| --- | --- | --- |
| 版本 | `scraper = "=X.Y.Z"`，X.Y.Z **未实测** | F-10 无外网，`cargo add --dry-run` exit 101 |
| `default-features` | **不改**（默认开启） | 关掉默认特性可能移除 `html5ever` 的容错行为；需实测后才能决定 |
| `features` | 不显式开启 | 未读 `Cargo.toml` 元数据，不得猜 |
| MSRV | **未实测** | 若 > 1.85（workspace `rust-version`），需降版本或升 MSRV（属 T-06） |
| 传递依赖数 K | **未实测** | `external` 从 2 → `2+K`，K 不得估算（`SC3-E-69`） |

### 2.4.4 禁止域名硬编码（`SC3-E-34/70`）

| 检索项 | 命令 | 期望 |
| --- | --- | --- |
| 协议字面量 | `grep -rnE 'https?://' crates/sc-parser/src` | `hits=0` |
| 顶级域字面量 | `grep -rnE '\.(com\|cn\|org\|net\|io\|dev)\b' crates/sc-parser/src` | `hits=0` |
| fixture 站点标识 | 对 `fixtures/web/*.html` 的 10 个文件名主干逐个 `grep -rn` | `hits=0` |
| 来源不变性 | 同一页面把 URL 改为 `example.invalid` 后输出 `sha256` | `source_variance=0` |

- `rules.rs` 的**全部字符串**必须能通过上述四条检索；因此选择器里不写 `[href^="https://"]` 之类。
- 相对链接的"文本化"（`SC3-E-12`）只做"`a` 的可见文本原样保留"，**不拼接 URL**、不解析 `href`。这是最省事且完全无域名面的做法。

### 2.4.5 错误隔离

| `scraper` 可能的失败 | 本组件的处理 | 是否透出 |
| --- | --- | --- |
| `Selector::parse` 返回 `Err` | 跳过该选择器（生产不 panic）；`selector_smoke` 测试保证不发生 | 否 |
| `Html::parse_document` 内部对畸形输入的处理 | html5ever 容错，返回树；不返回 `Result` | 否 |
| 未来版本引入 `Result` 型 API | `dom.rs` 内 `map_err` 为登记失败码（优先 `not_html`） | 只透出 `parse.*` |
| `scraper` 内部 panic（理论上不应发生） | **不捕获**（`catch_unwind` 会破坏 `SC3-E-10` 的"失败即 `ParseOutcome::Err`"语义，且 `catch_unwind` 需 `UnwindSafe`） | 记 `U-08` 之外的已知风险（§2.11.5） |

> 关于"不捕获 panic"：`SC3-E-10` 要求"全部错误路径表达为 `ParseOutcome::Err`"，但**三方库内部 panic 不属于本组件的错误路径**。用 `catch_unwind` 包裹会把"真正的实现 bug"吞成解析失败，反而掩盖问题。本文档选择**不包裹**，并在 `SC3-A14` 的变异语料中统计 `panic_count`（若 > 0 即判失败，而不是"捕获后算通过"）。

## 2.5 输入约束与恶意输入防护

### 2.5.1 上限矩阵（与 `spec.md` §6.5 一一对应）

| 字段 | 默认 | 允许范围 | 越界 | 生效闸门 |
| --- | --- | --- | --- | --- |
| `max_input_bytes` | 8,388,608 | 1..=16,777,216 | `invalid_option` | G-2（解码前） |
| `max_nodes` | 200,000 | 1..=1,000,000 | `invalid_option` | G-6/G-7 |
| `max_depth` | 256 | 1..=4,096 | `invalid_option` | G-6/G-8 |
| `max_output_chars` | 2,000,000 | 1..=10,000,000 | `invalid_option` | G-11 |
| `min_text_chars` | 120 | 1..=100,000 | `invalid_option` | G-10 / 评分 |
| `min_confidence` | 30 | 0..=100 | `invalid_option` | G-12 |
| `link_density_threshold` | 50 | 0..=100 | `invalid_option` | 阶段 3 |
| `keep_tables` / `keep_image_alt` / `keep_footnotes` | `true` | 布尔 | 类型错误即拒绝 | 序列化 |
| `store_raw` | `false` | 仅 `false` | 置真 → `invalid_option` | G-0 |
| `reference_year` | `None` | 1970..=9999 | `invalid_option` | 元数据（U-04） |

### 2.5.2 恶意输入防护

| 攻击面 | 输入形态 | 防护 | 验证 |
| --- | --- | --- | --- |
| 深嵌套 | 10,000 层 `div` | L2 预检深度上界（`max_depth × 4`）+ L3 精确统计 + 显式栈遍历（不递归） | `SC3-A11-4`、`SC3-A14` |
| 重复标签 | 100 万个 `<br>` | L2 的 `<` 计数 > `max_nodes` → `too_large`（**每标签至少 1 元素节点，无误差**） | `SC3-A14` |
| 属性膨胀 | 单个 `class` 值 1 MiB | `wordlist`/`signature` 取值前**截断到 256 字符**（不改变正文文本） | `SC3-A14` |
| 未闭合标签 | `<p>a<p>b<div>c` | html5ever 隐式闭合；块边界由"新块级开始即结束前块"保证 | `SC3-A11-7` |
| NUL 字节 | `\0` 大量插入 | HTML5 规范将其替换为 U+FFFD；G-4 的 1% 阈值决定成功或 `invalid_encoding` | `SC3-A14` |
| 巨量实体 | 10 万个 `&#x4E2D;` | 单遍解码；`plain` 计数用 `usize`（64 位，无溢出） | `SC3-A14` |
| 二进制冒充 HTML | 8 MiB 随机字节 | G-3 `invalid_encoding`（绝大多数随机字节非法 UTF-8） | `SC3-A11-6` |
| 编码炸弹 | 8 MiB 输入 → 200 万字符输出 | G-11 `too_large(output_chars)`，**不静默截断** | `SC3-E-53` |
| 实体爆炸（Billion Laughs 变种） | 自定义实体引用 | **不支持 DTD/自定义实体**（html5ever 不解析 DTD）；XML 实体（XXE）无入口 | `SC3-E-09` |
| 表格爆炸 | 10 万行 × 100 列 | `tr` 逐行输出；`output_chars` 上限拦截；`cells` 截到 64 | `SC3-E-51/53` |

### 2.5.3 1000 个确定性变异语料（`SC3-A14`）

| 项 | 规格 |
| --- | --- |
| 数量 | 1,000 |
| 种子 | 固定线性同余 `x_{n+1} = (a·x_n + c) mod 2^64`，`a=6364136223846793005`、`c=1442695040888963407`、`x_0=0x5C_3E_9A_11`；**不读系统熵** |
| 变异算子 | 截断、插入随机字节、复制片段、翻转大小写、插入 `<`/`>`/`"`、替换为 NUL、重复标签 1,000 次、嵌套 10,000 层、清空属性值 |
| 断言 | `panic_count=0`、`abort_count=0`、`oom=false`、`too_deep` 命中 > 0 |
| 记录 | 每个用例的 `code` 分布直方图（8 码 + `Ok`），写入测试输出 |

## 2.6 输出契约与失败语义

### 2.6.1 块序列与 `text` 渲染

| 规则 | 内容 |
| --- | --- |
| 块顺序 | 剥离后的 DOM **先序**；同一位置不出现重复块（`spec.md` §6.3-7） |
| 块间分隔 | 单个 `\n` |
| 块内软换行 | `<br>` → `\n`，原样保留 |
| `CodeBlock` | 内部保留 `\n` 与空行；不额外加围栏 |
| `TableRow` | `cells.join(" | ")`（竖线两侧各一空格） |
| `Heading` | 纯文本，**不加** `#` |
| `Footnote` | 纯文本，**不加** `[n]:` 前缀（编号已在引用处保留） |
| 空块 | 删除；不产生 `text=""` 的块 |

### 2.6.2 块序列指纹（`SC3-A12` 的快照口径）

```text
per_block = kind \x1f text \x1f level \x1f ordered \x1f lang \x1f cells.join(\x1e)
sequence  = join(per_block, "\x1d")
digest    = SHA-256(sequence as UTF-8)
```

- 缺失字段写空串；`ordered` 写 `0`/`1`；`level` 写十进制。
- `SHA-256` 在 `tests/support/sha256.rs` 自实现（FIPS 180-4），附 NIST 向量：`"" → e3b0c442…`、`"abc" → ba7816bf…`。
- **不使用** `fnv1a64` 冒充 `sha256`（T-08 的 `U-06` 是另一回事：那里的验收项只要求"指纹单一"，本规格字面要求 `sha256`，故必须真实现）。

### 2.6.3 失败语义总表

| 码 | 触发 | `blocks`/`text` | `stats` | `detail` |
| --- | --- | --- | --- | --- |
| `parse.empty_input` | 0 字节 / 仅 ASCII 空白 / BOM-only | 空 | `input_bytes` | 无 |
| `parse.not_html` | 前 4,096 B 无 HTML 特征 | 空 | `input_bytes` | 无 |
| `parse.invalid_encoding` | 非法 UTF-8 / FFFD > 1% | 空 | `input_bytes`（+`node_count=0`） | 首错偏移或 `fffd_ratio` |
| `parse.too_large` | 输入 > 上限 / 节点 > 上限 / 输出 > 上限 | 空 | 相应计数 | `input_bytes`/`node_count`/`output_chars` |
| `parse.too_deep` | 深度 > `max_depth` | 空 | `max_depth_seen` | `max_depth_seen` |
| `parse.title_missing` | 四候选全空 | 空 | `input_bytes`/`node_count`/`max_depth_seen` | 无 |
| `parse.no_content` | 登录墙 / 剥离后正文空 | 空 | 完整三计数 | 命中短语（≤32）或 `empty_root` |
| `parse.extraction_below_threshold` | `confidence < min_confidence` | 空 | 完整（含 `block_count`/`char_count`） | `confidence` |
| `parse.invalid_option` | 选项越界 | 空 | 无 | 字段名（≤32） |

### 2.6.4 `stats` 十项的可复算公式（`SC3-E-61`）

| 字段 | 复算方式 | 10 页 fixture 的断言 |
| --- | --- | --- |
| `input_bytes` | `html_bytes.len()`（BOM 去除前） | 等于文件字节数（10/10） |
| `node_count` | 构建后遍历计数（**元素节点数**，TQ-14 = A） | 与独立遍历器一致 |
| `max_depth_seen` | 遍历中的最大深度（**`html`=0**，TQ-14 = A） | ≤ `max_depth` |
| `block_count` | `blocks.len()` | 相等（10/10） |
| `char_count` | `text.chars().count()` | 相等（10/10） |
| `stripped_region_count` | `records.len()`（聚合后条目数） | ≤ 2000 |
| `stripped_char_count` | `Σ(char_count × count)` | 与逐条重算一致 |
| `unknown_entity_count` | 预扫描计数 | 与 `unknown_entity` 告警的 `count` 之和一致 |
| `truncated` | `records.len() == 2000 或 warnings.len() == 200` | 布尔 |
| `metadata_sources` | 四个信号名或 `none` | 四键齐全（10/10） |

### 2.6.5 确定性契约（`SC3-E-03`）

| 面 | 手段 |
| --- | --- |
| 候选排序 | `Vec` + 键 `(-score, 先序号)`，不用 `HashMap` |
| 同构分组 | `BTreeMap<u64, Vec<usize>>`，输出按索引升序 |
| 告警聚合 | `Vec` 相邻合并，不用 `HashMap` |
| 权重运算 | 全整数（`u32`/`u64`），无浮点 |
| 时钟/随机/线程 | 零引用（`SystemTime`/`Instant`/`rand`/`HashMap` 迭代序均不参与输出） |
| 哈希 | FNV-1a 自实现（不依赖 `DefaultHasher` 的版本内实现） |
| 指纹 | SHA-256 自实现 + 固定字节串规范（§2.6.2） |
## 2.7 fixture 与 RT-01

### 2.7.1 目录结构

```text
fixtures/
└── web/
    ├── news_portal.html          # 1 新闻门户
    ├── tech_blog.html            # 2 技术博客
    ├── wechat_long.html          # 3 公众号长文
    ├── forum_qna.html            # 4 论坛问答
    ├── docs_site.html            # 5 文档站
    ├── wiki_entry.html           # 6 百科条目
    ├── product_page.html         # 7 产品营销页
    ├── gov_notice.html           # 8 机构公告页
    ├── indie_blog.html           # 9 个人独立博客
    ├── media_column.html         # 10 媒体专栏
    ├── expected/
    │   ├── news_portal.json      # 10 份金标（与页面同名）
    │   ├── …                     # …
    │   └── REVIEW.md             # 人工签署（10 行）
    └── edge/
        ├── empty.bin             # 0 字节
        ├── whitespace.txt        # "   \t\n"
        ├── bom_only.bin          # EF BB BF
        ├── gbk_page.bin          # GBK 字节页（不写乱码字面量）
        ├── invalid_utf8.bin      # 手工非法序列
        ├── deep_10000.html       # 10,000 层 div
        ├── unclosed.html         # <p>a<p>b<div>c
        ├── entities.html         # 6 组实体
        ├── pre_block.html        # pre 含制表/空行
        ├── footnotes.html        # 2 引用 + 2 定义
        ├── table_3x3.html        # 3×3 表格
        └── login_wall.html       # 200 字 teaser + "登录后阅读全文"
```

> **O-1 = B（已裁决，用户 2026-11-21 确认）**：fixture 落**仓库根 `fixtures/`**，与本节目录树一致；测试读取以仓库根为基准（`CARGO_MANIFEST_DIR` 的上两级 + `fixtures`）。已写的 6 个 HTML 当前仍在 `crates/sc-parser/fixtures/web/`，交付时移到 `fixtures/web/`（本条不执行移动）。**对 113 例口径影响 = 0**。

- 每页 ≤ **200 KB**、UTF-8、**NFC**（U-06：建库规范强制，运行时不归一化）。
- **合成 fixture，非真实站点抓取**：正文为自写文本，结构等价真实站点；报告必须写"合成 fixture"，**不得**声称"实测 10 个真实站点"（`C-7`/`G-7`）。
- fixture 内容**不得**含 `api_key`/`apiKey`/`createWorkBuddyCloud`/`/.cloud/llm/`（`check_cloud_keyword`）、不得含 `/Users/`/`/home/`（`check_abs_path`）、不得含独立 `.js` 文件（`check_forbidden_artifacts`）。

### 2.7.2 10 类页面与噪声（与 `spec.md` §5.7.2 一一对应）

| # | 文件 | 站点类型 | 必须含噪声 | 作者/时间信号 | `must_include` | `must_exclude` |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `news_portal.html` | 新闻门户 | 顶部导航、右栏热榜、文末推荐、评论区、横幅广告 | `meta[name=author]` + `time[datetime]` | 20 | 5 |
| 2 | `tech_blog.html` | 技术博客 | 侧栏目录、分享栏、作者简介、脚注、代码块 | `[class=byline]` + `meta[property=article:published_time]` | 20 | 5 |
| 3 | `wechat_long.html` | 公众号长文 | 内联样式、图片、相关阅读、二维码块 | 可见"作者：" + 文首日期 | 20 | 5 |
| 4 | `forum_qna.html` | 论坛问答 | 楼层、嵌套引用、投票条、登录提示、广告 | `[itemprop=author]` + `time[datetime]` | 20 | 5 |
| 5 | `docs_site.html` | 文档站 | 左侧目录树、上一页/下一页、锚点、代码块 | `meta[name=author]` + `meta[name=date]` | 20 | 5 |
| 6 | `wiki_entry.html` | 百科条目 | 信息框、编辑链接、参考文献、脚注、目录 | `#author` + `time[datetime]` | 20 | 5 |
| 7 | `product_page.html` | 产品营销页 | cookie 横幅、注册墙、卡片推荐、页脚 | `[rel=author]` + `meta[name=pubdate]` | 20 | 5 |
| 8 | `gov_notice.html` | 机构公告页 | 顶部导航、附件列表、页脚、无障碍链接 | `meta[name=author]` + 文首日期 | 20 | 5 |
| 9 | `indie_blog.html` | 个人独立博客 | 极简 HTML、无 `meta`、可见作者行、标签云 | 可见 `By 作者名` + `time[datetime]` | 20 | 5 |
| 10 | `media_column.html` | 媒体专栏 | 作者卡片、分享栏、相关阅读、评论区、订阅条 | `[itemprop=author]` + `meta[property=article:published_time]` | 20 | 5 |
| 合计 | — | — | — | — | **200** | **50** |

**`must_exclude` 的 5 条来源固定为五类**：导航、页脚/侧栏、评论、广告/推荐、分享/订阅。每类至少 1 条，保证 `SC3-A8` 的"五类区域各 ≥1 条残留 0"可逐类取证。

### 2.7.3 金标标注格式（`expected/<name>.json`）

```json
{
  "page": "news_portal.html",
  "title": "量子计算原型机完成第三次纠错验证",
  "byline": "林知远",
  "published_at": "2024-05-12T09:30:00+08:00",
  "language": "zh-cn",
  "must_include": [
    "研究团队在超导量子比特阵列上完成了第三次逻辑纠错验证",
    "…（共 20 条，每条归一化后 ≥12 字符且页内唯一）"
  ],
  "must_exclude": [
    "首页 科技 财经 体育 娱乐 全部频道",
    "…（共 5 条，分别来自导航/页脚侧栏/评论/广告推荐/分享订阅）"
  ],
  "expected_block_sha256": "3f1c…（64 位十六进制）",
  "stripped_reasons_min": ["structural", "comment", "ad", "repeated"],
  "review": { "reviewer": "…", "date": "2026-11-20", "verdict": "ok", "notes": "…" }
}
```

| 字段 | 约束 | 谁填写 |
| --- | --- | --- |
| `title`/`byline`/`published_at`/`language` | 与页面人工核对后的期望值；`byline` 可空（但 RT-01 的 10 页必须非空，Q-4） | 人工 |
| `must_include[20]` | 归一化（空白折叠 + 小写）后 ≥12 字符、页内唯一 | 人工（**不得**由被测实现生成） |
| `must_exclude[5]` | 归一化后 ≥8 字符、页内唯一；覆盖五类区域 | 人工 |
| `expected_block_sha256` | 实现稳定后由 `tests/rt01.rs` 首次运行产出，**人工核对块序列后**写入 | 人工 + 实现 |
| `stripped_reasons_min` | 该页必须出现的 `reason` 集合（至少 2 类，`SC3-A8`） | 人工 |
| `review` | 与 `REVIEW.md` 同行内容；`verdict=fix` 时 RT-01 不通过 | 人工 |

**为什么 `expected_block_sha256` 允许"实现产出、人工核对"**：块序列指纹无法脱离实现凭空手算；但只要**人工先核对块序列本身正确**，指纹就只是"防回归的压缩表示"。这与"`must_include`/`must_exclude` 不得由实现生成"（防自证）是两件事，`SC3-A8` 口径说明 2 只约束后者。该流程登记为 `D-17`。

### 2.7.4 召回率与残留率计算（`spec.md` §5.7.4）

| 指标 | 公式 | 门槛 | 逐页约束 |
| --- | --- | --- | --- |
| `recall` | `Σ hits / 200` | `≥ 0.95`（≥190） | 每页 `hits_i ≥ 17/20` |
| `residue_ratio` | `residue_chars / text_chars` | `≤ 0.05` | 每页独立计算后取最大 |
| `excluded_hits` | 出现的 `must_exclude` 片段条数 | `≤ 10/50` | — |
| `script_leak` | 10 页 `text` 中 `script`/`javascript:`/`function(` 等命中数 | `0` | — |
| `title_match` | 归一后与金标相等 | `10/10` | — |
| `byline_match` | 同上 | `10/10` | — |
| `published_at_match` | 同上 | `≥ 8/10` | — |
| `language_match` | 同上 | `10/10` | — |

**归一化函数**（`tests/support/fixture.rs`）：

1. `\n` → 空格；连续空白 → 单空格；`trim`。
2. 小写（`to_lowercase`）。
3. **不做 NFC**（`U-06`）：报告写 `nfc=not_applied`，并附"fixture 建库规范要求 NFC"的说明。
4. 片段与 `text` 用同一函数处理后再比较。

**`residue_chars` 的精确定义**：对每条 `must_exclude` 片段，在归一化 `text` 中统计**全部不重叠出现**的字符长度之和。例：片段长 10 字符、出现 2 次 → 计 20。

### 2.7.5 `REVIEW.md`（人工签署）

```text
page | reviewer | date | verdict(ok|fix) | notes
news_portal.html | 张三 | 2026-11-20 | ok | 标题取自 og:title；作者取自 meta[name=author]；剥离 6 区
tech_blog.html | 张三 | 2026-11-20 | ok | …
…
```

- 10 行，`verdict=fix` 计数必须为 **0** 才可通过（`spec.md` §5.7.4）。
- 人工抽检**至少覆盖**：10 页的"剥离区域清单"与"标题/作者来源"两项。
- `REVIEW.md` 属 L4（`.md`），`check_file_whitelist` 允许。

### 2.7.6 不引入 `insta` 的替代（`C-4`/Q-12）

| 需求 | `insta` 做法 | 本设计替代 |
| --- | --- | --- |
| 快照存储 | `.snap` 文件 + inline snapshot | `expected_block_sha256`（JSON 字段）+ `tests/rt01.rs` 断言 |
| 快照更新 | `cargo insta accept` | **人工**核对块序列后改 JSON 的 `expected_block_sha256` |
| CI 校验 | `cargo insta test --check`（F-13 第 14 步注释） | 第 8 步 `just test` → `cargo nextest run --workspace` 已覆盖 `tests/rt01.rs` |
| 差异展示 | `insta` 的 diff 渲染 | 断言失败时打印 `expected` 与 `actual` 的**块数、前 5 块 kind+前 32 字符**（避免正文全文进日志，`SC3-E-05`） |

**CI 第 14 步的处置（`U-11`）**：保持 `[skipped][T-09] 快照校验` **原样不动**（`check_ci_contract` 的 `CI_SKIPPED_MARKERS` 要求该 marker 存在，删了会红），只把注释从 `cargo insta test --check` 改为"由 fixtures 金标 + 块序列 sha256 覆盖（不引 insta）"。**不改** `check_ci_contract.py`。

## 2.8 外部依赖治理

### 2.8.1 机制现状（T-08 已落地，T-09 只追加数据）

| 项 | 现状（F-4） | T-09 需要 |
| --- | --- | --- |
| `EXTERNAL_DEPENDENCY_WHITELIST` | 2 条：`redb`（direct）、`libc`（transitive） | 追加 `scraper`（direct）+ **K 条**（transitive），`owner_task="T-09"` |
| `check_external_deps` | 双向差集：`unlisted==0 && stale==0` | **不改** |
| 证据行 | `packages=11 external=2 whitelisted=2 unlisted=0 stale=0` | `packages=11+K external=2+K whitelisted=2+K unlisted=0 stale=0` |
| `deny.toml` allow | 8 项 SPDX（`MIT`/`Apache-2.0`/…/`Zlib`） | **逐条核对** scraper 与 K 个传递依赖；不在列表内则需裁决（`C-12`） |

### 2.8.2 落地顺序（消除"红窗口"，用户要求的五步）

| 步 | 动作 | 完成后的门禁状态 | 顺序颠倒的后果 |
| --- | --- | --- | --- |
| **1 实测** | 联网后执行：`cargo add scraper --dry-run -p sc-parser`（得版本）、`cargo fetch`、`cargo metadata --format-version 1`（得 K 与 license 字段）、`cargo tree -p sc-parser`（得包名清单）、`cargo deny check licenses`（得 SPDX 判定） | `Cargo.toml`/`Cargo.lock` **尚未改**，门禁仍绿 | 无（只读探测）；**当前阻塞于此步**（F-10） |
| **2 空白名单** | 只改 `contracts.py`：确认 `EXTERNAL_DEPENDENCY_WHITELIST` 仍为 2 条（即"不新增"） | `external=2 unlisted=0 stale=0` 仍绿 | 若先加依赖再补白名单 → `unlisted>0` 立刻红 |
| **3 改判定** | **T-09 无需修改**（T-08 已完成双向差集）。仅在 T-08 未落地的分支上才需要把 `check_external_deps` 换成双向差集 | 门禁仍绿 | 若跳过而判定仍是"external==0"，则第 5 步必红且无补救 |
| **4 mutation** | 负向验证：M-19（`Cargo.toml` 加 `scraper` 但白名单缺条 → `unlisted=1` 红）、M-20（白名单留 `scraper` 但不加依赖 → `stale=1` 红）；T-08 已有 M-17/M-18 同型用例 | `verify-self` 全绿（新增用例通过） | 后补测试等于让新判定裸奔 |
| **5 加依赖** | `Cargo.toml` 写 `scraper = "=X.Y.Z"`（版本来自步 1）；回填白名单 1 + K 条 | `external=2+K unlisted=0 stale=0` | — |

**同一提交原则**：步 2–5 必须在**同一个提交**内完成，任何中间提交都要保证"提交时刻门禁是绿的"。若无法拆分，备选是单提交 + PR 描述贴 `unlisted=0 stale=0` 证据（沿用 T-08 的 R-9）。

### 2.8.3 `external` 从 2 变为 `2+K` 的影响面

| 项 | 变化 | 说明 |
| --- | --- | --- |
| `Cargo.lock` 包数 | `11 → 11+K` | K 含 `scraper` 自身 |
| `external` | `2 → 2+K` | `redb`+`libc`+`scraper`+K−1 个传递依赖 |
| `whitelisted` | `2 → 2+K` | 必须与 `external` **逐条相等** |
| `check_edge_set` | **不变**（`allowed=21 actual=21`） | `scraper` 非 `sc-*`，不进边集 |
| `check_dev_edges` | **必须保持 0** | `scraper` 写 `[dependencies]`，不写 `[dev-dependencies]` |
| `deny.toml` | 可能需扩 allow（**未实测**） | 若需扩，属 T-06 范围，须单独裁决 |
| CI 第 7 步 `cargo-deny@0.21.0` | **本轮仍未取得结果**（`G-5`） | 不得假设已绿 |

### 2.8.4 与前序证据的可比性（必须并列，不得直接比较）

| 任务 | 证据时点 | `packages` | `external` | 白名单条数 | 备注 |
| --- | --- | --- | --- | --- | --- |
| T-06 | 2026-11-16 基线 | 9 | **0** | 无此机制 | `A5` 写 `external=0` |
| T-07 | 2026-11-19 实测 | 9 | **0** | 无此机制 | `SC-A12` 待 CI |
| T-08（设计期） | 落盘前 | 9 | **0** | 机制提案 | 设计文档写作 `1+K` 为**预期**，非实测 |
| T-08（当前工作区） | 本轮实测 F-3/F-4 | **11** | **2** | 2 | `redb` 已落地 |
| T-09（本轮） | 未改变 | 11 | 2 | 2 | 本文档**不改** `Cargo.toml`/`Cargo.lock` |
| T-09（实现后） | 待联网实测 | `11+K` | `2+K` | `2+K` | **K 未实测，不得估算** |

**结论**：四行并列时，任何"external 增加了就是缺陷"的解读都是错的；判断标准是 `unlisted=0 && stale=0`。

## 2.9 测试设计

### 2.9.1 三层组织

| 层 | 位置 | 数量 | 依赖 |
| --- | --- | --- | --- |
| 内联单测 | 各 `src` 模块 `#[cfg(test)]` | 约 70 个 | 仅 `std` + 本 crate |
| 集成测试 | `tests/{boundary,determinism,rt01,perf}.rs` + `tests/support/*` | 约 20 个 | 仅 `std` + 本 crate + 只读 fixture |
| fixture 驱动 | `tests/rt01.rs` | 10 页 × 8 指标 | 只读 `fixtures/web/` |

### 2.9.2 用例清单（设计登记数 = 113，实现期增删须同步本表）

| 位置 | 用例组 | 数量 | 覆盖条款 |
| --- | --- | --- | --- |
| `api.rs` | `test_contract_version_is_one` / `test_options_default_matches_spec` / `test_failure_codes_unique` / `test_outcome_is_exclusive` | 4 | `SC3-E-08`/`-58`/`-63` |
| `decode.rs` | `test_empty_zero_bytes` / `test_empty_whitespace` / `test_bom_only` / `test_bom_stripped` / `test_crlf_equals_lf` / `test_invalid_utf8` / `test_fffd_ratio` / `test_not_html_json` / `test_not_html_markdown` / `test_html_feature_ok` / `test_too_large_boundary` / `test_charset_mismatch` / `test_entity_named` / `test_entity_numeric` / `test_entity_invalid_surrogate` / `test_entity_unknown_literal` | 16 | `SC3-E-13`…`-18`、`-49`/`-50`/`-54` |
| `precheck.rs` | `test_tag_upper_bound` / `test_depth_upper_bound` / `test_wide_tree` | 3 | `SC3-E-04` |
| `dom.rs` | `test_node_count_exact` / `test_max_depth_seen` / `test_explicit_stack_no_recursion` / `test_selector_smoke` | 4 | `SC3-E-04`/`-09` |
| `candidate.rs` | `test_article_preferred` / `test_score_tie_earliest` / `test_min_text_gate` / `test_link_density_penalty` / `test_semantic_weights_sum` / `test_score_weights_sum` | 6 | `SC3-E-30`/`-31`/`-62` |
| `strip.rs` | `test_wordlist_ad_not_in_header` / `test_wordlist_ad_slot` / `test_wordlist_reading` / `test_wordlist_advertorial` / `test_article_header_kept` / `test_link_density_strip` / `test_unique_candidate_warning` / `test_repeated_cards` / `test_repeated_skip_when_root` / `test_comment_by_siblings` / `test_comment_by_role` / `test_ad_adsbygoogle` / `test_figcaption_kept` / `test_author_bio_stripped` / `test_login_wall_no_content` / `test_empty_root_no_content` / `test_structural_script` / `test_hidden_inline` | 18 | `SC3-E-32`…`-43` |
| `signature.rs` | `test_signature_stable` / `test_signature_independent_of_order` / `test_fnv1a64_vector` | 3 | `SC3-E-40` |
| `blocks.rs` | `test_seven_kinds_only` / `test_br_soft_break` / `test_p_splits` / `test_whitespace_collapse` / `test_nbsp_collapse` / `test_empty_block_dropped` / `test_pre_preserved` / `test_footnote_order` / `test_table_3x3` / `test_table_disabled` / `test_alt_kept_dropped` / `test_code_lang` / `test_cells_limit` | 13 | `SC3-E-44`…`-53` |
| `metadata.rs` | `test_title_og_first` / `test_title_h1_unique` / `test_title_suffix_last` / `test_title_missing` / `test_author_prefix_stripped` / `test_author_missing_none` / `test_author_bio_fills` / `test_time_offset_kept` / `test_time_invalid` / `test_language_pass_through` / `test_language_und` / `test_sources_four_keys` | 12 | `SC3-E-21`…`-29`/`-41` |
| `confidence.rs` | `test_confidence_range` / `test_confidence_deterministic` / `test_weights_sum` / `test_below_threshold` | 4 | `SC3-E-56`/`-57`/`-62` |
| `stats.rs` | `test_stats_ten_fields` / `test_strip_cap_2000` / `test_warning_cap_200` | 3 | `SC3-E-42`/`-61` |
| `tests/boundary.rs` | `test_a11_1`…`test_a11_12`（12 组） | 12 | `SC3-A11` |
| `tests/determinism.rs` | `test_repeat100_sha256_single` / `test_source_invariance` / `test_warning_order_stable` | 3 | `SC3-E-03`/`-19`/`-28` |
| `tests/rt01.rs` | `test_recall_200` / `test_residue_5pct` / `test_excluded_hits` / `test_script_leak` / `test_metadata_10` / `test_block_sha256_10` / `test_stripped_reasons_min` / `test_review_verdict_zero_fix` | 8 | `SC3-A8`/`A10`/`A12` |
| `tests/perf.rs`（`#[ignore]`） | `perf_p95_p99` / `perf_batch10` / `perf_peak_mem` / `perf_single_target_50ms` | 4 | `SC3-E-01`/`-02`、Q-13 |
| **合计** | — | **113**（其中 4 个 `#[ignore]`） | — |

> 上表合计 **113** 是逐模块相加的真实数（4+16+3+4+6+18+3+13+12+4+3+12+3+8+4）。`SC3-A3` 的"用例数 = 实现阶段登记数"应填 **113**。

### 2.9.3 零依赖测试手法（Q-12）

| 需求 | 手法 | 禁忌 |
| --- | --- | --- |
| 读 JSON 金标 | `tests/support/json.rs` 手写最小解析器（object/array/string/number/bool/null，约 220 行） | 不引 `serde_json`（→ `external +1`，须另行裁决） |
| 块序列指纹 | `tests/support/sha256.rs` 自实现 FIPS 180-4（约 200 行 + NIST 向量） | 不引 `sha2`；不用 `fnv1a64` 冒充 |
| fixture 路径 | 仓库根基准：`Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")`（`CARGO_MANIFEST_DIR` = `crates/sc-parser`，上两级即仓库根；O-1 = B） | 不用 `std::env::var`；**不拼** `CARGO_MANIFEST_DIR/fixtures`；不用绝对路径字面量 |
| 临时文件 | **不需要**（测试全只读） | 不写仓库、不写 `temp_dir` |
| 断言辅助 | 本地 `fn assert_code(f, expected)` | 不用 `rstest`/`proptest`/`insta` |
| 随机变异 | 固定 LCG（§2.5.3） | 不用 `rand`、不读系统熵 |
| 性能计时 | `std::time::Instant`（**仅 `tests/perf.rs`**，不在 `src`） | `src` 内禁 `Instant::now`（`SC3-E-66`） |

### 2.9.4 本机可跑 vs 仅 CI（基于 F-6…F-9 的实测修正）

| 类别 | 判据 | 依据 |
| --- | --- | --- |
| **本机可跑（确定）** | `cargo check -p sc-parser --all-targets`、`cargo fmt --check`、`cargo clippy -p sc-parser --all-targets -- -D warnings`、`cargo metadata`、`cargo tree`、`python3 -B scripts/*` | F-6；工具链完整 |
| **本机可跑（很可能）** | `cargo test -p sc-parser` 的 `#[test]` | F-9 证明 `sc-store` 能链接并运行 70 个用例；F-8 的 101 只在 doctest 阶段 |
| **本机未证明** | T-09 的 `cargo test -p sc-parser` 整体 | F-7 为 0 用例。**实现第一步必须做 canary**：先写 1 个 `test_canary_ok`，跑 `cargo test -p sc-parser`；exit 0 → 本机可跑；否则记"未验证，转 CI" |
| **仅 CI（确定）** | `cargo nextest run --workspace`（第 8 步）、`cargo deny check`（第 7 步）、`--release perf_`（第 12–15 步） | 缺 `just`/`cargo-nextest`/`cargo-deny`（F-12）；CI 第 7 步结果仍未取得（`G-5`） |
| **本机不可执行** | `cargo add scraper` 及一切需要 `crates.io` 的步骤 | F-10（DNS 失败） |

**canary 的具体定义**（`D-18`）：`tests/boundary.rs` 的首个用例 `test_canary_parse_minimal_html`，输入 `<html><head><title>t</title></head><body><article><p>{120 个汉字}</p></article></body></html>`，断言 `Ok` 且 `blocks.len()==1`。它同时是"最小成功路径"的冒烟用例，不是为测试而测试。

### 2.9.5 实现回写：文件行数实测（v1.1，2026-11-21｜DV-1 / TQ-11）

**性质**：本节只登记"§2.1.3 的规模上限"与实测的差异，**不改任何用例、不改 113 例登记数**。证据命令与原始输出见 `tasks.md` 0.1 的 G-17/G-18。

| 文件 | 实测 `wc -l` | §2.1.3 上限 | 超出 | 状态 |
| --- | --- | --- | --- | --- |
| `crates/sc-parser/src/api.rs` | **502** | 340 | +162 | 超限 |
| `crates/sc-parser/src/pipeline.rs` | **483** | 220 | +263 | 超限 |
| `crates/sc-parser/src/internal/dom.rs` | **425** | 320 | +105 | 超限 |
| `crates/sc-parser/src/internal/strip.rs` | **420** | 380 | +40 | 超限 |

- **未超限**：其余 20 个 `.rs` 均在 §2.1.3 上限内（`lib.rs` 11、`rules.rs` 235、`blocks.rs` 327、`metadata.rs` 301、`decode.rs` 285 等）；`src` 总量 **3,717 行 ≤ 4,100**。
- **文件口径**：`src = 16`、`tests = 8` → **24 个 `.rs`**，未出现第 25 个文件（G-18）。
- **裁决结论（用户 2026-11-21 确认，TQ-11 = A）**：把 4 个上限改为"实测基线 + 约 5% 缓冲"——`api ≤520`、`pipeline ≤500`、`dom ≤440`、`strip ≤440`；并明确"§2.1.3 的行数是**评审红线、非规格条款**，且**24 文件口径优先于单文件行数**"。备选 B（既有文件内压回原上限）需另开一轮代码修订；备选 C（拆子模块）会新增第 25 个文件、破坏 24 文件口径，已否决。
- **对 113 例口径影响 = 0**（行数与用例登记数无关）。

## 2.10 验收命令与 `SC3-A1…A16` 落点

### 2.10.1 验收表

| # | 命令（本机等价形态） | 期望 | 实现侧落点 | 本轮可判 |
| --- | --- | --- | --- | --- |
| `SC3-A1` | `grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` | **71**；类型 29/17/9/4/12 | 规格本体 | **是**（已完成） |
| `SC3-A2` | `cargo test -p sc-parser` | exit 0；`test result: ok` | 全部内联 + 集成 | 否（实现后） |
| `SC3-A3` | `cargo test -p sc-parser -- --list` | 用例数 = **113**；8 码/7 块/5 特征各 ≥1；词表四类断言齐备 | §2.9.2 | 否 |
| `SC3-A4` | `cargo tree -p sc-parser` | 含 `sc-core` + `scraper`（+ K 条传递依赖），无网络库 | `Cargo.toml` | 否（阻塞：无外网） |
| `SC3-A5` | `cargo metadata --no-deps` + `Cargo.lock` + `python3 -B scripts/verify_deps.py` | `external=2+K`、`unlisted=0 stale=0` | §2.8 | 否 |
| `SC3-A6` | 分项 `grep -rnE`（网络/文件写/时钟/环境/模型/领域 ID/域名/日志泄漏） | 各项 `hits=0` | §2.4.4、R-6/R-9/R-10/R-11 | 否（实现后） |
| `SC3-A7` | `cargo fmt --all -- --check && cargo clippy -p sc-parser --all-targets -- -D warnings` | exit 0；`#![deny(missing_docs)]` 无告警 | `lib.rs` 属性 | **是**（当前可跑，F-6） |
| `SC3-A8` | `cargo test -p sc-parser rt01` | `recall ≥ 0.95`、`residue ≤ 0.05`、`excluded_hits ≤ 10`、`script_leak=0` | §2.7.4 | 否 |
| `SC3-A9` | `cargo test -p sc-parser determinism` | `source_variance=0`、`metadata_variance=0` | §2.6.5 | 否 |
| `SC3-A10` | 同上（`test_metadata_10`） | `title=10/10`、`byline=10/10`、`published_at ≥ 8/10`、`language=10/10` | §2.1.4.7 | 否 |
| `SC3-A11` | `cargo test -p sc-parser boundary` | 12/12；`partial_on_fail=0` | §2.9.2 | 否 |
| `SC3-A12` | `cargo test -p sc-parser determinism` | 100 次 `sha256` 单一；`confidence` 恒等 | §2.6.2 | 否 |
| `SC3-A13` | `cargo test -p sc-parser --release perf_ -- --ignored --nocapture` | p95 ≤ 200、p99 ≤ 400、batch10 ≤ 1500、peak ≤ 12×1MiB+4MiB；**另列 target 50 ms** | `tests/perf.rs` | 否 |
| `SC3-A14` | `cargo test -p sc-parser --release mutation_ -- --ignored` | `panic_count=0`、`abort_count=0`、`oom=false`、`too_deep>0` | §2.5.3 | 否 |
| `SC3-A15` | `python3 -B scripts/verify_deps.py && python3 -B scripts/check_repo_hygiene.py` | exit 0；`I-1` 与报告一致；入口 ≤15 行 | §2.10.2 | **部分**（当前绿，T-09 后会变） |
| `SC3-A16` | 11 个 sha256 + `cmp` 镜像 + 条款计数 + 映射 + `.rs` 计数 | 前序 11 个 sha256 不变；`ears=71`；`mapping_ok=2/5`（**U-01**）；`rs=41`（本轮） | §2.10.4 | **部分**（`mapping_ok` 不可达） |

### 2.10.2 对 `verify_deps` / `check_repo_hygiene` / `check_ci_contract` 的影响

**`verify_deps.py`**

| 检查 | 影响 | 处置 |
| --- | --- | --- |
| `check_member_set`/`check_member_paths` | 无（仍 9 成员） | 不改 |
| `check_edge_set` | 无（`scraper` 非成员） | 不改 |
| `check_reverse_edges`/`check_no_cycle`/`check_leaf_purity`/`check_agent_no_store` | 无 | 不改 |
| `check_dev_edges` | 必须保持 `dev_edges=0` | 不改；`scraper` 进 `[dependencies]` |
| **`check_external_deps`** | 数据变化（`external=2 → 2+K`） | **只回填 `contracts.py` 的白名单条目**；判定不改 |
| `CONTRACT_SHA256` | 不变（`workspace_skeleton/spec.md` 不改） | 期望仍 `1a813c76…5dcdc9` |

**`check_repo_hygiene.py`**

| 检查 | 影响 | 处置 |
| --- | --- | --- |
| `check_file_whitelist` | 新增 `.rs` 归 L1（允许）；**`fixtures/**` 会违规（F-15）** | **新增 L6 层**（`U-02`），见下方补丁 |
| `check_forbidden_artifacts` | `.html`/`.json`/`.bin` 不在禁止模式 | 不改；fixture 内不得有独立 `.js` |
| `check_cloud_keyword` | fixture 内容也会被扫 | 不改；fixture 不得含 4 个红线词 |
| `check_abs_path` | 同上 | 不改；fixture 不得含 `/Users/`、`/home/` |
| `check_crate_header` | 入口保留 3 行 `//!` | 不改 |
| `check_skeleton_size` | `sc-parser` 仍在集合内，入口 ≤15 行 | 不改；入口 11 行 |
| 脚本/`pyproject` | 不新增脚本 | 不改 |
| `I-1 rust_sources` | `41 → 65`（新增 24 个 `.rs`） | **不改脚本**；报告并列四行 |
| `I-3 non_rust_sources` | `.html`/`.json`/`.bin` 不在 `SOURCE_SUFFIXES` | 不变（仍 16） |

**`L6` 补丁提案（仅提案，本轮不落盘；改的是 `scripts/scverify/contracts.py`）**

```python
# 在 LANGUAGE_LAYER_RULES 末尾追加（不改 L1–L5 任何一条）
LayerRule(
    layer_id="L6",
    name="测试夹具",
    path_prefixes=("fixtures/",),
    allowed_source_suffixes=(".html", ".json", ".bin", ".md", ".txt"),
    allowed_manifest_basenames=(),
    owner_task="T-09",
),
```

- `layer_of` 不需改动：它遍历全部规则，`suffix` 命中即成为候选，`_prefix_length` 对 `fixtures/` 得 8，高于其他层 → 归 L6。
- `check_file_whitelist` 的 `if rule.layer_id == "L5"` 特判不命中 L6 → 走"允许后缀"分支 → 通过。
- 该补丁**保留内容扫描面**（云红线词/绝对路径/禁止产物仍扫 `fixtures/`），比"把 `fixtures` 加进 `SCAN_EXCLUDED_DIRS`"更安全。
- mutation 验证：`fixtures/web/x.txt` 允许（L6 登记 `.txt`）；`fixtures/web/x.yml` → 红（未登记）。

**`check_ci_contract.py`**

| 断言 | 影响 | 处置 |
| --- | --- | --- |
| `check_ci_trigger`/`check_ci_required_steps` | 新增步骤不改 required 列表 | 不改 |
| `check_ci_skipped_steps` | **必须保留** `[skipped][T-09]` marker | 第 14 步描述保持原 marker（`U-11`） |
| `check_ci_no_masking` | 新步骤不得含 `continue-on-error`/`\|\| true`/`set +e` | 新步骤用纯 `cargo test` |
| `check_ci_cache_key`/`check_toolchain_pin` | 无 | 不改 |
| `check_no_duplicate_logic` | 不新增 `verify-*` 任务 | 不改 |

### 2.10.3 CI 新增步骤（提案，本轮不改 `.github/workflows/ci.yml`）

| 步 | 内容 | 说明 |
| --- | --- | --- |
| 新增（第 15 步，插在 13 之后） | `cargo test -p sc-parser --release perf_ -- --ignored --nocapture` | 与第 12/13 步同型；`check_toolchain_pin` 不会命中（步骤里不写 `1.85`） |
| 第 8 步（已有） | `just test` → `cargo nextest run --workspace` | 自动覆盖 `tests/rt01.rs`/`boundary.rs`/`determinism.rs`，无需新增 |
| 第 14 步（保持 skipped） | 注释改为"由 fixtures 金标 + 块序列 sha256 覆盖（不引 insta）" | 保留 marker，避免 `check_ci_skipped_steps` 红 |

### 2.10.4 计数变化（跨规格证据，必须并列）

| 计数 | T-06 | T-07 | T-08 | T-09 本轮 | T-09 实现后（上界） |
| --- | --- | --- | --- | --- | --- |
| `.rs`（`I-1`） | 9 | 23 | **41** | **41**（F-1） | **65**（+24） |
| `Cargo.lock` 包数 | 9 | 9 | **11** | **11**（F-3） | `11+K` |
| `external` | 0 | 0 | **2** | **2**（F-4） | `2+K` |
| 白名单条数 | — | — | **2** | **2** | `2+K` |
| `verify_deps` 断言 | 9 | 9 | **9**（全绿） | **9**（全绿） | 9（全绿，数据变化） |
| `check_repo_hygiene` 断言 | 8 | 8 | **8**（全绿） | **8**（全绿） | 8（需 L6） |

> **不改任何脚本的"判定逻辑"**（`check_external_deps` 已在 T-08 升级）；唯一的脚本改动是 `contracts.py` 追加 L6 层与白名单条目，二者都是**数据**，不是判定。

## 2.11 风险与回滚

### 2.11.1 风险清单

| # | 风险 | 现状 | 影响 | 缓解 | 触发后的处置 |
| --- | --- | --- | --- | --- | --- |
| RK-1 | `scraper` 许可证不在 `deny.toml` allow 列表 | **未实测** | `cargo deny check` 红；CI 第 7 步从未取得结果（`G-5`） | 步 1 用 `cargo metadata` 读 license 字段；逐条比对 8 项 allow | 若不在列表 → 需裁决扩 `deny.toml`（属 T-06），**不得**用 `--allow` 绕过 |
| RK-2 | 传递依赖数 K 过大 | **未实测** | `external` 激增；白名单维护成本；advisory 面扩大 | 步 1 用 `cargo tree` 实测；报告写 `transitive=K` | 若 K 超预期，可评估方案 D（`html5gum`，依赖面更小）——但**须重新裁决 Q-1** |
| RK-3 | `scraper` MSRV > 1.85 | **未实测** | workspace `rust-version=1.85` 与 `rust-toolchain.toml` `1.85.0` 冲突；编译失败 | 步 1 读 `package.rust-version` | 降 `scraper` 到兼容版本；若最低版本仍 >1.85 → 升 MSRV（属 T-06，需裁决） |
| RK-4 | 性能达不到 Q-13 的 50 ms | **未实测** | 目标未达（但门限 200 ms 可能仍达） | `tests/perf.rs` 实测四值 + target 列 | 报告写"未达目标、达门限"；不得把门限改成 50 ms（`U-03`） |
| RK-5 | 无外网导致整个实现阻塞 | **已发生**（F-10） | 步 1 无法执行 → 步 5 无法执行 → `scraper` 无法编译 | 先在**零依赖可完成的部分**推进（`rules`/`decode`/`precheck`/`text`/`api`/`stats` 不依赖 `scraper`） | 依赖 `scraper` 的 `dom`/`candidate`/`strip`/`blocks`/`metadata` 挂起，T-09 状态保持"进行中" |
| RK-6 | fixture 人工标注工作量（200 条 `must_include` + 50 条 `must_exclude` + 10 行签署） | 未开始 | RT-01 无法成立（`SC3-A8…A10` 全为"未开始"） | 按 §2.7.2 的 10 页结构分批；每页先写 5 条金标跑通机制，再补足 20 条 | 缺一页即 RT-01 不成立，不得用内联 HTML 冒充（`spec.md` §5.7.5-6） |
| RK-7 | `scraper` 内部 panic 或 html5ever 对畸形输入行为异常 | 未实测 | `SC3-A14` 的 `panic_count>0` | 不 `catch_unwind`（会掩盖 bug）；用 1000 变异语料暴露 | 若确有 panic → 在 `dom.rs` 前加输入筛选（如拒绝含 `\0` 的输入），并登记 |
| RK-8 | `SC3-A16` 的 `mapping_ok` 不可达 | **已确认**（F-14） | T-09 无法按字面"达成" | 报告写 `mapping_ok=2/5` + 缺口清单 | 需 T-07 扩字段或本规格改映射（`U-01`） |
| RK-9 | `fixtures/` 触发 `check_file_whitelist` 红 | **已确认**（F-15） | `SC3-A15` 红 | L6 层补丁（`U-02`） | 未落 L6 前不得提交 fixture |
| RK-10 | 自实现 SHA-256 出错 | 未开始 | `SC3-A12` 的指纹不可信 | NIST 两个向量（`""`/`"abc"`）+ 与 `sha256sum` 交叉核对一次（报告留痕） | 测试失败即阻断，不得用 `fnv1a64` 顶替 |

### 2.11.2 回滚序列（按逆序，每步都可独立回滚）

| 序 | 动作 | 回滚后状态 | 前提 |
| --- | --- | --- | --- |
| 1 | 删除 CI 第 15 步 | `check_ci_contract` 7 条仍绿 | 无 |
| 2 | 删除 `tests/perf.rs` 与 `tests/rt01.rs` 的 `#[ignore]` 用例 | 测试仍可编译 | 无 |
| 3 | 删除 `fixtures/` 与 L6 层补丁 | `check_file_whitelist` 恢复 `files=75` 级别 | 先删 fixture 再删 L6，否则 `files` 变化但规则已无 L6 → 会红 |
| 4 | 删除白名单中的 `scraper` 条目（1+K 条） | `stale=1+K` → **红**（说明顺序错） | **必须先删依赖再删白名单** |
| 5 | `Cargo.toml` 去掉 `scraper`；`cargo update` 或还原 `Cargo.lock` | `external=2` 恢复 | 需 `Cargo.lock` 备份；无外网时用 `git checkout Cargo.lock` |
| 6 | 删除 `src/internal/dom.rs` 及所有 `scraper` 调用 | 编译失败（`candidate`/`strip` 等依赖 `dom`） | 需同时删除依赖 `dom` 的模块，回滚面较大 |

**最小回滚（推荐）**：只回滚第 4–5 步（依赖 + 白名单），保留 `decode`/`precheck`/`rules`/`text`/`api`/`stats`/`confidence`——这些模块**不依赖 `scraper`**，可在"零依赖手写"方案 E 下直接复用。`dom`/`candidate`/`strip`/`blocks`/`metadata` 需要重写，但它们的**接口与规则表不变**，替换成本被限制在实现内部。

### 2.11.3 性能预算的双阈值（Q-13）

| 指标 | 目标（Q-13） | 门限（`SC3-E-01`） | 报告写法 |
| --- | --- | --- | --- |
| 单页 p95 | ≤ 50 ms | ≤ 200 ms | `p95_ms=… target=50 budget=200 verdict=…` |
| 单页 p99 | — | ≤ 400 ms | `p99_ms=… budget=400` |
| 10 页串行 | — | ≤ 1,500 ms | `batch10_ms=… budget=1500` |
| 峰值内存 | — | ≤ `12 × 1 MiB + 4 MiB` = 16 MiB | `peak_mem_mb=… budget=16` |

**verdict 的三种取值**：`达标`（≤50）、`达门限未达目标`（50 < x ≤ 200）、`未通过`（>200）。**不得**写"基本满足"（`SC3-E-02`）。
## 2.12 `SC3-E-01…71` 映射矩阵（71 条全覆盖）

> 计数口径：本表行数必须为 **71**，与 `spec.md` 附录 A 一一对应。`落点` 指本文档章节；`模块` 指实现文件；`备注` 列写偏差或依赖的 `U`/`D` 编号（空 = 无偏差）。

| 条款 | 类型 | 章节 | 本文档落点 | 实现模块 | 备注 |
| --- | --- | --- | --- | --- | --- |
| SC3-E-01 | 普遍型 | §4.1 | §2.9.2、§2.11.3 | `tests/perf.rs` | Q-13 双阈值（U-03） |
| SC3-E-02 | 异常型 | §4.1 | §2.11.3 | `tests/perf.rs` | 三档 verdict |
| SC3-E-03 | 状态型 | §4.2 | §2.6.5 | `candidate`/`signature`/`stats` | 全整数 + 文档序 |
| SC3-E-04 | 普遍型 | §4.2 | §2.1.4.3、§2.5.2 | `precheck`/`dom` | L1/L2/L3 三层 |
| SC3-E-05 | 普遍型 | §4.3 | §2.2.2（E-3/E-5） | `text`/`api` | `truncate32` |
| SC3-E-06 | 普遍型 | §4.3 | §2.5.1 | `pipeline`/`api` | `store_raw` 恒 false |
| SC3-E-07 | 普遍型 | §4.4 | §2.2.2（每个接口的四问） | `api`/`rules` | `#![deny(missing_docs)]` |
| SC3-E-08 | 可选型 | §4.5 | §2.2.1 | `rules`（`CONTRACT_VERSION`） | `D-12` |
| SC3-E-09 | 普遍型 | §4.3 | §2.4.4、R-6 | `dom`（无网络 API） | 断言 4 条 |
| SC3-E-10 | 异常型 | §4.2 | §2.4.2、R-6 | 全部 `src` | 选择器失败不 unwrap |
| SC3-E-11 | 普遍型 | §5.1 | §2.2.2（E-2） | `api`/`pipeline` | — |
| SC3-E-12 | 普遍型 | §5.1 | §2.4.4 | `rules`/`blocks` | 不拼 URL |
| SC3-E-13 | 异常型 | §5.1 | §2.1.4.2（G-1） | `decode` | — |
| SC3-E-14 | 异常型 | §5.1 | §2.1.4.2（G-5） | `decode` | 4,096 B 滑窗 |
| SC3-E-15 | 异常型 | §5.1 | §2.1.4.2（G-3） | `decode` | `from_utf8` |
| SC3-E-16 | 事件型 | §5.1 | §2.1.4.2 | `decode` | BOM 只去一次 |
| SC3-E-17 | 异常型 | §5.1 | §2.1.4.2（G-2） | `decode` | 解码前判定 |
| SC3-E-18 | 可选型 | §5.1 | §2.1.4.2 | `decode` | 不猜编码 |
| SC3-E-19 | 事件型 | §5.1 | §2.10.1（A9） | `pipeline` | `metadata.sources`→`stats.metadata_sources`（U-09） |
| SC3-E-20 | 可选型 | §5.1 | §2.2.2（`validate`） | `api`/`pipeline` | 不夹取 |
| SC3-E-21 | 事件型 | §5.2 | §2.1.4.7 | `metadata` | 无站点清单 |
| SC3-E-22 | 异常型 | §5.2 | §2.1.4.7（G-9） | `metadata` | — |
| SC3-E-23 | 事件型 | §5.2 | §2.1.4.7 | `metadata` | 整词而非子串（D-10） |
| SC3-E-24 | 可选型 | §5.2 | §2.1.4.7 | `metadata` | 不伪造 |
| SC3-E-25 | 事件型 | §5.2 | §2.1.4.7 | `metadata` | 保留偏移 |
| SC3-E-26 | 异常型 | §5.2 | §2.1.4.7 | `metadata` | 需 `reference_year`（U-04） |
| SC3-E-27 | 可选型 | §5.2 | §2.1.4.7 | `metadata` | BCP-47 子集（U-05） |
| SC3-E-28 | 状态型 | §5.2 | §2.1.4.7 | `metadata` | 固定顺序 |
| SC3-E-29 | 普遍型 | §5.2 | §2.1.4.7 | `stats` | 四键恒存在 |
| SC3-E-30 | 普遍型 | §5.3 | §2.1.4.4 | `candidate`/`rules` | 五特征、Σw=10000 |
| SC3-E-31 | 状态型 | §5.3 | §2.1.4.4 | `candidate`/`strip` | 语义优先但不豁免 |
| SC3-E-32 | 普遍型 | §5.3 | §2.1.4.5（阶段 1） | `strip` | 无条件 |
| SC3-E-33 | 普遍型 | §5.3 | §2.1.4.5（阶段 2） | `strip`/`rules` | 整词、四类断言 |
| SC3-E-34 | 普遍型 | §5.3 | §2.4.4 | `rules` | 四条 grep |
| SC3-E-35 | 异常型 | §5.3 | §2.1.4.5（阶段 3） | `strip` | 唯一候选例外 |
| SC3-E-36 | 事件型 | §5.3 | §2.1.4.6（阶段 5） | `strip`/`signature` | 作者+时间双信号 |
| SC3-E-37 | 普遍型 | §5.3 | §2.1.4.5（阶段 6） | `strip` | figcaption 保留 |
| SC3-E-38 | 异常型 | §5.3 | §2.1.4.5（登录墙） | `strip` | 短语匹配 |
| SC3-E-39 | 普遍型 | §5.3 | §2.1.4.5（阶段 2） | `strip` | `article header` 例外 |
| SC3-E-40 | 事件型 | §5.3 | §2.1.4.6（阶段 4） | `signature`/`strip` | 正文根例外 |
| SC3-E-41 | 可选型 | §5.3 | §2.1.4.5（阶段 7） | `strip`/`metadata` | 先补 byline 再剥 |
| SC3-E-42 | 普遍型 | §5.3 | §2.1.4.5 | `stats` | 上限 2000（D-09，无 other） |
| SC3-E-43 | 异常型 | §5.3 | §2.1.4.2（G-10） | `strip` | — |
| SC3-E-44 | 普遍型 | §5.4 | §2.1.4.8、§2.3.2 | `blocks`/`api` | 七变体 enum |
| SC3-E-45 | 事件型 | §5.4 | §2.1.4.8 | `blocks` | `br` 软换行 |
| SC3-E-46 | 普遍型 | §5.4 | §2.1.4.8 | `blocks`/`text` | `nbsp` 折叠 |
| SC3-E-47 | 普遍型 | §5.4 | §2.1.4.8 | `blocks` | `in_pre` 布尔 |
| SC3-E-48 | 可选型 | §5.4 | §2.1.4.8 | `blocks` | 不重编号 |
| SC3-E-49 | 事件型 | §5.4 | §2.1.4.2 | `decode` + html5ever | 数字实体占位（U-10） |
| SC3-E-50 | 异常型 | §5.4 | §2.1.4.2 | `decode` | 字面保留（U-10） |
| SC3-E-51 | 可选型 | §5.4 | §2.1.4.8 | `blocks` | `cells` 变长 |
| SC3-E-52 | 可选型 | §5.4 | §2.1.4.8 | `blocks` | 装饰词整词 |
| SC3-E-53 | 异常型 | §5.4 | §2.1.4.2（G-11） | `blocks`/`pipeline` | 不静默截断 |
| SC3-E-54 | 异常型 | §5.4 | §2.1.4.2（G-4） | `decode` | 1% 阈值 |
| SC3-E-55 | 普遍型 | §5.4 | §2.1.4.5（阶段 1） | `strip` | `script` 零泄漏 |
| SC3-E-56 | 普遍型 | §5.5 | §2.1.4.9 | `confidence` | 整数、无随机 |
| SC3-E-57 | 异常型 | §5.5 | §2.1.4.9（G-12） | `confidence`/`pipeline` | 保留 stats |
| SC3-E-58 | 普遍型 | §5.5 | §2.2.2（E-5） | `api` | 8 码 + `InvalidOption` 单列（偏差） |
| SC3-E-59 | 异常型 | §5.5 | §2.6.3 | `pipeline` | 失败无半成品 |
| SC3-E-60 | 状态型 | §5.5 | §2.1.4.9 | `pipeline` | 闸门顺序即优先级 |
| SC3-E-61 | 普遍型 | §5.5 | §2.6.4 | `stats` | 十项可复算 |
| SC3-E-62 | 可选型 | §5.5 | §2.1.4.9、E-6 | `rules` | Σ=10000 |
| SC3-E-63 | 普遍型 | §5.5 | §2.3.2（`D-13`） | `api` | enum 互斥 |
| SC3-E-64 | 普遍型 | §5.6 | §0.3 命名禁区、R-10 | 全部 `src` | 禁 `NodeId`/`Ulid` |
| SC3-E-65 | 普遍型 | §5.6 | R-11 | 全部 `src` | 禁 5 词 |
| SC3-E-66 | 普遍型 | §5.6 | R-6、§2.9.3 | 全部 `src` | `Instant` 仅在 tests |
| SC3-E-67 | 普遍型 | §5.6 | §2.3.3 | `metadata`/`api` | `mapping_ok=2/5`（U-01） |
| SC3-E-68 | 可选型 | §5.6 | §2.8.1 | `Cargo.toml` | 裁决后失效 |
| SC3-E-69 | 可选型 | §5.6 | §2.8.2/§2.8.3 | `Cargo.toml`/`contracts.py` | K 未实测 |
| SC3-E-70 | 普遍型 | §5.6 | §2.4.2、E-6 | `rules` | 单一登记 |
| SC3-E-71 | 异常型 | §5.6 | §2.8.2（步 4） | `contracts.py` | `unlisted>0` 即红 |

**计数核对**：本表 71 行；类型分布沿用 `spec.md` 附录 A（29/17/9/4/12），本文档不重复统计。**有偏差的条款 9 条**（逐条对应 §0.5 与 §2.13.1）：`SC3-E-01`（双阈值，D-05）、`SC3-E-04`（预检与节点码，D-06/D-07）、`SC3-E-19`（字段名统一，U-09）、`SC3-E-23`（整词匹配，D-10）、`SC3-E-26`（注入年份，U-04）、`SC3-E-42`（无 `other`，D-09）、`SC3-E-51`（`table_row_noise` 口径，D-11）、`SC3-E-58`（`InvalidOption` 单列，D-19）、`SC3-E-67`（映射缺 3 字段，U-01）。其余 **62 条**无偏差。

## 2.13 未验证项、实现偏差与覆盖缺口（如实登记，不修饰）

### 2.13.1 实现偏差（设计与 `spec.md` 字面不一致，须用户裁决）

| 编号 | 条款 | `spec.md` 字面 | 本文档做法 | 理由 |
| --- | --- | --- | --- | --- |
| **D-05** | `SC3-E-01` + Q-13 | p95 ≤200 ms；Q-13 说 ≤50 ms | 双阈值并列（§2.11.3） | 两个数值不可同时作为门限，且 Q-13 未给参考机与是否含 IO |
| **D-06** | `SC3-E-04` | 上限内不 OOM | 构建前预检（深度上界为启发式，阈值 ×4） | scraper 无构建期预算回调；宽进严出 |
| **D-07** | `SC3-E-04` | 未定义节点超限的码 | `too_large(detail=node_count)` | 8 码中无"节点超限"码（U-07） |
| **D-08** | `spec.md` §2 文本密度 | "占容器字节规模" | `plain/(total_text+tags)` | scraper 不暴露源字节区间（U-08） |
| **D-09** | `SC3-E-42` | 超出聚合为 `other` | 累加末条 `count`，不新增 `other` | 与"`StripReason` 为 9 变体（8 阶段 + `LayoutTable`，TQ-12 = A）"冲突 |
| **D-10** | `SC3-E-23` | `[class*=author]`（子串） | 整词匹配 | 与 `SC3-E-33` 的"禁裸子串"一致；避免 `authority`/`coauthor` |
| **D-11** | `spec.md` §5.4.3 | 提到 `table_row_noise` 但未定口径 | 无 `th` + `tr>20` + 平均格数 ≤1 | 使 warning 可复算 |
| **D-12** | `SC3-E-08` | 新增字段可选 + 默认 | `ParseOptions` 不用 `#[non_exhaustive]` | 否则调用方无法用结构体字面量 |
| **D-17** | `SC3-A8` 口径说明 2 | `must_include` 不得由实现生成 | `expected_block_sha256` 可"实现产出 + 人工核对" | 指纹无法手算；与"防自证"是两件事 |
| **D-18** | `SC3-E-01` | 无 canary 概念 | 首个测试为 canary | F-7 为 0 用例，无法证明本机能跑 |
| **D-19** | `SC3-E-58` | 只使用 8 个失败码 | 8 个解析码 + `InvalidOption`（参数码）单列 | 选项越界是**调用方参数错误**，与解析失败不同层；`SC3-A3` 的"八类"断言只统计解析码 |

> **实现回写索引（v1.1，2026-11-21）**：本轮实现暴露的 8 条差异登记为 **DV-1…DV-8**，完整清单（现象、实测值、冲突条款、裁决结论）见 **`tasks.md` 4A**；对应注记已写入 §2.1.4.3（DV-4）、§2.1.4.5（DV-2/DV-5/DV-6）、§2.2.2 E-3 与 §2.3.2（DV-3）、§2.9.5（DV-1）。其中 **TQ-11…TQ-15（DV-1…DV-5）已裁决 A（用户 2026-11-21 确认）**，DV-6 转后续待办 TD-1…TD-4，DV-7/DV-8 为已修正/已修复的登记即结项；另 **TQ-2 = B、O-1 = B** 为同批裁决。**该索引不改任何 `D-*` 条款、不改 71 条 EARS、不改 16 项验收、对 113 例口径影响 = 0**。

### 2.13.2 未验证项（本轮无法取证）

| 编号 | 项 | 现状 | 需要什么才能验证 |
| --- | --- | --- | --- |
| V-1 | `scraper` 版本 | **未实测**（F-10） | 联网 `cargo add --dry-run` |
| V-2 | 传递依赖数 K | **未实测** | 联网 `cargo metadata`/`cargo tree` |
| V-3 | SPDX 许可证（scraper + K 条） | **未实测** | 联网 `cargo metadata` 的 license 字段 + `cargo deny check licenses` |
| V-4 | MSRV | **未实测** | 联网读 `package.rust-version` |
| V-5 | 性能四值（p95/p99/batch10/peak） | 未开始 | fixture + `--release perf_` |
| V-6 | `SC3-A8…A14` 的实际结果 | 未开始 | 实现 + fixture + CI |
| V-7 | CI 第 7 步 `cargo-deny@0.21.0` | **仍未取得**（G-5） | 读 Actions 结论 |
| V-8 | 本机 `cargo test -p sc-parser` 全量 | **未证明**（F-7 为 0 用例） | canary（`D-18`） |
| V-9 | `mapping_ok=true` | **不可达**（F-14） | T-07 扩 `Source` 字段 |
| V-10 | html5ever 对非法数字实体/未知实体的精确行为 | 未实测 | fixture + 实测输出（U-10） |
| V-11 | `check_repo_hygiene` 在 L6 + fixture 就位后的结果 | 未验证 | 落 L6 + fixture 后跑脚本 |

### 2.13.3 覆盖缺口（沿用 `spec.md` 的 `G-1…G-8`，并补充）

| 编号 | 缺口 | 本文档的处置 |
| --- | --- | --- |
| G-1 | `fixtures/` 不存在 | §2.7 给出完整清单；未建前 `SC3-A8…A10` 记"未开始" |
| G-2 | `cargo test` 本机 101 | **修正**：F-9 显示 `#[test]` 可跑；101 只出现在 `sc-core` doctest 与 `sc-store` 的 6 个失败用例。本文档按"canary 后再判"处理 |
| G-3 | `just`/`cargo-nextest`/`cargo-deny` 缺失 | 全部记"本地等价调用"（`python3 -B` / `cargo`） |
| G-4 | 无外网 | **T-09 的硬阻塞**（§2.11 RK-5） |
| G-5 | CI 第 7 步结果未取得 | 不假设已绿 |
| G-6 | 入口受骨架期限制 | 11 行布局（§2.1.3） |
| G-7 | 真实站点覆盖为零 | 报告写"合成 fixture" |
| G-8 | 只覆盖 UTF-8 | Q-2 裁决，`invalid_encoding` |
| **G-9（新）** | `sc-core::Source` 缺 3 字段 | `U-01`，`mapping_ok=2/5` |
| **G-10（新）** | `fixtures/` 会被 `check_file_whitelist` 判红 | `U-02`，L6 层 |
| **G-11（新）** | 标准库无 NFC | `U-06`，fixture 建库强制 NFC |
| **G-12（新）** | `SC3-E-26` 与 `SC3-E-66` 冲突（年份上界 vs 不读时钟） | `U-04`，注入 `reference_year` |

## 2.14 待确认项汇总（按阻塞程度排序）

| 优先级 | 编号 | 一句话 | 不裁决的后果 |
| --- | --- | --- | --- |
| **P0（阻塞实现）** | U-02 | `fixtures/` 需新增 L6 层，否则 hygiene 必红 | 无法提交 fixture → RT-01 不成立 |
| **P0（阻塞实现）** | U-01 | `Source` 缺 3 字段，`mapping_ok` 只有 2/5 | `SC3-A16` 不可达 |
| **P0（阻塞实现）** | U-03 | 50 ms 是目标还是门限 | `SC3-A13` 判定口径不明 |
| **P1（影响接口）** | U-04 | `ParseOptions.reference_year` 是否新增 | `SC3-E-26` 与 `SC3-E-66` 无法同时满足 |
| **P1（影响接口）** | U-07 | 节点超限用 `too_large` 还是 `too_deep` | `SC3-A3` 的 8 码断言口径不稳 |
| **P1（影响接口）** | U-09 | `metadata.sources` 与 `stats.metadata_sources` 是否同一字段 | 契约字段名不统一 |
| **P2（影响精度）** | U-05 | 非法 `lang` 是透传还是 `und` | `language_match` 可能差 1 页 |
| **P2（影响精度）** | U-06 | 是否必须运行时 NFC | 需新增依赖或 600 行自实现 |
| **P2（影响精度）** | U-08 | 文本密度的分母口径 | 评分阈值需重新校准 |
| **P2（影响精度）** | U-10 | 非法实体的字面保留如何保证 | `SC3-A11-8` 可能不达标 |
| **P3（流程）** | U-11 | CI 第 14 步是否启用 | 启用则 `check_ci_contract` 红 |

---

## 结论（供快速评审）

1. **架构**：`sc-parser` 采用"公共面（`api`/`pipeline`/`rules`）+ 内部 11 模块"的两层结构，入口 11 行；`scraper` 的 `use` 点被压缩到 `internal/dom.rs` 一个文件，其余模块只见自有句柄。这是"引入第三方库但不被它绑架"的最小面。
2. **算法**：评分与置信度**全整数万分比**，权重表 Σ=10000；失败优先级由**闸门串行**实现（而非收集后排序），确定性由"文档序 + `BTreeMap` + FNV-1a + 无浮点"四件套保证。
3. **依赖治理**：白名单机制已由 T-08 落地，T-09 只追加数据；`external` 从 2 变为 `2+K`，**K 未实测**；落地顺序为"实测 → 空白名单 → 改判定 → mutation → 加依赖"。
4. **诚实缺口**：`mapping_ok=2/5`（`Source` 缺字段）、`fixtures` 触发 hygiene 红（需 L6）、标准库无 NFC、`SC3-E-26` 与 `-66` 冲突、无外网导致 `scraper` 无法落地——五项全部登记，未做修饰。
5. **本轮可判**：`SC3-A1`（已满足）、`SC3-A7`（当前工具链可跑）、`SC3-A15`（当前绿，T-09 后会变）、`SC3-A16`（部分，`mapping_ok` 不可达）；其余 12 项**未开始**，不得写成"已验证"。
6. **不改的东西**：`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`、`.github/**`、`docs/todo.md`、前序三个规格目录——本轮全部只读。