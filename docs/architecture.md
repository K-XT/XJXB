# 架构设计 · 星际学伴

> 版本 v1.0 ｜ 状态：生效 ｜ 更新 2026-11-16 ｜ 关联：[project-overview.md](./project-overview.md)（F1–F9）· [development.md](./development.md)（构建与测试）
>
> **本文档只回答「系统怎么搭、数据怎么流、为什么这么选」。** 需求见总览，视觉见 design.md，操作见 user-guide.md。

> **v0.3.0 实现校准（2026-12-06）**：当前桌面 UI 是 Tauri v2 + 原生 HTML/CSS/JavaScript，不是 Leptos/WASM。WorkBuddy 通过独立本地 `workbuddy-broker` 接入；图片与扫描 PDF 由 Windows `Data.Pdf` + `Media.Ocr` 在本机处理。本文后续的隐藏 WebView SDK 云桥属于历史/后续方案，不是 v0.3.0 的实际依赖。

---

## 1. 架构总纲

三条约束推导出唯一的形态：

1. v0.2.0 的可用模型通道是 OpenAI 兼容 API；WorkBuddy SDK 仍保留为后续可选通道。
2. 在线模型只提供生成能力 → 解析、索引、Agent 循环仍落在客户端。
3. 业务语言必须是 **Rust**。

结论：**Rust 承载全部业务逻辑**。在线模型调用集中在 `apps/desktop/src/llm.rs`，密钥存系统凭据库；隐藏 WebView 云桥保留给未来 WorkBuddy SDK。

```
┌───────────────────────────────────────────────────────────┐
│  Tauri v2 进程（Rust）                                      │
│                                                           │
│  ┌─────────────┐   ┌──────────────┐   ┌────────────────┐  │
│  │ 主窗口 UI    │   │ Agent 运行时  │   │ 本地接收服务     │  │
│  │ Leptos/WASM │◄──┤ sc-agent     │   │ axum :127.0.0.1│  │
│  └─────────────┘   └──────┬───────┘   └───────┬────────┘  │
│                           │                    ▲           │
│                    ┌──────▼───────┐            │ 插件投递    │
│                    │ 工具层 sc-tools│           │           │
│                    └──────┬───────┘            │           │
│         ┌─────────────────┼──────────────┐     │           │
│    ┌────▼────┐      ┌─────▼─────┐   ┌────▼─────┐           │
│    │sc-parser│      │ sc-index  │   │ sc-store │           │
│    └─────────┘      └───────────┘   └────┬─────┘           │
│                                           │ IPC           │
│                              ┌────────────▼───────────┐    │
│                              │ 隐藏 WebView（桥）       │    │
│                              │ 加载已发布域名 + SDK     │    │
│                              └────────────┬───────────┘    │
└───────────────────────────────────────────┼───────────────┘
                                            │ HTTPS
                                ┌───────────▼───────────┐
                                │ WorkBuddy 云服务        │
                                │ LLM · DB · Storage     │
                                └───────────────────────┘
```

## 2. 组件职责（A1–A9）

| ID | 组件 | crate / 位置 | 职责 | 明确不做 |
| --- | --- | --- | --- | --- |
| **A1** | 宿主层 | `apps/desktop` `apps/mobile` `apps/extension` `sc-ingest` | 窗口、生命周期、托盘、系统集成、Share Extension、本地接收服务 | 不含业务规则 |
| **A2** | 云桥 | `ui/bridge/bridge.js` | 唯一持有 SDK 的实例；暴露 llm/db/storage/auth 四个窄接口 | 不做业务判断、不做重试策略（由 Rust 决定） |
| **A3** | 模型网关 | `sc-gateway` | 能力路由（按 `supportsToolCall` 等）、流式聚合、重试、积分记账、错误码映射 | 不做 prompt 构造 |
| **A4** | Agent 运行时 | `sc-agent` | 计划生成、工具循环、上下文预算、检查点、HITL 挂起 | 不含具体工具实现 |
| **A5** | 工具层 | `sc-tools` | 15 个工具的 schema 与实现，副作用与幂等声明 | 不直连云服务（必须经 A3/A9） |
| **A6** | 解析层 | `sc-parser` | 正文抽取、PDF/DOCX/MD 解析、图片预处理 | 不调用模型 |
| **A7** | 领域核心 | `sc-core` | 实体、树操作、FSRS、错误类型、ID 规则 | 无任何 IO |
| **A8** | 检索索引 | `sc-index` | 中文分词、术语归一、倒排召回、相似度 | 不持久化（启动时重建） |
| **A9** | 存储访问 | `sc-store` | 云表读写封装、本地 `redb` 缓存、积分账本 | 不写业务 SQL |

