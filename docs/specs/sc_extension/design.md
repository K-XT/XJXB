# 技术设计 · MV3 浏览器扩展（网页采集投递）（T-12）

> 版本：v0.1 ｜ 2026-11-24 ｜ 状态：**设计草案，待用户确认** ｜ 上游：`docs/specs/sc_extension/spec.md` v0.2（1071 行，`EX-E` 44 / `EX-A` 12 / `EX-Q` 12 全 A / `EX-G` 10）
> 决策编号空间：**`EX-D-01…EX-D-25`**（本文件唯一新增编号）；未决项 **`EX-U-01…EX-U-09`**（不占用已定稿的 `EX-Q-01…EX-Q-12`）。
> 交付路径：`apps/extension/**`（**本阶段不落盘**）。门禁改动 `scripts/**`（**本阶段只设计，不修改**）。

> **隔离声明（硬约束）**
> 1. 本文件**只描述「怎么做」**：`EX-D` 是设计决策，不是需求；需求仍以 `spec.md` 的 `EX-E-*` 为唯一来源。
> 2. 本文件**不修改** `docs/specs/sc_extension/spec.md`、`docs/specs/workspace_skeleton/**`、`docs/specs/sc_ingest/**`、`docs/specs/sc_parser/**`、`scripts/**`、`apps/**`、`crates/**`、`docs/todo.md`。
> 3. 本文件**不含可执行实现**：接口以类型签名与 JSON 形状表达，清洗规则以表格表达，不提供 `.js` 源码。
> 4. 本文件**不声称任何用例通过**；§2.6 明确区分「AI 可代跑的静态只读校验」与「必须由用户在本机执行」。
> 5. 术语沿用 `spec.md` §3：正式名「扩展」，正文统一用「扩展」；`data:` / `manifest.key` 等原文形态保留。

> **本轮只读核对（命令输出为实测）**
> - `docs/specs/sc_extension/` 仅有 `spec.md`（1071 行）；`apps/` 目录**不存在**（`ls apps` → No such file or directory）。
> - `crates/sc-ingest/src/http/` 存在 8 文件（1,163 行）；`reply.rs:136` 的成功体实测为 `{"code":"ingest.accepted","message":"accepted"}`。
> - `scripts/scverify/contracts.py` 已含 **L6 测试夹具**（第 785–792 行），`fixtures/` 已被门禁放行；`apps/extension/` 仍归 L5 且**无条件违规**（`check_repo_hygiene.py:50-52`）。
> - `FROZEN_CONTRACT_SHA256`（`contracts.py:737`）**无任何引用点**（全仓 grep 仅命中定义本身）；因此改 `contracts.py` 不会触发指纹校验。
> - `crates/sc-ingest` **无 `examples/`、无 `src/bin/`**；`take_payload()` 仅经 Rust API 暴露（`handle.rs:77-79`）。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：不只看「有没有代码」，还看「契约是否已冻结且可被扩展单向消费」。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| RT-01 端到端夹具与金标（10 页 + 10 份 JSON + 人工签署） | 已落盘，`expected_block_sha256` 每页齐备 | `fixtures/web/*.html`（10 文件，2.7–3.2 KB/页）、`fixtures/web/expected/*.json`（10 份）、`fixtures/web/expected/REVIEW.md` | 100% |
| 一次性 token（生成、校验、消费即失效） | `SecretToken` + `TokenSlot` | `crates/sc-ingest/src/token.rs`（197 行） | 100%（扩展只消费，不生成） |
| 载荷结构 `{url, html}` | `Payload { url, html }` | `crates/sc-ingest/src/state.rs:22-27` | 100% |
| 成功回执唯一口径 `202 + ingest.accepted` | `AcceptCode::Accepted`（status 202，body 固定） | `crates/sc-ingest/src/http/reply.rs:127-136`（`body()` 返回 `{"code":"ingest.accepted","message":"accepted"}`） | 100% |
| 拒绝码封闭表（16 HTTP + 4 启动，共 20） | `RejectCode` 枚举 + `REJECT_ALL` | `crates/sc-ingest/src/http/reply.rs:8-52` | 100% |
| 限额（5 MiB / 10 s / 并发 1 / 16 KiB 头） | `IngestConfig::default()` | `crates/sc-ingest/src/config.rs:14-31`（`token_length: 43`、`max_concurrency: 1`） | 100% |
| Host / Origin / Content-Type / 凭据头判定次序 | 分阶段 guard + dispatch | `crates/sc-ingest/src/http/guard.rs`（209 行）、`dispatch.rs`（211 行） | 100% |
| 载荷驻留容量 1 + 取走即腾空 | `put_payload` / `take_payload` | `crates/sc-ingest/src/state.rs:108-127`、`handle.rs:77-79` | 100% |
| 正文抽取与 RT-01 判据（`recall=200/200`、`residue=0`、`script_leak=0`） | `sc-parser` T-09 已完成 | `crates/sc-parser/**`；`docs/specs/sc_parser/report.md` 第 3 节 | 100%（间接：扩展不调用） |
| `fixtures/**` 已获门禁放行（`.html/.json/.md/.bin/.txt/.pdf/.docx/.doc`） | `LayerRule` **L6 测试夹具** | `scripts/scverify/contracts.py:785-792`；正向用例 `scripts/tests/test_repo_hygiene.py:124-133` | 100% |

> 结论：**接收侧与夹具侧 100% 就绪**。扩展缺的不是契约，而是「消费者」与「门禁例外」。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| `apps/extension/**` 落盘（`EX-E-44`） | `LayerRule L5`（`contracts.py:772-784`）路径前缀**已含** `apps/extension/`，但 `allowed_source_suffixes=(.js,.swift,.kt,.css)`、`allowed_manifest_basenames=()` | ① `layer_of()` 对 L5 前缀**先于类型判定**返回 L5（`scan.py:68-70`），故 `.md/.html/.json/.mjs` 全被归 L5；② `check_file_whitelist` 对 L5 **无条件违规**（`check_repo_hygiene.py:50-52`） | 在 L5 分支内加「路径前缀 + `owner_task` 含 `T-12` + 后缀/基名白名单」三重判定；允许集补 `.mjs/.html` + 基名 `manifest.json`（见 §2.4） |
| 扩展内 `.js`/`.mjs` 不判禁止产物（附录 B-2） | `FORBIDDEN_ARTIFACT_PATTERNS` 含 `package.json`/`.js`/`.ts`/`.tsx`/`.css`（`contracts.py:808-818`） | `check_forbidden_artifacts`（`check_repo_hygiene.py:69-82`）**无路径例外**，`name.endswith(".js")` 一律命中 | 函数内前置「`apps/extension/` 且后缀 ∈ 允许集 → 跳过」；`pattern == "package.json"`/`node_modules` **不进例外**（`EX-Q-09`=A 不建） |
| `I-3` 不变量口径（附录 B-4） | `non_rust_sources=16 all_in=tool_layer`（`check_repo_hygiene.py:171-186`） | `SOURCE_SUFFIXES` 含 `.js/.css`、**不含** `.mjs`；`all_in_tool` 为单行布尔 | 拆为 `I-3 nonrust_tool_sources` 与 `I-3b platform_binding_sources` 两行；预计 `non_rust_sources` 16 → **20** |
| `EX-A-08` 的 sha256 取证 | `Payload` + `take_payload()` 就绪，但**无任何可执行消费者** | `crates/sc-ingest` 无 `examples/`、无 `src/bin/`；`take_payload()` 仅 Rust API | 不改 crate：替身程序放**仓库外**（`EX-U-03`）；T-12 内若无替身则 `EX-A-08` 记「未成立」 |
| RT-01 金标与浏览器序列化的等价性 | 金标由**原始 HTML 文件字节**生成 | 扩展输出是 `documentElement.outerHTML`（无 `<!DOCTYPE>`、属性顺序归一、引号归一） | 判据锁定在**块序列 `sha256`**，不比对字节 sha256；差异点登记（`spec` §6.6.3-3 已预留） |

### 1.1.3 需要新增的功能或接口

> 按模块分组；每个功能点给输入、输出、核心逻辑与依赖。**全部为新增**（`apps/extension/` 当前不存在）。

**A 组 · 清单与身份**

| # | 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- | --- |
| A-1 | MV3 清单 | — | `manifest.json` | `manifest_version:3`；`action.default_popup`；`background.service_worker`；3 权限；回环 `host_permissions`；`key` | — |
| A-2 | 固定扩展 ID | 开发期密钥对 | `manifest.key` + 可推导 ID | 公钥 DER 的 base64 写入 `key`；ID = `sha256(DER)` 前 16 字节 → `a…p` 映射 | `openssl`（用户本机） |

**B 组 · 提取与清洗**

| # | 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- | --- |
| B-1 | 文档副本 | `document` | 克隆根节点 | `documentElement.cloneNode(true)`，不动真实 DOM | — |
| B-2 | 结构性清洗 | 克隆根 | 清洗后根 | 删除 `script/style/noscript/template` + 注释；其余节点**全保留** | — |
| B-3 | 内联数据裁剪 | 克隆根 | 属性值置空 | `src/srcset/href` 值以 `data:` 起头 → 置 `""`（保节点、保属性名） | — |
| B-4 | URL 归一 | `location.href` | `url` | 去 `#fragment`；协议限 `http:`/`https:`；长度 ≤ 2,048；无控制字符 | — |
| B-5 | 载荷组装 | `url`, `html` | `body: string` | 恰两键 `JSON.stringify`；`TextEncoder` 计 UTF-8 字节 | — |

**C 组 · 注入与消息**

| # | 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- | --- |
| C-1 | 用户手势入口 | 弹窗按钮点击 | `sc.capture` 消息 | `runtime.sendMessage({type:"sc.capture", tabId})` | `activeTab`（由点击 action 授予） |
| C-2 | 主框架注入 | `tabId` | `CaptureResult` | `executeScript({target:{tabId, frameIds:[0]}, files:[…], world:"ISOLATED"})` | `scripting` |
| C-3 | 注入结果契约 | 注入脚本最后表达式 | `{ok, code?, url?, html?, bytes?}` | 结果对象必须 JSON 可序列化 | — |

**D 组 · 通道与投递**

| # | 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- | --- |
| D-1 | 通道写入 | 端口 + token（手工） | `storage.session` 键 | 校验端口 `1024..=65535` 整数、token 非空且字符集合规 | `storage` |
| D-2 | 通道读取并删除 | 键名 | `{port, token}` 或空 | **读后立即 `remove`**（先删后用） | `storage` |
| D-3 | 一次性投递 | `{port, token}`, `body` | `Notice` | `fetch` + `X-Ingest-Token` + `credentials:"omit"` + `redirect:"error"` + 12 s 中断 | — |
| D-4 | 结果映射 | HTTP 状态 + body | 提示编号 | `202` + `code==="ingest.accepted"` 才成功；其余封闭映射 | — |

**E 组 · 弹窗 UI**

| # | 功能点 | 输入 | 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- | --- |
| E-1 | 状态渲染 | `SessionState` | 6 态之一 | 单一终态；`sending` 期间按钮置灰 | — |
| E-2 | 通道表单 | 用户输入 | 写入动作 | token 输入 `type="password"`；提交后清空控件值；不回显 | — |

**F 组 · 门禁同步**（`EX-Q-10`=A；本阶段只设计）

| # | 功能点 | 文件 | 说明 |
| --- | --- | --- | --- |
| F-1 | L5 路径例外 | `scripts/check_repo_hygiene.py:50-52` | 三重判定（见 §2.4.1） |
| F-2 | 禁止产物例外 | `scripts/check_repo_hygiene.py:69-82` | 路径前置跳过 |
| F-3 | 例外常量 | `scripts/scverify/contracts.py:786` 后 | 3 个常量 |
| F-4 | I-3 拆行 | `scripts/check_repo_hygiene.py:171-186` | `I-3` / `I-3b` |
| F-5 | 正向用例 | `scripts/tests/test_repo_hygiene.py` | 4 例新增 |

**G 组 · 离线单测**：`apps/extension/test/*.test.mjs`，仅测 B-2/B-3/B-4/B-5 四个纯函数；零依赖、无网络、无浏览器（`EX-E-43`）。

