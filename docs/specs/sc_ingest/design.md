# 实现方案 · sc-ingest 本地接收服务（T-11）

> 版本：**v0.2** ｜ 日期：**2026-11-23** ｜ 状态：**U-01…U-13 全部已决（U-07=A），与 spec v0.3 对齐**
> 类型：增量架构设计（HOW） ｜ 本文档**只回答"怎么做"**：不创建/修改任何 `.rs`/`Cargo.toml`/`Cargo.lock`/脚本，不生成 `tasks.md`，不写逐行实现代码，不运行 `cargo test`。
> 上游需求：`docs/specs/sc_ingest/spec.md` **v0.3**（实测 **1,103 行 / 99,520 B**；EARS **44 条** `SI-E-01…44`；验收 **12 项** `SI-A-01…12`；裁决 **12 条** `SI-Q-01…12` 全为 A；缺口 **11 条** `SI-G-01…11`；**§2.3（第 113–124 行）**记录 `U-04`/`U-06`/`U-08`/`U-09` 四处口径增补）。
> 上游基线（本轮**只读**）：`docs/specs/workspace_skeleton/spec.md` §5.1.1（第 198–224 行，`sc-ingest` = A1（局部）/「axum 本地接收 / 不含业务规则」）、§5.2.1-3（第 271–301 行，`sc-ingest` 允许依赖仅 `sc-core`）、§5.2.1-7（网络/异步依赖「可在后续任务再引」）· `workspace_skeleton/design.md` §1.2.3 **D2**（第 218 行，`sc-ingest` 只依赖 `sc-core`，不依赖 `sc-agent`）· `docs/specs/sc_core_domain/spec.md` §1–§3（领域类型与 `DomainError`；零 IO/时钟/随机）。
> 特性锚点：**F1**（采集入口）｜ 任务：`docs/todo.md` **第 61 行 T-11**（「`axum` 本地接收服务：随机端口 + 一次性 token + 来源校验」，crate `sc-ingest`）。
> **编号空间隔离**：本文档使用 `SI-D-01…SI-D-24`（方案内决策）、`U-01…U-13`（已全部裁决，定稿见 §2.10）、`R-01…R-09`（风险）、`WP-1…WP-7`（工作包骨架）；**不定义也不改写** `SI-E-*`、`SI-A-*`、`SI-Q-*`、`SI-G-*`、T-06 的 `A1–A12`/`D1–D9`、T-07 的 `SC-E-*`/`SC-A*`、T-10 的 `SC4-E-*`/`SC4-D-*`/`SC4-A-*`。

---

## 0. 事实基线

### 0.1 本轮只读实测（命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| F-01 | `wc -l docs/specs/sc_ingest/spec.md` | `1086` | 0 |
| F-02 | `wc -c docs/specs/sc_ingest/spec.md` | `94171` | 0 |
| F-03 | `wc -l crates/sc-ingest/src/lib.rs`；`ls crates/sc-ingest/` | `3` 行（仅 `//!` 三行职责注释）；目录仅 `Cargo.toml` 与 `src/`，**无 `tests/`** | 0 |
| F-04 | `cat crates/sc-ingest/Cargo.toml` | `[dependencies]` 仅 `axum = "0.8.9"`、`sc-core = { workspace = true }`、`tokio = "1.45.1"`；**无 `[dev-dependencies]`/`[build-dependencies]`/`[features]`** | 0 |
| F-05 | `python3 -B scripts/verify_deps.py` | `passed=8 failed=1`；`packages=107 external=98 whitelisted=59 unlisted=38 stale=0`；`CONTRACT_SHA256=1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9` | **2** |
| F-06 | `cargo metadata --offline --format-version 1` | 通过；`packages=107` | **0** |
| F-07 | 同上，解析关键包版本 | `axum 0.8.9`、`axum-core 0.5.6`、`tokio **1.54.1**`（`Cargo.toml` 声明 `1.45.1` 为 caret 约束）、`serde 1.0.229`（**已在白名单**）、`serde_json 1.0.154` | 0 |
| F-08 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`files=169`；`check_crate_header → entries=9 violations=0`；`check_skeleton_size → entries=9 checked=8 violations=0`；`I-1 rust_sources=99` | **0** |
| F-09 | 本地缓存源码 `axum-0.8.9/Cargo.toml [features]` | `default = ["form","http1","json","matched-path","original-uri","query","tokio","tower-log","tracing"]`，**不含 `http2`** | 0 |
| F-10 | 本地缓存源码 `axum-0.8.9/src/serve/mod.rs` | `serve()` 用 `hyper_util::server::conn::auto::Builder`；`builder.http2().enable_connect_protocol()` 仅在 **`feature = "http2"`** 分支内 | 0 |
| F-11 | 本地缓存源码 `axum-0.8.9/src/routing/mod.rs:374` | `Router::method_not_allowed_fallback` 存在；`routing::any`（`method_routing.rs:508`）存在；`Router::fallback` 存在 | 0 |
| F-12 | 本地缓存源码 `axum-core-0.5.6/src/extract/rejection.rs:67-85` | `FailedToBufferBody` 为 composite 枚举，含 **`LengthLimitError`** 与 `UnknownBodyError`；`BytesRejection::FailedToBufferBody(..)` 公开可 match | 0 |
| F-13 | 本地缓存源码 `axum-core-0.5.6/src/extract/default_body_limit.rs` | `DefaultBodyLimit::{max, disable, apply}` 公开；`Bytes` 提取器**默认上限 2 MB** | 0 |
| F-14 | `grep -n "SKELETON_PHASE_CRATES\|ENTRY_MAX_LINES\|BUSINESS_KEYWORDS" scripts/check_repo_hygiene.py` | `SKELETON_PHASE_CRATES = set(EXPECTED_MEMBER_NAMES) - {"sc-core"}`（**含 `sc-ingest`**）；`ENTRY_MAX_LINES = 15`；`BUSINESS_KEYWORDS` 7 类含 `use ` | 0 |
| F-15 | `grep -n "def check_external_deps" -A 20 scripts/verify_deps.py` | 判定为 **`external_names - whitelist_names` 与 `whitelist_names - external_names`**；`version`/`license`/`kind`/`owner_task` **不参与判定**（仅台账） | 0 |
| F-16 | `grep -c "ExternalDependency(" scripts/scverify/contracts.py` | `61` 处（其中 2 处为 `scripts/tests/` 内的测试夹具不在此文件，实际白名单条目名集合 59） | 0 |
| F-17 | `cat Cargo.toml`；`cat rust-toolchain.toml` | `rust-version="1.89"`、`edition="2024"`、`resolver="3"`；`[workspace.lints.clippy] unwrap_used="deny"`；toolchain `1.89.0`、`components=["rustfmt","clippy"]` | 0 |
| F-18 | `cat deny.toml` | `allow = [MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, BSD-2-Clause, BSD-3-Clause, ISC, Unicode-3.0, Zlib]`；`multiple-versions="warn"`；4 条 `licenses.exceptions`（MPL-2.0） | 0 |

**由 F-05 得出的硬口径**：`unlisted=38` 与 `external=98` 的差不是算术矛盾——`external` 是**列表**（`syn` 存在两个版本，唯一名 **97**），`check_external_deps` 用**集合**求差，故 `97 − 59 = 38`。`kind`/`version`/`license` 不参与自动判定（F-15），台账质量须以 `SI-E-40` 的人工复核口径单独取证。

**由 F-09/F-10 得出的硬口径**：`axum 0.8.9` 在本仓库未启用 `http2` feature，hyper 侧 `h2` 未编译（38 条清单中**无 `h2`**，佐证）。因此 `axum::serve` 走 hyper-util `auto::Builder` 的 **HTTP/1-only** 分支；h2c prior-knowledge 报文会被 HTTP/1 解析器判为非法请求（400 并关闭连接），**不会**进入应用层。

**由 F-07 得出的口径差异**：`tokio` 声明 `1.45.1` 解析为 **`1.54.1`**（caret 语义），与 `SI-Q-02` 写下的「`tokio 1.45.1`」字面不一致；`axum` 声明 `0.8.9` 解析为 0.8.9。该差异已按 `U-02`=**A** 定稿（白名单按实测 `=1.54.1` 登记，`Cargo.toml` 不改，见 §2.10），本设计**不自行删改** `Cargo.toml`。

### 0.2 已裁决项（`SI-Q-01…12`）在设计中的落点

| 裁决 | 设计落点 | 直接受影响条款 |
| --- | --- | --- |
| **SI-Q-01** 同进程句柄交付端口与 token | §2.2.2 `bootstrap()` 返回 `Bootstrap { endpoint, token, server }`；**不写文件、不走 stdout、不用环境变量** | `SI-E-02`、`SI-E-06`、`SI-E-16` |
| **SI-Q-02** `axum 0.8.9` + `tokio 1.45.1`（已拉取、`cargo metadata --offline` 通过） | §2.5 白名单登记；§2.4 `SI-D-21`；不引入 `tower-http` | `SI-E-40`、`SI-E-41` |
| **SI-Q-03** 进程内一个 token、首次成功即失效、后续 401 | §2.1.3.3 `TokenSlot`（`Mutex` 内原子「校验+消费」）；无 TTL 字段 | `SI-E-09`、`SI-E-14`、`SI-E-15` |
| **SI-Q-04** Origin 白名单运行时注入、未注入即 fail-closed | §2.2.2 `IngestConfig.origin_allowlist`；空集即拒绝一切 Origin | `SI-E-19` |
| **SI-Q-05** 默认接受无 Origin；不接受 `localhost`/`::1` 别名 | §2.2.3 Host/Origin 精确匹配规则；`accept_localhost_alias` 固定 `false` | `SI-E-17`、`SI-E-18`、`SI-E-21` |
| **SI-Q-06** 拒未知字段、拒重复关键头（400）、`OPTIONS` 405、不支持 HTTP/2 | §2.1.3（6）、§2.1.3（7）、§2.2.3；HTTP/2 拒绝形态按 `U-07`=A 定稿（`SI-D-12`、§2.10）：不窥探，h2c 前言由 HTTP/1 解析器 400 + 关闭 | `SI-E-22`、`SI-E-23`、`SI-E-30` |
| **SI-Q-07** 成功 `202` + `ingest.accepted` | §2.2.3 码表（成功码独立，不进拒绝码表） | `SI-E-35` |
| **SI-Q-08** body 上限 5 MiB（5,242,880 B） | §2.1.3.2；`DefaultBodyLimit::max(5_242_880)` | `SI-E-25` |
| **SI-Q-09** 总超时 10 s、并发 1 | §2.1.3.4；`Semaphore::new(1)` + `try_acquire_owned` | `SI-E-27`、`SI-E-28` |
| **SI-Q-10** URL 只校验非空/长度/控制字符 | §2.1.3.7 `payload::validate`；不判 `http/https` | `SI-E-37`、`SI-E-42` |
| **SI-Q-11** 不定义 `IngestJob`/回执 ID，只交付载荷 | §2.2.2 `PayloadStore`（内存）、无 ID 生成 | `SI-E-37`、`SI-E-42` |
| **SI-Q-12** 测试客户端用标准库 `TcpStream`，不新增 dev 依赖 | §2.6 `tests/si_support/mod.rs`；`check_dev_edges` 保持 0 | `SI-E-41`、`SI-E-44` |

### 0.3 术语（与 `spec.md` §3 严格对齐，不另造词）

| 术语 | 本文档用法 |
| --- | --- |
| 本地接收服务、回环地址、随机端口、端口回传、一次性 token、凭据交付通道、来源校验、拒绝码、就绪态、fail-closed、载荷、判定顺序 | 沿用 `spec.md` §3 定义，**不作同义替换** |
| **句柄（`Bootstrap`）** | 本文档实现术语：`bootstrap()` 的返回物，持有「实际端口 + 一次性 token + 可 Clone 的服务控制面」。`SI-E-16` 允许 token 出现的**唯一**通道 |
| **准入闸（`Admission`）** | 本文档实现术语：并发 1 的信号量。属判定顺序的「限额」阶段（阶段 6），**不是**新的判定阶段 |
| **已接收集合（received set）** | 本文档实现术语：进程内存中最近一次成功载荷的驻留位（容量 1，`U-09`=B，见 §2.10） |
| **解析层拒绝（pre-handler reject）** | 本文档实现术语：由 hyper HTTP/1 解析器在进入 axum handler **之前**产生的拒绝（重复 `Host`、非法 `Content-Length`、超长头超出解析器硬限、h2 前言）。它**不带 `ingest.*` 码**，是 `U-04`/`U-05`/`U-07` 的裁决对象（结论见 §2.10） |

---

# 一、需求与存量功能关系分析

> 本章只做「需求 ↔ 存量代码」的映射与约束识别，结论均带代码位置。存量 = 本仓库当前 HEAD 的可执行事实（`crates/**`、`scripts/**`、`Cargo.*`、`deny.toml`）。

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 只依赖 `sc-core`（`SI-E-36`） | `sc-ingest` 的依赖声明仅 `sc-core` + 两个外部包；`verify_deps.check_edge_set` 已对允许边做双向差集 | `crates/sc-ingest/Cargo.toml:8-10`；`scripts/verify_deps.py:103-137` | **100%** |
| `sc-core` 不提供 IO/时钟/随机（`SI-E-42` 前置） | `sc-core` 出度 0、依赖树无 `reqwest`/`tokio`/`tauri`；门禁 `check_leaf_purity` 已断言 | `scripts/verify_deps.py:161-176`；`docs/specs/workspace_skeleton/spec.md:271-277` | **100%** |
| 成员集合与入口存在（`SI-E-43` 前置） | `check_member_set`（9 个成员）与 `check_crate_header`（`entries=9`、`//!`+"不做"）已绿 | `scripts/verify_deps.py:74-85`；`scripts/check_repo_hygiene.py:96-108` | **100%** |
| 零 `dev`/`build` 依赖边（`SI-E-41`） | `check_dev_edges` 已断言 `dev_edges=0 build_edges=0` | `scripts/verify_deps.py:217-237`；实测 F-05 `passed` | **100%** |
| 外部依赖白名单机制（`SI-E-40` 的机制面） | `EXTERNAL_DEPENDENCY_WHITELIST` + `check_external_deps` 已存在并按名求双向差集 | `scripts/scverify/contracts.py:31-452`；`scripts/verify_deps.py:239-258` | **75%**（机制在；T-11 的 38 条条目缺） |
| 骨架期入口体积与业务关键字约束（`SI-E-43` 的移除对象） | `check_skeleton_size` 对 `SKELETON_PHASE_CRATES` 断言 ≤15 行且无 7 类关键字；`sc-ingest` **仍在集合内** | `scripts/check_repo_hygiene.py:16-18,110-137` | **75%**（约束在；需按 `SI-E-43` 移除 `sc-ingest`） |
| 用例前缀隔离（`SI-E-44` 的机制面） | 既有 `test_`（`scripts/tests`）与 `sc4_`（`sc-parser`）用例已存在，T-11 只需新增 `si_` | `crates/sc-parser/tests/**`；`scripts/tests/test_*.py` | **50%**（无 `si_` 用例、无 T-11 测试目录） |
| 仓库卫生与语言分层（`SI-A-12` 前置） | 8 条卫生断言全绿（F-08）；L1 层允许 `crates/` 下 `.rs`（含 `tests/`） | `scripts/check_repo_hygiene.py:36-82`；`contracts.py:472-480` | **100%** |

