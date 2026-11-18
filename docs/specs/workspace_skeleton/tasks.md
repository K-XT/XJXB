# 编码任务清单 · 工程骨架（T-06）

> 版本 v1.2 ｜ 2026-11-16 ｜ 上游：`spec.md` v1.2（715 行 / 44 条基线 + 2 条新增（N1/N2），sha256 `9b28f6f8b9293d94d53bcab3efda7a569cfd344a7aca4522ef7d50756c8ee4dc`）· `design.md` v1.2（1389 行 / sha256 `d6cf3038a2335c35720689b902a2b39e14ab3016f787e1bee5a2de14367ae91f`）· `docs/todo.md` T-06
> 范围：**只搭结构**。本清单不含 F1–F9 任何业务实现，不进入业务编码。
> **v1.1 修订（2026-11-16，执行阶段实测驱动）**：修正 3 处被实测证伪的清单自身缺陷——`EDGE_COUNT` 探针的 `kind` 判定（§1.3）、`just` 校验任务计数与污染断言的检查范围（§6.2）；新增 §0.5 给出 `spec.md` 的 P0 逐条补丁（S-01 / S-02 / S-06），**不直接改 spec.md**（v1.1 时的状态；详见下一条）。三条修订均附本机真实输出作为"实测口径"，不接受口头结论。
> **v1.2 修订（2026-11-16，与 spec/design v1.2 对齐）**：①§0.5 的 P0 补丁（S-01 方案 A / S-02 / S-06）**已由 `spec-requirement-agent` 于 v1.2 应用**，实际行号 S-01→471–472、S-02→473–474、S-06→559、N1→483–489、N2→490–491，原 old→new 文本保留作留痕；②S-03/S-04/S-05/S-08/S-09/S-10 同步应用，**S-07 已于 2026-11-16 裁决为"不计入"（不增列 A13、分母保持 12）**；③§8.1 修正 CI 缓存键探针的引号缺陷（旧探针实测 `True True False False True`，新探针实测 `True True True True True True`）；④10.1 的归层算法改为「类型候选层 → 最长前缀」，与 design v1.2 §2.1.3.6.2 一致。**任务条目数不变（仍 44 条 checkbox 条目）**，本轮只做状态与探针口径修订。
> 起始事实（T-06 开工时）：仓库根目录仅 `docs/` 与 `.codeartsdoer/`；`Cargo.toml`、`crates/`、`scripts/`、`justfile`、`.github/` 全部不存在。所有任务按"从零创建"编写。
> **实测状态（2026-11-16 22:35 复核）**：上述"从零创建"已被执行阶段推进——现有 `Cargo.toml`、`Cargo.lock`、`rust-toolchain.toml`、`deny.toml`、`clippy.toml`、`.gitignore`、`justfile`、`crates/`（9 个成员）、`scripts/`（16 个 `.py` + `pyproject.toml`）、`.github/workflows/ci.yml`。故 1–10 号任务应按"核对现状 + 补齐缺口"执行，不再视为全空仓库。
> 任务编号规则：主任务递增（1–12），子任务 `主.子`；一个子任务只改一处关注点，可单独验收、可单独回滚。

---

## 0. 前置阻塞项：按 design 默认值推进

以下 7 项由上一阶段留待用户裁决。**本清单不静默裁决**：一律按 `design.md` 默认值编排任务，并逐项写明"若用户否决，需要回退/重写哪些任务"。**裁决状态（2026-11-16，阻塞已解除）**：其中 6 项已全部裁决——A0-1…A0-4 已确认、D-12 已接受、S-07 已裁决不计入；`G-14`（A0-4）、`G-17`（D-12）、`G-16`（S-07）随之闭合，T-06 的验收报告不再需要标"部分完成"。其中 S-01/S-02/S-06 的逐条 P0 修订补丁已在 **§0.5** 给出，并**已由 `spec-requirement-agent` 于 v1.2 应用**：S-01→§5.5.1-1（第 471–472 行）、S-02→§5.5.1-2（第 473–474 行）、S-06→§5.6.2 A10（第 559 行）、N1→§5.5.1-7（第 483–489 行）、N2→§5.5.1-8（第 490–491 行）。原补丁文本保留在 §0.5 作留痕与回退依据，**不再计为"待应用"项**；**S-07（是否增列 A13）已裁决为"不计入"（分母保持 12）**。

| 编号 | 本清单采用口径（design 默认值） | 若否决，回退/重写 | 影响任务 |
| --- | --- | --- | --- |
| **A0-1** | 21 条允许依赖边全部预声明：9×9 矩阵按 spec §5.2 表；`sc-cli`→8 个成员、`sc-ingest`→仅 `sc-core`（**已确认 2026-11-16**） | ①改为"只声明实际用到的边"→ 任务 3 由 8 个子任务缩为 3 个，`check_edge_set` 由双向差集改为单向差集（重写 5.1）；②放宽 `sc-ingest`→`sc-agent`→ 重做 3.4、3.7 与 5.1 的 rank 规则 | 3.1–3.8、5.1、11.2 |
| **A0-2** | CI 平台 = GitHub Actions，`.github/workflows/ci.yml`（**已确认 2026-11-16**） | 换 GitLab CI / Gitea Actions → 任务 8 的文件与步骤序列重写、9.1 的 `check_ci_*` 断言对象重写、11.4 的 AC-12 口径重定 | 8.1–8.3、9.1–9.2、11.4 |
| **A0-3** | 5 个占位命令"生成 + 显式非零退出（exit 1，提示写 stderr）"（**已确认 2026-11-16**） | 改为"不生成" → 删除 6.3；`justfile` 任务数 17→12；任务 7（`check_placeholders.py` + 测试）整组删除；AC-09 改为"任务不存在"判定 | 6.3、7.1–7.2、11.3 |
| **A0-4** | 扫描根 = 根配置 + `crates/` + `scripts/` + `.github/`；排除 `docs/`、`.codeartsdoer/`、`target/`、`.git/`、`__pycache__/`、`*.egg-info/`；分层白名单见 L1–L5。**已确认（2026-11-16）**：仓库根 `.DS_Store`（6148 B）按"扫描期排除"处理（`SCAN_EXCLUDED_FILES`），`G-20` 随之闭合 | 改为"整仓扫描、命中必须 0" → 任务 10 在仓库建成当日即红（`docs/` 3 文件命中 `createWorkBuddyCloud`、`.codeartsdoer/package.json` 存在），必须先清理文档或先改 spec；10.1 的 `SCAN_EXCLUDED_DIRS` 与 `LANGUAGE_LAYER_RULES` 全部重写 | 4.2（常量）、10.1–10.2、11.4 |
| **D-12** | **接受（已接受 2026-11-16）**校验器约 2.7 倍代码量（460–680 → 1374–1847 行），载体为 Python 3 标准库 | 回退 POSIX sh → 删除 4.1–4.4、5.2、7.2、9.2、10.2 共 12 个文件，改写 5.1/7.1/9.1/10.1；AC-05/A10/A11 证据降级为"退出码 + 人工核对"；M-01…M-09、M-12…M-16 由自动轨退回手工轨 | 4.1–4.4、5–10 全部校验任务、11.5 |
| **S-01 / S-02** | **已由 `spec-requirement-agent` 于 v1.2 应用**：spec §5.5.1-1（第 471–472 行）改为"业务代码白名单原则"，§5.5.1-2（第 473–474 行）改为按 §5.5.1-7 的 L1–L5 分层判定；`scripts/**` 为工程工具层（L2，源码仅 `.py`、清单仅 `pyproject.toml`），`crates/**` 为业务层（L1，源码仅 `.rs`、清单仅 `Cargo.toml`）；P0 补丁原文保留在 **§0.5-S-01 / S-02** 作留痕 | 回退点：若用户要求撤回 v1.2，则 spec §5.5.1-1/-2 需还原为扁平白名单 → AC-10 必然判红、T-06 不可能达 100%；10.1 的 `check_file_whitelist` 失去可引用条款，验收报告只能写"设计判绿 / spec 判红" | 10.1、11.4、12.1 |
| **S-06** | **已由 `spec-requirement-agent` 于 v1.2 应用**（spec §5.6.2 A10，第 559 行）：AC-10 证据 = 分层归属 + 不变量 I-1…I-4 计数（`rust_sources=9`、`tool_sources=16`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`）；P0 补丁原文保留在 **§0.5-S-06** 作留痕 | 回退点：若撤回 v1.2，A10 还原为"文件类型 ⊆ 白名单" → I-1…I-4 降为附加证据，不计入 AC-10 通过判定 | 10.1、11.4 |

**推进规则**：任务 1–12 全部可执行；**任务 12.2（把 T-06 标"完成"）的前置裁决（A0-1…A0-4、D-12、S-07）已于 2026-11-16 全部解除**——A0-1…A0-4 已确认、D-12 已接受、S-07 已裁决不计入（不进分母）。**但通过定义不变**：仅当 N=12 时方可把 `docs/todo.md` 的 T-06 状态写成 `完成`；**N<12 时只能写 `进行中`**，进度按已通过的 AC 数计算 `floor(N/12)`。

---

## 0.5 `spec.md` 的 P0 修订补丁（**v1.2 已应用，本节作留痕**）

**性质**：`scripts/**/*.py` 在 `spec.md` §5.5.1-1（业务代码四类白名单）与 §5.5.1-2（骨架期允许文件类型）中**既不在允许集合、也不在禁止清单**，构成规格空白；由此 AC-10 出现"设计判绿 / spec 判红"双口径，P0 硬冲突在执行阶段仍未消除。**v1.2 已由 `spec-requirement-agent` 应用本节的 S-01（方案 A）/ S-01b（N1）/ S-02 / S-06，冲突已消除**（见 §0.5.4 状态表与 spec 附录 A）。
**适用方式**：本节只给逐条补丁，**本环节不编辑 `spec.md`**；补丁已交由需求阶段由 `spec-requirement-agent` 于 v1.2 应用，并已在 design v1.2 完成局部对齐（design §2.9）。原 old→new 文本保留作**留痕与回退依据**。
**定位方式**：行号是**应用前** `spec.md` v1.1（637 行 / `wc -l` 输出 637）的索引值；v1.2 应用后实际行号为 S-01→471–472、S-02→473–474、S-06→559、N1→483–489、N2→490–491。**以 `old 文本` 精确匹配定位**，旧行号只用于人工核对。
**与 design 的关系**：S-01 / S-02 / S-06 的建议改法在 `design.md` §2.9 状态核对表（第 1331 行起，S-01/S-02/S-06/N1 分别为第 1337/1338/1342/1352 行）已标注"v1.2 已应用"；本节把它落成可直接套用的 old→new 文本，措辞与 design §2.1.3.6.2 的 L1–L5 定义、I-1…I-4 计数口径严格一致。
**v1.2 应用时的三处勘误（必须随本节阅读）**：spec 附录 A 已记录——①L1/L2 的"仅 `*.rs` / 仅 `*.py`"只约束**源码文件**，`crates/*/Cargo.toml` 与 `scripts/pyproject.toml` 属**清单文件**（spec §5.5.1-2/-7 已显式区分）；②L4 只覆盖"未被 L1–L3 更具体模式命中的 `*.md`"，故 `crates/*/README.md` 归 L4 而非 L1；③I-4 命中集合与 spec §5.5.1-3 同构（含 `*.tsx` 与 `*.sh`）。10.1 的实现要求以**勘误后**口径为准。

### 0.5.1 S-01 ｜ §5.5.1-1 改为"业务代码"口径（P0 ｜**v1.2 已应用：第 471–472 行**）

- **原文行号**：`spec.md` 449–450（§5.5.1 业务规则第 1 条）
- **缺陷**：标题写"非 Rust **业务**代码"，但"业务代码"未被定义；`scripts/**/*.py` 是"非 Rust 代码"却不是业务代码，按字面读会被当作"四类之外"而判红，而它又是实现门禁的唯一载体 → 自锁。
- **old 文本**：

  ```markdown
  1. **白名单原则**：非 Rust 业务代码只允许出现在 development.md §1.1 的四类位置：`ui/bridge/bridge.js`、`apps/extension/*`、`apps/mobile` 原生（Swift/Kotlin）、`ui/styles/*.css`。
     a. 验收条件：当出现四类之外的业务脚本（`.js/.ts/.tsx/.css/.swift/.kt`）时，检查应当失败。（EARS：异常型）
  ```

- **new 文本（方案 A，推荐；引用 §0.5.1b 新增条款）**：

  ```markdown
  1. **业务代码白名单原则**：业务代码（承载 F1–F9 功能、随产品分发的代码与运行期资源）语言必须为 Rust；四类非 Rust 业务位置仅作为后续任务的**例外登记**：`ui/bridge/bridge.js`、`apps/extension/*`、`apps/mobile` 原生（Swift/Kotlin）、`ui/styles/*.css`。
     a. 验收条件：当业务代码中出现四类之外的 `.js/.ts/.tsx/.css/.swift/.kt` 时，检查应当失败；工程工具脚本（`scripts/**`）与配置、文档**不属于业务代码**，其语言约束按 §5.5.1-7 判定。（EARS：异常型）
  ```

- **new 文本（方案 B，不新增条款时使用）**：保留方案 A 正文，仅把末句"按 §5.5.1-7 判定"改为"按 §5.5.1-2 的语言分层集合判定"，并放弃 §0.5.1b。二选一，不得两句并存。
- **影响**：`tasks.md` 10.1 / 11.4 的条款引用**已同步**为 `§5.5.1-1a…-8a`（S-01 已应用，第 471–472 行）；`check_file_whitelist` 从"设计扩展口径"变为"可引用 spec 条款"。

### 0.5.1b S-01 附带插入 ｜ 新增 §5.5.1-7（工程工具脚本条款）（**v1.2 已应用为 N1：第 483–489 行**）

- **插入位置**：`spec.md` 第 460 行（第 6 条 `CSS 魔法值禁令` 的验收条件）之后、第 461 行空行处；即 `### 5.5.2` 之前。
- **old 文本**（用于定位插入锚点，本身不改）：

  ```markdown
     a. 验收条件：骨架期无 `ui/` 目录，该项标记为"未验证"；T-24 起生效。（EARS：状态驱动型）
  ```

