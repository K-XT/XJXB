# 开发指南 · 星际学伴

> 版本 v1.0 ｜ 状态：生效 ｜ 更新 2026-11-16 ｜ 关联：[architecture.md](./architecture.md)（组件 A1–A9）· [todo.md](./todo.md)（排期）
>
> **本文档只回答「怎么跑、怎么写、怎么验」。** 为什么这么架构见 architecture.md，做哪些功能见 project-overview.md。

---

## 1. 语言与工具链

**业务语言：Rust（edition 2024，MSRV 1.89）。** 这是硬约束。

### 1.1 唯一允许的非 Rust 代码

| 位置 | 语言 | 原因 | 约束 |
| --- | --- | --- | --- |
| `ui/bridge/bridge.js` | JS（~400 行） | 云 SDK 是 JS 库且受 Origin 锁定 | 只允许出现一次 `createWorkBuddyCloud`；不做业务判断；不含任何业务常量 |
| `apps/extension/*` | JS（MV3 强制） | Chrome 扩展清单与 content script 只能是 JS | 只做提取与投递，≤ 200 行，无依赖 |
| `apps/mobile/ios`、`android` | Swift / Kotlin | Share Extension 是平台机制 | 只做"接收分享 → 交给 Rust"，无业务逻辑 |
| `ui/styles/*.css` | CSS | 表现层 | 只用 design.md 定义的 token，不写魔法值 |

除此之外，任何新代码走 Rust。**引入第二个前端框架（React/Vue）或 Node 工具链需要 ADR。**

### 1.2 环境准备

```bash
rustup toolchain install stable
rustup target add wasm32-unknown-unknown
rustup target add aarch64-apple-ios aarch64-linux-android   # 需要移动端时
cargo install just cargo-nextest cargo-insta trunk cargo-deny
```

| 工具 | 用途 |
| --- | --- |
| `just` | 任务入口，所有命令都从这里走，不要口头传命令 |
| `cargo-nextest` | 并行测试，比 `cargo test` 快 2–4 倍 |
| `cargo-insta` | 快照测试（解析结果、prompt 渲染） |
| `trunk` | Leptos/WASM 构建 |
| `cargo-deny` | 依赖许可证与安全审计 |
| `tauri-cli` | `cargo install tauri-cli --version "^2"` |

## 2. 仓库结构（构建视角）

```
stark-companion/
├── Cargo.toml                  # workspace
├── rust-toolchain.toml         # 固定 channel + components
├── justfile                    # 所有常用命令
├── deny.toml
├── crates/
│   ├── sc-core/                # 实体、树、FSRS、错误、ID —— 零 IO
│   ├── sc-parser/              # 正文/PDF/DOCX/MD/图片预处理
│   ├── sc-index/               # 分词、归一、倒排、召回
│   ├── sc-gateway/             # 模型网关 trait + Bridge 实现
│   ├── sc-store/               # 云表访问 + redb 缓存 + 积分账本
│   ├── sc-tools/               # 15 个工具
│   ├── sc-agent/               # 运行时、状态机、上下文预算
│   ├── sc-ingest/              # axum 本地接收
│   └── sc-cli/                 # 无头 CLI（回归测试的主力入口）
├── apps/
│   ├── desktop/                # Tauri 壳
│   ├── mobile/                 # Tauri mobile + 原生扩展
│   └── extension/              # MV3
├── ui/                         # Leptos CSR
│   ├── src/                    # 组件与页面
│   ├── styles/                 # CSS token 与模块样式
│   └── bridge/                 # 云 SDK 桥（唯一 JS 业务文件）
├── fixtures/                   # 语料：网页/PDF/DOCX/截图，含期望输出
└── docs/                       # 本套文档
```

`sc-core` 的依赖树必须是叶子：`cargo tree -p sc-core` 不允许出现 `reqwest` / `tokio` / `tauri`。

## 3. 常用命令

```bash
just setup          # 装工具链 + 拉依赖 + 生成 fixtures 索引
just check          # cargo fmt --check + clippy -D warnings + deny
just test           # nextest 全量单测
just test-regress   # 回归清单 RT-01~RT-14（见第 7 节）
just ui-dev         # trunk serve，浏览器里调 UI（不连云）
just dev            # cargo tauri dev，完整应用
just build          # 产线构建（desktop）
just build-mobile   # iOS/Android
cargo run -p sc-cli -- …   # 无头跑单条链路，是最快的调试方式
```

### 3.1 `sc-cli` 的四个高频子命令

```bash
# 解析：看正文抽取结果（不调模型、不花积分）
cargo run -p sc-cli -- parse fixtures/web/wechat-long.html --out /tmp/parsed.md

# 抽取：单篇走完整链路，打印每个工具调用与积分
cargo run -p sc-cli -- extract fixtures/web/aarrr.html --dry-run --trace

# 计划：只看 Agent 会怎么拆任务，不执行
cargo run -p sc-cli -- plan "把 fixtures 里的三篇整理进增长运营"

# 回放：从云表拉一次 run 的完整轨迹
cargo run -p sc-cli -- replay --run <run_id>
```