> **不存在**「回环监听」「一次性 token」「Host/Origin 校验」「限额/超时/并发」「拒绝码表」的任何存量实现——`crates/sc-ingest/src/lib.rs` 仅 3 行注释（F-03），无 `struct`/`fn`/`use`。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 回环监听 + 随机端口 + 端口回传（`SI-E-01`/`02`/`05`） | 无；`sc-ingest` 入口只有三行注释 | 输入：启动指令（端口 0/固定端口）；输出：`bound_port` + 就绪态。存量**零**监听代码 | 新增 `handle::bootstrap`（`tokio::net::TcpListener::bind` + `local_addr`）；不改 `Cargo.toml` 的依赖集合 |
| 一次性 token（`SI-E-09`…`16`） | 无；`sc-core` 明确**不提供**随机源（`sc_core_domain/spec.md` §1.4-6） | 差异：需要进程内 CSPRNG 输出 32 字节 + base64url 43 字符 + 原子消费；存量无任何 token 类型 | 新增 `token.rs`；**熵源引入方式与 `SI-E-39` 的静态检索口径冲突 → `U-01`=A（§2.10）** |
| Host/Origin/Content-Type 来源校验（`SI-E-17`…`24`） | 无；`architecture.md` ADR-06 只有一句「校验 Content-Type 与来源」（`SI-G-11`） | 差异：需要「精确 Host 字面量 + 实际端口」与「`Origin` 逐字节命中注入集合」；存量无任何规则 | 新增 `http::guard`（纯函数判定），规则表写入 §2.2.3 |
| 限额/超时/并发（`SI-E-25`…`29`） | 无；axum 默认 `Bytes` 上限 2 MB（F-13），与 5 MiB 不符 | 差异：需把默认 2 MB 改为 5 MiB、需总超时、需并发 1 的**不排队**拒绝；存量无配置 | 新增 `config.rs` + `http::body` + `state::Admission` |
| 拒绝码与状态映射（`SI-E-31`…`35`） | 无 | 差异：需 20 个封闭码（16 个 HTTP 码 + 4 个非 HTTP 启动码） + `{code,message,detail?}` 错误体；axum 默认拒绝体（纯文本/空）**不可用** | 新增 `http::reply`（封闭枚举 + 单点映射）；不采用 axum 默认 rejection 响应体 |
| 外部依赖白名单（`SI-E-40`） | 白名单 59 条（T-07/T-08/T-09/T-10 登记），`check_external_deps` 已可用 | 差异：T-11 的 38 条未登记 → `verify_deps` 红（F-05） | 在 `contracts.py` 追加 38 条 `ExternalDependency(...)`；**不改**判定逻辑 |
| 骨架期检查项移除（`SI-E-43`） | `SKELETON_PHASE_CRATES` 含 `sc-ingest`；实测 `checked=8`（F-08） | 差异：一旦 `lib.rs` 出现 `use `/`struct ` 或超 15 行即红 | 实现提交内把 `sc-ingest` 移出集合（`checked` 8→7），断言本体保留 |

### 1.1.3 需要新增的功能与接口

**A. 启动与句柄（`handle` + `config`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| `bootstrap(config) -> Result<Bootstrap, BootstrapError>` | `IngestConfig`（§2.2.2） | `Bootstrap`：`endpoint{host,port}` + `SecretToken` + `IngestServer` | 配置校验 → 生成 token → 绑定 → 取实际端口 → 置 `Ready` → 启动 serve 任务 → 交付 | `tokio`、`axum` |
| `Bootstrap::split()` | `self` | `(Credential, IngestServer)` | 把 token 与可 Clone 的控制面分开，缩小泄露面 | — |
| `IngestServer::shutdown()` | — | `()`（幂等） | 触发关闭 → ≤1 s 内停止接受 + 释放端口 | `tokio::sync::Notify` |
| `IngestServer::stats()` | — | `IngestStats`（§2.3.2） | 只读计数快照 | — |

**B. HTTP 面（`http::router` / `dispatch` / `guard` / `body` / `payload` / `reply` / `observe`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 路由装配 | `AppState` | `axum::Router` | `route("/ingest", any(dispatch))` + `fallback(405)` | `axum::routing` |
| 判定链 | `Request` + `AppState` | `Response` | 方法 → 头唯一性 → Host → 凭据（原子消费）→ Origin → Content-Type → 限额 → 载荷 | — |
| 来源校验 | `HeaderMap` + `Endpoint` + `origin_allowlist` | `Result<(), Reject>` | 纯函数、逐字节匹配、短路 | — |
| 体读取与限额 | `Request` | `Bytes` 或 `Reject` | `Content-Length` 预检 → `DefaultBodyLimit::max(5MiB)` → `Bytes::from_request` → 匹配 `LengthLimitError` | `axum` |
| 载荷校验 | `&[u8]` | `Payload{url,html}` 或 `Reject` | JSON 流式反序列化（未知字段拒绝）+ 字段规则 | `serde_json`（`U-03`=A：直接依赖、禁 `derive`） |
| 拒绝映射 | 内部 `Reject` | `Response` | 封闭码 → 状态 + `{code,message,detail?}` | — |
| 观测计数 | 事件 | `IngestStats` 增量 | 阶段 + 码计数；不写文件、不含 token/正文 | — |

**C. 测试支撑（`tests/si_support`）**

| 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| 原始 HTTP 客户端 | `port` + 原始字节 | 解析后的状态行/头/体 | `TcpStream::connect` → 写 → 读到 `Content-Length` 或 EOF | **仅标准库**（`SI-Q-12`） |
| 快照工具 | 路径 | 条目集合 | `std::fs::read_dir` 计数（**只读**，仅测试侧使用）、`std::process::Command` 读 RSS | 标准库 |
| 并发/超时夹具 | 时长/线程数 | 观测结果 | 线程 + `TcpStream` 分片发送 | 标准库 |

## 1.2 存量功能详细分析

### 1.2.1 `sc-ingest` 骨架（`crates/sc-ingest/src/lib.rs`，3 行）

- **接口契约**：无导出项。三行 `//!` 分别声明职责（本地接收服务）、组件（A1 局部）、**不做**（不解析正文、不调用模型、不直接写业务表）。
- **约束**：`check_crate_header`（`scripts/check_repo_hygiene.py:96-108`）要求入口同时含 `//!` 与「不做」字样，`entries` 必须为 9；改造 `lib.rs` 时必须保留这两项（`SI-E-43` 亦要求保留）。
- **扩展点**：无钩子、无 trait；扩展方式为新增模块并由 `lib.rs` 以 `mod` + `pub use` 暴露。**注意**：一旦出现 `use `（`BUSINESS_KEYWORDS` 之一，F-14），`check_skeleton_size` 即红，故必须与「移除 `sc-ingest`」同提交。

### 1.2.2 `crates/sc-ingest/Cargo.toml` 与版本解析

- 直接依赖：`axum = "0.8.9"`（caret）、`tokio = "1.45.1"`（caret）、`sc-core = { workspace = true }`。
- 解析结果（F-07）：`axum 0.8.9`、`axum-core 0.5.6`、`tokio 1.54.1`。
- **约束 1**：`axum` 未声明 `features` → 取默认集（F-09），**不含 `http2`**；任何实现都**不得**追加 `features = ["http2"]`（否则 hyper 编 `h2`，HTTP/2 变为可用，违反 `SI-E-23`/`SI-A-07`、`SI-Q-06`）。
- **约束 2**：`Bytes` 提取器默认 2 MB（F-13）；不显式设置上限时，5 MiB 中 3 MiB 的合法载荷会被判 413，属实现缺陷而非规格行为。
- **约束 3**：workspace lint `clippy::unwrap_used = "deny"`（F-17）→ 实现与测试均不得用 `unwrap()`/`expect()` 处理可失败路径（测试可用 `assert!(matches!(...))` 或显式 `match`）。

### 1.2.3 `sc-core` 的可复用面与使用边界

- **可用**：实体 ID 类型的**表示契约**（`SourceId` 等的比较/展示）与 `DomainError` 的**表示**（`sc_core_domain/spec.md` §1.3 `O-2`/`O-3`）。
- **不可用**：任何 IO、时钟、随机源（§1.4-6）；`DomainError` **不得**充当传输层拒绝类型（`SI-E-42`，§6.6.1-7）——T-11 的拒绝码是 `ingest.*` 独立体系。
- **结论**：T-11 对 `sc-core` 的实际使用面**趋近于零**；设计中不引入 `sc-core` 类型到 HTTP 层（`SI-D-15`）。保留依赖边仅为满足 `workspace_skeleton/spec.md` §5.2.1-3 的登记矩阵（`check_edge_set` 要求该边存在，`allowed=21 actual=21`）。

### 1.2.4 门禁脚本的接口契约（实现必须对齐的机器判定）

| 门禁 | 判定内容 | 对 T-11 的硬约束 | 代码位置 |
| --- | --- | --- | --- |
| `check_member_set` / `check_member_paths` | 9 个成员、路径为 `crates/<name>/Cargo.toml` | 不得新增第 10 个 crate | `scripts/verify_deps.py:74-101` |
| `check_edge_set` | 实际 workspace 边与 `spec.md` §5.2.1-3 表格双向差集为空（21 条） | `sc-ingest → sc-core` 保留；不得新增其它内部边 | `scripts/verify_deps.py:103-137` |
| `check_dev_edges` | `dev_edges=0 build_edges=0` | 不得为测试加 `[dev-dependencies]`（`SI-Q-12`） | `scripts/verify_deps.py:217-237` |
| `check_external_deps` | 外部包**名集合**与白名单双向差集为空 | 38 条必须登记；**版本/许可证不参与判定**（F-15） | `scripts/verify_deps.py:239-258` |
| `check_file_whitelist` | L1–L5 分层；L1 允许 `crates/` 下 `.rs` | 新增 `src/**/*.rs` 与 `tests/**/*.rs` 均允许 | `scripts/check_repo_hygiene.py:36-60` |
| `check_forbidden_artifacts` / `check_cloud_keyword` / `check_abs_path` | 禁止产物 0、红线词 0、绝对路径 0 | 源码与测试**不得**出现 `/Users/`、`/home/` 字面量；不得出现红线词 | `scripts/check_repo_hygiene.py:63-103` |
| `check_crate_header` / `check_skeleton_size` | `entries=9`；骨架期 crate 入口 ≤15 行且无 7 类关键字 | 实现提交内移除 `sc-ingest`；`entries` 仍为 9 | `scripts/check_repo_hygiene.py:85-136` |
| `check_script_stdlib_only` / `check_py_deps_empty` | 脚本仅标准库、零第三方 | 白名单补法只能改 `contracts.py` 数据，不得引第三方 | `scripts/check_repo_hygiene.py:139-161` |
| `FROZEN_CONTRACT_SHA256` | 由 `spec.md` §5.2.1-3 表格块计算 | **补白名单不改该表格** → 哈希不变（`1a813c76…`） | `scripts/verify_deps.py:66-72` |

### 1.2.5 存量约束汇总（设计不得越过的边界）

1. **依赖集合**：外部 crate 集合已由 38 条决定；新增直接依赖**不新增 crate 名**（`serde`/`serde_json` 已在树内，`U-03`=A）。
2. **平台**：仅 `127.0.0.1`（IPv4）；`windows-sys`/`wasi` 为条件依赖，属既有传递树，不因 T-11 变化。
3. **构建**：`cargo metadata --offline` 必须保持通过；不得要求联网拉取新 crate。
4. **测试**：`check_dev_edges` 为 0；测试只可用标准库 + 已登记普通依赖（`axum`/`tokio`/`serde_json`）。
   - 实测（F-07 同源 `cargo metadata` 的 `resolve.nodes`）：`tokio` 已启用的 feature 集为 `default, libc, macros, mio, net, rt, socket2, sync, time, tokio-macros, windows-sys`，**不含 `rt-multi-thread`**。故 `#[tokio::test]` 可用，但 **flavor 只能是 `current_thread`**；需要真实并发的用例用 `std::thread::spawn` + 每线程自建 `current_thread` runtime，或纯 `std::net::TcpStream` 阻塞客户端（推荐，见 `SI-D-18`）。
   - `serde` 已启用 feature 为 `default, std`，**不含 `derive`**；`serde_derive` **不在** `packages=107` 内。因此实现**不得**使用 `#[derive(Deserialize)]`（会新增外部 crate 名），只能手写 `Deserialize`（`SI-D-11`）。
---

# 二、增量设计方案

> 本章把 §一 的 44 条 EARS 落成可实现的模型、接口与文件边界。**不含**逐行代码与伪代码；签名与 JSON 片段仅用于表达契约。

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor "宿主进程\n(T-01 后续 / 测试桩)" as Host
actor "本地投递方\n(插件 T-12 后续 / si_support 客户端)" as Poster
node "操作系统网络栈\n(TCP 回环)" as OS
node "门禁工具链\nverify_deps / check_repo_hygiene" as GATE

rectangle "sc-ingest（同进程库）" as ING {
  [bootstrap 句柄] as H
  [HTTP 判定链] as P
}

Host --> H : 进程内函数调用（一次）
H --> Host : 实际端口 + 一次性 token（同进程句柄）
Poster --> P : POST /ingest，HTTP/1.1，明文 TCP（每会话 1 次投递）
P --> Poster : 202 / 4xx / 5xx + ingest.* 码
P --> OS : 仅 bind 127.0.0.1 + accept（100% 入站）
GATE --> ING : cargo metadata / 源码检索（只读，低频）
@enduml
```

- 上游：宿主（同进程、单次启动/停止调用）与投递方（跨进程 TCP 回环、每次投递一条请求）。
- 下游：**无**。`sc-ingest` 不做任何出站连接、不做 DNS、不连数据库/模型（`SI-E-38`）。
- 中间件：无消息队列、无缓存、无文件（`SI-E-39`）。
- 跨进程协议：仅 HTTP/1.1 明文（无 TLS、无 HTTP/2，见 `SI-D-12`）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "sc-ingest" {
  [lib.rs\n入口/导出] as LIB
  [config::IngestConfig] as CFG
  [token::SecretToken + TokenSlot] as TOK
  [state::ServiceState\n(状态机/计数/准入/载荷)] as ST
  [handle::bootstrap\n(Bootstrap/Credential/IngestServer)] as HDL
  package "http" {
    [router] as RT
    [dispatch\n(判定链单点)] as DIS
    [guard\n(Host/Origin/CT/头唯一性)] as GRD
    [body\n(限额+读体)] as BDY
    [payload\n(JSON Visitor)] as PL
    [reply\n(码表+错误体)] as RPY
    [observe\n(计数)] as OBS
  }
}
LIB --> RT
LIB --> HDL
RT --> DIS
HDL --> ST
HDL --> TOK
DIS --> GRD
DIS --> BDY
DIS --> RPY
DIS --> OBS
BDY --> PL
GRD --> CFG
ST --> CFG
note right of RT : 无 tower 中间件栈；\nDefaultBodyLimit 以 apply 方式局部生效
@enduml
```

**文件清单与行数上限**（上限为"单文件可被一次评审读完"的工程约束，**不是**规格条款；不含内联 `#[cfg(test)]` 行数，与 T-07/T-08 同口径）

