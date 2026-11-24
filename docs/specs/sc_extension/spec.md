# 需求规格 · MV3 浏览器扩展（网页采集投递）（T-12）

> 版本：v0.2 ｜ 2026-11-24 ｜ 状态：**EX-Q-01…12 已全部裁决（A 方案），待用户确认** ｜ EARS 条款：**44 条**（`EX-E-01…EX-E-44`，连续编号；类型分布见附录 A）
> 特性锚点：**F1**（四入口采集之一）；对应 `docs/todo.md` 第 62 行 **T-12**「MV3 插件：content script 提取 + 投递，跑通 RT-01 端到端」；交付路径 `apps/extension/**`
> 关联条款：`docs/specs/workspace_skeleton/spec.md` §5.1.1 表（第 212 行 `sc-ingest` =「A1（局部）/ 不含业务规则」）· §5.2.1-3（第 288 行 `sc-ingest` 只允许依赖 `sc-core`）· §5.2.1-7（第 298 行「网络/异步依赖可在后续任务再引」）· §4.5-1（第 184 行 edition/MSRV）· §5.5.1-1（第 471 行四类非 Rust 例外登记）· §5.5.1-3（第 475 行禁止产物）· §5.5.1-4（第 477 行引入时序：`apps/extension` 属 T-12）· §5.5.1-7 L5（第 488 行平台绑定层）· §5.5.3-2（第 517–519 行「`package.json` 仅允许于 `apps/extension`」）· §5.6.2 A10（第 559 行 L1–L5 分层计数）
> 上游方案依据：`docs/specs/workspace_skeleton/design.md` D2（第 218 行：`sc-ingest` 只依赖 `sc-core`）· L5 行（第 607 行）· `docs/architecture.md` ADR-06（第 102–106 行：content script 提取 `outerHTML` → `POST http://127.0.0.1:<port>/ingest`）· §4.1 数据流（第 110–136 行）· `docs/development.md` §1.1（第 18 行：`apps/extension/*` 只做提取与投递、≤200 行、无依赖）· §9（第 217 行：MV3 权限最小化）· `docs/user-guide.md` §3.1（第 45–50 行）
> 接收契约来源（**T-11 已实现，本规格只引用、不修改**）：`docs/specs/sc_ingest/spec.md` v0.3 —— `SI-E-09…SI-E-16`（一次性 token）· `SI-E-17…SI-E-24`（Host/Origin/Content-Type/判定顺序）· `SI-E-25…SI-E-30`（限额与载荷结构）· `SI-E-31…SI-E-35`（失败码与 202）· §7.1（第 804–812 行载荷字段）· §7.2（第 813–827 行配置默认值）· §7.3（第 829–854 行拒绝码表）· §7.4（第 856–869 行句柄）· `docs/specs/sc_ingest/design.md` §2.10（第 829–860 行 U 裁决定稿：`axum 0.8.9`、5 MiB、10 s、并发 1、一次性 token、`X-Ingest-Token`、`Origin` 白名单运行时注入）· `docs/specs/sc_ingest/report.md`（第 1–77 行：84 例、`SI-A-01…A-11` 本机通过、真实插件 Origin 未验证）
> 正文抽取契约来源（**T-09 已实现，用于端到端判据**）：`docs/specs/sc_parser/spec.md` —— `SC3-E-32…SC3-E-41`（结构性/词表/评论/广告/登录墙剥离，第 339–391 行）· §5.7.2（第 626–660 行 RT-01 夹具清单与金标）· §5.7.4（第 680–706 行召回/残留/sha256 口径）· `docs/specs/sc_parser/report.md` 第 3 节（`recall=200/200`、`residue=0`、`script_leak=0`、`title/byline/published/language=10/10`）

> **隔离声明（硬约束）**
> 1. 本规格使用**独立编号空间**：EARS `EX-E-01…EX-E-44`、验收项 `EX-A-01…EX-A-12`、EX-Q 裁决事项 `EX-Q-01…EX-Q-12`、缺口 `EX-G-01…EX-G-10`。**不重定义** T-06 的 `A1–A12`/`I-1…I-4`、T-07 的 `SC-E-*`/`SC-A*`、T-09 的 `SC3-E-*`/`SC3-A*`、T-10 的 `SC4-E-*`/`SC4-A-*`、T-11 的 `SI-E-*`/`SI-A-*`/`SI-Q-*`/`SI-G-*`。
> 2. 本规格**不修改** `docs/specs/workspace_skeleton/**`、`docs/specs/sc_ingest/**`、`docs/specs/sc_parser/**`、`docs/architecture.md`、`docs/development.md`、`docs/user-guide.md`、`docs/todo.md`、`scripts/**`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`justfile`、`.github/**`。发现冲突只在附录 B 登记，不回写上游。
> 3. 本规格**只描述「做什么」**：不写 `design.md`、不写 `tasks.md`、不创建或修改任何 `.js` / `manifest.json` / `package.json`，不运行任何构建或测试，不实现扩展。
> 4. 本规格**不假设**宿主端（T-01/T-24）已存在；扩展 ID 按 EX-Q-08=A 由 `manifest.key` 固定，但 T-11 侧白名单注入尚未验证；不假设具备联网环境。宿主侧交付通道在本规格内只以「契约 + 冒烟替身」形式定义。
> 5. 本规格**不引入**任何业务语义解析能力：正文抽取归 `sc-parser`（T-09/T-10），知识点抽取归 T-15，落库归 T-08，入队归 T-20。
> 6. 本规格的 **44 条 EARS 计数唯一口径**为附录 A（`grep -cE '^\| EX-E-'`），正文条款编号与附录 A 行必须一一对应。

> **起始状态（2026-11-24 只读核对，命令输出为实测）**
> - `docs/specs/sc_extension/` 与 `.codeartsdoer/specs/sc_extension/` 均**不存在**（本文件创建）。`docs/specs/` 下现有 `workspace_skeleton`、`sc_core_domain`、`sc_parser`、`sc_parser_docs`、`sc_ingest`、`sc_store` 六套。
> - `apps/` 目录**不存在**（`ls apps` → No such file or directory）；仓库内**不存在** `apps/extension/**`，也不存在 `manifest.json`。
> - `scripts/check_repo_hygiene.py` 的 `check_file_whitelist` 对 L5 路径**一律判违规**（第 50–52 行）；`contracts.FORBIDDEN_ARTIFACT_PATTERNS` 含 `package.json`/`.js`/`.ts`/`.tsx`/`.css`（第 808–818 行）。因此 `apps/extension/**` 一旦落盘，当前门禁**必红**。
> - RT-01 夹具与金标**已就位**：`fixtures/web/` 10 个页面 + `fixtures/web/expected/` 10 份 JSON + `REVIEW.md`；`news_portal.json` 的 `expected_block_sha256=4ef54c8a…68fe2`；`docs/specs/sc_parser/report.md` 记录 `recall=200/200`、`residue=0`、`script_leak=0`。
> - T-11 服务端已实现（84 例），但 `docs/specs/sc_ingest/report.md` 第 5 节明确「真实插件 Origin（依赖 T-12）」**未验证**；`SI-A-12` 的 `lsof`/RSS **未验证**。
> - `docs/specs/workspace_skeleton/tasks.md` **无 T-12 任务条目**（仅在第 46、53 行以 `apps/extension/*` 作为非 Rust 例外登记）；T-12 的权威描述只在 `docs/todo.md` 第 62 行。

> **范围**：只覆盖**扩展侧的采集与投递**——装载与最小权限、用户手势触发的页面注入、DOM 序列化与结构性清洗边界、`{url, html}` 载荷组装、经 `X-Ingest-Token` 头的一次性投递、端口/token 的获取通道与安全边界、失败与用户可见反馈、RT-01 端到端复核口径。**不含**正文抽取（T-09/T-10）、PDF/图片（T-13）、知识点抽取（T-15）、去重（T-17）、落库（T-08）、入队（T-20）、接收服务实现（T-11）、移动分享（T-34）、桌面宿主与 UI（T-01/T-24）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责在用户显式点击后从当前网页的 DOM 提取页面原文并经本地回环 HTTP 一次性投递给 `sc-ingest`，为 F1「网页采集」提供唯一入口。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 收录指令 | 用户（点击扩展图标/弹窗按钮） | 一次显式手势，决定被注入的标签页与提取时机；无手势不得触发 |
| I-2 | 页面 DOM | 浏览器（当前活动标签页的主框架文档） | 待序列化的文档树；含正文、导航、广告、脚本等全部节点 |
| I-3 | 投递目标 | 宿主进程（T-01 后续）/ 冒烟夹具 | 回环地址 `127.0.0.1`、实际端口、一次性 token；形态见 §6.4 |
| I-4 | 接收回执 | `sc-ingest`（T-11 已实现） | HTTP 状态 + JSON 拒绝码；成功为 `202` + `ingest.accepted` |

> 本组件**没有**定时任务、没有消息订阅、没有云端账号。除 `127.0.0.1` 的投递外不产生任何出站请求。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 投递请求 | `sc-ingest` | `POST /ingest`，头含 `X-Ingest-Token`、`Origin: chrome-extension://<id>`、`Content-Type: application/json`；体为 `{url, html}` |
| O-2 | 用户反馈 | 用户（扩展弹窗） | 状态（未配置/就绪/提取中/投递中/成功/失败）与可操作提示 |
| O-3 | 通道清除动作 | 扩展自身存储 | 投递发起后立即清除 token；不保留 payload |
| O-4 | 可复核证据 | 验收/评审 | 端到端每页 `expected_block_sha256`、浏览器版本、扩展 ID、端口、用例计数 |

## 1.4 职责边界

**本组件负责：**

1. **最小权限装载**：MV3 清单、最小权限集、用户手势触发的注入（`EX-E-01…EX-E-07`）。
2. **DOM 原文提取**：在主框架副本上序列化 HTML，仅执行「结构性、`sc-parser` 本就会无条件剥离」的白名单删除（`EX-E-08…EX-E-19`）。
3. **载荷组装与一次性投递**：严格 `{url, html}` 两字段、token 只走请求头、由扩展自身上下文发起（`EX-E-20…EX-E-28`）。
4. **通道与安全**：端口/token 的获取、载体限制、一次性清除、fail-closed（`EX-E-29…EX-E-34`）。
5. **失败与反馈**：稳定提示映射、禁止自动重放（`EX-E-35…EX-E-39`）。
6. **端到端自证**：复用 RT-01 夹具与金标，给出可复核判据（`EX-E-40…EX-E-43`）。

**本组件不做以下事项：**

1. **不做正文抽取**：不计算文本密度、不选正文根、不剥离导航/页脚/评论/广告/推荐/分享/登录墙——这些是 `sc-parser` 的 `SC3-E-30…SC3-E-43`。扩展只保证「把页面原文交给应用」。
2. **不解析业务语义**：不生成标题、作者、时间、语言等元数据（由 `sc-parser` 抽取）；不判断重复、不计算 `content_hash`、不生成知识点。
3. **不调用模型、不访问云服务**：不出现任何云端 endpoint、API Key、SDK 调用（ADR-06、`workspace_skeleton/spec.md` §5.5.1-5）。
4. **不写业务表、不入队**：不连数据库、不创建 `IngestJob`、不做重试队列。
5. **不实现接收服务**：监听、token 生成与校验、Origin 白名单、限额全部归 T-11。
6. **不记录浏览历史**：不监听 `tabs`/`webNavigation`、不在页面加载时自动抓取、不后台批量采集。
7. **不做移动端与文件入口**：Share Extension 属 T-34，PDF/图片/截图属 T-13/RT-02。
8. **不做 UI 设计**：弹窗视觉样式归 T-24；本规格只约束「必须出现哪些状态与提示」。
9. **不引入第二门语言/工具链**：`apps/extension/**` 之外不得出现 JS/TS/`package.json`；扩展内不得引入打包器或运行时依赖（`EX-Q-09`=A 已定为零构建，见 §2.3）。
10. **不定义宿主侧实现**：宿主如何拿到端口/token、如何注册 Native Messaging host，归 T-01。

> 边界判定口径：凡是「读了 HTML 内容后对业务含义作出判断」的行为，一律不属于本组件；本组件只判断「这一页能不能原样交出去」。

---

# 2. 继承契约与编号空间

## 2.1 不可再议的上游契约

