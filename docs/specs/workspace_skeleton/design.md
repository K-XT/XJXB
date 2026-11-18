# 实现方案 · 工程骨架（T-06）

> 版本 **v1.2** ｜ 类型：增量架构设计（HOW） ｜ 依据：`spec.md` **v1.2**（`wc -l` 715 行 / 含末行无换行共 716 逻辑行 / **44 条 EARS 基线 + 2 条新增 N1/N2** / 7 项能力）
> 上游：[spec.md](./spec.md) · [docs/todo.md](../../../docs/todo.md) T-06 · [docs/architecture.md](../../../docs/architecture.md) §2 · [docs/development.md](../../../docs/development.md) §1–§3 §8 · [docs/agent.md](../../../docs/agent.md) §2 §4 §5
> 范围：只搭结构。本方案不包含任何 F1–F9 业务行为，不包含任何业务代码实现，不进入编码阶段。
>
> **v1.1 修订说明（2026-11-16，依据用户语言约束裁决）**：用户明确「主要开发语言为 Rust，但**并非仅限** Rust」。据此，v1.0 的「校验器用 POSIX sh」决定（原 D-4）作废，校验器载体改为 **Python 3 + 标准库**（`pyproject.toml` 的 `dependencies = []`）；并新增**语言分层白名单**机器规则，把「哪些必须是 Rust / 哪些允许非 Rust」变成可断言的规则表，而非散文约束。`spec.md` 中因此需要同步的条款集中登记在 **§2.9**（v1.2 已由需求层逐条应用，见下）。
>
> **v1.2 修订说明（2026-11-16，把本设计对齐到 `spec.md` v1.2）**：本轮**只改 `design.md`**，不改 `spec.md`、不改 `tasks.md`、不创建任何工程源码。对齐动作 6 项：①**§2.9** 十项同步清单逐项标注「v1.2 已应用 / 仍待裁决」，并补 N1/N2 的落地锚点；②**§2.7.1** EARS 映射保持**基线 44 条**口径不被污染，N1/N2 用独立编号与独立统计行标注；③**§2.7.2** 与 **§2.5.1** 的 AC-10 证据口径改引 `spec §5.5.1-2/-7/-8` 与 `A10` 的不变量 `I-1…I-4`；④**§2.1.3.6.2** 的 `LANGUAGE_LAYER_RULES` 对齐三处勘误（L1 区分源码 `.rs` / 清单 `Cargo.toml`、L2 区分源码 `.py` / 清单 `pyproject.toml`、L4 只覆盖未被 L1–L3 更具体模式命中的 `*.md`）；⑤**§1.2.3** 差异表增「v1.2 状态」列，D6/D9 标为已消除，D3/D4/D13 与 A0-4 保留；⑥**§2.6** 假设表标注 S-01/S-02/S-06 已裁决并应用、S-07 于 v1.2 时待裁决（2026-11-16 已裁决为"不计入"）。**裁决结果（2026-11-16，已回填）**：A0-1…A0-4、D-12、S-07 共 6 项已全部闭合——A0-1…A0-4 已确认、D-12 已接受、S-07 已裁决不计入（见 §2.6.1 状态注与 §2.9 裁决结果清单）。

---

## 0. 设计前置：待用户确认的假设

以下 4 项是本设计**无法由文档自行判定**的分叉点。按要求，本方案一律采用 `spec.md` 的默认口径推进，但**逐条显式标注**，不静默裁决。任一项被用户否决，2.x 章节需局部返工（影响范围已逐条标注）。

| 编号 | 假设（本方案采用） | 依据 | 若否决的影响面 |
| --- | --- | --- | --- |
| **A0-1** | 9 个 crate 的允许依赖边矩阵**完全按 `spec.md` §5.2 表格执行**（21 条边，含 `sc-cli` → 全部 8 个业务 crate、`sc-ingest` → 仅 `sc-core`） | spec §5.2.1-3 表格；spec §5.6.2 A5 | 2.1.3.2 矩阵、2.2.2 crate 清单契约、`scripts/verify_deps.py` 全部断言 |
| **A0-2** | CI 平台为 **GitHub Actions**，工作流落在 `.github/workflows/ci.yml` | spec §3.2、§5.4.1、§6.4.1 | 2.1.3.5、2.2.2 的 CI 契约、`scripts/check_ci_contract.py` 断言对象 |
| **A0-3** | 占位命令采用**"生成 + 显式非零退出"**，不采用"不生成" | spec §2「占位命令」定义、§5.3.1-4/-5、§6.3.3 | `justfile` 任务名集合（9 → 4）、AC-09 的存在性断言、`scripts/check_placeholders.py` 全部断言 |
| **A0-4** | **扫描范围**＝T-06 构建产物范围（根配置文件 + `crates/` + `scripts/` + `.github/`），排除 `docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`；文件类型按 **spec §5.5.1-7 的 L1–L5 分层**判定（L1 源码 `*.rs` + 清单 `Cargo.toml`；L2 源码 `*.py` + 清单 `pyproject.toml`；L3 `*.toml`/`*.yml`/`justfile`/`*.lock`/`.gitignore`；L4 `*.md`；L5 禁止） | spec v1.2 **§5.5.1 口径说明**（扫描根排除已于 2026-11-16 确认为 A0-4；AC-10 可按 I-1…I-4 判绿）、§5.5.1-2/-7（N1）、§5.5.1-8（N2）、§5.1.1-7；与现实仓库状态的冲突见 1.2.3 D3/D4 | 2.5 的 AC-10/AC-11、`scripts/check_repo_hygiene.py` 的扫描根与 `LANGUAGE_LAYER_RULES` 常量、G-20（`.DS_Store`） |

> A0-4 的扫描范围冲突是**盘点新发现**，且 `spec.md` v1.2 **没有消除它**：spec §5.5.1 的口径说明原文把"扫描根是否排除 `docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`"定为**待裁决项 A0-4**，并规定"A0-4 未确认时 AC-10 不得判绿"。证据：`grep -rl createWorkBuddyCloud docs` 命中 3 个文件、`find . -name package.json` 命中 `.codeartsdoer/package.json`（见 §1.2.4）。若坚持"整仓扫描、命中必须为 0"，则 AC-11 在仓库只有一个 `.md` 文档时就已经是红的，A11 永远无法达成。**状态更新（2026-11-16）**：A0-4 已由用户确认，上述冲突按"扫描根排除 `docs/`、`.codeartsdoer/`、`.DS_Store`"闭合。
>
> **v1.2 变化**：文件类型白名单不再是"设计扩展"——spec §5.5.1-2 已改为"按 §5.5.1-7 分层判定"，本设计的 `LANGUAGE_LAYER_RULES` 与之逐条对应（§2.1.3.6.2）。**v1.2 时的未决状态**：扫描根与排除目录原待 A0-4 裁决，v1.2 另新增 `.DS_Store` 冲突（G-20），同样挂在该裁决点；**2026-11-16 用户已确认 A0-4（含 `.DS_Store` 的扫描期排除），该裁决点闭合**。

### 0.1 术语口径（与 spec.md 对齐）

| 术语 | 本方案用法 |
| --- | --- |
| 骨架、成员、清单、叶子 crate、门禁、占位命令、允许依赖边、允许依赖矩阵、溯源锚点、MSRV、验收证据 | 严格沿用 spec §2 定义，不另造词 |
| **AC-01 … AC-12** | 本方案对 spec §5.6.2 验收清单 `A1…A12` 的重编号。原因：`A1–A9` 在 architecture.md §2 已占用为组件编号，同一文档内复用会造成引用歧义（1.2.3 D5）。凡本文出现 `AC-xx`，**等价于** spec 的 `A{x}` |
| **校验脚本** | `scripts/` 下的 `verify_deps.py`、`check_placeholders.py`、`check_repo_hygiene.py`、`check_ci_contract.py` 四个 Python 入口的统称（v1.1 起不再有 `.sh` 入口） |
| **契约常量** | `scripts/scverify/contracts.py` 内的 UPPER_SNAKE_CASE 常量（如 `EXPECTED_MEMBER_COUNT = 9`、`EXPECTED_ALLOWED_EDGE_COUNT = 21`、`FROZEN_CONTRACT_SHA256`、`LANGUAGE_LAYER_RULES`）、以及各脚本内的 `check_*` 函数 |
| **语言层（L1–L5）** | 严格沿用 spec §2 的术语定义与 §5.5.1-7（N1）的分层规则；机器可校验形态见本方案 §2.1.3.6.2 的 `LANGUAGE_LAYER_RULES`。L1 业务实现、L2 工程工具、L3 门禁与配置、L4 文档、L5 平台绑定 |
| **新增条款 N1 / N2** | `N1` = `spec §5.5.1-7`（工程工具脚本的语言与语言层）；`N2` = `spec §5.5.1-8`（工具脚本零第三方依赖）。二者**不计入 44 条 EARS 基线**，验收落点均为 `A10`，不新增验收项（spec §5.6.2 注 2） |
| **门禁绿** | 同时满足 spec §5.4.1-8 三个条件（四步通过、两项构建步骤显式 skipped、占位命令契约检查通过） |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

**结论：0 项。** T-06 的 7 项能力（spec §5.1–§5.7）在存量代码中**没有任何对应实现**，不存在"100% / 75% / 50% / 25%"任一档匹配。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| ——（无） | —— | —— | —— |

判定依据（本轮实测，非推断）：

| 探针 | 命令 | 实测输出 |
| --- | --- | --- |
| Rust 源文件 | `find . -name '*.rs' -not -path './.codeartsdoer/*' \| wc -l` | `0` |
| workspace 清单 | `[ -e Cargo.toml ]` | `MISSING Cargo.toml` |
| 锁文件 | `[ -e Cargo.lock ]` | `MISSING Cargo.lock` |
| 工具链清单 | `[ -e rust-toolchain.toml ]` | `MISSING rust-toolchain.toml` |
| 许可证策略 | `[ -e deny.toml ]` | `MISSING deny.toml` |
| 命令入口 | `[ -e justfile ]` | `MISSING justfile` |
| 成员目录 | `[ -d crates ]` | `MISSING crates` |
| CI 目录 | `[ -d .github ]` | `MISSING .github` |

根目录（含隐藏项）仅有两项：`docs/`、`.codeartsdoer/`。**不得假设任何已有源码存在**，本方案全部按"从零创建"设计。

> **v1.2 现状复核（2026-11-16 实测，与 `spec.md` 头部的"当前实测状态"一致）**：上表是 **T-06 立项时（v1.0/v1.1）** 的存量盘点，**已不再代表当前工作区**。实现阶段已落地 43 个交付文件，实测：
>
> ```text
> 交付文件（排除 target/ .git/ docs/ .codeartsdoer/ .DS_Store） = 43
> crates 下 *.rs 源码                                            = 9
> scripts 下 *.py 源码                                           = 16
> ```
>
> **这条偏差必须如实写明**：设计文档的"0 项存量 / 从零创建"是**立项时点结论**，不是当前事实；同时它**不改变本设计的判定口径**——§2.4 的 43 文件清单、§2.1.3.6.2 的 `rust_sources=9` / `tool_sources=16` 与之完全一致，说明实现产物与设计清单逐项对齐（不是"实现超出设计"）。若下游需要"当前存量 vs 设计"的差异分析，应以本节注与 `spec.md` 头部为准，不应再引用上表。
>
> 本轮**不重写**上表：它保留了"T-06 为何需要从零搭结构"的历史依据；删改它会让 §1.1.2/§1.2.1 的结论失去上下文。**未验证项**：43 文件是否为"全部交付"取决于 A0-4 的扫描根（`.DS_Store` 等），见 G-20。

### 1.1.2 需要扩展的功能

**结论：0 项。** 存量中不存在"部分匹配"的构建物，因此没有扩展改造对象。

唯一需要说明的是**不能扩展的资产**：`docs/` 七份文档与 `spec.md` 是**约束来源与事实来源，不是可改造对象**。spec §1.4-7 明确"不修改 docs 七件套"，§5.7.1-1 限定 T-06 只能改动 `docs/todo.md` 的 T-06 行。本方案对这两类文件一律**只读引用**。

### 1.1.3 需要新增的功能或接口

按 spec 的 7 项能力分组。每组给出输入、输出、核心逻辑与依赖关系；**这些是"能力接口"，不是代码实现**。

#### G1 · Workspace 与成员边界（对应 spec §5.1）

| 项 | 内容 |
| --- | --- |
| 新增物 | 根 `Cargo.toml`（workspace 清单）、`crates/<name>/Cargo.toml` ×9、入口文件 ×9（8 个 `src/lib.rs` + `sc-cli` 的 `src/main.rs`） |
| 输入 | 成员集合（spec §6.1.1）；crate→组件映射（spec §5.1.1 表）；edition/MSRV/version（spec §6.1.3–6.1.4） |
| 输出 | `cargo metadata --no-deps` 返回恰好 9 个包；`cargo check -p <crate>` ×9 各自退出码 0 |
| 核心逻辑 | 用 `[workspace] members` 精确枚举 9 条路径；用 `[workspace.package]` 集中 version/edition/rust-version，成员以 `*.workspace = true` 继承，从结构上消除"成员各自漂移"的可能 |
| 依赖 | 无（本组是其他所有组的根节点） |

#### G2 · 依赖方向约束（对应 spec §5.2）

| 项 | 内容 |
| --- | --- |
| 新增物 | 9 份成员清单中的内部依赖声明（预声明全部 21 条允许边）；`scripts/scverify/contracts.py`（契约常量与规则表）、`scripts/scverify/cargo.py`（`cargo` 调用与 JSON 解析）、`scripts/verify_deps.py` |
| 输入 | `cargo metadata --no-deps`（成员集合）、`cargo metadata`（实际依赖边）、`cargo tree -p <crate>`（依赖树）、spec §5.2 表格（允许矩阵的事实来源） |
| 输出 | 违规边列表、`sc-core` 叶子结论、`sc-agent` 不含 `sc-store` 结论、退出码 |
| 核心逻辑 | 实际边集合与允许边集合**双向求差**；`sc-core` 依赖树文本做禁用库与 `sc-*` 双命中检查；按边集做环检测与层级排序，检出"向上依赖" |
| 依赖 | G1（无成员则无从校验） |

#### G3 · 统一命令入口（对应 spec §5.3）

| 项 | 内容 |
| --- | --- |
| 新增物 | `justfile`（1 个 `default` + 4 个必过任务 + 4 个校验任务 + 2 个内部任务 + 5 个占位命令 = 16 个任务名，见 2.1.3.4） |
| 输入 | 开发者/AI 的任务调用；CI 的步骤调用 |
| 输出 | 每个任务的退出码 + 可留存日志；占位命令固定非零退出 |
| 核心逻辑 | 必过任务以"顺序 + 遇错即停"编排；校验任务全部转为对 `scripts/` 的**单点调用**，不在 `justfile` 内重写判定逻辑 |
| 依赖 | G1、G2、G4（CI 与本地共用同一入口） |

#### G4 · CI 门禁（对应 spec §5.4）

| 项 | 内容 |
| --- | --- |
| 新增物 | `.github/workflows/ci.yml` |
| 输入 | `pull_request` / `push(main)` 事件；`rust-toolchain.toml`；`Cargo.lock` |
| 输出 | 绿/红结论 + 逐步日志；两项待启用步骤的显式 `skipped` 痕迹 |
| 核心逻辑 | 只调用 `just` 任务，不复写命令；必过四步不包裹任何降级写法；缓存键绑定工具链版本与锁文件哈希 |
| 依赖 | G3（唯一命令入口） |

#### G5 · 允许的非 Rust 代码范围（对应 spec §5.5）

| 项 | 内容 |
| --- | --- |
| 新增物 | `scripts/check_repo_hygiene.py`（`LANGUAGE_LAYER_RULES` 分层白名单、黑名单、云调用关键字、绝对路径、crate 级注释、骨架体积）+ `scripts/scverify/scan.py`（文件枚举与分层归类） |
| 输入 | 扫描根下的文件清单；`docs/` 与 `.codeartsdoer/` 之外的构建产物 |
| 输出 | 违规文件清单 / 命中计数；退出码 |
| 核心逻辑 | 白名单外扩展名逐条列出后失败；黑名单与关键字只做"计数=0"断言；**扫描范围见 A0-4** |
| 依赖 | G1 产出文件后才有对象可扫 |

#### G6 · T-06 验收口径（对应 spec §5.6）

| 项 | 内容 |
| --- | --- |
| 新增物 | 无独立文件；由 `scripts/` 与 `just` 任务的输出格式统一承载（`[PASS]/[FAIL] <中文检查名> (<check_fn>) :: <计数证据>`） |
| 输入 | AC-01…AC-12 的命令 |
| 输出 | 可复制的命令原文、真实退出码、真实计数 |
| 核心逻辑 | 每条断言必须打印**计数**而非布尔结论；任一必过项失败则 T-06 不得标完成 |
| 依赖 | G1–G5 全部 |

#### G7 · 文档与任务状态同步（对应 spec §5.7）

| 项 | 内容 |
| --- | --- |
| 新增物 | 无构建产物；仅 `docs/todo.md` 的 T-06 行与 §0 快照字段 |
| 输入 | AC-01…AC-12 的通过数 N |
| 输出 | 进度 = `N/12`（向下取整）；未达成项进入"覆盖缺口"清单 |
| 核心逻辑 | 只改 T-06 相关行，不改其他文档 |
| 依赖 | G6 |

**新增物依赖关系（自上而下，箭头＝"依赖/被依赖"）：**

```plantuml
@startuml
skinparam componentStyle rectangle
package "G1 Workspace 与成员边界" as G1
package "G2 依赖方向约束" as G2
package "G3 统一命令入口" as G3
package "G4 CI 门禁" as G4
package "G5 非 Rust 白名单" as G5
package "G6 验收口径" as G6
package "G7 文档与任务同步" as G7

G2 --> G1
G3 --> G1
G3 --> G2
G4 --> G3
G5 --> G1
G6 --> G2
G6 --> G3
G6 --> G4
G6 --> G5
G7 --> G6
@enduml
```

## 1.2 存量功能详细分析

### 1.2.1 存量资产清单（真实盘点）

| 资产 | 规模（实测） | 对 T-06 的角色 |
| --- | --- | --- |
| `docs/` 七份文档 | 7 个文件，合计 80,366 字节（`agent.md` 8,753 / `architecture.md` 15,702 / `design.md` 12,971 / `development.md` 12,517 / `project-overview.md` 8,622 / `todo.md` 10,416 / `user-guide.md` 11,385） | **约束来源**（只读）。提供组件职责、依赖方向、命令清单、CI 步骤 |
| `.codeartsdoer/specs/workspace_skeleton/spec.md` | **v1.2：`wc -l` 715 行（含末行无换行共 716 逻辑行）**；`EARS：` 标记 **44 处**（基线），另有 `EARS 类型` 标记 **2 处**（N1/N2，不计入基线） | **验收事实来源**（只读）。AC-01…AC-12 与 21 条允许边均由它派生；语言分层口径见 §5.5.1-7/-8 |
| `.codeartsdoer/` 工具目录 | 含 `package.json`（80 B）、`mcp/`、`rules/`、`skills/` 等 | **非构建产物**。与 spec §5.1.1-7（`package.json` 计数必须为 0）冲突；spec v1.2 **未消除**该冲突，仍作为 A0-4 的直接触发源 |
| Rust 源码 / 构建配置 | `*.rs` = 0；`Cargo.toml`/`Cargo.lock`/`rust-toolchain.toml`/`deny.toml`/`justfile`/`crates/`/`.github/` 全部 MISSING | 全部由本方案新增 |

### 1.2.2 文档派生出的硬约束（设计不可协商项）

