# 星际学伴桌面端

这是用于当前阶段验收的 Windows 桌面工作台，基于 Tauri v2。它把已有 Rust 解析器、知识点规则抽取、本地知识树数据、复习记录与 Agent 状态机接到同一个可交互界面中。

## 当前可测试

- 三栏知识工作台、知识树展开/收起、搜索、深浅色切换。
- 导入 HTML、Markdown、TXT、PDF、DOCX；原生文件选择器直接读取本地路径，由 `sc-parser` 在本地解析正文与元数据。
- 导入 PNG、JPG、WebP、GIF 和扫描 PDF；使用 Windows 原生 PDF 渲染与 OCR，输出页码、bbox、阅读顺序和待校对块。
- 导入 JSON 与 Nexus `knowledge_capsule.json`；知识胶囊可拆成多个预览并保留原文。
- 导出当前分支的 Nexus 知识胶囊。
- 用 `sc-tools::kp_extract` 生成候选知识点，用户勾选后挂载到指定树节点。
- 规则和模型候选共用硬过滤与质量评分；低质量内容不默认勾选，可在确认前编辑。
- 查看知识点定义、原文引用、来源、标签、别名与解析置信度。
- 每日复习卡与三档评级；评级会更新本地复习间隔。
- 用 `sc-agent` 运行本地计划与工具轨迹；整理动作需要二次确认。
- 配置 OpenAI 兼容模型后，直接使用单 Agent 或自动多 Agent 协作，无需启动外部 Agent 软件。
- “整理收件箱”始终走本地写操作；空收件箱会立即提示，不调用在线 Agent。
- 空收件箱时主按钮和快捷按钮自动改为“分析已有知识”，启动多 Agent 结构分析。
- 在线 Agent 可分析待整理预览并提供建议，但不能直接修改知识树。
- 宿主自动启动 `sc-ingest` 浏览器采集服务；状态面板显示回环端口和一次性令牌。
- 知识树支持新建、重命名、删除和拖动移动节点。
- 知识点支持编辑、标记错误、拆分、合并、修订历史和恢复历史版本。
- 支持手动创建知识点；自动生成可回溯的手动来源，并加入复习队列。
- 本地缺口扫描会报告空缺叶子、显式缺失节点和相关本地来源。
- 复习评级使用 `sc-core` 的 FSRS-5 排程，持久化稳定度、难度、遗忘次数和到期时间。
- 支持从当前分支导出 Markdown、OPML 或 Nexus 知识胶囊。
- 可将知识同步到 WorkBuddy、Codex、DeepSeek Harness 的全局指令目录；默认不自动写入。
- 数据持久化到 Tauri 应用数据目录，可在“本地演示”状态面板中重置。

## 运行

```powershell
cargo run -p sc-desktop --features demo-fixtures -- --demo-dir fixtures
```

仓库 `rust-toolchain.toml` 使用 `stable`，根工作区最低 Rust 版本为 1.90，以满足当前 Tauri 2.12 的编译要求。

发布版不引用或编译 `fixtures/`。默认只创建一个“我的知识”根节点：

```powershell
cargo run -p sc-desktop
```

演示数据仅在启用 `demo-fixtures` 特性且显式传入 `--demo-dir` 时，从外部目录读取。测试样本不会进入发布二进制。
演示模式使用独立的 `desktop-data-demo.sqlite3`，不会覆盖发布工作台的数据。普通工作台的数据保存在 SQLite 主库中，并保留最近 5 份外部校验备份。

## 构建可执行文件

```powershell
cargo build --release -p sc-desktop -p workbuddy-broker
```

产物：

```text
target\release\sc-desktop.exe
```

当前 `bundle.active = true`，构建会生成 Windows NSIS 安装包。

## 快速验收路径

1. 启动应用，确认左侧出现 51 个种子树节点，中央默认打开“增长模型”。
2. 点击“采集”或拖入 `fixtures/web/tech_blog.html`。
3. 检查解析预览中的正文块、置信度和候选知识点。
4. 勾选知识点，选择挂载节点，确认入库。
5. 回到知识树核对新增卡片和来源。
6. 点击顶栏“今日复习”，显示答案后用三档评级。
7. 在右侧让 Agent“整理收件箱到当前节点”，展开执行轨迹并批准执行。
8. 关闭再启动，确认导入和复习状态仍在。
9. 打开“本地工作台/本地演示”状态面板，复制采集端口与一次性令牌到浏览器扩展。
10. 在扩展中收录网页，等待收件箱出现“浏览器插件”来源。
11. 在节点工具栏中新建、重命名或拖动节点，再扫描知识缺口。
12. 从“导出”生成 Markdown/OPML 文件；复习后检查卡片间隔是否拉长。
13. 在知识树“+”按钮新建节点，在知识点区“新建知识点”填写名称、定义、类型和标签。
14. 收件箱为空时点击“整理收件箱”，应直接提示“收件箱为空”，不得启动多 Agent。

## 明确边界

- 在线 Agent 需要用户在 Agent 面板配置 Base URL、模型名和 API Key。
- WorkBuddy SDK 云桥尚未接通；当前在线模型使用 OpenAI 兼容 API。
- 发布版不内置任何 `fixtures` 内容；演示数据必须从外部目录按需加载。
- OCR 依赖 Windows 已安装语言包；手写体、复杂公式、图表语义和复杂表格不做可靠自动还原。
- 浏览器扩展仍需手动填入桌面端显示的端口与一次性令牌；每次成功投递后需在桌面端重新生成通道。
- 当前没有代码签名、自动更新与系统托盘；Windows NSIS 安装包已启用。

## 验证

```powershell
cargo check -p sc-desktop
cargo clippy -p sc-desktop --all-targets --no-deps -- -D warnings
cargo test -p sc-desktop
node --check apps/desktop/ui/app.js
```
