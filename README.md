# 星际学伴 · Stellar Companion

星际学伴是一个以 Agent 为核心的私人知识管家。它把网页、文档、截图等分散内容解析为可追溯的知识点，整理进个人知识树，并通过缺口扫描、复习排程和导出形成可持续使用的知识体系。

当前仓库已经具备可运行的 Windows 桌面端、本地文件与浏览器采集、知识树编辑、知识点管理、FSRS-5 复习、缺口扫描和导出能力。WorkBuddy 账号通道通过独立的 OAuth Broker 接入，可创建和查询云端任务、使用兑换码发放积分；公开 API 不提供实时余额，因此界面不会伪造积分数字。

## v0.3.0 学习闭环能力

- Nexus 知识胶囊：支持 `nexus.knowledge-capsule.v1` 导入与导出，单文件最多 500 条、50 MB。
- JSON 知识导入：保留 JSON 原文，同时转换为 Markdown 进入解析、知识点提取和知识树。
- Windows 本地 OCR：支持 PNG/JPG/WebP/GIF 图片与扫描 PDF，保留页码、文本块、bbox、阅读顺序和原始页面；OCR 不伪造置信度，未提供置信度时强制人工校对。单份 PDF 最多处理 100 页，按 220 DPI 渲染，长边上限 2400 像素；超出即返回 `ocr.resource_limit`，不静默截断。OCR 引擎仅在 Windows 可用，其他平台返回 `ocr.engine_unavailable`。
- 可信候选合同：名称、独立定义、类型、依据和原文定位统一校验；题号、填空、截断句、标题复读和无法定位依据不会成为高质量候选。质量分为 `high` / `needs_review` / `low` 三档，只有 `high`（及历史标记 `verified`）可进入自动勾选；OCR 区域未人工校对时分数被压到 59 以下。
- 知识修订闭环：知识点可编辑、标错、拆分、合并、恢复历史版本；修订随同一次事务快照提交。
- 收件箱状态：查看收件箱与导入资料分开；记录 OCR、候选质量、解析状态、失败页和重复文件哈希。
- 学习决策首页：优先展示到期复习、待整理资料、OCR 待校对、低质量候选和结构缺口。
- 统一模型健康：工作台、设置、预览和状态面板使用同一健康状态（`model_health`），区分 `unconfigured`、`ready`、`authenticated_unavailable` 和 `invalid` 四种。
- WorkBuddy 持久登录：Broker 会话使用 Windows DPAPI 加密保存，客户端或 Broker 重启后自动恢复。
- 内置在线 Agent：通过 OpenAI 兼容 `/chat/completions` 接口直接调用在线模型，不需要打开 Codex、WorkBuddy 或其他 Agent 软件。
- 对话风格问卷：首次使用可用 12 道题生成表达偏好；可在设置中重测或手动选择 16 种类型，风格不覆盖事实、安全与写入确认。
- 自动路由：简单问题走单 Agent，复杂目标自动拆成多 Agent 计划；也可手动选择单 Agent、多 Agent 或本地模式。
- 多 Agent 协作：资料研究员、分析员、撰写员、审核员分别处理子任务，协调员最后汇总。
- 写操作隔离：整理收件箱固定使用本地流程，在线 Agent 只分析并提出建议。
- 凭据安全：API Key 保存到 Windows 系统凭据库，不写进桌面数据文件。
- WorkBuddy 账号：支持手机微信扫码登录或电脑浏览器登录；桌面端保存短期 Broker 会话号，Broker 加密保存可刷新会话。
- 无开放平台权限回退：使用 WorkBuddy 插件登录协议完成账号扫码接入，不需要 `client_id/client_secret`。
- WorkBuddy 统一模型通道：选择一个系统级模型，资料识别、资料分析和右侧 Agent 对话框全部使用同一模型。
- 外部兼容同步：可选写入 WorkBuddy、Codex、DeepSeek Harness 的全局知识标记；内部 Agent 不依赖该功能。

## 当前能力

### 桌面工作台

- Tauri v2 Windows 桌面应用。
- 三栏工作台：知识树、内容区、Agent 面板。
- 全局搜索、深浅色主题和响应式布局。
- 空态、加载态、局部错误提示和连接状态面板。