| # | 文件 | 状态 | 职责 | 可见性 | 行数上限 | 主要对外项 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `crates/sc-ingest/src/lib.rs` | 改写 | 保留 `//!` 三行职责+"不做"；`mod` 声明；`pub use` 导出（**≤60 行**，移除骨架项后不再受 15 行限制） | `pub` | **≤ 60** | `bootstrap`、`IngestConfig`、`Bootstrap`、`SecretToken`、`IngestServer`、`IngestStats`、`BootstrapError` |
| 2 | `src/config.rs` | 新增 | 配置项封闭集合、默认值、越界校验、Origin 白名单格式校验 | `pub(crate)` | **≤ 220** | `IngestConfig`、`ConfigError` |
| 3 | `src/token.rs` | 新增 | 熵源读取、base64url 编码、`SecretToken`（Debug 屏蔽、不 Clone）、常量时间比较、`TokenSlot` 原子校验+消费 | `pub`（`SecretToken`）/`pub(crate)`（其余） | **≤ 200** | `SecretToken`、`TokenSlot::verify_and_consume` |
| 4 | `src/state.rs` | 新增 | 生命周期状态机（`Starting/Ready/Stopped`）、`AtomicU64` 计数数组、准入闸（`Semaphore`）、已接收集合（容量 1） | `pub(crate)` | **≤ 180** | `ServiceState`、`IngestStats` |
| 5 | `src/handle.rs` | 新增 | `bootstrap` 全流程（校验→token→bind→ready→spawn→交付）、`Bootstrap/Credential/IngestServer`、停机（≤1 s） | `pub` | **≤ 240** | `bootstrap`、`Bootstrap`、`IngestServer` |
| 6 | `src/http/mod.rs` | 新增 | 子模块声明与 `http` 内部可见性收口 | `pub(crate)` | **≤ 40** | 无 |
| 7 | `src/http/router.rs` | 新增 | `Router` 装配：`route("/ingest", any(dispatch))`、`fallback(405)`、不启用任何 CORS 层 | `pub(crate)` | **≤ 160** | `router()` |
| 8 | `src/http/dispatch.rs` | 新增 | 判定链**唯一**实现处：方法 → 头唯一性 → Host → 准入闸 → 凭据 → Origin → Content-Type → 限额 → 载荷 | `pub(crate)` | **≤ 220** | `dispatch()` |
| 9 | `src/http/guard.rs` | 新增 | Host 精确匹配、Origin 白名单/网页源、Content-Type 解析、关键头唯一性扫描（纯函数） | `pub(crate)` | **≤ 240** | `check_host`、`check_origin`、`check_content_type`、`scan_duplicates` |
| 10 | `src/http/body.rs` | 新增 | `Content-Length` 预检、`DefaultBodyLimit::apply(5 MiB)`、`Bytes::from_request`、`LengthLimitError`→413、`UnknownBodyError`→500 | `pub(crate)` | **≤ 160** | `read_body` |
| 11 | `src/http/payload.rs` | 新增 | 手写 `Deserialize`（Visitor）读 `url`/`html`、拒未知字段、字段规则（非空/≤2048/无控制字符） | `pub(crate)` | **≤ 180** | `Payload`、`parse_payload` |
| 12 | `src/http/reply.rs` | 新增 | 封闭 `RejectCode` 枚举（20 项）、`status()` 单点映射、错误体 `{code,message,detail?}`、成功回执 | `pub(crate)` | **≤ 200** | `RejectCode`、`respond` |
| 13 | `src/http/observe.rs` | 新增 | 拒绝/接收事件 → 计数；单行 ≤200 字符、无 token/URL 全文/正文 | `pub(crate)` | **≤ 140** | `record_reject`、`record_accept` |
| | **`src` 上限合计** | | | | **≤ 2,240** | |
| 14 | `crates/sc-ingest/tests/si_support/mod.rs` | 新增 | 原始 HTTP 客户端（`TcpStream`）、响应解析、快照/RSS 工具、并发/慢速夹具 | 集成测试 | **≤ 260** | `send_raw`、`Response`、`tmp_snapshot`、`rss_kib` |
| 15 | `tests/si_boot.rs` | 新增 | 回环绑定、端口值域与随机性、启动失败 | 集成测试 | **≤ 200** | 6 个 `si_boot_*` |
| 16 | `tests/si_lifecycle.rs` | 新增 | 就绪、停机释放、重绑、重复启动（内部） | 集成测试 | **≤ 200** | 5 个 `si_lifecycle_*` |
| 17 | `tests/si_token.rs` | 新增 | token 形态/唯一性/缺失/非法/重放/并发/常量时间 | 集成测试 | **≤ 220** | 7 个 `si_token_*` |
| 18 | `tests/si_secret.rs` | 新增 | token 不落响应体/不落日志/Debug 屏蔽 | 集成测试 | **≤ 180** | 4 个 `si_secret_*` |
| 19 | `tests/si_origin.rs` | 新增 | Host 矩阵、Origin 白名单、网页源、缺省 Origin、重复头、Content-Type、顺序短路、`OPTIONS`、HTTP/2 | 集成测试 | **≤ 240** | 10 个 `si_origin_*` |
| 20 | `tests/si_limit.rs` | 新增 | 413（声明/流式）、431、408、429、1,000 次拒绝后资源回收 | 集成测试 | **≤ 240** | 6 个 `si_limit_*` |
| 21 | `tests/si_map.rs` | 新增 | 码表逐行、错误体三字段、无 2xx 包装、注入 500 | 集成测试 | **≤ 240** | 4 个 `si_map_*` |
| 22 | `tests/si_boundary.rs` | 新增 | 零外访、零临时写、零部分接收、内部依赖边界 | 集成测试 | **≤ 200** | 5 个 `si_boundary_*` |
| | **`tests` 上限合计** | | | | **≤ 1,980** | |
| | **总计（22 文件）** | | | | **≤ 4,220** | |

> **v0.2 注（`U-07`=A）**：上表 22 个文件与各行上限**不变**。v0.1 曾把「自写 `serve::Listener` 窥探 h2 前言」列为 `U-07` 的 B 方案（约 60 行），但该实现**从未进入**本清单；改采 A 后仍**不新增任何文件**、不新增 `src`/`tests` 上限。

**模块依赖规则（单向，不得回指）**：
1. `lib.rs` 只做 `mod` 声明与 `pub use`，**不含**业务逻辑；`//!` 三行与"不做"声明保留（`check_crate_header`，`SI-E-43`）。
2. `http::*` → `state`/`token`/`config` 单向；`handle` → `state`/`token`/`config`/`http::router`；`http::*` **不得**依赖 `handle`（避免句柄与请求路径成环）。
3. 判定链**只存在**于 `http::dispatch`（`SI-E-23` 的"源码中单点可定位"）；`guard` 只提供无副作用的判定函数；`reply` 只做映射，不做判定。
4. 拒绝码**只存在**于 `http::reply::RejectCode`（`SI-E-31`）；其它模块不得拼接 `ingest.*` 字符串。

### 2.1.3 实现设计

#### （1）启动与生命周期状态机（`SI-E-01`…`08`）

```plantuml
@startuml
[*] --> Starting : bootstrap() 入口
Starting --> Starting : 配置校验失败 / token 生成失败 / bind 失败
Starting --> Failed : 返回 BootstrapError（fail-closed）
Starting --> Ready : bind 成功 + local_addr 取值域通过 + serve 任务已 spawn
Ready --> Stopped : shutdown() 或被 abort
Ready --> Failed : 运行时不可恢复错误（serve 任务 panic/IO 错误）
Failed --> [*]
Stopped --> [*]
note right of Starting : 期间服务值 ready=false；\n外部 HTTP 不可达（未开始 accept）
note right of Ready : ready=true；ready_events 计数=1
@enduml
```

- 绑定：`tokio::net::TcpListener::bind(SocketAddr::from(([127,0,0,1], cfg.port)))`；成功后 `local_addr()` 取实际端口，校验 `1024..=65535`（`SI-E-05`）。**不换端口、不重试**（`SI-E-04`）。
- 就绪：`bootstrap` 在 **spawn 之前** 把状态置 `Ready` 并把 `ready_events` 计数置 1（`SI-E-03` 的"一次且仅一次"由 `OnceLock`/`AtomicBool` 保证）。
- `Starting` 期间外部不可达（accept 未启动），`ingest.not_ready`（503）只在**进程内单测**可构造（`U-08`=A，`Starting`/`already_started` 以单测证据登记，见 §2.10）。
- 停机：`shutdown()` 置 `Stopped` → `Notify` 唤醒 → `axum::serve(...).with_graceful_shutdown(...)` 停止 accept → 等待 serve 任务；**给 1 s 上限**，超时 `JoinHandle::abort()`（`SI-E-07`）。abort 后 listener 立即 drop → 端口释放；在途连接随任务取消关闭。仍在处理中的请求若能在 1 s 内写出响应，则返回 503 `ingest.shutting_down`（`spec.md` §7.3）。

#### （2）请求判定链（`SI-E-23`，唯一实现处 `http::dispatch`）

| 阶段 | 判定内容 | 失败码 / 状态 | 是否读体 |
| --- | --- | --- | --- |
| 0 路径/方法 | 仅 `POST` 且路径 `/ingest` | `ingest.method_not_allowed` / 405（含 `Allow: POST`） | 否 |
| 1 头唯一性 | `scan_duplicates`：`Origin`/`Content-Type`/`X-Ingest-Token` 多值即拒绝（**应用层可见头**；`Host`/`Content-Length`/`Transfer-Encoding` 的重复由解析层先行 400，见 `U-04`=A） | `ingest.header_ambiguous` / 400 | 否 |
| 2 Host | 逐字节等于 `127.0.0.1:<bound_port>` | `ingest.host_rejected` / 403 | 否 |
| 2.5 准入闸 | `Semaphore::try_acquire_owned()`（**不等待**） | `ingest.too_many_requests` / 429 | 否 |
| 3 凭据 | `X-Ingest-Token` 存在 + 格式 + 常量时间比较 + **原子消费** | `ingest.token_missing`/`ingest.token_invalid` / 401 | 否 |
| 4 Origin | 缺省按配置；存在按白名单精确匹配；网页源一律拒 | `ingest.origin_missing`/`ingest.origin_rejected` / 403 | 否 |
| 5 Content-Type | `application/json`（可选 `; charset=utf-8`） | `ingest.content_type_unsupported` / 415 | 否 |
| 6 限额 | `Content-Length` 预检 + 头部逻辑字节数 + 读体累计 | `ingest.body_too_large`/`ingest.headers_too_large` / 413/431 | **是（仅本阶段）** |
| 7 载荷 | 手写 Visitor 解析 + 字段规则 | `ingest.invalid_payload` / 400 | 已读完 |
| 8 成功 | 写入已接收集合（容量 1）+ 计数 | `202` + `ingest.accepted` | — |

- **阶段 2.5 的位置是对 `spec.md` §6.3.1-7 顺序表的偏移**：若把并发闸放在凭据之后（原「限额」位置），被 429 的请求会先消费唯一 token，导致宿主永久失去入口。`U-08` 已裁决为 **A** 并写入 `spec.md` v0.3（§6.3.1-7 增补、`SI-E-28`、§6.3.2/§6.2.2 时序、§6.4.3-3）：准入闸先于凭据，**被 429 的请求不消耗 token**，拒绝码与阶段标签不变（`limit`）。
- 任一阶段失败即**短路**；拒绝码只反映第一个失败阶段（`SI-E-23`）。

#### （3）一次性 token 的校验与消费（`SI-E-09`…`16`）

```plantuml
@startuml
participant "dispatch" as D
participant "TokenSlot\n(Mutex<TokenState>)" as T

D -> T : verify_and_consume(candidate)
T -> T : lock()（std::sync，临界区无 await）
alt state.consumed
  T --> D : Invalid
else 长度不符
  T -> T : 仍执行全量比较路径（固定轮数）
  T --> D : Invalid
else 常量时间比较命中
  T -> T : consumed = true（同临界区）
  T --> D : Accepted
else 未命中
  T --> D : Invalid
end
@enduml
```

- **生成**：32 字节 CSPRNG → base64url（无 padding）= **43 字符**，字符集 `A–Z a–z 0–9 - _`（`SI-E-10`）。生成失败 → `BootstrapError::TokenGenFailed`（fail-closed）。
- **熵源**：`U-01`=**A** 已定稿（§2.10）。采用「`/dev/urandom` **只读**打开、读 32 字节、立即关闭」，**不创建/写入任何文件**；与 `SI-E-39` 的静态检索口径（`std::fs` 命中 0）的冲突按 A 方案消解：`SI-A-11` 检索**排除 `token.rs` 唯一只读熵源行**，其余命中 0，并在验收报告标注「只读、不写」。
- **比较**：自实现 `ct_eq`（等长 + 逐字节异或累积 + `core::hint::black_box` 防优化）；**不使用** `==`（`SI-E-13` 的检索口径）。
- **消费**：`Mutex` 内「比较 + 置位」原子化；临界区**不含 await**（用 `std::sync::Mutex` 而非 `tokio::sync::Mutex`）。
- **重放**：`consumed=true` 后一律 `Invalid`，对外与"从未存在"不可区分（`SI-E-15`）。
- **可用性代价**：token 在阶段 3 被消费后，后续阶段（Origin/Content-Type/限额/载荷）失败**不恢复** token。这与 `SI-Q-03` 的一次性语义一致，登记为 `R-06`。

#### （4）请求体限额与读体（`SI-E-25`、`SI-E-29`）

| 层 | 机制 | 结果 |
| --- | --- | --- |
| L0 声明长度 | 读 `Content-Length`；若解析为整数且 `> max_body_bytes` | **不读体**，立即 413 `ingest.body_too_large` + `detail.limit=5242880` |
| L1 流式上限 | `DefaultBodyLimit::max(max_body_bytes).apply(&mut req)`，再 `Bytes::from_request(req, &())` | 超限在累计处**立即**终止（`http_body_util::Limited` 语义），不读全量 |
| L2 错误归因 | `Err(BytesRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_)))` | 413 `ingest.body_too_large` |
| L3 其它读体错误 | `FailedToBufferBody::UnknownBodyError(_)`（客户端中止/解码错误） | 500 `ingest.internal_error`（`SI-E-34`），且**不**把已读片段放入已接收集合 |
| L4 头部上限 | 对 `HeaderMap` 计算「name 长度 + value 长度 + 4」之和，`> max_header_bytes` | 431 `ingest.headers_too_large` + `detail.limit`（见 `U-05`：这是**逻辑字节数**，非线上字节数） |

- 内存：`Bytes` 为引用计数视图，不额外复制；载荷解析只保留 `url`（≤2,048 B）与 `html`（≤5 MiB）两份字符串 → 峰值 ≈ body + html ≈ 2 × `max_body_bytes`（`§5.1-4`）。
- 被拒绝请求的 `Bytes` 在响应构造后 drop，连接按 `Connection: close` 关闭（`SI-E-29`）。

#### （5）总时长上限（`SI-E-27`）

- 落点：`dispatch` **第一行**（即 axum handler 入口）内 `tokio::time::timeout(Duration::from_millis(cfg.request_timeout_ms), inner)`，覆盖「读体 + 解析 + 响应构造至写出完成」。
- **起点口径（`U-06`=A 已定稿，与 `spec.md` v0.3 `SI-E-27`、§6.4.2/§6.4.3-2、§7.2 一致）**：计时从**请求进入 handler** 起算，**不覆盖**请求头读取阶段。
- 超时：返回 408 `ingest.request_timeout` + `Connection: close`，随后任务结束、连接关闭、准入闸释放。
- **读头阶段的兜底**：`axum::serve` 不暴露 hyper 的 `header_read_timeout`，故头部慢速（Slowloris）**不以时间为界**，只由 HTTP/1 解析器的**缓冲上限**（hyper 默认 `max_buf_size` 与请求头计数上限）兜底：超限即解析层 400 + 关闭连接（无 `ingest.*` 码）。该缺口**不改规格**，在验收报告中单列「头部阶段无时间上限」为未覆盖项（`R-03`、`U-06`）。

