# 编码任务清单 · MV3 浏览器扩展（网页采集投递）（T-12）

> 版本 **v1.0** ｜ 日期 **2026-11-24** ｜ 状态：**待用户确认** ｜ 任务 **9 个主任务 / 69 个子任务**
> 上游需求：`docs/specs/sc_extension/spec.md` **v0.2**（`wc -l` **1071**；`EX-E` **44** / `EX-A` **12** / `EX-Q` **12 全 A** / `EX-G` **10**；§2.3 第 116–134 行为 `EX-Q` 裁决定稿；附录 B `B-1…B-9`）
> 上游方案：`docs/specs/sc_extension/design.md` **v0.1**（`wc -l` **883**；`EX-D-01…25` / `EX-U-01…09`（全 A）/ §2.4 门禁改造 F-1…F-6 / §2.5 RT-01 / §2.6 验证策略）
> 风格参考：`docs/specs/sc_ingest/tasks.md`（12 组、组级验收、通用探针、回滚）× `docs/specs/sc_parser_docs/tasks.md`
> 编号规则：主任务递增 1→9，子任务 `主.子`，**只有两层**；一个子任务只改一处关注点，可单独验收、可单独回滚。**不新增任何编号体系**：只引用 `EX-E-*` / `EX-A-*` / `EX-D-*` / `EX-U-*` / `EX-G-*` / `EX-Q-*`。
> **本轮产出边界**：只写本文件；**未写** 任何 `.js` / `manifest.json` / `package.json` / `report.md`；**未改** `spec.md` / `design.md` / `apps/**` / `crates/**` / `scripts/**` / `docs/todo.md`。
> 状态口径：只用 `- [ ]`（未开始）/ `- [x]`（完成）。本文件落盘时**全部为 `- [ ]`**；"完成"只在组 8 取证阶段按实测回填。**全文不声称任何用例或端到端已通过。**

---

## 0. 基线、执行口径与写入边界

### 0.1 起始事实（2026-11-24 本轮只读实测）

| # | 事实 | 值（实测/引用） | 等级 |
| --- | --- | --- | --- |
| H-1 | `apps/` 目录 | **不存在**（`ls apps` → No such file or directory）；无 `apps/extension/**`、无任何 `manifest.json` | 本轮实测 |
| H-2 | `docs/specs/sc_extension/` | 仅 `spec.md`（1071 行）+ `design.md`（883 行）；无 `tasks.md`/`report.md` | 本轮实测 |
| H-3 | `scripts/check_repo_hygiene.py` | **绿**：`passed=8 failed=0 exit=0`；`files=190 violations=0`；`hits=0`；`entries=9 checked=7`；`I-1 rust_sources=120`、`I-2 tool_sources=19`、`I-3 non_rust_sources=19 all_in=tool_layer`、`I-4 forbidden_hits=0` | 本轮实测 |
| H-4 | `scripts/verify_deps.py` | **绿**：`passed=9 failed=0`；`packages=107 external=98 whitelisted=97 unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9` | 本轮实测 |
| H-5 | `scripts/check_ci_contract.py` | **绿**：`passed=7 failed=0` | 本轮实测 |
| H-6 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | **绿**：`Ran 39 tests ... OK`；`test_repo_hygiene.py` **169 行 / 19 例** | 本轮实测 |
| H-7 | `scripts/check_repo_hygiene.py` 关键位置 | `SOURCE_SUFFIXES`（28 行，**不含 `.mjs`**）；`check_file_whitelist`（36 行起，L5 分支 **50–54**）；`check_forbidden_artifacts`（63 行起，循环体 **65–77**）；`invariant_lines`（175 行起，返回 **182–188**） | 本轮实测 |
| H-8 | `scripts/scverify/contracts.py` 关键位置 | L5 `LayerRule`（772–784，`owner_task="T-02/T-12/T-34/T-24"`）；L6（785–792）；元组闭合 `)`（**793**）；`FORBIDDEN_ARTIFACT_PATTERNS`（**808–818**）；`FROZEN_CONTRACT_SHA256`（737，**全仓无引用**） | 本轮实测 |
| H-9 | `scripts/scverify/scan.py` | `layer_of()` 对 L5 前缀**先于类型判定**返回 L5（约 60–70 行）；`iter_files()` 跳过 `SCAN_EXCLUDED_DIRS`（含 `docs`、`.codeartsdoer`、`target`） | 本轮实测 |
| H-10 | `fixtures/web/` | 10 个正式页（`news_portal` / `tech_blog` / `docs_site` / `wiki_entry` / `media_column` / `forum_qna` / `product_page` / `indie_blog` / `gov_notice` / `wechat_long`）+ `expected/*.json` 10 份 + `REVIEW.md` + `edge/`（12 个边缘文件）；每份金标 `expected_block_sha256` 均为 64 位十六进制（`news_portal` = `4ef54c8a…68fe2`） | 本轮实测 |
| H-11 | `crates/sc-ingest` 公开 API | `bootstrap(IngestConfig) -> Result<Bootstrap, BootstrapError>`；`Bootstrap{ credential, server }`；`Credential::token()`；`IngestServer{ pub port }`、`stats() -> IngestStats{ received, .. }`、`take_payload() -> Option<Payload>`；`IngestConfig{ port, max_body_bytes: 5_242_880, request_timeout_ms: 10_000, origin_allowlist, allow_missing_origin: true, .. }`；**无 `examples/`、无 `src/bin/`** | 本轮实测 |
| H-12 | `crates/sc-parser` 块指纹 | 公开 `pipeline::parse(&ParseRequest) -> ParseOutcome`；`ParseDocument.blocks` 公开；**块序列指纹 `blocks_sha256` 仅存在于 `crates/sc-parser/tests/support/fixture.rs:58`（测试私有，以 `0x1d` 分隔）**，无公开 API | 本轮实测 |
| H-13 | 根 `Cargo.toml` | `members` 逐条列举 9 个 `crates/*`（**不含 `apps/`**）；`cargo metadata --no-deps` → 9 个成员 | 本轮实测 |
| H-14 | `docs/todo.md` | 第 **62** 行 = T-12，状态「未开始」，进度 `[□□□□□□□□□□] 0%`；T-11 在第 61 行「进行中 95%」 | 本轮实测 |
| H-15 | 镜像惯例 | `.codeartsdoer/specs/<feature>/` 存在 5 套（`sc_core_domain`/`sc_parser`/`sc_parser_docs`/`sc_store`/`workspace_skeleton`），每套 `spec.md`+`design.md`+`tasks.md` 与 `docs/specs/<feature>/` **逐字节一致**（`cmp` 实测）；`sc_ingest` **无镜像**（T-11 遗留缺口） | 本轮实测 |
| H-16 | `justfile` | `verify-all` = `unittest` + `verify_deps` + `check_repo_hygiene` + `check_placeholders` + `check_ci_contract`（5 步串联） | 本轮实测 |

**由 H-3 得出的 I-3 硬口径**：T-12 落盘后为 `I-3 nonrust_tool_sources=19`、`I-3b platform_binding_sources=4`、`I-3c other_nonrust_sources=0`，合计 **23**（19 + 4）。design F-4 的「16 → 20」是 T-11 前基线，**以 H-3 实测 19 为基准**（见偏差 D-3）。

**由 H-6 得出的单测硬口径**：新增 4 例后 `test_repo_hygiene.py` = **23 例**，全仓 = **43 tests**（39 + 4）。

**由 H-9/H-7 得出的顺序硬约束**：`layer_of()` 对 `apps/extension/` 前缀**无条件**归 L5，而 `check_file_whitelist` 的 L5 分支**无条件违规**。因此「门禁例外（组 1）」与「目录落盘（组 2）」必须是**同一个提交**；只落盘不改脚本 → `violations≥1` 必红。

### 0.2 执行口径标记

| 标记 | 含义 | 典型命令 |
| --- | --- | --- |
| `[本机]` | 当前环境可直接取得真实退出码 | `python3 -m json.tool`、`node --check`、`grep`、`wc`、`python3 -B scripts/*` |
| `[本机·需Node]` | 需 Node ≥ 18（内置 `node:test`） | `node --test apps/extension/test/*.test.mjs` |
| `[手工]` | 需人工操作并留痕 | Chrome 装载、10 页逐页冒烟、录包、`chrome://extensions` 截图 |
| `[仓外]` | 必须在仓库外执行（`EX-U-03`=A） | `/tmp/sc-smoke` 的 `cargo build`/`cargo run` |
| `[未验证]` | 本清单产出阶段无法取证 | `EX-A-08` 的 sha256 10/10、LNA 策略、真实 `Origin` |

五者不得互相顶替；`[未验证]` 不得写成"已验证/已通过"（`EX-A-08` 的判据见 §8.3-5）。

### 0.3 写入边界（产出阶段 vs 执行阶段）