- **new 文本**（在该行后追加下述条款，保持 2 空格缩进体系）：

  ```markdown

  7. **工程工具脚本的语言与语言层**：`scripts/**` 为工程工具层（不随产品分发、不进构建产物），只允许 `*.py`。仓库文件按最长前缀归入 L1–L5：L1 业务层（`crates/**`，仅 `*.rs`）、L2 工具层（`scripts/**`，仅 `*.py`）、L3 配置层（`*.toml`、`*.yml/*.yaml`、`justfile`、`*.lock`、`.gitignore`）、L4 文档层（`*.md`，只登记类型）、L5 禁止层（`package.json`、`node_modules/`、`*.js`、`*.ts`、`*.tsx`、`*.css`、`*.swift`、`*.kt`，提示属 T-02/T-12/T-24/T-34）。
     a. 验收条件：当扫描仓库文件时，每个文件应当按最长前缀归入 L1–L5 之一且满足该层类型约束；未归层或类型越界者逐条列出（含路径与所属层）并判定失败。（EARS：普遍型）
  ```

### 0.5.2 S-02 ｜ §5.5.1-2 允许类型改为按 L1–L5 分层判定（P0 ｜**v1.2 已应用：第 473–474 行**）

- **原文行号**：`spec.md` 451–452（§5.5.1 业务规则第 2 条）
- **缺陷**：扁平白名单只列 `*.toml / *.yml / *.yaml / justfile / *.md / .gitignore`，不含 `*.rs` 与 `*.py`；与"业务层 Rust、工具层 Python"的已裁决边界冲突，`check_file_whitelist` 无法引用。
- **old 文本**：

  ```markdown
  2. **骨架期实际允许的文件类型**：`*.toml`（`Cargo.toml`、`rust-toolchain.toml`、`deny.toml` 等配置）、`*.yml/*.yaml`（CI）、`justfile`、`*.md`（文档）、`.gitignore`。
     a. 验收条件：当扫描仓库文件时，出现的非常规扩展名应当属于上述集合；否则逐条列出并判定失败。（EARS：普遍型）
  ```

- **new 文本**：

  ```markdown
  2. **骨架期实际允许的文件类型（按语言层判定）**：不再维持扁平白名单，一律按 §5.5.1-7 的 L1–L5 分层规则判定——L1 仅 `*.rs`；L2 仅 `*.py`；L3 为 `*.toml`、`*.yml/*.yaml`、`justfile`、`*.lock`、`.gitignore`；L4 为 `*.md`（只登记类型）；L5 一律禁止。
     a. 验收条件：当扫描仓库文件时，每个文件应当归入 L1–L5 之一且扩展名属于该层允许集合；未归层或越界者逐条列出（含路径与所属层）并判定失败。（EARS：普遍型）
  ```

- **依赖**：本条 new 文本引用 §5.5.1-7，故必须先应用 §0.5.1b；若走方案 B（不新增条款），则本条 new 文本需把"按 §5.5.1-7 的 L1–L5 分层规则"改为"按本条下列分层集合"并把 L1–L5 四行直接内联进来。
- **影响**：10.1 的 `check_file_whitelist` 条款引用**已同步**落到 §5.5.1-2a（第 473–474 行）；`LANGUAGE_LAYER_RULES` 由"设计常量"升级为"spec 条款的机器映射"。

### 0.5.3 S-06 ｜ §5.6.2 A10 证据改为 I-1…I-4 计数（P0 ｜**v1.2 已应用：第 559 行**）

- **原文行号**：`spec.md` 519（§5.6.2 验收清单 A10 行）
- **缺陷**："文件类型 ⊆ 白名单"只能证明"没超出白名单"，证明不了"业务层全 Rust、工具层全 Python"这一新约束；且与 10.1 实际输出的 I-1…I-4 四行证据不同构，导致 AC-10 无法用计数复核。
- **old 文本**：

  ```markdown
  | A10 | 非 Rust 文件扫描 | 黑名单命中 0，文件类型 ⊆ 白名单 | 文件清单 + 命中数 |
  ```

- **new 文本**：

  ```markdown
  | A10 | 非 Rust 文件扫描（L1–L5 分层） | 黑名单命中 0；且不变量 I-1 `rust_sources=9`、I-2 `tool_sources=16`、I-3 `non_rust_sources=16 all_in=tool_layer`、I-4 `forbidden_hits=0` 四项计数全部成立 | 文件清单 + I-1…I-4 四行计数证据 |
  ```

- **影响**：11.4 的 AC-10 证据形式与 10.1 的输出契约对齐；12.3 证据包中 AC-10 一行由"命中数"变为"四行计数"。**v1.2 已落地**：spec §5.6.2 A10 第 559 行已改为四项不变量，注 1 补充 I-1…I-4 与 §1.2 I-1…I-6 的编号区分。

### 0.5.4 应用顺序与联动（**v1.2 已由需求阶段执行完毕**）

| 序 | 编辑点 | 应用前位置（spec v1.1） | 应用后行号（spec v1.2） | 前置 | `tasks.md` 已同步的引用 |
| --- | --- | --- | --- | --- | --- |
| 1 | S-01b 插入 §5.5.1-7（N1） | 460 行后 | 483–489 | 无 | 10.1、11.4 条款引用扩为 `§5.5.1-1a…-8a` |
| 2 | S-01 改写 §5.5.1-1 | 449–450 | 471–472 | 1 | 10.1、11.4 的条款引用已为"已同步"（第 471–472 行） |
| 3 | S-02 改写 §5.5.1-2 | 451–452 | 473–474 | 1 | 4.2、10.1 的 `LANGUAGE_LAYER_RULES` 条款引用落 §5.5.1-2a |
| 4 | S-06 改写 A10 行 | 519 | 559 | 2、3 | 11.4、12.3 的 AC-10 证据口径 = I-1…I-4 四行 |

> **补丁条数**：3 条 P0 补丁（S-01 / S-02 / S-06）+ 1 处附带插入（S-01b，§5.5.1-7）= **4 个编辑点**；另按 S-04 新增 **N2**（§5.5.1-8，第 490–491 行），合计 **5 个 spec 编辑点 + 2 条新增条款**。
> **状态**：`已应用`（v1.2，`spec-requirement-agent`）。本清单**不再**以"设计口径判绿 / spec 条款未同步"表述；AC-10 可同时引用 spec §5.5.1-1/-2/-7/-8 与 §5.6.2 A10。**裁决状态（2026-11-16）**：S-07 已裁决为"不计入"（不增列 A13、分母保持 12）、A0-1…A0-4 已确认（含 `.DS_Store` 的 G-20 闭合）、D-12 已接受——6 项全部解除。

---

## 1. 任务总览

### 1.1 分组、计数与文件映射

| 组 | 主任务 | 子任务数 | 覆盖文件 | 一句话目标 |
| --- | --- | --- | --- | --- |
| A 环境与工具链 | 1 | 4 | 4 | 锁定 Rust 1.85.0 与静态门禁配置 |
| B Workspace 与成员边界（G1） | 2 | 3 | 19 | 9 个成员可被 `cargo` 识别并各自编译 |
| C 依赖方向（G2 数据侧） | 3 | 8 | 0 新建 / 改 9 | 21 条允许边逐条落地 |
| D 校验器共享层（G2/G5 底座） | 4 | 4 | 9 | `contracts`/`report`/`cargo`/`scan` 只提供数据与输出 |
| E 依赖方向校验（G2 判定侧） | 5 | 2 | 2 | `verify_deps.py` 9 断言 + 指纹 |
| F 统一命令入口（G3） | 6 | 3 | 1 | 17 个 `just` 任务，占位命令显式失败 |
| G 占位契约校验 | 7 | 2 | 2 | 占位命令不可被改成 exit 0 |
| H CI 门禁（G4） | 8 | 3 | 1 | 15 步工作流，三项 skipped 显式声明 |
| I CI 契约校验 | 9 | 2 | 2 | 7 条静态断言，含"无第二套命令" |
| J 仓库卫生与语言分层（G5） | 10 | 2 | 2 | L1–L5 分层 + I-1…I-4 不变量 |
| K 验收与 mutation（G6） | 11 | 5 | 0 | AC-01…AC-13 + M-01…M-16 |
| L 交付收尾（G7） | 12 | 3 | 1（`docs/todo.md`） | 覆盖缺口、进度、证据包 |
| **合计** | **12** | **41** | **42 新建 + 1 生成 = 43** | — |

文件数核对：任务 1（4）+ 任务 2（19，含 1 根清单 + 18 成员文件）+ 任务 6（1）+ 任务 8（1）+ 任务 4（9）+ 5（2）+ 7（2）+ 9（2）+ 10（2）= 42；`Cargo.lock` 由任务 2.3 的验收命令生成 = 43。与 `design.md` §2.4 完全一致（`1+5+4+7=17` scripts、`6 根新建 + 1 锁 + 1 CI + 17 + 18 = 43`）。

### 1.2 关键依赖链

```
1 ──► 2 ──► 3 ──► 5 ──► 11 ──► 12
      │      │      ▲
      │      └──► 4 ┴──► 7 ──► 9 ──┐
      │                  ▲         │
      └──► 6 ────────────┘         │
             │                     │
             └──► 8 ───────────────┤
                                   └──► 10 ──► 11
```

- **串行必经**：1 → 2 → 3 → 5；3 的产物是 5 的判定对象。
- **可并行**：任务 4（脚本共享层）与任务 2/3 无文件依赖，可与任务 2 同时进行；任务 8（`ci.yml`）与任务 7 并行。
- **硬前置**：任务 10 必须最后做——I-2 要求 `scripts/**` 下 `.py` 恰为 16 个，任何测试文件未就位都会让该断言红。
- **硬前置**：任务 6 必须在 7 之前（`check_placeholders.py` 的判定对象是 `justfile`）；任务 8 必须在 9 之前（`check_ci_contract.py` 的判定对象是工作流文本）。

### 1.3 环境前置与通用探针（全文复用）

**环境前置（本轮实测，如实记录）**：`rustc 1.99.1`（≠ 锁定 1.85.0）、`cargo 1.99.1`、`python3 3.15.2`；**`just`、`cargo-nextest`、`cargo-deny` 均未安装**；**仓库当前不是 git 仓库**。

- 依赖 `just` 的验收（AC-05/07/08/09/10/11/12/13）若在 `just` 缺失时执行，按 spec §5.6.4-1 记**"未验证"**，不得记通过，也不得用"直接跑底层命令"替代（spec §5.3.1-6）。
- 仓库非 git 仓库 → **无法用 `git revert` 回滚**。本清单的回滚手段统一为"删除该任务新建的文件；对修改类任务（3、12）先另存改前副本"。执行前建议由人执行 `git init`（属环境准备，不属 T-06 交付物，不写进任何任务的产出行）。
- 首次 `just setup` 会下载 1.85.0 工具链（需联网），该失败模式已在 design §1.2.4 承认。

**通用探针（在仓库根目录执行，后续任务直接引用名称）**：

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `MEMBERS` | `cargo metadata --no-deps --format-version 1` | 输出 `packages` 恰 9 项，名称集合 = `{sc-core,sc-parser,sc-index,sc-gateway,sc-store,sc-tools,sc-agent,sc-ingest,sc-cli}` |
| `EDGE_COUNT` | `python3 -B -c 'import json,subprocess;m=json.loads(subprocess.run(["cargo","metadata","--format-version","1"],capture_output=True,text=True).stdout);n={p["id"]:p["name"] for p in m["packages"]};e=sorted((n[x["id"]],n[d["pkg"]]) for x in m["resolve"]["nodes"] for d in x["deps"] if any((k.get("kind") is None) or (k.get("kind")=="normal") for k in d["dep_kinds"]) and n[d["pkg"]].startswith("sc-"));print("edges=",len(e));[print(" ",a,"->",b) for a,b in e]'` | 打印 `edges=21` + 21 行边（**普通依赖 `kind=null`**，见下方实测口径） |
| `TREE(c)` | `cargo tree -p <c> --edges normal --depth 1` | 列出该成员声明的 workspace 内依赖 |
| `UNIT` | `python3 -B -m unittest discover -s scripts/tests -t scripts -v` | `Ran N tests` + `OK` |
| `GATE(f)` | `python3 -B scripts/<f>.py; echo "exit=$?"` | `SUMMARY passed=<n> failed=0 exit=0` 且 `exit=0` |
| `VERSION_EVIDENCE` | `rustc --version; cargo --version; python3 --version` | 三行真实版本，写入验收报告 |

> **实测口径 · `EDGE_COUNT`（2026-11-16 本机实测，rustc/cargo 1.99.1；锁定的 1.85.0 未安装，见 G-05；python 3.15.2）**
> - `cargo metadata` 的 `resolve.nodes[].deps[].dep_kinds[].kind` 中，**普通依赖的 `kind` 为 `null`，只有 `dev`/`build` 才是字符串**；实测任取一条内部边均为 `dep_kinds=[{'kind': None, 'target': None}]`。
> - 旧探针 `any(k["kind"]=="normal" ...)` 实测输出 **`OLD_PROBE edges=0`**：21 条普通依赖边被整批过滤，3.1–3.8 的逐级期望 `edges=1/2/3/4/6/11/13/21` 会全部读成 0。这是**探针判定错误**，不是依赖边缺失，不得据此回退任何 3.x 子任务。
> - 正确判定为 `k.get("kind") is None or k.get("kind") == "normal"`；实测 `all_sc_rows=21`、`edges=21`，且 21 行明细的端点全部落在 9 个 `sc-*` 成员内。
> - 口径与 `design.md` §2.1.3.2 一致：`EDGE_COUNT` 只统计**普通依赖**的 workspace 内边；`dev`/`build` 边由 5.1 的 `check_dev_edges` 单独判定，不计入本探针。

> `UNIT` 的 `-k` 过滤约定：所有 mutation 用例命名为 `test_m<两位编号>_*`（如 `test_m01_extra_member_red`），以便 `UNIT -k test_m01` 单独复现。

---

## 2. 任务详情

## 1. 锁定工具链与静态门禁配置

**目标**：在没有 workspace 的情况下先把"工具链版本 + 依赖许可证策略 + lint 策略 + 忽略规则"四件事固定下来，使后续所有任务的编译结果与 CI 使用同一套基线。
**组内依赖**：无。**可与其他任务并行**：任务 4。
**组级验收**：4 个文件全部存在；`rustc --version` 打印 1.85.0；`cargo deny check` 与 `just check` 所需的配置项齐备（后两者在任务 2/6 完成后才能真跑）。

### 1.1 `rust-toolchain.toml`：锁定 1.85.0
- [ ] 创建 `rust-toolchain.toml`，`[toolchain] channel = "1.85.0"`、`components = ["rustfmt", "clippy"]`、`profile = "minimal"`
  - 验收：`rustup show active-toolchain` 输出含 `1.85.0`；`rustc --version` 为 `rustc 1.85.0 (...)`（首次需联网下载，失败即记 `G-05` 未验证）
  - 条款：spec §4.5.2、§6.1.5；design §2.1.3.1、§2.4 #3、D-1
  - 边界：1 文件 / 5–8 行 / 零业务内容；**不得**写 `stable`（D-1 明确否决）
  - 回滚：删除该文件

### 1.2 `deny.toml`：许可证白名单与安全策略
- [ ] 创建 `deny.toml`，至少含 `[licenses]`（allow 列表含 MIT/Apache-2.0）、`[bans]`、`[advisories]` 三段
  - 验收：`python3 -B -c 'import tomllib,pathlib;d=tomllib.loads(pathlib.Path("deny.toml").read_text());print(sorted(d))'` → 打印 `['advisories','bans','licenses']`；`cargo deny check` 退出 0（`cargo-deny` 未安装时记 `G-04` 未验证）
  - 条款：spec §4.3.2、§5.3.1-2、§5.4.3-2；design §2.4 #4、G-04
  - 边界：1 文件 / 20–35 行；schema 以实际 `cargo-deny` 版本为准，**首次跑通后回填版本号到步骤名**
  - 回滚：删除该文件（`just check` 的 deny 步随即失败，属预期）

### 1.3 `clippy.toml`：测试模块放行 `unwrap`
- [ ] 创建 `clippy.toml`，`allow-unwrap-in-tests = true`
  - 验收：`python3 -B -c 'import tomllib,pathlib;print(tomllib.loads(pathlib.Path("clippy.toml").read_text()))'` → 输出含 `{'allow-unwrap-in-tests': True}`
  - 条款：spec §6.2-6、§5.2.1-8；design §2.1.3.1 lints 表、§2.4 #5
  - 边界：1 文件 / 3–5 行；**不启用** `unused_crate_dependencies`（spec §5.2.1-8 明示骨架期不启用）
  - 回滚：删除该文件

### 1.4 `.gitignore`：排除构建产物与 Python 字节码
- [ ] 创建 `.gitignore`，含 `target/`、`__pycache__/`、`*.pyc`、`.DS_Store`
  - 验收：`python3 -B -c 'import pathlib;t=set(pathlib.Path(".gitignore").read_text().split());print(sorted(t & {"target/","__pycache__/","*.pyc",".DS_Store"}))'` → 打印 4 项齐全
  - 条款：spec §4.4-1、§5.5.1-2；design §2.1.3.6.4 P-1、§2.4 #7
  - 边界：1 文件 / 6–12 行；`__pycache__/` 是 P-1 的双保险之一，**不得省略**
  - 回滚：删除该文件

---

## 2. Workspace 与成员骨架（G1）

**目标**：让 `cargo` 精确识别 9 个成员、各自可独立编译，并把版本/edition/MSRV/lints 变成**结构性继承**（不是 9 份手写副本）。
**组内依赖**：2.1 → 2.2 → 2.3。**组外前置**：任务 1（工具链已锁）。
**组级验收**：`MEMBERS` 返回 9；`cargo check --workspace --all-targets` 退出 0；`Cargo.lock` 已生成。

### 2.1 根 `Cargo.toml`：workspace 清单
- [ ] 创建根 `Cargo.toml`：`[workspace] members` 显式枚举 9 条 `crates/<name>`、`resolver = "3"`；`[workspace.package]` 含 `version`（统一初始版本）、`edition = "2024"`、`rust-version = "1.85"`、`license`、`publish = false`；`[workspace.dependencies]` 声明 9 条 `path`（此处只是"可用清单"，不算依赖边，边在任务 3 逐 crate 引用）；`[workspace.lints.clippy] unwrap_used = "deny"`
  - 验收：`python3 -B -c 'import tomllib,pathlib;w=tomllib.loads(pathlib.Path("Cargo.toml").read_text())["workspace"];print(len(w["members"]),w["resolver"],w["package"]["edition"],w["package"]["rust-version"])'` → `9 3 2024 1.85`
  - 条款：spec §5.1.1-1a、§5.1.1-5a、§6.1.1–§6.1.4、§6.1.7；design §2.1.3.1 继承表、§2.4 #1
  - 边界：1 文件 / 35–50 行；**members 必须是显式路径列表，禁止 `crates/*` 通配**（否则第 10 个目录会自动进 workspace，违反 §5.1.1-5）
  - 回滚：删除该文件（此时 2.2/2.3 的文件无法被识别，需一并回滚）
  - **本子任务单独无法跑 `MEMBERS`**（成员目录尚不存在），可验收项为上述静态断言 + 文件存在；`MEMBERS` 在 2.3 收尾统一验收。

### 2.2 8 个库 crate 的清单与入口（`sc-core` … `sc-ingest`）
- [ ] 创建 `crates/{sc-core,sc-parser,sc-index,sc-gateway,sc-store,sc-tools,sc-agent,sc-ingest}/Cargo.toml`，每份含 4 项 `*.workspace = true`（version/edition/rust-version/license）+ `publish.workspace = true` + `[lints] workspace = true`，**此步不写 `[dependencies]`**
- [ ] 创建对应 8 个 `src/lib.rs`，每个仅一个 `//!` 注释块，含三要素：①职责一句话 ②组件编号（A7/A6/A8/A3/A9/A5/A4/A1）③"本 crate 不做……"一句；不得出现 `use`/`struct`/`impl`/常量
  - 验收：`cargo check -p sc-core -p sc-parser -p sc-index -p sc-gateway -p sc-store -p sc-tools -p sc-agent -p sc-ingest` → 退出 0；`python3 -B -c 'import pathlib;ps=sorted(pathlib.Path("crates").glob("*/src/lib.rs"));print(len(ps),[p.parent.parent.name for p in ps]);print(sum(1 for p in ps if "不做" in p.read_text()))'` → `8 [...] 8`
  - 条款：spec §5.1.1-2a、§5.1.1-3a、§5.1.1-6a、§6.2-1/-2/-3；design §2.1.3.1 入口最小性、§2.2.2.2 入口内容契约、§2.4 #26–43
  - 边界：16 文件 / 每成员 12–25 行；入口 ≤15 行、业务关键字计数 0；`sc-cli` 不在本子任务内（见 2.3）
  - 回滚：删除这 16 个文件（根 `Cargo.toml` 的 members 会因此报错，属预期）