**依赖方向**：A1 → A4 → A5 → {A6, A7, A8, A9}；A3 被 A5 使用；A2 只被 A3/A9 通过 IPC 调用。`sc-core` 不依赖任何其他 crate，保证可单测。

## 3. 关键架构决策（ADR）

### ADR-01：Agent 运行时放客户端，不做服务端

- **背景**：云服务无计算能力。
- **决策**：运行时、工具、索引全在本地进程。
- **代价**：任务依赖客户端在线；关闭应用会暂停。
- **缓解**：`agent_checkpoint` 落云表，重启续跑；UI 明确显示"任务已暂停"。
- **替代方案**：自建 Worker（违背"无自建后端"的空间，且引入运维成本）——暂不采用。

### ADR-02：云 SDK 放进隐藏 WebView，而不是在 Rust 里重写 HTTP

- **背景**：SDK 是 JS；服务端按 Origin 校验 `publishableKey`；官方明确禁止手拼 `/.cloud/llm/*` 路径。
- **决策**：启动时创建一个不可见窗口，`WebviewUrl::External(发布域名)`，在里面跑 `bridge.js`。Rust 与它用 Tauri IPC 通信。
- **需要配置**：Tauri v2 默认禁止远程页面使用 IPC，必须在 `capabilities` 里为该域名声明 `remote.urls`；同时在窗口上禁用导航、禁用 devtools、限定 `webviewUrl` 白名单。
- **代价**：多一个 WebView 进程（约 60–90MB）；应用启动需网络。
- **替代方案**：本地起 HTTP 代理转发 —— 会被 Origin 校验拒绝；改 SDK 实现 —— 违反官方约束。均不可行。

### ADR-03：不做图数据库，邻接表 + 内存树

- **决策**：`node` 表存 `parent_id` + 冗余 `path` 字符串；加载全树到内存。
- **理由**：个人知识树规模 10³–10⁴ 节点，全量加载 < 20ms，递归查询反而是负担。
- **触发升级**：节点 > 5 万且首屏 > 300ms。

### ADR-04：去重用「倒排召回 + 模型判定」，不用向量

- **背景**：云服务只暴露 chat 通道，**没有 embedding 端点**。
- **决策**：术语归一（`canonical` + `aliases` + `tags`）→ 内存倒排取 top-20 → 一次模型调用做三分类。
- **理由**：单次判定 20 条，上下文与积分都可控；召回率在万级库内足够。
- **触发升级**：若云服务开放 embedding，`kp_match` 换向量召回，倒排降级为兜底。

### ADR-05：UI 用 Leptos（Rust → WASM），不引入 Node 工具链

- **决策**：Leptos CSR + 手写 CSS（设计 token 落为 CSS 变量）+ Trunk 构建。
- **理由**：保持"业务语言为 Rust"；避免 Node/pnpm 双工具链。
- **代价**：生态比 React 小，图谱需自绘。
- **替代**：若 WASM 体积或调试体验成为瓶颈，允许降级为"静态 HTML + 最小 JS"，但需在 todo.md 记录例外。

### ADR-06：插件不碰云服务，只做投递

- **决策**：MV3 content script 提取 `outerHTML` → POST 到 `http://127.0.0.1:<port>/ingest`（带一次性 token）。
- **理由**：扩展 Origin 是 `chrome-extension://`，必然被云服务拒绝；把解析与模型调用留给主进程，插件保持"哑"。
- **安全**：端口随机、token 每次启动生成、只监听 127.0.0.1、校验 `Content-Type` 与来源。

### ADR-07：桌面验收版采用静态表现层

- **背景**：当前仓库尚未落地 Leptos/WASM UI；本次目标是尽快交付可运行的桌面端供人机验收。
- **决策**：`apps/desktop` 使用 Tauri v2 宿主，UI 暂为静态 HTML/CSS 与只负责 IPC 和渲染的薄 JavaScript 层。解析、知识点抽取、持久化、复习排期与 Agent 状态机仍全部在 Rust 侧执行。
- **理由**：避免在工具链尚未就绪时引入第二套构建体系，同时先验证宿主、解析、数据流与核心交互是否成立。
- **边界**：JavaScript 不实现业务规则，不直接读写业务文件，不调用模型。后续 UI 正式实现仍按 ADR-05 迁移到 Leptos。
- **迁移条件**：Leptos 构建链与 WASM 开发体验可用后，以相同的 Tauri command 契约替换表现层，Rust 数据接口不需要重写。

### ADR-08：测试样本不进入桌面发布体