| # | 来源 | 契约内容 | 本规格落点 |
| --- | --- | --- | --- |
| K-1 | `architecture.md` ADR-06 | content script 提取 `outerHTML` → `POST http://127.0.0.1:<port>/ingest`（带一次性 token） | `EX-E-11`、`EX-E-21` |
| K-2 | `sc-ingest/spec.md` `SI-E-11`/`SI-E-12`/`SI-Q-*` | 凭据头名固定 `X-Ingest-Token`；**不允许**出现在查询串、Cookie、请求体 | `EX-E-23` |
| K-3 | `sc-ingest/spec.md` `SI-E-19`/`SI-E-20` | `Origin` 必须是运行时注入白名单的精确值；网页来源一律 403 | `EX-E-20`、`EX-E-30` |
| K-4 | `sc-ingest/spec.md` `SI-E-22` | `Content-Type` 必须为 `application/json`（允许 `; charset=utf-8`） | `EX-E-24` |
| K-5 | `sc-ingest/spec.md` `SI-E-25`/§7.2 | 请求体硬上限 **5,242,880 B**（5 MiB），413 拒绝 | `EX-E-25` |
| K-6 | `sc-ingest/spec.md` `SI-E-30`/§7.1 | 体只允许 `url` + `html` 两个必填字段；**未知字段一律 400** | `EX-E-22` |
| K-7 | `sc-ingest/spec.md` `SI-E-35`/`SI-Q-07` | 成功唯一口径：`202` + `ingest.accepted` | `EX-E-38` |
| K-8 | `sc-ingest/spec.md` `SI-E-14`/`SI-E-15` | token 一次性：首次成功后立即失效，重放 401 | `EX-E-32`、`EX-E-37` |
| K-9 | `sc-ingest/spec.md` §7.2 `max_concurrency=1`、`request_timeout_ms=10000` | 服务端并发 1、总时长 10 s；429 不消耗 token | `EX-E-39`、`EX-A-06` |
| K-10 | `sc-ingest/spec.md` `SI-E-17` | `Host` 必须是 `127.0.0.1:<bound_port>`，不接受 `localhost`/`[::1]` | `EX-E-21`、`EX-E-33` |
| K-11 | `development.md` §1.1（第 18 行） | `apps/extension/*`：JS、只做提取与投递、**≤200 行**、无依赖 | `EX-E-44`、`EX-G-06` |
| K-12 | `development.md` §9（第 217 行） | MV3、权限最小化（`activeTab` + `scripting` + 本地主机访问） | `EX-E-02`、`EX-E-03` |
| K-13 | `workspace_skeleton/spec.md` §5.5.3-2 | `package.json` **仅允许**存在于 `apps/extension` | `EX-E-44`、附录 B-1 |
| K-14 | `workspace_skeleton/spec.md` §5.1.1-4 | `apps/*` 不得成为 workspace 成员 | `EX-E-44` |
| K-15 | `sc-parser/spec.md` `SC3-E-32` | 无条件剥离集合：`script/style/noscript/template/注释/iframe/object/embed/svg/canvas/form/hidden/display:none` | `EX-E-13`（插件剥离集合必须是其**子集**） |
| K-16 | `sc-parser/spec.md` §5.7.4 | RT-01 判据：召回/残留/`expected_block_sha256` | `EX-E-41` |

## 2.2 编号空间

| 前缀 | 用途 | 数量 | 说明 |
| --- | --- | --- | --- |
| `EX-E-xx` | EARS 需求条款 | 44 | 连续；唯一计数口径为附录 A |
| `EX-A-xx` | 验收项 | 12 | `EX-A-01…EX-A-12` |
| `EX-Q-xx` | EX-Q 裁决事项 | 12 | 均**已裁决（A 方案）**，见 §2.3；历史 A/B/C 选项保留供回溯 |
| `EX-G-xx` | 缺口 | 10 | 事实登记，不因裁决而消失 |

## 2.3 EX-Q 裁决定稿（v0.2）

> 用户最终裁决：`EX-Q-01…EX-Q-12` **全部采信推荐 A**。本节为当前生效口径，逐条给出「编号 → A 方案 → 影响条款 → 落地方式」；§9 保留原始 A/B/C 选项供回溯。

| # | 编号 | A 方案（定稿） | 影响条款 | 落地方式 |
| --- | --- | --- | --- | --- |
| 1 | EX-Q-01 | 端口/token 经**用户手工粘贴**取得（写入 `chrome.storage.session`，用后即删）；`mode=host` 预留 Native Messaging，实现归 T-01 | `EX-E-29…EX-E-34`、§7.2 | 弹窗输入端口 + token；host 通道只定义接口，不在 T-12 实现 |
| 2 | EX-Q-02 | DOM 仅做**结构性白名单**清洗，删除集合 ⊆ `SC3-E-32` | `EX-E-13`、`EX-E-15`、`EX-E-14` | 只删 `script`/`style`/`noscript`/`template`/注释，其余节点一律保留 |
| 3 | EX-Q-03 | 注入用 `activeTab` + **用户手势** + `scripting` | `EX-E-02`、`EX-E-05`、`EX-A-02` | 清单无 `content_scripts`；无 `tabs.onUpdated`/`webNavigation`/`alarms` |
| 4 | EX-Q-04 | token 载体为 `chrome.storage.session` | `EX-E-30`、`EX-E-31`、`EX-E-32` | 禁 `storage.local`/`sync`；投递发起即删 |
| 5 | EX-Q-05 | 超大 `data:` URI **清空属性值**（保留属性名、节点与 `figcaption`） | `EX-E-17`、`EX-E-25`、`EX-G-07` | `src`/`srcset`/`href` 的 `data:` 值置空串；仍超 5 MiB 则 N-08 |
| 6 | EX-Q-06 | **仅整页**模式，不做选区 | `EX-E-11`、§10 | 忽略网页选区，`html` 始终为整页原文 |
| 7 | EX-Q-07 | token 失效 → **立即失败 + 重新获取**，禁止自动重试 | `EX-E-32`、`EX-E-37`、`EX-E-35`/`EX-E-36` | 401 映射 N-02；不刷新 token、不重放、不退避重试 |
| 8 | EX-Q-08 | 扩展 ID 用 `manifest.key` **固定** | `EX-E-20`、`EX-A-08`、`EX-G-02` | 清单写开发期公钥；T-11 白名单注入该 ID |
| 9 | EX-Q-09 | **零构建**，不引入 `package.json` 依赖 | `EX-E-44`、`EX-A-12`、`EX-G-06` | 无 `package.json`、无打包器；测试用 `.mjs` + `node --test` |
| 10 | EX-Q-10 | 门禁例外修订**在 T-12 内同步改 scripts**（单点判定） | `EX-E-44`、`EX-A-11`、附录 B-2/B-4、`EX-G-05` | **本规格阶段不改 `scripts/**`**；列为 T-12 任务执行项 |
| 11 | EX-Q-11 | RT-01 **手工冒烟为基线**，`--headless=new` 为增强 | `EX-A-08`、`EX-E-42`、`EX-G-03` | 手工逐页 10 页 + 证据表；headless 可行则作回归，登记版本与限制 |
| 12 | EX-Q-12 | **稳定版 + 前一版**并实测回环请求（含是否触发 `OPTIONS`） | §5.5-1、`EX-G-09`、`EX-A-08` | 记录浏览器版本与预检结论；若触发 `OPTIONS`（T-11 返回 405）则回表追加方案 |

## 2.4 与 T-11 接收契约的对齐表（本规格只引用，不改上游）

| 契约项 | T-11 口径 | 扩展侧必须做的事 | 扩展侧禁止做的事 |
| --- | --- | --- | --- |
| 方法/路径 | `POST /ingest`；`OPTIONS` → 405 | 只发 `POST` | 不发预检、不发 `GET`/`HEAD`、不跟随重定向 |
| `Host` | 精确 `127.0.0.1:<bound_port>` | 只连 `127.0.0.1` + 注入端口 | 不用 `localhost`、不用 `[::1]`、不硬编码端口 |
| 凭据 | 头 `X-Ingest-Token`；一次性 | 从会话存储读一次、用完即清 | 不进查询串、不进 body、不进 Cookie、不进日志 |
| `Origin` | 精确匹配注入的 `chrome-extension://<id>` | 由扩展自身上下文发起请求 | 不在 content script 内 `fetch`、不手工伪造 `Origin` |
| `Content-Type` | `application/json`（可带 `charset=utf-8`） | 固定声明 JSON | 不用 `text/plain`、不发 `FormData` |
| 载荷字段 | 仅 `url`、`html`；未知字段 400 | 只组装两字段 | 不加 `title`/`token`/`timestamp`/`selectedText` 等字段 |
| 体积 | ≤ 5,242,880 B | 发送前本地精确计算并预检 | 不靠「发出去等 413」兜底 |
| 成功 | `202` + `ingest.accepted` | 只有此组合才判成功 | 不把任意 2xx 当成功 |
| 失败 | 401/403/405/408/413/415/429/431/400/500/503 | 映射为稳定用户提示 | 不自动重发、不自动重试、不降级为明文 http 广播 |

---

# 3. 领域术语

**浏览器扩展（MV3 插件）**
: 以 Manifest V3 声明、由 Chromium 系浏览器加载的独立前端包；本规格中正式名「扩展」，别名「插件」，正文统一用「扩展」。

**用户手势**
: 由用户显式点击（扩展图标、弹窗按钮、上下文菜单）产生的一次输入事件；只有它能授予 `activeTab` 临时权限并触发页面注入。

**主框架（top frame）**
: 标签页自身文档所在的顶层浏览上下文；扩展只对其提取，不遍历 `iframe` 子树。

**页面原文**
: 文档根元素序列化后的 HTML 文本（`document.documentElement.outerHTML` 语义），不经过任何正文判定。

**结构性清洗**
: 只删除 `sc-parser` 本就会无条件剥离的节点（`script`/`style`/`noscript`/`template`/注释），用于控制体积与防止脚本内容外泄；不改变任何可能承载正文的节点。

**业务性剥离**
: 依据文本密度、区域词表、同构块结构等业务规则移除导航/页脚/评论/广告等区域；**属 `sc-parser`**，扩展禁止执行。

**投递通道（channel）**
: 把「回环端口 + 一次性 token」交给扩展的路径；本规格限定为 `smoke`（用户手工粘贴）与 `host`（宿主注入）两种上下文。

**冒烟模式（smoke mode）**
: T-12 自证用的降级通道——宿主未就绪时，由用户在扩展弹窗手工填入端口与 token，仅存于会话内存，用后即弃；不是产品长期形态。

**一次性 token**
: 由 `sc-ingest` 启动时生成、成功校验一次后立即失效的高熵凭据；任何重放都会得到 401。

**预检（preflight）**
: 扩展在发送前对「通道就绪、token 有效、载荷非空、体积未超限」四项做的本地检查；不通过则**不发送**。

---

# 4. 角色与边界

## 4.1 核心角色

- **读者（用户）**：在浏览器中阅读网页，点击扩展图标触发一次收录；只看到「成功/失败 + 下一步」。
- **评审者/验收人**：按 §8 命令取证，核对权限最小性、载荷契约、token 不泄露、RT-01 端到端一致。
- **宿主进程（T-01 后续 / 冒烟替身）**：生成或转发「端口 + token」，回收投递结果；T-12 阶段以冒烟模式代替。

## 4.2 外部系统

- **`sc-ingest`（已实现）**：接收端点、一次性 token 校验、Origin 白名单、限额与拒绝码。
- **浏览器（Chromium 系）**：提供扩展运行上下文、`activeTab` 授权、DOM 与网络栈；决定 `Origin` 取值。
- **`sc-parser`（已实现，间接）**：宿主在收到载荷后执行正文抽取；T-12 的端到端判据以其输出为准，但扩展不直接调用它。
- **门禁工具链（`python3 -B scripts/*`、`node --test`）**：提供静态与单元证据。

## 4.3 交互上下文

```plantuml
@startuml
actor "读者" as U
actor "评审者" as Rev
participant "浏览器扩展\n(apps/extension)" as X
participant "宿主进程\n(T-01 / 冒烟替身)" as H
participant "sc-ingest\n(127.0.0.1:port)" as I
participant "sc-parser\n(T-09，宿主侧)" as P

U --> X : 点击「收录当前页」
X -> X : 注入 + 序列化 DOM + 结构性清洗
H --> X : 端口 + 一次性 token（通道见 §6.4）
X -> I : POST /ingest {url, html}\nX-Ingest-Token / Origin / JSON
I --> X : 202 ingest.accepted 或 4xx 拒绝码
I --> H : 内存载荷（5 MiB 内）
H -> P : 解析正文（不属本组件）
X --> U : 成功 / 失败 + 下一步
Rev --> X : 静态检查（manifest / 权限 / 无远程代码）
Rev -> H : 运行冒烟夹具并核对 sha256
@enduml
```

