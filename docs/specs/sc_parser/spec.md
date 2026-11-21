# 需求规格 · sc-parser 网页正文抽取首个切片（T-09）

> 版本：v1.0 ｜ 2026-11-19 ｜ 状态：**待用户确认** ｜ EARS 条款：**71 条**（`SC3-E-01…SC3-E-71`，连续编号；类型分布见附录 A）
> 特性锚点：**F2**（内容提纯与解析：正文抽取、广告导航剥离）；承接 **F1** 四入口采集后的统一解析；对应 `docs/todo.md` 第 59 行的 **T-09**，crate 为 `sc-parser`
> 回归锚点：**RT-01**（`fixtures/web/` 下 10 个不同站点页面 → 正文召回 ≥ 95%、导航/推荐/评论区残留 ≤ 5%、标题与作者非空；快照比对 + 人工抽检）
> 关联：`docs/project-overview.md` §5 F1/F2、§8 硬约束 3/4/5、§10 溯源矩阵 · `docs/architecture.md` §2 A6、§4.1、§5、§8 · `docs/development.md` §1.2、§2、§3.1、§4.1–§4.5、§6、§7（RT-01）· `docs/agent.md` §2/§5.3
> 上游规格：`docs/specs/workspace_skeleton/spec.md` v1.2（44 条基线 + N1/N2）· `docs/specs/sc_core_domain/spec.md` v1.1（54 条）· `docs/specs/sc_store/spec.md` v1.0（56 条）

> **隔离声明（硬约束）**
> 1. 本规格使用**独立编号空间**：EARS 条款 `SC3-E-01…SC3-E-71`、验收项 `SC3-A1…SC3-A16`、待确认项 `Q-1…Q-13`、跨规格约束 `C-1…C-12`、缺口 `G-1…G-8`。**不复用也不改写** T-06 的 `A1–A12`/44 条基线/`N1/N2`/`S-01…S-10`，T-07 的 `SC-E-*`/`SC-A*`/`Q-*`/`C-*`，T-08 的 `SC2-E-*`/`SC2-A*`/`Q-*`/`C-*`。
> 2. 本规格**不得改动** `docs/specs/workspace_skeleton/`、`docs/specs/sc_core_domain/`、`docs/specs/sc_store/` 与 `.codeartsdoer/specs/` 下同名三个目录的任何文件。落盘前基线（sha256，2026-11-19 实测）：
>    - `workspace_skeleton/spec.md = 49815440d92b5893d70785d33faada6ff9c81c83e36c0a6a600494c2d7aea4d8`、`design.md = bbc4cedccab81045b05b325c17dd008a523ce2bd98096c7b69d9cc883ec2e570`、`tasks.md = db014f42a5c37b380a90c1342c2252ab730b81c5ad34aceb1cdbb1b47cc8bda6`；
>    - `sc_core_domain/spec.md = 3b1ba9716eb29bce26a3f24c723e36288b8a9eaf60a0b670feaa2b795ac03603`、`design.md = 63404abf5e59b973125e8f153dedd9e00cfd457bf76a15d064fa036f89a847de`、`tasks.md = 687421b3a8f07bb4a1c77d8febc59507f9e4f2e4a13d7f5bed22efe8be54434d`、`report.md = bceb42951060471a971f03f5e9dd4f4a15975c7a2cc7759e08e3c6f475d3e2b3`；
>    - `sc_store/spec.md = 5a10b4f6efe9781b4e60103b18710e3bc99c54e3d5ae73e12dfa02aefa33fe64`、`design.md = a0b1f3c510f8eea8689a7f2ac7d013defb1bfc6886cca191c300e02236503b39`、`tasks.md = e755fc0a0af871525b0be36f489875a946383d39a4d666e51b2721933bb8bb0f`、`report.md = c4d50b7ad6c841ab1a90d0b73f996512213b149e325180e71bbd6b7e59c57db2`。
>    前序三个目录的 `spec/design/tasks` 在 `docs/specs/` 与 `.codeartsdoer/specs/` 两侧 `cmp` 结果均为一致；`report.md` 无镜像。
> 3. 本规格**只描述"做什么"**，不创建、不修改任何工程源码；不修改 `Cargo.toml` / `Cargo.lock`；实现归后续编码阶段。
> 4. 本规格**不假设**已有 `fixtures/`、不假设已有 HTML 解析库、不假设可联网。`fixtures/` 当前**不存在**（`ls fixtures` → No such file or directory，0 文件），RT-01 的样例集必须在实现阶段自建（见 §5.7.2 与 Q-5）。
> 5. 本规格**不默认引入任何第三方 crate**。HTML 解析 crate 是否引入、选哪个、版本、许可证、传递依赖，统一列为**最高优先级裁决项 Q-1**；裁决前不得写入 `Cargo.toml`。