### 2.3 `sc-cli` 清单与入口 + workspace 整体验收
- [ ] 创建 `crates/sc-cli/Cargo.toml`（同上继承字段，另加 `[[bin]]` 或 `src/main.rs` 约定，**此步不写 `[dependencies]`**）与 `crates/sc-cli/src/main.rs`（`//!` 三要素，组件编号写"无（工具链入口）"，正文仅 `fn main() {}`）
  - 验收：`cargo check -p sc-cli` → 退出 0；`MEMBERS` → 9 包；`cargo check --workspace --all-targets` → 退出 0；`ls Cargo.lock` 存在
  - 条款：spec §5.1.1-1a、§5.1.1-3a、§6.1.1、§6.2-1；design §2.2.2.2（`sc-cli` 行）、§2.4 #2（`Cargo.lock` 由 cargo 生成）
  - 边界：2 文件新建 + 1 文件生成（`Cargo.lock`）；`main.rs` ≤15 行，**不得**含任何子命令解析（spec §5.3.1-8、§6.2-3）
  - 回滚：删除 2 文件；`Cargo.lock` 可直接重建

---

## 3. 预声明 21 条允许依赖边（G2 数据侧）

**目标**：让"允许矩阵"与"实际矩阵"在 T-06 结束时**逐项相等**，使 AC-05 的"双向差集为空"成为可证明的结论，而不是单边结论。
**组内依赖**：3.1 → 3.5 → 3.6 → 3.7 → 3.8（按 rank 递增，被依赖者先声明）。**组外前置**：任务 2。
**组级验收**：`EDGE_COUNT` → `edges=21`；`cargo check --workspace --all-targets` 仍退出 0。
**子任务粒度说明**：每个子任务只改**一个** crate 的 `Cargo.toml` `[dependencies]` 段，引用形式统一为 `sc-xxx = { workspace = true }`，不重复写 `path`（spec §6.1.7）。
**已知代价（如实记录）**：预声明的边在骨架期全部未使用，故 `unused_crate_dependencies` 不能开启（spec §5.2.1-8 已接受，`G-10`）。