图中不展示扩展内部文件划分、不展示浏览器扩展加载机制、不展示宿主实现细节。

---

# 5. DFX 约束

## 5.1 性能

1. 用户点击到「投递已发出」的中位耗时 ≤ 1,500 ms（≤ 200 KB 的典型页面；不含服务端处理）。
2. 序列化 + 结构性清洗的耗时 ≤ 300 ms（≤ 1 MiB 页面，参考机 4 核 / 8 GB）。
3. 扩展在空闲状态下不得有周期性定时器、轮询或后台扫描；稳态内存增量 ≤ 20 MiB（仅弹窗打开时）。

## 5.2 可靠性

1. 同一页面在同一 token 下**只能投递一次**；不得因 UI 重复点击产生第二个请求（一次性 token 下第二个请求必然 401）。
2. 投递结果必须由服务端回执决定，不得以「网络请求已发出」推定成功。
3. 扩展崩溃/被浏览器回收后不得遗留未清除的 token（见 `EX-E-32`）。
4. 页面提取必须对异常 DOM（未闭合标签、超深嵌套、超长文本）不抛未捕获异常；失败必须落到用户可见提示。

## 5.3 安全性

1. **权限最小化**：不得申请 `<all_urls>`、`tabs`、`history`、`cookies`、`webRequest`、`clipboardRead`（见 `EX-E-02`）。
2. **无远程代码**：不得加载远程脚本、不得 `eval`/`new Function`/远程 `import()`；CSP 不得放宽。
3. **凭据不外泄**：token 明文不得出现在 `console.*`、日志、错误上报、弹窗文本节点、URL、Cookie、文件、`storage.local/sync`（`EX-E-31`）。
4. **一次性只读一次**：token 只允许被投递动作读取一次，投递发起后立即从载体删除（`EX-E-32`）。
5. **不回退到不安全通道**：不得改用 `http://localhost`、不得改用网页 `postMessage` 广播、不得把载荷写到剪贴板或下载文件。
6. **不采集浏览数据**：不读取标签页标题列表、不监听页面跳转、不上报 URL 到任何第三方。

## 5.4 可维护性

1. 每个源文件必须有单行职责注释，并显式写「本文件不做什么」。
2. 提取、载荷组装、通道、投递、提示五类关注点必须可分别定位；不得把业务判定混入提取器。
3. 用户可见提示必须是**封闭枚举**（§7.3），不得临时拼自由文本。
4. 端到端证据必须包含「浏览器版本 + 扩展 ID + 端口 + 每页 sha256」，不得只给结论。

## 5.5 兼容性

1. 目标运行时：Chromium 系浏览器的 MV3 实现（Chrome / Edge）；按 `EX-Q-12`=A 只支持「当前稳定版 + 前一个大版本」，实施前必须实测本地回环请求是否触发预检（见 §2.3、`EX-G-09`）。
2. 不得依赖 `chrome.*` 之外的非标准 API；不得依赖 Firefox `browser.*` 专有行为。
3. 扩展包必须是**可直接加载的目录**（未压缩亦可），不依赖构建产物；`EX-Q-09`=A 定为**零构建**，不引入任何构建步骤（见 §2.3）。
4. 无网络环境下必须能构建与自测（离线优先）；除 `127.0.0.1` 外不得有运行时出站请求。
5. `apps/extension/**` 不参与 Cargo workspace，不受 Rust MSRV 约束；但它不得改变 `crates/**` 的 edition/MSRV 口径（顶层 §4.5-1 的 1.85 与仓库实际 1.89 的既有不一致，见附录 B-5，属上游缺口）。
6. **依赖与许可证**：`EX-Q-09`=A 零构建，T-12 不得新增任何 JS 依赖（含打包器）；若后续任务确需变更，必须另立裁决并逐条登记 `name`/精确 `version`/`license`/`owner_task="T-12"`，许可证必须落在 `deny.toml` 的 `allow` 列表内；未登记不得进入交付。

---

# 6. 核心能力

## 6.1 装载、权限与运行边界

### 6.1.1 业务规则

1. **MV3 清单（EX-E-01）**（普遍型）：The extension shall 以 `manifest_version: 3` 声明，后台能力由 service worker 承担，不得使用 MV2 的持久后台页。
   a. 验收条件：当静态读取清单时，`manifest_version` 应当等于 `3`，且不存在 `background_page`/`browser_action` 等 MV2 字段。
   b. 可复核证据：`node -e` 读取清单并断言字段；`grep` 检索 MV2 字段命中 0。
   c. 验收落点：`EX-A-02`。

2. **最小权限集（EX-E-02）**（普遍型）：The extension shall 只申请 `activeTab`、`scripting`、`storage` 三项权限（`EX-Q-01`=A：T-12 只实现手工通道；预留的 host 通道若日后启用 Native Messaging，可另加 `nativeMessaging`，见 §2.3）；不得申请 `tabs`、`history`、`cookies`、`webRequest`、`webNavigation`、`clipboardRead`、`downloads`。
   a. 验收条件：当读取清单的 `permissions` 时，集合应当是上述三项的子集（含可选 `nativeMessaging`），差集为空。
   b. 可复核证据：清单 `permissions` 原文 + 断言脚本输出 `forbidden_permissions=0`。
   c. 验收落点：`EX-A-02`、`EX-A-09`。

3. **回环主机访问（EX-E-03）**（普遍型）：The extension shall 只把 `http://127.0.0.1/*` 写入 `host_permissions`；不得申请 `file:///*`。端到端夹具必须由本地回环静态服务暴露为 `http://127.0.0.1:<static_port>/`，不得依赖文件访问授权。
   a. 验收条件：当读取 `host_permissions` 时，不得出现 `<all_urls>`、`*://*/*`、`https://*/*` 或任何远程域名。
   b. 可复核证据：`host_permissions` 原文 + `wildcard_hits=0`。
   c. 验收落点：`EX-A-09`。

4. **无远程代码与默认 CSP（EX-E-04）**（普遍型）：The extension shall 不加载任何远程脚本、不使用 `eval`/`new Function`/字符串形式 `setTimeout`、不远程 `import()`；`content_security_policy.extension_pages` 不得放宽到允许 `unsafe-eval` 或远程 `script-src`。
   a. 验收条件：当检索扩展源码与清单时，`eval(`、`new Function`、`unsafe-eval`、`http(s)://`（除 `127.0.0.1`）命中数应当为 0。
   b. 可复核证据：`grep -rn` 分项命中 0。
   c. 验收落点：`EX-A-02`、`EX-A-10`。

5. **只在用户手势后注入（EX-E-05）**（状态型）：Where 用户点击扩展图标或弹窗按钮，the extension shall 才对当前活动标签页执行一次注入；页面加载、标签切换、浏览器启动均不得自动注入或自动抓取。
   a. 验收条件：按 `EX-Q-03`=A 定稿 → 清单不含 `content_scripts` 声明、源码不含 `tabs.onUpdated`/`webNavigation`/`alarms`；手动打开 10 个页面后未点击 → 服务端 `received_count` 必须保持 0。
   b. 可复核证据：清单与源码检索命中 0；注入触发点仅在用户手势回调；服务端计数为 0。
   c. 验收落点：`EX-A-02`、`EX-A-05`。

6. **零第三方出站（EX-E-06）**（普遍型）：The extension shall 除 `http://127.0.0.1:<port>/ingest` 外不发起任何网络请求；不得引入统计、崩溃上报、字体、CDN 资源。
   a. 验收条件：当检索源码中的 URL 字面量时，应当只出现 `127.0.0.1` 形态；`fetch(`/`XMLHttpRequest`/`sendBeacon` 的调用点数应当等于投递点数量。
   b. 可复核证据：URL 字面量清单 + 调用点计数。
   c. 验收落点：`EX-A-10`。

7. **可复现装载（EX-E-07）**（普遍型）：The extension shall 能以「加载已解压的扩展程序」方式从 `apps/extension/` 直接装载，不依赖网络下载、不依赖本地服务、不依赖构建产物目录。
   a. 验收条件：当在干净浏览器配置中直接加载该目录时，扩展应当成功启用且无清单错误。
   b. 可复核证据：浏览器「扩展程序」页截图或 `chrome://extensions` 的 loader 输出 + 扩展 ID。
   c. 验收落点：`EX-A-02`、`EX-A-08`。

### 6.1.2 交互流程

```plantuml
@startuml
actor "读者" as U
participant "扩展弹窗" as P
participant "扩展 service worker" as S
participant "当前标签页（主框架）" as T
participant "sc-ingest" as I

U -> P : 点击扩展图标
P -> P : 读取通道状态（未配置 / 就绪）
alt 通道未配置
  P --> U : 提示「先完成连接」（§7.3 N-01）
else 通道就绪
  U -> P : 点击「收录当前页」
  P -> S : 收录请求（含目标 tab）
  S -> T : activeTab + scripting 注入提取函数
  T --> S : 序列化 HTML（结构性清洗后）
  S -> S : 组装 {url, html} + 预检体积/通道
  alt 预检失败
    S --> P : 失败状态 + 提示
  else 预检通过
    S -> I : POST /ingest（X-Ingest-Token / Origin / JSON）
    I --> S : 202 ingest.accepted 或拒绝码
    S -> S : 立即清除 token
    S --> P : 成功 / 失败 + 下一步
  end
  P --> U : 结果
end
@enduml
```

### 6.1.3 异常场景

1. **扩展被浏览器回收后重开**
   a. 触发条件：service worker 因空闲被终止，用户再次点击。
   b. 系统行为：从会话存储恢复通道状态；token 若已被清除则进入「未配置」态。
   c. 用户感知：提示「连接已失效，请重新获取」（§7.3 N-02）。

2. **清单权限被用户撤销**
   a. 触发条件：用户在 `chrome://extensions` 关闭站点访问或文件访问。
   b. 系统行为：注入失败，判为不可注入页面。
   c. 用户感知：提示「该页面不允许扩展访问，请检查站点权限」（§7.3 N-03）。

3. **同一页面重复点击**
   a. 触发条件：用户在投递完成前再次点击。
   b. 系统行为：第二次点击必须在「进行中」状态被抑制，不产生第二个请求。
   c. 用户感知：按钮置灰 + 「正在收录」。

## 6.2 页面提取与 DOM→正文边界

### 6.2.1 业务规则

1. **提取范围为主框架（EX-E-08）**（普遍型）：The extension shall 只从当前活动标签页的**主框架**文档提取，不遍历 `iframe`/`frame` 子树，不读取跨源子框架内容。
   a. 验收条件：当对含 3 个 iframe（其中 1 个跨源）的测试页提取时，输出 `html` 应当只包含主文档节点，且不含子框架文档内容。
   b. 可复核证据：输出中检索子框架专属标记命中 0。
   c. 验收落点：`EX-A-03`。

2. **不可注入页面必须显式失败（EX-E-09）**（异常型）：If 目标页为 `chrome://`、`edge://`、`about:`、扩展商店页、浏览器内置 PDF 阅读器、或未授权的 `file://`，then the extension shall 不发送任何请求，并给出稳定提示。
   a. 验收条件：对上述 6 类目标页各触发一次 → 服务端 `received_count` 不变，用户看到 §7.3 N-03/N-04。
   b. 可复核证据：6 类逐条结果 + 计数不变。
   c. 验收落点：`EX-A-05`。

3. **投递对象是页面原文（EX-E-10）**（普遍型）：The extension shall 把「文档根元素序列化后的 HTML」作为 `html` 字段，**不得**把可见文本、纯文本、Markdown 或正文片段作为 `html`。
   a. 验收条件：对固定夹具页提取后，`html` 应当包含标签结构（至少包含 `html`/`body`/`article` 或 `main` 之一），且不应当是纯文本。
   b. 可复核证据：输出首尾片段 + 标签计数 > 0。
   c. 验收落点：`EX-A-03`。