| 对象 | 本清单**产出阶段** | 本清单**执行阶段** |
| --- | --- | --- |
| `docs/specs/sc_extension/tasks.md` | **只写此文件** | 只在组 8 回填 `- [x]` 与实测数字 |
| `docs/specs/sc_extension/{spec,design}.md` | **不改** | **任何任务都不得改**（冲突只在 0.4 登记） |
| `apps/extension/**` | **不创建** | 组 2–6 创建 7 个文件 + 组 3 的 `test/*.test.mjs` |
| `scripts/scverify/contracts.py` | **不改** | **仅组 1**（4 个常量） |
| `scripts/check_repo_hygiene.py` | **不改** | **仅组 1**（F-2/F-3/F-4 三处） |
| `scripts/tests/test_repo_hygiene.py` | **不改** | **仅组 1**（4 个新用例） |
| `docs/specs/sc_extension/report.md` | **不创建** | **仅组 9**（证据表） |
| `docs/todo.md` | **不改** | **仅组 9**（第 62 行 T-12 单行） |
| `.codeartsdoer/specs/sc_extension/` | **不创建** | **仅组 9**（3 文件镜像 + `cmp`） |
| `crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`.github/**`、`fixtures/**` | **不改** | **不改**（替身放仓外 `/tmp`） |

### 0.4 与 design 的偏差登记（D-1…D-6，**不回写 design**）

| 编号 | 现象（证据） | 本清单执行口径 | 若否决的影响 |
| --- | --- | --- | --- |
| **D-1** | design §2.4.1 F-1 正文列 **4 个**常量，而 §1.1.3 F-3 表标题写「3 个常量」 | 按 **4 个**落地：`EXTENSION_PATH_PREFIX`、`EXTENSION_OWNER_TASK`、`EXTENSION_ALLOWED_SUFFIXES`、`EXTENSION_ALLOWED_BASENAMES` | 若只要 3 个（缺 `EXTENSION_OWNER_TASK`），F-2 的三重判定退化为二重，`apps/extension/` 前缀放行与 owner_task 解耦，风险上升 |
| **D-2** | design 引用行号 `50-52`/`65-82`/`171-186`/测试文件 168 行；实测 `50-54`/`65-77`/`175-188`/169 行 19 例 | **以函数名 + 代码结构为锚**，行号仅作定位提示；改动前先 `grep -n` 复核（组 1.1） | 若严格按 design 行号插入，可能切到相邻语句；1.1 的只读复核即为此而设 |
| **D-3** | design F-4 预计 `N=16 / M=4 / 合计 20` | 按 H-3 实测 `N=19`，落盘后 `19 + 4 = 23`；F-4 的**判定逻辑**照 design 拆三段 | 若要求数字与 design 一致，需先用旧基线重算 `non_rust_sources`，属伪造证据，不采纳 |
| **D-4** | 用户口径「组 3 用仓外临时 crate 替身跑 Node 断言（`EX-U-03`=A）」；而 design 中 `EX-U-03` 指**宿主冒烟替身**（`take_payload` → `sc-parser`），与 Node 断言无关 | Node 断言在仓内 `apps/extension/test/*.test.mjs` 执行（零依赖、无浏览器）；`EX-U-03`=A 的 `/tmp/sc-smoke` 仅在**组 7**消费，不参与组 3 | 若坚持「Node 断言也在仓外跑」，可把 `test/*.test.mjs` 临时复制到 `/tmp` 执行，但会失去「同提交可复跑」的证据链 |
| **D-5** | `--headless=new` 无法授予 `activeTab`（无 chrome UI 可点击） | 组 7.5 只作「装载 + SW 存活」降级验证，**不计入 RT-01**；`EX-A-08` 只由 7.4 手工冒烟判定 | 若把 headless 计入 `EX-A-08`，等于用「无手势注入」绕过 `EX-E-05`，违反 `EX-Q-03`=A |
| **D-6** | `blocks_sha256` 无公开 API（H-12），只在测试私有 `fixture.rs:58` | 组 7.1 的替身按**同一规则**（`Block` 字段扁平化 + 块间 `0x1d` 分隔 + sha256）自行实现；报告须标注「口径来源为测试私有实现」 | 若要求替身必须复用同一函数，需在 `crates/sc-parser` 增加 `pub fn blocks_sha256`（改 `crates/**`，越界，需另立任务） |

> 以上 6 条**只登记、不回写** `spec.md` / `design.md`。D-3 与 D-6 直接影响组 7/8 的证据数字与替身实现，若被否决，7.1 / 8.11 需改口径。

### 0.5 任务总览

| 组 | 主任务 | 子任务数 | 覆盖文件（新建/改） | 一句话目标 |
| --- | --- | --- | --- | --- |
| 1 门禁例外改造 | 1 | 7 | 改 `scripts/scverify/contracts.py`、`scripts/check_repo_hygiene.py`、`scripts/tests/test_repo_hygiene.py` | F-1…F-5 落地，门禁 `passed=8`、`CONTRACT_SHA256` 不变 |
| 2 目录骨架与清单 | 2 | 6 | 建 `apps/extension/{manifest.json,lib/,test/}` | MV3 + 3 权限 + 回环主机 + 固定 ID，目录可直接装载 |
| 3 提取纯函数 | 3 | 9 | `apps/extension/lib/extract.js` + `test/*.test.mjs` | 清洗/URL/载荷/端口/提示五组纯函数，离线 ≥20 例 |
| 4 注入入口 | 4 | 4 | `apps/extension/content.js`（≤12 行） | 读 DOM 副本 → 调 `lib` → 返回 `CaptureResult` |
| 5 弹窗与手势 | 5 | 6 | `apps/extension/popup.html` + `popup.js` | 手势、通道写入、6 态渲染，无内联脚本 |
| 6 投递与状态机 | 6 | 8 | `apps/extension/sw.js`（≤62 行） | 读后即删、注入、`POST /ingest`、12 s、封闭映射、零重试 |
| 7 端到端 RT-01 | 7 | 9 | `apps/extension/README.md`（新建）+ 仓外替身 | 装载/冒烟步骤内嵌；10 页 `sha256` 10/10、`script_leak=0`、证据 6 列 |
| 8 验收取证 | 8 | 12 | 无（只出证据表） | `EX-A-01…A-12` 逐条命令 + 判据 + 计数 |
| 9 回填与镜像 | 9 | 8 | 新建 `report.md`；改 `docs/todo.md` 第 62 行；建镜像 | 证据落盘、进度回填、镜像 `cmp` 一致、总回滚 |
| **合计** | **9** | **69** | **7 个交付文件 + 1–3 个测试文件 + 3 个脚本改动** | — |

**关键依赖链**

```text
1.1 ─► 1.2 ─► 1.3 ─► 1.4 ─► 1.5 ─► 1.6 ─► 1.7
                                             ║ (同提交)
2.1 ─► 2.2 ─► 2.3 ─► 2.4 ─► 2.5 ─► 2.6       ▼
3.1 ─► 3.2 … 3.8 ─► 3.9 ─► 4.1 ─► 4.2 … 4.4
                                             │
5.1 ─► 5.2 ─► 5.3 … 5.6                      │
                                             ▼
6.1 ─► 6.2 ─► 6.3 ─► 6.4 ─► 6.5 ─► 6.6 ─► 6.7 ─► 6.8
                                             │
                                             ▼
7.1 ─► 7.2 ─► 7.3 ─► 7.4 ─► 7.5 ─► 7.6 ─► 7.7 ─► 7.8 ─► 7.9
                                             │
                                             ▼
8.1 … 8.12 ─► 9.1 ─► 9.2 ─► 9.3 ─► 9.4 ─► 9.5 … 9.8
```

**顺序硬约束**

| # | 必须在此顺序 | 若颠倒的后果 |
| --- | --- | --- |
| ① 门禁例外（1） | 与 2.1 **同提交** | 2.1 先落盘 → `check_file_whitelist` `violations≥1`、`forbidden_hits≥1`，门禁必红（H-9） |
| ② 常量（1.2） | 在 1.3/1.4 之前 | 两处判定引用未定义常量 → `AttributeError`，脚本整体崩 |
| ③ `lib/extract.js`（3） | 在 `content.js`（4）、`sw.js`（6）之前 | 注入与 SW 都 `importScripts`/顺序注入同一文件，缺它则两处调用点为空 |
| ④ `manifest.json`（2） | 在 5/6 之前 | `action.default_popup` 与 `background.service_worker` 无落点，装载即报错 |
| ⑤ 单测（3.8） | 在 7 之前 | `EX-A-03` 无离线证据，`EX-E-43` 无法判定 |
| ⑥ 手工冒烟（7.4） | 在 8.8 之前 | `EX-A-08` 无 sha256 表，只能记「未成立」 |
| ⑦ 取证（8） | 在 9 之前 | 报告数字无出处；`todo.md` 回填无依据 |

### 0.6 通用探针（仓库根执行，后文直接引用）

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `MANIFEST` | `python3 -m json.tool apps/extension/manifest.json > /dev/null` | exit 0 |
| `SYNTAX` | `node --check apps/extension/sw.js && node --check apps/extension/lib/extract.js && node --check apps/extension/content.js && node --check apps/extension/popup.js` | exit 0 |
| `UNITJS` | `node --test apps/extension/test/*.test.mjs` | 用例 ≥ 20、fail 0、exit 0 |
| `UNITPY` | `python3 -B -m unittest discover -s scripts/tests -t scripts` | 组 1 后 **43 tests OK** |
| `HYGIENE` | `python3 -B scripts/check_repo_hygiene.py` | 组 1 前：`passed=8 failed=0`；组 1 后：同；组 6 后：`I-3=19 / I-3b=4 / I-3c=0` |
| `DEPS` | `python3 -B scripts/verify_deps.py` | `passed=9`；`unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76…` |
| `CIC` | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0` |
| `PH` | `python3 -B scripts/check_placeholders.py` | exit 0（justfile 未改） |
| `ALL` | `just verify-all` | 5 步全绿 |
| `MEMBERS` | `cargo metadata --no-deps --offline --format-version 1 \| python3 -c 'import json,sys;print(len(json.load(sys.stdin)["packages"]))'` | `9` |
| `LINES` | `wc -l apps/extension/manifest.json apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.html apps/extension/popup.js apps/extension/README.md` | ≤ 34 / 62 / 78 / 12 / 28 / 30 / 22 |
| `JSLINES` | `cat apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.js \| wc -l` | **≤ 200**（预算 182） |

---

## 1. 门禁例外改造（`EX-E-44`、`EX-A-11`、附录 B-2/B-3/B-4、F-1…F-5）

**目标**：让 `apps/extension/**` 的 7 个交付文件在**不改动 `FORBIDDEN_ARTIFACT_PATTERNS` 元组本身**、不整体放行 L5 的前提下通过门禁；`HYGIENE` 保持 `passed=8`，`DEPS` 的 `CONTRACT_SHA256` 逐字节不变。
**组内依赖**：1.1 → 1.2 → 1.3 → 1.4 → 1.5 → 1.6 → 1.7。
**组外前置**：无（组 1 可在 `apps/` 不存在时先行落地且门禁仍绿）。
**组级验收**：`HYGIENE` → `passed=8 failed=0 violations=0 hits=0`、`I-3b platform_binding_sources=0`（目录未建）；`DEPS` → `CONTRACT_SHA256` 与 H-4 **逐字符相同**；`UNITPY` → `Ran 43 tests OK`；`CIC` → 7/7。
**组级回滚**：`git restore --source=<前一提交> -- scripts/scverify/contracts.py scripts/check_repo_hygiene.py scripts/tests/test_repo_hygiene.py`；回滚后 `HYGIENE` 仍绿、`UNITPY` 回到 39 tests（design §2.4.2 第 1–3 级）。

### 1.1 改动前基线快照（只读）
- [ ] 记录 4 项基线数字，作为 1.2–1.6 的增量对照
  - **目标**：让「新增 4 常量 / 4 用例 / I-3b=0」可逐项核对，避免补错成 3 或 5 条。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;print("has_prefix=",hasattr(c,"EXTENSION_PATH_PREFIX"))'
    grep -n "EXTENSION_PATH_PREFIX\|EXTENSION_OWNER_TASK\|EXTENSION_ALLOWED" scripts/scverify/contracts.py scripts/check_repo_hygiene.py scripts/tests/test_repo_hygiene.py
    grep -n "def check_file_whitelist\|def check_forbidden_artifacts\|def invariant_lines" scripts/check_repo_hygiene.py
    grep -c "    def test_" scripts/tests/test_repo_hygiene.py
    python3 -B scripts/check_repo_hygiene.py | tail -6
    python3 -B scripts/verify_deps.py | tail -2
    ```
    → `has_prefix= False`；三类常量名在三个文件中**命中 0**；三个函数在 36 / 63 / 175 行附近各 1 处；用例数 `19`；`SUMMARY passed=8 failed=0`；`CONTRACT_SHA256=1a813c76…`。
  - **条款**：`EX-E-44`、附录 B-2/B-3；design F-1…F-5、H-3/H-4/H-7/H-8。
  - **回滚**：无（只读）。

### 1.2 新增 4 个例外常量（`contracts.py`，第 793 行 `)` 之后）
- [ ] 在 `LANGUAGE_LAYER_RULES` 闭合 `)`（**793**）之后、`SCAN_EXCLUDED_DIRS`（795）之前插入 4 个模块级常量
  - **目标**：让「白名单判定、禁止产物判定、测试」共用同一份事实，避免一处放行、一处仍红。
  - **文件**：`scripts/scverify/contracts.py`（**仅新增 4 个常量**；`FORBIDDEN_ARTIFACT_PATTERNS` / `LANGUAGE_LAYER_RULES` / `FROZEN_CONTRACT_SHA256` **零改动**）。
  - **落地取值**（逐字照录 design §2.4.1 F-1）：
    ```text
    EXTENSION_PATH_PREFIX      = "apps/extension/"
    EXTENSION_OWNER_TASK       = "T-12"
    EXTENSION_ALLOWED_SUFFIXES = (".js", ".mjs", ".css", ".html", ".md")
    EXTENSION_ALLOWED_BASENAMES = ("manifest.json",)
    ```
    **不得**把 `.json` 加入后缀（防止扩展内任意 `*.json` 借道）；`package.json` / `node_modules` / `.ts` / `.tsx` / `.sh` / `.swift` / `.kt` **一律不放行**。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;print(c.EXTENSION_PATH_PREFIX, c.EXTENSION_OWNER_TASK, c.EXTENSION_ALLOWED_SUFFIXES, c.EXTENSION_ALLOWED_BASENAMES);print("json_in_suffix=", ".json" in c.EXTENSION_ALLOWED_SUFFIXES);print("pkg_in_base=", "package.json" in c.EXTENSION_ALLOWED_BASENAMES);print("frozen=", c.FROZEN_CONTRACT_SHA256)'
    ```
    → 4 个值逐字与上表一致；`json_in_suffix= False`；`pkg_in_base= False`；`frozen= 1a813c76…`。
  - **条款**：`EX-E-44`、`EX-A-11`；design EX-D-22、F-1、附录 B-2。
  - **回滚**：删除这 4 行；`grep -c EXTENSION_PATH_PREFIX scripts/scverify/contracts.py` 回到 0。

### 1.3 L5 分支三重判定（`check_repo_hygiene.py`）
- [ ] 在 `_entry_files`（31–33 行）之后、`check_file_whitelist`（36 行）之前新增 `_is_extension_file(rel, rule)`，并在 L5 分支（50–54 行）内 `violations.append(...)` 之前插入 `continue` 判定
  - **目标**：只放行「路径前缀 + 归属任务 + 类型」三项同时成立的扩展文件；`ui/bridge/bridge.js` **必须仍然红**。
  - **文件**：`scripts/check_repo_hygiene.py`（新增 1 个辅助函数 + L5 分支 3 行判定）。
  - **判定顺序**（三者同时成立才 `continue`）：① `rel.startswith(contracts.EXTENSION_PATH_PREFIX)`；② `contracts.EXTENSION_OWNER_TASK in rule.owner_task`（L5 的 `owner_task` = `"T-02/T-12/T-34/T-24"`）；③ `Path(name).suffix.lower() in contracts.EXTENSION_ALLOWED_SUFFIXES or Path(name).name in contracts.EXTENSION_ALLOWED_BASENAMES`。
    **不得**把 L5 分支整体改成 `continue`；不成立时保留原违规文案（含「启用任务 {rule.owner_task}」）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");import check_repo_hygiene as h
    for p in ("apps/extension/sw.js","apps/extension/manifest.json","apps/extension/test/a.test.mjs","apps/extension/x.ts","ui/bridge/bridge.js"):
        print(p, h.layer_of(p).layer_id if h.layer_of(p) else None)'
    python3 -B scripts/check_repo_hygiene.py | grep -E "SUMMARY|I-3"
    ```
    → 前三者 `L5`（由 1.6 的用例断言放行）；`apps/extension/x.ts` 仍判违规；`ui/bridge/bridge.js` 仍判违规；`SUMMARY passed=8 failed=0`。
  - **条款**：`EX-E-44`、`EX-A-11`、附录 B-3；design EX-D-22、F-2。
  - **回滚**：删辅助函数 + 3 行判定；`grep -c "_is_extension_file" scripts/check_repo_hygiene.py` 回到 0。

### 1.4 禁止产物路径例外（`check_repo_hygiene.py` 的 `check_forbidden_artifacts`）
- [ ] 在 `for pattern in contracts.FORBIDDEN_ARTIFACT_PATTERNS:` 循环体首行之前插入路径前置跳过
  - **目标**：`apps/extension/**` 下的 `.js/.mjs/.css/.html/.md` 与 `manifest.json` 不判禁止产物；`package.json` / `node_modules` / 其它路径的 `.js` **仍然红**。
  - **文件**：`scripts/check_repo_hygiene.py`（新增 `_is_extension_artifact_allowed(name)` + 1 行 `continue`）。
  - **落地规则**：`if rel.startswith(contracts.EXTENSION_PATH_PREFIX) and _is_extension_artifact_allowed(name): continue`，其中辅助函数只放行后缀 ∈ `EXTENSION_ALLOWED_SUFFIXES` 或基名 ∈ `EXTENSION_ALLOWED_BASENAMES`。
    **不得**修改 `FORBIDDEN_ARTIFACT_PATTERNS`（808–818）；`package.json` 与 `node_modules` **不进例外**（`EX-Q-09`=A 不建）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");import check_repo_hygiene as h;print(len(h.contracts.FORBIDDEN_ARTIFACT_PATTERNS))'
    grep -c "FORBIDDEN_ARTIFACT_PATTERNS" scripts/scverify/contracts.py
    python3 -B scripts/check_repo_hygiene.py | grep "禁止产物"
    ```
    → 元组长度仍 **9**，定义处仍 **1** 处（未被就地篡改）；`hits=0`。
  - **条款**：`EX-E-44`、`EX-Q-09`、附录 B-2；design F-3。
  - **回滚**：删辅助函数 + 1 行 `continue`。

### 1.5 I-3 拆为 I-3 / I-3b / I-3c（`invariant_lines`）
- [ ] 把 `all_in_tool` 单行布尔拆成 `tool_part` / `platform_part` / `other_part` 三段，输出三行不变量
  - **目标**：让「工具层 19 个非 Rust 源」与「平台绑定层 4 个」分别可见，且 `other_part>0` 仍能被识别为违约；退出码不受影响（`invariant_lines` 只走 `report_detail`）。
  - **文件**：`scripts/check_repo_hygiene.py`（`invariant_lines` 175–188）。
  - **落地形状**：
    ```text
    I-3  nonrust_tool_sources=19 all_in=tool_layer
    I-3b platform_binding_sources=N all_in=apps_extension
    I-3c other_nonrust_sources=K
    ```
    `SOURCE_SUFFIXES`（28 行）**不改**（`.mjs` 仍不参与，`EX-U-02`=A）；`non_rust` 总数口径保留，但不再单行断言 `all_in_tool`。
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/check_repo_hygiene.py | grep -E "I-3|SUMMARY"
    ```
    → 组 1 时（`apps/` 未建）：`I-3 nonrust_tool_sources=19 all_in=tool_layer`、`I-3b platform_binding_sources=0 all_in=apps_extension`、`I-3c other_nonrust_sources=0`；`SUMMARY passed=8 failed=0 exit=0`。
  - **条款**：`EX-A-11`、附录 B-4、`EX-G-05`；design F-4、EX-U-02=A、EX-U-09=A（**不回写上游** `workspace_skeleton/spec.md:559`）。
  - **回滚**：恢复 `all_in_tool` 单行；`grep -c "I-3b" scripts/check_repo_hygiene.py` 回到 0。

### 1.6 新增 4 个正向/收窄用例（`test_repo_hygiene.py`）
- [ ] 在 `test_l6_content_js_artifact_is_red`（160 行）之后追加 4 个用例
  - **目标**：同时证明「例外生效」与「例外收窄」；既有的 4 条负向用例（`ui/bridge/bridge.js`、`fixtures/web/x.js`、`scripts/x.sh`、`fixtures/web/a.yml`）**一行不改**。
  - **文件**：`scripts/tests/test_repo_hygiene.py`（169 → 约 205 行；19 → 23 例）。
  - **用例清单**（中文名 + 英文函数名，按偏好 7）：
    | 用例函数 | 写入的临时路径 | 断言 |
    | --- | --- | --- |
    | `test_extension_js_is_allowed` | `apps/extension/sw.js` | `check_file_whitelist` 为 **True** |
    | `test_extension_ts_is_red` | `apps/extension/x.ts` | 为 **False**，且 `details` 拼接含 `T-12` |
    | `test_extension_manifest_and_artifact_allowed` | `apps/extension/manifest.json` + `apps/extension/lib/extract.js` | whitelist 为 **True**；`check_forbidden_artifacts` 亦为 **True**（`.js` 例外真正生效） |
    | `test_extension_package_json_is_still_red` | `apps/extension/package.json` | `check_forbidden_artifacts` 为 **False**（`EX-Q-09`=A 不被顺带放开） |
  - **验收 `[本机]`**：
    ```bash
    python3 -B -m unittest discover -s scripts/tests -t scripts -p 'test_repo_hygiene.py' -v 2>&1 | tail -6
    python3 -B -m unittest discover -s scripts/tests -t scripts 2>&1 | tail -3
    ```
    → 该文件 **23 例 OK**；全仓 `Ran 43 tests ... OK`。
  - **条款**：`EX-E-44`、`EX-A-11`；design F-5、R-10。
  - **回滚**：删除 4 个方法；`grep -c "    def test_"` 回到 19。

### 1.7 与 `apps/extension/**` 同提交并复验门禁
- [ ] 把 1.2–1.6 的 3 个脚本文件与 2.1 起的 `apps/extension/**` 放在**同一个提交**；提交前后各跑一次 `HYGIENE`/`DEPS`/`CIC`/`UNITPY`
  - **目标**：杜绝「目录先落盘、脚本后改」导致的必红窗口；并提供 `CONTRACT_SHA256` 未变的证据。
  - **文件**：无（git 操作 + 只读复验）。
  - **验收 `[本机]`**：
    ```bash
    git status --short            # 首次提交前：3 个 scripts 文件 + apps/extension/**
    CONTRACT_BEFORE=$(python3 -B scripts/verify_deps.py | grep CONTRACT_SHA256)
    python3 -B scripts/check_repo_hygiene.py | tail -1
    CONTRACT_AFTER=$(python3 -B scripts/verify_deps.py | grep CONTRACT_SHA256)
    [ "$CONTRACT_BEFORE" = "$CONTRACT_AFTER" ] && echo "contract_sha256_unchanged=true"
    python3 -B scripts/check_ci_contract.py | tail -1
    python3 -B scripts/check_placeholders.py | tail -1
    python3 -B -m unittest discover -s scripts/tests -t scripts 2>&1 | tail -2
    ```
    → `check_repo_hygiene` 仍 `SUMMARY passed=8 failed=0 exit=0`；`contract_sha256_unchanged=true`（与 1.1 记录值逐字符相同）；`passed=9 failed=0`；`passed=7 failed=0`；exit 0；`Ran 43 tests OK`。
    **禁止**使用 `git reset --hard`；放弃时用 `git revert <commit>` 或 `git restore --source=<前一提交>`（design §2.4.2 第 5 级）。
  - **条款**：`EX-E-44`、`EX-A-11`、`EX-Q-10`=A、`EX-G-05`；design F-6（上游台账口径**只登记不改**）。
  - **回滚**：见组级回滚；若已提交，`git revert`。**只还原脚本而保留 `apps/extension/**` 属预期红**（不是回滚失败）。

---

## 2. 目录骨架与 MV3 清单（`EX-E-01…EX-E-07`、`EX-A-02`、`EX-A-09`）

**目标**：产出可直接「加载已解压的扩展程序」的目录，清单字段为**最小封闭集**，权限恰 3 项，`host_permissions` 恰 1 条，扩展 ID 由 `manifest.key` 固定。
**组内依赖**：2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 2.6。
**组外前置**：**1.7 同提交**；否则 `HYGIENE` 必红。
**组级验收**：`MANIFEST` exit 0；`node -e` 断言 `manifest_version=3`、`forbidden_permissions=0`、`bad_host=0`、`mv2_fields=0`；`grep "PRIVATE KEY"` = 0；`HYGIENE` `violations=0`；`MEMBERS` = 9。
**组级回滚**：删除 `apps/extension/` 整个目录（`git clean -fd apps/extension` 或 `rm -rf`，**由用户执行**）；删除后 `HYGIENE` 回到 `files=190`。`manifest.key` 更换时旧 ID 白名单**永不再用**（design §2.7.2）。

### 2.1 建立目录骨架（3 层，无任何依赖文件）
- [ ] 新建 `apps/extension/`、`apps/extension/lib/`、`apps/extension/test/`，并断言目录内**不存在** `package.json` / `node_modules`
  - **目标**：提供 7 个交付文件的落位；零构建（`EX-Q-09`=A）由「没有 package.json」在结构上保证。
  - **文件**：3 个目录（无文件）。
  - **验收 `[本机]`**：
    ```bash
    ls -d apps/extension apps/extension/lib apps/extension/test
    find apps/extension -name package.json -o -name node_modules | wc -l
    python3 -B scripts/check_repo_hygiene.py | grep "文件类型"
    python3 -B scripts/check_repo_hygiene.py | grep "I-3"
    ```
    → 3 个目录存在；`0`；`files=190 violations=0`（空目录不被 `iter_files` 计入）；`I-3b=0`。
  - **条款**：`EX-E-07`、`EX-E-44`、`EX-Q-09`=A、附录 B-1；design F-1、C-5。
  - **回滚**：删 3 个空目录。

### 2.2 写入 `manifest.json`（字段封闭集，≤34 行）
- [ ] 写 `apps/extension/manifest.json`，字段**严格 9 项**，不写 `content_scripts`/`content_security_policy`/`web_accessible_resources`/`default_icon`/`minimum_chrome_version`/`optional_permissions`
  - **目标**：清单即「最少字段 = 最少攻击面」；`action.default_popup` 提供手势入口，`background.service_worker` 提供投递上下文。
  - **文件**：`apps/extension/manifest.json`（≤ **34** 行，不计入 200 行）。
  - **字段取值表**（design EX-D-02）：
    | 字段 | 取值 | 依据 |
    | --- | --- | --- |
    | `manifest_version` | `3` | `EX-E-01` |
    | `name` / `version` / `description` | 字符串；`version` 用 `0.1.0` | `EX-E-01` |
    | `action` | `{"default_popup":"popup.html","default_title":"收录当前页"}` | `EX-E-05`、EX-D-06 |
    | `background` | `{"service_worker":"sw.js"}`（**不写 `type:"module"`**） | EX-D-01 |
    | `permissions` | `["activeTab","scripting","storage"]` | `EX-E-02`、EX-D-03 |
    | `host_permissions` | `["http://127.0.0.1/*"]` | `EX-E-03`、EX-D-04 |
    | `key` | 开发期**公钥** DER 的 base64 单行（2.4 生成） | `EX-E-20`、EX-D-08、`EX-U-06`=A |
  - **验收 `[本机]`**：
    ```bash
    python3 -m json.tool apps/extension/manifest.json > /dev/null; echo "json_exit=$?"
    wc -l < apps/extension/manifest.json
    grep -n "content_scripts\|background_page\|browser_action\|content_security_policy\|web_accessible_resources\|default_icon\|minimum_chrome_version\|optional_permissions\|nativeMessaging" apps/extension/manifest.json
    ```
    → `json_exit=0`；行数 **≤34**；上述字段命中 **0 行**（`nativeMessaging` 不申请）。
  - **条款**：`EX-E-01`、`EX-E-02`、`EX-E-04`、`EX-E-05`、`EX-A-02`；design EX-D-02/03/05。
  - **回滚**：删除该文件。

### 2.3 权限与回环主机断言（3 项权限 / 1 条主机）
- [ ] 断言 `permissions` 集合恰为 `{activeTab, scripting, storage}`，`host_permissions` 恰为 `["http://127.0.0.1/*"]`
  - **目标**：让 `EX-A-02`/`EX-A-09` 的「差集为空」「通配 0」可机器判定。
  - **文件**：无（只读清单）。
  - **验收 `[本机]`**：
    ```bash
    node -e 'const m=require("./apps/extension/manifest.json");const allow=new Set(["activeTab","scripting","storage"]);const extra=m.permissions.filter(p=>!allow.has(p));const badHost=(m.host_permissions||[]).filter(h=>h!=="http://127.0.0.1/*");console.log(JSON.stringify({mv:m.manifest_version,permissions:m.permissions,forbidden_permissions:extra.length,host_permissions:m.host_permissions,bad_host:badHost.length,wildcard:(m.host_permissions||[]).filter(h=>h.includes("<all_urls>")||h.includes("*://*/*")||h.includes("https://")||h.includes("file://")).length,key_length:m.key.length}));if(m.manifest_version!==3||extra.length||badHost.length)process.exit(1);'
    ```
    → `mv=3`、`permissions=["activeTab","scripting","storage"]`、`forbidden_permissions=0`、`bad_host=0`、`wildcard=0`、`key_length≈392`、exit 0。
    **注意**：`storage.session` 是 API **区域**而非权限名，清单里**不得**出现 `"session"`。
  - **条款**：`EX-E-02`、`EX-E-03`、`EX-A-02`、`EX-A-09`；design EX-D-03/04、R-11。
  - **回滚**：无（只读）；若断言失败，改 2.2 的清单后重跑。

### 2.4 固定扩展 ID（`manifest.key` = 公钥；私钥不入仓）
- [ ] 用 `openssl` 在 `/tmp` 生成 2048 位密钥对，把 **DER 公钥的 base64 单行**写入 `key`；用推导脚本核对 32 字符 ID
  - **目标**：让 T-11 的 `origin_allowlist` 可一次性冻结（`EX-Q-08`=A）；公钥入仓、私钥永不入仓（`EX-U-06`=A）。
  - **文件**：`apps/extension/manifest.json` 的 `key` 字段（2.2 已留位）。
  - **执行步骤 `[手工]`**：
    ```bash
    openssl genrsa -out /tmp/sc-ext-private.pem 2048
    openssl rsa -in /tmp/sc-ext-private.pem -pubout -outform DER -out /tmp/sc-ext-pub.der
    python3 -c 'import base64;print(base64.b64encode(open("/tmp/sc-ext-pub.der","rb").read()).decode())'
    # 把上一行输出整行粘进 manifest.json 的 "key" 值（单行，不得换行、不得加空格）
    python3 -c 'import hashlib;d=open("/tmp/sc-ext-pub.der","rb").read();h=hashlib.sha256(d).hexdigest()[:32];print("".join(chr(ord("a")+int(c,16)) for c in h))'
    ```
  - **验收 `[本机]`**：
    ```bash
    grep -rn "PRIVATE KEY" apps/extension | wc -l
    grep -c '"key"' apps/extension/manifest.json
    python3 -m json.tool apps/extension/manifest.json >/dev/null; echo "json_exit=$?"
    python3 -c 'import json,base64,hashlib;m=json.load(open("apps/extension/manifest.json"));der=base64.b64decode(m["key"]);h=hashlib.sha256(der).hexdigest()[:32];print("derived_id="+"".join(chr(ord("a")+int(c,16)) for c in h));print("der_bytes=",len(der))'
    ls /tmp/sc-ext-private.pem
    ```
    → `PRIVATE KEY` 命中 **0**；`"key"` 恰 **1** 处；`json_exit=0`；`der_bytes` 为 **294**（SPKI 2048）；推导 ID 为 32 个 `a..p` 字符；私钥**只在 `/tmp`**。
  - **条款**：`EX-E-20`、`EX-A-08`、`EX-G-02`；design EX-D-08、R-05、§2.7.2。
  - **回滚**：删 `key` 字段（扩展 ID 变为每次装载随机）；重生成则旧 ID 白名单失效，T-11 侧必须重新注入。

### 2.5 静态检查：无远程代码、无 MV2 字段、无出站 URL
- [ ] 跑 `EX-E-04`/`EX-E-06` 的静态检索，确认清单与（后续）源码均无远程代码与远程域名
  - **目标**：在写任何 JS 之前先锁定「只有 `127.0.0.1`」这一条硬边界。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    grep -rn -e "eval(" -e "new Function" -e "unsafe-eval" apps/extension | wc -l
    grep -rn -e "http://" -e "https://" apps/extension | grep -v "127.0.0.1" | wc -l
    grep -rn "localhost" apps/extension | wc -l
    grep -rn -e "api_key" -e "apiKey" apps/extension | wc -l
    ```
    → 四项均为 **0**（`api_key`/`apiKey` 是门禁红线词，README 与源码都不得出现）。
  - **条款**：`EX-E-04`、`EX-E-06`、`EX-E-21`、`EX-A-10`；design V-03/V-06。
  - **回滚**：无（只读）。

