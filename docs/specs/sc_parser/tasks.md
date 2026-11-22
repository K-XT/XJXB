# 编码任务清单 · sc-parser 网页正文抽取首个切片（T-09）

> 版本 **v1.2** ｜ 日期 **2026-11-21**（v1.0：2026-11-19；v1.1：同日首轮回写；v1.1.1：同日执行口径回写）｜ 状态：**已按用户裁决落定（2026-11-21：TQ-11…TQ-15 = A、TQ-2 = B、O-1 = B；未改任何 `.rs`、未移动/删除任何 fixture、未执行 cargo/测试）** ｜ 任务 **8 个主任务 / 64 个子任务**（另有**非任务编号**小节 **4A**，不计入主任务/子任务口径）
> v1.2 修订范围（2026-11-21）：按用户裁决落定 **O-1 = B（fixture 落仓库根 `fixtures/web/`）**、**TQ-2 = B（字节夹具用 `.bin/.txt`）**、**TQ-11…TQ-15 = A**；同步 `design.md` 对应回写注记，并把 5.1/5.2/5.3/5.4/5.5/5.6/6.2/8.4 的路径与验收文字改到裁决口径。**不新增/删除任何登记用例，`113` 例 / `71` 条 EARS / `16` 项验收 / `24` 个 `.rs`（`src=16 + tests=8`）口径全部不变**。
> v1.1.1 修订范围（历史）：仅解决**执行口径冲突**（TQ-12↔5.5、TQ-11/13/14/15 执行期默认分支、`expected_block_sha256` 空串阶段、5.3 后缀固定、5.1 进度清单），并登记 5.1 进度核对中发现的 **O-1 路径口径**；每条新增注记尾部均标"对 113 例口径影响 = 0"。
> 上游需求：`docs/specs/sc_parser/spec.md`（`wc -l` **1044** / 文本行 **1045**（末行无换行）/ **94,463 B** / sha256 `55171745ba9e6c225edfeab9190dd96d6292c20712d6d73a56fcd1284a9ae17c`；`SC3-E-01…71` / `SC3-A1…A16` / `Q-1…Q-13` / `C-1…C-12` / `G-1…G-8`）
> 上游方案：`docs/specs/sc_parser/design.md`（**v1.2 裁决回写后**：`wc -l` **2112** / 文本行 **2113** / **152,695 B** / sha256 `c036114ca6a87d9141e1daefb2cfa0ff6452472cbf492eed4882ebcafc2cdc2e`；v1.1 基线 `6b93835e…`（2110 行 / 151,524 B），v1.0 基线 2074 行 / 144,741 B / `24f41984…`；v1.2 只改 TQ-11…TQ-15 与 O-1/TQ-2 直接相关小节，**0 删除登记用例**）
> 上游基线（本轮**只读**）：`docs/specs/workspace_skeleton/{spec,design,tasks}.md` · `docs/specs/sc_core_domain/{spec,design,tasks,report}.md` · `docs/specs/sc_store/{spec,design,tasks,report}.md`
> 用户裁决：**Q-1 = A（引入 `scraper`，版本/K/许可证/MSRV 未实测，任务 1 第一步实测钉住）**；**U-01（不改 `sc-core`，`SC3-A16` 映射只覆盖 2 字段，缺口登记）**；**U-02（新增 L6 测试夹具层，`fixtures/**` 允许 `.html/.json/.md`）**；**U-03（性能 50 ms 目标 / 200 ms 门限，超 50 记黄、超 200 判红）**；**Q-2/Q-3/Q-4/Q-5/Q-6/Q-13 按 `spec.md` 默认口径**（其中 Q-13 的"单页 ≤50 ms"按 U-03 落为**目标值**，不改为门限）。
> 编号规则：主任务递增（1→8），子任务 `主.子`，**只有两层**；一个子任务只改一处关注点，可单独验收、可单独回滚。
> 本清单**不新增、不改写**任何 `SC3-E-*`、`SC3-A*`、`Q-*`、`C-*`、`G-*`、`U-*`、`D-*`，也不改 T-06/T-07/T-08 的任何条款与文件。
> **v1.1 增补**：`4A` 是**实现偏差登记小节**，不是主任务编号，不参与"8 主任务 / 64 子任务"计数；本节全部新增条目均标注 **"对 113 例口径影响 = 0"**（不增删登记用例、不改 71 条 EARS、不改 16 项验收）。

---

## 0. 基线、执行口径与写入边界

### 0.1 起始事实（2026-11-19 实测；命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| G-01 | `find crates -name '*.rs' \| wc -l` | `41` | 0 |
| G-02 | `wc -l crates/sc-parser/src/lib.rs` | `3`（仅 `//!` 三行） | 0 |
| G-03 | `cat crates/sc-parser/Cargo.toml` | 依赖仅 `sc-core = { workspace = true }`；**无** `[dev-dependencies]` | 0 |
| G-04 | `python3 -B -c` 解析 `Cargo.lock` | `lock_packages=11`：`libc`、`redb` + 9 个成员 | 0 |
| G-05 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`packages=11 external=2 whitelisted=2 unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76…5dcdc9` | **0** |
| G-06 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`files=75`；`I-1 rust_sources=41`、`I-2 16`、`I-3 16 all_in=tool_layer`、`I-4 0`；`check_skeleton_size :: entries=9 checked=8 violations=0` | **0** |
| G-07 | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0`；`verify_tasks=6 violations=0` | **0** |
| G-08 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 33 tests in 0.330s` / `OK` | **0** |
| G-09 | `cargo test -p sc-parser` | `running 0 tests`（lib）+ `running 0 tests`（doctest）；`0 passed; 0 failed` | **0** |
| G-10 | `cargo test -p sc-store` | `88 passed / 4 ignored / 0 failed`（`sc_store/report.md` §1 记录；**本轮未复跑**） | 0（前序） |
| G-11 | `cargo test -p sc-core` | doctest 阶段 `rustdoc` ICE（`the compiler unexpectedly panicked`） | **101**（前序） |
| G-12 | `ls fixtures` | `No such file or directory` | 1 |
| G-13 | `command -v just cargo-nextest cargo-deny` | 三者**均无输出**（未安装） | 1 |
| G-14 | `cargo add scraper --dry-run -p sc-parser` | `Couldn't resolve host name (index.crates.io)`；`download of config.json failed` | **101** |
| G-15 | `grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` | `71` | 0 |
| G-16 | `cmp` 两侧镜像 | `docs/specs/sc_parser/{spec,design}.md` 与 `.codeartsdoer/` 逐字节一致（同 sha256） | 0 |
| G-17 | `wc -l crates/sc-parser/src/{api,pipeline}.rs crates/sc-parser/src/internal/{dom,strip}.rs` | `502` / `483` / `425` / `420`（对应上限 340/220/320/380） | 0 |
| G-18 | `find crates/sc-parser/src -name '*.rs' \| wc -l`；`find crates/sc-parser/tests -name '*.rs' \| wc -l` | `16` / `8` → **24 文件口径成立**（未新增第 25 个文件） | 0 |
| G-19 | `grep -rn '#\[test\]' crates/sc-parser/src \| wc -l` | `86`（api 4 + decode 16 + precheck 3 + dom 4 + candidate 6 + strip 18 + signature 3 + blocks 13 + metadata 12 + confidence 4 + stats 3） | 0 |
| G-20 | `cargo test -p sc-parser --lib`（**用户本机实测报告，未附原始输出；本轮未复跑**） | `86 passed; 0 failed` | 0 |
| G-21 | `cargo test -p sc-parser --test boundary`（**用户本机实测报告，未附原始输出；本轮未复跑**） | `1 passed`（`test_canary_parse_minimal_html`） | 0 |
| G-22 | `cargo check --workspace --all-targets`；`cargo clippy --workspace --all-targets -- -D warnings`（沙箱，**主线实测，本轮未复跑**） | 两条均 exit 0 | 0 |
| G-23 | `grep -n 'LayoutTable' crates/sc-parser/src/api.rs`；`grep -rn 'Wordlist' crates/sc-parser/src \| wc -l` | `378`（1 处）/ `0` | 0 |
| G-24 | `grep -n 'struct PartialStats' -A 8 crates/sc-parser/src/api.rs` | `input_bytes` / `node_count: Option<usize>` / `max_depth_seen: Option<u16>`（**3 字段，无 `confidence`**） | 0 |

> **G-20/G-21/G-22 的证据等级**：G-20/G-21 为**用户本机实测报告**（未附原始输出），G-22 为**主线沙箱实测**；**本轮（v1.1 文档修订）未复跑**——本轮用户约束为"禁止执行会改动代码或产物的命令"。`G-17`–`G-19`、`G-23`、`G-24` 为本轮只读复测结果，可用命令原文重放。

**由 G-09/G-10/G-11 得出的硬口径**（与 `spec.md` 附录 C-11 的"本机 `cargo test` exit 101"表述不同，必须并列）：

1. 本机**能运行 `#[test]`**：`cargo test -p sc-parser` 退出 0（0 用例），`sc-store` 前序实测 88 passed。
2. `sc-core` 的 101 来自 **doctest 阶段 rustdoc ICE**，不是链接失败；因此 `cargo test -p <crate>` 可用，`cargo test --workspace` 仍可能因 `sc-core` doctest ICE 失败（`SC3-A2` 的取证口径见 6.7）。
3. 本机 `#[test]` 可跑**不等于** T-09 的 113 例能整体通过——F-7 为 0 用例。**任务 3.8 必须先落 canary**，由实测决定后续验收标 `[本机]` 还是 `[仅 CI]`。

**由 G-14 得出的硬口径**：沙箱**无外网**。`scraper` 的**版本、传递依赖数 K、SPDX 许可证、MSRV 全部未实测**。本清单凡涉及这四项，一律写"**未实测**"，**不估算 K、不预填版本号**（`SC3-E-69` 明确要求实测）。

### 0.2 执行口径标记

| 标记 | 含义 | 判定方式 |
| --- | --- | --- |
| `[本机]` | 当前环境可直接跑出真实退出码 | `cargo check/test/fmt/clippy/tree/metadata`、`python3 -B` 脚本、`grep/sh` 静态扫描 |
| `[本机·耗时]` | 本机可跑但需 `--release` 编译或大语料，超过 120 s 记"未验证"并转 CI | `--release` 的性能与变异用例 |
| `[阻塞-无外网]` | 本机**不可执行**，需联网或 vendor 目录 | `cargo add`/`cargo fetch`/`cargo metadata`（含 registry 解析） |
| `[仅 CI]` | 必须 `cargo nextest`/`cargo deny`/`just` 或依赖 CI 缓存 | `cargo nextest run`、`cargo deny check`、`just <task>` |
| `[手工]` | 人工核对后留痕，不可自动化 | 金标 `must_include`/`must_exclude`、`REVIEW.md`、`expected_block_sha256` 首版 |

> `[阻塞-无外网]` 项在联网前必须写"**未实测**"；`[仅 CI]` 项必须写"**未验证**"并附补齐命令；`[手工]` 项必须写核对人与结论。四者不得互相顶替（`spec.md` §5.7.5-4/-5）。

### 0.3 写入边界（产出阶段 vs 任务执行阶段）

| 对象 | 本清单**产出阶段**（写 `tasks.md`） | 本清单**任务执行阶段** |
| --- | --- | --- |
| `docs/specs/sc_parser/{spec,design}.md` | **不改** | **任何任务都不得改**（硬约束）；发现冲突只在 `report.md` 登记 |
| `.codeartsdoer/specs/sc_parser/{spec,design}.md` | **不改** | 不改（`tasks.md` 两侧镜像由 8.5 核对） |
| `docs/specs/{workspace_skeleton,sc_core_domain,sc_store}/**` | **不改** | **任何任务都不得改**；跨规格计数只并列、不回填 |
| 根 `Cargo.toml` | **不改** | **任何任务都不得改**（`members` 仍 9，`EXPECTED_MEMBER_COUNT=9`） |
| `crates/sc-parser/Cargo.toml` + `Cargo.lock` | **不改** | **仅 2.4 可改**（新增 `scraper = "=X.Y.Z"` 一行；`Cargo.lock` 由 cargo 重算） |
| `crates/sc-parser/src/**` | **不改**（41 个 `.rs` 不变） | 任务 3 新建 15 个 `.rs`、改 `lib.rs`；任务 4 填实现 |
| `crates/sc-parser/tests/**` | **不改**（不存在） | 任务 3/5/6 新建 8 个 `.rs` |
| `fixtures/**` | **不改**（不存在） | **仅任务 5** 新建（且必须在 2.7 的 L6 落地之后） |
| `scripts/scverify/contracts.py` | **不改** | **仅 2.4**（白名单数据）与 **2.7**（L6 数据）可改 |
| `scripts/scverify/{scan,__init__}.py`、`scripts/verify_deps.py`、`scripts/check_repo_hygiene.py` | **不改** | **默认不改**；仅 2.8 分支命中时才改 `scan.py`，并须重新登记 sha256 |
| `deny.toml` | **不改** | **不改**；许可证不在 allow 列表时提 T-06 裁决（C-12），**不得**用 `--allow` 绕过 |
| `.github/workflows/ci.yml` | **不改** | **仅 7.7** 可改（新增性能步；不得动 required/skipped marker） |
| `docs/todo.md` | **不改** | **仅 8.5** 可改 T-09 一行（第 59 行） |
| `docs/specs/sc_parser/report.md` | **不创建** | **仅任务 8** 创建 |

**产出阶段自检命令（本清单落盘后必须仍成立）**：

```bash
find crates -name '*.rs' | wc -l                      # → 41
wc -l crates/sc-parser/src/lib.rs                      # → 3
python3 -B -c 'import tomllib,pathlib;d=tomllib.loads(pathlib.Path("Cargo.lock").read_text());print(len(d["package"]))'  # → 11
shasum -a 256 docs/specs/sc_parser/spec.md             # → 55171745…ae17c
shasum -a 256 docs/specs/sc_parser/design.md           # → c036114c…dc2e（v1.2；v1.1 为 6b93835e…814）
cmp docs/specs/sc_parser/spec.md .codeartsdoer/specs/sc_parser/spec.md   # → 无输出
```

### 0.4 待确认项（TQ-2、TQ-11…TQ-15 与 O-1 已裁决；其余执行期必须回填，不得静默）

| 编号 | 项 | 现状（证据） | 处理任务 |
| --- | --- | --- | --- |
| **TQ-1**（P0） | `scraper` 版本 / K / 许可证 / MSRV | **未实测**（G-14 无外网；`design.md` §2.4.3） | 1.1–1.4；失败走 1.5 |
| **TQ-2**（P0） | **L6 允许后缀口径冲突**：`design.md` §2.7.1 的 `edge/` 需要 `.bin`（`gbk_page.bin`/`empty.bin`/`bom_only.bin`/`invalid_utf8.bin`）与 `.txt`（`whitespace.txt`），`spec.md` §5.7.2 明确要求"GBK 用例以字节数组形式存放（`gbk_page.bin`）" | **已裁决 B（用户 2026-11-21 确认）**：采用白名单已支持的原始字节后缀——`empty.bin`/`bom_only.bin`/`gbk_page.bin`/`invalid_utf8.bin`/`whitespace.txt`，其余 7 组仍用 `.html`；`scripts/scverify/contracts.py:476` 已含 `.bin`/`.txt`，无需新增白名单条目。文件名语义 = **后缀承载字节类型**，非实现偏好（2.12、5.3）。**对 113 例口径影响 = 0** |
| **TQ-3**（P1） | **`.rs` 计数**：`design.md` §2.1.3 写"新增 24 → 41→65"，但 `src/lib.rs` 已存在，实际新增为 15（src）+ 8（tests）= **23** → **64** | 2.1.3 的 24 个文件中 `lib.rs` 属"修改"而非"新增"（G-02/G-01） | 3.1–3.7、7.6 按 **64** 验收；`report.md` 并列"设计预测 65 / 实测 64"（8.1） |
| **TQ-4**（P1） | **113 之外的两个用例**：`design.md` §2.9.2 登记 113（4 `#[ignore]`），但 §2.9.4/D-18 另有 canary、§2.10.1 另有 `mutation_` 用例，两者均不在 113 内 | §2.9.2 合计 113 不含 canary 与 mutation | 6.1 定义**三分法**：`design_registered=113` / `harness_canary=1` / `mutation_corpus=1`；`SC3-A3` 以 113 判定，另两名额必须列名 |
| **TQ-5**（P1） | `SC3-A16` 的 `mapping_ok=true` **不可达** | `sc-core::Source` 实际字段无 `published_at`/`language`/`content_text`（`design.md` §2.3.3，F-14） | 4.8、7.6、8.2 写 `mapping_ok=2/5`；**不伪造 5/5** |
| **TQ-6**（P1） | **性能双口径**：50 ms 目标（Q-13）/ 200 ms 门限（`SC3-E-01`） | `design.md` §2.11.3、U-03 | 6.4、7.4、8.3 三档 verdict：`达标/达门限未达目标/未通过` |
| **TQ-7**（P2） | `FailureCode` 实为 **9 变体**（含 `InvalidOption`），`SC3-E-58` 字面要求 8 码 | `design.md` §2.1.4.1、D-19 | 3.3、6.1 断言"8 个解析码 + `InvalidOption` 单列"，报告登记偏差 |
| **TQ-8**（P2） | `ParseOptions.reference_year` 为 **新增可选字段**（U-04），`spec.md` §6.5 未登记 | `design.md` §2.5.1、U-04 | 3.3 落地；8.1 登记"新增可选字段，符合 `SC3-E-08`"；`SC3-E-20` 的越界表含 `reference_year` |
| **TQ-9**（P2） | 运行时**不做 Unicode NFC**（U-06）；html5ever 对非法/未知实体的精确行为未实测（U-10） | `design.md` §2.7.4、§2.1.4.2 | 5.7 写 `nfc=not_applied`；4.1 的实体用例以实测输出为准，不预设 |
| **TQ-10**（P3） | CI 第 7 步 `cargo-deny@0.21.0` 结果**未取得**；第 14 步 `[skipped][T-09]` marker 必须保留 | `spec.md` G-5、`design.md` U-11 | 2.4/7.7 记"未取得结果"；7.7 只改注释不改 marker |
| **TQ-11**（P0，v1.1 新增） | **DV-1 行数超上限**：`api.rs` 502（限 340）、`pipeline.rs` 483（限 220）、`dom.rs` 425（限 320）、`strip.rs` 420（限 380）；但 24 文件口径成立、`src` 总量 3,717（限 4,100） | G-17/G-18；0.5 "超限应拆子模块"与"不得新增第 25 文件"互相牵制 | **已裁决 A（用户 2026-11-21 确认）**：上限放宽为 `api≤520` / `pipeline≤500` / `dom≤440` / `strip≤440`，并明确 **24 文件口径优先于单文件行数**（4A/DV-1、`design.md` §2.9.5）。**对 113 例口径影响 = 0** |
| **TQ-12**（P0，v1.1 新增） | **DV-2 `StripReason` 实为 9 变体**（含 `LayoutTable`），缺 `Wordlist`；`design.md` §2.1.4.5 原写"8 变体、不允许第 9 个" | `api.rs:366-385`；阶段 2 复用 `Structural`（`strip.rs:158-179`） | **已裁决 A（用户 2026-11-21 确认）**：`design.md` §2.1.4.5 与 `D-09` 改为"**9 变体 = 8 个阶段语义 + `LayoutTable`（D-11）**；阶段 2 `wordlist` 复用 `structural`，不单列变体"（4A/DV-2、5.5）。**对 113 例口径影响 = 0** |
| **TQ-13**（P0，v1.1 新增） | **DV-3 `PartialStats` 无 `confidence`**，`SC3-E-57`"阈值下保留 confidence 与 stats"不可达；G-12 仅 `detail=Some("confidence")` | `api.rs:243-250`、`pipeline.rs:142-145` | **已裁决 A（用户 2026-11-21 确认）**：`PartialStats` 改为"三计数 + 新增可选 `confidence: Option<u8>`"，向后兼容、**不提升 `CONTRACT_VERSION`**；实现待补（本轮不改代码），落点 `design.md` §2.2.2 E-3、§2.3.2 D-16。**对 113 例口径影响 = 0** |
| **TQ-14**（P1，v1.1 新增） | **DV-4 统计口径**：`node_count` 只计元素、`max_depth_seen` 以 `html` 为 0；`design.md` §2.1.4.3 原要求"元素+文本、html 为 1" | `dom.rs:143-166`；`test_node_count_exact=6`、`test_max_depth_seen=4`（`dom.rs:394-405`） | **已裁决 A（用户 2026-11-21 确认）**：`design.md` §2.1.4.3 / §2.6.4 口径改为"`node_count` = 元素节点数、`max_depth_seen` 以 `html` 为 0"，原 v1.0 口径保留为历史说明（4A/DV-4）。**对 113 例口径影响 = 0（例数不变）** |
| **TQ-15**（P1，v1.1 新增） | **DV-5 `class="header"` 任何位置不剥**；`design.md` §2.1.4.5 例外原只写"article/main 内不剥" | `strip.rs:158-179`；`test_wordlist_ad_not_in_header`（`strip.rs:302-304`） | **已裁决 A（用户 2026-11-21 确认）**：保留用例，`design.md` §2.1.4.5 阶段 2 例外改写为"`header` 作为 `class`/`id`/`role` 词在任何位置不剥；仅 `header` 标签在 `article`/`main` 外按结构性剥离"（4A/DV-5）。**对 113 例口径影响 = 0** |