4. **序列化等价 `outerHTML`（EX-E-11）**（普遍型）：The extension shall 序列化范围等于文档根元素（`outerHTML` 语义），不得只序列化 `body`、不得只序列化选区（`EX-Q-06`=A：T-12 只做整页，不支持选区，见 §2.3）、不得拼接渲染后截图文本。
   a. 验收条件：夹具页 `docs_site.html` 提取结果经解析后，其 `html` 元素的子节点集合应当与原文档一致（除 `EX-E-13` 白名单节点）。
   b. 可复核证据：节点路径集合差集（仅白名单差异）。
   c. 验收落点：`EX-A-03`。

5. **不改动用户页面（EX-E-12）**（普遍型）：The extension shall 在副本上执行序列化与清洗，禁止修改页面的真实 DOM、禁止插入可见元素、禁止改写滚动位置。
   a. 验收条件：提取前后对页面执行「节点数 + `body` 文本 + 滚动位置」快照比对，差异应当为 0。
   b. 可复核证据：三项快照差值为 0。
   c. 验收落点：`EX-A-03`。

6. **结构性清洗白名单（EX-E-13）**（普遍型）：The extension shall 只允许删除 `script`、`style`、`noscript`、`template` 的元素与 HTML 注释；该集合必须是 `sc-parser` `SC3-E-32` 无条件剥离集合的**子集**，不得删除 `form` 控件、`iframe`/`object`/`embed`/`svg`/`canvas`、`hidden` 子树（这些留给解析器剥离）。
   a. 验收条件：当对比原文档与输出时，被删除节点类型集合 ⊆ `{script, style, noscript, template, comment}`；反向差集为空。
   b. 可复核证据：删除节点类型枚举 + 计数。
   c. 验收落点：`EX-A-03`、`EX-A-08`。

7. **禁止业务性剥离（EX-E-14）**（普遍型）：The extension shall 不删除、不折叠、不隐藏任何导航、页脚、侧栏、评论区、广告位、"相关阅读"、分享栏、登录墙、cookie 横幅节点。
   a. 验收条件：对 `news_portal.html` 提取后，其 `must_exclude` 片段对应的节点必须仍然存在于输出 HTML 中（解析交给 `sc-parser` 剥离）。
   b. 可复核证据：5 条 `must_exclude` 在输出 HTML 中命中数为 5（而非 0）。
   c. 验收落点：`EX-A-03`。

8. **禁止正文判定与文本改写（EX-E-15）**（普遍型）：The extension shall 不做文本密度评分、不选正文根、不改写任何文本节点内容、不插入占位符（如「（广告）」「（图片）」），不做字符集转码之外的任何归一化。
   a. 验收条件：当检索源码时，正文评分/词表/剥离相关标识符命中 0；对夹具页提取后，正文文本节点的字符串与原文档逐字符相等（`script`/`style` 除外）。
   b. 可复核证据：源码检索命中 0 + 文本节点逐字符比对 `diff=0`。
   c. 验收落点：`EX-A-03`、`EX-A-10`。

9. **元数据节点保留（EX-E-16）**（普遍型）：The extension shall 保留 `head` 中的 `meta`、`title`、`link[rel=canonical]`，以及正文中的 `time[datetime]`、`[itemprop]`、`[rel=author]` 等作者/时间信号节点，供 `sc-parser` 抽取元数据。
   a. 验收条件：对 `tech_blog.html` 提取后，`meta[property=article:published_time]` 与 `[class=byline]` 必须存在。
   b. 可复核证据：两个选择器命中数各 ≥ 1。
   c. 验收落点：`EX-A-03`、`EX-A-08`。

10. **超大属性与内联数据（EX-E-17）**（普遍型）：The extension shall 不得删除 `img`/`figure`/`figcaption` 节点；对 `data:` URI 属性按 `EX-Q-05`=A **清空属性值**（保留属性名与节点；见 §2.3），无论何种方式都不得删除承载正文的节点。
    a. 验收条件：对含 base64 图片的夹具页提取后，`figcaption` 文本必须保留；`img` 元素数量与原文档一致；`data:` URI 属性值应当为空串。
    b. 可复核证据：`figcaption` 文本命中 + `img` 计数相等 + `data:` 属性值为空。
    c. 验收落点：`EX-A-03`。

11. **URL 口径（EX-E-18）**（普遍型）：The extension shall 以 `location.href` 作为 `url`，去掉 `#fragment` 部分，保留协议、主机、端口、路径与查询串；不得发送 `chrome-extension://` 或 `file://` 形式的 URL 作为来源。
    a. 验收条件：带 `#anchor` 的页面 → `url` 不含 `#`；`file://` 页面 → 投递被本地拒绝（提示 N-05），不发请求；端到端夹具由 `http://127.0.0.1:<static_port>/` 提供，不走 `file://`。
    b. 可复核证据：`url` 原值对照 + 本地拒绝记录。
    c. 验收落点：`EX-A-04`。

12. **提取结果非空（EX-E-19）**（异常型）：If 清洗后 `html` 去空白后为空，或 `url` 为空，then the extension shall 不发送请求并给出「页面无可投递内容」提示。
    a. 验收条件：空白页/纯脚本站 → 服务端计数不变，提示 N-06。
    b. 可复核证据：2 类输入逐条结果。
    c. 验收落点：`EX-A-05`。

### 6.2.2 交互流程

```plantuml
@startuml
participant "service worker" as S
participant "页面主框架" as D
participant "清洗副本" as C

S -> D : 读取 documentElement
D --> S : 文档根引用
S -> C : 深拷贝（不改真实 DOM）
S -> C : 删除 script/style/noscript/template/注释
S -> C : 读取 location.href（去 fragment）
S -> C : 计算 html 字节长度
alt 空内容 / 超限 / 非法 URL
  S --> S : 本地失败（不发请求）
else 通过
  S --> S : 交给投递（§6.3）
end
@enduml
```

### 6.2.3 异常场景

1. **页面在提取过程中跳转**
   a. 触发条件：注入后页面被重定向或 DOM 被框架重渲染。
   b. 系统行为：以提取时刻的快照为准；若序列化抛错则判失败，不重试。
   c. 用户感知：提示 N-07「页面变化，请重试」。

2. **超深嵌套或超长文本导致序列化超时**
   a. 触发条件：DOM 深度或文本量极端。
   b. 系统行为：在本地耗时上限内中止，判失败。
   c. 用户感知：提示 N-07，不发出请求。

3. **页面被 CSP/沙箱限制无法注入**
   a. 触发条件：站点限制脚本注入（`user-guide.md` 第 50 行描述的场景）。
   b. 系统行为：注入失败 → 本地失败。
   c. 用户感知：提示 N-03。

## 6.3 投递

### 6.3.1 业务规则

1. **由扩展上下文发起（EX-E-20）**（普遍型）：The extension shall 由扩展 service worker 的上下文发起投递，使 `Origin` 为 `chrome-extension://<扩展 ID>`；禁止在 content script 中直接 `fetch`（其 `Origin` 为网页源，会被 `sc-ingest` 以 `SI-E-20` 判 403）。
   a. 验收条件：服务端拒绝码统计中 `ingest.origin_rejected` 应当为 0；抓包/日志显示 `Origin` 为 `chrome-extension://` 形态。
   b. 可复核证据：`Origin` 原文 + 拒绝码计数 0。
   c. 验收落点：`EX-A-04`、`EX-A-08`。

2. **端点固定（EX-E-21）**（普遍型）：The extension shall 只向 `http://127.0.0.1:<注入端口>/ingest` 发送 `POST`，不得使用 `localhost`、`[::1]`、`https`、其它路径。
   a. 验收条件：源码中投递 URL 的构造必须由「回环字面量 + 注入端口 + `/ingest`」三段组成；`localhost`/`https://` 命中 0。
   b. 可复核证据：`grep` 命中 0 + 端口来源断言。
   c. 验收落点：`EX-A-04`。

3. **载荷严格两字段（EX-E-22）**（普遍型）：The extension shall 只发送 `{ "url": <string>, "html": <string> }`；不得附加 `token`、`title`、`byline`、`htmlLength`、`timestamp`、`extensionId` 等任何字段。
   a. 验收条件：投递体经 JSON 解析后键集合应当恰为 `{url, html}`；`unknown_fields=0`。
   b. 可复核证据：键集合断言 + 服务端未返回 `ingest.invalid_payload`。
   c. 验收落点：`EX-A-04`。

4. **token 只走请求头（EX-E-23）**（普遍型）：The extension shall 只通过 `X-Ingest-Token` 请求头传递 token；不得出现在 URL、查询串、请求体、Cookie、`Referer`。
   a. 验收条件：对一次投递抓包/录包 → token 子串在 URL 与 body 中命中 0，在请求头命中 1。
   b. 可复核证据：三处检索计数。
   c. 验收落点：`EX-A-04`、`EX-A-05`。

5. **内容类型声明（EX-E-24）**（普遍型）：The extension shall 声明 `Content-Type: application/json; charset=utf-8`；不得声明 `text/plain`、`application/x-www-form-urlencoded`、`multipart/form-data`。
   a. 验收条件：服务端不得返回 `ingest.content_type_unsupported`（415）。
   b. 可复核证据：请求头原文 + 415 计数 0。
   c. 验收落点：`EX-A-04`。

6. **体积预检（EX-E-25）**（异常型）：If 组装后的请求体（UTF-8 字节数，含 JSON 转义膨胀）超过 5,242,880 B，then the extension shall 不发送请求，并给出容量提示。
   a. 验收条件：构造 6 MiB 夹具 → 服务端 `body_too_large` 计数 0（因为根本没发），用户看到 N-08；构造恰好 5,242,872 B → 正常投递。
   b. 可复核证据：两档体积的字节数 + 计数。
   c. 验收落点：`EX-A-06`。

7. **单次单发（EX-E-26）**（普遍型）：The extension shall 一次收录只产生一个 HTTP 请求；不得批量合并多标签页、不得分片上传、不得排队重发。
   a. 验收条件：点击 1 次 → 服务端 `received_count` 增 1；请求日志中同一次点击的请求数 = 1。
   b. 可复核证据：计数 + 请求条数。
   c. 验收落点：`EX-A-05`。

8. **预检前置（EX-E-27）**（状态型）：While 四类预检（通道就绪、token 存在、载荷非空、体积未超限）任一未通过，the extension shall 保持「不发送」，不得先发后判。
   a. 验收条件：逐项构造未通过场景 → 4 类均无 HTTP 请求产生。
   b. 可复核证据：4 类逐条 + 请求计数 0。
   c. 验收落点：`EX-A-05`。

9. **不携带额外凭据与不跟随重定向（EX-E-28）**（普遍型）：The extension shall 不发送 Cookie（`credentials: "omit"`）、不设置自定义 `User-Agent`、不伪造 `Host`/`Origin`/`Referer`；不得跟随重定向。
   a. 验收条件：录包中 `Cookie` 头缺失；重定向响应（3xx）必须判失败且不二次请求。
   b. 可复核证据：头列表 + 3xx 用例。
   c. 验收落点：`EX-A-04`、`EX-A-06`。

### 6.3.2 交互流程

```plantuml
@startuml
participant "service worker" as S
participant "通道存储" as K
participant "sc-ingest" as I

S -> K : 读取 port + token（一次性）
K --> S : port, token
S -> S : 组装 {url, html}
S -> S : 预检：非空 / 体积 / token 形式
alt 预检失败
  S -> K : 清除 token
  S --> S : 本地失败（不发请求）
else 预检通过
  S -> I : POST http://127.0.0.1:<port>/ingest
  note right : 头：X-Ingest-Token / Origin: chrome-extension://<id> / application/json
  I --> S : 202 ingest.accepted | 4xx 拒绝码 | 超时
  S -> K : 无条件清除 token
  S --> S : 结果映射（§7.3）
end
@enduml
```

### 6.3.3 异常场景

1. **网络层失败**
   a. 触发条件：连接被拒（服务未启动）、连接被重置、`fetch` 抛错。
   b. 系统行为：判失败，立即清除 token，不重试。
   c. 用户感知：N-02「连接失败，请确认宿主已启动并重新获取连接」。

2. **非 2xx 且非预期状态**
   a. 触发条件：返回 500/502/503 或未登记状态。
   b. 系统行为：按 §7.3 的默认分支提示，清除 token，不重试。
   c. 用户感知：N-09「服务异常（HTTP xxx）」。

