# Changelog

## v0.2.2 · 2026-11-29

### Fixed

- 空收件箱时，“开始整理”自动改为分析当前已有知识，不再重复提示收件箱为空。
- 页面主按钮和 Agent 快捷按钮同步显示“整理收件箱”或“分析已有知识”。
- 已有知识分析会直接启动多 Agent，并生成可审核的树结构重组方案。
- 导入预览明确区分“留在收件箱”和“确认并直接入库”，直接入库后说明无需再次整理。
- 在线 Agent 的知识上下文上限从 16 个知识点、8 个来源提升到 32 个知识点、12 个来源。

## v0.2.1 · 2026-11-29

### Fixed

- “整理收件箱”现在强制使用本地 Agent，不再误交给在线多 Agent 生成报告。
- 收件箱为空时立即显示空状态，不再显示“收件箱数据缺失”或执行无效计划。
- 在线 Agent 的上下文现在包含待整理预览，可用于分析但不会直接执行写入。
- “测试连接”成功后会自动保存模型配置，避免测试成功但 Key 未保存。
- 系统凭据库读取失败会明确报错，不再静默降级为本地 Agent。

## v0.2.0 · 2026-11-29

### Added

- Nexus `knowledge-capsule.v1` 导入与导出。
- JSON 知识导入与 Markdown 转换。
- OpenAI 兼容在线模型配置与系统凭据库存 Key。
- 自动、单 Agent、多 Agent、本地四种 Agent 模式。
- 多角色任务拆解、依赖执行和最终汇总。
- WorkBuddy、Codex、DeepSeek Harness 可选知识同步。
- Windows NSIS 安装包构建。

### Changed

- 桌面数据 schema 从 v2 兼容升级到 v3。
- Agent 面板显示角色计划、分步结果、告警和最终输出。
- 知识导出新增知识胶囊格式。
- Rust 工具链切换到 `stable`，最低版本提升到 1.90 以匹配 Tauri 2.12。

### Verified

- `cargo +stable fmt --all -- --check`
- `cargo +stable clippy -p sc-desktop --all-targets --no-deps -- -D warnings`
- `cargo +stable test -p sc-desktop`
- DeepSeek OpenAI 兼容接口真实连接测试
- 真实多 Agent 规划与汇总测试
- `node --check apps/desktop/ui/app.js`
