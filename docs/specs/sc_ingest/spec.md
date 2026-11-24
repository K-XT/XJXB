# 需求规格 · sc-ingest 本地接收服务（T-11）

> 版本：v0.3 ｜ 2026-11-23 ｜ 状态：**SI-Q-01…SI-Q-12 已全部裁决（A 方案）；U 裁决已回填（4 处口径增补，见 §2.3）** ｜ EARS 条款：**44 条**（`SI-E-01…SI-E-44`，连续编号；类型分布见附录 A）
> 特性锚点：**F1**（采集入口）；对应 `docs/todo.md` 第 61 行 **T-11**；crate 为 `sc-ingest`（库，`crates/sc-ingest/src/lib.rs`）
> 关联条款：`docs/specs/workspace_skeleton/spec.md` §5.1.1 表（`sc-ingest` 对应「A1（局部）」＝「axum 本地接收 / 不含业务规则」，第 212 行）· §5.2.1-3（`sc-ingest` 允许依赖仅 `sc-core`，第 288 行）· §5.2.1-7（网络/异步依赖「可在后续任务再引」，第 298–299 行）· `docs/specs/workspace_skeleton/design.md` §1.2.3 D2（`sc-ingest` 只依赖 `sc-core`，不依赖 `sc-agent`，第 218 行）
> 上游事实来源：`docs/architecture.md` §2 A1（第 52 行）、ADR-06（第 102–106 行）、§4.1 数据流（第 110–136 行）· `docs/specs/sc_core_domain/spec.md` §5.3（ULID 生成契约）、§5.4（`DomainError`）、§6.4（`Source` 字段约束）
> 写法参照：`docs/specs/sc_parser_docs/spec.md`（T-10：EARS 句式、条款表、异常/可选/状态/事件类型、附录 A 唯一计数口径）

> **隔离声明（硬约束）**
> 1. 本规格使用**独立编号空间**：EARS `SI-E-01…SI-E-44`、验收项 `SI-A-01…SI-A-12`、问题与裁决 `SI-Q-01…SI-Q-12`（全部已裁决，见 §2）、缺口 `SI-G-01…SI-G-11`。**不重定义** T-06 的 `A1–A12`/`I-1…I-4`、T-07 的 `SC-E-*`/`SC-A*`、T-10 的 `SC4-E-*`/`SC4-A-*`。
> 2. 本规格**不修改** `docs/specs/workspace_skeleton/**`、`docs/specs/sc_parser_docs/**`、`docs/specs/sc_core_domain/**`、`docs/todo.md`、`docs/architecture.md`、`docs/development.md`、`scripts/**`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`。发现冲突只在本规格登记（附录 B），不回写上游。
> 3. 本规格**只描述「做什么」**：不写 `design.md`、不写 `tasks.md`、不创建或修改任何 `.rs` / `Cargo.toml` / `Cargo.lock`，不运行 `cargo test`，不实现服务。
> 4. 本规格**已裁决依赖选型**（§2 `SI-Q-02` = A：`axum 0.8.9` + `tokio 1.45.1`；`tower-http` 不在选型内）；传递依赖的精确版本、许可证、feature 与传递依赖数 K 仍须**实测后**写入 `Cargo.toml` 与 `scripts/scverify/contracts.py` 的白名单。**事实更新（2026-11-23 实测）**：用户已在有网环境完成拉取，`axum-0.8.9.crate` 与 `axum-core-0.5.6.crate` 已进入本地缓存，`cargo metadata --offline` 通过；但传递依赖尚未登记白名单，`verify_deps` 当前为红（`unlisted=38`，见 `SI-G-07`）。
> 5. 本规格**不假设**已有 T-11 代码、已有扩展端（T-12）或已有宿主端（T-01）。接收服务的「调用方」在 T-11 内只以测试客户端形式存在。

> **起始状态（2026-11-23 只读核对，命令输出为实测）**
> - `docs/specs/sc_ingest/` 与 `.codeartsdoer/specs/sc_ingest/` 均**不存在**（本文件创建）。`docs/specs/` 下现有 `workspace_skeleton`、`sc_core_domain`、`sc_parser`、`sc_parser_docs`、`sc_store` 五套。
> - `crates/sc-ingest/Cargo.toml` 仅有 `sc-core = { workspace = true }`；`crates/sc-ingest/src/lib.rs` 为 **3 行** `//!` 注释（职责 / 组件 / 本 crate 不做），无任何代码。
> - 环境实测：`rustc 1.89.0`、`cargo 1.89.0`、`python3 3.15.2`；`just`、`cargo-nextest`、`cargo-deny` **均已安装**（与 `workspace_skeleton/design.md` §1.2.4 记录的「未安装」不同，属环境演进，非规格冲突）。
> - 门禁基线实测：`just verify-deps` → `SUMMARY passed=9 failed=0 exit=0`（`external=60`、`whitelisted=59`、`unlisted=0`、`stale=0`）；`just verify-hygiene` → `SUMMARY passed=8 failed=0 exit=0`（`checked=8`，即含 `sc-ingest` 在内的 8 个骨架期 crate 仍受入口体积检查）。
> - 依赖可获取性实测（2026-11-23 更新）：`axum-0.8.9.crate`、`axum-core-0.5.6.crate`、`tokio-1.45.1.crate` **已在本地缓存**，`cargo metadata --offline` 通过；但 `verify_deps` 报 `packages=107 external=98 whitelisted=59 unlisted=38 stale=0`，白名单尚未登记，构成实现前置（`SI-G-07`）。

> **范围**：只覆盖**回环地址上的本地 HTTP 接收面**——监听与端口回传、一次性 token 的生成/校验/失效、来源校验（Host / Origin / 请求头）、请求限额与超时、失败码与 HTTP 状态映射、与 `sc-core` 的接口边界与依赖治理。**不含**正文抽取（T-09/T-10）、知识点抽取（T-15）、去重（T-17）、落库（T-08）、入队执行（T-20）、插件端实现（T-12）、移动分享（T-34）、桌面宿主与 UI（T-01/T-24）。

---

# 1. 范围与组件定位

## 1.1 核心职责

本组件负责在回环地址上启动一个本地 HTTP 接收端点，用一次性 token 与来源校验把浏览器插件投递的原始网页载荷安全地收进进程内存，并把「实际端口 + 一次性凭据 + 接收结果」交给宿主。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 启动指令 | 宿主进程（T-01 后续）/ 测试 | 请求启动接收服务；可携带「端口=0」「监听地址=回环」等配置；未提供的项取默认值 |
| I-2 | 投递请求 | 浏览器插件（T-12 后续）/ 测试客户端 | `POST /ingest`，携带 `url`、`html`、`token`；请求头含 `Host`、`Content-Type`，可能含 `Origin` |
| I-3 | 停止指令 | 宿主进程 / 测试 | 请求结束服务；用于验证端口释放与资源回收 |
| I-4 | 依赖能力 | `sc-core` | 实体 ID 类型（`SourceId` 等）与领域错误类型的**表示契约**；不提供任何 IO、时钟或随机源（`sc_core_domain/spec.md` §5.5） |

> 本组件**没有**用户界面、没有定时任务、没有消息订阅；它只被宿主调用、只被本地调用方投递。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 启动回执（含端口与凭据） | 宿主进程 / 测试 | 实际绑定的回环地址与端口、一次性 token 的交付通道、就绪状态（通道形态见 §2 已决方案 `SI-Q-01`：同进程句柄） |
| O-2 | 接收结果 | 投递方（HTTP 响应） | 成功为 202 + `ingest.accepted`（§2 `SI-Q-07`），失败为 4xx/5xx；含 §7.3 的稳定拒绝码 |
| O-3 | 内存载荷 | 宿主 / 上层（T-14 起） | 原始 `url` 与 `html` 载荷的内存副本；**不落盘、不入队、不构造领域实体** |
| O-4 | 拒绝与观测计数 | 日志 / 验收 | 按拒绝原因分类的计数（不含 token 明文、不含载荷正文片段） |
| O-5 | 依赖与门禁证据 | 验收 / 评审 | 依赖树、外部依赖白名单差集、零外访与零写检索结果 |

## 1.4 职责边界

**本组件负责：**

1. **回环监听与端口分配**：只绑定 `127.0.0.1`（`SI-E-01`），端口由操作系统在 `0` 语义下分配并回传（`SI-E-02`）。
2. **一次性凭据**：进程启动时生成一个高熵 token，校验通过后立即失效（`SI-E-09`–`SI-E-15`）。
3. **来源校验**：按固定顺序校验 `Host`、`Origin`、`Content-Type`（`SI-E-17`–`SI-E-24`）。
4. **限额与超时**：对请求体、头部、总时长、并发设置上限并给出稳定拒绝口径（`SI-E-25`–`SI-E-30`）。
5. **失败语义**：把每个拒绝场景映射为唯一的 HTTP 状态与稳定拒绝码（`SI-E-31`–`SI-E-35`）。
6. **载荷内存接收**：只把通过校验的载荷放进进程内存，供宿主读取；不做任何业务处理（`SI-E-37`）。

**本组件不做以下事项：**

1. **不含业务规则**：不抽取正文、不判断重复、不计算 `content_hash`、不生成知识点、不调模型、不写业务表、不构造 `Source`/`Kp` 等领域实体（`SI-E-37`、`SI-E-42`）。依据：`workspace_skeleton/spec.md` §5.1.1 表第 212 行。
2. **不依赖 `sc-agent`**：不得触发 Agent 运行时、不得把载荷交给 A4；只把接收结果交给调用方。依据：`workspace_skeleton/design.md` D2（第 218 行）。
3. **不入队、不调度**：不创建 `IngestJob` 类型、不维护任务队列、不重试、不做幂等键。架构 §4.1 的「入队 IngestJob」属宿主/T-20，与 D2 的边界冲突见附录 B-4。
4. **不写文件**：不写临时文件、端口文件、日志文件、缓存文件、数据库（`SI-E-39`）。
5. **不联网外访**：不做 DNS、不发起出站连接、不跟随重定向、不下载资源（`SI-E-38`）。
6. **不对外暴露**：不绑定 `0.0.0.0`、不绑定非回环地址、不开启 TLS、不做公网可达性（`SI-E-01`）。
7. **不做插件端与宿主端**：`apps/extension` 属 T-12，Tauri 宿主属 T-01，UI 属 T-24；本规格不定义插件如何获知端口与 token 的最终形态。
8. **不做移动与图片载荷**：Share Extension 与图片/文件载荷属 T-34/RT-02，不在 T-11 验收范围。

> 边界判定口径：凡是「需要读业务字段并作出业务判断」的行为，一律不属于本组件；本组件只判断「这次请求是否被允许进入本进程」。

---

# 2. 已决方案（SI-Q 裁决记录）

> 2026-11-23 用户裁决：`SI-Q-01…SI-Q-12` **全部采信推荐 A**。本节是唯一的裁决台账；`SI-Q` 的历史选项与提出背景保留在 §9，仅用于回溯，**不再构成待办事项**。正文条款中先前以 `SI-Q-xx` 作待办引用的表述，统一改为「见 §2 已决方案」。

## 2.1 裁决逐条与正文影响

| 编号 | 裁决（A 方案） | 影响的正文条款 | 落地方式 |
| --- | --- | --- | --- |
| `SI-Q-01` | 端口与 token 经**同进程句柄**交付给宿主：不写文件、不走 stdout、不用环境变量 | `SI-E-02`、`SI-E-06`、`SI-E-16` | §1.3 `O-1` 的通道形态固定为句柄；§6.1.3-2 改为「句柄未建立即 `handoff_failed`」；`SI-E-16` 允许出现 token 的唯一通道即该句柄；§7.4-4 `token_delivered` 语义不变 |
| `SI-Q-02` | 依赖选型 `axum 0.8.9` + `tokio 1.45.1`；**事实更新**：已拉取且 `cargo metadata --offline` 通过，白名单待补（`unlisted=38`） | `SI-E-40`、`SI-E-41` | §5.5-2 依赖治理不变（先实测、后登记白名单）；§8.4-1 由「依赖不可获取」改为「白名单待登记」；`SI-G-02` 作事实记录保留 |
| `SI-Q-03` | 一次性 token = **进程内一个**，首次校验成功后立即失效，后续请求一律 401 | `SI-E-09`、`SI-E-14`、`SI-E-15` | §7.2 不再提供 `token_ttl_ms`（不定义 TTL 与过期语义）；§6.2.1-7 重放统一 401 + `ingest.token_invalid` |
| `SI-Q-04` | `Origin` 白名单**运行时注入**，未注入即拒绝 | `SI-E-19` | §6.3.1-3 通过条件固定为「精确匹配注入集合；未注入 = 空集 = 拒绝」；§6.3.3-2 不做大小写/斜杠宽松归一 |
| `SI-Q-05` | 默认接受**无 Origin** 的请求；**不接受** `localhost` / `::1` 别名 | `SI-E-17`、`SI-E-18`、`SI-E-21` | §6.3.1-1 `Host` 只接受 `127.0.0.1:<bound_port>`；§7.2 `accept_localhost_alias` 固定 `false` 且不可开启；§6.3.1-5 默认接受无 `Origin` |
| `SI-Q-06` | 拒绝未知字段、拒绝重复关键头（400）、`OPTIONS` 返回 405、不支持 HTTP/2 | `SI-E-22`、`SI-E-23`、`SI-E-30` | §5.5-1 明确 HTTP/2 不支持并纳入验收；§6.3.3-3 `OPTIONS` → 405；§6.3.3-4 重复关键头 → 400 + `ingest.header_ambiguous`；§6.4.1-6 未知字段 → 400 |
| `SI-Q-07` | 成功回执 `202` + `ingest.accepted` | `SI-E-35` | §6.5.1-5 状态与码固定；`ingest.accepted` 是成功码，不进 §7.3 拒绝码表 |
| `SI-Q-08` | 请求体上限 **5 MiB**（5,242,880 B） | `SI-E-25` | §7.2 `max_body_bytes` 默认值固定；§5.1-4 内存预算按该值计算 |
| `SI-Q-09` | 请求总时长 **10 s**、并发 **1** | `SI-E-27`、`SI-E-28` | §7.2 `request_timeout_ms=10000`、`max_concurrency=1` |
| `SI-Q-10` | URL 校验只在接收层做**非空 / 长度 / 控制字符**，不复制 `sc-core` 的业务规则 | `SI-E-37`、`SI-E-42` | §7.1-1 校验强度固定；接收层不判 `http/https` 的业务合法性 |
| `SI-Q-11` | **不定义** `IngestJob` / 回执 ID，只交付载荷 | `SI-E-37`、`SI-E-42` | §1.4-3 不入队口径固定；附录 B-4 的张力按「T-11 不做、入队归 T-20」收口 |
| `SI-Q-12` | 测试客户端用**标准库 `TcpStream` 手写请求**，不新增 dev 依赖 | `SI-E-41`、`SI-E-44` | §5.5-3 测试边约束固定；§8.1 `SI-A-07`/`SI-A-08` 的用例实现方式固定 |

