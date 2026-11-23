# 编码任务清单 · sc-parser 文档格式解析切片（T-10）

> 版本 **v1.0** ｜ 日期 **2026-11-22** ｜ 状态：**待用户确认** ｜ 任务 **10 个主任务 / 75 个子任务**
> 上游需求：`docs/specs/sc_parser_docs/spec.md`（`wc -l` **834** / 文本行 **835**（末行无换行）/ sha256 `b08a05d10b872ab9acd646e717dc1a3ef25de127824fb9db95d137789e5f9b12`；`SC4-E-01…45` / `SC4-A-01…12` / `SC4-Q-01…13` / `SC4-G-01…08`）
> 上游方案：`docs/specs/sc_parser_docs/design.md`（`wc -l` **2039** / 文本行 **2040**（末行无换行）/ sha256 `203bca932a5bccb78a879bd6f36937d31097148a7e83b715ae2df4e8a304d9f1`；`SC4-D-01…24` / `SC4-R-01…12`）
> 上游基线（**只读**）：`docs/specs/sc_parser/{spec,design,tasks,report}.md`（T-09）· `docs/specs/workspace_skeleton/spec.md`（T-06）· `docs/development.md`（RT-03 第 172 行）· `docs/architecture.md` §2 A6（第 57 行）· `docs/todo.md`（T-10 第 60 行）
> 编号规则：主任务递增（1→10），子任务 `主.子`，**只有两层**；一个子任务只改一处关注点，可单独验收、可单独回滚。
> 计数不变量（**本清单不新增、不删除**）：新增 `.rs` **33**（`src` 27 + `tests` 6）→ 全仓 `64 → 97`；`sc4_` 用例 **40**（entry 5 / pdf 11 / docx 11 / md 9 / nf 4）→ `--list` **155 = 115 + 40**；`api.rs` 上限 **≤640**；新增 27 个 `src` 文件行数上界和 **7,460 ≤ 7,500**。
> **本轮产出边界**：只写本文件与镜像 `.codeartsdoer/specs/sc_parser_docs/tasks.md`；**未写** 任何 `.rs` / `Cargo.toml` / `Cargo.lock` / `deny.toml` / `scripts/**` / `.github/**`；**未改** `spec.md` / `design.md` / `docs/specs/sc_parser/**` / `docs/todo.md`；**未执行** `cargo`、测试或生成 fixture。
> 状态口径：任务只用 `- [ ]`（未开始）/ `- [x]`（完成）。本文件落盘时**全部为 `[ ]`**；“完成”只在任务 10 的报告阶段按实测回填。

---

## 0. 基线、执行口径与写入边界

### 0.1 起始事实（2026-11-22；主线实测采信项 + 本轮只读复核）

| # | 命令 | 实测（摘要） | 等级 |
| --- | --- | --- | --- |
| H-1 | `shasum -a 256 docs/specs/sc_parser_docs/{spec,design}.md`；`cmp` 镜像 | spec `b08a05d1…e5f9b12`、design `203bca93…04d9f1`；两侧镜像 `cmp_exit=0` | 本轮只读实测 |
| H-2 | `wc -l docs/specs/sc_parser_docs/{spec,design}.md` | `834` / `2039`（文本行 835 / 2040，末行无换行） | 本轮只读实测 |
| H-3 | `find crates -name '*.rs' \| wc -l` | `64`（`src=16` + `tests=8`，sc-parser） | 本轮只读实测 |
| H-4 | `wc -l crates/sc-parser/src/{api,lib}.rs crates/sc-parser/src/internal/mod.rs` | `506` / `11` / `13` | 本轮只读实测 |
| H-5 | `grep -rn '#\[test\]' crates/sc-parser/src \| wc -l` | `86` | 本轮只读实测 |
| H-6 | `find fixtures -maxdepth 2 -type d`；`find fixtures/web -type f \| wc -l` | 只有 `fixtures/web/`（33 文件）；`fixtures/docs` **不存在** | 本轮只读实测 |
| H-7 | `sed -n '470,478p' scripts/scverify/contracts.py` | L6 已落盘，后缀 **5 项**：`.html/.json/.md/.bin/.txt`；**无** `.pdf/.docx/.doc/.py` | 本轮只读实测 |
| H-8 | `cat crates/sc-parser/Cargo.toml` | 依赖 2：`sc-core`（path）+ `scraper = "=0.29.0"`；无 `[dev-dependencies]` | 本轮只读实测 |
| H-9 | `grep -n 'perf_' .github/workflows/ci.yml`；`grep -c '\[skipped\]\[T-09\]'` | 第 15 步 `cargo test -p sc-parser --release perf_ -- --ignored`；marker `1` | 本轮只读实测 |
| H-10 | `scripts/check_ci_contract.py` + `contracts.py` | **7** 条断言；`CI_SKIPPED_MARKERS` 含 T-09/T-24/T-01；`check_toolchain_pin` 禁止 `1.85` | 本轮只读实测 |
| H-11 | `python3 -B scripts/verify_deps.py`（T-09 记录） | `passed=9 failed=0`；`packages=62 external=53 whitelisted=52 unlisted=0 stale=0` | 主线实测采信 |
| H-12 | `cargo deny --offline check`（T-09 记录） | exit 0；`advisories ok, bans ok, licenses ok, sources ok` | 主线实测采信 |
| H-13 | workspace `nextest`（T-09 记录） | `264 passed / 12 skipped` | 主线实测采信 |
| H-14 | T-09 用例（T-09 记录） | 113 登记 / `--list` 115 / RT-01 **8 passed** / `HYGIENE` **8/8** | 主线实测采信 |
| H-15 | `cat deny.toml` | allow **8** 项 + 4 条 MPL 包级例外；`wildcards="deny"` | 本轮只读实测 |
| H-16 | `wc -l crates/sc-parser/tests/support/{mod,fixture}.rs` | `56`（限 80）/ `136`（限 140，**仅剩 4 行**） | 本轮只读实测 |

**由 H-7/H-9 得出的两条硬口径**：

1. **L6 后缀不够**：T-10 要落 `fixtures/docs/**` 的 `.pdf/.docx/.doc`，当前 L6 只允许 5 项 → **必须先扩 3 项**，否则 `check_file_whitelist` 立即红（`passed=7 failed>0`）。这是任务 2.2 的强制前置（登记 `DV-1`）。
2. **CI 不必新增性能步**：现有第 15 步的过滤串 `perf_` 是**子串匹配**，`sc4_nf_perf_budget` 含 `perf_` → 新用例自动被第 15 步收编。**T-10 的 CI 改动为零**（`ci.yml` 不改），只需验证覆盖与 7 条断言（任务 10.4）。

### 0.2 执行口径标记

| 标记 | 含义 | 典型命令 |
| --- | --- | --- |
| `[本机]` | 当前环境可直接取得真实退出码 | `cargo check/test/fmt/clippy/tree/metadata --offline`、`python3 -B scripts/*`、`grep` |
| `[本机·耗时]` | 本机可跑但需 release 编译或大 fixture，超 120 s 记“未验证”转 CI | `cargo test --release sc4_nf_perf_budget -- --ignored` |
| `[仅 CI]` | 必须 CI 缓存或 Linux 参考机 | `cargo nextest run --workspace`、CI 第 7 步 `cargo deny` |
| `[手工]` | 人工核对后留痕 | `REVIEW.md` 签署、`expected_block_sha256` 首版核对 |
| `[未验证]` | 本轮/本机无法取证 | 真实 R2–R6 加密文档、PDF 专用库候选、advisory 历史 |

四者不得互相顶替；`[未验证]` 不得写“已验证/已通过”。

### 0.3 写入边界（产出阶段 vs 任务执行阶段）

| 对象 | 本清单**产出阶段** | 本清单**执行阶段** |
| --- | --- | --- |
| `docs/specs/sc_parser_docs/{spec,design}.md` | **不改** | **任何任务都不得改**；发现冲突只在任务 10 登记 |
| `.codeartsdoer/specs/sc_parser_docs/{spec,design}.md` | **不改** | 不改 |
| `docs/specs/sc_parser/**`（T-09 四件） | **不改** | **任何任务都不得改**（`SC4-E-40`） |
| `docs/todo.md` | **不改** | **仅 10.7** 可改 T-10 第 60 行 |
| 根 `Cargo.toml` | **不改** | **不改**（9 成员 / 21 边不变） |
| `crates/sc-parser/Cargo.toml` + `Cargo.lock` | **不改** | **仅 2.4** 可改（3 条 `=x.y.z`；lock 由 cargo 重算） |
| `crates/sc-parser/src/**` | **不改** | 任务 3–7 新建 27 个 `.rs` + 改 5 个既有文件（`api/stats/pipeline/lib/internal mod/rules`） |
| `crates/sc-parser/tests/**` | **不改** | 任务 9 新建 6 个 `.rs` + 改 `tests/support/mod.rs`（加 1 行 `pub mod docsfix;`） |
| `fixtures/docs/**` | **不改**（不存在） | **仅任务 8** 新建（须在 2.2 的 L6 扩后缀之后） |
| `scripts/fixtures_docs/*.py` | **不改** | **仅任务 8.1** 新建（标准库生成脚本；落点见 `DV-2`） |
| `scripts/scverify/contracts.py` | **不改** | **仅 2.2**（L6 后缀 3 项）与 **2.4**（白名单 7 条）可改 |
| `deny.toml` | **不改** | **不改**（8 项 allow 已覆盖 8 个新包） |
| `.github/workflows/ci.yml` | **不改** | **不改**（第 15 步已覆盖；见 0.1 口径 2） |
| `docs/specs/sc_parser_docs/report.md` | **不创建** | **仅任务 10.6** 创建（不建镜像） |

### 0.4 待裁决 / 偏差登记（DV-1…DV-9，**不静默改 design**）

| 编号 | 现象（证据） | 默认口径（本清单按此执行） | 若否决的影响 |
| --- | --- | --- | --- |
| **DV-1**（P0） | L6 已落盘但后缀仅 `.html/.json/.md/.bin/.txt`（H-7）；T-10 需 `.pdf/.docx/.doc` | **2.2 扩 3 项** `.pdf/.docx/.doc`，只加数据不改判定；扩前 `layer_of(...pdf)` 归 L6 但后缀不允许 | 不扩则 `HYGIENE` 8→7，任务 8 无法提交 fixture |
| **DV-2**（P0） | design §2.7.1 要求 `fixtures/docs/gen/*.py`；但 `check_repo_hygiene.py:179-186` 的 `I-3 all_in=tool_layer` 只允许 `scripts/` 下的 `.py`，放 `fixtures/` 会变 `all_in=violated` | **生成脚本放 `scripts/fixtures_docs/{make_pdf,make_docx,make_md}.py`**（L2，标准库）；`fixtures/docs/gen/README.md`（`.md`，L6）只放说明与 sha256 基线 | 若坚持 design 路径：须改 `check_repo_hygiene.py` 的 I-3 判定（属门禁变更，需另行裁决） |
| **DV-3**（P1） | design §2.8.2 断言表出现 `sc4_nf_truncate32`，但 40 例清单无此名（第 1805 行 vs 第 1767 行） | **不新增第 41 例**：`detail ≤33` 断言并入 `sc4_nf_zero_network_write_model` | 若单列则该用例为第 41 个，`--list` 变 156，违反 40/155 口径 |
| **DV-4**（P1） | design §1.1.3 G8 写“本设计给 **38**”，§2.8.2 清单为 **40** | **以 40 为唯一登记口径**（entry5/pdf11/docx11/md9/nf4） | 按 38 则 `--list` 153，与用户口径 155 不符 |
| **DV-5**（P1） | design §2.10.2 回滚表只有 **7 步**；用户口径要求 **12 步** | 任务 10.7 细化为 **12 个原子回滚点**（不改 design，仅在任务层展开） | 若必须与 design 逐行对应，则保留 7 步，回滚颗粒度变粗 |
| **DV-6**（P2） | design §2.1.4 写“`src` 行数上限合计 3,613 → ≤7,500（27 文件上界之和 7,460）”，列头易被读成总体上限 | 验收定义为：**新增 27 文件上界和 7,460 ≤7,500**；`api.rs` 单文件 **≤640**；**不把 3,613 与 7,460 相加** | 若按总体 ≤7,500，则 27 文件上限必须压到 3,887，与清单冲突 |
| **DV-7**（P0） | design §2.8.1 写“内联单测约 **60**”，但 §2.8.1 计数表与用户口径均为 `--list=155=115+40`；新增 60 个 `#[test]` 会使 `--list=215` | **T-10 不新增任何 `src` 内联 `#[test]`**；`grep -rn '#\[test\]' src \| wc -l` 保持 **86**；单元级断言写成集成用例内的私有辅助函数 | 若保留 60 内联，`--list` 与 `SC4-A-01` 计数全部失效 |
| **DV-8**（P1） | design §2.8.4 要求首个 canary `test_canary_document_smoke`，但它不在 40 例内，会使 `--list=156` | **不建额外 canary**；骨架期用 `cargo test -p sc-parser --lib`（86 passed）证明 T-09 未破；首个文档 smoke 由 40 例中的 `sc4_entry_md_dispatch` 承担 | 若必须 canary，则 40 例口径改为“40+1”，`--list` 变 156 |
| **DV-9**（P1） | `sc4_pdf_encrypted_empty_password` 同时承担 KAT 与解析断言；但 KAT 要求“接入解密前通过”（4.6 早于 4.7/4.8） | 4.6 先建该用例的 **KAT-only 阶段版**（临时 `#[ignore]`，`--ignored` 跑 KAT）；**9.4 必须移除 `#[ignore]` 并补齐解析断言**；最终 40 数不变、ignore 只剩 `sc4_nf_perf_budget` 1 个 | 若不允许阶段版，则 KAT 无法在解密接入前取得运行证据 |

> 以上 9 条均**只登记、不回写** `spec.md`/`design.md`。DV-1/DV-2/DV-7 若被否决，任务 2、8、9 的顺序与计数需整体重排。
>
> **裁决记录（用户 2026-11-21）**：`DV-2`、`DV-7`、`DV-8` **均按上述默认口径执行**；`DV-1/3/4/5/6/9` 自始按默认写死。任务 2/8/9 的顺序与计数不变（40 例 / `--list=155` / `src` 内联 86）。

### 0.5 任务总览

| 组 | 主任务 | 子任务数 | 覆盖文件 | 一句话目标 |
| --- | --- | --- | --- | --- |
| A 依赖探针 | 1 | 5 | 0（临时 crate，仓库零变更） | 钉住 3 库版本/K/许可/MSRV，或明确“未验证” |
| B 依赖与门禁 | 2 | 7 | 改 `crates/sc-parser/Cargo.toml`、`Cargo.lock`、`contracts.py`（L6 3 项 + 白名单 7 条） | `external=60 whitelisted=59 unlisted=0 stale=0`，deny 绿 |
| C 契约与骨架 | 3 | 8 | 新增 6 `src`，改 6 既有文件 | 入口 12 行、分派可编译、T-09 86 内联不变 |
| D PDF 对象/流/加密 | 4 | 9 | 新增 `pdf/{lexer,object,stream}.rs` | KAT 先行通过；加密两态 fail-closed |
| E PDF 字体/内容/版式 | 5 | 8 | 新增 `pdf/{page,font,content,layout,scan,meta}.rs` + `pdf/mod.rs` | 双栏/页眉页脚/跨页/扫描件可判 |
| F DOCX | 6 | 7 | 新增 `zip.rs` + `docx/*`（7 文件） | 标题 1..6、列表/表格/脚注/alt/噪声 |
| G Markdown | 7 | 6 | 新增 `markdown/*`（3 文件） | 九组语法 + HTML 安全边界 |
| H fixtures/docs | 8 | 9 | `fixtures/docs/**`（21 文件）+ `scripts/fixtures_docs/*.py`（3 文件） | RT-03 四类样例 + 加密/edge + 金标 |
| I 集成测试 | 9 | 9 | 新增 6 `tests/*.rs`，改 `tests/support/mod.rs` | 40 例 + `--list` 155 + T-09/RT-01 回归 |
| J 校验与报告 | 10 | 7 | 新建 `report.md`，改 `todo.md` 第 60 行 | 12 项验收 + 隔离 + 12 步回滚 |
| **合计** | **10** | **75** | **33 新增 `.rs` + 21 fixture + 3 生成脚本 + 1 报告** | — |

**关键依赖链**

```text
1 ─► 2.1 ─► 2.2 ─► 2.3 ─► 2.4 ─► 2.5 ─► 2.6 ─► 2.7
                                              │
3.1 ─► 3.2 ─► 3.3 ─► 3.4 ─► 3.5 ─► 3.6 ─► 3.7 ─► 3.8
                                              │
4.1 ─► 4.2 ─► 4.3 ─► 4.4 ─► 4.5 ─► 4.6(KAT) ─► 4.7 ─► 4.8 ─► 4.9
                                              │
5.1 … 5.8 ─► 6.1 … 6.7 ─► 7.1 … 7.6 ─► 8.1 … 8.9 ─► 9.1 … 9.9 ─► 10.1 … 10.7
```

**顺序硬约束**

