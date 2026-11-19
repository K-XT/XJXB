# 需求规格 · sc-store 存储访问首个切片（T-08）

> 版本：v1.0 ｜ 2026-11-19 ｜ 状态：**待用户确认** ｜ EARS 条款：**56 条**（`SC2-E-01…SC2-E-56`，连续编号；类型分布见附录 A）
> 特性锚点：**F9**（Agent 编排的配额闸门与运行轨迹持久化）；间接承载 **F1/F5** 的落库与增量挂载数据（对应 `docs/todo.md` §2.1 的 T-08）
> 关联：`docs/project-overview.md` §5 F9/§8 硬约束 4–5 · `docs/architecture.md` §2 A3/A9、§4.3、§5.1、§5.2、§7、§8 · `docs/development.md` §1.2、§2、§4.1–§4.5、§6、§8 · `docs/agent.md` §2 R1/R3、§5.3
> 上游规格：`docs/specs/workspace_skeleton/spec.md` v1.2（44 条基线 + N1/N2）· `docs/specs/sc_core_domain/spec.md` v1.1（54 条 SC-E）
> **隔离声明（硬约束）**：
> 1. 本规格使用**独立编号空间**：EARS 条款 `SC2-E-01…SC2-E-56`、验收项 `SC2-A1…SC2-A14`、待确认项 `Q-1…Q-12`、冲突项 `C-1…C-10`。**不复用也不改写** T-06 的 `A1–A12`、44 条基线、`N1/N2`、`S-01…S-10`，以及 T-07 的 `SC-E-01…SC-E-54`、`SC-A1…SC-A14`、`Q-1…Q-11`、`C-1…C-5`。
> 2. 本规格**不得改动** `docs/specs/workspace_skeleton/`、`docs/specs/sc_core_domain/`、`.codeartsdoer/specs/workspace_skeleton/`、`.codeartsdoer/specs/sc_core_domain/` 下任何文件。落盘前基线（sha256，2026-11-19 实测）：
>    - `workspace_skeleton/spec.md = 49815440…7aea4d8`、`design.md = bbc4cedc…ec2e570`、`tasks.md = db014f42…cc8bda6`（权威目录与镜像逐字节一致）；
>    - `sc_core_domain/spec.md = 3b1ba971…ac03603`、`design.md = 63404abf…a847de`、`tasks.md = 687421b3…e54434d`、`report.md = bceb4295…3e2b3`（权威目录与镜像前三个文件一致；`report.md` 无镜像）。
> 3. 本规格**只描述"做什么"**，不创建、不修改任何工程源码；实现归后续编码阶段。
> 4. 本规格**不假设**已有云表 SDK、`redb`、`serde`、`thiserror` 或任何第三方 crate；`redb` 是否引入列为**待用户裁决项 Q-1**，未裁决前不得写入 `Cargo.toml`。
>
> **起始状态（2026-11-19 实测，以此为准）**：
> - `crates/sc-store/src/lib.rs` 为 **3 行** `//!` 职责注释；`crates/sc-store/Cargo.toml` 只有 `sc-core`、`sc-gateway` 两条 workspace 依赖；
> - 仓库共 **23 个 `.rs`**（`crates/sc-core` 内 15 个，其余 8 个 crate 各 1 个入口）；`Cargo.lock` 为 **9 个成员 / 0 个外部包**；
> - `scripts/verify_deps.py` 的 `check_external_deps` 以"成员集合之外一律视为外部依赖"判定，当前 `external=0`；
> - `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 仍包含 `sc-store`，其入口受 `ENTRY_MAX_LINES=15` 与业务关键字限制（`use `/`struct `/`enum `/`impl `/`trait `/`const `/`static `）；
> - T-06 状态 **75%**（AC-07/08/09 待 CI；本机缺 `just`/`cargo-nextest`/`cargo-deny`）；T-07 状态 **93%**（13/14 项 SC-A 已验证，**SC-A12 待 CI 第 12 步复跑**，本机 `cargo test` 因 `/dev/null` 权限链接失败 exit 101）；
> - CI 第 7 步曾因 `cargo-deny 0.16.3` 无法解析 `RUSTSEC-2026-0480` 失败，已升级 `0.21.0` 并推送（commit `6466c7d`），**结果尚未确认，不得假设已绿**。
>
> 范围：只覆盖"云表 CRUD 抽象 + 本地缓存 + 积分账本"三块能力的需求与验收口径；**不含**表结构迁移工具、离线同步引擎、订阅计费策略、Agent 编排逻辑、任何 prompt 构造。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责以幂等、可审计的方式封装云表读写、本地缓存与积分账本，为上层提供唯一存储访问入口。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 实体写入请求 | `sc-tools` / `sc-agent` / `sc-ingest` / `sc-cli` | 已由 `sc-core` 校验通过的 `Kp` / `KnowledgeNode` / `Source` 等值与幂等键 |
| I-2 | 实体读取请求 | 同上 + 后续 UI 数据面 | 表名标识、主键、查询条件、分页参数、期望 schema 版本 |
| I-3 | 积分记账请求 | `sc-gateway`（决定何时记、记多少） | `run_id`、`step`、`tool`、模型标识、金额、方向、幂等键、`request_id` |
| I-4 | 云表响应 | `sc-gateway`（经桥访问云 Database） | 行数组、影响行数、云错误码与 `X-Request-Id` |
| I-5 | 缓存配置 | 部署配置 / 调用方 | 缓存目录、容量上限、TTL、格式版本 |
| I-6 | 授权会话状态 | `sc-gateway`（`auth.session`） | 是否已登录、`userId`；写路径的前置条件 |

> 本组件**没有**用户直接操作入口：所有调用都发生在进程内，且必须经过上层 crate 或 `sc-gateway`。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 查询结果行 | 上层 crate | 已反序列化并经 `sc-core` 重新校验的实体值或行投影 |
| O-2 | 写操作结果 | 上层 crate | 影响行数、乐观锁后的新版本号、是否命中幂等（`duplicate`） |
| O-3 | 账本条目与余额 | `sc-gateway` / `sc-agent` / UI 积分明细 | 追加式条目、按 `run_id` 聚合的消耗、当前余额 |
| O-4 | 缓存状态 | 上层 crate / 日志 | 命中 / 未命中回源 / 过期 / 损坏重建 / 降级直连 |
| O-5 | 存储错误值 | 上层 crate / UI 错误映射 | 单一 `StoreError` 枚举，稳定错误码 `store.*`，保留 `request_id` |

## 1.4 职责边界

**本组件负责：**

1. 表访问的**唯一出口**：表名标识、条件构造、分页、乐观锁版本递增、批量原子性、幂等键去重。
2. 本地缓存的**加速层**：只缓存可重建数据，缓存失败必须降级而不是阻断。
3. 积分账本的**持久化与余额约束**：append-only、幂等、余额非负、审计字段完整、冲正而非改写。

**本组件不做以下事项（其中第 2–4 条为与 `sc-core` / `sc-gateway` 的硬边界）：**

1. **不写业务 SQL、不做跨表 join**：跨实体一致性由上层按工具语义组织；本组件不提供"业务查询语言"。
2. **不重复 `sc-core` 的业务规则**：字段长度、枚举取值、难度范围、引用长度、树结构（父存在、无环、路径一致、同级标题唯一）、ID 格式与 Nil 判定，全部由 `sc-core` 判定；本组件只做**存储形态检查**（见 SC2-E-49）。
3. **不定义领域实体**：不新增 `Kp`/`Node`/`Source` 等类型的镜像结构；写入参数必须是 `sc-core` 的已校验类型或其 ID newtype（SC2-E-10）。
4. **不决定积分消耗、不做余额预检策略**：何时扣、扣多少、何时暂停任务归 `sc-gateway`/`sc-agent`；本组件只提供"扣减必须满足余额非负"的持久化约束（SC2-E-40）。
5. **不做重试与错误分类策略**：重试次数、退避、可重试性判定归 `sc-gateway`（SC2-E-54）；本组件只把云错误映射为 `StoreError` 并标注 `retryable`。
6. **不持有云 SDK、endpoint、API Key、网络客户端**：云访问只能经 `sc-gateway` 提供的端口（SC2-E-52）。
7. **不做表结构迁移工具**：不生成 DDL、不自动改云端表；schema 版本只做读取兼容判定（SC2-E-55/56）。
8. **不缓存真相源**：`credit_ledger`、`decision_log`、业务主表不得作为缓存白名单成员（SC2-E-23）。
9. **不实现离线同步引擎**：不解决多端合并、冲突自动消解；冲突必须显式返回（SC2-E-15，见 C-6）。
10. **不新增 crate、不改 workspace 成员**：仍为 9 个成员；`sc-store` 只允许依赖 `sc-core`、`sc-gateway`（外加 Q-1 裁决后的存储 crate）。
11. **不改动 T-06/T-07 规格文件与既有校验脚本的判定语义**：若实现确需改 `scripts/`，必须先提修订申请（见 C-2、Q-11）。

> 边界判定口径：**凡是"回答某条业务规则是否成立"的判定，必须留在 `sc-core`；凡是"如何把已成立的事实可靠地存下来、读回来、记上账"的职责，才属于本组件。**

---

# 2. 领域术语

**云表（Cloud Table）**
: 由 WorkBuddy 云 Database 承载、经云桥访问的逻辑表；本项目已知表名见 `architecture.md` §4.3 的关系图。

**存储访问（A9）**
: `architecture.md` §2 定义的组件，对应 `sc-store` crate；职责为云表读写封装、本地缓存、积分账本，明确不写业务 SQL。

**行信封（Row Envelope）**
: 本组件对"一行数据"的最小通用包装：主键、版本、更新时间、schema 版本、载荷；用于统一乐观锁与兼容判定，不描述任何业务列语义。

**存储投影（Projection）**
: 从一行中截取给某个读取场景使用的字段子集；投影名进入缓存键，避免不同投影互相覆盖。

**幂等键（idempotency_key）**
: 调用方为"同一业务动作"提供的稳定字符串；同一键重复投递只允许产生一次有效写入或一条有效账本条目。

**乐观锁版本（version）**
: 行级单调递增整数；更新必须携带期望版本，成功后版本递增 1，不匹配即冲突。

**本地缓存（Local Cache）**
: 位于本机、可在丢失后重建的加速数据；不是真相源，读不到时回源，写失败不得阻断主流程。

**缓存键（cache_key）**
: 由"格式版本 + 表标识 + 主键 + 投影名"四段构成的字符串；缺任一段的键不允许使用。

**格式版本（format_version）**
: 缓存文件或本地账本文件的二进制格式编号；不匹配时整份丢弃重建，不做就地升级。

**积分（credit）**
: 云服务的模型计费单位，非货币；本规格要求以整数表示，禁止浮点。

**账本条目（ledger entry）**
: `credit_ledger` 中的一条不可修改的记录，描述一次扣减、补记或冲正及其发生后的余额。

**扣减（debit）**
: 使余额减少的账本条目；必须携带 `run_id`、`step`、`tool`、`request_id` 以便回溯。

**冲正（reversal）**
: 为撤销某次扣减而追加的反向条目，引用原条目 ID；原条目保留，余额由聚合结果体现。

**余额（balance）**
: 账本条目按时间与序号聚合后的结果；必须始终非负。

**待补记队列（pending ledger queue）**
: 模型调用已成功但账本写入失败时的本地暂存记录；补记成功后清除，用于防止积分漏记。

**存储形态检查（Storage-shape Check）**
: 仅判断"能否安全落库/出库"的检查（非空、长度上限、ID 文本形态、schema 版本）；与 `sc-core` 的业务语义校验严格区分。

**待确认项（Q-n）**
: 必须由用户裁决后才能进入实现的取舍点；未裁决前按"默认口径"编写，但不得静默视为已确认。

**验收证据**
: 可复现命令 + 真实退出码 + 真实计数；不接受"看起来没问题""基本可用"等口头结论。

---

# 3. 角色与边界

## 3.1 核心角色

- **开发者**：在 `crates/sc-store` 内实现本规格，按 `SC2-A` 清单自检；不越界实现 `sc-core` 的业务规则，不擅自引入第三方 crate。
- **AI 协作者**：先读本规格与 `architecture.md` §5/§7/§8 再动手；触碰依赖、公共 API 形态、账本语义前先给方案等确认（`agent.md` §5.3）。
- **评审者**：核对依赖边与外部包计数、缓存是否被当成真相源、账本是否可被改写、是否改动 T-06/T-07 冻结文件与校验脚本判定逻辑。

## 3.2 外部系统

- **`sc-core`（A7）**：提供实体类型、ID newtype、`DomainError` 与树结构校验；`sc-store` 单向依赖它，不反向。
- **`sc-gateway`（A3）**：提供云桥访问端口（`db.select/insert/update/delete`、`auth.session`）与 `GatewayError` 映射；`sc-store` 单向依赖它。**当前 `sc-gateway` 仅有 3 行职责注释，端口尚未定义（见 Q-4）。**
- **云 Database（经云桥 A2）**：承载业务表与（待裁决的）`credit_ledger`；不支持时延与字段语义假设（见 Q-2）。
- **本地文件系统**：承载缓存文件；是否使用 `redb` 待裁决（Q-1）。
- **Rust 工具链（cargo / rustfmt / clippy）**：编译与静态检查；版本由 `rust-toolchain.toml` 锁定 1.85。
- **Python 3 校验器（`scripts/*.py`）**：依赖方向、仓库卫生与 CI 契约校验；只读调用，不作为 `sc-store` 的运行时依赖。
- **GitHub Actions**：执行门禁；本轮不假设 CI 已绿（见 C-10）。

## 3.3 交互上下文

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

actor 开发者 as Dev
actor "AI 协作者" as AI
actor 评审者 as Rev

rectangle "sc-store（A9 存储访问）" as Store {
}

node "sc-tools / sc-agent\nsc-ingest / sc-cli" as Upper
node "sc-core（A7）\n实体 · ID · DomainError" as Core
node "sc-gateway（A3）\n云桥端口 · 错误映射" as Gw
node "云 Database\n（经 A2 云桥）" as Cloud
node "本地文件系统\n缓存 / 待补记队列" as Disk
node "Rust 工具链\ncargo / clippy" as Toolchain
node "GitHub Actions" as CI

Upper --> Store : 实体读写 / 账本查询
Store --> Core : 复用实体、ID、DomainError
Store --> Gw : db.* / auth.session
Gw --> Cloud : 表名 + 条件
Store --> Disk : 缓存读写（可降级）
Dev --> Store : 实现 / 自检
AI --> Store : 实现 / 自检
Rev --> Store : 依赖与账本复核
CI --> Toolchain : 门禁
@enduml
```

图中只画组件与外部的交互，不画 `sc-store` 内部模块；不出现具体表结构、列名与接口参数。

---

# 4. DFX 约束

> 本章 8 条均为 EARS 条款（`SC2-E-01…SC2-E-08`），验收落点见 §5.5。

## 4.1 性能

1. **自身开销上限（SC2-E-01）**：The sc-store shall 在 release 构建、8 核 / 16 GB 参考机上，把"不含云桥与网络"的自身处理时延控制在：缓存命中读取 p95 ≤ 2 ms、单条 CRUD 编解码与条件构造 p95 ≤ 10 ms、100 行批量写入自身处理 ≤ 50 ms、账本追加 p95 ≤ 5 ms。
   a. 验收条件：`SC2-A12` → 以固定语料重复 1000 次取 p95；四项分别打印 `cache_hit_p95_ms`、`crud_p95_ms`、`batch100_ms`、`ledger_append_p95_ms`；任一项超限即判该项不通过。
2. **超限如实登记（SC2-E-02）**：If 任一时延指标超过 SC2-E-01 的上限，then 验收报告 shall 记录实测数值、样本量、构建 profile 与测量边界（是否含文件系统缓存），并将该项判为"未通过"，不得写"接近预算"。
   a. 验收条件：`SC2-A12` → 报告中存在 `实测值` 与 `budget` 两列；缺失任一列即判失败。

> 性能口径说明：经云桥到云 Database 的端到端时延由 `sc-gateway` 的超时约束（`architecture.md` §5.2：普通调用 30 s）负责，**不计入**本组件的性能预算；本组件只对自己消耗的 CPU 与本地 IO 负责。若用户要求端到端时延，须新增裁决项，不得沿用本节数值。

## 4.2 可靠性

3. **重复请求结果一致（SC2-E-03）**：While 同一幂等键与同一载荷被重复投递，the sc-store shall 返回逐字节一致的结果（同一行版本、同一 `ledger_id`、同一 `duplicate` 标记），不产生第二条有效记录。
   a. 验收条件：`SC2-A8` → 重复投递 100 次，输出序列 `sha256` 单一；行数与账本条目数均不增长。
4. **缓存丢失不丢数据（SC2-E-04）**：The sc-store shall 在缓存被清空、损坏或目录不可写时，仍能从云表读回与清空前一致的业务数据（以主键集合与内容哈希比对）。
   a. 验收条件：`SC2-A11` → 清空缓存前后两次读取结果的 `sha256` 相同；缓存目录设为只读时主流程仍返回成功。

## 4.3 安全性

5. **日志最小暴露（SC2-E-05）**：The sc-store shall 在日志、错误消息与 `Display` 输出中把正文、URL、定义等用户内容截断到不超过 32 个 Unicode 字符并追加 `…`，且不得输出 prompt 全文。
   a. 验收条件：`SC2-A6` → 500 字符输入触发错误时，日志中该内容片段长度 ≤ 33 字符；`SB_TRACE_PROMPT` 未开启时 prompt 关键字命中数为 0。
6. **无凭据面（SC2-E-06）**：The sc-store shall 不包含任何 API Key、Token、云服务 endpoint、`createWorkBuddyCloud`、`/.cloud/llm/` 或 `http(s)://` 字面量。
   a. 验收条件：`SC2-A6` → 上述关键字在 `crates/sc-store/src` 的命中数为 0。

## 4.4 可维护性

7. **公共 API 契约文档（SC2-E-07）**：The sc-store shall 为每个公共类型、公共常量与公共入口提供 `///` 文档注释，并显式写明"是否有副作用、是否幂等、失败时是否已产生部分写入"。
   a. 验收条件：`SC2-A7` → `cargo clippy -p sc-store --all-targets -- -D warnings` 通过，且 `#![deny(missing_docs)]` 生效后无告警。
8. **格式版本与不兼容处理（SC2-E-08）**：The sc-store shall 为缓存文件与本地账本文件（若采用本地账本）写入 `format_version`；启动读取时版本不匹配或校验失败，必须整份丢弃重建并输出一条 `cache_format_reset` 日志，禁止就地迁移或部分读取。
   a. 验收条件：`SC2-A11` → 手工把版本号改为未来值后启动，输出 `cache_format_reset` 且缓存被重建；业务读取结果仍与重建前一致。

## 4.5 兼容性

> 兼容性另由 `SC2-E-55`（schema 版本判定）与 `SC2-E-56`（向前兼容）约束，见 §5.4。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。每条规则后的 `SC2-Ax` 为验收落点。

## 5.1 云表 CRUD 抽象

### 5.1.1 业务规则

1. **单一存储出口（SC2-E-09）**：The sc-store shall 是 workspace 内唯一调用云桥 `db.select/insert/update/delete` 的 crate；`sc-tools`、`sc-agent`、`sc-cli` 不得绕过本组件直接调用 `db.*`。
   a. 验收条件：`SC2-A4` → 在 `crates/{sc-tools,sc-agent,sc-cli}/src` 检索 `db.select|db.insert|db.update|db.delete`，命中数为 0；`sc-store` 内命中数 > 0。
2. **只接受已校验实体（SC2-E-10）**：When 接收写入请求，the sc-store shall 要求载荷为 `sc-core` 的已校验类型（`Kp` / `KnowledgeNode` / `Source` 等）或 `sc-core` 的 ID newtype；不得接受 `HashMap<String, String>`、`serde_json::Value`、裸 `String` 作为实体载荷。
   a. 验收条件：`SC2-A3` → 公共写入口签名扫描中，上述三类"无类型载荷"参数出现次数为 0；正向用例以 `Kp` 值写入成功。
3. **表名与字段名集中登记（SC2-E-11）**：The sc-store shall 把表标识、字段标识与投影名集中登记在单一模块；调用方只能引用登记常量或枚举，不得在业务代码中出现字面量表名。
   a. 验收条件：`SC2-A6` → 除登记模块外，`crates/sc-store/src` 中表名字面量命中数为 0；未登记表标识的查询返回 `StoreError::UnknownTable`。
4. **禁止无界查询（SC2-E-12）**：If 一次查询既无条件也未显式声明全表扫描，或声明了全表扫描但缺少 `limit`，then the sc-store shall 返回 `StoreError::UnboundedQuery`，不向云端发出请求。
   a. 验收条件：`SC2-A3` → 无条件 + 无 `limit` 的调用返回该变体；捕获到的下游调用次数为 0。
5. **分页上限（SC2-E-13）**：The sc-store shall 默认 `limit=200`，单次上限 `1000`；请求超过上限时返回 `StoreError::LimitExceeded { max: 1000, actual }`，不得静默截断。
   a. 验收条件：`SC2-A3` → `limit=1000` 通过、`1001` 返回该变体；未传 `limit` 时实际请求值为 200。
6. **插入幂等（SC2-E-14）**：When 插入一行且幂等键已存在，the sc-store shall 返回既有行与 `duplicate=true`，并且不产生第二行。
   a. 验收条件：`SC2-A8` → 同一幂等键插入 100 次，行数为 1、返回的 `row_version` 与首次一致、第 2–100 次均 `duplicate=true`。
7. **更新带期望版本（SC2-E-15）**：The sc-store shall 要求每次更新携带 `expected_version`；版本不匹配时返回 `StoreError::VersionConflict { expected, actual }`，不得覆盖他人写入。
   a. 验收条件：`SC2-A9` → 两个写者基于同一版本并发更新，恰 1 次成功、1 次返回该变体；成功后 `version = expected + 1`。
8. **影响行数为 0 不得成功（SC2-E-16）**：If 更新或删除的影响行数为 0，then the sc-store shall 返回 `StoreError::NotFound` 或 `VersionConflict`，不得返回 `Ok(0)` 冒充成功。
   a. 验收条件：`SC2-A9` → 对不存在主键执行更新，返回 `NotFound`；`is_ok()` 为 false。
9. **批量写原子性（SC2-E-17）**：When 提交批量写入，the sc-store shall 保证全成功或全不生效；任一行失败时返回 `StoreError::BatchFailed { failed_index, cause }`，且已写行必须回滚或从未提交。
   a. 验收条件：`SC2-A9` → 100 行批量中第 50 行注入冲突，结束后表内新增行数为 0，`failed_index=49`（0 基）。
10. **云错误映射（SC2-E-18）**：When 云表返回错误，the sc-store shall 按错误码前缀映射为 `StoreError` 变体并保留 `request_id`；不得把云错误拼成自由文本。
    a. 验收条件：`SC2-A3` → 构造 `auth_`、`request_`、`quota_`、`internal_` 四类云错误，分别得到 `NotAuthenticated`、`BadRequest`、`QuotaExhausted`、`Upstream { request_id }`，且 `request_id` 非空。
11. **不做业务查询（SC2-E-19）**：The sc-store shall 不实现 join、子查询、聚合 SQL 与业务条件语言；跨表组合只能由上层多次调用或经已登记的批量入口完成。
    a. 验收条件：`SC2-A6` → 源码中 `join`、`group by`、`having`、`select ... from ... where` 形态的 SQL 字符串命中数为 0。
12. **删除语义（SC2-E-20）**：Where 用户批准软删除（见 Q-10），the sc-store shall 只提供软删除入口（写删除时间戳），并可读取"含已删除"与"不含已删除"两种视图；未裁决前不得暴露硬删除 API。
    a. 验收条件：`SC2-A3` → 删除后默认读取返回 `NotFound`，"含已删除"视图可见该行且带删除标记；公共 API 中无硬删除符号。
13. **脏行不得静默修正（SC2-E-21）**：If 读出的行无法通过 `sc-core` 的实体校验，then the sc-store shall 返回 `StoreError::CorruptRow { table, row_id, domain_code }`，不得丢弃该行后返回"部分成功"，也不得自动补齐字段。
    a. 验收条件：`SC2-A3` → 注入一条 `canonical_name` 为空的行，读取返回该变体且 `domain_code="domain.empty_field"`；同批其他行不返回。
14. **写路径顺序（SC2-E-22）**：While 一次写操作完成，the sc-store shall 先提交云表，成功后再失效相关缓存；云表失败时不得先改缓存。缓存失效失败时不得回滚已提交写，但必须把相关键标记为过期并记录。
    a. 验收条件：`SC2-A11` → 注入"云写成功 + 缓存失效失败"，读取时命中过期标记并回源，返回值为新值；日志含 `cache_invalidate_failed`。

### 5.1.2 交互流程

```plantuml
@startuml
actor "上层 crate\n（sc-tools / sc-agent）" as Caller
participant "sc-store\nCRUD 门面" as Store
participant "sc-gateway\n云桥端口" as Gw
participant "云 Database" as Cloud
participant "本地缓存" as Cache

Caller -> Store : 请求（表标识 + 条件/载荷 + 幂等键 + expected_version）
Store -> Store : 存储形态检查 + 参数边界校验
Store -> Gw : db.select / db.insert / db.update / db.delete
Gw -> Cloud : 表名 + 条件
Cloud --> Gw : 行数组 / 影响行数 / 错误码
Gw --> Store : 结果或 StoreError
Store -> Store : 反序列化 + 交 sc-core 重新校验（读取路径）
Store -> Cache : 失效相关键（写路径，失败可降级）
Store --> Caller : 行 / 影响行数 / duplicate / StoreError
@enduml
```

图中不出现内部模块划分、不出现具体字段名与列类型；"交 `sc-core` 重新校验"只表达职责边界，不代表调用内部函数。

### 5.1.3 异常场景

1. **云端不可用（SC2-E-18）**
   a. 触发条件：桥接窗口离线、云返回 `internal_` 或超时。
   b. 系统行为：返回 `StoreError::Upstream { request_id, retryable }`，不重试、不写缓存、吞掉部分结果。
   c. 用户感知：`store.upstream` + `request_id`；上层据 `retryable` 决定是否让 `sc-gateway` 重试。
2. **并发更新（SC2-E-15）**
   a. 触发条件：两个端或两个工具基于同一 `expected_version` 更新同一行。
   b. 系统行为：先到者成功并使版本 +1；后到者返回 `VersionConflict`，不覆盖（与 `architecture.md` §8 "以后写者为准" 的差异见 C-6）。
   c. 用户感知：`store.version_conflict` + `expected` / `actual`。
3. **批量中途失败（SC2-E-17）**
   a. 触发条件：批量 100 行中第 50 行触发唯一约束或版本冲突。
   b. 系统行为：整体不生效；返回失败索引与原始错误码。
   c. 用户感知：`store.batch_failed` + `failed_index=49`；可据索引重放整批。
4. **读到脏行（SC2-E-21）**
   a. 触发条件：历史数据缺字段或 ID 文本非法。
   b. 系统行为：该行不进入结果集；返回 `CorruptRow` 并在日志中记录表名与行 ID（不记录原文）。
   c. 用户感知：`store.corrupt_row` + `domain_code`，便于定位修复来源。
5. **无界查询（SC2-E-12）**
   a. 触发条件：调用方漏传条件与 `limit`。
   b. 系统行为：在本地直接拒绝，不产生云端流量。
   c. 用户感知：`store.unbounded_query` + 建议补 `limit`。

## 5.2 本地缓存

### 5.2.1 业务规则

1. **缓存白名单（SC2-E-23）**：The sc-store shall 只缓存 `architecture.md` §7 允许的两类数据——模型能力表与"最近 N 条渲染数据"——的投影；`credit_ledger`、`decision_log`、业务主表与任何真相源不得进入缓存白名单。
   a. 验收条件：`SC2-A6` → 缓存白名单常量集合与 §7 两类一致；对账本键调用缓存写入返回 `StoreError::CacheNotAllowed`。
2. **缓存键四段式（SC2-E-24）**：The sc-store shall 要求缓存键由 `format_version`、表标识、主键、投影名四段组成；缺任一段的键构造在运行时被拒绝。
   a. 验收条件：`SC2-A11` → 三段键构造返回 `StoreError::InvalidCacheKey`；四段键可正常读写。
3. **未命中必须回源（SC2-E-25）**：When 缓存未命中，the sc-store shall 回源读取；回源失败时返回错误，不得把"未命中"解释为"数据不存在"。
   a. 验收条件：`SC2-A11` → 清空缓存后读取已存在的主键，返回命中值；回源失败时返回 `Upstream` 而非 `NotFound`。
4. **过期即失效（SC2-E-26）**：When 缓存条目超过 TTL，the sc-store shall 视为未命中并回源，回源成功后替换该键。
   a. 验收条件：`SC2-A11` → 注入可控制的时钟/时间源（由调用方传入，不使用系统时间），TTL 到期后第一次读取命中 `expired=true` 并回源。
5. **损坏丢弃重建（SC2-E-27）**：If 缓存文件校验失败、被截断或版本不匹配，then the sc-store shall 丢弃该文件并重建，不得 panic、不得返回部分记录。
   a. 验收条件：`SC2-A11` → 截断缓存文件后启动，进程不 panic，日志含 `cache_corrupt_rebuilt`，读取结果与重建前一致。
6. **缓存失败降级（SC2-E-28）**：While 缓存目录不可写、被其他进程锁定或磁盘已满，the sc-store shall 降级为直连云表，主流程仍返回成功，并记录 `cache_degraded=true`。
   a. 验收条件：`SC2-A11` → 缓存目录权限设为只读后执行一次写入 + 一次读取，均成功；日志中 `cache_degraded=true` 出现次数 ≥ 2。
7. **写后失效相关键（SC2-E-29）**：When 云表写入成功，the sc-store shall 按"表标识 + 主键"失效所有投影的相关键，不得全量清空缓存。
   a. 验收条件：`SC2-A11` → 写入主键 A 后，主键 B 的缓存仍为命中；A 的所有投影均回源。
8. **容量与淘汰（SC2-E-30）**：Where 用户批准默认容量参数（见 Q-8），the sc-store shall 按"每投影 200 条、LRU 淘汰"执行，并在达到上限时淘汰最久未使用条目，不得因超限而失败。
   a. 验收条件：`SC2-A11` → 写入 201 条后条目数为 200，最久未使用条目被淘汰，读取该条目返回未命中并回源。
9. **单进程独占（SC2-E-31）**：The sc-store shall 对缓存目录持单进程独占锁；第二个进程无法获取锁时返回 `StoreError::CacheLocked { path }`，不得并发写同一文件。
   a. 验收条件：`SC2-A11` → 同时启动两个实例，第二个返回该变体；缓存文件校验仍通过。
10. **未裁决前不得引入存储依赖（SC2-E-32）**：While `Q-1` 未获用户裁决，the sc-store shall 不在 `Cargo.toml` 出现 `redb` 或任何其他存储类第三方 crate。
    a. 验收条件：`SC2-A5` → `crates/sc-store/Cargo.toml` 中第三方依赖数为 0；`Cargo.lock` 外部包数为 0。
11. **引入后的登记义务（SC2-E-33）**：Where 用户裁决引入 `redb`，the sc-store shall 钉住确切版本，并在规格附录、`deny.toml` 许可证核对与 `Cargo.lock` 计数证据中同时登记；传递依赖数量必须实测，不得估算。
    a. 验收条件：`SC2-A5` → 报告同时给出 `redb=<version>`、`transitive=<n>`、`external=<n>`、`license=MIT|Apache-2.0` 四项；缺项即判失败。**(待确认 Q-1)**
12. **自实现格式的最低要求（SC2-E-34）**：Where 用户裁决零依赖自实现，the sc-store shall 采用"魔数 + 格式版本 + 长度 + CRC32 + 临时文件 + `fsync` + 原子 `rename`"的文件布局，并在启动时对全文件做校验。
    a. 验收条件：`SC2-A11` → 在写入过程中强制断电模拟（进程 `abort`）后重启，缓存要么完整可用、要么被判定损坏并重建，不得出现半条记录。**(待确认 Q-1)**

### 5.2.2 交互流程

```plantuml
@startuml
actor "上层 crate" as Caller
participant "sc-store\n缓存门面" as Store
participant "缓存后端\n（redb 或自实现）" as Backend
participant "sc-gateway\n云桥端口" as Gw

Caller -> Store : 读取（表标识 + 主键 + 投影名）
Store -> Store : 构造四段缓存键
Store -> Backend : 查询（含格式版本校验）
alt 命中且未过期
  Backend --> Store : 行投影
  Store --> Caller : 命中结果（cache_hit=true）
else 未命中 / 过期 / 损坏
  Store -> Gw : 回源查询
  Gw --> Store : 行数据
  Store -> Backend : 写入（失败则降级）
  Store --> Caller : 结果（cache_hit=false）
end
@enduml
```

图中不出现内部模块、数据库与具体列名；"缓存后端"是待裁决的实现占位（Q-1），不代表已引入 `redb`。

### 5.2.3 异常场景

1. **缓存命中但数据已过期（SC2-E-26）**
   a. 触发条件：条目超过 TTL 但文件仍可读。
   b. 系统行为：按未命中处理，回源并替换；不返回旧值。
   c. 用户感知：`cache_hit=false`、`expired=true`。
2. **缓存文件损坏（SC2-E-27）**
   a. 触发条件：写入中途崩溃导致截断，或手工改坏文件。
   b. 系统行为：整份丢弃重建，不尝试"修复到一半"。
   c. 用户感知：`cache_corrupt_rebuilt`；业务无感知。
3. **缓存目录只读（SC2-E-28）**
   a. 触发条件：权限变更、磁盘满、只读挂载。
   b. 系统行为：写入捕获错误后降级，主流程继续；不重试到阻塞。
   c. 用户感知：`cache_degraded=true`，请求仍成功。
4. **双开进程（SC2-E-31）**
   a. 触发条件：用户启动了第二个应用实例。
   b. 系统行为：第二个实例获取锁失败，转为"只读 + 直连"，或按 Q-6 裁决直接拒绝服务。
   c. 用户感知：`store.cache_locked`；不出现两进程互相覆盖。

## 5.3 积分账本（credit_ledger）

### 5.3.1 业务规则

1. **只追加（SC2-E-35）**：The sc-store shall 对账本只提供追加与查询入口，不提供修改、删除、覆盖写入入口；任何纠错必须追加新条目。
   a. 验收条件：`SC2-A10` → 公共 API 中不存在账本 update/delete 符号；对同一 `ledger_id` 二次写入返回 `StoreError::LedgerImmutable`。
2. **条目字段完整（SC2-E-36）**：The sc-store shall 要求每条账本条目包含 `ledger_id`、`run_id`、`step`、`tool`、`amount`、`direction`、`balance_after`、`idempotency_key`、`occurred_at_ms`、`reason` 十个字段；缺任一字段即拒绝写入。
   a. 验收条件：`SC2-A10` → 逐字段删除构造 10 组用例，全部返回 `StoreError::LedgerFieldMissing { field }`。
3. **账本幂等（SC2-E-37）**：When 同一 `idempotency_key` 再次到达，the sc-store shall 不生成第二条有效条目，且不重复改变余额。
   a. 验收条件：`SC2-A8` → 同一键提交 100 次，有效条目数为 1，余额只变化一次。
4. **重复投递可识别（SC2-E-38）**：When 重复投递发生，the sc-store shall 返回首次的 `ledger_id`、首次的 `balance_after` 与 `duplicate=true`，使调用方可安全重试。
   a. 验收条件：`SC2-A8` → 第 2–100 次返回的 `ledger_id` 与首次相同，`duplicate=true`；100 次返回序列的 `sha256` 单一。
5. **扣减前预检（SC2-E-39）**：While 一次扣减请求进入，the sc-store shall 先读取当前余额并与 `amount` 比较；不足时直接拒绝，不写入条目。
   a. 验收条件：`SC2-A12` → 余额 5、扣减 6 返回 `InsufficientCredit`；账本条目数不增加。
6. **余额不得为负（SC2-E-40）**：If 一次扣减会使 `balance_after < 0`，then the sc-store shall 拒绝写入并返回 `StoreError::InsufficientCredit { balance, required }`，不得写入负余额条目。
   a. 验收条件：`SC2-A12` → 任意路径（单条、批量、并发）执行后，账本聚合余额与物化余额均 ≥ 0；负值条目数为 0。
7. **扣减顺序（SC2-E-41）**：The sc-store shall 保证同一 `run_id` 内 `step` 严格单调递增；收到小于已记录最大 `step` 的请求时返回 `StoreError::OutOfOrder { last_step, incoming_step }`，不得静默接受。
   a. 验收条件：`SC2-A10` → 先记 `step=3` 再记 `step=2`，返回该变体；`step=4` 正常通过。
8. **并发扣减串行化（SC2-E-42）**：While 多个扣减并发到达，the sc-store shall 串行化余额判定与追加，保证最终 `balance_after` 等于"初始余额 − 成功扣减总额"。
   a. 验收条件：`SC2-A12` → 初始 100，120 个并发请求各扣 1，成功数恰 100、最终余额 0；失败 20 个均为 `InsufficientCredit`。
9. **记账失败不得丢失（SC2-E-43）**：If 模型调用已成功但账本写入失败，then the sc-store shall 把该笔记入待补记队列并返回 `StoreError::PendingRecorded { pending_id }`；补记成功后清除并保留可追溯标记。
   a. 验收条件：`SC2-A10` → 注入账本存储故障，返回 `PendingRecorded`；恢复后补记，账本总额与"模型调用成功次数 × 单价"一致，`pending` 计数归 0。
10. **冲正而非改写（SC2-E-44）**：When 需要撤销一笔扣减，the sc-store shall 追加一条方向相反的条目并引用 `original_ledger_id`；原条目必须保留且内容不变。
    a. 验收条件：`SC2-A10` → 冲正后原条目仍可按 `ledger_id` 查到且字段未变；余额恢复到扣减前值；两条条目通过 `original_ledger_id` 可互相定位。
11. **审计可追溯（SC2-E-45）**：The sc-store shall 使每条 `debit` 都能回溯到 `run_id`、`step`、`tool`、`request_id`，并支持按 `run_id` 聚合出总消耗与条目清单。
    a. 验收条件：`SC2-A10` → 对含 5 步的 run，按 `run_id` 聚合的总额等于 5 条条目金额之和；任一条目缺 `request_id` 即判失败。
12. **余额真相源（SC2-E-46）**：The sc-store shall 以账本聚合作为余额真相源；若维护物化余额，必须提供对账入口并在差异非 0 时返回 `StoreError::BalanceMismatch { ledger, materialized }`。
    a. 验收条件：`SC2-A12` → 人为篡改物化余额后调用对账，返回该变体并给出两个数值；正常状态下对账通过。
13. **账本位置待裁决（SC2-E-47）**：While `Q-5` 未裁决，the sc-store shall 不在"云表账本"与"本地账本"之间双写；同一时刻只能有一个真相源。
    a. 验收条件：`SC2-A10` → 配置为云表账本时本地不出现账本条目；反之亦然；两处同时存在账本数据即判失败。**(待确认 Q-5)**
14. **金额为整数（SC2-E-48）**：The sc-store shall 以整数类型表示积分金额与余额；禁止 `f32`/`f64`/十进制字符串浮点。
    a. 验收条件：`SC2-A3` → 公共类型中金额相关字段的浮点类型出现次数为 0；`amount=1.5` 的输入被拒绝。

### 5.3.2 交互流程

```plantuml
@startuml
actor "sc-gateway\n（记账决策）" as Gw
participant "sc-store\n账本门面" as Ledger
participant "账本存储\n（云表或本地，待裁决）" as Store
participant "待补记队列\n（本地）" as Pending

Gw -> Ledger : 记账请求（run_id, step, tool, amount, 幂等键, request_id）
Ledger -> Store : 查询幂等键是否已存在
alt 幂等命中
  Store --> Ledger : 首次条目
  Ledger --> Gw : duplicate=true（不重复扣）
else 首次
  Ledger -> Store : 读取当前余额
  alt 余额不足
    Ledger --> Gw : InsufficientCredit（无写入）
  else 余额充足
    Ledger -> Store : 追加 debit（balance_after = 余额 - amount）
    alt 追加成功
      Store --> Ledger : ledger_id + balance_after
      Ledger --> Gw : 成功
    else 追加失败
      Ledger -> Pending : 写入待补记
      Ledger --> Gw : PendingRecorded（不丢账）
    end
  end
end
@enduml
```

图中"账本存储"是待裁决占位（Q-5），不表示已确定云端或本地；不出现具体列名与表结构。

### 5.3.3 异常场景

1. **余额不足以完成一步（SC2-E-39/40）**
   a. 触发条件：任务执行到第 N 步时余额不足。
   b. 系统行为：不写账本、不扣减；返回 `InsufficientCredit` 与两个数值。
   c. 用户感知：`store.insufficient_credit`；上层按 `architecture.md` §8 暂停任务并提示充值，不吞掉已完成部分。
2. **并发双扣（SC2-E-42）**
   a. 触发条件：两个工具在同一 `run_id` 下并发记账。
   b. 系统行为：串行化判定；若违反 `step` 单调（SC2-E-41）则拒绝后者。
   c. 用户感知：一条成功、一条 `OutOfOrder` 或 `InsufficientCredit`；余额不为负。
3. **模型成功但记账失败（SC2-E-43）**
   a. 触发条件：云表写入失败、桥接中断或本地磁盘满。
   b. 系统行为：落待补记队列；恢复后按幂等键补记。
   c. 用户感知：`store.pending_recorded`；积分明细在补记后出现该条，不出现"调用成功但没扣分"的静默漏洞。
4. **误扣需要撤销（SC2-E-44）**
   a. 触发条件：用户申诉或上层发现重复计费。
   b. 系统行为：追加冲正条目，引用原 `ledger_id`；不改原条目。
   c. 用户感知：明细中同时出现扣减与冲正两条，余额恢复。
5. **账本乱序（SC2-E-41）**
   a. 触发条件：进程重启后重放了较早的 `step`。
   b. 系统行为：拒绝写入并返回已记录的最大 `step`。
   c. 用户感知：`store.out_of_order` + 两个 step 值。

## 5.4 存储契约边界与兼容

### 5.4.1 业务规则

1. **不重复 core 校验（SC2-E-49）**：The sc-store shall 只做存储形态检查（非空、长度上限、ID 文本形态、schema 版本、金额整数性），不得实现 `sc-core` 已定义的业务语义规则（枚举取值、难度范围、引用长度、树结构、同级标题唯一、Nil 判定）。
   a. 验收条件：`SC2-A6` → `crates/sc-store/src` 中 `KpType`、`difficulty`、`CycleDetected`、`DuplicateSiblingTitle` 等业务判定符号命中数为 0；形态检查函数清单与规格一致。
2. **领域错误原样上抛（SC2-E-50）**：When `sc-core` 校验失败，the sc-store shall 以 `StoreError::Domain(DomainError)` 原样承载并返回，不得转成字符串、不得吞掉、不得改写错误码。
   a. 验收条件：`SC2-A3` → 注入 `EmptyField` 的脏行，返回的 `domain_code` 与 `sc-core` 的 `code()` 完全一致；`to_string()` 结果含原始错误码。
3. **错误码命名空间分离（SC2-E-51）**：The sc-store shall 为 `StoreError` 每个变体提供稳定的 `store.<snake_case>` 错误码，且不得与 `domain.*`、`gateway.*` 重名。
   a. 验收条件：`SC2-A3` → 全部变体 `code()` 以 `store.` 开头；与 `sc-core` 错误码集合的交集为空。
4. **云访问只经端口（SC2-E-52）**：The sc-store shall 不持有云 SDK 实例、endpoint、API Key 或 HTTP 客户端；所有云访问经 `sc-gateway` 端口，写路径要求已登录会话（`auth.session` 非空），未登录返回 `StoreError::NotAuthenticated`，不自行登录。
   a. 验收条件：`SC2-A6` → 上述符号命中 0；在会话为空的替身下执行写入，返回该变体且下游 `db.insert` 调用次数为 0。
5. **端口未定义前不固化公共 API（SC2-E-53）**：While `Q-4` 未裁决，the sc-store shall 把对 `sc-gateway` 的依赖收敛在内部端口 trait 或门面函数中，不把它作为公共 API 的稳定承诺。
   a. 验收条件：`SC2-A3` → 依赖桥端口的符号可见性为 `pub(crate)` 或位于私有模块；公共 API 中不出现桥端口类型名。**(待确认 Q-4)**
6. **不实现重试（SC2-E-54）**：The sc-store shall 不在内部实现重试、退避或熔断；只调用一次并把 `retryable` 标注在 `StoreError` 上，交由 `sc-gateway` 或上层决定。
   a. 验收条件：`SC2-A3` → 注入一次可重试错误，下游调用次数恰为 1；错误上的 `retryable=true`。
7. **schema 版本判定（SC2-E-55）**：If 读出的行缺少 schema 版本，或版本高于本组件支持的上限，then the sc-store shall 返回 `StoreError::CorruptRow` 或 `StoreError::UnsupportedSchema { found, supported }`，不得猜测字段含义。
   a. 验收条件：`SC2-A3` → 缺失版本返回 `CorruptRow`；版本 `supported+1` 返回 `UnsupportedSchema`。
8. **向前兼容（SC2-E-56）**：While 表结构新增可选列，the sc-store shall 保持旧行可读；废弃列至少保留一个版本的只读支持；升级期间不得静默丢弃旧行。
   a. 验收条件：`SC2-A13` → 用旧格式行与新格式行混合读取，两类均进入结果集；被丢弃行数为 0。

### 5.4.2 交互流程

```plantuml
@startuml
participant "上层 crate" as Caller
participant "sc-store\n门面" as Store
participant "sc-core\n实体校验" as Core
participant "sc-gateway\n云桥端口" as Gw

Caller -> Store : 写入已校验实体
Store -> Store : 存储形态检查（不重复业务规则）
Store -> Gw : 提交写入（幂等键 + expected_version）
Gw --> Store : 影响行数 / 错误
alt 成功
  Store --> Caller : 结果（version+1）
else 失败
  Store --> Caller : StoreError（retryable 已标注）
end
Caller -> Store : 读取
Store -> Gw : 条件查询
Gw --> Store : 原始行
Store -> Core : 交回实体校验
Core --> Store : Ok(实体) 或 DomainError
Store --> Caller : 实体 / CorruptRow(Domain)
@enduml
```

图中不出现内部模块、数据库列名与接口参数；`sc-core` 只表达"最终判定权在领域核心"。

### 5.4.3 异常场景

1. **StoreError 与 DomainError 混淆（SC2-E-50/51）**
   a. 触发条件：实现把 `DomainError` 转成 `store.invalid_input` 字符串。
   b. 系统行为：错误码差集非空，验收失败。
   c. 用户感知：UI 无法按 `domain.*` 精确映射，只能显示泛化文案。
2. **在 store 内重写业务规则（SC2-E-49）**
   a. 触发条件：为"方便"在 store 里再判一次难度范围或环检测。
   b. 系统行为：两份规则漂移风险成立，验收失败。
   c. 用户感知：同一数据在 core 通过、在 store 被拒（或反之）。
3. **端口被固化为公共 API（SC2-E-53）**
   a. 触发条件：`sc-gateway` 端口尚未定稿，store 已把其 trait 暴露给 `sc-tools`。
   b. 系统行为：`sc-gateway` 变更时形成跨 crate 破坏性改动；验收失败。
   c. 用户感知：公共 API 出现桥端口类型名。
4. **schema 升级混读（SC2-E-55/56）**
   a. 触发条件：云端新增列后，旧版本客户端读到新行。
   b. 系统行为：缺少版本或版本过高直接拒绝；新增可选列不影响旧行读取。
   c. 用户感知：`store.unsupported_schema` + `found` / `supported`。

## 5.5 T-08 验收口径

> 本节为**验收口径**，不新增 EARS 条款。`SC2-A1…SC2-A14` 为 T-08 的通过判据；严格按"命令 + 退出码 + 计数"取证。**本轮只产出规格，仅 `SC2-A1` 与 `SC2-A14` 可判；其余为实现阶段的判据。**

### 5.5.1 验收清单

| # | 命令（草案，均为本机可执行形态） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| SC2-A1 | `grep -c '^| SC2-E-' docs/specs/sc_store/spec.md` | 条款数 = **56**；类型分布 = **普遍型 21 / 异常型 16 / 事件型 7 / 状态型 5 / 可选型 7** | 计数行 `ears=56 ubiquitous=21 unwanted=16 event=7 state=5 optional=7` |
| SC2-A2 | `cargo test -p sc-store` | 退出码 0；`test result: ok. N passed; 0 failed` | 测试计数行 |
| SC2-A3 | `cargo test -p sc-store -- --list` | 用例数 = 实现阶段登记数；四类边界（重复请求、并发写、账本回滚、缓存命中/失效）各 ≥ 1 | 用例名清单 + 总数 |
| SC2-A4 | `cargo tree -p sc-store` | 仅 `sc-core`、`sc-gateway`；未裁决引入 `redb` 时出现任何第三方包即判红 | 依赖树行数 + 包名清单 |
| SC2-A5 | `cargo metadata --no-deps --format-version 1` 解析 `sc-store.dependencies`；`Cargo.lock` 统计 | 未裁决：`external=0`；裁决后：`external=N` 且与附录 Q-1 登记值一致 | `deps=<n> external=<n> redb=<version|absent>` |
| SC2-A6 | `grep -rnE 'createWorkBuddyCloud|/\.cloud/llm/|https?://|api_key|token|endpoint|db\.(select|insert|update|delete)' crates/sc-store/src`（分项统计） | 红线词命中 0；非登记模块的表名字面量 0；`sc-core` 业务判定符号 0 | 多项 `hits=0` 计数行 |
| SC2-A7 | `cargo fmt --all -- --check && cargo clippy -p sc-store --all-targets -- -D warnings` | 退出码 0 | 两条命令摘要 |
| SC2-A8 | 幂等边界：同一插入幂等键 100 次；同一账本幂等键 100 次 | 行数 1、账本条目 1、100 次输出 `sha256` 单一、`duplicate=true` | `rows=1 entries=1 sha256=<hex> runs=100` |
| SC2-A9 | 并发写边界：两写者同版本更新；100 行批量第 50 行注入冲突 | 恰 1 成功 1 `VersionConflict`；批量新增 0 行、`failed_index=49` | `conflicts=1 batch_rollback=100/100` |
| SC2-A10 | 账本边界：乱序 step、冲正、记账失败补记、按 `run_id` 聚合 | `OutOfOrder`、冲正后余额恢复且原条目不变、`pending` 归 0、聚合总额相等 | 四条断言 + 数值 |
| SC2-A11 | 缓存边界：命中 / 未命中回源 / 过期 / 截断损坏 / 目录只读 / 双进程 | 六种场景行为符合 §5.2；目录只读时主流程仍成功 | 六行 `case=<name> ok=true` |
| SC2-A12 | `cargo test -p sc-store --release perf_ -- --ignored --nocapture`；并发扣减用例 | 四项时延在预算内；初始 100 / 120 并发各扣 1 → 成功 100、余额 0、负值 0 | 四行实测 + `success=100 balance=0 negative=0` |
| SC2-A13 | `python3 -B scripts/verify_deps.py && python3 -B scripts/check_repo_hygiene.py` | 退出码 0；`allowed=21`；`I-1` 新计数与报告一致；无新增越界文件 | `SUMMARY passed=9 failed=0` + `checked=8` + `I-1` 行 |
| SC2-A14 | 隔离核对：T-06 三文件 + T-07 四文件 sha256；`find crates -name '*.rs' \| wc -l` | 七个文件 sha256 与落盘前一致；本轮 `.rs` 计数不因写规格而变化（=23） | 七行 sha256 + `rs=23` |

> 口径说明 1：`SC2-A5` 在 Q-1 裁决为"引入 redb"后**必然**从 `external=0` 变为 `external>0`；该变化不是缺陷，而是跨规格后果，必须同时按 C-1 的流程处理，不得只改期望值。
> 口径说明 2：`SC2-A6` 的 `db.(select|insert|update|delete)` 统计用于证明"单一存储出口"，因此**只应在 `crates/sc-store/src` 中出现**；`sc-tools`/`sc-agent`/`sc-cli` 的对应命中数为 0。
> 口径说明 3：`SC2-A12` 的性能数值是 §4.1 的预算；若实现期确认预算不可达，必须按 SC2-E-02 记录实测并申请修订，不得把测试改成"只打印不断言"。

### 5.5.2 边界用例最低覆盖（SC2-A3 明细）

| 编号 | 边界类别 | 输入 | 期望 |
| --- | --- | --- | --- |
| SC2-A3-1 | 重复请求 | 同一插入幂等键 / 同一账本幂等键各 100 次 | 行数 1、条目 1、`duplicate=true`、余额只变一次 |
| SC2-A3-2 | 并发写 | 两写者同 `expected_version`；批量第 50 行冲突 | `VersionConflict` 恰 1；批量 0 行落库 |
| SC2-A3-3 | 账本回滚 | 扣减后冲正；记账失败后补记 | 余额恢复；原条目不变；`pending` 归 0 |
| SC2-A3-4 | 缓存命中/失效 | 命中 / 未命中 / 过期 / 损坏 / 目录只读 | 命中不回源；未命中回源；过期替换；损坏重建；只读降级 |
| SC2-A3-5 | 查询边界 | 无条件下 `limit` 缺失；`limit=1001`；未知表标识 | `UnboundedQuery` / `LimitExceeded` / `UnknownTable` |
| SC2-A3-6 | 脏数据 | 空规范名行、非法 ID 行、缺失 schema 版本行 | `CorruptRow`（带 `domain_code`）/ `UnsupportedSchema` |
| SC2-A3-7 | 会话与授权 | 会话为空时写入 | `NotAuthenticated`，下游调用 0 次 |
| SC2-A3-8 | 金额类型 | 浮点金额、负金额、零金额 | 浮点拒绝；负金额拒绝；零金额按 Q-9 口径处理 |

### 5.5.3 通过定义

1. **实现阶段必过**：`SC2-A1…SC2-A14` 中，`SC2-A2/A3/A4/A5/A6/A7/A8/A9/A10/A11/A12/A13` 为必过项；`SC2-A14` 为隔离项（必须通过）。
2. **本轮判据**：本轮只写规格，`SC2-A1`（条款计数与类型分布）与 `SC2-A14`（隔离核对）必须通过；其余 12 项标记为"未开始"，不得写成"已验证"。
3. **不得提前标完成**：任一项未通过或未验证，T-08 状态必须保持"未开始/进行中"，且不得改动 `docs/todo.md` 中 T-08 行以外的内容。
4. **命令等价口径**：本机缺 `just`/`cargo-nextest`/`cargo-deny` 时，允许直接调用 `justfile` 中等价的 `cargo …` / `python3 -B …` 命令，但必须在报告中注明"本地等价调用"，不得写成"经 just 验证"。
5. **计数真实性**：报告中每个数字都必须能由命令原文复核；条款数由附录 A 行数复核。

### 5.5.4 异常场景

1. **工具缺失（本轮已发生）**
   a. 触发条件：本机无 `just`/`cargo-nextest`/`cargo-deny`；`cargo test` 因 `/dev/null` 权限链接失败 exit 101。
   b. 系统行为：相关项记"未验证"并列出补齐命令；不得用 `cargo check` 冒充测试通过。
   c. 用户感知：缺口清单 + 所需命令；T-08 不得标"完成"。
2. **CI 结果不可读**
   a. 触发条件：用户已推送、本地无法读取 Actions 结论（含第 7 步 `cargo-deny 0.21.0` 与第 12 步 SC-A12 复跑）。
   b. 系统行为：只报告本地实测；CI 项记"未取得结果"，不推测绿/红。
   c. 用户感知：明确区分"本地通过/本地未验证/CI 未知"。
3. **跨规格计数漂移**
   a. 触发条件：T-08 新增 `.rs` 后，T-06 A10 的 `I-1 rust_sources` 不再等于 23。
   b. 系统行为：报告中并列记录"T-06 基线 9 / T-07 实测 23 / T-08 实测 N"；**不修改 T-06 文件**。
   c. 用户感知：三行计数并列，避免把历史基线当成当前值。

---

# 6. 数据约束

> 本章只定义**逻辑约束**（业务含义、取值范围、格式、字段间关联、必填/唯一性）。**不定义**云表列类型、索引、迁移与外键。
>
> **重要边界**：`architecture.md` §5.1 只把 `db.select/insert/update/delete` 定义到"表名 + 条件 → 行数组 / 影响行数"，§4.3 只给出实体关系图，**没有任何表的字段级定义**；`architecture.md` §4.3 指向的 `sc-core/src/model.rs` 在仓库中**不存在**（现为 `knowledge.rs` / `tree.rs`，且 `sc-core` 明确不定义表结构）。因此本章不编造云表业务列，缺失部分统一登记为 **Q-2**。

## 6.1 存储行信封

> 本节约束的是本组件的**通用包装语义**，不是云表业务列。若 Q-2 裁决的云表没有对应列，则由适配层维护，**不得假设云端已存在这些字段**。

1. **row_key**：必填；由主键经统一编码得到；同一表内唯一；长度 ≤ 128 字符。
2. **version**：必填；非负整数；更新成功后必须递增 1；并发冲突以该字段判定。
3. **schema_version**：必填；非负整数；缺失或高于支持上限按 SC2-E-55 处理。
4. **updated_at_ms**：必填；48 位毫秒时间戳；由调用方注入（不读系统时钟，保持可测）；不得小于该行上次写入值。
5. **payload**：必填；实体载荷；写入前必须是 `sc-core` 已校验类型；读取后必须重新校验。
6. **幂等键**：插入与账本追加必填；同一表内与业务动作绑定；长度 1–128 字符；不得为空串或纯空白。

## 6.2 账本条目（credit_ledger）

> 以下为**本规格建议的逻辑字段**（依据用户对"幂等 / 扣减顺序 / 余额非负 / 审计可追溯"的要求推导），最终列名与存储类型由 Q-2 裁决；本规格只约束语义。

1. **ledger_id**：必填；ULID；全局唯一；不得为 Nil。
2. **run_id**：必填；非 Nil；同一 run 内多条条目共享。
3. **step**：必填；非负整数；同一 `run_id` 内严格递增。
4. **tool**：必填；1–64 字符；表示触发本次扣减的工具名。
5. **amount**：必填；正整数（`debit` 与 `reversal` 均用正数表示额度，方向由 `direction` 决定）；0 是否允许见 Q-9。
6. **direction**：必填；取值 `debit` 或 `reversal`；`reversal` 必须携带 `original_ledger_id`。
7. **balance_after**：必填；非负整数；必须等于"该条目之前所有条目金额的代数和"。
8. **idempotency_key**：必填；1–128 字符；全局唯一（有效条目维度）。
9. **occurred_at_ms**：必填；48 位毫秒时间戳；由调用方注入。
10. **reason**：必填；1–200 字符；说明扣减或冲正原因。
11. **original_ledger_id**：`direction=reversal` 时必填；否则必须为空。
12. **request_id**：`direction=debit` 时必填；用于与云侧对账。

**条目间约束**

- 同一 `run_id` 的 `step` 不得回退（SC2-E-41）。
- 同一 `idempotency_key` 只能有一条有效条目（SC2-E-37）。
- `balance_after` 必须非负（SC2-E-40）。
- 任何条目一经写入不得修改或删除（SC2-E-35）。

## 6.3 缓存条目

1. **cache_key**：必填；四段式 `format_version:table:row_key:projection`；总长度 ≤ 256 字符。
2. **format_version**：必填；正整数；与当前实现不一致即整份丢弃（SC2-E-08）。
3. **payload_hash**：必填；用于命中后校验内容未损坏；算法在实现期登记（不得假设 `sha256` 之外的选择已获批准）。
4. **expires_at_ms**：必填；由 TTL 计算；不得为负；到期即视为未命中。
5. **last_used_seq**：必填；用于 LRU 淘汰；单调递增。
6. **白名单约束**：`table` 只能取 `architecture.md` §7 允许的两类；其他表标识写入缓存返回 `CacheNotAllowed`。

## 6.4 查询条件与分页

1. **条件字段白名单**：只能按登记模块中存在的字段构造条件；未登记字段返回 `UnknownField`。
2. **limit**：缺省 200；上限 1000；必须为正整数。
3. **offset**：非负整数；与 `limit` 同时出现时总跨度不得超过 10,000（防御性上限，超出要求改用主键续页）。
4. **排序**：只允许按登记字段排序；未指定排序时按主键升序，保证结果稳定（SC2-E-03 的确定性前提）。
5. **全表扫描**：必须显式声明并带 `limit`；生产路径默认禁止。

## 6.5 明确未定义项（不得自行编造）

| 项 | 现状 | 处理 |
| --- | --- | --- |
| 云表业务列名与类型 | `architecture.md` 未定义到字段级；`sc-core/src/model.rs` 不存在 | **Q-2 待裁决**；本规格只定义行信封与查询语义 |
| 云端是否支持唯一约束/事务 | `architecture.md` §9 M0 假设 5 仅提到"条件 + 排序 + 分页"待验证 | **Q-2 待裁决**；批量原子性在云端不支持时必须由适配层以补偿写实现，且需登记代价 |
| 账本表的列与位置 | §4.3 声明 `credit_ledger` 必须存在；§7 未把它列入本地存储 | **Q-5 待裁决** |
| 删除标记列 | 未定义任何 `deleted_at` 字段 | **Q-10 待裁决** |
| 积分最小单位与是否允许 0 | 仅声明"积分非货币" | **Q-9 待裁决** |
| 缓存容量 N / TTL | `architecture.md` §7 只写"最近 N 条渲染数据"，N 未定义 | **Q-8 待裁决**；默认 200 条 / 300 s |

---

# 附录 A EARS 条款索引（唯一计数口径：56 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| SC2-E-01 | 普遍型 | 自身处理时延四项预算 | §4.1 | SC2-A12 |
| SC2-E-02 | 异常型 | 超限须记录实测并判未通过 | §4.1 | SC2-A12 |
| SC2-E-03 | 普遍型 | 同幂等键重复投递结果一致 | §4.2 | SC2-A8 |
| SC2-E-04 | 普遍型 | 缓存丢失不导致数据丢失 | §4.2 | SC2-A11 |
| SC2-E-05 | 普遍型 | 日志最小暴露与截断 | §4.3 | SC2-A6 |
| SC2-E-06 | 普遍型 | 无凭据、无 endpoint、无云关键字 | §4.3 | SC2-A6 |
| SC2-E-07 | 普遍型 | 公共 API 契约文档 | §4.4 | SC2-A7 |
| SC2-E-08 | 状态型 | 格式版本与不兼容丢弃重建 | §4.4 | SC2-A11 |
| SC2-E-09 | 普遍型 | 单一存储出口 | §5.1 | SC2-A4 |
| SC2-E-10 | 普遍型 | 只接受 `sc-core` 已校验类型 | §5.1 | SC2-A3 |
| SC2-E-11 | 普遍型 | 表名/字段名集中登记 | §5.1 | SC2-A6 |
| SC2-E-12 | 异常型 | 禁止无界查询 | §5.1 | SC2-A3 |
| SC2-E-13 | 异常型 | 分页默认与上限 | §5.1 | SC2-A3 |
| SC2-E-14 | 事件型 | 插入幂等返回既有行 | §5.1 | SC2-A8 |
| SC2-E-15 | 异常型 | 更新必须带期望版本 | §5.1 | SC2-A9 |
| SC2-E-16 | 异常型 | 影响行数 0 不得成功 | §5.1 | SC2-A9 |
| SC2-E-17 | 异常型 | 批量写原子性 | §5.1 | SC2-A9 |
| SC2-E-18 | 事件型 | 云错误映射并保留 request_id | §5.1 | SC2-A3 |
| SC2-E-19 | 普遍型 | 不做 join / 业务 SQL | §5.1 | SC2-A6 |
| SC2-E-20 | 可选型 | 删除语义（默认软删除） | §5.1 | SC2-A3 |
| SC2-E-21 | 异常型 | 脏行返回 CorruptRow 不静默修正 | §5.1 | SC2-A3 |
| SC2-E-22 | 状态型 | 写路径先云表后缓存 | §5.1 | SC2-A11 |
| SC2-E-23 | 普遍型 | 缓存白名单 | §5.2 | SC2-A6 |
| SC2-E-24 | 普遍型 | 缓存键四段式 | §5.2 | SC2-A11 |
| SC2-E-25 | 异常型 | 未命中必须回源 | §5.2 | SC2-A11 |
| SC2-E-26 | 事件型 | TTL 过期即失效 | §5.2 | SC2-A11 |
| SC2-E-27 | 异常型 | 损坏丢弃重建不 panic | §5.2 | SC2-A11 |
| SC2-E-28 | 异常型 | 缓存失败降级直连 | §5.2 | SC2-A11 |
| SC2-E-29 | 事件型 | 写后失效相关键 | §5.2 | SC2-A11 |
| SC2-E-30 | 可选型 | 容量与 LRU 淘汰 | §5.2 | SC2-A11 |
| SC2-E-31 | 异常型 | 缓存单进程独占锁 | §5.2 | SC2-A11 |
| SC2-E-32 | 可选型 | 未裁决前不引入存储依赖 | §5.2 | SC2-A5 |
| SC2-E-33 | 可选型 | 引入后版本/许可证/计数登记 | §5.2 | SC2-A5 |
| SC2-E-34 | 可选型 | 自实现文件格式最低要求 | §5.2 | SC2-A11 |
| SC2-E-35 | 普遍型 | 账本只追加 | §5.3 | SC2-A10 |
| SC2-E-36 | 普遍型 | 账本条目十字段完整 | §5.3 | SC2-A10 |
| SC2-E-37 | 事件型 | 账本幂等 | §5.3 | SC2-A8 |
| SC2-E-38 | 事件型 | 重复投递返回首次结果 | §5.3 | SC2-A8 |
| SC2-E-39 | 状态型 | 扣减前预检余额 | §5.3 | SC2-A12 |
| SC2-E-40 | 异常型 | 余额不得为负 | §5.3 | SC2-A12 |
| SC2-E-41 | 异常型 | 同 run 内 step 单调 | §5.3 | SC2-A10 |
| SC2-E-42 | 状态型 | 并发扣减串行化 | §5.3 | SC2-A12 |
| SC2-E-43 | 异常型 | 记账失败落待补记队列 | §5.3 | SC2-A10 |
| SC2-E-44 | 事件型 | 冲正而非改写 | §5.3 | SC2-A10 |
| SC2-E-45 | 普遍型 | 审计可追溯 | §5.3 | SC2-A10 |
| SC2-E-46 | 普遍型 | 余额以账本聚合为真相源 | §5.3 | SC2-A12 |
| SC2-E-47 | 可选型 | 账本位置未裁决前不双写 | §5.3 | SC2-A10 |
| SC2-E-48 | 普遍型 | 金额为整数 | §5.3 | SC2-A3 |
| SC2-E-49 | 普遍型 | 不重复 core 业务校验 | §5.4 | SC2-A6 |
| SC2-E-50 | 异常型 | DomainError 原样上抛 | §5.4 | SC2-A3 |
| SC2-E-51 | 普遍型 | StoreError 错误码命名空间分离 | §5.4 | SC2-A3 |
| SC2-E-52 | 普遍型 | 云访问只经端口且要求会话 | §5.4 | SC2-A6 |
| SC2-E-53 | 可选型 | 端口未定义前不固化公共 API | §5.4 | SC2-A3 |
| SC2-E-54 | 普遍型 | 不在 store 内实现重试 | §5.4 | SC2-A3 |
| SC2-E-55 | 异常型 | schema 版本缺失/过高拒绝 | §5.4 | SC2-A3 |
| SC2-E-56 | 状态型 | 向前兼容与旧行保留 | §5.4 | SC2-A13 |

**类型分布（合计 56）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 21 | SC2-E-01, SC2-E-03, SC2-E-04, SC2-E-05, SC2-E-06, SC2-E-07, SC2-E-09, SC2-E-10, SC2-E-11, SC2-E-19, SC2-E-23, SC2-E-24, SC2-E-35, SC2-E-36, SC2-E-45, SC2-E-46, SC2-E-48, SC2-E-49, SC2-E-51, SC2-E-52, SC2-E-54 |
| 异常型（If） | 16 | SC2-E-02, SC2-E-12, SC2-E-13, SC2-E-15, SC2-E-16, SC2-E-17, SC2-E-21, SC2-E-25, SC2-E-27, SC2-E-28, SC2-E-31, SC2-E-40, SC2-E-41, SC2-E-43, SC2-E-50, SC2-E-55 |
| 事件型（When） | 7 | SC2-E-14, SC2-E-18, SC2-E-26, SC2-E-29, SC2-E-37, SC2-E-38, SC2-E-44 |
| 状态型（While） | 5 | SC2-E-08, SC2-E-22, SC2-E-39, SC2-E-42, SC2-E-56 |
| 可选型（Where） | 7 | SC2-E-20, SC2-E-30, SC2-E-32, SC2-E-33, SC2-E-34, SC2-E-47, SC2-E-53 |

> 计数校验：21 + 16 + 7 + 5 + 7 = 56，与附录 A 的 56 行一一对应。

---

# 附录 B 待确认项（必须由用户裁决，不得静默采纳）

| 编号 | 问题 | 默认口径（未裁决时按此编写） | 影响 |
| --- | --- | --- | --- |
| **Q-1** | **是否引入第三方 crate `redb` 作为本地缓存后端？是否允许其他存储依赖？** | **不引入**。缓存只以"内部端口 + 内存/自实现文件后端"实现；`Cargo.toml` 不出现 `redb`。 | 见下方代价对比；这是本规格最高优先级裁决项。 |
| **Q-2** | 云表协议缺字段级定义：`architecture.md` §5.1 只到"表名 + 条件"，§4.3 只到关系图，`sc-core/src/model.rs` 不存在。是否提供表结构与列定义？ | **不编造**。只实现行信封、表标识、条件/分页/版本语义；业务列映射等 Q-2 裁决后再落地。 | 决定 CRUD 能否真正跑通；未裁决前不得写任何业务列名。 |
| **Q-3** | 是否允许 `serde`（实体与行载荷的序列化）？ | **不允许**。用自实现编解码（字段序固定 + 显式长度），由 `sc-store` 内部维护。 | 若批准：新增外部依赖，`external` 计数与 `SC2-A5` 期望同步变更。 |
| **Q-4** | `sc-gateway` 的 DB 访问端口由谁定义、是否作为公共 API？当前 `sc-gateway` 仅有 3 行注释。 | **在 `sc-store` 内部定义端口 trait，`pub(crate)` 可见**；不承诺公共 API。 | 若要求公共化：需先定稿 `sc-gateway` 的 DB 端口，并新增跨 crate 契约条款。 |
| **Q-5** | 账本存哪里：云表 `credit_ledger`（`architecture.md` §4.3）还是本地（§7 未列）？ | **云表为真相源**；本地只存待补记队列，不缓存账本。 | 决定离线可用性、并发语义与 SC2-E-47 的落地形态。 |
| **Q-6** | 云表写冲突策略：`architecture.md` §8 写"以后写者为准并记录"，本规格默认返回 `VersionConflict`。 | **返回冲突由上层决定是否重试**；不实现"以后写者为准"。 | 若改为后者：SC2-E-15 与 §5.1.3 需改写，且需新增冲突审计条款。 |
| **Q-7** | 积分记账归属：`architecture.md` §2 说 A3 负责"积分记账"，而 T-08 把 `credit_ledger` 放在 `sc-store`。 | **决策归 A3（何时/多少/预检），持久化与余额约束归 A9**。 | 若要求 store 同时做决策：范围扩大到工具语义，需重新划界。 |
| **Q-8** | 缓存容量 N、TTL 与淘汰策略；`architecture.md` §7 只写"最近 N 条"，N 未定义。 | **每投影 200 条、TTL 300 s、LRU**；可配置。 | 若改为其他值：SC2-E-30 与 §6.3 同步修改。 |
| **Q-9** | 积分最小单位；金额是否允许 0（如缓存命中或本地工具）。 | **整数最小单位；允许 0 但必须写条目并注明 `reason`**；禁止浮点。 | 若不允许 0：SC2-E-48 与 §6.2-5 增加拒绝分支。 |
| **Q-10** | 删除语义：软删除还是硬删除？删除标记列是否存在？ | **软删除**；删除标记列由 Q-2 决定，未裁决前不暴露硬删除 API。 | 若改为硬删除：SC2-E-20 与 §6.1 需改写，并新增不可恢复审计条款。 |
| **Q-11** | 是否允许修改 `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES`（当前包含 `sc-store`）？ | **不修改**。`sc-store` 入口保持 ≤ 15 行且只写 `pub mod`，业务代码放子模块；**禁止在入口使用 `pub use`**（命中 `use ` 关键字）。 | 若必须改脚本：属 L2 工具层变更，需同步更新脚本自测与 T-06 的 I-2/I-3 计数登记。 |
| **Q-12** | 测试是否可引入 `tempfile` / `rand` / `uuid` / `rstest` 等测试辅助 crate？ | **不允许**。用 `std::env::temp_dir` + 进程号 + 原子计数生成临时目录，`Drop` 清理；随机值由确定性向量提供。 | 若批准：`check_dev_edges` 仍要求零 dev 边，需另立豁免机制。 |

## Q-1 代价对比（必须显式裁决）

| 方案 | 做法 | 收益 | 代价 / 风险 |
| --- | --- | --- | --- |
| **A. 引入 `redb`** | `Cargo.toml` 增加 `redb = "<钉住版本>"` | B+ 树索引、事务、崩溃恢复由成熟库保证；实现量最小 | `Cargo.lock` 外部包从 0 变为 1+（传递依赖数**必须实测**，不得估算）；`verify_deps.check_external_deps` 必然红（见 C-1），必须同步修订 T-06 的外部依赖政策与验收期望；`cargo-deny` 需确认许可证（`deny.toml` 已允许 MIT/Apache-2.0）与 advisory 解析；CI 第 7 步当前结果未确认（C-10）；版本升级需跟进 |
| **B. 零依赖自实现** | 单文件：`magic + format_version + len + CRC32`，写临时文件 + `fsync` + 原子 `rename`；启动全量加载与校验；文件锁用 `std::fs` 创建锁文件 | `external=0` 不变；`verify_deps`/`verify_hygiene` 与 T-06 基线不动；无许可证与 advisory 面 | 需自写约 300–500 行 + 崩溃一致性测试；无 B 树，全量内存加载（按 200 条/投影、1 万条上限评估可接受）；并发仅单进程；实现期风险高于方案 A |
| **C. 先只做内存缓存** | 缓存端口 + `HashMap` 实现，持久化推迟到后续任务 | 零依赖、零文件格式风险；先把 CRUD 与账本打通 | 违反 `architecture.md` §7"冷启动免网络抖动"的目标；重启后缓存为空；必须在规格与报告中登记为"已知缺口" |

> **默认口径：不引入 `redb`（方案 B 或 C 由用户在裁决时选择）。** 若用户裁决"允许 redb"，请在确认时明确写出"允许 redb"或"允许第三方存储依赖"；仅回复"继续"不构成裁决。

---

# 附录 C 跨规格约束与已知冲突（如实登记，不修饰）

| 编号 | 冲突/约束 | 证据 | 本规格处理 |
| --- | --- | --- | --- |
| **C-1** | `verify_deps.check_external_deps` 把"9 个成员之外的一切包"判为外部依赖；引入 `redb` 会使 `external>0`，`SUMMARY` 出现失败项并退出非 0 | `scripts/verify_deps.py:231-243`；当前 `Cargo.lock` 为 9/0 | 未裁决前不引入；裁决后必须走"修订 T-06 §5.2.1-7 与 A5 期望"或"新增白名单机制"二选一，**本轮不得改 T-06 文件**（见 Q-1） |
| **C-2** | `check_skeleton_size` 对 `sc-store` 入口要求 ≤ 15 行、去注释后不得出现 `use `/`struct `/`enum `/`impl `/`trait `/`const `/`static ` | `scripts/check_repo_hygiene.py:16-23,111-137`；`SKELETON_PHASE_CRATES = 9 − {sc-core}` | 入口只写 `//!` 与 `pub mod …;`；业务代码放子模块；**禁止 `pub use`**（命中 `use `）。不改脚本（Q-11） |
| **C-3** | `development.md` §4.1 要求每个 crate 用 `thiserror` 定义错误 | `docs/development.md:110` | 默认零第三方：手写 `StoreError` 的 `Display`/`Error`；与文档的偏差在实现报告中登记（延续 T-07 Q-2 口径） |
| **C-4** | `check_dev_edges` 要求 `dev_edges=0`、`build_edges=0`；测试不得引入 `tempfile`/`rand`/`uuid`/`rstest` | `scripts/verify_deps.py:215-225` | 测试用 std：临时目录自建、确定性向量；见 Q-12 |
| **C-5** | T-06 A10 的 `I-1 rust_sources=9`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16` 是 2026-11-16 基线；T-08 新增 `.rs` 必然改变 `I-1`，若改脚本还会改变 `I-2/I-3` | T-06 spec §5.6.2 A10 注 3；T-07 已实测 `I-1=23` | 不改 T-06 文件；报告中并列"基线 9 / T-07 23 / T-08 N"；脚本是动态计数，不会因新增 `.rs` 变红 |
| **C-6** | `architecture.md` §8 写"云表写入冲突…冲突时以后写者为准并记录"，与乐观锁"返回冲突"语义不一致 | `docs/architecture.md:246` | 默认返回 `VersionConflict`，由上层决定重试；若要求"以后写者为准"须裁决（Q-6） |
| **C-7** | `architecture.md` §2 把"积分记账"列入 A3（`sc-gateway`），而 `todo.md` T-08 把 `credit_ledger` 放入 `sc-store` | `docs/architecture.md:54`；`docs/todo.md:53` | 默认"决策归 A3、持久化归 A9"；列为 Q-7 |
| **C-8** | `architecture.md` §7 明确"模型能力表""最近 N 条渲染数据"存本地 `redb`，与用户"外部依赖待裁决"的要求张力 | `docs/architecture.md:234-235` | 缓存目标保留，后端可替换；Q-1 显式列出三种方案与代价 |
| **C-9** | 云表协议字段级缺失：§5.1 只到方法级、§4.3 只到关系图、`sc-core/src/model.rs` 不存在 | `docs/architecture.md:162-198`；`ls crates/sc-core/src` | **不编造字段**；Q-2 待裁决；本规格只定义行信封与查询语义 |
| **C-10** | CI 第 7 步 `cargo-deny 0.16.3` 曾因 `RUSTSEC-2026-0480` 解析失败；已升级 `0.21.0`（commit `6466c7d`）但结果未确认；本机 `cargo test` 因 `/dev/null` 权限链接失败 exit 101 | T-07 `report.md` §6；`git log` | 不假设 CI 已绿；T-08 实现期取证需 CI 复跑；`SC2-A2/A3` 在本机可能记"未验证" |

---

# 附录 D 编写期自检（真实核对留痕）

| 核对项 | 方法 | 结果 |
| --- | --- | --- |
| 条款编号连续 | `grep -c '^| SC2-E-'` | 56（落盘后复核） |
| 类型分布一致 | 附录 A 类型列分项计数 | 21 / 16 / 7 / 5 / 7 = 56（落盘后复核） |
| 与 T-07 编号空间隔离 | 检索 `SC-E-` 与 `SC-A` 前缀 | 本文件不出现 `SC-E-`/`SC-A` 条款定义，仅引用规格路径 |
| 与 T-06 编号空间隔离 | 检索 `A1–A12`/`S-01` | 本文件不使用 `A1–A12` 作为验收编号（使用 `SC2-A*`） |
| 未编造云表字段 | 对照 `architecture.md` §5.1/§4.3/§5 | 业务列全部登记为 Q-2；仅账本与缓存字段作为"本规格建议"标注 |
| `redb` 未被默认引入 | 检索 `redb` | 仅出现在 Q-1/SC2-E-32/33/34/C-8，`Cargo.toml` 未改动 |
| 文档镜像 | `cmp` 两处副本 | 逐字节一致（落盘后复核） |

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


| 核对项 | 期望 | 取证方式 |
| --- | --- | --- |
| 未修改 `docs/specs/workspace_skeleton/` | 3 个文件 sha256 与 §头部基线一致 | `shasum -a 256` 前后对比 |
| 未修改 `.codeartsdoer/specs/workspace_skeleton/` | 3 个文件 sha256 一致且与权威目录逐字节一致 | 同上 |
| 未修改 `docs/specs/sc_core_domain/` | `spec/design/tasks/report` 四个文件 sha256 与基线一致 | 同上 |
| 未修改 `.codeartsdoer/specs/sc_core_domain/` | `spec/design/tasks` 三个文件 sha256 一致 | 同上 |
| 新规格目录独立 | 仅存在 `docs/specs/sc_store/spec.md` 与 `.codeartsdoer/specs/sc_store/spec.md` | `ls` + `cmp` |
| 未创建源码 | `crates/` 下 `.rs` 计数保持 23；`crates/sc-store/src/lib.rs` 仍为 3 行注释 | `find crates -name '*.rs' \| wc -l`；`wc -l crates/sc-store/src/lib.rs` |
| 依赖未变 | `Cargo.lock` 仍为 9 成员 / 0 外部包 | `python3 -B -c` 解析 `tomllib` |
| 编号空间隔离 | 不含 `A1–A12`、`N1/N2`、`S-01…S-10`、`SC-E-01…54` 的复用定义 | `grep` 计数 |
| T-06/T-07 进度未被改动 | `docs/todo.md` 中 T-06 75%、T-07 93% 原样 | `grep` 对应行 |