## 2.2 裁决不消除的事实登记

下列事实在裁决后依然成立，对应缺口见 §10，**不因 §2 裁决而删除**：

1. 依赖拉取**已完成**（2026-11-23 实测：`axum-0.8.9`、`axum-core-0.5.6`、`tokio-1.45.1` 在缓存，`cargo metadata --offline` 通过）；剩余前置是**白名单登记**（`unlisted=38`，`SI-G-07`）。
2. 顶层规格 MSRV 1.85 与仓库实测 1.89 的口径不一致 → 依赖选型门槛按实测记录，上游不改（`SI-G-09`）。
3. T-11 无专属回归编号（RT-01 属 T-09、RT-02 属 T-34）→ 只能以 `si_` 用例自证（`SI-G-08`）。
4. 门禁三条硬约束不变：`check_external_deps` 双向差集、`check_dev_edges` 边数为 0、`check_skeleton_size` 须在实现期把 `sc-ingest` 移出 `SKELETON_PHASE_CRATES`（`SI-G-06`、`SI-G-07`）。
5. 扩展 ID 未定、真实插件/宿主未联调 → Origin 正例只能用注入值模拟（`SI-G-04`、`SI-G-10`）。
6. 来源校验无上游细则（ADR-06 仅一句）→ §6.3 的 Host/Origin 规则仍是本规格的新增定义（`SI-G-11`）。
7. `sc-core` 无 `IngestJob`/回执类型（`SI-G-03`）；T-11 无前序规格/设计/任务文档（`SI-G-01`）；跨进程交付的结构性张力（`SI-G-05`）在「同进程句柄」口径下不再触发，但作为历史张力登记保留。

## 2.3 U 裁决对 spec 的增补（v0.3）

> 2026-11-23 用户裁决：`U-01…U-13` **全部采信 `design.md` §「待裁决项」的推荐方案**，唯一例外是 `U-07` 改采 **A**（不自写 `Listener` 窥探 h2 前言；h2c prior-knowledge 报文由现有 HTTP/1 解析器判 400 并关闭连接，不进应用层）。其中 4 项直接改变 spec 口径，逐条登记如下；其余 9 项属实现决策，不改 spec。

| U 编号（裁决） | 改动条款 | 原文摘要 | 改后摘要 |
| --- | --- | --- | --- |
| `U-04`（A） | `SI-E-20` §6.3.1-4、§6.3.3-4、§7.3 `ingest.header_ambiguous`、`SI-A-07` | 「同一 `Host`/`Origin` 出现多个值 → 400 `ingest.header_ambiguous`」；拒绝码判定阶段记为 `Host` | 应用层重复头判定**只覆盖应用层可见头**（`Origin`、`Content-Type`、token 头）；`Host` 重复由 hyper HTTP/1 解析器先行 400 并关闭连接，应用层**不再要求**重复 `Host` 判定；`SI-A-07` 用例改为「重复 `Origin`」 |
| `U-06`（A） | `SI-E-27` §6.4.1-3、§6.4.3-2、§7.2 `request_timeout_ms` | 10 s 总时长「从接受到响应写出完成」 | 10 s **从请求进入 handler 起算**至响应写出完成，**不覆盖请求头读取阶段**；读头慢速由 HTTP/1 解析器缓冲上限兜底，缺口在报告中标注 |
| `U-08`（A） | §6.3.1-7（`SI-E-23` 增补）、§6.4.1-4（`SI-E-28` 增补）、§6.3.2 与 §6.2.2 时序图、§6.4.3-3 | 并发闸在原「限额」阶段（阶段 6），429 会先消费 token | 并发准入闸置于**阶段 2.5**（Host 之后、凭据之前）：被 429 的请求**不消耗一次性 token**；阶段标签仍为 `limit`，既有阶段顺序与拒绝码不变 |
| `U-09`（B） | §7.4 第 8 项、§6.5.1-5 | 「已接收」集合条目数 +1，容量与读取动作未定义 | 载荷驻留**容量 = 1**，经 `take_payload()` 取走并腾空；新载荷替换旧载荷（`received_count` 只增不减）；稳态只保留 1 份 html，满足 §5.1-4 的 ≤ 8 MiB 预算 |

其余 9 项（`U-01`/`U-02`/`U-03`/`U-05`/`U-07`/`U-10`/`U-11`/`U-12`/`U-13`）：**属实现决策，见 `design.md`，不改 spec**。其中 `U-07` 按 A 落地——spec 既有的「不支持 HTTP/2」（§5.5-1、`SI-E-22`、`SI-A-07`）口径不变，h2c 前言由 HTTP/1 解析器判 400 并关闭连接即满足该口径。

---

# 3. 领域术语

**本地接收服务**
: 运行在用户设备回环地址上、只接受本机投递的 HTTP 端点；本规格的交付物是它的库形态（`sc-ingest`），不是独立进程。

**回环地址**
: IPv4 的 `127.0.0.1`（本规格唯一允许的绑定地址）；`localhost` 与 IPv6 `::1` **均不接受**（既不作绑定地址，也不作 `Host` 别名；§2 `SI-Q-05` = A）。

**随机端口**
: 以「绑定端口 0、由操作系统分配」得到的端口；不得由组件自行随机挑选数值，也不得回退到固定端口。

**端口回传**
: 服务把实际绑定端口告知宿主的动作；回传通道形态见 §2 已决方案 `SI-Q-01`（同进程句柄），但「回传的端口必须等于实际监听端口」是可复核的硬要求。

**一次性 token**
: 进程启动时生成一次、仅在进程生命周期内有效的凭据；**成功使用一次即失效**，同值再次出现必须被拒绝。与「每次请求一个 token」不是同一概念。
: 备注：正文中的「凭据」为本术语的简称，二者同义；不使用「密钥」「密码」等别名。

**凭据交付通道**
: token 与端口从服务传给宿主的专用通道；该通道**不属于**日志、不属于文件、不属于 HTTP 响应体。

**来源校验**
: 依据 `Host`、`Origin`、`Content-Type` 等请求头判定「请求是否来自被允许的本地调用方」的规则集合；必须可判定、可复算（同一请求头集合 → 同一判定结果）。

**拒绝码**
: 服务对拒绝场景给出的稳定标识（形如 `ingest.<snake_case>`）；与 HTTP 状态码一一映射，不得用自由文本代替。

**就绪态**
: 服务已完成绑定、已完成 token 生成、已通过端口回传（若回传通道必需），并开始接受请求的状态；就绪前不得接受「成功」语义的请求。

**fail-closed**
: 任何必需前置失败（绑定失败、回传失败、token 生成失败）时，服务必须拒绝进入可接收状态，而不是降级为可用。

**载荷（payload）**
: 投递请求携带的 `url` 与 `html` 原始内容；本组件只做完整性接收，不做语义加工。

**判定顺序**
: 请求从进入到被判定为成功或拒绝的固定检查次序；本规格固定为「方法 → Host → 凭据 → Origin → Content-Type → 限额 → 载荷结构」。

---

# 4. 角色与边界

## 4.1 核心角色

- **宿主进程**：启动与停止本地接收服务，接收端口与凭据，读取内存载荷；不直接构造 HTTP 请求。T-11 阶段以测试桩代替（T-01 后续接管）。
- **本地投递方**：浏览器插件（T-12 后续）或验收用的本地测试客户端；只做 `POST /ingest`。
- **评审者/验收人**：按 §8 的命令取证，核对依赖白名单、零外访、零写与状态映射。

## 4.2 外部系统

- **浏览器插件（T-12，后续）**：投递 `url` + `html`；其 `Origin` 为 `chrome-extension://` 形态。T-11 不实现它。
- **`sc-core`（唯一可依赖的 workspace 成员）**：提供实体 ID 类型与领域错误类型的表示契约；**不提供** IO、时钟、随机源。
- **操作系统网络栈**：负责端口分配、回环绑定、连接接受与超时信号。
- **门禁工具链**：`cargo`（`metadata`/`tree`/`fmt`/`clippy`/`test`）、`just`（`verify-deps`/`verify-hygiene`/`verify-all`）、`cargo deny`；用于可复核证据。

> 本组件**不连**云服务、**不连**模型网关、**不连**数据库；依赖树中不得出现客户端网络库（`SI-E-38`）。

## 4.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor "宿主进程\n(T-01 后续 / 测试桩)" as Host
actor "本地投递方\n(插件 T-12 后续 / 测试客户端)" as Poster
node "操作系统\n网络栈" as OS

rectangle "sc-ingest\n本地接收服务" as ING {
}

node "sc-core\n(类型与错误表示)" as CORE
node "门禁工具链\ncargo / just / deny" as GATE

