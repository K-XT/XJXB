# 星际学伴 · Stellar Companion

星际学伴是一个以 Agent 为核心的私人知识管家。它把网页、文档、截图等分散内容解析为可追溯的知识点，整理进个人知识树，并通过缺口扫描、复习排程和导出形成可持续使用的知识体系。

当前仓库已经具备可运行的 Windows 桌面端、本地文件与浏览器采集、知识树编辑、知识点管理、FSRS-5 复习、缺口扫描和导出能力。WorkBuddy 云模型桥仍等待发布域名与 SDK 配置，因此当前版本不会伪造云端分析结果。

本次整合新增的内容摘要见 [XJXB 整合功能说明](./INTEGRATION_NOTES.md)。

## v0.2.2 整合能力

- Nexus 知识胶囊：支持 `nexus.knowledge-capsule.v1` 导入与导出，单文件最多 500 条、50 MB。
- JSON 知识导入：保留 JSON 原文，同时转换为 Markdown 进入解析、知识点提取和知识树。
- 内置在线 Agent：通过 OpenAI 兼容 `/chat/completions` 接口直接调用在线模型，不需要打开 Codex、WorkBuddy 或其他 Agent 软件。
- 自动路由：简单问题走单 Agent，复杂目标自动拆成多 Agent 计划；也可手动选择单 Agent、多 Agent 或本地模式。
- 多 Agent 协作：资料研究员、分析员、撰写员、审核员分别处理子任务，协调员最后汇总。
- 写操作隔离：整理收件箱固定使用本地流程，在线 Agent 只分析并提出建议。
- 凭据安全：API Key 保存到 Windows 系统凭据库，不写进桌面数据文件。
- 外部兼容同步：可选写入 WorkBuddy、Codex、DeepSeek Harness 的全局知识标记；内部 Agent 不依赖该功能。

## 当前能力

### 桌面工作台

- Tauri v2 Windows 桌面应用。
- 三栏工作台：知识树、内容区、Agent 面板。
- 全局搜索、深浅色主题和响应式布局。
- 空态、加载态、局部错误提示和连接状态面板。

### 采集与解析

- 原生文件选择器，直接读取本地路径，避免大文件经 WebView IPC 数组传输。
- 支持 HTML、Markdown、TXT、PDF、DOCX。
- 浏览器 MV3 扩展投递当前网页。
- 本地随机端口、一次性令牌与来源白名单。
- 解析结果先进入收件箱，不会自动写入知识树。

> 加密文档和纯扫描图片仍需要后续 OCR/多模态通道；当前会返回明确错误，不会静默生成假内容。

### 知识与知识树

- 知识树节点新建、重命名、删除、拖动移动和键盘导航。
- 从文件解析结果中勾选候选知识点并挂载到指定节点。
- 手动创建知识点，填写名称、定义、类型、难度、标签和依据。
- 每个知识点保留来源、原文引用和本地挂载位置。
- 本地缺口扫描：显式缺失节点、无知识点的叶子节点及相关来源。

### 复习与导出

- `sc-core` 内置 FSRS-5 复习排程。
- 持久化稳定度、难度、复习次数、遗忘次数和到期时间。
- 三档复习评级：忘了、有点印象、很简单。
- Markdown 导出：保留标题层级、双链、标签、引用与来源。
- OPML 导出：导出知识树结构，供大纲和思维导图工具使用。

### Agent 与云桥基础

- `sc-agent` 已实现七态状态机、计划校验、工具循环、确认挂起、上下文预算和轨迹守卫。
- 桌面端 Agent 支持本地策略与内置在线模型双通道。
- 复杂目标可拆解为多角色计划，并把每步结果和最终汇总回传 Agent 面板。
- `sc-gateway` 已具备模型能力选择、流式增量聚合、工具参数分片合并、错误码映射、重试策略和 Mock Gateway。
- WorkBuddy SDK 通道保留为未来接入点；当前可用通道为 OpenAI 兼容 API。

## 架构

```text
apps/desktop          Tauri v2 桌面宿主与当前工作台
apps/extension        MV3 网页投递扩展
crates/sc-core        领域实体、ID、树校验、FSRS-5
crates/sc-parser      HTML / PDF / DOCX / Markdown / 图片预处理
crates/sc-index       中文分词、术语归一、倒排检索
crates/sc-gateway     模型能力、流式聚合、错误映射、Mock
crates/sc-store       云表访问契约、本地缓存、积分账本
crates/sc-tools       解析、知识点、去重、知识树工具
crates/sc-agent       计划、状态机、工具循环、上下文预算
crates/sc-ingest      浏览器插件与本地分享接收服务
crates/sc-cli         无头调试和回归入口
fixtures              语料、金标与回放样本
docs                  产品、架构、设计、开发与规格文档
```

核心依赖方向：

```text
apps/desktop -> sc-agent -> sc-tools -> sc-parser / sc-core / sc-index / sc-store
                                 \-> sc-gateway
apps/extension -> sc-ingest
```

业务规则使用 Rust 实现。当前在线 Agent 通过用户配置的 OpenAI 兼容接口直接调用模型；WorkBuddy 官方 SDK 云桥保留为后续接入点。

## 环境要求

- Windows 10/11。
- WebView2 Runtime。
- Rust 1.90 以上（仓库 `rust-toolchain.toml` 使用 `stable`，Tauri 2.12 要求 Rust 1.90 以上）。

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

演示样本在运行时从外部目录读取，并写入独立的 `desktop-data-demo.json`，不会编译进发布二进制，也不会覆盖普通工作台数据。

## 构建桌面端

```powershell
cargo build --release -p sc-desktop
```

产物：

```text
target\release\sc-desktop.exe
```

当前未开启安装包生成，交付形式为独立可执行文件。详细说明见 [apps/desktop/README.md](apps/desktop/README.md)。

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

# 前端语法
node --check apps/desktop/ui/app.js
```

仓库也提供辅助检查：

```powershell
python -B scripts/verify_deps.py
python -B scripts/check_repo_hygiene.py
python -B scripts/check_placeholders.py
```

## 数据与隐私

- 桌面数据保存在 Tauri 应用数据目录。
- 普通工作台与外部演示模式使用不同的数据文件。
- 原始测试夹具不会进入发布二进制。
- 模型接入后，原文与笔记仍只属于当前用户，不用于训练模型。
- 日志默认不打印 prompt 或正文全文。

## 已知边界

- 在线 Agent 需要网络和有效模型 API Key；未配置时自动退回本地策略。
- WorkBuddy SDK 云桥尚未接入。
- 尚未接入图片 OCR、多模态取文和扫描 PDF 自动识别。
- PDF、图片导出、题目生成、音视频转写尚未实现。
- 移动端分享、云同步、签名和自动更新尚未完成。
- PDF/Word 解析按本地文本层工作；加密或纯图片文档需要专用通道。

## 文档

- [项目总览](docs/project-overview.md)
- [架构设计](docs/architecture.md)
- [视觉与交互规范](docs/design.md)
- [用户手册](docs/user-guide.md)
- [开发指南](docs/development.md)
- [任务清单](docs/todo.md)
- [AI 协作规则](docs/agent.md)

## 许可证

MIT