**H 组 · 证据**：`apps/extension/README.md` 的装载步骤 + 冒烟步骤 + 「本文件不做什么」，以及 §2.5 的 6 列证据表模板。

## 1.2 存量功能详细分析

### 1.2.1 「接口契约」：`sc-ingest` 接收侧

| 维度 | 事实（代码位置） | 对扩展的硬约束 |
| --- | --- | --- |
| 入参 | `Payload{url, html}`（`state.rs:22-27`）；JSON 解析严格，未知字段 400（`payload.rs`） | 体**只能**两键，不得加 `token`/`title`/`timestamp` |
| 出参 | 成功体固定 `{"code":"ingest.accepted","message":"accepted"}`（`reply.rs:136`）；拒绝体 `{"code":…,"message":"request rejected",…}`（`reply.rs:104-105`） | 成功判据可**精确**到 `code` 字段（无需模糊匹配） |
| 异常 | 20 条 `RejectCode`（`reply.rs:8-52`），16 条有 HTTP 状态 | 映射必须覆盖 16 条 + 网络类 + 3xx |
| 副作用 | 成功即烧 token（一次性）；载荷进容量 1 的驻留位（`state.rs:108-127`） | 扩展**不得**把「202」当作「用户已看到内容」，也不得重放 |

### 1.2.2 「业务规则」：判定次序与扩展点的可用性

- 判定次序：`方法 → Host → 并发闸 → 凭据 → Origin → Content-Type → 头部限额 → 体限额 → 载荷`（`dispatch.rs`；`U-08` 定稿把并发闸提到凭据之前）。**含义**：`401` 一定晚于 `403 host_rejected`，因此扩展侧把 `401` 与「连接失败」合并为 `N-02` 不会掩盖 Host 配置错误（后者是 `N-10`）。
- **扩展点为零**：`sc-ingest` 不提供任何钩子、不读配置文件、不暴露 HTTP 管理端点。扩展**只能**通过 `POST /ingest` 交互，端口与 token 必须由外部（用户或宿主）交付。

### 1.2.3 `fixtures/web` 与 L6

- 10 个页面（2.7–3.2 KB）与 10 份金标（2.1–2.4 KB）体积远小于 200 KB 上限，**全部可被 5 MiB 预检通过**，不需要裁剪用例。
- `expected_block_sha256` 已在 `sc_parser/report.md` 第 3 节实测：`sha256=4ef54c8a…68fe2`（`news_portal`），`recall=200/200`、`residue=0`。
- L6 已放行 `.html/.json/.md`，**扩展不需要新增夹具目录**（`EX-E-40` 也禁止用内联 HTML 替代）。

### 1.2.4 `sc-parser` 的剥离集合（作为扩展删除集的**上界**）

`SC3-E-32` 的无条件剥离集合共 12 类：`script`、`style`、`noscript`、`template`、HTML 注释、`iframe`、`object`、`embed`、`svg`、`canvas`、`form` 及控件、`[hidden]` 子树、内联 `display:none`/`visibility:hidden` 子树（`sc_parser/spec.md:346-348`）。

扩展只取其中 **5 类**（前 5 项）。**差异 7 类必须保留**——这不是偷懒，而是 `EX-E-14`（禁止业务性剥离）与 `EX-E-13`（子集约束）的共同要求：扩展删得**更少**才安全，删得更多就侵入解析器职责。

### 1.2.5 「约束」：不可绕过的五条环境限制

| # | 约束 | 依据 | 设计影响 |
| --- | --- | --- | --- |
| C-1 | 无 `tabs`/`webNavigation` 权限 | `EX-E-02` | 不能监听导航、不能主动枚举标签页 URL；`activeTab` 授权后才可读当前 tab 的 `url` |
| C-2 | 无 `file:///*` | `EX-E-03`（`spec.md:286-289`） | 夹具必须走 `http://127.0.0.1:<static_port>/`（`EX-G-04`） |
| C-3 | `Origin` 是**禁改头** | Fetch 规范；`EX-E-28` | 不得 `headers:{"Origin":…}`；由扩展上下文自动产生（`EX-E-20`） |
| C-4 | MV3 默认 CSP 禁内联脚本与内联事件属性 | `EX-E-04` | `popup.html` 必须外链 `popup.js`，事件用 `addEventListener` |
| C-5 | 不得改 `crates/**` | `spec.md` §10-12 | `take_payload()` 无消费者，替身必须仓外（`EX-U-03`） |

---
# 二、增量设计方案

## 2.1 实现模型

### 2.1.0 设计决策台账（EX-D-01…EX-D-25）

> 每条决策都是**可选方案中的一个选择**，不是需求的重述。凡 `spec.md` 已定稿的（`EX-Q`=A），本表只做落地形式的选择，不重新裁决方向。