### 2.6 真实装载冒烟（目录可直接加载）
- [ ] 在干净浏览器配置中「加载已解压的扩展程序」指向 `apps/extension/`，核对展示 ID 与 2.4 推导值一致
  - **目标**：证明 `EX-E-07` 的「不依赖构建产物、不依赖网络」；同时取得 `EX-A-02`/`EX-A-08` 的浏览器版本与扩展 ID。
  - **文件**：无（浏览器操作）。
  - **验收 `[手工]`**：
    1. `chrome://extensions` → 打开开发者模式 → 「加载已解压的扩展程序」→ 选 `apps/extension/`；
    2. 期望：无红色错误横幅、无「清单文件缺失或不可读」；扩展卡片显示 ID；
    3. 记录：浏览器名 + 完整版本号、扩展 ID（32 字符）、清单错误数 **0**；
    4. ID 与 2.4 推导值**逐字符相等**；
    5. 截图存证（不入仓，路径写进组 9 报告）。
  - **条款**：`EX-E-07`、`EX-A-02`、`EX-A-08`、`EX-Q-12`=A；design §2.5.3 步骤 3–4、U-02。
  - **回滚**：在 `chrome://extensions` 移除扩展；不影响仓库。

---

## 3. 提取纯函数 `lib/extract.js` 与离线单测（`EX-E-13…EX-E-19`、`EX-E-43`、`EX-A-03`）

