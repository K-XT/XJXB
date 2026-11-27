# 星际学伴桌面端

这是用于当前阶段验收的 Windows 桌面工作台，基于 Tauri v2。它把已有 Rust 解析器、知识点规则抽取、本地知识树数据、复习记录与 Agent 状态机接到同一个可交互界面中。

## 当前可测试

- 三栏知识工作台、知识树展开/收起、搜索、深浅色切换。
- 导入 HTML、Markdown、TXT、PDF、DOCX；原生文件选择器直接读取本地路径，由 `sc-parser` 在本地解析正文与元数据。
- 用 `sc-tools::kp_extract` 生成候选知识点，用户勾选后挂载到指定树节点。
- 查看知识点定义、原文引用、来源、标签、别名与解析置信度。
- 每日复习卡与三档评级；评级会更新本地复习间隔。
- 用 `sc-agent` 运行本地计划与工具轨迹；整理动作需要二次确认。
- 宿主自动启动 `sc-ingest` 浏览器采集服务；状态面板显示回环端口和一次性令牌。
- 知识树支持新建、重命名、删除和拖动移动节点。
- 支持手动创建知识点；自动生成可回溯的手动来源，并加入复习队列。
- 本地缺口扫描会报告空缺叶子、显式缺失节点和相关本地来源。
- 复习评级使用 `sc-core` 的 FSRS-5 排程，持久化稳定度、难度、遗忘次数和到期时间。
- 支持从当前分支导出 Markdown 或 OPML。
- 数据持久化到 Tauri 应用数据目录，可在“本地演示”状态面板中重置。

## 运行

```powershell
cargo +stable run -p sc-desktop --features demo-fixtures -- --demo-dir fixtures
```

仓库 `rust-toolchain.toml` 固定 Rust 1.89，而当前 Tauri 2.12 需要 Rust 1.90 以上。因此桌面端显式使用已安装的 `stable` 工具链，其他 crate 仍按仓库约定构建。

发布版不引用或编译 `fixtures/`。默认只创建一个“我的知识”根节点：

```powershell
cargo +stable run -p sc-desktop
```

演示数据仅在启用 `demo-fixtures` 特性且显式传入 `--demo-dir` 时，从外部目录读取。测试样本不会进入发布二进制。
演示模式使用独立的 `desktop-data-demo.json`，不会覆盖发布工作台的数据。

## 构建可执行文件

```powershell
cargo +stable build --release -p sc-desktop
```

产物：

```text
target\release\sc-desktop.exe
```

当前 `bundle.active = false`，先交付便于测试的独立可执行文件，不在本轮生成 MSI/NSIS 安装包。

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

## 明确边界

- WorkBuddy 云桥尚未接通，因此不会伪造模型结果；当前知识点候选由本地规则抽取。
- 发布版不内置任何 `fixtures` 内容；演示数据必须从外部目录按需加载。
- 图片预处理模块已存在，但 OCR/多模态通道未接入，本轮导入入口会明确提示。
- 浏览器扩展仍需手动填入桌面端显示的端口与一次性令牌；每次成功投递后需在桌面端重新生成通道。
- 当前没有安装包、签名、自动更新与系统托盘。

## 验证

```powershell
cargo +stable check -p sc-desktop
cargo +stable clippy -p sc-desktop --all-targets --no-deps -- -D warnings
cargo +stable test -p sc-desktop
node --check apps/desktop/ui/app.js
```
