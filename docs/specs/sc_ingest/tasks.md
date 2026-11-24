# 编码任务清单 · sc-ingest 本地接收服务（T-11）

> 版本 **v1.0** ｜ 日期 **2026-11-23** ｜ 状态：**待用户确认** ｜ 任务 **12 个主任务 / 62 个子任务**
> 上游需求：`docs/specs/sc_ingest/spec.md` **v0.3**（`wc -l` **1103**；`SI-E-01…44` / `SI-A-01…12` / `SI-Q-01…12` 全 A / `SI-G-01…11`；§2.3 第 113–124 行承载 `U-04`/`U-06`/`U-08`/`U-09` 四处口径增补）
> 上游方案：`docs/specs/sc_ingest/design.md` **v0.2**（`wc -l` **868**；`SI-D-01…24` / `U-01…13` 全决（`U-07`=A）/ `R-01…09` / `WP-1…7`；§2.1.2 的 **22 文件**清单与行数上限；§2.5.1 的 **38 条**未登记外部依赖；§2.6.1 的用例清单；§2.10 U 裁决定稿）
> 上游基线（**只读**）：`docs/specs/workspace_skeleton/{spec,design,tasks}.md`（T-06）· `docs/specs/sc_core_domain/spec.md`（T-07）· `docs/specs/sc_parser_docs/{spec,design,tasks}.md`（T-10）· `docs/todo.md` 第 61 行
> 编号规则：主任务递增（1→12），子任务 `主.子`，**只有两层**；一个子任务只改一处关注点，可单独验收、可单独回滚。**不新增任何验收编号体系**：只引用 `SI-E-*` / `SI-A-*` / `SI-D-*` / `SI-Q-*` / `SI-G-*` / `U-*` / `R-*` / `WP-*`。
> 计数不变量（**本清单不新增、不删除**）：新增 `.rs` **21**（`src` 12 新建 + `lib.rs` 1 改写；`tests` 9 新建）→ 全仓 `117 → 138`；`src` 上限合计 **≤2,240**、`tests` 上限合计 **≤1,980**、总计 **≤4,220**（design §2.1.2，`SI-D-20`）；`si_` 用例**不预填 N**，由 `cargo test -p sc-ingest -- --list | grep -c '^si_'` 在实现阶段填报。
> **本轮产出边界**：只写本文件；**未写** 任何 `.rs` / `Cargo.toml` / `Cargo.lock` / `scripts/**` / `docs/todo.md`；**未改** `spec.md` / `design.md` / `docs/specs/workspace_skeleton/**` / `docs/specs/sc_parser_docs/**` / `crates/**`；**未执行** `cargo test`。
> 状态口径：任务只用 `- [ ]`（未开始）/ `- [x]`（完成）。本文件落盘时**全部为 `[ ]`**；"完成"只在 12.x 的取证阶段按实测回填。**全文不声称任何用例通过。**

---

## 0. 基线、执行口径与写入边界

### 0.1 起始事实（2026-11-23；引用 design §0.1 的只读实测 + 本轮只读复核）

| # | 事实 | 值（实测/引用） | 等级 |
| --- | --- | --- | --- |
| H-1 | `crates/sc-ingest/Cargo.toml` 依赖 | `axum = "0.8.9"`、`sc-core = { workspace = true }`、`tokio = "1.45.1"`；**无** `[dev-dependencies]`/`[build-dependencies]`/`[features]` | 本轮只读复核 |
| H-2 | `crates/sc-ingest/src/lib.rs` | **3 行** `//!`（职责 / 组件 / "不做"）；`crates/sc-ingest/tests/` **不存在** | design F-03 |
| H-3 | `python3 -B scripts/verify_deps.py` | **红**：`packages=107 external=98 whitelisted=59 unlisted=38 stale=0`（`passed=8 failed=1`） | design F-05 |
| H-4 | `cargo metadata --offline --format-version 1` | 通过；`packages=107`；`axum 0.8.9`、`axum-core 0.5.6`、`tokio **1.54.1**`（声明 `1.45.1` 为 caret）、`serde 1.0.229`、`serde_json 1.0.154` | design F-06/F-07 |
| H-5 | `python3 -B scripts/check_repo_hygiene.py` | 绿：`passed=8 failed=0`、`files=169`、`I-1 rust_sources=99`、`check_crate_header → entries=9`、`check_skeleton_size → entries=9 checked=8` | design F-08 |
| H-6 | `python3 -B scripts/check_ci_contract.py` | 绿：`passed=7 failed=0` | design F-19（7 条断言，本轮 grep 核对：`check_ci_trigger`/`required_steps`/`skipped_steps`/`no_masking`/`cache_key`/`toolchain_pin`/`no_duplicate_logic`） |
| H-7 | `scripts/check_repo_hygiene.py:16-18` | `ENTRY_MAX_LINES = 15`；`SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core"}`（**含 `sc-ingest`**）；`BUSINESS_KEYWORDS` 7 类（含 `use `） | 本轮只读复核 |
| H-8 | `scripts/scverify/contracts.py:31,445-452` | `EXTERNAL_DEPENDENCY_WHITELIST` 元组，末条 `miniz_oxide`（`owner_task="T-10"`）；条目字段顺序 `name/version/license/owner_task/kind`；`EXPECTED_MEMBER_COUNT=9`、`EXPECTED_ALLOWED_EDGE_COUNT=21` | 本轮只读复核 |
| H-9 | `Cargo.toml` / `rust-toolchain.toml` | `rust-version="1.89"`、`edition="2024"`、`resolver="3"`；`[workspace.lints.clippy] unwrap_used="deny"`；toolchain `1.89.0` | design F-17 |
| H-10 | `tokio` 已启用 feature 集 | `default, libc, macros, mio, net, rt, socket2, sync, time, tokio-macros, windows-sys`；**不含 `rt-multi-thread`** → `#[tokio::test]` 只能 `current_thread` | design §1.2.5-4 |
| H-11 | `serde` feature | `default, std`；**不含 `derive`**；`serde_derive` 不在 `packages=107` 内 → 禁 `#[derive(Deserialize)]` | design §1.2.5-4 |
| H-12 | `axum 0.8.9` feature 面 | `default` 集**不含 `http2`**；`serve()` 的 `http2()` 分支仅在 `feature="http2"` 内 → HTTP/1-only | design F-09/F-10 |

**由 H-3 得出的硬口径**：`external=98` 是**列表**（`syn` 两个版本），唯一名 **97**；`59 + 38 = 97`。故补齐后目标为 `external=98 whitelisted=97 unlisted=0 stale=0`、`passed=9 failed=0`。`whitelisted` 是**条目数**（97）而非唯一名数，两者在本轮恰好相等。

**由 H-7/H-8 得出的顺序硬约束**：`lib.rs` 一旦出现 `use `（`BUSINESS_KEYWORDS`）或超 15 行，`check_skeleton_size` 立即红 → **移除 `SKELETON_PHASE_CRATES` 中的 `sc-ingest` 必须与 `lib.rs` 改写同提交**（`SI-D-22`、2.1 与 2.2 不得拆成两次提交）。

### 0.2 执行口径标记

| 标记 | 含义 | 典型命令 |
| --- | --- | --- |
| `[本机]` | 当前环境可直接取得真实退出码 | `cargo check/fmt/clippy/test/metadata/tree --offline`、`python3 -B scripts/*`、`grep`、`lsof`、`ps` |
| `[本机·耗时]` | 本机可跑但需长循环（1,000 次生成 / 1,000 次拒绝），超 120 s 记"未验证"转 CI | `cargo test -p sc-ingest si_limit_release_1000 -- --ignored` |
| `[仅 CI]` | 需 CI 缓存或 Linux 参考机 | `cargo test --workspace`、`just verify-all` |
| `[手工]` | 人工核对后留痕 | 22 文件行数逐个对照、`report` 证据等级分列 |
| `[未验证]` | 本轮/本机无法取证 | 真实插件 Origin、跨进程宿主联调、`cargo deny` 对非 SPDX 串的解析 |

五者不得互相顶替；`[未验证]` 不得写成"已验证/已通过"（`SI-E-44`）。

### 0.3 写入边界（产出阶段 vs 任务执行阶段）

| 对象 | 本清单**产出阶段** | 本清单**执行阶段**（组 1–12 允许改动） |
| --- | --- | --- |
| `docs/specs/sc_ingest/{spec,design}.md` | **不改** | **任何任务都不得改**（`SI-E-43`/`SI-E-44` 的隔离要求；冲突只在 0.4 登记） |
| `docs/specs/workspace_skeleton/**`、`docs/specs/sc_parser_docs/**`、`docs/specs/sc_core_domain/**` | **不改** | 不改 |
| `docs/todo.md` | **不改** | 本清单**不含**回填动作（12.8 只出证据表） |
| 根 `Cargo.toml`、`deny.toml`、`justfile`、`.github/**` | **不改** | **不改**（9 成员 / 21 边不变；`deny.toml` 不动见 `R-05`/`TC-2`） |
| `crates/sc-ingest/Cargo.toml` + `Cargo.lock` | **不改** | **默认不改**（H-1 已含 axum/tokio/sc-core）；仅在 1.2 实测版本与 design §2.5.1 不一致时，**与白名单同提交**更新（不新增 crate 名） |
| `scripts/scverify/contracts.py` | **不改** | **仅 1.2 / 1.3** 可改（38 条 + 1 条注释 + `serde_json` 的 `kind`） |
| `scripts/check_repo_hygiene.py` | **不改** | **仅 2.1** 可改（`SKELETON_PHASE_CRATES` 一个集合字面量） |
| `crates/sc-ingest/src/**` | **不改**（3 行 `lib.rs`） | 组 2 建骨架，组 3–10 填充（13 文件，合计 ≤2,240） |
| `crates/sc-ingest/tests/**` | **不改**（不存在） | **仅组 11** 新建 9 文件（合计 ≤1,980） |
| `docs/specs/sc_ingest/report.md` | **不创建** | 本清单不创建（由实现阶段按 12.8 的证据表产出） |

### 0.4 待确认项与口径登记（TC-1…TC-7，**不静默改 design**）

| 编号 | 现象（证据） | 默认口径（本清单按此执行） | 若否决的影响 |
| --- | --- | --- | --- |
| **TC-1**（P1） | design §0.1 F-01 记 `spec.md` `wc -l` = **1086**（v0.1 轮次旧值）；v0.3 实际 **1103** 行 | 以 **1103** 为唯一基线；F-01 视为旧轮次快照，不回写 design | 若要求 design 内部数字一致，需另起 design 修订（本清单无权改） |
| **TC-2**（P1） | `serde_urlencoded` 的 `license` 为 `MIT/Apache-2.0`（非 SPDX 串）；`deny.toml` 的 `allow` 无该字面量（`R-05`） | 白名单按**实测原文**登记；1.5 用 `cargo deny --offline check` 取证；若红，**只登记为未验证**，不在本清单改 `deny.toml` | 若要求 `deny` 必绿，需用户裁决是否允许加 `licenses.exceptions`（越出本清单写入边界） |
| **TC-3**（P1） | `Payload` 同时被 design 表 11 号文件（`http/payload.rs`：`Payload`、`parse_payload`）与 2.3.2 类图（`ServiceState` 组合 `Payload`）指向；而模块规则要求 `http::*` → `state` 单向 | **`Payload` 定义在 `src/state.rs`（`pub(crate)`）**，`http::payload::parse_payload` 只解析并返回 `state::Payload`（消除 `state → http` 反向依赖） | 若坚持 `Payload` 落在 `http/payload.rs`，则 `state.rs` 需反向依赖 `http::payload`，与 design 模块规则 2 冲突，需裁决 |
| **TC-4**（P1） | `SI-E-39` 的静态检索含 `std::fs`，而 `U-01`=A 允许 `token.rs` 唯一一处 `/dev/urandom` **只读** | `SI-A-11` 检索写为「排除 `crates/sc-ingest/src/token.rs` 的熵源行，其余命中 0」，并在 12.4 报告标注"只读、不写" | 若要求 `std::fs` 全仓 0 命中，需改走 `getrandom` 方案（白名单 +1、`SI-Q-02` 选型 +1） |
| **TC-5**（P1） | `just` 任务名：spec §8.2 写 `just verify-deps`；本清单不假设 `justfile` 别名 | 验收同时给出 `python3 -B scripts/*.py` 直调命令（与 `just` 等价），`just` 命令列为**可选**核对 | 若 `just` 别名不同，只影响可选行，不影响主判据 |
| **TC-6**（P2） | `lsof`/`ps` 在 macOS 可用（`SI-A-02`、`U-13`），但受限环境可能缺失 | 缺失时改用测试侧本地端口回读 + `stats()` 快照，并在 12.8 标 `[未验证]`（不改断言口径） | 若要求 `lsof` 硬依赖，需在受限环境记"未验证"，不得降级为"通过" |
| **TC-7**（P2） | `src` 内联 `#[cfg(test)]` 用例与 `tests/*.rs` 集成用例可能重名 | 按层拆分命名：内联用 `*_unit` / `*_pure` 后缀，集成用 §2.6.1 原名（见 11.x 清单）；`--list` 计数含两者 | 若要求同名单一，需删去一层的证据，`SI-A-08`（429）将失去可执行证据 |

> 以上 7 条**只登记、不回写** `spec.md` / `design.md`。TC-3 与 TC-4 影响文件归属与检索口径，若被否决，2.2 / 8.3 / 12.4 需改口径。

### 0.5 任务总览

| 组 | 主任务 | 子任务数 | 覆盖文件（新建/改写） | 一句话目标 |
| --- | --- | --- | --- | --- |
| 1 依赖白名单 | 1 | 5 | 改 `scripts/scverify/contracts.py` | 38 条登记，`unlisted=0 stale=0` |
| 2 骨架与守卫 | 2 | 4 | 改 `scripts/check_repo_hygiene.py` + `src/lib.rs`；建 12 个 `src` 空壳 | `checked=7`；骨架可编译；行数守卫可执行 |
| 3 配置与运行态 | 3 | 5 | `src/config.rs`、`src/state.rs` | 配置封闭集合 + 状态机/计数/准入闸/载荷位 |
| 4 一次性 token | 4 | 4 | `src/token.rs` | 128 位熵、常量时间、原子消费 |
| 5 拒绝码映射 | 5 | 4 | `src/http/reply.rs` | 20 码封闭 + `{code,message,detail?}` |
| 6 观测计数 | 6 | 3 | `src/http/observe.rs` | 阶段×码计数，零日志宏 |
| 7 来源校验 | 7 | 4 | `src/http/guard.rs` | Host/Origin/CT/重复头（应用层可见头） |
| 8 限额与载荷结构 | 8 | 5 | `src/http/body.rs`、`src/http/payload.rs` | 5 MiB / 431 / 未知字段 |
| 9 判定链与路由 | 9 | 5 | `src/http/dispatch.rs`、`src/http/router.rs` | 顺序单点 + 阶段 2.5 + 10 s |
| 10 句柄与生命周期 | 10 | 4 | `src/handle.rs` | 回环绑定、端口回传、就绪/停机、`take_payload` |
| 11 `si_*` 集成测试 | 11 | 10 | `tests/si_support/mod.rs` + 8 个 `si_*.rs` | 标准库 `TcpStream` 覆盖 47 例 |
| 12 取证与回滚 | 12 | 9 | 无（只出证据表） | `SI-A-01…A-12` 全量取证 + 12 步回滚 |
| **合计** | **12** | **62** | **21 新增 `.rs` + 1 改写 + 2 脚本数据改动** | — |

**关键依赖链**

```text
1.1 ─► 1.2 ─► 1.3 ─► 1.4 ─► 1.5
                              │
2.1 ═(同提交)═ 2.2 ─► 2.3 ─► 2.4
                              │
3.1 ─► 3.2 ─► 3.3 ─► 3.4 ─► 3.5 ─┐
4.1 ─► 4.2 ─► 4.3 ─► 4.4 ────────┤
5.1 ─► 5.2 ─► 5.3 ─► 5.4 ────────┤
6.1 ─► 6.2 ─► 6.3 ──────────────┤
7.1 ─► 7.2 ─► 7.3 ─► 7.4 ────────┤
8.1 ─► 8.2 ─► 8.3 ─► 8.4 ─► 8.5 ─┤
9.1 ─► 9.2 ─► 9.3 ─► 9.4 ─► 9.5 ─┤
10.1 ─► 10.2 ─► 10.3 ─► 10.4 ───┤
                                ▼
11.1 ─► 11.2 … 11.9 ─► 11.10 ─► 12.1 … 12.9
```

**顺序硬约束**