| 步 | 必须在此顺序 | 若颠倒的后果 |
| --- | --- | --- |
| ① 依赖探针（1） | 最先，只读 | 无法钉版本；估算 K 违反 `SC4-E-44` |
| ② L6 后缀（2.2） | 在 8.1 建 fixture 之前 | `check_file_whitelist` 立即红（`violations>0`） |
| ③ 白名单 mutation（2.3） | 在 2.4 之前 | 红窗口无法区分“数据错”与“判定错” |
| ④ 依赖 + 白名单（2.4） | 同一提交；在 3.x `use` 之前 | `unlisted>0` 或 `stale>0` |
| ⑤ 契约扩展（3.2–3.4） | 在 4–7 之前 | 模块无处落 `Stats`/`WarningCode` |
| ⑥ KAT（4.6） | 在 4.7/4.8 解密接入之前 | 解密正确性无法归因 |
| ⑦ PDF/DOCX/MD 解析（4–7） | 在 8/9 之前 | 用例只能全内联，RT-03 不成立 |
| ⑧ fixture（8） | 在 9.2–9.9 之前 | 金标无法生成，`SC4-A-03…A-10` 未开始 |
| ⑨ 集成测试（9） | 在 10 之前 | 验收无证据 |
| ⑩ 报告（10） | 最后 | 数字无出处 |

**通用探针（仓库根执行，后文直接引用）**

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `RSCOUNT` | `find crates -name '*.rs' \| wc -l` | 最终 **97** |
| `LIBLINE` | `wc -l crates/sc-parser/src/lib.rs` | **12**（≤15） |
| `INLINE` | `grep -rn '#\[test\]' crates/sc-parser/src \| wc -l` | **86**（不变，DV-7） |
| `DEPS` | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`external=60 whitelisted=59 unlisted=0 stale=0` |
| `HYGIENE` | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`I-1 rust_sources=97`；`violations=0` |
| `CIC` | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0` |
| `UNIT` | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 41 tests` + `OK`（T-10 不改 scripts 单测） |
| `CHECK` | `cargo check -p sc-parser --all-targets` | exit 0 |
| `CLIPPY` | `cargo clippy -p sc-parser --all-targets -- -D warnings` | exit 0 |
| `FMT` | `cargo fmt --all -- --check` | exit 0 |
| `TESTP` | `cargo test -p sc-parser` | `149 passed; 0 failed; 6 ignored`（预期，实测回填） |
| `LIST` | `cargo test -p sc-parser -- --list` | `155` 行 `: test`；其中 `sc4_` **40**、其余（T-09）**115** |
| `DENY` | `cargo deny --offline check` | exit 0；四段 `ok` |
| `TREE` | `cargo tree -p sc-parser --edges normal --prefix none \| sort -u` | `sc-core` + `scraper` + 3 直接 + 7 新增 |
| `SHA(f)` | `shasum -a 256 <f>` | 与登记值逐字比对 |

**0.1 关键文件 sha256 基线（回滚与隔离核对用）**

| 文件 | sha256 |
| --- | --- |
| `docs/specs/sc_parser_docs/spec.md` | `b08a05d10b872ab9acd646e717dc1a3ef25de127824fb9db95d137789e5f9b12` |
| `docs/specs/sc_parser_docs/design.md` | `203bca932a5bccb78a879bd6f36937d31097148a7e83b715ae2df4e8a304d9f1` |
| `docs/specs/sc_parser/spec.md`（T-09，只读） | `55171745ba9e6c225edfeab9190dd96d6292c20712d6d73a56fcd1284a9ae17c` |
| `docs/specs/sc_parser/design.md`（T-09，只读） | `c036114ca6a87d9141e1daefb2cfa0ff6452472cbf492eed4882ebcafc2cdc2e` |
| `docs/specs/sc_parser/tasks.md`（T-09，只读） | `6dadbdaf2cca322b630377fc03cb963f100d055cfca40b4635c0070dc82cbef6` |

> 回滚前须用 `shasum -a 256` 重算 T-09 三件全值并写入任务 10.3 的证据表；**不得**用缩写冒充全值。

---

## 1. 依赖探针与钉版（`SC4-E-44`、`SC4-Q-13`）

**目标**：把“3 个直接依赖的版本、传递闭包 K、许可证、MSRV、feature 面”从设计登记变成**本机可重放的事实**；仓库**零变更**。
**组内依赖**：1.1 → 1.2 → 1.3 → 1.4 → 1.5。**组外前置**：无。
**组级验收**：决议单五项齐全（`pulldown-cmark=0.13.0` / `quick-xml=0.37.5` / `flate2=1.1.1` / `K=7` / `license` 集合 / `msrv ≤1.89`）；`git status --short` 对仓库零变更；`DENY` 在未加依赖时仍 exit 0。
**禁止**：本组任何子任务都不得执行会写清单的 `cargo add`；只允许 `--dry-run` 或 `/tmp` 临时 crate。

### 1.1 复刻离线闭包探针（10 包 / 净新增 7）
- [ ] 在 `/tmp` 临时 crate 中离线解析 3 依赖，打印三方包数与名单
  - **目标**：得到 `third_party_count=10` 与净新增 7 名单，证明 K=7 不是估算。
  - **文件**：无（`$TMPDIR` 一次性目录；用完删除）。
  - **验收 `[本机]`**：
    ```bash
    tmp=$(mktemp -d) && cd "$tmp" && cargo new probe --lib >/dev/null
    # probe/Cargo.toml 写：pulldown-cmark=0.13.0(default-features=false)、quick-xml=0.37.5(default-features=false)、flate2=1.1.1
    cargo metadata --offline --format-version 1 > meta.json
    python3 -B -c 'import json;m=json.load(open("meta.json"));n=sorted(p["name"] for p in m["packages"] if not p["name"].startswith("probe"));print("third_party_count=",len(n));print(n)'
    ```
    → `third_party_count=10`；名单 = `adler2, bitflags, cfg-if, crc32fast, flate2, memchr, miniz_oxide, pulldown-cmark, quick-xml, unicase`；净新增（去掉 `bitflags/memchr/cfg-if`）= **7**。
  - **条款**：`SC4-E-44`；design §2.4.2 F-19/F-20。
  - **回滚**：`rm -rf "$tmp"`；`git status --short` 无输出。

### 1.2 三库版本 / 许可证 / MSRV / unsafe 面逐条取证
- [ ] 逐包打印 `version/license/rust_version`，并核对 `forbid(unsafe_code)`
  - **目标**：四证齐全，且 `msrv ≤ 1.89`。
  - **文件**：无（读取 `~/.cargo/registry/src/*/{pulldown-cmark-0.13.0,quick-xml-0.37.5,flate2-1.1.1}`）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import json;m=json.load(open("meta.json"));
    for p in m["packages"]:
        if p["name"] in {"pulldown-cmark","quick-xml","flate2","unicase","adler2","crc32fast","miniz_oxide"}:
            print(p["name"],p["version"],repr(p.get("license")),repr(p.get("rust_version")))'
    grep -n 'forbid(unsafe_code)' ~/.cargo/registry/src/*/pulldown-cmark-0.13.0/src/lib.rs
    grep -n 'forbid(unsafe_code)' ~/.cargo/registry/src/*/quick-xml-0.37.5/src/lib.rs
    ```
    → `pulldown-cmark 0.13.0 MIT 1.71.1`；`quick-xml 0.37.5 MIT 1.56`；`flate2 1.1.1 "MIT OR Apache-2.0" 1.67.0`；`unicase 2.8.1`/`crc32fast 1.4.2`/`adler2 2.0.0`/`miniz_oxide 0.8.8` 版本与许可同 design §2.4.2；两条 `forbid(unsafe_code)` 命中 ≥1。
  - **条款**：`SC4-E-44`；design §2.4.2、§2.4.3。
  - **回滚**：无（只读）。

### 1.3 MSRV 1.89 下的真实编译 canary（feature 面裁决）
- [ ] 在临时 crate 写真实调用并 `cargo check --offline`，确认 `default-features=false` 可用
  - **目标**：把 design 的 V-03“未编译”变成“编译通过 / 明确失败”，并钉住 features。
  - **文件**：无（`$TMPDIR/probe/src/lib.rs`）。
  - **验收 `[本机]`**：
    ```bash
    cd "$tmp/probe" && cargo check --offline
    ```
    → exit 0。若 `pulldown-cmark` 因 `default-features=false` 缺 `pulldown-cmark-escape` 失败，**允许**只启用该 feature（不引入新包）；若仍失败 → 记 `[未验证]` 并转 1.5，不得改仓库。
  - **禁止**：启用 `getopts`、`simd`、`serde`、`encoding_rs`、`tokio`、`libz-sys`。
  - **条款**：`SC4-E-44`、`SC4-R-02`；design §2.4.2 证据表、§2.12.2 V-03。
  - **回滚**：`rm -rf "$tmp"`。

### 1.4 `cargo deny --offline check` 基线复核
- [ ] 在**未加依赖**的仓库上跑 deny，确认工具与 allow 列表可用
  - **目标**：建立“加依赖前”的绿基线，后续红即可归因于新包。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`DENY` → exit 0；输出含 `advisories ok`、`bans ok`、`licenses ok`、`sources ok`；仅 `license-not-encountered` 警告（T-09 口径）。若 `cargo-deny` 不在 PATH → 记 `[仅 CI]`，不得写“已通过”。
  - **条款**：`SC4-E-44`、`SC4-R-01`；design §2.4.4。
  - **回滚**：无。

### 1.5 决议单与未验证项（唯一取值来源）
- [ ] 产出五项决议单，并列出仍未验证的候选与探针
  - **目标**：后续 2.4 只能引用本单，不得另行估算。
  - **文件**：无（内容进任务 10.6 报告草稿）。
  - **验收 `[手工]`**：决议单含且仅含：`pulldown-cmark=0.13.0`、`quick-xml=0.37.5`、`flate2=1.1.1`、`transitive_new=7`、`msrv_max=1.71.1 (≤1.89)`、`license_set={MIT, MIT OR Apache-2.0, MIT OR Zlib OR Apache-2.0, 0BSD OR MIT OR Apache-2.0}`；`grep -nE '约|估计|预计|大概' 决议单` → **0**。
  - **验收 `[未验证]`**：`pdf-extract/lopdf/docx-rs/zip/roxmltree/comrak/markdown` 的版本/K/许可/MSRV 记“未验证”，附探针 `cargo add --dry-run <crate> -p sc-parser`、`cargo metadata`、`cargo tree`；`cargo audit`/advisory 历史记“未验证”。
  - **条款**：`SC4-E-44`、`SC4-Q-13`；design §2.4.1、§2.12.2 V-01/V-02/V-12。
  - **回滚**：无（文档）。

---

## 2. 依赖落地与门禁（`SC4-E-44`、`SC4-A-12`、`SC4-R-01/02/09/10`）

**目标**：在一次提交内完成“3 依赖 + 7 白名单 + L6 后缀 3 项”，使 `external=60 whitelisted=59 unlisted=0 stale=0` 且 `HYGIENE`/`CIC` 仍绿。
**组内依赖**：2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 2.6 → 2.7。**组外前置**：任务 1 的决议单。
**组级验收**：`DEPS` 9/9；`DENY` exit 0；`HYGIENE` 8/8；`CIC` 7/7；`git diff` 只含 `Cargo.toml`/`Cargo.lock`/`contracts.py`。

### 2.1 落地前三基线确认
- [ ] 记录白名单 54 条、`external=53`、L6 5 项后缀，作为改动前快照
  - **目标**：让 2.2/2.4 的增量可逐条对照。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;print("whitelist=",len(c.EXTERNAL_DEPENDENCY_WHITELIST));print("L6=",[r for r in c.LANGUAGE_LAYER_RULES if r.layer_id=="L6"][0].allowed_source_suffixes)'
    DEPS
    ```
    → `whitelist=54`；`L6=('.html','.json','.md','.bin','.txt')`；`external=53 whitelisted=52 unlisted=0 stale=0`。
  - **条款**：`SC4-E-44`；design §2.4.4 F-11。
  - **回滚**：无。

### 2.2 L6 后缀扩 3 项（`DV-1`，**fixture 前强制**）
- [ ] 在 `LANGUAGE_LAYER_RULES` 的 L6 追加 `.pdf/.docx/.doc`，判定逻辑不动
  - **目标**：让 `fixtures/docs/**` 的三类后缀获得合法层，L1–L5 逐字段不变。
  - **文件**：`scripts/scverify/contracts.py`（仅 L6 的 `allowed_source_suffixes`）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify.scan import layer_of
    for p in ["fixtures/docs/rt03/paper_two_column.pdf","fixtures/docs/rt03/course_notes.docx","fixtures/docs/edge/legacy.doc","fixtures/docs/x.yml"]:
        r=layer_of(p);print(p,"->",r.layer_id if r else None, (".pdf" in r.allowed_source_suffixes) if r else None)'
    ```
    → 前三条 `L6 True`；`x.yml` → `None`（负向）。`HYGIENE` → `passed=8 failed=0`（fixture 未建，files 不变）；`UNIT` → `Ran 41`。
  - **验收 `[手工]`**：`git diff scripts/scverify/contracts.py` 只含 3 个后缀字面量，**无判定分支改动**；L1–L5 的 `repr` sha256 改前后相同。
  - **条款**：`SC4-R-10`；design §1.2.3、§2.7.1；`DV-1`。
  - **回滚**：删除 3 个后缀（回到 5 项）；`HYGIENE` 仍 8/8。

### 2.3 白名单 mutation 负向（unlisted / stale）
- [ ] 临时删 1 条白名单 → `unlisted=1` 红；还原后再临时留条不删依赖 → `stale=1` 红
  - **目标**：证明双向差集确实在守，而不是文档声称。
  - **文件**：`scripts/scverify/contracts.py`（临时改，立即还原）。
  - **验收 `[本机]`**：第一次 `DEPS` → `failed>0` 且含 `unlisted=1`；第二次（恢复依赖前）→ 含 `stale=1`；最终还原 → `unlisted=0 stale=0 passed=9`；`git diff --stat` 无残留。
  - **条款**：`SC4-E-44`；design §2.4.4 步 3、`SC4-R-09`。
  - **回滚**：立即还原；失败按 2.4 回滚。

### 2.4 同一提交写 3 依赖 + 7 条白名单（**唯一允许改依赖清单的任务**）
- [ ] `crates/sc-parser/Cargo.toml` 追加 3 条精确版本；`contracts.py` 追加 7 条 `owner_task="T-10"`
  - **目标**：依赖与白名单同时生效，提交时刻 `unlisted=0 stale=0`。
  - **文件**：`crates/sc-parser/Cargo.toml`、`Cargo.lock`（cargo 重算）、`scripts/scverify/contracts.py`。
  - **落地写法**（`[dependencies]`，**不得**写 `[dev-dependencies]`）：
    ```toml
    pulldown-cmark = { version = "=0.13.0", default-features = false }
    quick-xml = { version = "=0.37.5", default-features = false }
    flate2 = "=1.1.1"
    ```
  - **白名单 7 条**（`name/version/license/owner_task/kind`）：
    | name | version | license | kind |
    | --- | --- | --- | --- |
    | `pulldown-cmark` | `=0.13.0` | `MIT` | `direct` |
    | `quick-xml` | `=0.37.5` | `MIT` | `direct` |
    | `flate2` | `=1.1.1` | `MIT OR Apache-2.0` | `direct` |
    | `unicase` | `2.8.1` | `MIT OR Apache-2.0` | `transitive` |
    | `adler2` | `2.0.0` | `0BSD OR MIT OR Apache-2.0` | `transitive` |
    | `crc32fast` | `1.4.2` | `MIT OR Apache-2.0` | `transitive` |
    | `miniz_oxide` | `0.8.8` | `MIT OR Zlib OR Apache-2.0` | `transitive` |
  - **验收 `[本机]`**：`DEPS` → `passed=9 failed=0`，`packages=69 external=60 whitelisted=59 unlisted=0 stale=0`（`packages=69` 为预期值，实测回填）；`python3 -B -c` 解析 lock → `lock_packages=69`；`grep -c 'T-10' scripts/scverify/contracts.py` ≥ **7**；`grep -c 'T-10' crates/sc-parser/Cargo.toml` → **0**（`owner_task` 只在白名单）。
  - **边界**：版本必须 `=` 精确；根 `Cargo.toml` 不动；`deny.toml` 不动；`scraper` 保留。
  - **条款**：`SC4-E-44`、`SC4-A-12`、`SC4-R-01/02/09`；design §2.4.4 步 4。
  - **回滚**：删 3 依赖行 + 7 白名单条 + `git checkout -- Cargo.lock`；复跑 `DEPS` 回 `external=53`。

### 2.5 依赖闭包与 lock 复核
- [ ] 逐条比对 `cargo metadata` 与白名单，确认 7 条净新增无多余包
  - **目标**：防止 `default-features` 意外拉入 `serde/getopts/libz-sys`。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    TREE | grep -E 'pulldown-cmark|quick-xml|flate2|unicase|adler2|crc32fast|miniz_oxide|cfg-if|bitflags|memchr'
    TREE | grep -E 'getopts|serde|encoding_rs|tokio|libz-sys|simd' || echo "feature_hits=0"
    ```
    → 10 个白名单包各 1 行；`feature_hits=0`。`python3 -B -c` 比对 `metadata` 的三方 name 集合与白名单 name 集合 → 差集为空。
  - **条款**：`SC4-E-44`；design §2.4.3 推荐组合、§2.4.4。
  - **回滚**：按 2.4 回滚。