`--dry-run` 必须保证**零写入、零积分**（工具层用 mock gateway）。这是回归测试能跑起来的前提。

## 4. 编码规范

### 4.1 错误处理

- 每个 crate 用 `thiserror` 定义 `XxxError`，库代码**不返回 `anyhow::Error`**。
- `anyhow` 只允许出现在 `sc-cli` 与 `apps/*/main.rs`。
- 禁止裸 `unwrap()`；`expect()` 必须写明"为什么不可能失败"。CI 用 `clippy::unwrap_used` 拦截（测试模块 `#[cfg(test)]` 内放行）。
- 外部错误（云、IO、解析）在 crate 边界一次性转成域错误，**不向上泄漏第三方类型**。

### 4.2 异步与并发

- 统一 `tokio` 多线程运行时，在 `main` 里建一次。
- `sc-core` / `sc-index` / `sc-parser` 保持同步：CPU 密集，放 `spawn_blocking`。
- 同一 `run_id` 内模型调用单飞；全局并发 ≤ 2，用 `tokio::sync::Semaphore`。
- 所有等待外部的地方必须有超时，禁止无限 await。

### 4.3 命名与 ID

- 实体用单数名词：`Kp`、`Node`、`Edge`、`Source`。
- ID 用 newtype：`pub struct KpId(pub Ulid);`，禁止裸 `String` 满天飞。
- ID 统一 **ULID**：字典序即时序，便于按时间范围查询且不暴露连续自增。
- 表名与字段名 `snake_case`；Rust 侧用 `#[serde(rename_all = "snake_case")]` 对齐。

### 4.4 日志与可观测

- 用 `tracing`，字段化输出：`info!(run_id, step, tool, "tool done")`。
- **默认不打印 prompt 与正文全文**（用户隐私）。调试时设 `SB_TRACE_PROMPT=1`，只在本地生效。
- 每个工具调用必须产出：`run_id` / `step` / `tool` / `duration_ms` / `credit` / `ok`。
- 错误日志带 `request_id`（云返回的 `X-Request-Id`），便于对账。

### 4.5 注释

只在"为什么"处写注释。`///` 用于公共 API，且要说明**副作用与幂等性**（工具尤其如此）。不写"这个函数设置 x 为 y"。

## 5. 分支、提交与评审

| 项 | 规则 |
| --- | --- |
| 分支 | `main` 保护；`feat/F4-dedup` / `fix/rt-05-merge` / `chore/ci` |
| 提交 | Conventional Commits，scope 用 crate 名：`feat(sc-index): 加术语归一` |
| PR 大小 | ≤ 400 行改动；超出先拆 |
| PR 必填 | 关联 F-ID、影响哪些 RT 用例、是否触碰 `sc-agent` 状态机 |
| 架构变更 | 必须新增/修订 ADR，并在 PR 里引用编号 |
| 合并门槛 | `just check` + `just test` + 相关回归用例绿 |

**AI 协作者的额外规则**见 [agent.md](./agent.md) 第 5 节，此处不重复。

## 6. 测试策略

| 层级 | 范围 | 工具 | 占比 |
| --- | --- | --- | --- |
| 单元 | `sc-core` 树操作、FSRS、`sc-index` 召回 | `#[test]` + `rstest` | 60% |
| 快照 | 解析结果、prompt 渲染、工具 schema | `insta` | 20% |
| 集成 | 工具 + mock 网关，跑完整链路 | `wiremock` 假桥 | 15% |
| 回归 | 真实语料端到端，见第 7 节 | `sc-cli` | 5% |

**禁止在单测里调真模型。** 所有模型交互走 `Gateway` trait，测试用 `MockGateway`（录制-回放：`fixtures/replay/*.jsonl`）。录一次真实响应，之后离线跑，既稳定又不烧积分。

## 7. 回归测试清单

每次发版前必须全绿。用例编号与 [project-overview.md](./project-overview.md) 第 10 节溯源矩阵一一对应。