> **TQ-2 与 O-1 均已裁决**：**TQ-2 = B**（采用白名单已支持的 `.bin/.txt` 原始字节后缀）、**O-1 = B**（fixture 落仓库根 `fixtures/web/`）。两条裁决共同使 `check_file_whitelist` 恢复为绿；路径与字节语义的落地细节见 5.3 与下表后的 **O-1**。

> **执行口径（v1.2，2026-11-21｜TQ-11…TQ-15）**：**已裁决 A（用户 2026-11-21 确认）**——TQ-11 放宽行数上限、TQ-12 改 `design.md` 口径为 9 变体 + wordlist 复用 structural、TQ-13 `PartialStats` 增 `confidence: Option<u8>`、TQ-14 改 `design.md` 统计口径、TQ-15 保留用例并回写 `design.md` 例外。各条均保留"若否决则回改对应小节 + 受影响的 5.x 验收文字并重跑"的回滚说明；**不再保留任何暂定表述**。本条不新增任务编号、不增删用例，**对 113 例口径影响 = 0**。

> **O-1（路径口径，v1.1.1 登记、v1.2 裁决）**：**已裁决 B（用户 2026-11-21 确认）——fixture 落仓库根 `fixtures/web/`**，与 `design.md` §2.7.1、L6 的 `path_prefixes=("fixtures/",)`（`scripts/scverify/contracts.py:472`）一致。已写的 6 个 HTML 当前仍在 **`crates/sc-parser/fixtures/web/`**（实测 `find crates/sc-parser/fixtures/web -maxdepth 1 -name '*.html' | wc -l` → `6`），**文档中不执行移动**；交付动作为：把 6 个 HTML 由 `crates/sc-parser/fixtures/web/` 移到 `fixtures/web/`，随后以 `find fixtures/web -maxdepth 1 -name '*.html' | wc -l` → `6` 与 `python3 -B scripts/check_repo_hygiene.py` → `passed=8 failed=0` 复核。根因与修正：测试读取改以**仓库根**为基准——`tests/support/fixture.rs` 的 `path()` = `env!("CARGO_MANIFEST_DIR")` 的**上两级**（`crates/sc-parser` → 仓库根）再拼 `fixtures`，即 `Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")`（见 5.1/5.5/6.2）；`check_file_whitelist` 的 `iter_files(root)` 仍用**仓库根相对路径**（`scripts/check_repo_hygiene.py:36-48`）。裁决前的实测证据保留：`layer_of('crates/sc-parser/fixtures/web/news_portal.html')` → `None`，`check_repo_hygiene.py` → `passed=7 failed=1`、`violations=6`。**对 113 例口径影响 = 0**（路径与用例数无关）。

### 0.5 任务总览

**总览-1 分组、计数与文件映射**

| 组 | 主任务 | 子任务数 | 覆盖文件 | 一句话目标 |
| --- | --- | --- | --- | --- |
| A 实测并钉住 `scraper` | 1 | 5 | 0（临时目录，仓库零变更） | 得到 `scraper=X.Y.Z` / `K` / `license` / `msrv` 四项事实，或明确"未实测" |
| B 白名单与夹具层 | 2 | 12 | 改 2（`contracts.py` 两处数据）+ 改 2（parser 清单、lock）+ 改 1（`test_verify_deps.py`）+ 改 1（`test_repo_hygiene.py`） | `external=2+K` 全程门禁绿；`fixtures/**` 获 L6 合法层 |
| C 模块骨架 | 3 | 8 | 新建 15 `src/*.rs` + 8 `tests/*.rs`，改 `lib.rs` | 入口 11 行、24 文件就位、`cargo check` 绿、canary 可跑 |
| D 抽取算法与输出契约 | 4 | 13 | 填满 `internal/*` + `pipeline`/`api` | 86 个内联用例绿，闸门顺序=失败优先级 |
| E fixture 与 RT-01 | 5 | 7 | `fixtures/**` **33 文件**（10 页 + 10 金标 + 12 边界 + 1 `REVIEW.md`）+ `tests/rt01.rs` | 10 页 + 金标 + 8 个 RT-01 指标用例 |
| F 测试 113 例 | 6 | 7 | 补 `tests/boundary|determinism|perf.rs` | 113 例登记齐、零 dev 依赖、本机/CI 判定明确 |
| G 跨规格校验 | 7 | 7 | 改 1（`ci.yml`） | `SC3-A4…A16` 全部逐项取证 |
| H 报告 | 8 | 5 | 新建 `report.md`，改 `todo.md` T-09 行 | 四项依赖证据 + 16 项验收 + 缺口清单 |
| **合计** | **8** | **64** | **23 新建 `.rs` + 1 修改 `lib.rs` + 2 脚本数据 + 1 CI** | — |

**文件数核对（TQ-3）**：`src/**` 清单 16 个（含已存在的 `lib.rs`）→ **新增 15**；`tests/**` **新增 8**；合计新增 **23**，`.rs` 总数 **41 + 23 = 64**。`design.md` §2.1.3 的"24 新增 / 65"把 `lib.rs` 计为新增，属口径差异，**不得**为凑 65 而多建 1 个文件。

**代码规模上限（`design.md` §2.1.3，评审红线，非规格条款）**：`lib.rs` ≤15（实际 11）；`api.rs` ≤340、`pipeline.rs` ≤220、`rules.rs` ≤420、`internal/mod.rs` ≤40、`decode.rs` ≤300、`precheck.rs` ≤160、`dom.rs` ≤320、`candidate.rs` ≤300、`strip.rs` ≤380、`signature.rs` ≤200、`blocks.rs` ≤440、`metadata.rs` ≤320、`confidence.rs` ≤180、`text.rs` ≤240、`stats.rs` ≤200；`tests/support/mod.rs` ≤80、`support/fixture.rs` ≤140、`support/json.rs` ≤220、`support/sha256.rs` ≤200、`rt01.rs` ≤300、`boundary.rs` ≤320、`determinism.rs` ≤160、`perf.rs` ≤120。`src` 总量 ≤4,100 行、`tests` ≤1,540 行。超限应拆子模块，**不得**把 `lib.rs` 写成 16 行。

> **实测回写（v1.1）**：上述 24 个上限中有 **4 个已被实现突破**——`api.rs` 502 / `pipeline.rs` 483 / `dom.rs` 425 / `strip.rs` 420（G-17）；其余 20 个均在限内，`src` 总量 **3,717 ≤ 4,100**。因"拆子模块"会新增第 25 个文件、破坏 24 文件口径（G-18），该冲突登记为 **4A/DV-1 → TQ-11**，**已裁决 A**：四文件上限放宽为 `api≤520` / `pipeline≤500` / `dom≤440` / `strip≤440`，且 **24 文件口径优先于单文件行数**（见 `design.md` §2.9.5）。

**总览-2 关键依赖链**

```text
1 ─► 2.1 ─► 2.2 ─► 2.3 ─► 2.4 ─► 2.5 ─► 2.6
                                     │
2.7 ─► 2.8 ─► 2.9 ─► 2.10 ─► 2.11 ─► 2.12   （L6 线，独立，只需在 5.1 之前）
                                     │
                                     ▼
                        3.1 ─► 3.2 ─► 3.3 ─► 3.4 ─► 3.5 ─► 3.6 ─► 3.7 ─► 3.8
                                     │
                                     ▼
                        4.1 … 4.13 ─► 5.1 … 5.7 ─► 6.1 … 6.7 ─► 7.1 … 7.7 ─► 8.1 … 8.5
```

**总览-3 顺序硬约束**

| 步 | 必须在此顺序 | 若颠倒的后果 |
| --- | --- | --- |
| ① 实测依赖（1） | 最先，**只读** | 无法钉版本；估算 K 直接违反 `SC3-E-69` |
| ② 空白名单（2.1）+ 确认判定（2.2） | 在 2.3/2.4 之前 | 新判定裸奔；或先加依赖导致 `unlisted>0` |
| ③ mutation（2.3） | 在 2.4 之前 | 红窗口出现时无法区分"数据错"与"判定错" |
| ④ 加依赖 + 回填白名单（2.4） | 在 3.5（`dom.rs` 骨架含 `use scraper`）之前 | `cargo check` 直接失败 |
| ⑤ L6（2.7） | 在 5.1（建 `fixtures/`）之前 | `check_file_whitelist` 立即红（`files` 增加 + 未归层） |
| ⑥ 骨架（3） | 在 4、5、6 之前 | 用例无处安放；入口超 15 行风险 |
| ⑦ canary（3.8） | 在 4 之前 | 无法判定后续用例是"逻辑失败"还是"环境不可跑"（D-18） |
| ⑧ fixture（5） | 在 6.2（`test_a11_*` 文件型用例）之前 | 边界用例只能全内联，RT-01 不成立 |
| ⑨ 报告（8） | 最后 | 数字无出处，无法复核 |

**总览-4 通用探针（仓库根执行，后文直接引用）**

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `RSCOUNT` | `find crates -name '*.rs' \| wc -l` | 骨架后 **56**；全量后 **64**（TQ-3） |
| `LIBLINE` | `wc -l crates/sc-parser/src/lib.rs` | 骨架后 **11**；回滚后 **3** |
| `DEPS` | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0` + `packages=… external=… whitelisted=… unlisted=0 stale=0` |
| `HYGIENE` | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0` + `files=…` + `I-1 rust_sources=…` |
| `CIC` | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0` |
| `UNIT` | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran <N> tests` + `OK`（基线 **33**） |
| `CHECK` | `cargo check -p sc-parser --all-targets` | 退出码 0 |
| `CLIPPY` | `cargo clippy -p sc-parser --all-targets -- -D warnings` | 退出码 0 |
| `FMT` | `cargo fmt --all -- --check` | 退出码 0 |
| `TESTP` | `cargo test -p sc-parser` | 退出码 0；`test result: ok` |
| `LIST` | `cargo test -p sc-parser -- --list` | 用例名清单（计数口径见 6.1） |
| `TREE` | `cargo tree -p sc-parser --edges normal --prefix none \| sort -u` | 含 `sc-core`、`scraper` + K 条传递依赖 |
| `SHAPE` | `python3 -B -c` 解析 `crates/sc-parser/Cargo.toml` | `deps=[('sc-core',…),('scraper','=X.Y.Z')]` |
| `SHA(f)` | `shasum -a 256 <f>` | 与基线逐字比对（见 0.1 与各任务） |

**0.1 关键文件 sha256 基线（回滚与隔离核对用，写入本清单时刻实测）**

| 文件 | sha256 |
| --- | --- |
| `Cargo.toml` | `d87928ad443e54c6860d42ae93890a4fb1122af91c0ca662b38ae3d09326f565` |
| `Cargo.lock` | `bdc47f1ad3b2bacd5aac23fb6e4b28d459ba118a57217a13ae6234a6b842aeee` |
| `crates/sc-parser/Cargo.toml` | `645571d2b8714d0f8dd28a9e2ba4e0ef8e124977b16f643dacad0f40cd40cbc1` |
| `crates/sc-parser/src/lib.rs` | `c33b3a3a1941127b0bc376da51f2e46dcdab59586f33731f201da956b3c5fac0` |
| `deny.toml` | `d4c8ce359bd3d3d20bc3c80562812b4d5ce797f0af3c02d1ed9224d45607e6b5` |
| `rust-toolchain.toml` | `93188b209fd7ea92c66cf932016012609292814b63a3fa34cc33b55a23eb5be1` |
| `scripts/scverify/contracts.py` | `e4bc1628708ce5f50ddaef318cc86622424017e85e54cb72b1c7a91101988a13` |
| `scripts/scverify/scan.py` | `9bbebb109373c6f38173e1e1ef68ac743b43c9a9d38ce3ea8cbbdfa5c7edb303` |
| `scripts/check_repo_hygiene.py` | `0ecf79d3ffc32b71365f0b0259639ca9a2b6c2bc000d283528f5e1d660f16135` |
| `scripts/verify_deps.py` | `909dfa89b9715870aa7235ffd6b6fd7474f864f2d2411429c6241e61e51b63bf` |
| `docs/todo.md` | `6646d4aa2d429062562a581a2443702fd2a3dc3da1b50eaab878181880c1a7c1` |

---

## 1. 实测并钉住 `scraper`（`SC3-E-69`，Q-1=A 的前置事实）

**目标**：把"引入哪个版本、带多少传递依赖、什么许可证、MSRV 多少"从**未知**变成**实测事实**，且**不修改仓库任何文件**。
**组内依赖**：1.1 → 1.2 → 1.3 → 1.4；1.5 是可随时进入的失败分支。**组外前置**：无。
**组级验收**：决议单五项齐全（`scraper=X.Y.Z`、`transitive=K`、`external=2+K`、`msrv`、`license`）；`git status --short` 对仓库**零变更**（探测只在 `$TMPDIR`）。
**禁止**：本组任何子任务都不得执行会写清单的 `cargo add`；只能 `--dry-run` 或在**临时目录**内操作。**不得**据记忆填版本号。

### 1.1 确认包索引可达并取候选版本
- [ ] 记录 `scraper` 候选版本，判定"可实测 / 离线不可测"
  - **目标**：得到"候选版本存在"的事实，或明确"离线不可测"。
  - **文件**：无（只读探测）。
  - **验收 `[阻塞-无外网]`**：`cargo search scraper --limit 1` → 首行形如 `scraper = "X.Y.Z"`，退出码 0；若输出含 `Couldn't resolve host name` / `download of config.json failed`（G-14），记 `scraper=未实测`，**立即转 1.5**，不得填任何版本号。
  - **条款**：`SC3-E-69`；`design.md` §2.8.2 步 1、§2.4.3、§0.1 F-10。
  - **回滚**：无（无写入）。

### 1.2 `cargo add --dry-run` 取精确版本
- [ ] 在 `sc-parser` 上下文 dry-run，读取"将加入的确切版本"
  - **目标**：确认 `=X.Y.Z` 中的 `X.Y.Z`，并证明探测无副作用。
  - **文件**：无（`--dry-run` 不落盘）。
  - **验收 `[阻塞-无外网]`**：`cargo add scraper --dry-run -p sc-parser` → 输出含 `Adding scraper vX.Y.Z`；随后 `SHA(crates/sc-parser/Cargo.toml)` = `645571d2…` 且 `SHA(Cargo.lock)` = `bdc47f1a…`（与 0.1 基线逐字节相同）。若 dry-run 已意外写文件（异常），立即 `git checkout -- crates/sc-parser/Cargo.toml Cargo.lock` 并判本任务失败。
  - **条款**：`SC3-E-69`；`design.md` §2.4.3、§2.8.2 步 1。
  - **回滚**：无；异常时按上述 `git checkout`。

### 1.3 临时 crate 实测 K、包名清单与许可证
- [ ] 用一次性临时 crate 做完整解析，统计 `transitive=K` 与 `external=2+K`
  - **目标**：用**真实解析**（不是估算）得到传递依赖条数、包名集合与 SPDX。
  - **文件**：无（全部在 `$TMPDIR` 的一次性子目录；用完删除）。
  - **验收 `[阻塞-无外网]`**（联网后执行）：
    ```bash
    tmp=$(mktemp -d) && cd "$tmp" && cargo new probe --lib >/dev/null
    # 在 probe/Cargo.toml 写 scraper = "=X.Y.Z"（版本取 1.2）
    cargo fetch && cargo metadata --format-version 1 > meta.json
    python3 -B -c 'import json;m=json.load(open("meta.json"));ps=m["packages"];print("scraper=",[p["version"] for p in ps if p["name"]=="scraper"]);print("transitive=",len(ps)-2);print("external=2+",len(ps)-1);print("licenses=",sorted({(p["name"],p.get("license")) for p in ps}))'
    cargo tree --edges normal --prefix none | sort -u
    ```
    → 打印 `transitive=K`（`K = packages - 2`：probe 自身 + `scraper` 之外的包数）；包名清单**逐条**列出（后续 2.4 白名单逐条对照）；`licenses` 给出每条 `(name, SPDX)`。
  - **条款**：`SC3-E-69`（"K 必须实测，不得估算"）；`design.md` §2.4.3、§2.8.2 步 1、§2.8.3。
  - **回滚**：`rm -rf "$tmp"`；`git status --short` 证明仓库零变更。

### 1.4 许可证判定与钉版本决议单
- [ ] 逐条核对 SPDX ⊆ `deny.toml` 的 allow 列表，并产出唯一取值来源
  - **目标**：把 1.1–1.3 的事实固化为**唯一取值来源**；后续任务只能引用，不得另行估算。
  - **文件**：无（决议单内容进任务 8.1 的 `report.md` 草稿区）。
  - **验收 `[手工]`**：决议单含且仅含五项：`scraper=X.Y.Z`、`transitive=K`、`external=2+K`、`msrv=<x.y>`、`license=<SPDX>`；逐条比对 `deny.toml:8-17` 的 8 项 allow（`MIT`/`Apache-2.0`/`Apache-2.0 WITH LLVM-exception`/`BSD-2-Clause`/`BSD-3-Clause`/`ISC`/`Unicode-3.0`/`Zlib`），给出 `license_ok=true|false`。辞句自检：`grep -nE '约|估计|预计|大概' 决议单` → **0**。
  - **验收 `[手工]`（MSRV）**：`msrv ≤ 1.85`（`rust-toolchain.toml` 锁 1.85.0、`rust-version.workspace`）；若 `> 1.85`，**不得**自行改 `rust-toolchain.toml`，记 `RK-3` 并转用户裁决。
  - **条款**：`SC3-E-69`；`design.md` §2.4.3、§2.8.2 步 1、`spec.md` C-12。
  - **回滚**：无（纯文档）。

### 1.5 无外网失败分支（可随时进入）
- [ ] 固化"不可实测"的证据与降级路径，避免后续任务误以为依赖已可用
  - **目标**：把 G-14 的失败变成**可复核的阻塞证据**，并把可推进的任务集合写清。
  - **文件**：无（证据进 8.1 的"未验证项"）。
  - **验收 `[本机]`**：记录 `cargo add scraper --dry-run -p sc-parser` 的**原文 + exit 101**；再记录 `cargo add scraper --offline --dry-run -p sc-parser` 的报错原文（证明离线也无缓存）。
  - **验收 `[手工]`**：列出**可推进**集合 = {3.1, 3.2, 3.3, 3.4, 3.6, 3.7, 3.8, 4.1, 4.2, 4.9, 4.10, 4.11, 4.13, 2.7–2.12, 5.1–5.4（纯 HTML 编写）}；**挂起**集合 = {2.4, 2.5, 3.5 的 `use scraper` 部分, 4.3–4.8, 5.5–5.7, 6.2–6.7, 7.2, 7.4, 7.6}。
  - **条款**：`SC3-E-68/69`；`design.md` §2.11.1 RK-5、§2.13.2 V-1…V-4。
  - **回滚**：无。

---

## 2. 白名单与夹具层：依赖五步 + L6 落地（`SC3-E-69/71`、U-02）

**目标**：让"引入 `scraper` 后 `external=2→2+K`"与"`fixtures/**` 进入卫生白名单"两件事**全程门禁为绿**，且**不改任何判定逻辑**（只追加数据）。
**组内依赖**：2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 2.6（依赖线，严格串行）；2.7 → 2.8 → 2.9 → 2.10 → 2.11 → 2.12（L6 线，独立，只需在 5.1 之前）。
**组外前置**：任务 1（2.4 需要 1.4 的决议单）。**组级验收**：`DEPS` 9/9（`unlisted=0 stale=0`）、`HYGIENE` 8/8（files 变化可解释）、`CIC` 7/7、`UNIT` 由 33 增至 **41**（2.3 两例 + 2.10 三例 + 2.11 三例）。

### 2.1 确认白名单现状（"空白名单"= 不新增）
- [ ] 确认 T-08 已落地的 2 条，加依赖前**不新增**任何条目
  - **目标**：让 2.3/2.4 有"改前基线"，避免"先加依赖再补白名单"的红窗口。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;print(len(c.EXTERNAL_DEPENDENCY_WHITELIST), [e.name for e in c.EXTERNAL_DEPENDENCY_WHITELIST])'` → `2 ['redb', 'libc']`；`DEPS` 第 9 行 → `packages=11 external=2 whitelisted=2 unlisted=0 stale=0`。
  - **条款**：`SC3-E-69`；`design.md` §2.8.1、§2.8.2 步 2。
  - **回滚**：无。

### 2.2 确认判定形态（"改判定"= 不改）
- [ ] 登记"T-08 已完成双向差集，T-09 不修改 `check_external_deps`"
  - **目标**：把"步 3 无需改动"变成可复核事实，防止实现者重复改写判定。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`SHA(scripts/verify_deps.py)` = `909dfa89…`；`grep -c 'unlisted' scripts/verify_deps.py` ≥ 1；`DEPS` → `passed=9 failed=0`。
  - **条款**：`SC3-E-71`；`design.md` §2.8.2 步 3、`spec.md` C-1。
  - **回滚**：无（未改）。