### 2.6 门禁复核（deny + deps + hygiene + cic）
- [ ] 四道门禁全绿，并记录 `Cargo.lock` 新 sha256
  - **目标**：证明依赖增量是“已解释的跨规格后果”。
  - **文件**：无（证据进 10.6）。
  - **验收 `[本机]`**：`DENY` exit 0（四段 ok）；`DEPS` 9/9；`HYGIENE` 8/8；`CIC` 7/7；`UNIT` `Ran 41`；`SHA(Cargo.lock)` 登记。
  - **验收 `[手工]`**：并列表四行 T-06(9/0/—)、T-07(9/0/—)、T-08(11/2/2)、T-09(62/53/52)、T-10(69/60/59)；`—` 不回填 0。
  - **条款**：`SC4-E-44`、`SC4-A-12`；design §1.2.3、§2.4.4。
  - **回滚**：无（文档）。

### 2.7 依赖回滚演练（顺序陷阱写死）
- [ ] 用一次“加 1 条假白名单 → 再删依赖”演练，证明顺序颠倒必红；立即还原
  - **目标**：把回滚手册的“先删依赖再删白名单会 `stale>0`”变成可复现事实。
  - **文件**：`contracts.py`（临时），`Cargo.toml`（临时注释 1 依赖）；演练后完全还原。
  - **验收 `[本机]`**：
    1. 先删 `Cargo.toml` 的 `flate2` → `DEPS` 含 `stale=3`（`flate2/crc32fast/miniz_oxide/adler2` 中未出现的条目）；
    2. 再补删白名单 → 回 `stale=0`，但此时 `external=57`；
    3. `git checkout -- Cargo.toml Cargo.lock scripts/scverify/contracts.py` → `DEPS` 回 `external=60 unlisted=0 stale=0`。
    → 结论写死：**依赖与白名单必须同提交增删**；“先删依赖、后删白名单”的中间态为 `stale>0`（7 条场景 `stale=7`，单条场景即 T-09 的 `stale=1`）。
  - **条款**：`SC4-R-09`；design §2.10.2 步 3/4。
  - **回滚**：`git checkout` 三文件；`DEPS` 9/9。

---

## 3. 契约扩展与骨架（`SC4-E-07…11`、`SC4-E-38/39/40/43/45`）

**目标**：先立契约与结构，再填算法；骨架期**可编译、可格式化**，且 T-09 的 86 内联用例与 115 `--list` 不动。
**组内依赖**：3.1 → 3.2 → 3.3 → 3.4 → 3.5 → 3.6 → 3.7 → 3.8。**组外前置**：2.4（依赖已就位）。
**组级验收**：`CHECK`/`FMT`/`CLIPPY` 全 0；`LIBLINE=12`；`RSCOUNT` 在 3.8 后为 70（64 + 6）；`INLINE=86`；`LIST` 仍 115（40 例尚未建）。

### 3.1 `api_documents.rs`：3 个公共类型
- [ ] 建 `src/api_documents.rs`：`OutputFormat`（4 变体）/`ScanStats`/`DocumentStats` + `///` 四问
  - **目标**：把 T-10 独立类型移出 `api.rs`，控制单文件行数（U-07）。
  - **文件**：`crates/sc-parser/src/api_documents.rs`（≤220 行）。
  - **验收 `[本机]`**：`cargo check -p sc-parser` exit 0；`grep -c 'pub enum OutputFormat\|pub struct ScanStats\|pub struct DocumentStats'` = 3；`grep -c '///'` ≥ 12；`grep -nE 'unsafe|std::net|std::fs'` → 0。
  - **验收 `[手工]`**：每个 `pub` 项写明“副作用/幂等/失败部分输出/全局状态”四问；`OutputFormat` 不设 `#[non_exhaustive]`（design E-7）。
  - **条款**：`SC4-E-10`、`SC4-E-39`；design §2.2.2 E-7、§2.3.2。
  - **回滚**：删文件（`CHECK` 因 `lib.rs` 未引用尚不红；3.5 后才引用）。

### 3.2 `api.rs` 契约扩展（+9 选项 / +4 统计 / +12 告警 / +6 剥离原因）
- [ ] 扩展 `ParseOptions`/`Stats`/`WarningCode`/`StripReason`；`ParseRequest`/`FailureCode` **零改动**
  - **目标**：满足 `SC4-E-07/10/17/43/45`，且不改 T-09 既有字段语义。
  - **文件**：`crates/sc-parser/src/api.rs`（**≤640**，当前 506）。
  - **验收 `[本机]`**：
    ```bash
    grep -c 'pub max_pdf_pages\|pub max_chars_per_page\|pub min_text_layer_chars_per_page\|pub min_text_coverage\|pub max_docx_uncompressed_bytes\|pub max_docx_compression_ratio\|pub max_docx_entries\|pub enable_md_front_matter\|pub format_hint' src/api.rs   # 9
    grep -c 'pub format\|pub page_count\|pub scan\|pub docx_uncompressed_bytes' src/api.rs   # 4
    grep -c 'FormatDeclarationMismatch\|UnsupportedFormat\|EncryptedDocument\|CorruptDocument\|EmptyDocument\|ScannedPdf\|UnmappedGlyph\|RunningHeader\|RunningFooter\|PageNumber\|UnclosedFence\|TableColumnMismatch' src/api.rs  # 12
    wc -l src/api.rs   # ≤640
    ```
    → 9 / 4 / 12；`cargo test -p sc-parser api::` → **4 passed**（T-09 四例全绿，未新增）；`test_contract_version_is_one` 仍通过（`CONTRACT_VERSION=1`）。
  - **验收 `[手工]`**：`ParseRequest` 6 处构造点零改（F-13）；`FailureCode` 仍 9 变体；`Stats` 新字段默认 `Html/0/None/None`。
  - **条款**：`SC4-E-07`、`SC4-E-10`、`SC4-E-45`、`SC4-D-02/19/20`；design §2.2.2 E-2/E-4/E-5。
  - **回滚**：`git checkout -- src/api.rs`（回 506 行；T-09 四例仍绿）。

### 3.3 `rules.rs`：文档阈值与形态词集中登记
- [ ] 追加 `DOC_LIMITS`、`COVERAGE_BP_SCALE=10_000`、`PAGE_NUMBER_FORMS`；扩 `DECORATIVE_ALT`
  - **目标**：所有文档阈值只在一处，PDF/DOCX/MD 模块只读。
  - **文件**：`crates/sc-parser/src/rules.rs`（≤420 行）。
  - **验收 `[本机]`**：`grep -c 'pub const DOC_LIMITS\|pub const COVERAGE_BP_SCALE\|pub const PAGE_NUMBER_FORMS'` = 3；`grep -nE 'https?://|\.(com|cn|org|net|io|dev)\b'` → 0；`DECORATIVE_ALT` 含 `image/photo/picture/graphic/图片/配图/icon/logo`（`grep -c` ≥ 8）。
  - **条款**：`SC4-E-26`、`SC4-E-42`；design §2.2.2 E-6、§2.1.7。
  - **回滚**：`git checkout -- src/rules.rs`。

### 3.4 `stats.rs` 单构造点 +4 字段
- [ ] 在唯一 `Stats { … }` 字面量补 4 字段；T-09 路径固定 `Html/0/None/None`
  - **目标**：不触任何 T-09 断言（F-15）。
  - **文件**：`crates/sc-parser/src/internal/stats.rs`（≤200 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser stats::` → **3 passed**（T-09 三例不变）；`grep -c 'Stats {' src/internal/stats.rs` = 1；`grep -n 'format: OutputFormat::Html'` ≥1；`grep -n 'page_count: 0\|scan: None\|docx_uncompressed_bytes: None'` ≥3。
  - **条款**：`SC4-E-10`、`SC4-D-18`；design §2.3.2、F-15。
  - **回滚**：`git checkout -- src/internal/stats.rs`。

### 3.5 入口与模块声明（12 行 / 15 行）
- [ ] `lib.rs` 追加 `pub mod api_documents;`；`internal/mod.rs` 追加 `documents`/`format`
  - **目标**：入口 ≤15 且无 `pub use`；模块声明集中。
  - **文件**：`src/lib.rs`（11→12）、`src/internal/mod.rs`（13→15）。
  - **验收 `[本机]`**：`LIBLINE=12`；`grep -c 'pub use' src/lib.rs` = 0；`grep -nE '^\s*(struct|enum|impl|trait|use|const|static) ' src/lib.rs` = 0；`HYGIENE` 的 `check_skeleton_size` → `entries=9 checked=8 violations=0`。
  - **条款**：`SC4-E-40`；design §2.1.4 R-1。
  - **回滚**：`git checkout -- src/lib.rs src/internal/mod.rs`。

### 3.6 `format.rs`：嗅探与分派矩阵
- [ ] 建 `internal/format.rs`：`%PDF-` / `PK`+必需件 / 文本特征 / OLE / 未知；魔数优先
  - **目标**：`SC4-E-08/09` 的可执行形态；只看前 4 KiB，不解析格式。
  - **文件**：`crates/sc-parser/src/internal/format.rs`（≤200 行）。
  - **验收 `[本机]`**：
    ```bash
    grep -n 'b"%PDF-"\|x03\|x05\|x06\|x07\|D0CF11E0' src/internal/format.rs
    grep -n 'content_type\|format_hint' src/internal/format.rs
    ```
    → 魔数与 OLE 判定各 ≥1；`content_type` 只在冲突告警分支；`format_hint` 不参与最终判定。`cargo check` exit 0。
  - **验收 `[手工]`**：分派矩阵与 design §2.1.5 一致（空→Empty；PDF→Pdf；PK+必需件→Docx；文本特征→Markdown；其余→Unknown）。
  - **条款**：`SC4-E-08`、`SC4-E-09`、`SC4-D-03/04`；design §2.1.5。
  - **回滚**：删文件 + 3.5 的两行声明。

### 3.7 `pipeline.rs` 3 行接入
- [ ] 在 `parse_observed` 的 `validate()` 之后、`decode` 之前插入 `format::dispatch(...)`
  - **目标**：文档分支 `return`，HTML 路径原样。
  - **文件**：`crates/sc-parser/src/pipeline.rs`（≤500 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser --lib` → **86 passed**；`cargo test -p sc-parser` → `110 passed; 5 ignored`（T-09 基线不变）；`git diff --stat src/pipeline.rs` ≤ 8 行。
  - **验收 `[手工]`**：`parse ≡ parse_observed(..., &NullObserver)` 仍成立；HTML 分支不经过 `documents::parse_document`。
  - **条款**：`SC4-E-07`、`SC4-E-11`、`SC4-D-01`；design §2.1.5。
  - **回滚**：`git checkout -- src/pipeline.rs`。

### 3.8 `documents/{mod,emit,confidence,metadata}.rs` 骨架与编排
- [ ] 建 4 文件：`fail()` 汇聚、`BlockDraft`、`emit` 归一、4 特征置信度、三格式元数据兜底
  - **目标**：失败集中、`partial_on_fail=0`、统计装配、置信度阈值。
  - **文件**：`internal/documents/mod.rs`（≤260）、`emit.rs`（≤200）、`confidence.rs`（≤140）、`metadata.rs`（≤180）。
  - **验收 `[本机]`**：`cargo check --all-targets` exit 0；`grep -rn 'panic!\|unimplemented!\|todo!' src/internal/documents/` → **0**；`grep -c 'fn fail' documents/mod.rs` ≥1；`grep -c 'BlockDraft' documents/{mod,emit}.rs` ≥2；`INLINE=86`（未新增内联 `#[test]`）。
  - **验收 `[手工]`**：`ParseFailure` 不含 `blocks/text`；失败路径不构造 `ParseDocument`；`detail` 全走 `text::truncate32`。
  - **条款**：`SC4-E-11`、`SC4-E-38`、`SC4-E-43`、`SC4-D-21`；design §2.6.3、§2.6.6。
  - **回滚**：删 4 文件 + 3.5 的 `documents` 声明；`cargo check` 回红（预期）。

---

## 4. PDF 对象层 / 流 / 加密（`SC4-E-12/17/18/20`、`SC4-R-03/05`）

**目标**：自建最小对象层与标准安全处理器的**空用户密码**解密；**KAT 先行**，任何失败 fail-closed。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4 → 4.5 → **4.6（KAT）** → 4.7 → 4.8 → 4.9。**组外前置**：2.4（`flate2` 已就位）、3.6。
**组级验收**：`cargo check` exit 0；`4.6` 的 KAT 在 `4.7/4.8` 之前取得 `1 passed` 证据；`grep` 无 `unwrap()/expect(/panic!`；`partial_on_fail=0` 由 9.4 复核。

### 4.1 `pdf/lexer.rs`：PDF 词法
- [ ] 实现数字/名字/字符串/十六进制串/数组/字典/引用/操作符的词法
  - **目标**：为对象层提供无 panic 的 token 流；截断输入返回错误而非索引越界。
  - **文件**：`src/internal/documents/pdf/lexer.rs`（≤320 行）。
  - **验收 `[本机]`**：`cargo check` exit 0；`grep -nE '\[[^]]+\]' src/internal/documents/pdf/lexer.rs | grep -v 'cfg(test)'` → 人工确认所有索引前有 `get()`/长度检查；`grep -c 'unwrap()\|expect('` → 0；内联一个 `#[cfg(test)]` 辅助函数（**不得**加 `#[test]`）覆盖 `1 0 R`/`<<>>`/`(a\)b)`。
  - **条款**：`SC4-E-05`、`SC4-E-18`；design §2.1.6 L1。
  - **回滚**：删文件。

### 4.2 `pdf/object.rs`：经典 xref / trailer / `/Prev`
- [ ] 从文件尾找 `startxref`，读 `xref` 表 + `trailer`，按 `/Prev` 链覆盖
  - **目标**：增量更新只取最后定义；xref 损坏时可转恢复模式。
  - **文件**：`pdf/object.rs`（≤660 行，含加密字典与密钥派生）。
  - **验收 `[本机]`**：`grep -n 'startxref\|/Prev\|trailer'` 各 ≥1；`grep -c 'unwrap()\|expect('` → 0；对 `fixtures/docs/rt03/paper_two_column.pdf` 跑 9.3 前的手工探针（`cargo test --test sc4_pdf sc4_pdf_text_single_column` 在 9.3 后）→ 对象表可解析。
  - **条款**：`SC4-E-18`；design §2.1.6 L1。
  - **回滚**：删 `object.rs`（4.4–4.9 一并回滚）。

### 4.3 xref 流 / ObjStm / 恢复模式
- [ ] 解析 `/Type /XRef`（`/W`/`/Index`）与 `/Type /ObjStm`（`/N`/`/First`）；失败时正向扫描 `N G obj`
  - **目标**：覆盖现代 PDF；恢复模式兜底，仍失败 → `corrupt_document`。
  - **文件**：`pdf/object.rs`。
  - **验收 `[本机]`**：`grep -n 'ObjStm\|/XRef\|N G obj\|recover'` 各 ≥1；对象数闸门 `≤ min(max_nodes, 4×页数×16)`；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-18`、`SC4-E-04`；design §2.1.6 L1。
  - **回滚**：回退到 4.2（经典 xref only）。

### 4.4 `/Encrypt` 字典与标准安全处理器识别
- [ ] 解析 `/Encrypt`（间接引用解引用）；仅接受 `/Filter /Standard`，`/V∈{1,2,4,5}`、`/R∈{2..6}`、`/Length∈{40,128,256}`
  - **目标**：不支持组合 → `no_content + encrypted_document`（`detail=encrypted`），不降级读明文。
  - **文件**：`pdf/object.rs`。
  - **验收 `[本机]`**：`grep -n 'Encrypt\|/Standard\|/V\|/R\|/Length'` 各 ≥1；`grep -n 'detail.*encrypted'` ≥1；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-17`、`SC4-D-09`；design §2.1.6「加密子层」步 1–2。
  - **回滚**：回退到 4.3（加密一律失败，仍 fail-closed）。