### 3.1 `sc-parser` → `sc-core`
- [ ] 在 `crates/sc-parser/Cargo.toml` 添加 `sc-core = { workspace = true }`
  - 验收：`TREE(sc-parser)` 含 `sc-core`；`EDGE_COUNT` → `edges=1`
  - 条款：spec §5.2.1-3a、§5.2.1-6a；design §2.1.3.2 矩阵（parser 行）、§2.2.2.2
  - 边界：改 1 文件 1 行；回滚：删该行

### 3.2 `sc-index` → `sc-core`
- [ ] 在 `crates/sc-index/Cargo.toml` 添加 `sc-core = { workspace = true }`
  - 验收：`TREE(sc-index)` 含 `sc-core`；`EDGE_COUNT` → `edges=2`
  - 条款：spec §5.2.1-3a；design §2.1.3.2（index 行）
  - 边界：改 1 文件 1 行；回滚：删该行

### 3.3 `sc-gateway` → `sc-core`
- [ ] 在 `crates/sc-gateway/Cargo.toml` 添加 `sc-core = { workspace = true }`
  - 验收：`TREE(sc-gateway)` 含 `sc-core`；`EDGE_COUNT` → `edges=3`
  - 条款：spec §5.2.1-3a；design §2.1.3.2（gateway 行）
  - 边界：改 1 文件 1 行；回滚：删该行

### 3.4 `sc-ingest` → `sc-core`（**不得** → `sc-agent`）
- [ ] 在 `crates/sc-ingest/Cargo.toml` 添加 `sc-core = { workspace = true }`
  - 验收：`TREE(sc-ingest)` 只含 `sc-core`（恰 1 条）；`EDGE_COUNT` → `edges=4`
  - 条款：spec §5.2.1-3a、§5.1.1 表（`sc-ingest` 对应"A1（局部）"）；design §2.1.3.2、D2（否决 architecture.md 的 A1→A4 读法）
  - 边界：改 1 文件 1 行；若 A0-1 备选②被采纳，此处需改为同时依赖 `sc-agent`，并重做 3.7
  - 回滚：删该行

### 3.5 `sc-store` → `sc-core` + `sc-gateway`
- [ ] 在 `crates/sc-store/Cargo.toml` 添加 `sc-core` 与 `sc-gateway` 两条 workspace 依赖
  - 验收：`TREE(sc-store)` 含且仅含 `sc-core`、`sc-gateway`；`EDGE_COUNT` → `edges=6`
  - 条款：spec §5.2.1-3a、§5.2.1-4a；design §2.1.3.2（store 行）、图注"`sc-store` 依赖 `sc-gateway`，不反向"
  - 边界：改 1 文件 2 行；**禁止**同时加 `sc-tools`（反向边，§5.2.1-4）
  - 回滚：删这两行

### 3.6 `sc-tools` → `sc-core`/`sc-parser`/`sc-index`/`sc-store`/`sc-gateway`
- [ ] 在 `crates/sc-tools/Cargo.toml` 添加 5 条 workspace 依赖
  - 验收：`TREE(sc-tools)` 含且仅含这 5 个成员；`EDGE_COUNT` → `edges=11`
  - 条款：spec §5.2.1-3a、§5.2.1-4a；design §2.1.3.2（tools 行，出度 5）
  - 边界：改 1 文件 5 行；**禁止** `sc-agent`（反向边）
  - 回滚：删这 5 行

### 3.7 `sc-agent` → `sc-core` + `sc-tools`（**不得** `sc-store`）
- [ ] 在 `crates/sc-agent/Cargo.toml` 添加 `sc-core`、`sc-tools` 两条 workspace 依赖
  - 验收：`TREE(sc-agent)` 含 `sc-core`/`sc-tools`，**不含** `sc-store`；`EDGE_COUNT` → `edges=13`
  - 条款：spec §5.2.1-5a（R3）、§5.1.1 表；design §2.1.3.2、§2.2.2.2、agent.md R3
  - 边界：改 1 文件 2 行；这是**结构性保证** R3 的唯一位置，评审必查
  - 回滚：删这两行

### 3.8 `sc-cli` → 其余 8 个成员
- [ ] 在 `crates/sc-cli/Cargo.toml` 添加 8 条 workspace 依赖（core/parser/index/gateway/store/tools/agent/ingest）
  - 验收：`cargo check -p sc-cli` → 0；`TREE(sc-cli)` 含 8 个成员；`EDGE_COUNT` → `edges=21`；`cargo check --workspace --all-targets` → 0
  - 条款：spec §5.2.1-3a、§6.1.7；design §2.1.3.2（cli 行，出度 8）、D-10（预声明的代价）
  - 边界：改 1 文件 8 行；**T-07 起**这 8 条会触发 `unused_crate_dependencies` warning（已知技术债，`G-10`）
  - 回滚：删这 8 行；`EDGE_COUNT` 应回到 `edges=13`

---

## 4. 校验器共享层（L2 底座）

**目标**：建立"数据、输出、cargo 调用、文件枚举"四个**无判定能力**的共享模块，使判定逻辑只能存在于 4 个入口（守 spec §4.4-4 单点性）。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4。**组外前置**：无（不依赖 cargo/G1）。**可与任务 2/3 并行**。
**组级验收**：`python3 -B -c 'import sys;sys.path.insert(0,"scripts");import scverify.contracts,scverify.report,scverify.cargo,scverify.scan'` 退出 0；`scverify/` 内 `check_` 前缀函数计数 0。

### 4.1 `scripts/pyproject.toml`：零第三方依赖声明
- [ ] 创建 `scripts/pyproject.toml`，`[project] dependencies = []`、`requires-python = ">=3.11"`
  - 验收：`python3 -B -c 'import tomllib,pathlib;d=tomllib.loads(pathlib.Path("scripts/pyproject.toml").read_text())["project"];print(d["dependencies"],d["requires-python"])'` → `[] >=3.11`
  - 条款：spec §1.4-5、§5.5.1-8（N2，**已应用**，第 490–491 行）；design §2.1.3.6.3、§2.1.3.6.4 P-2、D-11
  - 边界：1 文件 / 8–12 行；**不得**出现 `[tool.poetry]`、`requirements.txt`、`ruff.toml`、`mypy.ini`（design §2.4 否定表）
  - 回滚：删除该文件