### 2.3 补 M-19 / M-20 两条 mutation
- [ ] 在 `scripts/tests/test_verify_deps.py` 新增 `test_m19_unlisted_scraper_is_red` / `test_m20_stale_scraper_entry_is_red`
  - **目标**：让"未登记外部包必红""白名单条目不出现必红"两条判定具备负向证明。
  - **文件**：`scripts/tests/test_verify_deps.py`（现有 9 个 `def test_`，含 M-17/M-18）。
  - **验收 `[本机]`**：`UNIT` → `Ran 35 tests` / `OK`；`python3 -B -m unittest discover -s scripts/tests -t scripts -k test_m19` → `OK`（断言消息含 `unlisted=`）；`-k test_m20` → `OK`（含 `stale=`）。
  - **条款**：`SC3-E-71`、`SC3-A5`；`design.md` §2.8.2 步 4。
  - **边界**：每条用例只允许**目标断言**变红；若同时触发其他 8 条断言，视为边界不清，必须修正。
  - **回滚**：删除两例（`UNIT` 回 `Ran 33`）。

### 2.4 加 `scraper` 依赖并回填白名单 1+K 条（**唯一允许改依赖清单的任务**）
- [ ] `crates/sc-parser/Cargo.toml` 加 `scraper = "=X.Y.Z"`；`contracts.py` 回填 direct 1 条 + transitive `K` 条
  - **目标**：依赖落地，且**同一提交内**门禁为绿；白名单与 `cargo metadata` 逐条相等。
  - **文件**：`crates/sc-parser/Cargo.toml`、`Cargo.lock`（cargo 自动重算）、`scripts/scverify/contracts.py`。
  - **验收 `[本机]`**：`SHAPE` → 含 `('scraper', '=X.Y.Z')`；`DEPS` → `packages=11+K external=2+K whitelisted=2+K unlisted=0 stale=0` 且 `passed=9 failed=0`；`TREE` 的包名集合与白名单**逐条相等**；`python3 -B -c` 解析 `Cargo.lock` → `lock_packages=11+K`；`HYGIENE` → `I-1 rust_sources=41`（此步未加 `.rs`）。
  - **验收 `[仅 CI]`**：CI 第 7 步 `just check`（内含 `cargo deny check`）退出 0；本机记"**未验证**（`cargo-deny` 未安装，G-13）"。
  - **条款**：`SC3-E-69`、`SC3-A4/A5`；`design.md` §2.8.2 步 5、§2.8.3。
  - **边界**：版本必须 `=` 精确钉住（`deny.toml` 的 `wildcards = "deny"`）；必须写 `[dependencies]`，**不得**写 `[dev-dependencies]`（`check_dev_edges` 必须仍 `dev_edges=0`）；根 `Cargo.toml` 不动；`deny.toml` 不动（许可证不合规时提裁决，TQ-1/RK-1）。
  - **回滚**：删 `scraper` 行；白名单回 2 条；`git checkout -- Cargo.lock`（基线 `bdc47f1a…`）；复跑 `DEPS` 应回 `external=2`。

### 2.5 门禁复核与证据并列
- [ ] 四道门禁全绿，并落"三时点并列表"到报告草稿
  - **目标**：证明 `external` 的增加是**已解释的跨规格后果**，不是缺陷。
  - **文件**：无（内容进 8.1 的 `report.md`）。
  - **验收 `[本机]`**：`DEPS` 9/9、`HYGIENE` 8/8、`CIC` 7/7、`UNIT` `Ran 35` 全绿；`SHA(Cargo.lock)` 新值登记到报告。
  - **验收 `[手工]`**：并列表四行——T-06（9 / 0 / —）、T-07（9 / 0 / —）、T-08（11 / 2 / 2）、T-09（`11+K` / `2+K` / `2+K`）；`—` 表示"该时点机制不存在"，**不得**回填为 0。
  - **条款**：`SC3-E-69`、`SC3-A4/A5`；`design.md` §2.8.4。
  - **回滚**：无（纯文档）。

### 2.6 依赖加错的负向演练（一次性，不留改动）
- [ ] 临时删 1 条白名单 → `unlisted=1` 红；还原 → 绿
  - **目标**：证明"提交时刻门禁确实在守"，而不是靠文档声称。
  - **文件**：`scripts/scverify/contracts.py`（临时改，立即还原）。
  - **验收 `[本机]`**：第一次 `DEPS` → `[FAIL]` 且含 `unlisted=1`、`failed=1`；还原后第二次 `DEPS` → `unlisted=0 stale=0 passed=9`；`git diff --stat scripts/scverify/contracts.py` 显示仅 2.4/2.7 的**预期新增行**（无残留删除）。
  - **条款**：`SC3-E-71`；`design.md` §2.8.2 步 4、§2.11.1 RK-9。
  - **回滚**：立即还原；若还原失败，按 2.4 的回滚序列处理。

### 2.7 L6 `LayerRule` 落地（只加数据，不改判定）
- [ ] 在 `scripts/scverify/contracts.py` 的 `LANGUAGE_LAYER_RULES` **末尾**追加 L6
  - **目标**：让 `fixtures/**` 的 `.html/.json/.md` 获得合法层，且 L1–L5 **逐字段不变**。
  - **文件**：`scripts/scverify/contracts.py`。
  - **落地形态**（与 `design.md` §2.10.2 一致；**TQ-2 = B 已裁决**，后缀采用白名单已支持的 5 项）：
    ```python
    LayerRule(
        layer_id="L6",
        name="测试夹具",
        path_prefixes=("fixtures/",),
        allowed_source_suffixes=(".html", ".json", ".md", ".bin", ".txt"),
        allowed_manifest_basenames=(),
        owner_task="T-09",
    ),
    ```
  - **实测回写（v1.1.1）**：`scripts/scverify/contracts.py:471-478` 的 L6 **实际已含 5 项后缀** `(".html", ".json", ".md", ".bin", ".txt")`，与 **TQ-2 = B** 的裁决口径一致（`git diff --stat scripts/scverify/contracts.py` → **无改动**，属已提交状态）。本轮**不改白名单**；5.3 直接采用 `.bin/.txt` 承载原始字节，详见 2.12。**对 113 例口径影响 = 0**。
  - **验收 `[本机]`**：`python3 -B -c` 打印 6 条与 L6 的四个字段，断言 `len(LANGUAGE_LAYER_RULES) == 6`；改前对 `LANGUAGE_LAYER_RULES[:5]` 的 `repr` 取 sha256，改后**同值**（证明 L1–L5 未动）；`HYGIENE` 仍 `passed=8 files=75 violations=0`（fixture 尚未建）。
  - **条款**：U-02；`design.md` §2.10.2 L6 补丁、`spec.md` C-2/G-10。
  - **边界**：**不得**把 `fixtures` 加入 `SCAN_EXCLUDED_DIRS`（会削弱内容扫描）；**不得**改 `check_file_whitelist` 的 `if rule.layer_id == "L5"` 特判。
  - **回滚**：删除 L6 块；`SHA(contracts.py)` 回 `e4bc1628…`。