| # | 约束 | 出处 | 在设计中的落点 |
| --- | --- | --- | --- |
| C1 | 业务语言 Rust，edition 2024，MSRV 1.85 | development.md §1；spec §4.5.1、§6.1.3–6.1.4 | `[workspace.package]` 集中声明；`rust-toolchain.toml` 锁 1.85.0 |
| C2 | `sc-core` 必须是叶子，依赖树不得出现 `reqwest`/`tokio`/`tauri` | development.md §2；spec §5.2.1-1/-2 | 成员清单零依赖 + `check_leaf_purity` |
| C3 | R3：`sc-agent` 不得依赖 `sc-store` | agent.md §2；spec §5.2.1-5 | 矩阵禁止边 + `check_agent_no_store` |
| C4 | R4 的**精确读法**：不得引入 Node 工具链、第二前端框架、第二门**业务**语言。用户已澄清：主要语言 Rust，**并非仅限** Rust | agent.md §2；**spec §2（业务代码 / 工程工具脚本 / 语言层）**、§5.5.1-1、§5.5.1-7（N1）、§5.5.1-8（N2）；用户 2026-11-16 裁决（§1.2.3 D9） | 业务层 L1 仅 Rust；工具层 L2 仅 Python 3 标准库且零第三方依赖；Node 产物（`package.json`/`node_modules`）计数 = 0（I-4）。由 `check_file_whitelist` 应用 `LANGUAGE_LAYER_RULES` 机器判定 |
| C5 | 依赖方向校验单点实现 | spec §4.4-4、§6.5.4 | 判定逻辑只存在于 `verify_deps.py`；`justfile` 与 CI 只做调用 |
| C6 | `justfile` 是唯一命令入口 | development.md §3；spec §4.4-2、§5.3.1-6 | CI 每步都是 `just <task>`，无第二套等价命令 |
| C7 | 工具链一致性由 `rust-toolchain.toml` 保证 | spec §4.5.2、§5.4.1-7 | 清单存在性 + `rustc --version` 打印 + CI 不硬编码版本 |
| C8 | 骨架期不得引入网络/异步/GUI 能力依赖 | spec §5.2.1-7 | 骨架期**零外部依赖**（`check_external_deps` 断言 = 0） |

### 1.2.3 存量文档之间的口径差异（不自行裁决）

按 agent.md §9 优先级（`project-overview.md` > `architecture.md` > `development.md` > 其他）与 spec 的专指条款处理。凡涉及产品语义的，一律以 spec 为准并记录；凡无法判定的，进入 A0-x。

| # | 差异 | 冲突双方 | 本方案处理 | 依据 | **v1.2 状态** |
| --- | --- | --- | --- | --- | --- |
| D1 | 工具链是 `stable` 还是锁定版本 | development.md §1.2（`rustup toolchain install stable`） ↔ spec §4.5.2/§6.1.5（"锁定 channel 与组件"） | 锁定 `1.85.0`（= MSRV），`components = ["rustfmt","clippy"]` | spec 为验收事实来源；spec §4.5.2 更具体 | **未变**（spec v1.2 未涉及；由本方案 D-1 自决，见 §2.6.2） |
| D2 | 宿主层是否依赖 Agent | architecture.md §2（"A1 → A4"） ↔ spec §5.1.1 表（`sc-ingest` 对应 "A1（局部）"，仅依赖 `sc-core`） | `sc-ingest` 只依赖 `sc-core`，不依赖 `sc-agent` | spec §5.1.1 明确"不含业务规则"；A1 的完整形态在 T-01/T-11 才出现 | **已闭合**（spec v1.2 未涉及；A0-1 已于 2026-11-16 确认，按 spec §5.2 执行） |
| D3 | 红线词扫描范围 | spec §5.5.1-5 / §5.6.2 A11（命中 0） ↔ 仓库现实（`docs/agent.md`、`docs/development.md`、`spec.md` 共 3 个文件命中 `createWorkBuddyCloud`） | 扫描范围收窄到构建产物（A0-4） | 文档是规范文本，必然引用红线词；整仓扫描使 A11 结构性不可达 | **已闭合**：A0-4 已于 2026-11-16 确认（扫描根排除 `docs/` 等），AC-11 可按构建产物范围判绿；spec v1.2 §5.5.1-5/注 1 的"命中 0"口径不变 |
| D4 | `package.json` 计数为 0 | spec §5.1.1-7 ↔ `.codeartsdoer/package.json` 实际存在 | 扫描范围排除 `.codeartsdoer/`（A0-4） | 该文件属工具目录，不是业务 Node 清单 | **已闭合**：A0-4 已于 2026-11-16 确认（排除 `.codeartsdoer/`），`package.json` 在扫描范围内的计数为 0；spec v1.2 §5.1.1-7 条款不变 |
| D5 | 编号复用 | architecture.md §2 的 `A1–A9`（组件） ↔ spec §5.6.2 的 `A1–A12`（验收项） | 本方案用 `AC-01…AC-12`，并在 0.1 声明等价关系 | 避免同文档内引用歧义 | **未变**：spec §5.6.2 仍为 `A1–A12`；`AC-xx` 等价约定继续有效（`AC-13` 亦按 0.1 声明为附加项） |
| D6 | 文件白名单不含 `.rs`/`.py`/`.lock` | **spec v1.1 的 §5.5.1-2**（扁平白名单：仅 `*.toml`/`*.yml`/`justfile`/`*.md`/`.gitignore`） ↔ spec §5.1.1-3（要求 `src/lib.rs`）+ §4.4-4（允许"一处脚本"）+ §5.4.1-6（缓存键含锁文件哈希） | 白名单扩展为 `{.rs, .toml, .py, .lock, .yml/.yaml, justfile, .md, .gitignore}`（v1.0 曾写 `.sh`，v1.1 改为 `.py`，见 D9） | spec 自身条款互证：`.rs` 与"脚本"必须可存在，否则 §5.1/§4.4 无法成立 | **v1.2 已消除**：spec §5.5.1-2 改为"按 §5.5.1-7 的 L1–L5 分层判定"，L1 源码 `*.rs`、L2 源码 `*.py`、L3 含 `*.lock`；本方案 §2.1.3.6.2 的 `LANGUAGE_LAYER_RULES` 与之一一对应（不再需要"设计扩展"） |
| D7 | CI 是否列出 trunk/tauri 为常规步骤 | development.md §8（直接列为步骤） ↔ spec §5.4.1-3（必须显式 `skipped` + 任务编号） | 保留两步占位，但标记为 `skipped` 并写 `T-24` / `T-01` | spec 对"伪绿"的判定更严格 | **未变**（spec §5.4.1-3 原样保留） |
| D8 | `insta` 是否启用 | development.md §8（列为步骤） ↔ spec §5.4.1-2（无快照时通过，或显式 skipped） | 骨架期**不安装 `cargo-insta`**，CI 中 `[skipped]` 并注明"启用：T-09 首个快照" | 骨架期无快照，安装无意义且增加 CI 时长 | **未变**（spec §5.4.1-2 原样保留） |
| **D9** | **"第二门业务语言"禁令是否覆盖校验脚本**（v1.1 裁决点） | agent.md §2 R4 + development.md §1.1（"除此之外，任何新代码走 Rust"） ↔ 用户 2026-11-16 裁决「主要语言 Rust，但并非仅限 Rust」 ↔ spec v1.1 §4.4-4（只要求"一处脚本"，未限定脚本语言） | **区分「业务代码」与「工程工具」**：`crates/` 一律 Rust（L1，硬约束，机器断言）；`scripts/` 允许 Python 3 标准库（L2 工具层，不随产品分发、不进构建产物）。R4 的适用对象是**业务语言**，不是校验器实现语言 | 用户裁决优先于文档解释歧义；`development.md §1.1` 的四类白名单是"业务代码"清单，未覆盖"工程脚本"。**代价必须承认**：python3 成为第二个运行时前置（G-15） | **v1.2 已消除**：spec §2 新增"业务代码""工程工具脚本""语言层（L1–L5）"三个术语；§5.5.1-1 改为"业务代码白名单原则"并显式排除工程工具脚本；§5.5.1-7（N1）限定 L2 源码仅 `*.py`；§5.5.1-8（N2）限定零第三方依赖。**仍存在的代价**：python3 前置（G-15）与 CI 版本未锁定（G-15/G-18）属环境缺口，不是口径冲突 |

> 编号体系说明（避免两套 D 混用）：本表编号为 **D1–D9**（文档口径差异）；**D-1…D-13** 是 §2.6.2 的"方案内决策"编号。用户所指的 **D-12/D-13** 属后者，其 v1.2 状态见 §2.6.2 表末「v1.2 状态」列与 §2.9 总判断，**不并入本表**。

### 1.2.4 环境基线（本轮真实命令输出，用于约束"验收能否复现"）

| 探针 | 命令 | 实测 |
| --- | --- | --- |
| Rust 编译器 | `rustc --version` | `rustc 1.99.1 (58cf8f9c3 2026-10-13)` |
| Cargo | `cargo --version` | `cargo 1.99.1 (5f94df478 2026-08-27)` |
| 任务入口 | `which just` | **未找到**（`just` 未安装） |
| 测试执行器 | `which cargo-nextest` | **未找到** |
| 依赖审计 | `which cargo-deny` | **未找到** |
| Python 解释器 | `python3 --version` | `Python 3.15.2` |
| Python 标准库模块名 | `len(sys.stdlib_module_names)` | `296`（用于 `check_script_stdlib_only` 的第三方导入判定） |
| Git 仓库 | 环境探测 | **非 git 仓库**（无远端、无分支保护） |

由此得出三条设计层面的强约束：

1. **AC-05、AC-07、AC-08、AC-09 依赖 `just`，当前环境无法执行**；AC-08 还额外依赖 `cargo-nextest`。这些项在实现完成后仍可能因环境缺失无法复现，必须按 spec §5.6.4-1 记为"未验证"，**不得以"本机能过"替代证据**。
2. **本机 `rustc 1.99.1` ≠ 锁定 `1.85.0`**。首次 `just setup` 必然触发工具链下载（需联网）。这意味着 setup 不是纯粹的本地操作，其失败模式必须在设计里被承认（见 2.1.3.1 的 setup 契约）。
3. **Python 是 v1.1 新增的运行时前置**：本机 `3.15.2` 远高于设计下限 `3.11`（`sys.stdlib_module_names` 需 3.10+，`tomllib` 需 3.11+）。CI 端 `ubuntu-latest` 自带的 `python3` 版本**未锁定也未验证**，因此在 AC 证据中必须打印 `python3 --version`，且该缺口登记为 G-15。`just setup` 必须把 `python3` 纳入工具存在性检查（缺则退出 3 + 安装命令），否则校验脚本的失败会表现为 `command not found` 而非可读的环境错误。
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

T-06 的交付物是**一组被调用的文件**，不是一个运行中的服务。它的"上下文"是三类调用方与五类工具。

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor 开发者 as Dev
actor "AI 协作者" as AI
node "GitHub Actions\nubuntu-latest" as CI

rectangle "开发者主机" as Host {
  node "just" as J
  node "rustup / cargo\n1.85.0（锁定）" as TC
  node "cargo-nextest" as NX
  node "cargo-deny" as DN
  node "校验脚本\nPython 3（标准库，-B）" as S
  node "工作区文件\n清单 · 锁 · justfile · ci.yml" as W
}

Dev --> J : 任务调用（高频）
AI --> J : 任务调用（高频）
CI --> J : gate 任务（每 PR / 每 push 1 轮）
J --> TC : fmt / clippy / check / metadata / tree
J --> NX : nextest run
J --> DN : deny check
J --> S : 调用 4 个校验入口
S --> TC : metadata / tree（每次 2–3 次，只读）
S --> W : 只读解析（每次 1 次）
CI --> S : 仅经 just 间接调用
J --> Dev : 退出码 + 日志
J --> CI : 退出码 + 日志
@enduml
```

三条来自 spec 的上下文约束：

1. **CI 不得直连校验脚本**（spec §5.3.1-6）：CI 只允许出现 `just <task>`，脚本只能被 `justfile` 调用。这样"本地怎么跑"与"CI 怎么跑"的结构性一致由任务层保证，而不是靠人工对照。
2. **校验脚本严格只读（含字节码）**：以 `python3 -B` 启动，禁止在仓库内生成 `__pycache__/`；所有文件枚举、集合比较与输出均**先按路径排序**再执行。这两点是 Python 载体新增的确定性前置条件——Python 默认会在脚本同级写 `.pyc`（破坏"只读"）、`os.walk` 返回顺序依赖文件系统（破坏 spec §4.2-1 "两次执行结果一致"与 `FROZEN_CONTRACT_SHA256` 的稳定性）。二者都不是可选项，而是把脚本从 shell 换成 Python 时**必须一并支付的代价**。
3. **无中间件**：骨架期不引入数据库、缓存、消息队列、网络服务；`just` → 工具链是本方案唯一的运行时链路。

### 2.1.2 服务/组件总体架构

按"文件即组件"组织。T-06 不存在运行期进程，因此组件图描述的是**编译期与校验期的依赖**。

```plantuml
@startuml
skinparam componentStyle rectangle
left to right direction

package "根配置（4 件）" as ROOT {
  [Cargo.toml\nworkspace 清单] as WM
  [rust-toolchain.toml] as TL
  [Cargo.lock] as LOCK
  [deny.toml] as DENY
  [clippy.toml] as CLIP
}