| 编号 | 决策 | 备选（未采纳） | 理由 | 影响 EX-E |
| --- | --- | --- | --- | --- |
| **EX-D-01** | **零构建双载纯函数模块**：SW 为 classic worker（`importScripts`）复用 `lib/extract.js`；注入侧用 `executeScript({files:[…]})` 顺序注入同一世界；`lib/extract.js` 用三行导出桥（`typeof module !== "undefined"` 判定）同时服务浏览器与 `node --test` | B. `background.type:"module"` + ESM（content script 不能 `import`，须两份实现）；C. 全塞 `sw.js`（Node 单测需 stub `chrome.*`，离线可测性破坏） | 零构建下唯一能同时满足「浏览器两处复用一处判定」与「Node 零依赖单测」的形态；导出桥 3 行，代价可接受 | `EX-E-43`、`EX-E-44`、`EX-A-12` |
| **EX-D-02** | **清单字段封闭集**：`manifest_version`、`name`、`version`、`description`、`action{default_popup,default_title}`、`background{service_worker}`、`permissions[3]`、`host_permissions[1]`、`key`。**不含** `content_scripts`、`content_security_policy`、`web_accessible_resources`、`default_icon`、`minimum_chrome_version`、`optional_permissions` | B. 设 `content_security_policy` 显式声明（无收益，反而多一处可放宽点）；C. 加 `default_icon`（需 png 资产，属 T-24） | 达到「最少字段 = 最少攻击面」；`default_icon` 缺失时 Chrome 用占位图，不影响装载与验收 | `EX-E-01`、`EX-E-04`、`EX-E-07` |
| **EX-D-03** | **权限恰 3 项**：`activeTab`、`scripting`、`storage`。**澄清**：`session` 不是权限名，而是 `chrome.storage.session` 这一**区域**（受 `storage` 权限管辖）；不调用 `setAccessLevel`，保持默认 `TRUSTED_CONTEXTS` | B. 加 `nativeMessaging`（`EX-Q-01`=A 预留，T-12 不实现）；C. 加 `tabs`（换取 `tab.url`，但违反 `EX-E-02`） | 权限集合与 `EX-E-02` 逐字一致；content script 读不到 session 区，天然满足 `EX-E-30` 的「仅扩展页面与 SW 可读」 | `EX-E-02`、`EX-E-30`、`EX-A-02`、`EX-A-09` |
| **EX-D-04** | **`host_permissions` 恰 1 条**：`http://127.0.0.1/*`。**关键事实**：MV3 match pattern **忽略端口**，该模式覆盖任意端口；`http://127.0.0.1:*/*` 是**非法** pattern，写了会导致清单报错 | B. 每个候选端口写一条（端口随机，不可能穷举）；C. `http://localhost/*`（`EX-E-21` 明确禁止） | 一条模式即可覆盖随机端口，且不含通配域名、不含 `https`、不含 `file` | `EX-E-03`、`EX-E-21`、`EX-A-09` |
| **EX-D-05** | **不设 `minimum_chrome_version`**：版本下限由 README + 证据表**记录实测值**，不写进清单 | B. 硬编码实测版本（未实测即写等于伪造）；C. 硬编码 `102`（`storage.session` 起始版本，但 `EX-Q-12` 的实际下限是「稳定版 −1」） | `EX-Q-12`=A 的要求是「实测并登记」，不是「声明一个数字」；清单里多一个未验证数字等于制造伪证据 | §5.5-1、`EX-G-09`、`EX-E-42` |
| **EX-D-06** | **手势入口 = 弹窗内按钮**：用户点击扩展图标 → Chrome 授予 `activeTab` 并打开 popup → 用户点「收录当前页」→ popup 发消息。**不使用** `action.onClicked` | B. `action.onClicked`（有 `default_popup` 时不触发，二者互斥）；C. 右键菜单 `contextMenus`（新增权限，`EX-E-05` 未要求） | popup 是 `spec` §6.1.2 时序图的既定入口；`onClicked` 在有 popup 时是死代码 | `EX-E-05`、`EX-A-05` |
| **EX-D-07** | **默认 CSP 不动 + 零内联**：`popup.html` 只外链 `popup.js`，事件绑定在 `popup.js` 内 `addEventListener`；不写 `onclick=` 属性、不写 `<script>…</script>` 内联体。样式用 `<style>` 内联（MV3 默认 CSP 只约束 `script-src`/`object-src`，**不约束** `style-src`） | B. 单列 `popup.css`（多一个文件、多一条门禁例外）；C. 内联 `<style>` 属性（可用但难维护） | 少一个文件、少一条例外，同时保持 `EX-E-04` 的「CSP 不放宽」 | `EX-E-04`、`EX-A-02`、`EX-A-10` |
| **EX-D-08** | **`manifest.key` 固定 ID**：用 `openssl genrsa 2048` → `openssl rsa -pubout -outform DER` → base64 单行写入 `key`；扩展 ID = `sha256(DER)` 前 16 字节，每个 nibble 按 `0→a … 15→p` 映射成 32 字符。**私钥永不入仓** | B. 不固定 ID（每次装载变化 → 每次都要重注入白名单）；C. 通配 `Origin`（`EX-Q-08` 已否决） | 固定 ID 让 T-11 的 `origin_allowlist` 可一次性冻结；公钥非机密，泄露无害，故可入仓 | `EX-E-20`、`EX-A-08`、`EX-G-02` |
| **EX-D-09** | **注入参数**：`target:{tabId, frameIds:[0]}`（主框架）、`world:"ISOLATED"`、`files:["lib/extract.js","content.js"]`（数组顺序 = 执行顺序） | B. 不传 `frameIds`（默认注入所有框架，违反 `EX-E-08`）；C. `world:"MAIN"`（与页面脚本共享全局，变量可被污染） | `frameIds:[0]` 是「只主框架」的唯一可靠表达；`ISOLATED` 是扩展默认世界，页面无法读取注入变量 | `EX-E-08`、`EX-E-12` |
| **EX-D-10** | **一次性消息协议**：`popup → sw` 只有一种消息 `{type:"sc.capture", tabId}`，响应 `{status, notice, bytes?}`；**注入结果不走 `runtime.sendMessage`**，而是 `executeScript` 的 `results[0].result` 直接返回到 SW | B. SW 与 content 建长连接 `port.postMessage`（需处理端口名、断开、超时，代码量翻倍）；C. content 用 `runtime.sendMessage` 回传（SW 需再注册 `onMessage` 监听器与关联 ID） | 单次请求-响应语义用返回值最省代码，也最不容易出现「消息错配」；`EX-E-26` 的「一次收录一个请求」在结构上被保证 | `EX-E-19`、`EX-E-26`、`EX-E-09` |
| **EX-D-11** | **token 时序：读 → 立即整体删 → 预检 → fetch**。删除用 `storage.session.remove(CHANNEL_KEY)` 删**整个通道**（端口一并删），使状态回到 `idle`；**预检失败也删**（与 `spec` §6.3.2 时序图一致） | B. 仅删 token 保留端口（§7.4「回到 idle」要求整体回退，且 N-02 的文案是「重新获取连接」）；C. fetch 完成后再删（SW 被回收即残留，违反 `EX-E-32`） | 「先删后用」是唯一能覆盖「SW 中途被杀」的顺序；代价是每次投递都要重填 token，已由 `EX-Q-01`=A 接受 | `EX-E-32`、`EX-E-27`、`EX-E-34`、`EX-E-29` |
| **EX-D-12** | **清洗 = 5 类删除**（`script`/`style`/`noscript`/`template`/注释），**其余节点一律保留**；在 `cloneNode(true)` 副本上操作，序列化用根元素 `outerHTML` | B. 顺带删 `iframe/svg/form`（越界，违反 `EX-E-13` 的子集方向与 `EX-E-14`）；C. 先 `innerHTML=""` 再序列化（丢失属性与结构） | 5 类是 `SC3-E-32` 12 类的真子集；「删得更少」使 `sc-parser` 的块序列在两种输入下等价（`EX-E-41` 的前提） | `EX-E-13`、`EX-E-11`、`EX-E-12`、`EX-E-14`、`EX-E-41` |
| **EX-D-13** | **`data:` URI 一律清空属性值，无阈值**：`src`/`srcset`/`href` 的值（去空白后）以 `data:` 起头（大小写不敏感）→ 置 `""`；属性名与节点保留 | B. 设 4 KiB/16 KiB 阈值（要额外判定分支，且阈值未经验证，可能放过 3.9 KiB 的巨图）；C. 删节点（违反 `EX-E-17`） | 无阈值使行为**确定可测**（单测不需要构造阈值边界）；对体积只有好处，对块文本零影响（`data:` 不是文本节点） | `EX-E-17`、`EX-E-25`、`EX-G-07` |
| **EX-D-14** | **载荷与字节计量**：体恰为 `{"url":…,"html":…}`（两键、键序固定）；体积 = `new TextEncoder().encode(body).byteLength`（**含 JSON 转义膨胀**）；上限 5,242,880 | B. 用 `html.length`（UTF-16 码元数，中文页面低估 ~1/3 且不含转义膨胀）；C. 靠服务端 413 兜底（`EX-E-25` 明令禁止） | 只有 UTF-8 字节数 + 转义后的实际 body 才与 `SI-E-25` 的计数口径一致 | `EX-E-22`、`EX-E-25`、`EX-E-18` |
| **EX-D-15** | **提示封闭映射**（见 §2.3.4 表）：`401`→`N-02`；`403`→`N-10`；`408/429/431`→`N-11`；`413`→`N-08`；`415/400/5xx/3xx`→`N-09`；网络类 `TypeError`→`N-02`；本地 12 s 中断→`N-12` | B. 按 `message` 文本匹配（拒绝体含 `message`，但值不稳定）；C. 只显示 `HTTP xxx`（违反 `EX-E-36` 的「文案含原因 + 下一步」） | 状态码是契约里最稳定的字段；`code` 仅在成功分支使用（那里唯一且固定） | `EX-E-36`、`EX-E-35`、`EX-A-07` |
| **EX-D-16** | **不设任何禁改头**：不写 `Origin`（浏览器自动置 `chrome-extension://<id>`）、不写 `Host`、不写 `Cookie`、不写 `Referer`；`credentials:"omit"`、`redirect:"error"`、`method:"POST"` | B. 手工补 `Origin`（禁改头，浏览器忽略或抛错，且 `EX-E-28` 禁止伪造）；C. `redirect:"follow"`（3xx 会被静默转成 200/其它，破坏 `EX-E-38` 的唯一成功判据） | `Origin` 只能由发起上下文决定，这正是 `EX-E-20` 的实现方式；`redirect:"error"` 让 3xx 变成可捕获的拒绝 | `EX-E-20`、`EX-E-28`、`EX-E-23`、`EX-E-24` |
| **EX-D-17** | **成功判据精确到字段**：`res.status === 202` **且** `JSON.parse(await res.text()).code === "ingest.accepted"`（已核对 `reply.rs:136` 的体固定为该形状）；解析失败即判失败 | B. 仅看 202（`spec` 明确 200/204 也须判失败，且 202 可能来自中间层）；C. 文本 `includes`（可被 `message` 字段误命中） | 有实现级证据支撑（`reply.rs:136`），不需要「或等价标识」的模糊兜底 | `EX-E-38`、`EX-A-06` |
| **EX-D-18** | **12,000 ms 本地中断**：`AbortSignal.timeout(12000)`，比服务端 10 s 多 2 s 余量；超时后**不重试**、直接映射 `N-12` | B. 与服务端同值 10 s（网络抖动会让正常请求被判超时）；C. 不设上限（`EX-E-39` 明令禁止） | 2 s 余量覆盖「服务端 10 s 处理 + 响应写出」的正常尾部；超时仍只发 1 个请求 | `EX-E-39`、`EX-E-37`、`EX-A-06` |
| **EX-D-19** | **不可注入页以「注入失败」为准**：不依赖 `tab.url` 预判（无 `tabs` 权限时 `url` 可能被脱敏），捕获 `executeScript` 的异常 → `N-03`；注入成功后由 content 返回的 `location.protocol` 决定 `N-05`（非 `http(s)`） | B. 前置读 `tab.url` 做黑名单匹配（`about:`/`chrome://` 等 6 类，需在无 `tabs` 前提下赌 `activeTab` 已授权，且黑名单会漏新 scheme）；C. 用 `chrome.permissions` 探测（多一次异步调用，仍不能替代真实注入） | 「试一次注入」既是最短路径，也是最真实的判定；失败原因归一为用户可行动的两类提示 | `EX-E-09`、`EX-E-18`、`EX-A-05` |
| **EX-D-20** | **6 态单终态状态机**（见 §2.3.2）：`idle/ready/extracting/sending/success/failed`；`sending` 期间按钮 `disabled`；进入 `success`/`failed` 后必须由用户操作才能离开 | B. 允许 `ready` 与 `failed` 并存（`EX-E-35` 明令禁止）；C. 成功自动回 `ready`（会让用户误以为 token 还在，实际已删） | 状态机把「一次性 token」的后果显式化：成功/失败都必须重新获取 | `EX-E-35`、`EX-E-26`、`EX-E-32` |
| **EX-D-21** | **零重试**：任何失败路径都**不**调用 `setTimeout`/`setInterval`、不刷新 token、不退避；重试只能由用户重新点击（此时已是 `idle`，需先填 token） | B. 401 自动向宿主申请新 token（依赖 `EX-Q-01`=B，T-12 不实现）；C. 408/429 退避重放（`EX-E-37` 明令禁止） | 一次性 token 下重放必然 401，重试只会制造「假失败」；零重试让请求计数恒为 1，可被 `EX-A-06` 直接取证 | `EX-E-37`、`EX-E-26`、`EX-A-06` |
| **EX-D-22** | **门禁例外按「路径 + 任务 + 类型」三重收窄**（见 §2.4），不改 `FORBIDDEN_ARTIFACT_PATTERNS` 元组本身，不改 `LANGUAGE_LAYER_RULES` 的 L5 语义 | B. 整体放行 L5（会让 `ui/bridge/bridge.js` 也变绿，破坏 `test_l5_platform_binding_is_red`）；C. 新增独立门禁脚本（`EX-Q-10` 已否决，且会出现两套判定） | 收窄到 `apps/extension/**` 后，既有 4 条负向用例（`ui/bridge`、`fixtures/web/x.js`、`.sh`、`a.yml`）**全部不破**，可验证 | `EX-E-44`、`EX-A-11`、附录 B-2/B-3 |
| **EX-D-23** | **RT-01 复用 `fixtures/web/**`，不新增夹具目录**；手工冒烟为基线；`--headless=new` **判定为不可行**（缺用户手势→`activeTab` 不可授予），仅保留「装载 + SW 存活」降级用途 | B. 新增 `apps/extension/fixtures/`（双源漂移，且 `EX-E-40` 指定夹具来源）；C. headless + CDP 模拟点击 popup（headless 无 popup UI，且 `--load-extension` 下无法定位） | 判据是块序列 `sha256` 与金标一致性，夹具必须唯一来源；headless 的结论必须诚实登记，否则 `EX-A-08` 会变成「假绿」 | `EX-E-40`、`EX-E-41`、`EX-E-42`、`EX-G-03` |
| **EX-D-24** | **离线单测只测纯函数**：`test/*.test.mjs` 覆盖 `sanitize`（5 类删除 + 保留集 + `data:` 置空）、`normalizeUrl`（去 fragment、非 http）、`buildBody`（两键 + 字节）、`validatePort`（5 类非法），≥ 20 例 | B. 用 `jsdom`（第三方依赖，`EX-Q-09` 禁止）；C. 测 `sw.js`（需 stub `chrome.*`，零构建下不可行） | 四个纯函数正好覆盖 `EX-E-43` 要求的「清洗白名单」与「载荷字段集合」两类断言，且可在 `node --test` 下零依赖执行 | `EX-E-43`、`EX-A-03` |
| **EX-D-25** | **行数口径 = JS 源文件合计 ≤ 200**（`manifest.json`/`html`/`md` 不计），预算见 §2.1.2：`sw.js 62 + lib/extract.js 78 + content.js 12 + popup.js 30 = 182` | B. 全部文件合计 ≤ 200（实测下界 ≈ 236，不可行，见 §2.1.2 末）；C. 不设上限（`EX-E-44`/`development.md` §1.1 明令） | 该口径已由 `EX-G-06` 在 `spec` v0.2 登记；若按全文件口径，须先裁掉 README 与 `<style>`，仍超 30 行以上 | `EX-E-44`、`EX-A-12`、`EX-G-06` |

### 2.1.1 上下文视图

```plantuml
@startuml
skinparam componentStyle rectangle
node "浏览器（Chromium 系）" {
  [扩展弹窗\npopup.html/popup.js] as P
  [扩展 service worker\nsw.js] as S
  [当前标签页主框架\ncontent.js] as C
  [chrome.storage.session] as K
}
[本地静态夹具服务\nhttp://127.0.0.1:<static_port>] as F
[sc-ingest\nhttp://127.0.0.1:<bound_port>/ingest] as I
actor "用户" as U

U --> P : 点击图标 / 输入端口+token / 点击收录（手势）
P --> S : runtime.sendMessage(sc.capture)\n一次/每次收录
S --> C : scripting.executeScript(target=主框架)\n一次/每次收录
C --> S : 返回值 CaptureResult（同一次调用）
S <--> K : get / remove（1 次读、1 次删）
S --> I : POST /ingest（JSON，12 s 上限）\nX-Ingest-Token / Origin 自动置为 chrome-extension://<id>
I --> S : 202 ingest.accepted | 16 类拒绝码
U --> F : 用浏览器打开夹具页（人工，10 页逐页）
F --> C : 页面 DOM（只读）
@enduml
```

**通信协议与频率**（模板要求的标注）：

| 链路 | 协议 | 频率 | 备注 |
| --- | --- | --- | --- |
| 用户 → popup | 鼠标点击 | 每次收录 1 次 | 唯一能授予 `activeTab` 的手势 |
| popup → SW | `chrome.runtime.sendMessage` | 每次收录 1 次 | 响应即释放，无长连接 |
| SW → 页面 | `chrome.scripting.executeScript` | 每次收录 1 次 | 单框架、单 world |
| SW ↔ `storage.session` | `chrome.storage.session` | 1 次 `get` + 1 次 `remove` | 无轮询、无订阅 |
| SW → `sc-ingest` | HTTP/1.1 POST（回环） | 每次收录 **1 个请求** | 无预检（见 §2.5.5）、无重试 |
| 用户 → 静态服务 | HTTP GET | 人工 10 次 | 仅端到端取证，不属扩展行为 |

> 扩展**不接触**任何其它节点：无宿主管道、无云服务、无 CDN、无遥测（`EX-E-06`）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "apps/extension（可直接加载的目录）" {
  [manifest.json\n清单与身份] as M
  [popup.html\n弹窗结构（含 <style>）] as H
  [popup.js\n状态渲染 + 通道表单 + 手势] as P
  [sw.js\n消息入口 + 注入调度 + 投递] as S
  [lib/extract.js\n纯函数：清洗/URL/载荷/端口/提示] as L
  [content.js\n注入入口（调用 lib）] as C
  [README.md\n装载与冒烟步骤] as R
}
database "chrome.storage.session" as K
[sc-ingest] as I