#### （6）并发上限（`SI-E-28`）

- `ServiceState` 持有 `Arc<Semaphore>`，容量 `max_concurrency`（默认 1）。
- `dispatch` 在阶段 2.5（Host 之后、凭据之前）`try_acquire_owned()`：失败 → 429，**不排队**；成功则 `OwnedSemaphorePermit` 随 `dispatch` 结束释放（含超时/拒绝/panic 展开路径）。
- **闸先于凭据的直接后果**：429 路径**根本不进入阶段 3**，因此不会触碰 `TokenSlot`、**不消耗一次性 token**（`SI-E-28` 增补、`SI-E-14` 语义保持）。这一时序与 `spec.md` v0.3 §6.3.2 时序图、§6.2.2 时序、§6.4.3-3 一致；对应断言见 `si_limit_concurrency_429` 与 `si_token_use_concurrent_2`（§2.6.1）。
- 超限回应在 **1 s 内**关闭连接并释放缓冲（`Connection: close`，与 `SI-E-29` 同一机制）。

#### （7）HTTP/2 与 `OPTIONS`（`SI-Q-06`、`SI-E-23`）

- **HTTP/2 关闭方式（`U-07`=A，已定稿）**：**不启用** `axum` 的 `http2` feature（F-09/F-10），hyper 侧 `h2` 不编译；**不自写 `axum::serve::Listener`**、不做 h2 前言窥探、不加任何 feature。h2c prior-knowledge 报文（`PRI * HTTP/2.0\r\n\r\nSM\r\n\r\n` 前言 + 帧）由 hyper **HTTP/1 解析器**判为非法请求：**400 + 关闭连接**，不进入 axum handler，也**不带 `ingest.*` 码**。
- **取证方式（可复核、无需运行服务）**：
  1. 取本地缓存 `~/.cargo/registry/src/index.crates.io-*/axum-0.8.9/Cargo.toml` 的 `[features]`：`default` 集不含 `http2`；`http2 = ["dep:hyper", "hyper?/http2", "hyper-util?/http2"]` 仅在显式启用时生效。
  2. 取 `axum-0.8.9/src/serve/mod.rs`：`builder.http2().enable_connect_protocol()` 位于 `#[cfg(feature = "http2")]` 分支，未启用时仅装配 `http1`。
  3. 运行期取证：`si_origin_http2_rejected`（§2.6.1）只断言「连接在 1 s 内关闭（EOF/RST）且**无 2xx**」，**不断言**响应体含 `ingest.*` 码——这正是 A 方案的口径（解析层拒绝）。
- `Upgrade: h2c` / `HTTP2-Settings`：报文能被 HTTP/1 解析器接受时，应用层显式拒绝 → 405 `ingest.method_not_allowed`（视同"协议/方法不被允许"）；若因解析层先行拒绝而不可达，则以「连接被拒」为证据，口径同上。
- **`OPTIONS` → 405**：`route("/ingest", any(dispatch))` 让 `OPTIONS` 进入 dispatch，阶段 0 判定方法非 `POST` → 405 + `Allow: POST`；**不返回任何 CORS 头**（尤其不得 `Access-Control-Allow-Origin: *`）。
- 未知路径：`Router::fallback` 同样返回 405 `ingest.method_not_allowed`（规格未定义 404，不引入新码）。

#### （8）观测（`SI-E-24`、`§5.4-2/3`）

- 计数：`ServiceState.counters: [AtomicU64; RejectCode::COUNT]` + `received_count` + `ready_events`。
- 单行事件（可选）：`event=reject stage=host code=ingest.host_rejected bytes=0`（≤200 字符，无 token、无 URL 全文、无 html 片段）。
- **不使用** `println!`/`eprintln!`/`tracing::` 宏（`SI-E-16` 的检索口径为 0 命中）；axum 内部 `tracing` 事件在本 crate 未初始化 subscriber，不产生输出。

## 2.2 接口设计

### 2.2.1 总体设计

| 分类 | 接口 | 稳定性 | 版本策略 |
| --- | --- | --- | --- |
| 库 API（宿主） | `bootstrap`、`IngestConfig`、`Bootstrap`、`Credential`、`IngestServer`、`IngestStats`、`BootstrapError`、`SecretToken` | **实验**（T-11 首个切片；T-01 接管前可调整） | 不承诺 SemVer；变更须回写本文档与 `spec.md` |
| HTTP API（投递方） | `POST /ingest` + 16 个 HTTP 拒绝码 + 4 个启动码 + 1 个成功码 | **稳定**（码表封闭，`SI-E-31`） | 新增码必须同步 `spec.md` §7.3 与 `SI-A-09`；**不得**改既有码语义 |
| 测试支撑 | `tests/si_support`（不进库导出面） | 内部 | 随测试演进 |

### 2.2.2 接口清单（库 API）

```text
pub struct IngestConfig {
    pub port: u16,                     // 0..=65535；默认 0
    pub token_length: usize,           // 默认 43；22..=128
    pub max_body_bytes: usize,         // 默认 5_242_880；1_024..=33_554_432
    pub max_header_bytes: usize,       // 默认 16_384；1_024..=65_536
    pub request_timeout_ms: u64,       // 默认 10_000；100..=60_000
    pub max_concurrency: usize,        // 默认 1；1..=32
    pub origin_allowlist: Vec<String>, // 默认空；元素须以 chrome-extension:// 开头
    pub allow_missing_origin: bool,    // 默认 true
    // bind_addr 不暴露为可变项：固定 127.0.0.1（accept_localhost_alias 固定 false）
}

pub async fn bootstrap(config: IngestConfig) -> Result<Bootstrap, BootstrapError>;

impl Bootstrap {
    pub fn endpoint(&self) -> Endpoint;          // host 恒为 "127.0.0.1"，port = 实际监听端口
    pub fn token(&self) -> &SecretToken;          // 同进程交付；不得写入日志/文件/env
    pub fn into_parts(self) -> (Credential, IngestServer);
}

pub struct Credential { /* 持有 SecretToken；不 Clone；不 Serialize */ }
impl Credential { pub fn token(&self) -> &SecretToken; }

pub struct SecretToken { /* 不 Clone/Copy/Display/Serialize；Debug 输出 <redacted> */ }
impl SecretToken { pub fn as_str(&self) -> &str; }   // 仅供同进程交付

pub struct IngestServer { /* Clone + Send + Sync；不含 token */ }
impl IngestServer {
    pub fn endpoint(&self) -> Endpoint;
    pub fn is_ready(&self) -> bool;
    pub fn stats(&self) -> IngestStats;
    pub async fn shutdown(&self);                  // 幂等
}

pub enum BootstrapError {
    ConfigInvalid { field: &'static str },
    TokenGenFailed,
    BindFailed { stage: &'static str },            // stage = "bind"
    HandoffFailed { stage: &'static str },         // stage = "handoff"
    AlreadyStarted { port: u16 },
    NoRuntime,                                     // 见 U-11
}
```

| 接口 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- |
| `bootstrap` | 在 tokio runtime 内调用；`config` 各项在允许范围 | 返回句柄时：端口已绑定、token 已生成、serve 任务已 spawn、`ready=true` | 配置越界 → `ConfigInvalid{field}`（= `ingest.config_invalid`）；无 runtime → `NoRuntime`（→ `ingest.internal_error`，`U-11`）；bind 失败 → `BindFailed{stage:"bind"}`（= `ingest.bind_failed`） |
| `Bootstrap::into_parts` | 一次调用 | token 所有权移交 `Credential`；`IngestServer` 保留控制面 | 无 |
| `IngestServer::shutdown` | 任意状态 | ≤1 s 内停止 accept、释放在途连接与端口；重复调用无副作用 | 无（幂等） |
| `SecretToken::as_str` | 仅同进程 | 返回明文视图；**调用方不得持久化** | 无 |

**token 不泄漏的工程约束**（`SI-E-16`）：
1. `SecretToken` **不实现** `Clone`/`Copy`/`Display`/`Serialize`；手写 `Debug` 输出 `SecretToken(<redacted; len=43>)`。
2. `IngestServer`/`IngestStats` 的 `Debug` 派生**不含** token 字段（结构上不持有）。
3. crate 内**零**日志宏（`println!`/`eprintln!`/`tracing::`/`log::`）；错误体由 `RejectCode` 生成，不拼接任何请求值。
4. 交付路径唯一：`Bootstrap::token()` / `Credential::token()`；不经过 stdout、文件、环境变量（`SI-Q-01`）。

### 2.2.3 HTTP 契约

**请求行**：`POST /ingest HTTP/1.1`。方法仅 `POST`；路径仅 `/ingest`（查询串被忽略且不参与判定；文档要求调用方不得把 token 放查询串）。

**必填/可选头**：

| 头 | 必填 | 规则 | 失败 |
| --- | --- | --- | --- |
| `Host` | **是** | 唯一值；**逐字节等于** `127.0.0.1:<bound_port>`；拒绝 `localhost`、`[::1]:p`、`127.0.0.1`（无端口）、`0.0.0.0:p`、域名、私有/公网 IP、端口不符、前导零端口、尾点 | 缺失/不符 → 403 `ingest.host_rejected`；多值 → 400 `ingest.header_ambiguous` |
| `X-Ingest-Token` | **是** | 唯一值；长度 43；字符集 `A–Z a–z 0–9 - _`；与进程内 token 常量时间比较后**立即消费** | 缺失 → 401 `token_missing`；格式/值/已消费 → 401 `token_invalid`；多值 → 400 `header_ambiguous` |
| `Origin` | 否 | 存在时必须**逐字节**命中 `origin_allowlist`；`null` 与 `http(s)://` 一律拒绝（即使误注入）；`allow_missing_origin=false` 时缺失 → 拒 | 不符 → 403 `ingest.origin_rejected`；严格模式缺失 → 403 `ingest.origin_missing`；多值 → 400 `header_ambiguous` |
| `Content-Type` | **是** | 主类型（`;` 前）大小写不敏感等于 `application/json`；参数**仅允许** `charset=utf-8`（大小写不敏感），其它参数 → 415 | 415 `ingest.content_type_unsupported`；多值 → 400 |
| `Content-Length` | 条件 | 与 `Transfer-Encoding: chunked` 二选一（由 HTTP/1.1 保证）；应用层只读取数值做预检 | 重复/冲突由解析层先行拒绝（`U-04`） |
| `Upgrade` / `HTTP2-Settings` | 否 | 出现即视为要求切换协议 | 405 `ingest.method_not_allowed`（`SI-D-12`、`U-07`=A） |

**状态码与 `ingest.*` 码表**（封闭，`SI-E-31`；与 `spec.md` §7.3 逐行一致）：

| 码 | 状态 | 阶段 | 触发 | `detail` |
| --- | --- | --- | --- | --- |
| `ingest.accepted` | **202** | 成功 | 全部通过 | `{}`（成功码；**不属于**拒绝码表） |
| `ingest.not_ready` | 503 | 就绪态 | `Starting`/`Stopped` | `{"stage":"readiness"}` |
| `ingest.shutting_down` | 503 | 就绪态 | 停机中的在途请求 | `{"stage":"readiness"}` |
| `ingest.method_not_allowed` | 405 | 方法 | 非 `POST /ingest`、未知路径、`OPTIONS`、`Upgrade` | `{"stage":"method"}` |
| `ingest.header_ambiguous` | 400 | Host | 关键头多值 | `{"stage":"header","field":"<头名>"}` |
| `ingest.host_rejected` | 403 | Host | 缺失/非回环/端口不符/含域名 | `{"stage":"host"}` |
| `ingest.token_missing` | 401 | 凭据 | 无 `X-Ingest-Token` | `{"stage":"token"}` |
| `ingest.token_invalid` | 401 | 凭据 | 格式非法/值不符/已消费 | `{"stage":"token"}` |
| `ingest.origin_rejected` | 403 | Origin | 非白名单/网页源/`null` | `{"stage":"origin"}` |
| `ingest.origin_missing` | 403 | Origin | 严格模式缺 `Origin` | `{"stage":"origin"}` |
| `ingest.content_type_unsupported` | 415 | Content-Type | 非 JSON/缺省/非法参数 | `{"stage":"content_type"}` |
| `ingest.headers_too_large` | 431 | 限额 | 头部逻辑字节超限 | `{"stage":"limit","limit":16384}` |
| `ingest.body_too_large` | 413 | 限额 | 声明或累计超 5 MiB | `{"stage":"limit","limit":5242880}` |
| `ingest.request_timeout` | 408 | 限额 | 总时长超 10 s | `{"stage":"limit","limit":10000}` |
| `ingest.too_many_requests` | 429 | 限额 | 并发超 1（准入闸在阶段 2.5） | `{"stage":"limit","limit":1}` |
| `ingest.invalid_payload` | 400 | 载荷结构 | JSON 非法/必填缺失/类型错误/空串/未知字段 | `{"stage":"payload","field":"url|html|<未知字段名>"}` |
| `ingest.internal_error` | 500 | 内部 | 读体未知错误/注入内部错误 | `{"stage":"internal"}` |
| `ingest.config_invalid` | —（非 HTTP） | 启动 | 配置越界/白名单格式非法 | `{"stage":"config","field":"<配置名>"}` |
| `ingest.bind_failed` | —（非 HTTP） | 启动 | 绑定失败 | `{"stage":"bind"}` |
| `ingest.handoff_failed` | —（非 HTTP） | 启动 | 句柄不可用/回传失败/token 生成失败 | `{"stage":"handoff"}` |
| `ingest.already_started` | —（非 HTTP） | 启动 | 重复启动 | `{"stage":"start","port":<既有端口>}` |

**错误体结构**（`SI-E-33`）：`{ "code": "...", "message": "...", "detail": { ... } }`
- `detail` 键集合**封闭**为 `stage` / `field` / `limit` / `port`；不含任何请求值、token、URL、html 片段、路径或堆栈。
- `message` 为固定英文短句（≤200 字符），**不随输入变化拼接原文**（例如 `request host is not allowed`）。
- `Content-Type: application/json; charset=utf-8`；拒绝响应带 `Connection: close`（超时/超限/并发路径）。
- 成功体：`{"code":"ingest.accepted"}`（202，无载荷回显、无回执 ID，`SI-Q-11`）。

**Content-Type 判定细节**（本设计的细化，`U-10`=A 已定稿）：
1. 取唯一值 → `split(';')` → 第 0 段 `trim()` → `eq_ignore_ascii_case("application/json")`；
2. 其余段逐个 `trim()`，只接受 `charset=utf-8`（`key=value` 两侧大小写不敏感、允许空格）；
3. 空参数段（末尾 `;`）忽略；其它参数（含 `charset=gbk`）→ 415。

## 2.3 数据模型

### 2.3.1 设计目标

| 目标 | 取值 | 论证 |
| --- | --- | --- |
| 稳态额外内存 | ≤ 8 MiB（`§5.1-4`） | 已接收集合容量 **1**（`U-09`=B）：单请求峰值 ≈ 2 × 5 MiB（`Bytes` 视图 + `html`），响应后 `Bytes` drop；空闲只保留 1 份 ≤5 MiB 的 `html` + 计数/信号量常量 < 8 MiB（核算见 §2.4 末段）。若按"N 条"保留则超预算 |
| 单请求峰值 | ≤ 2 × 5 MiB | `Bytes`（body 视图） + `html: String`（一次复制）≈ 10 MiB；**不使用 `serde_json::Value`**（树化会到 15–20 MiB） |
| 驻留期 | 进程生命周期 | 进程退出即丢弃；无文件、无数据库、无队列（`SI-E-39`） |
| 标识 | **无** | 不定义 `IngestJob`/回执 ID（`SI-Q-11`）；`Payload` 只有 `url`/`html`/`received_at_len` |
| 兼容 | 与 `sc-core` 无数据交换 | 保留依赖边满足 `check_edge_set`（21 条），不把 `sc-core` 类型带进 HTTP 层（`SI-E-42`） |