### 4.5 密钥派生（算法 2 / 2.A / 2.B）
- [ ] 实现 R2/R3/R4 的 MD5 迭代、R5 的 SHA-256、R6 的 hardened hash；密钥只在栈上
  - **目标**：派生结果可被 KAT 与 fixture 双向验证；不写日志、不返回密钥。
  - **文件**：`pdf/object.rs`。
  - **验收 `[本机]`**：`grep -n 'fn derive_key\|MD5\|SHA256\|hardened'` 各 ≥1；`grep -nE 'println!|eprintln!|detail.*(key|/O|/U)'` → 0；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-17`、`SC4-D-09`；design §2.1.6 步 3、硬约束 2/5/6。
  - **回滚**：回退到 4.4。

### 4.6 **KAT 先行**（MD5 / AES-128/256-CBC / RC4 / SHA-256/384/512）
- [ ] 在 `tests/sc4_pdf.rs` 写 `fn assert_crypto_kat()`，由 `sc4_pdf_encrypted_empty_password` 首行调用；**不新增用例数**
  - **目标**：解密接入前先证明原语正确；KAT 只作为该用例的前置断言。
  - **文件**：`tests/sc4_pdf.rs`（≤420 行，4.6 只建该用例骨架）、`pdf/{object,stream}.rs` 的 `pub(crate)` 原语。
  - **KAT 向量（内联常量，`#[cfg(test)]` 之外只读）**：
    | 原语 | 向量 | 期望 |
    | --- | --- | --- |
    | MD5 | `""` / `"abc"` | `d41d8cd98f00b204e9800998ecf8427e` / `900150983cd24fb0d6963f7d28e17f72` |
    | SHA-256 | `"abc"` | `ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad` |
    | SHA-384 | `"abc"` | `cb00753f45a35e8bb5a03d699ac65007272c32ab0eded1631a8b605a43ff5bed8086072ba1e7cc2358baeca134c825a7` |
    | SHA-512 | `"abc"` | `ddaf35a193617abacc417349ae20413112e6fa4e89a97ea20a9eeee64b55d39a2192992a274fc1a836ba3c23a3feebbd454d4423643ce80e2a9ac94fa54ca49f` |
    | AES-128-CBC | key `2b7e151628aed2a6abf7158809cf4f3c` / IV `000102030405060708090a0b0c0d0e0f` / 明文 `6bc1bee22e409f96e93d7e117393172a` | `7649abac8119b246cee98e9b12e9197d` |
    | AES-256-CBC | key `603deb1015ca71be2b73aef0857d77811f352c073b6108d72d9810a30914dff4` / IV `000102030405060708090a0b0c0d0e0f` / 明文 `6bc1bee22e409f96e93d7e117393172a` | `f58c4c04d6e5f1ba779eabfb5f7bfbd6` |
    | RC4 | key `0102030405` | keystream 前 16B `b2396305f03dc027ccc3524a0a1118a8` |
  - **验收 `[本机]`**：`cargo test -p sc-parser --test sc4_pdf sc4_pdf_encrypted_empty_password -- --ignored --exact` → **1 passed**（此阶段仅 KAT；用例临时 `#[ignore]`，见 `DV-9`）；`cargo test -p sc-parser -- --list \| grep -c 'sc4_pdf_encrypted_empty_password'` → **1**；`INLINE=86`。
  - **验收 `[手工]`**：KAT 失败时该用例必须**失败**并打印原语名，不得 `return` 跳过；解密路径不得在 KAT 通过前被 9.4 启用。
  - **条款**：`SC4-E-17`、`SC4-R-05`；design §2.1.6「加密原语 KAT 与密钥卫生」。
  - **回滚**：删 `tests/sc4_pdf.rs`；KAT 常量随 4.7/4.8 一并回滚。

### 4.7 `pdf/stream.rs`：Filter 解码（Flate / ASCIIHex / ASCII85）
- [ ] 实现 `flate2` inflate、ASCIIHexDecode、ASCII85Decode、`/DecodeParms`；未知 Filter 跳过并告警
  - **目标**：单流 ≤16 MiB；解压炸弹在 PDF 侧同样受闸门。
  - **文件**：`pdf/stream.rs`（≤560 行）。
  - **验收 `[本机]`**：`grep -n 'FlateDecode\|ASCIIHexDecode\|ASCII85Decode\|DecodeParms'` 各 ≥1；`grep -c 'unwrap()\|expect('` → 0；`grep -n '16 \* 1024 \* 1024\|MAX_STREAM'` ≥1。
  - **条款**：`SC4-E-04`、`SC4-E-18`；design §2.1.6 L3。
  - **回滚**：删 `stream.rs`（KAT 需要重落）。

### 4.8 解密应用（RC4 / AES-128-CBC / AES-256-CBC，先解密后 Filter）
- [ ] 按 `(obj_num, gen_num)` 派生对象密钥；字符串与流解密；`/Identity` 原样；AES IV 取密文前 16B
  - **目标**：解密输出长度/填充非法 → `corrupt_document`（`detail=decrypt`），不 panic。
  - **文件**：`pdf/stream.rs`、`pdf/object.rs`。
  - **验收 `[本机]`**：`grep -n 'AESV2\|AESV3\|RC4\|Identity\|decrypt'` 各 ≥1；`grep -n 'decrypt.*then.*decode\|先解密'` ≥1；`4.6` KAT 复跑 **1 passed**；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-17`、`SC4-D-09`；design §2.1.6 步 5–6。
  - **回滚**：回退到 4.7（加密仍失败）。

### 4.9 常量时间 `/U` 比较 / 密钥卫生 / fail-closed
- [ ] 用固定长度 XOR 累加比较 `/U`；派生密钥用后覆盖写清零；所有失败 → `no_content + encrypted_document`
  - **目标**：`partial_on_fail=0`；`detail` 恒 `encrypted`；不暴力、不交互、不联网。
  - **文件**：`pdf/object.rs`、`pdf/stream.rs`。
  - **验收 `[本机]`**：
    ```bash
    grep -n 'fn constant_time_eq\|fn ct_eq\|xor' src/internal/documents/pdf/*.rs
    grep -nE '==.*(/U|/O|key)|/U.*==' src/internal/documents/pdf/*.rs || echo "short_circuit_hits=0"
    grep -rnE 'std::net|TcpStream|http://|https://' src/internal/documents/pdf/ || echo "net_hits=0"
    grep -c 'unwrap()\|expect(' src/internal/documents/pdf/*.rs   # 0
    ```
    → `constant_time_eq` ≥1；`short_circuit_hits=0`；`net_hits=0`；`unwrap/expect=0`。
  - **验收 `[手工]`**：`/O`、`/U`、`/OE`、`/UE`、派生密钥、解密中间值不出现在 `detail`/`Warning`/`Stats`；解密前后均过 `max_pdf_pages`/`max_chars_per_page`/`max_output_chars`。
  - **条款**：`SC4-E-17`、`SC4-E-42`、`SC4-E-43`、`SC4-R-05`；design §2.1.6 硬约束 1–6。
  - **回滚**：回退到 4.8（加密路径整体禁用，仍 fail-closed）。

---

## 5. PDF 字体 / 内容 / 版式 / 扫描 / 元数据（`SC4-E-12…20`）

**目标**：把 glyph run 变成“先左后右、页眉页脚剥离、跨页合并”的块序列，并给出扫描件信号。
**组内依赖**：5.1 → 5.2 → 5.3 → 5.4 → 5.5 → 5.6 → 5.7 → 5.8。**组外前置**：4.9。
**组级验收**：`cargo check` 0；`pdf/*` 无 `unwrap/expect`；9.3 的 11 例在任务 9 后全部有落点。

### 5.1 `pdf/page.rs`：页树与继承
- [ ] 遍历 `/Pages`，继承 `/Resources`/`/MediaBox`；`visited` 位集防环；`Count` 仅用于提前拒绝
  - **目标**：实际页数为准；缺页树 → `corrupt_document`；超页数 → `too_large(detail=page_count)`。
  - **文件**：`pdf/page.rs`（≤240 行）。
  - **验收 `[本机]`**：`grep -n 'visited\|MediaBox\|Resources\|Count'` 各 ≥1；`grep -c 'unwrap()\|expect('` → 0；对 `pages_501.pdf`（任务 8.7）在 9.3 跑 → `too_large`。
  - **条款**：`SC4-E-18`、`SC4-E-20`；design §2.1.6 L2。
  - **回滚**：删文件。

### 5.2 `pdf/font.rs`：ToUnicode 与预定义编码
- [ ] 解析 `beginbfchar`/`beginbfrange`（UTF-16BE）；覆盖 WinAnsi/MacRoman/Standard；不可映射计 `unmapped`
  - **目标**：不伪造 `\u{FFFD}`；`unmapped_glyph_count` 可复算。
  - **文件**：`pdf/font.rs`（≤360 行）。
  - **验收 `[本机]`**：`grep -n 'bfchar\|bfrange\|WinAnsi\|MacRoman\|StandardEncoding'` 各 ≥1；`grep -c 'u{FFFD}'` → 0；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-12`、`SC4-R-06`；design §2.1.6 L4。
  - **回滚**：删文件。

### 5.3 `pdf/content.rs`：内容流 → glyph runs
- [ ] 状态机覆盖 `BT/ET/Tf/Td/TD/Tm/T*/TL/Tj/TJ/'/"`；`TJ` 负调整量判词间空格/新行
  - **目标**：保留词间空格与行边界；其他算子忽略（不执行 JS）。
  - **文件**：`pdf/content.rs`（≤380 行）。
  - **验收 `[本机]`**：`grep -c 'BT\|ET\|Tf\|Td\|TJ\|Tj'` ≥ 10；`grep -n 'GlyphRun'` ≥1；`grep -nE 'eval|javascript|exec'` → 0；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-12`、`SC4-E-42`；design §2.1.6 L5。
  - **回滚**：删文件。

### 5.4 `pdf/layout.rs`：行重建与块聚类
- [ ] 同页按 `y` 降序聚类（容差 `0.3×中位字号`），同 `y` 按 `x`；行距 >`1.6×字号` 新块
  - **目标**：整数坐标（千分之一页高），禁 `f32/f64` 排序键；同块行合并为 1 个 `Paragraph`。
  - **文件**：`pdf/layout.rs`（≤460 行）。
  - **验收 `[本机]`**：`grep -n '1000\|median\|0.3\|1.6'` 各 ≥1；`grep -nE 'f32|f64' src/internal/documents/pdf/layout.rs` → **0**（排序键）；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-03`、`SC4-E-12`；design §2.1.6 L6、§2.6.5。
  - **回滚**：回退到 5.3（无块序列）。

### 5.5 双栏判定与通栏先行
- [ ] 64 桶直方图，中部 20%–80% 找最宽空谷；谷宽 ≥4% **且** 两侧各 ≥35% → 2 栏；通栏块（>60%）先输出
  - **目标**：左栏全部 → 右栏全部；`interleave=0`。
  - **文件**：`pdf/layout.rs`。
  - **验收 `[本机]`**：`grep -n '64\|4\|35\|60'` 各 ≥1；`grep -n 'column\|interleave'` ≥2；`cargo test -p sc-parser sc4_pdf_layout_two_column`（9.3 后）→ `order_hits=N/N`、`interleave=0`。
  - **条款**：`SC4-E-13`、`SC4-R-07`；design §2.1.6 L6、D-07。
  - **回滚**：回退到 5.4（单栏 fallback）。

### 5.6 页眉 / 页脚 / 页码剥离
- [ ] 顶部/底部 12% 区域、单行、≤80 字符，且（跨页重复 ≥2 ∨ 页码形态）→ 剥离；`path_summary="p{n}.header"`
  - **目标**：禁止全局删数字；三类 `reason` 各 ≥1；`StripRecord` 不新增字段（U-06）。
  - **文件**：`pdf/layout.rs`。
  - **验收 `[本机]`**：`grep -n 'RunningHeader\|RunningFooter\|PageNumber'` 各 ≥1；`grep -n '12\|80\|p{'` 各 ≥1；`grep -n 'page_number_forms\|PAGE_NUMBER_FORMS'` ≥1。
  - **条款**：`SC4-E-14`、`SC4-D-08`；design §2.1.6 L6、U-06。
  - **回滚**：回退到 5.5（页眉页脚回到正文，9.3 预期红）。

### 5.7 跨页段落合并
- [ ] 上页末块与下页首块同为 `Paragraph`，且（末行无 `。．.!?！？；;` ∨ 下页首字符小写/连接词）→ 合并，插单个空格
  - **目标**：`merged_blocks=1`；标题/列表/代码/表格不合并。
  - **文件**：`pdf/layout.rs`。
  - **验收 `[本机]`**：`grep -n 'merged\|SentenceEnd\|lowercase\|connector'` 各 ≥1；9.3 的 `sc4_pdf_layout_cross_page` → `merged_blocks=1`。
  - **条款**：`SC4-E-15`、`SC4-D-10`；design §2.1.6 L6。
  - **回滚**：回退到 5.6（两页两段）。

### 5.8 `pdf/scan.rs` + `pdf/meta.rs` + `pdf/mod.rs`：扫描件、元数据、上限编排
- [ ] 双阈值扫描判定（`page_chars<20` 或 `coverage_bp<200`）；`/Info>XMP>文件名主干`；页数/字符/输出闸门
  - **目标**：全扫描 → `needs_ocr=true + text 空 + no_content + scanned_pdf`；混合文档成功 + `needs_ocr=true`。
  - **文件**：`pdf/scan.rs`（≤160）、`pdf/meta.rs`（≤220）、`pdf/mod.rs`（≤220）。
  - **验收 `[本机]`**：`grep -n 'needs_ocr\|scanned_page_count\|text_layer_chars\|coverage_bp'` 各 ≥1；`grep -n 'Info\|XMP\|title_missing'` 各 ≥1；`grep -n 'max_pdf_pages\|max_chars_per_page\|max_output_chars'` 各 ≥1；`cargo check` 0。
  - **验收 `[手工]`**：混合文档（部分页扫描）成功返回且 `stats.scan.needs_ocr=true`、`scanned_page_count<page_count`；PDF 只产出 5/7 类块（无 `TableRow`/`Footnote`），在 10.6 如实登记。
  - **条款**：`SC4-E-16`、`SC4-E-19`、`SC4-E-20`、`SC4-D-06`；design §2.1.6 扫描/元数据/上限。
  - **回滚**：删 3 文件；`pdf/mod.rs` 回退到 4.x 的空编排。

---

## 6. DOCX（`SC4-E-21…28`、`SC4-R-04`）

**目标**：自建只读 ZIP + `quick-xml` 事件流；标题 1..6、列表、表格、脚注、alt、噪声排除、包安全。
**组内依赖**：6.1 → 6.2 → 6.3 → 6.4 → 6.5 → 6.6 → 6.7。**组外前置**：2.4（`quick-xml`/`flate2`）、3.8。
**组级验收**：`cargo check` 0；`grep -rn 'quick_xml' src` **只有 `docx/xml.rs` 一处**；`grep -c 'unwrap()\|expect('` = 0。

### 6.1 `documents/zip.rs`：只读 ZIP
- [ ] EOCD（64 KiB 回扫）/中央目录/local header/stored+deflate；不落盘
  - **目标**：只读解压；`method∉{0,8}` → `no_content + unsupported_format`。
  - **文件**：`src/internal/documents/zip.rs`（≤360 行）。
  - **验收 `[本机]`**：`grep -n 'EOCD\|PK\\x05\\x06\|central\|local'` 各 ≥1；`grep -nE 'File::create|OpenOptions|create_dir|tempfile'` → 0；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-06`、`SC4-E-28`、`SC4-D-11`；design §2.1.7 只读 ZIP。
  - **回滚**：删文件。

### 6.2 ZIP 预检 + 解压中复检
- [ ] 中央目录预检 `Σ uncompressed ≤64 MiB`、`ratio ≤100:1`、`entries ≤10,000`；解压累计复检
  - **目标**：伪造 `uncompressed_size` 也在解压中中止；`too_large` 且 `tmp_writes=0`。
  - **文件**：`zip.rs`。
  - **验收 `[本机]`**：`grep -n 'max_docx_uncompressed_bytes\|max_docx_compression_ratio\|max_docx_entries'` 各 ≥1；`grep -n 'checked_add\|accumulated\|running'` ≥1；9.5 的 `sc4_docx_failure_zip_bomb` → `too_large` + `tmp_writes=0`。
  - **条款**：`SC4-E-28`、`SC4-R-04`、`SC4-D-12`；design §2.1.7 限额表。
  - **回滚**：回退到 6.1（无上限，**禁止提交**；仅演练）。

### 6.3 `docx/xml.rs`：唯一 `quick_xml` 点
- [ ] 自有事件 `StartElement/EndElement/Text/EmptyElement`；只留本地名与 `w:val/w:type/r:id`；深度闸门 256
  - **目标**：兄弟模块不 `use quick_xml`；不启用 serde/encoding。
  - **文件**：`docx/xml.rs`（≤240 行）。
  - **验收 `[本机]`**：`grep -rn 'quick_xml' src | wc -l` = **1**（仅此文件）；`grep -n 'local_name\|unescape\|Empty'` 各 ≥1；`grep -n '256\|max_depth'` ≥1；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-21`、`SC4-E-04`；design §2.1.7 XML 事件层。
  - **回滚**：删文件。

### 6.4 `docx/style.rs`：标题层级与列表有序性
- [ ] `styles.xml`/`numbering.xml`；优先级 样式名 > `outlineLvl` > `ilvl`；clamp `1..=6`
  - **目标**：`Heading.level` 序列 `[1,2,3,2,1]`；不产生 0/>6；不猜加粗大字。
  - **文件**：`docx/style.rs`（≤260 行）。
  - **验收 `[本机]`**：`grep -n 'Heading 1\|标题\|outlineLvl\|ilvl\|clamp'` 各 ≥1；`grep -n 'numFmt\|bullet\|decimal'` 各 ≥1；9.5 的 `sc4_docx_heading_levels` → `[1,2,3,2,1]`。
  - **条款**：`SC4-E-22`、`SC4-E-23`、`SC4-D-13`；design §2.1.7 样式与列表。
  - **回滚**：删文件（标题回退为 `Paragraph`，9.5 预期红）。