M ..> H : default_popup
M ..> S : background.service_worker
P --> S : sc.capture
H --> P : 外链脚本（无内联）
S ..> L : importScripts（复用同一份纯函数）
S --> C : executeScript(files=[lib, content])
C ..> L : 同一次注入的全局复用
S --> K : get / remove
S --> I : POST /ingest
@enduml
```

**模块职责与「不做什么」**（对应 `spec` §5.4-1/-2 的「五类关注点可分别定位」）：

| 关注点 | 唯一承载文件 | 该文件**不**做什么 |
| --- | --- | --- |
| 权限与身份 | `manifest.json` | 不声明任何后台定时能力、不声明 `content_scripts` |
| 提取与清洗 | `lib/extract.js` | 不做正文判定、不改文本、不选正文根、不做业务剥离 |
| 注入 | `content.js` | 不含判定逻辑（只调用 `lib`）、不发网络请求 |
| 通道与投递 | `sw.js` | 不做 DOM 清洗（只用 `lib` 的纯函数结果）、不渲染 UI |
| 状态与提示 | `popup.js` | 不直接 `fetch`、不读写 token 值（只显示「已配置/未配置」） |

**文件清单与行数上限**（`EX-D-25` 口径；`apps/extension/` 当前不存在，以下为**设计预算**）：

| # | 文件 | 行数上限 | 计入 200 行 | 职责 | 明确不做什么 |
| --- | --- | --- | --- | --- | --- |
| 1 | `apps/extension/manifest.json` | 34 | 否 | MV3 清单：3 权限、回环主机、SW、action popup、`key` | 不写 `content_scripts`/CSP/图标 |
| 2 | `apps/extension/sw.js` | 62 | **是** | 消息白名单、通道读取与删除、注入调度、`fetch`、状态与提示映射、超时 | 不解析 DOM、不做正文判定、不重试 |
| 3 | `apps/extension/lib/extract.js` | 78 | **是** | 纯函数：`sanitize`/`normalizeUrl`/`buildBody`/`validatePort`/`noticeOf`；双载导出桥 | 不触碰 `document`（入参传入）、不访问 `chrome.*` |
| 4 | `apps/extension/content.js` | 12 | **是** | 注入入口：读 `document`/`location` → 调 `lib` → 返回结果对象 | 不发请求、不写存储、不改真实 DOM |
| 5 | `apps/extension/popup.html` | 28 | 否 | 弹窗结构 + `<style>` + 状态区/表单/按钮/提示区 | 无内联 `<script>`、无 `onclick=` 属性 |
| 6 | `apps/extension/popup.js` | 30 | **是** | 手势发起、通道写入、6 态渲染、按钮抑制 | 不 `fetch`、不回显 token |
| 7 | `apps/extension/README.md` | 22 | 否 | 装载步骤、冒烟步骤、一次性 token 说明、证据表模板 | 不含任何密钥、不承诺未验证行为 |
| — | **JS 源文件合计** | **182** | — | 62 + 78 + 12 + 30 | 余量 18 行 |
| — | **全部文件合计** | **266** | — | 182 + 34 + 28 + 22 | 超 200 行 66 行 |

**关于「合计 ≤ 200 行」不可行的实测式估算**（`development.md` §1.1 第 18 行原文要求 ≤ 200 行）：

| 方案 | 构成 | 估算行数 | 结论 |
| --- | --- | --- | --- |
| 口径 A（`EX-G-06` 已登记：仅 JS） | 4 个 `.js` | **182** | ✅ 可行，余量 18 行 |
| 口径 B（用户字面：全部文件） | 4 `.js` + `manifest.json` + `popup.html` + `README.md` | **266** | ❌ 不可行 |
| 口径 B 的极限压缩 | 删 `README.md`（22）→ 步骤移到 `design.md`；`<style>` 压到 4 行；`manifest.json` 压到 22（`key` 单行） | **≈ 227** | ❌ 仍超 27 行；且删 README 会违反 `EX-E-07` 的「可复现装载」取证便利 |
| 口径 B 的物理下界 | 再把 `content.js` 的功能改为 `executeScript({func})` 内联（可省 12 行） | **≈ 215** | ❌ 仍超；且丢失 `lib` 双载复用，`EX-E-43` 单测需新增 stub |

> 结论：**200 行只能按「JS 源文件」口径成立**，且该口径已在 `spec` v0.2 的 `EX-G-06` 登记。若坚持全文件口径，须先由用户裁决放宽（`EX-U-01`）。**本设计按口径 A 编排预算**，并把「全部文件 ≤ 200」列为待裁决。

### 2.1.3 实现设计文档

#### 2.1.3.1 注入与清洗流程（活动图）

```plantuml
@startuml
start
:用户点击「收录当前页」（手势已授予 activeTab）;
:popup 发 sc.capture(tabId);
:SW 读取 storage.session 的通道;
if (通道缺失 / 端口或 token 非法?) then (是)
  :返回 idle + N-01;
  stop
else (否)
endif
:SW **立即 remove** 整个通道（先删后用）;
:executeScript(files=[lib, content], frameIds=[0]);
if (注入失败?) then (是)
  :N-03 / N-04（按异常信息尽力区分）;
  stop
else (否)
endif
:取得 CaptureResult;
if (ok=false?) then (是)
  :映射 N-05 / N-06 / N-07;
  stop
else (否)
endif
:组装 {url, html} 并计 UTF-8 字节;
if (字节 > 5,242,880?) then (是)
  :N-08（不发请求）;
  stop
else (否)
endif
:POST http://127.0.0.1:<port>/ingest（12 s 中断）;
:映射 202+accepted / 16 类拒绝 / 网络 / 超时;
stop
@enduml
```

**分支的触发条件与处理策略**：

| 分支 | 触发条件 | 处理策略 | 提示 |
| --- | --- | --- | --- |
| 通道缺失 | `storage.session` 无键 | 不注入、不发请求 | `N-01` |
| 端口非法（`EX-E-33`） | 非整数 / `0` / `<1024` / `>65535` | 删通道、不注入 | `N-01` |
| token 非法 | 空串 / 含非 base64url 字符 | 删通道、不注入 | `N-01` |
| 注入失败 | `executeScript` 抛异常 | 不重试 | `N-03`；若消息含 `file://` 语义则 `N-04` |
| 提取失败 | `CaptureResult.ok=false` 且 `code="extract_failed"` | 不重试 | `N-07` |
| 非 http(s) 来源 | `location.protocol` ∉ `{http:,https:}` | 不发请求 | `N-05` |
| 空内容 | `html.trim()===""` 或 `url` 为空 | 不发请求 | `N-06` |
| 超体积 | 字节 > 5,242,880 | 不发请求（`EX-E-25` 要求本地拦截） | `N-08` |

#### 2.1.3.2 状态机（6 态，单终态）

```plantuml
@startuml
[*] --> idle : 装载 / 浏览器重启 / 通道被删
idle --> ready : 用户提交合法端口+token（写 session）
ready --> extracting : 点击收录（手势）
extracting --> sending : CaptureResult.ok=true 且预检通过
extracting --> failed : 注入失败 / 非 http(s) / 空内容
sending --> success : 202 且 code=ingest.accepted
sending --> failed : 拒绝码 / 网络错误 / 12 s 超时 / 体积超限
success --> idle : 用户关闭或重新获取（token 已删）
failed --> idle : 用户重新获取（token 已删）
ready --> idle : 用户清空输入 / 会话被清
@enduml
```

**迁移不变式**：

1. **单终态**：`success` 与 `failed` 互斥；渲染层每次只画一个（`EX-E-35`）。
2. **回退必经 `idle`**：`success`/`failed` 不得直接回 `ready`——因为 token 已被删，通道已空（`EX-E-32`）。
3. **`sending` 期间按钮 `disabled`**：第二次点击不产生第二个请求（`EX-E-26`、§6.1.3-3）。
4. **无自迁移**：不存在 `failed → failed` 的自动重入（对应 `EX-D-21` 零重试）。

#### 2.1.3.3 DOM 清洗规则表（删除集 ⊆ `SC3-E-32`）

**删除（5 类，全部来自 `SC3-E-32` 的前 5 项）**

| 类别 | 选择器/节点类型 | 处理 | 计数口径 |
| --- | --- | --- | --- |
| 脚本 | `script` | 元素整体移除 | `deleted.script` |
| 样式 | `style` | 元素整体移除 | `deleted.style` |
| 无脚本回退 | `noscript` | 元素整体移除 | `deleted.noscript` |
| 模板 | `template` | 元素整体移除 | `deleted.template` |
| 注释 | `Node.COMMENT_NODE`（`nodeType===8`） | 节点移除 | `deleted.comment` |

**属性值清空（`EX-D-13`）**

| 属性 | 条件 | 处理 | 计数口径 |
| --- | --- | --- | --- |
| `src` | 值去空白后 `/^\s*data:/i` | 值置 `""`（属性名保留） | `blanked.src` |
| `srcset` | 同上 | 值置 `""`（整个列表清空，不逐项裁剪） | `blanked.srcset` |
| `href` | 同上（仅 `data:`，正常链接不动） | 值置 `""` | `blanked.href` |
| `poster` / `data-src` | **不处理** | 保留（非 `SC3-E-32` 范畴，且改动会越界） | — |

**必须保留（7 类差集 + 元数据节点，`EX-E-13`/`EX-E-14`/`EX-E-16`/`EX-E-17`）**

| 保留项 | 为什么删了会出事 | 依据 |
| --- | --- | --- |
| `article` / `main` / `section` / `p` / `div` | 正文载体，删一个就可能删掉整篇 | `EX-E-14` |
| `figure` / `figcaption` / `img` | 图注是正文文本；`img` 计数必须与原文档相等 | `EX-E-17` |
| `iframe` / `object` / `embed` | 属 `SC3-E-32` 但**留给解析器**；扩展删了会破坏子集方向 | `EX-E-13` |
| `svg` / `canvas` | 同上 | `EX-E-13` |
| `form` / `input` / `select` / `textarea` / `button` | 同上（评论/搜索框常在此） | `EX-E-13` |
| `[hidden]` / `style="display:none"` / `style="visibility:hidden"` | 同上；隐藏子树由解析器判 | `EX-E-13` |
| `head` / `meta` / `title` / `link[rel=canonical]` | 元数据来源，删了 `title`/`published_at` 全废 | `EX-E-16` |
| `time[datetime]` / `[itemprop]` / `[rel=author]` / `[class*=byline]` | 作者与时间信号 | `EX-E-16` |

**体积相关阈值**

| 项 | 值 | 来源/理由 |
| --- | --- | --- |
| `data:` URI 清空阈值 | **无阈值（全部清空）** | `EX-D-13`；确定性优先，见 `EX-U-04` |
| 请求体硬上限 | **5,242,880 B** | `SI-E-25` / `config.rs:14-31` 的 `max_body_bytes` |
| 预检计时上限 | 无本地计时（不做「清洗超时」判定） | 清洗是同步纯函数，`EX-E-19` 只要求「空则拒」，不要求计时；页面极端时由 12 s 投递超时兜底 |

#### 2.1.3.4 扩展点设计

**结论：T-12 不提供扩展点**（零构建下无插件机制，`EX-Q-09`=A）。唯一预留的是 `EX-Q-01`=A 的 `mode=host`：通道形状与 `smoke` 完全相同（§2.3.3 的 `IngestChannel`），未来 Native Messaging host 只需写入同一 `storage.session` 键，**sw.js 无需改动**。这被登记为「形状级扩展点」，非代码级钩子。

#### 2.1.3.5 事务与一致性设计

| 一致性目标 | 手段 | 失败后果 |
| --- | --- | --- |
| token 不残留 | `get` 后**立即** `remove`，早于 `fetch` | 若 `remove` 后进程被杀 → token 丢失（fail-closed，用户重填） |
| 载荷不驻留 | `body` 为局部变量；响应后即释放；不写 `storage`/文件 | 无残留 |
| 新旧通道互斥 | 写入用同一键名覆盖 + 写前先 `remove` | 旧 token 立即失效（`EX-E-29`） |
| 不产生第二个请求 | 状态机 `sending` 抑制 + 零定时器 | 请求计数恒 1 |

#### 2.1.3.6 注入世界与序列化等价性