3. **3xx 重定向**
   a. 触发条件：端点返回 30x。
   b. 系统行为：判失败，不跟随。
   c. 用户感知：N-09。

## 6.4 端口与一次性 token 的获取通道

### 6.4.1 业务规则

1. **只允许两种通道上下文（EX-E-29）**（普遍型）：The extension shall 只接受 `smoke`（用户在弹窗手工输入端口与 token）与 `host`（由宿主经受控通道注入）两种来源；同一时刻只能有一个有效通道，新通道必须覆盖旧通道并清除旧 token。
   a. 验收条件：先写入 smoke 再写入 host → 有效通道为 host，旧 token 值不可再用；反之亦然。
   b. 可复核证据：通道状态字段 + 旧值检索命中 0。
   c. 验收落点：`EX-A-05`。

2. **token 载体限制（EX-E-30）**（普遍型）：The extension shall 把 token 只存放在 `chrome.storage.session`（内存态、浏览器重启即清、默认仅扩展页面与 service worker 可读）；禁止 `storage.local`、`storage.sync`、Cookie、IndexedDB、文件、URL、剪贴板常驻。
   a. 验收条件：`storage.local`/`sync` 写入调用命中 0；`chrome.storage.session` 命中存在；关闭浏览器后重开 → 通道状态为未配置。
   b. 可复核证据：源码检索 + 重启前后状态。
   c. 验收落点：`EX-A-05`。

3. **token 不外泄（EX-E-31）**（普遍型）：The extension shall 保证 token 明文不出现在 `console.*`、日志、错误消息、弹窗的文本节点、通知、URL、`storage.local` 与任何发往非 `127.0.0.1` 的位置。
   a. 验收条件：`grep -rn "console\." apps/extension` 的输出中不得出现 token 变量名或值；弹窗 DOM 文本检索 token 子串命中 0；输入控件必须遮蔽（`type="password"`）且提交后清空。
   b. 可复核证据：检索命中 0 + 控件属性。
   c. 验收落点：`EX-A-05`。

4. **一次性消费（EX-E-32）**（事件型）：When 投递动作启动（无论结果），the extension shall 立即从会话存储删除 token，并使后续投递进入「未配置」态，直到用户重新获取。
   a. 验收条件：点击 1 次后读取会话存储 → token 键不存在；再点击 → 不发请求，提示 N-02。
   b. 可复核证据：存储读取结果 + 第二次点击的请求计数 0。
   c. 验收落点：`EX-A-05`、`EX-A-06`。

5. **端口约束（EX-E-33）**（普遍型）：The extension shall 只接受 `1024..=65535` 的整数端口；越界、非整数、空值一律判为通道非法并不发送。
   a. 验收条件：`0`、`80`、`65536`、`abc`、空串 → 5 类均进入未配置态且请求计数 0。
   b. 可复核证据：5 类逐条。
   c. 验收落点：`EX-A-05`。

6. **通道 fail-closed（EX-E-34）**（异常型）：If 无有效端口或 token，then the extension shall 不发送任何请求、不进入「就绪」态、不得回退到默认端口或空 token。
   a. 验收条件：清空通道后点击收录 → 请求计数 0；服务端 `token_missing` 计数 0（因为未发）。
   b. 可复核证据：两项计数。
   c. 验收落点：`EX-A-05`。

### 6.4.2 交互流程

```plantuml
@startuml
actor "用户" as U
participant "扩展弹窗" as P
participant "service worker" as S
participant "storage.session" as K
participant "宿主（可选）" as H

alt smoke 模式（T-12 可落地）
  U -> P : 输入端口 + token
  P -> S : 提交通道
  S -> K : 写 {port, token}（内存态）
else host 模式（T-01 后续）
  H -> S : 注入 {port, token}（Native Messaging，预留；T-12 不实现）
  S -> K : 写 {port, token}
end
S --> P : 通道就绪
U -> P : 点击收录
S -> K : 读取并删除 token
K --> S : port, token
S -> S : 投递（§6.3）
@enduml
```

### 6.4.3 异常场景

1. **手工输入错误端口**
   a. 触发条件：用户粘贴了非本机端口或已失效端口。
   b. 系统行为：通道视为合法但连接失败，按 N-02 提示。
   c. 用户感知：明确提示「连接失败」，不回显 token。

2. **宿主注入被中断**
   a. 触发条件：host 通道写入一半失败（该通道为预留，T-12 不实现）。
   b. 系统行为：不得保留半成品；清除通道并进入未配置。
   c. 用户感知：N-02。

3. **会话存储被用户清空**
   a. 触发条件：用户清理浏览器数据。
   b. 系统行为：进入未配置态。
   c. 用户感知：N-01。

## 6.5 失败处理与用户可见反馈

### 6.5.1 业务规则

1. **状态覆盖（EX-E-35）**（普遍型）：The extension shall 在弹窗中呈现 `未配置`、`就绪`、`提取中`、`投递中`、`成功`、`失败` 六个互斥状态之一；同一时刻不得同时呈现两个终态。
   a. 验收条件：逐一构造 6 类场景 → 每次呈现且只呈现一个状态。
   b. 可复核证据：状态序列记录。
   c. 验收落点：`EX-A-07`。

2. **失败提示可操作（EX-E-36）**（普遍型）：The extension shall 把每个失败映射为 §7.3 的稳定提示编号与文案，文案必须包含「原因 + 下一步」；不得只显示状态码或原始错误对象。
   a. 验收条件：§7.3 每行至少被一个用例命中；提示文案中不出现 `undefined`/`[object Object]`/裸状态码。
   b. 可复核证据：提示文案清单 + 逐行命中。
   c. 验收落点：`EX-A-07`。

3. **禁止自动重试与重放（EX-E-37）**（普遍型）：The extension shall 在任何失败后不自动重发、不自动刷新 token、不以退避策略重试；一次性 token 语义下重放必然失败。
   a. 验收条件：对 401/408/413/429/网络错误各构造一次 → 每类请求数恰为 1；源码检索 `setTimeout(…, …)` 形式的自动重发命中 0。
   b. 可复核证据：5 类请求计数 + 检索。
   c. 验收落点：`EX-A-06`。

4. **成功判据唯一（EX-E-38）**（状态型）：The extension shall 仅在收到 `202` 且响应体 `code`（或等价成功标识）为 `ingest.accepted` 时判成功；其它任何响应（含 200/204）一律判失败。
   a. 验收条件：模拟 200 + 空体 → 判失败；202 + `ingest.accepted` → 判成功。
   b. 可复核证据：两档用例。
   c. 验收落点：`EX-A-06`。

5. **超时口径（EX-E-39）**（异常型）：If 投递请求超过 12,000 ms 未完成，then the extension shall 中止等待（`AbortController` 语义）、判失败并清除 token；不得无限等待。
   a. 验收条件：服务端拖延 15 s → 12 s 后本地判失败，请求计数 1。
   b. 可复核证据：耗时记录 + 计数。
   c. 验收落点：`EX-A-06`。

### 6.5.2 交互流程

```plantuml
@startuml
participant "service worker" as S
participant "sc-ingest" as I
participant "扩展弹窗" as P

S -> I : POST /ingest
alt 202 + ingest.accepted
  S -> S : 清除 token
  S --> P : 成功（N-00）
else 401 token_missing / token_invalid
  S -> S : 清除 token
  S --> P : N-02 重新获取连接
else 403 origin/host_rejected
  S --> P : N-10 扩展来源未获信任（需宿主注入正确扩展 ID）
else 413 body_too_large
  S --> P : N-08 内容过大
else 408 / 429 / 431 / 415 / 400 / 5xx
  S --> P : N-09 / N-11（按 §7.3）
else 网络错误 / 超时
  S --> P : N-02 / N-12
end
@enduml
```

### 6.5.3 异常场景

1. **提示文案与拒绝码不一致**
   a. 触发条件：新增拒绝处理但未登记 §7.3。
   b. 系统行为：判为规格漂移，验收失败。
   c. 用户感知：提示编号集合与 §7.3 差集非空。

2. **成功但载荷未被接收**
   a. 触发条件：中间代理返回 202 但服务端未接收。
   b. 系统行为：以服务端 `received_count` 为最终证据；扩展侧「成功」必须能用计数复核。
   c. 用户感知：验收时计数与提示不一致即判失败。

## 6.6 端到端 RT-01

### 6.6.1 业务规则

1. **夹具来源（EX-E-40）**（普遍型）：The extension shall 以仓库内 `fixtures/web/` 的 10 个页面与 `fixtures/web/expected/` 的 10 份金标作为端到端夹具；不得用内联 HTML、不得用临时拼凑页面代替、不得发起网络抓取。
   a. 验收条件：端到端证据中 10 个文件名与金标文件名一一对应；`REVIEW.md` 的 `verdict=fix` 计数为 0。
   b. 可复核证据：文件清单 + REVIEW 记录。
   c. 验收落点：`EX-A-08`。

2. **端到端判据（EX-E-41）**（普遍型）：The extension shall 使「夹具页 → 提取 → 投递 → 宿主用 `sc-parser` 解析」的输出块序列 `sha256` 等于 `fixtures/web/expected/<name>.json` 的 `expected_block_sha256`，10/10 全等；同时 `script_leak=0`。
   a. 验收条件：10 页逐页比对 `sha256`，相等数应当为 10；任一页不等即判 RT-01 端到端不成立。
   b. 可复核证据：10 行「页面 / sha256 / 期望 / 是否相等」表 + `script_leak` 计数。
   c. 验收落点：`EX-A-08`。

3. **证据可复核（EX-E-42）**（普遍型）：The extension shall 在端到端证据中记录浏览器名称与版本、扩展 ID、服务端实际端口、每页字节数、每页 `sha256`、执行时间；缺任一项即视为未取证。
   a. 验收条件：证据表 6 列齐全，无空格。
   b. 可复核证据：证据表。
   c. 验收落点：`EX-A-08`。

4. **提取器可离线单测（EX-E-43）**（普遍型）：The extension shall 使提取与载荷组装逻辑可在无网络、无浏览器 UI 的条件下以单元测试执行（零第三方依赖），并至少覆盖 10 个夹具的「结构性清洗白名单」与「载荷字段集合」两类断言。
   a. 验收条件：离线执行单测 → 通过；用例数 ≥ 20；失败数 0。
   b. 可复核证据：测试运行计数 + 退出码。
   c. 验收落点：`EX-A-03`。

> 说明：`EX-E-41` 的成立依赖两个已实现前提——(a) `sc-parser` 对「原始 HTML」与「扩展输出 HTML」产生相同块序列（因为扩展删除集合是 `SC3-E-32` 的子集）；(b) `sc-ingest` 能把载荷完整交给宿主。任一前提不成立，`EX-E-41` 必须记「未成立」并回填缺口，不得降低判据。

### 6.6.2 交互流程

```plantuml
@startuml
actor "验收人" as V
participant "扩展（真实浏览器）" as X
participant "sc-ingest" as I
participant "宿主冒烟替身\n(读取载荷 → 调 sc-parser)" as H
participant "金标文件" as G

V -> X : 加载 apps/extension + 打开 http://127.0.0.1:<static_port>/ 夹具页（10 页逐页）
V -> X : 手工填入端口 + token（smoke）
V -> X : 点击收录
X -> I : POST /ingest
I --> X : 202 ingest.accepted
I --> H : take_payload()
H -> H : sc-parser::parse → blocks
H -> G : 读取 expected_block_sha256
H --> V : sha256 比对表（10 行）
V -> V : 核对浏览器版本 / 扩展 ID / 端口 / 字节数
@enduml
```

### 6.6.3 异常场景

1. **宿主冒烟替身缺失**
   a. 触发条件：T-01 未实现且无临时读取程序。
   b. 系统行为：`EX-A-08` 记「未验证」，不得用「服务端 202」冒充端到端通过。
   c. 用户感知：缺口清单 + 所需最小替身能力。

2. **本地静态夹具服务未启动**
   a. 触发条件：`http://127.0.0.1:<static_port>/` 未启动或端口写错。
   b. 系统行为：页面打不开，端到端记「未验证」；不得回退到 `file://`。
   c. 用户感知：缺口清单 + 启动命令。
   d. 备注：`static_port` 是承载夹具的静态服务端口，与 `sc-ingest` 的 `bound_port` **不是同一个端口**，验收步骤必须分别记录。