| 步 | 必须在此顺序 | 若颠倒的后果 |
| --- | --- | --- |
| ① 白名单（1） | 最先（先补账、后写码） | `unlisted=38` 常红，后续所有验收混因（`SI-G-07`） |
| ② 移除骨架项（2.1） | 与 2.2 **同提交** | 2.1 单独提交即"伪绿"；2.2 单独提交则 `check_skeleton_size` 红（`SI-D-22`） |
| ③ 码表（5） | 在 9（dispatch）之前 | 判定链无 `RejectCode` 可映射，`SI-E-31` 无从单点定位 |
| ④ 观测（6） | 在 9 之前 | `dispatch` 拒绝路径无计数接口（`SI-E-24`） |
| ⑤ guard/body/payload（7/8） | 在 9 之前 | `dispatch` 无法短路，顺序不可测 |
| ⑥ dispatch/router（9） | 在 10 之前 | `handle` 无 router 可 spawn |
| ⑦ handle（10） | 在 11 之前 | 集成测试无真实端口可连 |
| ⑧ 集成测试（11） | 在 12 之前 | `SI-A-02…A-11` 无证据 |
| ⑨ 取证（12） | 最后 | 数字无出处 |

**通用探针（仓库根执行，后文直接引用）**

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `DEPS` | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`packages=107 external=98 whitelisted=97 unlisted=0 stale=0` |
| `HYGIENE` | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`entries=9 checked=7 violations=0`；`rust_sources=120` |
| `CIC` | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0` |
| `CHECK` | `cargo check -p sc-ingest --all-targets --offline` | exit 0 |
| `FMT` | `cargo fmt --all -- --check` | exit 0 |
| `CLIPPY` | `cargo clippy -p sc-ingest --all-targets --offline -- -D warnings` | exit 0 |
| `TREE` | `cargo tree -p sc-ingest --edges normal --depth 2 --offline` | 内部成员仅 `sc-core` |
| `LIST` | `cargo test -p sc-ingest --offline -- --list \| grep -c '^si_'` | 实现阶段实测回填（**不预填**） |
| `TEST` | `cargo test -p sc-ingest --offline si_` | 全绿（实测回填计数） |
| `UNIT` | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `OK`（T-10 未破） |
| `RSCOUNT` | `find crates -name '*.rs' \| wc -l` | 最终 **138**（117 + 21） |

---

## 1. 依赖白名单补齐与依赖闭包锁定（`SI-E-40`、`SI-E-41`、`SI-A-10`、`SI-G-07`、`SI-D-21`）

**目标**：把 design §2.5.1 的 **38 条**未登记外部依赖写入 `EXTERNAL_DEPENDENCY_WHITELIST`，使 `DEPS` 由红转绿；`crates/sc-ingest/Cargo.toml` 与 `Cargo.lock` **默认零改动**（H-1 已含 `axum`/`tokio`/`sc-core`）。
**组内依赖**：1.1 → 1.2 → 1.3 → 1.4 → 1.5。 **组外前置**：无（`U-02`/`U-03` 已于 design §2.10 定稿）。
**组级验收**：`DEPS` → `passed=9 failed=0`、`unlisted=0 stale=0`；`CIC` 7/7；`HYGIENE` 仍 `passed=8 checked=8`（本组不碰 `lib.rs`）；`grep -c 'owner_task="T-11"' scripts/scverify/contracts.py` = **38**。
**组级回滚**：`git checkout -- scripts/scverify/contracts.py`（本组为**单文件提交**，可整体 `revert`，见 `R-01`）。

### 1.1 改动前基线快照（只读）
- [ ] 记录白名单条目数、红态三元组与末条，作为 1.2 的增量对照
  - **目标**：让 38 条的增量可逐条核对，避免"补错成 37/39 条"。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;w=c.EXTERNAL_DEPENDENCY_WHITELIST;print("whitelist=",len(w));print("last=",w[-1]);print("members=",len(c.EXPECTED_MEMBER_NAMES),"edges=",c.EXPECTED_ALLOWED_EDGE_COUNT)'
    python3 -B scripts/verify_deps.py
    cargo metadata --offline --format-version 1 >/dev/null; echo "metadata_exit=$?"
    ```
    → `whitelist= 59`；`last=` 含 `miniz_oxide` 与 `owner_task='T-10'`；`members= 9 edges= 21`；`DEPS` 输出 `external=98 whitelisted=59 unlisted=38 stale=0`、exit **2**；`metadata_exit=0`。
  - **条款**：`SI-E-40`、`SI-G-07`；design §2.5.1、F-05/F-06。
  - **回滚**：无（只读）。

### 1.2 追加 38 条白名单（`owner_task="T-11"`）
- [ ] 在 `EXTERNAL_DEPENDENCY_WHITELIST` 元组**末尾**（`miniz_oxide` 之后、`)` 之前）追加 38 个 `ExternalDependency(...)`
  - **目标**：让 `check_external_deps` 的双向差集归零；38 条的**唯一取值来源是 design §2.5.1 第 1–38 行**（名称/版本/许可证/kind 逐列照录，**不得**自拟版本）。
  - **文件**：`scripts/scverify/contracts.py`（仅白名单元组末尾；`EXPECTED_MEMBER_COUNT` / `EXPECTED_ALLOWED_EDGE_COUNT` / `LANGUAGE_LAYER_RULES` **零改动**）。
  - **落地写法**（字段顺序与既有条目一致，**不可换序**；`version` 一律 `=X.Y.Z`）：
    ```text
    ExternalDependency(
        name="axum",
        version="=0.8.9",
        license="MIT",
        owner_task="T-11",
        kind="direct",
    ),
    ```
    - `kind` 分布（design §2.5.1）：`direct` **4**（`axum` / `tokio` / `serde_json` / — 注：`serde` 已有条目**不重复登记**，`U-03`=A 只在 1.3 加注释）；`transitive` **34**。
    - 版本口径（`U-02`=A）：`tokio` 记 **`=1.54.1`**（`Cargo.toml` 的 `1.45.1` caret 声明**不改**）；`wasi` 记 `=0.11.1+wasi-snapshot-preview1`（带加号原样）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/verify_deps.py
    grep -c 'owner_task="T-11"' scripts/scverify/contracts.py
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;w=[e for e in c.EXTERNAL_DEPENDENCY_WHITELIST if getattr(e,"owner_task","")=="T-11"];print("t11=",len(w));print("names_uniq=",len({getattr(e,"name") for e in w}));print("bad_ver=",[getattr(e,"name") for e in w if not getattr(e,"version").startswith("=")])'
    ```
    → `DEPS` → `passed=9 failed=0`、`external=98 whitelisted=97 unlisted=0 stale=0`；`grep` → **38**；`t11= 38`、`names_uniq= 38`、`bad_ver= []`。
  - **验收 `[手工]`**：`git diff scripts/scverify/contracts.py` 的 38 段与 design §2.5.1 表格**逐名逐版本**对照（对不上的记为缺陷，不得以"接近"代替）。
  - **条款**：`SI-E-40`、`SI-A-10`、`SI-D-21`、`U-02`、`SI-G-07`；design §2.5.1/§2.5.2。
  - **回滚**：删除 38 段 → `DEPS` 回 `unlisted=38`（`R-01`）。

### 1.3 `serde` 注释与 `serde_json` 的 `kind=direct`（`U-03`=A）
- [ ] 在既有 `serde` 条目追加一行注释；把 `serde_json` 条目的 `kind` 记为 `direct`；**不改** `serde` 的 `owner_task`/`version`
  - **目标**：承载 `U-03`=A 的"提升为直接依赖"事实，同时**不**造成 T-09 台账漂移。
  - **文件**：`scripts/scverify/contracts.py`（`serde` 条目注释 1 行；`serde_json` 的 `kind` 字段）。
  - **验收 `[本机]`**：
    ```bash
    grep -n 'name="serde"' -A 6 scripts/scverify/contracts.py
    grep -n 'name="serde_json"' -A 5 scripts/scverify/contracts.py
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;d={getattr(e,"name"):e for e in c.EXTERNAL_DEPENDENCY_WHITELIST};print("serde_owner=",getattr(d["serde"],"owner_task"),"serde_kind=",getattr(d["serde"],"kind"));print("json_kind=",getattr(d["serde_json"],"kind"))'
    python3 -B scripts/verify_deps.py
    ```
    → `serde_owner= T-09`（**不变**）、`serde_kind= transitive`（**不变**）、`json_kind= direct`；`DEPS` 仍 `passed=9`。
  - **条款**：`SI-E-40`、`SI-E-30`、`U-03`；design §2.5.2-4、§2.10。
  - **回滚**：还原 `serde` 注释行与 `serde_json` 的 `kind`（与 1.2 同文件，回滚同 1.2）。

### 1.4 白名单 mutation 负向（unlisted / stale 双向）
- [ ] 先临时删 1 条 → 观察 `unlisted=1`；还原后临时加 1 条假名 → 观察 `stale=1`；最终**完全还原**
  - **目标**：证明双向差集确实在守，而不是文档声称（`R-01` 的负向证据）。
  - **文件**：`scripts/scverify/contracts.py`（临时改，立即还原）。
  - **验收 `[本机]`**：第一次 `DEPS` → `failed>0` 且含 `unlisted=1`；第二次（依赖未变、白名单多 1 条 `name="tzc-probe-nonexistent"`）→ 含 `stale=1`；还原后 → `unlisted=0 stale=0 passed=9`；`git diff --stat scripts/scverify/contracts.py` 与 1.2/1.3 的最终态一致（无探针残留）。
  - **条款**：`SI-E-40`；design §2.5.3 步 1、`R-01`。
  - **回滚**：立即还原；若残留按 1.5 回滚。

### 1.5 依赖门禁复核与提交单元（与 `Cargo.toml`/`Cargo.lock` 同提交）
- [ ] 复核四道依赖相关门禁，并固定"本组提交单元"的原子性口径
  - **目标**：在写任何 `.rs` 之前取得 `DEPS` 全绿 + 依赖集合未变的证据。
  - **文件**：无（证据进 12.8）。
  - **提交单元口径**：本组提交 = `scripts/scverify/contracts.py`（+ **仅当** 1.1 的 `cargo metadata` 版本与 design §2.5.1 任一条不一致时，**同一提交**内附 `Cargo.lock` 重算结果；`crates/sc-ingest/Cargo.toml` **不改**，因为 `axum`/`tokio`/`sc-core` 已声明）。**禁止**"先改 `Cargo.toml` 加依赖、下一提交补白名单"。
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/verify_deps.py
    python3 -B scripts/check_ci_contract.py
    python3 -B scripts/check_repo_hygiene.py
    cargo tree -p sc-ingest --edges normal --depth 1 --offline
    git diff --stat
    ```
    → `DEPS` `passed=9`、`unlisted=0 stale=0`；`CIC` `passed=7 failed=0`；`HYGIENE` `passed=8`、`checked=8`（本组未动 `lib.rs`）；`TREE` 深度 1 出现 `sc-core` + `axum` + `tokio`（+ `serde`/`serde_json` 之一，视实现组 8 的直接使用）；`git diff --stat` 只含 `scripts/scverify/contracts.py`（及必要时 `Cargo.lock`）。
  - **验收 `[只读核对]`**：`FROZEN_CONTRACT_SHA256` 不变（补白名单不改 `spec.md` §5.2.1-3 表格）→ `DEPS` 输出中的 `CONTRACT_SHA256=1a813c76…` 与 H-3 一致。
  - **条款**：`SI-E-40`、`SI-E-41`、`SI-A-10`、`SI-D-21`；design §2.5.3 步 1/5。
  - **回滚**：`git checkout -- scripts/scverify/contracts.py`（与 `Cargo.lock` 一并，若有）；复跑 `DEPS` 回 `unlisted=38`。

---

## 2. 骨架改造、模块骨架与行数守卫（`SI-E-43`、`SI-E-36/37/42` 的前置、`SI-A-12`、`SI-D-20`、`SI-D-22`）

**目标**：把 `sc-ingest` 移出骨架期检查（`checked` 8→7），建立 **13 个 `src` 文件**的可编译骨架，并把 design §2.1.2 的行数上限变成**可执行守卫**。
**组内依赖**：2.1 ═**同提交**═ 2.2 → 2.3 → 2.4。 **组外前置**：1.5（`DEPS` 已绿，避免与本组混因）。
**组级验收**：`CHECK` 0；`FMT` 0；`HYGIENE` `passed=8 entries=9 checked=7 violations=0`；`find crates/sc-ingest/src -name '*.rs' | wc -l` = **13**；`wc -l src/lib.rs` ≤ **60**；行数守卫片段 `src_over=[]`。

### 2.1 移除 `SKELETON_PHASE_CRATES` 中的 `sc-ingest`（**必须与 2.2 同提交**）
- [ ] 把 `SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core"}` 改为 `- {"sc-core", "sc-ingest"}`
  - **目标**：让 `check_skeleton_size` 的 `checked` 由 8 变 7，**断言本体与其它 7 个 crate 的约束保留**（`SI-E-43` 原文：不得删除断言本身）。
  - **文件**：`scripts/check_repo_hygiene.py`（仅第 17 行的集合字面量，**一行**）。
  - **验收 `[本机]`**：
    ```bash
    sed -n '17p' scripts/check_repo_hygiene.py
    python3 -B -c 'import sys;sys.path.insert(0,"scripts");import check_repo_hygiene as h;print("in_skeleton=","sc-ingest" in h.SKELETON_PHASE_CRATES,"size=",len(h.SKELETON_PHASE_CRATES))'
    python3 -B scripts/check_repo_hygiene.py
    ```
    → 第 17 行含 `"sc-ingest"`；`in_skeleton= False size= 7`；`HYGIENE` → `passed=8 failed=0`、`entries=9 checked=7 violations=0`。（若 `import check_repo_hygiene` 因脚本结构失败，以 `sed -n '17p'` 与最终 `checked=7` 为替代证据。）
  - **条款**：`SI-E-43`、`SI-A-12`、`SI-G-06`、`SI-D-22`；design §1.2.4、§2.5.3 步 3。
  - **回滚**：还原该行为 `- {"sc-core"}` → `checked=8`；须与 2.2 一并回滚（见附录 E 步 1）。

### 2.2 建立 13 个 `src` 文件骨架（`//!` 职责 + `mod` 声明，`lib.rs` ≤60 行）
- [ ] 改写 `src/lib.rs`（保留 `//!` 三行与"不做"声明 + `mod` 声明，**暂不 `pub use`**）；新建 12 个空壳文件，每个仅 `//!` 一行职责说明
  - **目标**：形成可编译、可 `fmt`、可 `clippy` 的骨架，为组 3–10 提供落点；`lib.rs` 的 `//!` 与"不做"字样必须保留（`check_crate_header` 的 `entries=9` 要求）。
  - **文件**（13 个；骨架期行数均远低于上限）：`crates/sc-ingest/src/lib.rs`（≤60，改写）、`src/config.rs`（≤220）、`src/token.rs`（≤200）、`src/state.rs`（≤180）、`src/handle.rs`（≤240）、`src/http/mod.rs`（≤40）、`src/http/router.rs`（≤160）、`src/http/dispatch.rs`（≤220）、`src/http/guard.rs`（≤240）、`src/http/body.rs`（≤160）、`src/http/payload.rs`（≤180）、`src/http/reply.rs`（≤200）、`src/http/observe.rs`（≤140）。
  - **骨架约束**：`lib.rs` 只做 `mod`/`pub use` 声明，**不含业务逻辑**；`http/mod.rs` 只做子模块声明；每个空壳文件**只有** `//!` 模块注释（无 `use`/`struct`/`fn`），使 `CHECK` 通过且不产生 `dead_code` 告警。
  - **验收 `[本机]`**：
    ```bash
    cargo check -p sc-ingest --all-targets --offline
    find crates/sc-ingest/src -name '*.rs' | wc -l
    wc -l crates/sc-ingest/src/lib.rs
    grep -c '^//!' crates/sc-ingest/src/lib.rs
    grep -c '不做' crates/sc-ingest/src/lib.rs
    cargo fmt --all -- --check
    python3 -B scripts/check_repo_hygiene.py
    ```
    → `CHECK` exit 0；`13`；≤`60`；`//!` ≥ 3；`不做` ≥ 1；`FMT` 0；`HYGIENE` `checked=7 entries=9 violations=0`。
  - **条款**：`SI-E-43`、`SI-A-12`、`SI-D-20`；design §2.1.2「模块依赖规则 1」、§1.2.1。
  - **回滚**：`git checkout -- crates/sc-ingest/src/lib.rs` + 删除 12 个新增文件 + 还原 2.1（**同一提交回滚**，`R-02`）。

### 2.3 行数上限守卫（机械化，不落盘）
- [ ] 建立**可重复执行**的行数核对片段（统计到首个 `#[cfg(test)]` 之前，与 design 口径一致）
  - **目标**：把 `src ≤2,240` / `tests ≤1,980` / 总 `≤4,220` 变成每次提交可跑的断言，而不是事后目测。
  - **文件**：无（片段写进 12.7 的证据表；不新增脚本文件，避免触碰 `check_py_deps_empty`/`check_script_stdlib_only`）。
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import pathlib;lim={"lib.rs":60,"config.rs":220,"token.rs":200,"state.rs":180,"handle.rs":240,"http/mod.rs":40,"http/router.rs":160,"http/dispatch.rs":220,"http/guard.rs":240,"http/body.rs":160,"http/payload.rs":180,"http/reply.rs":200,"http/observe.rs":140};r=pathlib.Path("crates/sc-ingest/src");f=lambda p:(lambda L:next((i for i,x in enumerate(L) if x.strip().startswith("#[cfg(test)]")),len(L)))((r/p).read_text().splitlines());print("src_total=",sum(f(p) for p in lim),"limit=2240","over=",[(p,f(p),m) for p,m in lim.items() if f(p)>m])'
    ```
    → `src_total=` ≤ 2240；`over= []`；逐文件明细用 `wc -l` 对 13 个文件逐个核对（统计口径：首个 `#[cfg(test)]` 之前）。
  - **口径**：本片段**只在 12.7** 对最终态重跑；组 3–10 每完成一组至少跑一次，`over` 非空即视为该组未完成。
  - **条款**：`SI-D-20`、`§5.4`；design §2.1.2 表注（"不含内联 `#[cfg(test)]` 行数"）。
  - **回滚**：无（只读命令）。