| 项 | 设计 | 影响 |
| --- | --- | --- |
| 世界 | `ISOLATED`（扩展默认） | 页面脚本读不到 `lib` 与结果对象 |
| 副本 | `documentElement.cloneNode(true)` | 真实 DOM 零改动（`EX-E-12`） |
| 序列化（`EX-E-10`/`EX-E-11`） | `clone.outerHTML` | 输出是**带标签结构的 HTML 原文**，不是可见文本/纯文本/Markdown；**不含 `<!DOCTYPE>`**；属性顺序按 DOM 规范归一；引号与自闭合归一 |
| 已知差异 | 与原文件字节不同 | 端到端判据**不比对字节 sha256**，只比对 `sc-parser` 的**块序列 sha256**（`EX-E-41`） |

> 这不是缺陷而是口径：`spec` §6.6.3-3 已预留「语义等价但文本不同」的登记位，设计中把它固化为「判据只认块序列」。

## 2.2 接口设计

### 2.2.1 总体设计

**分类依据**：按「谁调谁 + 是否跨进程」划分。跨进程的只有最后一条（回环 HTTP），其余都是浏览器内 API 调用。

| # | 接口 | 方向 | 载体 | 稳定性 |
| --- | --- | --- | --- | --- |
| I-1 | `sc.capture` | popup → SW | `chrome.runtime.sendMessage` | 稳定（本任务自定，无外部依赖） |
| I-2 | 注入调用 | SW → 页面 | `chrome.scripting.executeScript` | 稳定（`chrome.*` 标准 API） |
| I-3 | `CaptureResult` | 页面 → SW | `executeScript` 返回值 | 稳定（本任务自定） |
| I-4 | 通道读写 | SW ↔ `storage.session` | `chrome.storage.session` | 稳定（`storage` 权限内） |
| I-5 | `POST /ingest` | SW → `sc-ingest` | HTTP/1.1 回环 | **已冻结**（T-11 实现，`SI-E-*`） |

**接口继承体系**：无。**变更策略**：I-1/I-3 为内部契约，可随实现调整但必须同步 §2.3；I-5 为外部冻结契约，**只读不可改**（改动须走 T-11 的 `SI-Q`）。

**粒度原则**：不做「万能通道接口」（如 `{action:"...", payload:any}`），每个接口一个明确语义；错误一律走封闭枚举，不用自由文本。

### 2.2.2 接口清单

#### I-1 `sc.capture`（popup → SW）

```ts
type CaptureRequest = { type: "sc.capture"; tabId: number };
type CaptureResponse = {
  status: "idle" | "success" | "failed";
  notice: "N-00" | "N-01" | "N-02" | "N-03" | "N-04" | "N-05" | "N-06" | "N-07" | "N-08" | "N-09" | "N-10" | "N-11" | "N-12";
  bytes?: number; // 仅成功时给出（N-00 的「共 N 字节」）
};
```

- **业务说明**：唯一收录入口。由用户点击触发，携带目标标签页；SW 负责后续全部动作。
- **前置条件**：① 用户已点击扩展图标（`activeTab` 已授予该 tab）；② popup 处于打开状态；③ `tabId` 为正整数。
- **后置条件**：`storage.session` 的通道键**已被删除**（无论结果）；至多发出 1 个 HTTP 请求；状态机进入 `success` 或 `failed`。
- **异常映射**：SW 内部任何异常都必须落到 `failed` + 某 `N-xx`；不得返回 `undefined` 或空 `notice`。
- **字段形态示例**（非可执行代码）：`{"type":"sc.capture","tabId":173}` → `{"status":"success","notice":"N-00","bytes":3122}`。

#### I-2 注入调用（SW → 页面）

```ts
type InjectRequest = {
  target: { tabId: number; frameIds: [0] };
  files: ["lib/extract.js", "content.js"];
  world: "ISOLATED";
};
type InjectResult = { frameId: number; result?: CaptureResult };
```

- **业务说明**：只注入主框架一次；`files` 顺序保证 `lib/extract.js` 先定义 `globalThis` 上的纯函数再被 `content.js` 调用。
- **前置条件**：`activeTab` 已授予（否则抛「Cannot access contents of the page」类错误）；目标不是 `chrome://`/`edge://`/`about:`/商店页/内置 PDF 阅读器。
- **后置条件**：页面真实 DOM 未变；返回数组长度 1（单 frame）。
- **异常映射**：抛异常 → `N-03`；若异常文本可判定为 `file://` 未授权 → `N-04`。**不做二次尝试**。
- **说明**：本仓库零构建，`files` 中的路径为相对扩展根的 URL（`chrome-extension://<id>/lib/extract.js`）。

#### I-3 `CaptureResult`（页面 → SW）

```ts
type CaptureResult =
  | { ok: true; url: string; html: string; stats: { deleted: Record<string, number>; blanked: Record<string, number>; bytes: number } }
  | { ok: false; code: "extract_failed" | "no_content" | "bad_scheme"; detail?: string };
```

- **业务说明**：注入脚本的**最后一个表达式**必须是该对象（`executeScript` 取它作为 `result`）。`stats` 仅为诊断与单测取证，**不进入载荷**。
- **前置条件**：`lib/extract.js` 已在同一世界执行完毕。
- **后置条件**：`ok:true` 时 `html` 为「副本清洗后根元素 `outerHTML`」，`url` 已去 fragment。
- **异常映射**：`bad_scheme`→`N-05`；`no_content`→`N-06`；`extract_failed`→`N-07`。
- **禁区**：`detail` 不得包含 token（页面侧本就拿不到 token，但该约束在代码评审时要逐字确认）。

#### I-4 通道读写（SW ↔ `storage.session`）

```ts
type ChannelKey = "sc.channel";
type IngestChannel = { mode: "smoke" | "host"; port: number; token: string };
// 读：{ "sc.channel"?: IngestChannel }
// 删：remove("sc.channel") —— 整个键，含端口
```

- **业务说明**：只有 popup 写、只有 SW 读并删；`remove` 早于 `fetch`。
- **前置条件**：清单含 `storage` 权限；不调用 `setAccessLevel`（保持 `TRUSTED_CONTEXTS`，content script 不可读）。
- **后置条件**：一次收录后该键**不存在**。
- **异常映射**：`get` 抛错 → `N-02`（与「连接已失效」同文案，避免区分内部状态导致信息泄露）。
- **禁区**：不得写 `storage.local`/`storage.sync`/Cookie/IndexedDB（`EX-E-30`）；不得把 token 写进 DOM 或 `console`（`EX-E-31`）。

#### I-5 `POST /ingest`（SW → `sc-ingest`）

```ts
type IngestRequestHeaders = {
  "Content-Type": "application/json; charset=utf-8";
  "X-Ingest-Token": string; // 43 字符 base64url（config.rs:27）
};
type IngestRequestBody = { url: string; html: string }; // 恰两键
type IngestAccepted = { code: "ingest.accepted"; message: "accepted" }; // reply.rs:136
```

- **业务说明**：唯一出站请求；`Origin` 由浏览器自动置为 `chrome-extension://<id>`（不得手工设置，`EX-E-28`）。
- **前置条件**：通道合法且已被删除（token 已在内存）；`body` 字节 ≤ 5,242,880；`url`/`html` 非空。
- **后置条件**：请求计数 +1；无 `Cookie` 头；3xx 直接失败（`redirect:"error"`）。
- **异常映射**：见 §2.3.4。
- **请求形态示例**（字段级，非可执行代码）：
  - 方法 `POST`，URL `http://127.0.0.1:51789/ingest`
  - 头：`Content-Type: application/json; charset=utf-8`、`X-Ingest-Token: <43 字符>`、`Origin: chrome-extension://<32 字符 id>`（自动）
  - 体：`{"url":"http://127.0.0.1:18080/news_portal.html","html":"<html>…</html>"}`

#### I-5 的拒绝码映射表（`EX-D-15` 落地）

| HTTP | `code` | 提示 | 文案要点（封闭） | 下一步 |
| --- | --- | --- | --- | --- |
| `202` | `ingest.accepted` | `N-00` | 「已收录，共 N 字节」 | — |
| `401` | `token_missing` / `token_invalid` | `N-02` | 「连接已失效」 | 重新获取一次性连接 |
| `403` | `origin_rejected` / `host_rejected` / `origin_missing` | `N-10` | 「扩展来源未获信任」 | 宿主注入正确扩展 ID |
| `408` / `429` / `431` | `request_timeout` / `too_many_requests` / `headers_too_large` | `N-11` | 「服务忙或请求过快」 | 稍后重试（需新连接） |
| `413` | `body_too_large` | `N-08` | 「内容过大（超过 5 MiB）」 | 换页面 |
| `415` / `400` / `500` / `503` | 其余 | `N-09` | 「服务异常（HTTP xxx）」 | 重启宿主 |
| `3xx` | —（`redirect:"error"` 抛错） | `N-09` | 同上 | 同上 |
| 网络类 | —（`TypeError`） | `N-02` | 「连接失败，请确认宿主已启动」 | 重新获取连接 |
| 本地 12 s | — | `N-12` | 「等待超时」 | 重新获取连接 |

> `N-02` 与「token 已消费」共用同一文案，且**不区分**「曾存在」与「从未存在」（与 `SI-E-15` 同口径）。

## 2.3 数据模型

### 2.3.1 设计目标

| 目标 | 内容 |
| --- | --- |
| 支持的业务场景 | ① 用户手工建立通道；② 一次收录；③ 失败后重新建立通道；④ 端到端取证（读 `stats`） |
| 容量目标 | 单次载荷 ≤ 5 MiB；`storage.session` 只存 1 条通道（无历史、无队列） |
| 性能目标 | 清洗 + 序列化 ≤ 300 ms（1 MiB 页面）；弹窗稳态内存增量 ≤ 20 MiB（仅打开时） |
| 兼容目标 | 与 `sc-ingest` 的 `Payload{url,html}` **同形**（`state.rs:22-27`），扩展侧不引入额外字段 |
| 不兼容策略 | 不写迁移、不做版本字段（无持久层，浏览器重启即清） |

### 2.3.2 模型实现

```plantuml
@startuml
class IngestChannel {
  mode
  port
  token
}
class CaptureResult {
  ok
  url
  html
  deleted
  blanked
  bytes
  code
}
class ExtensionPayload {
  url
  html
}
class SessionState {
  status
  notice
  bytes
}
class Notice {
  code
  text
  next
}

SessionState "0..1" o-- IngestChannel : 仅 status=ready 时存在
SessionState "0..1" o-- Notice : 仅 status=failed 时存在
CaptureResult "1" --> "0..1" ExtensionPayload : ok=true 时投影
IngestChannel "1" ..> ExtensionPayload : 投递时作上下文（token 不进载荷）
@enduml
```

**对象说明与生命周期**（对应 `spec` §7.1–§7.4）：

| 对象 | 创建 | 销毁 | 约束 |
| --- | --- | --- | --- |
| `IngestChannel` | popup 表单提交 | SW 在投递动作启动时 `remove` | `mode` 仅 `smoke`（`host` 预留）；`port` 整数 `1024..=65535`；`token` 非空 |
| `CaptureResult` | 注入脚本返回 | 投递结束后随局部变量释放 | 不写存储、不进日志；`html` 必须是页面原文（`EX-E-10`），不是文本抽取结果 |
| `ExtensionPayload` | SW 组装 | `JSON.stringify` 后随局部变量释放 | **恰两键**；无第三键 |
| `SessionState` | popup 初始化 / 状态迁移 | 弹窗关闭 | 6 态互斥；终态只有 `success`/`failed` |
| `Notice` | 失败映射 | 同上 | 封闭枚举 `N-00…N-12`；文案含「原因 + 下一步」 |

**持久化策略**：仅 `chrome.storage.session`（内存态，浏览器重启即清，扩展重载即清）。**无** `local`/`sync`/文件/IndexedDB/Cookie。通道是一个键（`sc.channel`），不是一张表。

**类图的三条禁令**（模板要求）：① 不显示访问修饰符；② 关系线标注多重性（已标）；③ **不含技术字段**（本图中无 `id`/`create_time`/`updated_at`）。