Host --> ING : 启动 / 停止
ING --> Host : 实际端口 + 一次性凭据 + 就绪态
Poster --> ING : POST /ingest (url, html, token)
ING --> Poster : 2xx 回执 / 4xx-5xx 拒绝码
ING --> OS : 绑定回环 + 端口 0 / 接受连接
OS --> ING : 分配端口 / 连接与超时事件
ING --> CORE : 仅使用类型与错误表示（编译期）
GATE --> ING : 依赖树 / 卫生 / 测试取证（只读）
@enduml
```

图中不含组件内部模块、数据库、缓存；不展示 HTTP 参数结构。

---

# 5. DFX 约束

> 本章数值均为**预算口径**，全部来自正文条款与 §7.2 配置默认值；`SI-Q-01…SI-Q-12` 已全部裁决（§2），本章数值均已确定。实现阶段若实测超预算，必须记录实测值并判未通过，不得把断言改成只打印。

## 5.1 性能

1. **启动到就绪**：在 4 核 / 8 GB 参考机上，从「收到启动指令」到「就绪态」的中位数 ≤ 100 ms，p95 ≤ 500 ms（不含首次加载动态库的冷启动）。
2. **单请求处理开销**：通过校验的小载荷（≤ 64 KiB）从「请求头读完」到「写出响应」的 p95 ≤ 20 ms（不含网络传输）。
3. **拒绝路径开销**：任何拒绝（Host/凭据/Origin/超限）从请求头读完到写出响应 ≤ 5 ms，且不读取请求体。
4. **内存占用**：稳态（无在途请求）额外内存 ≤ 8 MiB；单请求峰值额外内存 ≤ 2 × `max_body_bytes`。

## 5.2 可靠性

1. **确定性判定**：同一请求头集合与同一服务配置，重复 100 次得到相同判定结果与相同拒绝码。
2. **无缓冲泄漏**：请求被拒绝或超时后，其在途缓冲必须在 1 秒内释放；连续 1,000 次拒绝后稳态内存不得单调增长（±10% 以内）。
3. **非 200 语义**：任何拒绝都不得以 2xx 返回，不得以「成功 + 错误字段」混合表达。
4. **不 panic 的失败面**：任何畸形请求（超长头、非法 UTF-8、截断 JSON、异常分片）都不得导致进程 panic/abort；测试期 `panic_count=0`。

## 5.3 安全性

1. **仅回环**：监听地址只能是 `127.0.0.1`；仓库源码中 `0.0.0.0` 字面量命中数必须为 0。
2. **凭据一次性**：token 成功使用一次即失效；同值重放必须被拒绝（`SI-E-14`、`SI-E-15`）。
3. **凭据不外泄**：token 明文不得出现在 stdout/stderr、日志、错误响应体、URL 查询串、写入的文件或环境变量中（`SI-E-16`）。
4. **来源可判定**：`Host`/`Origin`/`Content-Type` 校验必须是纯函数式判定，不依赖「请求看起来可信」等主观条件（`SI-E-23`）。
5. **不引入云端凭据**：不出现 `createWorkBuddyCloud`、`/.cloud/llm/`、`api_key` 字样（仓库卫生门禁已断言为 0 命中，本任务不得破坏）。

## 5.4 可维护性

1. **单一拒绝码来源**：拒绝码集合必须单点定义、封闭可枚举；新增码必须同步本规格与 `SI-A-09`。
2. **可观测**：每次拒绝至少产生「原因码 + 判定阶段」两项计数；不得记录 token 明文与载荷正文片段（允许记录长度）。
3. **日志规范**：日志行必须单行、无换行、单条 ≤ 200 字符；不得包含 token、`html` 片段、完整 `url`（可记录域名或长度）。
4. **接口文档**：每个对外可见的行为（启动、停止、就绪、拒绝码）必须在规格中有对应条款；条款外的行为视为未定义。

## 5.5 兼容性

1. **HTTP 版本**：只支持 HTTP/1.1；**不支持 HTTP/2**（§2 `SI-Q-06` = A），HTTP/2 连接或升级尝试必须被拒绝，该约束纳入验收（`SI-A-07`）。
2. **依赖治理**：新增外部依赖必须进入 `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST`，且 `cargo metadata` 的外部依赖名集合与该白名单**双向相等**（`SI-E-40`）。
3. **测试边约束**：不得新增 `dev`/`build` 依赖边（`SI-E-41`）；测试客户端必须使用标准库能力或已登记的普通依赖。
4. **既有门禁不退化**：`just verify-deps`、`just verify-hygiene`、`just verify-all` 必须仍为绿；既有 crate 的用例数不得减少（`SI-E-43`、`SI-A-12`）。

---

# 6. 核心能力

> 每条规则格式：**条款名（编号）**（类型）：系统行为陈述；下挂「触发条件 / 系统行为 / 可复核证据 / 验收落点」四项。证据为**实现阶段可执行的命令或断言**，本轮不声称已执行。

## 6.1 启动、回环绑定与端口回传

### 6.1.1 业务规则

1. **仅绑定回环（SI-E-01）**（状态型）：While 服务处于监听状态，the sc-ingest shall 只绑定 `127.0.0.1`，不得绑定 `0.0.0.0`、`::` 或任何非回环网卡地址，也不得提供关闭该约束的配置项。
   a. 触发条件：宿主发出启动指令（无论是否显式给出监听地址）。
   b. 系统行为：以回环地址绑定；出现「绑定地址」配置时只接受 `127.0.0.1`，其它值一律拒绝启动并返回配置错误。
   c. 可复核证据：`grep -rn "0\.0\.0\.0\|0:0:0:0:0:0:0:0" crates/sc-ingest/src` → 命中 0；`lsof -nP -iTCP:<port> -sTCP:LISTEN` → 输出中出现的本地地址仅 `127.0.0.1:<port>`；从非回环地址连接 `<本机非回环IP>:<port>` → 连接失败。
   d. 验收落点：`SI-A-02`。

2. **端口随机分配与回传（SI-E-02）**（状态型）：When 启动指令采用默认端口配置（端口值 0），the sc-ingest shall 由操作系统分配端口，并把**实际绑定端口**通过凭据交付通道回传；回传值与监听端口必须逐值相等。
   a. 触发条件：启动指令未指定固定端口，或显式指定 0。
   b. 系统行为：绑定端口 0 → 读取操作系统分配结果 → 回传 `bound_port`；不得在回传前对外声称「已就绪」。
   c. 可复核证据：同一进程内断言 `回传端口 == lsof 输出端口`；连续启动/停止 20 个实例，`bound_port` 去重后数量 ≥ 18，且全部落在 `1024..=65535`；`grep -rn "bind(127.0.0.1:8" crates/sc-ingest/src` → 命中 0（不得出现写死端口）。
   d. 验收落点：`SI-A-02`。

3. **就绪语义（SI-E-03）**（事件型）：When 绑定、token 生成、端口回传三项全部完成，the sc-ingest shall 进入就绪态并发出**一次且仅一次**就绪事件；就绪之前收到的请求必须被拒绝（不得排队等待至成功）。
   a. 触发条件：服务启动流程推进到「回传完成」。
   b. 系统行为：状态迁移 `Starting → Ready`；`Starting` 期间请求 → 503 + `ingest.not_ready`；就绪事件不得重复发出。
   c. 可复核证据：测试中在就绪事件前立即投递 → 期望 503/`ingest.not_ready`；订阅侧计数 `ready_events == 1`；状态迁移序列 `["Starting","Ready"]` 唯一。
   d. 验收落点：`SI-A-03`。

4. **绑定失败即失败（SI-E-04）**（异常型）：If 绑定失败（端口被占用、权限不足、地址不可用），then the sc-ingest shall 立即以结构化失败结束启动流程，**不得**自动改选其他端口、不得静默降级。
   a. 触发条件：目标端口已被占用（固定端口场景）；或操作系统拒绝绑定。
   b. 系统行为：不进入就绪态；回传通道发出失败原因（含 `bind_failed` 与阶段标识）；释放已占用资源。
   c. 可复核证据：占用端口后启动 → 启动返回失败、`ready_events == 0`；再次释放端口后启动 → 成功；失败原因中的阶段标识为 `bind`。
   d. 验收落点：`SI-A-03`。

5. **端口值域与唯一性（SI-E-05）**（普遍型）：The sc-ingest shall 保证回传端口满足 `1024..=65535`，且在同一时刻只有一个实例占用该端口；回传端口不得为 0、不得为负、不得为未分配占位值。
   a. 触发条件：任何一次成功启动。
   b. 系统行为：对回传端口做值域断言；对同一端口的二次绑定交由操作系统拒绝。
   c. 可复核证据：对 20 次启动的回传值做范围断言（全部通过）；对同一端口二次绑定 → 失败。
   d. 验收落点：`SI-A-02`。

6. **回传通道失败即关闭监听（SI-E-06）**（异常型）：If 凭据交付通道不可用或回传失败，then the sc-ingest shall 关闭已建立的监听并进入失败终态，**不得**留下「端口在听但宿主不知道凭据」的窗口。
   a. 触发条件：回传通道写入失败、宿主未订阅、通道未配置且无默认通道。
   b. 系统行为：先停止接受连接 → 释放端口 → 返回失败原因 `handoff_failed`；期间请求一律失败（fail-closed）。
   c. 可复核证据：注入「回传失败」测试桩 → 启动返回失败；`lsof -nP -iTCP:<port>` → 无监听行（或端口已释放）；`ready_events == 0`。
   d. 验收落点：`SI-A-03`。

7. **停机释放（SI-E-07）**（状态型）：When 收到停止指令，the sc-ingest shall 在 ≤ 1 秒内停止接受新连接、使在途请求以明确失败结束、释放端口与 token，且停机后同一端口可被重新绑定。
   a. 触发条件：宿主发出停止指令；或进程正常退出。
   b. 系统行为：状态迁移 `Ready → Stopped`；`Stopped` 后拒绝一切请求（若端口仍短暂可连，返回 503 且 `ready_events` 不再发出）。
   c. 可复核证据：停机后 `lsof -nP -iTCP:<port>` → 无监听行；同端口重新启动 → 成功；停机后旧 token 投递 → 拒绝。
   d. 验收落点：`SI-A-03`。

8. **单监听实例（SI-E-08）**（普遍型）：The sc-ingest shall 每个服务实例只维护一个监听端点与一个 token；不得在一个实例内并行开启多个端口，避免「端口/token 二义」。
   a. 触发条件：宿主在同一实例上重复请求启动。
   b. 系统行为：第二次启动被拒绝（`already_started`），不创建第二个监听；返回既有端口与就绪状态。
   c. 可复核证据：重复启动 2 次 → 监听计数为 1、`ready_events == 1`；返回的端口与首次一致。
   d. 验收落点：`SI-A-03`。

### 6.1.2 交互流程

```plantuml
@startuml
actor "宿主进程（或测试桩）" as Host
participant "sc-ingest" as ING
participant "操作系统网络栈" as OS

Host -> ING : 启动（端口=0，绑定地址=回环）
ING -> ING : 生成一次性 token
ING -> OS : 绑定 127.0.0.1:0
OS --> ING : 实际端口 P
alt 回传通道可用
  ING --> Host : bound_port=P + 凭据（专用通道）
  ING -> ING : 状态 Starting → Ready
else 回传失败
  ING -> OS : 关闭监听
  ING --> Host : 启动失败 handoff_failed
end
Host -> ING : 停止
ING -> OS : 停止接受 + 释放端口
ING --> Host : 已停止（token 失效）
@enduml
```

### 6.1.3 异常场景

1. **端口被占用**
   a. 触发条件：固定端口已被其他进程占用。
   b. 系统行为：不换端口、不重试、不进入就绪态；返回 `bind_failed`。
   c. 用户感知：启动失败 + 阶段标识 `bind`（不含本机绝对路径）。
2. **交付句柄未建立**
   a. 触发条件：宿主未能建立同进程交付句柄（§2 `SI-Q-01` = A），或句柄已建立但写入失败。
   b. 系统行为：按 fail-closed 处理，拒绝启动；不得「先开着再说」，也不得改用文件、stdout 或环境变量兜底。
   c. 用户感知：`handoff_failed` + 指向 §2 `SI-Q-01` 的说明。
3. **重复启动**
   a. 触发条件：同一实例第二次收到启动指令。
   b. 系统行为：返回 `already_started` 与已有端口；不新建监听。
   c. 用户感知：错误码 + 既有端口。
4. **停机时仍有在途请求**
   a. 触发条件：停止指令到达时请求尚未完成。
   b. 系统行为：在途请求以 503 结束；1 秒内完成资源回收。
   c. 用户感知：`ingest.shutting_down`（若响应可写出）。

## 6.2 一次性 token 的生成、校验与失效

### 6.2.1 业务规则

1. **生成时机与生命周期（SI-E-09）**（状态型）：When 服务启动流程开始，the sc-ingest shall 生成一个新的 token；该 token 的生命周期等于本次服务实例的生命周期，服务停止后永久失效，不得被持久化以便下次复用。
   a. 触发条件：每次成功启动（新实例）。
   b. 系统行为：生成 → 仅在内存持有 → 停机即丢弃；重启产生新值（旧值不可复活）。
   c. 可复核证据：连续 20 次启动的 token 互不相等；重启两次后，用第一次的 token 投递 → 拒绝；`grep -rn "static.*TOKEN\|OnceLock.*token" crates/sc-ingest/src` → 不出现跨实例静态持有。
   d. 验收落点：`SI-A-04`。

2. **熵与格式（SI-E-10）**（普遍型）：The sc-ingest shall 使用密码学安全随机源生成 token，熵不低于 128 位，并以固定长度、封闭字符集表示（只允许 `A–Z a–z 0–9 - _`），不得使用时间戳、进程号、端口号派生。
   a. 触发条件：token 生成。
   b. 系统行为：从系统熵源取 ≥ 128 位 → 编码为固定长度文本（长度在实现前由 §7.2 配置固定）；生成失败则启动失败（fail-closed）。
   c. 可复核证据：抽取 1,000 个 token → 长度集合大小 == 1；字符集断言通过；`grep -rn "process::id\|SystemTime::now\|pid()" crates/sc-ingest/src` → 不作为 token 派生来源；抽样 1,000 个值的首字符分布无明显偏斜（可选统计）。
   d. 验收落点：`SI-A-04`。

3. **凭据缺失（SI-E-11）**（异常型）：If 请求未携带凭据（无对应请求头/字段），then the sc-ingest shall 以 401 拒绝，且响应体不包含任何「期望值」「候选值」「长度提示」。
   a. 触发条件：`POST /ingest` 缺少凭据。
   b. 系统行为：判定阶段记为 `token`；返回 401 + `ingest.token_missing`。
   c. 可复核证据：无凭据请求 → 401、拒绝码 `ingest.token_missing`；响应体检索当前 token 子串 → 命中 0。
   d. 验收落点：`SI-A-05`、`SI-A-06`。

4. **凭据非法或错误（SI-E-12）**（异常型）：If 凭据格式非法（长度/字符集不符）或值不匹配，then the sc-ingest shall 一律以 401 拒绝，不得区分「格式错」与「值错」对外暴露不同状态码。
   a. 触发条件：凭据格式非法、或值与当前 token 不等。
   b. 系统行为：统一 401 + `ingest.token_invalid`；内部可记录「格式/值」两类计数（不记录明文）。
   c. 可复核证据：5 类非法样本（空串、超长、含非法字符、长度差 1、随机同长度）→ 全部 401 且拒绝码一致；响应体与日志中 token 子串命中 0。
   d. 验收落点：`SI-A-05`。

5. **常量时间比较（SI-E-13）**（普遍型）：The sc-ingest shall 以与内容无关的比较时长校验凭据，不得使用会提前返回的短路径比较；比较实现必须在源码中可定位且唯一。
   a. 触发条件：任何一次凭据校验。
   b. 系统行为：等长比较（先校验长度再逐字节全量比较，或等价常量时间实现）；长度不符同样走全量路径或明确不计时。
   c. 可复核证据：`grep -rn "==" crates/sc-ingest/src` 中不出现「token 直接 `==` 比较」；存在唯一比较函数且被 1 处调用；对「首字符不同」与「末字符不同」两类输入各 10,000 次计时，中位数差异 ≤ 20%（弱断言，仅作辅助）。
   d. 验收落点：`SI-A-05`。

6. **成功即消费（SI-E-14）**（事件型）：When 一次请求通过凭据校验，the sc-ingest shall 在同一临界区内把 token 标记为已消费；并发两个携带同一 token 的请求中，**至多一个**可以继续，另一个必须被拒绝。
   a. 触发条件：凭据校验通过。
   b. 系统行为：消费与校验原子化；消费后再校验 → 失败；不得「先处理请求再失效」。
   c. 可复核证据：并发 2 请求同 token → 恰好 1 个 2xx、1 个拒绝；顺序重放 → 第二次拒绝；`消费次数 <= 1`。
   d. 验收落点：`SI-A-05`。

7. **重放口径（SI-E-15）**（异常型）：If 已消费的 token 再次出现，then the sc-ingest shall 拒绝该请求，并返回「凭据已失效」类拒绝码；对外**不得**区分「该 token 曾存在」与「该 token 从未存在」。
   a. 触发条件：重放已消费 token；或使用任意猜测值。
   b. 系统行为：统一返回 401 + `ingest.token_invalid`（§2 `SI-Q-03` = A：进程内唯一 token，首次成功后即失效）；内部计数区分 `replayed` 与 `unknown`。
   c. 可复核证据：重放 → 401；用随机值 → 401；两次响应体逐字节相等（除请求 id 类字段外）。
   d. 验收落点：`SI-A-05`。

8. **明文不外泄（SI-E-16）**（普遍型）：The sc-ingest shall 保证 token 明文不出现在 stdout、stderr、日志、错误响应体、拒绝码、URL 查询串、写入的文件与环境变量中；只允许出现在 §2 `SI-Q-01` 所定的同进程句柄内（交付不经过任何可被记录的通道）。
   a. 触发条件：任何运行阶段（启动、请求、拒绝、停机、异常）。
   b. 系统行为：日志与错误体只记录「已消费/未消费」「长度」等非敏感信息；交付通道单独实现，不经过通用日志。
   c. 可复核证据：测试全过程捕获 stdout/stderr → token 子串命中 0；拒绝响应体检索 → 命中 0；`grep -rn "println!\|eprintln!\|tracing::\|log::" crates/sc-ingest/src` 逐行核对，凡含凭据变量者计违规 0；工作目录与 `$TMPDIR` 无新增文件（`SI-A-11`）。
   d. 验收落点：`SI-A-06`。

### 6.2.2 交互流程

```plantuml
@startuml
actor "本地投递方" as P
participant "sc-ingest" as ING

P -> ING : POST /ingest（含凭据）
ING -> ING : 判定阶段 1：方法
ING -> ING : 判定阶段 2：Host
ING -> ING : 阶段 2.5：并发准入闸（超限 → 429，不消耗 token）
ING -> ING : 判定阶段 3：凭据（常量时间比较）
alt 凭据缺失/非法/已消费
  ING --> P : 401 ingest.token_missing / token_invalid