### 2.4 编译、lint 与依赖边界基线
- [ ] 在骨架态复核三条门禁，锁定"内部依赖仅 `sc-core`"的基线
  - **目标**：在写业务逻辑前排除"顺手引入内部 crate"的可能（`SI-E-36`）。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：
    ```bash
    cargo clippy -p sc-ingest --all-targets --offline -- -D warnings
    cargo tree -p sc-ingest --edges normal --depth 2 --offline
    python3 -B scripts/verify_deps.py
    ```
    → `CLIPPY` 0；`TREE` 内部成员仅 `sc-core`（无 `sc-agent`/`sc-store`/`sc-parser`/`sc-index`/`sc-gateway`/`sc-cli`/`sc-tools`）；`DEPS` `passed=9`、`check_edge_set` `missing=0 unexpected=0`。
  - **条款**：`SI-E-36`、`SI-E-41`、`SI-A-10`；design §1.2.4、`SI-D-23`。
  - **回滚**：无（只读）。

---

## 3. 配置封闭集合与运行态（`SI-E-03/05/07/08` 的数据面、`SI-E-24/35` 的计数面、`SI-E-28` 的准入闸、`SI-A-03/08/09`）

**目标**：把 §7.2 的 9 项配置做成**封闭集合 + 越界即失败**；把状态机、计数数组、准入闸、载荷驻留位（容量 1）落到 `state.rs`。
**组内依赖**：3.1（用例先行）→ 3.2 → 3.3 → 3.4 → 3.5。 **组外前置**：2.4；组 1 已绿。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_config_` 全绿；`cargo test -p sc-ingest --offline --lib si_state_` 全绿；`grep -rn "token_ttl_ms\|accept_localhost_alias" crates/sc-ingest/src` → **0**；`config.rs` ≤220、`state.rs` ≤180。

### 3.1 用例先行：登记本组 `si_*` 用例（名称 + 断言 + 命令）
- [ ] 在 `src/config.rs` 与 `src/state.rs` 的 `#[cfg(test)]` 中**先**写下 5 个用例的签名与断言（允许先红）
  - **目标**：测试先行，避免"先实现后补测试"。
  - **用例清单（内联，`*_unit` 后缀，见 TC-7）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_config_bounds_matrix` | 9 项逐项越界 → `ConfigError{field}`；边界值（`token_length=22/128`、`max_body_bytes=1_024/33_554_432`、`max_header_bytes=1_024/65_536`、`request_timeout_ms=100/60_000`、`max_concurrency=1/32`）→ `Ok` | `cargo test -p sc-ingest --lib si_config_bounds_matrix` |
    | `si_config_origin_allowlist_shape` | 非 `chrome-extension://` 前缀元素 → `ConfigError{field:"origin_allowlist"}`；空集合 → `Ok` | `cargo test -p sc-ingest --lib si_config_origin_allowlist_shape` |
    | `si_state_ready_events_once` | 迁移 `Starting→Ready` 两次 → `ready_events == 1`；`Ready→Stopped` 后 `ready=false` | `cargo test -p sc-ingest --lib si_state_ready_events_once` |
    | `si_state_reject_counter_index` | 20 个 `RejectCode` 逐项 `record_reject` → 数组对应位 +1，其余 0 | `cargo test -p sc-ingest --lib si_state_reject_counter_index` |
    | `si_state_payload_slot_capacity_1` | 连续 `put_payload` 2 次 → `take_payload()` 返回第 2 条；再取 → `None`；`received_count == 2` | `cargo test -p sc-ingest --lib si_state_payload_slot_capacity_1` |

  - **文件**：`crates/sc-ingest/src/config.rs`、`crates/sc-ingest/src/state.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_config_` 与 `cargo test -p sc-ingest --offline --lib si_state_`（**两条命令**，`cargo test` 只接受一个过滤串） → 编译通过、5 例**失败**（红基线，`SI-E-44` 的证据口径要求如实记录）。
  - **条款**：`SI-E-44`、`SI-D-19`；design §2.6.2-1。
  - **回滚**：删除 `#[cfg(test)]` 段（不影响编译）。

### 3.2 `config.rs`：`IngestConfig` 封闭集合与越界校验
- [ ] 实现 `IngestConfig`（8 个可配置字段）+ 默认值 + `validate() -> Result<(), ConfigError>`
  - **目标**：把 §7.2 表逐行落成代码；`bind_addr`/`accept_localhost_alias`/`token_ttl_ms` **不作为字段暴露**（`bind_addr` 固定 `127.0.0.1`、别名固定 `false`、无 TTL）。
  - **文件**：`crates/sc-ingest/src/config.rs`（≤220 行）。
  - **字段与默认值（与 §7.2 逐项一致）**：`port` 0；`token_length` 43（22..=128）；`max_body_bytes` 5_242_880（1_024..=33_554_432）；`max_header_bytes` 16_384（1_024..=65_536）；`request_timeout_ms` 10_000（100..=60_000）；`max_concurrency` 1（1..=32）；`origin_allowlist` 空集（元素须以 `chrome-extension://` 开头）；`allow_missing_origin` true。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_config_
    grep -rn "token_ttl_ms\|accept_localhost_alias\|0\.0\.0\.0" crates/sc-ingest/src/config.rs
    wc -l crates/sc-ingest/src/config.rs
    ```
    → 2 例全绿；`grep` → **0**；≤`220`。
  - **条款**：`SI-E-01`（不暴露关闭开关）、`SI-E-05`、`SI-E-19`（白名单运行时注入）、`SI-E-21`（缺省 Origin）、`SI-Q-03`（无 TTL）、`SI-Q-08/09`、`§7.2`；design §2.2.2。
  - **回滚**：删除 `src/config.rs` 实现（骨架态保留 `//!`），3.4 的用例随之红。

### 3.3 `state.rs`：状态机、计数数组、准入闸、载荷驻留位
- [ ] 实现 `ServiceState`、`IngestStats`、`Payload`（`pub(crate)`，见 TC-3）与 `take_payload`/`put_payload`
  - **目标**：为 `dispatch`/`handle` 提供共享数据面；准入闸为 `Arc<Semaphore>`（容量 `max_concurrency`，**不排队**的调用方式由 9.2 负责）。
  - **文件**：`crates/sc-ingest/src/state.rs`（≤180 行）。
  - **要点**：
    1. `Phase::{Starting, Ready, Stopped}`（`AtomicU8`）；`ready_events` 用 `AtomicU64` + 一次性置位（`swap`/`compare_exchange`），保证"恰一次"（`SI-E-03`）。
    2. `received_count: AtomicU64`；`rejected: [AtomicU64; REJECT_SLOTS]`（`pub(crate) const REJECT_SLOTS: usize = 20`，索引即码，`SI-E-24`）。**不引用** `RejectCode`：码表由组 5 提供，其 `RejectCode::ALL.len() == REJECT_SLOTS` 的一致性断言落在 5.1。
    3. `admission: Arc<Semaphore>`（`max_concurrency`）；提供 `try_admit() -> Option<OwnedSemaphorePermit>`。
    4. 载荷驻留位 `Mutex<Option<Payload>>`：`put_payload` **替换**旧值、`received_count += 1`、**不保留历史**；`take_payload()` 取走即清空（`U-09`=B、`§7.4-8`）。
    5. `#[cfg(test)] pub(crate) fn hold_permit_for_test(&self)`：预占闸，供 9.1 的 429 用例使用（`SI-D-19`）。
    6. **本组不持有 token**：`token: TokenSlot` 字段由 4.2 补入（避免组 3 依赖尚未存在的 `token.rs` 类型），使每组结束均可 `cargo check`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_state_
    wc -l crates/sc-ingest/src/state.rs
    grep -n "fn take_payload\|fn put_payload\|fn try_admit\|hold_permit_for_test" crates/sc-ingest/src/state.rs
    ```
    → 3 例全绿；≤`180`；4 个函数定位命中共 **4** 行。
  - **条款**：`SI-E-03`、`SI-E-07`、`SI-E-24`、`SI-E-28`、`SI-E-35`、`§7.4-5/6/8`、`U-09`；design §2.3.2、`SI-D-06`。
  - **回滚**：删除实现（保留骨架 `//!`）；3.4 用例红。

### 3.4 本组用例转绿（红→绿）
- [ ] 补齐 3.1 的 5 个用例直至全绿；**如实记录**由红转绿的顺序
  - **目标**：把 3.1 的红基线转成可复核的绿，而不是改断言迁就实现。
  - **文件**：`src/config.rs`、`src/state.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_config_`；`cargo test -p sc-ingest --offline --lib si_state_` → **3 + 2 passed; 0 failed**；`grep -c '#\[test\]' crates/sc-ingest/src/config.rs crates/sc-ingest/src/state.rs` ≥ 5。
  - **条款**：`SI-E-44`；design §2.6.4。
  - **回滚**：回退到 3.4 前的红基线（保留用例，回退实现）。

### 3.5 组验收（配置与运行态）
- [ ] 跑本组组级验收并登记
  - **文件**：无（证据进 12.8）。
  - **验收 `[本机]`**：
    ```bash
    CHECK; FMT; CLIPPY
    cargo test -p sc-ingest --offline --lib si_config_
    cargo test -p sc-ingest --offline --lib si_state_
    grep -rn "token_ttl_ms\|accept_localhost_alias" crates/sc-ingest/src | wc -l
    ```
    → 三条 0；5 passed；**0**。
  - **条款**：`SI-A-03`、`SI-A-08`、`SI-A-09` 的前置；`SI-D-20`。
  - **回滚**：按 3.2/3.3 各自回滚点。

---

## 4. 一次性 token：熵源、格式、常量时间与原子消费（`SI-E-09…16`、`SI-A-04/05/06`、`SI-D-07/08/09`）

**目标**：实现 32 字节 CSPRNG → base64url（43 字符）→ 常量时间比较 → 同临界区"校验 + 消费"；token 明文零外泄面。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4。 **组外前置**：3.5（`state.rs` 提供 `TokenSlot` 的持有者）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_token_` 与 `cargo test -p sc-ingest --offline --lib si_secret_` 全绿；`token.rs` ≤200；`grep -rn "rand\|RandomState\|SystemTime::now\|process::id" src/token.rs` → **0**；`grep -c 'fn ct_eq' src/token.rs` = **1**。

### 4.1 用例先行：登记本组 `si_*` 用例
- [ ] 在 `src/token.rs` 的 `#[cfg(test)]` 中先写 6 个用例
  - **用例清单（内联）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_token_gen_shape` | 1,000 次生成 → 长度集合大小 **1**（43）；字符集 ⊆ `A–Z a–z 0–9 - _` | `cargo test -p sc-ingest --lib si_token_gen_shape` |
    | `si_token_gen_unique_local` | 20 次生成值**互不相等** | `cargo test -p sc-ingest --lib si_token_gen_unique_local` |
    | `si_token_slot_atomic` | `std::thread` × 2 同 slot 并发 `verify_and_consume` → 恰 **1** 个 `Accepted`，另 1 个 `Invalid`；再调 → `Invalid` | `cargo test -p sc-ingest --lib si_token_slot_atomic` |
    | `si_token_use_constant_time` | 首字符不同 vs 末字符不同各 10,000 次，中位数差异 ≤20%（弱断言，辅助） | `cargo test -p sc-ingest --lib si_token_use_constant_time` |
    | `si_secret_debug_redacted` | `format!("{:?}", secret)` 含 `<redacted`、**不含**明文 | `cargo test -p sc-ingest --lib si_secret_debug_redacted` |
    | `si_token_gen_entropy_source` | `include_str!("token.rs")` 中 `/dev/urandom` 出现 **1** 次，且该文件是 `src` 下唯一出现处 | `cargo test -p sc-ingest --lib si_token_gen_entropy_source` |

  - **文件**：`crates/sc-ingest/src/token.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、6 例**失败**（红基线）。
  - **条款**：`SI-E-10`、`SI-E-13`、`SI-E-14`、`SI-E-16`、`SI-E-44`、`U-01`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 4.2 `token.rs`：`SecretToken`、`ct_eq`、`TokenSlot::verify_and_consume`（并在 `state.rs` 接上 token 字段）
- [ ] 实现熵源读取、base64url 编码、常量时间比较、原子消费；在 `ServiceState` 增加 `token: TokenSlot`
  - **目标**：一次成功的严格"至多一次"；明文只经同进程句柄交付（`SI-Q-01`）。
  - **文件**：`crates/sc-ingest/src/token.rs`（≤200 行）；`crates/sc-ingest/src/state.rs`（**仅**增加 `token` 字段与构造参数，≤10 行，总量仍 ≤180）。
  - **要点**：
    1. 熵源：`/dev/urandom` **只读**打开 → 读 32 字节 → 立即关闭（`U-01`=A；本文件为该只读点的**唯一**处，见 TC-4）。
    2. 编码：base64url 无 padding = **43** 字符，字符集封闭（`SI-E-10`）；生成失败 → `TokenGenFailed`（fail-closed）。
    3. `SecretToken`：**不** `Clone`/`Copy`/`Display`/`Serialize`；手写 `Debug` 输出 `SecretToken(<redacted; len=43>)`；`as_str()` 仅供同进程交付。
    4. `ct_eq`：等长校验 + 逐字节异或累积 + `core::hint::black_box`；**全 crate 唯一**比较函数、**唯一**调用点（`SI-E-13`）。
    5. `TokenSlot { state: std::sync::Mutex<TokenState { token, consumed }> }`：`verify_and_consume(candidate) -> Verdict::{Accepted, Invalid}`，临界区**无 await**；`consumed=true` 后一律 `Invalid`（`SI-E-14/15`）。
    6. **零日志宏**：本文件不得出现 `println!`/`eprintln!`/`tracing::`/`log::`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_token_
    cargo test -p sc-ingest --offline --lib si_secret_
    grep -rn "rand\|RandomState\|SystemTime::now\|process::id" crates/sc-ingest/src/token.rs | wc -l
    grep -c 'fn ct_eq' crates/sc-ingest/src/token.rs
    grep -rn 'println!\|eprintln!\|tracing::\|log::' crates/sc-ingest/src/token.rs | wc -l
    grep -c 'TokenSlot' crates/sc-ingest/src/state.rs
    wc -l crates/sc-ingest/src/token.rs
    wc -l crates/sc-ingest/src/state.rs
    ```
    → 6 passed；**0**；**1**；**0**；`TokenSlot` 在 `state.rs` 命中 ≥ 1；`token.rs` ≤`200`；`state.rs` ≤`180`。
  - **连带改动**：`state.rs` 增加字段后，3.1 的 `si_state_*` 三例构造处需同步注入 token（**只改构造，不改断言**）；本子任务验收须重跑 `si_state_` 以证明未回退。
  - **验收补充 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_state_` → **3 passed**（3.4 的绿不因 4.2 而退化）。
  - **条款**：`SI-E-09`、`SI-E-10`、`SI-E-12`（非法/错误统一 401 的底层判据）、`SI-E-13`、`SI-E-14`、`SI-E-15`、`SI-E-16`、`SI-Q-01/03`、`U-01`、`R-06`、`R-07`；design §2.1.3(3)、`SI-D-07/08/09`。
  - **回滚**：删除实现（保留骨架）；4.3 用例红；`R-07` 的替代方案为 `getrandom`（白名单 +1，需另裁决）。

### 4.3 本组用例转绿
- [ ] 补齐 4.1 的 6 例直至全绿
  - **文件**：`src/token.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_token_`；`cargo test -p sc-ingest --offline --lib si_secret_` → **5 + 1 passed; 0 failed**；`cargo test -p sc-ingest --offline --lib si_token_use_constant_time` 的计时行**如实打印**（不达标即判未通过，不得改断言为"只打印"）。
  - **条款**：`SI-E-13`、`SI-E-44`；spec §5 章首"实测超预算必须记录实测值并判未通过"。
  - **回滚**：回退到 4.2 前（保留用例）。

### 4.4 组验收（token）
- [ ] 跑组级验收并登记 token 的外泄面检索
  - **验收 `[本机]`**：
    ```bash
    CHECK; CLIPPY; FMT
    cargo test -p sc-ingest --offline --lib si_token_
    cargo test -p sc-ingest --offline --lib si_secret_
    grep -rn "static.*TOKEN\|OnceLock.*token" crates/sc-ingest/src | wc -l
    ```
    → 三条 0；6 passed；**0**（`SI-E-09` 的"不跨实例静态持有"）。
  - **条款**：`SI-A-04`、`SI-A-05`、`SI-A-06`（部分）；`SI-D-07`。
  - **回滚**：按 4.2 回滚。