## 2.4 门禁例外改造设计（`EX-Q-10`=A；**本阶段只设计，不改脚本**）

> 设计前提（已只读核对）：`layer_of()` 对 L5 前缀在**类型筛选之前**直接返回 L5（`scan.py:68-70`），因此 `apps/extension/README.md`、`popup.html`、`manifest.json`、`test/*.test.mjs` 全被归入 L5；而 `check_file_whitelist` 对 L5 **无条件**判违规（`check_repo_hygiene.py:50-52`）。所以「只要放行 L5」是不够的——必须在 L5 分支内**再做类型判定**，否则 `.ts` 也会被放行。

### 2.4.1 改动清单（逐项：文件 / 函数 / 行号 / 改法）

#### F-1 例外常量（`scripts/scverify/contracts.py`）

| 项 | 内容 |
| --- | --- |
| 位置 | 第 **793** 行（`LANGUAGE_LAYER_RULES` 元组闭合的 `)`）之后、第 795 行 `SCAN_EXCLUDED_DIRS` 之前 |
| 函数 | 模块级常量（无函数） |
| 新增常量 | `EXTENSION_PATH_PREFIX = "apps/extension/"`；`EXTENSION_OWNER_TASK = "T-12"`；`EXTENSION_ALLOWED_SUFFIXES = (".js", ".mjs", ".css", ".html", ".md")`；`EXTENSION_ALLOWED_BASENAMES = ("manifest.json",)` |
| **不加** | `.json` 作为后缀（避免扩展内任意 `*.json` 借道）；`package.json`、`node_modules`、`.ts`、`.tsx`、`.sh`、`.swift`、`.kt` **一律不放行** |
| 为什么改这里 | 三个消费点（whitelist、forbidden、测试）共用同一份白名单，避免「一处放行、一处仍红」 |
| 副作用 | `FROZEN_CONTRACT_SHA256`（`contracts.py:737`）**全仓无引用**（仅定义处命中），改常量不触发指纹校验；`verify_deps.py` 的 `contract_sha256()` 解析的是 `docs/specs/workspace_skeleton/spec.md` 的表格块（第 66–71 行），与本常量无关 |

#### F-2 `check_file_whitelist` 的 L5 分支（`scripts/check_repo_hygiene.py`）

| 项 | 内容 |
| --- | --- |
| 行号 | 函数 `check_file_whitelist`（36 起）；L5 分支 **50–52** 行 |
| 改法 | 在 L5 分支内、`violations.append(...)` 之前插入「三重判定」：① `rel.startswith(contracts.EXTENSION_PATH_PREFIX)`；② `contracts.EXTENSION_OWNER_TASK in rule.owner_task`（L5 的 `owner_task` 为 `"T-02/T-12/T-34/T-24"`）；③ 后缀 ∈ `EXTENSION_ALLOWED_SUFFIXES` 或基名 ∈ `EXTENSION_ALLOWED_BASENAMES`。三者同时成立才 `continue`，否则保持原违规文案（含「启用任务」提示） |
| 新增辅助函数 | `_is_extension_file(rel, rule)`，置于第 36 行 `check_file_whitelist` 之前（约 30–34 行区域），只做布尔判定，不含输出 |
| 关键 | **不要**把 L5 分支整体改成 `continue`：`ui/bridge/bridge.js` 必须仍然红（既有用例 `test_l5_platform_binding_is_red` 用该路径断言） |
| 预期 | `apps/extension/sw.js/.mjs/.html/.md/manifest.json` → 绿；`apps/extension/x.ts`/`x.sh`/`x.swift` → 红并提示「属 T-12」 |

#### F-3 `check_forbidden_artifacts`（`scripts/check_repo_hygiene.py`）

| 项 | 内容 |
| --- | --- |
| 行号 | 函数 63 起；循环体 **65–82** 行 |
| 改法 | 在处理每个 `pattern` 之前插入：`if rel.startswith(EXTENSION_PATH_PREFIX) and _is_extension_artifact_allowed(name): continue`。辅助函数只放行后缀 `.js/.mjs/.css/.html/.md` 与基名 `manifest.json` |
| **不改** | `contracts.FORBIDDEN_ARTIFACT_PATTERNS`（808–818）元组本身：`.js`/`.css` 对**其它路径**仍然禁止，`package.json`/`node_modules` 对**扩展也仍然禁止** |
| 预期 | `apps/extension/sw.js` → 绿；`apps/extension/package.json` → 红（`EX-Q-09`=A 不建）；`fixtures/web/x.js` → 仍红（既有用例 `test_l6_content_js_artifact_is_red` 不破） |

#### F-4 `invariant_lines` 的 I-3（`scripts/check_repo_hygiene.py`）

| 项 | 内容 |
| --- | --- |
| 行号 | 函数 175 起；`non_rust` 在 **179** 行、`all_in_tool` 在 **180** 行、返回列表 **181–186** 行 |
| 改法 | 保留 `non_rust`（`SOURCE_SUFFIXES` 口径不变），把单行判定拆成三段：`tool_part`（`scripts/` 下）、`platform_part`（`apps/extension/` 下）、`other_part`（其余）。输出三行：`I-3 nonrust_tool_sources=N all_in=tool_layer`、`I-3b platform_binding_sources=M all_in=apps_extension`、`I-3c other_nonrust_sources=K`（`K>0` 即违反） |
| 预计值（T-12 落盘后） | `N=16`（不变）、`M=`**4**（`sw.js`、`lib/extract.js`、`content.js`、`popup.js`）、`K=0`；合计 `non_rust_sources=20` |
| 已知不计入 | `.mjs` **不在** `SOURCE_SUFFIXES`（第 28 行）→ `test/*.test.mjs` 既不计入 I-3b，也不计入门禁；这是口径缺口，登记 `EX-U-02` |
| 退出码影响 | `invariant_lines` 只经 `report.report_detail` 打印，**不参与** `failed` 计数（`main()` 的 205–215 行区域）；因此 I-3 变化**不会**让 hygiene 变红，红的是 F-2/F-3 两条 check |

#### F-5 正向用例（`scripts/tests/test_repo_hygiene.py`，共 168 行）

| 新增用例 | 断言 | 目的 |
| --- | --- | --- |
| `test_extension_js_is_allowed` | `apps/extension/sw.js` → `check_file_whitelist` 为真 | 证明例外生效 |
| `test_extension_ts_is_red` | `apps/extension/x.ts` → 为假且 details 含 `T-12` | 证明例外**收窄**，不是整层放行 |
| `test_extension_manifest_and_artifact_allowed` | `apps/extension/manifest.json` → whitelist 真 **且** forbidden 真 | 证明基名例外与产物例外一致 |
| `test_extension_package_json_is_still_red` | `apps/extension/package.json` → `check_forbidden_artifacts` 为假 | 证明 `EX-Q-09` 不被例外顺带放开 |

**回归保护**：既有 4 条负向用例（`ui/bridge/bridge.js`、`fixtures/web/x.js`、`scripts/x.sh`、`fixtures/web/a.yml`）**不需要修改**，且构成本次改造的「不被过度放行」的证据。

#### F-6 上游台账口径（**不改**，只登记）

| 项 | 内容 |
| --- | --- |
| 上游位置 | `docs/specs/workspace_skeleton/spec.md:559`（A10 的 `I-3 non_rust_sources=16 all_in=tool_layer`） |
| 本设计的处置 | **不修改上游文件**（`spec.md` §12 与隔离声明）；只在证据中登记「I-3 已拆为 I-3/I-3b，预计 `non_rust_sources=20`」 |
| 是否需用户裁决 | 是（`EX-U-09`）：A 不回写上游（保持上游台账为 T-06 时点基线）；B 由 T-12 执行时同步补一句口径说明 |

### 2.4.2 回滚

| 层级 | 动作 | 验证 |
| --- | --- | --- |
| 1 | 还原 `scripts/tests/test_repo_hygiene.py`（删 4 例） | `python3 -B -m unittest discover -s scripts/tests -t scripts` 仍绿 |
| 2 | 还原 `scripts/check_repo_hygiene.py` 的 F-2/F-3/F-4 三处 | `check_file_whitelist` 对 `ui/bridge/bridge.js` 仍红 |
| 3 | 还原 `scripts/scverify/contracts.py` 的 4 个常量 | `grep -c EXTENSION_PATH_PREFIX scripts/scverify/contracts.py` = 0 |
| 4 | 删 `apps/extension/**` | `python3 -B scripts/check_repo_hygiene.py` 回 `violations=0`、`hits=0` |
| 5 | 若已提交 | **不用** `git reset --hard`；用 `git revert <commit>` 或 `git restore --source=<前一个提交> -- scripts/` |

> 回滚顺序必须是「先删 `apps/extension` 或先还原脚本」二选一：若只还原脚本而保留目录，门禁会立刻回到「L5 必红 + `.js` 必命中」的初始状态——这是**预期行为**，不是回滚失败。

## 2.5 RT-01 端到端设计

### 2.5.1 夹具来源：复用 `fixtures/web/**`（不新建目录）

| 方案 | 结论 | 理由 |
| --- | --- | --- |
| A. 复用 `fixtures/web/`（10 页 + `expected/*.json` + `REVIEW.md`） | **采纳** | ① `EX-E-40` 指定「以仓库内 `fixtures/web/` 的 10 个页面与 10 份金标作为端到端夹具」；② 已归 **L6**（`contracts.py:785-792`），无需新增门禁例外；③ 单一来源，不会出现两份金标漂移 |
| B. 新建 `apps/extension/fixtures/` | 否决 | ① 违反 `EX-E-40`；② 需再给 L5 加 `.html/.json` 例外；③ `expected_block_sha256` 是人工签署的，复制一份即失去「人工签署」的可信度 |
| C. 内联 HTML | 否决 | `EX-E-40` 明令禁止 |

### 2.5.2 承载方式：两个端口必须分开记录

| 端口 | 用途 | 启动方式 | 记录项 |
| --- | --- | --- | --- |
| `static_port`（建议 18080） | 暴露 `fixtures/web/` 给浏览器 | `python3 -m http.server 18080 --bind 127.0.0.1 --directory fixtures/web` | 证据表「静态端口」列 |
| `bound_port` | `sc-ingest` 实际监听端口（`config.rs` 默认 `0` 即随机分配） | 由宿主程序 `bootstrap()` 后从 `handle` 读取 | 证据表「服务端口」列 + token |

> 二者**不是同一个端口**（`EX-G-04`、`spec` §6.6.3-2-d）。`static_port` 只用于「让浏览器用 `http://127.0.0.1:18080/...` 打开夹具」，`bound_port` 只用于「扩展投递」。

### 2.5.3 手工冒烟步骤（基线，`EX-Q-11`=A）

| # | 步骤 | 预期 | 证据 |
| --- | --- | --- | --- |
| 1 | 启动宿主冒烟替身（仓外程序，见 `EX-U-03`）：`bootstrap()` → 读 `bound_port` 与 token → 注入 `origin_allowlist = {"chrome-extension://<id>"}` | 打印 `bound_port`、`token_delivered=true` | 端口 + token 存在性（**不打印 token 值**） |
| 2 | 启动静态服务（`static_port=18080`） | `curl -sI http://127.0.0.1:18080/news_portal.html` 返回 200 | 状态码 |
| 3 | Chrome「加载已解压的扩展程序」→ `apps/extension/` | 扩展启用、无清单错误 | `chrome://extensions` 截图 + 扩展 ID |
| 4 | 核对展示 ID == `manifest.key` 推导 ID | 32 字符全等 | ID 32 字符 + 推导脚本输出 |
| 5 | 打开 `http://127.0.0.1:18080/news_portal.html` | 页面正常渲染 | — |
| 6 | 点图标 → 填 `bound_port` + token → 提交 | 状态变「就绪」；token 输入框已清空 | 状态文本（不得含 token） |
| 7 | 点「收录当前页」 | 状态 `sending` → `success`，提示 `N-00`「共 N 字节」 | 提示文案 + 字节数 |
| 8 | 替身 `take_payload()` → `sc-parser::parse` → 计算块序列 `sha256` | 与 `expected/news_portal.json` 的 `expected_block_sha256` 相等（`4ef54c8a…68fe2`） | 两个 sha256 + 是否相等 |
| 9 | 换第 2…10 页，重复 5–8 | 10/10 相等 | 10 行表 |
| 10 | 记录浏览器名称/版本、扩展 ID、`bound_port`、`static_port`、每页字节数、每页 sha256、执行时间 | 6 列齐全、无空格 | 证据表 |