else 凭据有效
  ING -> ING : 原子消费 token
  ING -> ING : 判定阶段 4-7
  ING --> P : 2xx 回执 或 其它拒绝码
end
@enduml
```

### 6.2.3 异常场景

1. **随机源不可用**
   a. 触发条件：系统熵源读取失败。
   b. 系统行为：启动失败（fail-closed），不生成弱随机 token。
   c. 用户感知：`handoff_failed` 或 `token_gen_failed`（不进入就绪态）。
2. **并发双请求**
   a. 触发条件：两个请求几乎同时携带同一 token。
   b. 系统行为：至多一个成功；另一个 401（不因竞态出现两个 2xx）。
   c. 用户感知：一成一败。
3. **token 被日志框架自动打印**
   a. 触发条件：调试期把凭据结构体整体 Debug 输出。
   b. 系统行为：判为违反 `SI-E-16`，验收失败。
   c. 用户感知：stdout 检索命中非 0。

## 6.3 来源校验（Host / Origin / 请求头策略）

### 6.3.1 业务规则

1. **Host 规则（SI-E-17）**（普遍型）：The sc-ingest shall 要求 `Host` 头为唯一形态「回环字面量 + 实际端口」`127.0.0.1:<bound_port>`；不接受 `localhost`、`[::1]` 等别名（§2 `SI-Q-05` = A），端口必须与本次实际绑定端口相等。
   a. 触发条件：任何请求进入判定阶段 2。
   b. 系统行为：解析 `Host` → 比对主机字面量与端口部分；不接受域名、不接受别名、不接受省略端口、不接受与 `bound_port` 不同的端口。
   c. 可复核证据：正例 `127.0.0.1:<port>` → 通过；反例（`evil.example:<port>`、`127.0.0.1:<port+1>`、`localhost`、`[::1]:<port>`）→ 403 且拒绝码为 `ingest.host_rejected`。
   d. 验收落点：`SI-A-07`。

2. **Host 拒绝（SI-E-18）**（异常型）：If `Host` 缺失、为空、含域名、端口不符或含非回环地址（含 `0.0.0.0`、私有网段、公网 IP），then the sc-ingest shall 以 403 拒绝，并在校验凭据**之前**完成该判定。
   a. 触发条件：上述任一情形。
   b. 系统行为：403 + `ingest.host_rejected`；不读取请求体；不泄露「期望 Host」以外的内部信息。
   c. 可复核证据：6 类 Host 反例全部 403；拒绝体不含 token；判定阶段计数中 `host` 阶段命中数与请求数一致。
   d. 验收落点：`SI-A-07`。

3. **Origin 白名单（SI-E-19）**（状态型）：Where 请求携带 `Origin`，the sc-ingest shall 仅当该值与「被允许的扩展来源集合」精确相等时放行；该集合**运行时注入**（§2 `SI-Q-04` = A），未注入即空集、拒绝一切 Origin 请求（fail-closed）。
   a. 触发条件：请求携带 `Origin`。
   b. 系统行为：精确匹配（不前缀匹配、不区分大小写以外的宽松规则）；未命中 → 403；未配置白名单 → 403（fail-closed）。
   c. 可复核证据：白名单注入 `chrome-extension://<id>` → 同值通过；大小写变体、末尾斜杠变体、子串包含变体 → 403；未注入白名单时任意 Origin → 403。
   d. 验收落点：`SI-A-07`。

4. **网页来源拒绝（SI-E-20）**（异常型）：If `Origin` 为 `http://` 或 `https://` 来源（含 `http://127.0.0.1:<port>` 与 `http://localhost:<port>`），then the sc-ingest shall 以 403 拒绝，不得因为「本机页面」而放行。
   a. 触发条件：网页来源直投（恶意页面或误配置）。
   b. 系统行为：单一 `Origin` 为网页来源时 403 + `ingest.origin_rejected`，不区分「本机网页」与「远端网页」；若 `Origin` 出现多个值，按 §6.3.3-4 判 400 + `ingest.header_ambiguous`，不进入本条款的 403 判定（§2.3 `U-04`）。
   c. 可复核证据：`Origin: http://127.0.0.1:<port>` → 403；`Origin: https://example.com` → 403；拒绝码一致。
   d. 验收落点：`SI-A-07`。

5. **Origin 缺失的可选处理（SI-E-21）**（可选型）：Where `Origin` 缺失（非浏览器客户端、原生分享、本地脚本），the sc-ingest shall 按配置决定「接受（仅凭 token）」或「拒绝」；**默认接受**（§2 `SI-Q-05` = A），严格模式须显式配置且配置项在 §7.2 登记。
   a. 触发条件：请求无 `Origin` 头。
   b. 系统行为：默认放行至凭据判定（token 仍必须有效）；若配置为严格模式则 403 + `ingest.origin_missing`。
   c. 可复核证据：默认配置下无 Origin + 有效 token → 202 + `ingest.accepted`；严格模式下 → 403；两种配置的差异仅由配置项驱动，且配置项必须在 §7.2 登记。
   d. 验收落点：`SI-A-07`。

6. **Content-Type 规则（SI-E-22）**（普遍型）：The sc-ingest shall 要求请求声明 JSON 载荷（`application/json`，允许 `; charset=utf-8` 参数与大小写差异），其它类型一律 415；不得按内容猜测类型。
   a. 触发条件：判定阶段 5。
   b. 系统行为：解析媒体类型 → 比对主类型与子类型 → 不符则 415 + `ingest.content_type_unsupported`；缺失 `Content-Type` 同样 415。
   c. 可复核证据：`application/json`、`application/json; charset=utf-8`、`Application/JSON` → 通过；`text/plain`、`application/x-www-form-urlencoded`、`multipart/form-data`、缺失 → 415。
   d. 验收落点：`SI-A-07`。

7. **判定顺序固定（SI-E-23）**（普遍型）：The sc-ingest shall 按「方法 → Host → 凭据 → Origin → Content-Type → 限额 → 载荷结构」的固定顺序判定，且一旦某阶段拒绝即停止后续阶段；同一请求头集合必须得到同一判定结果与同一拒绝码。
   a. 触发条件：任何请求。
   b. 系统行为：阶段短路；拒绝码只反映**第一个**失败阶段；阶段顺序在源码中单点可定位。在 Host（阶段 2）与凭据（阶段 3）之间设**准入闸（阶段 2.5）**：并发计数超限即 429 + `ingest.too_many_requests`，不消耗一次性 token；该闸只做资源准入，不改变既有阶段的先后与拒绝码（§2.3 `U-08`）。
   c. 可复核证据：构造「Host 错 + 凭据错 + Origin 错」的请求 → 拒绝码为 `ingest.host_rejected`（而非凭据类）；构造「凭据错 + Origin 错」→ `ingest.token_invalid`；同一请求重复 100 次拒绝码唯一。
   d. 验收落点：`SI-A-07`、`SI-A-09`。

8. **拒绝可观测（SI-E-24）**（事件型）：When 任一阶段拒绝请求，the sc-ingest shall 产生一次拒绝事件，含「阶段标识 + 拒绝码」，且不含 token、`html` 片段与完整 `url`。
   a. 触发条件：任一阶段拒绝。
   b. 系统行为：计数 +1；事件字段封闭（阶段/拒绝码/载荷长度/请求方法）；不写文件。
   c. 可复核证据：7 类拒绝各 1 次 → 事件计数 7、阶段标识与拒绝码一一对应；事件文本检索 token 子串 → 命中 0。
   d. 验收落点：`SI-A-06`、`SI-A-09`。

### 6.3.2 交互流程

```plantuml
@startuml
actor "投递方" as P
participant "sc-ingest\n判定链" as G

P -> G : 请求（方法/头/体）
G -> G : 1 方法（仅 POST /ingest）
alt 方法或路径不符
  G --> P : 405 ingest.method_not_allowed
end
G -> G : 2 Host（回环 + 实际端口）
alt Host 不符
  G --> P : 403 ingest.host_rejected
end
G -> G : 2.5 准入闸（并发 1，不排队；超限 → 429，不消耗 token）
G -> G : 3 凭据（常量时间 + 原子消费）
alt 凭据不符/已消费
  G --> P : 401 ingest.token_invalid
end
G -> G : 4 Origin（存在时白名单；网页源一律拒绝）
alt Origin 不符
  G --> P : 403 ingest.origin_rejected
end
G -> G : 5 Content-Type（application/json）
alt 类型不符
  G --> P : 415 ingest.content_type_unsupported
end
G -> G : 6 限额（头/体/超时/并发）
G -> G : 7 载荷结构（必填字段）
G --> P : 2xx 或对应拒绝码
@enduml
```

### 6.3.3 异常场景

1. **DNS rebinding 尝试**
   a. 触发条件：恶意页面把自有域名解析到 `127.0.0.1` 后直投，`Host` 为域名。
   b. 系统行为：阶段 2 直接 403，不进入凭据判定（即使 token 被猜到也不放行）。
   c. 用户感知：`ingest.host_rejected`。
2. **Origin 大小写/斜杠变体**
   a. 触发条件：`chrome-extension://<ID>`、`chrome-extension://<id>/` 等变体。
   b. 系统行为：按 §2 `SI-Q-04` = A 精确匹配（逐字符相等）；不做大小写归一、不做末尾斜杠归一、不做子串包含。
   c. 用户感知：403 + `ingest.origin_rejected`。
3. **预检请求（OPTIONS）**
   a. 触发条件：浏览器发 `OPTIONS`（跨源预检）。
   b. 系统行为：不返回 `Access-Control-Allow-Origin: *`；`OPTIONS` 一律 405 + `ingest.method_not_allowed`（§2 `SI-Q-06` = A）；不得因预检而放行实际请求。
   c. 用户感知：405 或明确的预检响应，不含通配 CORS 头。
4. **头部重复**
   a. 触发条件：应用层可见的关键头（`Origin`、`Content-Type`、token 头）出现多个值；**重复 `Host` 不在此列**——它在 hyper HTTP/1 解析层已被先行判 400 并关闭连接，不会进入应用层（§2.3 `U-04`）。
   b. 系统行为：应用层可见关键头重复 → 400 + `ingest.header_ambiguous`（§2 `SI-Q-06` = A）；不做「取第一个」的宽松处理。解析层拒绝不携带 `ingest.*` 码，验收按「400 且连接被关闭」取证。
   c. 用户感知：应用层拒绝码 `ingest.header_ambiguous`；解析层拒绝表现为 400 且连接关闭。

## 6.4 请求限额与超时

### 6.4.1 业务规则

1. **请求体上限（SI-E-25）**（普遍型）：The sc-ingest shall 对请求体设置硬上限 `max_body_bytes` = 5,242,880 B（5 MiB，§7.2 固定值；§2 `SI-Q-08` = A），超限请求以 413 拒绝，且**不得**先把超限内容完整读入内存再判断。
   a. 触发条件：`Content-Length` 大于上限，或分片累计超过上限。
   b. 系统行为：声明长度超限 → 不读体、直接 413；分片超限 → 中途终止并 413；返回 `ingest.body_too_large` + 上限值。
   c. 可复核证据：上限 +1 字节的请求 → 413；上限恰好 → 非 413；超大流（不声明长度、持续发送）→ 在累计超限处终止，峰值内存 ≤ 2 × 上限（`SI-A-08`）。
   d. 验收落点：`SI-A-08`。

2. **头部上限（SI-E-26）**（普遍型）：The sc-ingest shall 对请求头总字节数设置上限 `max_header_bytes`（默认见 §7.2），超限以 431 拒绝。
   a. 触发条件：请求头总字节超限（含单个超长头或头数量过多）。
   b. 系统行为：431 + `ingest.headers_too_large`；不进入凭据判定。
   c. 可复核证据：构造超限头 → 431；接近上限 → 非 431。
   d. 验收落点：`SI-A-08`。

3. **请求总时长上限（SI-E-27）**（普遍型）：The sc-ingest shall 对「从请求进入 handler 到响应写出完成」设置总时长上限 `request_timeout_ms`（默认 10,000 ms，见 §7.2；§2.3 `U-06`），超时以 408 结束并关闭连接；不得无限等待慢客户端。该计时**不覆盖请求头读取阶段**。
   a. 触发条件：请求进入 handler 后的慢速分片、处理阻塞或响应写出阻塞（不含读头阶段）。
   b. 系统行为：从 handler 入口起算，超时 → 408 + `ingest.request_timeout`；随后关闭连接；释放缓冲；读头阶段不在计时范围，由 HTTP/1 解析器缓冲上限兜底。
   c. 可复核证据：先完成请求头，再以每 100 ms 1 字节发送请求体并持续超过上限 → 408，且 handler 内耗时 ≤ 上限 + 500 ms；连接被关闭（对端读到 EOF/RST）。
   d. 验收落点：`SI-A-08`。

4. **并发上限（SI-E-28）**（普遍型）：The sc-ingest shall 限制同时在处理的请求数 `max_concurrency`（默认 1，见 §7.2），超出的请求以 429 拒绝，且不排队等待至成功；准入闸位于 Host 之后、凭据之前（阶段 2.5，§6.3.1-7、§2.3 `U-08`）。
   a. 触发条件：并发请求数超过上限。
   b. 系统行为：429 + `ingest.too_many_requests`（阶段标签仍为 `limit`）；被拒绝请求不消耗 token、不进 Origin/Content-Type 判定；不阻塞启动线程；不无限增长缓冲。
   c. 可复核证据：`max_concurrency + 1` 个并发请求 → 至少 1 个 429；成功数 ≤ 上限；被 429 的请求不使 token 失效（随后用同 token 的单请求仍可成功）；服务在拒绝后仍可正常处理后续请求。
   d. 验收落点：`SI-A-08`。

5. **超限后资源释放（SI-E-29）**（异常型）：If 请求因超限/超时/并发被拒绝，then the sc-ingest shall 在 1 秒内关闭连接并释放其在途缓冲，不得留下悬挂连接或单调增长的内存。
   a. 触发条件：任一拒绝路径。
   b. 系统行为：关闭连接 → 释放 → 计数；不把被拒绝的载荷放进「已接收」集合。
   c. 可复核证据：连续 1,000 次超限拒绝后，稳态内存较基线增幅 ≤ 10%；`在途连接数` 在拒绝后 1 秒内归零（测试可观测）。
   d. 验收落点：`SI-A-08`。