### 2.3.2 模型实现

```plantuml
@startuml
class Payload {
  url : String
  html : String
}
class ServiceState {
  phase : AtomicU8
  ready_events : AtomicU64
  received_count : AtomicU64
  rejected : [AtomicU64]
  admission : Semaphore
}
class TokenSlot {
  state : Mutex<TokenState>
}
class TokenState {
  token : Zeroizing<[u8; 43]>
  consumed : bool
}
class IngestStats {
  ready : bool
  received_count : u64
  rejected_by_code : [u64]
}
class IngestServer {
  endpoint : Endpoint
}
class Credential {
}
class SecretToken {
}
ServiceState *-- TokenSlot
ServiceState *-- Payload : "0..1 已接收集合"
IngestServer --> ServiceState : "Arc"
Credential --> SecretToken : "1"
IngestServer ..> IngestStats : "snapshot"
@enduml
```

- 关系：`IngestServer` 与 `Credential` 由 `Bootstrap` **拆分**得到（组合改为分离，token 只随 `Credential` 走）；`ServiceState` 被 `IngestServer` 与 HTTP 任务共享（`Arc`）。
- 创建/销毁：`bootstrap` 创建全部对象；`shutdown` 清空已接收集合（drop `Payload`）并置 `Stopped`；进程退出时全部释放。
- 持久化：**无**。`Payload` 不写文件、不入队、不跨进程（`SI-E-39`、`SI-Q-11`）。
- 访问：`IngestServer::take_payload() -> Option<Payload>`（`pub`，供宿主读取后腾空）——容量 1（`U-09`=B 已定稿），方法名定稿为 `take_payload`；返回后该位腾空。
## 2.4 决策记录（`SI-D-01…SI-D-24`）

| 编号 | 决策 | 备选（未采用及原因） | 理由 | 影响条款 |
| --- | --- | --- | --- | --- |
| **SI-D-01** | 路由装配为 `route("/ingest", any(dispatch))` + `Router::fallback(405)`，**单一** handler 入口 | ① `post(handler)` 分方法（非 POST 时 axum 自动 405，响应体不可控）；② 每个方法各注册一个 handler（重复判定链） | 判定顺序必须"单点可定位"（`SI-E-23`）；`any` 让 `OPTIONS`/`GET` 进入同一链，`fallback` 兜住未知路径 | `SI-E-23`、`SI-E-30`、`SI-Q-06` |
| **SI-D-02** | **不使用** `tower`/`tower-http` 中间件栈；判定链在 `dispatch` 内顺序执行；`DefaultBodyLimit` 以 `apply` 局部生效 | ① `tower-http` 的 `RequestBodyLimitLayer`/`CorsLayer`/`TraceLayer`（`tower-http` 不在 `SI-Q-02` 选型内，且会新增外部依赖）；② axum `middleware::from_fn` 分层（顺序与短路难与 §6.3.1-7 一一对应，拒绝体不可控） | 拒绝体、短路、顺序三者的唯一实现点；避免新增依赖与"隐式顺序" | `SI-E-23`、`SI-E-31`、`SI-E-33`、`SI-E-40` |
| **SI-D-03** | 请求体上限用 `DefaultBodyLimit::max(5_242_880).apply(&mut req)` + `Bytes::from_request(req, &())`；`BytesRejection::FailedToBufferBody(FailedToBufferBody::LengthLimitError(_))` → 413 | ① `axum::body::to_bytes`（Err 无法区分超限与解码错误，会把 chunked 超限误判为 500）；② 自行用 `Body::poll_frame` 累计（需 `http_body`/`futures-core` 直接依赖）；③ 依赖 axum 默认 2 MB（与 5 MiB 冲突） | `Bytes` 提取器内部用 `Limited`，超限**在读的过程中**终止；`FailedToBufferBody` 的两个变体公开可 match（F-12），可精确区分 413/500 | `SI-E-25`、`SI-E-29`、`SI-E-34`、`SI-Q-08`、`§5.1-4` |
| **SI-D-04** | 读体**之前**先做 `Content-Length` 数值预检；超限即 413 且**不读体** | 只靠流式上限（仍会读入接近 5 MiB 才终止，违反"不先读全量"的性能口径） | `§5.1-3` 要求拒绝路径 ≤5 ms 且不读体；声明长度是零成本判据 | `SI-E-25`、`SI-E-18`（不读体） |
| **SI-D-05** | 总超时落点为 `dispatch`（handler 入口）内 `tokio::time::timeout(request_timeout_ms, inner)`，**起点 = 请求进入 handler**，覆盖读体+解析+响应写出完成；读头阶段不计时，由 HTTP/1 解析器缓冲上限兜底 | ① Router 级 `middleware::from_fn` 包裹整个 service（多一层，起点仍无法前移到读头）；② hyper `header_read_timeout`（axum::serve 不暴露，需换 builder / 新依赖） | 单点、可测、无需新依赖；起点口径经 `U-06`=A 写入 `spec.md` v0.3 `SI-E-27`、§6.4.2/§6.4.3-2、§7.2；头部阶段缺口在验收报告单列（`R-03`） | `SI-E-27`、`SI-E-29`、`§6.4.3-2`、`§7.2` |
| **SI-D-06** | 并发 1 用 `Arc<Semaphore>::try_acquire_owned()`（**不排队**），闸门置于 **Host 之后、凭据之前**（阶段 2.5）；**被 429 的请求不消耗 token** | ① 放在原「限额」位置（阶段 6）：429 会先消费唯一 token，宿主永久失去入口；② 用 `Mutex<bool>` 单闸：无法表达 `max_concurrency>1` 的范围值；③ `tokio::sync::Semaphore::acquire`（会排队，违反"不等待至成功"） | 一次性 token 与并发闸的先后必须保证"被 429 的请求不消耗 token"；`try_acquire` 满足"不排队"；顺序经 `U-08`=A 写入 `spec.md` v0.3（§6.3.1-7 增补、`SI-E-28`、§6.3.2/§6.2.2 时序、§6.4.3-3） | `SI-E-14`、`SI-E-28`、`SI-E-23`、`§6.3.1-7`、`§6.4.3-3` |
| **SI-D-07** | token 状态机为 `std::sync::Mutex<TokenState>`，`verify_and_consume` 在**同一临界区**内完成比较与置位；临界区**无 await** | ① `tokio::sync::Mutex`（会跨 await 持锁，且无必要）；② `AtomicBool` + 比较（比较与置位非原子，可能两个请求同时通过）；③ 先置位再比较（非法请求会烧掉 token） | 一次成功的严格至多一次（`SI-E-14`）；`std` 锁临界区纳秒级，不阻塞 runtime | `SI-E-09`、`SI-E-13`、`SI-E-14` |
| **SI-D-08** | 常量时间比较自实现（等长 + 逐字节异或累积 + `core::hint::black_box`），全 crate 唯一比较函数 | ① `subtle` crate（不在选型/白名单）；② `==`（会提前返回，`SI-E-13` 明文禁止） | 零新增依赖；`black_box` 阻止编译器把累积优化成提前返回 | `SI-E-13` |
| **SI-D-09** | token 熵源采用 `/dev/urandom` **只读** 32 字节（打开→读→关闭），不使用 `rand`/`getrandom`/`libc` | ① `getrandom`（新增直接依赖，偏离 `SI-Q-02`）；② `libc::getrandom`/`arc4random_buf`（新增直接依赖 + 平台分支）；③ `RandomState` 派生（非 CSPRNG，不满足 `SI-E-10`） | 零新增 crate 且语义仍是"只读、不写文件"；与 `SI-E-39` 的冲突按 `U-01`=A 消解：`token.rs` 单点只读、`SI-A-11` 检索排除该行、报告标注「只读、不写」 | `SI-E-10`、`SI-E-39`、`SI-E-16`、`SI-A-11` |
| **SI-D-10** | 端口与 token 经 `bootstrap() -> Bootstrap` 同进程交付；`Bootstrap::into_parts()` 拆成 `Credential`（持 token）与 `IngestServer`（可 Clone、无 token） | ① 单一句柄同时持 token 与控制面（Clone 时 token 被复制，泄露面扩大）；② 回调式交付（宿主需注册闭包，生命周期复杂） | 用类型系统缩小 token 的持有者与生命周期；交付通道唯一 | `SI-E-02`、`SI-E-06`、`SI-E-16`、`SI-Q-01` |
| **SI-D-11** | JSON 解析：`serde_json::Deserializer::from_slice` 驱动**手写** `Deserialize`（Visitor），只接受 `url`/`html`，未知字段立即报错；**禁止** `#[derive(Deserialize)]` 与 `Value` 树 | ① `Value` 树（峰值 15–20 MiB，违反 `§5.1-4`）；② `derive` + `deny_unknown_fields`（`serde_derive` 不在依赖树，会新增 crate 名并破坏 `SI-E-40` 的 38 条口径）；③ 自写完整 JSON 解析器（~400 行，转义/UTF-8 安全风险） | 流式、内存可控、可精确产出未知字段名（`detail.field`）；不新增 crate 名 | `SI-E-30`、`SI-E-33`、`SI-E-37`、`SI-Q-06`、`SI-Q-10` |
| **SI-D-12** | 不启用 `axum` 的 `http2` feature（F-09/F-10），**不自写 Listener 窥探 h2 前言**（`U-07`=A）；h2c prior-knowledge 由 hyper HTTP/1 解析器判 **400 + 关闭连接**，不进入应用层 | ① 启用 `http2` 后在应用层拒绝（`h2` 已编译可用，违反"不支持 HTTP/2"的字面）；② 自写 `axum::serve::Listener` 在 `accept()` 内 `peek` 24 字节（~60 行 + 与 `axum::serve` accept 语义耦合，且多一条只能靠测试覆盖的私有路径） | 未编译 `h2` 即"不支持 HTTP/2"的充分条件；拒绝点在进入 handler 之前，最简、零新增代码与依赖；`SI-A-07` 以「连接被关闭 + 无 2xx」取证，取证命令见 §2.1.3（7） | `SI-E-22`、`SI-E-23`、`SI-Q-06`、`SI-A-07` |
| **SI-D-13** | 关键头唯一性扫描放在**阶段 1**（方法之后、Host 之前），一次遍历，范围**限定为应用层可见头** `Origin`/`Content-Type`/`X-Ingest-Token`；`Host`/`Content-Length`/`Transfer-Encoding` 的重复由解析层先行 400（`U-04`=A） | ① 每阶段各自检查（重复判定散落多处，顺序不稳定）；② 依赖 `HeaderMap::get` 取首值（静默接受歧义，违反 `SI-Q-06`）；③ 继续在应用层判 `Host` 重复（死代码：hyper 已先行拒绝且连接关闭） | 顺序固定、单点、失败码唯一（400 `header_ambiguous`）；范围与 `spec.md` v0.3 `SI-E-20`、§6.3.3-4、§7.3 码表一致，`SI-A-07` 验收改用**重复 `Origin`** | `SI-E-20`、`SI-E-23`、`SI-Q-06`、`SI-E-31`、`SI-A-07` |
| **SI-D-14** | 非 `POST`、`OPTIONS`、未知路径、`Upgrade: h2c` 统一 405 + `ingest.method_not_allowed`，并带 `Allow: POST` | ① 未知路径返回 404（规格未定义该码，会破坏封闭码表）；② `OPTIONS` 返回 200 预检（违反 `SI-Q-06`） | 规格只定义 405 语义；不新增码；不返回任何 CORS 头 | `SI-Q-06`、`SI-E-31` |
| **SI-D-15** | 拒绝码为封闭枚举 `RejectCode`（20 项，含 4 个非 HTTP 启动码），`status()`/`code()`/`message()`/`detail()` 单点映射；`ingest.accepted` 独立为 `AcceptCode` | ① 自由字符串（无法枚举，`SI-E-31` 不可复核）；② 复用 `sc_core::DomainError`（违反 `SI-E-42`） | 码表可枚举、`rejected_by_code` 可直接以枚举索引；错误体字段封闭 | `SI-E-31`、`SI-E-32`、`SI-E-33`、`SI-E-42` |
| **SI-D-16** | 停机用 `Notify` + `with_graceful_shutdown`；等待 serve 任务 **1 s**，超时 `abort()` | ① 只 graceful（在途慢请求可拖到 10 s，违反"≤1 s"）；② 直接 abort（在途请求无明确失败）；③ 不等待任务（端口可能未释放） | 1 s 内必释放端口；abort 使 listener 立即 drop | `SI-E-07`、`SI-E-29` |
| **SI-D-17** | 观测为 `[AtomicU64; N]` 计数 + 可选单行事件字符串；**零**日志宏 | ① `tracing`/`log` 宏（会引入输出面，`SI-E-16` 检索变复杂）；② Prometheus/指标库（新增依赖） | 计数无锁、无输出通道、无依赖；日志行参数受控 | `SI-E-16`、`SI-E-24`、`§5.4-2/3` |
| **SI-D-18** | 测试客户端用标准库 `std::net::TcpStream` 手写请求；响应按 `Content-Length`/EOF 读取 | ① `reqwest`/`hyper` 客户端（dev 依赖，`check_dev_edges` 红）；② 复用 axum 的 test 客户端（`tower::ServiceExt::oneshot`，绕过了真实端口/头/连接语义） | `SI-Q-12` 明确；只有真实 TCP 才能覆盖 Host/端口/超时/HTTP2 行为 | `SI-E-41`、`SI-E-44` |
| **SI-D-19** | 429/503/500/常量时间等**外部不可达**或需注入的路径，用 `src` 内 `#[cfg(test)] mod tests`（可访问私有）或 `#[doc(hidden)]` 测试支撑；集成测试只覆盖外部可达路径 | ① 为测试在公开 API 上开注入口（污染契约）；② 放弃这些条款的验证（`SI-A-08` 缺 429 证据） | 保持公开 API 干净，同时给出可复核证据 | `SI-E-28`、`SI-E-34`、`SI-E-03` |
| **SI-D-20** | 文件划分与行数上限按 §2.1.2 的 22 文件表（`src ≤2,240`、`tests ≤1,980`、合计 **≤4,220**） | ① 单文件放全部逻辑（不可评审、超 600 行）；② 按条款拆 44 个文件（可见性面爆炸，`pub(crate)` 泛滥） | 与 T-07/T-08/T-10 的"单文件可一次评审"口径一致；`src` 按职责、`tests` 按能力分组 | `§5.4`、`SI-E-44` |
| **SI-D-21** | 38 条白名单条目按**实测锁定版本** `=X.Y.Z` 登记，`owner_task="T-11"`，`kind` 按"直接/传递"列填写 | ① 只写主版本（`version="1"`，与既有条目的精确风格不一致）；② 不登记（门禁永红） | `SI-E-40` 要求"精确 version"；既有条目已用 `=2.6.4` 与 `0.2.191` 两种写法，本任务统一用 `=` 前缀 | `SI-E-40`、`SI-G-07` |
| **SI-D-22** | 实现提交内把 `sc-ingest` 从 `SKELETON_PHASE_CRATES` 移除（`checked` 8→7），**保留**断言本体与其它 crate 的约束 | ① 先移除再写代码（中间态 `checked=7` 但无业务代码，属"伪绿"）；② 删除整个 `check_skeleton_size`（破坏 T-06 约束） | `SI-E-43` 的原文要求；移除与实现同提交可避免任一方向的伪绿 | `SI-E-43`、`SI-G-06` |
| **SI-D-23** | `check_dev_edges` 保持 0：测试不新增 `[dev-dependencies]`/`[build-dependencies]`，全部用标准库 + 已登记普通依赖 | ① 加 `dev-dependencies` 并放宽门禁（违反 `SI-E-41`）；② 把测试放到 `sc-cli`（越界且掩盖归属） | 门禁是硬约束；测试能力完全可由标准库覆盖 | `SI-E-41`、`SI-Q-12` |
| **SI-D-24** | 测试 runtime 约束：`#[tokio::test]` 仅 `current_thread`（`rt-multi-thread` 未启用）；真实并发用 `std::thread` + 阻塞 `TcpStream`；慢速用例用 `set_read_timeout`/分段 `write` + `sleep` | ① 启用 `tokio/rt-multi-thread`（feature 变更，需重新评估 `SI-E-41` 的"依赖边"口径）；② 用 `futures` 并发（新增依赖） | 实测 feature 集（§1.2.5-4）决定；`std::thread` 足够构造"两个同时到达的请求" | `SI-E-14`、`SI-E-28`、`SI-E-27` |