**每页都必须重新填 token**（一次性语义，`EX-D-11`）：这是 T-12 的固有成本，不是缺陷；`README.md` 必须写明「一次 token 一次收录」。

### 2.5.4 `--headless=new` 增强的可行性：**判定不可行**

| 环节 | 事实 | 结论 |
| --- | --- | --- |
| 扩展装载 | `--headless=new --load-extension=apps/extension` 在较新 Chromium 可用 | 可装载 |
| 触发手势 | `activeTab` **只能**由用户手势授予（点击 action / 快捷键 / 上下文菜单）；headless 下**没有**可点击的 action/popup UI | **阻塞** |
| CDP 补救 | `Input.dispatchMouseEvent` 只能作用于**页面**内容区，不能作用于浏览器 chrome UI（地址栏/工具栏/弹窗） | **不可补救** |
| 直接调 `scripting` | 无 `activeTab`、无 `host_permissions` 覆盖（只有 `127.0.0.1`，夹具页恰好在 `127.0.0.1` → **这一条可绕过**，但需要「无手势注入」能力，而 `scripting.executeScript` 对 `host_permissions` 覆盖的 URL 确实不需要 `activeTab`） | **部分可绕过**，但这会改变权限语义：需要静态注入入口，与 `EX-Q-03`=A（无静态 `content_scripts`）冲突 |

**取舍**：`host_permissions` 已含 `http://127.0.0.1/*`，理论上「由 popup 之外的入口（如 SW 定时/命令）主动注入」可绕过手势——但 `EX-E-05` 明令「页面加载、标签切换、浏览器启动均不得自动注入」，且 `EX-Q-03`=A 否决了静态注入。**因此不采用绕过方案**。

**headless 的降级用途**（保留但不计入 RT-01）：

| 用途 | 命令形态（草案，未执行） | 能证明什么 | 不能证明什么 |
| --- | --- | --- | --- |
| 装载冒烟 | `chrome --headless=new --disable-gpu --load-extension=apps/extension --dump-dom about:blank` | 清单可解析、SW 可启动、无清单级错误 | 注入、清洗、投递、sha256 |
| SW 控制台 | `--enable-logging=stderr --v=1` 检索 `Uncaught` | SW 无未捕获异常 | 同上 |

> **必须在报告里写「headless 不可行（缺用户手势）」**，不得把它写成「增强未通过」。这与 `EX-G-03` 的登记一致：`EX-A-08` 不可 CI 化。

### 2.5.5 预检（`OPTIONS`）的实测口径（`EX-Q-12`=A）

| 场景 | 是否可能触发预检 | 判据 | 若触发怎么办 |
| --- | --- | --- | --- |
| 扩展 SW → `http://127.0.0.1:<port>/ingest`，`Content-Type: application/json` + 自定义头 `X-Ingest-Token` | Chromium 对**扩展**发起的跨源请求通常不执行 CORS 预检（扩展源受 `host_permissions` 授权）；但该行为随版本与「Local Network Access」策略变化 | 录包（DevTools Network 或 `--enable-logging`）中是否出现 `OPTIONS` | T-11 对 `OPTIONS` 返回 **405 + `ingest.method_not_allowed`**（`sc_ingest/spec.md:546-549`）→ 投递会稳定失败，`EX-A-08` 记「未成立」并回 `EX-U-05` 追加方案 |

**必须在两个浏览器版本各测一次**（当前稳定版 + 前一版），并把「是否出现 `OPTIONS`」写进证据表的一列。

### 2.5.6 判据与 `sc-parser` 的对齐方式

| 判据 | 对齐方式 | 说明 |
| --- | --- | --- |
| `recall=200/200` | **不直接重算**，而是通过「块序列 sha256 10/10 相等」间接复现 | 金标的 `expected_block_sha256` 就是在 `recall=200/200` 的那次运行中产生的块序列哈希；块序列全等 ⇒ `must_include` 命中数与 `must_exclude` 残留数必然复现 |
| `residue=0` | 同上 | 扩展**不删**导航/评论/广告（`EX-E-14`），所以残留由解析器负责剥离，与原始 HTML 输入一致 |
| `script_leak=0` | 额外实测一次 | 扩展已删 `script`/`noscript`，理论上必然为 0；但仍需在报告中给出实测计数（不得只给推理） |
| `title/byline/published/language` 10/10 | 依赖 `EX-E-16` 的元数据节点保留 | 若 `head` 被误删，`title` 会全灭——这是最容易回归的点，证据表要单列「meta 命中数」 |

**判据不降级**：若替身缺失或 sha256 不等，`EX-A-08` 必须记「未成立」+ 差异页/差异节点，不得用「服务端 202」替代（`spec` §6.6.3-1、§8.3-5）。

## 2.6 验证策略（沙箱无浏览器）

> 前提：本环境**无 GUI 浏览器**，按「沙箱只做静态校验与编译级检查」的口径执行；凡需要执行测试或浏览器行为的，一律由用户在本机执行并回填。

### 2.6.1 AI 可代跑（静态、只读、不改文件）

| # | 命令 | 期望 | 覆盖条款 |
| --- | --- | --- | --- |
| V-01 | `python3 -m json.tool apps/extension/manifest.json > /dev/null` | 退出码 0 | `EX-E-01` |
| V-02 | `node --check apps/extension/sw.js && node --check apps/extension/lib/extract.js && node --check apps/extension/content.js && node --check apps/extension/popup.js` | 全部 0 | 语法级 |
| V-03 | `grep -rn -e "eval(" -e "new Function" -e "unsafe-eval" apps/extension` | 命中 **0** | `EX-E-04` |
| V-04 | `grep -rn -e "storage.local" -e "storage.sync" -e "indexedDB" -e "document.cookie" apps/extension` | 命中 **0** | `EX-E-30` |
| V-05 | `grep -rn -e "content_scripts" -e "tabs.onUpdated" -e "webNavigation" -e "chrome.alarms" -e "setInterval" apps/extension` | 命中 **0** | `EX-E-05`、§5.1-3 |
| V-06 | `grep -rn -e "http://" -e "https://" apps/extension` | 仅命中 `http://127.0.0.1`；`localhost`/`https://`/其它域名 **0** | `EX-E-06`、`EX-E-21` |
| V-07 | `grep -rn "console\." apps/extension` | 命中 **0**（或仅无参 `console` 注释） | `EX-E-31` |
| V-08 | `grep -rn "Origin\s*:" apps/extension` | 命中 **0**（不得手工设置 `Origin`） | `EX-E-28` |
| V-09 | `wc -l apps/extension/*.js apps/extension/lib/*.js` | 实测值应 ≤ 各文件上限（预算 `sw 62 / extract 78 / content 12 / popup 30`），合计 **≤ 200**（预算合计 182） | `EX-E-44`、`EX-A-12` |
| V-10 | `grep -rn "本文件不做" apps/extension` | 命中 ≥ 4（4 个 JS 各 1 条） | `EX-E-44`、§5.4-1 |
| V-11 | `python3 -B scripts/check_repo_hygiene.py` | 8 条 check 全绿；`violations=0`；`hits=0`；`I-3b platform_binding_sources=4` | `EX-A-11`、附录 B-2/B-3/B-4 |
| V-12 | `python3 -B scripts/verify_deps.py` | `unlisted=0 stale=0`；`members=9` | `EX-E-44` |
| V-13 | `ls -R apps/extension` | 7 个文件，无 `package.json`、无 `node_modules` | `EX-E-44`、`EX-Q-09` |

> V-11/V-12 需**先完成 §2.4 的脚本改动**才可能为绿；改动前执行必然是红（`L5` + `.js` 命中），这正是设计的起点状态，不是失败。

### 2.6.2 需用户执行（本机 Chrome / 需运行）

| # | 动作 | 命令/操作 | 回填字段 | 覆盖条款 |
| --- | --- | --- | --- | --- |
| U-01 | 离线单测 | `node --test apps/extension/test/*.test.mjs` | 用例数（≥ 20）、失败数（0）、退出码 | `EX-E-43`、`EX-A-03` |
| U-02 | 真实装载 | Chrome 开发者模式加载 `apps/extension/` | 浏览器名/版本、扩展 ID、清单错误数（0） | `EX-E-07`、`EX-A-02` |
| U-03 | RT-01 手工 10 页 | 见 §2.5.3 的 10 步 | 10 行 sha256 表 + 6 列证据 | `EX-E-40`~`EX-E-42`、`EX-A-08` |
| U-04 | 录包 | DevTools Network 或 `--enable-logging=stderr` | 方法/路径/`Origin`/`X-Ingest-Token` 位置/`Content-Type`/键集合/有无 `Cookie`/有无 `OPTIONS` | `EX-A-04`、`EX-E-20`~`EX-E-24`、`EX-E-28` |
| U-05 | 两版浏览器预检实测 | 稳定版 + 前一版各跑 1 次投递 | 「是否出现 `OPTIONS`」+ 版本号 | `EX-Q-12`、`EX-G-09` |
| U-06 | 失败用例组 | 401/403/408/413/415/429/431/400/500/3xx/网络/超时 各 1 次 | 12 行「场景/请求数/提示编号」 | `EX-A-06`、`EX-E-15`~`EX-E-39` |
| U-07 | 通道用例组 | 无通道、5 类非法端口、`file://` 页、重复点击 | 请求数（0/1）+ 提示编号 | `EX-A-05`、`EX-E-32`~`EX-E-34` |
| U-08 | 宿主冒烟替身 | 仓外程序（`EX-U-03`），`bootstrap()` + `take_payload()` | 端口、载荷字节数、sha256 | `EX-A-08` |
| U-09 | T-11 回归 | `cargo test -p sc-ingest --offline` | 通过数（应保持 84 例基线） | 证明 T-12 未影响 T-11 |
| U-10 | 端口占用核对（可选） | `lsof -nP -iTCP:<bound_port> -sTCP:LISTEN` | 监听行仅 `127.0.0.1:<port>` | `EX-A-09` |

> 本节**不声称**任何一项已通过。V-01…V-13 在 `apps/extension/` 落盘之前也无法执行（目录不存在）——这是「设计已完成、实现未开始」的正常状态。

### 2.6.3 不可验证项（必须在报告中显式标注）

| 项 | 为什么不可验证 | 标注方式 |
| --- | --- | --- |
| `EX-A-08` 的 sha256 10/10 | 缺宿主替身 + 缺 GUI 浏览器 | 记「未成立（缺替身/缺浏览器）」，不降判据 |
| LNA / 本地网络访问策略 | 需真实 Chromium 版本 + 用户同意 | 记「未实测」，附版本号 |
| `manifest.key` → ID 的一致性 | 需真实装载 | 记「推导值 X，待装载核对」 |
| `.mjs` 在门禁中的可见性 | `SOURCE_SUFFIXES` 不含 `.mjs` | 记「测试文件不受门禁覆盖」（`EX-U-02`） |

## 2.7 风险与回滚

### 2.7.1 风险表