3. **sha256 不一致**
   a. 触发条件：扩展清洗越界（删了正文节点）、浏览器 DOM 序列化与原始文件字节差异导致块文本变化、或解析器假设不成立。
   b. 系统行为：端到端判失败，逐页定位差异节点；若差异来自序列化（属性顺序/引号/空白），必须记录「语义等价但文本不同」的具体位置，不得直接归因于解析器。
   c. 用户感知：差异页 + 差异节点路径。

## 6.7 工程边界与门禁同步

### 6.7.1 业务规则

1. **语言位置唯一（EX-E-44）**（普遍型）：The extension shall 把全部 JS/清单/资产限制在 `apps/extension/**` 内；仓库其它路径不得新增 `.js`/`.ts`/`.jsx`/`.tsx`/`package.json`；`apps/extension/**` 不得成为 Cargo workspace 成员；`EX-Q-09`=A 零构建，不得引入 `package.json` 或打包器（见 §2.3）。
   a. 验收条件：全仓扫描 → `apps/extension` 之外的 JS/`package.json` 命中 0；`cargo metadata` 包数仍为 9；`apps/extension/package.json` 不存在。
   b. 可复核证据：分层扫描输出 + 包数 + 依赖字段。
   c. 验收落点：`EX-A-10`、`EX-A-11`。

### 6.7.2 交互流程

```plantuml
@startuml
actor "评审者" as R
participant "文件分层扫描" as S
participant "cargo metadata" as M
participant "依赖白名单" as W

R -> S : 扫描 L1–L5（含 apps/extension 例外）
S --> R : 越界文件清单 / 0
R -> M : 成员集合
M --> R : packages=9
R -> W : T-12 是否新增外部依赖
W --> R : 无（零运行时依赖）
@enduml
```

### 6.7.3 异常场景

1. **门禁未同步导致必红**
   a. 触发条件：`apps/extension/**` 落盘但 `check_file_whitelist` 仍把 L5 判违规、`FORBIDDEN_ARTIFACT_PATTERNS` 仍禁 `.js`。
   b. 系统行为：`EX-Q-10`=A 定稿——门禁例外修订在 T-12 内同步改 scripts（单点判定），但**属 T-12 任务执行项**，本规格阶段不改 `scripts/**`；未完成则 `EX-A-11` 记「未通过」。
   c. 用户感知：逐条越界文件 + 所属层 + 提示「属 T-12」。

2. **把扩展当 workspace 成员**
   a. 触发条件：在根 `Cargo.toml` 加入 `apps/extension`。
   b. 系统行为：判违反 §5.1.1-4，验收失败。
   c. 用户感知：`cargo metadata` 包数 10。

---

# 7. 数据约束

> 本章只定义逻辑约束（字段语义、取值、格式、必填/唯一、字段间关系），不定义数据库类型、不定义 JS 结构体、不定义序列化实现。数值来自 T-11 §7.1/§7.2 与 `SC3-E-32`，可直接写入实现。

## 7.1 投递载荷（ExtensionPayload）

1. **url**：必填；`String`；取自 `location.href` **去掉 `#fragment`**；长度 1–2,048 字符；不得为 `file://`/`chrome-extension://`/`about:` 形态；不得含控制字符。
2. **html**：必填；`String`；文档根元素序列化结果经结构性清洗后的文本；去空白后非空；UTF-8 字节长度 + `url` 与 JSON 开销合计 ≤ 5,242,880 B。
3. **字段集合**：恰为 `{url, html}` 两键；**不得出现第三键**（T-11 `SI-E-30` 对未知字段返回 400）。
4. **token**：**不属于载荷字段**；只经 `X-Ingest-Token` 头传递，长度与字符集由 T-11 §7.2 `token_length`（默认 43，base64url）决定。
5. **不驻留**：载荷在投递完成（成功或失败）后不得保留在扩展存储、日志或下载文件中；弹窗关闭即释放。

## 7.2 通道配置（IngestChannelConfig）

| 配置项 | 类型 | 允许范围 | 越界行为 | 说明 |
| --- | --- | --- | --- | --- |
| `mode` | 枚举 | `smoke` \| `host` | 非法值 → 未配置态 | 同一时刻仅一个有效 |
| `port` | 整数 | `1024..=65535` | 未配置态，不发请求 | 必须等于 `sc-ingest` 的 `bound_port` |
| `token` | 字符串 | 非空；长度与字符集同 T-11 §7.2 | 未配置态，不发请求 | 一次性；用后即删 |
| `extensionOrigin` | 字符串 | `chrome-extension://<id>` | 不得手工填写 | 由浏览器实际值决定，仅用于验收核对 |
| `createdAt` | 时间戳 | 仅诊断用，不写入持久层 | — | 不得与 token 一同出现在提示中 |

> `EX-Q-01`=A：`mode=smoke`（用户手工粘贴端口 + token）是 T-12 唯一必须实现的通道；`mode=host` 预留为 Native Messaging 注入接口，实现归 T-01（见 §2.3）。两种模式共用同一配置形状与同一 fail-closed 规则。

## 7.3 用户提示与拒绝码映射（ExtensionNotice）

| 提示编号 | 触发 | 文案要点（中文，封闭） | 下一步 | 对应 T-11 码/状态 |
| --- | --- | --- | --- | --- |
| N-00 | 成功 | 「已收录，共 N 字节」 | 无 | `202` + `ingest.accepted` |
| N-01 | 通道未配置 | 「尚未连接应用」 | 输入端口与 token（冒烟）/ 打开宿主 | — |
| N-02 | 401 / 连接失败 / token 已消费 | 「连接已失效」 | 重新获取一次性连接 | `ingest.token_missing`、`ingest.token_invalid` |
| N-03 | 页面不可注入 / 权限被撤销 | 「该页面不允许扩展访问」 | 检查站点权限 | — |
| N-04 | 未授权 `file://` / 内置播放器 | 「本地文件需先授权」 | 在扩展详情页开启文件访问 | — |
| N-05 | `file://` / 非 http(s) 来源 | 「该来源不能作为网页收录」 | 打开线上页面 | — |
| N-06 | 空内容 | 「页面没有可投递的内容」 | 换页面 | — |
| N-07 | 提取失败 / 页面变化 | 「页面内容读取失败」 | 重试一次 | — |
| N-08 | 体积超限 | 「内容过大（超过 5 MiB）」 | 换页面或分段 | `ingest.body_too_large`（本地预检时不发） |
| N-09 | 服务异常 | 「服务异常，请查看宿主」 | 重启宿主 | `400`/`415`/`500`/`503`/`3xx` |
| N-10 | 来源未获信任 | 「扩展来源未获信任」 | 宿主需注入正确的扩展 ID | `ingest.origin_rejected`、`ingest.host_rejected` |
| N-11 | 限流/超时/头部超限 | 「服务忙或请求过快」 | 稍后再试（需新连接） | `429`、`408`、`431` |
| N-12 | 本地超时 | 「等待超时」 | 重新获取连接 | — |

> N-02 与「一次性 token 已消费」必须是同一提示：不得区分「曾存在」与「从未存在」（与 T-11 `SI-E-15` 同口径）。文案中**不得**出现 token 的任何字符。

## 7.4 会话状态（SessionState）

1. **status**：必填；枚举 `idle`（未配置）/`ready`（就绪）/`extracting`/`sending`/`success`/`failed`；终态只有 `success`/`failed`。
2. **channel**：可空；值为 §7.2 的形状；`status=ready` 时必填，其余状态可为空。
3. **notice**：可空；值为 §7.3 的编号 + 文案；`status=failed` 时必填。
4. **lastStats**：可空；`{bytes, elapsedMs}`；仅用于诊断，不得含 token 与正文片段。
5. **生命周期**：会话级；浏览器重启、扩展重载、用户清理浏览器数据后必须回到 `idle`。

---

# 8. 验收口径

> 本节不新增 EARS 条款。`EX-A-01…EX-A-12` 为 T-12 的通过判据；严格按「命令 + 退出码 + 计数」取证。**本轮只产出规格**：`EX-A-01` 可核对；其余 11 项为**实现阶段判据**，不得写成「已验证」。

## 8.1 验收清单

| # | 命令（草案，由用户本机执行） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| EX-A-01 | `grep -cE '^\| EX-E-' docs/specs/sc_extension/spec.md`；`grep -c '^| EX-A-'`；`grep -c '^| EX-Q-'`；`grep -c '^| EX-G-'` | 条款 = **44**；验收 = **12**；EX-Q = **12**；缺口 = **10**；正文与附录 A 编号差集为空 | 四行计数 + 差集 |
| EX-A-02 | `node -e` 读取 `manifest.json`；`grep -rn "unsafe-eval\|eval(\|new Function" apps/extension` | `manifest_version=3`；权限 ⊆ `{activeTab, scripting, storage}`（+可选 `nativeMessaging`）；`host_permissions` 无通配；MV2 字段 0；远程代码命中 0 | 字段清单 + 计数 |
| EX-A-03 | `node --test apps/extension/test/*.test.mjs`（零依赖）；10 页夹具提取对比 | 用例 ≥ 20，失败 0；删除节点类型 ⊆ `{script,style,noscript,template,comment}`；`must_exclude` 在输出 HTML 中命中 5/5；`figcaption`/`byline`/`published_time` 保留 | 计数 + 逐页差异表 |
| EX-A-04 | 录包（真实一次投递）逐项断言 | 方法 `POST`；路径 `/ingest`；`Origin: chrome-extension://<id>`；`X-Ingest-Token` 仅在头；`Content-Type: application/json; charset=utf-8`；键集合 = `{url, html}`；无 `Cookie` | 头清单 + 键集合 |
| EX-A-05 | 安全用例组 | token 不出现在 `console`/弹窗文本/URL/`storage.local`；投递后存储键不存在；无通道时请求数 0；非法端口 5 类均 0 请求；`file://` 本地拒绝 | 逐条命中 0 + 计数 |
| EX-A-06 | 失败用例组（401/403/408/413/415/429/431/400/500/3xx/网络错误/超时） | 12 类各 1 请求、无自动重发；413 由本地预检拦截时服务端 0；超时 12 s 中止；200+空体判失败；202+`ingest.accepted` 判成功 | 12 行「场景/请求数/提示编号」 |
| EX-A-07 | 提示映射组 | 6 状态互斥；§7.3 每行 ≥ 1 命中；文案无 `undefined`/`[object Object]`；失败文案含下一步 | 状态序列 + 逐行命中表 |
| EX-A-08 | 端到端 RT-01（真实浏览器 + 宿主冒烟替身） | 10 页 `sha256` 与金标 10/10 相等；`script_leak=0`；证据表 6 列齐全 | 10 行 sha256 表 + 浏览器/扩展 ID/端口 |
| EX-A-09 | `grep` manifest 的 `permissions`/`host_permissions`；打开 10 页后不点击 | 无 `<all_urls>`/`tabs`/`history`/`cookies`/`webRequest`；服务端 `received_count=0` | 字段 + 计数 |
| EX-A-10 | 全仓分层扫描 + `cargo metadata`；`grep` 出站 URL | `apps/extension` 之外 JS/`package.json` 命中 0；`packages=9`；非 `127.0.0.1` 的 URL 字面量 0；`package.json`（若存在）`dependencies=[]` | 扫描输出 + 包数 + 依赖字段 |
| EX-A-11 | `python3 -B scripts/check_repo_hygiene.py`；`python3 -B scripts/verify_deps.py` | 门禁修订后：`L5` 例外仅覆盖 `apps/extension/**`；`forbidden_hits` 不含扩展内 `manifest.json`/`.js`；`verify_deps` `unlisted=0 stale=0`；I-1…I-4 口径已登记更新 | `SUMMARY` 行 + 例外清单 |
| EX-A-12 | `wc -l apps/extension/**`；`wc -l` 单文件；`grep -rn "本文件不做" apps/extension` | 行数按 `EX-G-06` 已登记口径（JS 源文件合计 ≤ 200 行，`manifest.json`/HTML/CSS 不计）登记；每个源文件有职责注释 + 「不做什么」；`fmt`/静态检查通过 | 行数表 + 注释命中 |

## 8.2 命令草案