**决策覆盖核对**（用户点名项 → 编号）：axum Router 与中间件顺序 = `SI-D-01/02`；并发 1 = `SI-D-06`；10 s 超时落点 = `SI-D-05`；5 MiB body 流式/限制层 = `SI-D-03/04`；HTTP/2 关闭方式 = `SI-D-12`；`OPTIONS` 405 = `SI-D-14`；重复头判定位置与范围 = `SI-D-13`。

**`SI-D-03/04` 的容量核算（v0.2；`U-09`=B，容量 1）**：单请求峰值 = `Bytes`（≤5 MiB 的引用视图，不额外复制）+ 解析出的 `html: String`（≤5 MiB）≈ **2 × 5 MiB**；响应写出后 `Bytes` drop，**稳态只保留 1 份 `Payload`**（`url` ≤2,048 B + `html` ≤5 MiB）→ ≤5.01 MiB，加计数器与信号量常量仍 **< 8 MiB**（`§5.1-4`）。`take_payload()` 取走后即腾空；新载荷替换旧载荷，`received_count` 只增不减。5 MiB 上限的取值在所有落点保持一致：`SI-E-25`、§7.2 `max_body_bytes`、`SI-Q-08`、`DefaultBodyLimit::max(5_242_880)`、`detail.limit=5242880`、`Content-Length` 预检门槛。

## 2.5 依赖治理方案

### 2.5.1 38 条未登记外部依赖（实测清单，`owner_task` 全部为 `T-11`）

> 版本取自本轮 `cargo metadata --offline` 的 `packages[].version`（F-06/F-07）；许可证取自同源 `packages[].license`。`kind` 由「`sc-ingest` 的直接声明」判定：`axum`、`tokio`、`serde`、`serde_json` 均为 `direct`（`U-03`=A 已定稿：`serde`/`serde_json` 直接使用，见 §2.10；`serde` 条目本身已在白名单，不重复登记）。

| # | 名称 | 版本（白名单写法） | 许可证（实测） | kind | 引入来源 |
| --- | --- | --- | --- | --- | --- |
| 1 | `atomic-waker` | `=1.1.2` | Apache-2.0 OR MIT | transitive | `hyper` |
| 2 | `axum` | `=0.8.9` | MIT | **direct** | 直接声明 |
| 3 | `axum-core` | `=0.5.6` | MIT | transitive | `axum` |
| 4 | `bytes` | `=1.12.2` | MIT | transitive | `axum`/`hyper` |
| 5 | `form_urlencoded` | `=1.2.3` | MIT OR Apache-2.0 | transitive | `axum`（form）/`hyper` |
| 6 | `futures-core` | `=0.3.34` | MIT OR Apache-2.0 | transitive | `axum-core`/`futures-util`/`hyper` 等 |
| 7 | `futures-task` | `=0.3.34` | MIT OR Apache-2.0 | transitive | `futures-util` |
| 8 | `futures-util` | `=0.3.34` | MIT OR Apache-2.0 | transitive | `axum`/`hyper-util` |
| 9 | `http` | `=1.5.0` | MIT OR Apache-2.0 | transitive | `axum` |
| 10 | `http-body` | `=1.1.0` | MIT | transitive | `axum-core` |
| 11 | `http-body-util` | `=0.1.5` | MIT | transitive | `axum-core`（`Limited`） |
| 12 | `httparse` | `=1.10.1` | MIT OR Apache-2.0 | transitive | `hyper`/`hyper-util` |
| 13 | `httpdate` | `=1.0.3` | MIT OR Apache-2.0 | transitive | `hyper` |
| 14 | `hyper` | `=1.12.0` | MIT | transitive | `axum`（http1） |
| 15 | `hyper-util` | `=0.1.21` | MIT | transitive | `axum`（auto builder） |
| 16 | `matchit` | `=0.8.4` | MIT AND BSD-3-Clause | transitive | `axum`（路由匹配） |
| 17 | `mime` | `=0.3.18` | MIT OR Apache-2.0 | transitive | `axum` |
| 18 | `mio` | `=1.2.5` | MIT | transitive | `tokio`（net） |
| 19 | `once_cell` | `=1.21.4` | MIT OR Apache-2.0 | transitive | `tracing-core` |
| 20 | `percent-encoding` | `=2.3.2` | MIT OR Apache-2.0 | transitive | `axum`/`form_urlencoded`/`hyper-util` |
| 21 | `pin-project-lite` | `=0.2.18` | Apache-2.0 OR MIT | transitive | `axum`/`tokio`/`futures-util` 等 |
| 22 | `ryu` | `=1.0.23` | Apache-2.0 OR BSL-1.0 | transitive | `serde_json` |
| 23 | `serde_json` | `=1.0.154` | MIT OR Apache-2.0 | **direct**（`U-03`=A） | `axum`（json）、`SI-D-11` |
| 24 | `serde_path_to_error` | `=0.1.20` | MIT OR Apache-2.0 | transitive | `axum`（form/json） |
| 25 | `serde_urlencoded` | `=0.7.1` | MIT/Apache-2.0（非 SPDX 串） | transitive | `axum`（form） |
| 26 | `slab` | `=0.4.12` | MIT | transitive | `futures-util`/`tokio`/`tower` |
| 27 | `socket2` | `=0.6.5` | MIT OR Apache-2.0 | transitive | `tokio`/`hyper-util` |
| 28 | `sync_wrapper` | `=1.0.2` | Apache-2.0 | transitive | `axum`/`axum-core`/`tower` |
| 29 | `tokio` | `=1.54.1` | MIT | **direct** | 直接声明（声明为 `1.45.1`，解析 `1.54.1`；`U-02`=A） |
| 30 | `tokio-macros` | `=2.7.2` | MIT | transitive | `tokio`（macros） |
| 31 | `tower` | `=0.5.3` | MIT | transitive | `axum` |
| 32 | `tower-layer` | `=0.3.3` | MIT | transitive | `tower` |
| 33 | `tower-service` | `=0.3.3` | MIT | transitive | `tower` |
| 34 | `tracing` | `=0.1.44` | MIT | transitive | `axum` |
| 35 | `tracing-core` | `=0.1.36` | MIT | transitive | `tracing` |
| 36 | `wasi` | `=0.11.1+wasi-snapshot-preview1` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | transitive | `mio`（非本机目标） |
| 37 | `windows-sys` | `=0.61.2` | MIT OR Apache-2.0 | transitive | `tokio`/`mio`/`socket2`（非本机目标） |
| 38 | `zmij` | `=1.0.23` | MIT | transitive | `serde_json`（浮点格式化） |

**计数核对**：38 行，与 F-05 的 `unlisted=38` 逐名一致（`syn` 的多版本不影响按名登记；`libc`/`serde` 等已在既有白名单，不在此列）。

### 2.5.2 `scripts/scverify/contracts.py` 补法

1. **追加位置**：`EXTERNAL_DEPENDENCY_WHITELIST` 元组**末尾**（现有最后一条为 `miniz_oxide`，`contracts.py:445-452`），在 `)` 之前追加 38 个 `ExternalDependency(...)`。
2. **字段与顺序**（与既有条目一致，不可换序）：`name`、`version`、`license`、`owner_task`、`kind`。
   ```text
   ExternalDependency(
       name="axum",
       version="=0.8.9",
       license="MIT",
       owner_task="T-11",
       kind="direct",
   ),
   ```
3. **写法规则**：`version` 一律 `=X.Y.Z`（含 `=0.11.1+wasi-snapshot-preview1` 这类带加号的原样值）；`license` 用**实测原文**（`serde_urlencoded` 写作 `MIT/Apache-2.0`，若 `cargo-deny` 归一后需改，按实测回填并登记）；`kind` 取 §2.5.1 列值。
4. **既有 `serde` 条目**（`contracts.py:292-297`，`version="1.0.229"`、`owner_task="T-09"`、`kind="transitive"`）：**不改 `owner_task`/`version`**，仅在条目上追加一行注释说明"T-09 引入、T-11 直接使用"（`U-03`=A），避免改动 `owner_task` 造成 T-09 台账漂移；`serde_json` 的 `kind` 按 `U-03`=A 记为 **`direct`**。
5. **判定逻辑不动**：`check_external_deps`（`scripts/verify_deps.py:239-258`）只比 `name` 集合；`FROZEN_CONTRACT_SHA256` 由 `spec.md` §5.2.1-3 表格块计算，**补白名单不改变该表格** → 哈希保持 `1a813c76…`（F-05）。
6. **不改** `deny.toml`：38 条的许可证分支全部落在现有 `allow` 内（`MIT` 覆盖 2/3/10/11/14/15/18/26/28/29/30/31/32/33/34/35/38；`MIT OR Apache-2.0` 覆盖 5–9/12/13/17/19/20/23–25/27/37；`Apache-2.0 OR MIT` 覆盖 1/21；`MIT AND BSD-3-Clause` 的两项均在 allow；`Apache-2.0 OR BSL-1.0` 的 Apache 分支在 allow；`wasi` 的 `WITH LLVM-exception` 在 allow）。`serde_urlencoded` 的非 SPDX 字符串是否被 `cargo-deny` 正确解析属**未验证**（`R-05`）。

### 2.5.3 三条门禁的处置与时序

| 门禁 | 当前 | 目标 | 处置 | 时序 |
| --- | --- | --- | --- | --- |
| `check_external_deps` | 红（`unlisted=38`） | `unlisted=0 stale=0`，`passed=9 failed=0` | 按 §2.5.2 追加 38 条 | **第 1 步**（先补账、后写码，避免"先加依赖后补账"窗口） |
| `check_dev_edges` | 绿（0/0） | 保持 0/0 | **不改**；测试不使用 `dev-dependencies` | 全程 |
| `check_skeleton_size` | 绿（`checked=8`, 含 `sc-ingest`） | `checked=7`、`entries=9`、`violations=0` | 从 `SKELETON_PHASE_CRATES` 移除 `sc-ingest`；断言本体保留 | **第 3 步**（实现提交内，与 `lib.rs` 改写同提交） |

**落地顺序（红窗口说明）**：
1. 追加白名单 → `python3 -B scripts/verify_deps.py` 期望 `passed=9 failed=0 exit=0`（此时 `sc-ingest` 仍 3 行，`check_skeleton_size` 仍绿）。
2. 写 `src/**` 与 `tests/**` → `check_skeleton_size` 会因 `use `/`struct `/超 15 行转红（**预期红窗口**，仅存在于本地未提交状态）。
3. 同提交内把 `sc-ingest` 移出 `SKELETON_PHASE_CRATES` → `checked=8→7`。
4. `python3 -B scripts/check_repo_hygiene.py` 期望 `passed=8 failed=0`、`checked=7`、`entries=9`。
5. `python3 -B scripts/verify_deps.py`、`just verify-all`、`cargo deny check` 期望全绿（**本轮不执行**）。

## 2.6 测试策略

> 用例统一前缀 `si_`（`SI-E-44`），不修改既有 `test_`/`sc4_` 用例。**本节只给清单与证明方式，不写代码，不声称任何用例已通过。**

### 2.6.1 用例清单（按能力分组）

