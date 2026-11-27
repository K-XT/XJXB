# 星际学伴桌面端

这是用于当前阶段验收的 Windows 桌面工作台，基于 Tauri v2。它把已有 Rust 解析器、知识点规则抽取、本地知识树数据、复习记录与 Agent 状态机接到同一个可交互界面中。

## 当前可测试

- 三栏知识工作台、知识树展开/收起、搜索、深浅色切换。
- 导入 HTML、Markdown、PDF、DOCX；由 `sc-parser` 在本地解析正文与元数据。
- 用 `sc-tools::kp_extract` 生成候选知识点，用户勾选后挂载到指定树节点。
- 查看知识点定义、原文引用、来源、标签、别名与解析置信度。
- 每日复习卡与三档评级；评级会更新本地复习间隔。
- 用 `sc-agent` 运行本地计划与工具轨迹；整理动作需要二次确认。
- 数据持久化到 Tauri 应用数据目录，可在“本地演示”状态面板中重置。

## 运行

```powershell
cargo +stable run -p sc-desktop
```

仓库 `rust-toolchain.toml` 固定 Rust 1.89，而当前 Tauri 2.12 需要 Rust 1.90 以上。因此桌面端显式使用已安装的 `stable` 工具链，其他 crate 仍按仓库约定构建。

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

## 明确边界

- WorkBuddy 云桥尚未接通，因此不会伪造模型结果；当前知识点候选由本地规则抽取。
- 图片预处理模块已存在，但 OCR/多模态通道未接入，本轮导入入口会明确提示。
- 浏览器扩展投递服务仍由 `sc-ingest` 单独负责，尚未与桌面宿主自动共享端口和一次性令牌。
- 当前没有安装包、签名、自动更新与系统托盘。

## 验证

```powershell
cargo +stable check -p sc-desktop
cargo +stable clippy -p sc-desktop --all-targets --no-deps -- -D warnings
cargo +stable test -p sc-desktop
node --check apps/desktop/ui/app.js
```