### 采集与解析

- 原生文件选择器，直接读取本地路径，避免大文件经 WebView IPC 数组传输。
- 支持 HTML、Markdown、TXT、PDF、DOCX、JSON、PNG、JPG、JPEG、WebP 和 GIF。
- 导入 JSON 与 Nexus `knowledge-capsule.v1` 知识胶囊；胶囊可拆成多份预览并保留原文。
- PDF 先走本地文本层解析，整份解析失败才整份回退 OCR；加密 PDF 直接报 `ocr.pdf_encrypted`。
- 浏览器 MV3 扩展投递当前网页，来源白名单固定为 `chrome-extension://kkehkpdlfdjmcihdcmneohiphhgpckhl`，缺失 Origin 的请求一律拒绝。
- 本地随机端口、一次性令牌（43 字符）与来源白名单；请求体上限 5 MB，超时 10 秒，并发 2。
- 解析结果先进入收件箱，不会自动写入知识树；导入确认时可选择「留在收件箱」或「确认并直接入库」。

> OCR 使用 Windows 本地语言包。手写体、复杂公式、图表语义和复杂表格不做可靠自动还原，无法确认的内容保留为待校对区域。

### 知识与知识树

- 知识树节点新建、重命名、删除、拖动移动和键盘导航。
- 从文件解析结果中勾选候选知识点并挂载到指定节点。
- 手动创建知识点，填写名称、定义、类型、难度、标签和依据。
- 编辑知识点、标记错误、拆分、合并、查看修订历史并恢复历史版本。
- 每个知识点保留来源、原文引用和本地挂载位置。
- 本地缺口扫描：显式缺失节点、无知识点的叶子节点及相关来源；报告包含缺口类型、相关知识点、依据、影响、下一步和扫描规则。Agent 的缺口意图固定路由到 `scan_gaps`，不会静默转成收件箱整理。
- 全局检索按字段加权：标准名 50、别名 30、标签 15、正文 5，默认启用规则表的同义词（ai→人工智能、ml→机器学习、nlp→自然语言处理）。

### 复习与导出

- `sc-core` 内置 FSRS-5 复习排程。
- 持久化稳定度、难度、复习次数、遗忘次数和到期时间。
- 三档复习评级：忘了、有点印象、很简单。
- Markdown 导出：保留标题层级、双链、标签、引用与来源。
- OCR 来源在 Markdown 中额外保留页码。
- OPML 导出：导出知识树结构，供大纲和思维导图工具使用。

### Agent 与云桥基础

- `sc-agent` 已实现七态状态机、计划校验、工具循环、确认挂起、上下文预算和轨迹守卫；在线单 Agent 已通过该状态机调用真实本地检索、知识树、收件箱和复习工具。
- 桌面端 Agent 支持本地策略与内置在线模型双通道。
- 复杂目标可拆解为多角色计划，并把每步结果和最终汇总回传 Agent 面板。
- `sc-gateway` 已具备模型能力选择、流式增量聚合、工具参数分片合并、错误码映射、重试策略和 Mock Gateway。
- 上下文五分区预算已接通：知识点、来源与收件箱进入 `Retrieval` 分区，工具观察进入 `ToolObservation` 分区，统一由 `sc-agent::context::compress()` 按配额截断；超预算会留下压缩记录，不再按硬编码条数静默丢弃。
- 反思已进入控制流：`Executing → Reflecting → Executing|Planning`，连续失败触发重新规划。
- Agent 单次模型调用上限 150 秒，严格小于 180 秒的状态机截止时间（编译期断言保证）。
- WorkBuddy 账号使用 Open API + OAuth Broker；云端任务流式 ACP 会话保留为后续接入点，代码中尚无 ACP 实现。
- 本地数据 schema 为 v6，主库为 SQLite（启用 WAL），并在库外保留最近 5 份 SHA-256 校验备份；读取失败时可进入损坏恢复模式，不会自动覆盖为空库。

## 架构

