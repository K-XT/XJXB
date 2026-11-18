# 需求规格 · 工程骨架（T-06）

> 版本：v1.2 ｜ 2026-11-16 ｜ 基线 44 条 EARS 条款不变，新增条款单独编号且不计入基线（口径见 §5.6.2 注 2 与附录 A）
> 特性锚点：无（T-06 为工程底座，不挂 F-ID；对应 todo.md §2.1）
> 关联：architecture.md §2（A1–A9）· development.md §1–§3 §8 · agent.md §2 §4 · todo.md T-06
> 起始状态（T-06 立项时）：仓库内仅有 `docs/` 七份文档；`Cargo.toml`、`crates/`、`justfile`、CI 工作流、`deny.toml` **均不存在**，本规格不假设任何已有源码。
> 当前实测状态（2026-11-16 复核）：已存在 43 个交付文件——9 个 crate、`scripts/` 17 个文件（16 个 `.py` + 1 个 `pyproject.toml`）、`justfile`、`.github/workflows/ci.yml` 及根配置；实测 `edges=21`、`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`。
> **v1.2 修订（2026-11-16）**：应用 `tasks.md` §0.5 的 P0 补丁（S-01 采用**方案 A**、S-02、S-06）与需求层待同步项 S-03/S-04/S-05/S-08/S-09/S-10；新增 2 条需求条款（§5.5.1-7、§5.5.1-8，记为 **N1/N2**，**不计入 44 条基线**）；**S-07（是否增列 A13）已于 2026-11-16 裁决为"不计入"：不增列 A13，分母保持 12**。逐条落地位置与勘误见 **附录 A**。
> 范围：只搭结构，不填业务细节。F1–F9 的任何业务行为均不在本规格验收范围内。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责搭建 Cargo workspace、9 个 crate 空骨架与统一门禁，为业务实现提供可编译、依赖受控的底座。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 命令调用 | 开发者 / AI 协作者 | `just setup` `just check` `just test` 及骨架期占位命令 |
| I-2 | 提交与合并事件 | git / GitHub | push、PR 打开与更新，触发 CI 工作流 |
| I-3 | 工具链读取 | rustup / cargo | 读取 workspace 清单、`rust-toolchain.toml`、各 crate 清单 |
| I-4 | 约束输入 | `docs/` 七份文档 | 范围（F1–F9）、组件（A1–A9）、规范（edition/MSRV/错误处理）、排期（T-06） |
| I-5 | 依赖方向查询 | 评审者 / CI | `cargo tree`、`cargo metadata` 的实际依赖图 |
| I-6 | python3 解释器版本 | 开发机 / CI | `python3 --version` 的真实版本（本机实测 3.15.2；CI 端未锁定） |

> 注：本节 `I-1…I-6` 为**输入编号**，与 §5.6.2 A10 中的**跨层不变量编号** `I-1…I-4` 不属同一编号体系，引用时须写明所属章节。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 可编译的空骨架 | cargo / 后续开发任务 | 9 个 crate 均可独立 `cargo check` 通过，workspace 整体通过 |
| O-2 | 统一命令入口 | 开发者 / CI | `justfile` 内全部任务定义，含骨架期占位任务 |
| O-3 | 门禁结论 | PR 评审 / main 分支 | 绿/红结果与逐步日志 |
| O-4 | 依赖方向校验结论 | 评审者 | `sc-core` 叶子证明、实际依赖边与允许矩阵的差集 |
| O-5 | 验收证据包 | T-06 验收 | 第 5.6 节命令清单的真实输出（命令、退出码、计数） |

## 1.4 职责边界

**本组件不做以下事项：**

1. 不实现 F1–F9 的任何业务能力：正文抽取、知识点原子化、去重合并、树挂载、缺口扫描、FSRS 排期、导出、Agent 循环、15 个工具实现，一律不在本规格内。
2. 不定义数据表结构、字段类型、索引与迁移；云 Database 的表设计属于后续任务。
3. 不创建 `apps/desktop`、`apps/mobile`、`apps/extension`、`ui/`；Tauri 壳属 T-01，Leptos UI 属 T-24，MV3 插件属 T-12。
4. 不实现 `ui/bridge/bridge.js`，不接入云服务，不持有任何 API Key 或 endpoint 配置。
5. 不引入第二个前端框架、Node 工具链、第二门业务语言（agent.md R4）。
6. 不新增第 10 个 crate、不更换既有依赖、不引入网络/异步运行时之外的重量级依赖（agent.md §5.3：须先问）。
7. 不修改 `docs/` 七件套；若发现文档互相冲突，按 agent.md §9 优先级升报，不自行裁决。
8. 不运行真实模型调用，不消耗积分；骨架期不存在任何联网测试。

> 边界判定口径：凡是"能回答某个 F 编号业务问题"的代码，都属于后续任务；T-06 只回答"工程能否被稳定构建与校验"。

---

# 2. 领域术语

**Workspace**
: 一个 Cargo 工作区，以单一清单统一管理多个成员 crate，并共享锁文件、profile 与 lint 配置。

**骨架（Skeleton）**
: 仅含最小可编译入口、crate 级职责注释与必要工程配置、不含业务逻辑的 crate 形态。

**叶子 crate**
: 不依赖 workspace 内任何其他 crate，且自身依赖树中不出现网络库、异步运行时、GUI 框架的 crate。

**门禁（Gate）**
: 由 `just check`、`just test` 与 CI 工作流组成、任一失败即阻断合并的校验集合。

**占位命令**
: 已存在于 `justfile`、但在骨架期以**非零退出码**明确报告"未实现 + 对应任务编号"的命令；禁止静默成功或返回 0。

**允许依赖边**
: 本规格 §5.2 登记的 crate 间依赖关系；未登记即为禁止，新增须先问并同步本规格。

**溯源锚点**
: 特性编号 F1–F9、组件编号 A1–A9、回归用例编号 RT-01–14 的统称，各文档只引用不重复定义。

**MSRV**
: 最低支持的 Rust 版本，本规格固定为 1.85。

**业务代码**
: 承载 F1–F9 业务能力、随产品分发并进入构建产物的代码与运行期资源；不包含工程工具脚本、构建配置与文档。

**工程工具脚本**
: 位于 `scripts/` 下、只服务于构建门禁与校验、不随产品分发且不进构建产物的程序；本规格限定其语言为 Python 3 标准库。

**语言层（L1–L5）**
: 按路径把仓库文件划分为 L1 业务实现、L2 工程工具、L3 门禁与配置、L4 文档、L5 平台绑定五层，用于机器判定"哪门语言允许出现在哪里"。
: 备注：分层规则见 §5.5.1-7；验收证据见 §5.6.2 A10 的不变量 I-1…I-4。

**验收证据**
: 可复现的命令 + 真实退出码 + 真实计数（如 `0 tests run`、`9 members`），不接受口头结论。