- **背景**：桌面验收初期曾把框架样本和网页样本编译进应用，导致发布二进制携带测试内容，也模糊了真实空态。
- **决策**：发布版默认只创建“我的知识”根节点，不包含 `fixtures/`。演示模式必须同时启用 `demo-fixtures` 特性并显式传入 `--demo-dir`，运行时从外部目录读取样本。
- **理由**：测试样本的生命周期应与产品发布解耦；同时可以真实验证首次使用、空态和用户数据持久化。
- **边界**：浏览器采集、文件导入、知识树与 Agent 仍是正式能力，不属于演示样本。用户数据保存在应用数据目录，不受仓库样本改动影响。

## 4. 数据流

### 4.1 一次采集的完整链路（F1 → F5）

```mermaid
sequenceDiagram
    participant U as 用户
    participant X as 插件/App
    participant I as axum 接收
    participant G as Agent 运行时
    participant B as 云桥
    participant C as 云服务
    U->>X: 分享 / 点击收录
    X->>I: POST /ingest (url, html, token)
    I->>G: 入队 IngestJob
    G->>B: storage.put(原文)
    B->>C: 上传
    G->>G: sc-parser 抽取正文
    G->>B: llm.chat(知识点抽取)
    B->>C: stream
    C-->>B: chunk / tool_calls
    B-->>G: 结构化结果
    G->>G: sc-index 召回候选 → 二次判定
    G->>B: 写 kp / kp_source
    G->>G: 计算挂载位置
    G-->>U: 卡片式确认（合并/新节点）
```

关键约束：**Agent 不直接写库**。每一步都经由工具，工具有 schema、幂等键和副作用声明，才谈得上回放与撤销。

### 4.2 Agent 执行循环（F9）

```mermaid
stateDiagram-v2
    [*] --> planning
    planning --> executing: 计划落库
    executing --> executing: 工具返回，喂回上下文
    executing --> reflecting: 每 3 步 / 连续失败 2 次
    reflecting --> planning: 重规划
    reflecting --> executing: 继续
    executing --> awaiting_user: 命中需确认工具
    awaiting_user --> executing: 用户确认
    awaiting_user --> cancelled: 用户拒绝
    executing --> done: 目标达成
    executing --> failed: 步数或积分耗尽
    done --> [*]
    failed --> [*]
    cancelled --> [*]
```

一次 `create()` = 一次模型回合。工具结果以 `role: "tool"` 回灌后再次调用，`conversationId` 全程不变；历史在本地维护并每轮显式回放（云服务不保存会话）。

### 4.3 数据模型

```mermaid
erDiagram
    source ||--o{ kp_source : "被引用"
    kp ||--o{ kp_source : "来源于"
    kp ||--o{ kp_node : "挂载于"
    node ||--o{ kp_node : "承载"
    node ||--o{ node : "父子"
    framework ||--o{ node : "定义"
    kp ||--o{ edge : "前置/关联"
    agent_run ||--o{ agent_step : "包含"
    agent_run ||--o{ agent_checkpoint : "检查点"
    kp ||--o{ review_card : "复习状态"
    kp ||--o{ quiz_item : "题目"
```

字段级定义见 `sc-core/src/model.rs`（Rust 类型即文档），此处只列关系。三张必须存在的表：`kp_source`（回溯与版权）、`decision_log`（可解释）、`credit_ledger`（配额闸门）。

## 5. 云桥协议（A2）

### 5.1 接口面

| 方法 | 参数 | 返回 | 说明 |
| --- | --- | --- | --- |
| `llm.models` | — | `ModelInfo[]` | 启动时拉一次并缓存，含能力位 |
| `llm.chat` | `{model, messages, tools?, responseFormat?, stream}` | 流式 `Delta` 事件 | 内部强制 `stream: true` |
| `llm.abort` | `{callId}` | — | 透传 `AbortController` |
| `db.select/insert/update/delete` | 表名 + 条件 | 行数组 / 影响行数 | 走 SDK 的 database 模块 |
| `storage.put/getUrl` | 路径 + 字节 / 键 | `key` / 签名 URL | 大文件不经 IPC 二次搬运时用 URL |
| `auth.session` | — | `{userId}` 或 `null` | 未登录时工具层拒绝写操作 |

### 5.2 Rust ↔ JS 通信

- Rust → JS：`app.emit_to("bridge", "sb:rpc", { id, method, params })`
- JS → Rust：`invoke("sb_rpc_chunk", { id, delta })`（流式）/ `invoke("sb_rpc_reply", { id, ok, result })`
- 超时：普通调用 30s；流式以 **空闲超时 60s** 判定（有 chunk 就续命），总时长上限 5min。
- 并发：同一 `run_id` 内**单飞**，避免多路 SSE 抢积分。
- 限流：全局并发 ≤ 2，超出排队。

### 5.3 错误映射

云错误 `error.code` 前缀 → Rust `GatewayError`：