```bash
# 条款计数（本轮可执行）
grep -cE '^\| EX-E-' docs/specs/sc_extension/spec.md
grep -c '^| EX-A-' docs/specs/sc_extension/spec.md
grep -c '^| EX-Q-' docs/specs/sc_extension/spec.md
grep -c '^| EX-G-' docs/specs/sc_extension/spec.md

# 静态检查（实现阶段）
python3 -B scripts/check_repo_hygiene.py
python3 -B scripts/verify_deps.py
node -e 'const m=require("./apps/extension/manifest.json");console.log(m.manifest_version,m.permissions,m.host_permissions)'
grep -rn "unsafe-eval\|eval(\|new Function\|http://\|https://" apps/extension
grep -rn "console\." apps/extension
grep -rn "storage.local\|storage.sync" apps/extension

# 单元（零依赖，Node 内置 test runner）
node --test apps/extension/test/*.test.mjs

# 端到端（手工，需真实浏览器 + 宿主冒烟替身）
# 1) 服务端以固定端口启动并注入 Origin 白名单 chrome-extension://<id>
# 2) 用本地静态服务暴露 fixtures/web/（python3 -m http.server --bind 127.0.0.1，端口与 sc-ingest 不同）
# 3) 逐页填入端口 + token → 点击收录 → 宿主读取载荷并解析 → 记录 sha256
```

## 8.3 通过定义

1. **实现阶段必过**：`EX-A-02…EX-A-10` 全部通过，`EX-A-11` 的门禁例外登记完成，方可判定 T-12 达成。
2. **本轮判据**：本轮只写规格，`EX-A-01`（条款计数与编号自洽）必须通过；其余 11 项标记「未开始」，不得写成「已验证」。
3. **不得提前标完成**：任一项未通过或未验证，T-12 在 `docs/todo.md` 的状态必须保持「未开始/进行中」；本规格**不修改** `docs/todo.md`。
4. **证据真实性**：报告中每个数字必须能由命令原文复核；「未执行」必须显式标注。
5. **RT-01 的成立前提**：`EX-A-08` 依赖真实浏览器 + 宿主冒烟替身 + 本地静态夹具服务三者同时具备；缺一即「未成立」，不得用「服务端收到 202」替代。

## 8.4 异常场景

1. **无真实浏览器环境（沙箱）**
   a. 触发条件：仅有命令行，无 GUI 浏览器。
   b. 系统行为：`EX-A-08` 记「未验证」；`EX-A-03` 可用 Node 单测取证。
   c. 用户感知：缺口与补齐步骤。

2. **门禁未修订**
   a. 触发条件：脚本仍禁 L5。
   b. 系统行为：`EX-A-11` 红，T-12 不得标完成。
   c. 用户感知：越界文件逐条 + 例外清单。

3. **扩展 ID 变动**
   a. 触发条件：`manifest.key` 变更，或 T-11 白名单未按 `EX-Q-08`=A 的固定 ID 注入。
   b. 系统行为：`Origin` 白名单不匹配 → 403；`EX-A-08` 失败。
   c. 用户感知：`ingest.origin_rejected` + 重新注入白名单。

---

# 9. EX-Q 裁决台账（EX-Q-01…EX-Q-12，已全部裁决）

> 用户最终裁决：12 条**全部采信 A 方案**（生效口径见 §2.3）。下表「裁决（最终）」列为当前生效结论，「选项」列保留 v0.1 原始 A/B/C 供回溯；实现阶段一律按 A 方案落地。

| 编号 | 问题 | 选项（v0.1，回溯用） | 裁决（最终） | 影响条款 |
| --- | --- | --- | --- | --- |
| EX-Q-01 | 端口/一次性 token 的获取通道采用哪条？ | **A** 冒烟模式：用户手工输入端口 + token，写 `chrome.storage.session`，用后即删；**B** 宿主经 Native Messaging 注入（需 `nativeMessaging` 权限 + 宿主注册 host manifest，属 T-01）；**C** 插件读取本地配置文件/端点获取（需新增服务端契约，扩张 T-11 范围） | A（已裁决） | `EX-E-29…EX-E-34`、§7.2 |
| EX-Q-02 | 是否由扩展执行任何 DOM 清洗？ | **A** 只做结构性白名单（`script/style/noscript/template/注释`）；**B** 完全不动，投递原始 `outerHTML`；**C** 在扩展内做正文抽取（越界，仅列出以排除） | A（已裁决） | `EX-E-13`、`EX-E-15` |
| EX-Q-03 | 注入策略 | **A** `activeTab` + 用户手势 + `scripting.executeScript`（最小权限）；**B** 静态 `content_scripts` 匹配 `<all_urls>`（无需点击即可注入）；**C** 静态匹配但仅限用户白名单站点 | A（已裁决） | `EX-E-02`、`EX-E-05` |
| EX-Q-04 | token 的存储载体 | **A** `chrome.storage.session`；**B** service worker 内存变量（SW 休眠即丢）；**C** `storage.local`（持久化） | A（已裁决） | `EX-E-30` |
| EX-Q-05 | 超大内联数据（`data:` URI 图片/字体）如何处理？ | **A** 把 `src`/`srcset`/`href` 的 `data:` 值裁剪为空字符串（保留节点与属性名）；**B** 移除 `img`/`source` 节点；**C** 不处理，靠体积预检直接拒绝 | A（已裁决） | `EX-E-17`、`EX-E-25` |
| EX-Q-06 | 是否纳入「选中文字只收选中部分」（`user-guide.md` 第 48 行）？ | **A** T-12 只做整页，选区留后续任务；**B** T-12 同时支持选区（`html` = 选区的容器 HTML）；**C** 选区转纯文本投递（与 `{url, html}` 契约冲突） | A（已裁决） | `EX-E-11`、§10 |
| EX-Q-07 | 一次性 token 失效后的用户流程 | **A** 立即失败 + 提示重新获取（不自动刷新）；**B** 自动向宿主申请新 token（依赖 `EX-Q-01`=B）；**C** 自动重试同 token | A（已裁决） | `EX-E-32`、`EX-E-37` |
| EX-Q-08 | 扩展 ID 是否固定 | **A** 在 `manifest.key` 写开发期公钥以固定 ID（Origin 可复现）；**B** 不固定，验收时读当前 ID 并注入 `sc-ingest`；**C** `sc-ingest` 用通配 Origin | A（已裁决） | `EX-E-20`、`EX-A-08` |
| EX-Q-09 | 是否引入 `apps/extension/package.json` 或构建工具？ | **A** 零构建：无 `package.json`，直接加载目录（`node --test` 用 `.mjs` 即可）；**B** 引入 `package.json` 但 `dependencies=[]`、`scripts` 仅测试；**C** 引入打包器（esbuild/vite 等第三方依赖） | A（已裁决） | `EX-E-44`、`EX-A-12` |
| EX-Q-10 | 门禁例外的修订归属 | **A** T-12 内同步修订 `scripts/check_repo_hygiene.py`（L5 允许 `apps/extension/**`）与 `contracts.py`（`FORBIDDEN_ARTIFACT_PATTERNS` 增例外、I-3 口径更新）；**B** 新增独立门禁脚本只校验扩展；**C** 不修订，T-12 验收仅用局部命令 | A（已裁决） | `EX-E-44`、`EX-A-11`、附录 B-2/B-4 |
| EX-Q-11 | RT-01 端到端的执行方式 | **A** 手工冒烟（真实浏览器逐页）+ 证据表；**B** `--headless=new --load-extension` 脚本化（Node 标准库 spawn，零第三方）；**C** 引入 Playwright/Puppeteer（第三方，需裁决） | A（已裁决） | `EX-A-08`、`EX-E-42` |
| EX-Q-12 | 浏览器最低版本与 Local Network Access 口径 | **A** 只支持「当前稳定版 + 前一个大版本」，实施前实测本地回环请求是否触发预检；**B** 固定最低版本号并要求用户在扩展内授权本地网络访问；**C** 不设下限 | A（已裁决） | §5.5-1、`EX-G-09` |

---

# 10. 不在本任务范围

1. 正文抽取、区域剥离、元数据抽取（`sc-parser`，T-09/T-10）。
2. PDF/DOCX/Markdown/扫描件/图片 OCR（T-10/T-13）。
3. 知识点抽取、去重合并、树挂载、FSRS、导出（T-15/T-17/T-18/T-20…）。
4. 落库与云表读写、积分记账（T-08）。
5. 接收服务的监听、token 生成/校验、Origin 白名单、限额（T-11，已实现）。
6. 宿主进程、桌面壳、托盘、Native Messaging host 注册（T-01）。
7. 移动端系统分享（T-34）、截图/图片预处理（T-13）。
8. 扩展的视觉设计、图标设计、商店上架素材（T-24 / 发布流程）。
9. 「选中文字只收选中部分」的选区模式（`EX-Q-06`=A 不纳入，见 §2.3）。
10. 多语言 UI、无障碍审计、遥测与崩溃上报。
11. 任何构建工具链、打包器、运行时依赖（`EX-Q-09`=A 零构建）。
12. 修改 `docs/todo.md` 状态、修改上游任何规格/设计/任务文档、修改 `crates/**`/`scripts/**`（门禁修订按 `EX-Q-10`=A，由后续任务执行时同步修订；本规格阶段不改）。

---

# 11. 缺口登记（EX-G-01…EX-G-10）

| 编号 | 缺口 | 事实依据 | 影响 | 处置 |
| --- | --- | --- | --- | --- |
| EX-G-01 | 宿主（T-01）未实现，`mode=host` 通道无法端到端验证 | `apps/` 不存在；T-01 未开始 | `EX-A-08` 只能走 `mode=smoke` | 以冒烟模式取证；正式通道待 T-01 |
| EX-G-02 | 扩展 ID 未确定，`Origin` 白名单无法冻结 | T-11 `SI-G-04`/`SI-G-10`；`docs/specs/sc_ingest/report.md` 第 5 节「真实插件 Origin 未验证」 | 403 `origin_rejected` 可能吞掉整条链路 | `EX-Q-08`=A 用 `manifest.key` 固定 ID（已定稿）；T-11 侧运行时注入该 ID |
| EX-G-03 | 无浏览器自动化基线，端到端依赖手工 | `package.json`/Node 工具链不在白名单；MV3 headless 支持未实测 | `EX-A-08` 不可 CI 化 | `EX-Q-11`=A 手工冒烟为基线（已定稿）；`--headless=new` 仅作增强 |
| EX-G-04 | 端到端夹具的承载方式：扩展不能读 `file://`，必须改用本地回环静态服务（`static_port`） | Chrome 扩展默认不能读 `file://`；`EX-E-18` 禁止投递 `file://` URL | 需要额外启动一个静态服务，且其端口与 `sc-ingest` 的 `bound_port` 不同，易混淆 | 验收步骤分列 `static_port` 与 `bound_port`；`EX-E-09` 的 N-04 仍覆盖真实 `file://` 页面 |
| EX-G-05 | 当前门禁会把 `apps/extension/**` 判违规 | `scripts/check_repo_hygiene.py:50-52`（L5 一律违规）；`contracts.py:808-818`（禁 `.js`/`package.json`） | T-12 落盘即红，`EX-A-11` 不可通过 | `EX-Q-10`=A；由 T-12 任务执行时同步修订 scripts（本规格阶段不改） |
| EX-G-06 | `development.md` §1.1「≤200 行」的计数口径未定义（单文件 / 全目录 / 是否含 `manifest.json`） | 第 18 行原文；MV3 至少需 manifest + service worker + 提取器 + 弹窗 | 可能「实现正确但行数判红」 | 随 `EX-Q-09`=A 登记口径：JS 源文件合计 ≤ 200 行，`manifest.json`/HTML/CSS 不计；T-12 任务执行时确认 |
| EX-G-07 | 5 MiB 上限与真实长文/内联 base64 冲突 | T-11 `SI-E-25`；`EX-Q-05` | 部分真实页面必然 N-08 | `EX-Q-05`=A 清空 `data:` URI 属性值；仍超限则按 N-08 失败 |
| EX-G-08 | T-12 无独立回归编号 | `docs/development.md` §7 的 RT 清单无 T-12；T-11 有同类缺口 `SI-G-08` | 只能靠 `EX-A-*` 与 RT-01 复用自证 | 报告中写明「RT-01 的入口侧证据」，不新增 RT 编号 |
| EX-G-09 | Chromium 对「扩展 → `127.0.0.1`」的本地网络访问策略未实测（是否触发预检 `OPTIONS`；T-11 对 `OPTIONS` 返回 405） | 无实测记录；`docs/specs/sc_ingest/spec.md` §6.3.3-3 | 若触发预检，投递会稳定失败 | `EX-Q-12`=A：实施前用真实浏览器实测（含是否触发 `OPTIONS`）并登记版本；失败则回表追加方案 |
| EX-G-10 | 本规格未定义打包/签名/商店分发 | 属发布流程，不在 T-12 | 不影响 T-12 验收 | 由发布任务处理；T-12 只要求「目录可直接加载」 |