package "命令与校验（11 件）" as CMD {
  [justfile] as JF
  [scripts/pyproject.toml\ndependencies = []] as PY
  [scripts/scverify/contracts.py\n常量 · 规则表] as CT
  [scripts/scverify/report.py\n输出 · 退出码] as RP
  [scripts/scverify/cargo.py\nmetadata · tree] as CG
  [scripts/scverify/scan.py\n文件枚举 · 分层归类] as SC
  [scripts/verify_deps.py] as VD
  [scripts/check_placeholders.py] as CP
  [scripts/check_repo_hygiene.py] as CH
  [scripts/check_ci_contract.py] as CC
  [scripts/tests/*\nunittest] as UT
}

package "成员（9 crate · 18 文件）" as CRATES {
  [sc-core\n库] as C
  [sc-gateway\n库] as GW
  [sc-parser\n库] as PS
  [sc-index\n库] as IX
  [sc-store\n库] as ST
  [sc-tools\n库] as TO
  [sc-agent\n库] as AG
  [sc-ingest\n库] as IN
  [sc-cli\n二进制] as CLI
}

package "CI（1 件）" as CI {
  [.github/workflows/ci.yml] as WF
}

WM --> CRATES : members ×9（编译期，每次构建）
WM --> LOCK : 生成
TL --> LOCK : 缓存键输入
JF --> WM : cargo 子命令（每次任务）
JF --> TL : 工具链选择（每次任务）
JF --> VD : 每门禁 1 次（python3 -B）
JF --> CP : 每门禁 1 次
JF --> CH : 每门禁 1 次
JF --> CC : 每门禁 1 次
JF --> UT : 每门禁 1 次（verify-self）
VD --> CT : 常量与规则表
VD --> RP : 输出格式与退出码
VD --> CG : cargo metadata / tree
CP --> CT
CP --> RP
CH --> CT
CH --> RP
CH --> SC : 文件枚举与分层归类
CC --> CT
CC --> RP
UT --> CT : 导入被测逻辑（不经子进程）
UT --> SC
PY --> CT : 声明 dependencies = []
VD --> WM : metadata / tree（只读）
CC --> JF : 只读解析
CC --> WF : 只读解析
WF --> JF : 只调用任务
CLI --> C : 允许边（预声明）
CLI --> GW
CLI --> PS
CLI --> IX
CLI --> ST
CLI --> TO
CLI --> AG
CLI --> IN
PS --> C
IX --> C
GW --> C
ST --> C
ST --> GW
TO --> C
TO --> PS
TO --> IX
TO --> ST
TO --> GW
AG --> C
AG --> TO
IN --> C
@enduml
```

**图中可见的三条结构性事实**（它们同时是 AC-04/AC-05/AC-06 的判定对象）：

1. `sc-core` 出度为 0 —— 叶子约束（C2）在依赖图上直接成立，不靠命名约定。
2. `sc-agent` 无 `sc-store` 边 —— R3 由矩阵结构保证，而不是由代码评审"注意一下"。
3. `sc-store` 依赖 `sc-gateway`，`sc-gateway` 不反向依赖 `sc-store` —— 无环。

### 2.1.3 实现设计文档

#### 2.1.3.1 成员与清单结构

**继承而非复制**：9 份成员清单不各自写 `version`/`edition`/`rust-version`，而是从根清单继承。这样 spec §6.1.3（版本一致）与 §6.1.4（edition 统一）成为**结构性保证**，不需要额外校验。

| 层 | 声明内容 | 为什么放在这一层 |
| --- | --- | --- |
| 根 `[workspace]` | `members` 显式枚举 9 条 `crates/<name>` 路径；`resolver = "3"` | 显式枚举而非通配，使"第 10 个 crate"不会因目录存在而自动进 workspace（spec §5.1.1-5） |
| 根 `[workspace.package]` | `version`（统一初始版本）、`edition = "2024"`、`rust-version = "1.85"`、`license` | 单一版本源；成员漂移在编译期即报错 |
| 根 `[workspace.dependencies]` | 9 个内部 crate 的 `path` 声明 | 依赖边的**唯一书写位置**；成员清单只写 `sc-xxx = { workspace = true }`，避免各处重复 path 拼写 |
| 根 `[workspace.lints.*]` | 骨架期：`clippy::unwrap_used = "deny"`（`clippy.toml` 放行测试模块）；`unused_crate_dependencies` **不启用** | spec §5.2.1-8：预声明 21 条边必然产生"未使用依赖"，T-06 启用会与结构调整冲突；T-07 起改为 `warn/deny` 只需改一行 |
| 成员清单 | `*.workspace = true` 四项继承 + `[lints] workspace = true` + `[dependencies]` 中的内部边 | 成员清单只表达"我是谁、我允许依赖谁" |

**入口最小性**：8 个库 crate 仅 `src/lib.rs`；`sc-cli` 仅 `src/main.rs`。**不建** `src/model.rs`、`src/error.rs` 等业务模块文件——那些属 T-07 起（spec §1.4-1、§6.2-3）。

**入口注释三要素**（spec §5.1.1-2、§6.2.2）：每个入口文件的首个 `//!` 块必须包含 ①职责一句话 ②对应组件编号（`sc-cli` 写"无（工具链入口）"）③"本 crate 不做……"一句。三要素的**可机器校验形态**见 2.5 的 `check_crate_header`：断言"含 `//!` 且含 `不做` 字面量"，避免注释写了但漏掉边界声明。

**`just setup` 的 bootstrap 悖论（必须承认）**：`just setup` 本身需要 `just` 已安装，因此 setup **不可能自举**。契约如下：

| 项 | 内容 |
| --- | --- |
| 前置 | `cargo`、`rustup`、`just` 已存在（首次由人执行 `cargo install just`，属环境准备，不属任务） |
| 行为 | ①检查 `rustc/cargo/just/cargo-nextest/cargo-deny/python3` 是否存在，缺失则**逐条打印安装命令并失败**（spec §5.1.3-3）②`python3` 额外断言 `>= 3.11`（`tomllib` 需要；低于下限时退出 3 并打印实测版本）③校验 9 个成员目录与清单名精确匹配，缺失/多余**只报告不创建**（spec §5.1.3-1）④执行一次 `cargo metadata` 以生成 `Cargo.lock` ⑤打印 `rustc --version`、`cargo --version`、`python3 --version`、成员计数 |
| 后置 | `Cargo.lock` 存在；打印 `members=9` 与三行版本证据；退出码 0 |
| 失败语义 | 退出码 3（环境缺失）或 2（结构不符），输出可照做的修复命令 |
| 不做什么 | 不自动 `rustup toolchain install`（避免静默下载与网络副作用）、不自动创建目录、不自动 `cargo add` |

#### 2.1.3.2 允许依赖边矩阵

**事实来源**：spec §5.2.1-3 的表格。校验脚本**解析该表**而非另存一份常量（详见 2.3.2 的单一数据源原则）。为避免解析漂移，脚本同时断言"解析出的边数 = 21"，边数变化即视为规格漂移（spec §4.4-3）。

**21 条允许边，9×9 全矩阵**（行=依赖方，列=被依赖方，`✓`=允许，`—`=禁止）：

| 依赖方 ↓ / 被依赖 → | core | parser | index | gateway | store | tools | agent | ingest | cli | 出度 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `sc-core` | — | — | — | — | — | — | — | — | — | **0** |
| `sc-parser` | ✓ | — | — | — | — | — | — | — | — | 1 |
| `sc-index` | ✓ | — | — | — | — | — | — | — | — | 1 |
| `sc-gateway` | ✓ | — | — | — | — | — | — | — | — | 1 |
| `sc-store` | ✓ | — | — | ✓ | — | — | — | — | — | 2 |
| `sc-tools` | ✓ | ✓ | ✓ | ✓ | ✓ | — | — | — | — | 5 |
| `sc-agent` | ✓ | — | — | — | — | ✓ | — | — | — | 2 |
| `sc-ingest` | ✓ | — | — | — | — | — | — | — | — | 1 |
| `sc-cli` | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | ✓ | — | 8 |
| **入度** | 8 | 2 | 2 | 3 | 2 | 2 | 1 | 1 | 0 | **21** |

**层级 rank（由允许矩阵做最长路径分层推导，不是手写常量）**：

| rank | crate | 说明 |
| --- | --- | --- |
| 0 | `sc-core` | 叶子，唯一 rank 0 |
| 1 | `sc-gateway`、`sc-parser`、`sc-index`、`sc-ingest` | 只依赖 rank 0 |
| 2 | `sc-store` | 依赖 core(0) + gateway(1) |
| 3 | `sc-tools` | 依赖 core/parser/index/gateway(≤1) + store(2) |
| 4 | `sc-agent` | 依赖 core(0) + tools(3) |
| 5 | `sc-cli` | 依赖全部 |

**判定算法（`scripts/verify_deps.py` 内实现，全项目唯一一份）**：

| 检查项（中文名 / 函数名） | 判定 | 失败语义 |
| --- | --- | --- |
| 成员集合精确为 9 / `check_member_set` | `cargo metadata --no-deps` 的包名集合 == spec §6.1.2 的 9 个名称，且计数 == 9 | 打印"期望 9，实际 N"与缺失/多余名单；退出 2 |
| 成员路径不越界 / `check_member_paths` | 任一成员 `manifest_path` 落在 `apps/` 或 `ui/` → 失败 | 打印"该路径属 T-01 / T-24 范围"（spec §5.1.1-4）；退出 2 |
| 边集双向差集为空 / `check_edge_set` | 实际边（仅 workspace 内成员之间、仅 `kind = normal`）与允许矩阵：`实际 − 允许 = ∅` **且** `允许 − 实际 = ∅` | 多边报"未登记边，需修订 spec §5.2"；缺边报"允许但未声明，若 T-06 有意不预声明需先修规格"；退出 2 |
| 禁止边命中为 0 / `check_reverse_edges` | 对实际边施加 rank 规则：必须 `rank(依赖方) > rank(被依赖方)`；违者计为"向上依赖" | 打印违规边 + 两端 rank；退出 2 |
| `sc-core` 叶子纯度 / `check_leaf_purity` | `cargo tree -p sc-core` 输出中 `sc-` 前缀命中数 0，且 `reqwest`/`tokio`/`tauri` 命中数各 0 | 打印命中数与命中行；退出 2 |
| `sc-agent` 不含 `sc-store` / `check_agent_no_store` | `cargo tree -p sc-agent` 中 `sc-store` 命中数 0 | 打印命中行 + "agent.md R3"；退出 2 |
| 无循环依赖 / `check_no_cycle` | 对实际边集做 DFS 环检测 | 打印环路径（a → b → a）；退出 2 |
| dev/build 依赖为 0 / `check_dev_edges` | 9 个成员的 `dep_kinds` 中 `kind != normal` 的条目数 == 0 | 骨架期无测试/示例，出现即为结构漂移；退出 2 |
| 外部依赖为 0 / `check_external_deps` | `cargo metadata` 中非本地 path 的外部依赖包数 == 0 | 打印外部依赖名；退出 2（spec §5.2.1-7） |
| 契约指纹 / `print_contract_sha256` | 对排序后的允许边列表计算 sha256 并打印，**不做断言** | 仅作验收证据；spec 修订时刻意允许变化 |

**关键设计取舍（附理由）**：

1. **为什么用 `cargo metadata` 而非解析 `Cargo.toml` 文本**：文本解析无法反映 `[target.'cfg(...)'.dependencies]`、`optional`、重命名（`package =`）等写法；`metadata` 的 `resolve.nodes` 是 cargo 自己的解析结果，与编译行为同源。
2. **为什么 `--no-deps` 只用于成员集合**：`--no-deps` 不返回 `resolve` 图，无法得到边；成员集合用它是精确且最快的（spec §4.1-3 要求 ≤5s），边集合必须用完整 `metadata`。
3. **为什么缺边也失败**：spec §5.2.1-6 规定"新增或删除任一依赖边必须先同步本表"。骨架期**预声明全部 21 条**，正是为了让"允许矩阵"与"实际矩阵"在 T-06 结束时**逐项相等**——否则 A5 的"差集为空"只能证明半边结论。
4. **代价必须写明**：预声明 8 条 `sc-cli` 依赖在骨架期全部未使用，`unused_crate_dependencies` 因此不能在 T-06 开启（spec §5.2.1-8 已预见）。T-07 开启时，`sc-cli` 会出现 8 条 warning，需要真实使用或逐条 `#[allow]`——这是已知的、被规格接受的技术债，不是设计疏漏。

#### 2.1.3.3 占位实现策略

**决策**：采用 spec 默认口径——**生成 + 显式非零退出**（A0-3）。

**占位命令状态机**（一个任务从"声明"到"真实实现"的生命周期）：

```plantuml
@startuml
[*] --> 已声明 : T-06 在 justfile 中声明
已声明 --> 被调用 : 开发者/CI 执行
被调用 --> 已声明 : 输出「未实现 + 任务编号」\n退出码 1
已声明 --> 契约违规 : 被改成 exit 0 / 只打印 skip
契约违规 --> [*] : check_placeholders.py 判红
已声明 --> 已实现 : 启用任务（T-01/T-20+/T-24/T-34）落地
已实现 --> [*] : 从占位清单移除并同步 spec §6.3.1
@enduml
```

| 任务名 | 启用任务 | 提示必须包含 | 退出码 | 禁止内容 |
| --- | --- | --- | --- | --- |
| `test-regress` | T-20（RT 用例）、development.md §7 | `未实现`、`T-20`、`RT-01~RT-14` | 1 | 不得真跑 nextest / 不得读取 `fixtures/replay` |
| `ui-dev` | T-24 | `未实现`、`T-24` | 1 | 不得调用 `trunk` |
| `dev` | T-01 | `未实现`、`T-01` | 1 | 不得调用 `cargo tauri dev` |
| `build` | T-01 | `未实现`、`T-01` | 1 | 不得调用 `cargo tauri build` |
| `build-mobile` | T-34 | `未实现`、`T-34` | 1 | 不得调用 `tauri ios/android` |

**统一实现形态**：占位任务体只有两件事——向 **stderr** 打印一行固定结构的提示、以 1 退出。提示的固定结构为 `未实现：<task> 将在 <T-xx> 启用（依据 development.md §3 / spec §5.3.1-4）`。选择 **stderr** 而非 stdout，是为了让"命令输出被重定向吞掉"时提示仍可见（spec §5.3.3-3 的缺陷场景）。

**为什么选"生成"而不是"不生成"**（与被否选项的对比）：

| 方案 | 优点 | 缺点 | 结论 |
| --- | --- | --- | --- |
| A. 生成 + 非零退出（采用） | `just --list` 能完整反映产品命令面；误调用立即得到"未实现 + 任务号"；契约可机器校验（AC-09） | `justfile` 多出 5 个任务，需静态检查防止被改成 `exit 0` | **采用**：spec §6.3.1 已把 9 个任务名定为必须包含 |
| B. 不生成（调用即报"任务不存在"） | `justfile` 更短，无伪实现 | `just --list` 无法体现产品命令面；用户看到的是 `just` 的通用报错而非"未实现 + 任务号"；AC-09 无法满足 | 否决：与 spec §5.3.1-4 直接冲突 |
| C. 生成但执行成功并打印 skip | 流水线看起来绿 | 违反 spec §5.3.1-5「禁止静默成功」，属"伪绿" | 明确禁止 |
| D. 生成但只用注释说明 | 无运行期成本 | 注释不是行为；AC-09 的"退出码非 0"无法验证 | 否决 |

#### 2.1.3.4 `justfile` 任务图

**17 个任务**，分五类。spec §6.3.1 要求的 9 个任务名全部包含；另有 8 个新增任务（`default`、`verify-self`、`verify-placeholders`、`verify-hygiene`、`verify-ci`、`verify-all`、`fmt`、`lint`），逐一说明用途（spec §6.3.1 允许"新增须说明用途"）。v1.0 为 16 个，v1.1 因引入校验器自测任务增至 17 个。

| 类别 | 任务 | 用途 | 组成 / 行为 | 依赖前置 |
| --- | --- | --- | --- | --- |
| 入口 | `default` | 列出可用任务 | 只打印任务清单，**不执行构建**（spec §6.3.2） | 无 |
| 必过 | `setup` | 环境与结构就绪 | 见 2.1.3.1 的 setup 契约 | 无 |
| 必过 | `check` | 静态门禁 | `cargo fmt --all -- --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo deny check`，**顺序固定、遇错即停** | 无（不依赖 verify-deps，理由见下） |
| 必过 | `test` | 动态门禁 | `cargo nextest run --workspace` | 无 |
| 必过 | `verify-deps` | 依赖方向 | 只调用 `python3 -B scripts/verify_deps.py` | 无 |
| 校验 | `verify-self` | 校验器自测（**CI 必跑**） | `python3 -B -m unittest discover -s scripts/tests -t scripts -v`；断言 4 个入口的 `check_*` 在构造的违规输入下如实变红 | 无（不依赖 cargo） |
| 校验 | `verify-placeholders` | 占位契约 | 只调用 `python3 -B scripts/check_placeholders.py` | 无 |
| 校验 | `verify-hygiene` | 文件与关键字 | 只调用 `python3 -B scripts/check_repo_hygiene.py` | 无 |
| 校验 | `verify-ci` | CI 工作流契约 | 只调用 `python3 -B scripts/check_ci_contract.py` | 无 |
| 校验 | `verify-all` | 一次跑全部门禁 | 依次 `verify-self` → `verify-deps` → `verify-hygiene` → `verify-placeholders` → `verify-ci` | 前五者 |
| 内部 | `fmt` | 格式化写回 | `cargo fmt --all`（本地便利，CI 不用） | 无 |
| 内部 | `lint` | 单独跑 clippy | 便于定位，等同 check 第二步 | 无 |
| 占位 | `test-regress`、`ui-dev`、`dev`、`build`、`build-mobile` | 见 2.1.3.3 | 非零退出 | 无 |

**为什么 `check` 不依赖 `verify-deps`**（spec §6.3.5 要求"若依赖则显式声明顺序"）：spec §5.3.1-2 把 `check` 的组合**精确规定为三步**（fmt / clippy / deny）。把依赖校验塞进 `check` 会让 `check` 的实际行为超出规格定义，并使 A7 的"三步摘要"证据失真。取舍是：`verify-deps` 作为**独立必过任务**，由 CI 单独一步调用（2.1.3.5），本地由 `just verify-all` 一次跑全。这既满足 spec §5.3.1-1（四个任务都要能单独跑通），也不改变 `check` 的定义。

#### 2.1.3.5 CI 工作流步骤序列

**决策**：GitHub Actions，单 job `gate`，`runs-on: ubuntu-latest`（A0-2；平台覆盖的取舍见 2.5.3 缺口项 G-08）。

| # | 步骤 | 命令 / 动作 | 必需性 | 失败语义 |
| --- | --- | --- | --- | --- |
| 1 | `checkout` | `actions/checkout@v4`（`fetch-depth: 1`） | 必过 | 红 |
| 2 | `工具链与解释器版本（证据）` | `rustc --version`、`cargo --version`、`rustup show active-toolchain`、`python3 --version` | 必过 | 红（同时产出 AC 所需的版本证据；python 行是 G-15 的唯一可追溯证据） |
| 3 | `缓存` | `actions/cache@v4`：`~/.cargo/registry`、`~/.cargo/git`、`target/` | 必过（缓存未命中时仍通过） | 不因缓存未命中失败（spec §5.4.1-6） |
| 4 | `安装工具` | `taiki-e/install-action@v2`，`tool: just,cargo-nextest,cargo-deny`（版本钉住并写入步骤名） | 必过 | 红 |
| 5 | `校验器自测` | `just verify-self` | 必过 | 红（校验器自身不可信时，后续所有"绿"都不成立；放在依赖校验之前） |
| 6 | `依赖方向` | `just verify-deps` | 必过 | 红（约 5s 暴露结构性违规，spec §4.1-3） |
| 7 | `静态门禁` | `just check` | 必过 | 红 |
| 8 | `测试门禁` | `just test` | 必过 | 红（允许 `0 tests run`，但必须打印计数） |
| 9 | `仓库卫生` | `just verify-hygiene` | 必过 | 红 |
| 10 | `占位契约` | `just verify-placeholders` | 必过 | 红（占位返回 0 即红） |
| 11 | `CI 契约` | `just verify-ci` | 必过 | 红（自检工作流文本） |
| 12 | `[skipped][T-09] 快照校验` | `if: ${{ false }}` + `run: echo "SKIPPED..."`（完整命令保留在 `run` 内注释形态） | 显式 skipped | 不执行 |
| 13 | `[skipped][T-24] WASM 构建` | `if: ${{ false }}`，命令 `trunk build --release` | 显式 skipped | 不执行 |
| 14 | `[skipped][T-01] 桌面壳构建` | `if: ${{ false }}`，命令 `cargo tauri build --no-bundle` | 显式 skipped | 不执行 |
| 15 | `门禁摘要（真实日志证据）` | 打印四步结论 + 五项校验结论 + 三项 skipped 清单 + 启用任务编号 | 必过 | 红 |

> v1.1 相对 v1.0 的变化：插入第 5 步 `verify-self`（后续步骤整体后移一位），第 2 步增加 `python3 --version`。**净增 1 步（14 → 15）**，无其他调整。CI 的"必过步骤"集合仍**严格包含** spec §5.4.1-1 的四步（fmt/clippy/nextest/deny，经 `just check` / `just test` 间接执行），新增步骤不改变该四步的定义。

**工作流级设置**：

| 项 | 取值 | 理由 |
| --- | --- | --- |
| 触发 | `pull_request`（目标 `main`）+ `push`（`branches: [main]`） | spec §5.4.1-5、§6.4.2 |
| `permissions` | `contents: read` | 最小权限；`cargo-deny` 拉公告库不需要仓库写权限 |
| `concurrency` | `group: ci-${{ github.ref }}`、`cancel-in-progress: true` | 同分支连推时取消旧跑，控制成本 |
| `timeout-minutes` | 20 | 与 spec §4.1-2（缓存命中 ≤10min）留 2 倍余量 |
| 缓存键 | `${{ runner.os }}-t06-${{ hashFiles('rust-toolchain.toml') }}-${{ hashFiles('Cargo.lock') }}` | spec §5.4.1-6 要求键含工具链版本与锁哈希；用**显式 key** 而非第三方缓存动作的隐式哈希，是为了让 `check_ci_contract.py` 能静态断言键的构成 |
| 环境变量 | `CARGO_TERM_COLOR: always`、`CARGO_INCREMENTAL: 0`（CI） | 日志可读 + 缓存体积可控 |

**明确禁止的写法**（静态校验对象，spec §5.4.1-4、§6.4.6）：`continue-on-error: true`、`|| true`、`set +e`、把必过步骤整体重定向到 `/dev/null`。

#### 2.1.3.6 校验脚本载体与语言分层规则

##### 2.1.3.6.1 载体选择（三选一，附被否理由）

**约束三角**：spec §4.4-4 要求"一处脚本**或**一处 just 任务"，并在 v1.2 补注"脚本位于 `scripts/`，语言为 Python 3 标准库"（S-08）；而 Rust 侧的两条路都被封死——①新增第 10 个 crate（`xtask`）被 spec §1.4-6 禁止；②把逻辑塞进 `sc-cli` 被 spec §5.3.1-8 / §6.2-3 禁止（骨架期 `sc-cli` 不得含可执行子命令逻辑）。因此**脚本是唯一合规载体**，剩下的问题只是"用哪种语言写这个脚本"。用户 2026-11-16 裁决「主要语言 Rust，但并非仅限 Rust」解除了"脚本语言必须是 sh/Rust"的隐含前提；**spec v1.2 已把该裁决写成 §5.5.1-7（N1）与 §5.5.1-8（N2）**，本小节的结论不再是设计单方面选择。

| 方案 | 判定可行性 | 依赖成本 | 自测能力 | 结论 |
| --- | --- | --- | --- | --- |
| **A. POSIX sh（v1.0 采用，v1.1 废弃）** | 差。允许边矩阵需解析 `spec.md` 的 Markdown 表格并做双向集合运算，`cargo metadata` 是 JSON——sh 只能靠 `awk`/`sed`/`grep` 做模式匹配，JSON 里的嵌套数组与转义字符串无法可靠提取，必须引入 `jq` 或 `python` 才能正确 | 表面最低，实际要么引入 `jq`（额外二进制依赖），要么写脆弱的正则 | **无**。shell 没有内置测试框架，负向验证只能人工改真实仓库 | **否决**：v1.0 的"零额外运行时"承诺与"能正确读 JSON"不可兼得，二者必舍其一 |
| **B. Rust（`xtask` 或塞进 `sc-cli`）** | 最好（`cargo_metadata`/`serde_json` 生态成熟） | **违规**：第 10 个 crate 被 spec §1.4-6 禁止；`sc-cli` 子命令逻辑被 spec §6.2-3 禁止 | 好（`#[test]`） | **否决**：需要先改规格的 crate 集合，属"为工具改架构" |
| **C. Python 3 + 标准库（v1.1 采用，v1.2 由 spec 条款确认）** | 好。`json` 解析 `cargo metadata`；`re` 解析 Markdown 表格；`itertools`/`set` 做双向差集；`tomllib`（3.11+）读清单 | 新增一个运行时前置 `python3`（第二运行时），但 **`dependencies = []`**，不产生任何第三方包、不产生 `node_modules`、不随产品分发 | **好**。标准库 `unittest` 提供可复现的负向验证，把"mutation 只能手工做"变成"`just verify-self` 一条命令" | **采用**：**spec §5.5.1-7（N1）已限定 L2 源码仅 `.py`、§5.5.1-8（N2）已限定零第三方依赖与 `requires-python >= 3.11`**；且 spec §5.6.2 的 A5/A10/A11 要求"差集为空""命中数 0"这类**计数级证据**，只有能正确解析 JSON 的载体才给得出 |

**这个选择的代价（必须写出来，不做修饰）**：

1. **运行时前置由 1 个变 2 个**（rustup/cargo + python3）。`python3` 缺失会让 4 个校验门禁同时报 `command not found`，掩盖真实契约状态 → 已由 `just setup` 的 `python3` 存在性检查与 `EXIT_ENV=3` 兜住（§2.1.3.1）；**spec §4.5-5 已把 `python3 >= 3.11` 写成兼容性前置（S-09）**，不再是"超出规格的环境要求"。
2. **Python 版本未锁定**。`rust-toolchain.toml` 能把 Rust 钉在 1.85.0，Python 没有等价机制 → CI 端只打印 `python3 --version` 作为证据，缺口登记为 G-15；spec §4.5-5 同样**明示 CI 端未锁定**，与 G-15 口径一致。
3. **`__pycache__` 副作用**。Python 默认写字节码会破坏"只读" → 强制 `python3 -B`（§2.1.3.6.4），并在扫描根排除 `__pycache__/`（A0-4）作为双保险。
4. **启动开销**。`python3 -c pass` 实测约 20–40ms；spec §4.1-3 给依赖方向断言 5s 预算，其中约 4.5s 花在 `cargo metadata`/`cargo tree` 上，解释器开销占比 <1%，**不构成风险**。

##### 2.1.3.6.2 语言分层白名单 `LANGUAGE_LAYER_RULES`（机器可校验）

用户裁决"主要语言 Rust、非仅限 Rust"若不落成规则，就只是一句无法验收的口头约束。本方案把它形式化为**五层白名单 + 四条不变量**，由 `check_file_whitelist` **单一函数**应用（避免"第二个判定点"），规则数据存于 `scripts/scverify/contracts.py` 的 `LANGUAGE_LAYER_RULES` 常量。

**条款锚点（v1.2）**：本小节的规则**逐字对齐 `spec §5.5.1-7`（N1）**，其"源码 / 清单"区分来自 spec §5.5.1-2 与附录 A 勘误 1；"零第三方依赖"部分对齐 `spec §5.5.1-8`（N2），由 `check_py_deps_empty` + `check_script_stdlib_only` 落点（§2.1.3.6.3）。设计不再持有比 spec 更宽松的口径。

| 层 | 归属含义 | 扫描根下的路径模式 | 允许的**源码**语言 | 允许的**清单/配置**文件 | 判定口径 |
| --- | --- | --- | --- | --- | --- |
| **L1** 业务实现 | 产品能力 | `crates/**` | **仅 Rust**（`*.rs`） | `Cargo.toml`（**清单，不计入源码计数**） | 源码扩展名 ≠ `.rs` → 失败（含 `.py`/`.sh`/`.js`/`.ts`）；`Cargo.toml` 按清单基名放行，**不计入 I-1 的 `rust_sources`**（9 = 8 `lib.rs` + 1 `main.rs`） |
| **L2** 工程工具 | 门禁与校验 | `scripts/**` | **仅 Python 3**（`*.py`） | `pyproject.toml`（**清单，不计入源码计数**） | 源码扩展名 ≠ `.py` → 失败（含 `.sh`/`.js`/`.ts`/`.rs`）；`pyproject.toml` 按清单基名放行，**不计入 I-2 的 `tool_sources`**（16 = 17 文件 − 1 清单） |
| **L3** 门禁与配置 | 声明式配置 | 仓库根（非目录）与 `.github/**` | 无源码 | `justfile`、`*.toml`、`*.lock`、`*.yml`/`*.yaml`、`.gitignore` | 白名单外扩展名/基名 → 失败（spec §5.5.1-2/-7 的 L3 集合，v1.2 含 `*.lock`） |
| **L4** 文档 | 规范文本 | **未被 L1–L3 更具体路径模式命中的** `*.md` | — | `*.md` | 只登记类型，**不做内容判定**。`crates/*/README.md` 归 **L4** 而非 L1（spec §5.5.1-7 的 L4 限定语与附录 A 勘误 2） |
| **L5** 平台绑定 | JS/MV3/移动原生/CSS | `ui/bridge/bridge.js`、`apps/extension/**`、`apps/mobile/{ios,android}/**`、`ui/styles/**` | JS / Swift / Kotlin / CSS | — | **T-06 内一律不得存在**；出现即失败并提示"属 T-02 / T-12 / T-34 / T-24"（spec §5.5.1-4、§5.5.1-7 的 L5 行） |

**规则数据结构形态**（字段即契约，不写实现）：每条规则为 `LayerRule(layer_id, path_globs, allowed_source_suffixes, allowed_manifest_basenames, owner_task)`；`check_file_whitelist` 的算法是——①枚举扫描根下全部文件（排除 `A0-4` 的排除目录）→ ②**先按文件类型筛出"该类型被允许"的候选层**（源码扩展名命中 `allowed_source_suffixes`，或基名命中 `allowed_manifest_basenames`）→ ③在候选层中按 `path_globs` **最长前缀匹配**归层 → ④同长度时取层级更具体者（L1/L2 优先于 L4）→ ⑤未命中任何层或落在 L5 → 记为违规。**五层之外的一切路径都判违规**（默认拒绝，不是默认放行）。

> **为什么第 ② 步先按类型过滤（v1.2 勘误的关键）**：若只做"先最长前缀、再判类型"，`crates/sc-core/README.md` 会被归入 L1（`crates/**` 前缀更长）并因"非 `.rs`"判红；`crates/*/Cargo.toml` 会被当作源码计入 `rust_sources` 使 I-1 从 9 变 18。先按类型筛候选层，再在候选层内取最长前缀，等价于 spec §5.5.1-7「L4 只覆盖未被 L1–L3 更具体模式命中的 `*.md`」与「L1 源码仅 `*.rs`、清单仅 `Cargo.toml`」两句的合成语义，同时让 `LANGUAGE_LAYER_RULES` 与 spec 条文保持一对一引用。

**四条跨层不变量（即"主要语言是 Rust"的可量化证据；验收落点 = spec §5.6.2 A10）**：

| 编号 | 不变量 | 证据形态 |
| --- | --- | --- |
| **I-1** | `crates/**` 下**源码文件**扩展名集合恰为 `{.rs}`，计数 = **9**（8 个 `lib.rs` + 1 个 `main.rs`；9 个 `Cargo.toml` 为清单，不计入） | `rust_sources=9 suffixes=[.rs]` |
| **I-2** | `scripts/**` 下**源码文件**扩展名集合恰为 `{.py}`，计数 = **16**（17 个文件中 1 个为 `pyproject.toml` 清单） | `tool_sources=16 suffixes=[.py]` |
| **I-3** | 全仓非 Rust 源文件计数 == `scripts/**` 下 `.py` 计数（即**除工具层外无第二门语言**） | `non_rust_sources=16 all_in=tool_layer` |
| **I-4** | `package.json` / `node_modules` / `.js` / `.ts` / `.tsx` / `.css` / `.swift` / `.kt` / **`.sh`** 命中数各为 **0**（**与 spec §5.5.1-3 的禁止清单同构**，v1.2 已连带补齐 `*.sh` 与 `*.tsx`） | `forbidden_hits=0` |

> **N1/N2 的验收归属（不改分母）**：I-1…I-4 是 spec §5.5.1-7（N1）与 §5.5.1-8（N2）的**唯一验收落点**，均落在 `A10`；spec §5.6.2 注 2 明确"不新增验收项"，故 `A1–A12` 的 12 项分母、§5.6.1-4 的通过定义与 §5.7.1-2 的进度公式**均不变**。N2 的"零第三方依赖"由 `check_py_deps_empty`（清单为空）与 `check_script_stdlib_only`（非标准库导入计数 0）两条断言承载，证据并入 A10 的输出，不单列 AC。

**为什么用"分层"而不是"一张全局扩展名白名单"**：全局白名单只能回答"`.py` 允许吗"，回答不了"`.py` 允许出现在哪里"。而用户的约束恰恰是**位置敏感的**——`crates/sc-core/src/model.py` 与 `scripts/verify_deps.py` 在全局白名单下同等合法，但前者违反"业务语言 Rust"，后者才是裁决允许的工具脚本。分层规则让这条区别变成机器可判定的，而不是靠评审记忆。

##### 2.1.3.6.3 文件构成与检查函数清单

`scripts/` 共 **17 个文件**：1 个依赖声明 + 5 个共享模块 + 4 个入口 + 1 个测试包声明 + 1 个测试支撑 + 5 个测试文件。共享模块承担"数据与输出助手"与 `cargo` 调用，**不承担判定**；判定只存在于 4 个入口内（单点性见 §2.1.3.6.6）。

| 文件 | 单一职责 | 内部检查函数（中文名 / 英文名） | 行数估算 |
| --- | --- | --- | --- |
| `scripts/pyproject.toml` | 声明 `dependencies = []`、`requires-python = ">=3.11"`、`[tool.unittest]` 无关项不写 | 无逻辑；`check_py_deps_empty` 断言其 `dependencies` 为空列表 | 8–12 |
| `scripts/scverify/__init__.py` | 包标记，仅导出 `__all__` | 无 | 3–5 |
| `scripts/scverify/contracts.py` | **数据唯一存放点**：`EXPECTED_MEMBER_COUNT = 9`、`EXPECTED_ALLOWED_EDGE_COUNT = 21`、`EXPECTED_MEMBER_NAMES`、`FROZEN_CONTRACT_SHA256`、`LANGUAGE_LAYER_RULES`（含 `allowed_source_suffixes` 与 `allowed_manifest_basenames` 两个字段）、`SCAN_EXCLUDED_DIRS`、`FORBIDDEN_ARTIFACT_PATTERNS`（**与 spec §5.5.1-3 同构：含 `.tsx` 与 `.sh`**）、`CLOUD_KEYWORDS`、`EXIT_OK/EXIT_STUB/EXIT_CONTRACT/EXIT_ENV`、`PLACEHOLDER_TASKS` | 无判定逻辑（防止出现"第二个判定点"） | 90–120 |
| `scripts/scverify/report.py` | 输出格式与退出码语义：`report_pass` / `report_fail` / `summary` / `emit` | 无判定逻辑 | 50–70 |
| `scripts/scverify/cargo.py` | `cargo metadata` / `cargo tree` 调用、JSON 解码、失败转 `EXIT_ENV` | 无判定逻辑（只返回结构化数据） | 70–95 |
| `scripts/scverify/scan.py` | 文件枚举（`os.walk` + **排序**）、按 `LANGUAGE_LAYER_RULES` 归层（**类型候选层 → 最长前缀**）、文本行检索 | 无判定逻辑（只返回 `(path, layer)` 与命中行） | 60–85 |
| `scripts/verify_deps.py` | 依赖方向（spec §5.2 全部 8 条规则） | 见 2.1.3.2 的 9 个 `check_*` + 1 条指纹输出 | 190–240 |
| `scripts/check_placeholders.py` | 占位命令契约（spec §5.3.1-4/-5） | 占位存在且非零 / `check_placeholder_contract`；占位体无构建命令 / `check_placeholder_no_build` | 70–95 |
| `scripts/check_repo_hygiene.py` | 文件类型分层、黑名单、红线词、绝对路径、crate 注释、骨架体积、**工具层边界**（**spec §5.1.1-7、§5.5.1-1/-2/-3/-5、§5.5.1-7(N1)、§5.5.1-8(N2)、§5.3.1-7**） | 分层白名单 / `check_file_whitelist`；黑名单计数 0 / `check_forbidden_artifacts`；云调用词计数 0 / `check_cloud_keyword`；无绝对路径 / `check_abs_path`；入口注释三要素 / `check_crate_header`；骨架体积上限 / `check_skeleton_size`；脚本零第三方依赖 / `check_script_stdlib_only`；声明零依赖 / `check_py_deps_empty` | 170–220 |
| `scripts/check_ci_contract.py` | 工作流文本契约（spec §5.4.1、§6.4） | 触发范围 / `check_ci_trigger`；必过步骤 / `check_ci_required_steps`；skipped 显式 / `check_ci_skipped_steps`；无掩盖失败 / `check_ci_no_masking`；缓存键 / `check_ci_cache_key`；工具链锁定 / `check_toolchain_pin`；无重复逻辑 / `check_no_duplicate_logic` | 130–170 |
| `scripts/tests/__init__.py` | 测试包标记 | 无 | 3–5 |
| `scripts/tests/support.py` | 临时仓库副本（`tempfile` + `shutil.copytree`）、最小假 cargo JSON 构造、断言辅助 | 无判定逻辑 | 80–110 |
| `scripts/tests/test_verify_deps.py` | 9 个 `check_*` 的正向与负向（M-01…M-04 的自动化形态） | — | 140–190 |
| `scripts/tests/test_check_placeholders.py` | 占位契约 2 条断言的正/负向（M-05） | — | 70–100 |
| `scripts/tests/test_repo_hygiene.py` | 分层白名单、I-1…I-4 不变量、stdlib-only、绝对路径（M-06/M-07/M-12/M-13/M-14/M-15） | — | 140–190 |
| `scripts/tests/test_ci_contract.py` | 6 条 CI 契约断言的正/负向（M-08/M-09） | — | 100–140 |
| `scripts/tests/test_report.py` | 输出格式契约：`SUMMARY exit=` 与 `sys.exit` 一致、两次运行输出逐字节相同（P-3/P-5 的回归护栏） | — | 60–90 |

##### 2.1.3.6.4 Python 载体的六条硬约束

这六条不是风格建议，而是"换载体后仍能守住 spec §4.2-1 确定性、spec §4.4 单点性、R4 语言约束"的必要条件，全部有机器校验或固定调用形态兜底。

| # | 约束 | 为什么必须 | 兜底检查 / 形态 |
| --- | --- | --- | --- |
| P-1 | **只读、禁字节码**：一律 `python3 -B` 启动，不写 `__pycache__/` | 破坏"只读"会让 CI 并行/重复执行产生仓库副作用 | `justfile` 中四条入口命令固定带 `-B`；扫描根排除 `__pycache__/`（A0-4）；`check_no_duplicate_logic` 断言任务体带 `python3 -B` |
| P-2 | **零第三方依赖**：`dependencies = []`，import 只用标准库 | 否则等于引入包管理器与依赖锁定，R4 的"不得引入 Node 工具链"精神被绕过 | `check_py_deps_empty`（清单断言）+ `check_script_stdlib_only`（AST 解析 `import` 名，与 `sys.stdlib_module_names` 比对，实测该集合 296 项） |
| P-3 | **确定性排序**：文件枚举、集合比较、违规明细、指纹计算前一律排序 | `os.walk` 顺序随文件系统变化；不排序会让 `FROZEN_CONTRACT_SHA256` 每次不同 | `FROZEN_CONTRACT_SHA256` 冻结后重跑必须一字不差；`verify-self` 复跑两次比对 |
| P-4 | **纯函数式判定**：4 个入口的 `check_*` 接受"数据 + 根目录"，不读环境变量、不读时钟 | 否则 `unittest` 无法稳定构造输入，mutation 不可复现 | `verify-self` 全部用例基于 `support.py` 的假仓库 |
| P-5 | **单点判定**：判定逻辑只在 4 个入口；`scverify` 只提供数据、输出、cargo 调用、枚举 | 守住 spec §4.4-4 | `check_no_duplicate_logic` 静态检查 + `scverify` 内**不得出现** `check_` 前缀函数（命名即边界，可由 `verify-self` 断言） |
| P-6 | **不碰 `crates/`**：脚本不生成、不修改任何 `.rs` 文件 | 防止工具层"顺手"改业务代码绕过 A0-4 | `check_skeleton_size` 的写保护 + 脚本只读断言（无 `open(..., "w")` 目标在 `crates/` 下） |

##### 2.1.3.6.5 输出契约

**输出契约**（所有校验脚本统一，目的是让 AC 的证据可直接复制）：

| 字段 | 形态 | 说明 |
| --- | --- | --- |
| 结果行 | `[PASS] <中文检查名> (<check_fn>) :: <计数证据>` / `[FAIL] ...` | 每条断言必带**计数**，例如 `members=9 names=[sc-core,...]`、`hits=0`、`edges=21` |
| 摘要行 | `SUMMARY passed=<n> failed=<m> exit=<code>` | 供 AC 记录与 CI 摘要步复用 |
| 违规明细 | `  - <来源> -> <目标> :: <原因>` | 逐行列出，禁用"存在若干违规"这类模糊措辞 |
| 退出码 | 见下表 | 让调用方（just / CI / 人）可区分失败类型 |

| 退出码 | 常量 | 含义 |
| --- | --- | --- |
| 0 | `EXIT_OK` | 全部通过 |
| 1 | `EXIT_STUB` | 占位命令未实现（只有 `scripts/check_placeholders.py` 会主动产生） |
| 2 | `EXIT_CONTRACT` | 契约违规（结构/依赖/文件/工作流不符） |
| 3 | `EXIT_ENV` | 环境缺失（`cargo`/`just`/`cargo-nextest`/**`python3`（<3.11 视为缺失）** 等不可用） |

##### 2.1.3.6.6 单点性的可检验形态

CI 与本地**都**只通过 `just <task>` 触达；`justfile` 的校验任务体**只允许**是 `python3 -B scripts/<entry>.py` 加必要的参数透传，**不得出现任何 `cargo metadata`/`cargo tree`**。这条由 `check_ci_contract.py` 的 `check_no_duplicate_logic` 静态检查 `justfile` 中 `verify-*` 任务体保证——它在结构上无法出现第二份实现。

v1.1 相对 v1.0 收紧了两点：①任务体必须是 `python3 -B` 前缀（P-1，防 `__pycache__`）；②`scverify/` 内**不得定义** `check_` 前缀的函数（P-5，命名即边界），由 `verify-self` 的 `test_repo_hygiene.py` 断言。这两条把"共享模块只是助手、判定只在入口"从口头约定变成可失败的测试。

---

## 2.2 接口设计

### 2.2.1 总体设计

T-06 没有运行期 API，它的"接口"是五类**被机器或人依赖的契约**。分类依据是"谁来消费"与"违约会被谁发现"。

| # | 契约类别 | 消费者 | 稳定性等级 | 违约检测方式 | 变更策略 |
| --- | --- | --- | --- | --- | --- |
| CT-1 | `just` 任务契约（任务名、参数、退出码） | 开发者、AI、CI | **稳定** | `check_placeholder_contract`、CI 步骤引用 | 新增任务须说明用途并同步 spec §6.3.1；改名视为破坏性变更 |
| CT-2 | 成员清单契约（crate 名、路径、入口、依赖声明） | cargo、`scripts/verify_deps.py` | **稳定** | `check_member_set`、`check_edge_set`、编译期继承 | 增删成员须先改 spec §5.1/§6.1；增删依赖边须先改 spec §5.2 |
| CT-3 | 校验脚本 CLI（入口路径、`--root` 参数、输出行、退出码） | `justfile` | **实验**（T-06 内可调，T-07 起冻结） | `SUMMARY` 行格式断言 + `justfile` 内 `python3 -B` 前缀断言 | 骨架期允许调整；冻结后按 CT-1 规则管理 |
| CT-6 | **语言分层规则**（`LANGUAGE_LAYER_RULES` + 不变量 I-1…I-4） | 评审者、CI、后续 T-01/T-12/T-24/T-34 | **稳定** | `check_file_whitelist`、`verify-self` 的 I-1…I-4 用例 | 放宽任一层须先改 **spec §5.5.1-7（N1）** 并升报；spec v1.2 已把该规则写为条款，本设计不再持有可独立放宽的口径 |
| CT-4 | CI 工作流契约（触发、步骤集合、禁止写法、缓存键） | PR 门禁、评审者 | **稳定** | `check_ci_*` 六项 | 平台迁移需重开 A0-2 并同步 spec §6.4 |
| CT-5 | 入口注释契约（职责 / 组件编号 / 不做） | 评审者、后续任务 | **稳定** | `check_crate_header`（结构级） | 职责变化须同步 spec §5.1.1 表 |

**接口继承体系**：无。骨架期刻意不设计"通用校验框架"或"插件式检查器"——4 个入口各自独立，共享的只有 4 个**无判定能力**的模块（`contracts` 数据、`report` 输出、`cargo` 调用、`scan` 枚举）。Python 具备 `class` 与继承机制，但本方案**刻意不用**：不定义 `BaseChecker`、不注册插件、不做 `__subclasses__` 发现。理由：校验器的生命周期只有 T-06→T-07 的过渡，抽象化收益低于理解成本；而任何"检查器注册表"都会立刻制造出"第二个判定点"的位置，与 spec §4.4-4 的单点性要求相冲突。

**版本管理策略**：

1. **crate 版本**：9 个成员统一继承根清单的单一初始版本，且 `publish = false`——防止骨架被误发布到 registry（骨架期 `sc-*` 名称未被占用，误发布会造成不可逆的名称污染）。
2. **依赖版本**：骨架期**零外部依赖**，因此 `Cargo.lock` 内容几乎只含内部成员。这是刻意的：它让"缓存键含锁哈希"在骨架期也有意义（成员集合变化即改变锁哈希），同时避免 T-06 的 CI 依赖网络稳定性。
3. **接口版本**：CT-3 用"实验/稳定"两档而非语义化版本号。骨架期不引入版本字段，避免为不存在的消费者付成本。

### 2.2.2 接口清单

#### 2.2.2.1 CT-1 · `just` 任务契约

逐个任务给出契约。调用示例均为**可真实执行的命令行**，非伪代码。

**`just setup`**

| 项 | 内容 |
| --- | --- |
| 签名 | `just setup`（无参数） |
| 业务说明 | 让仓库进入"可编译、可校验"状态：工具链就绪 + 成员结构一致 + 锁文件生成 |
| 前置 | `cargo`、`rustup`、`just` 已安装；网络可用（首次需下载 1.85.0 工具链） |
| 后置 | `Cargo.lock` 存在；打印 `rustc --version`（须为 1.85.0）；打印 `members=9` |
| 异常映射 | 缺少工具 → 退出 3 + 逐条安装命令；成员缺失/多余 → 退出 2 + 名单；**不自动修复** |
| 调用示例 | `just setup` |

**`just check`**

| 项 | 内容 |
| --- | --- |
| 签名 | `just check`（无参数） |
| 业务说明 | 静态门禁三步：格式 → lint → 依赖许可证/安全 |
| 前置 | `just setup` 至少成功过一次（锁文件存在） |
| 后置 | 三步全过则仓库处于"格式与 lint 合规"状态；无副作用写回（`--check` 只读） |
| 异常映射 | 任一步失败 → 退出码非 0，**停在首个失败步骤**，保留该步原文（spec §5.3.1-2） |
| 调用示例 | `just check` |

**`just test`**

| 项 | 内容 |
| --- | --- |
| 签名 | `just test`（无参数） |
| 业务说明 | 动态门禁：`cargo nextest run --workspace` |
| 前置 | 已安装 `cargo-nextest` |
| 后置 | 打印真实计数行（骨架期为 `0 tests run`）；退出 0 |
| 异常映射 | 无测试但计数为 0 → 通过（spec §4.2-3）；任一用例失败 → 非 0；缺 nextest → 退出 3 |
| 调用示例 | `just test` |

**`just verify-deps`**

| 项 | 内容 |
| --- | --- |
| 签名 | `just verify-deps`（无参数） |
| 业务说明 | 依赖方向总校验：成员集合、边集双向差集、叶子纯度、R3、环、dev 边、外部依赖 |
| 前置 | 9 个成员可被 `cargo metadata` 解析（即 `cargo check` 不会因清单语法失败） |
| 后置 | 只读，无副作用；打印每条断言的计数证据与 `SUMMARY` |
| 异常映射 | 结构违规 → 2；`cargo` 缺失 → 3；`SUMMARY failed>0` 与退出码必然一致 |
| 调用示例 | `just verify-deps` |

**`just verify-hygiene` / `just verify-placeholders` / `just verify-ci`**

| 项 | 内容 |
| --- | --- |
| 签名 | 各无参数 |
| 业务说明 | 分别覆盖：文件与红线词（G5）、占位命令契约（G3）、CI 文本契约（G4） |
| 前置 | `verify-hygiene` 需构建产物已创建；另两者只读对应文件 |
| 后置 | 只读；打印计数证据 |
| 异常映射 | 契约违规 → 2；被检查对象缺失 → 2（"缺失即违规"，不视为通过） |
| 调用示例 | `just verify-ci` |

**`just verify-all`**

| 项 | 内容 |
| --- | --- |
| 签名 | `just verify-all` |
| 业务说明 | 本地一次性门禁：四个校验脚本顺序执行，任一失败即停 |
| 前置 | 同各子任务 |
| 后置 | 只读 |
| 异常映射 | 第一个失败脚本的退出码透传 |
| 调用示例 | `just verify-all` |

**`just default` 与占位任务**

| 项 | 内容 |
| --- | --- |
| 签名 | `just`（默认）/ `just test-regress` / `just ui-dev` / `just dev` / `just build` / `just build-mobile` |
| 业务说明 | 默认只列出任务清单；5 个占位任务按 2.1.3.3 表声明 |
| 前置 | 无 |
| 后置 | `default` 无副作用；占位任务无副作用（不构建、不写文件、不联网） |
| 异常映射 | 占位任务 → 退出 1 + `未实现 + 任务编号`（stderr） |
| 调用示例 | `just` ；`just dev`（期望非 0） |

#### 2.2.2.2 CT-2 · 成员清单契约

9 个成员的"清单即接口"。`publish = false` 由根清单统一继承。

| crate | 路径 | 形态 | 入口 | 组件 | 内部依赖声明（预声明） | 依赖数 |
| --- | --- | --- | --- | --- | --- | --- |
| `sc-core` | `crates/sc-core` | 库 | `src/lib.rs` | A7 | 无 | 0 |
| `sc-parser` | `crates/sc-parser` | 库 | `src/lib.rs` | A6 | `sc-core` | 1 |
| `sc-index` | `crates/sc-index` | 库 | `src/lib.rs` | A8 | `sc-core` | 1 |
| `sc-gateway` | `crates/sc-gateway` | 库 | `src/lib.rs` | A3 | `sc-core` | 1 |
| `sc-store` | `crates/sc-store` | 库 | `src/lib.rs` | A9 | `sc-core`、`sc-gateway` | 2 |
| `sc-tools` | `crates/sc-tools` | 库 | `src/lib.rs` | A5 | `sc-core`、`sc-parser`、`sc-index`、`sc-gateway`、`sc-store` | 5 |
| `sc-agent` | `crates/sc-agent` | 库 | `src/lib.rs` | A4 | `sc-core`、`sc-tools`（**无 `sc-store`**） | 2 |
| `sc-ingest` | `crates/sc-ingest` | 库 | `src/lib.rs` | A1（局部） | `sc-core` | 1 |
| `sc-cli` | `crates/sc-cli` | 二进制 | `src/main.rs` | 无（工具链入口） | 其余 8 个成员 | 8 |

**入口内容契约（非代码，形态约束）**：每个入口文件只允许出现——①`//!` 三要素注释块；②可选的空模块声明（一律 `pub`、无内容）；③库 crate 可有一个空的 `pub fn` 占位文档注释（不得有实现体逻辑）。**不写** `struct`/`enum`/`impl`/`use`/常量。这条由 `check_skeleton_size`（每入口 ≤ 15 行、关键字计数 0）与评审共同保证（spec §5.1.1-6、§6.2-3）。

#### 2.2.2.3 CT-3 · 校验脚本 CLI 契约

四个入口的**统一调用形态**为 `python3 -B scripts/<entry>.py [--root <dir>]`；`-B` 不是可选优化，而是 P-1 的契约要求（§2.1.3.6.4）。

| 脚本 | 参数 | 输出 | 断言数 | 退出码 |
| --- | --- | --- | --- | --- |
| `scripts/verify_deps.py` | 可选 `--root <dir>`（默认＝脚本上两级目录） | 9 条 `[PASS]/[FAIL]` + `CONTRACT_SHA256=<hex>` 证据行 + 违规明细 + `SUMMARY` | 9 + 1 | 0/2/3 |
| `scripts/check_placeholders.py` | 可选 `--root <dir>` | 2 条断言 + 每个占位任务的实测退出码（5 行）+ `SUMMARY` | 2 | 0/1/2/3 |
| `scripts/check_repo_hygiene.py` | 可选 `--root <dir>` | 8 条断言 + 越界文件/命中行明细 + `SUMMARY` | 8 | 0/2/3 |
| `scripts/check_ci_contract.py` | 可选 `--root <dir>` | 7 条断言（含 `check_no_duplicate_logic`）+ `SUMMARY` | 7 | 0/2/3 |

**`--root` 的设计理由**：负向验证（2.5.2 的 mutation 清单）需要在一份**临时副本**上制造违规，而不污染真实仓库。v1.1 下该能力由 `scripts/tests/support.py` 用 `tempfile` + `shutil.copytree` 实现，测试可**程序化**地创建副本、注入违规、断言变红、自动清理——这正是 shell 载体做不到的部分（v1.0 只能靠人工 `mktemp -d` 后再手敲命令）。

**退出码来源**：入口以 `sys.exit(code)` 返回，且必须与打印的 `SUMMARY exit=<code>` 一致；两者不一致本身视为脚本缺陷（由 `verify-self` 的 `test_report.py` 类用例断言）。

**输出示例（形态，非伪造结果）**：`[PASS] 成员集合精确为 9 (check_member_set) :: members=9 names=sc-agent,sc-cli,sc-core,...`。

#### 2.2.2.4 CT-4 · CI 工作流契约

| 项 | 契约 |
| --- | --- |
| 文件位置 | `.github/workflows/ci.yml`（spec §6.4.1） |
| 触发 | `pull_request` + `push.branches=[main]` |
| 必过任务引用 | 至少出现 `just verify-deps`、`just check`、`just test`、`just verify-hygiene`、`just verify-placeholders`、`just verify-ci` 六个任务名 |
| 禁止字符串 | `continue-on-error`、`|| true`（必过步骤内）、`set +e`、`>/dev/null`（必过步骤内） |
| 显式 skipped | 必须存在三条 `if: ${{ false }}` 步骤，名称分别含 `[skipped][T-09]`、`[skipped][T-24]`、`[skipped][T-01]` |
| 缓存键 | 必须同时含 `hashFiles('rust-toolchain.toml')` 与 `hashFiles('Cargo.lock')` |
| 工具链来源 | 不出现硬编码的 Rust 版本号（版本只能来自 `rust-toolchain.toml`） |
| 版本打印 | 必须存在 `rustc --version` 输出步骤 |

调用示例（CI 内实际写法）：`run: just check`。**不允许** `run: cargo clippy --workspace --all-targets -- -D warnings` 这类平行命令（spec §5.3.1-6）。

## 2.3 数据模型

T-06 的"数据"是**四份清单 + 一份契约视图**，不是业务实体。模型设计的目标是让"规格里的表格"与"仓库里的文件"之间只有一条可验证的映射，而不是两份各自维护的真相。

### 2.3.1 设计目标

| 目标 | 具体含义 | 衡量方式 |
| --- | --- | --- |
| 单一来源 | 成员集合、允许边、职责/不做、占位映射四项数据在仓库中各只有**一处**权威存放 | 2.3.2 的单一来源表逐项可追 |
| 可机器比对 | 权威来源与实现形态之间的差异可被脚本求出差集，而非靠人眼 | `check_edge_set` 的双向差集、`check_member_set` 的集合相等 |
| 零业务字段 | 模型里不出现任何 `kp`/`node`/`credit` 等业务概念 | 代码评审 + `check_cloud_keyword` |
| 骨架期无迁移成本 | 模型不引入版本号、不引入数据库、不引入序列化格式 | 无 `serde`/无 schema 文件 |
| 可扩展 | T-07 增加 lint、T-09 增加快照、T-24/T-01 启用构建步骤时，只改一处 | 每项的落点已在 2.6 列出 |

**与存量数据的兼容策略**：无存量数据可兼容（§1.1.1 实测 0 个源文件）。唯一需要"兼容"的是 `docs/` 已确立的术语与编号——本模型的字段命名一律沿用 spec 术语（成员 = member、允许边 = allowed edge、占位命令 = placeholder command），不新造同义词。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0

class WorkspaceManifest {
  members : List<MemberPath>
  version : Version
  edition : Edition
  rust_version : Msrv
  publish : Boolean
  lints : LintsProfile
  load()
  member_paths()
}

class MemberManifest {
  name : CrateName
  path : MemberPath
  shape : Lib | Bin
  entry : FilePath
  inherited : List<InheritedField>
  declared : List<DependencyDecl>
  load()
  declared_edges()
}

class DependencyDecl {
  target : CrateName
  kind : Normal | Dev | Build
  source : Workspace
}

class AllowedEdge {
  from : CrateName
  to : CrateName
  basis : DocRef
}

class MemberSpec {
  name : CrateName
  component : ComponentId
  responsibility : Text
  not_doing : Text
}

class PlaceholderTask {
  task : TaskName
  enabling_task : TaskId
  message : Text
  exit_code : ExitCode
}

class GateCheck {
  label_zh : Text
  function_name : Symbol
  exit_code : ExitCode
  evidence : Text
}

class GateReport {
  checks : List<GateCheck>
  passed : Count
  failed : Count
  contract_sha256 : Sha256
  exit_code : ExitCode
}

WorkspaceManifest "1" *-- "9" MemberManifest : 声明成员
MemberManifest "1" o-- "0..5" DependencyDecl : 声明依赖
DependencyDecl "0..1" --> "1" AllowedEdge : 必须落在
WorkspaceManifest "1" *-- "0..1" LintsProfile : 继承
MemberSpec "9" --> "1" MemberManifest : 同名映射
PlaceholderTask "5" --> "1" WorkspaceManifest : 由 justfile 声明
GateReport "1" *-- "1..24" GateCheck : 汇总
GateCheck "1" --> "1" GateCheck : 逐条证据
AllowedEdge "21" --> "9" MemberSpec : 端点必须存在
@enduml
```

**图的要点**（也是实现时必须守住的四条）：

1. `AllowedEdge` 的**端点**必须是 `MemberSpec` 中存在的 crate 名——否则矩阵里写了一个不存在的 crate，边集校验会因"允许边指向未知成员"而失败（`check_edge_set` 的隐含前置）。
2. `DependencyDecl.kind` 区分 normal/dev/build（2.1.3.2 的 `check_dev_edges` 依据）。
3. `GateReport.contract_sha256` 是**证据字段，不是断言字段**（2.1.3.2 已说明）。把它放进模型而非日志，是为了让验收报告的"契约指纹"可被同一次执行复现。
4. 类图**不含** `id`/`created_at`/`updated_at` 等技术字段——T-06 无持久化，不需要生命周期字段。

**单一来源表**（逐项给出权威来源、实现副本、漂移检测）：

| 数据 | 权威来源（不改） | 实现形态（新建） | 漂移检测 |
| --- | --- | --- | --- |
| 成员集合（9） | spec §6.1.1/§6.1.2 | 根 `Cargo.toml` 的 `members` | `check_member_set`：集合相等 + 计数 9 |
| 允许依赖边（21） | spec §5.2.1-3 表格 | **不复制**：`scripts/verify_deps.py` 运行时解析该表 | 解析结果计数须为 21，否则判"规格表不可解析"失败；解析结果的指纹与 `FROZEN_CONTRACT_SHA256` 比对并打印差异 |
| 职责 / 不做 | spec §5.1.1 表 | 各入口 `//!` 注释 | `check_crate_header`（结构级：含组件编号与"不做"）；语义一致性由评审承担 |
| 占位任务 → 启用任务 | spec §5.3.1-4 | `justfile` 提示文本 | `check_placeholder_contract`：断言任务号字面量出现 |
| edition / MSRV / 版本 | spec §6.1.3–6.1.4 | 根 `[workspace.package]` + 成员继承 | 编译期（继承失败即无法构建） |
| CI 步骤集合 | spec §5.4.1 + §6.4.3 | `.github/workflows/ci.yml` | `check_ci_required_steps` / `check_ci_skipped_steps` |
| 退出码语义 | 本设计 §2.1.3.6.5 | `contracts.py` 的 `EXIT_*` 常量 | `SUMMARY exit=<code>` 与 `sys.exit` 一致（`verify-self` 断言） |
| **语言分层规则** | **spec §5.5.1-7（N1）** + 本设计 §2.1.3.6.2 的机器化形态 | `contracts.py` 的 `LANGUAGE_LAYER_RULES` | `check_file_whitelist` + 不变量 I-1…I-4 |
| **Python 工具层依赖声明** | **spec §5.5.1-8（N2）**（`dependencies = []`、仅标准库、`requires-python >= 3.11`） | `scripts/pyproject.toml` | `check_py_deps_empty` + `check_script_stdlib_only` |

**为什么"允许边不复制成常量"**：若脚本内再存一份 21 条边的常量，就出现"spec 表"与"脚本常量"两份真相，spec 修订后脚本不会自动变红（只会悄悄用旧矩阵）。代价是 markdown 解析的脆弱性——用"解析出的边数必须 = 21，否则失败"来兜住：表格格式变了会立刻红，而不是静默取到空集后"通过"。**这是刻意选择了"响亮的失败"而非"安静的成功"**。

**`FROZEN_CONTRACT_SHA256` 与上述原则不冲突**：它存的**不是边列表**，而是一个 64 位 hex 指纹，由排序后的 `(from, to)` 元组序列算出。它的角色是**证据而非判定依据**——指纹变化时脚本打印 `[INFO] CONTRACT_SHA256 changed: <old> -> <new>` 并**照常判定**（spec 修订是合法变更，不该让本地门禁红），但验收报告必须记录该变化，否则"AC-05 通过"无法证明"比对的是当前规格"。这样既避免双份真相，又给"规格是否真的被比对过"留下可追溯的痕迹。
## 2.4 目录与文件清单

**共 43 个文件**（42 个新建 + 1 个由 cargo 生成）。v1.0 为 31 个；v1.1 因校验器改用 Python 增至 43 个，增量 12 个**全部位于 `scripts/`**（`lib/contract.sh` 1 个 → `scverify/` 5 个，净 +4；`pyproject.toml` +1；`scripts/tests/` 7 个），`crates/` 与根配置文件**零变化**。算术核对：`1+5+4+7 = 17`（scripts），`6 根新建 + 1 锁文件 + 1 CI + 17 + 18 crates = 43`。不创建 `apps/`、`ui/`、`fixtures/`、`examples/`、仓库根 `tests/`（spec §1.4-3、§6.1.6）。

树形结构（仅 T-06 交付物，`← 层` 标注语言分层）：

```
星际学伴/
├── Cargo.toml                     ← 新建  L3
├── Cargo.lock                     ← 由 cargo 生成，提交  L3
├── rust-toolchain.toml            ← 新建  L3
├── deny.toml                      ← 新建  L3
├── clippy.toml                    ← 新建  L3
├── justfile                       ← 新建（17 个任务）  L3
├── .gitignore                     ← 新建（含 __pycache__/）  L3
├── .github/workflows/ci.yml       ← 新建（15 步）  L3
├── scripts/                       ← L2 工具层：仅 Python 3
│   ├── pyproject.toml             ← 新建（dependencies = []）  L3 清单
│   ├── scverify/
│   │   ├── __init__.py            ← 包标记
│   │   ├── contracts.py           ← 常量与规则表（无判定）
│   │   ├── report.py              ← 输出格式与退出码（无判定）
│   │   ├── cargo.py               ← cargo 调用与 JSON 解码（无判定）
│   │   └── scan.py                ← 文件枚举与分层归类（无判定）
│   ├── verify_deps.py             ← 入口 1（9 条 check_* + 指纹）
│   ├── check_placeholders.py      ← 入口 2（2 条）
│   ├── check_repo_hygiene.py      ← 入口 3（8 条）
│   ├── check_ci_contract.py       ← 入口 4（7 条）
│   └── tests/                     ← unittest（仅标准库）
│       ├── __init__.py
│       ├── support.py             ← 临时副本 + 假 cargo JSON
│       ├── test_verify_deps.py
│       ├── test_check_placeholders.py
│       ├── test_repo_hygiene.py
│       └── test_ci_contract.py
└── crates/                        ← L1 业务层：仅 Rust
    ├── sc-core/     { Cargo.toml, src/lib.rs }
    ├── sc-parser/   { Cargo.toml, src/lib.rs }
    ├── sc-index/    { Cargo.toml, src/lib.rs }
    ├── sc-gateway/  { Cargo.toml, src/lib.rs }
    ├── sc-store/    { Cargo.toml, src/lib.rs }
    ├── sc-tools/    { Cargo.toml, src/lib.rs }
    ├── sc-agent/    { Cargo.toml, src/lib.rs }
    ├── sc-ingest/   { Cargo.toml, src/lib.rs }
    └── sc-cli/      { Cargo.toml, src/main.rs }
```

逐文件职责与"做对的判定"（行数为估算区间，用于约束"不填业务细节"）：

| # | 文件 | 层 | 职责 | 做对的判定 | 行数估算 |
| --- | --- | --- | --- | --- | --- |
| 1 | `Cargo.toml` | L3 | workspace 清单：9 成员、resolver、继承字段、内部依赖、lints | `cargo metadata --no-deps` 包数 = 9 | 35–50 |
| 2 | `Cargo.lock` | L3 | 锁文件（骨架期近乎只含成员） | 存在；内容随成员变化而变化 | 30–40 |
| 3 | `rust-toolchain.toml` | L3 | 锁 1.85.0 + `rustfmt`/`clippy` | `rustc --version` 打印 1.85.0 | 5–8 |
| 4 | `deny.toml` | L3 | 许可证白名单 + 公告库 + bans 策略 | `cargo deny check` 退出 0 | 20–35 |
| 5 | `clippy.toml` | L3 | 测试模块放行 `unwrap` | `just check` 不因 `unwrap_used` 误报 | 3–5 |
| 6 | `justfile` | L3 | 17 个任务（2.1.3.4）；校验任务体为 `python3 -B` | 任务名集合 ⊇ spec §6.3.1 的 9 个；`verify-*` 体无 `cargo metadata` | 95–140 |
| 7 | `.gitignore` | L3 | `target/`、`__pycache__/`、`*.pyc`、`.DS_Store` | `target/` 与 `__pycache__/` 不入库。**注意**：`.DS_Store` 已在工作区存在，`.gitignore` 不改变扫描枚举结果 → 与 L3 允许集合的冲突见 G-20，**A0-4 已于 2026-11-16 确认为扫描期排除** | 6–12 |
| 8 | `.github/workflows/ci.yml` | L3 | 15 步门禁（2.1.3.5） | 7 个 `just` 任务 + 3 个 skipped + python 版本行 | 95–130 |
| 9 | `scripts/pyproject.toml` | L3 | `dependencies = []`、`requires-python = ">=3.11"` | `check_py_deps_empty` 通过 | 8–12 |
| 10 | `scripts/scverify/__init__.py` | L2 | 包标记与 `__all__` | 无判定函数 | 3–5 |
| 11 | `scripts/scverify/contracts.py` | L2 | 常量与规则表：`EXPECTED_MEMBER_COUNT`、`EXPECTED_ALLOWED_EDGE_COUNT`、`FROZEN_CONTRACT_SHA256`、`LANGUAGE_LAYER_RULES`、`EXIT_*`、`PLACEHOLDER_TASKS` | 无 `check_` 前缀函数 | 90–120 |
| 12 | `scripts/scverify/report.py` | L2 | `report_pass` / `report_fail` / `summary` / `emit` | 输出行格式与 §2.1.3.6.5 一致 | 50–70 |
| 13 | `scripts/scverify/cargo.py` | L2 | `metadata` / `tree` 调用、失败归一为 `EXIT_ENV` | 不返回裸字符串，返回结构化数据 | 70–95 |
| 14 | `scripts/scverify/scan.py` | L2 | `os.walk` + **排序** + 分层归类 + 行检索 | 两次调用输出顺序一致（P-3） | 60–85 |
| 15 | `scripts/verify_deps.py` | L2 | 依赖方向 9 条断言 + 指纹输出 | `just verify-deps` 退出 0 + `SUMMARY` | 190–240 |
| 16 | `scripts/check_placeholders.py` | L2 | 占位契约 2 条断言 + 5 次实测 | 5 个任务均非 0 | 70–95 |
| 17 | `scripts/check_repo_hygiene.py` | L2 | 分层白名单、黑名单、红线词、绝对路径、注释、体积、stdlib-only、零依赖 8 条 | I-1…I-4 全成立 | 170–220 |
| 18 | `scripts/check_ci_contract.py` | L2 | CI 文本契约 7 条 | 全 `[PASS]` | 130–170 |
| 19 | `scripts/tests/__init__.py` | L2 | 测试包标记 | 无 | 3–5 |
| 20 | `scripts/tests/support.py` | L2 | `tempfile` 副本、假 `cargo metadata` JSON、断言助手 | 不写真实仓库 | 80–110 |
| 21 | `scripts/tests/test_verify_deps.py` | L2 | M-01…M-04 的自动化形态 | 每个 mutation 只让目标检查红 | 140–190 |
| 22 | `scripts/tests/test_check_placeholders.py` | L2 | M-05 正/负向 | 占位 `exit 0` 必红 | 70–100 |
| 23 | `scripts/tests/test_repo_hygiene.py` | L2 | M-06/M-07/M-12…M-15 + I-1…I-4 | 分层规则各层正/负向各 1 例 | 140–190 |
| 24 | `scripts/tests/test_ci_contract.py` | L2 | M-08/M-09 正/负向 | 6 条断言均可复现变红 | 100–140 |
| 25 | `scripts/tests/test_report.py` | L2 | `SUMMARY exit=` 与 `sys.exit` 一致性、排序稳定性 | 同输入两次输出逐字节相同 | 60–90 |
| 26–43 | 9×（`Cargo.toml` + 入口） | L1 | 成员骨架：继承字段 + 允许依赖 + `//!` 三要素 | `cargo check -p <crate>` ×9 全 0；入口 ≤15 行、关键字计数 0 | 每成员 12–25 |

> 上表脚本部分为 17 个文件（#9–#25），其中 `.py` 源文件 16 个（`pyproject.toml` 不是源文件），与 §2.1.3.6.2 的 I-2（`tool_sources=16`）一致。`tests/` 下 5 个 `test_*.py` 覆盖 4 个入口 + `report.py` 的输出/退出码契约。

**体积代价（v1.0 → v1.1，如实对比，不做修饰）**：

| 项 | v1.0 POSIX sh | v1.1 Python 3 | 变化 |
| --- | --- | --- | --- |
| `scripts/` 文件数 | 5 | 17 | +12 |
| `scripts/` 代码行数（估算区间） | 460–680 | 1374–1847（含 `test_report.py` 60–90） | **+914–1167** |
| 其中用于自测（`tests/`） | 0 | 450–620 | 从"人工 mutation"变为"可执行用例" |
| 其中用于 JSON/Markdown 解析 | 0（无解析能力，靠 `awk`/`grep` 模式匹配） | 120–165 | 换来 A5/A10/A11 的计数级证据 |
| 第三方依赖数 | 0 | **0**（`dependencies = []`） | 不变 |

这条代价不算小：校验器的代码量翻到约 2.7 倍。它的合理性建立在"spec §5.6.2 要求的是计数级证据、而 shell 给不出"之上；若评审认为"校验器代码量不应超过被校验对象"，则应改回 sh 并把 A5 的证据降级为"退出码 + 人工核对"——**这是需要用户确认的取舍，已登记为 D-12**。

**为什么这些文件不在清单里**（避免范围蔓延的显式否定）：

| 未创建的路径 | 归属 | 依据 |
| --- | --- | --- |
| `apps/desktop`、`apps/mobile`、`apps/extension` | T-01 / T-34 / T-12 | spec §1.4-3 |
| `ui/`（含 `bridge/bridge.js`、`styles/`） | T-02 / T-24 | spec §1.4-3/-4、§5.5.1-4 |
| `fixtures/` | T-09 起（语料） | development.md §2；T-06 无测试故无用例输入 |
| `xtask/` 或第 10 个 crate | 禁止 | spec §1.4-6、§5.1.1-5 |
| `README.md` / `ADR-*.md` | 非本任务产出 | agent.md §7 只要求"改架构时"新增 ADR；T-06 未改变架构 |
| **仓库根 `tests/`**、`benches/`、`examples/` | 后续任务 | spec §6.1.6（不得作为独立成员）、§6.2-5（测试可为空）。**注意**：`scripts/tests/` 属工具层，不是 Cargo 的 `tests/`，不构成 workspace 成员，与本行不冲突 |
| `scripts/lib/*.sh`、任意 `.sh`/`.js`/`.ts`/`.css` | **v1.1 新增否定项** | L2 层仅允许 `.py`（§2.1.3.6.2）；sh 方案已废弃（D-9） |
| `scripts/requirements.txt`、`poetry.lock`、`.venv/`、`ruff.toml`、`mypy.ini` | **v1.1 新增否定项** | `dependencies = []` 与"零第三方依赖"（P-2）；引入任一项等于引入包管理链路 |

## 2.5 验收与自检

### 2.5.1 AC-01 … AC-12 与 spec 的对应

> AC-xx 与 spec §5.6.2 的 `A1…A12` **一一等价**（见 0.1）。表内"当前可执行性"一列是 **v1.1 时点（实现前）** 的结论；**v1.2 现状复核见本表下方的实测块**（2026-11-16，43 个交付文件已落地）。保留旧列是为了不篡改历史结论，不是当前事实——**下游引用请以实测块为准**。

| AC | 对应 spec | 命令 | 期望 | 证据形式 | 当前可执行性（**v1.1 时点**，非现状） |
| --- | --- | --- | --- | --- | --- |
| AC-01 | A1 | `just verify-deps`（内含 `cargo metadata --no-deps --format-version 1`） | 9 个包，名称集合精确匹配 | `members=9 names=...` + 退出码 | ✗ 无实现（入口未创建） |
| AC-02 | A2 | `cargo check --workspace --all-targets` | 退出码 0 | 命令日志 | ✗ 无 `Cargo.toml` |
| AC-03 | A3 | `cargo check -p <crate>` ×9 | 9 次均 0 | 9 条摘要 | ✗ 同上 |
| AC-04 | A4 | `cargo tree -p sc-core` | 无 `sc-*`、无 `reqwest/tokio/tauri` | 命中数 0 | ✗ 同上 |
| AC-05 | A5 | `just verify-deps`（`python3 -B scripts/verify_deps.py`） | 双向差集为空 | `SUMMARY passed=9 failed=0` + `CONTRACT_SHA256=<hex>` | ✗ 无 `just`（`which just` 未找到） |
| AC-06 | A6 | `cargo tree -p sc-agent`（或 `just verify-deps` 内 `check_agent_no_store`） | 不含 `sc-store` | 命中数 0 | ✗ 无实现 |
| AC-07 | A7 | `just check` | 退出码 0 | 三步摘要 | ✗ 无 `just`；`cargo-deny` 未安装 |
| AC-08 | A8 | `just test` | 退出 0 + 真实计数 `0 tests run` | 计数行 + 退出码 | ✗ 无 `just`；`cargo-nextest` 未安装 |
| AC-09 | A9 | `just test-regress` / `ui-dev` / `dev` / `build` / `build-mobile` | 5 条均非 0，含"未实现 + 任务编号" | 5 条退出码 + 提示片段 | ✗ 无 `just` |
| AC-10 | A10 | `just verify-hygiene`（`check_file_whitelist` 应用 `LANGUAGE_LAYER_RULES`；条款锚点 **spec §5.5.1-2 + §5.5.1-7(N1) + §5.5.1-8(N2)**） | **逐字对齐 spec §5.6.2 A10**：黑名单命中 0；且 I-1 `rust_sources=9`、I-2 `tool_sources=16`、I-3 `non_rust_sources=16 all_in=tool_layer`、I-4 `forbidden_hits=0` **四项计数全部成立** | **文件清单 + I-1…I-4 四行计数证据**（不是"⊆ 白名单"式布尔结论） | ✗ 无实现（A0-4 已于 2026-11-16 确认） |
| AC-11 | A11 | `just verify-hygiene`（`check_cloud_keyword`；条款锚点 **spec §5.5.1-5**） | 构建产物范围内 `createWorkBuddyCloud` / `/.cloud/llm/` 命中 0 | 计数 0 | ✗ 无实现（A0-4 已于 2026-11-16 确认） |
| **AC-12** | A12 | `just verify-ci` | 六任务引用 + 3 skipped + 无 `continue-on-error` | 工作流片段 + 断言行 | ✗ 无工作流文件 |
| **AC-13**（新增，不属 spec A1–A12 计数） | — | `just verify-self`（`python3 -B -m unittest discover -s scripts/tests -t scripts -v`） | 全部用例通过，且每个变红用例都能复现红 | `Ran N tests ... OK` + 用例名清单 | ✗ 无实现 |

**v1.2 现状复核（2026-11-16 实测，命令与输出均为真实运行，未修饰）**

| AC | 实测命令（绕开缺失的 `just`，直调同一实现） | 实测输出（关键片段） | 退出码 | 状态 |
| --- | --- | --- | --- | --- |
| AC-01 | `cargo metadata --no-deps --format-version 1` | `members=9`，名称集合 = `{sc-agent, sc-cli, sc-core, sc-gateway, sc-index, sc-ingest, sc-parser, sc-store, sc-tools}` | 0 | **✓ 通过** |
| AC-02/AC-03/AC-04 | 未在本轮运行 `cargo check` / `cargo tree` | —— | —— | **未验证**（如实登记，不推测） |
| AC-05 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`allowed=21 actual=21 missing=0 unexpected=0`；`CONTRACT_SHA256=1a813c76…dcdc9` | 0 | **✓ 通过（经脚本直调）** |
| AC-06 | 同上（`check_agent_no_store`） | `agent_store_edges=0 tree_hits=0` | 0 | **✓ 通过（经脚本直调）** |
| AC-07 | 未运行（`which just` → MISSING；`cargo-deny` 状态未复核） | —— | —— | **未验证** |
| AC-08 | 未运行（`just` / `cargo-nextest` 缺失） | —— | —— | **未验证** |
| AC-09 | `python3 -B scripts/check_placeholders.py` | `passed=2 failed=0`；5 个占位任务 `exec=unverified`；`ENV just 不可用：占位命令退出码未验证` | **3** | **部分**：静态契约通过，**退出码未实测** |
| AC-10 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`files=43 violations=0`；`I-1 rust_sources=9`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0` | 0 | **✓ 通过（A0-4 已于 2026-11-16 确认，可按规格口径判绿）** |
| AC-11 | 同上（`check_cloud_keyword`） | `hits=0` | 0 | **✓ 通过** |
| AC-12 | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0`；`required=7 missing=0`；`skipped=3`；`hash_toolchain=True hash_lock=True` | 0 | **✓ 通过（经脚本直调）** |
| AC-13 | `python3 -B -m unittest discover -s scripts/tests -t scripts -v` | `Ran 30 tests` / `OK` | 0 | **✓ 通过** |

> **口径必须分清（不做修饰）**：spec §5.6.2 的 A5/A10/A11/A12 命令是 `just verify-*`，而本机 **`just` 未安装**，因此**严格按 spec 命令**这四项仍不可执行；上表的 ✓ 是"同一实现被直接调用"的实测结论，属 spec §5.6.4-2 所说的"本地等价校验"，**不能替代 `just` 路径的证据**。经 `just` 的完整链仍需装 `just` 后复跑（G-02）。
>
> **两处实现与 spec v1.2 的真实偏差**（本轮实测发现，已登记 G-21/G-22，**不在本轮修复范围**）：①`layer_of("crates/sc-core/README.md")` 返回 **L1**，其后按 L1 的允许集合判 `.md` 违规——与 spec §5.5.1-7 的 L4 限定语（"未被 L1–L3 更具体模式命中的 `*.md`"）不符（G-21）；②`FORBIDDEN_ARTIFACT_PATTERNS` **不含 `.sh`**，而 spec §5.5.1-3 的禁止清单含 `*.sh`，故 I-4 与禁止清单**不再同构**（G-22）。两条均未被当前仓库的 43 文件触发（仓库无 `crates/*/README.md`、无 `.sh`），但会随后续任务落地而变红。
>
> **AC-10 证据口径（v1.2 对齐，不再沿用 v1.1 的"类型符合白名单"表述）**：spec v1.2 把 A10 的证据形式改成**四项不变量计数**，本方案同步为 `I-1…I-4` 四行输出，且**每行必须打印真实数字**（`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`）。这四条同时覆盖 N1（§5.5.1-7 的分层与源码/清单区分）与 N2（§5.5.1-8 的零第三方依赖：`check_py_deps_empty` + `check_script_stdlib_only` 的证据并入 A10 输出）。**A10 仍只是 A1–A12 中的一项**，N1/N2 不新增 AC、不改分母（spec §5.6.2 注 2）。
>
> **A10 判绿的前置（裁决回填，2026-11-16）**：①A0-4 的扫描根已于 2026-11-16 由用户正式确认（含 `.DS_Store`），A10 可记为"规格口径下的通过"（D3/D4 已闭合）；②`.DS_Store` 的排除由 `SCAN_EXCLUDED_FILES = (".DS_Store",)` 实现（实测 `violations=0`），该选择已随 A0-4 一并通过确认，G-20 闭合；③`docs/` 的 3 处红线词命中与 `.codeartsdoer/package.json` 按 A0-4 的排除目录处理（G-14 闭合）。三者都不是 N1/N2 的口径问题，而是扫描范围问题。

> **AC-13 是 v1.1 新增的"校验器自证"项，不计入 spec §5.6.2 的 12 项通过数**（进度公式仍是 `floor(N/12)`，见 0.1 的 AC 编号约定）。理由：spec §5.6.2 没有"校验器自测"这一项，但 `verify-self` 是 CI 必跑步骤（§2.1.3.5 第 5 步）。若把它计入分母，会让"T-06 完成度"与 spec 口径不一致；不计入则它在"覆盖缺口"里是**已实现但不可计入进度**的状态，必须显式标注（G-16）。spec v1.2 **注 2 已明确未增列 A13、分母保持 12**，因此 AC-13 的"不计分"状态与规格一致；**S-07 已于 2026-11-16 裁决为"不计入"（不增列 A13、分母保持 12）**，见 §2.9。

**通过定义**（spec §5.6.1-4）：spec 的 12 项**全部**通过才可标 T-06 完成；进度 = `floor(通过数/12×100)%`，本轮为 `0%`。AC-13 是**附加证据项，不进分母**（见上表注）。

**AC-13 的当前可执行性与其他项不同**：`python3 -B -m unittest discover -s scripts/tests -t scripts -v` **不依赖 `just`、不依赖 `cargo`、不依赖网络**，本机 `Python 3.15.2` 已具备。也就是说，在实现阶段它是唯一能立即给出真实 `Ran N tests ... OK` 的验收项——**但前提是 `scripts/` 与 `scripts/tests/` 已被创建**，当前仍是 `✗ 无实现`，不得预填结果。

### 2.5.2 负向（mutation）验证清单

正向通过只能证明"校验器没报错"，不能证明"校验器能报错"。骨架期恰好存在一个系统性弱点：**零外部依赖 + 零业务代码会让多条断言"空转通过与"**（空树必然无违规）。因此验收必须包含 mutation。

v1.1 把 mutation 从"手工操作"升级为**双轨**：

| 轨 | 载体 | 覆盖 | 是否自动 |
| --- | --- | --- | --- |
| **自动轨** | `scripts/tests/` 的 unittest 用例，用 `support.py` 在 `tempfile.TemporaryDirectory()` 内构造假仓库（含假 `cargo metadata` JSON） | M-01…M-09、M-12…M-16 | **是**，`just verify-self` 一条命令；不依赖 `just`/`cargo`/网络 |
| **人工轨** | `--root` 指向手工副本，或真实运行 `just check` | M-10、M-11（需真实 cargo 与网络） | 否，必须在报告里写明"未自动" |

| # | 制造的错误 | 期望变红的检查 | 期望证据片段 | 还原方式 |
| --- | --- | --- | --- | --- |
| M-01 | 新增 `crates/sc-extra` 并加入 `members` | `check_member_set` | `期望 9，实际 10` | 丢弃临时副本（自动轨） |
| M-02 | 给 `sc-core` 加一条 `sc-parser` 依赖 | `check_leaf_purity` + `check_edge_set` | `sc-core 命中 sc-* 1 条` | 同上 |
| M-03 | 给 `sc-agent` 加 `sc-store` 依赖 | `check_agent_no_store` + `check_edge_set` | 命中行 + `agent.md R3` | 同上 |
| M-04 | 删掉 `sc-ingest` → `sc-core` 的声明 | `check_edge_set`（缺边方向） | `允许但未声明：sc-ingest -> sc-core` | 同上 |
| M-05 | 把 `just dev` 改成 `exit 0` | `check_placeholder_contract` | `dev 退出码 0，违反骨架期契约` | 同上 |
| M-06 | 在 `crates/sc-core/src/` 放一个 `x.ts` | `check_file_whitelist`（**L1 规则**） | `layer=L1 违规：x.ts 违反"业务层仅 Rust"` | 同上。**注意**：L1/L2 是同一函数内的不同规则分支，故仍只让**一个检查名**变红（见下） |
| M-07 | 在 `justfile` 写 `/Users/<name>/...` | `check_abs_path` | 绝对路径命中行 | 同上 |
| M-08 | 给必过步骤加 `continue-on-error: true` | `check_ci_no_masking` | 命中计数 1 | 同上 |
| M-09 | 删除 `[skipped][T-24]` 步骤 | `check_ci_skipped_steps` | `skipped 步骤缺失：T-24` | 同上 |
| M-10 | 在 `check` 中把 fmt 步骤挪到 clippy 之后并注入格式错误 | 人为验证（非脚本） | `just check` 停在 fmt | 人工轨 |
| M-11 | 在 `sc-core` 临时引入 `tokio` | `check_leaf_purity` + `check_external_deps` + `cargo deny` | 三项均红 | 人工轨；**需联网下载依赖，离线环境下记"未验证"**（G-07） |
| **M-12** | 在 `scripts/` 放一个 `x.sh` | `check_file_whitelist`（**L2 规则**） | `layer=L2 违规：x.sh 不在允许集合 {.py}` | 自动轨（`test_repo_hygiene`） |
| **M-13** | 在某脚本加 `import requests` | `check_script_stdlib_only` | `非标准库导入：requests (line N)` | 自动轨 |
| **M-14** | 在 `crates/sc-core/src/` 放一个 `model.py` | `check_file_whitelist`（**L1 规则**） | `layer=L1 违规：model.py 违反"业务层仅 Rust"` | 自动轨 |
| **M-15** | 在 `scripts/pyproject.toml` 的 `dependencies` 填 `["pyyaml"]` | `check_py_deps_empty` | `dependencies=['pyyaml'] 期望 []` | 自动轨 |
| **M-16** | 把 `EXPECTED_MEMBER_COUNT` 从 9 改成 10 | `verify-self`（`test_verify_deps` 的期望值用例） | `1 test FAILED` | 自动轨；**这是对"测试本身有效性"的元验证** |

M-01…M-09、M-12…M-16 的设计要求：每条 mutation 必须**只让目标检查变红**，若同时触发其他检查变红，说明断言边界不清，需要修正；这也是"校验器自身可维护性"的自检。M-12/M-14 之所以不破坏该要求，是因为"分层"被设计成 `check_file_whitelist` 内部的**规则分支**而非独立检查函数——否则启用 Python 后，每加一层就会多一个检查名，AC-10 的证据行会从 8 条膨胀且难以对账。

> **v1.1 相对 v1.0 的实质变化**：M-01…M-09 从"必须在临时副本手工敲命令"变为"unittest 里可复现的断言"，M-12…M-16 是新增的语言层 mutation。**仍未自动化的只有 M-10/M-11**，二者依赖真实 `cargo` 与 `cargo deny`，如实保留为人工轨。

> **v1.2 追加的断言要求（对应 N1 的三处勘误，全部为正向用例而非 mutation）**：①`crates/<crate>/Cargo.toml` 必须被**放行**且不计入 `rust_sources`（勘误-1）；②`scripts/pyproject.toml` 必须被**放行**且不计入 `tool_sources`（勘误-2）；③`crates/<crate>/README.md` 必须归 **L4** 而非 L1（勘误-3）。这三条与 M-06/M-12/M-14 共同构成 `check_file_whitelist` 在 N1 口径下的**双向边界**（该红的红、该绿的绿）；缺少正向用例时，"把 L1/L2 判得过严"这类错误无法被发现（G-19）。

### 2.5.3 覆盖缺口、实现偏差与未验证项（不做修饰性总结）

| 编号 | 缺口 / 未验证 | 性质 | 触发原因（实测证据） | 补齐条件 | 关联任务 |
| --- | --- | --- | --- | --- | --- |
| G-01 | F1–F9 全部业务能力未实现 | **设计内**（骨架期定义） | `*.rs` 计数 = 0 | T-07 起 | — |
| G-02 | AC-05/AC-07/AC-08/AC-09 当前不可执行 | 环境 | `which just` → 未找到 | `cargo install just` | — |
| G-03 | AC-08 不可执行 | 环境 | `which cargo-nextest` → 未找到 | `cargo install cargo-nextest` | — |
| G-04 | `deny.toml` schema 未与真实工具版本对账 | 环境 | `which cargo-deny` → 未找到 | 安装后在 CI 钉住版本再校准 | 风险 R-T06-01 |
| G-05 | 工具链一致性未验证 | 环境 | 本机 `rustc 1.99.1` ≠ 锁定 `1.85.0` | 首次 `just setup` 下载 1.85.0 后复验 | — |
| G-06 | CI 真实触发、缓存命中、PR 事件、分支保护未验证 | 环境 | 非 git 仓库、无远端 | 初始化仓库并推送后观察两轮 | spec §5.6.4-2 |
| G-07 | `cargo deny` 在零依赖下无区分力；`check_leaf_purity` 在空树上"真空通过" | **结构性** | 骨架期零外部依赖（§2.2.1） | M-11 mutation；T-07 起有真实依赖后再验 | R-T06-02 |
| G-08 | 平台覆盖不完整（CI 仅 `ubuntu-latest`） | 设计取舍 | §2.1.3.5 | spec §4.5.4 只要求 Windows `cargo check` 通过 → 本地补验，或后续加 matrix | — |
| G-09 | `insta`/`trunk`/`tauri` 三步是**文本级** skipped，未证明"将来可构建" | 设计取舍 | §2.1.3.5 第 11–13 步 | T-09 / T-24 / T-01 落地时改为真实步骤 | spec §5.4.1-3 允许 |
| G-10 | `unused_crate_dependencies` 未启用 | **规格规定的**时序 | §2.1.3.1 lints 表 | T-07 改一行 | spec §5.2.1-8 |
| G-11 | `docs/` 未被改动无法验证 | 环境 | 非 git 仓库，无 diff 基线 | 仓库初始化后以 `git diff --stat` 复核 | spec §5.7.1-1 |
| G-12 | 入口注释的**语义**准确性（职责写得对不对）无法机器校验 | 结构性 | §2.3.2 单一来源表 | 人工评审 + 与 spec §5.1.1 表逐行对照 | — |
| G-13 | Windows 上 `just` 的 shell 差异未验证 | 平台 | 本机为 darwin | Windows 实机复验 | spec §4.5.4 |
| G-14 | AC-10/AC-11 的结论依赖 A0-4 是否被用户确认 | **已闭合** | §1.2.4 命中 3 文件、`.codeartsdoer/package.json` 存在；**A0-4 已于 2026-11-16 确认**（扫描根排除 `docs/`、`.codeartsdoer/` 等） | 已冻结扫描根与 `LANGUAGE_LAYER_RULES`（2026-11-16） | — |
| **G-15** | **CI 端 Python 版本未锁定、未验证** | 环境 | 本机 `Python 3.15.2`；CI 为 `ubuntu-latest` 自带 `python3`，版本随镜像漂移 | 第 2 步打印 `python3 --version` 留证；如需严格一致，后续加 `actions/setup-python` 钉版本（**T-06 不做**，属新增依赖动作） | R-T06-03 |
| **G-16** | **AC-13（`verify-self`）不计入 spec 的 12 项进度** | **规格口径（已闭合）**（spec 注 2 固定"未增列 A13、分母不变"；S-07 已于 2026-11-16 裁决为"不计入"） | spec §5.6.2 无"校验器自测"项；注 2 已记为"已裁决：不计入，分母保持 12" | S-07 已裁决：不增列 A13，正式注明"不计分" | — |
| **G-17** | **校验器代码量翻至约 2.7 倍**（460–680 → 1374–1847 行） | 设计取舍 | §2.4 体积代价表 | 若评审要求"校验器规模不超过被校验对象"，需回退 sh 并接受证据降级（D-12） | — |
| **G-18** | `check_script_stdlib_only` 的判定依赖 `sys.stdlib_module_names`（3.10+），**未在 3.11 实测** | 环境 | 本机 3.15.2；`requires-python >= 3.11` 只做了声明（spec §5.5.1-8 N2 已写死下限），未在真实 3.11 上跑过 `verify-self` | `actions/setup-python@3.11` 上跑一次 `just verify-self` | — |
| **G-19** | `scripts/tests/` 的假 `cargo metadata` JSON 与真实 `cargo` 输出**可能有字段差异** | 结构性 | `support.py` 是手写 fixture，无法覆盖 `resolve.nodes` 的所有形态；N1 的"类型候选层→最长前缀"算法目前无真实清单可跑 | M-02/M-03/M-04 至少各留 1 条用**真实 cargo** 的人工轨复核；N1 的 L1/L2/L4 归层用例需覆盖 `Cargo.toml`/`pyproject.toml`/`crates/*/README.md` 三种边界输入 | R-T06-02 |
| **G-20**（v1.2 新增） | **仓库根 `.DS_Store`（6148 B）不在 L3 允许集合内** | **结构性 / 已闭合（A0-4 于 2026-11-16 确认方案①）** | `spec.md` 附录 A「新口径下的实测风险」第 1 条；实测 `scripts/scverify/contracts.py:97` 已有 `SCAN_EXCLUDED_FILES = (".DS_Store",)`，`check_repo_hygiene.py` 实测 `files=43 violations=0` | 方案①扫描根排除 `.DS_Store`（实现当前采用，与 `target/` 同级处理）已随 A0-4 于 2026-11-16 确认，设计据此宣布该点闭合 | spec 附录 A |
| **G-21**（v1.2 实测新增） | **实现未落实 spec §5.5.1-7 的 L4 限定语**：`layer_of("crates/sc-core/README.md")` 返回 **L1**，随后按 L1 允许集合判 `.md` 违规 | **实现偏差**（设计正确、实现不符） | 实测探针：`python3 -B -c "...scan.layer_of('crates/sc-core/README.md')"` → `LayerRule(layer_id='L1', ... allowed_suffixes=('.rs',))`；`scripts/scverify/scan.py:49-54` 先按 L1/L2 前缀返回，`.md` 分支在其后 | 改 `layer_of`：先按**类型候选层**筛选，再在候选层内取最长前缀（或在 L1/L2 命中后对 `.md` 回退 L4）；并补 `crates/*/README.md` 正向用例（§2.5.2 的 v1.2 断言要求） | spec §5.5.1-7、附录 A 勘误 2；G-19 |
| **G-22**（v1.2 实测新增） | **`FORBIDDEN_ARTIFACT_PATTERNS` 缺 `.sh`**，I-4 的命中集合与 spec §5.5.1-3 的禁止清单**不同构** | **实现偏差**（设计正确、实现缺项） | 实测 `scripts/scverify/contracts.py:99-107`：`.js/.ts/.tsx/.css/.swift/.kt/package.json/node_modules` **无 `.sh`**；当前仓库无 `.sh`，故 `forbidden_hits=0` 未暴露该缺口 | 在 `FORBIDDEN_ARTIFACT_PATTERNS` 追加 `".sh"`，使 I-4 ≡ spec §5.5.1-3（S-03 的勘误 3 要求同构） | spec §5.5.1-3（S-03）、附录 A 勘误 3 |

## 2.6 假设与方案内决策汇总（裁决状态已回填）

### 2.6.1 原待用户确认（**已于 2026-11-16 全部裁决**，来自上一阶段遗留 + 本轮新发现）

| 编号 | 原待确认事项 | 本方案采用（裁决状态） | 备选 | 影响章节 |
| --- | --- | --- | --- | --- |
| **A0-1** | 9 个 crate 的允许依赖边矩阵是否按 spec §5.2 执行（21 条、含 `sc-cli`→8 个成员、`sc-ingest`→仅 `sc-core`） | 按 spec 执行（**已确认 2026-11-16**） | ①去掉骨架期"预声明"（只声明实际用到的边）→ 则 `check_edge_set` 只做单向差集；②放宽 `sc-ingest` 可依赖 `sc-agent`（贴合 architecture.md §2 的 A1→A4） | 2.1.3.2、2.2.2.2、2.5.1 AC-05、`scripts/verify_deps.py` |
| **A0-2** | CI 平台是否为 GitHub Actions | 是，`.github/workflows/ci.yml`（**已确认 2026-11-16**） | GitLab CI / Gitea Actions / 仅本地脚本 → 2.1.3.5 与 `scripts/check_ci_contract.py` 断言对象需重写 | 2.1.3.5、2.2.2.4、AC-12 |
| **A0-3** | 5 个占位命令采用"显式非零退出"还是"不生成" | 生成 + 非零退出（spec 定义）（**已确认 2026-11-16**） | 不生成 → `justfile` 任务数 17→12，AC-09 需改为"任务不存在"的判定，破坏 spec §5.3.1-4 | 2.1.3.3、AC-09、`scripts/check_placeholders.py` |
| **A0-4**（**已确认 2026-11-16，阻塞解除**） | 扫描根与排除目录（`docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`、`.DS_Store`） | 扫描构建产物范围（**已确认 2026-11-16**）；**文件类型按 spec §5.5.1-7 的 L1–L5 分层判定**（L1 源码 `*.rs` + 清单 `Cargo.toml`；L2 源码 `*.py` + 清单 `pyproject.toml`；L3 `*.toml`/`*.yml`/`justfile`/`*.lock`/`.gitignore`；L4 `*.md`；L5 禁止） | 整仓扫描 → AC-10/AC-11 在 T-06 起步即为红（`docs/` 3 文件命中红线词、`.codeartsdoer/package.json` 存在）；排除 `.py` → 与 spec §5.5.1-7（N1）冲突，Python 校验器无法合规存在 | 0、2.1.3.6、AC-10、AC-11、G-14、G-20、§2.9（扫描范围已闭合） |

> **裁决状态（2026-11-16 回填，逐项）**：
> 1. **A0-1 / A0-2 / A0-3 已确认**（2026-11-16）：依赖矩阵按 spec §5.2 全量预声明（实测 `edges=21`）、CI 平台为 GitHub Actions（`.github/workflows/ci.yml`）、占位命令采用"生成 + 显式非零退出"。三项内容与 v1.2 编排一致，任务侧无需回退。
> 2. **A0-4 已确认**（2026-11-16，阻塞解除）：扫描根排除 `docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`、`.DS_Store`，文件按 L1–L5 归层。AC-10 可按 I-1…I-4 判绿（实测 `files=43 violations=0`）；AC-11 的命中 0 与 §5.1.1-7 的 `package.json` 计数均在扫描范围内成立；`.DS_Store` 冲突（G-20）随之闭合。
> 3. **S 项状态（与 §2.9 一致）**：S-01 / S-02 / S-06 已裁决并应用（另含 S-03/S-04/S-05/S-08/S-09/S-10），落地位置见 spec 附录 A 与 §2.9 表；**S-07 已裁决为"不计入"**（2026-11-16：不增列 A13，分母保持 12）。
> 4. **D-12 已接受**（2026-11-16）：接受校验器代码量约 2.7 倍增长（460–680 → 1374–1847 行），见 §2.6.2。

### 2.6.2 方案内决策（已按文档优先级判定，若不同意请指出）

| 编号 | 决策 | 理由 | 若需变更 |
| --- | --- | --- | --- |
| D-1 | 工具链锁 `1.85.0` 而非 `stable` | MSRV = 1.85；spec §4.5.2 要求锁 channel；`stable` 会导致本地/CI 漂移（spec §5.4.3-3 的场景） | 改 `rust-toolchain.toml` 一处 + G-05 复验 |
| D-2 | 骨架期零外部依赖 | spec §5.2.1-7；避免 T-06 引入网络/异步/GUI 能力面 | 新增须先问（agent.md §5.3） |
| D-3 | `check` 只做 fmt/clippy/deny，不含 `verify-deps` | spec §5.3.1-2 精确规定三步 | 若并入则需同步 spec §5.3.1-2 |
| D-4（**v1.1 修订**） | 校验逻辑用 **Python 3 + 标准库**，单点于 `scripts/*.py`（4 个入口 + `scverify/` 5 个文件：1 个包标记 + 4 个非判定模块） | spec §4.4-4 允许"一处脚本"且**未限定语言**；Rust 侧被 §1.4-6（无第 10 crate）与 §6.2-3 封死；用户 2026-11-16 裁决"主要 Rust、非仅限 Rust"（D-9） | 若改回 sh：A5/A10/A11 的计数级证据退化为"退出码 + 人工核对"，且需删除 `scripts/scverify/` 与 5 个测试文件（代价见 G-17） |
| D-5 | 允许边矩阵运行时解析 spec 表格，不复制常量 | 单一事实来源；漂移即红 | 复制常量会引入双份真相 |
| D-6 | 骨架期不安装 `cargo-insta`，CI 标 `[skipped][T-09]` | 骨架期无快照，安装无收益（spec §5.4.1-2 允许） | T-09 首份快照时启用 |
| D-7 | CI 单 job、仅 `ubuntu-latest` | 成本与 spec §4.5.4 的最低要求；Windows 走本地 `cargo check` | 需更强覆盖时加 matrix（G-08） |
| D-8 | `publish = false` | 防 `sc-*` 名称被误发布 | 发布需求出现时再放开 |
| D-9 | 占位提示写 stderr | 重定向吞掉 stdout 时仍可见（spec §5.3.3-3） | — |
| D-10 | 预声明全部 21 条边（含 `sc-cli` 的 8 条） | 使 AC-05 的"差集为空"成立；代价是 T-07 需处理 unused-deps（G-10，spec §5.2.1-8 已接受） | 见 A0-1 备选① |
| **D-11** | Python 下限取 **3.11**（`requires-python = ">=3.11"`） | `tomllib`（读清单）与 `sys.stdlib_module_names`（判第三方导入）都需要 3.11+；Ubuntu 24.04 自带 3.12，macOS 用户可用 3.11+ | 若要求 3.9 兼容：删 `tomllib`（改正则读 TOML）并自建标准库名单，脆弱性上升 |
| **D-12** | **接受（已接受 2026-11-16）**校验器代码量约 2.7 倍增长（460–680 → 1374–1847 行） | spec §5.6.2 要求的是**计数级证据**（"差集为空""命中数 0"），sh 给不出可靠 JSON 解析；自测能力把 mutation 从人工变自动 | 若评审要求"校验器规模不超过被校验对象"→ 回退 sh（D-4 变更路径，G-17） |
| **D-13** | AC-13（`verify-self`）**不进** spec 12 项分母 | 进度必须按 spec §5.7.1-2 的 12 项计算，擅自加项会让完成度失真；而 `verify-self` 又是 CI 必跑，故列入"已实现但不计分"（G-16）；spec v1.2 注 2 已书面写明"未增列 A13、分母与进度公式不变" | 若 S-07 裁决为"增列 A13"，则分母变 13，需同步改 §2.5.1 与 `docs/todo.md` 进度公式 |

**D-1…D-13 的 v1.2 承接状态（只列受 spec 修订影响的 4 条）**：

| 决策 | v1.2 状态 | spec 承接位置 |
| --- | --- | --- |
| **D-4**（Python 3 + 标准库载体） | **已被 spec 承接**：不再是"设计单方面选择"，而是 §4.4-4 + §5.5.1-7/-8 的条款结果 | spec §4.4-4（S-08）、§5.5.1-7（N1）、§5.5.1-8（N2） |
| **D-9**（占位提示写 stderr） | 未变 | spec §5.3.1-4/-5 原样保留 |
| **D-11**（Python 下限 3.11） | **已被 spec 承接**：`requires-python >= 3.11` 成为 §5.5.1-8（N2）的硬要求，同时 §4.5-5 把 `python3 >= 3.11` 定为开发与 CI 前置 | spec §5.5.1-8（N2）、§4.5-5（S-09） |
| **D-13**（AC-13 不进分母） | **已裁决（2026-11-16）**：spec 注 2 固定分母 12；S-07 裁决为"不计入"，本设计按"附加项不计分"执行 | spec §5.6.1-4、§5.6.2 注 2 |
| **D-12**（接受 2.7 倍代码量） | **已接受（2026-11-16）**（不在 spec 条款层，属方案取舍） | — |

## 2.7 与 spec.md 的对应关系

### 2.7.1 44 条 EARS 逐条映射（**基线 44 条**，N1/N2 单列不计入）

> **计数口径（v1.2）**：下表 **`表 A` 恰为 44 行**，对应 `spec.md` 中 `EARS：` 标记 **44 处**，即"基线 44 条"。`spec §5.5.1-7`（N1）与 `§5.5.1-8`（N2）以 `EARS 类型：` 标记、**不计入基线**，单独列于 **`表 B`**（2 行）。因此"条款总数 = 46"而"基线 = 44"两个事实同时成立、互不污染。复核命令与结果见 §2.7.1 末尾。

**表 A · 基线 44 条（`EARS：` 标记）**

| spec 规则 | EARS 类型 | 设计落点 | 机器校验 / 证据 |
| --- | --- | --- | --- |
| §5.1.1-1a | 普遍 | 2.1.3.1 成员显式枚举 | `check_member_set` |
| §5.1.1-2a | 普遍 | 2.1.3.1 注释三要素 | `check_crate_header`（+ G-12 人工） |
| §5.1.1-3a | 普遍 | 2.2.2.2 入口最小性 | `cargo check -p` ×9（AC-03） |
| §5.1.1-4a | 异常 | 2.1.3.2 成员路径 | `check_member_paths` |
| §5.1.1-5a | 异常 | 2.1.3.1 显式 members | `check_member_set`（M-01） |
| §5.1.1-6a | 普遍 | 2.2.2.2 入口内容契约 | `check_skeleton_size` |
| §5.1.1-7a | 普遍 | 2.1.3.6 扫描根（A0-4） | `check_forbidden_artifacts` |
| §5.2.1-1a | 普遍 | 2.1.3.2 叶子约束 | `check_leaf_purity` |
| §5.2.1-2a | 异常 | 2.1.3.2 禁用库 | `check_leaf_purity` |
| §5.2.1-3a | 普遍 | 2.1.3.2 21 边矩阵 | `check_edge_set` |
| §5.2.1-4a | 异常 | 2.1.3.2 rank 规则 | `check_reverse_edges`（M-03） |
| §5.2.1-5a | 异常 | 2.2.2.2 `sc-agent` 无 `sc-store` | `check_agent_no_store` |
| §5.2.1-6a | 异常 | 2.3.2 单一来源表 | `check_edge_set`（缺边方向，M-04） |
| §5.2.1-7a | 普遍 | 2.2.1 零外部依赖 | `check_external_deps` |
| §5.2.1-8a | 状态 | 2.1.3.1 lints 分阶段 | 未验证（G-10，T-07 生效） |
| §5.3.1-1a | 普遍 | 2.2.2.1 四任务契约 | AC-05/07/08/09 |
| §5.3.1-2a | 事件 | 2.1.3.4 三步顺序 | M-10 / M-11 |
| §5.3.1-3a | 普遍 | 2.1.3.4 `test` | AC-08（`0 tests run`） |
| §5.3.1-4a | 异常 | 2.1.3.3 占位表 | `check_placeholder_contract` |
| §5.3.1-5a | 异常 | 2.1.3.3 exit 1 + stderr | `check_placeholder_contract`（M-05） |
| §5.3.1-6a | 普遍 | 2.1.3.5 / 2.2.2.4 | `check_ci_required_steps` + `check_no_duplicate_logic` |
| §5.3.1-7a | 普遍 | 2.1.3.6 | `check_abs_path`（M-07） |
| §5.3.1-8a | 状态 | 2.2.2.2 入口内容契约 | 未验证（G-01） |
| §5.4.1-1a | 普遍 | 2.1.3.5 必过步骤 | `check_ci_required_steps` |
| §5.4.1-2a | 可选 | 2.1.3.5 第 12 步 | `check_ci_skipped_steps`（M-09 反向） |
| §5.4.1-3a | 状态 | 2.1.3.5 第 13–14 步 | `check_ci_skipped_steps` |
| §5.4.1-4a | 异常 | 2.2.2.4 禁止字符串 | `check_ci_no_masking`（M-08） |
| §5.4.1-5a | 事件 | 2.2.2.4 触发 | `check_ci_trigger` |
| §5.4.1-6a | 可选 | 2.1.3.5 缓存键 | `check_ci_cache_key` |
| §5.4.1-7a | 普遍 | 2.1.3.5 工具链来源 | `check_toolchain_pin` |
| §5.4.1-8a | 状态 | 2.5.1 通过定义 | AC 全表 + 门禁摘要步骤 |
| §5.5.1-1a | 异常 | 2.1.3.6.2：**spec v1.2 的"业务代码白名单原则"**——`crates/**` 全 Rust（L1），四类非 Rust 位置仅登记、T-06 不创建（L5） | `check_file_whitelist`（L1/L5 规则分支；术语见 spec §2"业务代码""工程工具脚本"） |
| §5.5.1-2a | 普遍 | 2.1.3.6.2：**按 spec §5.5.1-7 的 L1–L5 分层判定**（不再自行扩展白名单），扫描根按 A0-4（**已确认 2026-11-16**） | `check_file_whitelist`（L1–L4 规则分支）+ I-1/I-2/I-3 |
| §5.5.1-3a | 普遍 | 2.1.3.6.2：黑名单**含 `*.sh` 与 `*.tsx`**（spec v1.2 的 S-03） | `check_forbidden_artifacts`（= I-4，与 spec §5.5.1-3 同构）。**实现缺 `.sh`，见 G-22** |
| §5.5.1-4a | 异常 | 2.1.3.6.2 L5 层"T-06 内不得存在" | `check_file_whitelist`（L5 规则分支） |
| §5.5.1-5a | 异常 | 2.1.3.6 关键字 | `check_cloud_keyword`（A11） |
| §5.5.1-6a | 状态 | 无 `ui/` 目录 | 未验证（T-24 生效） |
| §5.6.1-1a | 普遍 | 2.5.1 AC 表 | 每条 AC 附命令 + 计数 |
| §5.6.1-2a | 普遍 | 2.1.3.6 输出契约 | `SUMMARY` 与计数字段 |
| §5.6.1-3a | 状态 | 2.5.3 缺口表 | G-01…G-22 |
| §5.6.1-4a | 状态 | 2.5.1 通过定义 | 12/12 才可标完成（spec §5.6.2 注 2 固定分母） |
| §5.7.1-1a | 普遍 | G-11 | 仓库初始化后 `git diff --stat` |
| §5.7.1-2a | 普遍 | 2.5.1 进度公式 | `floor(N/12)` |
| §5.7.1-3a | 异常 | 0.1 / 1.2.3 差异表 | D1–D9（v1.2 状态列） |

**表 B · 新增条款（`EARS 类型：` 标记，2 条，**不计入 44 条基线**）**

| 新增条款 | 条款号 | EARS 类型 | 设计落点 | 机器校验 / 证据 | 验收归属 |
| --- | --- | --- | --- | --- | --- |
| **N1** | §5.5.1-7 | 普遍 | 2.1.3.6.2 `LANGUAGE_LAYER_RULES`（L1–L5 分层；**源码 vs 清单**分离；L4 仅覆盖未被 L1–L3 命中的 `*.md`） | `check_file_whitelist` + I-1/I-2/I-3 计数 | **A10**（不新增 AC）；**实现未落实 L4 限定语，见 G-21** |
| **N2** | §5.5.1-8 | 普遍 | 2.1.3.6.3 `check_py_deps_empty`（`dependencies = []`）+ `check_script_stdlib_only`（非标准库导入计数 0）+ `requires-python >= 3.11` | 两条断言 + 导入命中明细 | **A10**（不新增 AC） |

统计（**表 A 基线**）：`5.1.1`=7、`5.2.1`=8、`5.3.1`=8、`5.4.1`=8、`5.5.1`=6、`5.6.1`=4、`5.7.1`=3，合计 **44**，与 `spec.md` 中 `EARS：` 标记数（实测 **44**）一致。**表 B 新增 2 条**，故条款总数 46、基线仍 44（spec §5.6.2 注 2 与附录 A 同口径）。

> **v1.2 相对 v1.1 的映射变化（只改口径，不改条数）**：①§5.5.1-1/-2/-3 的"设计已超出 spec 字面"状态**已消除**——spec v1.2 已把分层规则写成 §5.5.1-7，本设计不再持有更宽口径；②基线计数**仍为 44**，未被 N1/N2 污染；③`§5.4.1-2a/-3a` 的 CI 步骤编号按 v1.1 的 15 步表校正为第 12/13–14 步（原写"第 11 步 / 第 12–13 步"是 v1.0 的 14 步编号残留）。
>
> **44 条基线映射的复核命令（可复现）**：
> ```bash
> # ① spec 侧基线条款标记数（期望 44）
> grep -c 'EARS：' /Users/xttian/星际学伴/.codeartsdoer/specs/workspace_skeleton/spec.md
> # ② spec 侧新增条款标记数（期望 2）
> grep -c 'EARS 类型' /Users/xttian/星际学伴/.codeartsdoer/specs/workspace_skeleton/spec.md
> # ③ 本表 A 的基线行数（期望 44；排除表头两行与分隔行）
> sed -n '/^\*\*表 A/,/^\*\*表 B/p' /Users/xttian/星际学伴/.codeartsdoer/specs/workspace_skeleton/design.md | grep -c '^| §'
> # ④ 分节计数（期望 7/8/8/8/6/4/3）
> sed -n '/^\*\*表 A/,/^\*\*表 B/p' /Users/xttian/星际学伴/.codeartsdoer/specs/workspace_skeleton/design.md | grep -o '^| §[0-9]\.[0-9]\.[0-9]' | sort | uniq -c
> ```

### 2.7.2 spec §6 数据约束的落点

| spec 条款 | 落点 |
| --- | --- |
| §6.1.1–§6.1.2 成员集合与命名 | 2.1.3.1 + 2.2.2.2（`sc_core` 形式会被 `check_member_set` 拒绝：名称集合不等） |
| §6.1.3–§6.1.4 版本一致 / edition 2024 | 2.1.3.1 继承表（结构保证） |
| §6.1.5 工具链清单 | 2.1.3.1 + `check_toolchain_pin` |
| §6.1.6 不允许的成员 | 2.1.3.2 `check_member_paths` + 2.4 否定表 |
| §6.1.7 禁止重复声明 | 2.1.3.1 `[workspace.dependencies]` 单点声明 |
| §6.2.1–§6.2.6 Crate 骨架 | 2.2.2.2 入口内容契约 + `check_crate_header` / `check_skeleton_size` |
| §6.3.1–§6.3.5 justfile 任务 | 2.1.3.4 任务表 + 2.2.2.1 契约 |
| §6.4.1–§6.4.7 CI 工作流 | 2.1.3.5 步骤表 + 2.2.2.4 契约 + `check_ci_*` |
| §6.5.1–§6.5.4 依赖校验产物 | 2.1.3.2 判定算法 + 2.1.3.6.6 单点性 + `check_no_duplicate_logic` |

**v1.2 补充落点（§5.5.1-7/-8 与 §6 的交叉引用，避免语言约束只在 §5.5 一侧成立）**：

| spec 条款 | 与 N1/N2 的关系 | 落点 | 验收证据 |
| --- | --- | --- | --- |
| §6.2-3「业务代码为零」+ §6.2-4「依赖声明只允许 §5.2 边」 | **§5.5.1-7（N1）在 crate 骨架层的映射**：`crates/**` 只有 `.rs` 入口与 `Cargo.toml` 清单，故"业务代码为零"与"L1 仅 Rust"是同一事实的两面 | 2.2.2.2 入口内容契约 + 2.1.3.6.2 L1 行 | `check_skeleton_size`（入口 ≤15 行、关键字计数 0）+ `check_external_deps` |
| §6.5-4「单点实现；位于 `scripts/`、Python 3 标准库；共享模块不得含判定」 | **§5.5.1-7/-8 在工具层的实现约束**：L2 仅 `.py`（N1）、零第三方依赖（N2）、判定只在 4 个入口（单点性） | 2.1.3.6.2 L2 行 + 2.1.3.6.4 P-2/P-5 + 2.1.3.6.6 | `check_script_stdlib_only` + `check_py_deps_empty` + `check_no_duplicate_logic` + `verify-self` 的"`scverify/` 无 `check_` 函数"用例 |
| §5.6.2 A10（证据形式） | **N1/N2 的唯一验收落点** | 2.5.1 AC-10 行 + 2.1.3.6.2 的 I-1…I-4 | 四行计数：`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0` |

## 2.9 需求层同步项状态（`spec` **v1.2 已应用** / 裁决已闭合）

> **本节口径变化（v1.2，2026-11-16 裁决回填）**：v1.1 时本节是"设计已按新口径实现、规格仍写旧口径"的**待同步清单**；`spec.md` v1.2 已由需求层应用 S-01/S-02/S-03/S-04/S-05/S-06/S-08/S-09/S-10（附录 A 为修订台账），**S-07 已于 2026-11-16 裁决为"不计入"**（不增列 A13、分母保持 12）。因此本节为**状态核对表**：逐项标注「v1.2 已应用 / 已裁决」，并给出 spec 落地位置与本设计的对应落点。**6 项待裁决（A0-1…A0-4、D-12、S-07）已全部闭合。**

| 编号 | spec 条款（v1.2 行号） | **v1.2 状态** | spec 落地位置（v1.2 实际文本） | 本设计对应落点 | 设计侧是否已对齐 |
| --- | --- | --- | --- | --- | --- |
| **S-01** | §5.5.1-1（第 471–472 行） | **v1.2 已应用** | 标题改为「**业务代码**白名单原则」；正文显式声明"工程工具脚本（`scripts/**`）与配置、文档**不属于业务代码**，其语言约束按 §5.5.1-7 判定"；§2 补定义"业务代码""工程工具脚本" | §0.1 术语表、§1.2.3 D9、§2.1.3.6.1 载体选择、§2.1.3.6.2 L1/L2 | **已对齐**（v1.1 的设计扩展已不再超出 spec 字面） |
| **S-02** | §5.5.1-2（第 473–474 行） | **v1.2 已应用** | 改为「骨架期实际允许的文件类型（**按语言层判定**）」——L1 源码仅 `*.rs`（`Cargo.toml` 属清单）、L2 源码仅 `*.py`（`pyproject.toml` 属清单）、L3 含 `*.lock`、L4 为 `*.md`、L5 禁止；并指明"按 §5.5.1-7 的 L1–L5 分层规则判定" | §2.1.3.6.2 `LANGUAGE_LAYER_RULES`（**源码/清单分离**）+ I-1/I-2/I-3 | **已对齐**（条款锚点由"设计扩展"改为 spec 条款） |
| **S-03** | §5.5.1-3（第 475–476 行） | **v1.2 已应用** | 禁止清单**追加 `*.sh` 与 `*.tsx`**，并注明"L2 工具层只允许 `.py`" | §2.1.3.6.2 的 **I-4**（设计已追加 `.sh`）+ `check_forbidden_artifacts` | **设计已对齐；实现未同步**：`FORBIDDEN_ARTIFACT_PATTERNS` 缺 `.sh`（G-22） |
| **S-04** | §5.5.1-8（第 490–491 行） | **v1.2 已应用（新增 N2）** | 新增「工具脚本零第三方依赖」：`dependencies = []`、仅标准库导入、`requires-python >= 3.11` | §2.1.3.6.3 `check_py_deps_empty` + `check_script_stdlib_only`；§2.1.3.6.4 P-2 | **已对齐**（验收落点 A10，不新增 AC） |
| **S-05** | §3.2（第 108–117 行）+ §1.2 I-6（第 28 行） | **v1.2 已应用** | §3.2 增列"Python 3（>=3.11）"；§1.2 增列输入 I-6"python3 解释器版本"（并注明编号与 A10 的 I-1…I-4 不属同一体系）；§3.3 上下文图增节点 | §2.1.1 上下文图（校验脚本节点）、§2.1.3.1 setup 的 python3 检查、§2.5.3 G-15 | **已对齐** |
| **S-06** | §5.6.2 A10（第 559 行） | **v1.2 已应用** | A10 证据形式改为四项不变量：`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`；注 1 补充两套 I 编号的区分 | §2.5.1 **AC-10**（证据形式已改为四行计数）、§2.1.3.6.2 I-1…I-4 | **已对齐** |
| **S-07** | §5.6.2 验收清单 / 注 2（第 564 行） | **已裁决（不计入，2026-11-16）** | spec v1.2 **未增列 A13**，分母保持 12；注 2 已记为"已裁决：不计入，分母保持 12（2026-11-16）" | §2.5.1 **AC-13**（附加项，不进分母）、§2.1.3.5 第 5 步 `verify-self`、§2.5.3 G-16 | **已对齐**：设计按"不计分"执行，`verify-self` 仍为 CI 必跑，属"门禁严于验收清单"（已裁决口径） |
| **S-08** | §4.4-4（第 180 行） | **v1.2 已应用** | 补注"脚本位于 `scripts/`，语言为 Python 3 标准库；**单点性指判定逻辑仅一处**，共享模块只允许数据读取、文件枚举与输出格式，不得含判定分支" | §2.1.3.6.4 P-5、§2.1.3.6.6、`check_no_duplicate_logic` | **已对齐** |
| **S-09** | §4.5-5（第 188 行） | **v1.2 已应用** | 新增 §4.5-5：`python3 >= 3.11` 为开发与 CI 前置；缺失/低于下限时 `just setup` 非零退出；CI 须打印真实版本；**明示 CI 端未锁定（G-15）** | §2.1.3.1 setup 契约、§2.1.3.5 第 2 步、§2.5.3 G-15/G-18 | **已对齐** |
| **S-10** | §2 术语（第 59–97 行；语言层第 91–93 行） | **v1.2 已应用** | 新增术语"业务代码""工程工具脚本""语言层（L1–L5）"，并注明"分层规则见 §5.5.1-7；验收证据见 §5.6.2 A10 的不变量 I-1…I-4" | §0.1 术语表（改为"严格沿用 spec §2"）、§2.1.3.6.2 | **已对齐**（术语引用改为 spec，不再由设计自造） |

**新增条款 N1/N2 的落点（spec v1.2 新增，不计入 44 条基线）**：

| 编号 | spec 条款 | 本设计落点 | 机器校验 | 验收归属 | 说明 |
| --- | --- | --- | --- | --- | --- |
| **N1** | §5.5.1-7（第 483–489 行） | §2.1.3.6.2 的 L1–L5 表 + **类型候选层 → 最长前缀**算法 + I-1/I-2/I-3 | `check_file_whitelist` | **A10** | spec 已显式区分"源码 vs 清单"（L1/L2）并把 L4 限定为"未被 L1–L3 更具体模式命中的 `*.md`"，本设计三处勘误已同步（见下）；**但实现未落实 L4 限定语（G-21）** |
| **N2** | §5.5.1-8（第 490–491 行） | §2.1.3.6.3 `check_py_deps_empty` / `check_script_stdlib_only`；§2.1.3.6.4 P-2 | 两条断言 | **A10** | 不新增验收项；`requires-python >= 3.11` 与 D-11 一致 |

**N1 的三处勘误对齐（v1.2 的实质修正点，逐条给出 diff 语义）**：

| # | spec v1.2 的表述 | 本设计 v1.1 原表述 | v1.2 修正 |
| --- | --- | --- | --- |
| 勘误-1 | L1：源码仅 `*.rs`，**清单仅 `Cargo.toml`**（附录 A 勘误 1：否则 9 个 `Cargo.toml` 会被当源码判违规） | L1 表已列"允许的清单/配置文件 = `Cargo.toml`"，但判定算法先归层再判类型，未说明清单不计入 `rust_sources` | 表列改为"源码 / 清单"两列语义；判定算法改为**类型候选层 → 最长前缀**；**I-1 明确只数源码=9**（不是 18） |
| 勘误-2 | L2：源码仅 `*.py`，**清单仅 `pyproject.toml`** | 同上（`tool_sources=16` 口径正确，但算法未固定） | 同上；**I-2 明确 16 = 17 − 1 个清单** |
| 勘误-3 | L4：**未被 L1–L3 更具体路径模式命中的 `*.md`**（附录 A 勘误 2：否则 `crates/**/README.md` 会归 L1 判违规） | L4 的路径模式写作 `**/*.md`，未加限定语 | L4 改为"未被 L1–L3 更具体路径模式命中的 `*.md`"；并在算法中保证 `crates/*/README.md` 归 L4、`scripts/**/*.md` 归 L4 |

**裁决结果清单（2026-11-16，原 6 项待裁决已全部闭合，逐项列出，不做修饰）**：

| 编号 | 裁决内容 | 裁决结果 | 阻塞的验收项 | 性质 |
| --- | --- | --- | --- | --- |
| **S-07** | 是否增列 `A13`（`just verify-self`）并改分母为 13；或维持 12 并正式注明"校验器自测不进分母" | **已裁决（2026-11-16）：不计入**——维持 12，AC-13 为附加项 | 进度公式与 CI 门禁口径的正式性 | **规格口径（已闭合）**（spec 注 2 已记为"已裁决：不计入，分母保持 12"） |
| **A0-1** | 21 条允许边矩阵是否按 spec §5.2 执行 | **已确认（2026-11-16）**：按 spec 执行 | AC-05 | 方案取舍（已闭合） |
| **A0-2** | CI 平台是否为 GitHub Actions | **已确认（2026-11-16）**：是 | AC-12 | 方案取舍（已闭合） |
| **A0-3** | 占位命令"生成 + 非零退出"还是"不生成" | **已确认（2026-11-16）**：生成 + 非零退出 | AC-09 | 方案取舍（已闭合） |
| **A0-4** | **扫描根**与排除目录（`docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`） | **已确认（2026-11-16）**：排除上述目录（含 `.DS_Store`）；L1–L5 分层 | **AC-10、AC-11** | **阻塞项（已解除）**（spec §5.5.1 口径说明已回填为"已确认（2026-11-16），AC-10 可按 I-1…I-4 判绿"） |
| **D-12** | 是否接受校验器代码量约 2.7 倍增长（460–680 → 1374–1847 行） | **已接受（2026-11-16）** | 无直接 AC，影响 G-17 | 方案取舍（已闭合） |

**总判断（v1.2 + 2026-11-16 裁决回填，不做修饰）**：

1. **S-01/S-02/S-06 的硬冲突已消除**：spec v1.2 已把"业务代码 vs 工程工具脚本"与"L1–L5 分层"写成条款，并把 A10 证据改为 I-1…I-4；本设计不再存在"设计判绿 / spec 判红"的自锁。
2. **S-03/S-04/S-08/S-09/S-10 已落地**，其中 S-03 连带 `*.tsx` 的补齐使 "禁止清单 = I-4 命中集合" 同构成立（本设计 I-4 已追加 `.sh` 保持同构）。
3. **S-07 已闭合（2026-11-16）**：裁决为"不计入"——`verify-self` 仍是 CI 必跑（§2.1.3.5 第 5 步），但不进 12 项分母。设计侧按"不计分 + 显式登记 G-16"执行，**状态已由"临时"转为"已裁决"**。
4. **真正的剩余风险不在条款口径，而在扫描范围与实现偏差**：①A0-4 已于 2026-11-16 确认，AC-10/AC-11 可按扫描范围口径判绿；②`.DS_Store`（spec 附录 A 风险 1）已由实现用 `SCAN_EXCLUDED_FILES` 规避，并随 A0-4 确认闭合（G-20）；③**实现偏差两处**：`layer_of` 未落实 L4 限定语（G-21）、`FORBIDDEN_ARTIFACT_PATTERNS` 缺 `.sh`（G-22）。①②已闭合，③仍需改实现——不是设计可以自行决定的。
5. **N1/N2 不改变任何分母**：44 条基线、12 项验收、`floor(N/12)` 进度公式全部保持不变；N1/N2 只是把 §5.5 的判定口径落到 A10 的四行计数上。

> 本节**不修改 `spec.md`**，仅做状态核对。S-07 与 A0-1…A0-4、D-12 的裁决结果（2026-11-16）已在本节、§2.5.1、§2.6.1 完成同步；S-07 裁决为"不计入"，故 §2.5.1 的进度公式保持 12 项分母、无需改为 13；`spec.md` 的状态回填已由需求层同步完成。

---

## 3. 交付边界声明

本方案到此为止。**不包含**：任何 crate 的源码实现、`justfile` 的正文、CI YAML 全文、Python 脚本正文、任务分解（`tasks.md`）。后续编码与任务拆分由其他环节承接；本设计只固定结构、契约、判定口径与已知缺口。

**本轮（v1.2）的实际改动范围**：只改 `design.md` 一个文件（未创建任何工程源码、未创建 `scripts/`、未改写 `spec.md`、未改动 `tasks.md`、未改动 `docs/` 七件套）。v1.2 只做**与 `spec.md` v1.2 的局部对齐**：§2.9 状态核对、§2.7.1 基线/N1/N2 分列、§2.5.1 AC-10 证据口径、§2.1.3.6.2 三处勘误、§1.2.3 状态列、§2.6 假设状态。章节编号保持 v1.1 原样，未新增二级章节；新增内容为 §2.5.3 的 **G-20/G-21/G-22** 三行、§2.6.2 的承接状态小表与 §1.1.1/§2.5.1 的「v1.2 现状复核」实测块，均追加在原表/原段落之后，未改动既有编号。