---

## 5. 拒绝码封闭映射与错误体（`SI-E-31/32/33`、`SI-A-09`、`SI-D-15`）

**目标**：20 条码（16 个 HTTP + 4 个启动）单点定义、`status()` 单点映射、错误体 `{code,message,detail?}` 字段封闭；成功码 `ingest.accepted` **独立**、不进拒绝码表。
**组内依赖**：5.1 → 5.2 → 5.3 → 5.4。 **组外前置**：3.5（`state.rs` 已提供 `REJECT_SLOTS = 20` 与计数数组）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_map_` 全绿；`reply.rs` ≤200；源码 `ingest.*` 字面量集合 = 21（20 拒绝 + 1 成功）且与 spec §7.3 表集合差集为空。

### 5.1 用例先行：登记本组 `si_*` 用例
- [ ] 在 `src/http/reply.rs` 的 `#[cfg(test)]` 中先写 4 个用例
  - **用例清单（内联）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_map_code_table_closed` | `RejectCode::ALL.len() == 20 == state::REJECT_SLOTS`（跨模块一致性）；每项 `code()` 以 `ingest.` 开头；`status()` 与 design §2.2.3 表逐行相等 | `cargo test -p sc-ingest --lib si_map_code_table_closed` |
    | `si_map_error_body_shape` | 7 类拒绝 → JSON 键集合 ⊆ `{code,message,detail}`；`detail` 键 ⊆ `{stage,field,limit,port}`；`message` ≤200 字符 | `cargo test -p sc-ingest --lib si_map_error_body_shape` |
    | `si_map_startup_codes_no_http` | 4 个启动码 `status()` 为 `None`，且**不**产生 HTTP 响应结构 | `cargo test -p sc-ingest --lib si_map_startup_codes_no_http` |
    | `si_map_accept_separate` | `ingest.accepted` **不在** `RejectCode::ALL` 中；其状态恒为 202 | `cargo test -p sc-ingest --lib si_map_accept_separate` |

  - **文件**：`crates/sc-ingest/src/http/reply.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、4 例**失败**（红基线）。
  - **条款**：`SI-E-31`、`SI-E-32`、`SI-E-33`、`SI-Q-07`、`SI-Q-11`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 5.2 `reply.rs`：`RejectCode` 20 项 + `AcceptCode` + 单点映射
- [ ] 实现封闭枚举与 `status()`/`code()`/`message()`/`detail()`/`respond()`
  - **目标**：码表可枚举、可复算；`§7.3` 表的每一行都能被唯一命中。
  - **文件**：`crates/sc-ingest/src/http/reply.rs`（≤200 行）。
  - **码表（20 项，与 spec §7.3 逐行一致）**：
    - HTTP 码 16：`not_ready`(503)、`shutting_down`(503)、`method_not_allowed`(405)、`header_ambiguous`(400)、`host_rejected`(403)、`token_missing`(401)、`token_invalid`(401)、`origin_rejected`(403)、`origin_missing`(403)、`content_type_unsupported`(415)、`headers_too_large`(431)、`body_too_large`(413)、`request_timeout`(408)、`too_many_requests`(429)、`invalid_payload`(400)、`internal_error`(500)。
    - 启动码 4（非 HTTP）：`config_invalid`、`bind_failed`、`handoff_failed`、`already_started`。
    - 成功码 1（**独立**）：`ingest.accepted`（202）。
  - **要点**：`detail` 键封闭为 `stage`/`field`/`limit`/`port`；`message` 为固定英文短句、**不拼接输入原文**；拒绝响应带 `Content-Type: application/json; charset=utf-8`；**不使用** `Value` 树解析载荷（错误体组装可手写片段）。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_map_
    grep -oE 'ingest\.[a-z_]+' crates/sc-ingest/src/http/reply.rs | sort -u | wc -l
    wc -l crates/sc-ingest/src/http/reply.rs
    ```
    → 4 passed；**21**；≤`200`。
  - **条款**：`SI-E-31`、`SI-E-32`、`SI-E-33`、`SI-Q-07`、`SI-Q-11`、`U-10`（头名/CT 细节的对外表述）、`U-11`（`NoRuntime` → `internal_error`）；design §2.2.3 码表、`SI-D-15`。
  - **回滚**：删除实现；5.3 用例红。

### 5.3 `detail` 键与错误体泄漏面收口
- [ ] 把 `detail` 的构造点收敛到 `reply.rs` 一处（其余模块**不得**拼字符串）
  - **目标**：`SI-E-33` 的"字段集合封闭"可机械核对；错误体不含 token、`html` 片段、绝对路径。
  - **文件**：`crates/sc-ingest/src/http/reply.rs`（唯一构造点）；其它文件只传枚举。
  - **验收 `[本机]`**：
    ```bash
    grep -rn 'ingest\.' crates/sc-ingest/src --include=*.rs | grep -v 'src/http/reply.rs' | wc -l
    grep -rn '"code"\|"message"\|"detail"' crates/sc-ingest/src --include=*.rs | grep -v 'src/http/reply.rs' | wc -l
    ```
    → **0** / **0**（码字符串与错误体键只在 `reply.rs`）。
  - **条款**：`SI-E-33`、`SI-E-31`、`§5.4-1`；design §2.1.2「模块依赖规则 4」。
  - **回滚**：把散落构造点移回 `reply.rs`（本子任务无新增文件）。

### 5.4 组验收（码表）
- [ ] 跑组级验收并比对 §7.3 集合
  - **验收 `[本机]`**：
    ```bash
    CHECK; CLIPPY; FMT
    cargo test -p sc-ingest --offline --lib si_map_
    python3 -B -c 'import re,pathlib;src=pathlib.Path("crates/sc-ingest/src/http/reply.rs").read_text();codes=sorted(set(re.findall(r"\"ingest\.[a-z_]+\"",src)));spec=pathlib.Path("docs/specs/sc_ingest/spec.md").read_text().splitlines();rows=[l for l in spec if l.startswith("| `ingest.")];spec_codes=sorted({re.match(r"\| `(ingest\.[a-z_]+)`",l).group(1) for l in rows});print("src_codes=",len(codes),"spec_codes=",len(spec_codes));print("src_minus_spec=",sorted(set(codes)-{"\""+c+"\"" for c in spec_codes}))'
    ```
    → 三条 0；4 passed；`src_codes= 21`、`spec_codes= 20`（§7.3 表 20 条拒绝码）→ `src_minus_spec= ['"ingest.accepted"']`（**成功码是唯一允许的超出项**，若出现其它项即为缺陷）。
  - **条款**：`SI-E-31`、`SI-A-09`；design §2.2.3。
  - **回滚**：按 5.2 回滚。

---

## 6. 观测计数与零日志宏（`SI-E-24`、`SI-E-16` 的输出面、`§5.4-2/3`、`SI-D-17`、`SI-A-06/09`）

**目标**：每次拒绝产生「阶段 + 拒绝码」计数；成功产生「已接收」计数；**全 crate 零日志宏**；可选单行事件 ≤200 字符且不含 token/URL 全文/正文。
**组内依赖**：6.1 → 6.2 → 6.3。 **组外前置**：5.4（`RejectCode`/阶段标签已定）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_observe_` 全绿；`observe.rs` ≤140；`grep -rn "println!\|eprintln!\|tracing::\|log::" crates/sc-ingest/src` → **0**。

### 6.1 用例先行：登记本组 `si_*` 用例
- [ ] 在 `src/http/observe.rs` 的 `#[cfg(test)]` 中先写 3 个用例
  - **用例清单（内联）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_observe_reject_stage_map` | 7 类拒绝各 1 次 → 计数 7；阶段标签 ∈ `{readiness,method,header,host,token,origin,content_type,limit,payload,internal}` 且码一一对应 | `cargo test -p sc-ingest --lib si_observe_reject_stage_map` |
    | `si_observe_accept_event` | 1 次成功 → `received_count == 1`；事件字段 ⊆ `{stage,code,bytes,method}` | `cargo test -p sc-ingest --lib si_observe_accept_event` |
    | `si_observe_no_log_macros` | `include_str!` 扫描 `observe.rs` 与 `reply.rs` → 4 类宏各 0 次 | `cargo test -p sc-ingest --lib si_observe_no_log_macros` |

  - **文件**：`crates/sc-ingest/src/http/observe.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、3 例**失败**（红基线）。
  - **条款**：`SI-E-24`、`SI-E-16`、`§5.4-2`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 6.2 `observe.rs`：`record_reject` / `record_accept`
- [ ] 实现计数接口与可选单行事件字符串
  - **目标**：`dispatch` 的每条拒绝/成功路径都能调一次，且不引入输出通道。
  - **文件**：`crates/sc-ingest/src/http/observe.rs`（≤140 行）。
  - **要点**：`record_reject(&ServiceState, RejectCode)` → `rejected[idx] += 1`；`record_accept(&ServiceState, len, method)` → `received_count += 1`；可选事件字符串由固定模板拼装（`event=reject stage=host code=ingest.host_rejected bytes=0`，≤200 字符）；**零** `println!`/`eprintln!`/`tracing::`/`log::`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_observe_
    grep -rn "println!\|eprintln!\|tracing::\|log::" crates/sc-ingest/src | wc -l
    wc -l crates/sc-ingest/src/http/observe.rs
    ```
    → 3 passed；**0**；≤`140`。
  - **条款**：`SI-E-24`、`SI-E-16`、`§5.4-2/3`、`U-12`（不依赖进程级 stdout 捕获）；design §2.1.3(8)、`SI-D-17`。
  - **回滚**：删除实现；6.1 用例红。

### 6.3 组验收（观测）
- [ ] 跑组级验收
  - **验收 `[本机]`**：`CHECK; CLIPPY; FMT` 三条 0；`cargo test -p sc-ingest --offline --lib si_observe_` 3 passed；`grep -rn "println!\|eprintln!\|tracing::\|log::" crates/sc-ingest/src | wc -l` → **0**。
  - **条款**：`SI-A-06`、`SI-A-09`；`SI-D-17`。
  - **回滚**：按 6.2 回滚。

---

## 7. 来源校验：Host / Origin / Content-Type / 重复头（`SI-E-17…23`、`SI-A-07`、`SI-D-01/13/14`、`U-04`）

**目标**：把来源校验做成**纯函数**（无副作用、逐字节匹配、短路），并把重复头判定范围**限定为应用层可见头**（`Origin`/`Content-Type`/`X-Ingest-Token`）；重复 `Host` 由 hyper HTTP/1 解析层先行 400（`U-04`=A）。
**组内依赖**：7.1 → 7.2 → 7.3 → 7.4。 **组外前置**：6.3（阶段标签可用）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_origin_` 全绿；`guard.rs` ≤240；`grep -rn "host_rejected\|origin_rejected" src/http/guard.rs | wc -l` ≥ 2（判定点唯一在 guard）。

### 7.1 用例先行：登记本组纯函数用例
- [ ] 在 `src/http/guard.rs` 的 `#[cfg(test)]` 中先写 5 个用例（**纯函数层**，不依赖 TCP）
  - **用例清单（内联，`*_pure` 后缀）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_origin_host_pure_matrix` | 正例 `127.0.0.1:<port>` → `Ok`；6 反例（`evil.example:<port>`、`127.0.0.1:<port+1>`、`127.0.0.1`（无端口）、`localhost:<port>`、`[::1]:<port>`、`0.0.0.0:<port>`）→ `Err(host_rejected)` | `cargo test -p sc-ingest --lib si_origin_host_pure_matrix` |
    | `si_origin_allowlist_pure` | 注入 `chrome-extension://abc` → 同值 `Ok`；大小写变体/尾斜杠/子串 → `Err(origin_rejected)`；空白名单 + 任意 Origin → `Err(origin_rejected)` | `cargo test -p sc-ingest --lib si_origin_allowlist_pure` |
    | `si_origin_web_pure` | `http://127.0.0.1:<port>`、`https://example.com`、`null` → `Err(origin_rejected)` | `cargo test -p sc-ingest --lib si_origin_web_pure` |
    | `si_origin_ct_pure` | `application/json`、`application/json; charset=utf-8`、`Application/JSON` → `Ok`；`text/plain`、`application/x-www-form-urlencoded`、`multipart/form-data`、缺失、`charset=gbk` → `Err(content_type_unsupported)` | `cargo test -p sc-ingest --lib si_origin_ct_pure` |
    | `si_origin_duplicate_pure` | `HeaderMap` 中 `Origin` ×2 → `Err(header_ambiguous)`（`detail.field="origin"`）；`Content-Type` ×2、`X-Ingest-Token` ×2 同理；`Host` ×2 → **不**在本层报错（`Ok`，交解析层） | `cargo test -p sc-ingest --lib si_origin_duplicate_pure` |

  - **文件**：`crates/sc-ingest/src/http/guard.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、5 例**失败**（红基线）。
  - **条款**：`SI-E-17`、`SI-E-18`、`SI-E-19`、`SI-E-20`、`SI-E-22`、`U-04`、`U-10`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 7.2 `guard.rs`：四个纯函数
- [ ] 实现 `check_host` / `check_origin` / `check_content_type` / `scan_duplicates`
  - **目标**：判定可复算（同一头集合 → 同一结果），且**不做**大小写/斜杠宽松归一。
  - **文件**：`crates/sc-ingest/src/http/guard.rs`（≤240 行）。
  - **要点**：
    1. `check_host(value: Option<&str>, bound_port: u16) -> Result<(), RejectCode>`：逐字节等于 `127.0.0.1:<bound_port>`；拒绝域名、别名、省略端口、尾点、前导零端口、端口不符；**不判重复**（`U-04`）。
    2. `check_origin(origin: Option<&str>, allowlist: &[String], allow_missing: bool) -> Result<(), RejectCode>`：缺失按配置（默认接受，严格模式 `origin_missing`）；存在时**逐字节**命中集合；`http://`/`https://`/`null` 一律 `origin_rejected`（即使误注入）。
    3. `check_content_type(value: Option<&str>) -> Result<(), RejectCode>`：`;` 前主类型 `eq_ignore_ascii_case("application/json")`；参数**仅**允许 `charset=utf-8`；空参数段忽略；其它 → 415。
    4. `scan_duplicates(headers: &HeaderMap) -> Result<(), (RejectCode, &'static str)>`：只扫 `Origin`/`Content-Type`/`X-Ingest-Token`，多值 → 400 `header_ambiguous` + 头名；**不扫** `Host`/`Content-Length`/`Transfer-Encoding`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_origin_
    grep -c 'pub(crate) fn check_host\|pub(crate) fn check_origin\|pub(crate) fn check_content_type\|pub(crate) fn scan_duplicates' crates/sc-ingest/src/http/guard.rs
    grep -rn "localhost\|::1" crates/sc-ingest/src/http/guard.rs | grep -v '^.*://' | wc -l
    wc -l crates/sc-ingest/src/http/guard.rs
    ```
    → 5 passed；**4**（4 个函数各 1 处）；`localhost`/`::1` 只出现在**拒绝**逻辑与测试中（命中数如实记录，不要求 0）；≤`240`。
  - **条款**：`SI-E-17`、`SI-E-18`、`SI-E-19`、`SI-E-20`、`SI-E-21`、`SI-E-22`、`SI-Q-04/05/06`、`U-04`、`U-10`、`SI-G-11`；design §2.2.3 头规则表、`SI-D-13`。
  - **回滚**：删除实现；7.3 用例红。

### 7.3 本组用例转绿 + `U-04` 口径登记
- [ ] 补齐 5 例；并在代码注释中写明"重复 `Host` 由解析层 400、不进应用层"
  - **文件**：`src/http/guard.rs`。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_origin_` → **5 passed; 0 failed**；`grep -c 'U-04' crates/sc-ingest/src/http/guard.rs` ≥ 1。
  - **条款**：`SI-E-20`、`SI-A-07`、`U-04`、`R-03`；design §2.10 `U-04`。
  - **回滚**：回退到 7.2 前。

### 7.4 组验收（来源校验）
- [ ] 跑组级验收
  - **验收 `[本机]`**：`CHECK; CLIPPY; FMT` 三条 0；5 passed；`guard.rs` ≤240。
  - **条款**：`SI-A-07`（纯函数层证据）；`SI-D-13`。
  - **回滚**：按 7.2 回滚。

---

## 8. 限额与载荷结构：5 MiB / 431 / 未知字段（`SI-E-25/26/30`、`SI-A-08/09`、`SI-D-03/04/11`）