| 用例名 | 覆盖条款 | 构造方式（`TcpStream`） | 断言要点 |
| --- | --- | --- | --- |
| `si_boot_loopback_only` | `SI-E-01` | `bootstrap()` 后连接 `127.0.0.1:<port>`；再向本机非回环地址连接 | 前者成功、后者失败；源码 `0.0.0.0` 命中 0 |
| `si_boot_port_range_20x` | `SI-E-02`、`SI-E-05` | 连续 20 次 `bootstrap`/`shutdown` | `bound_port ∈ 1024..=65535`；去重 ≥18；`endpoint.port` == 实际连接端口 |
| `si_boot_bind_fail` | `SI-E-04` | 先占端口再以固定端口 `bootstrap` | 返回 `BindFailed{stage:"bind"}`；`ready_events=0` |
| `si_boot_handoff_fail` | `SI-E-06` | 注入"句柄不可用"测试桩（`#[cfg(test)]`） | 返回 `HandoffFailed`；无监听残留 |
| `si_lifecycle_ready_once` | `SI-E-03` | 启动后读 `stats().ready` 两次 | `ready_events=1`；`Starting` 下 503 由单测覆盖（`U-08`） |
| `si_lifecycle_stop_release` | `SI-E-07` | `shutdown()` 后同端口重新 `bootstrap` | ≤1 s 内可重绑；旧 token 投递 → 401 |
| `si_lifecycle_already_started` | `SI-E-08` | 单测（库形态无重复启动入口） | `AlreadyStarted{port}`（`U-08`） |
| `si_token_gen_shape` | `SI-E-10` | 抽 1,000 次生成（单测直接调 `token`） | 长度集合大小 1（43）；字符集合法 |
| `si_token_gen_unique_20x` | `SI-E-09` | 20 次启动取值 | 互不相等；重启后旧值 401 |
| `si_token_use_missing` | `SI-E-11` | 无 `X-Ingest-Token` | 401 `token_missing`；响应体不含 token 子串 |
| `si_token_use_invalid_5cases` | `SI-E-12` | 空串/超长/非法字符/长度差 1/同长随机 | 全部 401 `token_invalid`；码一致 |
| `si_token_use_replay` | `SI-E-15` | 首次 202 后重放 | 401；两次响应体除 `detail` 外逐字节一致 |
| `si_token_use_concurrent_2` | `SI-E-14`、`SI-E-28` | `std::thread` × 2 同时投递同 token（`max_concurrency=1`） | `2xx` 计数恰 1；另一请求为 **429** `too_many_requests`（闸在阶段 2.5，`SI-D-06`/`U-08`=A），且此后**同 token 重投**仍为 202 → 证明 429 路径未消耗 token |
| `si_token_use_constant_time` | `SI-E-13` | 单测：首字符不同 vs 末字符不同各 10,000 次 | 中位数差异 ≤20%（弱断言，仅辅助）；源码无 token 直接 `==` |
| `si_secret_response_clean` | `SI-E-16` | 7 类拒绝的响应体 | token 子串命中 0 |
| `si_secret_debug_redacted` | `SI-E-16` | 单测 `format!("{:?}", secret)` | 不含明文；含 `<redacted>` |
| `si_secret_source_scan` | `SI-E-16` | 外部 `grep`（验收脚本） | `println!`/`eprintln!`/`tracing::` 命中 0 |
| `si_origin_host_matrix` | `SI-E-17`、`SI-E-18` | 正例 1 + 反例 6（域名/端口差 1/`localhost`/`[::1]`/`0.0.0.0`/无端口） | 正例通过；反例 403 `host_rejected`；不读体 |
| `si_origin_allowlist_hit` | `SI-E-19` | 注入 `chrome-extension://<id>` | 同值 202；大小写/尾斜杠/子串变体 403 |
| `si_origin_allowlist_absent` | `SI-E-19` | 不注入白名单 + 任意 Origin | 403（fail-closed） |
| `si_origin_web_denied` | `SI-E-20` | `http://127.0.0.1:<port>`、`https://example.com` | 403 `origin_rejected` |
| `si_origin_missing_default` | `SI-E-21` | 无 Origin（`allow_missing_origin=true/false`） | 默认 202；严格模式 403 `origin_missing` |
| `si_origin_duplicate_header` | `SI-Q-06` | 两个 `Origin` 值 | 400 `header_ambiguous` |
| `si_origin_content_type_matrix` | `SI-E-22` | `application/json` / `; charset=utf-8` / `Application/JSON` / `text/plain` / 缺失 / `charset=gbk` | 前三种通过；后三种 415 |
| `si_origin_order_shortcircuit` | `SI-E-23` | Host 错 + token 错 + Origin 错 | 码为 `host_rejected`（第一个失败阶段） |
| `si_origin_options_405` | `SI-Q-06` | `OPTIONS /ingest` | 405 + `Allow: POST`；无 `Access-Control-Allow-Origin` |
| `si_origin_http2_rejected` | `SI-A-07` | 直接写 h2 前言 + 空 SETTINGS 帧 | 连接在 1 s 内关闭（读 EOF/RST）且**无 2xx**；**不断言**响应含 `ingest.*` 码（`U-07`=A：解析层拒绝，见 `SI-D-12`） |
| `si_limit_body_declared` | `SI-E-25` | `Content-Length: 5_242_881` + 少量字节 | 413 `body_too_large`；服务端未读完全部体 |
| `si_limit_body_streaming` | `SI-E-25` | `Transfer-Encoding: chunked` 持续发送 >5 MiB | 413；峰值内存 ≤2×上限（`rss_kib` 采样） |
| `si_limit_header_431` | `SI-E-26` | 单个头约 20 KiB（未触解析器硬限） | 431 `headers_too_large`（`U-05` 的双层说明） |
| `si_limit_timeout_408` | `SI-E-27` | `request_timeout_ms=300`；声明 100 B 但每 100 ms 发 1 B | ≤ 上限+500 ms 收到 408；随后 EOF |
| `si_limit_concurrency_429` | `SI-E-28` | 预占准入闸（`#[doc(hidden)]` 测试方法或单测）后发有效请求 | 429 `too_many_requests`；**不消耗 token**（`SI-D-06`）：释放闸后用**同一 token** 重投 → 202 |
| `si_limit_release_1000` | `SI-E-29` | 连续 1,000 次 413/431/408/429 | 稳态 RSS 增幅 ≤10%（`rss_kib`，见 `U-13`）；在途连接 1 s 内归零 |
| `si_map_table_rows` | `SI-E-31` | 对 20 行逐行构造 | 状态与码逐项相等；码集合差集为空 |
| `si_map_error_body_shape` | `SI-E-33` | 7 类拒绝 | 字段集合 ⊆ `{code,message,detail}`；`detail` 键 ⊆ `{stage,field,limit,port}` |
| `si_map_no_2xx_with_code` | `SI-E-32` | 全量用例汇总 | `2xx ∧ code != accepted` 计数 = 0 |
| `si_map_internal_500` | `SI-E-34` | 注入 `UnknownBodyError`/内部错误 | 500 `internal_error`；随后正常请求非 500；`panic_count=0` |
| `si_boundary_no_outbound` | `SI-E-38` | 回环外"诱捕监听" + 源码检索 | `outbound_connects=0`；客户端构造器检索 0 |
| `si_boundary_no_tmp_writes` | `SI-E-39` | 测试前后 `$TMPDIR` 条目快照 + `git status --porcelain` | 新增条目 0；工作树（排除 `target/`）无变更 |
| `si_boundary_no_partial_receive` | `SI-E-35` | 8 类拒绝各 1 次，前后读 `stats()` | `received_count` 不变；`take_payload()` 为 `None`；对应码 +1 |
| `si_boundary_internal_deps` | `SI-E-36`、`SI-E-37`、`SI-E-42` | `cargo tree -p sc-ingest` + 源码检索 | 内部仅 `sc-core`；`sc_agent`/`content_hash`/`DomainError` 作码来源命中 0 |

### 2.6.2 覆盖方式说明

1. **外部可达 vs 内部单测**：`si_` 集成用例覆盖"真实 TCP 可见"的行为（端口、Host、token、Origin、限额、超时、HTTP2、码表）；`Starting=503`、`already_started`、`429`（需预占闸）、`500`（需注入）、常量时间统计放在 `src` 内 `#[cfg(test)]`（`SI-D-19`），并在验收报告中标注"单元测试证据"而非"外部可观测"。
2. **HTTP/2**：按 `U-07`=A 的取证口径——以「连接被关闭 / 无 2xx」为判据，**不要求** `ingest.*` 码（h2c 前言由 HTTP/1 解析器 400 + 关闭）。
3. **超时**：用 `request_timeout_ms=300`（配置允许范围 100–60,000）缩短用例时长；计时起点为 handler 入口（`SI-D-05`）；默认 10 s 的一次性用例可选 `#[ignore]` 手工执行。
4. **并发**：用 `std::thread` + 阻塞 `TcpStream` 构造"同时到达"；`max_concurrency=1` 且闸门位于阶段 2.5（`SI-D-06`、`U-08`=A）。断言两条：① 第二个请求为 **429 `too_many_requests`**；② 闸释放后用**同一 token** 重投仍为 202（证明 429 路径未消耗 token）。对应用例 `si_limit_concurrency_429`、`si_token_use_concurrent_2`。
5. **响应读取**：`si_support` 只按 `Content-Length` 或 EOF 读取，不解析 chunked 响应（服务端拒绝响应固定带 `Content-Length`）。

### 2.6.3 `partial_on_fail=0` 与 `tmp_writes=0` 的证明方式

| 指标 | 定义 | 证明命令/断言 | 证据等级 |
| --- | --- | --- | --- |
| `partial_on_fail=0` | 任一失败请求不得使 `received_count` 增加、不得留下 `Payload` | `si_boundary_no_partial_receive`：逐码前后 `stats().received_count` 相等、`take_payload()==None`；并以 `SI-E-35` 的成功用例做对照（拒绝前 0、成功后 1） | 本机实测（用例） |
| `tmp_writes=0` | 运行期不新增/不修改任何文件 | `si_boundary_no_tmp_writes`：`$TMPDIR` 条目快照差为空；`git status --porcelain` 为空（排除 `target/`）；外加 `grep -rn "std::fs\|OpenOptions\|create_dir\|tempfile" crates/sc-ingest/src` = 0（按 `U-01`=A，`token.rs` 的唯一只读熵源行**列入检索排除项**，排除后命中 0） | 本机实测（用例 + 静态检索） |

### 2.6.4 用例计数口径

- 用例名以 `si_` 开头，按能力分文件（§2.1.2 的 15–22 号文件）；`cargo test -p sc-ingest -- --list | grep -c '^si_'` 在实现阶段填报真实 N（**本文档不预填**）。
- 既有 `sc4_`/`test_` 用例计数不减（`SI-A-12`）；`si_` 与既有前缀无重名。

## 2.7 任务拆解边界（仅骨架，不生成 `tasks.md`）

> 以下是实现阶段**应拆成的工作包**与完成判据；**不写勾选框、不排期、不写子任务编号**（任务分解由 `spec-task-agent` 产出）。

| 工作包 | 范围 | 完成判据（可复核命令） | 依赖 |
| --- | --- | --- | --- |
| **WP-1 依赖与台账** | `scripts/scverify/contracts.py` 追加 38 条；`serde` 追加注释、`serde_json` 的 `kind=direct`（`U-03`=A） | `python3 -B scripts/verify_deps.py` → `passed=9 failed=0`、`unlisted=0 stale=0` | `U-02`/`U-03` 已于 §2.10 定稿，无待决前置 |
| **WP-2 骨架与配置** | `lib.rs` 改写、`config.rs`、`token.rs`、`state.rs`；同一提交移除 `SKELETON_PHASE_CRATES` 中的 `sc-ingest` | `cargo check -p sc-ingest` 退出 0；`check_repo_hygiene` → `checked=7`、`entries=9` | WP-1 |
| **WP-3 HTTP 面** | `http/{mod,router,dispatch,guard,body,payload,reply,observe}.rs` | `cargo clippy -p sc-ingest --all-targets -- -D warnings` 退出 0；码表/顺序/限额的单测通过 | WP-2 |
| **WP-4 句柄与生命周期** | `handle.rs`：`bootstrap`/`split`/`shutdown`/`stats`/`take_payload` | `si_boot_*`、`si_lifecycle_*` 通过；端口 ≤1 s 释放 | WP-2、WP-3 |
| **WP-5 单元测试（注入面）** | `src/**` 内 `#[cfg(test)]`：常量时间、`Starting` 503、`already_started`、429 预占、500 注入 | `cargo test -p sc-ingest --lib` 通过；`panic_count=0` | WP-3、WP-4 |
| **WP-6 集成测试** | `tests/si_support/mod.rs` + 8 个 `si_*.rs` | `cargo test -p sc-ingest si_` 通过；`-- --list` 计数 = 实际用例数 | WP-4 |
| **WP-7 门禁与验收** | `just verify-deps`/`verify-hygiene`/`verify-all`/`cargo deny check`、证据表（含"未验证"项） | 三条门禁全绿；验收报告区分「本机实测/仅静态断言/未验证」 | WP-1…WP-6 |

**边界**：`apps/extension`（T-12）、宿主 T-01、`sc-core` 类型扩展（T-07 范围）、`IngestJob`（T-20）**不在**任何工作包内。

## 2.8 风险与回滚

| 编号 | 风险/失败模式 | 触发条件 | 影响 | 缓解 | 回滚点 |
| --- | --- | --- | --- | --- | --- |
| **R-01** | 白名单未补或补错 → `verify_deps` 持续红 | 38 条遗漏/多登记 | `SI-A-10` 不可判定 | 以 `unlisted/stale` 双向差集为准；按名核对 §2.5.1 | `contracts.py` 单独提交，可 `revert` |
| **R-02** | 入口体积/关键字检查在实现期转红 | `lib.rs` 出现 `use`/超 15 行 | `verify-hygiene` 红 | 与实现同提交移除 `sc-ingest`（`SI-D-22`） | `check_repo_hygiene.py` 与 `crates/sc-ingest/**` 同一提交回滚 |
| **R-03** | 解析层先行拒绝（重复 `Host`、非法/冲突 `Content-Length`、超解析器硬限的头、h2 前言）不带 `ingest.*` 码 | 客户端构造极端头 / h2c 前言 | 验收口径与 `SI-A-07`/`SI-A-08` 字面不符 | 已按 `U-04`/`U-05`/`U-07`=A 定稿（§2.10）：应用层重复头限定 `Origin`/`Content-Type`/token，`SI-A-07` 改用重复 `Origin`，h2 以「连接关闭 + 无 2xx」取证；报告中标注"解析层拒绝" | 仅文档口径调整，无代码回滚 |
| **R-04** | 429/503/already_started/500 外部不可达 | 一次性 token + 单实例库形态 | 只能给单元测试证据 | `SI-D-19`；报告中"单元测试证据"与"外部可观测"分列 | 无 |
| **R-05** | `serde_urlencoded` 的 `MIT/Apache-2.0` 非 SPDX 串导致 `cargo-deny` 解析告警 | `cargo deny check` | 门禁可能红 | 先实测；必要时在 `deny.toml` 增 `licenses.exceptions`（**本任务不改**，留待实测） | `deny.toml` 单点改动，可 `revert` |
| **R-06** | token 被拒后的阶段失败不恢复 → 宿主需重启服务才能再投递 | Origin/Content-Type/限额/载荷阶段失败 | 可用性下降（一次性语义的固有代价） | 文档明确；T-12 接入时保证"首次投递格式正确" | 无（语义变更需另起裁决） |
| **R-07** | `/dev/urandom` 只读被 `SI-E-39` 静态检索判红 | `grep std::fs` 命中 1 | `SI-A-11` 不可判绿 | `U-01` 的 A 方案（检索排除 `token.rs` 唯一只读点）；报告中说明"只读、不写" | `token.rs` 单文件改动，可换 `getrandom` 方案（需白名单 +1） |
| **R-08** | JSON 解析内存超预算 | 改用 `Value` 或 `derive` | 峰值 >2× 上限 | `SI-D-11` 强制 Visitor；评审时检索 `serde_json::Value` 命中 0 | 仅实现方式回滚（改用 Visitor 即可） |
| **R-09** | 新增模块/测试触犯卫生断言（绝对路径、红线词、非 L1 文件） | 测试里写 `/Users/…`、临时 `.sh`/`.json` 夹具 | `verify-hygiene` 红 | 测试只用 `env!("CARGO_MANIFEST_DIR")` 与内存数据；不新增非 `.rs` 文件 | 删除违规文件/改常量，可独立回滚 |

**降级边界**：本设计**不提供**"禁用来源校验""放宽 token 一次性""允许 HTTP/2"的降级开关——这些都属于规格条款（`SI-E-17`…`23`、`SI-Q-03`、`SI-Q-06`），降级即规格变更。唯一可调的是 `IngestConfig` 的允许范围（§2.2.2），越界仍 fail-closed。

**回滚粒度**：三处独立可回滚——① `scripts/scverify/contracts.py`（台账）；② `crates/sc-ingest/**` + `scripts/check_repo_hygiene.py` 的集合改动（实现）；③ 验收报告。服务无持久状态（零文件写、无 ID、无队列），**无数据回滚需求**。

## 2.9 U 项原始记录（`U-01…U-13` 选项与 v0.1 推荐；v0.2 最终裁决见 §2.10）

> 本节保留 v0.1 的冲突描述、证据与候选方案，便于复核"为什么这样选"。**最终方案一律以 §2.10 为准**；`U-07` 与 v0.1 推荐不同（改采 A）。