**目标**：把「清洗、URL 归一、载荷组装、端口校验、提示映射」做成**不触碰 `document`、不访问 `chrome.*`** 的纯函数，浏览器与 Node 单测共用一份实现（`EX-D-01` 的三行导出桥）。
**组内依赖**：3.1 → 3.2 → 3.3 → 3.4 → 3.5 → 3.6 → 3.7 → 3.8 → 3.9。
**组外前置**：2.1（目录存在）；1.7（门禁已放行 `.js`/`.mjs`）。
**组级验收**：`node --check` exit 0；`UNITJS` 用例 **≥20**、fail 0；`lib/extract.js` **≤78** 行；`grep "document\.\|chrome\."` = 0。
**组级回滚**：删 `apps/extension/lib/extract.js` + `apps/extension/test/`；`HYGIENE` 回到 `violations=0`（3.8 的 `.mjs` 被删即不计）。

### 3.1 文件头、职责边界与双载导出桥
- [ ] 写单行职责注释 + 「本文件不做」段落 + 3 行导出桥（`typeof module !== "undefined"` 判定）
  - **目标**：满足 `spec` §5.4-1 的「每个源文件有职责注释 + 不做什么」；同一份文件可被 `importScripts`、`executeScript` 与 `node --test` 三处复用。
  - **文件**：`apps/extension/lib/extract.js`（文件头 4–6 行）。
  - **落地要点**：文件头写明「本文件不做：不触碰 DOM、不访问 `chrome.*`、不做正文判定、不发请求」；导出桥只暴露 6 个函数名（见 3.2–3.7）。
  - **验收 `[本机]`**：
    ```bash
    grep -c "本文件不做" apps/extension/lib/extract.js
    grep -c "typeof module" apps/extension/lib/extract.js
    node --check apps/extension/lib/extract.js; echo "check_exit=$?"
    ```
    → `1`；`1`；`check_exit=0`。
  - **条款**：`EX-E-44`、§5.4-1；design EX-D-01、EX-D-25。
  - **回滚**：删除该文件（组 3 其余子任务随之回滚）。

### 3.2 `sanitize`：5 类删除 + 计数（删除集 ⊆ `SC3-E-32`）
- [ ] 实现 `sanitize(cloneRoot)`：删除 `script`/`style`/`noscript`/`template` 元素与注释节点，返回 `{html, deleted}`
  - **目标**：只删 `SC3-E-32` 的**前 5 项**；`iframe/object/embed/svg/canvas/form/[hidden]/display:none` 与所有正文节点**一律保留**。
  - **文件**：`apps/extension/lib/extract.js`（3.2 段）。
  - **落地要点**：入参是**已深拷贝**的根节点（拷贝发生在 `content.js`）；函数内不读 `document`；删除按节点类型计数（`deleted.script/style/noscript/template/comment`）；序列化用根元素 `outerHTML`。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_sanitize|pass |fail "
    grep -c "querySelectorAll(\"script\|iframe\|object\|embed\|svg\|canvas\|form" apps/extension/lib/extract.js
    ```
    → `si_sanitize_*` 用例全 pass；第二项 **0**（不得出现对保留集的删除选择器）。
  - **条款**：`EX-E-10`、`EX-E-11`、`EX-E-12`、`EX-E-13`、`EX-E-14`、`EX-E-15`、`EX-E-16`；design EX-D-12、§2.1.3.3。
  - **回滚**：只回退 3.2 段；3.3–3.7 不受影响。

### 3.3 `data:` URI 一律清空属性值（无阈值）
- [ ] 在 `sanitize` 内追加属性清空：`src`/`srcset`/`href` 的值去空白后 `/^\s*data:/i` 命中 → 置 `""`，节点与属性名保留
  - **目标**：`EX-U-04`=A（一律清空、无阈值）确定可测；对体积只有好处，对块文本零影响。
  - **文件**：`apps/extension/lib/extract.js`（`sanitize` 的属性遍历段）。
  - **落地要点**：`poster`/`data-src` **不处理**（越界）；`img`/`figure`/`figcaption` **节点数不变**；计数 `blanked.src/srcset/href`。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_data_uri"
    grep -c "poster\|data-src" apps/extension/lib/extract.js
    ```
    → `si_data_uri_*` 全 pass（含「小 `data:` 也被清空」「`https` 链接不动」「`figcaption` 文本保留」「`img` 计数相等」）；第二项 **0**。
  - **条款**：`EX-E-17`、`EX-E-25`、`EX-Q-05`=A、`EX-U-04`=A、`EX-G-07`；design EX-D-13、R-07。
  - **回滚**：仅回退属性清空段。

### 3.4 `normalizeUrl`：去 fragment、限 `http(s)`、长度与字符集
- [ ] 实现 `normalizeUrl(href)`：去 `#fragment`；协议 ∈ `{http:, https:}`；长度 1–2048；剔除控制字符；非法返回 `{ok:false, code}`
  - **目标**：`EX-E-18` 的 `url` 口径可在 Node 内单测，不依赖浏览器；`file://`/`chrome-extension://`/`about:` 一律 `bad_scheme`。
  - **文件**：`apps/extension/lib/extract.js`（3.4 段）。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_url"
    grep -c "location.href" apps/extension/lib/extract.js
    ```
    → `si_url_*` 全 pass（含「带 `#anchor` → 不含 `#`」「`file://` → bad_scheme」「2049 字符 → 拒绝」「保留查询串」）；`location.href` 命中 **0**（取值发生在 `content.js`）。
  - **条款**：`EX-E-18`、`EX-A-04`；design B-4。
  - **回滚**：仅回退该段。

### 3.5 `validatePort`：`1024..=65535` 整数
- [ ] 实现 `validatePort(value)`：接受十进制整数字符串或数字；`0`/`80`/`65536`/`abc`/空串 → 非法
  - **目标**：`EX-E-33` 的 5 类非法输入在**写通道前**就被拦下，避免「先写后判」。
  - **文件**：`apps/extension/lib/extract.js`（3.5 段）。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_port"
    ```
    → 5 类非法各 1 例 + 3 类合法（`1024`/`18080`/`65535`）全 pass。
  - **条款**：`EX-E-33`、`EX-E-34`、`EX-A-05`；design D-1、§2.1.3.1 分支表。
  - **回滚**：仅回退该段。

### 3.6 `buildBody`：恰两键 + UTF-8 字节计量 + 5 MiB 判定
- [ ] 实现 `buildBody(url, html)`：`JSON.stringify({url, html})`（**键序固定、恰两键**）；`new TextEncoder().encode(body).byteLength`；返回 `{body, bytes, tooLarge}`
  - **目标**：`EX-E-22` 的字段集合与 `EX-E-25` 的体积口径（含 JSON 转义膨胀）在同一处定义，单测可直接断言。
  - **文件**：`apps/extension/lib/extract.js`（3.6 段）。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_payload"
    grep -c "5242880\|5_242_880" apps/extension/lib/extract.js
    grep -c "html.length" apps/extension/lib/extract.js
    ```
    → `si_payload_*` 全 pass（含「`Object.keys` 恰为 `["url","html"]`」「中文页面字节数 > 字符数」「恰好 `5_242_872` 通过、`5_242_881` 拒绝」）；上限常量命中 **1**；`html.length` 命中 **0**（禁止用 UTF-16 码元数）。
  - **条款**：`EX-E-22`、`EX-E-25`、`EX-A-04`、`EX-A-06`；design EX-D-14。
  - **回滚**：仅回退该段。

### 3.7 `noticeOf`：`N-00…N-12` 封闭映射
- [ ] 实现 `noticeOf(httpStatus, code, kind)`，输出 `{id, text, next}`，覆盖 §7.3 的 13 行
  - **目标**：`EX-E-36` 的「原因 + 下一步」由一张**封闭表**产生，代码里不出现自由文本拼接。
  - **文件**：`apps/extension/lib/extract.js`（3.7 段）。
  - **落地映射**（design EX-D-15）：`202+ingest.accepted→N-00`；`401→N-02`；`403→N-10`；`408/429/431→N-11`；`413→N-08`；`415/400/5xx/3xx→N-09`；网络类 `TypeError→N-02`；本地超时 `→N-12`；另有 `N-01/N-03/N-04/N-05/N-06/N-07` 由前置分支产生。
  - **验收 `[本机]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -E "si_notice"
    grep -cE "N-[0-9]{2}" apps/extension/lib/extract.js
    grep -c "undefined\|\[object Object\]" apps/extension/lib/extract.js
    ```
    → `si_notice_*` 全 pass（13 行至少各 1 例）；`N-xx` 字面量命中 **≥13**；第三项 **0**。
  - **条款**：`EX-E-35`、`EX-E-36`、`EX-A-07`；design EX-D-15、§7.3。
  - **回滚**：仅回退该段。

### 3.8 离线单测 `test/*.test.mjs`（零依赖、≥20 例）
- [ ] 写 `apps/extension/test/extract.test.mjs`（可再拆 1–2 个文件），只用 `node:test` + `node:assert`，按 `si_` 前缀命名
  - **目标**：`EX-E-43` 要求「无网络、无浏览器、零第三方依赖」下可执行，且至少覆盖「清洗白名单」与「载荷字段集合」两类断言。
  - **文件**：`apps/extension/test/*.test.mjs`（**不计入 200 行**，`EX-U-02`=A；`.mjs` 不在 `SOURCE_SUFFIXES`，不进 I-3）。
  - **用例清单（≥20 例，全部 `si_` 前缀）**：
    | 场景组 | 用例数 | 覆盖 |
    | --- | --- | --- |
    | `si_sanitize_*` | 6 | 5 类删除各 1 + 「`iframe/svg/form/[hidden]` 保留」1 |
    | `si_data_uri_*` | 4 | 小 `data:` 清空 / `https` 不动 / `srcset` 整串清空 / `figcaption` 保留 |
    | `si_url_*` | 5 | 去 fragment / 查询串保留 / `file://` / 超长 / 控制字符 |
    | `si_port_*` | 3 | 合法 `1024`、非法 `0`、非法 `65536` |
    | `si_payload_*` | 4 | 两键 / 中文字节 / 上限通过 / 上限拒绝 |
    | `si_notice_*` | ≥4 | `202` / `401` / `413` / 网络类 |
  - **验收 `[本机·需Node]`**：
    ```bash
    node --test apps/extension/test/*.test.mjs 2>&1 | tail -8
    node --test apps/extension/test/*.test.mjs 2>&1 | grep -c "^ok \|^# pass"
    grep -rho "test(\"si_[a-z0-9_]*\"" apps/extension/test/*.test.mjs | wc -l
    ```
    → `# pass` ≥ 20、`# fail 0`、exit 0；`si_` 用例计数 ≥ 20。
  - **条款**：`EX-E-43`、`EX-A-03`；design EX-D-24、EX-U-02=A（**不新增依赖**）。
  - **回滚**：删除 `test/` 下文件；`node --test` 随之无对象。