> **起始状态（2026-11-19 实测，以此为准）**
> - `crates/sc-parser/src/lib.rs` 为 **3 行** `//!` 职责注释；`crates/sc-parser/Cargo.toml` 仅一条依赖 `sc-core = { workspace = true }`，**零外部依赖**；
> - 全仓 **41 个 `.rs`**；`Cargo.lock` 为 **11 个包**（9 个 workspace 成员 + `redb 2.6.4` + `libc 0.2.191`）；`scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 为 **2 条**（`redb` / `libc`，`owner_task=T-08`），即当前 `external=2 whitelisted=2 unlisted=0 stale=0`；
> - `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES = 9 成员 − {sc-core}`，**仍包含 `sc-parser`**：入口 `src/lib.rs` 受 `ENTRY_MAX_LINES=15` 与业务关键字（`struct `/`enum `/`impl `/`trait `/`use `/`const `/`static `）限制；
> - T-06 状态 75%（AC-07/08/09 待 CI）；T-07 状态 93%（13/14 项已验证，SC-A12 待 CI）；T-08 状态 50%（本机 7/14 项 SC2-A 通过，7 项仅 CI 可验，8.5 回滚演练未执行）；
> - 本机 `cargo test` 因 `/dev/null` 权限链接失败 **exit 101**；缺 `just` / `cargo-nextest` / `cargo-deny`；沙箱无外网（crates.io 不可解析）；CI 第 7 步 `cargo-deny@0.21.0` 结果**未取得**。
>
> 范围：只覆盖 **HTML 字节 → 结构化文本** 的正文抽取切片（含区域剥离、元数据、编码与空白、置信度与失败口径、RT-01 验收口径）。**不含** PDF/DOCX/Markdown/图片（T-10/T-13）、不含知识点抽取（T-15）、不含落库（T-08）、不含 Agent 编排（T-20）、不含 `sc-cli parse` 子命令（Q-11）。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把网页原始 HTML 字节转换为可回溯的正文文本结构，并剔除导航、页脚、侧栏、评论、广告与登录墙干扰。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 原始 HTML 字节 | `sc-ingest`（本地接收）/ `apps/extension` 投递 / `sc-cli` / 测试 fixture | `POST /ingest` 的 `html` 字段原始字节，未经转码、未经清洗，上限 8 MiB |
| I-2 | 来源 URL | 同上 | 仅作元数据与输出回填；可为空；**不**用于抓取、不用于站点分支 |
| I-3 | 内容类型声明 | 同上 | `Content-Type` 的 `charset` 片段或 `<meta charset>`；仅用于一致性告警，不用于猜测编码 |
| I-4 | 抽取选项 | `sc-tools` / `sc-cli` / 测试 | 上限、阈值、是否保留表格/图片替代文本/脚注；默认值见 §6.5 |
| I-5 | 金标期望 | `fixtures/web/expected/*.json`（实现阶段自建） | 每页的标题/作者/时间、`must_include`、`must_exclude`、块序列摘要 |
| I-6 | 调用方日志端口（可选） | `sc-tools` / `sc-agent` | 由调用方注入的观察者；本组件不自带日志框架（C-3） |

> 本组件**没有**用户直接操作入口、定时任务、消息订阅；它是同步 CPU 组件，由上层放到 `spawn_blocking`（`development.md` §4.2）。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 正文块序列 | `sc-tools`（`source_parse`）/ `sc-cli` / 测试 | `Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow` 七类块，稳定顺序 |
| O-2 | 正文纯文本 | 同上 / 快照 | 块序列的线性渲染，块间单个换行，块内保留软换行 |
| O-3 | 元数据 | 同上 / `sc-core::Source` 字段映射 | `title`、`byline`、`published_at`、`language`，均可空（标题除外） |
| O-4 | 置信度 | 上层判定与人工抽检 | 0..100 整数，含特征与权重来源 |
| O-5 | 失败原因 | 上层错误映射 | 8 个稳定失败码 `parse.*` + 可选 detail |
| O-6 | 统计与告警 | 报告 / 人工抽检 | `stats` 十项 + `warnings` 列表（编码、未知实体、截断、高链接密度等） |

## 1.4 职责边界

**本组件负责：**

1. **HTML → 文本结构的唯一入口**：字节解码、容错解析、区域识别、块序列化、元数据抽取、置信度与失败码。
2. **区域剥离口径**：导航、页脚、侧栏、评论、广告、登录墙、重复同构块的识别与剥离，结果可解释（`reason` + 路径摘要）。
3. **编码与空白契约**：UTF-8 严格校验、BOM/换行归一、实体解码、`p`/`br` 分段、`pre`/`code` 保留边界。
4. **资源上限与恶意输入防护**：字节、节点、深度、属性、输出长度上限，显式栈遍历，禁止 panic。

**本组件不做以下事项：**

1. **不做知识点抽取**：不调用模型、不构造 prompt、不产出 `Kp`；F3 归 `sc-tools` + `sc-agent`。
2. **不做持久化**：不写文件、不写数据库、不缓存；原始 HTML 是否落盘由 A1/A3 的 `storage.put` 决定（`architecture.md` §4.1），**本组件永不落盘**。
3. **不联网**：不做 DNS、不建连接、不跟随重定向、不抓取外链、不加载图片；URL 只作元数据。
4. **不生成领域实体**：不生成 ULID、不构造 `sc-core::Source`/`Kp`；只提供字段映射（SC3-E-67）。
5. **不做 PDF/DOCX/MD/图片**：T-10 与 T-13 负责；本切片只处理 `text/html`。
6. **不做语言识别**：只透传 `<html lang>`，缺失写 `und`。
7. **不做站点适配**：无域名清单、无 selector 白名单、无"某站点专用分支"；冲突项见 C-6。
8. **不自带日志/错误框架**：零外部依赖口径下不自引 `tracing`/`thiserror`，改用调用方端口与手写 `Display`（C-3）。

> 边界判定口径：凡是"需要触碰 crate 之外的世界（网络、文件、数据库、模型、时钟）"的行为，一律不属于本切片。

---

# 2. 领域术语

**正文（body text）**
: 页面中承载主要阅读内容的连续文本块序列，不含导航、页脚、侧栏、评论、广告与登录提示。

**正文块（block）**
: 正文的最小结构单位，具有封闭类型（`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow`）与归一化文本。

**候选容器（candidate container）**
: 参与正文评分的块级元素；每个候选按文本密度、链接密度、标点密度、块级子节点数、语义权重五项特征合成得分。

**剥离区域（stripped region）**
: 被判定为非正文并从输出中移除的子树；必须记录 `reason` 与元素路径摘要。

**链接密度（link density）**
: 某容器内 `<a>` 文本字符数占该容器全部文本字符数的比例，取值 0–100。

**文本密度（text density）**
: 某容器内非链接、非空白文本字符数占该容器字节规模的比例，用于区分正文与导航。

**置信度（confidence）**
: 0–100 的整数，表示"输出正文即页面主要内容"的可信程度；由登记特征加权得出，不依赖随机数与外部服务。

**登录墙（login wall）**
: 页面只展示正文片段并要求登录/注册/订阅后才能阅读全文的形态；本规格要求判定为失败，不得把片片段当成功正文。

**软换行（soft break）**
: `<br>` 在块内产生的单个 `\n`，不拆分新块。

**金标（golden）**
: 与 fixture 一一对应的期望文件，记录元数据、`must_include`、`must_exclude` 与块序列摘要；用于替代第三方快照库（C-4）。

**召回率（recall）**
: 金标 `must_include` 片段在输出正文中被命中的比例；RT-01 的主口径。

**残留率（residue ratio）**
: 金标 `must_exclude` 片段在输出正文中残留的字符数占输出正文字符数的比例；RT-01 的主口径。

**站点硬编码（site hard-coding）**
: 任何以域名、站点名、URL 路径前缀为条件的解析分支或清单；本规格**禁止**（SC3-E-34/70）。

---

# 3. 角色与边界

## 3.1 核心角色

调用方 crate：`sc-ingest`（接收后入队触发解析）、`sc-tools`（`source_parse` 工具）、`sc-cli`（无头调试）、测试与评审者（RT-01 执行与人工抽检）。本组件没有终端用户界面，所有交互都在进程内。

测试/评审者：维护 `fixtures/web/` 与金标文件、执行 RT-01、核对召回/残留计数、签署 `REVIEW.md`。

## 3.2 外部系统

| 系统 | 交互内容 |
| --- | --- |
| 本地文件系统（只读） | 测试期读取 `fixtures/web/*.html` 与 `expected/*.json`；**不写**任何文件（SC3-E-06/66） |
| 无网络系统 | 不访问 DNS、HTTP、代理、模型网关、云服务；`sc-parser` 的依赖树不得出现网络库（SC3-E-09） |

> 说明：`sc-parser` 是 A6 解析层中"纯函数"的部分，唯一与外部接触的是"调用方传入的字节"和"测试期只读的 fixture"。因此上下文图只有调用方与只读文件系统两类外部节点。

## 3.3 交互上下文

```plantuml
@startuml
skinparam componentStyle rectangle
actor "测试/评审者" as T
component "sc-ingest\n(本地接收)" as ING
component "sc-tools\nsource_parse" as TOOL
component "sc-cli\n(无头调试)" as CLI
component "sc-parser\nA6 网页正文抽取" as P
database "fixtures/web\n(只读金标)" as FX
cloud "无网络/无模型/无存储" as NONE

T --> FX : 维护页面与 expected/*.json
T --> P : 执行 RT-01 / 人工抽检
ING --> P : html_bytes + url + content_type
TOOL --> P : ParseRequest + ParseOptions
CLI --> P : 本地文件字节（只读）
P --> TOOL : ParseOutcome\n(blocks / text / metadata / confidence / failure)
P ..> FX : 测试期只读
P -[hidden]-> NONE
@enduml
```

---

# 4. DFX 约束

> 本章 10 条均为 EARS 条款（`SC3-E-01…SC3-E-10`），验收落点见 §5.7。性能与资源数值为预算值，若实现期确认不可达，必须按 SC3-E-02 记录实测并申请修订，不得把测试改成"只打印不断言"。

## 4.1 性能

1. **处理时延预算（SC3-E-01）**：The sc-parser shall 在 release 构建、8 核 / 16 GB 参考机上，对 1 MiB UTF-8 新闻类页面把单页解析时延控制在 p95 ≤ 200 ms、p99 ≤ 400 ms；10 个 RT-01 fixture 串行全量 ≤ 1.5 s；峰值内存 ≤ 12 × 输入字节 + 4 MiB。
   a. 验收条件：`SC3-A13` → 重复 200 次取 p95/p99，打印 `p95_ms`、`p99_ms`、`batch10_ms`、`peak_mem_mb` 四个实测值；任一项超预算即判该项不通过。
2. **超限如实登记（SC3-E-02）**：If 任一时延或内存指标超过 SC3-E-01 的预算，then 验收报告 shall 记录实测值、样本量、构建 profile、是否含 fixture 文件 IO，并把该项判为"未通过"，不得写"接近预算"或"基本满足"。
   a. 验收条件：`SC3-A13` → 报告含 `实测` 与 `budget` 两列；缺任一列即判失败。

## 4.2 可靠性

3. **确定性（SC3-E-03）**：While 输入字节、`url`、`content_type` 与 `options` 完全相同，the sc-parser shall 产生逐字节相同的 `blocks`、`text`、`metadata`、`confidence`、`warnings` 与 `stats`，不得依赖哈希容器迭代顺序、随机数、系统时钟或线程调度。
   a. 验收条件：`SC3-A12` → 同一输入重复 100 次，输出序列的 `sha256` 单一，且 `reason` 顺序稳定。
4. **有界资源（SC3-E-04）**：The sc-parser shall 在输入字节 ≤ `max_input_bytes`、DOM 节点 ≤ `max_nodes`（默认 200,000）、深度 ≤ `max_depth`（默认 256）时正常返回，不得因资源耗尽 panic、abort 或触发 OOM。
   a. 验收条件：`SC3-A14` → 1000 个确定性变异输入（含深嵌套、属性膨胀、重复标签、未闭合标签、NUL 字节）执行后 `panic_count=0`、`abort_count=0`。
5. **不 panic 的失败面（SC3-E-10）**：The sc-parser shall 把全部错误路径表达为 `ParseOutcome::Err(ParseFailure)`，不得使用 `unwrap()`、`expect()`、索引越界、整数除法或 `as` 截断导致 panic（测试模块内的断言除外）。
   a. 验收条件：`SC3-A6` → `grep` 检索 `unwrap()`/`expect(`/`panic!`/`unreachable!`/`unimplemented!` 在 `crates/sc-parser/src`（去 `#[cfg(test)]` 段）命中数为 0；`SC3-A14` 变异语料 `panic_count=0`。

## 4.3 安全性

6. **日志最小暴露（SC3-E-05）**：The sc-parser shall 在错误 `Display`、`warnings[].detail` 与调用方日志端口中把正文、URL、标题等用户内容截断到不超过 32 个 Unicode 字符并追加 `…`，且不得输出正文全文、prompt 或原始 HTML 片段。
   a. 验收条件：`SC3-A6` → 500 字符输入触发失败时，`detail` 内该内容片段长度 ≤ 33 字符；`prompt`/`api_key`/`token` 关键字命中 0。
7. **原始 HTML 不落盘（SC3-E-06）**：The sc-parser shall 不把原始 HTML 字节、DOM 快照或中间文本写入任何文件、临时目录、日志或环境变量；`options.store_raw` 固定为 `false` 且不可由调用方置真。
   a. 验收条件：`SC3-A6` → `crates/sc-parser/src` 中 `std::fs::write`/`File::create`/`OpenOptions`/`create_dir`/`tempfile` 命中数为 0；执行解析后工作目录与 `CARGO_TARGET_DIR` 无新增文件。
8. **零网络与零执行面（SC3-E-09）**：The sc-parser shall 不包含 `std::net`、`reqwest`、`hyper`、`ureq`、`TcpStream`、`socket`、`http://`、`https://` 字面量，不执行脚本、不解析外部实体（XXE）、不加载远程资源、不跟随 `meta refresh` 或 `iframe`。
   a. 验收条件：`SC3-A6` → 上述关键字与协议字面量在 `crates/sc-parser/src` 命中数为 0；`cargo tree -p sc-parser` 中网络库命中 0（`SC3-A4`）。

## 4.4 可维护性

9. **公共 API 契约文档（SC3-E-07）**：The sc-parser shall 为每个公共类型、公共常量、公共入口提供 `///` 文档注释，并显式写明"是否有副作用、是否幂等、失败时是否已产生部分输出、是否持有全局状态"。
   a. 验收条件：`SC3-A7` → `cargo clippy -p sc-parser --all-targets -- -D warnings` 退出码 0；启用 `#![deny(missing_docs)]` 后无告警。

## 4.5 兼容性

10. **契约版本与向前兼容（SC3-E-08）**：Where `ParseOptions` 或输出结构新增字段，the sc-parser shall 以 `contract_version` 常量标识（初始 `1`），新增字段必须可选且有默认值；删除或改义字段必须提升主版本并在规格中登记，不得静默改变既有字段语义。
   a. 验收条件：`SC3-A16` → 规格 §6 的字段表与实现期 `contract_version` 一致；检索 `contract_version` 常量存在且为 `1`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。每条规则后的 `SC3-Ax` 为验收落点。本章所有规则均为**业务口径**，不含实现算法与库选型。

## 5.1 输入契约与编码

### 5.1.1 业务规则

1. **请求字段完备（SC3-E-11）**：The sc-parser shall 接受且仅接受 `ParseRequest { html_bytes, url, content_type, options }` 四个字段，其中 `html_bytes` 与 `options` 必填、`url` 与 `content_type` 可空；`options` 未提供时按 §6.5 默认值填充。
   a. 验收条件：`SC3-A3` → 缺 `html_bytes` 在类型层不可构造；`options=Default` 与显式传入默认值输出一致（`sha256` 相同）。
2. **URL 仅作元数据（SC3-E-12）**：The sc-parser shall 只把 `url` 用于输出回填与相对链接的文本化，不发起 DNS 解析、TCP 连接、重定向跟随、代理访问或文件读取。
   a. 验收条件：`SC3-A6` → 网络关键字命中 0；同一字节在 `url=持续不存在域名` 与 `url=None` 下 `blocks` 逐字节相同（`SC3-A9` 计数行）。
3. **空输入（SC3-E-13）**：If `html_bytes` 长度为 0 或只含 ASCII 空白字符（空格、`\t`、`\r`、`\n`），then the sc-parser shall 返回 `parse.empty_input`。
   a. 验收条件：`SC3-A11` → 0 字节、`"   \t\n"`、BOM-only 三种输入均返回 `empty_input`，`blocks` 为空。
4. **非 HTML（SC3-E-14）**：If 输入前 4,096 字节内既不含 `<` 起始标签，也不含 `doctype`、`html`、`head`、`body`、`meta` 任一特征，then 返回 `parse.not_html`。
   a. 验收条件：`SC3-A11` → 纯 JSON、纯 Markdown、纯文本各 1 份 → `not_html`；含 `<html` 的最小文档 → 不返回 `not_html`。
5. **UTF-8 严格校验（SC3-E-15）**：If 字节序列不是合法 UTF-8（含孤立续字节、截断多字节、超长编码、代理区码点），then 返回 `parse.invalid_encoding`，且输出中不得出现由替换字符构成的正文。
   a. 验收条件：`SC3-A11` → GBK 字节页（无 UTF-8 声明）与手工构造的非法序列均返回 `invalid_encoding`；`text` 为空。
6. **BOM 与换行归一（SC3-E-16）**：When 输入以 UTF-8 BOM（`EF BB BF`）开头或含 `\r\n` / `\r`，the sc-parser shall 先去除 BOM、把换行统一为 `\n`，再进入解析；归一不影响字符计数口径（按 Unicode 码点计）。
   a. 验收条件：`SC3-A11` → 带 BOM 与不带 BOM 的同一文档输出 `sha256` 相同；CRLF 与 LF 两版输出 `sha256` 相同。
7. **输入上限（SC3-E-17）**：If `html_bytes` 长度超过 `max_input_bytes`（默认 8,388,608），then 返回 `parse.too_large`（`detail=input_bytes`），且不得先完整解码再判断。
   a. 验收条件：`SC3-A11` → 8 MiB 恰好通过、8 MiB + 1 字节返回 `too_large`；9 MiB 输入的处理时延 ≤ 20 ms（不进入树构建）。
8. **charset 声明冲突（SC3-E-18）**：Where `content_type` 的 `charset` 或 `<meta charset>` 声明与字节的实际 UTF-8 校验结果不一致，the sc-parser shall 以字节校验结果为准并追加 `encoding_declaration_mismatch` warning，不按声明猜测编码、不引入编码探测表。
   a. 验收条件：`SC3-A11` → 合法 UTF-8 字节 + `charset=gbk` 声明 → 解析成功且 `warnings` 含该告警；非 UTF-8 字节 + `charset=utf-8` 声明 → `invalid_encoding`。
9. **解析语义不受来源影响（SC3-E-19）**：When 同一份字节以不同 `content_type`、文件名、`url` 传入，the sc-parser shall 产生除 `metadata.sources` 回填外逐字节相同的 `blocks`、`text`、`confidence`。
   a. 验收条件：`SC3-A9` → 三种来源组合的 `blocks` `sha256` 相同，`source_variance=0`。
10. **未知或越界选项拒绝（SC3-E-20）**：Where 调用方传入未登记选项或越界值（如 `min_confidence=101`、`max_nodes=0`、`link_density_threshold=-1`），the sc-parser shall 返回 `parse.invalid_option`（`detail=选项名`），不静默夹取到合法范围。
    a. 验收条件：`SC3-A3` → 每类越界值各 1 例 → `invalid_option`，`detail` 与选项名相等。

### 5.1.2 交互流程

```plantuml
@startuml
participant "调用方\n(sc-ingest / sc-tools)" as C
participant "sc-parser" as P
participant "只读 fixture" as F

C -> P : ParseRequest(html_bytes, url, content_type, options)
P -> P : 选项校验（越界即 invalid_option）
P -> P : 长度判定（> 8 MiB 即 too_large）
P -> P : 去 BOM + 换行归一
P -> P : UTF-8 严格校验
alt 非法 UTF-8
  P --> C : Err(invalid_encoding)
else 合法
  P -> P : HTML 特征判定 / 树构建
  P -> P : 区域剥离 + 块序列化 + 元数据 + 置信度
  P --> C : Ok(ParseDocument) 或 Err(8 码之一)
end
P ..> F : 仅测试期读取金标
@enduml
```

### 5.1.3 异常场景

1. **超长输入**
   a. 触发条件：`html_bytes` > 8 MiB。
   b. 系统行为：在解码前返回，不分配与输入等量的 DOM。
   c. 用户感知：`parse.too_large`，`detail=input_bytes`。
2. **编码声明说谎**
   a. 触发条件：`charset=gbk` 但字节为合法 UTF-8。
   b. 系统行为：按 UTF-8 解析，记 `encoding_declaration_mismatch`。
   c. 用户感知：成功结果 + 1 条 warning，不出现乱码。
3. **选项越界**
   a. 触发条件：`min_confidence=101`。
   b. 系统行为：不夹取、不继续解析。
   c. 用户感知：`parse.invalid_option`，`detail=min_confidence`。

## 5.2 元数据抽取

### 5.2.1 业务规则

1. **标题候选投票（SC3-E-21）**：When 提取标题，the sc-parser shall 依次评估 `og:title`、`<title>`、首个 `h1`、`article h1` 四个候选，按"显式元数据 > 唯一 `h1` > `title`"的固定优先级取值，并剥离尾部站点名后缀（分隔符 `|`、`-`、`—`、`–`、`·`、`_` 之一，后缀 ≤ 30 字符），不得内置站点名清单。
   a. 验收条件：`SC3-A10` → 10 个 RT-01 fixture 的标题与金标归一后相等（`title_match=10/10`）；构造"标题含两个分隔符"用例 → 只剥离最后一个合格后缀。
2. **标题缺失（SC3-E-22）**：If 全部标题候选去除空白后为空，then 返回 `parse.title_missing`，不得返回空标题的成功结果。
   a. 验收条件：`SC3-A11` → 无 `title`/`h1`/`og:title` 的页面 → `title_missing`。
3. **作者提取（SC3-E-23）**：When 提取作者，the sc-parser shall 依次读取 `meta[name=author]`、`meta[property=article:author]`、`[rel=author]`、`[itemprop=author]`、`[class*=author]`/`[class*=byline]` 的可见文本，并执行"去首尾空白 → 内部连续空白折叠 → 去除前缀 `By`/`by`/`作者：`/`文/`/`撰文`"→ 长度截到 1–100 字符。
   a. 验收条件：`SC3-A10` → 10 个 fixture 作者非空且与金标相等（`byline_match=10/10`）；前缀被去除，无残留 `By `。
4. **作者可空（SC3-E-24）**：Where 上述信号全部缺失，the sc-parser shall 返回 `byline=None` 并追加 `author_missing` warning，不得用站点名、URL 路径、正文首句或"匿名"冒充作者。
   a. 验收条件：`SC3-A10` → 构造无作者页 → `byline=None` + 1 条 warning；输出中"匿名"命中 0。
5. **发布时间提取（SC3-E-25）**：When 提取发布时间，the sc-parser shall 依次读取 `meta[property=article:published_time]`、`meta[name=pubdate|date]`、`time[datetime]`、`[itemprop=datePublished]`，规范化为 `YYYY-MM-DD` 或 `YYYY-MM-DDTHH:MM:SS(Z|±HH:MM)`，保留原偏移，不转换本地时区。
   a. 验收条件：`SC3-A10` → ≥ 8/10 fixture 时间与金标相等，偏移原样保留（`+08:00` 不得变成 `Z`）。
6. **时间不可信不猜测（SC3-E-26）**：If 时间文本无法解析，或解析结果早于 `1970-01-01T00:00:00Z`、晚于"当前年份 + 1"，then 返回 `published_at=None` 并追加 `published_at_invalid` warning，不得用"今天"或文件时间填充。
   a. 验收条件：`SC3-A11` → `time[datetime="昨天"]`、`9999-99-99`、`1969-12-31` 三种输入 → `published_at=None` + warning。
7. **语言透传（SC3-E-27）**：Where `<html lang>` 存在，the sc-parser shall 小写规范化后写入 `language`（如 `zh-cn`、`en`）；缺失写 `und`；不得实现语言识别或按字符集猜语言。
   a. 验收条件：`SC3-A10` → 10 个 fixture 的 `language` 与金标相等；无 `lang` 页 → `und`。
8. **冲突固定优先级（SC3-E-28）**：While 多个元数据信号互相冲突，the sc-parser shall 按 SC3-E-21/23/25 的固定顺序取值；优先级只由信号类型决定，不得因 `url` 域名、文件名或 fixture 名改变。
   a. 验收条件：`SC3-A9` → 同一份冲突页面改名、改 URL、改 `content_type` 后 `metadata` 逐字节相同（`metadata_variance=0`）。
9. **元数据可回溯（SC3-E-29）**：The sc-parser shall 在 `stats.metadata_sources` 中记录标题、作者、时间、语言各自命中的信号名（如 `og:title`、`meta[name=author]`、`time[datetime]`、`html[lang]`），未命中记 `none`，供逐页核对。
   a. 验收条件：`SC3-A10` → 每个 fixture 的 `metadata_sources` 四个键齐全；人工抽检可按信号名在 HTML 中定位到原文。

### 5.2.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "DOM(内部)" as D
participant "调用方" as C

P -> D : 读取 meta / title / h1 / time / html[lang]
alt 标题信号为空
  P --> C : Err(title_missing)
else 有候选
  P -> P : 按固定优先级投票 + 剥离站点名后缀
  P -> P : 作者/时间规范化（非法则置 None + warning）
  P -> P : 语言小写透传 / und
  P -> P : 写 stats.metadata_sources
  P --> C : Metadata(title, byline?, published_at?, language)
end
@enduml
```

### 5.2.3 异常场景

1. **标题只剩站点名**
   a. 触发条件：`<title>站点名</title>` 且无 `h1`/`og:title`。
   b. 系统行为：剥离后缀后为空 → `title_missing`。
   c. 用户感知：`parse.title_missing`，不返回站点名当标题。
2. **作者区混入版权**
   a. 触发条件：`[class*=author]` 同时命中页脚版权块。
   b. 系统行为：优先取自正文根内部或 `meta`；页脚区域已被 SC3-E-39 剥离后不参与。
   c. 用户感知：`byline` 为真实作者或 `None`，不含 `©`。
3. **时间只有"3 天前"**
   a. 触发条件：相对时间文本，无 `datetime` 属性。
   b. 系统行为：不调用时钟推算，置 `None` + `published_at_invalid`。
   c. 用户感知：`published_at=None`；`stats.metadata_sources.published_at=none`。

## 5.3 正文识别与区域剥离

### 5.3.1 业务规则

1. **候选容器评分（SC3-E-30）**：The sc-parser shall 对每个块级容器计算"文本密度、链接密度、标点密度、块级子节点数、语义权重"五项特征并合成候选得分，选择得分最高且通过最小文本阈值（`min_text_chars`，默认 120）的容器作为正文根；评分函数与阈值必须集中登记，不得含域名或 fixture 名分支。
   a. 验收条件：`SC3-A8` → 10 个 fixture 均选出与金标标记的正文根等价的区域（`root_match=10/10`，按输出块集合比对）。
2. **语义容器优先但不豁免剥离（SC3-E-31）**：While `article` 或 `main` 存在，the sc-parser shall 把其语义权重置为最高档并优先作为候选根，但仍须对其内部执行 SC3-E-32…SC3-E-41 的全部剥离规则。
   a. 验收条件：`SC3-A8` → `article` 内含评论区/广告的 fixture，评论区与广告片段残留数为 0。
3. **结构性剥离集合（SC3-E-32）**：The sc-parser shall 无条件剥离 `script`、`style`、`noscript`、`template`、HTML 注释、`iframe`、`object`、`embed`、`svg`、`canvas`、`form` 及其控件、`hidden` 属性子树、内联 `display:none`/`visibility:hidden` 子树。
   a. 验收条件：`SC3-A8` → 10 个 fixture 的 `stats.stripped_regions` 含 `structural` 记录；`script` 文本残留字符数 0。
4. **区域词表剥离（SC3-E-33）**：The sc-parser shall 按集中登记的"区域词表"匹配元素的 `class`/`id`/`role`/`aria-label`，词表至少覆盖 `nav`、`menu`、`breadcrumb`、`footer`、`header`、`sidebar`、`aside`、`comment`、`reply`、`disqus`、`share`、`social`、`related`、`recommend`、`ad`、`advert`、`sponsor`、`promo`、`banner`、`cookie`、`consent`、`subscribe`、`paywall`、`login`、`signup`、`pagination` 的整词形态；匹配按分隔符（空白、`-`、`_`、`.`）切分后逐词比较，**禁止裸子串包含**（`ad` 不得命中 `header`/`read`/`adapt`）。
   a. 验收条件：`SC3-A3` → 词表单元用例：`class="header"` 不因 `ad` 被误剥；`class="ad-slot"` 被剥；`class="reading"` 不被 `ad` 误剥；三类断言各 ≥ 1。
5. **禁止站点硬编码（SC3-E-34）**：The sc-parser shall 不包含任何站点域名、站点名、URL 路径前缀的黑名单或白名单分支；验收时对 `crates/sc-parser/src` 检索 `http://`、`https://`、`.com`、`.cn`、`.org`、`.net` 以及 fixture 清单中的全部站点标识，命中数必须为 0。
   a. 验收条件：`SC3-A6` → 上述字面量命中 `domain_hits=0`；`SC3-A3` → 同一页面把域名替换为 `example.invalid` 后输出 `sha256` 不变。
6. **链接密度剥离（SC3-E-35）**：If 某容器的链接文本字符数占比超过 `link_density_threshold`（默认 50），then 判为导航/聚合区并整体剥离；除非它是唯一通过最小文本阈值的候选（此时保留并记 `high_link_density` warning）。
   a. 验收条件：`SC3-A8` → 列表/推荐区残留字符占比 ≤ 5%；唯一候选场景 → 成功且 `warnings` 含 `high_link_density`。
7. **评论区识别（SC3-E-36）**：When 同一父节点下出现 ≥ 3 个同构兄弟块且每块同时含"作者样式节点 + 时间样式节点"，或元素带 `role=comment`/`itemprop=comment`，the sc-parser shall 把这些块及其子回复整体剥离。
   a. 验收条件：`SC3-A8` → 论坛/新闻页评论片段残留 0 条；`stats.stripped_regions` 中 `reason=comment` 计数 ≥ 1。
8. **广告位剥离（SC3-E-37）**：The sc-parser shall 剥离 `ins.adsbygoogle`、`[data-ad]`、整词命中 `ad`/`advert`/`sponsor` 的容器、以及"外链图 + 赞助词"组合块，但不得剥离正文内普通外链引用、参考文献链接与图片说明。
   a. 验收条件：`SC3-A8` → 广告片段残留 0 条；正文内 `figure > figcaption` 保留（`figcaption_kept ≥ 1`）。
9. **登录墙与付费墙（SC3-E-38）**：If 正文候选可见文本长度 < `min_text_chars`（默认 120）且命中 `login`/`sign in`/`register`/`subscribe`/`paywall`/`登录后阅读`/`付费`/`订阅` 之一的可见提示，then 返回 `parse.no_content`；不得把 teaser 作为成功正文。
   a. 验收条件：`SC3-A11` → teaser + "登录后阅读全文"页面 → `no_content`，`text` 为空；`teaser_chars=0`。
10. **页脚侧栏等区域剥离（SC3-E-39）**：The sc-parser shall 剥离页面级 `header`（不含 `article header`）、`footer`、`aside`、面包屑、分页器、分享栏、标签云、版权声明、"相关阅读/推荐"卡片列表。
    a. 验收条件：`SC3-A8` → 五类区域（`nav`/`footer`/`aside`/`share`/`related`）各 ≥ 1 条 `must_exclude` 片段残留 0。
11. **重复同构块剥离（SC3-E-40）**：When 同一父节点下 ≥ 3 个兄弟块的结构签名（标签序列 + class 词集）相同且各自链接密度 > 30，the sc-parser shall 判为列表/推荐区整体剥离；除非该父节点被选为正文根。
    a. 验收条件：`SC3-A8` → 推荐卡片列表残留 0；`reason=repeated` 计数 ≥ 1。
12. **作者简介区（SC3-E-41）**：Where 正文根内存在作者简介块（class/id 含整词 `author` 且文本 < 300 字符），the sc-parser shall 先用其补全 `byline`，再把该块从正文中剥离，不把简介正文计入正文。
    a. 验收条件：`SC3-A10` → 技术博客页 `byline` 取自简介块；简介句在 `text` 中命中 0。
13. **剥离可解释（SC3-E-42）**：The sc-parser shall 为每个剥离区域记录 `reason`（`structural`/`wordlist`/`link_density`/`comment`/`ad`/`repeated`/`author_bio`/`hidden`）与元素路径摘要（标签 + 前 3 个 class 词），写入 `stats.stripped_regions`；记录上限 2,000 条，超出时聚合为 `other` 并置 `stats.truncated=true`。
    a. 验收条件：`SC3-A8` → 每个 fixture 的 `stripped_regions` 均含至少 2 类 `reason`；字段完整率 100%（无空 `reason`）。
14. **正文空判（SC3-E-43）**：If 剥离后正文根的可见文本字符数为 0，then 返回 `parse.no_content`。
    a. 验收条件：`SC3-A11` → 只有 `<div class="nav">` 与 `<script>` 的页面 → `no_content`。

### 5.3.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "DOM(内部)" as D
participant "调用方" as C

P -> D : 构建容错 DOM（显式栈，深度上限）
P -> D : 无条件剥离（script/style/iframe/...）
P -> D : 词表剥离（整词匹配，无域名）
P -> D : 候选容器评分（5 特征）
alt 命中登录墙或正文为空
  P --> C : Err(no_content)
else 有候选根
  P -> D : 评论/广告/重复块/作者简介剥离
  P -> P : 记录 stripped_regions(reason + 路径摘要)
  P -> P : 块序列化 + 元数据 + 置信度
  P --> C : Ok(ParseDocument)
end
@enduml
```

### 5.3.3 异常场景

1. **正文根选到侧栏**
   a. 触发条件：正文短、侧栏"热门推荐"长。
   b. 系统行为：链接密度与语义权重共同降权，改选正文候选；若仍失败 → `confidence < 30`。
   c. 用户感知：`extraction_below_threshold`，不返回推荐列表当正文。
2. **`ad` 子串误伤正文**
   a. 触发条件：`class="reading-time"`。
   b. 系统行为：整词匹配不命中，正文保留。
   c. 用户感知：正文完整，`reading-time` 不作为剥离理由。
3. **评论区结构不规范**
   a. 触发条件：评论无 `role`，但 5 个同构块均含作者+时间。
   b. 系统行为：重复同构规则命中 → 剥离。
   c. 用户感知：评论不进入正文；`reason=comment`。

## 5.4 文本序列化与空白处理

### 5.4.1 业务规则

1. **块类型封闭（SC3-E-44）**：The sc-parser shall 只输出 `Heading`、`Paragraph`、`ListItem`、`Quote`、`CodeBlock`、`Footnote`、`TableRow` 七类块；未知标签降级为最近的块级祖先或 `Paragraph`，不得新增未登记块类型。
   a. 验收条件：`SC3-A3` → 全部 fixture 输出的块类型集合 ⊆ 七类（`unknown_block_kinds=0`）。
2. **分段规则（SC3-E-45）**：When 遇到 `p`、无块级子节点的 `div`、`li`、`blockquote`、`h1..h6`、`tr`，the sc-parser shall 结束当前块并开启新块；`br` 在当前块内产生单个 `\n`（软换行），不拆分新块。
   a. 验收条件：`SC3-A11` → `<p>a<br>b</p>` → 1 个 `Paragraph` 且含 `a\nb`；`<p>a</p><p>b</p>` → 2 个块。
3. **空白折叠（SC3-E-46）**：The sc-parser shall 在非 `pre` 区域把连续空白（空格、制表、换行、解码后的 `&nbsp;`）折叠为单个空格，去除块首尾空白，并删除折叠后为空的块。
   a. 验收条件：`SC3-A11` → 含 10 个连续空格与 `&nbsp;&nbsp;` 的段落输出单空格；空 `<p></p>` 不产生块（`empty_block_count=0`）。
4. **保留边界（SC3-E-47）**：While 处于 `pre`/`code` 内，the sc-parser shall 只做换行归一与行尾空白删除，保留行首缩进、内部连续空格、空行与制表符；除实体解码外不做任何改写。
   a. 验收条件：`SC3-A11` → `pre` 用例的缩进与空行逐字符保留（除 `\r\n`→`\n`），`code_whitespace_exact=true`。
5. **脚注（SC3-E-48）**：Where 正文含脚注引用（`[n]`、`sup` 内数字、`role=doc-noteref`）或文末脚注定义区（`role=doc-endnotes`、整词 `footnote`），the sc-parser shall 把引用保留为行内 `[n]`，把定义区输出为独立 `Footnote` 块，并保持编号与顺序。
   a. 验收条件：`SC3-A11` → 脚注用例含 2 个引用与 2 个定义块；编号序列为 `1,2`，`footnote_order_ok=true`。
6. **实体解码（SC3-E-49）**：When 遇到命名实体或数字实体，the sc-parser shall 解码 `amp`、`lt`、`gt`、`quot`、`apos`、`nbsp`、`mdash`、`ndash`、`hellip`、`ldquo`、`rdquo`、`lsquo`、`rsquo`、`laquo`、`raquo`、`copy`、`reg`、`trade`、`times`、`divide` 与全部十进制/十六进制数字实体；数字实体必须校验码点（排除代理区 `D800–DFFF` 与 `> 0x10FFFF`）。
   a. 验收条件：`SC3-A11` → `&amp;`→`&`、`&#20013;`→`中`、`&#x4E2D;`→`中`、`&nbsp;`→空格；非法码点保留字面 + warning。
7. **未知实体（SC3-E-50）**：If 实体名未登记或数字实体码点非法，then the sc-parser shall 保留原始字面文本（如 `&foo;`）并追加 `unknown_entity` warning，写入 `stats.unknown_entity_count`；不得输出空串或 U+FFFD。
   a. 验收条件：`SC3-A11` → `&foo;` 与 `&#xD800;` 均字面保留；`unknown_entity_count=2`。
8. **表格（SC3-E-51）**：Where `keep_tables=true`（默认），the sc-parser shall 把每个 `tr` 输出为一个 `TableRow` 块，单元格文本以 `" | "` 连接，表头行原样保留；`keep_tables=false` 时整表剥离并记 `table_dropped` warning。
   a. 验收条件：`SC3-A11` → 3×3 表格 → 3 个 `TableRow` 块、每块 3 个单元格分隔符；关闭开关 → 0 个 `TableRow` + 1 条 warning。
9. **图片替代文本（SC3-E-52）**：Where `keep_image_alt=true`（默认）且 `img[alt]` 去空白后非空、且不属于纯装饰词（`image`、`photo`、`图片`、`配图`、`logo`、`icon`），the sc-parser shall 把 alt 文本作为独立 `Paragraph` 插入原位；纯装饰 alt 丢弃。
   a. 验收条件：`SC3-A11` → `alt="增长漏斗示意图"` 保留；`alt="logo"` 丢弃（`alt_kept=1 alt_dropped=1`）。
10. **输出上限（SC3-E-53）**：If 归一化后正文字符数超过 `max_output_chars`（默认 2,000,000），then 返回 `parse.too_large`（`detail=output_chars`），不得静默截断后返回成功。
    a. 验收条件：`SC3-A11` → 构造 200 万 + 1 字符正文 → `too_large`，`truncated=false`。
11. **乱码防护（SC3-E-54）**：If 解码后 U+FFFD 替换字符占非空白字符比例超过 1%，then 返回 `parse.invalid_encoding`，不得把乱码作为正文输出。
    a. 验收条件：`SC3-A11` → GBK 字节页与手工替换字符注入页 → `invalid_encoding`；`fffd_ratio=0`。
12. **脚本零泄漏（SC3-E-55）**：The sc-parser shall 保证输出 `text` 中不出现来自脚本内容的 `<script`、`</script`、`javascript:`、`function(`、`var `、`const ` 原文片段。
    a. 验收条件：`SC3-A8` → 10 个 fixture 的 `text` 对上述片段检索命中 0（`script_leak=0`）。

### 5.4.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "正文根" as R
participant "块序列" as B

P -> R : 深度优先遍历（显式栈）
loop 每个块级节点
  alt pre/code
    P -> B : CodeBlock(保留缩进与空行)
  else p/div/li/quote/h*
    P -> B : Paragraph/ListItem/Quote/Heading
  else tr
    P -> B : TableRow(单元格 " | ")
  else 脚注定义
    P -> B : Footnote(保持编号)
  end
end
P -> B : 空白折叠（非 pre）+ 空块删除 + 实体解码 + 阈值校验
P --> P : 输出 blocks / text / stats
@enduml
```

### 5.4.3 异常场景

1. **`<br>` 被当成段**
   a. 触发条件：`<p>a<br><br>b</p>`。
   b. 系统行为：块内两个 `\n`，仍为 1 个 `Paragraph`。
   c. 用户感知：块数不因 `br` 增加。
2. **`pre` 内实体**
   a. 触发条件：`<pre>&lt;div&gt;</pre>`。
   b. 系统行为：实体解码为 `<div>`，其余空白原样。
   c. 用户感知：代码块内容为 `<div>`，缩进不变。
3. **表格被误判为布局**
   a. 触发条件：正文用 `table` 布局。
   b. 系统行为：`tr` 产生多个 `TableRow`，可能引入噪声；`stripped_regions` 记 `table_row_noise` warning。
   c. 用户感知：正文仍可读；置信度按特征下调。

## 5.5 置信度与失败原因

### 5.5.1 业务规则

1. **置信度整数（SC3-E-56）**：The sc-parser shall 输出 0..100 的整数 `confidence`，由登记特征加权得出，不依赖随机数、系统时钟、外部服务或线程数。
   a. 验收条件：`SC3-A12` → 同输入 100 次 `confidence` 恒等；`confidence ∈ [0,100]` 断言 0 失败。
2. **阈值失败（SC3-E-57）**：If `confidence < min_confidence`（默认 30），then 返回 `parse.extraction_below_threshold`，并保留 `confidence` 与 `stats` 供诊断。
   a. 验收条件：`SC3-A11` → 列表聚合页 → `extraction_below_threshold`，`confidence < 30`，`stats.block_count` 可读。
3. **失败码封闭（SC3-E-58）**：The sc-parser shall 只使用 8 个失败码：`empty_input`、`not_html`、`invalid_encoding`、`too_large`、`too_deep`、`title_missing`、`no_content`、`extraction_below_threshold`；不得新增未登记码，不得把内部错误或第三方错误直接透出。
   a. 验收条件：`SC3-A3` → 枚举变体计数 = 8；所有用例的失败码 ∈ 该集合（`unknown_code=0`）。
4. **不返回半成品（SC3-E-59）**：If 结果为失败，then `blocks` 与 `text` 必须为空，不得返回"部分正文 + 失败码"的混合结果。
   a. 验收条件：`SC3-A11` → 全部失败用例 `text.is_empty() && blocks.is_empty()`（`partial_on_fail=0`）。
5. **失败优先级（SC3-E-60）**：While 多个失败条件同时成立，the sc-parser shall 按 `empty_input > too_large > invalid_encoding > not_html > too_deep > title_missing > no_content > extraction_below_threshold` 返回首个命中的码。
   a. 验收条件：`SC3-A3` → 8 组两两冲突用例按该顺序返回；`priority_order_ok=true`。
6. **统计可复核（SC3-E-61）**：The sc-parser shall 在 `stats` 中提供 `input_bytes`、`node_count`、`max_depth_seen`、`block_count`、`char_count`、`stripped_region_count`、`stripped_char_count`、`unknown_entity_count`、`truncated`、`metadata_sources` 十项，且每项可由输入与输出重新计算。
   a. 验收条件：`SC3-A8` → 10 个 fixture 的 `input_bytes` 等于文件字节数；`char_count` 等于 `text.chars().count()`；`block_count` 等于 `blocks.len()`（三项各 10/10）。
7. **特征表登记（SC3-E-62）**：Where 置信度特征与权重被定义，the sc-parser shall 把它们集中在单一模块内以常量表登记（特征名、取值范围、权重），权重之和为 1.0（允许 `±1e-6` 误差）；不得散落在评分分支，不得按站点调整。
   a. 验收条件：`SC3-A3` → 权重表单元用例：`Σw = 1.0 ± 1e-6`；`weights_in_one_module=true`。
8. **成功失败互斥（SC3-E-63）**：The sc-parser shall 以单一 `ParseOutcome` 枚举表达结果（`Ok(ParseDocument)` 或 `Err(ParseFailure)`），不得用"空字段 + 布尔标记"表示失败。
   a. 验收条件：`SC3-A3` → 类型层断言：不存在同时 `ok=true` 且失败码非空的实例（`mixed_state=0`）。

### 5.5.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "调用方" as C

P -> P : 计算 5 项特征 → 加权 → confidence
alt confidence < min_confidence
  P --> C : Err(extraction_below_threshold) + stats
else 通过
  P -> P : 组装 blocks / text / metadata
  P --> C : Ok(ParseDocument)
end
note right of P
  失败优先级固定：
  empty_input > too_large > invalid_encoding >
  not_html > too_deep > title_missing >
  no_content > extraction_below_threshold
end note
@enduml
```

### 5.5.3 异常场景

1. **置信度被"调"到 100**
   a. 触发条件：实现把 `confidence` 写死为 100。
   b. 系统行为：违反 SC3-E-56/62，验收失败。
   c. 用户感知：`weights_in_one_module=false` 或特征数 < 5。
2. **失败仍返回正文**
   a. 触发条件：登录墙页返回 teaser + `no_content`。
   b. 系统行为：违反 SC3-E-59，判失败。
   c. 用户感知：`partial_on_fail>0`。
3. **失败码漂移**
   a. 触发条件：新增 `parse.network_error`。
   b. 系统行为：违反 SC3-E-58，判失败。
   c. 用户感知：`unknown_code=1`。

## 5.6 组件边界与依赖裁决

### 5.6.1 业务规则

1. **只做 HTML→文本结构（SC3-E-64）**：The sc-parser shall 只把 HTML 字节转换为标题、作者、时间、语言与正文块序列，不产出实体 ID、不构造 `sc-core` 领域实体、不做去重合并判定。
   a. 验收条件：`SC3-A6` → `crates/sc-parser/src` 中 `KpId`/`NodeId`/`Ulid`/`canonical_name` 命中 0；输出类型不含 `sc-core` 实体。
2. **不做知识点抽取（SC3-E-65）**：The sc-parser shall 不调用模型、不包含 prompt、不产出知识点、不做难度判定；F3 归 `sc-tools` + `sc-agent`。
   a. 验收条件：`SC3-A6` → `prompt`/`llm`/`chat`/`tool_call`/`kp_extract` 命中 0。
3. **不写库不联网（SC3-E-66）**：The sc-parser shall 不访问网络、不读写数据库、不写文件、不读环境变量、不读取系统时钟；`store_raw` 固定 `false` 且不可配置。
   a. 验收条件：`SC3-A6` → `std::net`/`std::fs::write`/`std::env`/`SystemTime::now`/`Instant::now`/`db.`/`redb` 命中 0；`SC3-A14` 执行后目录无新增文件。
4. **字段映射（SC3-E-67）**：The sc-parser shall 提供到 `sc-core::Source` 的字段映射说明：`title`、`byline`、`published_at`、`language`、`text` 一一对应；`source_id` 与 `url` 由调用方填充；`content_hash` 由调用方对原始字节计算；本组件不生成 ULID。
   a. 验收条件：`SC3-A16` → 规格 §6.2 的映射表与 `sc-core` 的 `Source` 字段名一致（5 个字段名逐一比对，`mapping_ok=true`）。
5. **裁决前不引入解析库（SC3-E-68）**：Where Q-1 尚未裁决，the sc-parser shall 保持 `Cargo.toml` 仅含 workspace 内部依赖（当前仅 `sc-core`），`cargo tree -p sc-parser` 的第三方包数为 0。
   a. 验收条件：`SC3-A4` → `cargo tree -p sc-parser` 输出仅 `sc-parser` 与 `sc-core` 两行；`third_party=0`。
6. **裁决后登记（SC3-E-69）**：Where Q-1 裁决为引入，the sc-parser shall 在 `Cargo.toml` 写精确版本（`=X.Y.Z`），在 `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 追加每条直接与传递依赖（`owner_task="T-09"`），并在实现报告中给出实测 `transitive=K`、`external=2+K`、许可证 SPDX 与 MSRV。
   a. 验收条件：`SC3-A5` → `cargo metadata` 的 `sc-parser` 依赖集合与白名单逐条相等；`unlisted=0 && stale=0`。
7. **规则集中登记（SC3-E-70）**：The sc-parser shall 把全部区域词表、分隔符、阈值、特征权重登记在单一规则模块内；验收检索源码中域名与站点名字面量命中数为 0。
   a. 验收条件：`SC3-A6` → `domain_hits=0`；`SC3-A3` → 规则表存在且阈值可被单元用例读取（`rules_table_found=true`）。
8. **未登记依赖即红（SC3-E-71）**：If `cargo metadata` 显示 `sc-parser` 依赖中出现未在 Q-1 裁决与白名单登记的 crate（尤其任何 HTML 解析库），then T-09 验收判定失败。
   a. 验收条件：`SC3-A5` → `unlisted>0` 即失败；`SC3-A4` → `cargo tree` 中未登记 HTML 解析库命中 > 0 即失败。

### 5.6.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "sc-core(仅字段映射)" as CORE
participant "上层(sc-tools / sc-agent)" as UP
participant "存储 / 网络 / 模型" as EXT

P --> UP : ParseOutcome(纯值对象)
UP -> CORE : 组装 Source / Kp（本组件不参与）
UP -> EXT : 落盘 / 调模型（本组件不参与）
P -[hidden]-> EXT
note right of P
  边界：不生成 ID、不写库、不联网、不调模型
  原文落盘由 A1/A3 的 storage.put 负责
end note
@enduml
```

### 5.6.3 异常场景

1. **实现偷偷引入 `scraper`**
   a. 触发条件：`Cargo.toml` 出现 `scraper`，`Cargo.lock` 外部包增加，但白名单未登记。
   b. 系统行为：`SC3-A5` 的 `unlisted>0`，验收失败。
   c. 用户感知：依赖失败清单 + 需先裁决 Q-1。
2. **把原文写进日志**
   a. 触发条件：失败时打印 500 字符 HTML。
   b. 系统行为：违反 SC3-E-05/06，验收失败。
   c. 用户感知：`detail_len>33`。
3. **越界生成 ULID**
   a. 触发条件：本组件为每个块生成 ID。
   b. 系统行为：违反 SC3-E-64，验收失败。
   c. 用户感知：`Ulid` 命中 > 0。

---

## 5.7 T-09 验收口径

> 本节为**验收口径**，不新增 EARS 条款。`SC3-A1…SC3-A16` 为 T-09 的通过判据；严格按"命令 + 退出码 + 计数"取证。**本轮只产出规格：仅 `SC3-A1` 与 `SC3-A16` 可判；其余 14 项为实现阶段判据，不得写成"已验证"。**

### 5.7.1 验收清单

| # | 命令（草案，均为本机可执行形态） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| SC3-A1 | `grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` | 条款数 = **71**；类型分布 = **普遍型 29 / 异常型 17 / 事件型 9 / 状态型 4 / 可选型 12** | 计数行 `ears=71 ubiquitous=29 unwanted=17 event=9 state=4 optional=12` |
| SC3-A2 | `cargo test -p sc-parser` | 退出码 0；`test result: ok. N passed; 0 failed` | 测试计数行 |
| SC3-A3 | `cargo test -p sc-parser -- --list`；规则表/枚举/优先级单元用例 | 用例数 = 实现阶段登记数；八类失败码、七类块、五类特征各 ≥ 1 断言；词表整词四类断言齐备 | 用例名清单 + 断言计数 |
| SC3-A4 | `cargo tree -p sc-parser` | 裁决前：仅 `sc-parser` + `sc-core`，`third_party=0`；裁决后：出现且仅出现白名单登记的 HTML 解析包 | 依赖树行数 + 包名清单 |
| SC3-A5 | `cargo metadata --no-deps --format-version 1` 解析 `sc-parser.dependencies`；`Cargo.lock` 统计；`python3 -B scripts/verify_deps.py` | 裁决前 `external=2`（redb+libc）、`unlisted=0 stale=0`；裁决后 `external=2+K` 且与白名单逐条相等 | `deps=<n> external=<n> whitelisted=<n> unlisted=0 stale=0` |
| SC3-A6 | 分项 `grep`：网络/文件写/时钟/环境变量/模型/领域 ID/域名/站点名/日志泄漏 | 各项 `hits=0` | 九行 `hits=0` 计数 |
| SC3-A7 | `cargo fmt --all -- --check && cargo clippy -p sc-parser --all-targets -- -D warnings` | 退出码 0 | 两条命令摘要 |
| SC3-A8 | RT-01 正文召回与残留（见 §5.7.4） | `recall ≥ 0.95`；`residue_ratio ≤ 0.05`；`excluded_hits ≤ 10/50`；`script_leak=0` | `recall=190/200` 形态计数 + 逐页表格 |
| SC3-A9 | 来源不变性：同一字节 ×（url=None / url=invalid / 改文件名 / 改 content_type） | `source_variance=0`、`metadata_variance=0` | 四组 `sha256` |
| SC3-A10 | 元数据：10 个 fixture 的标题/作者/时间/语言与金标比对 | `title=10/10`、`byline=10/10`、`published_at ≥ 8/10`、`language=10/10` | 逐页表格 + 4 合计行 |
| SC3-A11 | 12 组边界用例（见 §5.7.3） | 12/12 断言正确变体；失败用例 `partial_on_fail=0` | 12 行 `case=<name> ok=true` |
| SC3-A12 | 确定性：同输入重复 100 次；`confidence` 序列 | 输出 `sha256` 单一；`confidence` 恒等 | `sha256=<hex> runs=100 confidence=<n>` |
| SC3-A13 | `cargo test -p sc-parser --release perf_ -- --ignored --nocapture` | `p95_ms ≤ 200`、`p99_ms ≤ 400`、`batch10_ms ≤ 1500`、`peak_mem_mb ≤ 12×1MiB+4MiB` | 四行实测 + budget 列 |
| SC3-A14 | 恶意输入：1000 个确定性变异（固定线性同余种子），含深嵌套/属性膨胀/重复标签/NUL/未闭合 | `panic_count=0`、`abort_count=0`、`oom=false`；`too_deep` 命中计数 > 0 | 四行计数 |
| SC3-A15 | `python3 -B scripts/verify_deps.py && python3 -B scripts/check_repo_hygiene.py` | 退出码 0；`allowed=21`；`I-1` 新计数与报告一致；入口 ≤ 15 行、业务关键字 0 | `SUMMARY passed=9 failed=0` + `checked=8` + `I-1` 行 |
| SC3-A16 | 隔离与自检：前序 11 个文件 sha256、本规格镜像 `cmp`、条款计数、字段映射、`.rs` 计数 | 11 个 sha256 与落盘前一致；镜像逐字节一致；`ears=71`；`mapping_ok=true`；本轮 `.rs` 仍为 **41** | 11 行 sha256 + `mirror=cmp-identical` + `rs=41` |

> 口径说明 1：`SC3-A5` 的 `external=2` 是 **T-08 时点**的值（`redb`+`libc`）。Q-1 裁决"引入"后必然变为 `2+K`，该变化不是缺陷；必须同时更新 `EXTERNAL_DEPENDENCY_WHITELIST` 并在报告中登记 `K` 的**实测值**，不得估算。
> 口径说明 2：`SC3-A8` 的 `must_include`/`must_exclude` 是人工核定的金标片段，不得由被测实现自动生成（否则构成自证）。片段唯一性由人工在 `REVIEW.md` 中签署。
> 口径说明 3：`SC3-A11` 的 GBK 用例断言的是"可诊断失败"，不是"正确解码 GBK"。若用户裁决 Q-2 为"引入 `encoding_rs` 并支持 GBK"，则该用例期望改为"成功 + 正文与金标一致"，并同步修订 SC3-E-15/18/54。
> 口径说明 4：`SC3-A13` 的预算数值来自 §4.1；本机 `cargo test` 当前 exit 101，若实现阶段仍未恢复，只能记"未验证"并转 CI，不得用 `cargo check` 冒充。

### 5.7.2 RT-01 样例集与 fixture 清单

> **当前事实**：`fixtures/` 目录不存在（0 文件）。RT-01 原文的"`fixtures/web/` 下 10 个不同站点页面"**无法直接执行**。实现阶段第一件事是建立样例集；本节给出必须遵守的清单与来源约束。

**来源约束（硬）**

1. 样例只允许来自 **仓库内自建 fixture** 或 **测试代码内联的最小 HTML**；不得在测试或验收中发起网络抓取（SC3-E-66），不得假设 `curl`/浏览器可用。
2. 自建 fixture 必须是"结构等价页面"：模拟真实站点的 DOM 结构、区域分布与噪声类型，但正文为自写文本；**不得复制受版权保护的正文**。报告必须写"合成 fixture，非真实站点抓取"，不得声称"实测 10 个真实站点"（C-7）。
3. 每页 ≤ 200 KB，UTF-8 编码，包含明确的 `must_include`（20 条）与 `must_exclude`（5 条）锚点；锚点必须是该页内唯一子串（人工签署）。
4. 若用户提供真实页面文件（本地路径），可替换对应 fixture，但必须在 `REVIEW.md` 记录来源与授权说明。

**10 个 RT-01 fixture（必须全部具备，缺一即 RT-01 不成立）**

| # | 文件名 | 站点类型 | 必须含有的噪声 | 作者/时间信号 |
| --- | --- | --- | --- | --- |
| 1 | `news_portal.html` | 新闻门户 | 顶部导航、右栏热榜、文末推荐、评论区、横幅广告 | `meta[name=author]` + `time[datetime]` |
| 2 | `tech_blog.html` | 技术博客 | 侧栏目录、分享栏、作者简介、脚注、代码块 | `[class=byline]` + `meta[property=article:published_time]` |
| 3 | `wechat_long.html` | 公众号长文 | 内联样式、图片、文末"相关阅读"、二维码块 | 可见"作者："文本 + 文首日期 |
| 4 | `forum_qna.html` | 论坛问答 | 楼层、嵌套引用、投票条、登录提示、广告 | `[itemprop=author]` + `time[datetime]` |
| 5 | `docs_site.html` | 文档站 | 左侧目录树、上一页/下一页、锚点链接、代码块 | `meta[name=author]` + `meta[name=date]` |
| 6 | `wiki_entry.html` | 百科条目 | 信息框、编辑链接、参考文献、脚注、目录 | `#author`（页脚上方署名） + `time[datetime]` |
| 7 | `product_page.html` | 产品营销页 | cookie 横幅、注册墙、卡片推荐、页脚 | `[rel=author]` + `meta[name=pubdate]` |
| 8 | `gov_notice.html` | 机构公告页 | 顶部导航、附件列表、页脚、无障碍链接 | `meta[name=author]` + 文首日期 |
| 9 | `indie_blog.html` | 个人独立博客 | 极简 HTML、无 `meta`、仅可见作者行、标签云 | 可见 `By 作者名` + `time[datetime]` |
| 10 | `media_column.html` | 媒体专栏 | 作者卡片、分享栏、相关阅读、评论区、订阅条 | `[itemprop=author]` + `meta[property=article:published_time]` |

**金标文件**

- `fixtures/web/expected/<name>.json`：`title`、`byline`、`published_at`、`language`、`must_include[20]`、`must_exclude[5]`、`expected_block_sha256`、`stripped_reasons_min`。
- `fixtures/web/expected/REVIEW.md`：10 行人工核对记录（`page | reviewer | date | verdict(ok|fix) | notes`）；`fix` 计数必须为 0 才可判定 RT-01 通过。
- `fixtures/web/edge/`：`SC3-A11` 的 12 组边界输入；GBK 用例以字节数组形式存放（`gbk_page.bin`），不得在源码中写乱码字符串字面量。

**内联最小 HTML（不依赖文件）**

- 纯函数单测（分段、空白、实体、脚注、块类型、优先级）必须使用 `&str` 内联 HTML，禁止读文件；用于证明"解析核心不依赖 fixture 存在"。
- 文件型测试（RT-01、边界）只允许只读方式读取 `fixtures/web/`，路径以 `CARGO_MANIFEST_DIR` 为基准向上定位 workspace 根，不得写绝对路径（C-9）。

### 5.7.3 边界用例最低覆盖（SC3-A11 明细）

| 编号 | 边界 | 输入 | 期望 |
| --- | --- | --- | --- |
| SC3-A11-1 | 空文档 | 0 字节；`"   \t\n"`；BOM-only | `empty_input`；`blocks` 空 |
| SC3-A11-2 | 纯脚本页 | 只有 `script`/`style`/`noscript` | `no_content`；`script_leak=0` |
| SC3-A11-3 | 单段落 | 1 个 `p`，20 个汉字 | 成功；`blocks.len()=1`；`confidence ≥ 30` |
| SC3-A11-4 | 深嵌套 | 10,000 层 `div`，第 10,000 层含正文 | 不 panic；`max_depth_seen` 达上限时 `too_deep`；未超限则正文正确 |
| SC3-A11-5 | 超长 | 8 MiB 恰好 / 8 MiB+1 / 9 MiB | 恰好通过；两者 `too_large`；9 MiB 处理 ≤ 20 ms |
| SC3-A11-6 | GBK 乱码 | 无 UTF-8 声明的 GBK 字节页 | `invalid_encoding`；`fffd_ratio=0`；不输出乱码正文 |
| SC3-A11-7 | 未闭合标签 | `<p>a<p>b<div>c` | 容错成功；≥ 2 个块；不 panic |
| SC3-A11-8 | 实体 | `&amp;`、`&#20013;`、`&#x4E2D;`、`&nbsp;`、`&foo;`、`&#xD800;` | 前四个正确解码；后两个字面保留 + `unknown_entity_count=2` |
| SC3-A11-9 | 代码块 | `pre` 含多空格、制表、空行 | 缩进与空行逐字符保留（除换行归一） |
| SC3-A11-10 | 脚注 | 2 个 `[n]` 引用 + 文末 2 条定义 | 引用保留；2 个 `Footnote` 块；编号顺序 `1,2` |
| SC3-A11-11 | 表格 | 3×3 表格；`keep_tables=false` | 3 个 `TableRow`；关闭后 0 个 + warning |
| SC3-A11-12 | 登录墙 | 200 字 teaser + "登录后阅读全文" | `no_content`；`teaser_chars=0` |

### 5.7.4 RT-01 召回与残留计算口径

**归一化**：对 `text` 执行"`\n`→空格、连续空白折叠为单空格、`trim`、Unicode NFC"；片段同样归一化后比较，大小写不敏感。

**召回（主口径）**

- 每个 fixture `must_include` = 20 条，取自正文的连续片段（归一化后 ≥ 12 个字符且页内唯一）。
- `recall = Σ hits / 200`；RT-01 通过要求 `recall ≥ 0.95`（即 ≥ 190/200）。
- 逐页 `hits_i` 必须 ≥ 17/20，防止"9 页满分 + 1 页全失"掩盖问题。

**残留（主口径）**

- 每个 fixture `must_exclude` = 5 条，分别来自导航、页脚/侧栏、评论、广告/推荐、分享/订阅区（归一化后 ≥ 8 个字符且页内唯一）。
- `residue_chars = Σ len(片段在 text 中的全部出现)`；`residue_ratio = residue_chars / len(text)`；要求 `≤ 0.05`。
- 副口径：`excluded_hits ≤ 10/50`（即至少 40 条剥离片段完全不出现），防止"短句残留少但类型全中"。

**元数据（RT-01 原文"标题与作者非空"）**

- `title` 非空且归一后与金标相等：`10/10`。
- `byline` 非空且归一后与金标相等：`10/10`（样例集设计保证有作者信号；真实网页缺作者时按 SC3-E-24 返回 `None`，**不伪造**——见 C-6）。
- `published_at`：≥ `8/10` 与金标相等；其余可为 `None` 但必须有 `published_at_invalid`/`none` 记录。
- `language`：`10/10` 与金标相等（含 `und`）。

**快照**

- 不使用第三方快照库（C-4）。以 `expected_block_sha256` 与实现输出的块序列 `sha256` 比对；`sha256` 算法在实现阶段固定并在报告中登记（不得写"用某库默认"）。
- `REVIEW.md` 的 `verdict=fix` 计数必须为 0；人工抽检至少覆盖 10 页的"剥离区域清单"与"标题/作者来源"两项。

### 5.7.5 通过定义

1. **实现阶段必过**：`SC3-A2…SC3-A15` 全部通过，`SC3-A16` 隔离项必须通过，方可判定 T-09 达成。
2. **本轮判据**：本轮只写规格，`SC3-A1`（条款计数与类型分布）与 `SC3-A16`（隔离核对与镜像）必须通过；其余 14 项标记"未开始"，不得写成"已验证"。
3. **不得提前标完成**：任一项未通过或未验证，T-09 状态必须保持"未开始/进行中"；本规格**不修改** `docs/todo.md`（T-09 的第 59 行由编码阶段回填）。
4. **命令等价口径**：本机缺 `just`/`cargo-nextest`/`cargo-deny` 时，允许直接调用 `justfile` 等价的 `cargo …` / `python3 -B …`，但必须在报告中注明"本地等价调用"，不得写成"经 just 验证"。
5. **计数真实性**：报告中每个数字必须能由命令原文复核；条款数由附录 A 行数复核（`grep -cE '^\| SC3-E-'`）。
6. **RT-01 的成立前提**：`fixtures/web/` 10 个页面与 10 份金标全部就位、`REVIEW.md` 签署完成；缺一即 RT-01 "未成立"，不得用内联 HTML 冒充。

### 5.7.6 异常场景

1. **工具缺失（本轮已发生）**
   a. 触发条件：本机无 `just`/`cargo-nextest`/`cargo-deny`；`cargo test` exit 101。
   b. 系统行为：相关项记"未验证"并列出补齐命令；不得用 `cargo check` 冒充测试通过。
   c. 用户感知：缺口清单 + 所需命令；T-09 不得标"完成"。
2. **fixture 缺失（本轮已发生）**
   a. 触发条件：`fixtures/` 不存在，RT-01 无样例。
   b. 系统行为：`SC3-A8…A10` 全部记"未开始"；不得用 1–2 个内联样例推断召回率。
   c. 用户感知：G-1 缺口 + 建样例集的清单（§5.7.2）。
3. **依赖裁决未定**
   a. 触发条件：用户未明确回答 Q-1。
   b. 系统行为：按默认口径"零依赖手写"编写；`Cargo.toml` 不得出现第三方 HTML 库；若实现期发现手写达不到 RT-01，必须回头裁决，不得先斩后奏。
   c. 用户感知：`SC3-A4` 的 `third_party=0` 期望 + Q-1 待裁决登记。
4. **CI 结果不可读**
   a. 触发条件：已推送但本地无法读取 Actions 结论。
   b. 系统行为：只报告本地实测；CI 项记"未取得结果"，不推测绿/红。
   c. 用户感知：明确区分"本地通过 / 本地未验证 / CI 未知"。
5. **跨规格计数漂移**
   a. 触发条件：T-09 新增 `.rs` 后，T-06 的 `I-1 rust_sources=9` 与 T-08 的 41 不再相同。
   b. 系统行为：报告并列"T-06 基线 9 / T-07 23 / T-08 41 / T-09 N"；**不改动 T-06 文件**。
   c. 用户感知：四行计数并列，避免把历史基线当当前值。

---

# 6. 数据约束

> 本章只定义**逻辑约束**（业务含义、取值范围、格式、字段间关联、必填/唯一性）。**不定义**内存布局、序列化格式、索引、数据库列。

## 6.1 解析请求（ParseRequest）

1. **html_bytes**：必填；1–8,388,608 字节；0 字节返回 `empty_input`；不做任何前置转码。
2. **url**：可选；仅允许 `http`/`https` 绝对 URL；长度 ≤ 2,048 字符；不得含用户名/密码（userinfo）；不得用于网络访问。
3. **content_type**：可选；长度 ≤ 128 字符；只读取 `charset` 片段用于一致性告警。
4. **options**：必填（缺省用默认值）；字段见 §6.5；未登记字段或越界值 → `invalid_option`。
5. **调用方幂等键**：可选；本组件不存储、不比较，仅原样回填到 `stats`（若提供）。

## 6.2 元数据（Metadata）与 `sc-core::Source` 映射

1. **title**：必填（成功时）；去除首尾空白后 1–500 Unicode 字符；不得为空；站点名后缀剥离后保留主体。
2. **byline**：可选；0–100 字符；去除 `By`/`作者：`/`文/`/`撰文` 前缀；不得为"匿名"、站点名、URL 片段。
3. **published_at**：可选；`YYYY-MM-DD` 或 `YYYY-MM-DDTHH:MM:SS(Z|±HH:MM)`；范围 `1970-01-01` 至"当前年份 + 1"；保留原偏移。
4. **language**：必填；BCP-47 子集（语言 2–3 字母，可选 `-` + 2–8 位字母数字）；缺失写 `und`；统一小写。
5. **映射到 `sc-core::Source`**：

| `Metadata` 字段 | `sc-core::Source` 字段 | 归属 |
| --- | --- | --- |
| `title` | `title` | 本组件产出 |
| `byline` | `author` | 本组件产出 |
| `published_at` | `published_at` | 本组件产出 |
| `language` | `language` | 本组件产出 |
| `text` | `content_text` | 本组件产出 |
| —（不产出） | `source_id` | 调用方生成（ULID，`sc-core` 校验） |
| —（不产出） | `url` | 调用方回填 |
| —（不产出） | `content_hash` | 调用方对原始字节计算 |
| —（不产出） | `platform` | 调用方按入口填写 |

> 说明：字段名以 `sc-core` 现行模型为准；若 T-07 后续修订字段名，本表随之更新，但本组件**不构造**该实体（SC3-E-64/67）。

## 6.3 正文块（Block）

1. **kind**：必填；枚举 `Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow` 七者之一。
2. **text**：必填；0–1,048,576 字符；`Heading`/`Paragraph`/`ListItem`/`Quote`/`Footnote`/`TableRow` 去除首尾空白后非空；`CodeBlock` 允许空行但不得全为空白。
3. **level**：仅 `Heading` 使用；取值 1–6；其他类型必须为 `None`。
4. **ordered**：仅 `ListItem` 使用；布尔值；其他类型必须为 `None`。
5. **lang**：仅 `CodeBlock` 使用；可选；长度 ≤ 32 字符；来自 `class="language-x"` 或 `data-lang`，缺失为 `None`。
6. **cells**：仅 `TableRow` 使用；1–64 个单元格；每个 ≤ 4,096 字符；其他类型必须为空。
7. **顺序**：块序列必须按 DOM 文档顺序（剥离后）输出；同一位置不得出现重复块。

## 6.4 解析结果与失败（ParseOutcome / ParseFailure）

1. **ParseOutcome**：必填且互斥；`Ok(ParseDocument)` 或 `Err(ParseFailure)`；不得同时携带成功与失败信息。
2. **ParseDocument.blocks**：必填；≥ 1 块（成功时）；类型见 §6.3。
3. **ParseDocument.text**：必填；≥ 1 字符（成功时）；等于块序列按"块间 `\n`、块内保留软换行"渲染的结果。
4. **ParseDocument.confidence**：必填；整数 0–100。
5. **ParseDocument.warnings**：可选；0–200 条；每条含 `code`（登记枚举）与 `detail`（≤ 32 字符 + `…`）。
6. **ParseFailure.code**：必填；8 码之一（见 SC3-E-58）。
7. **ParseFailure.detail**：可选；≤ 200 字符；不得含正文全文、URL 全文或 HTML 片段。
8. **ParseFailure.stats**：可选；失败时尽量提供 `input_bytes`、`node_count`、`max_depth_seen`。

## 6.5 解析选项（ParseOptions）

| 字段 | 默认 | 允许范围 | 越界行为 |
| --- | --- | --- | --- |
| `max_input_bytes` | 8,388,608 | 1..=16,777,216 | `invalid_option` |
| `max_nodes` | 200,000 | 1..=1,000,000 | `invalid_option` |
| `max_depth` | 256 | 1..=4,096 | `invalid_option` |
| `max_output_chars` | 2,000,000 | 1..=10,000,000 | `invalid_option` |
| `min_text_chars` | 120 | 1..=100,000 | `invalid_option` |
| `min_confidence` | 30 | 0..=100 | `invalid_option` |
| `link_density_threshold` | 50 | 0..=100 | `invalid_option` |
| `keep_tables` | `true` | 布尔 | 类型错误即拒绝 |
| `keep_image_alt` | `true` | 布尔 | 类型错误即拒绝 |
| `keep_footnotes` | `true` | 布尔 | 类型错误即拒绝 |
| `store_raw` | `false` | 仅 `false` | 置 `true` → `invalid_option` |

> `store_raw` 是**边界声明字段**，不是功能开关：它的存在用于在类型层固定"本组件不落盘"（SC3-E-06），任何置真尝试都必须失败。

## 6.6 统计（Stats）

1. **input_bytes**：必填；等于 `html_bytes.len()`（BOM 去除前）。
2. **node_count**：必填；本次构建的 DOM 节点总数；≤ `max_nodes`。
3. **max_depth_seen**：必填；0–`max_depth`；超限时失败码为 `too_deep`。
4. **block_count**：必填；等于 `blocks.len()`。
5. **char_count**：必填；等于 `text.chars().count()`。
6. **stripped_region_count**：必填；≤ 2,000；超出时置 `truncated=true`。
7. **stripped_char_count**：必填；被剥离区域的可见文本字符数之和。
8. **unknown_entity_count**：必填；≥ 0。
9. **truncated**：必填；`stripped_regions` 或 `warnings` 被聚合/截断时为 `true`。
10. **metadata_sources**：必填；四键 `title`/`byline`/`published_at`/`language`，值为信号名或 `none`。

## 6.7 明确未定义项（不得自行编造）

1. **GBK/Shift-JIS 等非 UTF-8 编码的解码**：未定义；默认 `invalid_encoding`（Q-2）。
2. **JSON-LD（`application/ld+json`）中的作者/时间**：未定义；默认不解析（Q-3）。
3. **`<meta name="description">` 作为正文兜底**：未定义；默认不参与正文（避免把摘要当全文）。
4. **`<noscript>` 内容**：未定义；默认剥离（SC3-E-32）。
5. **`<template>` 内容**：未定义；默认剥离。
6. **数学公式（MathML/KaTeX）**：未定义；默认按其文本内容降级为 `Paragraph`，不渲染。
7. **多语言混排的语言判定**：未定义；默认只透传 `lang`。
8. **PDF/DOCX/MD/图片**：明确不属于本切片（T-10/T-13）。
9. **正文去重与跨页合并**：明确不属于本切片（F4/T-17）。
10. **原文落盘位置与格式**：明确不属于本切片（A1/A3 的 `storage.put`）。

---

# 附录 A EARS 条款索引（唯一计数口径：71 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| SC3-E-01 | 普遍型 | 处理时延与内存四项预算 | §4.1 | SC3-A13 |
| SC3-E-02 | 异常型 | 超限须记录实测并判未通过 | §4.1 | SC3-A13 |
| SC3-E-03 | 状态型 | 同输入同选项输出逐字节一致 | §4.2 | SC3-A12 |
| SC3-E-04 | 普遍型 | 上限内不 panic / 不 OOM | §4.2 | SC3-A14 |
| SC3-E-05 | 普遍型 | 日志与错误内容截断 32 字符 | §4.3 | SC3-A6 |
| SC3-E-06 | 普遍型 | 原始 HTML 不落盘、store_raw 固定 false | §4.3 | SC3-A6 |
| SC3-E-07 | 普遍型 | 公共 API 契约文档 | §4.4 | SC3-A7 |
| SC3-E-08 | 可选型 | 契约版本与向前兼容 | §4.5 | SC3-A16 |
| SC3-E-09 | 普遍型 | 零网络、零脚本执行、零 XXE | §4.3 | SC3-A6 |
| SC3-E-10 | 异常型 | 错误路径不 panic、不用 unwrap | §4.2 | SC3-A6/A14 |
| SC3-E-11 | 普遍型 | 请求四字段与默认选项 | §5.1 | SC3-A3 |
| SC3-E-12 | 普遍型 | URL 仅元数据、不抓取 | §5.1 | SC3-A6/A9 |
| SC3-E-13 | 异常型 | 空输入返回 empty_input | §5.1 | SC3-A11 |
| SC3-E-14 | 异常型 | 非 HTML 返回 not_html | §5.1 | SC3-A11 |
| SC3-E-15 | 异常型 | UTF-8 严格校验 | §5.1 | SC3-A11 |
| SC3-E-16 | 事件型 | BOM 去除与换行归一 | §5.1 | SC3-A11 |
| SC3-E-17 | 异常型 | 输入上限与解码前判定 | §5.1 | SC3-A11 |
| SC3-E-18 | 可选型 | charset 声明冲突以字节为准 | §5.1 | SC3-A11 |
| SC3-E-19 | 事件型 | 解析语义不受来源影响 | §5.1 | SC3-A9 |
| SC3-E-20 | 可选型 | 未知或越界选项拒绝 | §5.1 | SC3-A3 |
| SC3-E-21 | 事件型 | 标题候选投票与站点名后缀剥离 | §5.2 | SC3-A10 |
| SC3-E-22 | 异常型 | 标题缺失返回 title_missing | §5.2 | SC3-A11 |
| SC3-E-23 | 事件型 | 作者提取与规范化 | §5.2 | SC3-A10 |
| SC3-E-24 | 可选型 | 作者可空、不伪造 | §5.2 | SC3-A10 |
| SC3-E-25 | 事件型 | 发布时间规范化、保留偏移 | §5.2 | SC3-A10 |
| SC3-E-26 | 异常型 | 时间不可信不猜测 | §5.2 | SC3-A11 |
| SC3-E-27 | 可选型 | 语言只透传 lang、缺失 und | §5.2 | SC3-A10 |
| SC3-E-28 | 状态型 | 元数据冲突固定优先级 | §5.2 | SC3-A9 |
| SC3-E-29 | 普遍型 | 元数据来源可回溯 | §5.2 | SC3-A10 |
| SC3-E-30 | 普遍型 | 候选容器五特征评分 | §5.3 | SC3-A8 |
| SC3-E-31 | 状态型 | 语义容器优先但不豁免剥离 | §5.3 | SC3-A8 |
| SC3-E-32 | 普遍型 | 结构性剥离集合 | §5.3 | SC3-A8 |
| SC3-E-33 | 普遍型 | 区域词表整词匹配 | §5.3 | SC3-A3 |
| SC3-E-34 | 普遍型 | 禁止站点域名硬编码 | §5.3 | SC3-A6 |
| SC3-E-35 | 异常型 | 链接密度超阈值剥离 | §5.3 | SC3-A8 |
| SC3-E-36 | 事件型 | 评论区识别与剥离 | §5.3 | SC3-A8 |
| SC3-E-37 | 普遍型 | 广告位识别与剥离 | §5.3 | SC3-A8 |
| SC3-E-38 | 异常型 | 登录墙/付费墙判失败 | §5.3 | SC3-A11 |
| SC3-E-39 | 普遍型 | 页脚侧栏等五类区域剥离 | §5.3 | SC3-A8 |
| SC3-E-40 | 事件型 | 重复同构块剥离 | §5.3 | SC3-A8 |
| SC3-E-41 | 可选型 | 作者简介补全 byline 后剥离 | §5.3 | SC3-A10 |
| SC3-E-42 | 普遍型 | 剥离可解释、上限与截断 | §5.3 | SC3-A8 |
| SC3-E-43 | 异常型 | 正文为空返回 no_content | §5.3 | SC3-A11 |
| SC3-E-44 | 普遍型 | 七类块封闭 | §5.4 | SC3-A3 |
| SC3-E-45 | 事件型 | p/div/li/br 分段与软换行 | §5.4 | SC3-A11 |
| SC3-E-46 | 普遍型 | 非 pre 空白折叠与空块删除 | §5.4 | SC3-A11 |
| SC3-E-47 | 普遍型 | pre/code 空白保留边界 | §5.4 | SC3-A11 |
| SC3-E-48 | 可选型 | 脚注引用与定义块 | §5.4 | SC3-A11 |
| SC3-E-49 | 事件型 | 实体解码与码点校验 | §5.4 | SC3-A11 |
| SC3-E-50 | 异常型 | 未知实体字面保留 + warning | §5.4 | SC3-A11 |
| SC3-E-51 | 可选型 | 表格线性化为 TableRow | §5.4 | SC3-A11 |
| SC3-E-52 | 可选型 | 图片 alt 保留与装饰词丢弃 | §5.4 | SC3-A11 |
| SC3-E-53 | 异常型 | 输出字符上限 too_large | §5.4 | SC3-A11 |
| SC3-E-54 | 异常型 | 替换字符比例超 1% 判编码失败 | §5.4 | SC3-A11 |
| SC3-E-55 | 普遍型 | 脚本内容零泄漏 | §5.4 | SC3-A8 |
| SC3-E-56 | 普遍型 | 置信度 0..100 整数、无随机 | §5.5 | SC3-A12 |
| SC3-E-57 | 异常型 | 低于阈值返回失败并留 stats | §5.5 | SC3-A11 |
| SC3-E-58 | 普遍型 | 八个失败码封闭 | §5.5 | SC3-A3 |
| SC3-E-59 | 异常型 | 失败不返回半成品正文 | §5.5 | SC3-A11 |
| SC3-E-60 | 状态型 | 失败优先级固定 | §5.5 | SC3-A3 |
| SC3-E-61 | 普遍型 | stats 十项可复算 | §5.5 | SC3-A8 |
| SC3-E-62 | 可选型 | 置信度特征与权重集中登记 | §5.5 | SC3-A3 |
| SC3-E-63 | 普遍型 | 成功/失败单值枚举互斥 | §5.5 | SC3-A3 |
| SC3-E-64 | 普遍型 | 只做 HTML→文本结构 | §5.6 | SC3-A6 |
| SC3-E-65 | 普遍型 | 不做知识点抽取、不调模型 | §5.6 | SC3-A6 |
| SC3-E-66 | 普遍型 | 不写库、不联网、不读时钟 | §5.6 | SC3-A6 |
| SC3-E-67 | 普遍型 | 到 sc-core::Source 的字段映射 | §5.6 | SC3-A16 |
| SC3-E-68 | 可选型 | 裁决前零第三方依赖 | §5.6 | SC3-A4 |
| SC3-E-69 | 可选型 | 裁决后版本/许可证/传递依赖登记 | §5.6 | SC3-A5 |
| SC3-E-70 | 普遍型 | 规则集中登记、零站点字面量 | §5.6 | SC3-A6 |
| SC3-E-71 | 异常型 | 未登记依赖即判失败 | §5.6 | SC3-A4/A5 |

**类型分布（合计 71）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 29 | SC3-E-01, SC3-E-04, SC3-E-05, SC3-E-06, SC3-E-07, SC3-E-09, SC3-E-11, SC3-E-12, SC3-E-29, SC3-E-30, SC3-E-32, SC3-E-33, SC3-E-34, SC3-E-37, SC3-E-39, SC3-E-42, SC3-E-44, SC3-E-46, SC3-E-47, SC3-E-55, SC3-E-56, SC3-E-58, SC3-E-61, SC3-E-63, SC3-E-64, SC3-E-65, SC3-E-66, SC3-E-67, SC3-E-70 |
| 异常型（If） | 17 | SC3-E-02, SC3-E-10, SC3-E-13, SC3-E-14, SC3-E-15, SC3-E-17, SC3-E-22, SC3-E-26, SC3-E-35, SC3-E-38, SC3-E-43, SC3-E-50, SC3-E-53, SC3-E-54, SC3-E-57, SC3-E-59, SC3-E-71 |
| 事件型（When） | 9 | SC3-E-16, SC3-E-19, SC3-E-21, SC3-E-23, SC3-E-25, SC3-E-36, SC3-E-40, SC3-E-45, SC3-E-49 |
| 状态型（While） | 4 | SC3-E-03, SC3-E-28, SC3-E-31, SC3-E-60 |
| 可选型（Where） | 12 | SC3-E-08, SC3-E-18, SC3-E-20, SC3-E-24, SC3-E-27, SC3-E-41, SC3-E-48, SC3-E-51, SC3-E-52, SC3-E-62, SC3-E-68, SC3-E-69 |

> 计数校验：29 + 17 + 9 + 4 + 12 = 71，与附录 A 的 71 行一一对应。

---

# 附录 B 待确认项（必须由用户裁决，不得静默采纳）

| 编号 | 问题 | 默认口径（未裁决时按此编写） | 影响 |
| --- | --- | --- | --- |
| **Q-1** | **是否引入第三方 HTML 解析 crate？选哪个、版本、许可证、传递依赖？** | **不引入**。按零依赖手写 tokenizer + 简化树实现；`Cargo.toml` 不出现任何 HTML 解析库。 | 见下方五方案代价对比；这是本规格**最高优先级**裁决项。 |
| Q-2 | 是否引入编码探测/解码库（如 `encoding_rs`）以支持 GBK/Shift-JIS 等非 UTF-8 页面？ | **不引入**。只接受 UTF-8；非 UTF-8 → `invalid_encoding`，不输出乱码。 | 若批准：新增外部依赖与白名单条目；SC3-E-15/18/54 与 SC3-A11-6 期望同步改写。 |
| Q-3 | 是否允许解析 `application/ld+json`（JSON-LD）中的 `author`/`datePublished`？ | **不解析**。只读 HTML 属性与可见文本；JSON-LD 需要最小 JSON 扫描器，属额外复杂度。 | 若批准：作者/时间命中率提升，但需新增 JSON 解析规则与恶意 JSON 防护条款。 |
| Q-4 | RT-01 要求"作者非空"，而真实网页常无作者。冲突如何处理？ | **契约允许 `byline=None`（SC3-E-24）**；RT-01 的 10 个 fixture 由人工保证有作者信号，故 `10/10`。真实页面缺作者时不伪造。 | 见 C-6。若用户要求"缺作者也必须给值"，则需要新增来源优先级（如站点名）并改变"不伪造"条款。 |
| Q-5 | `fixtures/web/` 当前不存在；样例集从哪里来？ | **实现阶段自建 10 个合成 fixture**（结构等价、非真实抓取、不复制版权正文），另建 `edge/` 12 组边界输入；金标与 `REVIEW.md` 人工签署。 | 决定 RT-01 能否成立；见 §5.7.2 与 C-7。若用户提供真实页面文件，可替换并登记来源。 |
| Q-6 | 输出形态：纯文本、块序列、还是 Markdown？ | **块序列为真相源 + 纯文本 `text` 为渲染结果**；Markdown 渲染不在本切片（`sc-cli --out *.md` 由后续实现决定）。 | 若要求本切片直接产出 Markdown：新增渲染规则与转义条款（`#`、`*`、竖线等）。 |
| Q-7 | 表格与图片 alt 是否保留？ | **都保留**：`tr` → `TableRow`（单元格以竖线连接）；`img[alt]` 非装饰词 → 独立段落。 | 若关闭：SC3-E-51/52 改为剥离 + warning，正文更干净但丢失信息。 |
| Q-8 | 置信度特征、权重与默认阈值 `min_confidence=30` 是否认可？ | **认可默认值**；实现阶段用 fixture 校准权重并登记，权重和 = 1.0。 | 若要求其他阈值：SC3-E-57 与 §6.5 同步修改；阈值过低会把列表页当正文。 |
| Q-9 | 测试是否允许只读 `fixtures/web/`？T-07 的"测试无副作用"只约束 `sc-core`。 | **允许只读**；禁止任何写入；单测核心逻辑用内联 HTML，不依赖文件。 | 若要求"测试零文件 IO"：RT-01 无法用文件 fixture 成立，只能全内联，样例集失去"不同站点"意义。 |
| Q-10 | 是否允许把 `sc-parser` 从 `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 移除？ | **不移除**。入口 `src/lib.rs` 保持 ≤ 15 行，只写 `//!` 与 `pub mod …;`；业务代码放子模块；**禁止在入口写 `pub use`**（命中 `use ` 关键字）。 | 若移除：属 L2 工具层变更，需同步更新脚本自测与 T-06 的 `I-1/I-2/I-3` 登记。 |
| Q-11 | 是否把 `sc-cli parse` 子命令纳入 T-09？ | **不纳入**。T-09 只做库 + 测试；验收用 `cargo test -p sc-parser`，不依赖 CLI。 | 若纳入：范围扩到 `sc-cli` 与文件读取，需新增 CLI 契约、退出码与 `--out` 行为条款。 |
| Q-12 | 是否引入 `thiserror` / `tracing` / `insta` 以满足 `development.md` §4.1/§4.4/§6？ | **都不引入**。手写 `Display`/`Error`、用调用方观察者端口、用金标 JSON 替代 `insta`。 | 见 C-3/C-4。若批准：`external` 增加，白名单需追加，`deny.toml` 需确认许可证。 |
| Q-13 | §4.1 的性能预算（p95 200 ms / p99 400 ms / 10 页 1.5 s）是否认可？ | **认可**；实现阶段实测后按 SC3-E-02 登记是否达标。 | 若要求更严（如 p95 ≤ 50 ms）：需明确参考机与是否含文件 IO，否则不可比。 |

## Q-1 代价对比（必须显式裁决）

> 前置条件（硬）：沙箱**无外网**，`crates.io` 不可解析。任何"引入"方案都要求用户先联网执行 `cargo fetch`（或提供 vendor 目录），否则 `Cargo.lock` 无法更新、`cargo-deny` 无法验证许可证与 advisory；此时 T-09 只能停在"零依赖手写"。**版本号、传递依赖数、SPDX 许可证一律以实测为准，本表不预填数字，不得据记忆写入 `Cargo.toml`。**

| 方案 | 做法 | 收益 | 代价 / 风险 |
| --- | --- | --- | --- |
| **A. `scraper`**（CSS 选择器 + HTML5 树） | `Cargo.toml` 增 `scraper = "=X.Y.Z"` | 标准 HTML5 容错树 + CSS 选择器，正文评分与区域匹配实现最省力；社区成熟 | 传递依赖多（`html5ever`/`markup5ever`/`selectors`/`cssparser`/`tendril`/`phf`/`string_cache` 等，**数量必须实测**）；`external` 由 2 变 `2+K`，白名单需逐条登记；MSRV 需实测（T-06 锁 1.85）；许可证集合需逐项落 `deny.toml` allow 列表；CI 第 7 步 `cargo-deny` 结果本就未确认（C-11） |
| **B. `html5ever` 直接用** | `html5ever = "=X.Y.Z"` + 自写树遍历/评分 | 树构建最接近浏览器行为，容错强 | 传递依赖与 A 相近但少 `selectors/cssparser`；仍需自写区域匹配；API 学习成本高；`external` 增量仍为 `K` |
| **C. `lol_html`**（流式重写） | `lol_html = "=X.Y.Z"` | 流式、内存友好；Cloudflare 维护 | 面向"重写"而非"抽正文"，需自己维护栈与块边界；区域评分仍要自写；许可证需实测是否在 allow 列表；`external` 增量中等 |
| **D. `html5gum`**（仅 tokenizer） | `html5gum = "=X.Y.Z"` + 自写简化树 | 依赖面最小，容错 tokenizer 成熟；折中方案 | 仍要自写树构建、隐式闭合、区域评分；`external` 增量小（但非 0）；需实测 MSRV 与许可证 |
| **E. 零依赖手写（默认）** | 手写 tokenizer + 简化树 + 评分 + 序列化 | `external=2` 不变；`verify_deps`/`hygiene`/`deny` 全部不受影响；离线可开发；无许可证面 | 实现量最大（估 1,500–2,500 行：tokenizer 600–900、树 300–500、评分/剥离 300–500、序列化 200–300、测试 500+）；**不支持完整 HTML5 树构建算法**（adoption agency、foster parenting、SVG/MathML 命名空间、`<template>` 内容）；真实畸形页面结构可能失真，**RT-01 召回有达不到 95% 的风险**；需自建 12 组边界与 1000 变异语料自证 |

**默认口径**：**E（零依赖手写）**。若用户裁决"引入"，请在确认时明确写出方案字母（A/B/C/D）与"允许第三方 HTML 解析依赖"；仅回复"继续""全部按推荐"**不构成** Q-1 的裁决（默认即 E）。若实现期 E 方案的 RT-01 召回 < 95%，必须回头裁决 A–D，不得先斩后奏。

---

# 附录 C 跨规格约束与已知冲突（如实登记，不修饰）

| 编号 | 冲突/约束 | 证据 | 本规格处理 |
| --- | --- | --- | --- |
| **C-1** | `check_external_deps` 以"9 个成员之外一律视为外部依赖"判定，并由 T-08 升级为白名单双向差集（`unlisted==0 && stale==0`）；引入 HTML 解析 crate 会使 `external` 从 2 变为 `2+K` | `scripts/verify_deps.py:231-251`；`scripts/scverify/contracts.py:31-46`；`Cargo.lock` 11 包 | 裁决前不引入（SC3-E-68）；裁决后按 SC3-E-69 向白名单追加 `owner_task="T-09"`，并在报告登记实测 `K`；**本轮不改 T-06 文件** |
| **C-2** | `check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 仍包含 `sc-parser`，入口 ≤ 15 行且去注释后不得出现 `use `/`struct `/`enum `/`impl `/`trait `/`const `/`static ` | `scripts/check_repo_hygiene.py:16-18,111-137` | 入口只写 `//!` 与 `pub mod …;`；业务代码放子模块；**禁止在入口 `pub use`**；不改脚本（Q-10） |
| **C-3** | `development.md` §4.1 要求每个 crate 用 `thiserror` 定义错误、§4.4 要求 `tracing` 字段化日志；两者均为第三方 crate，不在白名单 | `docs/development.md:110,131-134`；`contracts.py:31-46` | 默认零依赖：手写 `Display`/`Error` + 调用方观察者端口；偏差在实现报告登记（Q-12） |
| **C-4** | `development.md` §6 要求解析结果用 `insta` 快照；`insta` 为第三方 dev 依赖，且 `check_dev_edges` 要求 `dev_edges=0` | `docs/development.md:158`；`scripts/verify_deps.py:215-225` | 用金标 JSON + 块序列 `sha256` 比对替代 `insta`；测试不引入任何 dev 依赖（Q-12） |
| **C-5** | T-06 A10 的 `I-1 rust_sources=9` 是 2026-11-16 基线；T-07 实测 23、T-08 实测 41；T-09 新增 `.rs` 必然再次改变计数 | T-06 spec §5.6.2；T-07/T-08 报告 | 不改 T-06 文件；报告并列"9 / 23 / 41 / N"四行；脚本是动态计数，不会因新增文件变红 |
| **C-6** | RT-01 原文判定"标题与作者非空"，而真实网页常缺作者；SC3-E-24 又要求"可空、不伪造" | `docs/development.md:170`；本规格 SC3-E-24 | 契约允许 `None` + warning；RT-01 的 10 个 fixture 由人工保证作者信号，故 `10/10`；报告必须写"样例集保证，不代表真实网页覆盖率"（Q-4） |
| **C-7** | `fixtures/` 当前不存在（0 文件），RT-01 原文"`fixtures/web/` 下 10 个不同站点页面"无法直接执行；合成 fixture 也不能声称"真实站点" | `ls fixtures`；`docs/development.md:170` | 实现阶段自建 10 合成页 + 12 边界用例；报告写"合成 fixture，非真实站点抓取"；RT-01 未成立前 `SC3-A8…A10` 记"未开始"（Q-5） |
| **C-8** | `architecture.md` §4.1 的采集链路显示原文经 `storage.put` 上传云 Storage（A1/A3），与本组件"不落盘"边界需明确分工 | `docs/architecture.md:121-140`；本规格 SC3-E-06 | 原文落盘归 A1/A3；本组件永不落盘、不持有原文；`ParseDocument` 不含原始字节 |
| **C-9** | `architecture.md` A6 同时含 PDF/DOCX/MD/图片预处理；T-09 只做网页 | `docs/architecture.md:57`；`docs/todo.md:59-63` | 本切片只处理 `text/html`；PDF/DOCX/MD 归 T-10、图片归 T-13；边界见 §1.4 |
| **C-10** | `development.md` §3.1 把 `sc-cli parse` 列为高频命令，但 T-09 的 crate 只有 `sc-parser` | `docs/development.md:92`；`docs/todo.md:59` | T-09 不纳入 CLI（Q-11）；RT-01 用 `cargo test` 取证；CLI 契约另立任务 |
| **C-11** | 本机 `cargo test` exit 101（`/dev/null` 权限链接失败）；缺 `just`/`cargo-nextest`/`cargo-deny`；沙箱无外网；CI 第 7 步 `cargo-deny@0.21.0` 结果未取得 | T-07/T-08 报告；本轮实测 | `SC3-A2/A3/A8…A15` 在本机多半只能记"未验证"；依赖引入方案在离线环境**不可执行**（Q-1 前置条件）；不假设 CI 已绿 |
| **C-12** | `deny.toml` 的 allow 列表为 MIT / Apache-2.0 / Apache-2.0 WITH LLVM-exception / BSD-2-Clause / BSD-3-Clause / ISC / Unicode-3.0 / Zlib；任何新增依赖的许可证必须 ⊆ 该列表，否则需改 `deny.toml`（属 T-06 范围） | `deny.toml:8-17` | Q-1 裁决时逐项核对 SPDX；不在 allow 列表内则必须新增裁决，不得改 `deny.toml` 绕过 |

---

# 附录 D 编写期自检（真实核对留痕）

| 核对项 | 方法 | 结果 |
| --- | --- | --- |
| 条款编号连续 | `grep -cE '^\| SC3-E-' docs/specs/sc_parser/spec.md` | 71（落盘后复核） |
| 类型分布一致 | 附录 A 类型列分项计数 | 29 / 17 / 9 / 4 / 12 = 71（落盘后复核） |
| 正文条款与附录一一对应 | 抽取正文 `（SC3-E-NN）` 与附录 A 编号做集合差 | 差集为空（落盘后复核） |
| 与 T-06 编号空间隔离 | 检查附录 A 编号前缀均为 `SC3-E-` | 71/71；未使用 `A1–A12` 作为验收编号 |
| 与 T-07/T-08 编号空间隔离 | 检查本文件不定义 `SC-E-` / `SC2-E-` 条款 | 0 条；仅以规格路径引用 |
| 未编造 fixture | 检查 `fixtures/` 是否存在 | 不存在（0 文件）；§5.7.2 登记为缺口 G-1，未写成"已有" |
| 未默认引入 HTML 解析库 | 检索 `Cargo.toml` 与 `Cargo.lock` | `sc-parser` 仅 `sc-core`；外部包仍为 `redb`/`libc`（未改动） |
| 未改动前序文件 | 落盘前 11 个 sha256 已登记；落盘后复核 | 见附录 E |
| 文档镜像 | `cmp` 两处副本 | 逐字节一致（落盘后复核） |
| `.rs` 计数未因写规格变化 | `find crates -name '*.rs' \| wc -l` | 41（落盘后复核） |

---

# 附录 E 与前序基线的隔离核对清单

> **落盘前基线（完整 sha256，2026-11-19 实测）**

| 文件 | sha256 |
| --- | --- |
| `docs/specs/workspace_skeleton/spec.md` | `49815440d92b5893d70785d33faada6ff9c81c83e36c0a6a600494c2d7aea4d8` |
| `docs/specs/workspace_skeleton/design.md` | `bbc4cedccab81045b05b325c17dd008a523ce2bd98096c7b69d9cc883ec2e570` |
| `docs/specs/workspace_skeleton/tasks.md` | `db014f42a5c37b380a90c1342c2252ab730b81c5ad34aceb1cdbb1b47cc8bda6` |
| `docs/specs/sc_core_domain/spec.md` | `3b1ba9716eb29bce26a3f24c723e36288b8a9eaf60a0b670feaa2b795ac03603` |
| `docs/specs/sc_core_domain/design.md` | `63404abf5e59b973125e8f153dedd9e00cfd457bf76a15d064fa036f89a847de` |
| `docs/specs/sc_core_domain/tasks.md` | `687421b3a8f07bb4a1c77d8febc59507f9e4f2e4a13d7f5bed22efe8be54434d` |
| `docs/specs/sc_core_domain/report.md` | `bceb42951060471a971f03f5e9dd4f4a15975c7a2cc7759e08e3c6f475d3e2b3` |
| `docs/specs/sc_store/spec.md` | `5a10b4f6efe9781b4e60103b18710e3bc99c54e3d5ae73e12dfa02aefa33fe64` |
| `docs/specs/sc_store/design.md` | `a0b1f3c510f8eea8689a7f2ac7d013defb1bfc6886cca191c300e02236503b39` |
| `docs/specs/sc_store/tasks.md` | `e755fc0a0af871525b0be36f489875a946383d39a4d666e51b2721933bb8bb0f` |
| `docs/specs/sc_store/report.md` | `c4d50b7ad6c841ab1a90d0b73f996512213b149e325180e71bbd6b7e59c57db2` |

**镜像一致性**

| 目录 | 文件 | `docs/specs` ↔ `.codeartsdoer/specs` |
| --- | --- | --- |
| `workspace_skeleton` | `spec.md` / `design.md` / `tasks.md` | 逐字节一致（`cmp` 无输出） |
| `sc_core_domain` | `spec.md` / `design.md` / `tasks.md` | 逐字节一致（`report.md` 无镜像） |
| `sc_store` | `spec.md` / `design.md` / `tasks.md` | 逐字节一致（`report.md` 无镜像） |
| `sc_parser` | `spec.md` | **本规格创建，两侧必须逐字节一致** |

**不动清单（本轮）**：`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`、`docs/todo.md`、前序三个 spec 目录。

---

# 附录 F 缺口登记（如实列出，不做修饰）

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| G-1 | `fixtures/web/` 不存在 | 0 文件（`ls fixtures` → No such file or directory） | RT-01 无法成立；`SC3-A8…A10` 只能"未开始"；实现阶段必须先建样例集 |
| G-2 | `cargo test` 本机 exit 101 | `/dev/null` 权限链接失败 | `SC3-A2/A3/A11/A12/A14` 本机不可取证，只能转 CI 或修复环境 |
| G-3 | `just` / `cargo-nextest` / `cargo-deny` 缺失 | 未安装 | `SC3-A7/A15` 只能本地等价调用；`cargo-deny` 许可证验证不可执行 |
| G-4 | 无外网 | `crates.io` 不可解析 | Q-1 的任何引入方案无法在离线环境验证；零依赖方案是唯一可推进路径 |
| G-5 | CI 第 7 步 `cargo-deny@0.21.0` 结果未取得 | 未读取 Actions 结论 | 不得假设已绿；依赖治理结论待补 |
| G-6 | `sc-parser` 入口仍受骨架期限制 | `SKELETON_PHASE_CRATES` 含 `sc-parser`，入口 ≤ 15 行 | 业务代码必须放子模块；入口只写 `pub mod`（Q-10） |
| G-7 | 真实站点覆盖为零 | 无任何真实页面 fixture | RT-01 只能证明"结构等价样例上的召回"，不能证明"对全网 95%"；报告必须如实写 |
| G-8 | 编码面只覆盖 UTF-8 | GBK 等非 UTF-8 一律失败（Q-2 默认） | 中文存量页面（老站点）无法解析；需用户裁决是否引入解码库 |