### 4.2 `scripts/scverify/` 包与契约常量（5 文件）
- [ ] 创建 `scripts/scverify/__init__.py`（仅 `__all__`）、`contracts.py`、`report.py`、`cargo.py`、`scan.py`
  - `contracts.py` 必须含：`EXPECTED_MEMBER_COUNT = 9`、`EXPECTED_ALLOWED_EDGE_COUNT = 21`、`EXPECTED_MEMBER_NAMES`、`FROZEN_CONTRACT_SHA256`、`LANGUAGE_LAYER_RULES`（L1–L5）、`SCAN_EXCLUDED_DIRS`、`FORBIDDEN_ARTIFACT_PATTERNS`、`CLOUD_KEYWORDS`、`EXIT_OK/EXIT_STUB/EXIT_CONTRACT/EXIT_ENV = 0/1/2/3`、`PLACEHOLDER_TASKS`
  - `report.py` 必须提供 `report_pass`/`report_fail`/`summary`/`emit`，输出行格式为 `[PASS] <中文检查名> (<check_fn>) :: <计数证据>` 与 `SUMMARY passed=<n> failed=<m> exit=<code>`
  - `scan.py` 必须 `os.walk` 后**排序**再归层；`cargo.py` 失败归一为 `EXIT_ENV`
  - 验收：`python3 -B -c 'import sys;sys.path.insert(0,"scripts");import scverify.contracts as c;print(c.EXPECTED_MEMBER_COUNT,c.EXPECTED_ALLOWED_EDGE_COUNT,len(c.LANGUAGE_LAYER_RULES),c.EXIT_OK,c.EXIT_STUB,c.EXIT_CONTRACT,c.EXIT_ENV)'` → `9 21 5 0 1 2 3`；`python3 -B -c 'import re,pathlib;print(sum(len(re.findall(r"^def check_",p.read_text(),re.M)) for p in pathlib.Path("scripts/scverify").glob("*.py")))'` → `0`
  - 条款：spec §4.4-4、§5.5.1-1a/-2a/-7a/-8a、§6.5.4；design §2.1.3.6.2 `LANGUAGE_LAYER_RULES`、§2.1.3.6.3、§2.1.3.6.4 P-3/P-5、§2.1.3.6.5 输出契约、§2.3.2 单一来源表
  - 边界：5 文件 / 合计 273–375 行；**共享模块内不得出现 `check_` 前缀函数**（P-5，命名即边界）；`contracts.py` 不得含判定逻辑
  - 回滚：删除这 5 个文件

### 4.3 `scripts/tests/` 测试支撑（`__init__.py` + `support.py`）
- [ ] 创建 `scripts/tests/__init__.py` 与 `support.py`：`tempfile.TemporaryDirectory()` + `shutil.copytree` 造临时仓库副本、最小假 `cargo metadata` JSON 构造、断言助手；**不得写真实仓库**
  - 验收：`python3 -B -c 'import sys;sys.path.insert(0,"scripts");import tests.support'` → 退出 0 无输出
  - 条款：spec §4.2-1（确定性）、§5.6.4-3；design §2.1.3.6.3（support 行）、§2.2.2.3 `--root` 理由、G-19
  - 边界：2 文件 / 83–115 行；`support.py` 无判定逻辑；不得 `open(..., "w")` 指向 `crates/`（P-6）
  - 回滚：删除这 2 个文件

### 4.4 `scripts/tests/test_report.py`：输出契约与确定性
- [ ] 创建 `test_report.py`：断言 `SUMMARY exit=<code>` 与 `sys.exit` 一致；同一输入连续两次执行输出**逐字节相同**
  - 验收：`python3 -B -m unittest discover -s scripts/tests -t scripts -v -k test_report` → `OK`
  - 条款：spec §4.2-1、§5.6.1-2a；design §2.1.3.6.5、§2.1.3.6.3（test_report 行）、P-3
  - 边界：1 文件 / 60–90 行；**只用标准库 `unittest`**，不得引入 pytest
  - 回滚：删除该文件

---

## 5. 依赖方向总校验（G2 判定侧）

**目标**：把 spec §5.2 的 8 条规则实现为**全项目唯一一份**判定逻辑，输出计数级证据与契约指纹。
**组内依赖**：5.1 → 5.2。**组外前置**：任务 2、3（被判定对象）、任务 4（共享层）。
**组级验收**：`GATE(verify_deps)` → `SUMMARY passed=9 failed=0 exit=0` + `CONTRACT_SHA256=<64 hex>`；`UNIT -k test_verify_deps` → `OK`。

### 5.1 `scripts/verify_deps.py`：9 条断言 + 指纹
- [ ] 实现 `verify_deps.py`：`check_member_set`、`check_member_paths`、`check_edge_set`（双向差集）、`check_reverse_edges`（rank 规则，rank 由矩阵最长路径推导而非硬编码）、`check_leaf_purity`、`check_agent_no_store`、`check_no_cycle`、`check_dev_edges`、`check_external_deps`，外加 `print_contract_sha256`（**只打印不判定**）
  - 允许矩阵**运行时解析 `spec.md` §5.2.1-3 表格**，解析结果边数 ≠ 21 即失败（不复制常量，design §2.3.2）
  - 输出：9 条 `[PASS]/[FAIL]` + `CONTRACT_SHA256=<hex>` + 违规明细 + `SUMMARY`；退出码按 `EXIT_*` 常量
  - 验收：`GATE(verify_deps)` → `SUMMARY passed=9 failed=0 exit=0`；`TREE(sc-core)` 中 `sc-` 命中 0；`cargo tree -p sc-agent` 中 `sc-store` 命中 0
  - 条款：spec §5.1.1-1a/-4a/-5a、§5.2.1-1a…-7a、§6.5.1–§6.5.4；design §2.1.3.2 判定算法全表、§2.3.2、D-5
  - 边界：1 文件 / 190–240 行；`--root` 可选参数；**不得**在 `justfile` 或 CI 复写任何 `cargo metadata`/`cargo tree` 判定
  - 回滚：删除该文件（任务 6 的 `verify-deps` 随即失败，属预期）

### 5.2 `scripts/tests/test_verify_deps.py`：M-01…M-04 + M-16
- [ ] 创建测试，覆盖：M-01（新增第 10 成员 → `check_member_set` 红）、M-02（`sc-core`→`sc-parser` → `check_leaf_purity` + `check_edge_set` 红）、M-03（`sc-agent`→`sc-store` → `check_agent_no_store` + `check_edge_set` 红）、M-04（删 `sc-ingest`→`sc-core` → 缺边方向红）、M-16（把 `EXPECTED_MEMBER_COUNT` 改成 10 → 期望值用例红）
  - 每个用例只允许**目标检查**变红；若同时触发其他检查，视为断言边界不清，必须修正
  - 用例命名强制 `test_m01_*`…`test_m16_*`
  - 验收：`UNIT -k test_verify_deps` → `OK`；`UNIT -k test_m01` → 该用例通过且断言消息含"期望 9，实际 10"；`UNIT -k test_m16` → 该用例通过（元验证：期望值被篡改时能红）
  - 条款：spec §5.6.1-1a/-2a；design §2.5.2 M-01–M-04/M-16、§2.1.3.6.3（test_verify_deps 行）
  - 边界：1 文件 / 140–190 行；全部基于 `support.py` 的临时副本，**不触碰真实仓库**
  - 回滚：删除该文件

---

## 6. 统一命令入口 `justfile`（G3）

**目标**：17 个任务成为"本地与 CI 的唯一出口"，其中 5 个占位命令必须以 exit 1 明确报告"未实现 + 任务编号"。
**组内依赖**：6.1 → 6.2 → 6.3。**组外前置**：任务 2（`setup` 要数成员）、任务 4/5（`verify-*` 要调脚本）。
**组级验收**：`just --list` 恰 17 个任务名；`just`（默认）只打印清单、exit 0、不构建；`just setup` / `just check` / `just test` / `just verify-deps` 四条退出 0（`just`/`nextest`/`deny` 缺失时记未验证）。

### 6.1 `default` + 4 个必过任务
- [ ] 写 `default`（只打印任务清单，不执行构建）、`setup`（检查 `rustc/cargo/just/cargo-nextest/cargo-deny/python3` 存在性 → 缺则逐条打印安装命令并 exit 3；`python3` 断言 ≥3.11；校验 9 成员精确匹配、只报告不创建；跑一次 `cargo metadata` 生成 `Cargo.lock`；打印 3 行版本 + `members=9`）、`check`（`cargo fmt --all -- --check` → `cargo clippy --workspace --all-targets -- -D warnings` → `cargo deny check`，**顺序固定、遇错即停**）、`test`（`cargo nextest run --workspace`）、`verify-deps`（仅 `python3 -B scripts/verify_deps.py`）
  - 验收：`just --list` 列出 5 个名字；`just` → exit 0 且无编译动作；`just setup` → `members=9` + 3 行版本；`just check` → 三步摘要、exit 0；`just test` → 含真实计数行（骨架期 `0 tests run`）；`just verify-deps` → `SUMMARY passed=9 failed=0`
  - 条款：spec §5.1.2、§5.1.3-1/-3、§5.3.1-1a/-2a/-3a、§6.3.1/-2/-5；design §2.1.3.1 setup 契约、§2.1.3.4 任务表、§2.2.2.1
  - 边界：`justfile` 前 1/3（约 40 行）；`check` **不得**包含 `verify-deps`（D-3）
  - 回滚：删除 `justfile`（任务 7/9/10 的校验对象随之缺失）