### 3.9 行数预算与边界检索（`lib/extract.js` ≤78）
- [ ] 核对单文件行数与「不触碰 DOM / 不访问 `chrome.*`」两条边界
  - **目标**：守住 `EX-D-25` 的 JS 源合计 ≤200 预算（本文件上限 78），并在实现层证明「提取器与浏览器无关」。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    wc -l < apps/extension/lib/extract.js
    grep -rn "document\.\|window\.\|chrome\.\|fetch(" apps/extension/lib/extract.js | wc -l
    cat apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.js 2>/dev/null | wc -l
    ```
    → 第一项 **≤78**；第二项 **0**；第三项为当前累计（阶段值，最终判据见 8.12）。
  - **条款**：`EX-E-44`、`EX-A-12`、`EX-G-06`、`EX-U-01`=A（**JS 源口径**）；design EX-D-25。
  - **回滚**：无（只读）；超限则先删注释冗余，**不得删功能**（design R-06）。

---

## 4. 注入入口 `content.js`（`EX-E-08`、`EX-E-10…EX-E-12`、`EX-E-18`、`EX-E-19`）

**目标**：作为 `executeScript` 的**最后执行文件**，只做「取副本 → 调 `lib` → 返回 `CaptureResult`」，不含任何判定逻辑、不发请求、不写存储。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4。
**组外前置**：3.9（`lib/extract.js` 已可被全局调用）。
**组级验收**：`node --check` exit 0；**≤12 行**；`grep "fetch(\|chrome\."` = 0；`grep "本文件不做"` = 1。
**组级回滚**：删文件；`sw.js` 的 `files` 数组在组 6 才引用它，故组 4 可独立回滚。

### 4.1 文件头与主框架取值（`documentElement.cloneNode(true)`）
- [ ] 写职责注释 + 「本文件不做」，在主框架内取 `document.documentElement.cloneNode(true)` 与 `location.href`
  - **目标**：`EX-E-08`（只主框架，由 `frameIds:[0]` + 无 iframe 遍历保证）与 `EX-E-12`（真实 DOM 零改动）。
  - **文件**：`apps/extension/content.js`（≤ **12** 行，计入 200）。
  - **落地要点**：整个文件是**单个最后表达式**（返回 `CaptureResult`）；不写 `addEventListener`；不声明 `const` 之外的全局名污染（`ISOLATED` 世界已隔离）。
  - **验收 `[本机]`**：
    ```bash
    node --check apps/extension/content.js; echo "check_exit=$?"
    wc -l < apps/extension/content.js
    grep -c "cloneNode" apps/extension/content.js
    grep -c "iframe" apps/extension/content.js
    ```
    → `check_exit=0`；行数 **≤12**；`cloneNode` **1**；`iframe` **0**。
  - **条款**：`EX-E-08`、`EX-E-11`、`EX-E-12`；design EX-D-09、§2.1.3.6。
  - **回滚**：删除该文件。

### 4.2 调用 `lib` 并返回 `CaptureResult`（`ok:true` 分支）
- [ ] 串联 `normalizeUrl` → `sanitize` → `buildBody`，返回 `{ok:true, url, html, stats:{deleted, blanked, bytes}}`
  - **目标**：让 `executeScript` 的 `results[0].result` 直接就是契约对象（`EX-D-10`：注入结果不走 `runtime.sendMessage`）。
  - **文件**：`apps/extension/content.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "normalizeUrl\|sanitize\|buildBody" apps/extension/content.js
    grep -c "ok: true\|ok:true" apps/extension/content.js
    ```
    → 三个函数名各命中 ≥1；`ok:true` 命中 **1**。
  - **条款**：`EX-E-19`、`EX-E-10`；design I-3 `CaptureResult` 形态。
  - **回滚**：仅回退该段。

### 4.3 失败分支：`bad_scheme` / `no_content` / `extract_failed`
- [ ] 非 `http(s)` → `{ok:false, code:"bad_scheme"}`；`html.trim()===""` 或 `url` 空 → `no_content`；`try/catch` 包裹 → `extract_failed`（`detail` 不含 token）
  - **目标**：三类失败在页面侧就地判定，**不发请求**；`detail` 中不得出现任何凭据（页面侧本就拿不到 token，代码评审逐字确认）。
  - **文件**：`apps/extension/content.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "bad_scheme\|no_content\|extract_failed" apps/extension/content.js
    grep -c "token" apps/extension/content.js
    grep -c "fetch(\|XMLHttpRequest\|sendBeacon" apps/extension/content.js
    ```
    → 三个 code 命中 **3**；`token` **0**；网络 API **0**。
  - **条款**：`EX-E-09`、`EX-E-18`、`EX-E-19`；design §2.1.3.1 分支表。
  - **回滚**：仅回退该段。

### 4.4 边界复核（无网络、无存储、无 DOM 变更）
- [ ] 复核 `content.js` 不含 `fetch`/`chrome.storage`/`chrome.scripting`/`innerHTML` 赋值
  - **目标**：`EX-E-20`（禁止 content script 内 `fetch`）与 `EX-E-12`（不改真实 DOM）在静态层可证。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    grep -n "fetch(\|chrome\.storage\|chrome\.scripting\|innerHTML\|outerHTML *=" apps/extension/content.js | wc -l
    grep -c "本文件不做" apps/extension/content.js
    ```
    → 第一项 **0**（`outerHTML` 只读不写）；第二项 **1**。
  - **条款**：`EX-E-12`、`EX-E-20`、`EX-A-04`；design C-3、§2.1.2 职责表。
  - **回滚**：无（只读）。

---

## 5. 弹窗 `popup.html` + `popup.js`（`EX-E-04`、`EX-E-05`、`EX-E-26`、`EX-E-29…EX-E-31`、`EX-E-33`、`EX-E-35`）

**目标**：提供**唯一用户手势入口**、通道写入（`storage.session`）与 **6 态单终态渲染**；无内联脚本、无 `onclick=`、不回显 token。
**组内依赖**：5.1 → 5.2 → 5.3 → 5.4 → 5.5 → 5.6。
**组外前置**：2.3（权限含 `storage`）、3.5/3.7（`validatePort`/`noticeOf` 可复用）。
**组级验收**：`node --check popup.js` exit 0；`popup.html` ≤28 行、`popup.js` ≤30 行；`onclick=` 命中 0；`<script>` 仅 1 条且为 `src=`；`storage.local|sync` 命中 0。
**组级回滚**：删两个文件；`manifest.json` 的 `action.default_popup` 需同步回退（否则装载报缺文件）。

### 5.1 `popup.html`：结构 + 内联 `<style>`，外链脚本
- [ ] 写 6 态容器、端口输入、token 输入（`type="password"`）、收录按钮、提示区；`<style>` 内联；`<script src="popup.js" defer>`
  - **目标**：`EX-U-07`=A（**不建 `popup.css`**）；MV3 默认 CSP 只约束 `script-src`/`object-src`，`<style>` 可用。
  - **文件**：`apps/extension/popup.html`（≤ **28** 行，不计入 200）。
  - **落地要点**：**不得**出现 `onclick=`、`onload=`、内联 `<script>…</script>` 体；状态区有 6 个可切换的 `data-state` 容器（`idle/ready/extracting/sending/success/failed`）；token 输入控件为 `type="password"` 且 `autocomplete="off"`。
  - **验收 `[本机]`**：
    ```bash
    wc -l < apps/extension/popup.html
    grep -c "onclick=\|onload=\|oninput=" apps/extension/popup.html
    grep -c "<script" apps/extension/popup.html
    grep -n "<script" apps/extension/popup.html
    grep -c 'type="password"' apps/extension/popup.html
    grep -c "data-state" apps/extension/popup.html
    ```
    → 行数 **≤28**；`onclick=` 等 **0**；`<script` **1**（该行须形如 `<script src="popup.js" defer></script>`，**无内联体**）；`type="password"` **≥1**；`data-state` **6**。
  - **条款**：`EX-E-04`、`EX-E-31`、`EX-E-35`；design EX-D-07、EX-U-07=A、C-4。
  - **回滚**：删除该文件 + 回退 2.2 的 `default_popup`（或临时指向空页）。

### 5.2 `popup.js`：事件绑定与手势发起
- [ ] 用 `addEventListener` 绑定提交/收录按钮；点击收录时 `chrome.tabs.query({active:true,currentWindow:true})` 取 `tabId` → `chrome.runtime.sendMessage({type:"sc.capture", tabId})`
  - **目标**：`EX-E-05` 的「只在用户手势后注入」在代码结构上唯一化；`EX-D-06` 明确不使用 `action.onClicked`。
  - **文件**：`apps/extension/popup.js`（≤ **30** 行，计入 200）。
  - **验收 `[本机]`**：
    ```bash
    node --check apps/extension/popup.js; echo "check_exit=$?"
    grep -c "addEventListener" apps/extension/popup.js
    grep -c "sc.capture" apps/extension/popup.js
    grep -c "tabs.query" apps/extension/popup.js
    grep -c "onClicked" apps/extension/popup.js
    ```
    → `check_exit=0`；`addEventListener` ≥2；`sc.capture` **1**；`tabs.query` **1**；`onClicked` **0**。
  - **条款**：`EX-E-05`、`EX-A-05`；design EX-D-06、I-1。
  - **回滚**：仅回退该段。

### 5.3 通道写入（端口校验 + token 遮蔽 + 提交后清空）
- [ ] 提交时调 `validatePort`；非法 → 停在 `idle` + `N-01`；合法 → `chrome.storage.session.set({"sc.channel":{mode:"smoke",port,token}})`，随后**清空两个输入控件**
  - **目标**：`EX-E-33`（5 类非法不发）、`EX-E-29`（写前先 `remove` 旧键，覆盖即清）、`EX-E-31`（不回显、不落 DOM）。
  - **文件**：`apps/extension/popup.js`。
  - **落地要点**：写入前先 `chrome.storage.session.remove("sc.channel")`；**不调用** `setAccessLevel`（保持 `TRUSTED_CONTEXTS`）；token 变量不得进入任何 DOM 文本节点或 `console`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "storage.session.set" apps/extension/popup.js
    grep -c "storage.session.remove" apps/extension/popup.js
    grep -c "storage.local\|storage.sync\|setAccessLevel" apps/extension/popup.js
    grep -c "console\." apps/extension/popup.js
    ```
    → `set` **1**；`remove` **1**；第三项 **0**；`console.` **0**。
  - **条款**：`EX-E-29`、`EX-E-30`、`EX-E-31`、`EX-E-33`；design D-1、I-4、EX-D-03。
  - **回滚**：仅回退该段。

### 5.4 6 态渲染与单终态（含 `sending` 按钮抑制）
- [ ] 实现 `render(state)`：每次只显示 1 个 `data-state` 容器；`extracting`/`sending` 期间按钮 `disabled`；`success`/`failed` 必须由用户操作离开
  - **目标**：`EX-E-35`（六态互斥且不并存）、§6.1.3-3（重复点击不产生第二请求）。
  - **文件**：`apps/extension/popup.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "disabled" apps/extension/popup.js
    grep -cE "idle|ready|extracting|sending|success|failed" apps/extension/popup.js
    grep -c "setTimeout\|setInterval" apps/extension/popup.js
    ```
    → `disabled` ≥1；六态字面量覆盖；定时器 **0**（无自动回退）。
  - **条款**：`EX-E-26`、`EX-E-35`、`EX-E-37`、`EX-A-07`；design EX-D-20、§2.1.3.2。
  - **回滚**：仅回退该段。

### 5.5 结果回显（`bytes` 与 `N-00`；失败只显提示编号文案）
- [ ] 接收 SW 的 `{status, notice, bytes?}` 并渲染：成功显示 `已收录，共 N 字节`；失败显示 `noticeOf` 的 `text` + `next`
  - **目标**：`EX-E-36` 的「原因 + 下一步」；不显示裸状态码、不显示 `undefined`/`[object Object]`。
  - **文件**：`apps/extension/popup.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "bytes" apps/extension/popup.js
    grep -c "noticeOf\|N-0\|N-1" apps/extension/popup.js
    ```
    → `bytes` ≥1；提示映射引用 ≥1（文案表本体在 `lib/extract.js`，popup 只做渲染）。
  - **条款**：`EX-E-35`、`EX-E-36`、`EX-A-07`；design E-1/E-2、§2.3.4。
  - **回滚**：仅回退该段。

### 5.6 行数与边界复核（无 `fetch`、无存储直读、无内联）
- [ ] 复核 `popup.js` 无 `fetch`/`XMLHttpRequest`、无 token 回显路径；`popup.html` 无 `popup.css`
  - **目标**：`EX-D-07` 的「少一个文件、少一条例外」；`popup` 不直接投递（投递只在 SW）。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    wc -l apps/extension/popup.html apps/extension/popup.js
    grep -c "fetch(\|XMLHttpRequest" apps/extension/popup.js
    ls apps/extension/popup.css 2>/dev/null | wc -l
    grep -c "本文件不做" apps/extension/popup.js
    ```
    → `popup.html` ≤ **28** 行、`popup.js` ≤ **30** 行；`fetch` **0**；`popup.css` 不存在（`0`）；`本文件不做` **1**。
  - **条款**：`EX-E-06`、`EX-E-31`、`EX-E-44`、`EX-A-12`；design EX-D-07、EX-U-07=A、§2.1.2 职责表。
  - **回滚**：无（只读）。

---

## 6. 投递与状态机 `sw.js`（`EX-E-20…EX-E-39`、`EX-A-04`、`EX-A-06`）