6. **载荷结构校验（SI-E-30）**（普遍型）：The sc-ingest shall 要求载荷包含必填字段 `url` 与 `html`（字段名与语义见 §7.1），缺失、类型错误或为空串时以 400 拒绝；**未知字段一律拒绝**（§2 `SI-Q-06` = A），与必填缺失同为 400 + `ingest.invalid_payload`。
   a. 触发条件：JSON 语法错误、必填缺失、类型不符、空串。
   b. 系统行为：400 + `ingest.invalid_payload`，并给出**字段名**（不含字段值）；不返回部分接收结果。
   c. 可复核证据：6 类非法载荷 → 全部 400 且给出字段名；合法载荷 → 非 400；错误体不含 `html` 片段。
   d. 验收落点：`SI-A-09`。

### 6.4.2 交互流程

```plantuml
@startuml
participant "投递方" as P
participant "sc-ingest" as ING

P -> ING : 请求头
ING -> ING : 头部字节计数（> 上限 → 431）
ING -> ING : 并发计数（> 上限 → 429）
ING -> ING : handler 入口起算总时长（不含读头阶段）
P -> ING : 请求体分片（累计 > 上限 → 413）
alt 超时
  ING --> P : 408 ingest.request_timeout
else 体完整
  ING -> ING : JSON 结构校验
  ING --> P : 2xx 或 400 ingest.invalid_payload
end
ING -> ING : 关闭连接 + 释放缓冲
@enduml
```

### 6.4.3 异常场景

1. **未声明长度的超大流**
   a. 触发条件：无 `Content-Length`、持续发送。
   b. 系统行为：累计超限即终止（413），不等待流结束。
   c. 用户感知：413 + 上限值。
2. **慢速攻击（Slowloris 形态）**
   a. 触发条件：极慢速发送请求头，或进入 handler 后极慢速发送请求体。
   b. 系统行为：读头阶段由 HTTP/1 解析器缓冲上限兜底（不计入 10 s 总时长，§2.3 `U-06`）；进入 handler 后超总时长上限 → 408；连接关闭；并发槽释放。
   c. 用户感知：408；读头阶段被解析器拒绝时表现为连接关闭（无 `ingest.*` 码）。
3. **并发风暴**
   a. 触发条件：瞬时大量同 token 请求（token 只能成功一次）。
   b. 系统行为：阶段 2.5 准入闸先拒超限者（429，不消耗 token）；通过闸的请求再由凭据原子消费保证至多 1 个 2xx。
   c. 用户感知：混合 2xx/401/429，且 2xx 计数 ≤ 1。

## 6.5 失败码与 HTTP 状态映射

### 6.5.1 业务规则

1. **映射唯一（SI-E-31）**（普遍型）：The sc-ingest shall 让每个拒绝场景映射到唯一的「HTTP 状态 + 拒绝码」组合，映射表封闭、可枚举、可复算（见 §7.3）；同一拒绝码不得对应两个状态，同一状态下的不同原因必须用不同拒绝码区分。
   a. 触发条件：任何拒绝。
   b. 系统行为：从封闭表取映射；表中不存在的场景视为缺陷（不得返回自由文本错误）。
   c. 可复核证据：对 §7.3 表逐行构造请求 → 状态与拒绝码逐项相等；`拒绝码集合` 与 §7.3 表集合差集为空。
   d. 验收落点：`SI-A-09`。

2. **4xx/5xx 口径（SI-E-32）**（状态型）：While 返回 4xx，表示调用方可修正（缺凭据、来源不符、类型不符、超限、载荷不合法）；While 返回 5xx，只表示服务端内部缺陷或不可恢复状态（绑定/回传后的内部错误、未捕获异常）；任何拒绝都不得用 2xx 包装。
   a. 触发条件：请求处理结束。
   b. 系统行为：4xx 附带可行动信息（哪个阶段、哪个字段）；5xx 只给通用拒绝码（`ingest.internal_error`），不泄露内部细节。
   c. 可复核证据：§7.3 表的 4xx 行逐项命中；5xx 用例仅出现在「注入内部错误」场景；全量用例中「2xx + 错误字段」计数为 0。
   d. 验收落点：`SI-A-09`。

3. **错误体结构（SI-E-33）**（普遍型）：The sc-ingest shall 统一错误体为 `{ code, message, detail? }`，`code` 必须是 §7.3 的拒绝码，`message` 单行 ≤ 200 字符，`detail` 只允许「字段名 / 阶段 / 上限值」；不得包含 token、载荷片段、内部路径、堆栈。
   a. 触发条件：任何拒绝响应。
   b. 系统行为：按固定结构输出；字段集合封闭；`message` 不随输入变化而拼接原文。
   c. 可复核证据：对 7 类拒绝断言三字段结构；`字段集合 ⊆ {code,message,detail}`；错误体检索 token/`html` 片段/`/` 路径 → 命中 0。
   d. 验收落点：`SI-A-09`。

4. **未捕获错误（SI-E-34）**（异常型）：If 处理路径出现未捕获错误（包括解码器内部错误），then the sc-ingest shall 返回 500 + `ingest.internal_error`，保持进程存活，且不向调用方泄露堆栈或源码位置。
   a. 触发条件：注入内部错误（测试桩）或解码器异常。
   b. 系统行为：捕获 → 记录内部计数（不含敏感内容）→ 500；进程继续服务后续请求。
   c. 可复核证据：注入错误 → 500；随后正常请求 → 非 500；响应体不含 `panic`/文件路径/行号；`panic_count=0`。
   d. 验收落点：`SI-A-09`。

5. **成功回执（SI-E-35）**（事件型）：When 载荷通过全部校验，the sc-ingest shall 返回 **202 + `ingest.accepted`** 回执并把载荷放入进程内存的「已接收」集合，同时产生一次「已接收」事件（含载荷长度与内容类型，不含 URL 全文）。
   a. 触发条件：全部校验通过。
   b. 系统行为：返回 202 + `ingest.accepted`（§2 `SI-Q-07` = A）；「已接收」集合以容量 1 替换为本次载荷（§7.4-8、§2.3 `U-09`）；事件计数 +1；不落盘、不入队。
   c. 可复核证据：合法请求 → 2xx；`received_count == 1`；工作目录与 `$TMPDIR` 无新增文件；`cargo tree -p sc-ingest` 不含 `sc-agent`。
   d. 验收落点：`SI-A-09`、`SI-A-11`。

### 6.5.2 交互流程

```plantuml
@startuml
actor "投递方" as P
participant "sc-ingest" as ING
participant "拒绝码表（封闭）" as T

P -> ING : 请求
ING -> T : 取「阶段 + 原因」对应项
alt 命中拒绝
  T --> ING : code + status
  ING --> P : 4xx / 5xx + {code,message,detail?}
else 全部通过
  ING --> P : 2xx 回执
end
@enduml
```

### 6.5.3 异常场景

1. **拒绝码表外场景**
   a. 触发条件：实现遇到未登记原因（例如新解码错误）。
   b. 系统行为：按 `ingest.internal_error` 处理（500）并登记缺口，不得临时拼自由文本。
   c. 用户感知：500 + 通用码，报告中登记该场景。
2. **2xx 包装错误**
   a. 触发条件：为「便于前端处理」把拒绝塞进 200 响应体。
   b. 系统行为：判为违反 `SI-E-32`，验收失败。
   c. 用户感知：验收断言「2xx ∧ code 非空」计数 > 0。
3. **错误体泄露载荷**
   a. 触发条件：把 `html` 前 100 字符放进 `detail`。
   b. 系统行为：判为违反 `SI-E-33`。
   c. 用户感知：错误体片段检索命中非 0。

## 6.6 与 `sc-core` 的接口边界、依赖治理与门禁同步

### 6.6.1 业务规则

1. **仅依赖 `sc-core`（SI-E-36）**（普遍型）：The `sc-ingest` shall 在 workspace 内只依赖 `sc-core`；`cargo tree -p sc-ingest` 中不得出现 `sc-agent`、`sc-tools`、`sc-store`、`sc-parser`、`sc-index`、`sc-gateway`、`sc-cli`。
   a. 触发条件：任何构建。
   b. 系统行为：依赖声明固定为 `sc-core`；出现其它成员依赖即视为越界。
   c. 可复核证据：`cargo tree -p sc-ingest --edges normal --depth 2` → 内部成员仅 `sc-core`；`just verify-deps` → `check_edge_set` 通过且 `missing=0 unexpected=0`。
   d. 验收落点：`SI-A-10`。

2. **不含业务规则（SI-E-37）**（普遍型）：The sc-ingest shall 不实现正文抽取、去重判定、`content_hash` 计算、知识点生成、模型调用、业务表读写与领域实体构造；接收层只做「是否允许进入本进程」的判定。
   a. 触发条件：任何实现与评审。
   b. 系统行为：源码中不出现 `sc-parser`/`sc-agent`/`sc-store`/`sc-tools` 的调用；不出现 `Source`/`Kp` 构造；不出现模型或数据库调用。
   c. 可复核证据：`grep -rn "sc_parser\|sc_agent\|sc_store\|sc_tools\|content_hash\|KnowledgePoint" crates/sc-ingest/src` → 命中 0；`cargo tree -p sc-ingest` 无模型/数据库客户端。
   d. 验收落点：`SI-A-10`、`SI-A-12`。

3. **零外访（SI-E-38）**（普遍型）：The sc-ingest shall 不发起任何出站连接：不做 DNS 解析、不建立 TCP 客户端连接、不跟随重定向、不下载远程资源、不访问云服务。
   a. 触发条件：任何运行阶段。
   b. 系统行为：只接受入站连接；`hyper`/`axum` 等 HTTP 实现只使用服务端能力；不引用客户端构造器。
   c. 可复核证据：`grep -rn "TcpStream::connect\|reqwest\|ureq\|Client::builder\|lookup_host\|ToSocketAddrs" crates/sc-ingest/src` → 命中 0；运行期在回环之外的「诱捕监听」上无任何连接（测试断言 `outbound_connects=0`）；`cargo tree -p sc-ingest | grep -E "reqwest|ureq|hyper-tls|hyper-rustls"` → 命中 0。
   d. 验收落点：`SI-A-11`。

4. **零文件写（SI-E-39）**（普遍型）：The sc-ingest shall 不创建、不写入、不删除任何文件或目录：包括临时文件、端口文件、token 文件、日志文件、缓存与数据库。
   a. 触发条件：任何运行阶段（含启动、请求、拒绝、停机、异常）。
   b. 系统行为：token、端口、载荷全部驻留内存；日志只输出到标准流（不落盘）；不调用文件系统 API。
   c. 可复核证据：`grep -rn "std::fs\|File::\|OpenOptions\|create_dir\|tempfile\|std::fs::write" crates/sc-ingest/src` → 命中 0；测试前后对仓库工作树（排除 `target/`）与 `$TMPDIR` 做快照 → 新增条目 0（`SI-A-11` 给出具体命令）。
   d. 验收落点：`SI-A-11`。

5. **依赖白名单登记（SI-E-40）**（普遍型）：Where 引入任何外部依赖（直接或传递），the `sc-ingest` shall 在 `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 中逐条登记 `name`、精确 `version`、`license`、`owner_task="T-11"`、`kind`，并保证 `cargo metadata` 的外部依赖名集合与白名单**双向差集为空**（`unlisted=0`、`stale=0`）。
   a. 触发条件：`Cargo.toml` 新增依赖。
   b. 系统行为：先实测依赖树 → 再登记（不留「先加依赖后补账」的窗口）；许可证必须 ⊆ `deny.toml` 的 `allow` 列表。
   c. 可复核证据：`just verify-deps` → `unlisted=0 stale=0` 且 `check_external_deps` 通过；`cargo deny check` → 退出 0；白名单条目中 `owner_task="T-11"` 的条数 == 实测 T-11 引入的外部包数。
   d. 验收落点：`SI-A-10`。

6. **不得新增 dev/build 边（SI-E-41）**（普遍型）：The sc-ingest shall 不新增 `[dev-dependencies]` 或 `[build-dependencies]`；测试必须在普通依赖与标准库范围内完成。
   a. 触发条件：编写测试。
   b. 系统行为：测试客户端使用标准库网络能力或已登记的普通依赖；不得以「测试专用」为由新增依赖。
   c. 可复核证据：`just verify-deps` → `check_dev_edges` 输出 `dev_edges=0 build_edges=0`；`grep -rn "dev-dependencies\|build-dependencies" crates/sc-ingest/Cargo.toml` → 命中 0。
   d. 验收落点：`SI-A-10`。

7. **`sc-core` 使用边界（SI-E-42）**（普遍型）：The sc-ingest shall 只把 `sc-core` 用于类型与错误**表示**（如 ID 类型的比较/展示），不得把 `DomainError` 直接当作传输层拒绝类型，也不得向 `sc-core` 请求 IO、时钟或随机源（`sc_core_domain/spec.md` §5.5 明确其零 IO 与注入式适配）。
   a. 触发条件：任何对 `sc-core` 的调用。
   b. 系统行为：传输拒绝码由 §7.3 定义，不复用 `domain.*` 码；时间与随机由接收层自行获取（不得由 `sc-core` 提供；`SI-Q-10` 已裁决接收层不复制业务规则）。
   c. 可复核证据：`grep -rn "DomainError" crates/sc-ingest/src` → 不作为 HTTP 拒绝码来源（若使用，仅允许出现在内部转换并映射为 `ingest.*`，出现位置需逐处说明）；`grep -rn "SystemTime\|Instant::now\|rand" crates/sc-ingest/src` 逐处核对（仅允许 token/超时所需，且不得由 `sc-core` 提供）。
   d. 验收落点：`SI-A-10`。

8. **门禁同步（SI-E-43）**（普遍型）：When `sc-ingest` 从骨架期进入业务切片，the 实现 shall 把 `sc-ingest` 从 `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 中移除，同时保留入口文件、`//!` 职责注释与「本 crate 不做」声明；不得删除断言本身，也不得放宽其它 crate 的骨架约束。
   a. 触发条件：T-11 实现阶段开始（本规格阶段不执行）。
   b. 系统行为：移除集合成员 → `check_skeleton_size` 的 `checked` 由 8 变为 7；`check_crate_header` 仍要求 `entries=9`。
   c. 可复核证据：`just verify-hygiene` → `checked=7`、`entries=9`、`violations=0`；`grep -n "SKELETON_PHASE_CRATES" -A 1 scripts/check_repo_hygiene.py` → 不含 `sc-ingest`。
   d. 验收落点：`SI-A-12`。