**目标**：`Content-Length` 预检**不读体**即 413；流式上限 5 MiB 中途终止；头部逻辑字节 431；载荷结构 6 类非法 + 未知字段 400；URL 只校验"非空/长度/控制字符"。
**组内依赖**：8.1 → 8.2 → 8.3 → 8.4 → 8.5。 **组外前置**：7.4（`RejectCode` 与 guard 就绪）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_limit_` 与 `cargo test -p sc-ingest --offline --lib si_map_payload` 全绿；`body.rs` ≤160、`payload.rs` ≤180；`grep -rn "serde_json::Value\|derive(Deserialize" src` → **0**。

### 8.1 用例先行：登记本组用例
- [ ] 在 `src/http/body.rs` 与 `src/http/payload.rs` 的 `#[cfg(test)]` 中先写 5 个用例
  - **用例清单（内联）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_limit_body_declared_pure` | `Content-Length: 5_242_881` → `Err(body_too_large)` 且**未发生读体**（用可观测的"未调用读体"桩）；`Content-Length: 5_242_880` → 非 413 | `cargo test -p sc-ingest --lib si_limit_body_declared_pure` |
    | `si_limit_header_pure` | `HeaderMap` 逻辑字节（`name + value + 4`）> 16_384 → `Err(headers_too_large)`；接近上限 → 非 431 | `cargo test -p sc-ingest --lib si_limit_header_pure` |
    | `si_map_payload_unknown_field` | `{"url":"u","html":"h","extra":1}` → `Err(invalid_payload)` 且 `field="extra"` | `cargo test -p sc-ingest --lib si_map_payload_unknown_field` |
    | `si_map_payload_required_fields` | 6 类非法（语法错、缺 `url`、缺 `html`、类型错、`url` 空串、`html` 纯空白）→ 全部 `Err(invalid_payload)` + 字段名 | `cargo test -p sc-ingest --lib si_map_payload_required_fields` |
    | `si_map_payload_url_rules` | `url` 2,048 字符 → `Ok`；2,049 → `Err`；含 `\u{0000}`/`\u{0007}` 控制字符 → `Err`；`ftp://x` → **`Ok`**（不判业务协议，`SI-Q-10`） | `cargo test -p sc-ingest --lib si_map_payload_url_rules` |

  - **文件**：`crates/sc-ingest/src/http/body.rs`、`crates/sc-ingest/src/http/payload.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、5 例**失败**（红基线）。
  - **条款**：`SI-E-25`、`SI-E-26`、`SI-E-30`、`SI-Q-10`、`U-05`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 8.2 `body.rs`：L0 预检 / L1 流式上限 / L2-L3 错误归因 / L4 头部逻辑字节
- [ ] 实现 `read_body` 与 `check_header_bytes`
  - **目标**：413 不在"读完全量后"才判；`Bytes` 提取器上限由 axum 默认 2 MB 显式改为 5 MiB（H-12 的 `DefaultBodyLimit`）。
  - **文件**：`crates/sc-ingest/src/http/body.rs`（≤160 行）。
  - **要点（与 design §2.1.3(4) 的 L0–L4 逐层对应）**：
    - L0：读 `Content-Length` 为整数且 `> max_body_bytes` → **不读体**立即 413 + `detail.limit=5242880`。
    - L1：`DefaultBodyLimit::max(cfg.max_body_bytes).apply(&mut req)` + `Bytes::from_request(req, &())`。
    - L2：`BytesRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_))` → 413。
    - L3：`FailedToBufferBody::UnknownBodyError(_)` → 500 `internal_error`（不把已读片段放入已接收集合）。
    - L4：`check_header_bytes(&HeaderMap, max_header_bytes)` 累加 `name.len() + value.len() + 4`，超限 → 431。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_limit_
    grep -n "5_242_880" crates/sc-ingest/src/http/body.rs
    wc -l crates/sc-ingest/src/http/body.rs
    ```
    → 2 passed（本组 2 个 body 用例）；`5_242_880` 至少 1 处；≤`160`。
  - **条款**：`SI-E-25`、`SI-E-26`、`SI-E-29`、`SI-E-34`、`SI-Q-08`、`U-05`、`§5.1-4`；design §2.1.3(4)、`SI-D-03/04`。
  - **回滚**：删除实现；8.4 用例红。

### 8.3 `payload.rs`：手写 Visitor（拒未知字段）+ 字段规则
- [ ] 实现 `parse_payload(&[u8]) -> Result<state::Payload, (RejectCode, Option<&'static str>)>`
  - **目标**：流式、内存可控、能精确产出未知字段名；**禁** `#[derive(Deserialize)]` 与 `Value` 树（H-11）。
  - **文件**：`crates/sc-ingest/src/http/payload.rs`（≤180 行）。
  - **要点**：只接受 `url`/`html`；未知字段立即 `invalid_payload` + `field`；`url` trim 后 1..=2,048、无控制字符（**不判** `http/https`）；`html` trim 后非空；**不做**去重、不构造领域实体（`SI-E-37`/`SI-E-42`）。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_map_payload
    grep -rn "serde_json::Value\|#\[derive(Deserialize" crates/sc-ingest/src | wc -l
    grep -rn "content_hash\|KnowledgePoint\|Source {" crates/sc-ingest/src | wc -l
    wc -l crates/sc-ingest/src/http/payload.rs
    ```
    → 3 passed；**0**；**0**；≤`180`。
  - **条款**：`SI-E-30`、`SI-E-33`、`SI-E-37`、`SI-E-42`、`SI-Q-06`、`SI-Q-10`、`U-03`；design §2.1.3、`SI-D-11`。
  - **回滚**：删除实现；8.4 用例红。

### 8.4 本组用例转绿
- [ ] 补齐 8.1 的 5 例直至全绿
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_limit_`；`cargo test -p sc-ingest --offline --lib si_map_payload` → **2 + 3 passed; 0 failed**。
  - **条款**：`SI-E-44`；`SI-D-03/04/11`。
  - **回滚**：回退实现，保留用例。

### 8.5 组验收（限额与载荷）
- [ ] 跑组级验收并核对 5 MiB 常量一致性
  - **验收 `[本机]`**：
    ```bash
    CHECK; CLIPPY; FMT
    grep -rn "5242880\|5_242_880" crates/sc-ingest/src | wc -l
    grep -rn "16384\|16_384" crates/sc-ingest/src | wc -l
    ```
    → 三条 0；5 MiB 常量出现点 **≥2**（`config.rs` 默认值 + `body.rs` 使用/`detail.limit`）；16 KiB 同理 ≥2。
  - **条款**：`SI-A-08`、`SI-A-09`；`SI-D-03/04`。
  - **回滚**：按 8.2/8.3 各自回滚。

---

## 9. 判定链与路由装配（`SI-E-23/27/28/34`、`SI-A-07/08/09`、`SI-D-01/02/05/06/12/14`、`U-06`、`U-08`）

**目标**：把判定链**唯一**落在 `http::dispatch`（方法 → 头唯一性 → Host → **阶段 2.5 准入闸** → 凭据 → Origin → Content-Type → 限额 → 载荷 → 成功）；10 s 计时从 handler 入口起算；`OPTIONS`/未知路径/`Upgrade` → 405；HTTP/2 以"连接关闭 + 无 2xx"取证。
**组内依赖**：9.1 → 9.2 → 9.3 → 9.4 → 9.5。 **组外前置**：3.5、4.4、5.4、6.3、7.4、8.5。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_origin_order_`、`--lib si_limit_concurrency_`、`--lib si_limit_timeout_`、`--lib si_lifecycle_starting_`、`--lib si_map_internal_`（**5 条独立命令**）全绿；`dispatch.rs` ≤220、`router.rs` ≤160。

### 9.1 用例先行：登记本组注入面用例（`SI-D-19`）
- [ ] 在 `src/http/dispatch.rs` 的 `#[cfg(test)]` 中先写 5 个用例
  - **用例清单（内联，`*_unit` 后缀）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_origin_order_shortcircuit_unit` | Host 错 + token 错 + Origin 错 → `host_rejected`；token 错 + Origin 错 → `token_invalid`；同一输入重复 100 次码唯一 | `cargo test -p sc-ingest --lib si_origin_order_shortcircuit_unit` |
    | `si_limit_concurrency_429_unit` | 预占闸（`hold_permit_for_test`）后发有效请求 → 429 `too_many_requests`；释放闸后用**同一 token** 重投 → 202（**证明 429 不烧 token**） | `cargo test -p sc-ingest --lib si_limit_concurrency_429_unit` |
    | `si_limit_timeout_unit` | `request_timeout_ms=100` + 读体注入延迟 → 408 `request_timeout`，耗时 ≤ 上限 + 500 ms | `cargo test -p sc-ingest --lib si_limit_timeout_unit` |
    | `si_lifecycle_starting_503_unit` | `Phase::Starting` 的 state → 503 `not_ready` | `cargo test -p sc-ingest --lib si_lifecycle_starting_503_unit` |
    | `si_map_internal_500_unit` | 注入 `UnknownBodyError` → 500 `internal_error`；随后正常请求非 500 | `cargo test -p sc-ingest --lib si_map_internal_500_unit` |

  - **文件**：`crates/sc-ingest/src/http/dispatch.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、5 例**失败**（红基线）。
  - **条款**：`SI-E-23`、`SI-E-27`、`SI-E-28`、`SI-E-34`、`SI-E-03`、`U-06`、`U-08`、`SI-D-19`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 9.2 `dispatch.rs`：判定链单点（含阶段 2.5 与 10 s）