**目标**：SW 作为**唯一投递上下文**（`Origin: chrome-extension://<id>`），完成「通道读后即删 → 主框架注入 → 四类预检 → 单次 POST → 封闭映射 → 零重试」。
**组内依赖**：6.1 → 6.2 → 6.3 → 6.4 → 6.5 → 6.6 → 6.7 → 6.8。
**组外前置**：3.9（`lib` 可 `importScripts`）、4.4（`content.js` 可注入）、5.6（消息形态已定）。
**组级验收**：`node --check sw.js`；**≤62 行**；`setTimeout|setInterval` 0；`storage.local|sync|indexedDB|document.cookie` 0；`console.` 0；`Origin\s*:` 0；`localhost|https://` 0；`AbortSignal.timeout` 1；`X-Ingest-Token` 1；`ingest.accepted` 1。
**组级回滚**：删除 `sw.js`（随后 `manifest.json` 的 `background.service_worker` 指向缺失文件，装载报错 → 须同步回退 2.2）。

### 6.1 消息白名单入口（`sc.capture`）
- [ ] 注册 `chrome.runtime.onMessage`，只接受 `{type:"sc.capture", tabId:<正整数>}`，其余消息返回 `undefined` 不处理
  - **目标**：`EX-D-10` 的「一次性消息协议」；SW 不对未知消息做任何动作。
  - **文件**：`apps/extension/sw.js`（≤ **62** 行，计入 200）。
  - **验收 `[本机]`**：
    ```bash
    grep -c "onMessage" apps/extension/sw.js
    grep -c "sc.capture" apps/extension/sw.js
    grep -c "return true" apps/extension/sw.js
    ```
    → `onMessage` **1**；`sc.capture` **1**；`return true` **1**（保持异步响应通道）。
  - **条款**：`EX-E-26`、`EX-A-05`；design I-1、EX-D-10。
  - **回滚**：仅回退该段。

### 6.2 通道读取与「先删后用」（`storage.session`）
- [ ] 读取 `{"sc.channel"?:{mode,port,token}}` → 校验 `validatePort` + token 非空/字符集合规 → **立即 `remove("sc.channel")`（整个键，含端口）** → 之后才进入注入与投递
  - **目标**：`EX-E-32` 的「投递动作启动即删」覆盖「SW 中途被杀」；`EX-E-29` 的新旧通道互斥。
  - **文件**：`apps/extension/sw.js`。
  - **落地要点**：删除**早于** `executeScript` 与 `fetch`；通道缺失或非法 → `idle` + `N-01`，**不注入、不发请求**（fail-closed）。
  - **验收 `[本机]`**：
    ```bash
    grep -n "storage.session.get\|storage.session.remove" apps/extension/sw.js
    grep -c "storage.session" apps/extension/sw.js
    ```
    → `get` 1 处、`remove` 1 处，且 **`remove` 行号 < `fetch` 行号**（人工比对 `grep -n`）；`storage.session` 命中 **≥2**。
  - **条款**：`EX-E-29`、`EX-E-32`、`EX-E-34`、`EX-A-05`；design EX-D-11、I-4、§2.1.3.5。
  - **回滚**：仅回退该段。

### 6.3 主框架注入（`scripting.executeScript`，单 frame、ISOLATED）
- [ ] 调用 `chrome.scripting.executeScript({target:{tabId, frameIds:[0]}, files:["lib/extract.js","content.js"], world:"ISOLATED"})`，取 `results[0].result`
  - **目标**：`EX-E-08` 的唯一可靠表达；`files` 数组顺序 = 执行顺序（先定义 `lib` 再执行 `content`）。
  - **文件**：`apps/extension/sw.js`。
  - **落地要点**：注入异常 → `N-03`；异常文本可判定为 `file://` 未授权 → `N-04`；**不做二次尝试**（`EX-D-19`）。
  - **验收 `[本机]`**：
    ```bash
    grep -c "frameIds:\[0\]\|frameIds: \[0\]" apps/extension/sw.js
    grep -c "ISOLATED" apps/extension/sw.js
    grep -c "lib/extract.js" apps/extension/sw.js
    grep -c "catch" apps/extension/sw.js
    ```
    → 四项各 ≥1；`N-03`/`N-04` 引用存在（`grep -c "N-03\|N-04"` ≥1）。
  - **条款**：`EX-E-08`、`EX-E-09`、`EX-A-03`、`EX-A-05`；design EX-D-09、I-2。
  - **回滚**：仅回退该段。

### 6.4 四类预检前置（通道/token/载荷/体积）
- [ ] 在 `fetch` 之前串行判定：通道就绪、token 存在、`url`/`html` 非空、`bytes ≤ 5_242_880`；任一不通过 → 返回 `failed` + 对应 `N-01/N-06/N-08`，**不发请求**
  - **目标**：`EX-E-27` 的「未过不发」与 `EX-E-25` 的「本地拦截」单点化。
  - **文件**：`apps/extension/sw.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "5242880\|5_242_880\|tooLarge" apps/extension/sw.js
    grep -n "fetch(" apps/extension/sw.js
    grep -c "N-06\|N-08\|N-01" apps/extension/sw.js
    ```
    → 体积判定 ≥1；`fetch(` **恰 1 处**（唯一投递点）；提示引用 ≥1。
  - **条款**：`EX-E-25`、`EX-E-27`、`EX-E-19`、`EX-A-05`、`EX-A-06`；design §2.1.3.1。
  - **回滚**：仅回退该段。

### 6.5 单次 POST（`127.0.0.1` + 头 + `omit`/`error` + 12 s）
- [ ] 构造 `POST http://127.0.0.1:${port}/ingest`；头 `Content-Type: application/json; charset=utf-8`、`X-Ingest-Token`；`credentials:"omit"`、`redirect:"error"`、`signal: AbortSignal.timeout(12000)`
  - **目标**：`EX-E-21`（三段式 URL）、`EX-E-23`（token 只在头）、`EX-E-24`、`EX-E-28`（无 Cookie/不伪造头/不跟随重定向）。
  - **文件**：`apps/extension/sw.js`。
  - **落地要点**：**不写** `Origin`/`Host`/`Referer`/`Cookie`；不设 `User-Agent`；不写 `mode`/`cache` 以外的自定义项。
  - **验收 `[本机]`**：
    ```bash
    grep -n '127.0.0.1' apps/extension/sw.js
    grep -c "X-Ingest-Token" apps/extension/sw.js
    grep -c "application/json" apps/extension/sw.js
    grep -c "credentials" apps/extension/sw.js
    grep -c "redirect" apps/extension/sw.js
    grep -c "AbortSignal.timeout" apps/extension/sw.js
    grep -rn "Origin\s*:" apps/extension | wc -l
    grep -rn "Cookie\|Referer\|User-Agent" apps/extension | wc -l
    ```
    → URL 行含 `http://127.0.0.1:${port}/ingest` 形态；头各 1；`credentials:"omit"` 1；`redirect:"error"` 1；`AbortSignal.timeout(12000)` 1；`Origin:` **0**；Cookie/Referer/UA **0**。
  - **条款**：`EX-E-20`、`EX-E-21`、`EX-E-23`、`EX-E-24`、`EX-E-28`、`EX-E-39`、`EX-A-04`、`EX-A-06`；design EX-D-16/18、I-5。
  - **回滚**：仅回退该段。

### 6.6 结果映射（202 精确判定 + 封闭拒绝码）
- [ ] `res.status === 202` **且** `JSON.parse(await res.text()).code === "ingest.accepted"` 才判 `success`；其余按 §7.3 表映射（`401→N-02`、`403→N-10`、`408/429/431→N-11`、`413→N-08`、`415/400/5xx/3xx→N-09`、`TypeError→N-02`、超时→`N-12`）
  - **目标**：`EX-E-38` 的唯一成功口径；`EX-E-36` 的封闭映射；`200`/`204` 一律失败。
  - **文件**：`apps/extension/sw.js`。
  - **验收 `[本机]`**：
    ```bash
    grep -c "202" apps/extension/sw.js
    grep -c "ingest.accepted" apps/extension/sw.js
    grep -cE "N-0[0-9]|N-1[0-2]" apps/extension/sw.js
    grep -c "JSON.parse" apps/extension/sw.js
    ```
    → `202` ≥1；`ingest.accepted` **1**；`N-xx` 引用覆盖成功 + 各失败类；`JSON.parse` **1**（解析失败即判失败）。
  - **条款**：`EX-E-35`、`EX-E-36`、`EX-E-38`、`EX-A-06`、`EX-A-07`；design EX-D-15/17、§2.2.2 映射表。
  - **回滚**：仅回退该段。

### 6.7 零重试与零定时器
- [ ] 复核任何失败路径都**不**调用 `setTimeout`/`setInterval`、不刷新 token、不退避；重试只能由用户重新点击
  - **目标**：`EX-E-37` 的「请求计数恒 1」在静态层可证（`EX-A-06`）。
  - **文件**：无（只读；若发现则回 6.1–6.6 修正）。
  - **验收 `[本机]`**：
    ```bash
    grep -rn "setTimeout\|setInterval\|retry\|backoff" apps/extension | wc -l
    grep -c "fetch(" apps/extension/sw.js
    grep -rc "fetch(" apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.js
    ```
    → 定时器/重试字样 **0**；SW 的 `fetch(` **1**；其余三个文件 `fetch(` 均为 **0**（全仓投递点唯一）。
  - **条款**：`EX-E-26`、`EX-E-37`、`EX-A-06`；design EX-D-21、§2.1.3.5。
  - **回滚**：无（只读）。

### 6.8 复用 `lib` 与行数/边界复核（`importScripts`，≤62）
- [ ] 在文件首行 `importScripts("lib/extract.js")`；复核 SW 不做 DOM 清洗、不渲染 UI、不使用 `local`/`sync`
  - **目标**：`EX-D-01` 的「一处判定、两处复用」；`EX-D-25` 的单文件预算。
  - **文件**：`apps/extension/sw.js`。
  - **验收 `[本机]`**：
    ```bash
    node --check apps/extension/sw.js; echo "check_exit=$?"
    wc -l < apps/extension/sw.js
    grep -c "importScripts" apps/extension/sw.js
    grep -rn "storage.local\|storage.sync\|indexedDB\|document.cookie" apps/extension | wc -l
    grep -rn "console\." apps/extension | wc -l
    grep -c "本文件不做" apps/extension/sw.js
    cat apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.js | wc -l
    python3 -B scripts/check_repo_hygiene.py | grep -E "I-3|SUMMARY"
    ```
    → `check_exit=0`；行数 **≤62**；`importScripts` **1**；`local|sync|indexedDB|cookie` **0**；`console.` **0**；`本文件不做` **1**；JS 合计 **≤200**（预算 182）；`I-3=19 / I-3b=4 / I-3c=0`、`SUMMARY passed=8 failed=0`。
  - **条款**：`EX-E-30`、`EX-E-31`、`EX-E-44`、`EX-A-12`；design EX-D-01/25、§2.1.2 职责表。
  - **回滚**：仅回退 `importScripts` 行；其余段不变。

---

## 7. 端到端 RT-01（`EX-E-40…EX-E-42`、`EX-A-08`、`EX-U-03`=A、`EX-U-05`=C）

**目标**：证明「夹具页 → 扩展提取 → 投递 → 宿主 `sc-parser` 解析」的**块序列 `sha256` 与金标 10/10 相等**，并留下 6 列证据。**本组全部为手工/仓外执行，沙箱不可代跑。**
**组内依赖**：7.1 → 7.2 → 7.3 → 7.4 → 7.5 → 7.6 → 7.7 → 7.8 → 7.9。
**组外前置**：6.8（`sw.js` 可投递）、2.6（扩展已装载且 ID 已知）。
**组级验收**：`EX-A-08` 判据 = 10 页 `sha256` **10/10** 相等 + `script_leak=0` + 6 列证据齐全。任一不满足即「未成立」，**不得**用「服务端 202」替代。
**组级回滚**：删 `/tmp/sc-smoke`（仓外）；停静态服务；仓内无改动可回滚。

### 7.1 `apps/extension/README.md`（装载步骤 / 冒烟步骤 / 一次性 token 说明）
- [ ] 写 `apps/extension/README.md`（≤ **22** 行，不计入 200）：装载三步、冒烟七步、一次性 token 说明、证据表列名模板、单行「本文件不做」
  - **目标**：让「目录可直接装载」（`EX-E-07`）与「一次 token 一次收录」（`EX-Q-01`=A 的固有成本）在交付物内自解释；不含任何密钥与 token 值。
  - **文件**：`apps/extension/README.md`（≤ **22** 行，不计入 200）。
  - **落地要点**：① 装载：`chrome://extensions` → 开发者模式 → 加载已解压 → 选 `apps/extension/`；② 冒烟：静态服务 + 填 `bound_port` + 填 token + 点收录 + 看 `N-00`；③ 明写「**一次 token 一次收录**，第 2 页必须重新获取」；④ 证据表列名（页面/浏览器版本/扩展 ID/服务端口/静态端口/字节数/sha256）；⑤ 「本文件不做：不含密钥、不承诺未验证行为、不给构建步骤」。
  - **验收 `[本机]`**：
    ```bash
    wc -l < apps/extension/README.md
    grep -c "本文件不做" apps/extension/README.md
    grep -c "一次 token" apps/extension/README.md
    grep -rn "/Users/\|/home/" apps/extension/README.md | wc -l
    grep -rn "PRIVATE KEY\|X-Ingest-Token: " apps/extension/README.md | wc -l
    ```
    → 行数 **≤22**；`本文件不做` **1**；`一次 token` **≥1**；绝对路径 **0**；私钥/完整 token **0**。
  - **条款**：`EX-E-07`、`EX-E-42`、§5.4-1、`EX-Q-01`=A、`EX-U-06`=A；design §2.5.3、R-01/R-05。
  - **回滚**：删除该文件。