```text
apps/desktop          Tauri v2 桌面宿主与当前工作台（13 个源文件 + 原生 UI）
apps/extension        MV3 网页投递扩展
apps/workbuddy-broker WorkBuddy OAuth 换票与 API 转发（axum）
crates/sc-core        领域实体、ID、树校验、FSRS-5
crates/sc-parser      HTML / PDF / DOCX / Markdown / 图片预处理
crates/sc-index       中文分词、术语归一、倒排检索
crates/sc-gateway     模型能力、流式聚合、错误映射、Mock
crates/sc-store       SQLite 主库、redb 缓存、云表契约、积分账本
crates/sc-tools       解析、知识点、去重、知识树工具
crates/sc-agent       计划、状态机、工具循环、上下文预算
crates/sc-ingest      浏览器插件与本地分享接收服务
crates/sc-cli         无头调试和回归入口（parse / extract / gateway-check）
fixtures              语料、金标与回放样本
scripts               Python 仓库校验器（scverify）及其自证用例
docs                  产品、架构、设计、开发与规格文档
```

核心依赖方向（由 `docs/dependency-contract.md` 定义，`scripts/verify_deps.py` 强制校验，共 11 个成员、28 条允许边）：

```text
apps/desktop -> sc-agent -> sc-tools -> sc-parser / sc-core / sc-index / sc-store
                                 \-> sc-gateway
apps/extension -> sc-ingest
```

硬约束：`sc-core` 不依赖任何 workspace crate；`sc-agent` 不依赖 `sc-store`，只能经工具层访问存储；`workbuddy-broker` 不依赖任何业务 crate。新增或删除依赖边必须先改 `docs/dependency-contract.md`，新增外部依赖必须先登记 `scripts/scverify/contracts.py`。

业务规则使用 Rust 实现。在线 Agent 通过用户配置的 OpenAI 兼容接口直接调用模型；WorkBuddy 账号通道独立使用 OAuth Broker，二者不混用凭据。

## 环境要求

- Windows 10/11。OCR、DPAPI 会话加密和 NSIS 安装包都依赖 Windows，其他平台只能编译不能运行这些能力。
- WebView2 Runtime。
- Rust 1.90 以上（仓库 `rust-toolchain.toml` 使用 `stable`；工作区 `edition = "2024"`，当前锁定 Tauri 2.12.5）。
- Python 3.11 以上，用于 `scripts/` 下的仓库校验器（仅标准库，零第三方依赖）。
- Node.js，用于 `node --check apps/desktop/ui/app.js` 前端语法检查。
- 可选：`just`（任务入口）、`cargo-nextest`、`cargo-deny`（CI 门禁使用）。

检查环境：

```powershell
rustc --version
cargo --version
```

## 快速开始

### 启动发布工作台

```powershell
cargo run -p sc-desktop
```

首次启动只创建“我的知识”根节点，不包含任何测试夹具。

### 从外部样本启动演示模式

```powershell
cargo run -p sc-desktop --features demo-fixtures -- --demo-dir fixtures
```

或使用：

```powershell
just dev
```

演示样本在运行时从外部目录读取，并写入独立的 `desktop-data-demo.sqlite3`，不会编译进发布二进制，也不会覆盖普通工作台数据。

### 配置 WorkBuddy 账号通道

1. 在 WorkBuddy 开放平台创建“硬件接入”应用，配置 HTTPS 回调地址。
2. 按 [Broker 部署说明](apps/workbuddy-broker/README.md) 设置环境变量并启动 Broker。
3. 在桌面端“模型与 Agent 设置”中直接点击登录，应用会自动选择后台 Broker 并生成二维码。

扫码二维码直接编码 WorkBuddy 官方 OAuth 授权地址和随机 state，不包含 access
token 或 refresh token。手机授权完成后由桌面端自动领取会话；如果 WorkBuddy
手机授权页不可用，可切换到“使用电脑浏览器登录”。

授权等待在后台持续进行，关闭设置窗口不会取消扫码登录。二维码有效期为 10 分钟。

