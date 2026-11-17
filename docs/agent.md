# agent.md · AI 协作入口

> 版本 v1.0 ｜ 更新 2026-11-16 ｜ 适用对象：任何进入本仓库的 AI 协作者（以及新加入的人类）
>
> 这是**第一份要读的文件**。它不重复任何细节，只告诉你：项目是什么、红线在哪、去哪找答案、什么必须问人。

---

## 1. 三十秒速览

**星际学伴**是一个以 Agent 为核心的私人知识管家：用户把散落各平台的内容丢进来，Agent 自己规划并调用工具，把碎片整理成可维护的知识体系。

| 项 | 值 |
| --- | --- |
| 业务语言 | **Rust**（edition 2024） |
| 形态 | Tauri v2 桌面 / 移动 + MV3 插件 |
| 后端 | **仅 WorkBuddy 云服务**（Database / Auth / Storage / LLM），无自建服务 |
| 模型 | 只经云服务 SDK，消耗账号积分，**无 API Key** |
| 核心 | `sc-agent` 运行时 + 15 个工具；不是固定管线 |

读的顺序（约 40 分钟）：`project-overview.md` → 本文 §2–§5 → `architecture.md` → `development.md` → 按需查 `design.md` / `user-guide.md`。`todo.md` 每天开工前看一眼。

---

## 2. 四条红线（任何情况下不得违反）

| # | 红线 | 违反后果 | 检查方式 |
| --- | --- | --- | --- |
| **R1** | 模型调用只能经 `ui/bridge/bridge.js` 里的官方 SDK，不得直连任何模型厂商、不得手拼 `/.cloud/llm/*`、不得引入第二个模型通道 | 服务端 Origin 校验必然拒绝；且违反平台约束 | `rg "createWorkBuddyCloud" --glob '!bridge.js'` 必须为空 |
| **R2** | 采集四入口不删不减：插件 / 移动端系统分享 / 本地文件 / 截图 OCR | 产品范围被破坏，与已确认方案冲突 | 改动 `apps/extension`、`apps/mobile`、`sc-ingest` 时自查 |
| **R3** | Agent 不得绕过工具层直接写库 | 失去回放、撤销、审计能力 | `sc-agent` 的依赖里不应出现 `sc-store` 的写方法 |
| **R4** | 不得引入 Node 工具链、第二个前端框架、第二门业务语言 | 破坏"Rust 单一语言"约束 | `package.json` 只能存在于 `apps/extension` |

R1–R4 与 [project-overview.md](./project-overview.md) 第 8 节一致。**用户已明确确认这三条约束，不得以"更优方案"为由自行更改。**

---

## 3. 文档地图

| 你要做的事 | 读这份 | 不要在这份里找 |
| --- | --- | --- |
| 判断某需求是否在范围内 | `project-overview.md` §3 §6 | 实现细节 |
| 理解系统为什么这样搭 | `architecture.md` §1 §3（ADR） | 排期 |
| 写代码、跑测试、提 PR | `development.md` | 需求讨论 |
| 做界面、调样式 | `design.md` | 业务规则 |
| 用户会怎么用、文案怎么写 | `user-guide.md` | 内部实现 |
| 今天做什么 | `todo.md` | 长期规划 |
| 文档之间怎么对应 | `project-overview.md` §10 溯源矩阵 | — |

**单一事实来源**：特性编号 `F1–F9` 只在 `project-overview.md` 定义；组件编号 `A1–A9` 只在 `architecture.md` 定义；回归用例 `RT-01–14` 只在 `development.md` 定义。其他文档只引用，不重复定义。

---

## 4. 代码地图

```
crates/sc-core      实体 · 树 · FSRS · 错误 · ID      ← 零 IO，改这里最容易，也最容易影响全局
crates/sc-parser    网页/PDF/DOCX/MD/图片解析          ← 纯 CPU，同步
crates/sc-index     分词 · 归一 · 倒排召回             ← 内存索引，启动重建
crates/sc-gateway   模型网关 trait + Bridge 实现        ← 唯一知道 SDK 存在的地方（除 bridge.js）
crates/sc-store     云表读写 + redb 缓存 + 积分账本
crates/sc-tools     15 个工具                          ← 加功能的主战场
crates/sc-agent     运行时 · 状态机 · 上下文预算        ← 改动风险最高，需 ADR
crates/sc-ingest    axum 本地接收（插件投递）
crates/sc-cli       无头调试与回归入口                  ← 最快的验证方式
apps/desktop        Tauri 壳
apps/mobile         Tauri mobile + Share Extension
apps/extension      MV3 薄壳
ui/                 Leptos 组件 + styles + bridge/
```

依赖方向：`ui/apps → sc-agent → sc-tools → {sc-parser, sc-core, sc-index, sc-store}`，`sc-gateway` 被 `sc-tools` 使用。**`sc-core` 必须是叶子。**

---

## 5. 协作规则

### 5.1 动手前的三问