| 云 code 前缀 | Rust 变体 | 是否重试 | UI 表现 |
| --- | --- | --- | --- |
| `request_` | `BadRequest` | 否 | 提示"请求参数不合法"，记录 requestId |
| `auth_` | `BridgeDenied` | 否 | 提示"连接异常，请重新登录或检查网络"，**不引导用户改密码** |
| `quota_` | `QuotaExhausted` / `RateLimited { retry_after }` | 仅 `retryAfterMs` 存在时退避重试 1 次 | 转只读模式并提示充值 |
| `gateway_` / `model_` | `Upstream` | 是（指数退避，最多 2 次） | "重新生成"按钮 |
| `internal_` | `Internal { request_id }` | 否 | 展示 requestId |

## 6. 上下文预算

`maxInputTokens` 是硬顶。运行时按五分区分配，超限时**先压缩工具观察，再裁检索片段，永不裁 system**：

| 分区 | 预算占比 | 压缩方式 |
| --- | --- | --- |
| system | 8% | 不压缩，逐字稳定以命中前缀缓存 |
| 任务简报 | 8% | 滚动替换（不是追加） |
| 工具观察 | 55% | 超限时用低成本模型压成结构化摘要，原文留 Storage |
| 检索片段 | 25% | 按相关度截断，保留节点 ID |
| 输出预留 | 4% | `max_tokens` |

**禁止截断 JSON**：截断会导致模型幻觉式补全，宁可整段丢弃并在下一轮重新取。

## 7. 状态与持久化

| 数据 | 位置 | 理由 |
| --- | --- | --- |
| 业务实体（kp/node/edge…） | 云 Database | 跨端一致，无需自建备份 |
| 原文与文件 | 云 Storage | 大对象，按需取签名 URL |
| 运行轨迹（run/step/checkpoint） | 云 Database | 崩溃恢复与回放 |
| 倒排索引 | 内存（启动重建） | 避免维护两份真相 |
| 模型能力表 | 本地 `redb` | 冷启动免网络抖动 |
| 最近 N 条渲染数据 | 本地 `redb` | 离线可读 |

## 8. 失败模式与对策

| 失败 | 表现 | 对策 |
| --- | --- | --- |
| 桥接窗口加载失败（离线/域名变更） | 所有模型调用不可用 | 启动自检 → 明确错误页 + 重试按钮；不可静默降级为"假数据" |
| SSE 中断（缺 `[DONE]`） | 生成到一半停了 | 保留已渲染文本，落库半成品，提供续写 |
| 工具循环打转 | 步数飙升、积分异常 | 同工具同参数二次调用即中断，转 reflect |
| 积分中途耗尽 | 任务停在半路 | 每步前预检余额；不足则挂起并提示，不吞掉已完成部分 |
| 合并误判 | 用户数据被错并 | `kp_resolve` 强制确认 + 可撤销（保留合并前快照 7 天） |
| 云表写入冲突 | 多端同时改同一节点 | 乐观锁（`updated_at` + 版本号），冲突时以后写者为准并记录 |

## 9. 必须先验证的假设（M0 门槛）

按顺序验证，任一失败则本文档需要修订：

| # | 假设 | 失败后的影响 |
| --- | --- | --- |
| 1 | Tauri 远程 WebView 能加载发布域名并正常使用 SDK（含 `capabilities.remote.urls` 配置） | ADR-02 失效，需回到"纯 Web 版 + 插件只投递" |
| 2 | `models.list()` 中至少一个模型 `supportsToolCall === true` | F9 退化为单步调用 + 本地编排 |
| 3 | 3 轮工具调用的积分消耗在可接受区间 | 需压缩上下文、减少轮次，可能砍 F6 |
| 4 | `response_format: json_object` 成功率 ≥ 95% | 需加客户端修复层（括号补全 + 重试） |
| 5 | Cloud Database 支持条件 + 排序 + 分页 | 退化为全量拉取 + 内存筛选（个人库可承受） |

## 10. 演进而非预建

### ADR-09：v0.2.0 内置模型通道

- 背景：WorkBuddy SDK 尚未配置，桌面 Agent 只有本地演示策略。
- 决策：增加 OpenAI 兼容 `/chat/completions` 通道，支持单 Agent 和多 Agent 汇总。
- 安全：Base URL 必须为 HTTPS；API Key 只进系统凭据库；日志与截图不得包含凭据。
- 回退：未配置 Key 时自动使用本地 Agent，并明确提示能力限制。

明确**现在不做**、留了钩子的事：

- embedding 检索（`kp_match` 已抽象为 trait，可替换实现）
- 服务端 Worker（`sc-agent` 与宿主解耦，可移入独立进程）
- 多租户（当前所有表无 `tenant_id`，V2 再加）
- 向量库 / 图数据库（触发条件见 ADR-03/04）