- [ ] 实现判定链主体与超时包裹
  - **目标**：阶段短路、拒绝码只反映第一个失败阶段；准入闸先于凭据。
  - **文件**：`crates/sc-ingest/src/http/dispatch.rs`（≤220 行）。
  - **阶段表（与 design §2.1.3(2) 逐行一致）**：

    | 阶段 | 判定 | 失败码 / 状态 | 读体 |
    | --- | --- | --- | --- |
    | 0 路径/方法 | 仅 `POST` 且 `/ingest`（含 `OPTIONS`/`Upgrade: h2c`/未知路径） | `method_not_allowed`/405 + `Allow: POST` | 否 |
    | 1 头唯一性 | `scan_duplicates`（`Origin`/`Content-Type`/`X-Ingest-Token`） | `header_ambiguous`/400 | 否 |
    | 2 Host | 逐字节 `127.0.0.1:<bound_port>` | `host_rejected`/403 | 否 |
    | **2.5 准入闸** | `try_admit()`（**不等待**） | `too_many_requests`/429（**不消耗 token**） | 否 |
    | 3 凭据 | 存在 + 格式 + 常量时间 + **原子消费** | `token_missing`/`token_invalid`/401 | 否 |
    | 4 Origin | 缺省按配置；存在按白名单；网页源拒 | `origin_missing`/`origin_rejected`/403 | 否 |
    | 5 Content-Type | `application/json`（仅 `charset=utf-8`） | `content_type_unsupported`/415 | 否 |
    | 6 限额 | L0 预检 + L4 头部字节 + L1 读体 | `body_too_large`/413、`headers_too_large`/431 | **是** |
    | 7 载荷 | Visitor + 字段规则 | `invalid_payload`/400 | 已读完 |
    | 8 成功 | `put_payload` + `record_accept` | `202` + `accepted` | — |

  - **要点**：`dispatch` 第一行即 `tokio::time::timeout(Duration::from_millis(cfg.request_timeout_ms), judge(...))`（`U-06`=A：起点 = handler 入口，**不覆盖读头**）；超时 → 408 + 连接关闭；准入闸 permit 随 `judge` 结束释放（含超时/拒绝/panic 展开路径）。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_origin_order_
    cargo test -p sc-ingest --offline --lib si_limit_concurrency_
    cargo test -p sc-ingest --offline --lib si_limit_timeout_
    cargo test -p sc-ingest --offline --lib si_lifecycle_starting_
    cargo test -p sc-ingest --offline --lib si_map_internal_
    grep -c "timeout(" crates/sc-ingest/src/http/dispatch.rs
    grep -n "try_admit" crates/sc-ingest/src/http/dispatch.rs
    wc -l crates/sc-ingest/src/http/dispatch.rs
    ```
    → 5 passed；`timeout(` ≥ 1；`try_admit` 出现在**阶段 2 之后、凭据之前**（行号可复核）；≤`220`。
  - **条款**：`SI-E-23`、`SI-E-27`、`SI-E-28`、`SI-E-34`、`SI-E-11`、`SI-Q-06`、`U-06`、`U-08`、`R-03`、`R-06`；design §2.1.3(2)(5)(6)、`SI-D-01/02/05/06`。
  - **回滚**：删除实现；9.4 用例红。

### 9.3 `router.rs`：`route("/ingest", any(dispatch))` + `fallback(405)`
- [ ] 实现 Router 装配（**不启用**任何 CORS 层、**不加** `http2` feature）
  - **目标**：`OPTIONS`/`GET` 也进入同一判定链；未知路径统一 405（规格未定义 404，不新增码）；不返回 `Access-Control-Allow-Origin`。
  - **文件**：`crates/sc-ingest/src/http/router.rs`（≤160 行）。
  - **要点**：`route("/ingest", any(dispatch))`；`Router::fallback(405 + method_not_allowed)`；`DefaultBodyLimit` 以 `apply` 局部生效（`SI-D-02`）；**不得**在 `Cargo.toml` 追加 `features = ["http2"]`（`SI-D-12`、`U-07`=A）。
  - **验收 `[本机]`**：
    ```bash
    grep -n 'any(dispatch)\|fallback' crates/sc-ingest/src/http/router.rs
    grep -rn 'CorsLayer\|Access-Control-Allow-Origin\|http2' crates/sc-ingest/src crates/sc-ingest/Cargo.toml | wc -l
    cargo check -p sc-ingest --all-targets --offline
    wc -l crates/sc-ingest/src/http/router.rs
    ```
    → `any(dispatch)` 与 `fallback` 各命中；**0**（无 CORS 层、无 `http2` 字面、`Cargo.toml` 无 feature）；`CHECK` 0；≤`160`。
  - **条款**：`SI-E-23`、`SI-Q-06`、`SI-D-01/02/12/14`、`U-07`；design §2.1.3(7)。
  - **回滚**：删除实现（`dispatch` 保留）。

### 9.4 本组用例转绿 + `U-06`/`U-08` 口径登记
- [ ] 补齐 9.1 的 5 例；注释中写明"计时起点 = handler 入口"与"阶段 2.5 不消耗 token"
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline --lib si_origin_order_`、`cargo test -p sc-ingest --offline --lib si_limit_concurrency_`、`cargo test -p sc-ingest --offline --lib si_limit_timeout_`、`cargo test -p sc-ingest --offline --lib si_lifecycle_starting_`、`cargo test -p sc-ingest --offline --lib si_map_internal_` → **5 passed; 0 failed**；`grep -c 'U-06\|U-08' crates/sc-ingest/src/http/dispatch.rs` ≥ 2。
  - **条款**：`SI-E-27`、`SI-E-28`、`SI-A-07`、`SI-A-08`、`U-06`、`U-08`；design §2.10。
  - **回滚**：回退到 9.2 前，保留用例。

### 9.5 组验收（判定链）
- [ ] 跑组级验收
  - **验收 `[本机]`**：`CHECK; CLIPPY; FMT` 三条 0；5 组过滤全绿；`dispatch.rs` ≤220、`router.rs` ≤160；`grep -rn "Access-Control-Allow-Origin" crates/sc-ingest/src | wc -l` → **0**。
  - **条款**：`SI-A-07`、`SI-A-08`、`SI-A-09`；`SI-D-06`。
  - **回滚**：按 9.2/9.3 各自回滚。

---

## 10. 句柄、回环绑定与生命周期（`SI-E-01/02/04/06/07/08`、`SI-A-02/03`、`SI-D-10/16`、`U-09`、`U-11`）

**目标**：实现 `bootstrap` 全流程（配置校验 → token → bind `127.0.0.1:0` → `local_addr` 值域 → 置 `Ready` → spawn serve → 同进程句柄交付）；停机 ≤1 s 释放端口；`take_payload()` 对外暴露。
**组内依赖**：10.1 → 10.2 → 10.3 → 10.4。 **组外前置**：9.5（router 可 spawn）。
**组级验收**：`cargo test -p sc-ingest --offline --lib si_lifecycle_` 与 `cargo test -p sc-ingest --offline --lib si_boot_` 全绿；`handle.rs` ≤240；`wc -l src/lib.rs` ≤ 60 且 `pub use` 覆盖 7 个对外项。

### 10.1 用例先行：登记本组（可注入 + 需真实端口）用例
- [ ] 在 `src/handle.rs` 的 `#[cfg(test)]` 中先写 4 个用例
  - **用例清单（内联）**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_boot_bind_fail_unit` | 先占端口再以固定端口 `bootstrap` → `BindFailed{stage:"bind"}`；`ready_events=0`；不换端口 | `cargo test -p sc-ingest --lib si_boot_bind_fail_unit` |
    | `si_boot_handoff_fail_unit` | 注入"回传失败"测试桩 → `HandoffFailed{stage:"handoff"}`；**无监听残留**（端口可立即重绑） | `cargo test -p sc-ingest --lib si_boot_handoff_fail_unit` |
    | `si_lifecycle_ready_once_unit` | `bootstrap` 后 `stats().ready=true`、`ready_events=1`；再读不变 | `cargo test -p sc-ingest --lib si_lifecycle_ready_once_unit` |
    | `si_lifecycle_already_started_unit` | 同实例二次启动 → `AlreadyStarted{port}`；监听计数 1；返回既有端口 | `cargo test -p sc-ingest --lib si_lifecycle_already_started_unit` |

  - **文件**：`crates/sc-ingest/src/handle.rs`（仅 `#[cfg(test)]` 段）。
  - **验收 `[本机]`**：编译通过、4 例**失败**（红基线）。
  - **条款**：`SI-E-04`、`SI-E-06`、`SI-E-03`、`SI-E-08`、`U-08`（单测证据登记）、`SI-D-19`。
  - **回滚**：删除 `#[cfg(test)]` 段。

### 10.2 `handle.rs`：`bootstrap` / `Bootstrap` / `Credential` / `IngestServer`
- [ ] 实现启动、交付、停机、`stats`、`take_payload`
  - **目标**：`fail-closed`（任一前置失败不进入 `Ready`）；端口回传值与监听端口逐值相等；`IngestServer` **不持有** token。
  - **文件**：`crates/sc-ingest/src/handle.rs`（≤240 行）。
  - **要点**：
    1. `tokio::runtime::Handle::try_current()` 失败 → `NoRuntime`（映射 `internal_error`，`U-11`=A，**不**新增码）。
    2. `cfg.validate()` → `ConfigInvalid{field}`。
    3. `TokenSlot` 生成 → 失败 `TokenGenFailed`。
    4. `TcpListener::bind(SocketAddr::from(([127,0,0,1], cfg.port)))` → 失败 `BindFailed{stage:"bind"}`（**不换端口、不重试**）。
    5. `local_addr()` 端口 ∈ `1024..=65535`（否则 `BindFailed`）；`endpoint.host` 恒 `127.0.0.1`。
    6. **spawn 之前**置 `Ready` + `ready_events=1`（恰一次）。
    7. `axum::serve(listener, router).with_graceful_shutdown(...)`；`shutdown()` 置 `Stopped` → `Notify` → 等待 ≤1 s → 超时 `abort()`（`SI-E-07`）。
    8. `Bootstrap::into_parts() -> (Credential, IngestServer)`；`IngestServer::{endpoint,is_ready,stats,shutdown,take_payload}`；`shutdown` **幂等**。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_lifecycle_
    cargo test -p sc-ingest --offline --lib si_boot_
    grep -rn "0\.0\.0\.0\|localhost" crates/sc-ingest/src/handle.rs | wc -l
    grep -n "127, 0, 0, 1\|127.0.0.1" crates/sc-ingest/src/handle.rs
    wc -l crates/sc-ingest/src/handle.rs
    ```
    → 4 passed；`0.0.0.0` 命中 **0**（`localhost` 若出现在"拒绝"注释中如实记录）；`127.0.0.1` 绑定点可定位；≤`240`。
  - **条款**：`SI-E-01`、`SI-E-02`、`SI-E-04`、`SI-E-05`、`SI-E-06`、`SI-E-07`、`SI-E-08`、`SI-E-35`、`§7.4-1..8`、`SI-Q-01`、`U-09`、`U-11`；design §2.1.3(1)、`SI-D-10/16`。
  - **回滚**：删除实现；10.3 用例红。

### 10.3 本组用例转绿 + `lib.rs` 导出面
- [ ] 补齐 4 例；在 `lib.rs` 补齐 `pub use`（`bootstrap`/`IngestConfig`/`Bootstrap`/`SecretToken`/`IngestServer`/`IngestStats`/`BootstrapError`）
  - **目标**：对外可见面与 design §2.2.2 接口清单一致；`lib.rs` 仍 ≤60 行且不含业务逻辑。
  - **文件**：`crates/sc-ingest/src/lib.rs`（≤60）、`crates/sc-ingest/src/handle.rs`。
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline --lib si_lifecycle_
    cargo test -p sc-ingest --offline --lib si_boot_
    grep -c 'pub use' crates/sc-ingest/src/lib.rs
    wc -l crates/sc-ingest/src/lib.rs
    cargo doc -p sc-ingest --no-deps --offline
    ```
    → 4 passed；`pub use` 行 ≥ 1（7 个项可在 1–7 行内导出）；≤`60`；`cargo doc` exit 0。
  - **条款**：`SI-E-02`、`SI-E-06`、`SI-E-16`（token 只经句柄）；design §2.2.2、§2.1.2「模块依赖规则 1」。
  - **回滚**：删除 `pub use`（保留 `mod`）；10.2 不受影响。

### 10.4 组验收（句柄与生命周期）
- [ ] 用真实端口取证端口值域、监听地址与释放
  - **验收 `[本机]`**：
    ```bash
    CHECK; CLIPPY; FMT
    cargo test -p sc-ingest --offline --lib si_lifecycle_
    cargo test -p sc-ingest --offline --lib si_boot_
    lsof -nP -iTCP -sTCP:LISTEN | grep -c '127.0.0.1'
    ```
    → 三条 0；4 passed；`lsof` 计数**只作参考**（测试进程退出后端口应已释放；若无 `lsof` 见 TC-6）。
  - **条款**：`SI-A-02`、`SI-A-03`；`SI-D-16`。
  - **回滚**：按 10.2 回滚。

---

## 11. `si_*` 集成测试（`SI-E-41/44`、`SI-A-02…A-11`、`SI-D-18/19/23/24`）

**目标**：用**标准库 `TcpStream`** 手写 HTTP/1.1 请求（`SI-Q-12`），在真实回环端口上覆盖 8 个能力面；**不新增** `[dev-dependencies]`。
**组内依赖**：11.1 → 11.2 … → 11.9 → 11.10。 **组外前置**：10.4（真实服务可启动）。
**组级验收**：`cargo test -p sc-ingest --offline si_` 全绿；`tests` 9 文件行数合计 ≤**1,980**（各文件上限之和**恰为** 1,980，任一超标即总超标）；`DEPS` 的 `check_dev_edges` 仍 `dev_edges=0 build_edges=0`。

> **运行约束（H-10/H-11）**：`#[tokio::test]` 只能 `current_thread`；"同时到达"用 `std::thread` + 阻塞 `TcpStream`（`SI-D-24`）；响应按 `Content-Length` 或 EOF 读取，不解析 chunked 响应（服务端拒绝响应固定带 `Content-Length`）。

### 11.1 `tests/si_support/mod.rs`：原始 HTTP 客户端与观测工具
- [ ] 建 `si_support`（`send_raw` / `Response` / `spawn_server` / `tmp_snapshot` / `rss_kib`）
  - **目标**：为 11.2–11.9 提供**只用标准库**的客户端与证据工具；`std::fs::read_dir` **仅测试侧**用于只读快照（不违反 `SI-E-39`，该条款约束 `sc-ingest` 运行期）。
  - **文件**：`crates/sc-ingest/tests/si_support/mod.rs`（≤260 行）。
  - **要点**：
    1. `send_raw(port: u16, raw: &[u8]) -> Response`：`TcpStream::connect((Ipv4Addr::LOCALHOST, port))` → `write_all` → 读到 `Content-Length` 满足或 EOF；`set_read_timeout` 防挂起。
    2. `spawn_server(cfg) -> (u16, IngestServer)`：在独立 `std::thread` 内建 `current_thread` runtime 并 `bootstrap`；用 `std::sync::mpsc` 回传端口（避免 `unwrap()`，遵守 `clippy::unwrap_used="deny"`）。
    3. `tmp_snapshot() -> BTreeSet<PathBuf>`：读 `$TMPDIR` 顶层条目（**只读**）。
    4. `rss_kib() -> Option<u64>`：`std::process::Command::new("ps")`（`U-13`=A；不可用返回 `None`）。
  - **验收 `[本机]`**：
    ```bash
    cargo check -p sc-ingest --all-targets --offline
    grep -rn "reqwest\|ureq\|hyper::client\|tower::ServiceExt" crates/sc-ingest/tests | wc -l
    grep -rn "unwrap()\|expect(" crates/sc-ingest/tests | wc -l
    wc -l crates/sc-ingest/tests/si_support/mod.rs
    ```
    → `CHECK` 0；客户端库命中 **0**；`unwrap/expect` **0**（`unwrap_used=deny`）；≤`260`。
  - **条款**：`SI-E-41`、`SI-Q-12`、`SI-D-18/23/24`、`U-13`；design §2.6.1、§1.1.3 C。
  - **回滚**：删除目录（后续用例无法编译）。

### 11.2 `tests/si_boot.rs`（6 例，≤200）
- [ ] 实现 6 个 `si_boot_*` 用例
  - **用例清单**：

    | 用例名 | 断言 | 命令 |
    | --- | --- | --- |
    | `si_boot_loopback_only` | 连 `127.0.0.1:<port>` 成功；连本机非回环地址失败（无地址时该半条记 `[未验证]`） | `cargo test -p sc-ingest si_boot_loopback_only` |
    | `si_boot_port_range_20x` | 20 次 `bootstrap`/`shutdown` → `bound_port ∈ 1024..=65535`；去重 ≥18；`endpoint.port` == 实际连接端口 | `cargo test -p sc-ingest si_boot_port_range_20x` |
    | `si_boot_bind_fail` | 占端口后固定端口启动 → `BindFailed{stage:"bind"}`；`ready_events=0` | `cargo test -p sc-ingest si_boot_bind_fail` |
    | `si_boot_fixed_port` | `port=<空闲端口>` 启动 → `endpoint.port` == 该值 | `cargo test -p sc-ingest si_boot_fixed_port` |
    | `si_boot_same_port_twice` | 同端口二次 `bootstrap` → 失败（`BindFailed`） | `cargo test -p sc-ingest si_boot_same_port_twice` |
    | `si_boot_no_hardcoded_port` | 测试侧只读遍历 `src/**.rs` → 无 `127.0.0.1:8`/`:3000` 之类写死端口字面量 | `cargo test -p sc-ingest si_boot_no_hardcoded_port` |

  - **文件**：`crates/sc-ingest/tests/si_boot.rs`（≤200）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_boot_` → **6 passed**。
  - **条款**：`SI-E-01`、`SI-E-02`、`SI-E-04`、`SI-E-05`、`SI-A-02`、`SI-D-18`。
  - **回滚**：删除文件（`si_` 计数回退）。

### 11.3 `tests/si_lifecycle.rs`（5 例，≤200）
- [ ] 实现 5 个 `si_lifecycle_*` 用例
  - **用例清单**：`si_lifecycle_ready_once`（`ready_events=1`；`Starting` 下 503 由 9.1 单测覆盖）、`si_lifecycle_stop_release`（`shutdown` 后 ≤1 s 同端口可重绑）、`si_lifecycle_old_token_after_restart`（重启后旧 token → 401）、`si_lifecycle_already_started`（库形态以单测为证，集成侧断言 `IngestServer` 单一实例语义）、`si_lifecycle_shutdown_idempotent`（两次 `shutdown()` 无错误、`ready=false`）。
  - **文件**：`crates/sc-ingest/tests/si_lifecycle.rs`（≤200）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_lifecycle_` → **5 passed**；重绑耗时 < 1 s（打印实测，不达标判未通过）。
  - **条款**：`SI-E-03`、`SI-E-07`、`SI-E-08`、`SI-A-03`。
  - **回滚**：删除文件。

### 11.4 `tests/si_token.rs`（7 例，≤220）
- [ ] 实现 7 个 `si_token_*` 用例
  - **用例清单**：

    | 用例名 | 断言 |
    | --- | --- |
    | `si_token_gen_unique_20x` | 20 次启动 token 互异；重启后旧值 401 |
    | `si_token_use_missing` | 无 `X-Ingest-Token` → 401 `token_missing`；响应体不含 token 子串 |
    | `si_token_use_invalid_5cases` | 空串/超长/含非法字符/长度差 1/同长随机 → 全部 401 `token_invalid`，码一致 |
    | `si_token_use_replay` | 首次 202 后重放 → 401；两次响应体除 `detail` 外逐字节一致 |
    | `si_token_use_concurrent_2` | `std::thread` ×2 同 token → `2xx` 恰 1，另一为 **429**；闸释放后**同 token** 重投 → 202（429 未烧 token） |
    | `si_token_use_after_stage_fail` | token 通过后 Origin 不符 → 403；再用同 token → 401（`R-06` 语义如实断言） |
    | `si_token_use_after_shutdown` | 停机后旧 token → 拒绝（401/503，按 `§7.3`） |

  - **文件**：`crates/sc-ingest/tests/si_token.rs`（≤220）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_token_` → **7 passed**。
  - **条款**：`SI-E-09`、`SI-E-11`、`SI-E-12`、`SI-E-14`、`SI-E-15`、`SI-E-28`、`SI-A-04`、`SI-A-05`、`R-06`。
  - **回滚**：删除文件。

### 11.5 `tests/si_secret.rs`（4 例，≤180）
- [ ] 实现 4 个 `si_secret_*` 用例
  - **用例清单**：`si_secret_response_clean`（7 类拒绝响应体 token 子串命中 0）、`si_secret_event_clean`（事件字符串不含 token/URL 全文/`html` 片段）、`si_secret_source_scan`（`include_str!` 扫描 13 个 `src` 文件 → 4 类日志宏 0 次）、`si_secret_token_not_in_query`（`?token=<有效值>` 而请求头缺失 → 401 `token_missing`）。
  - **文件**：`crates/sc-ingest/tests/si_secret.rs`（≤180）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_secret_` → **4 passed**；12.4 的 stdout/stderr 检索结果单列（`U-12`=A：进程级捕获记 `[未验证]`）。
  - **条款**：`SI-E-16`、`SI-A-06`、`U-12`、`§7.1-3`。
  - **回滚**：删除文件。

### 11.6 `tests/si_origin.rs`（10 例，≤240）
- [ ] 实现 10 个 `si_origin_*` 用例
  - **用例清单**：`si_origin_host_matrix`（1 正 + 6 反）、`si_origin_allowlist_hit`、`si_origin_allowlist_absent`、`si_origin_web_denied`、`si_origin_missing_default`（默认 202 / 严格 403）、`si_origin_duplicate_header`（**重复 `Origin`** → 400 `header_ambiguous`，`U-04`=A）、`si_origin_content_type_matrix`、`si_origin_order_shortcircuit`（Host 错 + token 错 + Origin 错 → `host_rejected`；100 次码唯一）、`si_origin_options_405`（405 + `Allow: POST`，无 CORS 头）、`si_origin_http2_rejected`（写 h2 前言 + 空 SETTINGS → 1 s 内 EOF/RST 且**无 2xx**；**不断言** `ingest.*` 码，`U-07`=A）。
  - **文件**：`crates/sc-ingest/tests/si_origin.rs`（≤240）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_origin_` → **10 passed**；`si_origin_duplicate_header` 的断言取 `Origin` 而非 `Host`（`R-03`）。
  - **条款**：`SI-E-17`…`SI-E-23`、`SI-Q-04/05/06`、`U-04`、`U-07`、`SI-A-07`、`R-03`。
  - **回滚**：删除文件。

### 11.7 `tests/si_limit.rs`（6 例，≤240）
- [ ] 实现 6 个 `si_limit_*` 用例
  - **用例清单**：

    | 用例名 | 断言 | 等级 |
    | --- | --- | --- |
    | `si_limit_body_declared` | `Content-Length: 5_242_881` + 少量字节 → 413；服务端未读完全部体 | `[本机]` |
    | `si_limit_body_streaming` | chunked 持续发送 >5 MiB → 413；`rss_kib` 峰值 ≤2×上限 | `[本机]`（`rss_kib` 不可用记未验证） |
    | `si_limit_header_431` | 单个约 20 KiB 头（未触解析器硬限）→ 431 | `[本机]` |
    | `si_limit_timeout_408` | `request_timeout_ms=300`；每 100 ms 发 1 B → ≤上限+500 ms 收到 408，随后 EOF | `[本机]` |
    | `si_limit_concurrency_429` | 预占闸后有效请求 → 429；释放后同 token → 202；服务仍可继续处理 | `[本机]` |
    | `si_limit_release_1000` | 连续 1,000 次 413/431/408/429 → 稳态 RSS 增幅 ≤10%（`ps`）；在途连接 1 s 内归零 | `[本机·耗时]`（超 120 s 转 CI） |

  - **文件**：`crates/sc-ingest/tests/si_limit.rs`（≤240）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_limit_` → **6 passed**；`si_limit_release_1000` 若超时记 `[未验证]`，**不得**改断言。
  - **条款**：`SI-E-25`、`SI-E-26`、`SI-E-27`、`SI-E-28`、`SI-E-29`、`SI-A-08`、`U-05`、`U-06`、`U-13`、`§5.2-2`。
  - **回滚**：删除文件。

### 11.8 `tests/si_map.rs`（4 例，≤240）
- [ ] 实现 4 个 `si_map_*` 用例
  - **用例清单**：`si_map_table_rows`（§7.3 的 16 个 HTTP 码逐行构造 → 状态与码逐项相等；集合差集为空）、`si_map_error_body_shape`（7 类拒绝 → 键集合与 `detail` 键封闭）、`si_map_no_2xx_with_code`（全量汇总 → `2xx ∧ code != accepted` 计数 0）、`si_map_internal_500`（注入读体未知错误 → 500，随后正常请求非 500）。
  - **文件**：`crates/sc-ingest/tests/si_map.rs`（≤240）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_map_` → **4 passed**。
  - **条款**：`SI-E-31`、`SI-E-32`、`SI-E-33`、`SI-E-34`、`SI-E-35`、`SI-A-09`。
  - **回滚**：删除文件。

### 11.9 `tests/si_boundary.rs`（5 例，≤200）
- [ ] 实现 5 个 `si_boundary_*` 用例
  - **用例清单**：`si_boundary_no_outbound`（回环外"诱捕监听" + 源码检索 → `outbound_connects=0`）、`si_boundary_no_tmp_writes`（测试前后 `$TMPDIR` 快照差为空 + `git status --porcelain` 空，排除 `target/`）、`si_boundary_no_partial_receive`（8 类拒绝各 1 次 → `received_count` 不变、`take_payload()==None`、对应码 +1）、`si_boundary_internal_deps`（`cargo tree -p sc-ingest` 内部仅 `sc-core`）、`si_boundary_no_business_rules`（源码检索 `sc_parser`/`sc_agent`/`sc_store`/`content_hash`/`KnowledgePoint` → 0）。
  - **文件**：`crates/sc-ingest/tests/si_boundary.rs`（≤200）。
  - **验收 `[本机]`**：`cargo test -p sc-ingest --offline si_boundary_` → **5 passed**；`si_boundary_no_outbound` 的告警残留在报告中标 `[未验证]`（`SI-A-11` 证据等级）。
  - **条款**：`SI-E-36`、`SI-E-37`、`SI-E-38`、`SI-E-39`、`SI-E-42`、`SI-A-10`、`SI-A-11`、`U-01`、`TC-4`。
  - **回滚**：删除文件。

### 11.10 组验收（集成测试）
- [ ] 跑全量 `si_` 与计数，确认 dev 边为 0
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline si_
    cargo test -p sc-ingest --offline -- --list | grep -c '^si_'
    find crates/sc-ingest/tests -name '*.rs' | wc -l
    grep -rn "dev-dependencies\|build-dependencies" crates/sc-ingest/Cargo.toml | wc -l
    python3 -B scripts/verify_deps.py
    ```
    → `TEST` 全绿（**N 实测回填**）；`LIST` = **N**（结构登记：集成 47 + `src` 内联 37 = 84，**以实测为准，不作预填**）；`9` 文件；**0**；`DEPS` 的 `dev_edges=0 build_edges=0`。
  - **行数验收 `[手工]`**：`wc -l` 逐文件对照 §2.1.2（260/200/200/220/180/240/240/240/200），合计 ≤**1,980**。
  - **条款**：`SI-A-02…A-11`、`SI-E-41/44`；`SI-D-18/19/23/24`。
  - **回滚**：删除 `tests/`（`LIST` 回 15 个内联）。

---

## 12. 验收取证、回归与回滚（`SI-A-01…A-12`、`SI-E-44`）

**目标**：把 12 项验收做成「命令 + 退出码 + 计数」证据；`partial_on_fail=0`、`tmp_writes=0` 单列；22 文件行数汇总；T-10 不回归；12 步回滚可演练。
**组内依赖**：12.1 … 12.9（12.1 最先，12.9 最后）。 **组外前置**：11.10。
**组级验收**：12 项 `SI-A` 全部取得结论（含 `[未验证]` 的如实标注）；`partial_on_fail=0`、`tmp_writes=0`；22 文件行数汇总 ≤4,220。

### 12.1 `SI-A-01` 条款计数与编号自洽
- [ ] 核对条款 44 / 验收 12 / 编号连续
  - **验收 `[本机]`**：
    ```bash
    grep -cE '^\| SI-E-' docs/specs/sc_ingest/spec.md
    grep -c '^| SI-A-' docs/specs/sc_ingest/spec.md
    grep -cE '^\| SI-D-' docs/specs/sc_ingest/design.md
    ```
    → **44** / **12** / **24**。
  - **条款**：`SI-A-01`、`SI-E-44`。
  - **回滚**：无（只读）。

### 12.2 `SI-A-02…SI-A-09` 分组取证
- [ ] 逐项跑对应过滤命令并登记计数
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline si_boot_        # SI-A-02
    cargo test -p sc-ingest --offline si_lifecycle_   # SI-A-03
    cargo test -p sc-ingest --offline si_token_gen_   # SI-A-04
    cargo test -p sc-ingest --offline si_token_use_   # SI-A-05
    cargo test -p sc-ingest --offline si_secret_      # SI-A-06
    cargo test -p sc-ingest --offline si_origin_      # SI-A-07
    cargo test -p sc-ingest --offline si_limit_       # SI-A-08
    cargo test -p sc-ingest --offline si_map_         # SI-A-09
    ```
    → 8 条退出码 0；计数按 11.2–11.8 的登记值回填（**不得预填**）。
  - **补充 `[本机]`**：`SI-A-02` 的 `lsof -nP -iTCP:<port> -sTCP:LISTEN` 输出**仅** `127.0.0.1:<port>`；`SI-A-07` 的重复 `Origin` 用例优先于 `Host`（`U-04`）。
  - **条款**：`SI-A-02…A-09`；`SI-D-19`。
  - **回滚**：无。

### 12.3 `SI-A-10` 依赖与边界
- [ ] 复核外部白名单、内部边、dev/build 边与禁项检索
  - **验收 `[本机]`**：
    ```bash
    python3 -B scripts/verify_deps.py
    cargo tree -p sc-ingest --edges normal --depth 2 --offline
    grep -c 'owner_task="T-11"' scripts/scverify/contracts.py
    grep -rn "sc_agent\|sc-parser\|sc_store\|sc_tools\|content_hash\|KnowledgePoint" crates/sc-ingest/src | wc -l
    ```
    → `unlisted=0 stale=0`、`dev_edges=0 build_edges=0`；`TREE` 内部仅 `sc-core`；**38**；**0**。
  - **条款**：`SI-A-10`、`SI-E-36/37/40/41/42`。
  - **回滚**：无。

### 12.4 `SI-A-11` 零外访与零写
- [ ] 源码检索 + 运行期诱捕 + 工作树/`$TMPDIR` 快照
  - **验收 `[本机]`**（`TC-4`：`token.rs` 只读熵源行**排除**）：
    ```bash
    grep -rn "TcpStream::connect\|reqwest\|ureq\|Client::builder\|lookup_host\|ToSocketAddrs" crates/sc-ingest/src | wc -l
    grep -rn "std::fs\|File::\|OpenOptions\|create_dir\|tempfile\|std::fs::write" crates/sc-ingest/src | grep -v '^crates/sc-ingest/src/token.rs:' | wc -l
    git status --porcelain | grep -v '^?? target/' | wc -l
    cargo test -p sc-ingest --offline si_boundary_no_outbound si_boundary_no_tmp_writes
    ```
    → 前两条 **0**；`git status` 只含本任务允许新增的文件（实现提交后应为 **0**）；2 passed。
  - **证据等级**：`si_boundary_no_outbound` 的诱捕计数为**本机实测**；进程级 stdout/stderr 捕获记 `[未验证]`（`U-12`=A）。
  - **条款**：`SI-A-11`、`SI-E-38/39`、`U-01`、`TC-4`、`R-07`。
  - **回滚**：无。

### 12.5 `SI-A-12` 格式、lint、门禁与 T-10 回归
- [ ] 三条 0 + 三条门禁 + 既有用例计数不减
  - **验收 `[本机]`**：
    ```bash
    cargo fmt --all -- --check
    cargo clippy -p sc-ingest --all-targets --offline -- -D warnings
    python3 -B scripts/check_repo_hygiene.py
    python3 -B scripts/check_ci_contract.py
    python3 -B -m unittest discover -s scripts/tests -t scripts
    cargo test -p sc-parser --offline sc4_ -- --list | grep -c ': test'
    ```
    → `FMT` 0、`CLIPPY` 0；`HYGIENE` `passed=8`、`checked=7`、`entries=9`、`violations=0`、`rust_sources=120`；`CIC` 7/7；`UNIT` `OK`；`sc4_` 计数 **与 T-10 基线一致（40）**，不减。
  - **可选 `[仅 CI]`**：`cargo test --workspace --offline`、`just verify-all`、`cargo deny --offline check`（`TC-2` 若红记未验证）。
  - **条款**：`SI-A-12`、`SI-E-43`、`SI-E-37`；`SI-D-22`。
  - **回滚**：无。

### 12.6 `partial_on_fail=0` 与 `tmp_writes=0` 专项
- [ ] 按 design §2.6.3 的证据口径取证
  - **验收 `[本机]`**：
    ```bash
    cargo test -p sc-ingest --offline si_boundary_no_partial_receive
    cargo test -p sc-ingest --offline si_boundary_no_tmp_writes
    ```
    → 2 passed；`received_count` 在 8 类拒绝前后相等、`take_payload()==None`；`$TMPDIR` 快照差为空、`git status --porcelain`（排除 `target/`）为空。
  - **条款**：`SI-E-35`、`SI-E-39`、`SI-A-11`；design §2.6.3。
  - **回滚**：无。

### 12.7 22 文件行数汇总
- [ ] 对最终态重跑 2.3 的守卫片段 + `tests` 侧
  - **验收 `[本机]`**：
    ```bash
    python3 -B -c 'import pathlib;s={"lib.rs":60,"config.rs":220,"token.rs":200,"state.rs":180,"handle.rs":240,"http/mod.rs":40,"http/router.rs":160,"http/dispatch.rs":220,"http/guard.rs":240,"http/body.rs":160,"http/payload.rs":180,"http/reply.rs":200,"http/observe.rs":140};t={"si_support/mod.rs":260,"si_boot.rs":200,"si_lifecycle.rs":200,"si_token.rs":220,"si_secret.rs":180,"si_origin.rs":240,"si_limit.rs":240,"si_map.rs":240,"si_boundary.rs":200};R=pathlib.Path("crates/sc-ingest/src");T=pathlib.Path("crates/sc-ingest/tests");f=lambda p:(lambda L:next((i for i,x in enumerate(L) if x.strip().startswith("#[cfg(test)]")),len(L)))(p.read_text().splitlines());st=sum(f(R/p) for p in s);tt=sum(f(T/p) for p in t);print("src_total=",st,"/2240","over=",[(p,f(R/p),m) for p,m in s.items() if f(R/p)>m]);print("tests_total=",tt,"/1980","over=",[(p,f(T/p),m) for p,m in t.items() if f(T/p)>m]);print("grand_total=",st+tt,"/4220")'
    ```
    → `src_total` ≤2240、`tests_total` ≤1980、`grand_total` ≤**4220**、两个 `over=[]`；22 个文件全部存在。
  - **条款**：`SI-D-20`、`§5.4`、`SI-E-44`。
  - **回滚**：无（只读）。

### 12.8 证据表（区分本机实测 / 仅静态断言 / 未验证）
- [ ] 汇总 `SI-A-01…A-12` 的命令、退出码、计数与等级
  - **文件**：无（本清单不创建 `report.md`；证据表内容由实现阶段负责人落盘）。
  - **要求**：每行必须有「命令 + 退出码 + 计数」；`[未验证]` 项**单独成行**，至少包含：真实插件 Origin 正例（`SI-G-04/G-10`）、进程级 stdout 捕获（`U-12`）、`cargo deny` 对非 SPDX 串（`TC-2`）、`lsof`/`ps` 缺失时的探针降级（`TC-6`）、`si_limit_release_1000` 若超时（`U-13`）。
  - **禁止**：以 `cargo check` 冒充测试通过；把 `[仅静态断言]` 记为"已验证"。
  - **条款**：`SI-E-44`、spec §8.3-4、`SI-G-08`。
  - **回滚**：无。

### 12.9 12 步回滚演练（逆序，每步独立）
- [ ] 按附录 E 的顺序逐项演练并记录每步后的门禁状态
  - **目标**：把回滚手册变成可复现事实；任一步不得依赖"以后再补"。
  - **验收 `[本机]`**：每步后至少跑受影响的门禁（`DEPS` / `HYGIENE` / `CHECK` / `TEST` / `LIST`），最终回到「骨架 + 白名单已补」态：`DEPS` 9/9、`HYGIENE` `checked=7`（若同退至 2.1 则 `checked=8`）、`LIST` = 内联 37、`RSCOUNT=117`。
  - **条款**：`SI-D-20/22`、`R-01/02`；design §2.8「回滚粒度」。
  - **回滚**：本子任务本身即演练，无额外回滚。

---

## 附录 A `SI-E-01…44` → 任务映射（44 行）

| 条款 | 类型 | 落点子任务 | 验收 |
| --- | --- | --- | --- |
| `SI-E-01` | 状态型 | 3.2 / 10.2 / 11.2 | `SI-A-02` |
| `SI-E-02` | 状态型 | 10.2 / 10.3 / 11.2 | `SI-A-02` |
| `SI-E-03` | 事件型 | 3.3 / 3.4 / 9.1 / 11.3 | `SI-A-03` |
| `SI-E-04` | 异常型 | 10.1 / 10.2 / 11.2 | `SI-A-03` |
| `SI-E-05` | 普遍型 | 3.2 / 10.2 / 11.2 | `SI-A-02` |
| `SI-E-06` | 异常型 | 10.1 / 10.2 / 10.3 | `SI-A-03` |
| `SI-E-07` | 状态型 | 3.3 / 10.2 / 11.3 | `SI-A-03` |
| `SI-E-08` | 普遍型 | 3.3 / 10.1 / 10.2 | `SI-A-03` |
| `SI-E-09` | 状态型 | 4.2 / 11.4 | `SI-A-04` |
| `SI-E-10` | 普遍型 | 4.1 / 4.2 | `SI-A-04` |
| `SI-E-11` | 异常型 | 9.2 / 11.4 | `SI-A-05` |
| `SI-E-12` | 异常型 | 4.2 / 11.4 | `SI-A-05` |
| `SI-E-13` | 普遍型 | 4.2 / 4.3 | `SI-A-05` |
| `SI-E-14` | 事件型 | 4.2 / 9.1 / 11.4 | `SI-A-05` |
| `SI-E-15` | 异常型 | 4.2 / 11.4 | `SI-A-05` |
| `SI-E-16` | 普遍型 | 4.2 / 6.2 / 11.5 | `SI-A-06` |
| `SI-E-17` | 普遍型 | 7.2 / 11.6 | `SI-A-07` |
| `SI-E-18` | 异常型 | 7.2 / 11.6 | `SI-A-07` |
| `SI-E-19` | 状态型 | 3.2 / 7.2 / 11.6 | `SI-A-07` |
| `SI-E-20` | 异常型 | 7.2 / 7.3 / 11.6 | `SI-A-07` |
| `SI-E-21` | 可选型 | 3.2 / 7.2 / 11.6 | `SI-A-07` |
| `SI-E-22` | 普遍型 | 7.2 / 11.6 | `SI-A-07` |
| `SI-E-23` | 普遍型 | 9.2 / 9.3 / 11.6 | `SI-A-07`/`SI-A-09` |
| `SI-E-24` | 事件型 | 6.2 / 11.5 | `SI-A-06`/`SI-A-09` |
| `SI-E-25` | 普遍型 | 8.2 / 11.7 | `SI-A-08` |
| `SI-E-26` | 普遍型 | 8.2 / 11.7 | `SI-A-08` |
| `SI-E-27` | 普遍型 | 9.2 / 11.7 | `SI-A-08` |
| `SI-E-28` | 普遍型 | 3.3 / 9.2 / 11.7 | `SI-A-08` |
| `SI-E-29` | 异常型 | 8.2 / 9.2 / 11.7 | `SI-A-08` |
| `SI-E-30` | 普遍型 | 8.3 / 11.8 | `SI-A-09` |
| `SI-E-31` | 普遍型 | 5.2 / 11.8 | `SI-A-09` |
| `SI-E-32` | 普遍型 | 5.2 / 11.8 | `SI-A-09` |
| `SI-E-33` | 普遍型 | 5.2 / 5.3 | `SI-A-09` |
| `SI-E-34` | 异常型 | 9.1 / 9.2 / 11.8 | `SI-A-09` |
| `SI-E-35` | 事件型 | 3.3 / 10.2 / 11.8 | `SI-A-09`/`SI-A-11` |
| `SI-E-36` | 普遍型 | 2.4 / 11.9 / 12.3 | `SI-A-10` |
| `SI-E-37` | 普遍型 | 8.3 / 11.9 / 12.3 | `SI-A-10`/`SI-A-12` |
| `SI-E-38` | 普遍型 | 11.9 / 12.4 | `SI-A-11` |
| `SI-E-39` | 普遍型 | 4.2 / 11.9 / 12.4 | `SI-A-11` |
| `SI-E-40` | 普遍型 | 1.2 / 1.3 / 12.3 | `SI-A-10` |
| `SI-E-41` | 普遍型 | 11.1 / 11.10 / 12.5 | `SI-A-10` |
| `SI-E-42` | 普遍型 | 8.3 / 11.9 / 12.3 | `SI-A-10` |
| `SI-E-43` | 普遍型 | 2.1 / 12.5 | `SI-A-12` |
| `SI-E-44` | 普遍型 | 3.1/4.1/5.1/6.1/7.1/8.1/9.1/10.1 / 12.1 | `SI-A-01`/`SI-A-12` |

**计数核对**：44 行；类型分布 24 普遍 / 9 异常 / 6 状态 / 4 事件 / 1 可选，与 spec 附录 A 一致。

---

## 附录 B `SI-A-01…A-12` 验收命令与证明组

| # | 命令 | 期望 | 由哪些组证明 | 等级 |
| --- | --- | --- | --- | --- |
| `SI-A-01` | `grep -cE '^\| SI-E-' spec.md`；`grep -c '^| SI-A-'` | 44 / 12；编号差集为空；类型 24/9/6/4/1 | 12.1 | `[本机]` |
| `SI-A-02` | `cargo test -p sc-ingest si_boot_`；`lsof -nP -iTCP:<port> -sTCP:LISTEN` | 监听仅 `127.0.0.1:<port>`；20 次启动去重 ≥18；端口 ∈ 1024..=65535；`0.0.0.0` 命中 0 | 10.4 / 11.2 / 12.2 | `[本机]`（`lsof` 缺失→`[未验证]`） |
| `SI-A-03` | `cargo test -p sc-ingest si_lifecycle_` | 就绪事件 1 次；就绪前 503；绑定/回传失败 `ready_events=0` 且无监听；停机后可重绑；重复启动 `already_started` | 10.1–10.4 / 11.3 / 12.2 | `[本机]`（`Starting`/`already_started` 为单元证据） |
| `SI-A-04` | `cargo test -p sc-ingest si_token_gen_` | 1,000 次长度集合 1、字符集合法；20 次互异；重启旧值 401 | 4.1–4.3 / 11.4 / 12.2 | `[本机]` |
| `SI-A-05` | `cargo test -p sc-ingest si_token_use_` | 缺失/非法/错误 401；并发 2 恰 1 个 2xx；重放 401；响应体逐字节一致 | 4.2 / 9.1 / 11.4 / 12.2 | `[本机]`（并发 429 半条为单元证据） |
| `SI-A-06` | `cargo test -p sc-ingest si_secret_`；`grep` 分项 | 响应体/事件/源码检索 token 子串 0；4 类日志宏 0 | 6.2 / 11.5 / 12.4 | `[本机]`（进程级 stdout 捕获 `[未验证]`） |
| `SI-A-07` | `cargo test -p sc-ingest si_origin_` | Host 6 反例 403；白名单正反例；网页源 403；CT 正反例 415；顺序短路；`OPTIONS` 405；HTTP/2 关闭且无 2xx；**重复 `Origin`** 400 | 7.2–7.4 / 9.2 / 11.6 / 12.2 | `[本机]`（HTTP/2 以"连接关闭"证据） |
| `SI-A-08` | `cargo test -p sc-ingest si_limit_` | 413/431/408/429 各 ≥1；声明超限不读体；1,000 次拒绝 RSS ≤+10%；在途连接归零 | 8.2 / 9.1–9.2 / 11.7 / 12.2 | `[本机]`（RSS 依 `ps`；1,000 次可能 `[未验证]`） |
| `SI-A-09` | `cargo test -p sc-ingest si_map_` | §7.3 逐行命中；`2xx ∧ code 非空`=0；错误体三字段；500 后进程存活 | 5.2–5.4 / 9.4 / 11.8 / 12.2 | `[本机]` |
| `SI-A-10` | `python3 -B scripts/verify_deps.py`；`cargo tree -p sc-ingest` | `unlisted=0 stale=0`；`dev_edges=0 build_edges=0`；内部仅 `sc-core`；禁项检索 0 | 1.5 / 2.4 / 11.9 / 12.3 | `[本机]` |
| `SI-A-11` | `grep` 分项；`$TMPDIR`/工作树快照 | 零外访检索 0 + `outbound_connects=0`；零写检索 0（排除 `token.rs` 只读行）+ 新增 0 | 11.9 / 12.4 / 12.6 | `[本机]` + `[仅静态断言]` |
| `SI-A-12` | `cargo fmt --all -- --check`；`cargo clippy -p sc-ingest --all-targets -- -D warnings`；三条门禁；`sc4_` 计数 | 三条 0；`checked=7`、`entries=9`、`violations=0`；`sc4_`=40 不减 | 2.1 / 12.5 | `[本机]` |

**本轮（写 `tasks.md`）可判**：`SI-A-01` 的 spec 计数（44/12）已在 0.1 与附录 A 核对；其余 11 项**未开始**，不得写"已验证"。

---

## 附录 C `SI-D-01…24` → 子任务（24 行）

| 决策 | 落点 | 子任务 |
| --- | --- | --- |
| `SI-D-01` 单一 handler 入口 + `fallback(405)` | §2.1.2 | 9.3 |
| `SI-D-02` 不用 tower/tower-http；`DefaultBodyLimit` 局部生效 | §2.1.2 | 9.2 / 9.3 |
| `SI-D-03` `DefaultBodyLimit::max(5MiB)` + `Bytes` + `LengthLimitError` | §2.1.3(4) | 8.2 |
| `SI-D-04` 读体前 `Content-Length` 预检 | §2.1.3(4) | 8.1 / 8.2 |
| `SI-D-05` 总超时在 handler 入口 | §2.1.3(5) | 9.1 / 9.2 |
| `SI-D-06` 并发 1 的 `try_acquire` 与阶段 2.5 | §2.1.3(6) | 3.3 / 9.1 / 9.2 |
| `SI-D-07` `std::sync::Mutex` 内原子校验+消费 | §2.1.3(3) | 4.2 |
| `SI-D-08` 自实现 `ct_eq` | §2.1.3(3) | 4.1 / 4.2 |
| `SI-D-09` `/dev/urandom` 只读 32 字节 | §2.1.3(3) | 4.1 / 4.2 / 12.4 |
| `SI-D-10` 同进程句柄 + `into_parts` | §2.2.2 | 10.2 / 10.3 |
| `SI-D-11` 手写 Visitor，禁 `derive`/`Value` | §2.1.3 | 8.1 / 8.3 |
| `SI-D-12` 不启用 `http2`、不自写 Listener | §2.1.3(7) | 9.3 / 11.6 |
| `SI-D-13` 关键头唯一性扫描范围 | §2.1.3(2) | 7.1 / 7.2 / 11.6 |
| `SI-D-14` 非 POST/OPTIONS/未知路径/Upgrade → 405 | §2.1.3(7) | 9.2 / 9.3 |
| `SI-D-15` `RejectCode` 20 项封闭 + `AcceptCode` 独立 | §2.2.3 | 5.2 |
| `SI-D-16` `Notify` + graceful + 1 s abort | §2.1.3(1) | 10.2 |
| `SI-D-17` 计数数组 + 零日志宏 | §2.1.3(8) | 6.2 / 6.3 |
| `SI-D-18` 标准库 `TcpStream` 客户端 | §2.6 | 11.1 |
| `SI-D-19` 注入面用 `#[cfg(test)]` | §2.6.2 | 3.1 / 4.1 / 5.1 / 6.1 / 7.1 / 8.1 / 9.1 / 10.1 |
| `SI-D-20` 22 文件与行数上限 | §2.1.2 | 2.3 / 12.7 |
| `SI-D-21` 白名单 `=X.Y.Z` + `owner_task="T-11"` | §2.5 | 1.2 / 1.5 |
| `SI-D-22` 移除 `SKELETON_PHASE_CRATES`（同提交） | §2.5.3 | 2.1 / 2.2 |
| `SI-D-23` `check_dev_edges` 保持 0 | §2.6 | 11.1 / 11.10 / 12.5 |
| `SI-D-24` `current_thread` + `std::thread` 并发 | §2.6 | 11.1 / 11.4 / 11.7 |

---

## 附录 D 22 个文件 → 组与行数上限

| # | 文件 | 组 / 子任务 | 状态 | 上限 |
| --- | --- | --- | --- | --- |
| 1 | `crates/sc-ingest/src/lib.rs` | 2（骨架）/ 10.3（`pub use`） | 改写 | ≤60 |
| 2 | `src/config.rs` | 3.2 | 新增 | ≤220 |
| 3 | `src/token.rs` | 4.2 | 新增 | ≤200 |
| 4 | `src/state.rs` | 3.3 | 新增 | ≤180 |
| 5 | `src/handle.rs` | 10.2 | 新增 | ≤240 |
| 6 | `src/http/mod.rs` | 2（骨架） | 新增 | ≤40 |
| 7 | `src/http/router.rs` | 9.3 | 新增 | ≤160 |
| 8 | `src/http/dispatch.rs` | 9.2 | 新增 | ≤220 |
| 9 | `src/http/guard.rs` | 7.2 | 新增 | ≤240 |
| 10 | `src/http/body.rs` | 8.2 | 新增 | ≤160 |
| 11 | `src/http/payload.rs` | 8.3 | 新增 | ≤180 |
| 12 | `src/http/reply.rs` | 5.2 | 新增 | ≤200 |
| 13 | `src/http/observe.rs` | 6.2 | 新增 | ≤140 |
| | **`src` 合计** | — | — | **≤2,240** |
| 14 | `tests/si_support/mod.rs` | 11.1 | 新增 | ≤260 |
| 15 | `tests/si_boot.rs` | 11.2 | 新增 | ≤200 |
| 16 | `tests/si_lifecycle.rs` | 11.3 | 新增 | ≤200 |
| 17 | `tests/si_token.rs` | 11.4 | 新增 | ≤220 |
| 18 | `tests/si_secret.rs` | 11.5 | 新增 | ≤180 |
| 19 | `tests/si_origin.rs` | 11.6 | 新增 | ≤240 |
| 20 | `tests/si_limit.rs` | 11.7 | 新增 | ≤240 |
| 21 | `tests/si_map.rs` | 11.8 | 新增 | ≤240 |
| 22 | `tests/si_boundary.rs` | 11.9 | 新增 | ≤200 |
| | **`tests` 合计** | — | — | **≤1,980** |
| | **总计** | — | — | **≤4,220** |

> `src` 13 文件 + `tests` 9 文件 = **22**；新增 `.rs` = 12（`src` 新建）+ 9（`tests`）= **21**，`lib.rs` 为**改写**（不计新增）。两个口径并行登记、不得互相替代：`find crates -name '*.rs'`（`RSCOUNT`）由 **117 → 138**；`check_repo_hygiene` 的 `I-1 rust_sources` 由 **99 → 120**；两者增量同为 **+21**。

---

## 附录 E 12 步回滚序列（逆序，每步独立）

| 序 | 动作 | 回滚后状态 | 约束 |
| --- | --- | --- | --- |
| 1 | 删 9 个 `tests/*.rs` + `tests/si_support/` | `LIST` 回内联 37；`--list` 无集成 `si_` | 先删用例再删支撑 |
| 2 | 删 `src/handle.rs` 实现 + `lib.rs` 的 `pub use` | 真实端口不可用；`si_boot_*` 消失 | 与第 1 步同一提交 |
| 3 | 删 `src/http/{router,dispatch}.rs` 实现 | `handle` 无法 spawn | 先删第 2 步引用 |
| 4 | 删 `src/http/{body,payload}.rs` 实现 | 限额/载荷用例红 | 可单独保留 5/6 组 |
| 5 | 删 `src/http/guard.rs` 实现 | 来源校验用例红 | 无 |
| 6 | 删 `src/http/observe.rs` 实现 | 计数接口消失 | 须在第 3 步之后（`dispatch` 引用） |
| 7 | 删 `src/http/reply.rs` 实现 | 20 码表消失；`state` 的计数数组无法索引 | 须在第 6 步之后 |
| 8 | 删 `src/token.rs` 实现 | token 用例红；`state` 的 `TokenSlot` 缺失 | 无 |
| 9 | 删 `src/{config,state}.rs` 实现 | 配置/状态用例红 | 无 |
| 10 | 还原 `src/lib.rs` 为 3 行 `//!` + 删 12 个空壳 | 回到骨架态 | 与第 11 步同一提交 |
| 11 | 还原 `scripts/check_repo_hygiene.py` 第 17 行 | `SKELETON_PHASE_CRATES` 含 `sc-ingest`，`checked=8` | **必须与第 10 步同提交**（`SI-D-22`） |
| 12 | 删 38 条白名单（+ `serde` 注释 / `serde_json` 的 `kind`） | `DEPS` 回 `unlisted=38` | `git checkout -- scripts/scverify/contracts.py`；**不得**先删 `Cargo.toml` 依赖（本任务未改 `Cargo.toml`） |

**最小回滚（推荐）**：只回退第 1–3 步与第 12 步，保留 `reply/guard/body/payload/observe/token/config/state` 与白名单，可继续以单测自证 `SI-E-31/17…30`；`SI-A-02…A-11` 记"未开始"。

---

## 附录 F 风险与未决项处置

| 项 | 处置任务 | 触发后动作 |
| --- | --- | --- |
| `R-01` 白名单补错 | 1.2 / 1.4 / 12.3 | `unlisted/stale` 双向差集为准；按名对照 design §2.5.1；`contracts.py` 单独 `revert` |
| `R-02` 骨架期检查转红 | 2.1 / 2.2 / 12.5 | 2.1 与 2.2 **同提交**；同时回滚 |
| `R-03` 解析层先行拒绝 | 7.3 / 9.2 / 11.6 | 重复头改用 `Origin`；h2 以"连接关闭 + 无 2xx"取证；报告标注"解析层拒绝" |
| `R-04` 429/503/500 外部不可达 | 3.3 / 9.1 | `#[cfg(test)]` 单元证据，报告分列"单元/外部可观测" |
| `R-05` `serde_urlencoded` 非 SPDX | 1.5 / 12.5 | 先实测；红则记 `[未验证]`，不改 `deny.toml`（`TC-2`） |
| `R-06` token 拒后不恢复 | 11.4 | `si_token_use_after_stage_fail` 如实断言；不提供"恢复"开关 |
| `R-07` `/dev/urandom` 与零写冲突 | 4.2 / 12.4 | `SI-A-11` 排除该只读行（`TC-4`）；报告标注"只读、不写" |
| `R-08` JSON 解析内存 | 8.3 / 12.7 | 评审检索 `serde_json::Value` 0 命中；峰值按 `§2.4` 核算 |
| `R-09` 卫生断言（绝对路径/红线词/非 L1 文件） | 11.1–11.9 | 只用 `env!("CARGO_MANIFEST_DIR")` 与内存数据；不新增非 `.rs` 文件 |
| `TC-1` spec 行数口径 | 0.1 | 以 1103 为基线，不回写 design |
| `TC-3` `Payload` 归属 | 3.3 / 8.3 | 默认放 `state.rs`；若裁决改回 `http/payload.rs`，需同步改模块规则 |
| `TC-5` `just` 别名 | 0.2 / 12.5 | 主判据用 `python3 -B scripts/*.py`；`just` 为可选 |
| `TC-6` `lsof`/`ps` 缺失 | 10.4 / 12.2 | 降级为测试侧端口回读 + `stats()`，标 `[未验证]` |
| `TC-7` 用例重名 | 3.1–10.1 / 11.2–11.9 | 内联用 `*_unit`/`*_pure`，集成用 §2.6.1 原名 |

---

## 附录 G 收官核对（任务执行完成后必须全部成立）

```bash
find crates -name '*.rs' | wc -l                                    # 138
find crates/sc-ingest/src -name '*.rs' | wc -l                      # 13
find crates/sc-ingest/tests -name '*.rs' | wc -l                    # 9
wc -l crates/sc-ingest/src/lib.rs                                    # ≤60
python3 -B scripts/verify_deps.py                                    # passed=9；unlisted=0 stale=0
python3 -B scripts/check_repo_hygiene.py                             # passed=8；checked=7 entries=9 violations=0
python3 -B scripts/check_ci_contract.py                              # passed=7
python3 -B -m unittest discover -s scripts/tests -t scripts          # OK
cargo fmt --all -- --check                                           # exit 0
cargo clippy -p sc-ingest --all-targets -- -D warnings               # exit 0
cargo test -p sc-ingest si_                                          # 全绿（N 实测回填）
cargo test -p sc-ingest -- --list | grep -c '^si_'                   # N（不预填）
cargo test -p sc-parser sc4_ -- --list | grep -c ': test'            # 40（不减）
grep -rn "0\.0\.0\.0" crates/sc-ingest/src | wc -l                   # 0
grep -rn "std::fs\|OpenOptions\|create_dir\|tempfile" crates/sc-ingest/src | grep -v 'src/token.rs:' | wc -l   # 0
grep -rn "TcpStream::connect\|reqwest\|ureq\|lookup_host" crates/sc-ingest/src | wc -l                         # 0
grep -rn "println!\|eprintln!\|tracing::\|log::" crates/sc-ingest/src | wc -l                                   # 0
grep -rn "serde_json::Value\|derive(Deserialize" crates/sc-ingest/src | wc -l                                    # 0
```

**T-11 的完成判据**：`SI-A-02…A-11` 全部取得真实结论，`SI-A-01`（计数自洽）与 `SI-A-12`（门禁回归）通过；22 文件行数 ≤4,220；`partial_on_fail=0` 与 `tmp_writes=0` 有专项证据。任一项 `[未验证]` 时，`docs/todo.md` 只可回填实际进度，**不得**标 100%（回填动作不在本清单内）。