---

# 附录 A EARS 条款索引（唯一计数口径：44 条）

| 编号 | 类型 | 条款摘要 | 验收落点 |
| --- | --- | --- | --- |
| EX-E-01 | 普遍型 | MV3 清单，service worker 后台，无 MV2 字段 | EX-A-02 |
| EX-E-02 | 普遍型 | 最小权限集（`activeTab`/`scripting`/`storage`，可选 `nativeMessaging`） | EX-A-02、EX-A-09 |
| EX-E-03 | 普遍型 | `host_permissions` 仅回环，禁通配 | EX-A-09 |
| EX-E-04 | 普遍型 | 无远程代码、默认 CSP | EX-A-02、EX-A-10 |
| EX-E-05 | 状态型 | 只在用户手势后注入 | EX-A-02、EX-A-05 |
| EX-E-06 | 普遍型 | 零第三方出站 | EX-A-10 |
| EX-E-07 | 普遍型 | 目录可直接加载、离线可复现 | EX-A-02、EX-A-08 |
| EX-E-08 | 普遍型 | 只提取主框架，不遍历 iframe | EX-A-03 |
| EX-E-09 | 异常型 | 不可注入页面必须显式失败 | EX-A-05 |
| EX-E-10 | 普遍型 | 投递页面原文（HTML），非纯文本 | EX-A-03 |
| EX-E-11 | 普遍型 | 序列化等价 `outerHTML` | EX-A-03 |
| EX-E-12 | 普遍型 | 不改动真实 DOM | EX-A-03 |
| EX-E-13 | 普遍型 | 结构性清洗白名单 ⊆ `SC3-E-32` | EX-A-03、EX-A-08 |
| EX-E-14 | 普遍型 | 禁止业务性剥离 | EX-A-03 |
| EX-E-15 | 普遍型 | 禁止正文判定、文本改写、占位符 | EX-A-03、EX-A-10 |
| EX-E-16 | 普遍型 | 保留元数据节点 | EX-A-03、EX-A-08 |
| EX-E-17 | 普遍型 | 超大内联数据的处理边界 | EX-A-03 |
| EX-E-18 | 普遍型 | `url` 口径（去 fragment、限 http(s)） | EX-A-04 |
| EX-E-19 | 异常型 | 提取结果为空则本地拒绝 | EX-A-05 |
| EX-E-20 | 普遍型 | 由扩展上下文发起（`chrome-extension://` Origin） | EX-A-04、EX-A-08 |
| EX-E-21 | 普遍型 | 端点固定 `127.0.0.1:<port>/ingest` | EX-A-04 |
| EX-E-22 | 普遍型 | 载荷严格 `{url, html}` | EX-A-04 |
| EX-E-23 | 普遍型 | token 只走 `X-Ingest-Token` 头 | EX-A-04、EX-A-05 |
| EX-E-24 | 普遍型 | `application/json` 声明 | EX-A-04 |
| EX-E-25 | 异常型 | 5 MiB 体积预检，超限不发 | EX-A-06 |
| EX-E-26 | 普遍型 | 一次收录一个请求 | EX-A-05 |
| EX-E-27 | 状态型 | 四类预检前置，未过不发 | EX-A-05 |
| EX-E-28 | 普遍型 | 不携带 Cookie、不伪造头、不跟随重定向 | EX-A-04、EX-A-06 |
| EX-E-29 | 普遍型 | 两种通道上下文，互斥且覆盖即清 | EX-A-05 |
| EX-E-30 | 普遍型 | token 仅 `storage.session` | EX-A-05 |
| EX-E-31 | 普遍型 | token 不外泄（console/DOM/URL/local） | EX-A-05 |
| EX-E-32 | 事件型 | 投递即清除 token（一次性） | EX-A-05、EX-A-06 |
| EX-E-33 | 普遍型 | 端口 `1024..=65535` | EX-A-05 |
| EX-E-34 | 异常型 | 通道 fail-closed | EX-A-05 |
| EX-E-35 | 普遍型 | 六状态互斥 | EX-A-07 |
| EX-E-36 | 普遍型 | 失败提示封闭映射、含下一步 | EX-A-07 |
| EX-E-37 | 普遍型 | 禁止自动重试/重放 | EX-A-06 |
| EX-E-38 | 状态型 | 成功判据唯一 202 + `ingest.accepted` | EX-A-06 |
| EX-E-39 | 异常型 | 12 s 本地超时中止 | EX-A-06 |
| EX-E-40 | 普遍型 | RT-01 夹具来自 `fixtures/web/` | EX-A-08 |
| EX-E-41 | 普遍型 | 端到端 `sha256` 10/10 相等 + `script_leak=0` | EX-A-08 |
| EX-E-42 | 普遍型 | 端到端证据 6 列齐全 | EX-A-08 |
| EX-E-43 | 普遍型 | 提取器可离线单测（零依赖） | EX-A-03 |
| EX-E-44 | 普遍型 | 语言位置唯一 + 非 workspace 成员 + 依赖为空 | EX-A-10、EX-A-11 |

**类型分布（44 条）**：普遍型 **35**、异常型 **5**（`EX-E-09` / `EX-E-19` / `EX-E-25` / `EX-E-34` / `EX-E-39`）、状态型 **3**（`EX-E-05` / `EX-E-27` / `EX-E-38`）、事件型 **1**（`EX-E-32`）。
**校验口径**（只统计附录 A 表格行，避免与正文条款里的类型标注重复计数）：`grep -cE '^\| EX-E-[0-9]+ \|'` = 44；`grep -cE '^\| EX-E-[0-9]+ \| 普遍型 \|'` = 35；异常型 = 5；状态型 = 3；事件型 = 1；四类之和 = 44。

# 附录 B 与上游规格的冲突/张力登记（不自行裁决）

| 编号 | 冲突/张力 | 依据（行号） | 本规格的态度 | 建议处置 |
| --- | --- | --- | --- | --- |
| **B-1** | §5.1.1-7 说「骨架期仓库内不得存在任何 `package.json`（数量为 0）」，而 §5.5.3-2 说「`package.json` 仅允许于 `apps/extension`」 | `workspace_skeleton/spec.md:223-224`、`517-519` | 按「骨架期」限定理解：`EX-Q-09`=A 零构建，T-12 **不引入** `package.json`；该张力仅在后续变更裁决时再生效；其它路径仍为 0 | 建议 T-12 落地时修订 §5.1.1-7 的标题与验收条件，加入「`apps/extension/package.json` 除外」 |
| **B-2** | §5.5.1-3 与 `FORBIDDEN_ARTIFACT_PATTERNS` 把 `.js`/`package.json` 全局计为禁止产物，但 §5.5.1-1/§5.5.3-2 允许 `apps/extension` | `workspace_skeleton/spec.md:475-476`、`scripts/scverify/contracts.py:808-818` | 本规格要求 T-12 交付必须带门禁例外（`EX-Q-10`=A 已定稿；由 T-12 任务执行时同步改 scripts），否则 `EX-A-11` 必红 | 修订为「禁止产物按路径例外」：`apps/extension/**` 下允许 `.js`/`manifest.json`（及可选 `package.json`） |
| **B-3** | §5.5.1-7 L5 说「T-06 内一律不得存在」，但 `check_file_whitelist` 对 L5 **无任务阶段判断**，实际是「永远违规」 | `workspace_skeleton/spec.md:488`、`scripts/check_repo_hygiene.py:50-52` | 规格口径本身允许 T-12 引入 L5；冲突在脚本实现 | 脚本增加「L5 允许路径 + owner_task」判定，并保留提示「属 T-12」 |
| **B-4** | A10 不变量 I-3 `non_rust_sources=16 all_in=tool_layer` 在 T-12 后必然不成立（新增扩展 JS 源文件） | `workspace_skeleton/spec.md:559`、`scripts/check_repo_hygiene.py` 的 I-3 输出 | 属**跨层不变量口径**变化，不是实现错误 | T-12 落地时须同步修订 I-3 口径（例如增加 `platform_binding_sources=N all_in=apps_extension`），并更新基线注 |
| **B-5** | §4.5-1 要求「MSRV 固定 1.85」，仓库实际 `rust-version = "1.89"`、toolchain `1.89.0` | `workspace_skeleton/spec.md:184`、根 `Cargo.toml` | 与本规格无关（扩展是 JS，不受 MSRV 约束），但会污染「兼容性」章节的可信度 | 沿用 T-11 `SI-G-09` 登记，不自行裁决；扩展侧只声明「不参与 Rust MSRV 语境的例外」 |
| **B-6** | T-11 的 `SI-Q-01` 规定「端口与 token 经**同进程句柄**交付宿主，不写文件、不走 stdout、不用环境变量」；扩展是**另一进程**，不可能收到同进程句柄 | `sc_ingest/spec.md:88`（§2.1 表）、`SI-E-16` | 本规格承认该张力：`mode=smoke` 由用户手工输入（不经宿主句柄）；`mode=host` 必须由宿主「读句柄后转交」，转交通道的安全性由 T-01 保证 | 建议 T-01 采用 Native Messaging（不经文件/环境变量）；`smoke` 模式在规格中显式标注为「验收降级通道，非产品形态」 |
| **B-7** | `development.md` §1.1 给 `apps/extension/*` 的约束是「≤200 行、无依赖」，但 MV3 至少需要 `manifest.json` + service worker + 提取器 + 弹窗 4 个文件 | `development.md:18` | 本规格不自行放宽；要求（`EX-E-44`/`EX-A-12`）按裁决口径登记 | 已随 `EX-Q-09`=A 登记口径：「JS 源文件合计 ≤ 200 行，`manifest.json`/HTML/CSS 不计」，见 `EX-G-06` |
| **B-8** | `user-guide.md` 承诺「先选中一段文字再点，只收选中的部分」，本规格未纳入 | `user-guide.md:48` | 列为 `EX-Q-06`，`EX-Q-06`=A 已定稿：不纳入 T-12 | 若要求一致，需在 T-12 追加「选区模式」并定义其 `html` 语义与判据 |
| **B-9** | `workspace_skeleton/tasks.md` 无 T-12 任务条目，T-12 只在 `todo.md` 第 62 行 | `tasks.md` 全文检索 `T-12` 命中 0 | 本规格以 `todo.md` 为唯一任务锚点 | 后续 tasks 阶段补 T-12 任务清单，不回写 T-06 的 tasks.md |

# 附录 C 不在本任务范围（索引）

见 §10（12 条）。本附录不重复正文，只提示：所有「解析/落库/入队/模型/移动/宿主/UI 设计/打包分发」均不在 T-12。

# 附录 D 编写期核对与不动清单

| 核对项 | 方法 | 结果（本轮） |
| --- | --- | --- |
| 目标文件唯一 | `ls docs/specs/sc_extension/` | 本轮**只修改** `spec.md`（v0.1→v0.2，1 文件） |
| 上游文件未改 | 只读 `workspace_skeleton/{spec,design,tasks}.md`、`sc_ingest/{spec,design,report}.md`、`sc_parser/{spec,report}.md`、`docs/{todo,architecture,development,user-guide}.md`、`scripts/**` | 未写入 |
| 未写代码 | 未创建/修改 `apps/**`、`crates/**`、`Cargo.toml`、`scripts/**`、`justfile` | 成立 |
| 未生成 design/tasks | `ls docs/specs/sc_extension/` | 只有 `spec.md` |
| 未运行测试/构建 | 命令记录 | 未执行 `cargo`/`node`/浏览器；仅执行 `ls`/`wc`/`grep`/`sed` |
| 条款计数自洽 | `grep -cE '^\| EX-E-'`、`grep -c '^| EX-A-'`、`grep -c '^| EX-Q-'`、`grep -c '^| EX-G-'` | 44 / 12 / 12 / 10 |
| EX-Q 全部裁决 | 逐条检查 §9 与 §2.3 | 12 条均按 A 方案定稿，历史 A/B/C 选项保留供回溯 |
| 术语统一 | 全文检索「插件/扩展」 | 术语表定义「正式名扩展、别名插件」；正文统一用「扩展」，引用原文处保留「插件」并标注 |