### 7.2 仓外宿主冒烟替身（`/tmp/sc-smoke`，`EX-U-03`=A）
- [ ] 在**仓库外**建临时 crate：`cargo new --bin /tmp/sc-smoke`，`path` 依赖 `sc-ingest`（可选 `sc-parser`），实现「bootstrap → 打印端口 + token 存在性 → 等载荷 → `take_payload` → 打印 sha256」
  - **目标**：不修改 `crates/**` 即取得 `EX-A-08` 的载荷消费能力；**不降判据**（`EX-U-03` 的 B/C 均被否决）。
  - **文件**：`/tmp/sc-smoke/`（**仓外，不入仓**）。
  - **落地要点**：
    1. `IngestConfig{ origin_allowlist: vec!["chrome-extension://<2.4 的 ID>".into()], ..Default::default() }`；**打印 `bound_port`，只打印 `token_delivered=true`，绝不打印 token 值**；
    2. 循环 `server.stats().received` 增 1 时 `take_payload()`；单次消费即退出（一次性）；
    3. 若启用 `sc-parser`：`pipeline::parse(&ParseRequest{ html_bytes: payload.html.as_bytes(), .. })` → `ParseDocument.blocks`；
    4. 指纹按 **D-6** 自行实现：`Block` 字段扁平化 + 块间 `0x1d` + sha256（与 `crates/sc-parser/tests/support/fixture.rs:58` 同规则）；
    5. **不得**把替身放进 `crates/` 或 `apps/`（会触发门禁与越界）。
  - **验收 `[仓外]`**：
    ```bash
    cd /tmp/sc-smoke && cargo build --offline 2>&1 | tail -3
    cd /tmp/sc-smoke && cargo run --offline   # 另一终端
    ls crates/sc-ingest/examples 2>/dev/null | wc -l    # 期望 0（未越界）
    ```
    → `cargo build` exit 0；运行输出含 `bound_port=<5 位数字>` 与 `token_delivered=true`；第二项 `0`。
  - **条款**：`EX-A-08`、`EX-G-01`、`EX-U-03`=A；design §2.5.3 步骤 1、C-5。
  - **回滚**：`rm -rf /tmp/sc-smoke`（用户执行）；仓内零影响。

### 7.3 静态夹具服务（`static_port`，与 `bound_port` 分开记录）
- [ ] 起本地静态服务暴露 `fixtures/web/`（建议 `18080`），并验证 10 页可访问
  - **目标**：`EX-G-04`——扩展不能读 `file://`，夹具必须走 `http://127.0.0.1:<static_port>/`；两端口**不是同一个**。
  - **文件**：无（外部进程）。
  - **验收 `[本机]`**：
    ```bash
    python3 -m http.server 18080 --bind 127.0.0.1 --directory fixtures/web &
    for p in news_portal tech_blog docs_site wiki_entry media_column forum_qna product_page indie_blog gov_notice wechat_long; do
      printf "%s " "$p"; curl -s -o /dev/null -w "%{http_code}\n" "http://127.0.0.1:18080/$p.html"
    done
    ```
    → 10 行全 `200`；**不得**用 `file://` 打开夹具。
  - **条款**：`EX-E-40`、`EX-G-04`；design §2.5.2。
  - **回滚**：`kill %1` 停服务（用户执行）。

### 7.4 扩展装载与 ID 核对（复用 2.6 的浏览器配置）
- [ ] 确认扩展 ID 与 `manifest.key` 推导值一致，且 T-11 白名单已注入该 ID
  - **目标**：`EX-E-20` 的 `Origin` 可复现；ID 不一致会直接导致 7.5 全程 403。
  - **文件**：无。
  - **验收 `[手工]`**：`chrome://extensions` 显示 ID == 2.4 推导 ID（32 字符全等）；替身输出中 `origin_allowlist_contains_id=true`。
  - **条款**：`EX-E-20`、`EX-G-02`、`EX-A-08`；design §2.5.3 步骤 4。
  - **回滚**：无。

### 7.5 10 页手工冒烟（基线，`EX-Q-11`=A）
- [ ] 逐页执行：打开夹具页 → 点扩展图标 → 填 `bound_port` + token → 提交 → 看「就绪」→ 点「收录当前页」→ 看 `success` + `N-00` → 替身输出 `sha256`
  - **目标**：取得 10 行「页面 / 实测 sha256 / 期望 sha256 / 是否相等」；**每页必须重新填 token**（一次性语义）。
  - **文件**：无（证据写进组 9 的 `report.md`）。
  - **执行要点**：`N-02`（连接已失效）属**正常**重填提示，不是缺陷；`N-08` 说明该页超 5 MiB（本套夹具 2.7–3.2 KB，预期不触发）。
  - **验收 `[手工]`**：
    ```bash
    grep -c '"expected_block_sha256": "[0-9a-f]\{64\}"' fixtures/web/expected/*.json | awk -F: '{s+=$2} END {print "golden_sha256_fields="s}'
    ```
    → `golden_sha256_fields=10`（金标完整性预检）；10 页实测表 10 行齐全。
  - **条款**：`EX-E-40`、`EX-E-41`、`EX-A-08`、`EX-Q-11`=A、`EX-G-03`；design §2.5.3、R-01。
  - **回滚**：已消耗的 token 不可回滚（一次性），但**不落库、不入队**（design §2.7.2）。

### 7.6 `--headless=new` 降级验证（**不计入 RT-01**）
- [ ] 用无头模式只验证「清单可解析 + SW 可启动 + 无清单级错误」，并在报告中显式写「headless 不可行（缺用户手势）」
  - **目标**：`EX-G-03` 的诚实登记；防止把降级验证写成「增强未通过」或「RT-01 通过」。
  - **文件**：无。
  - **验收 `[手工]`**：
    ```bash
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --headless=new --disable-gpu --load-extension=apps/extension --dump-dom about:blank >/tmp/sc-headless.html 2>/tmp/sc-headless.err; echo "exit=$?"
    grep -c "Failed to load extension\|Manifest" /tmp/sc-headless.err
    ```
    → `exit=0`；错误文件命中 **0**（或仅无害告警，逐行登记）。**不得**据此判 `EX-A-08`。
  - **条款**：`EX-G-03`、`EX-A-08`；design D-5、§2.5.4。
  - **回滚**：删 `/tmp/sc-headless.*`。

### 7.7 `OPTIONS` 预检实测（稳定版 + 前一版，`EX-Q-12`=A）
- [ ] 在两个浏览器版本各做 1 次真实投递，用 DevTools Network 或 `--enable-logging=stderr` 判定**是否出现 `OPTIONS`**
  - **目标**：`EX-G-09` 的唯一取证；若触发预检，T-11 返回 **405**，投递会稳定失败 → 按 **`EX-U-05`=C** 记「未成立」并回表。
  - **文件**：无。
  - **验收 `[手工]`**：
    1. 记录浏览器名 + 完整版本（两版）；
    2. 录包过滤 `OPTIONS` → 计数 **0** 或 **≥1**；
    3. 若 `≥1`：记录 `405` 与 `ingest.method_not_allowed`，`EX-A-08` 记「未成立」，在报告登记；
    4. 记录是否有 Local Network Access 授权弹窗。
  - **条款**：`EX-Q-12`=A、`EX-U-05`=C、`EX-G-09`、`EX-A-08`；design §2.5.5、R-04。
  - **回滚**：无。

### 7.8 `sha256` 10/10 与 `script_leak=0`
- [ ] 把 7.5 的 10 行实测值与 `fixtures/web/expected/<name>.json` 的 `expected_block_sha256` 逐行比对；另测一次 `script_leak`
  - **目标**：`EX-E-41` 的判据完全落在**块序列 sha256**（不比对字节 sha256）；`script_leak` 必须给**实测计数**，不得只给推理。
  - **文件**：无。
  - **验收 `[手工]`**：
    ```bash
    python3 -c '
import json,glob,os
for f in sorted(glob.glob("fixtures/web/expected/*.json")):
    d=json.load(open(f)); print(os.path.basename(f), d["expected_block_sha256"])'
    ```
    → 10 行期望值（打印用）；与实测表逐行比对相等数 = **10**。
    若不等：按 `spec` §6.6.3-3 定位**差异节点路径**，记录「语义等价但文本不同」的位置，**不得**归因解析器。
  - **条款**：`EX-E-41`、`EX-E-16`、`EX-A-08`；design §2.5.6、R-09。
  - **回滚**：无（只读比对）。

### 7.9 证据表 6 列（`EX-E-42`）
- [ ] 生成 10 行证据表：`页面 / 浏览器名+版本 / 扩展 ID / bound_port / static_port / 字节数 / 实测 sha256 / 是否相等 / 是否出现 OPTIONS`
  - **目标**：`EX-E-42` 的「缺任一项即视为未取证」；表中**不得**出现 token 值。
  - **文件**：无（内容进组 9 的 `report.md`）。
  - **验收 `[手工]`**：逐列检查无空格；`token` 字样在表中命中 **0**；行数 **10**。
  - **条款**：`EX-E-42`、`EX-E-31`、`EX-A-08`；design §2.5.3 步骤 10。
  - **回滚**：无。

---

## 8. 验收取证 `EX-A-01…EX-A-12`（命令 + 判据 + 计数）

**目标**：把 12 个验收项逐条转成「命令 + 退出码 + 计数」，并把**未验证项**显式标注。**本组只取证、不改交付文件。**
**组内依赖**：8.1…8.12 可并行（除 8.8 依赖组 7）；8.12 需全部文件就位。
**组外前置**：组 1–7 完成。
**组级验收**：12 行验收结论表齐全（每行含命令、期望、实测、结论），未通过项必须有原因。
**组级回滚**：无（只读）；若某项失败，回到对应组修正后重跑该行。