---

# 3. 角色与边界

## 3.1 核心角色

- **开发者**：执行 `just` 任务、提交 PR、按门禁失败项修复；不绕过门禁直接合并。
- **AI 协作者**：先读 `docs/` 再动手；只在既有 crate 内改动；触碰依赖方向或状态机前先给方案等确认。
- **评审者**：核对 PR 是否引入未登记依赖、是否把业务代码塞进骨架、是否把 `docs/` 改动混入。

## 3.2 外部系统

- **Rust 工具链（rustup / cargo）**：提供编译、格式化、clippy、测试执行；版本由 `rust-toolchain.toml` 固定。
- **cargo-nextest**：并行测试执行器，`just test` 的底层。
- **cargo-deny**：依赖许可证与安全审计，读取 `deny.toml`。
- **just**：命令编排入口，所有常用命令的唯一出口。
- **Python 3（>=3.11）**：执行 `scripts/` 下的校验脚本（依赖方向、占位契约、仓库卫生、CI 契约）；只允许标准库，不产生第三方包，不随产品分发。
- **GitHub Actions**：执行 CI 门禁并回传结论。
- **cargo-insta**：快照校验；骨架期无快照，须能空跑通过。
- **trunk / tauri-cli**：WASM 与桌面壳构建工具，**骨架期不接入**，CI 中显式跳过。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor 开发者 as Dev
actor "AI 协作者" as AI
actor 评审者 as Rev

rectangle "工程骨架（T-06 交付物）" as Skeleton {
}

node "Rust 工具链\nrustup / cargo" as Toolchain
node "cargo-nextest\ncargo-deny\ncargo-insta" as Aux
node "just" as Just
node "Python 3 (>=3.11)\n校验脚本运行时" as Py
node "GitHub Actions" as CI