1. **这属于哪个 F？** 挂不上 F-ID 的需求，先回 `project-overview.md` §3 判断是否越界，不要直接写代码。
2. **会影响哪条 RT？** 说不出来就是没想清楚。改完必须跑对应用例。
3. **会改动 `sc-agent` 状态机或 ADR 吗？** 会的话先给方案，等确认。

### 5.2 可以自主做的

- 在既有 crate 内新增工具 / 修 bug / 补测试 / 改 UI 细节
- 重命名局部变量、拆函数、补文档
- 按 `todo.md` 推进标记为 `未开始` 的任务

### 5.3 必须先问的

- 新增/删除一个工具（会改变 Agent 的能力面）
- 修改状态机、上下文预算比例、重试策略
- 更换任何依赖、引入新 crate（尤其涉及网络、异步运行时）
- 改动 `design.md` 里的 token 值或组件规格
- 触碰 R1–R4 任何一条的边界（哪怕只是"绕过一下试试"）

### 5.4 绝对不做的

| 反模式 | 为什么 |
| --- | --- |
| 整树重建来"应用新结构" | 节点 ID 全变，用户手改丢失、复习进度归零。只能增量挂载 |
| 在 `finish_reason === "tool_calls"` 之前解析工具参数 | 参数是分片拼接的，提前 parse 必崩 |
| 截断 JSON 塞进上下文 | 模型会幻觉式补全，产出比不传更差 |
| 在 UI 里写十六进制色值 | 破坏 design.md 的单一色源 |
| 把 prompt / 正文全文打进日志 | 泄露用户内容。调试用 `SB_TRACE_PROMPT=1` |
| 用 `unwrap()` 处理外部输入 | CI 会拦；测试模块除外 |
| 为了让测试通过而放宽 RT 断言 | 回归清单是合同的体检，不是橡皮图章 |
| 桥接没验证就先写业务 | M0 未过，后面全部可能作废 |

---

## 6. 常见任务剧本

### 6.1 加一个工具

1. 在 `sc-tools/src/lib.rs` 注册 `ToolSpec`（schema、`effects`、`requires_confirmation`、幂等键）。
2. 实现 `execute()`，内部只调 `sc-core` / `sc-index` / `sc-parser` / `Gateway` / `Store`。
3. 有副作用的：先写 `decision_log` 快照，再改主表。
4. 加单测（mock gateway）+ 在 `development.md` §7 补一条 RT 或在既有 RT 里加断言。
5. 更新 `architecture.md` §2 的 A5 说明与 `project-overview.md` §10 矩阵。

> 工具数量变化会改变 Agent 的行为，属于 5.3 的"必须问"。

### 6.2 加一个页面

1. 先在 `design.md` §8 补组件规格（数值），再写代码。顺序反了必然视觉漂移。
2. 布局放 `ui/src/pages/`，组件放 `ui/src/components/`，样式只用 token。
3. 空态、加载、错误三态必须同时实现，缺一不予合并。
4. 移动端断点（< 768）与键盘可达性自查。

### 6.3 调 prompt

1. 先 `cargo run -p sc-cli -- plan "…" --trace` 看模型到底收到了什么。
2. 改 `sc-agent/src/prompts/*.md`，**system 段保持逐字稳定**（影响前缀缓存，直接决定积分成本）。
3. 用 replay 跑 `just test-regress`，对比步数与成功率。
4. 同时改 2 处以上 prompt 时，分批提交，否则无法归因。

### 6.4 排查线上问题

按 `development.md` §10 的顺序：桥接域名 → 错误码前缀 → 轨迹回放 → replay 原始响应 → 最后才怀疑 prompt。

---

## 7. 交接检查清单

任何一次改动结束前自查：

- [ ] `just check` 通过（fmt + clippy + deny）
- [ ] `just test` 通过
- [ ] 受影响的 RT 用例通过
- [ ] 关联的 F-ID 已在 PR 描述中写明
- [ ] 若改了架构决策，ADR 已新增或修订
- [ ] 若改了界面，`design.md` 已同步
- [ ] 若改了用户可见行为，`user-guide.md` 已同步
- [ ] 若改了任务状态，`todo.md` 已更新
- [ ] 日志里没有用户正文或 prompt 全文
- [ ] 没有新增未经确认的依赖

---

## 8. 术语速查

完整定义见 `project-overview.md` §9。高频五个：

| 术语 | 一句话 |
| --- | --- |
| `kp` | 知识点，最小可独立单元，有规范名与定义 |
| `node` | 知识树上的一个位置，`kp` 挂在它上面 |
| `framework` | 人工整理的领域种子大纲，Agent 的挂载目标 |
| `gap` | 被引用但不存在的前置节点 |
| `bridge` | 承载云 SDK 的 JS 层，Rust 与云之间的唯一通道 |

---

## 9. 如果文档之间打架

优先级：`project-overview.md`（范围）> `architecture.md`（决策）> `development.md`（做法）> 其他。

仍无法判断时，**停下来问人**，不要自行裁决。文档不一致本身就是缺陷，修文档比绕过去便宜。