### 6.5 `docx/body.rs`：正文 / 运行 / 修订 / 隐藏 / 域 / 链接 / alt
- [ ] `w:p`/`w:r/w:t`/`w:br`/`w:tab`/`xml:space`；`w:del` 跳过、`w:ins` 保留文本、`w:vanish` 跳过、批注不读、域代码丢弃、`wp:docPr` alt
  - **目标**：批注/删除修订/页眉页脚命中 0；`insert_kept=1`；`alt_kept=1 alt_dropped=1`。
  - **文件**：`docx/body.rs`（≤380 行）。
  - **验收 `[本机]`**：`grep -n 'w:del\|w:ins\|vanish\|commentReference\|instrText\|docPr'` 各 ≥1；`grep -n 'DECORATIVE_ALT'` ≥1；`grep -c 'unwrap()\|expect('` → 0。
  - **条款**：`SC4-E-21`、`SC4-E-26`、`SC4-E-27`、`SC4-D-14`；design §2.1.7 正文层。
  - **回滚**：回退到 6.4（无正文）。

### 6.6 `docx/table.rs` + `docx/footnote.rs`
- [ ] `w:tr→TableRow`；`gridSpan` 不展开、`vMerge continue` 空串；`cells≤64`/格 ≤4096；脚注按引用顺序 1..N
  - **目标**：3×3 → 3 块×3 格；`cell_dup=0`；2 引用 + 2 定义 → `[1]`/`[2]`。
  - **文件**：`docx/table.rs`（≤200）、`docx/footnote.rs`（≤170）。
  - **验收 `[本机]`**：`grep -n 'gridSpan\|vMerge\|64\|4096'` 各 ≥1；`grep -n 'footnoteReference\|endnotes\|separator'` 各 ≥1；9.5 的 `sc4_docx_table_3x3`/`sc4_docx_footnote_order` 通过。
  - **条款**：`SC4-E-24`、`SC4-E-25`、`SC4-D-13`；design §2.1.7 表格/脚注。
  - **回滚**：删两文件（对应用例预期红）。

### 6.7 `docx/meta.rs` + `docx/mod.rs`：元数据与编排
- [ ] `core.xml` 标题/作者/时间/语言；必需件 `[Content_Types].xml` + `word/document.xml`；缺件/非法 ZIP → `no_content + corrupt_document`
  - **目标**：标题 `core.xml > 首个 Heading > 文件名主干`；`.doc`/OLE → `unsupported_format(detail=ole_container)`。
  - **文件**：`docx/meta.rs`（≤150）、`docx/mod.rs`（≤180）。
  - **验收 `[本机]`**：`grep -n 'core.xml\|dc:title\|dcterms\|language'` 各 ≥1；`grep -n 'Content_Types\|document.xml\|missing_document\|ole_container'` 各 ≥1；`cargo check` 0。
  - **验收 `[手工]`**：`.doc` 与加密 DOCX 的 OLE 容器同口径；DOCX 不做解密（本切片）——在 10.6 登记。
  - **条款**：`SC4-E-28`、`SC4-E-39`；design §2.1.7 元数据/包安全。
  - **回滚**：删两文件；`docx/` 整体回退。

---

## 7. Markdown（`SC4-E-29…37`、`SC4-R-10` 无关；安全面见 `SC4-E-36/42`）

**目标**：`pulldown-cmark 0.13.0` 事件流 → 七类块；HTML 片段剥标签保文本；不渲染、不联网。
**组内依赖**：7.1 → 7.2 → 7.3 → 7.4 → 7.5 → 7.6。**组外前置**：2.4、3.8。
**组级验收**：`cargo check` 0；`grep -rn 'pulldown_cmark' src` **只有 `markdown/mod.rs` 一处**；`grep -nE 'http://|https://|std::net' src/internal/documents/markdown/` → 0。

### 7.1 `markdown/mod.rs`：事件循环、标题、段落
- [ ] 开启 `ENABLE_TABLES/FOOTNOTES/STRIKETHROUGH`；ATX/Setext → `Heading 1..6`；段落软换行折叠、硬换行 `\n`
  - **目标**：`level∈1..=6`；三段 → 3 `Paragraph`；硬换行块含 `\n`。
  - **文件**：`markdown/mod.rs`（≤240 行）。
  - **验收 `[本机]`**：`grep -n 'ENABLE_TABLES\|ENABLE_FOOTNOTES\|ENABLE_STRIKETHROUGH'` 各 ≥1；`grep -n 'HardBreak\|Heading'` 各 ≥1；`grep -rn 'pulldown_cmark' src | wc -l` = 1。
  - **条款**：`SC4-E-29`、`SC4-E-30`、`SC4-D-15`；design §2.1.8 块级映射。
  - **回滚**：删文件。

### 7.2 列表 / 引用 / 围栏代码块
- [ ] `List(ordered)+Item` → `ListItem`；`BlockQuote` 合并为 1 `Quote`；围栏 → `CodeBlock{lang}`；未闭合到文末 + `unclosed_fence`
  - **目标**：嵌套不新增块类型；`lang` 首个词 ≤32；缩进/空行逐字保留。
  - **文件**：`markdown/mod.rs`。
  - **验收 `[本机]`**：`grep -n 'ListItem\|BlockQuote\|CodeBlock\|unclosed_fence'` 各 ≥1；`grep -n '32'` ≥1；9.6 的 `sc4_md_code_fence` → `lang=Some("rust")`。
  - **条款**：`SC4-E-31`、`SC4-E-32`、`SC4-E-33`；design §2.1.8。
  - **回滚**：回退到 7.1。

### 7.3 表格 / 脚注
- [ ] GFM 表格每数据行 → `TableRow`（分隔行不产出）；列数不一致 → `table_column_mismatch`；脚注引用重编 1..N、定义 → `Footnote`
  - **目标**：3×3 → 3 块×3 格；2 引用 + 2 定义 → `[1]`/`[2]`。
  - **文件**：`markdown/mod.rs`。
  - **验收 `[本机]`**：`grep -n 'TableHead\|TableRow\|FootnoteReference\|FootnoteDefinition'` 各 ≥1；`grep -n 'table_column_mismatch'` ≥1；9.6 对应两例通过。
  - **条款**：`SC4-E-34`、`SC4-E-35`；design §2.1.8。
  - **回滚**：回退到 7.2。

### 7.4 `markdown/inline.rs`：链接 / 图片 / 强调 / 行内代码
- [ ] 链接只留文本丢 URL；图片非装饰 alt → 独立 `Paragraph`；`*`/`_`/`~~` 剥离；反引号剥离；自动链接丢弃
  - **目标**：`url_leak=0`；`alt_kept=1 alt_dropped=1`；无标记残留。
  - **文件**：`markdown/inline.rs`（≤280 行）。
  - **验收 `[本机]`**：`grep -n 'Link\|Image\|Strong\|Emphasis\|Strikethrough\|InlineCode'` 各 ≥1；`grep -nE 'http://|https://'` → 0；9.6 的 `sc4_md_link_image` 通过。
  - **条款**：`SC4-E-37`、`SC4-E-42`；design §2.1.8 行内文本化。
  - **回滚**：删文件（7.1 的 `mod inline;` 一并回退）。

### 7.5 `markdown/htmlfrag.rs`：HTML 片段剥离
- [ ] `<script>/<style>/<iframe>/<object>/<embed>` 连内容丢；其余标签跳过保留文本；5 种命名实体 + 数字实体
  - **目标**：`alert(1)` 命中 0；`<b>粗体</b>` → `粗体`；`&amp;` 解码；`net_hits=0`。
  - **文件**：`markdown/htmlfrag.rs`（≤220 行）。
  - **验收 `[本机]`**：`grep -n 'script\|style\|iframe\|object\|embed'` 各 ≥1；`grep -n 'amp\|lt\|gt\|quot\|#'` 各 ≥1；`grep -nE 'std::net|http://|https://'` → 0；9.6 的 `sc4_md_html_script_and_entity` 通过。
  - **条款**：`SC4-E-36`、`SC4-D-16`；design §2.1.8 HTML 片段。
  - **回滚**：删文件（HTML 原文进入正文，9.6 预期红）。

### 7.6 front matter 默认口径（`SC4-D-17`，U-04）
- [ ] `enable_md_front_matter=false` 不识别、原文保留；`true` 不实现，追加 `other(detail=front_matter_unsupported)`
  - **目标**：默认产生 1–3 个噪声 `Paragraph`；不新增第 7 个 `StripReason`。
  - **文件**：`markdown/mod.rs`。
  - **验收 `[本机]`**：`grep -n 'enable_md_front_matter\|front_matter_unsupported'` 各 ≥1；`grep -c 'FrontMatter' src/api.rs` = 0（未新增剥离原因）；8.5 的 `front_matter.md` 解析 → `Paragraph("---")` 等 1–3 块。
  - **条款**：`SC4-E-35`、`SC4-Q-08`、`SC4-D-17`；design §2.1.8 front matter。
  - **回滚**：仅删 `front_matter_unsupported` 告警分支（默认行为不变）。

---

## 8. fixture / docs 建集（`SC4-G-02/G-07`、`SC4-A-03…A-10`）

**目标**：自建 RT-03 四类样例 + 加密/edge + 人工金标；**全部合成，不抓取真实文档**。
**组内依赖**：8.1 → 8.2 → 8.3 → 8.4 → 8.5 → 8.6 → 8.7 → 8.8 → 8.9。**组外前置**：2.2（L6 后缀）、任务 4–7（可解析）。
**组级验收**：`find fixtures/docs -type f \| wc -l` = **21**；`HYGIENE` 8/8；`grep -rnE 'api_key|apiKey|/Users/|/home/' fixtures/docs` → 0；每个样例 ≤ 设定上限，总量 ≤ 2 MiB。

### 8.1 目录、生成脚本与 README（`DV-2`）
- [ ] 建 `scripts/fixtures_docs/{make_pdf,make_docx,make_md}.py`（标准库）与 `fixtures/docs/gen/README.md`
  - **目标**：生成可复现、可审计；**不放** `fixtures/docs/gen/*.py`（避免 I-3 `all_in=violated`）。
  - **文件**：`scripts/fixtures_docs/*.py`（3）、`fixtures/docs/{rt03,edge,expected,gen}/`（目录）、`fixtures/docs/gen/README.md`。
  - **验收 `[本机]`**：`python3 -B -c` 对 3 个脚本 `ast.parse` 成功；`grep -nE 'requests|urllib|socket|http' scripts/fixtures_docs/*.py` → 0；`python3 -B -m unittest discover -s scripts/tests -t scripts` → `Ran 41`（未新增单测）；`HYGIENE` → `I-3 non_rust_sources=19 all_in=tool_layer`（16+3，预期）。
  - **验收 `[手工]`**：README 写明生成命令、sha256 基线、**不可联网**、来源约束（自建合成、非真实受版权文档）。
  - **条款**：`SC4-D-23`、`SC4-G-02/G-07`；design §2.7.1/§2.7.2；`DV-2`。
  - **回滚**：删 3 脚本与 4 目录；`HYGIENE` 回 T-09 基线。

### 8.2 `paper_two_column.pdf`（双栏论文）
- [ ] 合成 2 页：通栏标题+作者 → 左栏 3 段 → 右栏 3 段；页眉 `Journal of ...`、页脚 `- 1 -`；第 2 页跨页段落
  - **目标**：`order_hits=N/N`、`interleave=0`、页眉页脚页码命中 0、`merged_blocks=1`、`title` 与金标相等。
  - **文件**：`fixtures/docs/rt03/paper_two_column.pdf`（≤200 KiB）。
  - **验收 `[本机]`**：`file` 识别 PDF；前 5B `%PDF-`；`python3 -B -c` 统计 `/Type /Page` = 2；`strings` 含 `Journal of` 与跨页锚点；大小 ≤200 KiB。
  - **验收 `[手工]`**：`REVIEW.md` 第 1/2 行签署“左栏末块后无右栏块再回左栏”“页眉/页脚/页码不在 text”。
  - **条款**：`SC4-E-13/14/15/19`、`SC4-A-03/04`；design §2.7.2。
  - **回滚**：删文件（8.8 金标一并作废）。

### 8.3 `scanned.pdf`（扫描件）
- [ ] 合成 3 页，每页 1 个 `/Subtype /Image` XObject（1×1 DeviceRGB，Flate）+ `Do`，**无 `Tj`**
  - **目标**：`needs_ocr=true`、`scanned_page_count=3=page_count`、`text`/`blocks` 空；不 OCR/不联网。
  - **文件**：`fixtures/docs/rt03/scanned.pdf`（≤300 KiB）。
  - **验收 `[本机]`**：`python3 -B -c` 统计 `/Subtype /Image` = 3、`Tj`/`TJ` 计数 = 0；前 5B `%PDF-`；大小 ≤300 KiB。
  - **验收 `[手工]`**：`REVIEW.md` 第 3 行签署“确为无可用文本层，不是解析失败”。
  - **条款**：`SC4-E-16`、`SC4-A-05`；design §2.7.2。
  - **回滚**：删文件。

### 8.4 `course_notes.docx`（DOCX）
- [ ] 合成：`Heading 1..3` + `标题 1..3`、`numbering`（decimal+bullet）、3×3 表、`gridSpan`/`vMerge`、`w:ins`/`w:del`、`w:vanish`、批注引用、`docPr descr="增长漏斗示意图"`/`"logo"`、2 脚注、页眉
  - **目标**：`heading_levels=[1,2,3,2,1]`；3 `TableRow`×3 格；`cell_dup=0`；脚注 2；`alt_kept=1 alt_dropped=1`；噪声 0；`insert_kept=1`。
  - **文件**：`fixtures/docs/rt03/course_notes.docx`（≤120 KiB）。
  - **验收 `[本机]`**：`python3 -B -c` 用 `zipfile` 列 6 部件（`[Content_Types].xml`/`_rels/.rels`/`word/document.xml`/`word/styles.xml`/`word/numbering.xml`/`word/footnotes.xml`/`docProps/core.xml`）；压缩比 <100:1；大小 ≤120 KiB。
  - **验收 `[手工]`**：`REVIEW.md` 第 4 行签署标题序列与原文一致。
  - **条款**：`SC4-E-21…27`、`SC4-A-07/08`；design §2.7.2。
  - **回滚**：删文件。