Dev --> Just : 发起任务
AI --> Just : 发起任务 / 自检
Just --> Toolchain : cargo 子命令
Just --> Aux : 检查工具
Just --> Py : python3 -B 校验脚本
CI --> Skeleton : 拉取并构建
Skeleton --> CI : 门禁结论（绿/红）
CI --> Rev : PR 检查结果
Rev --> Skeleton : 依赖方向复核
@enduml
```

图中不展示 crate 内部结构、不展示数据库与缓存等运行时组件。

---

# 4. DFX 约束

## 4.1 性能

1. 骨架期 `cargo check --workspace --all-targets` 在 8 核 / 16GB 参考机上，依赖已就绪时冷编译 ≤ 120 秒；首次含依赖下载不计入，但必须报告实测值。
2. 单次 CI 门禁（fmt + clippy + nextest + deny）在缓存命中时 ≤ 10 分钟。
3. `cargo metadata --no-deps` 与依赖方向断言单次执行 ≤ 5 秒。

## 4.2 可靠性

1. 同一 commit 连续两次执行 `just check` 与 `just test`，结果必须一致（确定性）。
2. 每个 crate 单独执行 `cargo check -p <crate>` 必须成功，不得依赖其他成员先被构建。
3. 骨架期 `nextest` 的真实用例数允许为 0，但必须打印真实计数；`0 tests run` 视为通过，**禁止**为凑数写空断言测试。

## 4.3 安全性

1. 仓库内不得出现任何密钥、Token、账号凭据、云服务 endpoint。
2. `cargo deny check` 必须通过；`deny.toml` 必须存在且许可证白名单与安全策略可执行。
3. 不得出现 `createWorkBuddyCloud` 字样（除未来的 `ui/bridge/bridge.js`）；骨架期仓库中该字样出现次数必须为 0。

## 4.4 可维护性

1. 每个 crate 必须有一行 crate 级职责注释，并显式写出"本 crate 不做什么"。
2. `justfile` 是唯一命令入口；CI 步骤与 `development.md` §8 一一对应。
3. CI 中暂不执行的步骤（`trunk build`、`cargo tauri build`）必须显式标注为 skipped 并写明启用任务编号，不得省略、不得伪造为已执行。
4. 依赖方向校验必须单点实现（一处脚本或一处 just 任务），禁止 CI 与本地各写一套；该脚本位于 `scripts/`，语言为 Python 3 标准库（§5.5.1-7）。**单点性指判定逻辑仅一处**：`scripts/` 下的共享模块只允许提供数据读取、文件枚举与输出格式，不得包含任何判定分支。

## 4.5 兼容性

1. 全部 crate 统一 `edition = "2024"`，MSRV 固定 1.85。
2. `rust-toolchain.toml` 必须锁定 channel 与所需组件，保证本地与 CI 使用同一工具链。
3. workspace 成员集合的增删必须同步修订本规格 §5.1 与 §6.1，否则视为规格漂移。
4. 平台覆盖：macOS 与 Linux 上 `just check`、`just test` 必须可运行；Windows 仅要求 `cargo check` 通过，`just` 与 CI 差异须记录。
5. `python3 >= 3.11` 为开发与 CI 的运行时前置（`scripts/` 校验脚本依赖 3.11 起提供的标准库能力）；当 python3 缺失或版本低于 3.11 时，`just setup` 必须以非零退出码明确报告，且 CI 日志必须打印 `python3 --version` 的真实输出。T-06 阶段 CI 端 Python 版本尚未锁定（缺口 G-15），不得声称已锁定。

---

# 5. 核心能力

## 5.1 Workspace 与成员边界

### 5.1.1 业务规则

1. **成员集合精确性**：workspace 成员必须精确为下表 9 个 crate，路径位于 `crates/` 下，名称与职责一一对应。
   a. 验收条件：当执行 `cargo metadata --no-deps --format-version 1` 时，系统应当返回恰好 9 个包，且包名集合等于 `{sc-core, sc-parser, sc-index, sc-gateway, sc-store, sc-tools, sc-agent, sc-ingest, sc-cli}`。（EARS：普遍型）
2. **职责映射**：每个 crate 的骨架必须声明其对应组件编号与明确不做事项。
   a. 验收条件：当检查任一 crate 的 `src/lib.rs`（`sc-cli` 为 `src/main.rs`）时，系统应当存在说明职责与边界的 crate 级注释。（EARS：普遍型）

| crate | 对应组件 | 骨架期声明的职责 | 骨架期声明的"不做" |
| --- | --- | --- | --- |
| `sc-core` | A7 | 实体、树操作、FSRS、错误类型、ID 规则 | 无任何 IO |
| `sc-parser` | A6 | 正文抽取、PDF/DOCX/MD 解析、图片预处理 | 不调用模型 |
| `sc-index` | A8 | 分词、术语归一、倒排召回、相似度 | 不持久化 |
| `sc-gateway` | A3 | 模型网关 trait + Bridge 实现、能力路由、错误映射、积分记账 | 不构造 prompt |
| `sc-store` | A9 | 云表读写封装、redb 缓存、积分账本 | 不写业务 SQL |
| `sc-tools` | A5 | 15 个工具的 schema 与实现 | 不直连云服务 |
| `sc-agent` | A4 | 运行时、状态机、上下文预算 | 不含工具实现 |
| `sc-ingest` | A1（局部） | axum 本地接收 | 不含业务规则 |
| `sc-cli` | 无（工具链入口） | 无头 CLI：parse / extract / plan / replay | 骨架期不实现子命令逻辑 |

3. **入口最小性**：库 crate 必须提供 `src/lib.rs`，`sc-cli` 必须提供 `src/main.rs`；每个入口必须可被 `cargo check` 编译。
   a. 验收条件：当对任意 crate 执行 `cargo check -p <crate>` 时，系统应当以退出码 0 结束。（EARS：普遍型）
4. **禁止越界成员**：`apps/*` 与 `ui/*` 不得出现在 workspace 成员中。
   a. 验收条件：当成员集合被增补进 `apps/*` 或 `ui/*` 时，依赖方向断言应当失败并指出"该路径属 T-01 / T-24 范围"。（EARS：异常型）
5. **禁止第 10 个 crate**：不得新增第 10 个业务 crate。
   a. 验收条件：若新增 crate 目录，则 `cargo metadata` 的包数断言应当失败，直到本规格 §5.1 与 §6.1 被修订。（EARS：异常型）
6. **禁止空壳外的业务代码**：骨架期各 crate 不得包含业务函数、数据模型实现、外部调用。
   a. 验收条件：当审查骨架 diff 时，系统应当不包含任何属于 F1–F8 的业务逻辑；出现即判为范围越界。（EARS：普遍型）
7. **禁止 `apps/extension/package.json` 之外的 package 清单**：骨架期仓库内不得存在任何 `package.json`。
   a. 验收条件：当扫描仓库文件时，`package.json` 的数量应当为 0。（EARS：普遍型）

### 5.1.2 交互流程

```plantuml
@startuml
actor 开发者 as Dev
participant "just" as J
participant "cargo" as C
participant "workspace 清单" as W

Dev -> J : just setup
J -> C : 校验工具链与 9 个成员存在
C -> W : 读取 members
W --> C : 成员列表
C --> J : 9 个成员已就绪
J --> Dev : 环境就绪 / 明确缺失项报告
Dev -> J : just check
J -> C : fmt --check
J -> C : clippy --workspace --all-targets
J -> C : deny check
C --> J : 各步骤退出码
J --> Dev : 绿（0）或首个失败步骤摘要
@enduml
```

### 5.1.3 异常场景

1. **成员缺失或名称拼写错误**
   a. 触发条件：9 个 crate 中任一缺失，或名称与上表不一致。
   b. 系统行为：`just setup` 与依赖断言均失败，列出缺失/不匹配项，不自动创建（避免掩盖结构决策）。
   c. 用户感知：非零退出码 + 明确缺失清单。
2. **多出一个成员**
   a. 触发条件：`crates/` 下出现第 10 个目录并被加入 members。
   b. 系统行为：成员数断言失败，提示需先修订规格。
   c. 用户感知：非零退出码 + "成员数期望 9，实际 N"。
3. **工具链未安装**
   a. 触发条件：本机缺少 rustup / cargo / just。
   b. 系统行为：`just setup` 输出对应安装指引（`rustup toolchain install stable`、`cargo install just`），不尝试静默降级。
   c. 用户感知：非零退出码 + 可照做的安装命令。
4. **`cargo check` 编译失败**
   a. 触发条件：任一 crate 骨架无法编译。
   b. 系统行为：CI 与本地均红，输出首个错误位置。
   c. 用户感知：退出码非 0，PR 不可合并。

## 5.2 依赖方向约束

### 5.2.1 业务规则

1. **`sc-core` 叶子约束**：`sc-core` 必须不依赖 workspace 内任何其他 crate。
   a. 验收条件：当执行 `cargo tree -p sc-core` 时，输出应当不包含任何 `sc-*` 成员。（EARS：普遍型）
2. **`sc-core` 依赖树纯度**：`sc-core` 的依赖树必须不出现 `reqwest`、`tokio`、`tauri`。
   a. 验收条件：当对 `cargo tree -p sc-core` 输出检索上述三个名称时，命中数应当为 0。（EARS：异常型）
3. **允许依赖边**：workspace 内依赖必须落在下表内，未登记边一律禁止。

| crate | 允许依赖的 workspace crate | 依据 |
| --- | --- | --- |
| `sc-core` | 无 | architecture.md §2「`sc-core` 不依赖任何其他 crate」 |
| `sc-parser` | `sc-core` | 复用错误与 ID 类型 |
| `sc-index` | `sc-core` | 术语归一所依赖的领域类型 |
| `sc-gateway` | `sc-core` | 错误映射所依赖的领域错误类型 |
| `sc-store` | `sc-core`, `sc-gateway` | A9 经网关访问云服务 |
| `sc-tools` | `sc-core`, `sc-parser`, `sc-index`, `sc-store`, `sc-gateway` | architecture.md §2 A5 |
| `sc-agent` | `sc-core`, `sc-tools` | architecture.md §2 A4；**不得依赖 `sc-store`** |
| `sc-ingest` | `sc-core` | 作业与 ID 类型 |
| `sc-cli` | 全部业务 crate | development.md §3.1 无头入口 |

   a. 验收条件：当比对实际依赖边与上表时，差集必须为空；任何差集条目应当被列出并判定失败。（EARS：普遍型）
4. **反向依赖禁令**：下层 crate 不得依赖上层 crate；`sc-tools` 不得依赖 `sc-agent`，`sc-store` 不得依赖 `sc-tools`。
   a. 验收条件：当实际依赖图出现 `sc-tools → sc-agent` 或 `sc-store → sc-tools` 等反向边时，系统应当失败。（EARS：异常型）
5. **R3 结构性保证**：`sc-agent` 不得依赖 `sc-store`，Agent 只能经工具层访问存储。
   a. 验收条件：当 `cargo tree -p sc-agent` 输出包含 `sc-store` 时，门禁应当失败并提示 agent.md R3。（EARS：异常型）
6. **新增内部依赖需登记**：新增或删除任一依赖边必须先同步本表。
   a. 验收条件：若实际依赖边未登记，则依赖断言失败并要求修订 §5.2。（EARS：异常型）
7. **外部依赖最小化**：骨架期不得引入网络客户端、异步运行时、GUI 框架的实际能力依赖（可在 `sc-gateway`/`sc-store`/`sc-ingest` 后续任务再引）。
   a. 验收条件：当检查各 crate 的依赖声明时，骨架期除工具链与最小类型依赖外不应有重量级依赖；任何新增须先问。（EARS：普遍型）
8. **未使用依赖 lint 的时序**：骨架期不启用 `unused_crate_dependencies`，避免与预声明结构边冲突；T-07 起必须启用。
   a. 验收条件：当进入 T-07 任务时，`clippy` 配置应当包含该 lint；在 T-06 验收时该项标记为"待启用"。（EARS：状态驱动型）

### 5.2.2 交互流程

```plantuml
@startuml
actor 评审者 as Rev
participant "just verify-deps" as V
participant "cargo metadata" as M
participant "cargo tree" as T
participant "允许依赖矩阵" as A

Rev -> V : 执行依赖方向校验
V -> M : 读取成员与依赖声明
M --> V : 实际依赖边集合
V -> T : 查询 sc-core / sc-agent 依赖树
T --> V : 依赖树文本
V -> A : 与允许矩阵求差集
A --> V : 未登记边 / 缺失叶子约束
V --> Rev : 通过，或逐条列出违规边与依据
@enduml
```

### 5.2.3 异常场景

1. **`sc-core` 出现工作区依赖**
   a. 触发条件：`sc-core` 声明了对任一 `sc-*` 的依赖。
   b. 系统行为：立即失败，禁止"先依赖后拆"的过渡写法。
   c. 用户感知："sc-core 必须是叶子（architecture.md §2）"。
2. **`sc-core` 依赖树出现禁用库**
   a. 触发条件：间接依赖引入 `reqwest` / `tokio` / `tauri`。
   b. 系统行为：失败并输出完整依赖链，指向引入点。
   c. 用户感知：违规链 + 建议移除来源。
3. **循环依赖**
   a. 触发条件：两个 crate 互相依赖或形成环。
   b. 系统行为：`cargo metadata` 阶段即失败，CI 红。
   c. 用户感知：环上的 crate 列表。
4. **未登记边**
   a. 触发条件：PR 引入矩阵外依赖。
   b. 系统行为：失败并提示"需修订本规格 §5.2 并说明依据"。
   c. 用户感知：违规边 + 最接近的合法依据。

## 5.3 统一命令入口

### 5.3.1 业务规则

1. **必须实装的任务**：`setup`、`check`、`test`、`verify-deps` 必须真实可执行并成功。
   a. 验收条件：当依次执行 `just setup`、`just check`、`just test`、`just verify-deps` 时，四个任务应当全部以退出码 0 结束。（EARS：普遍型）
2. **`check` 组合**：`just check` 必须依次执行 `cargo fmt --all -- --check`、`cargo clippy --workspace --all-targets -- -D warnings`、`cargo deny check`。
   a. 验收条件：当人为制造一处格式错误时，`just check` 应当失败并停在 fmt 步骤；当人为制造一条 clippy warning 时，应当停在该步骤并给出 warning 原文。（EARS：事件驱动型）
3. **`test` 组合**：`just test` 必须执行 `cargo nextest run --workspace`。
   a. 验收条件：当执行 `just test` 时，输出应当包含真实测试计数（骨架期为 `0 tests run`），退出码为 0。（EARS：普遍型）
4. **占位命令必须显式失败**：`test-regress`、`ui-dev`、`dev`、`build`、`build-mobile` 必须存在，且以非零退出码 + 提示 + 对应任务编号失败。
   a. 验收条件：当执行任一占位命令时，退出码应当非 0，输出应当包含"未实现"与启用任务编号（`test-regress`→RT 用例与 T-20 起、`ui-dev`→T-24、`dev`/`build`→T-01、`build-mobile`→T-34）。（EARS：异常型）
5. **禁止静默成功**：占位命令不得返回 0，不得只打印 "skip" 后成功。
   a. 验收条件：若任一占位命令退出码为 0，则门禁判定失败。（EARS：异常型）
6. **单一入口**：CI 与文档中的命令必须通过 `just` 任务调用，不得在 CI 中另写一套等价命令。
   a. 验收条件：当检查 CI 工作流时，构建与测试步骤应当引用 `just check` / `just test`，或引用与 `justfile` 同一份脚本。（EARS：普遍型）
7. **路径可移植**：`justfile` 不得出现绝对路径或本机用户名。
   a. 验收条件：当检索 `justfile` 中的 `/Users/`、`/home/` 等绝对路径时，命中数应当为 0。（EARS：普遍型）
8. **`--dry-run` 零副作用**（骨架期不实现，但必须不被破坏）：后续 `sc-cli` 的 dry-run 语义不得在骨架期被写死为"跳过校验"。
   a. 验收条件：骨架期 `sc-cli` 不含任何可执行子命令逻辑，故该项标记为"未验证"，不计入 T-06 通过项。（EARS：状态驱动型）

### 5.3.2 交互流程

```plantuml
@startuml
actor 开发者 as Dev
participant "justfile" as J
participant "fmt" as F
participant "clippy" as L
participant "nextest" as N
participant "deny" as D

Dev -> J : just check
J -> F : --check
F --> J : 0 / 非 0（停）
J -> L : -D warnings
L --> J : 0 / 非 0（停）
J -> D : deny check
D --> J : 0 / 非 0（停）
J --> Dev : 全绿或首个失败步骤
Dev -> J : just test
J -> N : run --workspace
N --> J : 计数 + 退出码
J --> Dev : 结果
@enduml
```

### 5.3.3 异常场景

1. **`just` 未安装**
   a. 触发条件：本机无 `just` 可执行文件。
   b. 系统行为：无法进入任务入口；`docs` 与 CI 提示 `cargo install just`。
   c. 用户感知：命令不存在 + 安装命令。
2. **占位命令被改成成功**
   a. 触发条件：为让流水线"看起来绿"而把占位命令改为 `exit 0`。
   b. 系统行为：CI 中的占位命令契约检查（期望非零）失败。
   c. 用户感知："占位命令返回 0，违反骨架期契约"。
3. **命令输出被吞掉**
   a. 触发条件：使用 `>/dev/null` 掩盖门禁输出。
   b. 系统行为：评审拒绝；CI 日志必须保留失败原文。
   c. 用户感知：日志缺失即视为缺陷。

## 5.4 CI 门禁

### 5.4.1 业务规则

1. **必过步骤**：CI 必须包含并强制执行 `fmt --check`、`clippy -D warnings`、`nextest --workspace`、`deny check` 四步。
   a. 验收条件：当任一步骤失败时，工作流结论应当为失败（红），PR 不可合并。（EARS：普遍型）
2. **骨架期可选的快照步骤**：`cargo insta test --check` 必须在无快照时通过；若未启用 insta，则必须显式标注 skipped 与启用任务编号。
   a. 验收条件：当骨架期无快照文件时，该步骤应当以 0 通过或标注 skipped，不得报"无快照即失败"。（EARS：可选型）
3. **待启用步骤必须显式声明**：`trunk build --release` 与 `cargo tauri build --no-bundle` 在骨架期必须显式标注 skipped，并写明启用任务（T-24 / T-01）。
   a. 验收条件：当查看 CI 工作流时，两步应当存在且带 `skipped` 标记与任务编号，或存在等价注释；缺一即判为"伪绿"。（EARS：状态驱动型）
4. **禁止掩盖失败**：CI 不得使用 `continue-on-error: true` 或 `|| true` 包裹必过步骤。
   a. 验收条件：当检索工作流文件时，必过四步不得出现上述写法。（EARS：异常型）
5. **触发范围**：工作流必须在 PR 与 `main` push 上均触发。
   a. 验收条件：当打开 PR 与向 `main` push 时，工作流均应当被触发。（EARS：事件驱动型）
6. **缓存**：CI 必须缓存 Cargo 注册表与 `target/`，缓存键包含工具链版本与锁文件哈希。
   a. 验收条件：当同一提交重复运行时，第二次应当命中缓存且总时长下降；缓存键不匹配时应当重建而非失败。（EARS：可选型）
7. **工具链一致性**：CI 必须依据 `rust-toolchain.toml` 安装工具链，不得在 CI 内另行固定其他版本。
   a. 验收条件：当 CI 运行时，实际 rustc 版本应当与 `rust-toolchain.toml` 声明一致，并在日志中打印版本号。（EARS：普遍型）
8. **绿的定义**：骨架期"CI 全绿"必须同时满足：四步通过、两项待启用步骤显式 skipped、占位命令契约检查通过。
   a. 验收条件：当且仅当上述全部满足时，T-06 的 CI 项才算达成；缺任一项只能记为部分完成。（EARS：状态驱动型）

### 5.4.2 交互流程

```plantuml
@startuml
participant "GitHub Actions" as CI
participant "just" as J
participant "PR 门禁" as G
actor 评审者 as Rev

CI -> CI : 读取 rust-toolchain.toml
CI -> J : just check
J --> CI : fmt + clippy + deny 结论
CI -> J : just test
J --> CI : nextest 计数与结论
CI -> G : 汇总（必过四项）
CI -> CI : 两项构建步骤显式跳过
CI --> Rev : 绿 / 红 + 失败步骤原文
@enduml
```

### 5.4.3 异常场景

1. **格式或 clippy 失败**
   a. 触发条件：提交未格式化或存在 warning。
   b. 系统行为：CI 红，输出具体文件与行号。
   c. 用户感知：可直接照提示修复。
2. **deny 失败**
   a. 触发条件：许可证不在白名单、或存在漏洞公告、或 `deny.toml` 缺失。
   b. 系统行为：CI 红，输出命中的依赖与违规类型。
   c. 用户感知：需改 `deny.toml` 或换依赖（换依赖须先问）。
3. **工具链漂移**
   a. 触发条件：本地使用 nightly 而 CI 使用锁定版本，导致 clippy 结果不同。
   b. 系统行为：CI 以锁定版本为准；本地差异须记录，不得以"本机能过"作为通过依据。
   c. 用户感知：日志打印版本号，便于对账。
4. **步骤被 `|| true` 包裹**
   a. 触发条件：为让 PR 过而掩盖失败。
   b. 系统行为：评审拒绝合并，视为门禁缺陷。
   c. 用户感知：需恢复强制失败。

## 5.5 允许的非 Rust 代码范围

### 5.5.1 业务规则

> 口径说明：第 1–3 条区分**业务代码**与**工程工具脚本**，二者定义见 §2。L1–L5 的层归属对**扫描范围内**的文件成立；扫描根排除 `docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/` 属**已确认项 A0-4**（2026-11-16 用户确认），文件按 L1–L5 归层——**已确认（2026-11-16），AC-10 可按 I-1…I-4 判绿**。

1. **业务代码白名单原则**：业务代码（承载 F1–F9 功能、随产品分发的代码与运行期资源）的语言必须为 Rust；development.md §1.1 的四类非 Rust 位置仅作为后续任务的**例外登记**：`ui/bridge/bridge.js`、`apps/extension/*`、`apps/mobile` 原生（Swift/Kotlin）、`ui/styles/*.css`。
   a. 验收条件：当业务代码中出现四类之外的 `.js/.ts/.tsx/.css/.swift/.kt` 时，检查应当失败；工程工具脚本（`scripts/**`）与配置、文档**不属于业务代码**，其语言约束按 §5.5.1-7 判定。（EARS：异常型）
2. **骨架期实际允许的文件类型（按语言层判定）**：不再维持扁平白名单，一律按 §5.5.1-7 的 L1–L5 分层规则判定——L1 **源码文件**仅 `*.rs`（`crates/*/Cargo.toml` 属清单文件，不计入源码）；L2 源码文件仅 `*.py`（`scripts/pyproject.toml` 属清单文件）；L3 为 `*.toml`、`*.yml/*.yaml`、`justfile`、`*.lock`、`.gitignore`；L4 为 `*.md`（只登记类型）；L5 一律禁止。
   a. 验收条件：当扫描仓库文件时，每个文件应当归入 L1–L5 之一且扩展名属于该层允许集合；未归层或越界者逐条列出（含路径与所属层）并判定失败。（EARS：普遍型）
3. **骨架期禁止的产物**：不得存在 `package.json`、`node_modules`、`*.js`、`*.ts`、`*.tsx`、`*.css`、`*.swift`、`*.kt`、`*.sh`。
   a. 验收条件：当检索上述文件时，命中数应当为 0；其中 `*.sh` 同样必须为 0（L2 工具层只允许 `.py`，见 §5.5.1-7）。（EARS：普遍型）
4. **四类非 Rust 代码的引入时序**：`bridge.js` 属 T-02，`apps/extension` 属 T-12，`apps/mobile` 属 T-34，`ui/styles` 属 T-24；T-06 一律不创建。
   a. 验收条件：若 T-06 交付中出现上述路径，则判定为范围越界。（EARS：异常型）
5. **第二模型通道禁令**：除 `bridge.js` 外不得出现 `createWorkBuddyCloud`、`/.cloud/llm/`、任何 API Key 字段。
   a. 验收条件：当检索上述关键字（排除未来 bridge.js）时，命中数应当为 0。（EARS：异常型）
6. **CSS 魔法值禁令（后续生效）**：`ui/styles` 只允许 token，不允许字面量色值。
   a. 验收条件：骨架期无 `ui/` 目录，该项标记为"未验证"；T-24 起生效。（EARS：状态驱动型）
7. **工程工具脚本的语言与语言层（新增条款 N1）**：`scripts/**` 为工程工具层（不随产品分发、不进构建产物），其源码只允许 `*.py`。仓库文件按**最长前缀**归入下列五层，且必须满足该层的语言约束：
   - **L1 业务实现**（`crates/**`）：源码仅 `*.rs`，清单仅 `Cargo.toml`；
   - **L2 工程工具**（`scripts/**`）：源码仅 `*.py`，清单仅 `pyproject.toml`；
   - **L3 门禁与配置**（仓库根的非目录文件与 `.github/**`）：`*.toml`、`*.yml/*.yaml`、`justfile`、`*.lock`、`.gitignore`；
   - **L4 文档**（未被 L1–L3 更具体路径模式命中的 `*.md`）：只登记类型，不做内容判定；
   - **L5 平台绑定**（`ui/bridge/bridge.js`、`apps/extension/**`、`apps/mobile/{ios,android}/**`、`ui/styles/**`）：T-06 内一律不得存在。
   a. 验收条件：当扫描仓库文件时，每个文件应当按最长前缀归入 L1–L5 之一且满足该层类型约束；未归层或类型越界者逐条列出（含路径与所属层）并判定失败；命中 L5 者额外提示归属任务（T-02 / T-12 / T-34 / T-24）。（新增条款 N1 · EARS 类型：普遍型 · 不计入 44 条基线）
8. **工具脚本零第三方依赖（新增条款 N2）**：`scripts/` 下的工具脚本的依赖声明必须为空（`dependencies = []`），导入只允许 Python 3 标准库，`requires-python` 必须不低于 3.11。
   a. 验收条件：当检查 `scripts/pyproject.toml` 的 `dependencies` 时，其值应当为空列表；当检索任一 `.py` 文件的导入语句时，非标准库导入的命中数应当为 0；任一条件不成立即判定失败。（新增条款 N2 · EARS 类型：普遍型 · 不计入 44 条基线）

### 5.5.2 交互流程

```plantuml
@startuml
actor 评审者 as Rev
participant "文件白名单检查" as W
participant "仓库文件清单" as F

Rev -> W : 执行文件类型检查
W -> F : 枚举受版本控制文件
F --> W : 文件清单
W -> W : 按 L1–L5 最长前缀归层
W -> W : 比对层内允许集合 / 黑名单
W --> Rev : 通过，或列出越界文件、所属层与依据（§5.5.1-7）
@enduml
```

### 5.5.3 异常场景

1. **出现 TypeScript 业务文件**
   a. 触发条件：为方便而引入 `.ts`。
   b. 系统行为：失败，提示"业务语言为 Rust（R4），TypeScript 不在白名单"。
   c. 用户感知：越界文件路径 + 规则引用。
2. **出现 `package.json`**
   a. 触发条件：误执行 `npm init`。
   b. 系统行为：失败；`package.json` 仅允许于 `apps/extension`，且属 T-12。
   c. 用户感知：需删除并说明。
3. **出现云调用关键字**
   a. 触发条件：在 Rust 侧手写云路径或 SDK 名。
   b. 系统行为：失败，提示 R1。
   c. 用户感知：命中文件与行号。
4. **出现 `.sh` 工具脚本**
   a. 触发条件：为图省事在 `scripts/` 下新增 `.sh` 脚本，或把校验逻辑改用 shell 实现。
   b. 系统行为：判定失败，提示"L2 工程工具层只允许 `.py`（§5.5.1-7）"，不自动删除文件、不静默降级。
   c. 用户感知：越界文件路径 + 所属层 + 条款编号。
5. **工具脚本引入第三方依赖**
   a. 触发条件：`scripts/pyproject.toml` 的 `dependencies` 非空，或在任一 `.py` 中导入非标准库包。
   b. 系统行为：判定失败，提示"工具脚本必须零第三方依赖（§5.5.1-8）"，不尝试自动安装或屏蔽。
   c. 用户感知：依赖名 / 导入语句所在文件与行号。

## 5.6 T-06 验收口径

### 5.6.1 业务规则

1. **验收必须可复现**：每条验收项必须给出命令、期望结果与证据形式；不接受"看起来没问题"。
   a. 验收条件：当提交 T-06 验收报告时，每一项应当附命令原文、退出码与关键输出片段。（EARS：普遍型）
2. **计数必须真实**：成员数、测试数、违规数必须来自命令输出，不得人工填写估计值。
   a. 验收条件：当报告写"9 个成员"时，应当能由 `cargo metadata` 输出复核。（EARS：普遍型）
3. **未达成项必须显式列出**：任何未实现、未验证、待启用项必须进入"覆盖缺口"清单，不得用模糊表述带过。
   a. 验收条件：当存在 `trunk`/`tauri`/`insta`/占位命令等未验证内容时，报告应当逐条列出，并标注启用任务编号。（EARS：状态驱动型）
4. **通过定义**：T-06 达成必须同时满足 §5.6.2 全部 12 项。
   a. 验收条件：当任一必过项失败时，T-06 状态应当保持"进行中"，不得标"完成"。（EARS：状态驱动型）

### 5.6.2 验收清单

| # | 命令 | 期望 | 证据形式 |
| --- | --- | --- | --- |
| A1 | `cargo metadata --no-deps --format-version 1` | 9 个包，名称集合精确匹配 | 包名列表 + 计数 9 |
| A2 | `cargo check --workspace --all-targets` | 退出码 0 | 命令日志 |
| A3 | `cargo check -p <crate>` × 9 | 9 次均退出码 0 | 9 条日志摘要 |
| A4 | `cargo tree -p sc-core` | 无 `sc-*`、无 `reqwest/tokio/tauri` | 命中数 0 的断言输出 |
| A5 | `just verify-deps` | 实际依赖边 ⊆ 允许矩阵 | 差集为空 + 退出码 0 |
| A6 | `cargo tree -p sc-agent` | 不含 `sc-store` | 命中数 0 |
| A7 | `just check` | 退出码 0 | 三步摘要 |
| A8 | `just test` | 退出码 0，打印真实计数（骨架期为 `0 tests run`） | 计数行 + 退出码 |
| A9 | `just test-regress` / `ui-dev` / `dev` / `build` / `build-mobile` | 均非 0，含"未实现 + 任务编号" | 5 条退出码 + 提示片段 |
| A10 | 非 Rust 文件扫描（L1–L5 分层） | 黑名单命中 0；且不变量 I-1 `rust_sources=9`、I-2 `tool_sources=16`、I-3 `non_rust_sources=16 all_in=tool_layer`、I-4 `forbidden_hits=0` 四项计数全部成立 | 文件清单 + I-1…I-4 四行计数证据 |
| A11 | `createWorkBuddyCloud` / `/.cloud/llm/` 检索 | 命中 0 | 计数 0 |
| A12 | CI 工作流检查 | 必过四步存在；两项构建步骤显式 skipped；无 `continue-on-error` | 工作流片段 |

> **注 1**：A10 中的 `I-1…I-4` 是**跨层不变量编号**（对应 §5.5.1-7 的语言层），与 §1.2 的核心输入编号 `I-1…I-6` 不属同一体系，引用时必须带章节。
> **注 2**：§5.5.1-7/-8 为 v1.2 新增条款（N1/N2），验收落点均为 A10，**不新增验收项**；`A1–A12` 的 12 项分母、§5.6.1-4 的通过定义与 §5.7.1-2 的进度公式保持不变。S-07（是否增列 A13 `verify-self`）**已裁决：不计入，分母保持 12**（2026-11-16）。
> **注 3**：I-1/I-2 的计数（9 / 16）是 2026-11-16 实测基线；成员或脚本增删时，必须同步修订 §5.1.1 与本注基线，否则视为规格漂移（§4.5-3）。

### 5.6.3 交互流程

```plantuml
@startuml
actor 开发者 as Dev
participant "验收清单" as L
participant "仓库" as R
participant "验收报告" as P

Dev -> L : 逐项执行 A1..A12
L -> R : 运行命令 / 读取文件
R --> L : 真实输出
L -> P : 记录命令、退出码、计数
P --> Dev : 通过项 / 未通过项 / 覆盖缺口
@enduml
```

### 5.6.4 异常场景

1. **某项无法在当前环境验证**
   a. 触发条件：本机缺少 `cargo-nextest` / `cargo-deny` / 网络受限导致依赖拉取失败。
   b. 系统行为：该项记为"未验证"，写入覆盖缺口，不记为通过；T-06 不得标"完成"。
   c. 用户感知：缺口清单 + 补齐所需命令。
2. **CI 只能本地模拟**
   a. 触发条件：无 GitHub 远端，无法真实触发工作流。
   b. 系统行为：说明为"本地等价校验"，并列出未覆盖项（缓存命中、PR 事件、分支保护）。
   c. 用户感知：明确区分"已真实运行"与"本地等价校验"。
3. **验收证据与结论不一致**
   a. 触发条件：报告写"通过"但退出码非 0。
   b. 系统行为：判定为验收缺陷，退回重做。
   c. 用户感知：不一致条目清单。

## 5.7 文档与任务状态同步

### 5.7.1 业务规则

1. **只更新任务状态**：T-06 完成时只更新 `docs/todo.md` 中 T-06 的状态与进度，不改动其他文档内容。
   a. 验收条件：当提交变更时，`docs/` 的 diff 应当仅涉及 T-06 行与 §0 快照的必要字段。（EARS：普遍型）
2. **进度按验收项数计**：进度百分比必须按 §5.6.2 的 12 项通过数计算。
   a. 验收条件：当 12 项全过时，进度应当为 100%；只过 10 项时为 83%（向下取整），不得填估计值。（EARS：普遍型）
3. **文档冲突升级**：发现文档互相矛盾时按 `project-overview.md` > `architecture.md` > `development.md` > 其他排序，仍无法判断则停下来问人。
   a. 验收条件：当存在冲突时，应当产出冲突条目与优先级判断，不得自行裁决后直接改代码。（EARS：异常型）

### 5.7.2 交互流程

```plantuml
@startuml
actor "AI 协作者" as AI
participant "docs/todo.md" as T
participant "验收清单" as L

AI -> L : 汇总 12 项结果
L --> AI : 通过数 N / 12
AI -> T : 更新 T-06 状态与进度
T --> AI : 已同步
@enduml
```

### 5.7.3 异常场景

1. **任务未达 100% 却标完成**
   a. 触发条件：为收尾而提前标"完成"。
   b. 系统行为：按 todo.md §7 维护规则判定为违规，退回"进行中"。
   c. 用户感知：未通过项列表。
2. **顺手改了其他文档**
   a. 触发条件：PR 混入 design/architecture 的非必要改动。
   b. 系统行为：要求拆分 PR，T-06 只保留任务状态改动。
   c. 用户感知：超范围 diff 清单。

---

# 6. 数据约束

## 6.1 Workspace 清单

1. **成员集合**：必须精确为 9 项，路径形如 `crates/<name>`；顺序不影响判定，集合相等即可。
2. **成员命名**：必须为 `sc-core`、`sc-parser`、`sc-index`、`sc-gateway`、`sc-store`、`sc-tools`、`sc-agent`、`sc-ingest`、`sc-cli`；禁止别名、禁止 `sc_core` 形式。
3. **版本一致性**：9 个 crate 的版本号必须一致（骨架期统一为初始版本）；禁止成员各自漂移。
4. **edition**：全部成员必须为 `2024`。
5. **工具链约束**：必须存在 `rust-toolchain.toml`，锁定 channel 与组件；内容不得为空。
6. **不允许的成员**：`apps/*`、`ui/*`、任何测试专用伪造 crate、任何 `examples/` 作为独立成员。
7. **禁止重复声明**：同一 crate 不得同时出现在根清单与成员清单中导致重复编译。

## 6.2 Crate 骨架

1. **入口文件**：库 crate 必须有 `src/lib.rs`；`sc-cli` 必须有 `src/main.rs`；不得两者皆无。
2. **职责注释**：每个入口必须含 crate 级注释，写清职责、对应组件编号、明确不做事项；缺任一项即不合规。
3. **业务代码为零**：骨架期不得出现业务结构体、业务函数、外部调用、硬编码常量；允许出现的仅为注释、必要 `pub` 占位声明（如空模块）。
4. **依赖声明**：只能声明 §5.2 允许边内的 workspace 依赖；不得声明任何外部业务依赖。
5. **测试模块**：允许为空；不得为凑数写无断言测试；若存在测试，必须可在 `cargo nextest` 下运行。
6. **禁止 `unwrap()`**：骨架期若出现 `.unwrap()`，必须仅在 `#[cfg(test)]` 内（与本阶段实际无测试一致）。

## 6.3 justfile 任务

1. **任务名集合**：必须包含 `setup`、`check`、`test`、`verify-deps`、`test-regress`、`ui-dev`、`dev`、`build`、`build-mobile`；新增其他任务须说明用途。
2. **默认任务**：若定义 `default`，必须输出可用任务清单，不得执行构建。
3. **占位任务契约**：必须非零退出、必须包含"未实现"字样与任务编号、不得包含真实构建逻辑。
4. **路径**：不得出现绝对路径、个人目录、本机环境变量硬编码。
5. **依赖前置**：若 `check` 依赖 `verify-deps`，必须显式声明顺序，不得依赖未定义任务。

## 6.4 CI 工作流

1. **文件位置**：必须位于 `.github/workflows/` 下，文件名为 `ci.yml` 或等价语义名。
2. **触发**：必须包含 `pull_request` 与 `push`（分支 `main`）。
3. **步骤集合**：必须含 fmt、clippy、nextest、deny 四步；可选含 insta；必须含两项显式 skipped 的构建步骤说明。
4. **工具链**：必须读取 `rust-toolchain.toml`，并打印实际 `rustc` 版本。
5. **缓存**：必须缓存 Cargo 注册表与 `target/`，缓存键包含工具链版本与锁文件哈希。
6. **失败语义**：必过步骤不得被 `continue-on-error`、`|| true`、`set +e` 等方式降级。
7. **日志**：失败时必须保留失败步骤原文，不得整体重定向到 `/dev/null`。

## 6.5 依赖方向校验产物

1. **输入**：`cargo metadata --no-deps` 的成员与依赖声明、`cargo tree -p <crate>` 的依赖树。
2. **输出**：违规边列表（来源 crate、目标 crate、依据缺失原因）、`sc-core` 叶子结论、退出码。
3. **判定**：差集为空且两个专项断言（`sc-core` 纯度、`sc-agent` 不含 `sc-store`）通过，才输出 0。
4. **单点实现**：校验逻辑只能存在一处；本地任务与 CI 必须调用同一实现；该实现位于 `scripts/`，语言为 Python 3 标准库，且共享模块不得含判定逻辑（§4.4-4）。

---

# 附录 A 修订台账（v1.2 ｜ 2026-11-16）

> 本附录不参与章节编号，仅为审计留痕；不改动 §1–§6 的条款编号与 44 条 EARS 基线。

| 编号 | 原状态 | 本轮动作 | 落地位置 | 状态 |
| --- | --- | --- | --- | --- |
| **S-01** | §5.5.1-1 标题为"非 Rust **业务**代码"，而"业务代码"从未定义；`scripts/**/*.py` 被字面读作"四类之外的业务脚本"→ 自锁 | 按 `tasks.md` §0.5 **方案 A** 改写为"业务代码白名单原则"，显式声明工程工具脚本、配置、文档不属于业务代码，语言约束指向 §5.5.1-7 | §5.5.1-1 | 已应用 |
| **S-01b** | 无对应条款 | 新增 §5.5.1-7（工程工具脚本的语言与语言层），记为 **N1** | §5.5.1-7 | 已应用（新增） |
| **S-02** | §5.5.1-2 为扁平扩展名白名单，不含 `.rs`/`.py`，`check_file_whitelist` 无法引用 | 改为按 §5.5.1-7 的 L1–L5 分层判定，并区分"源码文件"与"清单文件" | §5.5.1-2 | 已应用 |
| **S-03** | §5.5.1-3 禁止清单无 `*.sh` | 禁止清单追加 `*.sh`；连带补齐 `*.tsx`（使 A10 的 I-4 命中集合与禁止清单同构） | §5.5.1-3 | 已应用 |
| **S-04** | §5.5 无工具脚本零第三方依赖条款 | 新增 §5.5.1-8（工具脚本零第三方依赖），记为 **N2** | §5.5.1-8 | 已应用（新增） |
| **S-05** | §3.2 无 Python，§1.2 无 python3 输入 | §3.2 增列 Python 3（>=3.11）；§1.2 增列输入 I-6；§3.3 上下文图同步增节点 | §1.2、§3.2、§3.3 | 已应用 |
| **S-06** | A10 证据为"黑名单命中 0，文件类型 ⊆ 白名单" | 改为不变量 I-1…I-4 四项计数（`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`） | §5.6.2 A10 | 已应用 |
| **S-07** | 12 项验收清单无"校验器自测" | **已裁决（2026-11-16）**：不计入——未增列 A13，未改变 12 项分母与进度公式 | §5.6.1-4、§5.6.2 注 2 | **已裁决：不计入，分母保持 12**（2026-11-16） |
| **S-08** | §4.4-4"一处脚本或一处 just 任务"未限定语言与单点性含义 | 补注脚本位于 `scripts/`、语言为 Python 3 标准库；单点性指**判定逻辑仅一处**，共享模块不得含判定 | §4.4-4、§6.5-4 | 已应用 |
| **S-09** | §4.5 只约束 Rust edition/MSRV/工具链/平台 | 新增 §4.5-5：`python3 >= 3.11` 为开发与 CI 前置，`just setup` 须显式报缺失，CI 须打印真实版本 | §4.5-5 | 已应用 |
| **S-10** | §2 无"语言层"概念 | 新增术语"语言层（L1–L5）"，并补"业务代码""工程工具脚本"以消除 S-01 的定义空白 | §2 | 已应用 |

**新增条款清单**：**N1 = §5.5.1-7**、**N2 = §5.5.1-8**。两条均**不计入 44 条 EARS 基线**，验收落点为 A10，不改变 `A1–A12` 分母。

**补丁勘误（落地时发现，按 `design.md` §2.1.3.6.2 校准）**：

1. `tasks.md` §0.5.1b / §0.5.2 的 L1、L2 只写"仅 `*.rs` / 仅 `*.py`"。若按字面执行，`crates/*/Cargo.toml`（9 个）与 `scripts/pyproject.toml`（1 个）都会被判违规——新口径下 AC-10 仍然必红，只是自锁位置从"`.py` 未被允许"换成"清单文件被当作源码"。`design.md` §2.1.3.6.2 明确区分"允许的源码语言"与"允许的清单/配置文件"，故 §5.5.1-2/-7 落地时显式区分**源码文件**与**清单文件**。
2. `tasks.md` §0.5.1b 的 L4 写"`*.md`，只登记类型"，但按最长前缀匹配，`crates/**/README.md` 会归入 L1 并因"非 `.rs`"判违规。§5.5.1-7 已限定 L4 只覆盖"未被 L1–L3 更具体路径模式命中的 `*.md`"，与 design 的分层算法一致。
3. `tasks.md` §0.5.3 的 I-4 命中集合含 `*.tsx`，而 spec §5.5.1-3 原清单无 `*.tsx`。已按 S-03 连带补齐，保证"禁止清单 = I-4 命中集合"同构。

**新口径下的实测风险（不属本轮修补范围，转 `design.md` / `tasks.md` 处理，如实登记不修饰）**：

1. 仓库根存在 `.DS_Store`（6148 字节），不在 L3 允许集合内。若扫描根按"仓库根的非目录文件"枚举，A10 会新增一条"未归层/越界"违规。需在扫描排除目录或 L3 白名单中显式处理，否则 AC-10 仍不可判绿（**A0-4 已于 2026-11-16 确认为扫描期排除，该项处理方式已固定**）。
2. `docs/` 内 3 个文件命中 `createWorkBuddyCloud`、`.codeartsdoer/` 存在 `package.json`；二者的排除依据 **A0-4（已于 2026-11-16 确认）**：扫描根排除 `docs/` 与 `.codeartsdoer/`。
3. 本机 `rustc`/`cargo` 为 1.99.1，锁定的 1.85.0 未安装（G-05）；缺 `just`、`cargo-nextest`、`cargo-deny`（G-02/G-03/G-04）。因此 A7/A8/A12 当前只能记为"未验证"。