9. **用例独立与证据口径（SI-E-44）**（普遍型）：The T-11 测试 shall 使用独立前缀 `si_`（不修改既有 `test_`/`sc4_` 用例），且每条验收必须给出「命令 + 退出码 + 计数」证据；未执行项必须登记为「未验证」。
   a. 触发条件：实现阶段的测试与验收报告。
   b. 系统行为：用例命名 `si_<能力>_<场景>`；报告区分「本机实测 / 仅静态断言 / 未验证」。
   c. 可复核证据：`cargo test -p sc-ingest -- --list | grep -c '^si_'` → 实现阶段填报真实 N；既有 `sc4_` 用例计数不减（`SI-A-12`）；报告中不存在无命令支撑的「通过」断言。
   d. 验收落点：`SI-A-01`、`SI-A-12`。

### 6.6.2 交互流程

```plantuml
@startuml
participant "sc-ingest" as ING
participant "sc-core\n(类型表示)" as CORE
participant "门禁工具链" as G

ING -> CORE : 仅类型/错误表示（编译期）
G -> ING : cargo metadata / tree（只读）
G -> ING : 外部依赖白名单双向差集
G -> ING : 零外访/零写 源码检索
G --> ING : 通过 / 逐条违规项
note right of G : 不写文件、不发网络请求、不改上游规格
@enduml
```

### 6.6.3 异常场景

1. **顺手引入 `sc-agent`**
   a. 触发条件：为「直接入队」而依赖 `sc-agent`。
   b. 系统行为：`check_edge_set` 报未登记边；违反 D2。
   c. 用户感知：`unexpected=1` + 违规边。
2. **外部依赖未登记**
   a. 触发条件：`Cargo.toml` 加了依赖但未改白名单。
   b. 系统行为：`check_external_deps` 输出 `unlisted>0`，门禁红。
   c. 用户感知：未登记包名列表。
3. **白名单多登记**
   a. 触发条件：登记了实际未出现的包（预留条目）。
   b. 系统行为：`stale>0`，门禁红（白名单必须与实测一致）。
   c. 用户感知：`stale` 条目列表。
4. **为测试加 dev 依赖**
   a. 触发条件：为发 HTTP 请求而加 `reqwest` 到 `[dev-dependencies]`。
   b. 系统行为：`check_dev_edges` 红。
   c. 用户感知：`dev_edges=1`。
5. **忘记移除骨架期检查**
   a. 触发条件：实现后未改 `SKELETON_PHASE_CRATES`。
   b. 系统行为：`check_skeleton_size` 因入口行数/关键字红。
   c. 用户感知：违规项含行数与关键字。

---

# 7. 数据约束

> 本章只定义**逻辑约束**（字段语义、取值、格式、必填/唯一、字段间关系），不定义数据库类型、不定义 Rust 结构体、不定义序列化框架。本章数值全部来自 §2 已决方案（`SI-Q-01…SI-Q-12` 均已裁决），可直接写入实现。

## 7.1 投递载荷（IngestRequest）

1. **url**：必填；去除首尾空白后 1–2,048 字符（2,048 为接收层技术上限，数值与 `sc_core_domain/spec.md` §6.4-3 一致但独立定义）；接收层只校验「非空 + 长度 + 不含控制字符」（§2 `SI-Q-10` = A），**不**判 `http/https` 业务合法性，也不复制 `sc-core` 的 `Source.url` 规则；协议合法性由上层负责。
2. **html**：必填；去除首尾空白后非空；字节长度受 `max_body_bytes` 间接约束；不得为空串、纯空白。
3. **token**：必填；必须来自请求头，**不得**出现在 URL 查询串中（查询串会进入日志与浏览器历史）；长度与字符集由 §7.2 的 `token_length` 与封闭字符集决定；服务→宿主的交付通道见 §2 `SI-Q-01`（同进程句柄），一次性语义见 §2 `SI-Q-03`。
4. **未登记字段**：一律拒绝（§2 `SI-Q-06` = A），返回 400 + `ingest.invalid_payload` 并给出字段名；**不提供**「忽略未知字段」的配置开关。
5. **同一载荷重复投递**：接收层不做去重（去重属 F4/T-17 与 RT-02），每次都独立判定；重复投递的语义由上层决定。
6. **载荷驻留**：只驻留内存；进程退出即丢弃；不写盘、不入队（`SI-E-39`）。

## 7.2 接收配置（IngestConfig）

| 配置项 | 默认值 | 允许范围 | 越界行为 | 说明 |
| --- | --- | --- | --- | --- |
| `bind_addr` | `127.0.0.1` | 仅 `127.0.0.1` | 启动失败 `ingest.config_invalid` | 不得配置为 `0.0.0.0` |
| `port` | `0` | `0..=65535` | 启动失败 | `0` 表示由操作系统分配 |
| `token_length` | 43（base64url 32 字节） | 取值必须使熵 ≥ 128 位（默认编码下 22..=128） | 启动失败 | 熵要求由 `SI-E-10` 保证 |
| `token_ttl_ms` | 不适用（无此配置项） | 不得提供 | 出现该配置项即启动失败 `ingest.config_invalid` | §2 `SI-Q-03` 裁决：不定义 TTL，token 首次成功后立即失效 |
| `max_body_bytes` | 5,242,880（5 MiB） | `1,024..=33,554,432` | 启动失败 | §2 `SI-Q-08` = A：默认值固定为 5 MiB |
| `max_header_bytes` | 16,384 | `1,024..=65,536` | 启动失败 | 包括请求行 |
| `request_timeout_ms` | 10,000 | `100..=60,000` | 启动失败 | §2 `SI-Q-09` = A：总时长 10 s，**从请求进入 handler 起算**至响应写出完成，不覆盖读头阶段（§2.3 `U-06`） |
| `max_concurrency` | 1 | `1..=32` | 启动失败 | §2 `SI-Q-09` = A：并发 1，超出返回 429 |
| `origin_allowlist` | 空（拒绝一切 Origin） | 精确值集合（运行时注入） | 启动失败（格式非法） | §2 `SI-Q-04` = A：未注入即空集，拒绝一切 Origin |
| `allow_missing_origin` | `true` | 布尔（`false` 即严格模式） | 类型错误即拒绝 | §2 `SI-Q-05` = A：默认接受无 Origin |
| `accept_localhost_alias` | `false`（固定） | 仅 `false` | 设为 `true` 即启动失败 `ingest.config_invalid` | §2 `SI-Q-05` = A：不接受 `localhost` / `::1` 别名 |

## 7.3 拒绝码（IngestReject）

| 拒绝码 | HTTP 状态 | 判定阶段 | 触发条件 | 对外可含信息 |
| --- | --- | --- | --- | --- |
| `ingest.not_ready` | 503 | 就绪态 | 服务处于 `Starting`/`Stopped` | 状态名 |
| `ingest.method_not_allowed` | 405 | 方法 | 非 `POST /ingest` | 允许的方法与路径 |
| `ingest.host_rejected` | 403 | Host | Host 缺失/非回环/端口不符/含域名 | 允许的主机形态（不含内部地址） |
| `ingest.header_ambiguous` | 400 | Origin / Content-Type / 凭据头（应用层） | 应用层可见关键头出现多个值；重复 `Host` 由 HTTP/1 解析层先行 400 且不带本码（§2.3 `U-04`） | 冲突头名 |
| `ingest.token_missing` | 401 | 凭据 | 凭据缺失 | 无 |
| `ingest.token_invalid` | 401 | 凭据 | 格式非法/值不符/已消费 | 无（不区分原因） |
| `ingest.origin_rejected` | 403 | Origin | Origin 非白名单/网页来源 | 无（不回显白名单） |
| `ingest.origin_missing` | 403 | Origin | 严格模式下 Origin 缺失 | 无 |
| `ingest.content_type_unsupported` | 415 | Content-Type | 非 `application/json`/缺失 | 允许的媒体类型 |
| `ingest.headers_too_large` | 431 | 限额 | 头部超限 | 上限值 |
| `ingest.body_too_large` | 413 | 限额 | 体超限（声明或累计） | 上限值 |
| `ingest.request_timeout` | 408 | 限额 | 总时长超限 | 上限值 |
| `ingest.too_many_requests` | 429 | 限额 | 并发超限 | 上限值 |
| `ingest.invalid_payload` | 400 | 载荷结构 | JSON 非法/必填缺失/类型不符/未知字段（§2 `SI-Q-06` = A） | 字段名 |
| `ingest.shutting_down` | 503 | 就绪态 | 停机期间的在途请求 | 无 |
| `ingest.internal_error` | 500 | 内部 | 未捕获错误 | 无 |
| `ingest.config_invalid` | —（非 HTTP） | 启动 | 配置越界 | 配置项名 |
| `ingest.bind_failed` | —（非 HTTP） | 启动 | 绑定失败 | 阶段标识 `bind` |
| `ingest.handoff_failed` | —（非 HTTP） | 启动 | 回传失败 | 阶段标识 `handoff` |
| `ingest.already_started` | —（非 HTTP） | 启动 | 重复启动 | 既有端口 |

> 启动阶段的四个码不产生 HTTP 响应（服务未就绪），只通过启动回执暴露；它们同样属于 §7.3 的封闭集合，避免「启动错误用自由文本」。成功码 `ingest.accepted`（202，§2 `SI-Q-07`）是唯一成功标识，**不属于**本拒绝码表。

## 7.4 服务句柄（IngestServer）

1. **bound_host**：必填；恒为 `127.0.0.1`；只读。
2. **bound_port**：必填；`1024..=65535`；等于实际监听端口；同一实例内不变。
3. **ready**：必填；布尔；`Starting=false`、`Ready=true`、`Stopped=false`。
4. **token_delivered**：必填；布尔；表示 token 是否已通过专用通道交付；为 `false` 时不得进入 `Ready`（`SI-E-06`）。
5. **received_count**：必填；非负整数；成功接收的载荷条数。
6. **rejected_count_by_code**：必填；以 §7.3 拒绝码为键的计数映射；键集合 ⊆ §7.3。
7. **shutdown**：可调用动作；幂等（重复调用不报错）；调用后 `ready=false` 且端口释放。
8. **received_payload / `take_payload()`**：载荷驻留**容量 = 1**（最近一条成功载荷）；`take_payload()` 为可调用动作，取走后驻留位腾空（再次调用返回空）。驻留位未取走时，新的成功载荷替换旧载荷（旧载荷被丢弃），`received_count` 只增不减（§2.3 `U-09`）。
   a. 内存影响：稳态最多只保留 1 份 `html`（≤ `max_body_bytes`，默认 5 MiB），满足 §5.1-4 的「稳态额外内存 ≤ 8 MiB」；**不保留 N 条历史载荷**。
   b. 可复核证据：连续成功投递 2 次 → 驻留位仍为 1 条、`take_payload()` 只返回第 2 条；取走后再次调用返回空；1,000 次成功后内存不随条数线性增长。

---

# 8. 验收口径

> 本节不新增 EARS 条款。`SI-A-01…SI-A-12` 为 T-11 的通过判据；严格按「命令 + 退出码 + 计数」取证。**本轮只产出规格**：`SI-A-01`（条款计数与自洽）可核对；其余 11 项为**实现阶段判据**，不得写成「已验证」。

## 8.1 验收清单

| # | 命令（草案） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| SI-A-01 | `grep -cE '^\| SI-E-' docs/specs/sc_ingest/spec.md`；`grep -c '^| SI-A-'` | 条款 = **44**；验收 = **12**；正文条款与附录 A 编号差集为空；类型分布 24/9/6/4/1 | 计数行 + 集合差 |
| SI-A-02 | `cargo test -p sc-ingest si_boot_`；`lsof -nP -iTCP:<port> -sTCP:LISTEN` | 监听地址仅 `127.0.0.1:<port>`；20 次启动端口去重 ≥ 18；`bound_port ∈ 1024..=65535`；`grep -rn "0.0.0.0" crates/sc-ingest/src` 命中 0 | 监听行 + 端口列表 |
| SI-A-03 | `cargo test -p sc-ingest si_lifecycle_` | 就绪事件恰 1 次；就绪前请求 503；绑定失败/回传失败时 `ready_events=0` 且无监听；停机后端口可重绑；重复启动 `already_started` | 状态序列 + 监听快照 |
| SI-A-04 | `cargo test -p sc-ingest si_token_gen_` | 1,000 个 token 长度集合大小 1、字符集合法；20 次启动值互异；重启后旧值拒绝 | 统计行 |
| SI-A-05 | `cargo test -p sc-ingest si_token_use_` | 缺失/非法/错误 → 401；并发 2 请求恰 1 个 2xx；重放 → 401；响应体逐字节一致 | 用例计数 + 断言输出 |
| SI-A-06 | `cargo test -p sc-ingest si_secret_`；`grep` 分项 | stdout/stderr/日志/错误体/文件检索 token 子串 → 命中 0；拒绝事件不含敏感字段 | 六行 `hits=0` |
| SI-A-07 | `cargo test -p sc-ingest si_origin_` | Host 6 反例 403；Origin 白名单正反例；网页来源 403；Content-Type 正反例 415；判定顺序短路用例；`OPTIONS` → 405；HTTP/2 升级/连接被拒绝；重复 `Origin` → 400 `ingest.header_ambiguous`（重复 `Host` 由解析层先行 400 且连接关闭） | 矩阵表 + 拒绝码 |
| SI-A-08 | `cargo test -p sc-ingest si_limit_` | 413/431/408/429 各 ≥ 1 例；超限不先读全量；1,000 次拒绝后内存增幅 ≤ 10%；在途连接归零 | 四行状态 + 内存/连接计数 |
| SI-A-09 | `cargo test -p sc-ingest si_map_` | §7.3 逐行命中；`2xx ∧ code 非空` = 0；错误体三字段；未捕获错误 500 且进程存活 | 映射逐行断言 |
| SI-A-10 | `just verify-deps`；`cargo tree -p sc-ingest`；`cargo metadata` | `edges` 差集空、`unlisted=0 stale=0`、`dev_edges=0 build_edges=0`；内部依赖仅 `sc-core`；禁项检索 0 | 三类证据行 |
| SI-A-11 | `grep` 分项；测试前后工作树与 `$TMPDIR` 快照 | 零外访：客户端/出站/域名解析检索 0，`outbound_connects=0`；零写：文件 API 检索 0，新增文件 0 | 十行 `hits=0` + 快照差 |
| SI-A-12 | `cargo fmt --all -- --check`；`cargo clippy -p sc-ingest --all-targets -- -D warnings`；`just verify-all`；既有用例计数 | 三条退出码 0；`verify-hygiene` `checked=7`、`entries=9`；既有 `sc4_`/`test_` 计数不减 | 退出码 + 计数对照 |