| 编号 | 冲突/缺口 | 证据 | 选项 | v0.1 推荐（历史） |
| --- | --- | --- | --- | --- |
| **U-01** | CSPRNG 熵源与 `SI-E-39` 的"零写"检索口径冲突 | `SI-E-10` 要求密码学安全随机；`sc-core` 不提供随机；`axum`/`tokio` 无 CSPRNG；`SI-E-39` 的检索含 `std::fs`/`File::` | **A** 允许 `token.rs` 唯一一处 `/dev/urandom` **只读**，`SI-A-11` 检索改为"排除该只读点，其余命中 0"；**B** 新增 `getrandom` 直接依赖（白名单 +1、`SI-Q-02` 选型 +1）；**C** 新增 `libc` 直接依赖（平台分支）；**D** 用 `RandomState` 派生（不满足 `SI-E-10`，不可选） | **A**（语义不违反"零写"，零新增 crate）；若用户要求"零 `std::fs` 字面"，则 **B** |
| **U-02** | `tokio` 声明 `1.45.1` vs `Cargo.lock` 解析 `1.54.1` | F-07 | **A** 白名单按实测 `=1.54.1` 登记，`Cargo.toml` 不改（1.45.1 的 crate 不在本地缓存，离线无法回退）；**B** 收紧为 `tokio = "=1.45.1"`（需联网拉取并重新验证 axum 0.8.9 兼容） | **A** |
| **U-03** | `serde`/`serde_json` 作为**直接依赖**超出 `SI-Q-02` 的选型清单 | F-07（serde 已在白名单，owner T-09；serde_json 在 38 条内）；`serde_derive` 不在树内 | **A** 提升为直接依赖（**不新增 crate 名**，仅台账 `kind` 变 `direct`）；**B** 手写完整 JSON 解析（零新增直接依赖，~400 行 + 安全风险）；**C** 用 `Value` 树（内存超预算，不可选） | **A**（并明确**禁用** `derive`，手写 Visitor） |
| **U-04** | 重复 `Host`/非法 `Content-Length` 可能在 hyper 解析层先被拒（400，无 `ingest.*` 码） | F-10（hyper 1 的 HTTP/1 解析器） | **A** 把 `ingest.header_ambiguous` 限定为"应用层可见的重复头"（`Origin`/`Content-Type`/`X-Ingest-Token`），验收用例改用 `Origin` 重复；**B** 接管解析层（需自写 HTTP/1 解析，偏离 axum 目标） | **A** |
| **U-05** | `max_header_bytes=16384` 是**逻辑字节数**，无法约束 hyper 解析器的线上缓冲（默认约 400 KiB / 头数上限） | F-13/F-14；`axum::serve` 不暴露 hyper builder | **A** 应用层按 `HeaderMap` 累加计算逻辑字节数（超 16 KiB → 431），解析器硬限之外的超长头由 hyper 先拒（无码）；**B** 换 hyper-util builder 设置 `max_buf_size`（新增直接依赖，偏离 `SI-Q-02`） | **A** |
| **U-06** | 10 s 总时长的起点无法覆盖"请求头读取阶段" | `axum::serve` 不暴露 `header_read_timeout`；`SI-E-27` 写"从接受到响应写出完成" | **A** 口径改为"handler 入口 → 响应构造完成"，头部慢速由 hyper 缓冲上限兜底，并在报告中标注该缺口；**B** 换 builder 设置头部超时（新依赖） | **A** |
| **U-07** | 不支持 HTTP/2 的"拒绝形态"未定义 | F-09/F-10（未编 h2）；`SI-A-07` 写"HTTP/2 升级/连接被拒绝" | **A** 不窥探，依赖 http1 解析器 400 + 关闭（无 `ingest.*` 码）；**B** 自定义 `axum::serve::Listener`，`accept()` 内 `peek` 前 24 字节，命中 h2 前言即关闭（零新增依赖，~60 行）；**C** 启用 http2 后应用层拒（不满足"不支持"） | **B**（最贴合 `SI-A-07`）；若要求最小实现则 **A**。→ **v0.2 改采 A**（§2.10） |
| **U-08** | 429 / `Starting=503` / `already_started` 在外部不可达；且并发闸若放在原「限额」位置会**消耗一次性 token** | `SI-Q-03` + `SI-E-28` + `SI-E-23` 的顺序表 | **A** 采纳 `SI-D-06`（闸门置阶段 2.5，429 外部可达、不烧 token）并接受对 §6.3.1-7 的顺序偏移，`Starting`/`already_started` 以单测证据登记；**B** 保持原顺序（429 不可达且会烧 token，不可接受） | **A**（需在 `spec.md` §6.3.1-7 增补"准入闸先于凭据"的一句） |
| **U-09** | 已接收集合容量与"稳态 ≤8 MiB"预算冲突；`take_payload()` 在 `spec.md` §7.4 未登记 | `§5.1-4` vs `SI-E-35`「放入已接收集合」 | **A** 不保留载荷（只保留计数，`take_payload` 不存在）——与 `SI-E-35` 字面冲突；**B** 容量 1（最近一条），`take_payload()` 取走后腾空；**C** 容量 N（超预算） | **B**（需在 `spec.md` §7.4 增补 `take_payload` 或等价读取动作） |
| **U-10** | token 头名与 `Content-Type` 参数规则在 `spec.md` 未定义 | §7.1-3 只说"必须来自请求头" | **A** 头名 `X-Ingest-Token`；`Content-Type` 仅允许 `charset=utf-8`，其它参数 415；**B** 头名 `Authorization: Bearer <token>`（会与代理/日志惯例冲突，且 `Authorization` 更易被中间层记录）；**C** `Content-Type` 接受任意参数 | **A** |
| **U-11** | `bootstrap` 在非 tokio runtime 内调用的失败码不在 §7.3 封闭表 | 设计需 `Handle::try_current()` 检查 | **A** 映射 `ingest.internal_error`（非 HTTP），文档写明"必须在 runtime 内调用"；**B** 在 `§7.3` 新增 `ingest.no_runtime`（改规格） | **A**（不改规格；T-01 接入时再考虑 B） |
| **U-12** | `SI-A-06` 要求"捕获 stdout/stderr 检索 token 子串"，跨进程由 `cargo test` 接管，测试内不可捕获 | `SI-A-06` 证据行 | **A** 改为"源码检索 0 + `SecretToken` Debug 单测 + 事件字符串不含 token"，并在报告中标注"进程级 stdout 捕获未验证"；**B** 用 `std::process` 拉起子进程并捕获管道（测试更重，但能覆盖真实 stdout） | **A**（最小实现）；若要求严格证据则 **B** |
| **U-13** | "1,000 次拒绝后 RSS 增幅 ≤10%"在 macOS 无 `/proc` | `SI-A-08`、`§5.2-2` | **A** 用 `std::process::Command::new("ps")` 读 RSS（macOS 可用，标准库）；不可用时记"未验证"；**B** 只断言连接数/计数归零，不测 RSS（口径缩窄） | **A** |

## 2.10 U 裁决定稿（v0.2）

> 2026-11-23 用户最终裁决：`U-01…U-13` **全部采信 design v0.1 的推荐方案**，**唯一例外 `U-07` 改采 A**。下表为定稿，逐条给出「最终方案 → 影响的 `SI-D` → 影响的 spec 条款」。其中 4 条（`U-04`/`U-06`/`U-08`/`U-09`）已由 `spec.md` v0.3 §2.3 承载；其余 9 条不改 spec。

| U 编号 | 最终方案（v0.2 定稿） | 影响的 `SI-D` | 影响的 spec 条款 |
| --- | --- | --- | --- |
| **U-01** | **A**：`token.rs` 唯一一处 `/dev/urandom` **只读** 32 字节；`SI-A-11` 检索**排除该只读行**，其余 `std::fs`/`File::` 命中 0；报告标注「只读、不写」 | `SI-D-09` | `SI-E-10`、`SI-E-39`、`SI-A-11`（不改 spec 条款文字） |
| **U-02** | **A**：白名单按实测 `tokio = "=1.54.1"` 登记，`Cargo.toml` 的 `1.45.1` 声明**不改**，`tokio` crate 名集合不变 | `SI-D-21`（§2.5.1 第 29 条） | `SI-E-40`（版本口径，spec 无字面变更） |
| **U-03** | **A**：`serde`/`serde_json` 提升为**直接依赖**（不新增 crate 名），**禁用** `#[derive(Deserialize)]` 与 `Value` 树，手写 `Visitor`；`serde` 条目 `owner_task` 不动、仅加注释 | `SI-D-11`、`SI-D-21` | `SI-E-30`、`SI-E-40`（spec 无字面变更） |
| **U-04** | **A**：`ingest.header_ambiguous` 仅覆盖**应用层可见头**（`Origin`/`Content-Type`/`X-Ingest-Token`）；重复 `Host`（及冲突 `Content-Length`/`Transfer-Encoding`）由 hyper 解析层**先行 400 并关闭连接**，不进应用层；`SI-A-07` 验收改用**重复 `Origin`** | `SI-D-13`（阶段 1 扫描范围）、`SI-D-01` | `SI-E-20`、§6.3.1-4、§6.3.3-4、§7.3 `ingest.header_ambiguous`、`SI-A-07`（spec v0.3 §2.3 已载） |
| **U-05** | **A**：应用层按 `HeaderMap` 累加「name + value + 4」得**逻辑字节数**，> 16 KiB → 431；超出解析器硬限的头由 hyper 先拒（无 `ingest.*` 码），报告单列 | `SI-D-03`（L4 头部上限）、`SI-D-13` | `SI-E-26`、`SI-A-08`（spec 无字面变更） |
| **U-06** | **A**：10 s 计时**起点 = 请求进入 handler**（`dispatch` 第一行），至响应写出完成；**不覆盖**读头阶段，读头慢速由 HTTP/1 解析器**缓冲上限**兜底，缺口在报告标注 | `SI-D-05` | `SI-E-27`、§6.4.1-3、§6.4.2、§6.4.3-2、§7.2 `request_timeout_ms`（spec v0.3 §2.3 已载） |
| **U-07** | **A（改采，与 v0.1 推荐的 B 相反）**：**不自写 `Listener` 窥探 h2 前言**；`axum 0.8.9` 未启用 `http2` feature（取证：本地 `axum-0.8.9/Cargo.toml` 的 `default` 集不含 `http2`；`src/serve/mod.rs` 的 `http2()` 仅在 `feature="http2"` 分支）→ hyper 侧 `h2` 未编译 → h2c prior-knowledge 前言由**现有 HTTP/1 解析器判 400 并关闭连接**，不进应用层、不带 `ingest.*` 码 | `SI-D-12`（§2.1.3（7）已改写取证方式）；`SI-D-14` 的 `Upgrade: h2c` → 405 映射保留 | `SI-E-22`（§5.5-1「不支持 HTTP/2」口径不变）、`SI-E-23`、`SI-Q-06`、`SI-A-07`（以「连接关闭 + 无 2xx」取证；spec v0.3 §2.3 第 124 行确认不改） |
| **U-08** | **A**：并发准入闸置于**阶段 2.5**（Host 之后、凭据之前），`try_acquire_owned` 不排队；**429 不消耗一次性 token**；`Starting=503`、`already_started` 以单测证据登记 | `SI-D-06`（时序见 §2.1.3（6）） | §6.3.1-7（`SI-E-23` 增补）、`SI-E-28`、§6.3.2/§6.2.2 时序、§6.4.3-3、`SI-A-08`（spec v0.3 §2.3 已载） |
| **U-09** | **B**：已接收集合**容量 1**，`take_payload()` 取走即腾空，新载荷替换旧载荷，`received_count` 只增不减；稳态保留 1 份 ≤5 MiB `html` | `SI-D-03`/`SI-D-04`（预算核算见 §2.4 末段）、§2.3.1/§2.3.2 | §7.4 第 8 项、§6.5.1-5、`SI-E-35`（spec v0.3 §2.3 已载） |
| **U-10** | **A**：凭据头名 `X-Ingest-Token`；`Content-Type` 主类型 `application/json`（大小写不敏感），参数**仅**允许 `charset=utf-8`，其它参数 415 | §2.2.3 头规则、`SI-D-14`、`SI-D-15`（码表） | §7.1-3（头来源约束）、`SI-E-11`、`SI-E-12`、`SI-E-22`（spec 无字面变更） |
| **U-11** | **A**：非 tokio runtime 调用 `bootstrap` → `BootstrapError::NoRuntime` → 映射 `ingest.internal_error`，文档写明「必须在 runtime 内调用」；**不**在 §7.3 新增 `ingest.no_runtime` | §2.2.2 `BootstrapError`、`SI-D-15` | §7.3（码表**不增项**）、`SI-E-02` |
| **U-12** | **A**：`SI-A-06` 改为「源码检索命中 0 + `SecretToken` Debug 单测 + 事件字符串不含 token」，报告中标注「进程级 stdout/stderr 捕获未验证」 | `SI-D-17`（零日志宏）、`SI-D-18` | `SI-A-06`（证据方式，不改 `SI-E-16`） |
| **U-13** | **A**：用 `std::process::Command::new("ps")` 读 RSS（macOS 可用、标准库）；不可用时该断言记「未验证」，不以连接数替代 | `SI-D-19`、§2.6 `si_support::rss_kib` | `SI-A-08`、§5.2-2 |

**定稿的三个"零变化"结论**（便于实现阶段核对）：
1. **不新增 `SI-D`**：`U-01…U-13` 的落点全部收敛到既有 `SI-D-01…SI-D-24`，编号与范围不变。
2. **不改 22 文件清单与行数上限（合计 ≤4,220）**：`U-07` 由 B 改 A 后**不存在**自写 `serve::Listener` 文件；v0.1 曾把该 60 行视作"若选 B 则新增"的口头余量，从未进入清单，故**前后上限相同**（`src ≤2,240` / `tests ≤1,980` / 总计 `≤4,220`，无任何单文件上限变化）。
3. **不改 `spec.md`**：4 处口径增补已由 spec v0.3 §2.3（第 113–124 行）承载，本文档只做对齐。

## 2.11 落盘自检与不动清单

| 核对项 | 方法 | 结果（本轮） |
| --- | --- | --- |
| 目标文件唯一 | `ls docs/specs/sc_ingest/` | 本轮**只修改** `design.md`（v0.1 → v0.2）；`spec.md`（v0.3）未改（未写入任何字节） |
| 上游文件未改 | 只读 `workspace_skeleton/{spec,design,tasks}.md`、`sc_core_domain/spec.md`、`todo.md`、`sc_ingest/spec.md` | 未写入 |
| 未写代码 | 未创建/修改 `crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile` | 成立 |
| 未改脚本 | 本轮未运行也未修改 `scripts/**`；只读命令为 `wc`/`grep`/`sed`（读 `axum-0.8.9` 缓存源码与 `spec.md`） | 未写入 |
| 未生成 `tasks.md` | `ls docs/specs/sc_ingest/` | 无 `tasks.md` |
| 未运行 `cargo test` | 命令记录 | 本轮**未执行**任何 `cargo build/check/test/clippy`；`cargo metadata` 结果为 v0.1 轮次既有事实（F-06/F-07） |
| 未声称用例通过 | 全文检索「已通过/已验证」 | 仅出现在否定或"未验证"语境 |
| 表格/编号自洽 | `SI-D-01…24` 共 24 个唯一编号、连续无增删；`U-01…13` 逐条在 §2.10 有定稿行；`R-01…09` 连续；`WP-1…7` 连续 | 成立 |
| v0.2 裁决清零 | 逐行核对所有 `U-0[0-9]` 引用（`grep -n 'U-0[0-9]'`），并检索旧口径「待↓裁」「未决」「需↓裁」等字样 | **0**（每个 `U-0x` 行都写成「已决 / 定稿 / =A / =B / 裁决对象」） |
| 版本与状态 | 头部第 3 行 | `v0.2`；「U-01…U-13 全部已决（U-07=A），与 spec v0.3 对齐」 |

**本轮不动清单**：`docs/specs/sc_ingest/spec.md`、`docs/specs/workspace_skeleton/**`、`docs/specs/sc_parser_docs/**`、`docs/specs/sc_core_domain/**`、`docs/specs/sc_parser/**`、`docs/specs/sc_store/**`、`docs/todo.md`、`docs/architecture.md`、`docs/development.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`、`.github/**`。