### 2.8 `scan.layer_of` 归层验证（**改代码是条件分支，不是默认动作**）
- [ ] 逐条验证 `layer_of` 的归层结果；只有归层错误时才改 `scan.py`
  - **目标**：证明"`layer_of` 无需改动"（`design.md` §2.10.2）在当前实现上成立。
  - **文件**：无（只读）；条件分支时改 `scripts/scverify/scan.py`。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify.scan import layer_of as f
    for p in ["fixtures/web/news_portal.html","fixtures/web/expected/news_portal.json","fixtures/web/expected/REVIEW.md","fixtures/web/x.yml","frontend/x.html","crates/sc-parser/README.md"]:
        r=f(p);print(p,"->",r.layer_id if r else None)'
    ```
    期望逐行：`L6` / `L6` / `L6`（L6 前缀长 8 > L4 的 1）/ `None` / `None` / `L4`（回归项）。
  - **条件分支**：若 `.md` 归 `L4` 或 `.html` 归 `None`，才允许在 `scan.py` 为 `fixtures/` 增加前缀优先分支；此时必须：① 在报告登记"`scan.py` 由只读改为修改"；② 重新登记 `SHA(scan.py)` 基线（`9bbebb10…` 为改前值）；③ 在 `test_repo_hygiene.py` 加 1 例回归。
  - **条款**：U-02；`design.md` §2.10.2。
  - **回滚**：`git checkout -- scripts/scverify/scan.py`（`SHA` 回 `9bbebb10…`）。

### 2.9 `check_file_whitelist` 行为验证（不改判定）
- [ ] 证明 L6 生效后，允许后缀通过、未登记后缀拒绝、`fixtures/` 之外不放宽
  - **目标**：把"L6 是数据、不是判定"落到三条可观测行为。
  - **文件**：无（用 `test_repo_hygiene.py` 的 `support.temp_repo()` 临时仓库，不写真实 `fixtures/`）。
  - **验收 `[本机]`**：临时仓库三例——`fixtures/web/a.html` → `ok=True`；`fixtures/web/a.yml` → `ok=False`，消息含 `未归入 L1-L5` 或 `R6 不允许 .yml`；`frontend/a.html` → `ok=False`。真实仓库 `HYGIENE` → `files=75 violations=0`（未建 fixture 前不引入新文件）。
  - **条款**：U-02、`SC3-A15`；`design.md` §2.10.2。
  - **回滚**：无（临时仓库由测试支撑层自动清理）。

### 2.10 mutation：L6 正向与负向（3 例）
- [ ] 在 `scripts/tests/test_repo_hygiene.py` 追加 3 例
  - **目标**：让 L6 的"允许/拒绝/不越界"三条判定都有固定用例。
  - **文件**：`scripts/tests/test_repo_hygiene.py`（现有 13 个 `def test_`）。
  - **用例**：`test_l6_html_json_md_allowed`、`test_l6_unregistered_suffix_is_red`（`.yml`）、`test_l6_prefix_outside_fixtures_is_red`（`frontend/a.html`）。
  - **验收 `[本机]`**：`UNIT` → `Ran 38 tests` / `OK`；`-k test_l6` → 3 个用例 `OK`；每条断言只命中 `check_file_whitelist`。
  - **条款**：U-02；`design.md` §2.10.2 "mutation 验证"。
  - **回滚**：删除 3 例（`UNIT` 回 `Ran 35`）。

### 2.11 内容扫描不逃逸（3 例，关键负向）
- [ ] 证明 L6 后仍扫描 `fixtures/**` 的云红线词、绝对路径与禁止产物
  - **目标**：防止"新增层"被当成"排除目录"，从而让夹具内容逃逸门禁。
  - **文件**：`scripts/tests/test_repo_hygiene.py`。
  - **用例**：`test_l6_content_cloud_keyword_is_red`（fixture 写 `api_key`）、`test_l6_content_abs_path_is_red`（写 `/Users/x`）、`test_l6_content_js_artifact_is_red`（写 `x.js`）。
  - **验收 `[本机]`**：`UNIT` → `Ran 41 tests` / `OK`；`-k test_l6_content` → 3 `OK`；`grep -n 'fixtures' scripts/scverify/contracts.py` → **仅 1 行**（L6 的 `path_prefixes`），`SCAN_EXCLUDED_DIRS` 中无 `fixtures`。
  - **条款**：U-02、`SC3-A15`、`SC3-E-06`；`design.md` §2.10.2 "保留内容扫描面"。
  - **回滚**：删除 3 例（`UNIT` 回 `Ran 38`）。

### 2.12 L6 后缀口径落定与复核（TQ-2 = B，禁止静默扩权）
- [ ] 复核 L6 已支持 `.bin/.txt`，并确认任务 5.3 采用原始字节后缀
  - **目标**：让"字节夹具怎么放"成为**已裁决且可复核**的选择，而不是实现者临时加后缀。
  - **文件**：无（复核结果进 8.4，输入给 5.3）。
  - **已裁决口径（v1.2，TQ-2 = B）**：L6 的 `allowed_source_suffixes` **已含** `.bin`/`.txt`（`scripts/scverify/contracts.py:476`），故 `layer_of("fixtures/web/edge/gbk_page.bin")` → **`L6`**、`layer_of("fixtures/web/edge/whitespace.txt")` → **`L6`**；5.3 据此采用 5 个 `.bin/.txt` 字节夹具 + 7 个 `.html`。**文件名语义：后缀承载字节类型，不是实现偏好**。`.bin/.txt` 属既有提交（`git diff --stat scripts/scverify/contracts.py` 无改动），**本轮不新增白名单条目**。**对 113 例口径影响 = 0**。
- **验收 `[本机]`**：`layer_of("fixtures/web/edge/gbk_page.bin")` → **`L6`**；`layer_of("fixtures/web/edge/whitespace.txt")` → **`L6`**；`grep -c '".bin"\|".txt"' scripts/scverify/contracts.py` → **1**（如实登记"已含"）。
- **验收 `[手工]`**：报告缺口表含"L6 已允许 `.html/.json/.md/.bin/.txt`；`edge/` 的 5 个字节夹具按 **已裁决 B** 使用 `.bin/.txt` 原始字节后缀，与 `design.md` §2.7.1 一致"；**不得**写"已支持 bytes fixture"（后缀允许 ≠ 字节内容合法）。
  - **边界**：若后续改为方案 C（挂起字节夹具），`SC3-A11` 只能取证 7/12；该分支已被裁决 B 排除，不得由实现者静默选择。
  - **条款**：`spec.md` §5.7.2、U-02、TQ-2；`design.md` §2.7.1、§2.10.2。
  - **回滚**：无。

---

## 3. 模块骨架（24 文件、入口 ≤15 行）

**目标**：先立结构再填算法（用户偏好：骨架先行）。骨架期**必须可编译、可格式化、可跑 1 个 canary**，但**不得**用 `todo!`/`unimplemented!`/`panic!` 占位（`SC3-E-10`）。
**组内依赖**：3.1 → 3.2 → 3.3 → 3.4 → 3.5 → 3.6 → 3.7 → 3.8。**组外前置**：2.4（`dom.rs` 的 `use scraper`）；若无外网，3.5 只落"无 `scraper` 调用"的骨架，接线留到 4.3。
**组级验收**：`RSCOUNT=56`（41 + 15 src）、`LIBLINE=11`、`FMT`/`CHECK`/`CLIPPY` 全 0、`TESTP` 1 个 canary 通过、`HYGIENE` 的 `check_skeleton_size :: entries=9 checked=8 violations=0`。

### 3.1 入口 `src/lib.rs`：11 行，无 `pub use`
- [ ] 重写入口为 3 行 `//!` + 2 条属性 + 4 条 `mod` 声明
  - **目标**：满足 `SKELETON_PHASE_CRATES` 的 ≤15 行与"零业务关键字"约束，同时不写 `pub use`。
  - **文件**：`crates/sc-parser/src/lib.rs`。
  - **验收 `[本机]`**：`LIBLINE` → `11`；`grep -c 'pub use' crates/sc-parser/src/lib.rs` → `0`；`grep -nE '^\s*(struct|enum|impl|trait|use|const|static) ' crates/sc-parser/src/lib.rs` → **0**（行首）；`HYGIENE` → `check_skeleton_size` 第 6 行为 `[PASS]` 且 `violations=0`；`check_crate_header` 仍 `entries=9 violations=0`（`//!` 含"不做"声明）。
  - **条款**：`SC3-E-07`、`SC3-E-64`；`design.md` §2.1.3 入口布局、`spec.md` C-2/Q-10。
  - **回滚**：还原为 3 行 `//!`（`SHA(lib.rs)` 回 `c33b3a3a…`）。

### 3.2 `rules.rs`：规则表与 `CONTRACT_VERSION`
- [ ] 建 `src/rules.rs`，登记 14 个常量（`CONTRACT_VERSION=1`、`SELECTORS_*`、`REGION_WORDS` 25 词、`REGION_EXEMPTIONS`、`SEPARATORS`、`GATE_THRESHOLDS`、`SCORE_WEIGHTS`、`CONFIDENCE_WEIGHTS`、`SEMANTIC_WEIGHTS`、`PUNCT_SET`、`DECORATIVE_ALT`、`ENTITY_NAMES`、`LOGIN_PHRASES`、`TITLE_SUFFIX_MAX=30`）
  - **目标**：单一规则模块，供 4.4/4.6/4.8/4.9 读取；`contract_version` **不放入口**（`const` 是业务关键字）。
  - **文件**：`crates/sc-parser/src/rules.rs`（≤420 行）。
  - **验收 `[本机]`**：`cargo check -p sc-parser` exit 0；`grep -c 'pub const' crates/sc-parser/src/rules.rs` ≥ 14；`grep -nE 'https?://|\.(com\|cn\|org\|net\|io\|dev)\b' crates/sc-parser/src/rules.rs` → **0**（`domain_hits=0`）；四例单测（见 6.1）可读阈值。
  - **条款**：`SC3-E-08`、`SC3-E-33`、`SC3-E-62`、`SC3-E-70`、`SC3-E-34`；`design.md` §2.1.3 #4、§2.4.2、E-6。
  - **边界**：25 词逐词登记（`nav`…`pagination`）；`ad` 只作为整词，不得写 `[class*=ad]` 之类子串选择器。
  - **回滚**：删文件（`cargo check` 回红，属预期）。

### 3.3 `api.rs`：公共类型骨架 + 4 个契约用例
- [ ] 建 `src/api.rs`：`ParseRequest`/`ParseOptions`/`validate`/`ParseOutcome`/`ParseDocument`/`ParseFailure`/`Block`/`BlockKind`/`Metadata`/`Warning`/`WarningCode`/`Stats`/`StripRecord`/`StripReason`/`FailureCode`/`ParseObserver`/`ParseEvent`
  - **目标**：契约先定，`FailureCode` 落 8 解析码 + `InvalidOption`（TQ-7），`ParseOptions` 含 `reference_year`（TQ-8）。
  - **文件**：`crates/sc-parser/src/api.rs`（≤340 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser api::` → **4 passed**（`test_contract_version_is_one`、`test_options_default_matches_spec`、`test_failure_codes_unique`、`test_outcome_is_exclusive`）；`test_failure_codes_unique` 断言"解析码 8 个 / `InvalidOption` 单列"；`test_outcome_is_exclusive` 用 `match` 证明不存在"Ok + 非空 code"形态。
  - **验收 `[手工]`**：`ParseDocument`/`ParseFailure` **不提供**公开构造器（字段 `pub` 可读，避免伪造"成功"）。
  - **条款**：`SC3-E-08/11/20/44/58/63`、`SC3-E-07`；`design.md` §2.2.2 E-2/E-3/E-4/E-5、§2.3.2 D-12/D-13/D-16/D-19。
  - **边界**：`#![deny(missing_docs)]` 生效后每个 `pub` 项必须有 `///`，并在文档里回答"副作用/幂等/部分输出/全局状态"四问（`SC3-E-07`）。
  - **回滚**：删文件内容，保留空模块（3.1 的 `pub mod api;` 不得删）。

### 3.4 `pipeline.rs`：仅两个公开入口 + 闸门占位
- [ ] 建 `src/pipeline.rs`：`pub fn parse(&ParseRequest) -> ParseOutcome`、`pub fn parse_observed(&ParseRequest, &dyn ParseObserver) -> ParseOutcome`
  - **目标**：骨架期只做 G-0（选项校验）与 G-1（空输入），其余返回登记失败码并留 TODO 锚点；**禁止**任何 panic 占位。
  - **文件**：`crates/sc-parser/src/pipeline.rs`（≤220 行）。
  - **验收 `[本机]`**：`cargo check` exit 0；`grep -nE 'todo!|unimplemented!|panic!|unwrap\(|expect\(' crates/sc-parser/src/pipeline.rs` → **0**；`grep -c 'TODO(T-09)' crates/sc-parser/src/pipeline.rs` ≥ 1；`parse` 对外可见性仅 `pub fn parse`/`pub fn parse_observed`（`grep -c '^pub fn'` = 2）。
  - **验收 `[手工]`**：骨架期 `parse` 对"非空且合法选项"的输入返回 `Err(ParseFailure { code: NoContent, detail: Some("skeleton") })`，并在 8.1 登记"骨架期占位返回，非最终语义"。
  - **条款**：`SC3-E-10/59/60/66`；`design.md` §2.1.3 #3、§2.1.4.1、§2.6.3。
  - **回滚**：删文件（`api`/`rules` 不依赖它）。

### 3.5 `internal/` 骨架：`mod.rs` + 11 个子模块
- [ ] 建 `src/internal/mod.rs` 与 11 个空实现文件（`decode`/`precheck`/`dom`/`candidate`/`signature`/`strip`/`blocks`/`metadata`/`confidence`/`text`/`stats`）
  - **目标**：24 文件布局就位；`dom.rs` 只暴露自有句柄 `Elem<'d>`/`NodeHandle(u32)`，**不含** `pub type` 别名。
  - **文件**：`crates/sc-parser/src/internal/{mod,decode,precheck,dom,candidate,signature,strip,blocks,metadata,confidence,text,stats}.rs`（上限 40/300/160/320/300/200/380/440/320/180/240/200）。
  - **验收 `[本机]`**：`cargo check -p sc-parser --all-targets` exit 0；`RSCOUNT` → **56**；`grep -rn 'use scraper' crates/sc-parser/src` → 若 2.4 已完成则 **1 行且路径为 `internal/dom.rs`**，否则 **0 行**（挂起态，记 1.5）；`grep -n 'pub type' crates/sc-parser/src/internal/dom.rs` → 0。
  - **条款**：`SC3-E-04/09/10/64`、`SC3-E-65/66`；`design.md` §2.1.3 文件清单、§2.4.1 唯一 `use` 点、§0.3 命名禁区。
  - **边界**：内部树句柄**不得**命名 `NodeId`；`src` 内不得出现 `KpId`/`Ulid`/`canonical_name`/`prompt`/`llm`/`chat`/`tool_call`/`kp_extract`/`std::net`/`std::env`/`SystemTime::now`/`Instant::now`/`redb`。
  - **回滚**：删 11 个文件 + `internal/` 目录；`RSCOUNT` 回 41。

### 3.6 `tests/support/`：4 个零依赖支撑文件
- [ ] 建 `tests/support/{mod,fixture,json,sha256}.rs`
  - **目标**：为 5/6 的文件型测试提供**零第三方**路径、JSON 读取与 SHA-256；**不引** `serde_json`/`sha2`/`insta`/`tempfile`/`rand`。
  - **文件**：`crates/sc-parser/tests/support/{mod,fixture,json,sha256}.rs`（上限 80/140/220/200）。
  - **验收 `[本机]`**：`cargo test -p sc-parser` exit 0；`sha256` 的 NIST 向量：`sha256("") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855`、`sha256("abc") = ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad`；`json` 能读取一个含数组/字符串/布尔/嵌套对象的最小样本；路径以 `env!("CARGO_MANIFEST_DIR")` 为基准，**不得**出现绝对路径字面量。
  - **条款**：`SC3-A12` 指纹口径、Q-12、`SC3-E-06`；`design.md` §2.9.3、§2.7.4。
  - **边界**：`support/` 内**不得**定义 `#[test]`（否则会改变 6.1 的计数）；`Instant` 只允许出现在 `tests/perf.rs`。
  - **回滚**：删 4 文件。

### 3.7 `tests/` 四个集成文件骨架
- [ ] 建 `tests/{rt01,boundary,determinism,perf}.rs` 的空骨架（仅 `mod support;` 与文件头注释）
  - **目标**：让 5/6 的任务有确定落点，同时骨架期不虚增用例。
  - **文件**：`crates/sc-parser/tests/{rt01,boundary,determinism,perf}.rs`（上限 300/320/160/120）。
  - **验收 `[本机]`**：`cargo test -p sc-parser -- --list` → 仅 3.8 的 1 个 canary；`RSCOUNT` 的三段值必须依次为——3.5 后 **56**（41 + 15 src）、3.6 后 **60**（+4 support）、本任务后 **64**（+4 tests）。本任务与 TQ-3 的终值一致。
  - **条款**：`SC3-A11`；`design.md` §2.9.1/§2.9.2。
  - **边界**：四个文件**不得**出现 `#[ignore]` 空壳（否则 4 个 ignore 的计数会在骨架期就"达成"，属自证）。
  - **回滚**：删 4 文件。

### 3.8 canary：证明本机能跑 `#[test]`
- [ ] 在 `tests/boundary.rs` 写**唯一** canary：`test_canary_harness_ok`（骨架期）
  - **目标**：把"本机能否运行 T-09 的 `#[test]`"从**未证明**变成实测结论（D-18）。
  - **文件**：`crates/sc-parser/tests/boundary.rs`。
  - **验收 `[本机]`**：`cargo test -p sc-parser test_canary_harness_ok` → `1 passed`、exit 0；canary 内容为"调用 `support::sha256` 的两个 NIST 向量并断言"，不依赖解析。
  - **验收 `[手工]`**：若 canary 失败（链接/ICE），后续所有 `cargo test*` 一律改标 `[仅 CI]`，并在 6.7 登记"本机未验证"；**不得**用 `cargo check` 冒充。
  - **条款**：`SC3-E-10`、D-18；`design.md` §2.9.4。
  - **边界**：canary **不计入 113**（6.1 三分法）；4.12 完成后再将其**替换**为 `test_canary_parse_minimal_html`（同一函数位置，不新增第 2 个 canary）。
  - **回滚**：删该用例（`--list` 回 0）。
---

## 4. 抽取算法与输出契约（`SC3-E-11…63`）

**目标**：把 24 文件骨架填成"闸门串行 = 失败优先级"的完整流水线，并让 **86 个内联用例**在模块内就地可跑。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4 → 4.5 → 4.6 → 4.7 → 4.8 → 4.9 → 4.10 → 4.11 → 4.12 → 4.13。**组外前置**：任务 3；4.3–4.8 另需 2.4（`scraper` 可用）。
**组级验收**：`TESTP` → `86 passed`（+1 canary）；`CLIPPY`/`FMT` 退出 0；`grep` 无禁用词（见 7.1）；`LIST` 的模块计数与 6.1 表逐行相等。
**降级路径（TQ-1 未实测时）**：4.1/4.2/4.9/4.10/4.11/4.13 与 4.12 的闸门 0–5 可先完成；4.3–4.8 标"挂起"，T-09 状态保持"进行中"，**不得**用 MVP 手写树冒充方案 A。

### 4.1 `internal/decode.rs`：闸门 G-1…G-5、BOM、换行、charset、实体（16 例）
- [ ] 实现空输入 / 长度 / UTF-8 / FFFD / 非 HTML 五道闸门，以及 BOM 去除、`\r\n`/`\r` 归一、charset 冲突告警、实体占位与 `unknown_entity_count`
  - **目标**：让所有"解码前/解码时"的失败在构建 DOM 之前确定性返回；`SC3-E-17` 要求"不得先完整解码再判长度"。
  - **文件**：`crates/sc-parser/src/internal/decode.rs`（≤300 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser decode::` → **16 passed**；逐例覆盖：0 字节 / `"   \t\n"` / BOM-only → `empty_input`；BOM 与无 BOM 同 `sha256`；CRLF 与 LF 同 `sha256`；GBK 字节与手工非法序列 → `invalid_encoding`；纯 JSON/纯 Markdown → `not_html`；含 `<html` 的最小文档 → 非 `not_html`；8 MiB 通过、8 MiB+1 → `too_large`；`charset=gbk` + 合法 UTF-8 → 成功 + `encoding_declaration_mismatch`；`&amp;`/`&#20013;`/`&#x4E2D;`/`&nbsp;` 正确解码；`&#xD800;` 与 `&foo;` 字面保留 + `unknown_entity_count=2`。
  - **条款**：`SC3-E-13/14/15/16/17/18/49/50/54`；`design.md` §2.1.4.2 闸门表、§2.5.1、U-10。
  - **边界**：BOM 只去一次；FFFD 阈值 1%；不建编码探测表、不引 `encoding_rs`（Q-2）；非法数字实体用 `U+E000` 占位并在输出前还原，**不得**泄漏占位符。
  - **回滚**：删实现体，保留函数签名（`cargo check` 仍绿，`decode::` 用例回 0）。

### 4.2 `internal/precheck.rs`：L2 预检（3 例）
- [ ] 实现"`<` 计数 > `max_nodes` → `too_large`"与"括号式深度上界 > `max_depth × 4` → `too_deep`"
  - **目标**：在 `Html::parse_document` 之前止损，避免 10,000 层先建树再判（`SC3-E-04`）。
  - **文件**：`crates/sc-parser/src/internal/precheck.rs`（≤160 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser precheck::` → **3 passed**；`test_tag_upper_bound` 构造 200,001 个 `<br>` → 判超限；`test_depth_upper_bound` 构造 1,025 层（`256×4+1`）→ 判疑似超深；`test_wide_tree` 证明"每标签至少 1 元素节点"无误差。
  - **条款**：`SC3-E-04`；`design.md` §2.1.4.3 资源护栏 L2、D-06。
  - **边界**：L2 只止损，**不**用它判最终 `too_deep`（最终以 L3 的 `max_depth_seen` 为准）；不得引入第二遍 O(n²) 扫描。
  - **回滚**：删实现体。

### 4.3 `internal/dom.rs`：唯一 `use scraper` 点 + 显式栈（4 例）
- [ ] 用 `Html::parse_document` 建树；对外只暴露 `Elem<'d>`/`NodeHandle(u32)`；显式栈遍历统计 `node_count`/`max_depth_seen`
  - **目标**：把第三方依赖的爆炸半径压到 1 个文件（`design.md` §2.4.1）。
  - **文件**：`crates/sc-parser/src/internal/dom.rs`（≤320 行）。
  - **验收 `[本机]`**：`grep -rn 'use scraper' crates/sc-parser/src` → **恰 1 行**、路径 `internal/dom.rs`；`grep -rn 'scraper::' crates/sc-parser/src` → 全部命中在 `dom.rs`；`grep -n 'scraper' crates/sc-parser/src/api.rs crates/sc-parser/src/rules.rs` → **0**；`grep -n 'pub type' crates/sc-parser/src/internal/dom.rs` → **0**；`cargo test -p sc-parser dom::` → **4 passed**（`test_node_count_exact`、`test_max_depth_seen`、`test_explicit_stack_no_recursion`、`test_selector_smoke`）。
  - **条款**：`SC3-E-04/09/10`；`design.md` §2.1.4.3、§2.4.1、§2.4.2、§2.4.5。
  - **边界**：选择器编译失败**跳过**（`if let Ok(sel) = Selector::parse(..)`），**不得** `unwrap`/`expect`；`test_selector_smoke` 放在 `dom.rs` 的 `#[cfg(test)]` 内（**不新建** `tests/selector_smoke.rs`，否则 24 文件口径变 25）。
  - **缺陷修复记录（v1.1 实测回写，DV-8）**：原 `dom::collect` 用栈**正序**入栈，`pop` 后成**逆文档序**（`<p>1</p><p>2</p>` 输出 `2`、`1`）；已改为 `dom::build` 以 `children.iter().rev()` 入栈建立**先序索引**（`internal/dom.rs:243-249`），下游块/剥离记录/同构分组恢复文档序。`dom` 内联用例仍为 **4 个**（未新增第 5 个，`LIST` 口径保持 4）。**对 113 例口径影响 = 0**。
  - **偏差**：`internal/dom.rs` 实测 425 行（限 320），见 4A/DV-1；统计口径（只计元素、`html` 为 0）见 4A/DV-4。
  - **回滚**：删实现体；若已删依赖（2.4 回滚），本文件必须同时回骨架（`cargo check` 才能绿）。

### 4.4 `internal/candidate.rs`：五特征评分与正文根选择（6 例）
- [ ] 实现 `f_text`/`f_link`/`f_punct`/`f_blocks`/`f_sem` 与 `score(C)`，按"语义优先 → 评分兜底 → body 兜底"选择正文根
  - **目标**：评分全整数、平局取文档序最早；语义容器优先但**不豁免**后续剥离。
  - **文件**：`crates/sc-parser/src/internal/candidate.rs`（≤300 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser candidate::` → **6 passed**（`test_article_preferred`、`test_score_tie_earliest`、`test_min_text_gate`、`test_link_density_penalty`、`test_semantic_weights_sum`、`test_score_weights_sum`）；`test_score_weights_sum` 断言 `3000+2500+1500+1000+2000 = 10000`，`test_semantic_weights_sum` 断言 `article=10000`、`main=9000`。
  - **条款**：`SC3-E-30/31/62`；`design.md` §2.1.4.4、D-08、U-08。
  - **边界**：候选存 `Vec`（按先序追加），排序键 `(-score, 先序号)`；**不得**用 `HashMap` 迭代序；文本密度分母用 `total + tags`（U-08），不得声称"字节规模"。
  - **回滚**：删实现体。

### 4.5 `internal/signature.rs`：同构签名与分组（3 例）
- [ ] 实现自写 FNV-1a 64、`sig(block)` 与 `BTreeMap<u64, Vec<usize>>` 分组
  - **目标**：让 `repeated`/`comment` 判定可复算，且与 DOM 顺序无关。
  - **文件**：`crates/sc-parser/src/internal/signature.rs`（≤200 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser signature::` → **3 passed**；`test_fnv1a64_vector` 断言已知向量（`FNV1a64("") = 0xcbf29ce484222325`）；`test_signature_stable` 同块两次同值；`test_signature_independent_of_order` 打乱 class 词顺序后同值。
  - **条款**：`SC3-E-40/03`；`design.md` §2.1.4.5 同构签名、§2.6.5。
  - **边界**：**不用** `std::hash::DefaultHasher`（跨版本不稳定）；标签序列只取前 3 层。
  - **回滚**：删实现体。

### 4.6 `internal/strip.rs`：8 阶段剥离 + 登录墙（18 例）
- [ ] 按固定顺序实现 `structural → wordlist → link_density → repeated → comment → ad → author_bio → hidden`，并实现登录墙判定
  - **目标**：每阶段只产出一个登记的 `reason`；剥离集合与例外逐条对齐 `design.md` §2.1.4.5 表。
  - **文件**：`crates/sc-parser/src/internal/strip.rs`（≤380 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser strip::` → **18 passed**，逐例：`test_wordlist_ad_not_in_header`（`class="header"` 不剥）、`test_wordlist_ad_slot`（`ad-slot` 剥）、`test_wordlist_reading`（`reading` 不剥）、`test_wordlist_advertorial`（`advertorial` 不剥）、`test_article_header_kept`（`article header` 保留）、`test_link_density_strip`、`test_unique_candidate_warning`（唯一候选 → `high_link_density`）、`test_repeated_cards`、`test_repeated_skip_when_root`、`test_comment_by_siblings`、`test_comment_by_role`、`test_ad_adsbygoogle`、`test_figcaption_kept`（`figcaption_kept ≥ 1`）、`test_author_bio_stripped`、`test_login_wall_no_content`、`test_empty_root_no_content`、`test_structural_script`（`script` 文本残留 0）、`test_hidden_inline`。
  - **条款**：`SC3-E-32/33/34/35/36/37/38/39/40/41/43/55`；`design.md` §2.1.4.5、§2.1.4.6、§2.4.4、D-09、D-10。
  - **边界**：词表**整词**比较（切分 `空白/-/_/.`，禁止 `contains`）；`ad` 不得命中 `header`/`read`/`adapt`；登录短语是多词短语，允许 `contains`（仅对归一化后的可见文本）；剥离记录上限 2000 由 4.11 实现，本文件只产出记录。
  - **回滚**：删实现体。

### 4.7 `internal/blocks.rs`：七类块、空白、`pre`、脚注、表格、alt（13 例）
- [ ] 实现块类型判定表、`<br>` 软换行、非 `pre` 空白折叠、`pre` 保留、脚注引用/定义、`TableRow`、图片 alt
  - **目标**：块类型封闭（7 类），`text` 渲染与 `design.md` §2.6.1 逐条一致。
  - **文件**：`crates/sc-parser/src/internal/blocks.rs`（≤440 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser blocks::` → **13 passed**，逐例：`test_seven_kinds_only`、`test_br_soft_break`（`<p>a<br>b</p>` → 1 块含 `a\nb`）、`test_p_splits`、`test_whitespace_collapse`、`test_nbsp_collapse`、`test_empty_block_dropped`、`test_pre_preserved`（缩进/空行逐字符）、`test_footnote_order`（编号 `1,2`）、`test_table_3x3`、`test_table_disabled`、`test_alt_kept_dropped`（`alt_kept=1 alt_dropped=1`）、`test_code_lang`、`test_cells_limit`。
  - **条款**：`SC3-E-44/45/46/47/48/49/51/52/53/55`；`design.md` §2.1.4.8、§2.6.1、D-11、D-14。
  - **边界**：`Heading` 不加 `#`；`Footnote` 不加 `[n]:`；`TableRow` 的 `text` 用 `cells.join(" | ")`；`keep_tables=false` 只出 1 条 `table_dropped`（不按行计）；空块必须删。
  - **回滚**：删实现体。

### 4.8 `internal/metadata.rs`：标题/作者/时间/语言与来源登记（12 例）
- [ ] 实现四类元数据的固定优先级、站点名后缀剥离、作者前缀规范化、时间偏移保留、语言透传与 `stats.metadata_sources` 四键
  - **目标**：优先级只由信号类型决定，**不因 URL/文件名变化**（`SC3-E-28`）。
  - **文件**：`crates/sc-parser/src/internal/metadata.rs`（≤320 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser metadata::` → **12 passed**，逐例：`test_title_og_first`、`test_title_h1_unique`、`test_title_suffix_last`（`"标题 - 站点 - 栏目"` → `"标题 - 站点"`）、`test_title_missing`、`test_author_prefix_stripped`（`By ` 命中 0）、`test_author_missing_none`（+`author_missing`）、`test_author_bio_fills`、`test_time_offset_kept`（`+08:00` 不变 `Z`）、`test_time_invalid`（"昨天"/`9999-99-99`/`1969-12-31` → `None` + warning）、`test_language_pass_through`、`test_language_und`、`test_sources_four_keys`。
  - **条款**：`SC3-E-21/22/23/24/25/26/27/28/29/41`；`design.md` §2.1.4.7、D-10、U-04、U-05、U-09。
  - **边界**：`[class*=author]` 按**整词**（D-10）；作者截到 100 字符；时间上界用 `reference_year + 1` 或常量 `2100`（U-04），**不得**读系统时钟；`metadata.sources` 统一落到 `stats.metadata_sources`（U-09）。
  - **回滚**：删实现体。

### 4.9 `internal/confidence.rs`：五特征整数加权（4 例）
- [ ] 实现 `c_coverage`/`c_link`/`c_structure`/`c_clean`/`c_sem` 与 `confidence = (weighted/10000 + 50)/100`，钳在 `0..=100`
  - **目标**：全程 `u64` 整数、无浮点、无随机；权重来自 `rules.rs` 单一模块。
  - **文件**：`crates/sc-parser/src/internal/confidence.rs`（≤180 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser confidence::` → **4 passed**（`test_confidence_range`、`test_confidence_deterministic`、`test_weights_sum`、`test_below_threshold`）；`test_weights_sum` 断言 `3000+2000+2000+1500+1500 = 10000`。
  - **条款**：`SC3-E-56/57/62`；`design.md` §2.1.4.9。
  - **边界**：不得把 `confidence` 写死；`weights_in_one_module=true` 由"两个权重常量都在 `rules.rs`"满足。
  - **回滚**：删实现体。

### 4.10 `internal/text.rs`：空白、计数、截断与 `text` 渲染
- [ ] 实现 `trim`/`collapse`/`char_count`/`truncate32`/`render_text`
  - **目标**：为 `SC3-E-05`（32 字符截断 + `…`）与 `SC3-E-46`（空白折叠）提供单点实现，避免各模块各写一套。
  - **文件**：`crates/sc-parser/src/internal/text.rs`（≤240 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser` 中 4.1/4.7 的相关用例覆盖（**不新增登记例**，`design.md` §2.9.2 未给 `text.rs` 独立用例）；`grep -c 'truncate32' crates/sc-parser/src` ≥ 2（`api`/`pipeline` 调用）；`truncate32("😀"×40)` 返回 `≤33` 个 `char` 且以 `…` 结尾。
  - **条款**：`SC3-E-05/46/61`；`design.md` §2.1.3 #15、§2.6.1、E-5。
  - **边界**：按 `char` 截断，不按字节（避免切碎 UTF-8）；不得把正文全文传给 `detail`。
  - **回滚**：删实现体。

### 4.11 `internal/stats.rs`：十项统计、2000/200 上限
- [ ] 实现 `stats` 十项与剥离记录（2000）/告警（200）上限、`truncated` 判定
  - **目标**：十项全部可由"输入 + 输出"复算（`SC3-E-61`）。
  - **文件**：`crates/sc-parser/src/internal/stats.rs`（≤200 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser stats::` → **3 passed**（`test_stats_ten_fields`、`test_strip_cap_2000`、`test_warning_cap_200`）；`test_strip_cap_2000` 断言第 2001 条**不新增 `other`**，而是累加末条 `count` 且 `truncated=true`（D-09）；`test_warning_cap_200` 断言保留前 199 + 1 条 `other`。
  - **条款**：`SC3-E-42/61`；`design.md` §2.6.4、§2.1.4.5 剥离记录、D-09。
  - **边界**：`stripped_char_count = Σ(char_count × count)`；`node_count` = **元素节点数**；`max_depth_seen` 以 `html` 为 **0**（TQ-14 = A；与 4.3/4A.4 口径一致）。
  - **回滚**：删实现体。

### 4.12 `pipeline.rs`：闸门编排、失败汇聚与 canary 改造
- [ ] 把 G-0…G-12 串成一条短路链；失败时 `blocks`/`text` 必空；`output_chars`/`confidence` 两个后置闸门接上
  - **目标**：**串行顺序即失败优先级**（`SC3-E-60`），不做"收集多错误再排序"。
  - **文件**：`crates/sc-parser/src/pipeline.rs`（≤220 行）。
  - **验收 `[本机]`**：`grep -c 'TODO(T-09)' crates/sc-parser/src/pipeline.rs` → **0**（TODO 已清）；`grep -nE 'todo!|unimplemented!|panic!|unwrap\(|expect\(' crates/sc-parser/src/pipeline.rs` → **0**；把 3.8 的 `test_canary_harness_ok` **替换为** `test_canary_parse_minimal_html`（输入 `<html><head><title>t</title></head><body><article><p>{120 汉字}</p></article></body></html>`，断言 `Ok` 且 `blocks.len()==1`），`cargo test -p sc-parser test_canary` → **1 passed**。
  - **验收 `[手工]`**：8 组两两冲突输入按 `empty_input > too_large > invalid_encoding > not_html > too_deep > title_missing > no_content > extraction_below_threshold` 返回首个（在 6.2 的 `test_a11_*` 中留证）。
  - **条款**：`SC3-E-59/60/66`、`SC3-E-53`；`design.md` §2.1.4.1、§2.1.4.9、§2.6.3、D-18。
  - **边界**：`store_raw=true` 在 G-0 即 `invalid_option`；`parse` 与 `parse_observed(req, &NullObserver)` 必须同 `sha256`；**不** `catch_unwind`。
  - **完成记录（v1.1 实测回写，2026-11-21）**：下列验收项**已满足**（命令可重放，见 G-17…G-22）：
  1. **G-7 / G-8 / G-11 三闸门已接线**：`pipeline.rs:61-66` 的 `node_count`（`TooLarge`）与 `max_depth_seen`（`TooDeep`）、`pipeline.rs:139` 的 `output_chars`（`TooLarge`）；
  2. **观察者六阶段事件齐全**：`Decode`（`pipeline.rs:51`）→ `Precheck`（`:56`）→ `Dom`（`:60`）→ `Candidate`（`:96`）→ `Strip`（`:107`）→ `Blocks`（`:130`）；
  3. **canary 已替换**：`tests/boundary.rs:8` 的 `test_canary_parse_minimal_html`（主线实测 `1 passed`，G-21）；
  4. **占位清空**：`grep -c 'TODO(T-09)' pipeline.rs` → `0`；`grep -nE 'todo!|unimplemented!|panic!|unwrap\(|expect\(' pipeline.rs \| wc -l` → `0`；`grep -c '^pub fn' pipeline.rs` → `2`。
  **未新增登记用例**，**对 113 例口径影响 = 0**。
- **仍未满足（如实登记）**：`pipeline.rs` 实测 **483 行**（限 220），见 4A/DV-1；`SC3-E-57` 的"保留 confidence"未落地，见 4A/DV-3。
- **回滚**：删实现体回骨架；canary 改回 harness 版。

### 4.13 `api.rs` 补齐：`validate`、`Display`、`Error`、观察者
- [ ] 实现 `ParseOptions::validate`（含 `reference_year`，TQ-8）、`FailureCode::as_str`/`Display`、`ParseFailure: Error`、`ParseObserver` 与 `NullObserver`
  - **目标**：公共 API 契约完整且零依赖（手写 `Display`/`Error`，不用 `thiserror`）。
  - **文件**：`crates/sc-parser/src/api.rs`（≤340 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser api::` → **4 passed**（3.3 已落，此处不得新增第 5 例）；`grep -nE 'impl std::fmt::Display for FailureCode|impl std::error::Error for ParseFailure' crates/sc-parser/src/api.rs` → **2 行**；`validate` 对 8 类越界各返回对应字段名（`min_confidence`/`max_nodes`/`link_density_threshold`/`store_raw`/`reference_year` …）。
  - **条款**：`SC3-E-05/07/20/58`；`design.md` §2.2.2 E-2/E-5/E-7、D-19、U-04。
  - **边界**：`InvalidOption` 单列（不计入 8 个解析码）；`validate` 返回 `&'static str`（≤32），不分配；观察者事件**不含**用户内容。
  - **完成记录（v1.1 实测回写，2026-11-21）**：下列验收项**已满足**：
    1. **`FailureCode::Display`**：`api.rs:345`（`impl std::fmt::Display for FailureCode`）；**`ParseFailure: Error`**：`api.rs:144`（`impl std::error::Error for ParseFailure {}`）——`grep -nE 'impl std::fmt::Display for FailureCode|impl std::error::Error for ParseFailure' crates/sc-parser/src/api.rs` → **2 行**；
    2. **`truncate32` 单点截断**：`internal/text.rs:40` 定义 + `api.rs:151`（`ParseFailure::new` 内）调用；`pipeline.rs:466` 的 `fail()` 走 `ParseFailure::new`，故 `api`/`pipeline` 两条失败路径都经该截断点。`grep -rn 'truncate32' crates/sc-parser/src` → **2 行**（1 定义 + 1 调用）。**口径校正**：主线交付说明称"两处调用"，实测为"1 定义 + 1 调用（覆盖 2 条失败路径）"，以 `grep` 输出为准；
    3. **`validate` 含 `reference_year`**：`api.rs:82-96` 的 8 类越界分支返回字段名（`reference_year` 在 `:91-95`）；`ParseObserver`/`ParseEvent` 已实现，事件字段不含用户内容。
    **未新增登记用例**（`test_failure_codes_unique` 仍断言"解析码 8 + `InvalidOption` 单列"），**对 113 例口径影响 = 0**。
  - **偏差**：`api.rs` 实测 **502 行**（限 340），见 4A/DV-1；`PartialStats` 仅 3 字段、无 `confidence`，见 4A/DV-3；`StripReason` 为 9 变体，见 4A/DV-2。
  - **回滚**：删实现体。

---

## 4A. 实现偏差与口径回写（DV-1…DV-8，**非任务编号**）

**性质**：本节只登记"T-09 已落地形态与 `design.md` / 本清单口径的差异"，**不新增任务、不删除任何登记用例、不改任何 EARS 条款与验收项**。
**时点**：2026-11-21。`DV-1…DV-8` 的实测证据见 0.1 的 G-17…G-24；其中 `cargo test`（G-20/G-21）为**用户本机实测报告（未附原始输出）**、`cargo check`/`cargo clippy`（G-22）为**主线沙箱实测**，本轮均未复跑；其余为本轮只读复测。
**计数不变量**：71 条 `SC3-E-*`、16 项 `SC3-A*`、113 例登记、24 个 `.rs` 文件口径全部不变；本节每条尾部均标 **"对 113 例口径影响 = 0"**。
**裁决映射**：DV-1→TQ-11、DV-2→TQ-12、DV-3→TQ-13、DV-4→TQ-14、DV-5→TQ-15；DV-6/DV-7/DV-8 为**登记即结**（DV-6 另转后续待办 TD-1…TD-4）。
**执行口径（v1.2，2026-11-21）**：TQ-11…TQ-15 **已裁决 A（用户 2026-11-21 确认）**；`design.md` 对应回写注记已同步落定。若后续否决任一 A，须**回改本节对应条目 + 受影响的 5.x 验收文字，并重跑该条验收**（例：TQ-12 若改为 B，须把 5.5 的 reason 覆盖口径回改为 5 类并重跑 `rt01`）。本条不新增任务编号、不增删用例，**对 113 例口径影响 = 0**。

### 4A.1 DV-1 四个文件行数超设计上限（→ TQ-11，**已裁决 A**）

| 文件 | 实测行数 | 上限 | 超出 | 证据 |
| --- | --- | --- | --- | --- |
| `crates/sc-parser/src/api.rs` | **502** | 340 | **+162** | G-17 |
| `crates/sc-parser/src/pipeline.rs` | **483** | 220 | **+263** | G-17 |
| `crates/sc-parser/src/internal/dom.rs` | **425** | 320 | **+105** | G-17 |
| `crates/sc-parser/src/internal/strip.rs` | **420** | 380 | **+40** | G-17 |

- **未超限的 20 个文件**（同一 `wc -l` 实测）：`lib.rs` 11/15、`rules.rs` 235/420、`internal/mod.rs` 13/40、`blocks.rs` 327/440、`candidate.rs` 189/300、`confidence.rs` 91/180、`decode.rs` 285/300、`metadata.rs` 301/320、`precheck.rs` 70/160、`signature.rs` 130/200、`stats.rs` 169/200、`text.rs` 66/240；`tests/**` 8 个文件均未超限。
- **总量**：`src` 合计 **3,717 行 ≤ 4,100**（上限未破）；`find` 计数 `src=16`、`tests=8` → **24 文件口径成立**（G-18），**未新增第 25 个文件**。
- **冲突条款/口径**：0.5"超限应拆子模块"↔ 0.5"不得新增第 25 文件（否则破坏 24 文件口径）"；`design.md` §2.1.3 文件清单与行数上限。
- **裁决结论**：**已裁决 A（用户 2026-11-21 确认）**：把 4 个上限改为"实测基线 + 约 5% 缓冲"——`api ≤520`、`pipeline ≤500`、`dom ≤440`、`strip ≤440`；同时写明"该上限是**评审红线、非规格条款**，且**24 文件口径优先于单文件行数**"（同步 `design.md` §2.9.5）。
- **回滚说明（若否决 A）**：B（既有文件内压缩到原上限，不新增文件）需另开一轮代码修订；C（拆子模块）会新增第 25 个文件、破坏 24 文件口径。两者均不在本轮执行。
- **本轮动作**：**不改 `.rs`**；只在本节与 0.5 登记。**对 113 例口径影响 = 0**（行数与用例数无关）。

### 4A.2 DV-2 `StripReason` 9 变体且缺 `Wordlist`（→ TQ-12，**已裁决 A**）

- **现象（实测）**：`api.rs:366-385` 共 **9 个变体**——`Structural`/`Ad`/`Comment`/`Login`/`Duplicate`/`LayoutTable`/`LinkDensity`/`AuthorBio`/`Hidden`（`grep -n 'LayoutTable' api.rs` → `378`）。**`Wordlist` 不存在**（`grep -rn 'Wordlist' src` → `0`，G-23）。
- **阶段 2 的 `reason` 复用**：`strip.rs:158-179` 的 `wordlist()` 命中时返回 `Some(StripReason::Structural)`，即"区域词表剥离"在数据上并入 `structural`，未单列变体。
- **冲突条款（裁决前原文）**：`design.md` §2.1.4.5 剥离记录表原写 `StripReason`（**8 变体**）、"不允许第 9 个值"；`spec.md` §5.3.1-13 与 `SC3-E-42` 的 `reason` 语义。
- **裁决结论**：**已裁决 A（用户 2026-11-21 确认）**：`design.md` 口径改为"**9 变体 = 8 个阶段语义 + `LayoutTable`（布局表，D-11）**"，并显式写明"阶段 2 `wordlist` 复用 `structural`，不单列变体"；同步 §2.1.4.5 表格与 `D-09` 文字、§2.13.1 偏差行。
- **回滚说明（若否决 A）**：B（改枚举——删 `LayoutTable`、加 `Wordlist`，并改 `strip.rs`/`pipeline.rs`/`stats.rs` 映射）属**代码变更**，本轮禁止，需另开一轮。
- **对 113 例口径影响 = 0**：`test_wordlist_*` 四例断言的是"剥/不剥"与 `Some/None`，**不断言变体名**；`test_author_bio_stripped` 等亦不变。
- **执行落地（v1.2）**：按已裁决 A，`tasks.md` **5.5 的 reason 覆盖口径**为 `structural`（含词表阶段）/`comment`/`ad`/`repeated` 各 ≥1，并显式写明"无 `Wordlist` 变体、词表命中返回 `Structural`"；若后续改为 **B（新增 `Wordlist` 变体）**，须回改 5.5 为 5 类并重跑 `rt01`。**对 113 例口径影响 = 0**。

### 4A.3 DV-3 `PartialStats` 无 `confidence`，`SC3-E-57` 不可达（→ TQ-13，**已裁决 A**）

- **现象（实测）**：`api.rs:243-250` 仅 `input_bytes`、`node_count: Option<usize>`、`max_depth_seen: Option<u16>` 三字段，**无 `confidence`**（G-24）；`pipeline.rs:142-145` 的 G-12 返回 `fail(FailureCode::ExtractionBelowThreshold, Some("confidence"))`，**只把 confidence 写进 `detail`**。
- **冲突条款（裁决前原文）**：`design.md` §2.1.4.1 G-12"保留 `confidence` 与 `stats`"、§2.1.4.9 失败优先级行、§2.2.2 E-3 `ParseFailure.stats: Option<PartialStats>`、§2.3.2 D-16"只含三计数"；`spec.md` `SC3-E-57`。
- **裁决结论**：**已裁决 A（用户 2026-11-21 确认）**：`PartialStats` 改为"三计数 + 新增可选 `confidence: Option<u8>`"，G-12 填 `Some(value)`；按 §2.2.1 版本策略"**新增可选字段不提升 `CONTRACT_VERSION`**"，既有字段与 8 个解析码不变，属**向后兼容的 api 扩展**。落点 `design.md` §2.2.2 E-3、§2.3.2 D-16；需在 `report.md` 登记"api 新增可选字段"。**实现待补（本轮不改代码）**。
- **回滚说明（若否决 A）**：B（不改类型，把 `SC3-E-57` 降级为"`detail` 记 confidence"，并在 `design.md` §2.13.1 追加偏差行）属**规格降级**，须用户明示同意。
- **对 113 例口径影响 = 0**：`confidence::test_below_threshold` 只断言"码 + 阈值语义"，不新增用例；方案 A 也不新增用例。

### 4A.4 DV-4 `node_count` / `max_depth_seen` 口径（→ TQ-14，**已裁决 A**）

- **现象（实测）**：`dom.rs:149-161` 的 `walk_stats` 只 `filter_map(ElementRef::wrap)`（**只计元素节点**，不含文本节点），根 `html` 深度为 **0**；`dom.rs:164-166` 的 `build` 同以 0 起；`Dom.node_count = nodes.len()` 也只含元素。
- **已登记的 4 个用例断言**（`dom.rs:394-405`）：`test_node_count_exact` → **6**（`html/head/body/div/p/span`）；`test_max_depth_seen` → **4**（`html` 0 → `span` 4）。另两例（`test_explicit_stack_no_recursion`、`test_selector_smoke`）不受口径影响。
- **冲突条款（裁决前原文）**：`design.md` §2.1.4.3 L3 与"`node_count` 定义"原写"元素 + 文本节点、**不含**注释但计入、`max_depth_seen` 以 `html` 为 1"；4.11 边界原亦写"`node_count` 含元素 + 文本、`max_depth_seen` 以 `html` 为 1"。
- **裁决结论**：**已裁决 A（用户 2026-11-21 确认）**：`design.md` §2.1.4.3 / §2.6.4 口径改为"`node_count` = **元素节点数**、`max_depth_seen` 以 `html` 为 **0**"，原 v1.0 口径（元素 + 文本、`html`=1）保留为历史说明；理由为 `SC3-E-61` 只要求"可由输入复算"，元素口径与 L2 的 `<` 计数上界同构。4 个内联用例**一字不改**。
- **回滚说明（若否决 A）**：B（改实现为元素 + 文本、`html`=1，并**同步改这 4 例断言值** `6 → >6`、`4 → 5`）需重跑 `--lib` 并更新 `report.md`；113 **例数不变**。
- **对 113 例口径影响 = 0**（A/B 都不增删用例；B 只改断言值）。

### 4A.5 DV-5 `class="header"` 任何位置不剥（→ TQ-15，**已裁决 A**）

- **现象（实测）**：`strip.rs:158-179`——`header` 作为**词**在 `REGION_WORDS` 循环中被 `continue`（`:172`），**任何位置都不剥**；只有 `header` **标签**在 `article`/`main` **之外**才返回 `Structural`（`:162-167`）。
- **登记用例**：`strip.rs:302-304` `test_wordlist_ad_not_in_header` 断言 `wordlist(div class="header") == None`。
- **冲突条款**：`design.md` §2.1.4.5 阶段 2 例外只写"`header` 在 `article`/`main` **内部**不剥离（`SC3-E-39`）"，**隐含** article 外应剥；`spec.md` `SC3-E-32/33/39`。
- **裁决结论**：**已裁决 A（用户 2026-11-21 确认）**：**保留用例口径**，`design.md` 阶段 2 例外改写为"`header` 作为 `class`/`id`/`role` **词**在任何位置都不剥（避免误剥页头导航与文章标题区）；仅 `header` **标签**在 `article`/`main` 外按结构性剥离"。这与 `SC3-E-39` 的"文章内保留"不冲突，并解释了"文章外也不剥"的整词豁免。
- **回滚说明（若否决 A）**：B（改用例为"`body > div.header` 剥、`article > div.header` 不剥"并同步改 `design.md`）属**用例改写**（例数仍 18）。
- **对 113 例口径影响 = 0**（A 不改用例；B 只改断言内容，例数仍 18）。

### 4A.6 DV-6 四处尚未接线（**登记即结，转后续待办 TD-1…TD-4**）

| # | 现象（实测） | 证据 | 条款 | 处置 |
| --- | --- | --- | --- | --- |
| 6-a | 脚注行内 `sup` → `[n]` **未接线**；`blocks.rs` 只处理 `footnote` 标签（`:161`），`grep -rn '"sup"\|<sup' crates/sc-parser/src` → **0** | `internal/blocks.rs:161-169` | `SC3-E-48` | → **TD-1** |
| 6-b | **嵌套 `li` 父子文本重复计入块**：`li` 的 `text = plain_text(&input.text)`（子树全文），父 `li` 已包含子 `li` 文本 | `internal/blocks.rs:126-132` | `SC3-E-44/46` | → **TD-2** |
| 6-c | 剥离记录 `char_count` 用**子树 `total`**（含空白与链接文本），非严格 `plain` | `internal/strip.rs:61`（`text_chars: node.total`）、`:80` | `SC3-E-42/61` | → **TD-3** |
| 6-d | `author_bio` 剥离**前**未把文本回填 `byline`；元数据阶段只用 `[class~="bio"]` 信号（`bio:author`） | `internal/strip.rs:250-256`、`internal/metadata.rs:18/69` | `SC3-E-41` | → **TD-4** |

- **本轮动作**：**不改代码**（用户约束：本轮只修订规格文档）；四项全部转为 4A.7 的后续待办，并标注条款号。
- **对 113 例口径影响 = 0**：TD-1…TD-4 的落地方式统一为"**在既有用例内补断言**"，**不新增 `#[test]`**（详见 4A.7 最后一列）。

### 4A.7 后续待办 TD-1…TD-4（**不计入 8 主任务 / 64 子任务**）

| 编号 | 条款 | 待办内容 | 落地文件 | 验收（可复核） | 对 113 例口径影响 |
| --- | --- | --- | --- | --- | --- |
| **TD-1** | `SC3-E-48` | 行内 `sup` 渲染为 `[n]`，编号与脚注定义序一致（不重编号） | `internal/blocks.rs` | `<p>见<sup>1</sup></p>` → `见[1]`；`test_footnote_order` 仍 2 块、编号 `1,2` | 0（既有用例补断言） |
| **TD-2** | `SC3-E-44/46` | 嵌套 `li` 只取**自身直属文本**，父块不重复包含子列表文本 | `internal/blocks.rs` | 两层 `li` 输入：父块 text 不含子块 text；`test_p_splits` 仍 2 块 | 0（既有用例补断言） |
| **TD-3** | `SC3-E-42/61` | 剥离记录 `char_count` 改用 `plain`（去空白/去链接文本），`stripped_char_count` 仍按 `Σ(char_count × count)` 复算 | `internal/strip.rs`、`internal/pipeline.rs` | `stats::test_stats_ten_fields` 仍绿；`stripped_char_count` 与记录逐条复算相等 | 0（既有用例补断言） |
| **TD-4** | `SC3-E-41` | `author_bio` 剥离**前**把其文本回填 `byline`（当 `byline` 为空时），再剥离 | `internal/pipeline.rs`、`internal/metadata.rs` | `metadata::test_author_bio_fills` 仍绿（`bio_author` 路径不变）；新增 bio 回填断言在既有用例内 | 0（既有用例补断言） |

### 4A.8 DV-7 权重原值与 `design.md` 不一致（**已修正，非遗留偏差**）

- **实测**（`rules.rs:97-128`）：
  - `SCORE_WEIGHTS` = `text 3000 / link 2500 / punctuation 1500 / blocks 1000 / semantic 2000`（Σ=10000）；
  - `CONFIDENCE_WEIGHTS` = `coverage 3000 / link 2000 / structure 2000 / clean 1500 / semantic 1500`（Σ=10000）；
  - `SEMANTIC_WEIGHTS` = `article 10000 / main 9000 / section 6000 / div 4000 / td 2000` + `SEMANTIC_FALLBACK 1000`；
  - `LOGIN_PHRASES` = **8 条**（`login` / `sign in` / `register` / `subscribe` / `paywall` / `登录后阅读` / `付费` / `订阅`）。
- **结论**：与 `design.md` §2.1.4.4 评分表、§2.1.4.9 置信度表、§2.1.4.5 登录墙**逐值一致**；本轮已对齐，**登记为"已修正"，不是遗留偏差**。**对 113 例口径影响 = 0**（`test_score_weights_sum` 与 `test_weights_sum` 的断言值未变）。

### 4A.9 DV-8 4.3 的逆文档序缺陷（**已修复，登记即结**）

- **现象**：原 `dom::collect` 以栈**正序**入栈，`pop` 后为**逆文档序**，`<p>1</p><p>2</p>` 输出 `2`、`1`。
- **修复**：`dom::build` 用 `children.iter().rev()` 入栈（`internal/dom.rs:243-249`），先序索引恢复；`dom` 内联用例仍 **4 个**（未新增第 5 个，`LIST` 的 `dom::` 计数保持 4）。
- **对 113 例口径影响 = 0**（例数不变）。

---

## 5. fixture 建集与 RT-01（`SC3-A8…A10`、Q-5）

**目标**：建立 10 页合成 fixture + 10 份人工金标 + 12 组边界夹具，并让 `tests/rt01.rs` 的 8 个指标用例可判。
**组内依赖**：5.1 → 5.2 → 5.3 → 5.4 → 5.5 → 5.6 → 5.7。**组外前置**：2.7（L6）、4.12（可解析）。
**组级验收（两阶段，v1.1.1 口径）**：**5.5 首跑**（`expected_block_sha256` 仍为空串）→ `cargo test -p sc-parser rt01` 为 **7 passed / 1 failed**，唯一失败例必须是 `test_block_sha256_10` 且失败信息含"待回填 expected_block_sha256"；**5.6 回填完成后** → **8 passed**。其余指标：`recall ≥ 0.95`、逐页 `hits_i ≥ 17/20`、`residue_ratio ≤ 0.05`、`excluded_hits ≤ 10/50`、`script_leak=0`；`title/byline/language=10/10`、`published_at ≥ 8/10`；`REVIEW.md` 的 `fix` 计数 **0**。**对 113 例口径影响 = 0**（`rt01` 的 8 例已计入 113，见 6.1 逐模块表；本条只改"何时算通过"的判定方式，不增删用例）。
**诚实口径**：全部为**合成 fixture，非真实站点抓取**；报告必须写"结构等价样例"，**不得**声称"实测 10 个真实站点"（C-7/G-7）。

### 5.1 `fixtures/web/` 目录与 10 个页面

- **当前进度（2026-11-21 只读实测：6/10，不得当作已完成）**：
  - **已建 6 个**（当前仍在 `crates/sc-parser/fixtures/web/`，**按 O-1 = B 尚待移到仓库根**）：`news_portal.html`、`tech_blog.html`、`wechat_long.html`、`forum_qna.html`、`docs_site.html`、`wiki_entry.html`；证据：`find crates/sc-parser/fixtures/web -maxdepth 1 -name '*.html' | wc -l` → **6**。
  - **迁移动作（交付动作，本文档不执行移动）**：把 6 个 HTML 由 `crates/sc-parser/fixtures/web/` 移到仓库根 `fixtures/web/`；复核命令：`find fixtures/web -maxdepth 1 -name '*.html' | wc -l` → **6**，`find crates/sc-parser/fixtures -type f | wc -l` → **0**。
  - **待建 4 个**：`product_page.html`、`gov_notice.html`、`indie_blog.html`、`media_column.html`。
  - **尚未建**：`expected/`（10 份金标）、`edge/`（12 组）、`expected/REVIEW.md`。
  - **当前卫生态**：`python3 -B scripts/check_repo_hygiene.py` → **`passed=7 failed=1`、`files=104 violations=6`、`exit=2`**（6 条均为 `crates/sc-parser/fixtures/web/*.html :: L1 不允许 .html`，路径口径见 0.4 的 **O-1**）；迁移到仓库根后（未新增文件）预期 **`passed=8 failed=0`、`files=104 violations=0`**。**对 113 例口径影响 = 0**。

- [ ] 建 10 个页面（`news_portal.html`、`tech_blog.html`、`wechat_long.html`、`forum_qna.html`、`docs_site.html`、`wiki_entry.html`、`product_page.html`、`gov_notice.html`、`indie_blog.html`、`media_column.html`）
  - **目标**：每页结构等价对应站点类型，含 `spec.md` §5.7.2 规定的噪声与作者/时间信号。
  - **文件**：`fixtures/web/*.html`（10 个）+ `fixtures/web/{expected,edge}/` 目录（**仓库根**，与 `design.md` §2.7.1 一致；O-1 = B）。
  - **验收 `[本机]`（完成态）**：`find fixtures/web -type f | wc -l` → **10**（5.1 完成时；5.2–5.4 完成后全组为 **33**）；`python3 -B -c` 断言每页 `size ≤ 204800` 且 `bytes.decode("utf-8")` 成功；`grep -rnE 'api_key|apiKey|createWorkBuddyCloud|/\.cloud/llm/' fixtures` → **0**；`grep -rnE '/Users/|/home/' fixtures` → **0**；`find fixtures -name '*.js'` → **0**；`HYGIENE` → `passed=8`、`violations=0`（**前提**：6 个 HTML 已按 O-1 = B 移到仓库根）。
  - **路径基准（O-1 = B，强制）**：`tests/support/fixture.rs` 的 `path()` 以**仓库根**为基准——`Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")`（`CARGO_MANIFEST_DIR` 指向 `crates/sc-parser`，其**上两级**即仓库根）；**不得**再拼 `CARGO_MANIFEST_DIR/fixtures`，也不得使用绝对路径字面量。
  - **条款**：`SC3-E-66`、`SC3-A8`；`design.md` §2.7.1/§2.7.2、`spec.md` §5.7.2、C-7、Q-5。
  - **边界**：正文必须自写，**不得**复制受版权保护的正文；`must_include`/`must_exclude` 锚点必须页内唯一（5.2 核验）；不写独立 `.js`。
  - **回滚**：删 `fixtures/`（**先删 fixture 再删 L6**，见 8.4 回滚序）。**本轮 v1.2 文档修订不执行回滚，不移动/不删除已写 fixture**。

### 5.2 10 份金标 JSON（人工，禁止由实现生成）
- [ ] 建 `fixtures/web/expected/<name>.json`，每份含 `title`/`byline`/`published_at`/`language`/`must_include[20]`/`must_exclude[5]`/`expected_block_sha256`/`stripped_reasons_min`/`review`
  - **目标**：让 RT-01 的召回/残留有**人工核定**的对照物，而不是实现自证（`spec.md` §5.7.1 口径说明 2）。
  - **文件**：`fixtures/web/expected/*.json`（10 份；仓库根，与 `design.md` §2.7.1 一致，O-1 = B）。
  - **验收 `[手工]`**：每份 `must_include` 恰 20 条、`must_exclude` 恰 5 条；`must_exclude` 的 5 条分别来自导航/页脚侧栏/评论/广告推荐/分享订阅（五类各 ≥1）；`must_include` 归一化后 ≥12 字符、`must_exclude` ≥8 字符。
  - **验收 `[本机]`**：`python3 -B -c` 逐份断言 `len==20/5`，且在对应页面文本中 `text.count(anchor)==1`（唯一性）；`expected_block_sha256` **允许首版为空串**（5.6 回填），其余字段不得为空。**空串阶段的判定口径（v1.1.1 固定为方案一）**：`test_block_sha256_10` **必须显式失败**并打印"待回填 expected_block_sha256"，**不得**用 `return`/`#[ignore]`/`if 空串 { continue }` 伪装通过；因此 5.5 首跑为 **7 passed / 1 failed**，5.6 回填后才达 **8 passed**（与 5 章组级验收、5.6 验收文字一致）。**对 113 例口径影响 = 0**。
  - **条款**：`SC3-A8/A10`；`design.md` §2.7.3、D-17、`spec.md` §5.7.4。
  - **边界**：`title`/`byline` 由人工核对；`byline` 必须非空（10 页设计保证有作者信号，Q-4）；**不得**由被测实现填写 `must_include`/`must_exclude`。
  - **回滚**：删 `fixtures/web/expected/*.json`（RT-01 立即不成立；本轮不执行）。

### 5.3 `fixtures/web/edge/` 12 组边界夹具（TQ-2 = B，原始字节后缀）
- [ ] 建 12 组边界输入；**5 组字节夹具用 `.bin/.txt`、7 组结构夹具用 `.html`**（TQ-2 = B 已裁决）
  - **目标**：让 `SC3-A11` 的 12 组用例有文件型输入，且后缀与 L6 白名单（`contracts.py:476` 已含 `.bin`/`.txt`）一致。
  - **文件**（仓库根，共 12 个）：
    - 字节夹具（5）：`fixtures/web/edge/empty.bin`（0 字节）、`whitespace.txt`（`"   \t\n"`）、`bom_only.bin`（`EF BB BF`）、`gbk_page.bin`（GBK 字节）、`invalid_utf8.bin`（孤立续字节）；
    - 结构夹具（7）：`deep_10000.html`、`unclosed.html`、`entities.html`、`pre_block.html`、`footnotes.html`、`table_3x3.html`、`login_wall.html`。
  - **验收 `[本机]`**：后缀分布——`find fixtures/web/edge -maxdepth 1 -type f -name '*.bin' | wc -l` → **4**、`-name '*.txt'` → **1**、`-name '*.html'` → **7**（合计 12）；`empty.bin` 0 字节；`whitespace.txt` 内容为 `"   \t\n"`；`bom_only.bin` 前 3 字节 `EF BB BF`；`gbk_page.bin` 不是合法 UTF-8（`bytes.decode("utf-8")` 抛异常，**原始字节原样保存**）；`invalid_utf8.bin` 含孤立续字节；`deep_10000.html` 含 10,000 层 `div`。**L6 规则可用性（O-1 = B 后为实路径）**：`layer_of("fixtures/web/edge/gbk_page.bin").layer_id == "L6"`、`layer_of("fixtures/web/edge/whitespace.txt").layer_id == "L6"`；`HYGIENE` 的 `check_file_whitelist` 不再因后缀变红。**对 113 例口径影响 = 0**（12 组用例数量不变）。
  - **验收 `[手工]`**：`docs/specs/sc_parser/report.md` §8.4 登记 **TQ-2 = B 落点**："5 组字节夹具用 `.bin/.txt` 原始字节后缀（与 `spec.md` §5.7.2、`design.md` §2.7.1 一致），7 组结构夹具用 `.html`；后缀承载字节类型，不改变用例语义"；复核命令 `grep -c 'gbk_page.bin' docs/specs/sc_parser/report.md` ≥ 1。**不再登记"`gbk_page.html` 后缀偏差"**（该偏差随 TQ-2 = B 消失）。**对 113 例口径影响 = 0**。
  - **条款**：`SC3-A11`；`spec.md` §5.7.2/§5.7.3、`design.md` §2.7.1、U-02、TQ-2。
  - **边界（文件名语义）**：**后缀承载字节类型，不是实现偏好**——`.bin` 表示"原始字节、不保证 UTF-8"，`.txt` 表示"ASCII 空白原始字节"，`.html` 表示"结构型 HTML 输入"；不得因实现读取方便而改用 `.html`，也不得把 GBK 字节写成乱码字符串字面量（`spec.md` §5.7.2）。**对 113 例口径影响 = 0**（12 组用例数量不变）。
  - **回滚**：删 `fixtures/web/edge/`（本轮不执行）。

### 5.4 `REVIEW.md`：10 行人工签署
- [ ] 建 `fixtures/web/expected/REVIEW.md`，逐页记录 `page | reviewer | date | verdict(ok|fix) | notes`
  - **目标**：让"剥离区域清单"与"标题/作者来源"两项有人工背书。
  - **文件**：`fixtures/web/expected/REVIEW.md`（仓库根，O-1 = B）。
  - **验收 `[手工]`**：恰好 10 行数据行；`verdict=fix` 计数 **0**；每行 `notes` 至少包含"剥离区数"或"标题/作者来源"之一。
  - **验收 `[本机]`**：`python3 -B -c` 解析表格 → `rows=10 fix=0`；`layer_of("fixtures/web/expected/REVIEW.md").layer_id` → **`L6`**（L6 前缀长 8 > L4 的 1，`.md` 归 L6）。
  - **条款**：`spec.md` §5.7.4；`design.md` §2.7.5。
  - **边界**：`fix>0` 时 RT-01 判不通过；`REVIEW.md` 属 `.md`，L6 与 L4 均允许（归 L6）。
  - **回滚**：删 `fixtures/web/expected/REVIEW.md`（RT-01 立即不成立；本轮不执行）。

### 5.5 `tests/rt01.rs`：8 个 RT-01 指标用例
- [ ] 实现 `test_recall_200`、`test_residue_5pct`、`test_excluded_hits`、`test_script_leak`、`test_metadata_10`、`test_block_sha256_10`、`test_stripped_reasons_min`、`test_review_verdict_zero_fix`
  - **目标**：把 `SC3-A8/A10/A12` 的 8 个指标逐项做成**可失败**断言，而不是只打印。
  - **文件**：`crates/sc-parser/tests/rt01.rs`（≤300 行）+ `tests/support/fixture.rs` 的归一化（`path()` 以仓库根为基准，见 5.1 的 O-1 = B 说明）。
  - **验收 `[本机]`（两阶段，v1.1.1 口径）**：**5.5 首跑**（金标 `expected_block_sha256` 仍为空串）→ `cargo test -p sc-parser rt01` 为 **7 passed / 1 failed**，唯一失败例必须是 `test_block_sha256_10` 且断言消息含"待回填 expected_block_sha256"（空串口径见 5.2）；**5.6 回填后** → **8 passed**。**不得**为了首跑变绿而把该用例跳过、`#[ignore]` 或提前 `return`。失败时必须打印逐页 `hits_i`（20 列）与 `residue_chars`，**不得**打印正文全文（`SC3-E-05`）。**对 113 例口径影响 = 0**（8 个 `rt01` 用例数量不变，只改两阶段判定）。
  - **验收 `[手工]`**：`test_metadata_10` 的四行合计：`title=10/10`、`byline=10/10`、`published_at ≥ 8/10`、`language=10/10`；`test_stripped_reasons_min` 每页 ≥2 类 `reason`，且 10 页覆盖 **`structural`（含词表阶段）/`comment`/`ad`/`repeated` 各 ≥1**（`SC3-A8` 的 `reason=comment ≥1` 与 `reason=repeated ≥1`）。**命名口径（v1.2，按 TQ-12 已裁决 A；v1.1 原文误写 `wordlist` 单列）**：`StripReason` 实测 **9 变体且不存在 `Wordlist`**（`api.rs:366-385`；`grep -rn 'Wordlist' crates/sc-parser/src` → **0**），阶段 2 词表命中返回 `StripReason::Structural`（`internal/strip.rs:158-179`），故本条**不要求** `wordlist` 单列 reason；`spec.md` §5.3.1-13 / `SC3-E-42` 字面列有 `wordlist` 名，**本轮不改 `spec.md`**，该命名偏差由 `report.md` §8.4 登记。**若后续改判 TQ-12 = B（新增 `Wordlist` 变体）**，本条回改为 5 类（`structural/wordlist/comment/ad/repeated`）并重跑 `rt01`。**对 113 例口径影响 = 0**（8 个 `rt01` 用例数量不变）。
  - **条款**：`SC3-A8/A10/A12`、`SC3-E-55/61`；`design.md` §2.7.4、§2.1.4.5。
  - **边界**：`hits_i ≥ 17/20` 必须逐页断言（防止"9 页满分 + 1 页全失"）；`excluded_hits ≤ 10`；`script_leak=0` 覆盖 `<script`/`</script`/`javascript:`/`function(`/`var `/`const `；`test_block_sha256_10` 的空串阶段判定与 5.2/5.6 一致（**显式失败，不跳过**）；fixture 读取一律走 `support::fixture::path()`（仓库根基准），**不得**写 `CARGO_MANIFEST_DIR/fixtures`。
  - **回滚**：删用例（`rt01` 回骨架）。

### 5.6 首跑与 `expected_block_sha256` 闭环（D-17）
- [ ] 首次运行产出 10 个块序列指纹，人工核对块序列后写回金标
  - **目标**：指纹只作"防回归压缩表示"，**不**替代人工对块序列的核对（D-17）。
  - **文件**：`fixtures/web/expected/*.json`（回填 `expected_block_sha256`；仓库根，O-1 = B）。
  - **验收 `[本机]`**：**回填前**，`test_block_sha256_10` 必须为**显式失败**且消息含"待回填 expected_block_sha256"（5.5 首跑 7 passed / 1 failed）；**回填后** 10 个值均为 **64 位小写十六进制**（正则 `^[0-9a-f]{64}$`），`cargo test -p sc-parser rt01` → **8 passed**，`test_block_sha256_10` 复跑通过；`tests/support/sha256.rs` 的 2 个 NIST 向量通过。**对 113 例口径影响 = 0**。
  - **验收 `[手工]`**：每页核对记录含"块数 + 前 5 块 `kind` + 每块前 32 字符"；核对人签署；**不得**把全文贴进日志。
  - **条款**：`SC3-A12`、`SC3-E-05/59`；`design.md` §2.6.2、§2.7.3、D-17。
  - **边界**：指纹字节串规范固定为 `kind\x1f text\x1f level\x1f ordered\x1f lang\x1f cells.join(\x1e)`，块间 `\x1d`；缺失字段写空串。
  - **回滚**：清空 10 个 `expected_block_sha256`（`test_block_sha256_10` 随即**显式失败**，与 5.5 首跑口径一致；本轮不执行）。

### 5.7 召回/残留口径核对（U-06）
- [ ] 核对归一化函数、`hits_i`、`residue_chars` 三项口径与 `spec.md` §5.7.4 一致
  - **目标**：防止"指标定义被实现改写"导致召回虚高。
  - **文件**：`crates/sc-parser/tests/support/fixture.rs`（≤140 行）。
  - **验收 `[本机]`**：`grep -c 'to_lowercase' crates/sc-parser/tests/support/fixture.rs` ≥ 1；归一化四步（`\n`→空格 / 连续空白→单空格 / `trim` / 小写）在 1 个内联样本上逐项断言；`residue_chars` 对"片段长 10、出现 2 次"的样本返回 **20**（全部不重叠出现之和）。
  - **验收 `[手工]`**：报告写 `nfc=not_applied`，并注明"fixture 建库规范强制 NFC，运行时不归一化"（U-06）。
  - **条款**：`SC3-A8`；`spec.md` §5.7.4；`design.md` §2.7.4、U-06。
  - **边界**：**不得**引入 `unicode-normalization`；**不得**用"只数第一次出现"替代 `residue_chars`。
  - **回滚**：无（只改测试辅助）。

---

## 6. 测试落点：113 例（`SC3-A2/A3`）

**目标**：让 113 个登记用例**逐个有落点、可枚举、可计数**；并明确"本机可跑 / 仅 CI"。
**组内依赖**：6.1 → 6.2 → 6.3 → 6.4 → 6.5 → 6.6 → 6.7。**组外前置**：4（内联 86）、5.5（rt01 8）。
**组级验收**：`LIST` 输出口径见 6.1；`TESTP` 全绿；零 dev 依赖；`cargo nextest`（CI）全绿。

### 6.1 计数口径：113 / canary / mutation 三分法（TQ-4）
- [ ] 固化"设计登记数 113 + canary 1 + mutation 1"的计数口径，并逐模块核对
  - **目标**：避免把 canary 与变异语料混进 113，也避免为凑数而删登记用例。
  - **文件**：无（口径进 8.1 报告）。
  - **逐模块登记表（唯一口径，`design.md` §2.9.2）**：
    | 位置 | 例数 |
    | --- | --- |
    | `api.rs` | 4 |
    | `decode.rs` | 16 |
    | `precheck.rs` | 3 |
    | `dom.rs` | 4 |
    | `candidate.rs` | 6 |
    | `strip.rs` | 18 |
    | `signature.rs` | 3 |
    | `blocks.rs` | 13 |
    | `metadata.rs` | 12 |
    | `confidence.rs` | 4 |
    | `stats.rs` | 3 |
    | `tests/boundary.rs` | 12 |
    | `tests/determinism.rs` | 3 |
    | `tests/rt01.rs` | 8 |
    | `tests/perf.rs`（`#[ignore]`） | 4 |
    | **合计** | **113** |
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-parser -- --list > /tmp/t09_list.txt
    grep -c ': test' /tmp/t09_list.txt                                   # → 115
    grep -cE 'test_canary_parse_minimal_html|mutation_1000_deterministic' /tmp/t09_list.txt   # → 2
    ```
    人工核对 `115 - 2 = 113`；逐模块计数用 `grep -c '<module>::' /tmp/t09_list.txt` 与上表逐行相等；`113` 中含 **4 个 `#[ignore]`**（perf），`+mutation` 后为 **5 ignored**。
  - **条款**：`SC3-A3`；`design.md` §2.9.2、§2.9.4、D-18。
  - **边界**：`design.md` §2.9.1 的"约 70 个内联"是粗估，与 §2.9.2 逐模块相加的 **86** 不一致；**以 113 为唯一登记口径**，报告并列"§2.9.1 约 70（粗估）/ §2.9.2 86（逐模块）"。
  - **回滚**：无（口径文档）。

### 6.2 `tests/boundary.rs`：`SC3-A11` 的 12 组
- [ ] 实现 `test_a11_1`…`test_a11_12`（对应 `spec.md` §5.7.3 表）
  - **目标**：12 组边界全部"断言正确变体"，失败用例 `partial_on_fail=0`。
  - **文件**：`crates/sc-parser/tests/boundary.rs`（≤320 行，含 3.8 的 canary 位置）。
  - **验收 `[本机]`**：`cargo test -p sc-parser boundary` → **12 passed**（canary 另计 1）；逐组：空文档 → `empty_input`；纯脚本 → `no_content` + `script_leak=0`；单段落 → 1 块、`confidence ≥ 30`；深嵌套 → 不 panic + `too_deep`；8 MiB 边界 → 恰好通过 / +1 `too_large` / 9 MiB ≤20 ms；GBK → `invalid_encoding` + `fffd_ratio=0`；未闭合 → ≥2 块；实体 → 前四个解码、后两个保留 + `unknown_entity_count=2`；`pre` → 逐字符；脚注 → 2 块、编号 `1,2`；表格 → 3 个 `TableRow` / 关闭 0 个 + warning；登录墙 → `no_content` + `teaser_chars=0`。
  - **条款**：`SC3-A11`、`SC3-E-13…18/22/26/38/43/45…54/57/59`；`design.md` §2.9.2。
  - **边界**：12 组中可用 `&str` 内联的必须内联（"解析核心不依赖 fixture"）；只有 5.3 的文件型输入才读 `fixtures/web/edge/`，一律经 `tests/support/fixture.rs::path()` 解析，基准为**仓库根**（`env!("CARGO_MANIFEST_DIR")` 的上两级 + `fixtures`；O-1 = B），**不得**写 `CARGO_MANIFEST_DIR/fixtures` 或绝对路径字面量。
  - **回滚**：删 12 例（`boundary` 仅剩 canary）。

### 6.3 `tests/determinism.rs`：3 例（`SC3-A9/A12`）
- [ ] 实现 `test_repeat100_sha256_single`、`test_source_invariance`、`test_warning_order_stable`
  - **目标**：同输入 100 次输出 `sha256` 单一；四组来源变化 `source_variance=0`；告警顺序稳定。
  - **文件**：`crates/sc-parser/tests/determinism.rs`（≤160 行）。
  - **验收 `[本机]`**：`cargo test -p sc-parser determinism` → **3 passed**；输出 `sha256=<hex> runs=100 confidence=<n>`；四组来源（`url=None`/`url=invalid`/改文件名/改 `content_type`）的 `blocks` `sha256` 相同；`metadata` 逐字节相同（`metadata_variance=0`）。
  - **条款**：`SC3-A9/A12`、`SC3-E-03/19/28`；`design.md` §2.6.5。
  - **边界**：使用 5.1 的 1 页 fixture（只读）；不得依赖 `HashMap` 迭代序；不得读系统时钟。
  - **回滚**：删 3 例。

### 6.4 `tests/perf.rs`：4 例 `#[ignore]` 与双阈值（U-03）
- [ ] 实现 `perf_p95_p99`、`perf_batch10`、`perf_peak_mem`、`perf_single_target_50ms`
  - **目标**：一次运行产出 4 个实测值 + 3 档 verdict，不把门限改成 50 ms。
  - **文件**：`crates/sc-parser/tests/perf.rs`（≤120 行）。
  - **验收 `[本机·耗时]`**：`cargo test -p sc-parser --release perf_ -- --ignored --nocapture` → **4 passed**，打印 `p95_ms`、`p99_ms`、`batch10_ms`、`peak_mem_mb` 四行，并逐行附 `target`/`budget`/`verdict`。
  - **判定（三档，`SC3-E-02` 禁止"接近预算"）**：`p95 ≤ 50` → `达标`；`50 < p95 ≤ 200` → `达门限未达目标`（黄）；`p95 > 200` → `未通过`（红）。`p99 > 400`、`batch10 > 1500`、`peak > 16 MiB` 任一 → `未通过`。
  - **条款**：`SC3-E-01/02`、`SC3-A13`、Q-13、U-03；`design.md` §2.11.3。
  - **边界**：参考机与"是否含 fixture 文件 IO"必须写进输出；`Instant` 只允许出现在本文件；`#[release]` 计时不得用 `cargo test` debug 结果冒充。
  - **回滚**：删 4 例（`LIST` 减 4，ignored 减 4）。

### 6.5 `mutation_1000_deterministic`：`SC3-A14` 的 1000 变异（1 例，114 之外）
- [ ] 实现固定 LCG（`a=6364136223846793005`、`c=1442695040888963407`、`x0=0x5C_3E_9A_11`）与 8 类变异算子
  - **目标**：让"不 panic / 不 abort / 不 OOM"成为可复算的负向证据，而不是口头承诺。
  - **文件**：`crates/sc-parser/tests/boundary.rs`（或 `tests/perf.rs`；**只允许一处**）。
  - **验收 `[本机·耗时]`**：`cargo test -p sc-parser --release mutation_ -- --ignored --nocapture` → `1 passed`，打印 `panic_count=0 abort_count=0 oom=false too_deep_hits=<n>`（`> 0`）与 9 桶直方图（8 码 + `Ok`）。
  - **条款**：`SC3-A14`、`SC3-E-04/10`；`design.md` §2.5.3。
  - **边界**：不读系统熵、不用 `rand`；本用例**不计入 113**（6.1 三分法）；若 `panic_count>0`，判失败，**不得**用 `catch_unwind` 改判通过。
  - **回滚**：删用例。

### 6.6 零 dev 依赖（C-4/Q-12）
- [ ] 证明 `sc-parser` 无 `[dev-dependencies]`，无 `insta`/`tempfile`/`rand`/`serde_json`/`sha2`
  - **目标**：守住 `check_dev_edges=0` 与"测试零第三方"。
  - **文件**：`crates/sc-parser/Cargo.toml`（只读）。
  - **验收 `[本机]`**：`python3 -B -c` 读 `Cargo.toml` → `dev-dependencies` 键**不存在**；`grep -rnE 'insta|tempfile|rand::|rstest|proptest|serde_json|sha2' crates/sc-parser` → **0**；`DEPS` → `dev_edges=0 build_edges=0`。
  - **条款**：Q-12、C-4；`design.md` §2.9.3、`spec.md` C-4。
  - **边界**：`scraper` 必须留在 `[dependencies]`；任何 dev 依赖都会使 `external` 与白名单再变，须另行登记（非本裁决范围）。
  - **回滚**：无（未改）。

### 6.7 本机 vs 仅 CI 判定，与 workspace 总数
- [ ] 实测本机能跑哪些，其余标 `[仅 CI]`；并给出 92 → 113 的关系
  - **目标**：不把"CI 通过"写成"本机通过"，也不把 `cargo check` 冒充测试。
  - **文件**：无（判定进 8.1 报告）。
  - **验收 `[本机]`**：`TESTP` → `110 passed; 0 failed; 5 ignored`（113 中 4 个 perf + 1 个 mutation 为 ignore；canary 为普通用例）；若 canary 失败，全部改标 `[仅 CI]` 并写"本机未验证"。
  - **验收 `[仅 CI]`**：`cargo nextest run --workspace` 通过（nextest 不跑 doctest，避开 `sc-core` 的 rustdoc ICE，G-11）；`cargo deny check` 通过；第 15 步性能步通过。
  - **计数关系（并列，不合并）**：T-08 `sc-store` **92**（4 ignored）；T-09 `sc-parser` **113**（4 ignored）+ canary 1 + mutation 1；设计口径合计 **205**，`--list` 实测口径 **207**（`92 + 115`）。`report.md` 必须五项都写，**不得**只给一个数。
  - **条款**：`SC3-A2/A3`、`SC3-A15`；`design.md` §2.9.4、`spec.md` C-5。
  - **边界**：`cargo test --workspace` 仍可能因 `sc-core` doctest ICE 失败（G-11），**不得**据此判 T-09 失败；以 `-p sc-parser` 与 CI nextest 为准。
  - **回滚**：无。

---

## 7. 跨规格校验（`SC3-A4…A16`）

**目标**：16 项验收**逐项给命令 + 退出码 + 计数/行数**，并把"本机 / 仅 CI / 未取得"分清。
**组内依赖**：7.1 → 7.7。**组外前置**：2、4、5、6 全部完成（7.2/7.6 依赖 2.4；7.4 依赖 6.4）。
**组级验收**：`SC3-A4…A16` 中，本机可判项全绿；不可判项写"未验证"并附补齐命令。

### 7.1 `SC3-A6`：九项源码扫描（`hits=0`）
- [ ] 逐项扫描网络/文件写/时钟/环境/模型/领域 ID/域名/日志泄漏/panic 风险
  - **目标**：把"不该出现的东西"变成九行计数，而不是人工目测。
  - **文件**：无（只读扫描）。
  - **验收 `[本机]`**：
    ```bash
    S=crates/sc-parser/src
    printf 'net=%s\n'    "$(grep -rnE 'std::net|TcpStream|reqwest|hyper|ureq|socket' $S | wc -l | tr -d ' ')"
    printf 'fswrite=%s\n' "$(grep -rnE 'std::fs::write|File::create|OpenOptions|create_dir|tempfile' $S | wc -l | tr -d ' ')"
    printf 'clock=%s\n'   "$(grep -rnE 'SystemTime::now|Instant::now' $S | wc -l | tr -d ' ')"
    printf 'env=%s\n'     "$(grep -rn 'std::env' $S | wc -l | tr -d ' ')"
    printf 'llm=%s\n'     "$(grep -rnE 'prompt|llm|chat|tool_call|kp_extract' $S | wc -l | tr -d ' ')"
    printf 'coreid=%s\n'  "$(grep -rnE 'KpId|NodeId|Ulid|canonical_name' $S | wc -l | tr -d ' ')"
    printf 'domain=%s\n'  "$(grep -rniE 'https?://|\.(com|cn|org|net|io|dev)\b' $S | wc -l | tr -d ' ')"
    printf 'redb=%s\n'    "$(grep -rnE 'db\.|redb' $S | wc -l | tr -d ' ')"
    python3 -B - <<'PY'
    import pathlib
    hits = 0
    for p in pathlib.Path("crates/sc-parser/src").rglob("*.rs"):
        text = p.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
        for pat in ("unwrap()", "expect(", "panic!", "unreachable!", "unimplemented!"):
            hits += text.count(pat)
    print(f"panic_risk={hits}")
    PY
    ```
    期望九行全为 `0`。
  - **验收 `[手工]`**：`warning.detail` 的截断样例（500 字符输入触发失败）`detail_len ≤ 33`；`prompt`/`api_key`/`token` 命中 0。
  - **条款**：`SC3-A6`、`SC3-E-05/06/09/10/12/34/64/65/66/70`；`design.md` §2.4.4、§0.3。
  - **边界**：扫描范围**仅 `src`**（测试代码不受限，但 `src` 内 `#[cfg(test)]` 之后的行由脚本剥离）；`domain` 用 `-i` 捕获大小写；`redb` 单列，因其属 `SC3-E-66`。
  - **回滚**：无。

### 7.2 `SC3-A4` / `SC3-A5`：依赖树与白名单
- [ ] 证明 `sc-parser` 的依赖集合 = `{sc-core, scraper} + K`，且与白名单逐条相等
  - **目标**：把"引入第三方"限制在**已登记**的范围内。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`TREE` → 含 `sc-core`、`scraper` 与 K 条传递依赖，**无** `reqwest`/`hyper`/`ureq`；`DEPS` → `packages=11+K external=2+K whitelisted=2+K unlisted=0 stale=0`；`SHAPE` → `scraper = "=X.Y.Z"`；`cargo metadata --no-deps` 的 `sc-parser.dependencies` 与白名单 `name/version` 逐条相等。
  - **验收 `[仅 CI]`**：`cargo deny check licenses` 退出 0（许可证 ⊆ `deny.toml` allow）。
  - **条款**：`SC3-A4/A5`、`SC3-E-68/69/71`；`design.md` §2.8.2/§2.8.3。
  - **边界**：`SC3-E-68`（裁决前零第三方）**已因 Q-1=A 失效**，报告必须写"失效原因：用户裁决 Q-1=A"，**不得**写"违反/未满足"。
  - **回滚**：按 2.4 回滚序列。

### 7.3 `SC3-A9` / `SC3-A12`：来源不变性与确定性
- [ ] 复跑 6.3 并留存四组 `sha256` 与 100 次单值
  - **目标**：证明解析语义不受 `url`/文件名/`content_type` 影响，且输出逐字节可复现。
  - **文件**：无（复用 6.3 用例）。
  - **验收 `[本机]`**：`cargo test -p sc-parser determinism` → 3 passed；报告写入 `source_variance=0`、`metadata_variance=0`、`sha256=<hex> runs=100 confidence=<n>`。
  - **条款**：`SC3-A9/A12`、`SC3-E-03/19/28`；`design.md` §2.6.5。
  - **边界**：四组来源必须含"`url=None`"与"不存在的域名"两态；`confidence` 必须恒等，不能只断言"在范围内"。
  - **回滚**：无。

### 7.4 `SC3-A13` / `SC3-A14`：性能与恶意输入（双阈值）
- [ ] 复跑 6.4/6.5，按三档 verdict 落表
  - **目标**：给"目标 50 ms / 门限 200 ms"两列，并给 1000 变异的四项计数。
  - **文件**：无（复用 6.4/6.5）。
  - **验收 `[本机·耗时]`**：`--release perf_ -- --ignored --nocapture` → 4 passed；`--release mutation_ -- --ignored --nocapture` → 1 passed，`panic_count=0 abort_count=0 oom=false too_deep_hits>0`。
  - **验收 `[仅 CI]`**：第 15 步与 CI 的 release 缓存下同命令；本机超时记"未验证"。
  - **条款**：`SC3-A13/A14`、`SC3-E-01/02/04`、Q-13、U-03；`design.md` §2.11.3。
  - **边界**：报告必须两列（`实测`/`budget`）+ 一列（`target`）；`>50 且 ≤200` 写"达门限未达目标"，**不得**写"基本满足"。
  - **回滚**：无。

### 7.5 `SC3-A15`：仓库卫生与计数
- [ ] 证明 L6 + 64 个 `.rs` + 11 行入口下，8 条卫生断言仍全绿
  - **目标**：让"新增 24 文件"不把 T-06 的卫生门禁带红。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`HYGIENE` → `SUMMARY passed=8 failed=0`、`check_file_whitelist :: files=108 violations=0`（方案 A/B；方案 C 为 103）、`check_skeleton_size :: entries=9 checked=8 violations=0`、`I-1 rust_sources=64`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`；`DEPS` 的 `allowed=21 actual=21`；`LIBLINE=11`；`grep -nE 'use |struct |enum |impl |trait |const |static ' crates/sc-parser/src/lib.rs` → 0（去注释后）。
  - **验收 `[手工]`**：报告并列"T-06 9 / T-07 23 / T-08 41 / T-09 64"，**不得**只写 64；`I-1` 的 64 与 design 预测 65 的差额须解释（TQ-3）。
  - **条款**：`SC3-A15`、`SC3-E-07`；`design.md` §2.10.2、`spec.md` C-5。
  - **边界**：不改 `check_repo_hygiene.py`；`sc-parser` 仍留在 `SKELETON_PHASE_CRATES`（Q-10）；入口不得 `pub use`。
  - **回滚**：见 8.4 回滚序。

### 7.6 `SC3-A16`：隔离、镜像与映射（`mapping_ok=2/5`）
- [ ] 逐项核对 11 个前序文件 sha256、两侧镜像、条款计数、字段映射、`.rs` 计数
  - **目标**：证明 T-09 没有偷改上游，且把 U-01 的缺口如实写死。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：11 个文件 `SHA` 与 `spec.md` 附录 E 的基线**逐字相同**（`workspace_skeleton/{spec,design,tasks}`、`sc_core_domain/{spec,design,tasks,report}`、`sc_store/{spec,design,tasks,report}`）；`cmp docs/specs/sc_parser/tasks.md .codeartsdoer/specs/sc_parser/tasks.md` → 无输出；`grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` → **71**；`RSCOUNT` → **64**。
  - **验收 `[手工]`**：映射表逐字段比对 `sc-core::Source`：`title→title` ✓、`byline→author` ✓、`published_at→（不存在）`、`language→（不存在）`、`text→（不存在）` → **`mapping_ok=2/5`**；报告显式写"`SC3-A16` 的字面 `mapping_ok=true` **不可达**"，**不得**伪造 5/5。
  - **条款**：`SC3-A16`、`SC3-E-67`；`design.md` §2.3.3、§2.10.4、U-01、TQ-3/TQ-5。
  - **边界**：`.rs` 计数写 **64** 并并列 design 的 **65**；`ears=71` 由附录 A 行数复核；镜像**必须**逐字节一致（含末尾换行）。
  - **回滚**：无（只读）。

### 7.7 CI 第 15 步与第 14 步 marker（仅此处可改 `ci.yml`）
- [ ] 在第 13 步之后插入 sc-parser 性能步；第 14 步保留 `[skipped][T-09]` marker，只改注释
  - **目标**：让性能与变异在 CI 有固定步骤，同时不破 `check_ci_contract` 的 7 条断言。
  - **文件**：`.github/workflows/ci.yml`。
  - **验收 `[本机]`**：`CIC` → `SUMMARY passed=7 failed=0`；`grep -c '\[skipped\]\[T-09\]' .github/workflows/ci.yml` → **1**；`grep -cE 'continue-on-error|\|\| true|set +e' .github/workflows/ci.yml` → **0**；新增步骤文本含 `cargo test -p sc-parser --release perf_ -- --ignored --nocapture`，且**不写** `1.85`（`check_toolchain_pin` 会命中）。
  - **验收 `[仅 CI]`**：第 15 步实际执行结果（结论未取得时写"未取得结果"，**不得**推测）。
  - **条款**：`SC3-A13`、`SC3-A15`；`design.md` §2.10.3、U-11。
  - **边界**：不改 `REQUIRED_JUST_TASKS`/`CI_REQUIRED_JUST_REFERENCES`/`CI_SKIPPED_MARKERS`；不新增 `verify-*` 任务（`check_no_duplicate_logic`）。
  - **回滚**：删除第 15 步；第 14 步注释还原（`CIC` 仍 7/7）。

---

## 8. 报告（`report.md` 与 `todo.md`）

**目标**：把"做了什么、没做什么、为什么"写成可复核的证据表，**不修饰**。
**组内依赖**：8.1 → 8.5。**组外前置**：任务 7。
**组级验收**：`report.md` 含四项依赖证据 + 16 项验收表 + 缺口清单 + 回滚手册；`todo.md` 第 59 行回填；`cmp` 镜像一致。

### 8.1 `report.md` 主体（8 节）
- [ ] 建 `docs/specs/sc_parser/report.md`：结论 / 依赖四项 / 验收 16 项 / 测试分布 / 跨规格计数 / 缺口 / 回滚 / 状态
  - **目标**：每个数字都能由命令原文复核（`spec.md` §5.7.5-5）。
  - **文件**：`docs/specs/sc_parser/report.md`（不建镜像，沿用前序惯例）。
  - **验收 `[本机]`**：报告中每个数字旁附命令；`grep -c 'SC3-A' report.md` ≥ 16；四行依赖证据（`scraper=X.Y.Z`、`transitive=K`、`external=2+K`、`license=SPDX`）齐全；`grep -nE '已验证|已通过' report.md` 只出现在本机实测项旁（未验证项不得出现该词）。
  - **验收 `[手工]`**：测试分布表与 6.1 逐模块表一致；并列表四行（T-06/T-07/T-08/T-09）齐。
  - **条款**：`SC3-E-02`、`SC3-A1…A16`；`design.md` 结论节、`spec.md` §5.7.5。
  - **回滚**：删 `report.md`。

### 8.2 U-01 缺口专节（`mapping_ok=2/5`）
- [ ] 单列一节：5 个逻辑字段 → `Source` 的逐字段状态表 + 影响 + 后续路径
  - **目标**：把"不可达"写成事实，而不是"基本满足"。
  - **文件**：`docs/specs/sc_parser/report.md`。
  - **验收 `[手工]`**：表含 5 行（`title` ✓ / `byline→author` ✓ / `published_at` ✗ / `language` ✗ / `text` ✗）；结论行 **`mapping_ok=2/5`**；影响写明"`SC3-A16` 字面 `true` 不可达；需 T-07 扩 `Source` 或修订映射表，两者均不在本轮"。
  - **验收 `[本机]`**：`grep -c 'mapping_ok=2/5' report.md` ≥ 1；`grep -c 'mapping_ok=true' report.md` → **0**（除引用规格原文时必须带"不可达"限定）。
  - **条款**：`SC3-E-67`、`SC3-A16`、U-01、TQ-5；`design.md` §2.3.3、§2.13.3 G-9。
  - **边界**：**不得**改 `sc-core`；**不得**为了 5/5 在 `sc-parser` 里造 `Source` 结构（违反 `SC3-E-64`）。
  - **回滚**：无（文档）。

### 8.3 U-03 性能专节（双阈值 + 三档）
- [ ] 单列一节：`p95/p99/batch10/peak` 四行 + `target=50` + `budget` + `verdict`
  - **目标**：让"50 ms 目标 / 200 ms 门限"的口径无法被含糊改写。
  - **文件**：`docs/specs/sc_parser/report.md`。
  - **验收 `[手工]`**：四行均含 `实测`、`target`、`budget`、`verdict` 四列；`verdict ∈ {达标, 达门限未达目标, 未通过}`；参考机（8 核 / 16 GB）、构建 profile（release）、是否含 fixture 文件 IO 三项写明。
  - **验收 `[本机]`**：`grep -cE 'p95_ms=.*target=50.*budget=200.*verdict='` ≥ 1；`grep -nE '接近预算|基本满足|大致达标' report.md` → **0**。
  - **条款**：`SC3-E-01/02`、`SC3-A13`、Q-13、U-03；`design.md` §2.11.3。
  - **边界**：若 `50 < p95 ≤ 200`，只能写"达门限未达目标"，并**不得**把 `budget` 改成 50。
  - **回滚**：无。

### 8.4 未验证 / 缺口 / 回滚专节
- [ ] 列"未验证项、覆盖缺口、回滚序列、状态"四块
  - **目标**：TQ-1…TQ-15 与 G-1…G-12 全部有落点，避免"看起来完成了"。
  - **文件**：`docs/specs/sc_parser/report.md`。
  - **验收 `[手工]`**：未验证项至少含——`scraper` 版本/K/license/MSRV（若 TQ-1 未解）、CI 第 7 步 `cargo-deny` 结论（TQ-10）、`mapping_ok=true`（TQ-5）、真实站点覆盖为零（G-7）；缺口至少含——`fixtures` 合成而非真实、无 NFC、只支持 UTF-8、`InvalidOption` 第 9 变体、`reference_year` 未登记 `spec.md` §6.5、**`wordlist` 命名偏差**（`SC3-E-42` 字面列 `wordlist`，实测无该变体、并入 `structural`；TQ-12 = A 已在 `design.md` §2.1.4.5 说明 9 变体口径，`spec.md` 本体未改，见 4A/DV-2 与 5.5）、**TQ-2 = B 后缀落点**（5 个字节夹具用 `.bin/.txt`，7 个结构夹具用 `.html`，见 5.3）、**TQ-13 可选字段实现待补**（`PartialStats.confidence` 已裁决 A，本轮未改代码）。**不再登记"`gbk_page.html` 后缀偏差"与"fixture 落盘在 crate 内"两项**——二者分别随 TQ-2 = B、O-1 = B 消失；O-1 = B 只保留"6 个 HTML 尚待迁移到 `fixtures/web/`"的交付动作。**对 113 例口径影响 = 0**。
  - **验收 `[手工]`**：回滚序列**按逆序**且每步可独立回滚：① 删 CI 第 15 步 → ② 删 perf/mutation 用例 → ③ 先删 `fixtures/` 再删 L6 → ④ 先删依赖再删白名单 → ⑤ 删 `dom.rs` 及其依赖模块；写明"④ 顺序颠倒会 `stale=1` 红"。
  - **条款**：`spec.md` §5.7.5-3/-6、§5.7.6；`design.md` §2.11.2、§2.13。
  - **边界**：状态只能写"进行中/未开始"之一，**不得**写"完成"（除非 `SC3-A2…A15` 全部本机或 CI 实证通过）。
  - **回滚**：无。

### 8.5 `todo.md` T-09 行回填与镜像核对
- [ ] 回填 `docs/todo.md` 第 59 行的状态与进度；核对两侧镜像
  - **目标**：让任务台账与报告一致，且 `tasks.md` 镜像逐字节一致。
  - **文件**：`docs/todo.md`（仅第 59 行）、`docs/specs/sc_parser/tasks.md`、`.codeartsdoer/specs/sc_parser/tasks.md`。
  - **验收 `[本机]`**：`grep -n 'T-09' docs/todo.md` 的行号仍为 **59**，状态与 8.4 一致；`cmp docs/specs/sc_parser/tasks.md .codeartsdoer/specs/sc_parser/tasks.md` → 无输出；`SHA(docs/todo.md)` 由 `6646d4aa…` 变为新值并登记（证明只改这一行，`git diff --stat` 为 `1 file changed`）。
  - **验收 `[手工]`**：`docs/specs/sc_parser/spec.md` 的 sha256 仍为 `55171745…`（规格本体未改）；`docs/specs/sc_parser/design.md` 因 **v1.1 实现回写**由 `24f41984…` 变为 `6b93835e…814`（只新增注记、`git diff` 为 0 删除），**这是用户授权的文档修订，不是上游偷改**；若两侧哈希与此不符，判本任务失败。
  - **条款**：`spec.md` §5.7.5-3；`design.md` §2.10.4、U-11。
  - **边界**：**只改** T-09 一行；不得改 T-06/T-07/T-08/T-10 的行；`report.md` **不建**镜像（与前序一致）。
  - **回滚**：`git checkout -- docs/todo.md`（`SHA` 回 `6646d4aa…`）。

---

## 附录 A 覆盖矩阵与验收汇总

### A.1 `SC3-E-01…71` → 任务映射（71 行，逐条唯一落点）

| 条款 | 类型 | 主任务 | 关键验收（命令/断言） | 偏差登记 |
| --- | --- | --- | --- | --- |
| SC3-E-01 | 普遍型 | 6.4 / 7.4 | `--release perf_` 四值 + `budget` | U-03 双阈值 |
| SC3-E-02 | 异常型 | 6.4 / 8.3 | 三档 verdict，无"接近预算" | U-03 |
| SC3-E-03 | 状态型 | 4.5 / 6.3 | 100 次 `sha256` 单一 | — |
| SC3-E-04 | 普遍型 | 4.2 / 4.3 / 6.5 | L2/L3 护栏 + `panic_count=0` | D-06/D-07 |
| SC3-E-05 | 普遍型 | 4.10 / 7.1 | `detail_len ≤ 33` | — |
| SC3-E-06 | 普遍型 | 3.4 / 7.1 | `store_raw` 恒 false；`fswrite=0` | — |
| SC3-E-07 | 普遍型 | 3.1 / 4.13 / 7.1 | `deny(missing_docs)` + clippy 0 | — |
| SC3-E-08 | 可选型 | 3.2 / 3.3 | `CONTRACT_VERSION=1` | D-12 |
| SC3-E-09 | 普遍型 | 4.3 / 7.1 | `net=0` | — |
| SC3-E-10 | 异常型 | 3.4 / 6.5 / 7.1 | `panic_risk=0` | — |
| SC3-E-11 | 普遍型 | 3.3 / 6.2 | 四字段类型 + 默认值等价 | — |
| SC3-E-12 | 普遍型 | 4.7 / 7.1 | 不拼 URL；`domain=0` | — |
| SC3-E-13 | 异常型 | 4.1 / 6.2 | 0 字节/空白/BOM-only | — |
| SC3-E-14 | 异常型 | 4.1 / 6.2 | JSON/Markdown → `not_html` | — |
| SC3-E-15 | 异常型 | 4.1 / 6.2 | GBK/非法序列 | — |
| SC3-E-16 | 事件型 | 4.1 / 6.2 | BOM/CRLF `sha256` 相同 | — |
| SC3-E-17 | 异常型 | 4.1 / 6.2 | 8 MiB / +1 / 9 MiB | — |
| SC3-E-18 | 可选型 | 4.1 / 6.2 | `encoding_declaration_mismatch` | — |
| SC3-E-19 | 事件型 | 6.3 / 7.3 | `source_variance=0` | U-09 |
| SC3-E-20 | 可选型 | 3.3 / 6.1 | 8 类越界 → `invalid_option` | TQ-8 |
| SC3-E-21 | 事件型 | 4.8 / 5.5 | `title_match=10/10` + 双分隔符 | — |
| SC3-E-22 | 异常型 | 4.8 / 6.2 | 无标题 → `title_missing` | — |
| SC3-E-23 | 事件型 | 4.8 / 5.5 | `byline_match=10/10` + 前缀剥离 | D-10 |
| SC3-E-24 | 可选型 | 4.8 / 5.5 | `byline=None` + `author_missing` | — |
| SC3-E-25 | 事件型 | 4.8 / 5.5 | `+08:00` 不被改写 | — |
| SC3-E-26 | 异常型 | 4.8 / 6.2 | 三种非法时间 → `None` | U-04 |
| SC3-E-27 | 可选型 | 4.8 / 5.5 | `und` / 小写透传 | U-05 |
| SC3-E-28 | 状态型 | 4.8 / 7.3 | `metadata_variance=0` | — |
| SC3-E-29 | 普遍型 | 4.11 / 5.5 | 四键恒存在 | — |
| SC3-E-30 | 普遍型 | 4.4 / 5.5 | 五特征 + 评分权重 Σ=10000 | U-08 |
| SC3-E-31 | 状态型 | 4.4 / 4.6 | `article` 优先但仍剥离 | — |
| SC3-E-32 | 普遍型 | 4.6 / 5.5 | 10 类无条件剥离 | — |
| SC3-E-33 | 普遍型 | 4.6 / 3.2 | 整词四类断言 | — |
| SC3-E-34 | 普遍型 | 3.2 / 7.1 | `domain_hits=0` | — |
| SC3-E-35 | 异常型 | 4.6 | 链接密度 + 唯一候选例外 | — |
| SC3-E-36 | 事件型 | 4.5 / 4.6 | `reason=comment ≥1` | — |
| SC3-E-37 | 普遍型 | 4.6 | 广告 0 残留 + `figcaption` 保留 | — |
| SC3-E-38 | 异常型 | 4.6 / 6.2 | 登录墙 → `no_content` | — |
| SC3-E-39 | 普遍型 | 4.6 / 5.5 | 五类区域各 ≥1 条 0 残留 | — |
| SC3-E-40 | 事件型 | 4.5 / 4.6 | `reason=repeated ≥1` | — |
| SC3-E-41 | 可选型 | 4.6 / 4.8 | 简介补 `byline` 后剥离 | — |
| SC3-E-42 | 普遍型 | 4.11 / 5.5 | ≥2 类 `reason`、字段完整率 100% | D-09 |
| SC3-E-43 | 异常型 | 4.6 / 6.2 | 空正文 → `no_content` | — |
| SC3-E-44 | 普遍型 | 3.3 / 4.7 | 块类型 ⊆ 7 类 | D-13 |
| SC3-E-45 | 事件型 | 4.7 / 6.2 | `<br>` 1 块含 `\n` | — |
| SC3-E-46 | 普遍型 | 4.7 / 4.10 | 空白折叠 + 空块删除 | — |
| SC3-E-47 | 普遍型 | 4.7 / 6.2 | `pre` 逐字符保留 | — |
| SC3-E-48 | 可选型 | 4.7 / 6.2 | 脚注 2 引用 + 2 定义、`1,2` | — |
| SC3-E-49 | 事件型 | 4.1 / 6.2 | 命名/数字实体解码 | U-10 |
| SC3-E-50 | 异常型 | 4.1 / 6.2 | 字面保留 + `unknown_entity_count=2` | U-10 |
| SC3-E-51 | 可选型 | 4.7 / 6.2 | 3×3 → 3 个 `TableRow` | D-11 |
| SC3-E-52 | 可选型 | 4.7 / 6.2 | `alt_kept=1 alt_dropped=1` | — |
| SC3-E-53 | 异常型 | 4.12 / 6.2 | `output_chars` → `too_large` | — |
| SC3-E-54 | 异常型 | 4.1 / 6.2 | `fffd_ratio` > 1% → `invalid_encoding` | — |
| SC3-E-55 | 普遍型 | 4.6 / 5.5 | `script_leak=0` | — |
| SC3-E-56 | 普遍型 | 4.9 / 6.3 | `confidence ∈ [0,100]` 恒等 | — |
| SC3-E-57 | 异常型 | 4.9 / 6.2 | 阈值下保留 `stats` | — |
| SC3-E-58 | 普遍型 | 3.3 / 6.1 | 8 解析码 + `InvalidOption` 单列 | D-19/TQ-7 |
| SC3-E-59 | 异常型 | 4.12 / 6.2 | `partial_on_fail=0` | — |
| SC3-E-60 | 状态型 | 4.12 / 6.2 | 8 组冲突按顺序 | — |
| SC3-E-61 | 普遍型 | 4.11 / 5.5 | 十项可复算（10/10 ×3） | — |
| SC3-E-62 | 可选型 | 3.2 / 4.9 | Σw=10000 ± 0 | — |
| SC3-E-63 | 普遍型 | 3.3 / 6.1 | 单值枚举互斥 | — |
| SC3-E-64 | 普遍型 | 3.1 / 7.1 | `coreid=0` | — |
| SC3-E-65 | 普遍型 | 7.1 | `llm=0` | — |
| SC3-E-66 | 普遍型 | 4.12 / 7.1 | `clock=0`、`env=0`、`redb=0` | — |
| SC3-E-67 | 普遍型 | 4.8 / 8.2 | `mapping_ok=2/5`（如实） | U-01/TQ-5 |
| SC3-E-68 | 可选型 | 1.5 / 7.2 | 裁决 A 后**失效** | Q-1=A |
| SC3-E-69 | 可选型 | 2.4 / 2.5 | 版本/K/license 实测登记 | TQ-1 |
| SC3-E-70 | 普遍型 | 3.2 / 7.1 | 规则单一模块 + `domain_hits=0` | — |
| SC3-E-71 | 异常型 | 2.3 / 2.4 | `unlisted=0 stale=0` | — |

**计数核对**：本表 **71 行**，与 `spec.md` 附录 A 的 71 条一一对应；每条只落一个主任务（部分条款含"实现 + 验收"两处，仍归同一主任务）。**有偏差的条款 9 条**：`SC3-E-01`（U-03）、`-04`（D-06/D-07）、`-19`（U-09）、`-23`（D-10）、`-26`（U-04）、`-42`（D-09）、`-51`（D-11）、`-58`（D-19）、`-67`（U-01）；其余 **62 条**无偏差。

### A.2 `SC3-A1…A16` 验收汇总

| # | 命令（本机等价形态） | 期望 | 本机/CI | 落点 |
| --- | --- | --- | --- | --- |
| SC3-A1 | `grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` | `71`；类型 29/17/9/4/12 | `[本机]`（已满足） | 规格本体 |
| SC3-A2 | `cargo test -p sc-parser` | exit 0；`110 passed; 0 failed; 5 ignored` | `[本机]`（canary 后） | 4/5/6 |
| SC3-A3 | `cargo test -p sc-parser -- --list` | `113` 登记（8 码/7 块/5 特征各 ≥1；词表四类断言齐） | `[本机]` | 6.1 |
| SC3-A4 | `cargo tree -p sc-parser --edges normal --prefix none` | `sc-core` + `scraper` + K；无网络库 | `[本机]` | 7.2 |
| SC3-A5 | `cargo metadata` + `Cargo.lock` + `DEPS` | `external=2+K whitelisted=2+K unlisted=0 stale=0` | `[本机]`/`[仅 CI]` deny | 7.2 |
| SC3-A6 | 九项 `grep`（7.1 命令块） | 九行 `0` | `[本机]` | 7.1 |
| SC3-A7 | `cargo fmt --all -- --check && cargo clippy -p sc-parser --all-targets -- -D warnings` | 均 exit 0 | `[本机]` | 3.1/7.1 |
| SC3-A8 | `cargo test -p sc-parser rt01` | `recall ≥190/200`、`residue ≤0.05`、`excluded ≤10`、`script_leak=0` | `[本机]` | 5.5/5.7 |
| SC3-A9 | `cargo test -p sc-parser determinism` | `source_variance=0`、`metadata_variance=0` | `[本机]` | 6.3/7.3 |
| SC3-A10 | `cargo test -p sc-parser rt01`（`test_metadata_10`） | `title 10/10`、`byline 10/10`、`published_at ≥8/10`、`language 10/10` | `[本机]` | 5.5 |
| SC3-A11 | `cargo test -p sc-parser boundary` | 12/12；`partial_on_fail=0` | `[本机]` | 6.2 |
| SC3-A12 | `cargo test -p sc-parser determinism` | 100 次 `sha256` 单一；`confidence` 恒等 | `[本机]` | 5.6/6.3 |
| SC3-A13 | `cargo test -p sc-parser --release perf_ -- --ignored --nocapture` | `p95 ≤200`（target 50）、`p99 ≤400`、`batch10 ≤1500`、`peak ≤16 MiB` | `[本机·耗时]`/`[仅 CI]` | 6.4/7.4 |
| SC3-A14 | `cargo test -p sc-parser --release mutation_ -- --ignored --nocapture` | `panic=0 abort=0 oom=false too_deep>0` | `[本机·耗时]`/`[仅 CI]` | 6.5/7.4 |
| SC3-A15 | `DEPS && HYGIENE` | 9/9 + 8/8；`allowed=21`；`I-1=64`；入口 11 行；业务关键字 0 | `[本机]` | 7.5 |
| SC3-A16 | 11 个 sha256 + `cmp` + 条款计数 + 映射 + `.rs` 计数 | 11 个不变；镜像一致；`ears=71`；`mapping_ok=2/5`；`rs=64` | `[本机]`/`[手工]` | 7.6 |

**本轮（写 `tasks.md`）可判**：`SC3-A1` 已满足（71）；`SC3-A16` 的隔离项部分可判（上游未改、镜像一致），`mapping_ok` 不可达。其余 14 项**未开始**，**不得**写成"已验证"。

### A.3 92 → 113 的落点

| 口径 | 数值 | 说明 |
| --- | --- | --- |
| T-08 `sc-store` | **92**（4 ignored） | 前序已完成基线，`sc_store/report.md` §5 逐文件列出 |
| T-09 `sc-parser` 设计登记 | **113**（4 ignored） | 6.1 逐模块相加：86 内联 + 12 boundary + 3 determinism + 8 rt01 + 4 perf |
| T-09 `harness canary` | **+1**（普通用例） | 3.8 落，4.12 改为 `test_canary_parse_minimal_html`；不计入 113 |
| T-09 `mutation corpus` | **+1**（`#[ignore]`） | 6.5 落；不计入 113（`SC3-A14` 专用） |
| `--list` 实测总数 | **115**（`113 + 2`，5 ignored） | `grep -c ': test'` = 115；减去两名额 = 113 |
| 设计口径合计 | **205**（`92 + 113`） | 只用于"设计登记"横比 |
| `--list` 实际合计 | **207**（`92 + 115`） | 用于"可枚举"横比；两数**不得**混用 |

**落点约束**：内联 86 例随 4.x 模块就地编写（`api` 4 已在 3.3）；`rt01` 8 例在 5.5；`boundary` 12 / `determinism` 3 / `perf` 4 在 6.2–6.4。**不得**为凑 113 把 canary 或 mutation 计入，也**不得**删除登记用例。零 dev 依赖由 6.6 守住。

### A.4 不伪造清单（`report.md` 必须逐条回答）

| # | 不许写成 | 必须写成 |
| --- | --- | --- |
| 1 | `mapping_ok=true` | `mapping_ok=2/5`，缺 `published_at`/`language`/`text`（U-01） |
| 2 | "50 ms 达标"（当实测 80 ms） | `p95=80 target=50 budget=200 verdict=达门限未达目标` |
| 3 | "实测 10 个真实站点" | "10 个合成 fixture，结构等价，非真实抓取"（C-7/G-7） |
| 4 | `rs=65` | `rs=64`（并列出 design 预测 65 的原因，TQ-3） |
| 5 | "L6 支持 .bin/.txt" | "TQ-2 = B：L6 已含 `.html/.json/.md/.bin/.txt`；字节夹具用 `.bin/.txt`，结构夹具用 `.html`" |
| 6 | "cargo-deny 已绿" | "CI 第 7 步结论**未取得**"（TQ-10/G-5） |
| 7 | "113 例全部本机通过" | `110 passed / 5 ignored`；mutation 与 perf 标 `[本机·耗时]` 或 `[仅 CI]` |
| 8 | "无 NFC 已处理" | `nfc=not_applied`（U-06） |
| 9 | "8 个失败码" | "8 个解析码 + `InvalidOption`（参数码）单列"（D-19） |
| 10 | "依赖零风险" | 列出 K 未实测、许可证未实测（若 TQ-1 未解）与 RK-1…RK-4 |
| 11 | "行数全部达标" | `api=502` / `pipeline=483` / `dom=425` / `strip=420`；TQ-11 = A 已放宽上限为 520/500/440/440，且 **24 文件口径优先**；见 4A/DV-1 |
| 12 | "`StripReason` 8 变体" | "实为 **9 变体**（8 个阶段语义 + `LayoutTable`），阶段 2 复用 `structural`、无 `Wordlist`"；TQ-12 = A，见 4A/DV-2 |
| 13 | "`SC3-E-57` 已保留 confidence" | "TQ-13 = A：`PartialStats` 定为三计数 + 可选 `confidence: Option<u8>`，实现待补；现状仍为 3 字段"；见 4A/DV-3 |
| 14 | "`node_count` 含文本节点、`html` 深度 1" | "TQ-14 = A：口径为**元素节点数**、`html` 深度 **0**（v1.0 口径保留为历史）"；见 4A/DV-4 |
| 15 | "`sup` 已渲染 `[n]` / 作者简介已回填 byline" | "四项未接线，转 TD-1…TD-4"；见 4A/DV-6 |

> 上表 11–15 为 **v1.1 新增**，只约束 `report.md` 的写法；**对 113 例口径影响 = 0**，不改动既有 1–10 条。

---

## 附录 B 收官核对（任务执行完成后必须全部成立）

```bash
find crates -name '*.rs' | wc -l                                   # → 64
wc -l crates/sc-parser/src/lib.rs                                   # → 11
wc -l crates/sc-parser/src/{api,pipeline}.rs crates/sc-parser/src/internal/{dom,strip}.rs  # → 502/483/425/420（TQ-11=A：上限 520/500/440/440）
python3 -B scripts/verify_deps.py                                   # → passed=9, unlisted=0 stale=0
python3 -B scripts/check_repo_hygiene.py                            # → passed=8, I-1 rust_sources=64（**前提**：O-1=B 的迁移动作已完成；迁移前实测 passed=7 failed=1、violations=6）
find fixtures/web -type f | wc -l                                  # → 33（5.1–5.4 完成态：10 页 + 10 金标 + 12 边界 + REVIEW.md）
python3 -B scripts/check_ci_contract.py                             # → passed=7
python3 -B -m unittest discover -s scripts/tests -t scripts         # → Ran 41 tests OK
cargo test -p sc-parser                                             # → 110 passed; 0 failed; 5 ignored
cmp docs/specs/sc_parser/tasks.md .codeartsdoer/specs/sc_parser/tasks.md  # → 无输出
shasum -a 256 docs/specs/sc_parser/{spec,design}.md                 # → 55171745…（spec 未改）/ c036114c…dc2e（design v1.2 裁决回写）
```

**T-09 的完成判据**：`SC3-A2…A15` 全部在本机或 CI 取得**真实结论**，且 `SC3-A16` 的隔离项通过；`mapping_ok` 按 U-01 记 `2/5`，**不阻塞**"T-09 完成"的判定，但必须在报告显式登记。任一项"未验证/未取得"时，`todo.md` 只可回填实际进度，**不得**标 100%。