| ID | 覆盖 | 输入 | 期望 | 判定方式 |
| --- | --- | --- | --- | --- |
| **RT-01** | F1 F2 | `fixtures/web/` 下 10 个不同站点页面 | 正文召回 ≥ 95%，导航/推荐/评论区残留 ≤ 5%，标题与作者非空 | 快照比对 + 人工抽检 |
| **RT-02** | F1 | 模拟 Share Extension 投递 4 种载荷（URL / 富文本 / 图片 / 文件） | 全部落库，`source.platform` 正确，重复投递同 `content_hash` 只入一次 | 集成测试 |
| **RT-03** | F2 | 双栏论文 PDF、扫描件 PDF、DOCX、MD | 双栏阅读顺序正确；扫描件走多模态且返回正文；DOCX 保留标题层级 | 快照 |
| **RT-04** | F3 | 5 篇领域文章 | 每篇抽出 3–15 个知识点；`canonical` 非空；`type` 在枚举内；无重复同义条目 | 快照 + 人工评分 |
| **RT-05** | F4 | 同一概念的 3 个不同来源 | 合并为 1 个 `kp`，保留 3 条 `kp_source`，`decision_log` 有理由 | 断言 |
| **RT-06** | F4 | 两个对立观点 | 不合并，`edge.type = conflicting`，UI 可并排展示 | 断言 |
| **RT-07** | F5 | 在已有 50 节点的树上新增 5 个知识点 | 已有节点 ID 全部不变；新增节点有 `path`；总节点数增量 ≤ 5 | 断言 `id` 集合交集 |
| **RT-08** | F6 | 缺前置的树 | 缺口节点标注出"缺哪条前置"，且推荐结果域名在白名单内 | 断言 + 白名单校验 |
| **RT-09** | F7 | 同一卡片连续 3 次"简单" | `interval` 严格递增；`due_at` 单调后移；失败一次后 `lapses +1` | 属性测试 `proptest` |
| **RT-10** | F8 | 含层级、双链、标签的树 | 导出 MD 在 Obsidian 打开后链接可解析；PDF 分页无截断 | 快照 + 人工 |
| **RT-11** | F9 | "整理这三篇" | ≤ 12 步收敛；无同工具同参数重复调用；终态 `done` | 轨迹断言 |
| **RT-12** | F9 | 构造 80K token 的超长上下文 | 触发压缩且**输出 JSON 完整可解析**；system 段未被裁剪 | 断言 |
| **RT-13** | F9 | 模拟 `quota_exhausted` / `auth_` / `gateway_` | 分别映射到正确 `GatewayError`；`gateway_` 重试 ≤ 2 次；`auth_` 不重试 | 集成测试 |
| **RT-14** | F9 | 在第 4 步 kill 进程后重启 | 从 checkpoint 续跑；前 4 步的工具副作用不重复执行 | 断言 `agent_step` 计数 |

### 7.1 跑回归

```bash
just test-regress                 # 全部
just test-regress RT-05 RT-06     # 指定用例
SB_RECORD=1 just test-regress     # 录制新的模型响应到 fixtures/replay
```

失败时的排查顺序：先看 `--trace` 的轨迹 → 再看 replay 里的原始响应 → 最后才怀疑 prompt。**不要一上来改 prompt。**

## 8. CI

```yaml
# .github/workflows/ci.yml 关键步骤
- cargo fmt --all -- --check
- cargo clippy --workspace --all-targets -- -D warnings
- cargo nextest run --workspace
- cargo insta test --check          # 快照不一致即失败
- cargo deny check
- trunk build --release             # 确保 WASM 可构建
- cargo tauri build --no-bundle     # 确保壳可编译
```

缓存 `~/.cargo` 与 `target/`；PR 上跑全量，`main` 上额外跑 `test-regress`（用 replay，不烧积分）。

## 9. 发布

| 平台 | 产物 | 注意 |
| --- | --- | --- |
| macOS | `.dmg`（universal），需签名与公证 | 桥接窗口加载远程域，沙箱权限只开网络与文件选择 |
| Windows | `.msi` | 校验本地接收端口不被占用 |
| 移动端 | TestFlight / APK | App Store 4.2 风险：Share Extension 与原生复习页作为"最低功能"依据 |
| 扩展 | Chrome / Edge 商店 | MV3，权限最小化（`activeTab` + `scripting` + 本地主机访问） |

发版前核对：`Cargo.toml` 版本、`tauri.conf.json` 版本、CHANGELOG、回归全绿、桥接域名与 `publicConfig.endpoint` 一致。

## 10. 调试手册（高频问题）

| 症状 | 先查 | 常见原因 |
| --- | --- | --- |
| 所有模型调用失败，code 以 `auth_` 开头 | 桥接窗口的 URL 是否是发布域名 | 域名变更后 `capabilities.remote.urls` 未同步 |
| `request_stream_required` | 网关是否强制 `stream: true` | 某处走了非流式分支 |
| 工具调用参数 parse 失败 | 是否在 `finish_reason === "tool_calls"` 前就解析 | 分片未按 `index` 收完 |
| 积分消耗是预估的 3 倍 | `prompt_cache_hit_tokens` 是否接近 0 | system prompt 不稳定，破坏了前缀缓存 |
| 树节点 ID 变了 | 是否走了"整树重建" | 必须走增量挂载，见 ADR-03 |
| 合并后无法恢复 | `decision_log` 是否有快照 | `kp_resolve` 必须先写快照再改主表 |