### 6.2 5 个新增校验任务 + 2 个内部任务
- [ ] 添加 `verify-self`（`python3 -B -m unittest discover -s scripts/tests -t scripts -v`）、`verify-placeholders`、`verify-hygiene`、`verify-ci`（三者各只调一个 `python3 -B scripts/<entry>.py`）、`verify-all`（依次 `verify-self` → `verify-deps` → `verify-hygiene` → `verify-placeholders` → `verify-ci`，遇错即停）、`fmt`（`cargo fmt --all`）、`lint`（仅 clippy 一步）
  - 硬约束：所有 `verify-*` 任务体**必须**以 `python3 -B` 开头，且其任务体**不得出现** `cargo metadata`/`cargo tree`（检查范围是 `verify-*` 任务体，**不是整份 `justfile`**；`setup` 任务体必须保留 `cargo metadata` 以生成 `Cargo.lock`）
  - 验收（任务计数）：`python3 -B -c 'import re,pathlib;t=pathlib.Path("justfile").read_text();print(len(re.findall(r"^verify-[a-z]+",t,re.M)))'` → **`6`**
    - **实测口径**：`6` = 6.1 已定义的 `verify-deps`（1）+ 6.2 本子任务新增 `verify-self`/`verify-placeholders`/`verify-hygiene`/`verify-ci`/`verify-all`（5）。**`5` 是"6.2 新增数"，不是"总数"**；断言的判定对象是全文 `^verify-[a-z]+`，故期望值为 6。实测输出 `verify_tasks= 6`。
  - 验收（无第二套判定逻辑，收窄到任务体）：`python3 -B -c 'import re,pathlib;t=pathlib.Path("justfile").read_text();b=re.split(r"(?m)^(?=[A-Za-z][\w-]*:)",t);v=[x for x in b if re.match(r"verify-[a-z]+:",x)];print("verify_tasks=",len(v),"violations=",sum(1 for x in v if "cargo metadata" in x or "cargo tree" in x))'` → **`verify_tasks= 6 violations= 0`**
    - **实测口径**：整份文件断言必然为假——`justfile` 的 `setup` 任务体含 `cargo metadata --format-version 1 >/dev/null`（spec/design 要求用它生成 `Cargo.lock`），实测 `"cargo metadata" in justfile_text` 为 `True`、`"cargo tree"` 为 `False`，照旧断言执行会得到 `True False`，与期望 `False False` 矛盾。正确检查范围与 `scripts/check_ci_contract.py` 的 `check_no_duplicate_logic` 完全一致（逐 `verify-*` 任务体扫描），实测同一脚本输出 `verify_tasks=6 violations=0`（`SUMMARY passed=7 failed=0 exit=0`）。
  - 验收（功能）：`just verify-self` 在测试就位后 exit 0
  - 条款：spec §4.4-2/-4、§5.3.1-6a、§6.3.1；design §2.1.3.4（校验/内部行）、§2.1.3.6.6 单点性（"不得出现任何 `cargo metadata`/`cargo tree`"明确限定于 `verify-*` 任务体）、P-1
  - 边界：`justfile` 中段（约 45 行）；新增任务用途已在 design §2.1.3.4 说明（spec §6.3.1 允许"新增须说明用途"）
  - 回滚：删这 7 段任务体（`verify-*` 计数回到 1，仅 `verify-deps`）

### 6.3 5 个占位命令（A0-3）
- [ ] 添加 `test-regress`（→T-20 + RT-01~RT-14）、`ui-dev`（→T-24）、`dev`（→T-01）、`build`（→T-01）、`build-mobile`（→T-34）；任务体只有两件事：向 **stderr** 打印 `未实现：<task> 将在 <T-xx> 启用（依据 development.md §3 / spec §5.3.1-4）`，`exit 1`
  - 验收：逐个 `just <task>; echo "exit=$?"` → 5 条均为 `exit=1`，stderr 含"未实现"与对应任务号；`just --list` 任务总数 = 17
  - 条款：spec §2 术语（占位命令）、§5.3.1-4a/-5a、§6.3.3、§5.3.3-2；design §2.1.3.3 状态机 + 任务表、D-9（写 stderr）
  - 边界：`justfile` 尾段（约 20 行）；**不得**调用 `cargo tauri`/`trunk`/`nextest`；**不得**只打印 skip 或 `exit 0`
  - 回滚：删这 5 段（任务数回到 12，AC-09 不可满足 → 需同步 A0-3）

---

## 7. 占位命令契约校验

**目标**：把"占位必须非零"变成机器可判定，防止为让流水线变绿而改 `exit 0`。
**组内依赖**：7.1 → 7.2。**组外前置**：任务 6。
**组级验收**：`GATE(check_placeholders)` → `SUMMARY passed=2 failed=0 exit=0`。

### 7.1 `scripts/check_placeholders.py`：2 条断言 + 5 次实测
- [ ] 实现 `check_placeholder_contract`（解析 `justfile`，断言 5 个任务存在、任务体含"未实现"与任务号、实际执行时退出码非 0）与 `check_placeholder_no_build`（任务体不含 `cargo tauri`/`trunk`/`cargo nextest`）
  - 输出：2 条断言 + 每个占位任务的实测退出码（5 行）+ `SUMMARY`
  - 验收：`GATE(check_placeholders)` → `passed=2 failed=0 exit=0`；故意把 `just dev` 改为 `exit 0` 后重跑 → `[FAIL]` 且消息含"dev 退出码 0，违反骨架期契约"
  - 条款：spec §5.3.1-4a/-5a、§5.3.3-2；design §2.1.3.3、§2.1.3.6.3（check_placeholders 行）、§2.5.2 M-05
  - 边界：1 文件 / 70–95 行；退出码允许 0/1/2/3（1 仅在此脚本内部使用）
  - 回滚：删除该文件 + `justfile` 的 `verify-placeholders`

### 7.2 `scripts/tests/test_check_placeholders.py`：M-05
- [ ] 创建测试：M-05（临时副本里把 `just dev` 改成 `exit 0` → `check_placeholder_contract` 红）；另加"删除 `just ui-dev` 定义"的负向用例
  - 用例命名 `test_m05_*`
  - 验收：`UNIT -k test_check_placeholders` → `OK`；`UNIT -k test_m05` → 通过且断言消息含"违反骨架期契约"
  - 条款：spec §5.6.1-1a；design §2.5.2 M-05、§2.1.3.6.3
  - 边界：1 文件 / 70–100 行；只用标准库
  - 回滚：删除该文件

---

## 8. CI 工作流（G4）

**目标**：15 步单 job 工作流，只调用 `just` 任务；三项待启用步骤显式 `skipped` 并写明启用任务号。
**组内依赖**：8.1 → 8.2 → 8.3。**组外前置**：任务 6（任务名已确定）；可与任务 7 并行。
**组级验收**：文件存在；`run: just` 出现 ≥7 次；`skipped]` 出现 3 次；无 `continue-on-error`/`|| true`/`set +e`；缓存键含两个 `hashFiles`。

### 8.1 工作流骨架：触发、权限、并发、超时、缓存键
- [ ] 创建 `.github/workflows/ci.yml`：`on.pull_request`（目标 `main`）+ `on.push.branches: [main]`；`permissions: contents: read`；`concurrency`（`ci-${{ github.ref }}` + `cancel-in-progress`）；`timeout-minutes: 20`；任务级 `env`：`CARGO_TERM_COLOR: always`、`CARGO_INCREMENTAL: 0`
- [ ] 步骤 1–4：`actions/checkout@v4`（`fetch-depth: 1`）、版本证据步（`rustc --version` / `cargo --version` / `rustup show active-toolchain` / `python3 --version`）、`actions/cache@v4`（缓存 `~/.cargo/registry`、`~/.cargo/git`、`target/`，键为 `${{ runner.os }}-t06-${{ hashFiles('rust-toolchain.toml') }}-${{ hashFiles('Cargo.lock') }}`）、`taiki-e/install-action@v2`（`tool: just,cargo-nextest,cargo-deny`，版本钉住并写进步骤名）
  - 验收：`python3 -B -c 'import pathlib;t=pathlib.Path(".github/workflows/ci.yml").read_text();q=chr(39);print("pull_request" in t,"push" in t,"hashFiles("+q+"rust-toolchain.toml"+q+")" in t,"hashFiles("+q+"Cargo.lock"+q+")" in t,"python3 --version" in t,t.count("hashFiles(")==2)'` → `True True True True True True`
  - **本机实测（2026-11-16，Python 3.15.2，仓库根目录）**：新探针输出 `True True True True True True`；旧探针（v1.1 的 `hashFiles(\"rust-toolchain.toml\")` 双引号字面量）输出 `True True False False True`。**结论：旧探针的第 3、4 位假红是探针自身缺陷，不是 `ci.yml` 缺陷**——`ci.yml` 第 44 行实际写 `hashFiles('rust-toolchain.toml')` 与 `hashFiles('Cargo.lock')`（单引号）。
  - **探针引号口径（防再次写回双引号）**：`ci.yml` 的缓存键一律用 `hashFiles('<file>')` 单引号；因外层是 `-c '...'`，Python 侧若写 `\"` 只会得到**双引号字面量**，必然假红。探针统一用 `q=chr(39)` 拼接单引号，**禁止**改写为 `hashFiles(\"...\")`。负向验证：把 `ci.yml` 复制到临时目录并把 `hashFiles('rust-toolchain.toml')` 改成双引号后重跑新探针 → 第 3 位变 `False`（见下方修订记录，非口头结论）。
  - **精度不降级**：本探针同时断言 `t.count("hashFiles(")==2`，故"两个 `hashFiles` 包裹 + 两个文件名精确匹配"都由探针本身覆盖；`check_ci_contract.check_ci_cache_key` 另在 9.1 做同口径的静态断言（两处互为独立证据，不互相替代）。**2026-11-16 实测**：`python3 -B scripts/check_ci_contract.py` → `[PASS] CI 缓存键含两个哈希 (check_ci_cache_key) :: hash_toolchain=True hash_lock=True`，`SUMMARY passed=7 failed=0 exit=0`。
  - 条款：spec §5.4.1-5a/-6a/-7a、§6.4.2/-5；design §2.1.3.5 步骤 1–4 + 工作流级设置表、§2.2.2.4
  - 边界：文件前 1/3（约 40 行）；**不得**在 CI 内硬编码 Rust 版本号（版本只能来自 `rust-toolchain.toml`）
  - 回滚：删除该文件

### 8.2 必过步骤 5–11（全部经 `just`）
- [ ] 依次添加：`just verify-self` → `just verify-deps` → `just check` → `just test` → `just verify-hygiene` → `just verify-placeholders` → `just verify-ci`
  - 每步只允许 `run: just <task>`，**禁止** `run: cargo clippy ...` 这类平行命令（spec §5.3.1-6a）
  - 验收：`python3 -B -c 'import pathlib;t=pathlib.Path(".github/workflows/ci.yml").read_text();print(t.count("run: just"),"cargo clippy" in t,"continue-on-error" in t,"|| true" in t)'` → `7 False False False`
  - 条款：spec §5.3.1-6a、§5.4.1-1a、§5.4.1-4a、§6.4.3/-6；design §2.1.3.5 步骤 5–11、§2.1.3.6.6
  - 边界：文件中段（约 30 行）；必过四步（fmt/clippy/nextest/deny）经 `check`/`test` 间接执行，**不改变其定义**
  - 回滚：保留 8.1，删除本段步骤