### 8.1 `EX-A-01` 条款计数与编号自洽
- [ ] 四行计数 + 正文/附录差集
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    grep -cE '^\| EX-E-' docs/specs/sc_extension/spec.md   # 44
    grep -c '^| EX-A-' docs/specs/sc_extension/spec.md      # 12
    grep -c '^| EX-Q-' docs/specs/sc_extension/spec.md      # 12
    grep -c '^| EX-G-' docs/specs/sc_extension/spec.md      # 10
    grep -oE 'EX-E-[0-9]{2}' docs/specs/sc_extension/spec.md | sort -u | wc -l   # 44
    ```
    → `44 / 12 / 12 / 10`；唯一编号数 **44**（差集为空）。
  - **条款**：`EX-A-01`；`spec` 附录 A/D。

### 8.2 `EX-A-02` 清单与无远程代码
- [ ] `MANIFEST` + 字段断言 + 远程代码检索
  - **验收 `[本机]`**：`python3 -m json.tool apps/extension/manifest.json >/dev/null`（exit 0）；2.3 的 `node -e`（`forbidden_permissions=0`、`bad_host=0`）；`grep -rn "unsafe-eval\|eval(\|new Function" apps/extension | wc -l` → `0`；MV2 字段 `0`。
  - **条款**：`EX-E-01`、`EX-E-02`、`EX-E-04`、`EX-E-05`、`EX-E-07`、`EX-A-02`。

### 8.3 `EX-A-03` 清洗与载荷（离线 + 逐页）
- [ ] `UNITJS` + 10 页提取对比（`must_exclude` 5/5、`figcaption`/`byline`/`published_time` 保留）
  - **验收 `[本机·需Node]`**：`node --test apps/extension/test/*.test.mjs` → `# pass ≥20`、`# fail 0`、exit 0；删除类型集合 ⊆ `{script,style,noscript,template,comment}`（单测断言）；`must_exclude` 命中 **5/5**。
  - **条款**：`EX-E-13…EX-E-17`、`EX-E-43`、`EX-A-03`。

### 8.4 `EX-A-04` 请求形态录包
- [ ] 一次真实投递的录包逐项断言
  - **验收 `[手工]`**：方法 `POST`；路径 `/ingest`；`Origin: chrome-extension://<id>`（**非页面源**）；`X-Ingest-Token` 仅出现在头（URL/body/Cookie 命中 **0**）；`Content-Type: application/json; charset=utf-8`；体键集合 = `{url, html}`；无 `Cookie`。
  - **条款**：`EX-E-18`、`EX-E-20…EX-E-24`、`EX-E-28`、`EX-A-04`。

### 8.5 `EX-A-05` 安全用例组
- [ ] token 不出现在 console/弹窗文本/URL/`storage.local`；投递后存储键不存在；无通道/5 类非法端口/`file://` 均 **0 请求**
  - **验收 `[本机+手工]`**：
    ```bash
    grep -rn "console\." apps/extension | wc -l                 # 0
    grep -rn "storage.local\|storage.sync" apps/extension | wc -l  # 0
    grep -c 'type="password"' apps/extension/popup.html         # ≥1
    ```
    + 手工 8 次点击（无通道 / 端口 `0`/`80`/`65536`/`abc`/空 / `file://` 页 / 重复点击）记录 `received` 增量（期望 `0/0/0/0/0/0/0/1`）。
  - **条款**：`EX-E-09`、`EX-E-19`、`EX-E-26`、`EX-E-29…EX-E-34`、`EX-A-05`。

### 8.6 `EX-A-06` 失败用例组（12 类）
- [ ] 401/403/408/413/415/429/431/400/500/3xx/网络错误/超时 各 1 次
  - **验收 `[手工]`**：12 行「场景 / 请求数（恒 1，除本地预检 0）/ 提示编号」；`200 + 空体` → 失败；`202 + ingest.accepted` → 成功；超时在 **12 s** 中止；源码中 `setTimeout|setInterval` **0**。
  - **条款**：`EX-E-25`、`EX-E-28`、`EX-E-32`、`EX-E-37…EX-E-39`、`EX-A-06`。

### 8.7 `EX-A-07` 提示映射组
- [ ] 6 状态互斥 + §7.3 每行 ≥1 命中 + 文案无 `undefined`/`[object Object]`
  - **验收 `[本机+手工]`**：状态序列每次只 1 个终态；`N-00…N-12` 逐行命中表；`grep -rn "undefined\|\[object Object\]" apps/extension | wc -l` → **0**；失败文案含下一步。
  - **条款**：`EX-E-35`、`EX-E-36`、`EX-A-07`。

### 8.8 `EX-A-08` 端到端 RT-01（依赖组 7）
- [ ] 汇总 7.5/7.7/7.8/7.9 的结论
  - **验收 `[手工]`**：10 页 `sha256` **10/10**；`script_leak=0`；证据 6 列齐全；两版浏览器 `OPTIONS` 结论已记。缺任一 → **「未成立」**。
  - **条款**：`EX-E-40…EX-E-42`、`EX-A-08`、`EX-G-01`/`G-03`/`G-04`/`G-09`。

### 8.9 `EX-A-09` 权限最小性与无自动抓取
- [ ] 清单检索 + 「打开 10 页不点击」计数
  - **验收 `[本机+手工]`**：`grep -n "<all_urls>\|tabs\|history\|cookies\|webRequest" apps/extension/manifest.json | wc -l` → **0**（`activeTab` 不算 `tabs`）；`grep -rn "tabs.onUpdated\|webNavigation\|chrome.alarms" apps/extension | wc -l` → **0**；打开 10 页后替身 `received` = **0**。
  - **条款**：`EX-E-02`、`EX-E-03`、`EX-E-05`、`EX-A-09`。

### 8.10 `EX-A-10` 语言位置唯一与非成员
- [ ] 全仓分层扫描 + `MEMBERS` + URL 字面量
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/check_repo_hygiene.py | tail -6
    grep -rn -e "http://" -e "https://" apps/extension | grep -v "127.0.0.1" | wc -l   # 0
    find . \( -path ./target -o -path ./.codeartsdoer -o -path ./.arts -o -path ./.git \) -prune -o \( -name "*.js" -o -name "package.json" \) -print | grep -v "^./apps/extension/" | wc -l   # 0
    cargo metadata --no-deps --offline --format-version 1 | python3 -c 'import json,sys;print(len(json.load(sys.stdin)["packages"]))'   # 9
    ls apps/extension/package.json 2>/dev/null | wc -l   # 0
    ```
    → 非 `127.0.0.1` URL **0**；`apps/extension` 之外的 JS/`package.json` **0**（`.codeartsdoer/package.json` 与 `.arts` 属既有排除项，扫描命令须用 `-path` 排除）；成员 **9**；扩展内 `package.json` **不存在**。
  - **条款**：`EX-E-06`、`EX-E-44`、`EX-A-10`、`EX-Q-09`=A、附录 B-1。

### 8.11 `EX-A-11` 门禁例外登记
- [ ] `HYGIENE` + `DEPS` + I-3 拆分行
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/check_repo_hygiene.py | grep -E "文件类型|禁止产物|I-3|SUMMARY"
    python3 -B scripts/verify_deps.py | tail -2
    python3 -B scripts/check_ci_contract.py | tail -1
    python3 -B scripts/check_placeholders.py | tail -1
    ```
    → `violations=0`、`hits=0`、`I-3=19`、`I-3b=4`、`I-3c=0`、`passed=8`；`unlisted=0 stale=0`、`CONTRACT_SHA256` 与 H-4 相同；`passed=7`；exit 0。
  - **条款**：`EX-A-11`、`EX-E-44`、附录 B-2/B-3/B-4、`EX-U-09`=A（**不回写** `workspace_skeleton/spec.md:559`）。

### 8.12 `EX-A-12` 行数、职责注释与静态质量
- [ ] `LINES` + `JSLINES` + 职责注释命中 + `cargo fmt`/`clippy`（若替身触及 Rust，仅在 `/tmp` 内跑）
  - **验收 `[本机]`**：
    ```bash
    wc -l apps/extension/manifest.json apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.html apps/extension/popup.js
    cat apps/extension/sw.js apps/extension/lib/extract.js apps/extension/content.js apps/extension/popup.js | wc -l    # ≤200
    grep -rn "本文件不做" apps/extension | wc -l    # ≥4（4 个 JS）
    node --check apps/extension/sw.js && node --check apps/extension/lib/extract.js && node --check apps/extension/content.js && node --check apps/extension/popup.js; echo "syntax_exit=$?"
    cd /tmp/sc-smoke && cargo fmt -- --check && cargo clippy --offline -- -D warnings 2>&1 | tail -2
    ```
    → 各文件 ≤ 34/62/78/12/28/30；JS 合计 **≤200**；`本文件不做` **≥4**；`syntax_exit=0`；仓外替身 `fmt`/`clippy` exit 0（**仓内 Rust 零改动**，故 `cargo fmt --all -- --check` 亦应 exit 0，可加跑一次作交叉证据）。
  - **条款**：`EX-E-44`、`EX-A-12`、`EX-G-06`、`EX-U-01`=A、`EX-U-02`=A。

---

## 9. 回填、镜像与总回滚

**目标**：把组 8 的实测结论落成 `report.md`，把 T-12 状态回填到 `docs/todo.md` 第 62 行，建立镜像并核对一致性，最后给出总回滚表。
**组内依赖**：9.1 → 9.2 → 9.3 → 9.4；9.5–9.8 为核对项。
**组外前置**：组 8 全部有结论（含「未成立」项）。
**组级验收**：`report.md` 存在且 12 行验收表齐全；`todo.md` 仅 1 行变化；镜像 3 文件 `cmp` 一致；总回滚表可执行。
**组级回滚**：删 `report.md`；`git restore -- docs/todo.md`；删镜像目录。

### 9.1 新建 `docs/specs/sc_extension/report.md`
- [ ] 写验收报告：12 行 `EX-A` 结论表、组 7 的 10 行 sha256 表、`EX-U-05`/`EX-G-09` 的 OPTIONS 结论、**未验证项清单**
  - **目标**：证据可复核、未执行项显式标注；**不得**出现「已通过」而无可复核命令的行。
  - **文件**：`docs/specs/sc_extension/report.md`（新建）。
  - **验收 `[本机]`**：
    ```bash
    grep -c "^| EX-A-" docs/specs/sc_extension/report.md    # 12
    grep -c "未成立\|未验证\|未执行" docs/specs/sc_extension/report.md   # ≥3
    grep -c "PRIVATE KEY\|X-Ingest-Token: [A-Za-z0-9_-]\{43\}" docs/specs/sc_extension/report.md   # 0
    ```
    → 12 行；未验证标注 ≥3；无密钥/完整 token 泄露。
  - **条款**：`EX-E-42`、`EX-A-08`、`spec` §8.3-4/-5。
  - **回滚**：删除该文件。

### 9.2 回填 `docs/todo.md` 第 62 行（T-12 单行）
- [ ] 仅改 T-12 一行的状态与进度；不触碰 T-11/T-13 及其它行
  - **目标**：让 `todo.md` 与证据一致；**未通过或未验证时不得标「完成」**（`spec` §8.3-3）。
  - **文件**：`docs/todo.md`（第 **62** 行）。
  - **改法与判据**：
    | 结论 | 状态列 | 进度列 |
    | --- | --- | --- |
    | `EX-A-02…A-07`、`A-09…A-12` 通过且 `A-08` 成立 | `完成` | `[■■■■■■■■■■] 100%` |
    | `EX-A-08` 未成立（缺替身/缺浏览器/sha256 不等） | `进行中` | `[■■■■■■■■■□] 95%` |
    | 任一门禁项未过 | `进行中` | 按实际上限（≤ 90%） |
  - **验收 `[本机]`**：
    ```bash
    git diff --stat -- docs/todo.md    # 1 file changed, 1 insertion(+), 1 deletion(-)
    sed -n '62p' docs/todo.md
    ```
    → 仅 1 行增删；第 62 行为新值。
  - **条款**：`docs/todo.md` 第 62 行、`EX-G-08`（不新增 RT 编号）；design §2.9 不动清单的**执行期例外**。
  - **回滚**：`git restore -- docs/todo.md`。

### 9.3 建立 `.codeartsdoer/specs/sc_extension/` 镜像
- [ ] 复制 `spec.md`、`design.md`、`tasks.md` 三个文件（与本文件最终版一致），不做任何改写
  - **目标**：延续 H-15 的镜像惯例（`sc_parser` 等 5 套均逐字节一致）；`.codeartsdoer` 属 `SCAN_EXCLUDED_DIRS`，不影响门禁。
  - **文件**：`.codeartsdoer/specs/sc_extension/{spec,design,tasks}.md`（新建目录 + 3 文件）。
  - **验收 `[本机]`**：
    ```bash
    mkdir -p .codeartsdoer/specs/sc_extension
    cp docs/specs/sc_extension/spec.md docs/specs/sc_extension/design.md docs/specs/sc_extension/tasks.md .codeartsdoer/specs/sc_extension/
    for f in spec.md design.md tasks.md; do cmp "docs/specs/sc_extension/$f" ".codeartsdoer/specs/sc_extension/$f" && echo "$f identical"; done
    python3 -B scripts/check_repo_hygiene.py | tail -1
    ```
    → 3 行 `identical`；`SUMMARY passed=8 failed=0`（镜像被排除）。
  - **条款**：H-15；`EX-A-11` 的可复现性。
  - **回滚**：删 `.codeartsdoer/specs/sc_extension/`。

### 9.4 `report.md` 与镜像的最终一致性
- [ ] 镜像后若 `report.md` 也纳入镜像范围，需决策：`report.md` **不入镜像**（H-15 的 5 套均只有 spec/design/tasks）
  - **目标**：避免镜像出现「只有部分 feature 有 report」的不一致。
  - **验收 `[本机]`**：`ls .codeartsdoer/specs/sc_extension/` → 恰 **3** 个文件；`ls docs/specs/sc_extension/` → **4** 个文件（含 `report.md`）。
  - **条款**：H-15；`docs/specs/sc_ingest/`（4 文件、0 镜像）作为反例登记。
  - **回滚**：无。

### 9.5 交叉核对：未改上游与未越界
- [ ] `git status` + `git diff --stat` 核对「只改允许集合」
  - **验收 `[本机]`**：
    ```bash
    git status --short
    git diff --stat
    git status --short -- crates/ Cargo.toml Cargo.lock deny.toml justfile .github/ fixtures/ | wc -l   # 0
    ```
    → 改动仅：`apps/extension/**`（新增）、`scripts/{scverify/contracts.py,check_repo_hygiene.py,tests/test_repo_hygiene.py}`、`docs/specs/sc_extension/{report.md,tasks.md}`、`docs/todo.md`（1 行）、`.codeartsdoer/specs/sc_extension/**`；`crates/`/`Cargo.*`/`deny.toml`/`justfile`/`.github/`/`fixtures/` **0 处改动**。
  - **条款**：`spec` 隔离声明 §12、`EX-E-44`；design §2.9 不动清单。

### 9.6 复跑 `just verify-all`（终局）
- [ ] 全仓 5 步门禁一次跑完
  - **验收 `[本机]`**：
    ```bash
    just verify-all; echo "verify_all_exit=$?"
    ```
    → 5 步全绿、`verify_all_exit=0`。
  - **条款**：`EX-A-11`、`EX-E-44`；justfile `verify-all`（H-16）。
  - **回滚**：无（只读）。

### 9.7 总回滚表（写入 `report.md` 的「回滚」节）
- [ ] 固化 5 级回滚顺序与验证命令
  - **目标**：任何一级都可独立执行且可验证。
  - **表**：
    | 级 | 动作 | 验证 |
    | --- | --- | --- |
    | 1 | 删 `apps/extension/**` | `HYGIENE` 回到 `files=190 violations=0`（本组 2 起的文件消失） |
    | 2 | 还原 `scripts/tests/test_repo_hygiene.py` | `UNITPY` 回到 39 tests |
    | 3 | 还原 `scripts/check_repo_hygiene.py` 三处 | `HYGIENE` 仍绿；`ui/bridge/bridge.js` 仍红 |
    | 4 | 还原 `scripts/scverify/contracts.py` 4 常量 | `grep -c EXTENSION_PATH_PREFIX` = 0 |
    | 5 | 还原 `docs/todo.md`、删 `report.md`、删镜像 | `git diff --stat` 为空；`.codeartsdoer/specs/sc_extension` 不存在 |
  - **顺序要求**：1 与 3/4 **必须成对**——只还原脚本而保留目录会立刻回到「L5 必红 + `.js` 必命中」的初始态（预期行为，非回滚失败，design §2.4.2 注）。
  - **条款**：design §2.4.2 / §2.7.2。

### 9.8 收尾自检（本清单的产出边界）
- [ ] 核对「本清单只写了 `tasks.md`」这一事实，并核对全文无「已通过」表述
  - **验收 `[本机]`**：
    ```bash
    git status --short -- docs/specs/sc_extension/
    grep -c "已通过\|已验证" docs/specs/sc_extension/tasks.md   # 仅允许出现在「不得写成」语境，需逐行人工确认
    grep -c "^- \[ \]" docs/specs/sc_extension/tasks.md          # 69
    grep -cE "^### [1-9]+\.[0-9]+ " docs/specs/sc_extension/tasks.md   # 69
    grep -cE "^## [1-9]\. " docs/specs/sc_extension/tasks.md      # 9
    ```
    → 仅 `tasks.md` 为未跟踪/修改；「已通过」命中需人工确认均为否定语境；子任务 **69**；主任务 **9**（`## 0.` 为基线章，不计入主任务）。
  - **条款**：`spec` 附录 D、design §2.9。