## 8.2 命令草案

```bash
# 用例统一前缀 si_（T-11 独占）
cargo test -p sc-ingest si_

# 按能力过滤
cargo test -p sc-ingest si_boot_
cargo test -p sc-ingest si_lifecycle_
cargo test -p sc-ingest si_token_gen_
cargo test -p sc-ingest si_token_use_
cargo test -p sc-ingest si_secret_
cargo test -p sc-ingest si_origin_
cargo test -p sc-ingest si_limit_
cargo test -p sc-ingest si_map_
cargo test -p sc-ingest si_boundary_
cargo test -p sc-ingest si_nf_

# 计数目标（实现阶段填真实 N，不得预填）
cargo test -p sc-ingest -- --list | grep -c '^si_'

# 门禁与依赖
just verify-deps
just verify-hygiene
just verify-all
cargo deny check

# 监听与端口（需先取得测试输出的 <port>）
lsof -nP -iTCP:<port> -sTCP:LISTEN

# 静态检索（实现阶段执行）
grep -rn "0\.0\.0\.0" crates/sc-ingest/src
grep -rn "std::fs\|OpenOptions\|create_dir\|tempfile" crates/sc-ingest/src
grep -rn "TcpStream::connect\|reqwest\|ureq\|lookup_host\|ToSocketAddrs" crates/sc-ingest/src
grep -rn "sc_parser\|sc_agent\|sc_store\|sc_tools\|content_hash" crates/sc-ingest/src
```

## 8.3 通过定义

1. **实现阶段必过**：`SI-A-02…SI-A-11` 全部通过，`SI-A-01`（自洽计数）与 `SI-A-12`（门禁回归）通过，方可判定 T-11 达成。
2. **本轮判据**：本轮只写规格，`SI-A-01` 可核对（条款 44、验收 12、编号连续、附录 A 一致）；其余 11 项标记「未开始」。
3. **不得提前标完成**：任一项未通过或未验证，T-11 状态必须保持「未开始/进行中」；本规格**不修改** `docs/todo.md` 第 61 行，由实现阶段回填。
4. **证据等级**：每条验收必须区分「本机实测 / 仅静态断言 / 未验证」；不得用 `cargo check` 冒充测试通过。
5. **白名单前置**：依赖已拉取且 `cargo metadata --offline` 通过；在补齐 38 条传递依赖白名单前（`SI-G-07`），`SI-A-02…SI-A-11` 仍不可判定为通过，只能记「阻塞/未验证」。

## 8.4 异常场景

1. **依赖白名单未登记**（`unlisted=38`）
   a. 触发条件：`crates/sc-ingest/Cargo.toml` 已声明 `axum`/`tokio`，但 `scripts/scverify/contracts.py` 白名单未补。
   b. 系统行为：`check_external_deps` 报红（`external=98 whitelisted=59 unlisted=38`）；T-11 记「阻塞」；不得自行改用非 `axum` 实现绕过任务目标（属范围变更）。
   c. 用户感知：阻塞清单 + 待补 38 条白名单条目的说明。
2. **端口探针不可用**
   a. 触发条件：环境无 `lsof`（极简容器）。
   b. 系统行为：改用测试内观测（连接返回的本地端口）；并在报告中标注「非独立探针」。
   c. 用户感知：证据等级降级说明。
3. **环境不具备回环**
   a. 触发条件：受限沙箱禁止绑定端口。
   b. 系统行为：相关验收记「未验证」，不得以「代码看起来对」替代。
   c. 用户感知：未验证项清单。

---

# 9. 问题台账（SI-Q-01…SI-Q-12，已裁决）

> 12 项已于 **2026-11-23** 全部裁决为推荐 **A**，落地与影响见 §2。本表保留问题、选项与影响，用于回溯裁决依据，**不再构成待办事项**。

| 编号 | 问题 | 选项（历史） | 裁决（最终） | 影响 |
| --- | --- | --- | --- | --- |
| **SI-Q-01** | 端口与一次性 token 如何交付给宿主（硬约束禁止写文件） | A. 宿主进程内直接读取库返回句柄；B. 标准输出单行结构化事件；C. 宿主与库之间的进程内 IPC/通道；D. 允许写一个一次性可删除的交接文件（与「零文件写」冲突）；E. 环境变量（与「token 不得进环境变量」冲突） | **A（已裁决）**：同进程句柄；B/C/D/E 均不采用 | 落地见 §2 `SI-Q-01`；D/E 曾需放宽 `SI-E-16`/`SI-E-39`，裁决后无此需要 |
| **SI-Q-02** | `axum`/`tokio`/`tower-http` 的版本、feature、传递依赖 K 与获取方式 | A. `axum 0.8.9` + `tokio 1.45.1`（本地已有 tokio crate 文件，axum 需联网）；B. 降级 `axum 0.7.x`；C. 允许「自实现最小 HTTP/1.1 接收」替代 axum；D. 引入 vendored 依赖目录 | **A（已裁决）**：`axum 0.8.9` + `tokio 1.45.1`；允许一次性联网拉取；沙箱离线事实见 `SI-G-02` | 落地见 §2 `SI-Q-02`；C 属偏离 todo 原文「axum 本地接收」的任务目标变更，不采用 |
| **SI-Q-03** | 「一次性」的确切语义与重放响应 | A. 进程生命周期一个 token、首次成功使用即失效、后续一律 401（默认）；B. 每次启动一个 token 但可多次使用，进程重启才更换；C. 提供 TTL（如 10 分钟）后自动失效；D. 重放返回 409 以区分 | **A（已裁决）**：进程内一个 token、首次成功即失效，后续同 token 请求一律 401；若将来需要多次投递，属变更并另起裁决 | 影响插件可用性（T-12 一次投递多个载荷时会被拒）；影响 `SI-E-15`/`§7.2 token_ttl_ms` |
| **SI-Q-04** | `Origin` 白名单的来源与形态 | A. 运行时注入精确扩展 ID 集合（默认）；B. 硬编码扩展 ID（T-12 未定，暂不可用）；C. 接受任意 `chrome-extension://`（安全性下降）；D. 忽略 Origin，仅凭 token | **A（已裁决）**：运行时注入；未注入即空集、拒绝一切 Origin（fail-closed） | 落地见 §2 `SI-Q-04`；T-12 的接入契约为「注入精确来源集合」 |
| **SI-Q-05** | 无 `Origin` 的客户端与主机别名 | A. 默认接受无 Origin（仅凭 token），不接受 `localhost` 别名与 `::1`（默认）；B. 严格拒绝无 Origin；C. 接受 `localhost` 与 `::1` | **A（已裁决）**：默认接受无 Origin、仅凭 token；不接受 `localhost`/`::1` | 落地见 §2 `SI-Q-05`；移动端（T-34）接入按无 Origin 处理 |
| **SI-Q-06** | 头与载荷的宽松度 | A. 拒绝未知 JSON 字段、拒绝重复关键头（400）、`OPTIONS` 返回 405、不支持 HTTP/2（默认）；B. 忽略未知字段、取首个头、返回预检响应、支持 h2 | **A（已裁决）**：未知字段拒绝、重复关键头 400、`OPTIONS` 405、不支持 HTTP/2 | 落地见 §2 `SI-Q-06`；相关验收落 §6.3.3-3/-4、§6.4.1-6、§5.5-1 |
| **SI-Q-07** | 成功回执形态 | A. 202 + `{code:"ingest.accepted"}`（默认，表示已接收未处理）；B. 200 + 载荷摘要；C. 202 + 回执 ID（需定义 ID 归属） | **A（已裁决）**：202 + `ingest.accepted`；不定义回执 ID（见 `SI-Q-11`） | 落地见 §2 `SI-Q-07`；`SI-E-35` 固定该状态与码 |
| **SI-Q-08** | `max_body_bytes` 默认值 | A. 5 MiB（默认）；B. 1 MiB；C. 8 MiB；D. 32 MiB | **A（已裁决）**：5 MiB 固定；后续调整属变更并另起裁决 | 影响 `SI-E-25` 与内存预算（§5.1-4）；默认值写入 §7.2 |
| **SI-Q-09** | 超时与并发默认值 | A. 总时长 10 s、并发 1（默认）；B. 5 s、并发 4；C. 30 s、并发 1 | **A（已裁决）**：总时长 10 s、并发 1 | 落地见 §2 `SI-Q-09`；默认值写入 §7.2 |
| **SI-Q-10** | URL/载荷的校验归属 | A. 接收层只校验「非空 + 长度 + 无控制字符」，业务合法性交给 `sc-core`/上层（默认）；B. 接收层完整复用 `sc-core` 的 `Source.url` 规则（1–2048、http/https）；C. 接收层完全不校验 URL | **A（已裁决）**：只校验非空 / 长度 / 控制字符，不复制业务规则 | 落地见 §2 `SI-Q-10`；§7.1-1 的校验强度据此固定 |
| **SI-Q-11** | `IngestJob`/回执 ID 的类型归属 | A. T-11 不定义，接收结果只含原始载荷（默认）；B. 由 `sc-core` 新增 `IngestJob` 类型（需改 T-07 范围）；C. 由上层（T-20）定义，`sc-ingest` 只交付载荷 | **A（已裁决）**：T-11 不定义 `IngestJob`、不生成回执 ID，只交付载荷 | 落地见 §2 `SI-Q-11`；附录 B-4 的张力按「T-11 不做」收口 |
| **SI-Q-12** | 测试客户端实现方式（受 `check_dev_edges` 限制） | A. 用标准库 `TcpStream` 手写 HTTP 请求（默认）；B. 允许新增 `dev-dependencies` 并同步放宽 `check_dev_edges`；C. 复用已登记的普通依赖（如 `hyper` 客户端能力）做测试 | **A（已裁决）**：固定用标准库 `TcpStream`，不新增 dev 依赖 | 落地见 §2 `SI-Q-12`；`SI-A-07`/`SI-A-08` 的用例按此实现，`SI-E-41` 不变 |

---

# 10. 缺口登记