### 8.3 三项显式 skipped + 门禁摘要（步骤 12–15）
- [ ] 添加 `[skipped][T-09] 快照校验`（`if: ${{ false }}` + `run: echo "SKIPPED..."`，完整命令留在注释）、`[skipped][T-24] WASM 构建`（`trunk build --release`）、`[skipped][T-01] 桌面壳构建`（`cargo tauri build --no-bundle`）、`门禁摘要`（打印四步结论 + 五项校验结论 + 三项 skipped 清单 + 启用任务编号）
  - 验收：`python3 -B -c 'import pathlib;t=pathlib.Path(".github/workflows/ci.yml").read_text();print(t.count("skipped]"),"[skipped][T-09]" in t,"[skipped][T-24]" in t,"[skipped][T-01]" in t)'` → `3 True True True`
  - 条款：spec §5.4.1-2a/-3a/-8a、§6.4.3、§4.4-3；design §2.1.3.5 步骤 12–15、D-6/D-7、G-09
  - 边界：文件尾 1/3（约 35 行）；三项**必须存在且带任务编号**，缺一即判"伪绿"（spec §5.4.1-3）
  - 回滚：删除本段（AC-12 立即红）

---

## 9. CI 契约静态校验

**目标**：7 条文本级断言守住"触发范围、必过步骤、skipped 显式、无掩盖、缓存键、工具链锁定、无第二套命令"。
**组内依赖**：9.1 → 9.2。**组外前置**：任务 6（`justfile` 已存在，供 `check_no_duplicate_logic` 解析）、任务 8。
**组级验收**：`GATE(check_ci_contract)` → `SUMMARY passed=7 failed=0 exit=0`。

### 9.1 `scripts/check_ci_contract.py`：7 条断言
- [ ] 实现 `check_ci_trigger`、`check_ci_required_steps`（六个任务名至少出现）、`check_ci_skipped_steps`（三条 `[skipped][T-xx]`）、`check_ci_no_masking`（禁止字符串）、`check_ci_cache_key`（两个 `hashFiles`）、`check_toolchain_pin`（不出现硬编码 Rust 版本）、`check_no_duplicate_logic`（`justfile` 中 `verify-*` 体无 `cargo metadata`/`cargo tree`，且必须以 `python3 -B` 开头）
  - 验收：`GATE(check_ci_contract)` → `passed=7 failed=0 exit=0`；把必过步改成 `cargo clippy ...` 后重跑 → `check_no_duplicate_logic` 与 `check_ci_required_steps` 均红
  - 条款：spec §5.3.1-6a、§5.4.1-1a…-7a、§4.4-4、§6.4；design §2.1.3.5、§2.2.2.4 CT-4、§2.1.3.6.6
  - 边界：1 文件 / 130–170 行；**只读解析**，不执行工作流
  - 回滚：删除该文件 + `justfile` 的 `verify-ci`

### 9.2 `scripts/tests/test_ci_contract.py`：M-08 / M-09
- [ ] 创建测试：M-08（给必过步骤加 `continue-on-error: true` → `check_ci_no_masking` 红）、M-09（删除 `[skipped][T-24]` → `check_ci_skipped_steps` 红，消息含"skipped 步骤缺失：T-24"）
  - 用例命名 `test_m08_*`、`test_m09_*`
  - 验收：`UNIT -k test_ci_contract` → `OK`
  - 条款：spec §5.6.1-1a；design §2.5.2 M-08/M-09、§2.1.3.6.3
  - 边界：1 文件 / 100–140 行；只用标准库
  - 回滚：删除该文件

---

## 10. 仓库卫生与语言分层（G5）

**目标**：把"业务层仅 Rust、工具层仅 Python、不得出现 JS/TS/CSS/Swift/Kotlin"变成可判定的规则表，并给出 I-1…I-4 的计数证据。
**组内依赖**：10.1 → 10.2。**组外前置**：任务 2（9 个 `.rs`）、任务 4–9（16 个 `.py` 全部就位）。**本任务必须最后执行**，否则 I-2 会因测试文件未齐而红。
**组级验收**：`GATE(check_repo_hygiene)` → `SUMMARY passed=8 failed=0 exit=0`，证据含 `rust_sources=9 tool_sources=16 forbidden_hits=0`。

### 10.1 `scripts/check_repo_hygiene.py`：8 条断言 + L1–L5
- [ ] 实现：`check_file_whitelist`（按 `LANGUAGE_LAYER_RULES` 的**类型候选层 → 最长前缀**归层：①先按扩展名/清单基名筛出允许该类型的候选层，②再在候选层内按路径 **最长前缀**归层，③同长度时 L1/L2 优先于 L4；L1 源码仅 `.rs` + 清单 `Cargo.toml`、L2 源码仅 `.py` + 清单 `pyproject.toml`、L3 配置白名单、L4 仅覆盖"未被 L1–L3 更具体模式命中的 `*.md`"且只登记类型、L5 一律禁止并提示"属 T-02/T-12/T-34/T-24"）、`check_forbidden_artifacts`（`package.json`/`node_modules`/`.js`/`.ts`/`.tsx`/`.css`/`.swift`/`.kt`/`.sh` 计数各 0，集合与 spec §5.5.1-3 同构）、`check_cloud_keyword`（`createWorkBuddyCloud`、`/.cloud/llm/`、API Key 字段计数 0）、`check_abs_path`（`/Users/`、`/home/` 命中 0）、`check_crate_header`（入口含 `//!` 与"不做"）、`check_skeleton_size`（每入口 ≤15 行、业务关键字计数 0）、`check_script_stdlib_only`（AST 解析 import 与 `sys.stdlib_module_names` 比对）、`check_py_deps_empty`
  - **归层算法口径（v1.2 勘误）**：若只做"先最长前缀、再判类型"，`crates/sc-core/README.md` 会被归 L1 并判 `.md` 违规（G-21），`crates/*/Cargo.toml` 会被当作源码把 `rust_sources` 从 9 抬到 18。必须先按类型筛候选层（design v1.2 §2.1.3.6.2 的 ②→③ 步序）。
  - 必须打印 I-1…I-4：`rust_sources=9 suffixes=[.rs]`、`tool_sources=16 suffixes=[.py]`、`non_rust_sources=16 all_in=tool_layer`、`forbidden_hits=0`
  - 扫描根与排除目录严格按 A0-4（`SCAN_EXCLUDED_DIRS`）
  - 验收：`GATE(check_repo_hygiene)` → `passed=8 failed=0 exit=0`，证据四行如上述
  - 条款：spec §5.1.1-2a/-6a/-7a、§5.5.1-1a…-8a、§5.3.1-7a、§5.6.2 A10（**已同步**，I-1…I-4，第 559 行）；design §2.1.3.6.2 `LANGUAGE_LAYER_RULES` + I-1…I-4、§2.1.3.6.3、§2.1.3.6.4 P-2/P-6、A0-4
  - **已知实现偏差（后续开发阶段修复，不在本轮文档修订范围）**：`G-21` `scan.layer_of("crates/sc-core/README.md")` 当前返回 L1（未落实 L4 限定语）；`G-22` `FORBIDDEN_ARTIFACT_PATTERNS` 当前缺 `.sh`（I-4 与 spec §5.5.1-3 不同构）。本条验收以**修复后**行为为准，两条偏差的复验口径见 `design.md` §2.5.3 G-21/G-22。
  - 边界：1 文件 / 170–220 行；**分层必须是同一函数内的规则分支**，不得为每层新增检查名（否则 AC-10 证据行会膨胀，design §2.5.2 注）
  - 回滚：删除该文件 + `justfile` 的 `verify-hygiene`

### 10.2 `scripts/tests/test_repo_hygiene.py`：M-06/M-07/M-12…M-15 + I-1…I-4
- [ ] 创建测试：M-06（`crates/sc-core/src/x.ts` → L1 红）、M-07（`justfile` 写 `/Users/<name>` → `check_abs_path` 红）、M-12（`scripts/x.sh` → L2 红）、M-13（脚本加 `import requests` → `check_script_stdlib_only` 红，消息含行号）、M-14（`crates/sc-core/src/model.py` → L1 红）、M-15（`dependencies = ["pyyaml"]` → `check_py_deps_empty` 红）
  - 另加 L1–L5 各层正/负向各 1 例，以及 I-1…I-4 的计数断言
  - 用例命名 `test_m06_*`、`test_m07_*`、`test_m12_*`…`test_m15_*`
  - 验收：`UNIT -k test_repo_hygiene` → `OK`
  - 条款：spec §5.6.1-1a；design §2.5.2 M-06/M-07/M-12–M-15 及注（M-12/M-14 只让一个检查名变红）
  - 边界：1 文件 / 140–190 行；只用标准库（`unittest`、`tempfile`、`shutil`）
  - 回滚：删除该文件

---

## 11. 端到端验收与 mutation（G6）

**目标**：逐条产出 AC-01…AC-13 的**命令原文 + 退出码 + 计数**，并把 M-01…M-16 全部走完（自动轨 14 条、人工轨 2 条）。
**组内依赖**：11.1 → 11.2 → 11.3 → 11.4 → 11.5。**组外前置**：任务 1–10 全部完成。
**组级验收**：12 项 AC 的通过数 N 与失败清单同时可得；mutation 16 条全部有结论（含"未验证"结论）。

### 11.1 AC-01…AC-03：成员集合与可编译性
- [ ] 执行并记录：`MEMBERS`（期望 9 包）、`cargo check --workspace --all-targets`（期望 0）、`cargo check -p <crate>` ×9（期望 9 次均 0，逐条留摘要）
  - 条款：spec §5.6.2 A1/A2/A3、§4.2-2；design §2.5.1 AC-01/02/03
  - 边界：只读命令；证据为命令日志，**计数必须来自命令输出**
  - 失败处理：任一条非 0 → 回到任务 2/3 对应子任务

### 11.2 AC-04…AC-06：`sc-core` 纯度与 R3
- [ ] 执行并记录：`cargo tree -p sc-core`（`sc-*` 命中 0、`reqwest/tokio/tauri` 各 0）、`GATE(verify_deps)`（差集为空 + `CONTRACT_SHA256`）、`cargo tree -p sc-agent`（`sc-store` 命中 0）
  - 条款：spec §5.6.2 A4/A5/A6、§5.2.1-1a/-2a/-3a/-5a；design §2.5.1 AC-04/05/06
  - 边界：只读；AC-04 在空依赖树下存在"真空通过"，须与 M-11（11.5）配对解读（`G-07`）
  - 失败处理：回到 3.x 对应边或 5.1

### 11.3 AC-07…AC-09：门禁三步、真实计数、占位契约
- [ ] 执行并记录：`just check`（三步摘要、exit 0）、`just test`（含 `0 tests run` 真实计数、exit 0）、5 个占位命令（5 条 `exit=1` + 提示片段）
  - 条款：spec §5.6.2 A7/A8/A9、§5.3.1-2a/-3a/-4a/-5a、§4.2-3（禁止为凑数写空断言测试）；design §2.5.1 AC-07/08/09
  - 边界：`just`/`nextest`/`deny` 缺失 → 逐条记"未验证"（`G-02`/`G-03`/`G-04`），不得以底层命令替代
  - 失败处理：回到 6.1/6.3