### 8.5 `notes.md`（Markdown 九组语法）
- [ ] 合成：6 级 ATX + 2 级 Setext、三段+硬换行、有序/无序/嵌套列表、3 行引用+嵌套、`rust` 围栏（含缩进/空行）、3×3 表+列数不一致、2 脚注、链接+图片（保留/装饰各 1）、`<script>alert(1)</script>` + `<b>粗体</b>`
  - **目标**：九组块序列 `sha256` 与金标一致；`url_leak=0`；`alert(1)` 命中 0。
  - **文件**：`fixtures/docs/rt03/notes.md`（≤32 KiB，UTF-8 NFC）。
  - **验收 `[本机]`**：`python3 -B -c` 断言 UTF-8 且 NFC；`grep -c '^#\{1,6\} '` ≥6；`grep -c '^```'` ≥2；`grep -c '\[\^'` ≥4；大小 ≤32 KiB。
  - **验收 `[手工]`**：`REVIEW.md` 第 5 行签署九组语法与原文一致。
  - **条款**：`SC4-E-29…37`、`SC4-A-09/10`；design §2.7.2。
  - **回滚**：删文件。

### 8.6 加密三样例（空用户密码两态）
- [ ] 合成 `encrypted_owner_only.pdf`（R4+AESV2，用户密码空）、`encrypted_r6.pdf`（R6+AESV3，空）、`encrypted_user_password.pdf`（R4+AESV2，用户密码非空）
  - **目标**：前两者**成功**（`blocks≥1`）；后者稳定失败（`no_content + encrypted_document`，`partial_on_fail=0`）。
  - **文件**：`fixtures/docs/edge/encrypted_{owner_only,r6,user_password}.pdf`（各 ≤200 KiB）。
  - **验收 `[本机]`**：`python3 -B -c` 解析 `/Encrypt`：`owner_only` 的 `/V=4 /R=4 /CFM=AESV2`、`r6` 的 `/V=5 /R=6 /CFM=AESV3`、`user_password` 的 `/U` 由非空密码生成；`make_pdf.py --verify` 用 Python 标准库原语复算 `/O`/`/U` 与 Rust KAT 向量一致。
  - **验收 `[未验证]`**：真实 R2/R3/R5 文档兼容性（`V-13`）——合成样例只证明分支，不证明真实全集。
  - **条款**：`SC4-E-17`、`SC4-Q-09`、`SC4-D-09`；design §2.1.6、§2.7.2。
  - **回滚**：删 3 文件。

### 8.7 edge 样例（损坏 / 深嵌套 / 超页 / 炸弹 / 缺件 / 旧格式 / 非法 UTF-8 / front matter）
- [ ] 合成 8 个边界样例
  - **目标**：每个失败样例有稳定失败码；`pages_501.pdf` → `too_large(detail=page_count)`；`zip_bomb.docx` → `too_large` 且 `tmp_writes=0`。
  - **文件**（各 ≤ 上限）：`corrupt.pdf`（≤32 KiB）、`deep_objects.pdf`（≤64 KiB）、`pages_501.pdf`（≤512 KiB）、`zip_bomb.docx`（≤128 KiB，解压 64 MiB）、`missing_document.docx`（≤16 KiB）、`legacy.doc`（≤8 KiB）、`invalid_utf8.md`（≤4 KiB）、`front_matter.md`（≤8 KiB）。
  - **验收 `[本机]`**：8 文件齐全；`legacy.doc` 前 8B `D0CF11E0A1B11AE1`；`pages_501.pdf` 页对象 = 501；`zip_bomb.docx` 解压总量 64 MiB 且压缩后 ≤128 KiB；`invalid_utf8.md` `decode('utf-8')` 抛异常。
  - **验收 `[手工]`**：`deep_objects.pdf` 对象嵌套 ≥10,000；`corrupt.pdf` xref 偏移错误 + 页树缺失。
  - **条款**：`SC4-E-18/20/28`、`SC4-A-06`；design §2.7.1。
  - **回滚**：删 8 文件。

### 8.8 `expected/*.json` 四份金标
- [ ] 建 `paper_two_column.json`/`scanned.json`/`course_notes.json`/`notes.md.json`
  - **目标**：字段齐全，`expected_block_sha256` 首版可空串（8.9 回填）。
  - **文件**：`fixtures/docs/expected/*.json`（4 份）。
  - **验收 `[本机]`**：`python3 -B -c` 断言每份含 `format/page_count/scan/metadata/block_kinds/block_count/order_anchors/must_exclude/heading_levels/list_ordered/expected_block_sha256`；`block_count == len(block_kinds)`；`must_exclude` 5 条且来自页眉/页脚/页码/批注/脚本/删除修订；`expected_block_sha256` 为空串或 64 位小写十六进制。
  - **验收 `[手工]`**：`must_exclude` 每条 ≥8 字符且页内唯一；`title/byline/published_at/language` 期望值由人工核对。
  - **条款**：`SC4-A-03…A-10`、`SC4-D-23`；design §2.7.3。
  - **回滚**：删 4 份（RT-03 不成立）。

### 8.9 `REVIEW.md` 人工签署 + sha256 基线 + 红线扫描
- [ ] 建 6 行签署表；回填 4 份 `expected_block_sha256`；记录生成物 sha256
  - **目标**：RT-03 成立；指纹只作防回归，不替代人工核对。
  - **文件**：`fixtures/docs/expected/REVIEW.md`、`fixtures/docs/gen/README.md`、4 份 JSON。
  - **验收 `[手工]`**：`REVIEW.md` 恰 6 行数据，`fix=0`，签署人/日期齐全；每份 JSON 的块序列核对记录含“块数 + 前 5 块 kind + 每块前 32 字符”。
  - **验收 `[本机]`**：4 个 `expected_block_sha256` 匹配 `^[0-9a-f]{64}$`；`shasum -a 256 fixtures/docs/rt03/* fixtures/docs/edge/*` 写入 README；`grep -rnE 'api_key|apiKey|createWorkBuddyCloud|/\.cloud/llm/' fixtures/docs` → 0；`grep -rnE '/Users/|/home/' fixtures/docs` → 0；`find fixtures/docs -name '*.js'` → 0；`HYGIENE` 8/8。
  - **条款**：`SC4-A-12`、`SC4-D-23`；design §2.6.2、§2.7.5。
  - **回滚**：清空 4 个指纹（9.8 对应断言预期红），删 `REVIEW.md`。

---

## 9. 集成测试：40 例 + 性能 + 回归（`SC4-E-41`、`SC4-A-01…A-12`）

**目标**：40 个 `sc4_` 用例逐个可失败、可计数；`--list=155`；T-09 的 115 与 RT-01 8 例不回归。
**组内依赖**：9.1 → 9.2 → 9.3 → 9.4 → 9.5 → 9.6 → 9.7 → 9.8 → 9.9。**组外前置**：4–8 完成。
**组级验收**：`TESTP` 全绿；`LIST` 155/40/115；`INLINE=86`；零 dev 依赖；`NEXTEST` 通过（`[仅 CI]`）。

### 9.1 `tests/support/docsfix.rs`：路径、金标、`fmt:` 指纹
- [ ] 建只读加载器与 `fingerprint(format, blocks)`；**不修改** `fixture.rs`（136/140，仅剩 4 行）
  - **目标**：`fmt:` 前缀只用于 T-10；T-09 的 `blocks_sha256` 保持不变（避免 rt01 指纹漂移）。
  - **文件**：`tests/support/docsfix.rs`（≤180 行）；`tests/support/mod.rs` 加 `pub mod docsfix;`（56→57）。
  - **验收 `[本机]`**：`grep -n 'fn fingerprint\|fmt:' tests/support/docsfix.rs` 各 ≥1；`git diff --stat tests/support/fixture.rs` 无输出；`cargo test -p sc-parser --test sc4_entry -- --list` 可编译。
  - **验收 `[手工]`**：指纹字节串与 design §2.6.2 逐字段一致（`kind \x1f text \x1f level \x1f ordered \x1f lang \x1f cells.join(\x1e)`，块间 `\x1d`）。
  - **条款**：`SC4-E-10`、`SC4-A-12`；design §2.6.2。
  - **回滚**：删 `docsfix.rs` + `mod.rs` 一行（`tests/support/mod.rs` 回 56 行）。

### 9.2 `tests/sc4_entry.rs`：5 例（分派 / 魔数优先 / 来源不变 / 统一契约）
- [ ] 实现 `sc4_entry_pdf_dispatch` / `sc4_entry_docx_dispatch` / `sc4_entry_md_dispatch` / `sc4_entry_magic_over_declaration` / `sc4_entry_source_invariance`
  - **目标**：`SC4-A-02` 5 例全过；`format_declaration_mismatch` 命中 1；`source_variance=0`。
  - **文件**：`tests/sc4_entry.rs`（≤260 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser sc4_entry_` → **5 passed**；`sc4_entry_pdf_dispatch` 断言 `stats.format=Pdf` 且告警含 mismatch；`sc4_entry_magic_over_declaration` 对同字节改 url/提示后 four-tuple `sha256` 相同；`sc4_entry_source_invariance` 三格式各 1 例且 `block_count==blocks.len()`、`char_count==text.chars().count()`。
  - **条款**：`SC4-E-07/08/09/10`、`SC4-A-02`；design §2.8.2。
  - **回滚**：删文件（`--list` 减 5）。

### 9.3 `tests/sc4_pdf.rs`：11 例（文本 / 双栏 / 页眉页脚 / 跨页 / 扫描 / 元数据 / 失败）
- [ ] 实现除加密两态外的 9 例，并保留 4.6 的 KAT 前置
  - **目标**：`SC4-A-03/04/05/06` 可判；`order_hits=N/N`、`interleave=0`、`merged_blocks=1`、`needs_ocr=true`。
  - **文件**：`tests/sc4_pdf.rs`（≤420 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser sc4_pdf_` → **11 passed**（含 9.4 完成后）；9.3 阶段 `sc4_pdf_text_*`/`layout_*`/`scan_*`/`meta_*`/`failure_corrupt`/`failure_limits` 通过；`failure_limits`：501 页 → `too_large(detail=page_count)`、500 页 → `Ok`、单页 >200,000 → `too_large(detail=page_chars)`。
  - **验收 `[手工]`**：`sc4_pdf_text_unmapped` 断言 `text` 无 `\u{FFFD}`；`sc4_pdf_layout_header_footer` 的三类 `reason` 各 ≥1。
  - **条款**：`SC4-E-12…16/18/19/20`、`SC4-A-03/04/05/06`；design §2.8.2。
  - **回滚**：删文件（`--list` 减 11；4.6 KAT 一并消失）。

### 9.4 加密两态补全（**移除 KAT-only 阶段**）
- [ ] `sc4_pdf_encrypted_empty_password` 去 `#[ignore]` + 补解析断言；`sc4_pdf_failure_encrypted` 断言失败口径
  - **目标**：空用户密码两 fixture **成功**（`blocks≥1`、`encrypted_document` 命中 0）；非空用户密码稳定失败（`no_content`、`detail=encrypted`、`partial_on_fail=0`）。
  - **文件**：`tests/sc4_pdf.rs`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-parser sc4_pdf_encrypted_empty_password -- --exact   # 1 passed（非 ignore）
    cargo test -p sc-parser sc4_pdf_failure_encrypted -- --exact          # 1 passed
    grep -rn '#\[ignore\]' crates/sc-parser/tests/sc4_*.rs | wc -l        # 1（仅 sc4_nf_perf_budget）
    ```
    → 三条全部满足；`sc4_pdf_encrypted_empty_password` 首行仍调用 `assert_crypto_kat()`。
  - **验收 `[手工]`**：失败用例断言 `blocks.is_empty() && text.is_empty()`；成功用例断言 `stats.format=Pdf`、`blocks≥1`、`encrypted_document` 计数 0。
  - **条款**：`SC4-E-17`、`SC4-A-06`、`SC4-R-05`、`DV-9`；design §2.8.2。
  - **回滚**：恢复临时 `#[ignore]`（回 4.6 阶段）。

### 9.5 `tests/sc4_docx.rs`：11 例
- [ ] 实现正文/标题/大纲/列表/表格/合并/脚注/alt/噪声/炸弹/旧格式 11 例
  - **目标**：`heading_levels=[1,2,3,2,1]`；3 块×3 格；`cell_dup=0`；脚注 2；`alt_kept=1 alt_dropped=1`；噪声 0；`zip_bomb` → `too_large` + `tmp_writes=0`；`.doc` → `no_content + unsupported_format`。
  - **文件**：`tests/sc4_docx.rs`（≤420 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser sc4_docx_` → **11 passed**；`sc4_docx_failure_zip_bomb` 执行前后 `find . -newer <marker>` 无新增文件；`sc4_docx_noise_revision` 断言批注/删除修订/页眉页脚命中 0、`insert_kept=1`。
  - **验收 `[手工]`**：`sc4_docx_failure_legacy_and_missing` 覆盖“加密 DOCX 的 OLE 容器同口径（`detail=ole_container`）”。
  - **条款**：`SC4-E-21…28`、`SC4-A-06/07/08`；design §2.8.2。
  - **回滚**：删文件（`--list` 减 11）。

### 9.6 `tests/sc4_md.rs`：9 例
- [ ] 实现标题/段落/列表/引用/代码/表格/脚注/链接图片/HTML 9 例
  - **目标**：九组断言全过；`url_leak=0`；`alert(1)` 命中 0；`net_hits=0`。
  - **文件**：`tests/sc4_md.rs`（≤380 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser sc4_md_` → **9 passed**；`sc4_md_table_3x3` → 3 块×3 格且分隔行不产生块；`sc4_md_footnote` → `[1]`/`[2]`；`sc4_md_link_image` → `url_leak=0`、`alt_kept=1 alt_dropped=1`。
  - **验收 `[手工]`**：`sc4_md_html_script_and_entity` 的 `&amp;` 解码与 `<b>粗体</b>→粗体` 逐项记录。
  - **条款**：`SC4-E-29…37`、`SC4-A-09/10`；design §2.8.2。
  - **回滚**：删文件（`--list` 减 9）。

### 9.7 `tests/sc4_nf.rs`：4 例（确定性 / 零网络写模型 / 契约封闭 / 性能）
- [ ] 实现 `sc4_nf_determinism_sha256` / `sc4_nf_zero_network_write_model` / `sc4_nf_contract_closed` / `sc4_nf_perf_budget`
  - **目标**：确定性 50 次 `sha256` 单一；源码扫描 10 类命中 0；块 ⊆7、失败码 ⊆9；性能四度量打印。
  - **文件**：`tests/sc4_nf.rs`（≤240 行）。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-parser sc4_nf_ -- --skip perf  # 3 passed
    ```
    → 3 passed；`sc4_nf_determinism_sha256` 打印 `sha256=<hex> runs=50`；`sc4_nf_zero_network_write_model` 的扫描项 `net/fswrite/clock/env/llm/coreid/domain/redb/panic_risk/secret` 全 0，并**同时**断言 `detail_len ≤33`（**`DV-3`：`sc4_nf_truncate32` 不单列**）。
  - **验收 `[手工]`**：`sc4_nf_contract_closed` 遍历全部 fixture 的块类型 ⊆ 7（`unknown_block_kinds=0`）、失败码 ⊆ 9（`unknown_code=0`）。
  - **条款**：`SC4-E-01…06/38/40/42/43`、`SC4-A-01/11`；design §2.8.2、`DV-3`。
  - **回滚**：删文件（`--list` 减 4）。

### 9.8 性能四度量（**1 个用例，4 行打印**）
- [ ] 在 `sc4_nf_perf_budget`（`#[ignore]`）内打印 `pdf_p95_ms`/`docx_p95_ms`/`md_p95_ms`/`peak_mem_mb`，逐项断言预算
  - **目标**：不把 4 个度量拆成 4 个用例（否则 40→43）；预算按 spec §5.1。
  - **文件**：`tests/sc4_nf.rs`。
  - **验收 `[本机·耗时]`**：
    ```bash
    cargo test -p sc-parser --release sc4_nf_perf_budget -- --ignored --nocapture
    ```
    → **1 passed**，打印四行：
    `pdf_p95_ms=<x> budget=2000 verdict=<pass|fail>`
    `docx_p95_ms=<x> budget=500 verdict=<pass|fail>`
    `md_p95_ms=<x> budget=200 verdict=<pass|fail>`
    `peak_mem_mb=<x> budget=<12×input_bytes+32MiB in MiB> verdict=<pass|fail>`
    参考机两列并列：spec 的“8 核/16 GB”与本机“10 核 arm64/24 GiB”；profile=`release`；是否含 fixture IO 写明。
  - **判定**：任一超预算 → 该行 `verdict=fail` 且用例失败；**不得**写“接近预算”或改预算；`peak_mem_mb` 为**堆分配峰值**（复用 `tests/support/mod.rs` 的全局分配器计数），在报告中标注“非 RSS，与 T-09 同口径”。
  - **条款**：`SC4-E-01/02`、`SC4-A-11`、`SC4-D-24`；design §2.8.3。
  - **回滚**：删该用例（`--list` 减 1，ignore 减 1）。

### 9.9 计数与回归：`--list` 155 / 40 / 115；T-09 与 RT-01 不回归
- [ ] 逐文件计数、T-09 基线、RT-01 8 例、零 dev 依赖
  - **目标**：`SC4-E-41`、`SC4-A-01/A-12` 的计数证据。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-parser -- --list > /tmp/t10_list.txt
    grep -c ': test' /tmp/t10_list.txt                 # 155
    grep -c 'sc4_' /tmp/t10_list.txt                   # 40
    grep ': test' /tmp/t10_list.txt | grep -vc 'sc4_'  # 115（T-09 不变）
    grep -c 'sc4_entry_' /tmp/t10_list.txt             # 5
    grep -c 'sc4_pdf_' /tmp/t10_list.txt               # 11
    grep -c 'sc4_docx_' /tmp/t10_list.txt              # 11
    grep -c 'sc4_md_' /tmp/t10_list.txt                # 9
    grep -c 'sc4_nf_' /tmp/t10_list.txt                # 4
    cargo test -p sc-parser rt01                        # 8 passed
    cargo test -p sc-parser --lib                       # 86 passed
    python3 -B -c 'import tomllib;d=tomllib.load(open("crates/sc-parser/Cargo.toml","rb"));print("dev" in d)'  # False
    ```
    → 8 个计数全部命中；RT-01 8 passed；86 passed。
  - **验收 `[手工]`**：`sc4_pdf_` 的 11 例名与附录 B 逐字一致；无第 41 个 `sc4_`；无 `#[ignore]` 除 perf 1 个。
  - **条款**：`SC4-E-40/41`、`SC4-A-01/A-12`；design §2.8.1、`DV-7/DV-8`。
  - **回滚**：删对应测试文件（逐步回 115/86）。

---

## 10. 跨规格校验与报告（`SC4-A-01…A-12`）

**目标**：12 项验收逐项给命令 + 退出码 + 计数；T-09 隔离、镜像、CI 契约、未验证项全部有落点。
**组内依赖**：10.1 → 10.7。**组外前置**：任务 9。
**组级验收**：`report.md` 含 12 项验收表 + 33 文件清单 + 40 用例分布 + 未验证/偏差/回滚；`cmp` 镜像无输出；`todo.md` 只改第 60 行。

### 10.1 `SC4-A-01…A-06` 取证
- [ ] 逐项跑命令，记录退出码与计数
  - **目标**：条款计数 45/12；entry 5；pdf text/layout/scan/failure 各分组通过。
  - **文件**：无（证据进 10.6）。
  - **验收 `[本机]`**：
    ```bash
    grep -cE '^\| SC4-E-[0-9]+ ' docs/specs/sc_parser_docs/spec.md     # 45
    grep -cE '^\| SC4-A-[0-9]+ ' docs/specs/sc_parser_docs/spec.md     # 12
    cargo test -p sc-parser sc4_entry_                                  # 5 passed
    cargo test -p sc-parser sc4_pdf_text_                              # 2 passed
    cargo test -p sc-parser sc4_pdf_layout_                            # 3 passed
    cargo test -p sc-parser sc4_pdf_scan_                              # 1 passed
    cargo test -p sc-parser sc4_pdf_                                # 11 passed（含加密两态）
    cargo test -p sc-parser sc4_docx_failure_                       # 2 passed
    ```
    → 全部命中；`SC4-A-06` 的 `partial_on_fail=0` 与 `tmp_writes=0` 由 9.4/9.5 断言。
  - **验收 `[手工]`**：`SC4-A-01` 的 `unknown_block_kinds=0`、`unknown_code=0` 由 9.7 的 `sc4_nf_contract_closed` 输出。
  - **条款**：`SC4-A-01…A-06`；design §2.9。
  - **回滚**：无。

### 10.2 `SC4-A-07…A-12` 取证
- [ ] docx/md/html/nf/perf/隔离逐项
  - **目标**：标题序列、九组语法、零网络、确定性、计数、镜像。
  - **文件**：无。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-parser sc4_docx_heading_          # 2 passed
    cargo test -p sc-parser sc4_docx_                  # 11 passed
    cargo test -p sc-parser sc4_md_                    # 9 passed
    cargo test -p sc-parser sc4_md_html_               # 1 passed
    cargo test -p sc-parser sc4_nf_ -- --skip perf     # 3 passed
    cargo test -p sc-parser --release sc4_nf_perf_budget -- --ignored  # 1 passed
    ```
    → 全部命中；`SC4-A-11` 的九项扫描全 0；`SC4-A-12` 的 `--list` 与白名单见 10.3。
  - **验收 `[手工]`**：`SC4-A-12` 的 T-09 三件 sha256 与 0.1 基线一致；`RT-01` 8 passed。
  - **条款**：`SC4-A-07…A-12`；design §2.9。
  - **回滚**：无。

### 10.3 隔离 / 文件计数 / 行数 / 镜像
- [ ] 核对 T-09 文档未改、33 新增 `.rs`、97 总数、行数上限、镜像一致
  - **目标**：`SC4-E-40` 与评审红线同时成立。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    shasum -a 256 docs/specs/sc_parser/{spec,design,tasks}.md   # 与 0.1 基线一致
    cmp docs/specs/sc_parser_docs/tasks.md .codeartsdoer/specs/sc_parser_docs/tasks.md  # 无输出
    find crates -name '*.rs' | wc -l                            # 97
    find crates/sc-parser/src -name '*.rs' | wc -l              # 43
    find crates/sc-parser/tests -name '*.rs' | wc -l            # 14
    wc -l crates/sc-parser/src/lib.rs                           # 12
    wc -l crates/sc-parser/src/api.rs                            # ≤640
    ```
    → 全部命中；新增 27 个 `src` 文件逐个 `wc -l` 与附录 A 上限比对，**上界和 7,460 ≤7,500**。
  - **验收 `[手工]`**：逐项 33 个路径与附录 A 一致，**无第 34 个未登记 `.rs`**；`api.rs` 506→≤640 的单列登记；不把 3,613 与 7,460 相加（`DV-6`）。
  - **条款**：`SC4-E-40/41`、`SC4-A-12`；design §2.1.4、§2.10.2。
  - **回滚**：无。

### 10.4 CI 零改动验证（**不新增步骤**）
- [ ] 证明第 15 步 `perf_` 覆盖 `sc4_nf_perf_budget`，且 7 条断言与 3 个 skipped marker 不变
  - **目标**：满足“若新增必须保留 marker 与 7 条断言”的前提——本任务结论是**无需新增**。
  - **文件**：无（`ci.yml` 不改）。
  - **验收 `[本机]`**：
    ```bash
    grep -c '\[skipped\]\[T-09\]' .github/workflows/ci.yml        # 1
    grep -c 'cargo test -p sc-parser --release perf_ -- --ignored' .github/workflows/ci.yml  # 1
    grep -cE 'continue-on-error|\|\| true|set +e' .github/workflows/ci.yml  # 0
    grep -c '1\.85' .github/workflows/ci.yml                      # 0
    CIC                                                           # passed=7 failed=0
    cargo test -p sc-parser -- --list | grep -cE 'perf_|sc4_nf_perf_budget'  # 5（T-09 4 + T-10 1）
    ```
    → 全部命中；`CIC` 的 7 条断言逐条 `[PASS]`；`verify_tasks=6 violations=0`。
  - **验收 `[手工]`**：`git diff --stat .github/workflows/ci.yml` 无输出；若未来必须新增步骤，硬约束是保留 `[skipped][T-09]` 与 7 条断言、且不写 `1.85`。
  - **条款**：`SC4-A-11/A-12`、`SC4-R-01`；design §2.4.4 步 5、§2.9。
  - **回滚**：无（未改）。

### 10.5 未验证项 / 偏差 / 缺口登记
- [ ] 建表：`V-01…V-13`、`DV-1…DV-9`、`SC4-G-01…G-08`、`SC4-Q-01…Q-13`
  - **目标**：不修饰、不把“未验证”写成“已通过”。
  - **文件**：无（内容进 10.6）。
  - **验收 `[手工]`**：未验证项至少含——PDF/DOCX 专用库候选（V-01）、advisory（V-02/V-12）、真实 R2–R6 加密样本（V-13）、真实文档覆盖为零（`SC4-G-07`）、RT-03 原文未回写（`SC4-G-03`）、`page_count`/`peak_mem_mb` 口径（堆峰值非 RSS）；偏差至少含 `DV-1…DV-9` 的默认处置。
  - **验收 `[本机]`**：`grep -nE '已验证|已通过' report.md` 只出现在“本机实测项旁”，未验证项旁出现 → 判失败。
  - **条款**：`SC4-E-44/45`；design §2.12。
  - **回滚**：无。

### 10.6 `report.md`（不建镜像）
- [ ] 建 `docs/specs/sc_parser_docs/report.md`：结论 / 依赖 / 12 项验收 / 40 用例 / 文件计数 / 缺口 / 回滚 / 状态
  - **目标**：每个数字可命令复核。
  - **文件**：`docs/specs/sc_parser_docs/report.md`。
  - **验收 `[本机]`**：`grep -c 'SC4-A-' report.md` ≥ 12；四行依赖证据（3 版本 / K=7 / external=60 / license 集合）齐全；40 用例分布表与附录 B 一致；`grep -nE '接近预算|基本满足|大致达标'` → 0。
  - **验收 `[手工]`**：报告并列“design 38 / 清单 40”“内联 60 设计 / 实测 0 新增”“回滚 7 步设计 / 12 步执行”（`DV-4/5/7`）；状态只能写“进行中/未开始”，除非 12 项全部实证。
  - **条款**：`SC4-A-01…A-12`；design 结论节。
  - **回滚**：删 `report.md`。

### 10.7 `todo.md` 第 60 行 + 12 步回滚 + 收官核对
- [ ] 仅回填 T-10 行；写入 12 步回滚；跑附录 H 全部命令
  - **目标**：台账与报告一致；回滚可执行；镜像逐字节一致。
  - **文件**：`docs/todo.md`（仅第 60 行）、`docs/specs/sc_parser_docs/tasks.md`、镜像。
  - **验收 `[本机]`**：`grep -n 'T-10' docs/todo.md` 行号仍为 **60**；`git diff --stat docs/todo.md` 1 file/1 line；`cmp docs/specs/sc_parser_docs/tasks.md .codeartsdoer/specs/sc_parser_docs/tasks.md` 无输出；附录 H 命令全绿。
  - **验收 `[手工]`**：12 步回滚按逆序且每步可独立执行；写明“先删依赖、后删白名单 → 中间态 `stale>0`（7 条场景 `stale=7`；单条场景即 T-09 的 `stale=1`），因此必须同提交增删”。
  - **条款**：`SC4-E-40`、`SC4-A-12`；design §2.10.2；`DV-5`。
  - **回滚**：`git checkout -- docs/todo.md`；删除报告。

---

## 附录 A 33 个新增 `.rs` 清单（路径 / 上限 / 职责 / 设计小节）

### A.1 `src` 新增 27 个（上界和 **7,460 ≤ 7,500**）

| # | 路径（`crates/sc-parser/` 下） | 上限 | 职责 | 设计小节 | 主任务 |
| --- | --- | --- | --- | --- | --- |
| 1 | `src/api_documents.rs` | 220 | `OutputFormat`/`ScanStats`/`DocumentStats` | §2.2.2 E-7 | 3.1 |
| 2 | `src/internal/format.rs` | 200 | 魔数嗅探、声明冲突、`FormatDecision` | §2.1.5 | 3.6 |
| 3 | `src/internal/documents/mod.rs` | 260 | 文档编排、`fail()`、统计装配 | §2.1.5/§2.6.3 | 3.8 |
| 4 | `src/internal/documents/emit.rs` | 200 | 块归一、空块丢弃、`cells≤64`/`lang≤32` | §2.6.1/§2.6.2 | 3.8 |
| 5 | `src/internal/documents/confidence.rs` | 140 | 4 特征整数加权（Σ=10000） | §1.1.2/§2.6.4 | 3.8 |
| 6 | `src/internal/documents/metadata.rs` | 180 | 三格式标题兜底、`title_missing` | §2.1.6/§2.3.3 | 3.8 |
| 7 | `src/internal/documents/zip.rs` | 360 | 只读 ZIP、EOCD/中央目录/限额 | §2.1.7 | 6.1/6.2 |
| 8 | `src/internal/documents/docx/mod.rs` | 180 | DOCX 编排、必需件 | §2.1.7 | 6.7 |
| 9 | `src/internal/documents/docx/xml.rs` | 240 | **唯一** `use quick_xml`；事件层 | §2.1.7 | 6.3 |
| 10 | `src/internal/documents/docx/style.rs` | 260 | 样式/编号/标题层级 | §2.1.7 | 6.4 |
| 11 | `src/internal/documents/docx/body.rs` | 380 | `w:body` 先序、修订/隐藏/域/alt | §2.1.7 | 6.5 |
| 12 | `src/internal/documents/docx/table.rs` | 200 | `w:tbl/w:tr/w:tc`、合并去重 | §2.1.7 | 6.6 |
| 13 | `src/internal/documents/docx/footnote.rs` | 170 | 脚注/尾注与引用重编号 | §2.1.7 | 6.6 |
| 14 | `src/internal/documents/docx/meta.rs` | 150 | `core.xml` 元数据 | §2.1.7 | 6.7 |
| 15 | `src/internal/documents/markdown/mod.rs` | 240 | 事件循环、块级映射、front matter | §2.1.8 | 7.1/7.2/7.3/7.6 |
| 16 | `src/internal/documents/markdown/inline.rs` | 280 | 链接/图片/强调/行内代码 | §2.1.8 | 7.4 |
| 17 | `src/internal/documents/markdown/htmlfrag.rs` | 220 | HTML 片段剥离 + 实体解码 | §2.1.8 | 7.5 |
| 18 | `src/internal/documents/pdf/mod.rs` | 220 | PDF 编排、加密调度、上限聚合 | §2.1.6 | 5.8 |
| 19 | `src/internal/documents/pdf/lexer.rs` | 320 | PDF 词法 | §2.1.6 L1 | 4.1 |
| 20 | `src/internal/documents/pdf/object.rs` | **660** | xref/xref 流/ObjStm/加密字典/密钥派生/`/U` | §2.1.6 L1 + 加密子层 | 4.2–4.5/4.9 |
| 21 | `src/internal/documents/pdf/stream.rs` | **560** | 解密（RC4/AES-CBC）+ Filter 解码 + 原语 | §2.1.6 L3 + 加密子层 | 4.7/4.8 |
| 22 | `src/internal/documents/pdf/page.rs` | 240 | 页树、`visited`、`/Count` | §2.1.6 L2 | 5.1 |
| 23 | `src/internal/documents/pdf/font.rs` | 360 | ToUnicode/预定义编码/unmapped | §2.1.6 L4 | 5.2 |
| 24 | `src/internal/documents/pdf/content.rs` | 380 | 内容流状态机 → glyph runs | §2.1.6 L5 | 5.3 |
| 25 | `src/internal/documents/pdf/layout.rs` | 460 | 行/块/栏/页眉页脚/跨页 | §2.1.6 L6 | 5.4–5.7 |
| 26 | `src/internal/documents/pdf/scan.rs` | 160 | 每页字符/覆盖率/`needs_ocr` | §2.1.6 扫描 | 5.8 |
| 27 | `src/internal/documents/pdf/meta.rs` | 220 | `/Info`/XMP 元数据 | §2.1.6 元数据 | 5.8 |

### A.2 `tests` 新增 6 个（上界和 **1,900**；`tests` 总量 1,477→≤3,377）

| # | 路径 | 上限 | 职责 | 设计小节 | 主任务 |
| --- | --- | --- | --- | --- | --- |
| 1 | `tests/sc4_entry.rs` | 260 | 分派/魔数优先/来源不变/统一契约 | §2.8.2 | 9.2 |
| 2 | `tests/sc4_pdf.rs` | 420 | 文本/双栏/页眉页脚/跨页/扫描/加密/损坏/超限 | §2.8.2 | 9.3/9.4 |
| 3 | `tests/sc4_docx.rs` | 420 | 标题/列表/表格/脚注/alt/噪声/炸弹 | §2.8.2 | 9.5 |
| 4 | `tests/sc4_md.rs` | 380 | 九组语法 + HTML | §2.8.2 | 9.6 |
| 5 | `tests/sc4_nf.rs` | 240 | 确定性/零网络/契约封闭/性能 | §2.8.2 | 9.7/9.8 |
| 6 | `tests/support/docsfix.rs` | 180 | `fixtures/docs` 加载 + `fmt:` 指纹 | §2.6.2/§2.8.2 | 9.1 |

> **修改（非新增）的既有文件 7 个**：`src/lib.rs`（+1 行）、`src/internal/mod.rs`（+2 行）、`src/api.rs`（≤640）、`src/rules.rs`、`src/pipeline.rs`、`src/internal/stats.rs`、`tests/support/mod.rs`（+1 行）。**不得**新增第 34 个未登记 `.rs`（`DV-7/DV-8`）。

---

## 附录 B 40 个 `sc4_` 用例分布与 `--list` 目标

| 文件 | 用例（逐字） | 数量 | 覆盖验收 |
| --- | --- | --- | --- |
| `sc4_entry.rs` | `sc4_entry_pdf_dispatch` / `sc4_entry_docx_dispatch` / `sc4_entry_md_dispatch` / `sc4_entry_magic_over_declaration` / `sc4_entry_source_invariance` | **5** | A-02 |
| `sc4_pdf.rs` | `sc4_pdf_text_single_column` / `sc4_pdf_text_unmapped` / `sc4_pdf_layout_two_column` / `sc4_pdf_layout_header_footer` / `sc4_pdf_layout_cross_page` / `sc4_pdf_scan_all_pages` / `sc4_pdf_meta_title_priority` / `sc4_pdf_encrypted_empty_password` / `sc4_pdf_failure_encrypted` / `sc4_pdf_failure_corrupt` / `sc4_pdf_failure_limits` | **11** | A-03/04/05/06 |
| `sc4_docx.rs` | `sc4_docx_body_text` / `sc4_docx_heading_levels` / `sc4_docx_heading_outline` / `sc4_docx_list_ordered` / `sc4_docx_table_3x3` / `sc4_docx_table_merged` / `sc4_docx_footnote_order` / `sc4_docx_alt_kept_dropped` / `sc4_docx_noise_revision` / `sc4_docx_failure_zip_bomb` / `sc4_docx_failure_legacy_and_missing` | **11** | A-06/07/08 |
| `sc4_md.rs` | `sc4_md_heading_atx_setext` / `sc4_md_paragraph_hardbreak` / `sc4_md_list_ordered` / `sc4_md_quote_nested` / `sc4_md_code_fence` / `sc4_md_table_3x3` / `sc4_md_footnote` / `sc4_md_link_image` / `sc4_md_html_script_and_entity` | **9** | A-09/10 |
| `sc4_nf.rs` | `sc4_nf_determinism_sha256` / `sc4_nf_zero_network_write_model` / `sc4_nf_contract_closed` / `sc4_nf_perf_budget`（`#[ignore]`） | **4** | A-01/11/12 |
| **合计** | — | **40** | — |

**计数目标**

```bash
cargo test -p sc-parser -- --list | grep -c ': test'     # 155
cargo test -p sc-parser -- --list | grep -c 'sc4_'       # 40
cargo test -p sc-parser -- --list | grep ': test' | grep -vc 'sc4_'   # 115（T-09 不变）
grep -rn '#\[ignore\]' crates/sc-parser/tests/sc4_*.rs | wc -l        # 1（仅 perf）
cargo test -p sc-parser --lib                            # 86 passed（T-09 内联不变）
```

> **性能 4 度量不拆 4 例**：`pdf_p95_ms`/`docx_p95_ms`/`md_p95_ms`/`peak_mem_mb` 全部在 `sc4_nf_perf_budget` 内打印与断言；拆成 4 个 `#[test]` 会使 40→43、`--list`→158，违反计数口径。

---

## 附录 C `SC4-E-01…45` → 子任务追溯（45 行）

| 条款 | 类型 | 子任务 | 关键验收 |
| --- | --- | --- | --- |
| SC4-E-01 | 普遍型 | 9.8 / 10.1 | 四行实测 + 预算 |
| SC4-E-02 | 异常型 | 9.8 / 10.6 | 超限判 `fail`，不写“接近预算” |
| SC4-E-03 | 状态型 | 5.4 / 9.7 | 50 次 `sha256` 单一 |
| SC4-E-04 | 普遍型 | 5.8 / 6.2 / 10.1 | 闸门串行、`panic=0` |
| SC4-E-05 | 异常型 | 4.1 / 4.9 / 9.7 | `unwrap/expect/panic` 命中 0 |
| SC4-E-06 | 普遍型 | 4.9 / 6.1 / 9.5 | `File::create` 等命中 0；`tmp_writes=0` |
| SC4-E-07 | 普遍型 | 3.2 / 3.7 / 9.2 | `ParseRequest` 零改；`format_hint` 入 Options |
| SC4-E-08 | 状态型 | 3.6 / 9.2 | 魔数与声明冲突 → PDF + mismatch |
| SC4-E-09 | 状态型 | 3.6 / 9.2 | 改 URL/文件名 `source_variance=0` |
| SC4-E-10 | 普遍型 | 3.8 / 9.2 | 三格式 `block_count/char_count` 可复算 |
| SC4-E-11 | 异常型 | 3.8 / 4.9 / 9.2 | 失败 `blocks/text` 空 |
| SC4-E-12 | 普遍型 | 5.2 / 5.3 / 9.3 | `text_match`；无 `\u{FFFD}` |
| SC4-E-13 | 普遍型 | 5.5 / 9.3 | `order_hits=N/N`、`interleave=0` |
| SC4-E-14 | 普遍型 | 5.6 / 9.3 | 三类 `reason` 各 ≥1；命中 0 |
| SC4-E-15 | 事件型 | 5.7 / 9.3 | `merged_blocks=1` |
| SC4-E-16 | 异常型 | 5.8 / 9.3 | `needs_ocr=true`、`text` 空 |
| SC4-E-17 | 异常型 | 4.4–4.9 / 9.4 | 空密码成功；非空失败 |
| SC4-E-18 | 异常型 | 4.2 / 4.3 / 5.8 / 9.3 | 不 panic、稳定失败 |
| SC4-E-19 | 可选型 | 5.8 / 9.3 | `/Info>XMP>主干`；改名只影响标题 |
| SC4-E-20 | 异常型 | 5.8 / 9.3 | 501 页 `too_large`；500 页 `Ok` |
| SC4-E-21 | 普遍型 | 6.5 / 9.5 | `text_match`；先序 |
| SC4-E-22 | 普遍型 | 6.4 / 9.5 | `[1,2,3,2,1]`；`level∈1..=6` |
| SC4-E-23 | 普遍型 | 6.4 / 6.5 / 9.5 | `ordered` 序列匹配 |
| SC4-E-24 | 普遍型 | 6.6 / 9.5 | 3×3 → 3 块×3 格 |
| SC4-E-25 | 可选型 | 6.6 / 9.5 | 引用 `[1]`/`[2]`；定义 2 块 |
| SC4-E-26 | 可选型 | 6.5 / 9.5 | `alt_kept=1 alt_dropped=1` |
| SC4-E-27 | 普遍型 | 6.5 / 9.5 | 批注/删除/页眉页脚命中 0；`insert_kept=1` |
| SC4-E-28 | 异常型 | 6.1 / 6.2 / 6.7 / 9.5 | 炸弹 `too_large`；`.doc` `unsupported_format` |
| SC4-E-29 | 事件型 | 7.1 / 9.6 | ATX/Setext 序列匹配 |
| SC4-E-30 | 普遍型 | 7.1 / 9.6 | 3 `Paragraph`；硬换行含 `\n` |
| SC4-E-31 | 普遍型 | 7.2 / 9.6 | 列表数量/`ordered` 匹配 |
| SC4-E-32 | 普遍型 | 7.2 / 9.6 | 3 行引用 → 1 `Quote` |
| SC4-E-33 | 事件型 | 7.2 / 9.6 | `lang=Some("rust")`；未闭合告警 |
| SC4-E-34 | 普遍型 | 7.3 / 9.6 | 3 块×3 格；分隔行不产出 |
| SC4-E-35 | 可选型 | 7.3 / 9.6 | `[1]`/`[2]`；`Footnote` 2 块 |
| SC4-E-36 | 异常型 | 7.5 / 9.6 | `alert(1)` 命中 0；标签剥离留文本 |
| SC4-E-37 | 普遍型 | 7.4 / 9.6 | `url_leak=0`；alt 各 1；标记 0 |
| SC4-E-38 | 普遍型 | 3.8 / 9.7 / 10.1 | `unknown_block_kinds=0` |
| SC4-E-39 | 普遍型 | 3.8 / 5.8 / 6.7 / 7.1 | 三格式 `Metadata` 字段一致 |
| SC4-E-40 | 普遍型 | 3.5 / 10.3 | T-09 三件 sha256 不变；`test_` 115 |
| SC4-E-41 | 普遍型 | 9.9 / 10.3 | `sc4_`=40；`--list`=155 |
| SC4-E-42 | 普遍型 | 4.9 / 9.7 / 10.1 | 九项扫描全 0 |
| SC4-E-43 | 普遍型 | 3.8 / 9.7 | `detail_len≤33`；`api_key/token` 0 |
| SC4-E-44 | 可选型 | 1.1–1.5 / 10.5 | 3 包四证 + 7 白名单；候选未验证 |
| SC4-E-45 | 普遍型 | 3.8 / 4.9 / 9.7 | `unknown_code=0`；`FailureCode` 不变 |

**计数核对**：45 行；类型分布 25 普遍 / 9 异常 / 3 事件 / 3 状态 / 5 可选，与 spec 附录 A 一致。

---

## 附录 D `SC4-A-01…A-12` 验收命令

| # | 命令 | 期望 | 证据等级 |
| --- | --- | --- | --- |
| SC4-A-01 | `grep -cE '^\| SC4-E-' spec.md`；`grep -cE '^\| SC4-A-'`；`cargo test sc4_nf_contract_closed` | 45/12；`unknown_block_kinds=0`、`unknown_code=0` | `[本机]` |
| SC4-A-02 | `cargo test -p sc-parser sc4_entry_` | 5 passed；mismatch 1；`source_variance=0` | `[本机]` |
| SC4-A-03 | `cargo test -p sc-parser sc4_pdf_text_`；`cargo test -p sc-parser sc4_pdf_layout_two_column`；`cargo test -p sc-parser sc4_pdf_meta_` | 2 + 1 + 1 passed；`order_hits=N/N` | `[本机]` |
| SC4-A-04 | `cargo test -p sc-parser sc4_pdf_layout_` | 3 passed；三类 reason；`merged_blocks=1` | `[本机]` |
| SC4-A-05 | `cargo test -p sc-parser sc4_pdf_scan_` | 1 passed；`needs_ocr=true`；`scanned=page_count` | `[本机]` |
| SC4-A-06 | `cargo test -p sc-parser sc4_pdf_`；`cargo test -p sc-parser sc4_docx_failure_` | 11 + 2 passed；加密成功 1、PDF 失败 3、DOCX 失败 2；`partial_on_fail=0`；`tmp_writes=0` | `[本机]` |
| SC4-A-07 | `cargo test -p sc-parser sc4_docx_heading_` | 2 passed；`[1,2,3,2,1]`；`level∈1..=6` | `[本机]` |
| SC4-A-08 | `cargo test -p sc-parser sc4_docx_` | 11 passed；五组断言；噪声 0 | `[本机]` |
| SC4-A-09 | `cargo test -p sc-parser sc4_md_` | 9 passed；九组语法；`url_leak=0` | `[本机]` |
| SC4-A-10 | `cargo test -p sc-parser sc4_md_html_` | 1 passed；`alert(1)` 0；`net_hits=0` | `[本机]` |
| SC4-A-11 | `cargo test -p sc-parser sc4_nf_ -- --skip perf`；`cargo test -p sc-parser --release sc4_nf_perf_budget -- --ignored` | 3 + 1 passed；九项扫描 0；四行性能 | `[本机]`/`[本机·耗时]` |
| SC4-A-12 | `shasum` 三件；`cmp` 镜像；`--list`；`DEPS` | 哈希不变；无输出；155/40/115；`external=60` | `[本机]` |

**本轮（写 `tasks.md`）可判**：`SC4-A-01` 的条款计数（45/12，已由 H-1/H-2 的上游实测与附录 A 核对）；`SC4-A-12` 的镜像与上游哈希（产出后复核）。其余 10 项**未开始**，不得写“已验证”。

---

## 附录 E `SC4-D-01…24` → 实现任务（24 行）

| 决策 | 落点 | 子任务 |
| --- | --- | --- |
| `SC4-D-01` 入口前置 3 行分派 | §2.1.5 | 3.7 |
| `SC4-D-02` `format_hint` 入 Options | §2.2.2 | 3.2 |
| `SC4-D-03` 魔数 > content_type > 提示 | §2.1.5 | 3.6 |
| `SC4-D-04` 未知 → `NoContent + unsupported_format` | §2.6.3 | 3.6 |
| `SC4-D-05` 自建 PDF + `flate2` | §2.1.6 | 4.1–4.9 / 5.1–5.8 |
| `SC4-D-06` `coverage_bp` 万分比 | §2.1.7 | 5.8 |
| `SC4-D-07` 双栏三条件 + 通栏先行 | §2.1.6 | 5.5 |
| `SC4-D-08` 页眉页脚三条件 | §2.1.6 | 5.6 |
| `SC4-D-09` 空用户密码一次校验 | §2.1.6 | 4.4–4.9 |
| `SC4-D-10` 跨页合并启发式 | §2.1.6 | 5.7 |
| `SC4-D-11` 自建 ZIP + `quick-xml` | §2.1.7 | 6.1 / 6.3 |
| `SC4-D-12` 预检 + 解压中复检 | §2.1.7 | 6.2 |
| `SC4-D-13` 标题三级优先 + clamp | §2.1.7 | 6.4 |
| `SC4-D-14` 修订/批注排除 | §2.1.7 | 6.5 |
| `SC4-D-15` `pulldown-cmark` 配置 | §2.1.8 | 7.1 |
| `SC4-D-16` 自建 HTML 剥离 | §2.1.8 | 7.5 |
| `SC4-D-17` front matter 默认保留 | §2.1.8 | 7.6 |
| `SC4-D-18` `Stats` +4 字段 | §2.3.2 | 3.4 |
| `SC4-D-19` `WarningCode`+12 / `StripReason`+6 / 版本 1 | §2.3.2 | 3.2 |
| `SC4-D-20` `ParseOptions`+9 字段 | §2.2.2 | 3.2 |
| `SC4-D-21` 失败码零新增 | §2.6.3 | 3.8 / 4.9 |
| `SC4-D-22` `sc4_` 前缀 + `--list` 155 | §2.8 | 9.9 |
| `SC4-D-23` 合成 fixture + 生成脚本 | §2.7 | 8.1–8.9 |
| `SC4-D-24` 性能单阈值 | §2.8.5 | 9.8 |

---

## 附录 F `SC4-R-01…12` → 风险处置

| 风险 | 处置任务 | 验收/触发后动作 |
| --- | --- | --- |
| `SC4-R-01` 许可证 | 1.2 / 1.4 / 2.6 | `DENY` exit 0；仍红 → 提 T-06 裁决，**不得** `--allow` |
| `SC4-R-02` MSRV | 1.3 / 2.4 / 2.7 | 临时 crate `cargo check --offline` 0；失败降版本或提裁决 |
| `SC4-R-03` PDF 覆盖不足 | 4.1–5.8 / 9.3 | `order_hits` 不达标 → 收窄支持矩阵并登记；必要时回退 `lopdf`（依赖面重评） |
| `SC4-R-04` 解压炸弹绕过 | 6.2 / 9.5 | `zip_bomb` → `too_large` 且 `tmp_writes=0` |
| `SC4-R-05` 恶意 PDF/解密崩溃 | 4.8 / 4.9 / 5.8 / 9.3 / 9.4 | `panic=0`；失败恒 `encrypted`；**不得**降级读明文 |
| `SC4-R-06` ToUnicode 缺失 | 5.2 / 5.8 / 9.3 | `unmapped_glyph_count>0` 且无 `\u{FFFD}` |
| `SC4-R-07` 双栏误排 | 5.5 / 9.3 | 三条件 + 单栏 fallback；`interleave=0` |
| `SC4-R-08` 扫描误判 | 5.8 / 9.3 | 双阈值；`min_text_coverage` 可配 |
| `SC4-R-09` 契约破坏 T-09 | 3.2–3.5 / 10.3 | `--list` 的 `test_`=115、`INLINE=86`；变则回滚字段 |
| `SC4-R-10` fixture/L6 红 | 2.2 / 8.1 | 先扩后缀再建 fixture；`HYGIENE` 8/8 |
| `SC4-R-11` PDF 性能 | 9.8 | 四行实测；超预算如实判 `fail`，不改预算 |
| `SC4-R-12` `format_hint` 位置 | 3.2 / 10.5 | `ParseRequest` 零改；若要求改回 → `SC4-A-12` 失效，需重排 |

---

## 附录 G 12 步回滚序列（逆序，每步独立）

| 序 | 动作 | 回滚后状态 | 约束 |
| --- | --- | --- | --- |
| 1 | 删 CI 变更（本任务为零改动，仅核对） | `ci.yml` 与 T-09 一致 | 无 |
| 2 | 删 `tests/sc4_*.rs` 与 `tests/support/docsfix.rs` | `--list` 回 **115** | 先删依赖用例再删支撑 |
| 3 | 清空 4 份 `expected_block_sha256` | 指纹断言预期红 | 与 8.9 对应 |
| 4 | 删 `fixtures/docs/` | `fixtures/` 回到只有 `web/` | 必须在删 L6 后缀之前 |
| 5 | 删 `fixtures/docs/gen/README.md` | 生成说明消失 | 随第 4 步 |
| 6 | 删 `scripts/fixtures_docs/*.py` | `I-2` 回 T-09 基线 | 标准库脚本，无外部依赖 |
| 7 | 删 `contracts.py` 的 L6 3 项后缀 | L6 回 5 项 | 须在第 4 步之后 |
| 8 | 删 7 条白名单 | `whitelist` 回 54 | **先删 Cargo.toml 依赖、后删白名单 → 中间态 `stale>0`（7 条场景 `stale=7`；单条场景即 T-09 的 `stale=1`）；反之 → `unlisted>0`。必须同提交** |
| 9 | 删 `Cargo.toml` 3 依赖 + `git checkout -- Cargo.lock` | `external=53` | 与第 8 步同一提交 |
| 10 | 删 `src/internal/documents/**` + `format.rs` + `api_documents.rs` | 编译红（`pipeline/lib` 仍引用） | 先改 11 步的引用 |
| 11 | `git checkout` `api.rs`/`stats.rs`/`pipeline.rs`/`lib.rs`/`internal/mod.rs`/`rules.rs` | 回 T-09 代码基线 | 最后一步 |
| 12 | 核对 `RSCOUNT=64` / `LIBLINE=11` / `INLINE=86` / `LIST=115` / `RT-01=8` | 与 T-09 报告一致 | 只读核对 |

**最小回滚（推荐）**：只回退第 8–11 步（依赖 + 新增模块 + 契约扩展），保留 fixture 与 `sc4_` 用例（可对“未知格式 → no_content”回归），`SC4-A-03…A-10` 记“未开始”。

---

## 附录 H 收官核对（任务执行完成后必须全部成立）

```bash
find crates -name '*.rs' | wc -l                                   # 97
find crates/sc-parser/src -name '*.rs' | wc -l                     # 43
find crates/sc-parser/tests -name '*.rs' | wc -l                   # 14
wc -l crates/sc-parser/src/lib.rs                                   # 12
wc -l crates/sc-parser/src/api.rs                                   # ≤640
grep -rn '#\[test\]' crates/sc-parser/src | wc -l                   # 86
python3 -B scripts/verify_deps.py                                   # passed=9；external=60 whitelisted=59 unlisted=0 stale=0
python3 -B scripts/check_repo_hygiene.py                            # passed=8；I-1=97；violations=0
python3 -B scripts/check_ci_contract.py                             # passed=7
python3 -B -m unittest discover -s scripts/tests -t scripts         # Ran 41 tests OK
cargo deny --offline check                                          # exit 0
cargo fmt --all -- --check                                          # exit 0
cargo clippy -p sc-parser --all-targets -- -D warnings              # exit 0
cargo test -p sc-parser                                             # 149 passed; 0 failed; 6 ignored
cargo test -p sc-parser -- --list | grep -c ': test'                # 155
cargo test -p sc-parser -- --list | grep -c 'sc4_'                  # 40
cargo test -p sc-parser -- --list | grep ': test' | grep -vc 'sc4_' # 115
cargo test -p sc-parser rt01                                        # 8 passed
cargo test -p sc-parser --release sc4_nf_perf_budget -- --ignored   # 1 passed + 四行实测
find fixtures/docs -type f | wc -l                                  # 21
cmp docs/specs/sc_parser_docs/tasks.md .codeartsdoer/specs/sc_parser_docs/tasks.md  # 无输出
shasum -a 256 docs/specs/sc_parser/{spec,design,tasks}.md           # 与 0.1 基线一致
```

**T-10 的完成判据**：`SC4-A-02…A-11` 全部取得真实结论，`SC4-A-01/A-12` 的计数/隔离项通过；`SC4-A-03…A-10` 依赖 `REVIEW.md` 签署。任一项 `[未验证]/[未取得]` 时，`todo.md` 只可回填实际进度，**不得**标 100%。