| 编号 | 缺口 | 现状（实测/引用） | 影响 |
| --- | --- | --- | --- |
| **SI-G-01** | T-11 无任何规格/设计/任务文档 | 本文件为首版规格；`docs/specs/sc_ingest/` 之前不存在 | 实现阶段须另起设计与任务拆解 |
| **SI-G-02** | `axum` 拉取与离线构建 | 2026-11-23 实测：`axum-0.8.9.crate`、`axum-core-0.5.6.crate` 已入缓存，`cargo metadata --offline` 通过 | 拉取阻塞**已解除**；剩余前置为白名单登记（`SI-G-07`），缺口保留为事实记录 |
| **SI-G-03** | `sc-core` 无 `IngestJob`/回执类型 | `sc_core_domain/spec.md` 仅定义 `Kp`/`Node`/`Tree`/`Source`/`Tag` 与 ID 类型 | 接收结果只能以「原始载荷」形式交付；§2 `SI-Q-11` 已裁决 T-11 不定义该类型，缺口作为事实登记保留 |
| **SI-G-04** | 扩展 ID 与 Origin 白名单未定 | T-12 未开始，`architecture.md` ADR-06 仅要求「校验来源」 | `SI-E-19` 只能 fail-closed；`SI-A-07` 的白名单正例需用注入值模拟 |
| **SI-G-05** | 「零文件写」与「跨进程交付端口/token」存在结构性张力 | 硬约束禁止写文件；跨进程传递通常需要文件/环境变量/管道 | §2 `SI-Q-01` 已裁决为**同进程句柄**，T-11 不触发该张力；跨进程场景不在 T-11 范围，张力作为历史登记保留 |
| **SI-G-06** | 骨架期卫生断言与业务实现冲突 | `check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 含 `sc-ingest`；实测 `checked=8` | 实现后必红；须按 `SI-E-43` 移除该项（本规格不改脚本） |
| **SI-G-07** | 外部依赖白名单无 T-11 条目、K 未知 | 2026-11-23 实测：加入 axum/tokio 后 `packages=107 external=98 whitelisted=59 unlisted=38 stale=0`（`verify_deps` 红） | 须一次性补齐 38 条传递依赖白名单，K=38；未补齐前 `check_external_deps` 持续红，`SI-A-02…A-11` 不可执行 |
| **SI-G-08** | 无 T-11 专属回归编号 | `docs/development.md` RT-01 属 F1+F2 的正文抽取（T-09），RT-02 属移动分享（T-34） | T-11 只能用 `si_` 用例自证，端到端需 T-12（`SI-G-10`） |
| **SI-G-09** | 顶层规格与仓库现状的 MSRV 口径不一致 | `workspace_skeleton/spec.md` §4.5.1 写 MSRV 1.85；实测 `Cargo.toml` `rust-version = "1.89"`、`rust-toolchain.toml` `channel = "1.89.0"`、`rustc 1.89.0` | 依赖选型门槛按实测 1.89 记录；不在本任务修改上游（附录 B-1）；`SI-Q-02` 裁决不消除该缺口 |
| **SI-G-10** | 无真实插件/宿主联调 | T-12（插件）、T-01（宿主）均未开始 | `SI-A-07` 的 Origin 正例、`SI-A-02` 的端口发现链路只能以测试桩模拟；端到端「插件→接收→解析」未验证 |
| **SI-G-11** | 「来源校验」无上游细则 | `architecture.md` ADR-06 仅一句「校验 Content-Type 与来源」，无 Host/Origin 细则 | 本规格的 Host/Origin 规则是**新增定义**；`SI-Q-04`/`SI-Q-05` 已于 §2 裁决，但上游无细则的缺口保留 |

---

# 附录 A EARS 条款索引（唯一计数口径：44 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| SI-E-01 | 状态型 | 仅绑定回环地址 `127.0.0.1` | §6.1.1-1 | SI-A-02 |
| SI-E-02 | 状态型 | 端口 0 由操作系统分配并回传实际端口 | §6.1.1-2 | SI-A-02 |
| SI-E-03 | 事件型 | 就绪事件恰一次，就绪前请求 503 | §6.1.1-3 | SI-A-03 |
| SI-E-04 | 异常型 | 绑定失败即失败，不换端口不降级 | §6.1.1-4 | SI-A-03 |
| SI-E-05 | 普遍型 | 回传端口值域与同刻唯一 | §6.1.1-5 | SI-A-02 |
| SI-E-06 | 异常型 | 回传失败即关闭监听（fail-closed） | §6.1.1-6 | SI-A-03 |
| SI-E-07 | 状态型 | 停机释放端口与 token | §6.1.1-7 | SI-A-03 |
| SI-E-08 | 普遍型 | 单实例单监听单 token | §6.1.1-8 | SI-A-03 |
| SI-E-09 | 状态型 | token 启动生成、进程生命周期、不持久化 | §6.2.1-1 | SI-A-04 |
| SI-E-10 | 普遍型 | ≥128 位熵、固定长度、封闭字符集 | §6.2.1-2 | SI-A-04 |
| SI-E-11 | 异常型 | 凭据缺失 → 401，不回显候选值 | §6.2.1-3 | SI-A-05 |
| SI-E-12 | 异常型 | 凭据非法/错误统一 401 | §6.2.1-4 | SI-A-05 |
| SI-E-13 | 普遍型 | 常量时间比较且实现唯一 | §6.2.1-5 | SI-A-05 |
| SI-E-14 | 事件型 | 校验通过即原子消费，并发至多一个成功 | §6.2.1-6 | SI-A-05 |
| SI-E-15 | 异常型 | 重放拒绝且不区分「曾存在/不存在」 | §6.2.1-7 | SI-A-05 |
| SI-E-16 | 普遍型 | token 明文不出现在任何输出 | §6.2.1-8 | SI-A-06 |
| SI-E-17 | 普遍型 | Host 必须为回环字面量 + 实际端口 | §6.3.1-1 | SI-A-07 |
| SI-E-18 | 异常型 | Host 缺失/非回环/端口不符 → 403 | §6.3.1-2 | SI-A-07 |
| SI-E-19 | 状态型 | Origin 存在时必须命中白名单 | §6.3.1-3 | SI-A-07 |
| SI-E-20 | 异常型 | 网页来源 Origin 一律 403 | §6.3.1-4 | SI-A-07 |
| SI-E-21 | 可选型 | Origin 缺失时按配置处理（默认接受，§2 `SI-Q-05`） | §6.3.1-5 | SI-A-07 |
| SI-E-22 | 普遍型 | Content-Type 必须为 JSON | §6.3.1-6 | SI-A-07 |
| SI-E-23 | 普遍型 | 判定顺序固定且可复算 | §6.3.1-7 | SI-A-07/SI-A-09 |
| SI-E-24 | 事件型 | 拒绝事件含阶段与拒绝码 | §6.3.1-8 | SI-A-06/SI-A-09 |
| SI-E-25 | 普遍型 | 请求体上限 413 且不先读全量 | §6.4.1-1 | SI-A-08 |
| SI-E-26 | 普遍型 | 头部上限 431 | §6.4.1-2 | SI-A-08 |
| SI-E-27 | 普遍型 | 请求总时长上限 408 | §6.4.1-3 | SI-A-08 |
| SI-E-28 | 普遍型 | 并发上限 429 | §6.4.1-4 | SI-A-08 |
| SI-E-29 | 异常型 | 拒绝后 1 秒内释放资源 | §6.4.1-5 | SI-A-08 |
| SI-E-30 | 普遍型 | 载荷结构与必填字段校验 400；未知字段拒绝（§2 `SI-Q-06`） | §6.4.1-6 | SI-A-09 |
| SI-E-31 | 普遍型 | 拒绝场景 ↔ 状态 ↔ 码 唯一映射 | §6.5.1-1 | SI-A-09 |
| SI-E-32 | 状态型 | 4xx 可修正 / 5xx 内部缺陷 / 禁止 2xx 包装 | §6.5.1-2 | SI-A-09 |
| SI-E-33 | 普遍型 | 错误体结构封闭且不含敏感信息 | §6.5.1-3 | SI-A-09 |
| SI-E-34 | 异常型 | 未捕获错误 → 500 且进程存活 | §6.5.1-4 | SI-A-09 |
| SI-E-35 | 事件型 | 成功 202 + `ingest.accepted` 与已接收事件（§2 `SI-Q-07`） | §6.5.1-5 | SI-A-09/SI-A-11 |
| SI-E-36 | 普遍型 | 只依赖 `sc-core`，不得依赖 `sc-agent` | §6.6.1-1 | SI-A-10 |
| SI-E-37 | 普遍型 | 不含业务规则（禁项清单） | §6.6.1-2 | SI-A-10/SI-A-12 |
| SI-E-38 | 普遍型 | 零外访（无 DNS/出站/重定向） | §6.6.1-3 | SI-A-11 |
| SI-E-39 | 普遍型 | 零文件写 | §6.6.1-4 | SI-A-11 |
| SI-E-40 | 普遍型 | 外部依赖白名单双向差集为空 | §6.6.1-5 | SI-A-10 |
| SI-E-41 | 普遍型 | 不新增 dev/build 依赖边 | §6.6.1-6 | SI-A-10 |
| SI-E-42 | 普遍型 | 与 `sc-core` 仅类型/错误表示边界 | §6.6.1-7 | SI-A-10 |
| SI-E-43 | 普遍型 | 门禁同步：移除骨架期检查项、保留注释 | §6.6.1-8 | SI-A-12 |
| SI-E-44 | 普遍型 | 用例 `si_` 独立前缀 + 证据口径 | §6.6.1-9 | SI-A-01/SI-A-12 |

**类型分布（合计 44）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 24 | SI-E-05, 08, 10, 13, 16, 17, 22, 23, 25, 26, 27, 28, 30, 31, 33, 36, 37, 38, 39, 40, 41, 42, 43, 44 |
| 异常型（If） | 9 | SI-E-04, 06, 11, 12, 15, 18, 20, 29, 34 |
| 状态型（While） | 6 | SI-E-01, 02, 07, 09, 19, 32 |
| 事件型（When） | 4 | SI-E-03, 14, 24, 35 |
| 可选型（Where） | 1 | SI-E-21 |

> 计数校验：24 + 9 + 6 + 4 + 1 = 44，与附录 A 的 44 行一一对应。

---

# 附录 B 与顶层规格的冲突/张力登记（不自行裁决）

| # | 主题 | 冲突双方 | 本规格处理 | 状态 |
| --- | --- | --- | --- | --- |
| B-1 | MSRV 口径 | `workspace_skeleton/spec.md` §4.5-1「MSRV 固定 1.85」 ↔ 实测 `Cargo.toml` `rust-version=1.89`、`rust-toolchain.toml` `1.89.0` | 依赖选型按**实际 1.89** 记录，同时登记 `SI-G-09`；不改上游 | 缺口保留（`SI-G-09`） |
| B-2 | 网络/异步依赖引入时序 | `workspace_skeleton/spec.md` §5.2.1-7「骨架期不得引入…可在后续任务再引」+ §5.2.1-7a「任何新增须先问」 ↔ T-11 目标「`axum` 本地接收」 | 引入本身合规；版本已定为 `axum 0.8.9` + `tokio 1.45.1`（§2 `SI-Q-02` = A），拉取前置见 `SI-G-02` | 已裁决（§2 `SI-Q-02`） |
| B-3 | `sc-ingest` 是否依赖 Agent | `architecture.md` §2「依赖方向：A1 → A4」 ↔ `workspace_skeleton/spec.md` §5.1.1 表 + `design.md` D2「只依赖 `sc-core`」 | 遵从 D2（已闭合）；本规格 `SI-E-36` 固化 | 否（D2 已闭合） |
| B-4 | 接收后是否入队 | `architecture.md` §4.1「I->>G: 入队 IngestJob」 ↔ D2「`sc-ingest` 不依赖 `sc-agent`」 | 本规格「只交付载荷、不入队」（§2 `SI-Q-11` = A）；入队归 T-20 | 已裁决（§2 `SI-Q-11`） |
| B-5 | 「一次性 token」含义 | `docs/todo.md` 第 61 行「一次性 token」 ↔ `architecture.md` ADR-06「token 每次启动生成」 | 读法定为「每次启动一个、成功一次即失效」（§2 `SI-Q-03` = A）；插件多次投递的可用性代价保留为事实 | 已裁决（§2 `SI-Q-03`） |
| B-6 | 依赖白名单的严格双向断言 | `scripts/verify_deps.py` `check_external_deps`（`unlisted=0` 且 `stale=0`） ↔ 引入 axum 需一次性登记全部传递依赖 | 本规格要求「先实测、后登记」，并把 K 未知登记 `SI-G-07` | 否（门禁事实，按门禁执行） |
| B-7 | 测试依赖边为零 | `scripts/verify_deps.py` `check_dev_edges`（dev/build 边必须 0） ↔ HTTP 集成测试通常需要客户端库 | 用标准库 `TcpStream` 手写请求（§2 `SI-Q-12` = A）；不得为测试加 dev 依赖 | 已裁决（§2 `SI-Q-12`） |
| B-8 | 骨架期入口体积断言 | `scripts/check_repo_hygiene.py` `check_skeleton_size`（`sc-ingest` 在列，入口 ≤15 行、无 `struct/use` 等关键字） ↔ T-11 必须写实现 | `SI-E-43` 要求实现阶段把 `sc-ingest` 移出集合；本规格不动脚本 | 否（实现阶段按 `SI-E-43` 执行） |
| B-9 | 无 T-11 专属回归编号 | `docs/development.md` RT-01（F1+F2，实为 T-09 正文抽取）、RT-02（F1，实为 T-34） | 登记 `SI-G-08`；T-11 用 `si_` 用例自证 | 缺口保留（`SI-G-08`） |
| B-10 | 组件编号与验收编号重名 | `architecture.md` A1–A9（组件） ↔ `workspace_skeleton/spec.md` §5.6.2 A1–A12（验收） | 本规格使用 `SI-A-*`，不复用 `A*` | 否（`design.md` D5 已说明） |
| B-11 | 来源校验无上游细则 | `architecture.md` ADR-06「校验 Content-Type 与来源」一句话 ↔ 本规格 §6.3 的 Host/Origin 细则 | 本规格新增定义，登记 `SI-G-11`；`SI-Q-04`/`SI-Q-05` 已裁决（§2），上游无细则的缺口保留 | 已裁决（§2 `SI-Q-04`/`SI-Q-05`） |

---

# 附录 C 本轮隔离核对与不动清单

| 核对项 | 方法 | 结果 |
| --- | --- | --- |
| T-11 规格不存在 | `ls docs/specs` | 创建前仅有 5 套规格，无 `sc_ingest` |
| 未改 T-06 规格 | 本轮只读 `workspace_skeleton/spec.md` 的 §5.1.1、§5.2.1、§4.5 与 `design.md` 的 D2 | 未写入任何字节 |
| 未改 T-10 规格 | 本轮只读 `sc_parser_docs/spec.md` | 未写入任何字节 |
| 未改 T-07 规格 | 本轮只读 `sc_core_domain/spec.md` | 未写入任何字节 |
| 未写代码/未跑测试 | 本轮只执行 `grep`/`ls`/`wc`/`cargo --version`/`just verify-deps`/`just verify-hygiene`（只读门禁） | 未创建或修改 `.rs`/`Cargo.toml`/`Cargo.lock`，未运行 `cargo test` |
| 未声称已验证 | 全文检索「已验证/已通过/已实测通过」 | 仅出现在禁止性表述或「实测环境版本」上下文；T-11 实现项均标「未开始」 |
| 本轮修订范围 | `git status --short`；`wc -l` | 仅 `docs/specs/sc_ingest/spec.md` 被修改；未生成 `design.md`/`tasks.md`，未写代码，未运行 `cargo test` |

**本轮不动清单**：`docs/specs/workspace_skeleton/**`、`docs/specs/sc_parser_docs/**`、`docs/specs/sc_core_domain/**`、`docs/specs/sc_parser/**`、`docs/specs/sc_store/**`、`docs/todo.md`、`docs/architecture.md`、`docs/development.md`、`docs/project-overview.md`、`docs/user-guide.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`、`.github/**`。

> 备注：本轮只读门禁执行产生了 `cargo metadata` 的正常读取，未在工作树新增文件；`target/` 属构建缓存，不在「零文件写」约束的对象范围内（该约束针对 `sc-ingest` 运行期行为，而非验收工具链）。

---

# 附录 D 编写期自检（落盘后复核）

| 核对项 | 方法 | 目标 |
| --- | --- | --- |
| 条款编号连续 | `grep -cE '^\| SI-E-' docs/specs/sc_ingest/spec.md` | 44 |
| 类型分布一致 | 附录 A 类型列分项计数 | 24 / 9 / 6 / 4 / 1 = 44 |
| 正文条款与附录一一对应 | 抽取正文 `（SI-E-NN）` 与附录 A 编号做集合差 | 差集为空 |
| 验收项连续 | `grep -c '^| SI-A-'` | 12 |
| SI-Q 台账与缺口连续 | `grep -c '^| \*\*SI-Q-'`；`grep -c '^| \*\*SI-G-'` | 12 / 11 |
| 与既有编号空间隔离 | 检索 `SC4-E-`/`SC-E-` 是否被重新定义 | 0 条新定义；仅引用 |
| 未声称已验证 | 检索「已验证」「已通过」 | 仅出现在禁止性/否定表述中 |
| 镜像（本轮未创建） | `ls .codeartsdoer/specs/` | 本轮只按产出要求写 `docs/specs/sc_ingest/spec.md`；`.codeartsdoer/specs/sc_ingest/` 未创建，故不做 `cmp` |
| 未改既有规格 | 落盘前后 `sha256` 对照 | 一致 |