### 11.4 AC-10…AC-13：卫生、红线词、CI 契约、校验器自证
- [ ] 执行并记录：`GATE(check_repo_hygiene)`（含 I-1…I-4 四行证据）、`GATE(check_ci_contract)`（六任务引用 + 3 skipped + 无 `continue-on-error`）、`just verify-self`（`Ran N tests ... OK` + 用例名清单）
  - 条款：spec §5.6.2 A10/A11/A12、§5.5.1-1a…-8a、§5.4.1-8a；design §2.5.1 AC-10/11/12/13、D-13（AC-13 不进 12 项分母）
  - 边界：AC-10/AC-11 的结论依赖 A0-4，**A0-4 已于 2026-11-16 确认**（扫描根排除 `docs/`、`.codeartsdoer/`、`.DS_Store` 等，见 G-14/G-20 闭合）。**spec 已同步**：§5.5.1-1/-2/-7/-8 与 §5.6.2 A10 均由 spec v1.2 应用，报告中直接写"设计口径与 spec 条款均已同步"，AC-10 证据引用 §5.5.1-7 / §5.6.2 A10 的 I-1…I-4 四行计数；**不得**再写"spec 条款未同步"。A0-4 确认后可记"规格口径下通过"。
  - 失败处理：AC-10 → 10.1；AC-12 → 8.3/9.1；AC-13 → 4.4/5.2/7.2/9.2/10.2

### 11.5 Mutation M-01…M-16 全量执行与结论
- [ ] 自动轨：`UNIT` 一条命令跑完 M-01…M-09、M-12…M-16（共 14 条），逐条记录"目标检查是否变红、是否只有它变红"
- [ ] 人工轨：M-10（把 fmt 挪到 clippy 之后并注入格式错误 → `just check` 停在 fmt）、M-11（`sc-core` 临时引入 `tokio` → `check_leaf_purity` + `check_external_deps` + `cargo deny` 三项红；需联网，离线记"未验证"）
  - 验收矩阵（逐行填结论，不得留空）：

    | # | 制造的错误 | 期望变红的检查 | 轨 | 结论 |
    | --- | --- | --- | --- | --- |
    | M-01 | 新增 `crates/sc-extra` 并入 members | `check_member_set`（`期望 9，实际 10`） | 自动 | — |
    | M-02 | `sc-core` → `sc-parser` | `check_leaf_purity` + `check_edge_set` | 自动 | — |
    | M-03 | `sc-agent` → `sc-store` | `check_agent_no_store` + `check_edge_set` | 自动 | — |
    | M-04 | 删 `sc-ingest`→`sc-core` 声明 | `check_edge_set`（缺边方向） | 自动 | — |
    | M-05 | `just dev` 改 `exit 0` | `check_placeholder_contract` | 自动 | — |
    | M-06 | `crates/sc-core/src/x.ts` | `check_file_whitelist`（L1） | 自动 | — |
    | M-07 | `justfile` 写绝对路径 | `check_abs_path` | 自动 | — |
    | M-08 | 必过步骤加 `continue-on-error: true` | `check_ci_no_masking` | 自动 | — |
    | M-09 | 删 `[skipped][T-24]` | `check_ci_skipped_steps` | 自动 | — |
    | M-10 | fmt 顺序打乱 + 格式错误 | `just check` 停在 fmt | 人工 | — |
    | M-11 | `sc-core` 引入 `tokio` | `check_leaf_purity` + `check_external_deps` + `cargo deny` | 人工 | — |
    | M-12 | `scripts/x.sh` | `check_file_whitelist`（L2） | 自动 | — |
    | M-13 | 脚本 `import requests` | `check_script_stdlib_only` | 自动 | — |
    | M-14 | `crates/sc-core/src/model.py` | `check_file_whitelist`（L1） | 自动 | — |
    | M-15 | `dependencies = ["pyyaml"]` | `check_py_deps_empty` | 自动 | — |
    | M-16 | `EXPECTED_MEMBER_COUNT` 改 10 | `verify-self`（`test_m16`） | 自动 | — |

  - 条款：spec §5.6.1-1a/-2a；design §2.5.2 全表 + v1.1 变化注、`G-07`/`G-19`
  - 边界：自动轨必须在临时副本上执行，**不得污染真实仓库**；单条 mutation 若让 3 个以上检查同时红，视为断言边界缺陷，须回到对应任务修正
  - 失败处理：自动轨用例红 → 回到 5.2/7.2/9.2/10.2；人工轨异常 → 记录为缺陷，不改阈值

---

## 12. 交付收尾（G7）

**目标**：把 12 项 AC 的通过数落成进度、把未达成项落成缺口清单、把证据整理成可复现的证据包。
**组内依赖**：12.1 → 12.2 → 12.3。**组外前置**：任务 11。**硬前置**：§0 的原待裁决项（A0-1…A0-4、D-12、S-07）已于 2026-11-16 全部解除（A0 已确认、D-12 已接受、S-07 已裁决不计入）；**12.2 仍须满足 N=12 才能写"完成"，N<12 只写"进行中"**。

### 12.1 覆盖缺口登记（G-01…G-22 逐条落到本轮结论）
- [ ] 按 `design.md` §2.5.3 的 **22 条缺口（G-01…G-22）**，逐条写"本轮结论"：`已实现` / `未验证` / `结构性缺口` / `决策依赖` / `实现偏差`，并附证据（如 `G-02`：`which just` 输出；`G-15`：`python3 --version` 实测行）
  - **v1.2 新增三条的结论占位（必须单独成行，不得并入前 19 条）**：`G-20` = 结构性 / 已闭合（`.DS_Store` 不在 L3 允许集合，A0-4 已于 2026-11-16 确认为"扫描期排除" → 结论"决策依赖已解除"）；`G-21` = **实现偏差**（`layer_of` 未落实 L4 限定语，`crates/*/README.md` 被归 L1 → 预期结论"未修复，待开发阶段"）；`G-22` = **实现偏差**（`FORBIDDEN_ARTIFACT_PATTERNS` 缺 `.sh`，I-4 与 spec §5.5.1-3 不同构 → 预期结论"未修复，待开发阶段"）
  - 必须如实列出、不做修饰性总结（含 `G-07` 空树真空通过、`G-17` 校验器 2.7 倍规模、`G-18` 未在 3.11 实测、`G-20` 已随 A0-4 确认闭合、`G-21`/`G-22` 实现偏差）
  - 条款：spec §5.6.1-3a（未达成项必须显式列出）、§5.6.4-1/-2；design §2.5.3
  - 边界：只新增文档内容，不改 `docs/` 七件套
  - 回滚：删除本次新增段落

### 12.2 `docs/todo.md` 的 T-06 状态与进度
- [ ] 仅改 `docs/todo.md` 的 T-06 行（状态 + 进度条）与 §0 快照的必要字段；进度 = `floor(N/12×100)%`（N = AC-01…AC-12 通过数），AC-13 不计入分母（D-13）
  - 验收：`python3 -B -c 'import pathlib,re;t=pathlib.Path("docs/todo.md").read_text();l=[x for x in t.splitlines() if "| T-06 |" in x];print(l)'` → 打印该行；diff 范围仅该行 + §0 快照
  - 条款：spec §5.7.1-1a/-2a/-3a、§5.6.1-4a；design §2.5.1 通过定义、D-13、`G-11`
  - 边界：**1 个文件、≤4 行改动**；**不得**在 N<12 时标"完成"（spec §5.7.3-1）
  - 回滚：还原该行（仓库非 git，需先用改前副本）
  - 阻塞（已解除）：§0 的 A0-1…A0-4 / D-12 / S-07 已于 2026-11-16 全部裁决（A0 已确认、D-12 已接受、S-07 不计入），**裁决不再构成阻塞**；但**通过定义仍为硬约束**：仅当 N=12 时方可标"完成"，**N<12 不得标完成**（spec §5.7.3-1）。S-07 = 是否增列 A13 `verify-self`，已裁决为"不计入"，分母保持 12。

### 12.3 验收证据包
- [ ] 整理证据包：每条 AC 一行（命令原文、真实退出码、关键计数片段）；附 `CONTRACT_SHA256`、三行版本证据（`rustc`/`cargo`/`python3`）、`verify-self` 的 `Ran N tests` 真值、mutation 16 行结论、缺口 **22 条（G-01…G-22）**结论
  - 验收：证据包内每条命令可被原样复制执行；任何"通过"结论都能在证据里找到对应退出码 0 与计数字段（spec §5.6.4-3：证据与结论不一致即判验收缺陷）
  - 条款：spec §5.6.1-1a/-2a、§5.6.2 全表、§1.3 O-5（验收证据包）；design §2.5.1 全表、§2.1.3.6.5 输出契约
  - 边界：不新增工程源码；证据包落点由人指定（本清单不创建 `README.md` 或额外文档文件）
  - 回滚：删除本次新增段落
  - **规格入仓位置（2026-11-16，S1 执行）**：`docs/specs/workspace_skeleton/` 为 CI 权威副本（`verify_deps.py` 的 `SPEC_RELATIVE` 指向此处）；`.codeartsdoer/specs/workspace_skeleton/` 为本地工作副本，两份内容必须逐字节一致，修订后须 `cp` 同步并以 `shasum -a 256` 复核。
  - **扫描排除项补充（2026-11-16，A0-4 同类扩展）**：`.arts/`（IDE 工具产物）与 `.codeartsdoer/` 同属工具目录，已在 `SCAN_EXCLUDED_DIRS` 与 `.gitignore` 中排除，避免把 `.arts/settings.json` 判为未归层。

---

## 3. 交付边界（与本清单的自我约束）

1. **本清单只产出 `tasks.md`，不创建任何工程源码**；`Cargo.toml`、`crates/`、`scripts/`、`justfile`、`.github/` 全部由执行阶段按本清单创建。
2. **不修改 `docs/` 七件套**（唯一例外：12.2 的 T-06 行与 §0 快照字段，且限 ≤4 行）。
3. **本清单不编辑 `spec.md`**：§0.5 的 5 个编辑点（S-01 / S-01b-N1 / S-02 / S-04-N2 / S-06）**已由 `spec-requirement-agent` 于 v1.2 应用**，本文只保留补丁原文作留痕与回退依据；S-03/S-05/S-08/S-09/S-10 亦已于 v1.2 应用，**S-07（是否增列 A13）已于 2026-11-16 裁决为"不计入"（分母保持 12）**，本清单只登记其回退影响。
4. **不实现任何 F1–F9 业务能力**：骨架期各 crate 内出现业务结构体、业务函数、外部调用即判范围越界（spec §5.1.1-6、§6.2-3）。
5. **不新增第 10 个 crate、不新增外部依赖**：任何涉及这两项的动作须先问（spec §1.4-6、§5.2.1-7、agent.md §5.3）。