| 编号 | 风险 | 触发条件 | 影响 | 缓解/设计处置 |
| --- | --- | --- | --- | --- |
| **R-01** | 一次性 token 导致「每收一页都要重新粘一次」 | `EX-E-32` + `EX-D-11` 的必然结果 | 10 页冒烟要填 10 次；用户可能误以为扩展坏了 | ① `README.md` 明写「一次 token 一次收录」；② `N-02` 文案指向「重新获取」而非「重试」；③ 单元测试不依赖 token |
| **R-02** | SW 在 `fetch` 期间被浏览器回收，投递中断 | MV3 SW 空闲超时（约 30 s）；`sendMessage` 的异步响应会把 SW 保活，但保活边界随版本变化 | 用户看到 `N-12`/`N-02`，但服务端可能已收到 202 | ① 12 s 本地超时 < SW 空闲阈值；② 请求计数仍为 1；③ 结果以服务端 `received_count` 为准（`spec` §6.5.3-2） |
| **R-03** | `storage.session` 在 SW 重启后**可用**，但扩展重载/浏览器重启即清 | 每次修改代码重载扩展 | 通道丢失 → `N-01` | ① 文案区分「未连接」；② 不尝试恢复（无持久层）；③ `EX-E-30` 明确禁止 `storage.local` 兜底 |
| **R-04** | 本地网络访问（LNA）策略弹窗或拦截 | 新版本 Chromium 对「扩展 → `127.0.0.1`」收紧 | 投递失败/首次需授权 | ① `EX-Q-12`=A 两版实测；② 证据表单列版本与结果；③ 若拦截则回 `EX-U-05` |
| **R-05** | `manifest.key` 泄露 | 私钥被提交 / 公钥被误认为机密 | 私钥泄露 → 他人可冒用 ID 发布；公钥泄露**无影响** | ① 仓内**只放公钥**；② 私钥由用户 `openssl` 本地生成且**不入仓**；③ `grep -rn "PRIVATE KEY" apps/extension` 必须为 0（纳入 U-02 检查） |
| **R-06** | 200 行上限被突破 | 错误处理分支膨胀 | `EX-A-12` 红 | ① 预算 182 行、余量 18；② 提示文案表放 `design.md` 而非代码；③ 若超限，先删 `README` 之外的注释冗余，不得删功能 |
| **R-07** | `data:` 全清空与 spec「超大」措辞不一致 | `EX-E-17` 写「超大」，`EX-Q-05` 写「置空串」 | 实现与文字张力，不构成功能错误 | ① 取「全清空」（`EX-D-13`）；② 登记 `EX-U-04` 待用户确认；③ 单测覆盖「小 `data:` 也被清空」 |
| **R-08** | popup 关闭导致结果无人接收 | 用户在 `sending` 期间点别处关闭弹窗 | 请求已发出，但用户看不到 `N-00`/`N-xx` | ① 最小实现：不补（用户重开 popup 见 `idle`）；② 可选增强：SW 把终态写 `storage.session` 的另一键（不含 token/正文），登记 `EX-U-08` |
| **R-09** | 序列化差异被误判为「解析器回归」 | `outerHTML` 不含 `<!DOCTYPE>`、属性顺序/引号归一 | 字节 sha256 必然不等 | ① 判据只认**块序列 sha256**（§2.5.6）；② 差异页必须定位到节点路径，不得归因解析器（`spec` §6.6.3-3） |
| **R-10** | 门禁例外被过度放宽 | 把 L5 整层放行 | `ui/bridge`/`fixtures/web/x.js` 也变绿，掩盖真实越界 | ① 三重判定（`EX-D-22`）；② 4 条正向用例 + 4 条既有负向用例共同锁定 |
| **R-11** | `host_permissions` 写错 pattern | 误写 `http://127.0.0.1:*/*` | 清单报错 → 扩展无法装载 | ① `EX-D-04` 明确「端口被 match pattern 忽略」；② V-01 只校验 JSON 合法，装载由 U-02 兜底 |

### 2.7.2 回滚

| 场景 | 回滚动作 | 验证 | 不可逆项 |
| --- | --- | --- | --- |
| 设计被否决（本阶段） | 删 `docs/specs/sc_extension/design.md` | `ls docs/specs/sc_extension/` 只剩 `spec.md` | 无 |
| 实现阶段放弃 | ① 删 `apps/extension/**`；② 还原 `scripts/` 4 处（§2.4.2）；③ 不动 `crates/**`（本任务从未改） | `python3 -B scripts/check_repo_hygiene.py` 回到 `violations=0 hits=0`；`cargo test -p sc-ingest` 仍 84 例 | 已执行过的真实投递会消耗 token（一次性，无法回滚），但不落库、不入队 |
| 门禁改动引起副作用 | `git restore --source=<前一提交> -- scripts/check_repo_hygiene.py scripts/scverify/contracts.py scripts/tests/test_repo_hygiene.py` | 既有负向用例仍绿 | 无 |
| `manifest.key` 需更换 | 重新生成密钥对 → 更新 `key` → ID 变化 → 重新注入 `origin_allowlist` | 装载后 ID 与推导值一致 | 旧 ID 的白名单失效（旧 ID 永不再用） |

## 2.8 未决问题（`EX-U-01…EX-U-09`，需用户裁决）

> 这些是**设计阶段发现的张力**，不是对已定稿 `EX-Q` 的翻案。每条给选项、推荐与影响面。

| 编号 | 张力 | 选项 | 推荐 | 影响 |
| --- | --- | --- | --- | --- |
| **EX-U-01** | `development.md` §1.1 的「≤ 200 行」是「JS 源文件」还是「全部文件」？ | **A** 按 `EX-G-06` 已登记口径：JS 源文件合计 ≤ 200（预算 182）；**B** 全部文件 ≤ 200（实测下界 ≈ 215–227，不可行）；**C** 不设上限（违反 `EX-E-44`） | **A**（`spec` v0.2 已登记，且唯一可行） | `EX-D-25`、`EX-A-12` |
| **EX-U-02** | `apps/extension/test/*.test.mjs` 是否计入 200 行与 I-3？ | **A** 不计入 200 行、也不计入 I-3b（现状：`SOURCE_SUFFIXES` 不含 `.mjs`），缺口登记；**B** 计入 I-3b（需在 `check_repo_hygiene.py:28` 的 `SOURCE_SUFFIXES` 加 `.mjs`，并把 M 从 4 变 5+N）；**C** 把测试写成 `.js`（会被计入 200 行，挤压实现余量） | **A**（测试属工程资产，不是产品源；且改 `SOURCE_SUFFIXES` 会牵动 I-3 历史基线） | `EX-A-12`、`EX-A-11`、`EX-E-43` |
| **EX-U-03** | RT-01 的宿主冒烟替身从哪来？`crates/sc-ingest` 无 `examples/`、无 `bin`，而 `crates/**` 禁改 | **A** 用户在**仓库外**建临时 crate（`cargo new --bin /tmp/sc-smoke`，`sc-ingest = { path = "<repo>/crates/sc-ingest" }`），不入仓；**B** 新增 `crates/sc-ingest/examples/read_payload.rs`（越界，需用户批准并另立任务）；**C** 不接替身，`EX-A-08` 只取「202 + 字节数」（等于降低判据，`spec` §8.3-5 明令禁止） | **A**（唯一不越界且不降判据的路径） | `EX-A-08`、`EX-G-01` |
| **EX-U-04** | `data:` URI 是「超大才清空」还是「一律清空」？ | **A** 一律清空（无阈值，确定性最高）；**B** 阈值 4,096 字符；**C** 阈值 16,384 字符；**D** 不处理、只靠 5 MiB 预检 | **A**（`EX-E-17` 的主语是「不得删除节点」，清空属性值不触碰该约束；且阈值需额外验证） | `EX-E-17`、`EX-E-25`、`EX-G-07` |
| **EX-U-05** | 若实测发现扩展请求**触发 `OPTIONS`**（T-11 返回 405），怎么办？ | **A** 回表追加方案，由 T-11 支持 `OPTIONS`（改 T-11 契约，需另立裁决）；**B** 扩展改为「简单请求」（去掉自定义头 → 但 token 无处可放，违反 `EX-E-23`）；**C** 声明不支持该浏览器版本，`EX-A-08` 记「未成立」并在 `EX-G-09` 追加实测结论 | **C**（T-12 无权改 T-11；B 直接违反凭据头契约）；若用户愿意改 T-11 则 **A** | `EX-G-09`、`EX-A-08`、`EX-E-23` |
| **EX-U-06** | `manifest.key`（公钥）是否入仓？ | **A** 入仓（公钥非机密，ID 可复现）；**B** 不入仓，验收时由用户临时注入（每次装载都要改文件，ID 不可复现） | **A**；同时用 V-13/`grep "PRIVATE KEY"` 保证私钥不入仓 | `EX-E-20`、`EX-G-02`、R-05 |
| **EX-U-07** | `popup.css` 单列还是内联？ | **A** 不建文件，样式内联在 `popup.html` 的 `<style>`（MV3 默认 CSP 不限制 `style-src`）；**B** 单列 `popup.css`（多一文件、多一条 L5 例外的 `.css` 项） | **A**（少一个文件、少一条例外，且不碰 CSP） | `EX-D-07`、`EX-D-25`、附录 B-2 |
| **EX-U-08** | popup 在 `sending` 期间被关闭 → 用户看不到结果，是否补「终态回写」？ | **A** 不补（最小实现，重开 popup 见 `idle`）；**B** SW 把终态写入 `storage.session` 的另一键（不含 token/正文），popup 打开时读取一次并清除 | **A**（T-12 目标是「跑通 RT-01」，回写增加状态面与新键，收益仅在异常操作下可见）；若用户重视可用性则 **B** | R-08、`EX-E-35` |
| **EX-U-09** | `workspace_skeleton/spec.md:559` 的 A10 `I-3` 口径是否由 T-12 回写上游？ | **A** 不回写（上游台账保持 T-06 基线，T-12 只在证据中登记 `I-3b`）；**B** 由 T-12 执行时在 `spec.md` 补一句「T-12 后 I-3 拆为 I-3/I-3b，`non_rust_sources=20`」 | **A**（`spec` §12 与隔离声明禁止 T-12 改上游；若需一致，应由 T-06 的维护者一次性修订） | 附录 B-4、`EX-A-11` |

## 2.9 落盘自检与不动清单

| 核对项 | 方法 | 结果（本轮） |
| --- | --- | --- |
| 目标文件唯一 | `ls docs/specs/sc_extension/` | 本轮**只写** `design.md`（v0.1，新建）；`spec.md` 未改动 |
| 上游文件未改 | 只读 `spec.md`、`workspace_skeleton/{spec,design}.md`、`sc_ingest/{spec,design,report}.md`、`sc_parser/{spec,report}.md`、`docs/{architecture,development,todo}.md`、`scripts/**` | 未写入 |
| 未写代码 | 未创建/修改 `apps/**`、`crates/**`、`Cargo.toml`、`scripts/**`、`justfile`、`.github/**` | 成立 |
| 未改脚本 | 门禁改造只在 §2.4 描述「文件/函数/行号/改法/回滚」 | 成立（`git status` 只有 `docs/specs/sc_extension/` 为未跟踪） |
| 未生成 `tasks.md` | `ls docs/specs/sc_extension/` | 只有 `spec.md` + `design.md` |
| 未运行构建/测试 | 只执行 `ls`/`wc`/`sed`/`grep`/`find`/`du`/`python3 - <<PY`（仅改写本文件） | 未执行 `cargo`/`node`/浏览器 |
| 未声称用例通过 | 全文检索「已通过/已验证」 | 仅出现在「未验证/不得写成已验证」语境 |
| 编号自洽 | `EX-D-01…EX-D-25` 连续 25 条；`EX-U-01…EX-U-09` 连续 9 条 | 成立（见 §2.1.0 与 §2.8） |
| 行号引用可复核 | 全部引用均在只读核对时实测（`contracts.py` 739/772-784/785-792/793/808-818；`check_repo_hygiene.py` 28/36/50-52/63/65-82/175-186；`scan.py` 61/68-70） | 成立 |
| 术语统一 | 全文用「扩展」；`data:`/`manifest.key`/`storage.session` 保持原文形态 | 成立 |
| 与 `spec` 的对应 | 每条 `EX-D` 均标注「影响 EX-E」；44 条 `EX-E` 全部有落点（A 组→01-07，B→08-19，C→20-28，D→29-34，E→35-39，RT-01→40-43，F→44） | 成立 |

**本轮不动清单**：`docs/specs/sc_extension/spec.md`、`docs/specs/workspace_skeleton/**`、`docs/specs/sc_ingest/**`、`docs/specs/sc_parser/**`、`docs/specs/sc_parser_docs/**`、`docs/specs/sc_core_domain/**`、`docs/specs/sc_store/**`、`docs/todo.md`、`docs/architecture.md`、`docs/development.md`、`docs/user-guide.md`、`scripts/**`、`apps/**`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`.github/**`、`fixtures/**`。