部署方可通过 `XJXB_WORKBUDDY_BROKER_URL`（或 `WORKBUDDY_BROKER_URL`，或编译期
同名环境变量）指定统一的服务地址；没有配置时，测试包会自动启动
`WorkBuddy服务端\workbuddy-broker.exe`，并依次回退查找与可执行文件同目录、
`WorkBuddy服务端\` 和 `resources\` 下的同名文件。普通用户不需要填写 Broker URL。

Broker 自身读取 `WORKBUDDY_BROKER_PORT`、`WORKBUDDY_BROKER_PUBLIC_URL`、
`WORKBUDDY_CLIENT_ID`、`WORKBUDDY_CLIENT_SECRET`，开发时可用
`WORKBUDDY_BROKER_SESSION_PATH` 覆盖加密会话文件路径。Broker 提供
`/health`、`/oauth/*`、`/api/qr/*`、`/api/session`、`/api/profile`、
`/api/models`、`/api/analyze`、`/api/chat`、`/api/knowledge-points`、
`/api/tasks`、`/api/tasks/{task_id}`、`/api/redemptions` 共 16 条路由。桌面端要求 Broker 版本为 3，
版本不兼容时模型健康状态标记为 `invalid` 并提示更新 Broker。

没有开放平台应用凭据时，程序自动使用 WorkBuddy 插件登录协议；取得开放平台
授权后则自动使用完整 Open API OAuth。两条路线的差异见
[WorkBuddy 插件登录回退](docs/workbuddy-plugin-auth.md)。

模型选择和上传资料分析说明见
[WorkBuddy 模型选择与资料分析](docs/workbuddy-model-analysis.md)。

OpenAI 兼容接口保留为 WorkBuddy 未连接时的备用通道，不会与 WorkBuddy 模型同时
承担同一系统默认任务。

`client_secret` 与 refresh token 只存在 Broker 服务端。公开 API 不支持实时积分余额查询；积分余额请在 WorkBuddy 官方账户查看，兑换码操作只负责向当前账号发放积分。

## 构建桌面端

```powershell
cargo build --release -p sc-desktop -p workbuddy-broker
```

或使用 `just build`。产物：

```text
target\release\sc-desktop.exe
target\release\workbuddy-broker.exe
```

Windows NSIS 安装包已启用，同时保留独立可执行文件。安装包输出到：

```text
target\release\bundle\nsis\
```

详细说明见 [apps/desktop/README.md](apps/desktop/README.md)。

## 浏览器扩展

1. 打开 `chrome://extensions`。
2. 开启开发者模式。
3. 选择“加载已解压的扩展程序”。
4. 选择 `apps/extension`。
5. 在桌面端“连接与运行状态”面板复制回环端口和一次性令牌。
6. 填入扩展并收录当前网页。

扩展只读取用户点击时的当前页面，不读取 Cookie，不调用模型。成功投递后令牌失效，需要在桌面端重新生成通道。

## 无头 CLI

```powershell
# 解析正文
cargo run -p sc-cli -- parse fixtures/web/tech_blog.html

# 写入文件
cargo run -p sc-cli -- parse fixtures/web/tech_blog.html --out target/parsed.md

# 查看候选知识点
cargo run -p sc-cli -- extract fixtures/web/tech_blog.html --trace

# 验证流式聚合、错误映射和 Mock Gateway
cargo run -p sc-cli -- gateway-check
```

更多说明见 [crates/sc-cli/README.md](crates/sc-cli/README.md)。

## 测试

```powershell
# 全工作区
cargo +stable test --workspace

# 桌面端
cargo +stable test -p sc-desktop

# 网关与 CLI
cargo +stable test -p sc-gateway
cargo +stable test -p sc-cli

# 格式与 lint
cargo +stable fmt --all -- --check
cargo +stable clippy -p sc-desktop --all-targets --no-deps -- -D warnings
cargo +stable test -p workbuddy-broker

# 前端语法
node --check apps/desktop/ui/app.js
```

`just` 提供等价入口：`just check`、`just test`、`just test-workspace`、`just build`、`just dev`。

仓库校验脚本（`just verify-all` 会依次执行）：

```powershell
# 校验器自证（47 个用例）
python -B -m unittest discover -s scripts/tests -t scripts

# 依赖方向：11 个成员、28 条允许边、直接外部依赖白名单
python -B scripts/verify_deps.py

# 仓库卫生与语言分层
python -B scripts/check_repo_hygiene.py

# CI 工作流文本契约
python -B scripts/check_ci_contract.py
```

`verify_deps.py` 会调用 `cargo metadata` 解析完整依赖图；`check_repo_hygiene.py`、`check_ci_contract.py` 和校验器自证不依赖 cargo，可独立运行。

E2E 接缝由 feature 隔离，生产构建恒不启用：

```powershell
# 生产档位断言（默认 feature）
cargo +stable test -p sc-desktop --test production_seams_ignored

# E2E 档位断言（需要显式开启 feature）
cargo +stable test -p sc-desktop --features e2e-seams --test e2e_seams
```

两个测试都通过 `sc-desktop --check-build-profile` 无头接缝读取构建档位，不初始化 Tauri、不创建窗口、不触碰用户数据。只有 `e2e-seams` 编译且 `SC_E2E=1` 时，导出路径替身（`SC_E2E_EXPORT_PATH`）、导出取消（`SC_E2E_EXPORT_CANCEL`）与应用目录覆盖（`SC_E2E_APP_ROOT`）才会生效。

## 数据与隐私

- 桌面数据保存在 Tauri 应用数据目录。
- 普通工作台与外部演示模式使用不同的数据文件。
- 原始测试夹具不会进入发布二进制。
- 模型接入后，原文与笔记仍只属于当前用户，不用于训练模型。
- 日志默认不打印 prompt 或正文全文。

## 已知边界

- 在线 Agent 需要网络和有效模型 API Key；未配置时自动退回本地策略。
- WorkBuddy ACP 流式结果尚未接入；当前支持任务创建、列表、详情和兑换码发放积分。
- WorkBuddy 公开 API 不提供实时积分余额、积分流水或按本地模型 Token 直接扣积分。
- 多模态取文尚未接入：OCR 只处理图片和扫描 PDF，不解析图表、公式或手写语义。
- PDF、图片导出、题目生成、音视频转写尚未实现。
- 移动端分享、云同步、代码签名和自动更新尚未完成；当前没有系统托盘。
- 混合 PDF 按整份粒度选择通道：原生文本层解析成功则不做 OCR，整份失败才整份回退 OCR；扫描页与文本页并存的逐页混合处理仍是待办。
- OCR 页级部分失败时成功页会保留，但「重新识别」会重跑整份资料，不支持只重跑失败页。
- 表格结构、公式、手写体不做可靠自动还原，保留为文本块和 bbox 供人工校对。
- 浏览器扩展仍需手动填入桌面端显示的端口与一次性令牌，每次成功投递后令牌失效。
- `sc-gateway` 的流式聚合、重试策略与错误码映射尚未接入桌面端；`llm.rs` 仍是 `stream: false` 的同步直连。
- `sc-store::cache` 的 redb 缓存只被 `sc-store::crud` 使用，桌面端不经过该层。
- `sc-store::ledger` 积分账本只有自测覆盖，桌面端不调用。

## 文档

- [项目总览](docs/project-overview.md)
- [架构设计](docs/architecture.md)
- [依赖契约](docs/dependency-contract.md) — `verify_deps.py` 的唯一允许依赖矩阵来源
- [视觉与交互规范](docs/design.md)
- [用户手册](docs/user-guide.md)
- [开发指南](docs/development.md)
- [任务清单](docs/todo.md)
- [AI 协作规则](docs/agent.md)
- [对话风格系统](docs/response-style.md)
- [本地存储与知识可信度](docs/storage-and-trust.md)
- [v0.3.0 实现报告](docs/v0.3.0-implementation-report.md)
- [v0.3.0 基线审计](docs/v0.3.0-baseline-audit.md)
- [v0.3.0 学习使用评审](docs/learning-usage-review-v0.3.0.md)
- [WorkBuddy 账号与积分接入方案](docs/workbuddy-credit-integration.md)
- [WorkBuddy Open API 公开资料汇总](docs/workbuddy-openapi-findings.md)
- [WorkBuddy 插件登录回退](docs/workbuddy-plugin-auth.md)
- [WorkBuddy 模型选择与资料分析](docs/workbuddy-model-analysis.md)
- [WorkBuddy OAuth Broker 部署说明](apps/workbuddy-broker/README.md)
- [桌面端说明](apps/desktop/README.md) · [扩展说明](apps/extension/README.md) · [CLI 说明](crates/sc-cli/README.md)
- [变更记录](CHANGELOG.md)

## 许可证

MIT
