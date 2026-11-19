# 实现方案 · sc-store 存储访问首个切片（T-08）

> 版本：**v1.0** ｜ 日期：**2026-11-19** ｜ 状态：**待用户确认**
> 类型：增量架构设计（HOW） ｜ 本文档**只回答"怎么做"**：不创建、不修改任何 Rust 源码，不生成 `tasks.md`，不写逐行实现代码。
> 上游需求：`docs/specs/sc_store/spec.md` v1.0（**848 行 / 74,293 B / sha256 `5a10b4f6efe9781b4e60103b18710e3bc99c54e3d5ae73e12dfa02aefa33fe64`**；EARS **56 条** `SC2-E-01…56`；验收 **14 项** `SC2-A1…A14`；待确认 **12 项** `Q-1…Q-12`；冲突 **10 项** `C-1…C-10`）
> 上游基线（本轮**只读**）：`docs/specs/workspace_skeleton/{spec,design,tasks}.md` v1.2 · `docs/specs/sc_core_domain/{spec,design,tasks,report}.md`
> 工程背景：`docs/architecture.md` §2 A3/A7/A9、§4.3、§5.1、§5.2、§7、§8 · `docs/development.md` §1.2 §2 §4.1–§4.5 §6 · `docs/project-overview.md` §5 F9、§8 硬约束 4–5
> 用户裁决落点：**Q-1 = A（引入 `redb`）**、**Q-2（只定义行信封与查询语义，不编造业务列）**、**Q-5（云表为真相源，`redb` 仅缓存，账本 append-only）**；其余 Q 按 `spec.md` 默认口径；**测试不得引入任何 dev 依赖**。
> 编号空间隔离：本文档使用 `D-01…D-20`（方案内决策）、`U-01…U-09`（本文档待确认项）、`R-1…R-9`（存量约束）；**不定义也不改写** `SC2-E-*`、`SC2-A*`、`Q-*`、`C-*`、T-06 的 `A1–A12`/`S-01…S-10`、T-07 的 `SC-E-*`/`SC-A*`。

## 0. 事实基线（本文档全部结论的证据起点）

### 0.1 本轮实测（2026-11-19，命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| F-1 | `find crates -name '*.rs' \| wc -l` | `23` | 0 |
| F-2 | `wc -l crates/sc-store/src/lib.rs crates/sc-gateway/src/lib.rs` | `3` / `3` | 0 |
| F-3 | `python3 -B -c` 解析 `Cargo.lock` | `lock_packages=9 external=0` | 0 |
| F-4 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`packages=9 external=0`；`CONTRACT_SHA256=1a813c76…5dcdc9` | **0** |
| F-5 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`files=57`；`I-1 rust_sources=23`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`；`check_skeleton_size` → `entries=9 checked=8 violations=0` | **0** |
| F-6 | `python3 -B scripts/check_ci_contract.py` | `passed=7 failed=0`；`verify_tasks=6 violations=0` | **0** |
| F-7 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 31 tests` / `OK` | **0** |
| F-8 | `cat crates/sc-store/Cargo.toml` | 仅 `sc-core`、`sc-gateway` 两条 workspace 依赖；无 `[dev-dependencies]` | 0 |
| F-9 | `grep -n '^## \|^### ' docs/architecture.md` | §4.3 只到关系图、§5.1 只到"表名 + 条件 → 行数组/影响行数"、§7 只到"本地 `redb`" | 0 |
| F-10 | `ls -la ~/.cargo/registry`；`ls ~/.cargo/registry/cache/*/` | registry 目录仅 `CACHEDIR.TAG`（177 B）；`cache/*/` 与 `index/*/` 均 **no matches found**（exit 1）→ 本机**没有任何 crate 元数据**，`redb` 的版本与**传递依赖数量无法实测** | 0 / 1 |
| F-11 | `shasum -a 256` T-06 三文件 + T-07 四文件 | 7 个值与 `spec.md` 附录 E 落盘前基线**逐条一致**（未修改） | 0 |
| F-12 | `git status --short` | 仅 `?? docs/specs/sc_store/`（本规格目录未跟踪） | 0 |

**由 F-10 得出的硬口径**：`redb` 的传递依赖数、精确版本、许可证清单**本轮未实测**。本文档凡涉及这三项，一律写"**未实测**"，**不写估算值、不写"约 N 个"**（`SC2-E-33` 明确"传递依赖数量必须实测，不得估算"）。

**由 F-4 得出的硬口径**：`check_external_deps` 当前以"成员集合之外一律视为外部依赖"判定（`scripts/verify_deps.py:231-243`），`external=0` 是本轮唯一可判绿的形态；Q-1=A 后该判定**必然转红**（`spec.md` C-1）。这是跨规格后果，不是缺陷，必须按 §2.4 的修订方案处理。

### 0.2 用户裁决的落点（逐条可追溯，不静默扩权）

| 裁决 | 本文档落点 | 直接受影响条款 |
| --- | --- | --- |
| **Q-1 = A：引入 `redb`** | §2.1.3（`cache/backend.rs`）、§2.1.4.3（redb 表结构与事务）、§2.4（白名单机制与 T-06 AC-05 修订方案） | `SC2-E-32` → 状态由"禁止引入"转为"已裁决引入，须登记"；`SC2-E-33` 生效；`SC2-E-34` 转为不适用 |
| **Q-1 附带：`check_external_deps` 由 `external==0` 改为"白名单内"** | §2.4.1（常量）、§2.4.2（`spec.md` 补丁文本）、§2.4.3（落地顺序） | `SC2-A5`、`SC2-A13`；T-06 `AC-05`（仅给方案，**不改 T-06 文件**） |
| **Q-2：只定义行信封与查询语义** | §2.1.4.1（行信封）、§2.1.4.2（查询/分页）、§2.3.2（模型） | `SC2-E-11`、`SC2-E-12`、`SC2-E-13`、`SC2-E-55/56` |
| **Q-5：云表为真相源，`redb` 仅缓存，账本 append-only** | §2.1.4.3（缓存白名单）、§2.1.4.4（账本在云表 + 余额头）、§2.1.4.5（待补记在本地） | `SC2-E-23`、`SC2-E-35`、`SC2-E-46`、`SC2-E-47` |
| 其余 Q 按默认 | Q-3 不引 `serde`（§2.1.4.1 自实现编解码）；Q-4 端口 `pub(crate)`（§2.2.1）；Q-6 返回 `VersionConflict`；Q-7 决策归 A3；Q-8 200 条 / 300 s / LRU；Q-9 整数、允许 0 但必写 `reason`；Q-10 软删除；Q-11 不改脚本（入口 ≤15 行）；Q-12 零 dev 依赖 | 见 §2.8 逐条映射 |
| **测试不得引入 dev 依赖** | §2.6.4（临时目录、确定性向量、`fnv1a64` 自实现） | `check_dev_edges` 仍须 `dev_edges=0` |

### 0.3 术语口径（与 `spec.md` §2 严格对齐，不另造词）

| 术语 | 本文档用法 |
| --- | --- |
| 云表、存储访问（A9）、行信封、存储投影、幂等键、乐观锁版本、本地缓存、缓存键、格式版本、积分、账本条目、扣减、冲正、余额、待补记队列、存储形态检查、验收证据 | 沿用 `spec.md` §2 定义 |
| **余额头（balance head）** | 本文档新增的实现术语：一条维护"当前余额 + 版本"的云表记录，用于把"扣减"变成可 CAS 的单点闸门。它是**派生投影**，不是真相源；真相源仍是账本聚合（`SC2-E-46`）。登记为 `U-02` |
| **批次意图（batch intent）** | 本文档新增：批量写提交前落地的本地意图记录，用于崩溃后补偿。登记为 `U-07` |
| **红窗口** | `Cargo.toml` 已加 `redb`、但白名单校验尚未上线时，`verify_deps` 必红的区间。§2.4.3 给出消除顺序 |
| **本机可跑 / 仅 CI** | 本机 `cargo test` 全族 exit 101（T-07 `report.md` V-2），故"需要链接测试二进制"的判据一律只记"仅 CI" |

### 0.4 本文档待确认项（必须由用户裁决，不静默采纳）

| 编号 | 取舍 | 本文档采用 | 若否决的影响面 |
| --- | --- | --- | --- |
| **U-01** | `redb` 精确版本与许可证 | **未实测**。落地第一步用 `cargo add redb --dry-run` / `cargo search` 实测后钉住 `=X.Y.Z`，并回填 §2.4.1 常量 | `SC2-E-33` 无法取证；`deny.toml` 许可证核对无对象 |
| **U-02** | 是否新增 `credit_balance` 余额头表 | **采用**（否则 `SC2-E-39/42/46` 无法在云端不聚合的前提下成立） | 不采用则余额只能每次全量扫账本，违反 `SC2-E-12` 与性能预算 |
| **U-03** | 幂等去重是否依赖云端唯一约束 | 未知（Q-2）。采用"读-写-复核"三段式，**尽力去重**并登记最坏窗口 | 若云端支持唯一约束，可退化为单次写；若明确不支持，需追加对账任务 |
| **U-04** | 本轮 CRUD/账本门面是否公开 | **`pub(crate)` 门面 + 公开类型**。跨 crate 接线推迟到 Q-4 端口定稿 | 若要求立即接线，须先定稿 `sc-gateway` 端口并新增跨 crate 契约条款（`SC2-E-53` 冲突） |
| **U-05** | 软删除标记列是否存在于云端 | 未定义（Q-2/Q-10）。默认视图用条件过滤；列不存在时退化为"客户端过滤 + 强制 `limit` + 游标续页" | 若确认无该列，`SC2-E-20` 的"默认视图"须改为客户端过滤口径 |
| **U-06** | `SC2-A8` 要求的 `sha256` 单一 | 零依赖下自实现 `fnv1a64` 做序列指纹，报告中写 `fnv1a64=`（**不得写 `sha256=`**，沿用 T-07 V-9 口径） | 若坚持字面 `sha256`，需自实现 SHA-256（约 200 行）或引入 `sha2`（新增外部依赖，须扩白名单） |
| **U-07** | 批量写"补偿"是否可接受（非事务） | **接受**，并落 `batch intent` + 启动恢复 | 若要求严格事务，须先证明云端支持批写事务（Q-2），否则 `SC2-E-17` 不可达 |
| **U-08** | 缓存命中时是否更新 LRU 序（写放大） | 采用 `Durability::None` 的轻量写事务更新 `last_used_seq` | 若禁止命中写，LRU 退化为 FIFO，`SC2-E-30` 的"最久未使用"语义不成立 |
| **U-09** | 缓存目录位置 | 由 `CacheConfig.dir` 注入（默认占位见 §2.1.4.3），**不进仓库目录** | 若要求固定路径，须在 `SC2-E-08` 之外新增目录策略条款 |

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

> 判定依据：代码/配置中存在**可复用的契约载体**（类型、常量、校验器、依赖边），且与需求条款语义一致。匹配度不足 100% 的项**必须写明差异**，不得四舍五入为"已实现"。

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| `SC2-E-09` 单一存储出口的**依赖前置**：`sc-store` 允许依赖 `sc-core` + `sc-gateway` | 成员清单已声明两条 workspace 依赖；允许矩阵含 `sc-store → sc-core`、`sc-store → sc-gateway` | `crates/sc-store/Cargo.toml:8-10`；`docs/specs/workspace_skeleton/spec.md` §5.2.1-3 表格 | 100%（依赖边就位，`db.*` 调用面=0，尚未实现） |
| `SC2-E-10` 载荷必须为 `sc-core` 已校验类型 | `Kp`、`Source`、`KnowledgeNode`、`KpId`/`NodeId`/`SourceId` 已存在且各有 `try_new`/`parse` | `crates/sc-core/src/knowledge.rs:185,492`；`crates/sc-core/src/tree.rs:34`；`crates/sc-core/src/id.rs:29,64,99` | 100%（类型载体就位，`sc-store` 尚未引用） |
| `SC2-E-50` `DomainError` 原样上抛 | `DomainError` 20 变体 + 稳定 `code()`（`domain.*`） | `crates/sc-core/src/error.rs:179-203` | 100%（承载类型就位，包装层未写） |
| `SC2-E-51` 错误码命名空间分离的**前提** | `sc-core` 已占用 `domain.*` 前缀；`sc-gateway` 尚无错误类型（3 行注释） | `crates/sc-core/src/error.rs:181-200`；`crates/sc-gateway/src/lib.rs:1-3` | 75%（`domain.*` 可对齐；`gateway.*` 无对象可对齐，只能按前缀字符串约定） |
| `SC2-E-07` 入口三要素注释 | `//!` 职责 / 组件 / "本 crate 不做"三行；校验器断言存在 | `crates/sc-store/src/lib.rs:1-3`；`scripts/check_repo_hygiene.py:96-107` | 100%（原文保留，仅在其后追加） |
| `SC2-E-11` 表名/字段名集中登记的**约束面** | 入口业务关键字扫描（`use `/`const `/`static `/`struct `/`enum `/`impl `/`trait `） | `scripts/check_repo_hygiene.py:16-23,110-136` | 100%（作为约束生效；登记模块本身待新建） |
| ULID 生成（`ledger_id`/`run_id` 注入源） | `Ulid::from_parts`/`parse`/`to_text`、`UlidGenerator::generate`（严格单调） | `crates/sc-core/src/ulid.rs:56,71,105,158` | 100%（可直接复用，不自实现） |
| 存储形态检查所需的文本原语 | `char_count`、`truncate_display`（≤32 字符 + 省略） | `crates/sc-core/src/text.rs`（`pub(crate)`，仅 `sc-core` 内可用） | 25%（**不可跨 crate 使用**，`sc-store` 须自写一份同名语义，见 §2.1.4.7） |
| `SC2-A13` 跨规格门禁可判定 | `verify_deps` 9 断言、`check_repo_hygiene` 8 断言、`check_ci_contract` 7 断言 | `scripts/verify_deps.py:246-257`；`scripts/check_repo_hygiene.py:191-201`；`scripts/check_ci_contract.py:90-99` | 100%（F-4/F-5/F-6 全绿） |
| 性能预算的可复制范式 | CI 第 12 步 `cargo test -p sc-core --release perf_ -- --ignored --nocapture` | `.github/workflows/ci.yml:72-73` | 75%（范式可复制；`sc-store` 步尚未建） |

**结论**：`sc-store` 的**能力实现为 0 项**；上表 11 项全部是"载体就位、实现未写"，不得据此声明任何 `SC2-E` 已满足。

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| `SC2-E-33` 引入 `redb` 后须登记版本/许可证/计数 | `check_external_deps` 以"非成员即外部"判定，`external==0` 才通过（`scripts/verify_deps.py:231-243`） | 判定语义从"零外部"变为"白名单内"；**新增语义**而非放宽数字 | `scripts/scverify/contracts.py` 增 `EXTERNAL_DEPENDENCY_WHITELIST`；`check_external_deps` 改为**双向差集**（未登记的 external 与登记但未出现的条目都要红）。详见 §2.4 |
| `SC2-A5` 期望值随 Q-1 变化 | T-06 `spec.md` §5.6.2 A5 明写"未裁决：`external=0`" | 裁决后 `external>0` 是**跨规格后果**，不是缺陷 | 只给 `spec.md` 补丁文本（§2.4.2），**不改 T-06 文件** |
| `SC2-E-07` 公共 API 文档 | 现 3 行注释、零公共类型 | 需 `#![deny(missing_docs)]` + 每个 `pub` 项 `///`；入口仍 ≤15 行 | 入口只放 `#![…]` 与 `pub mod`；业务模块放子文件。**不改 `SKELETON_PHASE_CRATES`**（Q-11） |
| `SC2-A12` 性能取证 | CI 第 12 步只覆盖 `sc-core` | `sc-store` 四项指标需独立步骤 | CI 增 1 步（§2.7.3），不触碰现有 7 条断言 |
| `check_skeleton_size` 的 `checked=` 证据 | 现 `entries=9 checked=8`（`sc-core` 已退出） | `sc-store` **仍在集合内**，入口必须 ≤15 行且无业务关键字 | 入口按 §2.1.3 的"15 行布局"编写；`checked` 保持 8，证据不变 |
| `I-1 rust_sources` 计数 | 现 `23`（动态计算） | T-08 新增 17 个 `.rs`（14 个 `src` + 3 个 `tests`）→ 预计 `40` | **不改脚本**；报告并列"T-06 基线 9 / T-07 实测 23 / T-08 实测 N"（`spec.md` §5.5.4-3） |

### 1.1.3 需要新增的功能或接口

按 `spec.md` 的 5 组能力划分。每组给出输入、输出、核心逻辑与依赖关系；**这些是"能力接口"，不是代码实现**。

#### G1 · 云表 CRUD 抽象（对应 `spec.md` §5.1）

| 项 | 内容 |
| --- | --- |
| 新增物 | `registry`（表/字段/投影登记）、`envelope`（行信封与 schema 判定）、`codec`（零依赖编解码 + 指纹）、`query`（条件/分页/排序校验）、`crud`（门面）、`port`（`pub(crate)` 云端口与会话端口） |
| 输入 | `TableId` + `RowKey` + `IdempotencyKey` + `expected_version` + 已校验实体载荷（`Kp`/`KnowledgeNode`/`Source`/ID newtype） |
| 输出 | 行数组 / 影响行数 / `duplicate` 标记 / `StoreError` |
| 核心逻辑 | 先做**存储形态检查**（非空、长度、ID 文本形态、schema 版本、金额整数性），再做参数边界校验（`limit`/`offset`/条件字段白名单），最后单次经 `CloudPort` 调用；读路径解码后交 `sc-core` 重新校验 |
| 依赖 | G5（错误模型）、`sc-core`（类型与 `DomainError`）、`sc-gateway`（端口宿主） |

#### G2 · 本地缓存（对应 `spec.md` §5.2）

| 项 | 内容 |
| --- | --- |
| 新增物 | `cache/mod.rs`（门面与键构造）、`cache/backend.rs`（redb 表与事务）、`cache/policy.rs`（TTL、LRU、锁与降级） |
| 输入 | `format_version` + `TableId` + `RowKey` + `ProjectionId`、注入的 `now_ms`、`CacheConfig` |
| 输出 | 命中投影 / 未命中回源标记 / `cache_degraded` / `cache_corrupt_rebuilt` / `cache_format_reset` |
| 核心逻辑 | 四段式键；读事务内完成"版本 + 指纹 + TTL"三重校验；写路径先提交云表再按"表 + 主键"失效全部投影；损坏/版本不符**整份丢弃重建**；目录不可写 → 降级直连 |
| 依赖 | G1（回源）、`redb`（Q-1=A）、G5 |

#### G3 · 积分账本（对应 `spec.md` §5.3）

| 项 | 内容 |
| --- | --- |
| 新增物 | `ledger/mod.rs`（门面 + 扣减协议 + 对账）、`ledger/model.rs`（条目十字段 + 形态校验）、`ledger/pending.rs`（待补记队列，落 `local_durable`） |
| 输入 | `run_id` / `step` / `tool` / `amount` / `direction` / `idempotency_key` / `request_id` / `occurred_at_ms` / `reason` / `original_ledger_id` |
| 输出 | `ledger_id` + `balance_after` + `duplicate` / `InsufficientCredit{balance,required}` / `OutOfOrder{last_step,incoming_step}` / `PendingRecorded{pending_id}` / `BalanceMismatch{ledger,materialized}` |
| 核心逻辑 | 幂等查询 → `step` 单调判定 → 余额头 CAS（闸门）→ 账本追加；冲突与失败走补偿（余额头回滚 + 待补记）；冲正只追加反向条目 |
| 依赖 | G1（云表访问）、G2（`local_durable` 表与锁）、`sc-core::ulid`（ID 注入） |

#### G4 · 存储契约边界与兼容（对应 `spec.md` §5.4）

| 项 | 内容 |
| --- | --- |
| 新增物 | `error.rs`（`StoreError` + `code()` + `is_retryable()`）、`redact.rs`（日志截断）、`port.rs`（会话判定） |
| 输入 | `sc-core` 的 `DomainError`、云错误码前缀、空会话 |
| 输出 | `StoreError::Domain(DomainError)` 原样包装、`store.*` 稳定错误码、`retryable` 标注、`NotAuthenticated` |
| 核心逻辑 | **只做一次调用**，不重试、不熔断、不改写错误码；`Display` 单行；用户内容截断 ≤32 字符 + `…` |
| 依赖 | G5、`sc-core::error` |

#### G5 · 错误与可观测（贯穿）

| 项 | 内容 |
| --- | --- |
| 新增物 | `error.rs` 的变体表、`redact.rs`、结构化日志事件名（`cache_degraded`、`cache_corrupt_rebuilt`、`cache_format_reset`、`cache_invalidate_failed`、`ledger_dup_key_detected`、`dirty_batch`） |
| 输入 | 所有失败路径 |
| 输出 | `StoreError`（含 `request_id`）+ 事件日志 + 计数 |
| 核心逻辑 | 单一枚举；每个变体有稳定码；日志不含正文与 prompt |
| 依赖 | 无（被 G1–G4 依赖） |

**新增物依赖关系（箭头＝"依赖"）：**

```plantuml
@startuml
skinparam componentStyle rectangle
package "sc-store 新增能力" as S {
  package "G1 云表 CRUD" as G1 {
    [registry] as RG
    [envelope] as EV
    [codec] as CD
    [query] as QY
    [crud] as CR
    [port pub(crate)] as PT
  }
  package "G2 本地缓存" as G2 {
    [cache 门面] as CA
    [cache/backend redb] as CB
    [cache/policy TTL·LRU·锁] as CP
  }
  package "G3 积分账本" as G3 {
    [ledger 门面] as LG
    [ledger/model] as LM
    [ledger/pending] as LP
  }
  package "G4/G5 边界与错误" as G4 {
    [error StoreError] as ER
    [redact] as RD
  }
}
[sc-core] as CORE
[sc-gateway 端口宿主] as GW
[redb] as RDB

CR --> RG
CR --> EV
CR --> CD
CR --> QY
CR --> PT
CR --> ER
CA --> CB
CA --> CP
CA --> CR : 未命中回源
LG --> CR : 云表读写
LG --> LP
LG --> LM
LP --> CB : local_durable
CB --> RDB
PT --> CORE : 类型 / DomainError
PT --> GW : db.* / auth.session
ER --> CORE : Domain(DomainError)
ER --> RD
@enduml
```

## 1.2 存量功能详细分析

> 本节只分析"T-08 会触碰或会破坏"的存量契约；与需求无关的实现细节不展开。

### 1.2.1 `verify_deps.py` 的 9 条契约（`scripts/verify_deps.py`）

| 检查（中文名 / 函数名） | 契约要点 | 对 T-08 的约束 |
| --- | --- | --- |
| 成员集合精确为 9 / `check_member_set` | `EXPECTED_MEMBER_COUNT = 9`，名称集合精确匹配（`:74-84`） | 不新增 crate |
| 成员路径符合 `crates/<name>` / `check_member_paths` | `manifest_path` 必须等于 `crates/<name>/Cargo.toml`（`:87-100`） | 不移动清单 |
| 依赖边双向差集为空 / `check_edge_set` | 允许边 21 条**运行时解析 `spec.md`**（`:32-63`）；`sc-store` 出度 2（`:103-121`） | `redb` 是**外部包**，不进 `normal_edges`（该函数只保留 `sc-*` 端点，见 `scripts/scverify/cargo.py`），故边集不受影响 |
| 无反向或同级依赖 / `check_reverse_edges` | rank 由允许矩阵最长路径推导（`:124-148`） | `sc-store` rank 仍为 2 |
| `sc-core` 为叶子且无禁用库 / `check_leaf_purity` | `cargo tree -p sc-core` 中 `reqwest/tokio/tauri` 命中 0（`:161-175`） | `redb` 只挂在 `sc-store` 下，不影响 `sc-core` |
| `sc-agent` 不依赖 `sc-store`（R3） / `check_agent_no_store` | 边与树双重判定（`:178-191`） | 不引入 `sc-agent → sc-store` |
| 依赖图无环 / `check_no_cycle` | DFS 三色标记（`:194-214`） | 无新增内部边 |
| 无 dev/build 依赖边 / `check_dev_edges` | `dev_edges=0`、`build_edges=0`（`:217-228`） | **测试不得引入 dev 依赖**（Q-12）；`redb` 必须是 `[dependencies]` 常规依赖 |
| 无外部依赖 / `check_external_deps` | `packages` 中非成员包数 == 0（`:231-243`） | **T-08 唯一必红的检查**，按 §2.4 改为白名单判定 |
| 契约指纹 / `print_contract_sha256` | 对 `spec.md` §5.2 表格块做 sha256，只打印不判定（`:66-71,298`） | T-08 **不改** `workspace_skeleton/spec.md`，指纹应保持 `1a813c76…5dcdc9` |

### 1.2.2 `check_repo_hygiene.py` 的 8 条契约（`scripts/check_repo_hygiene.py`）

| 检查（中文名 / 函数名） | 契约要点 | 对 T-08 的约束 |
| --- | --- | --- |
| 文件类型符合 L1–L5 分层 / `check_file_whitelist` | `crates/**` 只允许 `.rs` 与 `Cargo.toml`（`:36-60`） | 不新增 `crates/**` 下非 `.rs` 文件；**不得**放测试夹具文件、`.md` 说明、`build.rs` 之外的构建脚本 |
| 禁止产物计数为 0 / `check_forbidden_artifacts` | `node_modules`、`.js/.ts/.tsx/.css/.swift/.kt/.sh`、`package.json`（`:63-77`） | 缓存 DB、待补记文件**不得落进仓库目录**（`U-09`） |
| 云调用红线词计数为 0 / `check_cloud_keyword` | 扫描 `contracts.CLOUD_KEYWORDS`（`:80-85`），后者含 `createWorkBuddyCloud`、`/.cloud/llm/`、`api_key`、`apiKey` | **源码与注释都不得出现这四个词**；`SC2-E-06` 另禁 `http(s)://` 与 `endpoint`/`token` 字面量（`SC2-A6` 的分项 grep） |
| 无绝对路径残留 / `check_abs_path` | 扫描 `/Users/`、`/home/`（`:88-93`） | 测试与注释不得写死本机路径；缓存目录必须由配置注入 |
| 入口注释含职责与不做 / `check_crate_header` | 9 个入口各含 `//!` 与"不做"（`:96-107`） | 保留 `crates/sc-store/src/lib.rs:1-3` 原文 |
| 入口体积与业务关键字达标 / `check_skeleton_size` | 仅对 `SKELETON_PHASE_CRATES`（9 成员 − `sc-core`，含 `sc-store`）断言入口 ≤15 行且无 7 类关键字（`:110-136`） | **硬约束**：`lib.rs` ≤15 行、不得出现 `use `/`struct `/`enum `/`impl `/`trait `/`const `/`static `/`pub use` |
| 脚本仅使用标准库 / `check_script_stdlib_only` | AST 扫描 import 根名（`:139-160`） | 若按 §2.4 改脚本，**只能用标准库** |
| pyproject 零第三方依赖 / `check_py_deps_empty` | `project.dependencies == []`（`:163-172`） | 同上 |
| 不变量 I-1…I-4 / `invariant_lines` | `rust_sources`/`tool_sources`/`non_rust_sources`/`forbidden_hits`（`:175-188`） | `I-1` 将随新增 `.rs` 增大；**不改断言**，报告并列三个时点 |

**关键推论（写进实现约定）**：`sc-store` 入口 D-01 的 `lib.rs` 布局为"3 行三要素 + 2 行 crate 属性 + 5–7 行 `pub mod` + 1 行空行"，**上限 15 行**；子模块（`cache/mod.rs`、`ledger/mod.rs` 等）不在 `_entry_files` 的 glob 内（`:31-33` 只匹配 `crates/*/src/{lib.rs,main.rs}`），因此可正常声明类型与函数。

### 1.2.3 `check_ci_contract.py` 的 7 条契约（`scripts/check_ci_contract.py`）

| 检查（中文名 / 函数名） | 契约要点 | 对 T-08 的约束 |
| --- | --- | --- |
| CI 触发范围覆盖 PR 与 main / `check_ci_trigger` | 文本含 `pull_request`、`push`、`branches:`（`:37-39`） | 不改触发 |
| CI 必过步骤齐全 / `check_ci_required_steps` | 7 个 `just <task>` 引用必须全部出现（`:42-44`） | 新增步骤**不得删除**现有 7 条引用 |
| 三项 skipped 显式声明 / `check_ci_skipped_steps` | `[skipped][T-09]/[T-24]/[T-01]` 三个标记（`:47-53`） | 新增步骤插入位置须避开这三个标记的文本 |
| CI 无掩盖失败写法 / `check_ci_no_masking` | 禁 `continue-on-error`、`|| true`、`set +e`（`:56-58`） | 新增步骤不得包裹降级写法 |
| CI 缓存键含两个哈希 / `check_ci_cache_key` | `hashFiles('rust-toolchain.toml')` 与 `hashFiles('Cargo.lock')`（`:61-65`） | 新增步骤不影响；`Cargo.lock` 因 `redb` 变化**正是**缓存键应失效的场景 |
| CI 不硬编码 Rust 版本 / `check_toolchain_pin` | 文本中不得出现 `1.85`（`:68-70`） | 新增步骤不得写版本号 |
| justfile 无第二套判定逻辑 / `check_no_duplicate_logic` | 逐个 `verify-*` 任务体断言以 `python3 -B` 开头、且不含 `cargo metadata`/`cargo tree`（`:73-87`） | **若新增 `verify-deps-whitelist` 任务，必须只调 `python3 -B`**；更稳的做法见 §2.4.3 |

### 1.2.4 `sc-core` 可复用面（`sc-store` 单向依赖的边界）

| 复用对象 | 位置 | 复用方式 | 明确不复用 |
| --- | --- | --- | --- |
| `DomainError`（20 变体）+ `code()` | `crates/sc-core/src/error.rs:179-203` | 作为 `StoreError::Domain` 的载荷**原样承载**，不转字符串、不改码 | 不在 `sc-store` 重新判定 `domain.*` 语义 |
| `Kp` / `Source` / `KnowledgeNode` + `KpId`/`NodeId`/`SourceId` | `knowledge.rs:185,492`；`tree.rs:34`；`id.rs:29,64,99` | 作为 `StorePayload` 的**唯一合法载荷**；解码后调用 `try_new` 重新校验 | 不定义镜像结构（`SC2-E-10`） |
| `Ulid` / `UlidGenerator` | `ulid.rs:56,71,105,158` | 账本 `ledger_id`、`run_id` 的注入与校验 | 不自实现 Base32 |
| `text::truncate_display` 的语义 | `text.rs`（`pub(crate)`） | **不能跨 crate 调用**；`sc-store` 自写 `error/redact.rs`，语义对齐（≤32 字符 + `…`） | 不把 `text` 模块改为 `pub`（会扩大 core 的 API 面） |

### 1.2.5 存量约束与风险（设计不可协商项）

| # | 约束 | 证据 | 对设计的硬性影响 |
| --- | --- | --- | --- |
| R-1 | 零外部依赖在 Q-1=A 后**只对被白名单覆盖的部分**成立 | F-4 + `spec.md` C-1 | `redb` 是**唯一**被批准的外部依赖；其传递依赖须逐条登记（未实测） |
| R-2 | 零 dev/build 依赖 | `verify_deps.py:217-228` | 测试只能用 `std`；临时目录、随机数、时钟全部自造 |
| R-3 | `crates/**` 只允许 `.rs` 与 `Cargo.toml` | `check_repo_hygiene.py:36-60` | 缓存 DB / 待补记文件不得进仓库；测试夹具用内存构造 |
| R-4 | `sc-store` 入口 ≤15 行、无 7 类关键字 | `check_repo_hygiene.py:110-136` + `SKELETON_PHASE_CRATES:17` | 入口只放 `#![…]` 与 `pub mod`；**禁用 `pub use`** |
| R-5 | 红线词在整个 `crates/sc-store/src` 命中 0 | `CLOUD_KEYWORDS`（`contracts.py:112-117`）+ `SC2-E-06` | 源码、注释、错误文案都不得出现 `createWorkBuddyCloud`、`/.cloud/llm/`、`api_key`、`apiKey`、`http(s)://`、`endpoint`、`token` |
| R-6 | `unwrap_used = "deny"`（workspace lint） | `Cargo.toml:30-31`；`clippy.toml:1-3` | 生产代码用 `match`/`?`；测试模块由 `allow-unwrap-in-tests` 放行 |
| R-7 | 工具链 1.85.0（edition 2024） | `rust-toolchain.toml:1-4` | 不使用 1.85 之后稳定的 API（含 `Option::is_none_or` 等新方法须核版本） |
| R-8 | 本机 `cargo test` 不可执行 | T-07 `report.md` §0.3/§6（`/dev/null` 权限导致链接失败，exit 101） | 所有运行期判据只能"仅 CI"；本机最多做 `cargo check --all-targets`（编译不链接） |
| R-9 | `check_external_deps` 当前语义严格 | F-4 | Q-1=A 与 `Cargo.toml` 变更必须在**同一个 PR** 内与脚本修订一起落地（§2.4.3），否则提交即红 |
---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

`sc-store` 是**进程内库**，没有独立进程、没有网络监听、没有自己的凭据。

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

node "上层 crate（T-08 本轮不接线，见 U-04）\nsc-tools / sc-agent / sc-ingest / sc-cli" as Upper
rectangle "sc-store（A9 存储访问）" as Store {
  [CRUD 门面] as CR
  [缓存门面] as CA
  [账本门面] as LG
}
node "sc-core（A7）\n实体 · ID · DomainError" as Core
node "sc-gateway（A3）\n云桥端口（Q-4 未定稿）" as Gw
node "云 Database（经 A2 云桥）\n业务表 · credit_ledger · credit_balance" as Cloud
node "本地文件系统\nredb 缓存 DB · 待补记 · 批次意图" as Disk
node "Rust 工具链 / CI 门禁" as Tool

Upper --> Store : 进程内同步调用（本轮 0 次）
Store --> Core : 类型与 DomainError（编译期）
Store --> Gw : db.select/insert/update/delete\nauth.session（同步，每次读写 1 次）
Gw --> Cloud : 表名 + 条件（经 JS 桥）
Store --> Disk : redb 事务（每次读 1 次 / 每次写 1 次）
Tool --> Store : 只读静态扫描（每次提交）
@enduml
```

| 交互方 | 协议 | 频率 | 说明 |
| --- | --- | --- | --- |
| 上层 crate | 进程内同步函数调用 | 本轮 0（U-04） | 门面为 `pub(crate)`；公开的是类型与 `Store` 方法 |
| `sc-core` | 编译期类型引用 + 运行期 `try_new` 重新校验 | 每次读写 | 单向；`sc-core` 不感知 `sc-store` |
| `sc-gateway` | 同步方法调用，1 次不重试 | 每次读写 1 次 | `SC2-E-52`：不持有 SDK/客户端；`SC2-E-54`：不重试 |
| 云 Database | 经 A2 云桥（JS 侧） | 随调用 | 端到端时延不计入 `SC2-E-01` 预算 |
| 本地文件系统 | redb 单文件 + 单进程独占锁 | 读 1 事务 / 写 1 事务 | 失败可降级（`SC2-E-28`） |
| 校验脚本 / CI | 只读静态扫描与 `cargo` 调用 | 每提交 | 不进入运行时路径 |

**上下文层面的三条硬边界**（同时是验收对象）：

1. **`sc-store` 不出现第二套云访问**：`grep -rnE 'db\.(select|insert|update|delete)' crates/sc-store/src` 命中 > 0，`crates/{sc-tools,sc-agent,sc-cli}/src` 命中 = 0（`SC2-E-09`）。
2. **`sc-store` 不持有凭据面**：无 `http(s)://`、无 `endpoint`、无 `api_key`/`apiKey`、无 `createWorkBuddyCloud`、无 `/.cloud/llm/`（`SC2-E-06`）。
3. **`sc-store` 不读系统时钟**：所有时间戳由调用方注入（`spec.md` §6.1-4、§6.3-4、`SC2-E-26` 的"可控时钟"前提）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle

package "crates/sc-store/src" as SRC {
  component "lib.rs（入口 ≤15 行）\n#![deny(missing_docs)]\n只写 pub mod" as LIB
  component "error.rs\nStoreError · code() · is_retryable()" as ERR
  component "registry.rs\nTableId · FieldId · ProjectionId\nCACHE_WHITELIST · 上限常量" as REG
  component "envelope.rs\nRowEnvelope · SchemaVersion\n存储形态检查" as ENV
  component "codec.rs\n零依赖编解码 · fnv1a64" as COD
  component "query.rs\nQuery · Page · Cursor\nlimit/offset/order 校验" as QRY
  component "crud.rs\n门面：select/insert/update\nsoft_delete/batch" as CRUD
  component "crud/port.rs（pub(crate)）\nCloudPort · SessionPort" as PORT
  component "error/redact.rs（pub(crate)）\n截断 ≤32 + 省略" as RED
  package "cache/" as CDIR {
    component "mod.rs\n门面 · 四段键 · 失效 · 降级" as CACH
    component "backend.rs（pub(crate)）\nredb 表 · 事务 · 打开与重建" as BACK
    component "policy.rs（pub(crate)）\nTTL · LRU · 独占锁" as POL
  }
  package "ledger/" as LDIR {
    component "mod.rs\n扣减协议 · 冲正 · 对账" as LEDG
    component "model.rs\nLedgerEntry 十字段校验" as LMOD
    component "pending.rs\n待补记队列（local_durable）" as PEND
  }
}

LIB --> ERR
LIB --> REG
LIB --> ENV
LIB --> COD
LIB --> QRY
LIB --> CRUD
LIB --> CACH
LIB --> LEDG
CRUD --> PORT
CRUD --> ENV
CRUD --> COD
CRUD --> QRY
CRUD --> REG
CRUD --> ERR
CRUD --> CACH : 写后失效
CACH --> BACK
CACH --> POL
CACH --> REG : 白名单
LEDG --> CRUD : 云表读写
LEDG --> LMOD
LEDG --> PEND
PEND --> BACK
ERR --> RED
PORT --> ERR
@enduml
```

**依赖规则（写进实现约定，评审逐条核对）**

1. `lib.rs` 只声明模块，**不写任何类型、函数、常量**，也**不用 `pub use`**（R-4）。
2. `crud/port.rs` 为 `pub(crate)`；`CloudPort` / `SessionPort` 的类型名**不得出现在任何 `pub` 项的签名里**（`SC2-E-53`）。
3. `crud.rs` 是**唯一**调用 `CloudPort` 的模块；`cache` 与 `ledger` 都经 `crud` 回源/落库，不直接碰端口。
4. `backend.rs` 是**唯一**接触 `redb` 的模块；`cache/`、`ledger/pending` 只用它的表常量与事务包装。这条把"换后端只改一个文件"变成结构事实。
5. `registry.rs` 是**全 crate 唯一**出现表标识字面量的地方（`SC2-E-11`）；其他模块只能引用 `TableId` 变体。
6. `sc-store` **不**实现任何 `domain.*` 判定（`SC2-E-49`）：源码中不得出现 `KpType`、`difficulty`、`CycleDetected`、`DuplicateSiblingTitle` 等业务判定符号（只允许把它们作为 `DomainError` 的值透传，不得 `match` 其内部字段做二次判定）。

### 2.1.3 模块与文件清单

> 行数上限是"单文件可被一次评审读完"的工程约束（评审粒度约 600 行），**不是**规格条款；超限应拆子模块。表内"可见性"指**模块声明**的可见性。

| # | 文件 | 状态 | 职责 | 可见性 | 行数上限 | 主要对外项 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `crates/sc-store/src/lib.rs` | 修改（现 3 行） | crate 文档三要素 + 两条 crate 属性 + 8 条 `pub mod` | 根 | **≤15（硬约束 R-4）**，设计布局 **15 行（恰好等于上限、零余量）** | — |
| 2 | `crates/sc-store/src/error.rs` | 新增 | `StoreError`（25 变体）、`code()`、`is_retryable()`、手写 `Display`/`Error` | `pub mod` | ≤ 460 | `StoreError`、`StoreErrorCode` |
| 3 | `crates/sc-store/src/registry.rs` | 新增 | 表/字段/投影登记、缓存白名单、上限常量（`DEFAULT_LIMIT`/`MAX_LIMIT`/`MAX_OFFSET_SPAN`/`CACHE_CAP_PER_PROJECTION`/`CACHE_TTL_MS`） | `pub mod` | ≤ 300 | `TableId`、`FieldId`、`ProjectionId`、常量 |
| 4 | `crates/sc-store/src/envelope.rs` | 新增 | `RowEnvelope`、`SchemaVersion`、`RowKey`、`IdempotencyKey`、软删除视图、存储形态检查 | `pub mod` | ≤ 380 | `RowEnvelope`、`EnvelopeMeta`、`RowView`、`ShapeRule` |
| 5 | `crates/sc-store/src/codec.rs` | 新增 | 载荷编解码（字段序 + 显式长度）、`fnv1a64` 指纹、`StorePayload` 密封 trait | `pub mod` | ≤ 400 | `StorePayload`（sealed）、`encode`/`decode`、`fnv1a64` |
| 6 | `crates/sc-store/src/query.rs` | 新增 | `Query`/`Page`/`Cursor`/`OrderKey`、`limit`/`offset`/条件字段校验 | `pub mod` | ≤ 320 | `Query`、`Page`、`Cursor`、`OrderKey` |
| 7 | `crates/sc-store/src/crud.rs` | 新增 | 门面：`select`/`insert`/`update`/`soft_delete`/`write_batch`、幂等、乐观锁、批量补偿 | `pub mod` | ≤ 620 | `Store`（含方法）、`InsertSpec`、`UpdateSpec`、`BatchSpec`、`WriteOutcome` |
| 8 | `crates/sc-store/src/crud/port.rs` | 新增 | 云端口与会话端口的**内部** trait 与请求/响应结构 | **`pub(crate)`** | ≤ 240 | `CloudPort`、`SessionPort`、`CloudRequest`、`CloudResponse`、`CloudError` |
| 9 | `crates/sc-store/src/cache/mod.rs` | 新增 | 缓存门面：四段键、读路径三重校验、写后失效、降级 | `pub mod` | ≤ 460 | `Cache`、`CacheKey`、`CacheConfig`、`CacheHit`、`CacheOutcome` |
| 10 | `crates/sc-store/src/cache/backend.rs` | 新增 | redb 表定义、读写事务、打开/重建/格式重置、`Durability` 策略 | **`pub(crate)`** | ≤ 420 | `CacheDb`、`CACHE_META`…（表常量） |
| 11 | `crates/sc-store/src/cache/policy.rs` | 新增 | TTL 判定、LRU 序号与淘汰、单进程独占判定、降级分类 | **`pub(crate)`** | ≤ 240 | `Policy`、`DegradeReason` |
| 12 | `crates/sc-store/src/ledger/mod.rs` | 新增 | 账本门面：追加、幂等、`step` 单调、余额头 CAS、冲正、按 `run_id` 聚合、对账 | `pub mod` | ≤ 520 | `Ledger`、`DebitRequest`、`ReversalRequest`、`RunSummary`、`ReconcileReport` |
| 13 | `crates/sc-store/src/ledger/model.rs` | 新增 | `LedgerEntry` 十字段 + 形态校验 + 稳定排序键 | `pub mod` | ≤ 340 | `LedgerEntry`、`LedgerDirection`、`CreditAmount`、`LedgerId`、`RunId`、`Step` |
| 14 | `crates/sc-store/src/ledger/pending.rs` | 新增 | 待补记队列：落 `local_durable`、补记、计数 | `pub(crate)` | ≤ 300 | `PendingQueue`、`PendingId`、`PendingRecord` |
| 15 | `crates/sc-store/src/error/redact.rs` | 新增 | 日志与错误文案截断（≤32 字符 + `…`）、prompt 关键字抑制 | **`pub(crate)`** | ≤ 140 | `truncate_for_log`、`redact` |
| 16 | `crates/sc-store/tests/public_contract.rs` | 新增 | 公开类型契约：错误码前缀/唯一性、`Display` 单行、`Query` 校验、信封校验 | 集成测试 | ≤ 320 | 8 个 `#[test]` |
| 17 | `crates/sc-store/tests/determinism.rs` | 新增 | 100 次重复投递的输出指纹单一、分页顺序稳定 | 集成测试 | ≤ 260 | 4 个 `#[test]` |
| 18 | `crates/sc-store/tests/perf_budget.rs` | 新增 | `SC2-A12`：`#[ignore]`，release 下四项 p95 | 集成测试 | ≤ 260 | 4 个 `#[test]`（全 `#[ignore]`） |

**合计**：`src/**` **新增 14 个 `.rs` + 修改 1 个 `lib.rs`**；`tests/**` **新增 3 个 `.rs`**。`.rs` 总数预计 **23 + 17 = 40**（`tests/` 3 个 + `src/` 14 个新增；`lib.rs` 为修改不计数）。**该数字为设计预测，实测后必须回填**（不得把预测值当证据）。

**`lib.rs` 的 15 行布局（零余量的硬约束落地）**

```text
1  //! 职责：封装云表读写、本地缓存与积分账本。      ← 保留原文（R-4）
2  //! 组件：A9 存储访问。                            ← 保留原文
3  //! 本 crate 不做：不写业务 SQL、不承载业务规则。  ← 保留原文
4  （空行）
5  #![deny(missing_docs)]
6  #![forbid(unsafe_code)]
7  （空行）
8  pub mod error;      9 pub mod codec;   10 pub mod registry;
11 pub mod envelope;   12 pub mod query;  13 pub mod crud;
14 pub mod cache;      15 pub mod ledger;
```

- **恰好 15 行 = 上限**，`check_skeleton_size` 的 `line_count > 15` 不触发（`scripts/check_repo_hygiene.py:127`）。
- `crud/port.rs` 与 `error/redact.rs` 是**子模块**（`pub(crate) mod port;` 写在 `crud.rs`、`mod redact;` 写在 `error.rs`），因此**不占入口行数**；`check_skeleton_size` 只扫 `crates/*/src/{lib.rs,main.rs}`（`:31-33`），子模块不受入口约束。
- **零余量的代价必须写明**：若实现期需要第 9 个顶层模块，只能把 `codec` 并入 `envelope`（或把 `query` 并入 `registry`）腾出一行，**不得**把 `lib.rs` 写成 16 行，也**不得**为腾行而删掉三要素注释。

**内联测试**：因 `crud`/`ledger` 门面为 `pub(crate)`（U-04），行为测试主体放在**各 `src` 文件的 `#[cfg(test)] mod tests`** 内（可访问 crate 私有项）；`tests/` 三个集成文件只覆盖**公开类型契约**与性能。内联测试不计入上表行数上限（T-07 同口径）。

### 2.1.4 实现设计文档

#### 2.1.4.1 行信封、编解码与写路径状态机

**行信封（`SC2-E-11` / `spec.md` §6.1）** —— **不定义任何业务列**（Q-2）。

| 信封字段 | 形态约束（存储形态检查） | 违约错误 | 说明 |
| --- | --- | --- | --- |
| `row_key` | 由主键经统一编码得到；1–128 字符；同表唯一 | `ShapeInvalid{field:"row_key", rule:Length}` | 业务主键文本由 `sc-core` ID 的 `to_text()` 提供（26 字符 ULID），编码只需加表前缀时保持 ≤128 |
| `version` | 非负整数；更新成功后 `+1` | — | 由云表返回值驱动，不由 `sc-store` 猜 |
| `schema_version` | 非负整数；`1..=SUPPORTED_SCHEMA_MAX(=1)` | 缺失 → `CorruptRow`；`>1` → `UnsupportedSchema{found,supported}` | `SC2-E-55` |
| `updated_at_ms` | 48 位毫秒；调用方注入；不得小于该行上次值 | `ShapeInvalid{field:"updated_at_ms", rule:Monotonic}` | 不读系统时钟 |
| `deleted_at_ms` | `Option<u64>`；软删除写入（Q-10） | — | `SC2-E-20`；列存在性见 U-05 |
| `payload` | 已校验实体；编码后长度 ≤ 编解码上限（64 KiB） | `ShapeInvalid{field:"payload", rule:TooLarge}` | 载荷类型由 `StorePayload` 密封 trait 限定（`SC2-E-10`） |
| `idempotency_key` | 1–128 字符；非空、非纯空白 | `ShapeInvalid{field:"idempotency_key", rule:Empty}` | 插入与账本必填 |

**载荷类型的编译期封闭（`SC2-E-10`）**

`StorePayload` 是**密封 trait**：定义在 `codec.rs` 的私有子模块内，只对下列类型实现——`Kp`、`KnowledgeNode`、`Source`、`KpId`、`NodeId`、`SourceId`。外部无法为 `String` / `HashMap<String,String>` / `serde_json::Value` 实现它（且 `serde_json` 并不在白名单内）。这不依赖运行期检查，而是**编译期**排除"无类型载荷"。

**编解码（Q-3 默认：零依赖）**

| 项 | 设计 |
| --- | --- |
| 布局 | `魔数(4B) + 格式版本(1B) + 字段数(2B) + [字段号(2B) + 长度(4B) + 字节]×n`；字段序**由登记表固定**，不按名称查找 |
| 字符串 | UTF-8 原字节；解码时逐字段做长度与形态检查，**不做语义判定** |
| 整数 | 小端定长（`u8`/`u64`） |
| 指纹 | `fnv1a64`（零依赖）；用于缓存 `payload_hash` 与确定性证据（U-06） |
| 解码失败 | `CorruptRow{table,row_id,domain_code:"store.codec"}`；**不 panic、不返回部分字段** |
| 解码后 | **一律**交 `sc-core` 的 `try_new`/`parse` 重新校验；失败 → `StoreError::Domain(DomainError)` 原样（`SC2-E-50`） |

> **边界说明**：编解码只负责"字节 ↔ 已校验实体"的往返，不承担任何字段语义规则。若某实体字段的合法取值需要判定，那是 `sc-core` 的职责（`SC2-E-49`）。

**写路径状态机（`SC2-E-22`：先云表后缓存）**

```plantuml
@startuml
[*] --> 形态检查
形态检查 --> 拒绝 : 任一信封字段违约
形态检查 --> 会话判定 : 通过
会话判定 --> 拒绝 : 会话为空（NotAuthenticated）
会话判定 --> 幂等查询 : 已登录
幂等查询 --> 返回既有 : 命中（duplicate=true）
幂等查询 --> 云表提交 : 未命中
云表提交 --> 拒绝 : 云错误（映射 StoreError，retryable 标注）
云表提交 --> 幂等复核 : 影响行数 > 0
幂等复核 --> 缓存失效 : 唯一（正常）
幂等复核 --> 缓存失效 : 检出同键多条（记 ledger_dup_key_detected）
缓存失效 --> 成功 : 失效成功
缓存失效 --> 成功并标记 : 失效失败（cache_invalidate_failed，不回滚）
拒绝 --> [*]
返回既有 --> [*]
成功 --> [*]
成功并标记 --> [*]
@enduml
```

**三条不可调换的顺序**：
1. 形态检查与参数边界校验**先于**任何云调用（`SC2-E-12` 要求"不向云端发出请求"）。
2. 云表提交**先于**缓存失效（`SC2-E-22`）；缓存失效失败**不回滚**已提交写，只写"过期墓碑"。
3. 幂等复核**后于**云表提交（补偿云端无唯一约束的窗口，U-03）。

#### 2.1.4.2 查询、分页、乐观锁、幂等与批量原子性

**查询校验（`SC2-E-12`/`-13`、`spec.md` §6.4）**

| 规则 | 判定 | 错误 |
| --- | --- | --- |
| 条件字段白名单 | 条件只能引用 `registry.rs` 登记的 `FieldId` | `UnknownField{field}` |
| 无界查询 | 无条件 **且** 未显式声明全表扫描；或声明了扫描但无 `limit` | `UnboundedQuery` |
| `limit` 缺省 | 实际下发 200（`DEFAULT_LIMIT`） | — |
| `limit` 上限 | `> 1000` → 拒绝，**不静默截断** | `LimitExceeded{max:1000,actual}` |
| `limit = 0` | 拒绝 | `LimitExceeded{max:1000,actual:0}`（复用该变体，reason 记 `zero`） |
| `offset` 跨度 | `offset + limit > 10_000` → 拒绝并要求改用游标 | `OffsetOutOfRange{span,max:10000}` |
| 排序 | 未指定 → `row_key` 升序；指定 → 必须是登记字段 | `UnknownField` |
| 未知表 | `TableId` 未登记 | `UnknownTable{table}` |

**分页确定性（`SC2-E-03` 的确定性前提）**：默认排序键是 `(row_key)` 单键升序，且 `row_key` 在同表内唯一 → 分页无重叠、无遗漏。若调用方指定多值排序，`sc-store` **自动追加 `row_key` 作为末位排序键**，保证稳定（否则同值行的相对顺序由云端决定，第二次读取可能不同）。

**游标（`Cursor`）**：`Cursor` 编码"上一页最后一个 `row_key` + 排序键快照哈希"；续页时下发的条件是 `row_key > last`，`limit` 由调用方给出。游标不携带版本，故不保证"跨页快照一致性"——这一点必须在 `///` 文档写明，不得让调用方误以为有快照隔离。

**乐观锁（`SC2-E-15`/`-16`）**

| 步骤 | 行为 |
| --- | --- |
| 更新请求 | 必须携带 `expected_version`（类型上是 `NonZero`-样式的必填字段，不给默认值） |
| 下发 | `update` 条件 = `row_key == K` **且** `version == expected` |
| 影响行数 = 1 | 成功；返回 `version = expected + 1` |
| 影响行数 = 0 | 补一次 `select`：无行 → `NotFound`；有行 → `VersionConflict{expected,actual}` |
| 影响行数 > 1 | `Upstream{request_id, retryable:false}` + `dirty_batch` 日志（同一主键多行属数据损坏） |

**幂等（`SC2-E-14`/`-03`/`-37`/`-38`）**

| 场景 | 协议 |
| --- | --- |
| 插入 | `select where idempotency_key == K limit 2` → 命中 1 条 → 返回既有行 + `duplicate=true`；命中 2 条 → 取 `(occurred/updated_at_ms, row_key)` 最小者 + `duplicate=true` + `ledger_dup_key_detected` 日志 |
| 未命中 | 提交插入 → **复核**同一查询 → 若出现 2 条（并发竞争），返回最早者 + `duplicate=true`，并向对账入口登记 |
| 返回值一致性 | `duplicate=true` 时返回**首次**的 `row_key`/`version`/`payload`（`SC2-E-03` 的"逐字节一致"由此成立） |
| 幂等键作用域 | 同表内（`spec.md` §6.1-6）；账本表内全局（§6.2-8） |

**批量原子性（`SC2-E-17`）** —— 云端事务能力未验证（Q-2），采用"意图 + 补偿"，登记为 **U-07**。

```plantuml
@startuml
start
:阶段 0：逐行形态检查 + 条件字段校验;
if (任一行违约?) then (是)
  :返回 ShapeInvalid/UnknownField\nfailed_index=首个违约行，云端 0 次调用;
  stop
endif
:阶段 1：读取每行 before 快照\n（仅 update/delete 需要，用于补偿）;
:阶段 2：把批次意图写入 local_durable\n（row_key · op · expected_version · before_hash）;
:阶段 3：逐行提交（顺序 = 输入顺序）;
if (第 k 行失败?) then (是)
  :阶段 4：逆序补偿 0..k-1\n（insert→删、update→按 before 回写）;
  if (补偿全部成功?) then (是)
    :清意图，返回 BatchFailed{failed_index:k, cause};
  else (否)
    :保留意图，返回 BatchFailed + dirty_batch=true\n（下次启动 recover_batch_intents）;
  endif
else (否)
  :清意图，返回全部成功（影响行数逐行）；
endif
stop
@enduml
```

| 项 | 设计 |
| --- | --- |
| `failed_index` | **0 基**，指"首个失败行"，`SC2-A9` 期望 `49`（第 50 行） |
| 补偿范围 | 只补偿"已成功提交的行"；失败行本身不补偿 |
| 崩溃恢复 | 启动时扫描 `local_durable` 的 `batch:<id>` 前缀，逐条逆序补偿；补偿失败保留并计 `dirty_batch` |
| 性能 | 100 行的"读取 before 快照"是 **云调用**，按 `spec.md` §4.1 口径**不计入**自身处理时延预算；自身开销只算编解码与条件构造 |
| 明确不做 | 不做"部分成功返回"；不把 `Ok(0)` 当成功（`SC2-E-16`）；不提供跨表 join（`SC2-E-19`） |

**软删除（`SC2-E-20`）**

- 只提供 `soft_delete(row_key, expected_version, deleted_at_ms)`；**公共 API 无硬删除符号**。
- 两种视图：`RowView::ExcludeDeleted`（默认）/ `RowView::IncludeDeleted`。
- 删除后默认视图读 → `NotFound`；含删除视图可见且带 `deleted_at_ms`。
- 若云端无删除列（U-05），默认视图退化为"客户端过滤 + 强制 `limit` + 游标续页"，并在 `///` 文档与日志中写明；`SC2-E-20` 的证据形式相应改为"过滤后集合"。

#### 2.1.4.3 `redb` 缓存：键、值、TTL/LRU、失效、事务与崩溃一致性

**后端选型（Q-1=A）**：`redb` 是**唯一**被批准的存储类外部依赖；`sc-store` 对它的使用**收敛在 `cache/backend.rs` 一个文件**（§2.1.2 规则 4）。

**缓存白名单（`SC2-E-23`）**：只允许 `architecture.md` §7 的两类——`model_capability`（模型能力表）与 `render_recent`（最近 N 条渲染数据）；`credit_ledger`、`decision_log`、业务主表、`credit_balance` **一律不在白名单**。白名单以 `registry.rs` 的 `CACHE_WHITELIST` 常量表达，键为 `(TableId, ProjectionId)` 允许集；非白名单写入 → `CacheNotAllowed{table,projection}`。

**缓存键（`SC2-E-24`、`spec.md` §6.3）**：`format_version:table:row_key:projection`，总长 ≤256 字符；**四段缺一 → `InvalidCacheKey{segment}`**，构造期拒绝（不是读取期）。`table` 与 `projection` 必须是登记枚举文本（不含 `:`），`row_key` 不含 `:`（编码时替换或拒绝）。

**redb 表布局（6 张表，键/值均为显式编码字节，不用 `serde`）**

| 表 | 键（编码） | 值（编码） | 事务/耐久 | 说明 |
| --- | --- | --- | --- | --- |
| `cache_meta` | `cache_key` 字节 | `format_version(1B) + payload_hash(8B) + expires_at_ms(8B) + last_used_seq(8B) + payload_len(4B) = 29B` 定长 | 写：`Durability::None`（meta 可重建） | 命中判定只看本表：一次 `get` 就能完成"版本 + 指纹 + 过期"三判的前两判 |
| `cache_payload` | `cache_key` 字节 | 载荷字节 | 与 meta **同事务** | 分离的原因：meta 定长、可整表扫描做容量统计，payload 可能较大不必进扫描 |
| `cache_lru` | `table|projection|seq_be8` | `cache_key` 字节 | 与 meta 同事务 | 每个（表,投影）一个**前缀区间**；区间内按 `seq` 有序 → 淘汰取区间首键即"最久未使用" |
| `cache_seq` | 固定键 `b"seq"` | `u64` 小端 | 与 meta 同事务 | 单调递增；重启后从本表恢复，避免 seq 回绕导致 LRU 误判 |
| `cache_state` | 固定键 `b"format"` | `format_version` + `generation` + `created_at_ms` | 打开时写一次（Immediate） | 格式版本与"重建代次"；代次用于日志与证据 |
| `local_durable` | `pending:<pending_id>` / `batch:<batch_id>` / `btree:...` | 待补记或批次意图的编码 | **`Durability::Immediate`** | **唯一必须抗崩溃丢失的本地表**（`SC2-E-43`）；与缓存表共用同一个 DB 文件但语义分级 |

> **为什么缓存表用 `Durability::None`、`local_durable` 用 `Immediate`**：缓存是**可重建**数据（`SC2-E-04` 的成立前提就是"缓存丢失不丢数据"），为它付 `fsync` 成本只会拖垮 `p95 ≤2 ms` 的预算；而待补记是"模型已成功但账未记"的唯一凭据，丢失即造成静默漏账（`SC2-E-43` 明确禁止）。**同一个 DB 里两种耐久等级**是刻意的，必须写进 `backend.rs` 的模块文档。

**读路径（`SC2-E-25`/`-26`/`-27`）**

```plantuml
@startuml
start
:构造四段键（缺段 → InvalidCacheKey）;
:白名单判定（非白名单 → CacheNotAllowed）;
:开只读事务，get cache_meta;
if (无 meta?) then (未命中)
  :回源查询（crud.select）;
else (有 meta)
  if (format_version 不符?) then (是)
    :整份重建（cache_format_reset）→ 未命中;
  else if (now_ms >= expires_at_ms?) then (过期)
    :expired=true → 回源;
  else (未过期)
    :get cache_payload;
    if (指纹不符 / 长度不符 / 解码失败?) then (损坏)
      :删除该键（cache_corrupt_rebuilt）→ 回源;
    else (正常)
      :轻量写事务更新 last_used_seq（Durability::None）;
      :返回命中投影（cache_hit=true）;
      stop
    endif
  endif
endif
:回源结果;
if (回源失败?) then (是)
  :返回 Upstream（绝不返回 NotFound）;
  stop
else (否)
  :写入缓存（失败则降级，主流程仍成功）;
  :返回结果（cache_hit=false）;
endif
stop
@enduml
```

三条硬规则：
1. **未命中 ≠ 数据不存在**（`SC2-E-25`）：回源失败必须返回 `Upstream{request_id, retryable}`，不得返回 `NotFound`。
2. **TTL 由注入时钟判定**（`SC2-E-26`）：`now_ms` 是入参，`cache` 内部不读系统时间，故测试可精确控制过期。
3. **损坏只丢该键、不 panic**（`SC2-E-27`）：单键指纹/解码失败删该键并回源；**整份 DB 打开失败**才重建整个文件。

**LRU 与容量（`SC2-E-30`，Q-8 默认）**

| 项 | 值 | 实现要点 |
| --- | --- | --- |
| 每投影容量 | **200** | `CACHE_CAP_PER_PROJECTION`；可配置，但配置校验 `1..=10_000` |
| TTL | **300 s** | `CACHE_TTL_MS = 300_000`；`expires_at_ms = now_ms + ttl` |
| 淘汰 | 最久未使用 | 写入前在**同一写事务**内：统计区间条目数 → `>= 200` 时删区间首键（含 meta/payload/lru 三处）→ 再插新键 |
| 超限行为 | **不得失败** | 只淘汰，不返回错误；若淘汰后仍无法插入（理论上不可能），返回 `Upstream` 并降级 |
| LRU 更新时机 | 命中时更新 `last_used_seq` | 用 `Durability::None` 的微型写事务（U-08）；失败忽略（LRU 精度下降，正确性不受影响） |

**写后失效（`SC2-E-29`/`-22`）**

- 失效范围 = "同 `table` + 同 `row_key`"的**全部投影**：按前缀 `format:table:row_key:` 扫描 `cache_meta`，逐键删除 meta/payload/lru 三处（一个写事务）。
- **不做全量清空**：其他主键的缓存仍命中（`SC2-A11` 的 "写入 A 后 B 仍命中"）。
- 失效失败：在 `cache_meta` 写入**墓碑**（`expires_at_ms = 0`、`payload_len = 0`），使该键下次读取必为"过期 → 回源"；记 `cache_invalidate_failed`；**不回滚已提交的云写**。

**打开、格式版本与崩溃一致性（`SC2-E-08`/`-27`/`-31`）**

| 场景 | 行为 | 日志事件 |
| --- | --- | --- |
| DB 文件不存在 | `create` 建库、写 `cache_state`（format=1、generation=1） | `cache_created` |
| DB 打开报损坏/校验失败 | 删除文件 → 重建 → generation+1 | `cache_corrupt_rebuilt` |
| `cache_state.format != CURRENT_FORMAT(=1)` | 删除文件 → 重建 → **不做就地迁移** | `cache_format_reset` |
| 另一进程持有写锁（redb 的 `DatabaseAlreadyOpen`） | 返回 `CacheLocked{path}` | `cache_locked` |
| 目录不可写 / 磁盘满（打开或提交报 IO 错） | 关闭缓存 → `degraded=true` → 直连云表，主流程成功 | `cache_degraded` |
| 写入过程中进程被 `abort` | redb 保证提交原子性：要么整条（meta+payload+lru+seq）可见，要么全不可见；**不存在半条记录** | `cache_recovered`（下次打开时若发现未完成事务的痕迹） |

**为什么单选锁而不是独立锁文件（D-13）**：`redb` 打开写库时会持有 OS 级文件锁，第二个进程必然得到 `DatabaseAlreadyOpen`。自己再建锁文件会引入**陈旧锁**问题（崩溃后残留锁文件导致永久拒绝服务），而 redb 的锁随进程消亡自动释放。代价：若将来需要"多进程只读"，要额外设计；本轮 `SC2-E-31` 只要求"第二个进程返回 `CacheLocked`"，故采用单选锁。

**缓存目录（U-09）**：由 `CacheConfig.dir: PathBuf` 注入；默认值在 `StoreConfig::default()` 中给出（macOS/Linux 用系统数据目录，Windows 用本地应用数据目录），**绝不默认指向仓库目录**（R-3）。测试一律注入 `std::env::temp_dir()` 下的自建子目录。

#### 2.1.4.4 积分账本（`credit_ledger`）：结构、幂等、顺序、余额、对账

**位置（Q-5）**：**云表是真相源**；`redb` 只存待补记与批次意图，**不缓存账本条目**（`SC2-E-23`/`-47`）。因此不存在"云/本地双写"（`SC2-E-47` 的验收判据"两处同时存在账本数据即判失败"结构上成立）。

**账本条目（`SC2-E-36`、`spec.md` §6.2）** —— 十字段 + 两个条件字段：

| 字段 | 形态约束 | 违约 |
| --- | --- | --- |
| `ledger_id` | ULID 26 字符；非 Nil；全局唯一 | `LedgerFieldMissing{field:"ledger_id"}` / `ShapeInvalid` |
| `run_id` | ULID；非 Nil | 同上 |
| `step` | 非负整数 | 同上 |
| `tool` | 1–64 字符 | 同上 |
| `amount` | **正整数**（`debit` 与 `reversal` 都用正数表示额度）；是否允许 0 见 Q-9 默认（允许，但必须写 `reason`） | `ShapeInvalid{field:"amount", rule:NotInteger}`（浮点输入在类型层面不存在） |
| `direction` | `Debit` / `Reversal` | `ShapeInvalid{field:"direction"}` |
| `balance_after` | 非负整数 | `ShapeInvalid{field:"balance_after", rule:Negative}` |
| `idempotency_key` | 1–128 字符；账本内全局唯一（有效条目维度） | `LedgerFieldMissing` |
| `occurred_at_ms` | 48 位毫秒；调用方注入 | `ShapeInvalid` |
| `reason` | 1–200 字符 | `LedgerFieldMissing` / `ShapeInvalid` |
| `original_ledger_id` | `Reversal` 必填、`Debit` 必须为空 | `LedgerFieldMissing{field:"original_ledger_id"}` |
| `request_id` | `Debit` 必填 | `LedgerFieldMissing{field:"request_id"}` |

> **字段缺失的判定顺序固定**：按上表自上而下逐字段检查，只返回**第一个**缺失字段（`SC2-A10` 逐字段删除构造 10 组用例，每组得到对应的 `field` 值）。顺序即契约，不得实现期改变。

**余额头（`credit_balance`，U-02）**

| 字段 | 含义 |
| --- | --- |
| `row_key` | 账户标识（本切片为单账户常量行；多账户留给后续切片） |
| `balance` | 当前余额（非负整数） |
| `last_ledger_id` | 最后一次成功应用扣减的 `ledger_id`（审计锚点） |
| `version` | 乐观锁版本；每次扣减/冲正 `+1` |

- 它是**派生投影**，不是真相源（`SC2-E-46`）；真相源是账本聚合。
- **必须**提供对账入口，差异非 0 返回 `BalanceMismatch{ledger, materialized}`。

**扣减协议（`SC2-E-39`/`-40`/`-41`/`-42`/`-43`）** —— 决策 **D-L1：先余额头后账本**。

```plantuml
@startuml
start
:入参形态检查（十字段，按固定顺序）;
:幂等查询：select ledger where idempotency_key=K limit 2;
if (命中?) then (是)
  :返回首次 ledger_id + balance_after + duplicate=true;
  stop
endif
:step 单调：select ledger where run_id=R order by step desc limit 1;
if (incoming_step <= max_step?) then (是)
  :OutOfOrder{last_step,incoming_step}（不写）;
  stop
endif
:进程内串行化：取该账户的互斥锁;
:读 credit_balance（含 version）;
if (balance - amount < 0?) then (是)
  :InsufficientCredit{balance,required}（不写）;
  stop
endif
:阶段 A：CAS 更新余额头\n（version v → v+1，balance 减 amount，last_ledger_id=E）;
if (CAS 冲突?) then (是)
  :VersionConflict{expected,actual}（retryable=true，交由上层/网关决定）;
  stop
endif
:阶段 B：追加 ledger 条目（balance_after = 新 balance）;
if (追加失败?) then (是)
  :阶段 C：CAS 回滚余额头（v+1 → v+2，balance 恢复）;
  :落待补记队列（pending_id）;
  :PendingRecorded{pending_id};
  stop
else (成功)
  :返回 ledger_id + balance_after;
endif
stop
@enduml
```

**为什么"先余额头后账本"（D-L1 的推理，不写会变成无理由结论）**

| 顺序 | 最坏失败后果 | 是否可静默漏账 |
| --- | --- | --- |
| **先头后账（采用）** | 头已扣、条目未写 → 立即 CAS 回滚 + 落待补记；若回滚也失败 → 对账必检出 `BalanceMismatch` | 否（要么补偿，要么对账报警） |
| 先账后头 | 条目已写、头未加 → 该条目的 `balance_after` 与真实余额不一致；只能用冲正补偿，而冲正本身会再写一条 `reversal`，使"按 `run_id` 聚合的消耗"出现一笔本不该存在的负数 | 是（聚合口径被污染，审计难解释） |

结论：**余额头是闸门，先落闸门**。代价必须登记：余额头回滚失败会产生"头多扣、账少一条"的窗口，只能靠对账（`SC2-E-46`）发现并以人工/后续任务修复 —— 这是 Q-2"云端事务能力未验证"的必然代价（U-07 同源）。

**并发串行化（`SC2-E-42`）**

| 层 | 手段 | 覆盖 |
| --- | --- | --- |
| 进程内 | 每账户一个互斥量，串行执行"读头 → 预检 → CAS → 追加" | 单进程内 120 并发：必然 100 成功 / 20 `InsufficientCredit` |
| 跨进程 | 余额头 `version` 的 CAS | 冲突返回 `VersionConflict{expected,actual}`，`retryable=true` |
| 不做的 | 不重试、不排队重放、不做分布式锁（`SC2-E-54`） | 由上层/网关决定是否重试 |

**顺序单调（`SC2-E-41`）**：判据是"该 `run_id` 已记录的最大 `step`"。`incoming <= max` → `OutOfOrder{last_step, incoming_step}`；**不静默接受、不重排**。`= max` 也拒绝（严格递增要求 `incoming > max`）。

**冲正（`SC2-E-44`）**：`append_reversal(original_ledger_id, idempotency_key, occurred_at_ms, reason)`：

1. 读原条目；不存在 → `NotFound`；原条目 `direction == Reversal` → `LedgerImmutable{reason:"reversal_of_reversal"}`。
2. 幂等查询（同键）→ 命中返回既有 + `duplicate=true`。
3. CAS 余额头 `+amount`（`version` 递增）。
4. 追加 `direction=Reversal` 条目，`balance_after = 恢复后余额`，`original_ledger_id = 原 id`。
5. **原条目字节不变**（append-only，`SC2-E-35`）。

**只追加（`SC2-E-35`）**：`ledger` 模块**不提供** update/delete 入口；对同一 `ledger_id` 二次写入返回 `LedgerImmutable{reason:"duplicate_ledger_id"}`。公共 API 中不存在账本删除符号（静态证据见 §2.6.1）。

**按 `run_id` 对账（`SC2-E-45`）**

- `run_summary(run_id)`：分页读 `where run_id == R order by step asc`（`limit ≤1000`，游标续页），本地聚合 `debit` 与 `reversal` 的**代数和**与条目清单。
- 每个 `debit` 必须带 `request_id`；缺失即 `LedgerFieldMissing`（写入期已拒，读取期再校验一次）。
- 输出 `RunSummary{run_id, entries, debit_total, reversal_total, net}`。

**全局对账（`SC2-E-46`）**

- `reconcile()`：按 `ledger_id` 游标分页扫全表（显式声明"全表扫描"+ `limit=500`），累加代数和 → `ledger`；读余额头 → `materialized`；不等 → `BalanceMismatch{ledger, materialized}`。
- 对账**不修复**数据（只报告）；修复属后续任务，本轮不越界。

#### 2.1.4.5 待补记队列与批次意图（本地的唯一"必须不丢"数据）

| 项 | 设计 |
| --- | --- |
| 存储 | `local_durable` 表：`pending:<pending_id>` → `{ledger_id, run_id, step, tool, amount, direction, idempotency_key, occurred_at_ms, reason, request_id, original_ledger_id, attempts, created_at_ms}`；`batch:<batch_id>` → 批次意图 |
| 耐久 | `Durability::Immediate`（每次提交 `fsync`）；这是 `SC2-E-43` 的物理保证 |
| `pending_id` | 由注入的 `UlidGenerator` 生成，返回给调用方（`PendingRecorded{pending_id}`） |
| 补记 | `flush_pending(now_ms, max_batch=50)`：按 `created_at_ms` 升序逐条重投（走正常扣减协议，依赖 `idempotency_key` 幂等）；每条成功即删除；失败保留并 `attempts+1` |
| 幂等 | 补记重投**不会**产生第二条有效条目（同键命中返回既有） |
| 计数 | `pending_count()`：区间扫描点数量；`SC2-A10` 要求补记后归 0 |
| 批次意图 | 与待补记同表不同前缀；启动时 `recover_batch_intents()` 逆序补偿 |
| 不缓存账本 | `credit_ledger` 的**条目**绝不进 `cache_*` 表；`local_durable` 只存"尚未成功写入云表的意图"，不是账本副本（`SC2-E-23`/`-47` 口径） |

#### 2.1.4.6 错误模型（`StoreError`）

**变体表（`SC2-E-51`：`code()` 全部以 `store.` 开头，且与 `domain.*` 交集为空）**

| # | 变体 | `code()` | `retryable` | 产生点 |
| --- | --- | --- | --- | --- |
| 1 | `Domain(DomainError)` | 透传 `inner.code()`（`domain.*`） | `false`（领域错误不可重试） | 解码后重新校验失败（`SC2-E-50`） |
| 2 | `ShapeInvalid{field, rule}` | `store.shape_invalid` | false | 存储形态检查 |
| 3 | `UnknownTable{table}` | `store.unknown_table` | false | 未登记表 |
| 4 | `UnknownField{field}` | `store.unknown_field` | false | 条件/排序引用未登记字段 |
| 5 | `UnboundedQuery` | `store.unbounded_query` | false | 无界查询 |
| 6 | `LimitExceeded{max,actual}` | `store.limit_exceeded` | false | `limit` 越界 |
| 7 | `OffsetOutOfRange{span,max}` | `store.offset_out_of_range` | false | 分页跨度超限 |
| 8 | `VersionConflict{expected,actual}` | `store.version_conflict` | **true** | 乐观锁/余额头 CAS |
| 9 | `NotFound{table,row_key}` | `store.not_found` | false | 影响行数 0 且补查无行；软删除后默认视图 |
| 10 | `NotAuthenticated` | `store.not_authenticated` | false | 空会话（`SC2-E-52`） |
| 11 | `BadRequest{code,request_id}` | `store.bad_request` | false | 云 `request_` 前缀 |
| 12 | `QuotaExhausted{request_id}` | `store.quota_exhausted` | false | 云 `quota_` 前缀 |
| 13 | `Upstream{request_id,retryable}` | `store.upstream` | 见字段 | 云 `internal_`/超时/桥不可用 |
| 14 | `BatchFailed{failed_index,cause}` | `store.batch_failed` | false | 批量中途失败（`SC2-E-17`） |
| 15 | `CorruptRow{table,row_id,domain_code}` | `store.corrupt_row` | false | 脏行/schema 缺失/解码失败（`SC2-E-21`/`-55`） |
| 16 | `UnsupportedSchema{found,supported}` | `store.unsupported_schema` | false | schema 过高（`SC2-E-55`） |
| 17 | `LedgerImmutable{reason}` | `store.ledger_immutable` | false | 二次写同 `ledger_id`（`SC2-E-35`） |
| 18 | `LedgerFieldMissing{field}` | `store.ledger_field_missing` | false | 十字段缺失（`SC2-E-36`） |
| 19 | `InsufficientCredit{balance,required}` | `store.insufficient_credit` | false | 余额不足（`SC2-E-39`/`-40`） |
| 20 | `OutOfOrder{last_step,incoming_step}` | `store.out_of_order` | false | `step` 回退（`SC2-E-41`） |
| 21 | `PendingRecorded{pending_id}` | `store.pending_recorded` | **true** | 记账失败已落待补记（`SC2-E-43`） |
| 22 | `BalanceMismatch{ledger,materialized}` | `store.balance_mismatch` | false | 对账差异（`SC2-E-46`） |
| 23 | `CacheNotAllowed{table,projection}` | `store.cache_not_allowed` | false | 非白名单 |
| 24 | `InvalidCacheKey{segment}` | `store.invalid_cache_key` | false | 三段键/超长/非法字符 |
| 25 | `CacheLocked{path}` | `store.cache_locked` | false | 第二进程（`SC2-E-31`） |

**实现约定**

- 手写 `Display`：**单行**，格式 `store.<code>: <摘要>（request_id=<id>）`；摘要中的用户内容经 `error/redact.rs` 截断（`SC2-E-05`）。
- 实现 `std::error::Error`；`source()` 对 `Domain` 返回内层（保留链），其余 `None`。
- `#[non_exhaustive]`：允许将来加变体而不破坏下游编译；`code()` 一经发布不改名。
- **`code()` 与 `domain.*` 的交集必须为空**——因为 `store.*` 与 `domain.*` 前缀天然不同，唯一风险是有人把 `Domain` 变体也写成 `store.domain`；本设计要求 `Domain` **透传内层码**，故交集为空且可静态断言（测试逐变体比对 `code()` 前缀）。

#### 2.1.4.7 存储形态检查、日志截断与性能约束

**存储形态检查清单（`SC2-E-49`：只查"能不能安全落库/出库"）**

| 检查 | 上限/规则 | 不做的事 |
| --- | --- | --- |
| 非空 | trim 后非空（`row_key`/`idempotency_key`/`tool`/`reason`） | 不判"这个名字是否合规" |
| 长度 | `row_key ≤128`、`idempotency_key 1..=128`、`tool 1..=64`、`reason 1..=200`、`cache_key ≤256` | 不判"别名是否等于规范名" |
| ID 文本形态 | 26 字符、Crockford 字符集、非 Nil → 直接复用 `sc_core::ulid::Ulid::parse` + `is_nil` | 不判"这个 ID 该不该存在" |
| schema 版本 | 缺失/过高 | 不猜字段含义 |
| 金额整数性 | 类型即整数（`CreditAmount(u64)`）；浮点入参在类型层面不存在 | 不判"这一步该扣多少" |
| 引用长度 | 不检查 | 明确留给 `sc-core` |

**日志截断（`SC2-E-05`）**：`truncate_for_log` 取前 **32 个 Unicode 字符**并追加 `…`（总长 ≤33）；prompt 全文**永不输出**（`SB_TRACE_PROMPT` 仅在本地调试时影响其它 crate 的日志，`sc-store` 自身不打印 prompt）。所有 `Display`/日志入口必须经此函数，禁止直接 `{:?}` 打印载荷（`Debug` 派生对 payload 需手写成截断形态）。

**性能约束（`SC2-E-01` 的落地）**

| 指标 | 预算 | 实现约束 |
| --- | --- | --- |
| 缓存命中 p95 | ≤2 ms | 读事务只做 2 次 `get`（meta、payload）+ 1 次 `fnv1a64` + 1 次轻量 LRU 写；不做 `fsync`、不做范围扫描 |
| 单条 CRUD 编解码与条件构造 p95 | ≤10 ms | 编码缓冲复用；条件构造不排序整表；不做 `String` 逐字段克隆 |
| 100 行批量自身处理 | ≤50 ms | 一次预分配；意图编码一次写完；不逐行 `fsync`（意图是**一条**记录） |
| 账本追加 p95 | ≤5 ms | 本地部分只有形态检查 + 编码；余额头/账本写入是云调用，**不计入** |

**性能口径重申**：以上只覆盖"不含云桥与网络"的自身消耗（`spec.md` §4.1 注）。若要端到端时延，须新增裁决项，不得沿用本表数值。
## 2.2 接口设计

### 2.2.1 总体设计

**接口分类与稳定性（`SC2-E-53` 的结构性满足）**

| 类别 | 接口 | 可见性 | 稳定性 | 变更策略 |
| --- | --- | --- | --- | --- |
| 错误 | `StoreError`、`code()`、`is_retryable()` | `pub` | **稳定**（码永不改名，`SC2-E-51`） | 只加变体（`#[non_exhaustive]`） |
| 登记 | `TableId`、`FieldId`、`ProjectionId`、上限常量 | `pub` | **稳定** | 只增变体；表名字面量只在此模块 |
| 信封/查询 | `RowEnvelope`、`EnvelopeMeta`、`RowKey`、`IdempotencyKey`、`Query`、`Page`、`Cursor`、`OrderKey` | `pub` | **稳定**（值对象） | 只增构造校验 |
| 载荷 | `StorePayload`（sealed） | `pub`（trait）+ 私有实现 | **实验** | 新增实体须同时登记编码字段序 |
| 门面 | `Store::select/insert/update/soft_delete/write_batch` | `pub` 方法 / `pub(crate)` 构造 | **实验**（首个切片） | 构造入口待 Q-4 定稿 |
| 缓存 | `Cache`、`CacheKey`、`CacheConfig`、`CacheOutcome` | `pub` | **实验** | 只增配置项 |
| 账本 | `Ledger`、`DebitRequest`、`ReversalRequest`、`LedgerEntry`、`RunSummary`、`ReconcileReport` | `pub` | **实验** | 只增字段（必填字段只增不改语义） |
| 云端口 | `CloudPort`、`SessionPort`、`CloudRequest/Response/Error` | **`pub(crate)`** | 不对外承诺 | 自由重构（`SC2-E-53`） |

**接口继承体系**：无 trait 继承链、无泛型注入到公共 API（`Store` 内部持有 `Box<dyn CloudPort>`）。唯一 trait 是密封的 `StorePayload`，其目的是**编译期封闭载荷类型**，不是扩展点。

**版本管理策略**：本 crate `0.1.0`，公共 API 视为**首个业务切片**，允许在 T-09+ 追加可选字段；删除或语义变更须走新入口（与 T-07 `SC-E` 的稳定性口径一致）。

### 2.2.2 接口清单

#### 2.2.2.1 错误与登记

```rust
// error.rs（pub）
pub enum StoreError { /* 25 变体，见 §2.1.4.6 */ }

impl StoreError {
    /// 稳定错误码：`store.*`；`Domain` 变体透传内层 `domain.*`。
    pub fn code(&self) -> &'static str;
    /// 是否可重试。`sc-store` 不据此重试，仅供上层/网关决策。
    pub fn is_retryable(&self) -> bool;
    /// 云侧关联 ID（若存在）。
    pub fn request_id(&self) -> Option<&str>;
}

// registry.rs（pub）
pub enum TableId { /* kp, node, edge, source, kp_source, kp_node, framework,
                      agent_run, agent_step, agent_checkpoint, review_card,
                      quiz_item, decision_log, credit_ledger, credit_balance,
                      model_capability, render_recent */ }
pub enum ProjectionId { /* 与 CACHE_WHITELIST 对齐的投影名 */ }
pub enum FieldId { /* 仅信封字段 + 已登记查询字段；不含业务列（Q-2） */ }

pub const DEFAULT_LIMIT: u32 = 200;
pub const MAX_LIMIT: u32 = 1000;
pub const MAX_OFFSET_SPAN: u64 = 10_000;
pub const CACHE_CAP_PER_PROJECTION: usize = 200;
pub const CACHE_TTL_MS: u64 = 300_000;
pub const SUPPORTED_SCHEMA_MAX: u32 = 1;
pub const CURRENT_CACHE_FORMAT: u32 = 1;
```

- **前置条件**：无。
- **后置条件**：无副作用（纯值）。
- **异常映射**：构造期不返回错误；非法输入由 `TryFrom<&str>` 返回 `StoreError::UnknownTable/UnknownField`。
- **调用示例（签名级，非实现）**：

```rust
let table = TableId::try_from("kp")?;          // 登记表 → Ok
let bad   = TableId::try_from("kp_unknown")?;  // → Err(UnknownTable)
```

#### 2.2.2.2 查询与行信封

```rust
// envelope.rs（pub）
pub struct RowKey(/* 1..=128 字符 */);
pub struct IdempotencyKey(/* 1..=128 字符，非空白 */);
pub struct SchemaVersion(u32);

pub struct EnvelopeMeta {
    pub row_key: RowKey,
    pub version: u64,
    pub schema_version: SchemaVersion,
    pub updated_at_ms: u64,
    pub deleted_at_ms: Option<u64>,
}

pub enum RowView { ExcludeDeleted, IncludeDeleted }

pub struct RowEnvelope { /* meta + payload 字节（私有） */ }
impl RowEnvelope {
    /// 从原始行解码并校验 schema；失败返回 CorruptRow / UnsupportedSchema。
    pub fn decode(table: TableId, meta: EnvelopeMeta, payload: &[u8]) -> Result<Self, StoreError>;
    /// 存储形态检查（不含业务规则），见 §2.1.4.7。
    pub fn check_shape(&self) -> Result<(), StoreError>;
}

// query.rs（pub）
pub struct Query { /* 私有字段 */ }
impl Query {
    pub fn new(table: TableId) -> Self;
    pub fn where_eq(self, field: FieldId, value: &str) -> Self;
    pub fn all_scan(self) -> Self;                 // 显式声明全表扫描
    pub fn limit(self, value: u32) -> Self;        // 校验在 validate()
    pub fn offset(self, value: u64) -> Self;
    pub fn order_by(self, field: FieldId, key: OrderKey) -> Self;
    pub fn view(self, view: RowView) -> Self;
    /// 唯一校验入口；无界/上限/跨度/未知字段均在此拒绝。
    pub fn validate(&self) -> Result<ValidatedQuery, StoreError>;
}
pub enum OrderKey { Asc, Desc }
pub struct Page { /* rows + next_cursor + scanned */ }
pub struct Cursor(/* 不透明字符串 */);
```

- **业务说明**：`Query` 只表达"表 + 条件 + 分页 + 排序 + 视图"，**不表达业务语义**；条件值一律按字符串给出，由云桥负责。
- **前置条件**：`validate()` 必须成功；未调用 `validate()` 的 `Query` 不可提交（类型上由 `ValidatedQuery` 承担）。
- **后置条件**：`validate()` 无副作用；`Page` 的 `next_cursor` 为 `None` 表示已到末页。
- **异常映射**：`UnknownField` / `UnboundedQuery` / `LimitExceeded` / `OffsetOutOfRange` / `UnknownTable`。
- **调用示例**：

```rust
let q = Query::new(TableId::Kp).where_eq(FieldId::RowKey, key).limit(50).view(RowView::ExcludeDeleted);
let page = store.select(q)?;            // 一次云调用；失败不重试
```

#### 2.2.2.3 CRUD 门面

```rust
// crud.rs（pub 类型 + pub 方法；构造 pub(crate)）
pub struct Store { /* port, session, cache, config, seq */ }

impl Store {
    pub(crate) fn new(/* port: Box<dyn CloudPort>, session: Box<dyn SessionPort>,
                         cache: Cache, config: StoreConfig */) -> Result<Self, StoreError>;

    /// 查询。命中缓存时 cache_hit=true；未命中则回源并尽力回填。
    /// 副作用：可能更新 LRU 序、可能写缓存。幂等：是（只读语义）。
    pub fn select(&self, query: Query) -> Result<Page, StoreError>;

    /// 插入。幂等键命中返回既有行 + duplicate=true；不产生第二行。
    /// 副作用：成功提交后失效相关缓存键。失败时已产生的写入：无（单行）。
    pub fn insert(&self, spec: InsertSpec<'_>) -> Result<WriteOutcome, StoreError>;

    /// 更新。必须携带 expected_version；成功后 version = expected + 1。
    /// 失败时已产生的写入：无（影响行数 0）。
    pub fn update(&self, spec: UpdateSpec<'_>) -> Result<WriteOutcome, StoreError>;

    /// 软删除（写 deleted_at_ms）。公共 API 无硬删除。
    pub fn soft_delete(&self, spec: DeleteSpec) -> Result<WriteOutcome, StoreError>;

    /// 批量写。全成功或全不生效（补偿）；失败返回首个失败索引（0 基）。
    /// 失败时已产生的写入：已补偿；补偿失败则保留批次意图并记 dirty_batch。
    pub fn write_batch(&self, spec: BatchSpec<'_>) -> Result<BatchOutcome, StoreError>;
}

pub struct InsertSpec<'a> { /* table, meta, idempotency_key, payload: &'a dyn StorePayload */ }
pub struct UpdateSpec<'a> { /* table, row_key, expected_version, meta, payload: &'a dyn StorePayload */ }
pub struct DeleteSpec    { /* table, row_key, expected_version, deleted_at_ms */ }
pub struct BatchSpec<'a> { /* table, rows: &'a [RowWrite<'a>] */ }

pub struct WriteOutcome { pub row_key: RowKey, pub version: u64, pub duplicate: bool }
pub struct BatchOutcome { pub applied: usize, pub versions: Vec<u64> }
```

- **前置条件**：`Store` 已构造；写路径要求会话非空（`NotAuthenticated`，且**下游调用次数 0**）。
- **后置条件**：成功写 → 相关缓存键失效（或墓碑）；失败写 → 不变更缓存（除墓碑）。
- **异常映射**：见 §2.1.4.6；云错误按前缀映射，`request_id` 保留。
- **调用示例**：

```rust
let out = store.insert(InsertSpec { table: TableId::Kp, meta, idempotency_key: key, payload: &kp })?;
assert_eq!(out.version, 1);
let again = store.insert(/* 同 key、同 payload */)?;
assert!(again.duplicate && again.version == out.version);
```

#### 2.2.2.4 缓存门面

```rust
// cache/mod.rs（pub）
pub struct CacheConfig {
    pub dir: std::path::PathBuf,     // 必须由调用方注入；默认不指向仓库（U-09）
    pub cap_per_projection: usize,   // 默认 200，合法 1..=10_000
    pub ttl_ms: u64,                 // 默认 300_000
    pub enabled: bool,
}
pub struct CacheKey { /* 四段，私有 */ }
impl CacheKey {
    /// 四段缺一 / 超长 / 含非法分隔符 → InvalidCacheKey{segment}。
    pub fn build(format: u32, table: TableId, row_key: &RowKey, projection: ProjectionId)
        -> Result<Self, StoreError>;
}

pub struct CacheHit { pub payload: Vec<u8>, pub expired: bool }
pub enum CacheOutcome { Hit(CacheHit), Miss, Degraded }

impl Cache {
    pub(crate) fn open(config: CacheConfig, now_ms: u64) -> Result<Cache, StoreError>;
    pub(crate) fn get(&mut self, key: &CacheKey, now_ms: u64) -> Result<CacheOutcome, StoreError>;
    pub(crate) fn put(&mut self, key: &CacheKey, payload: &[u8], now_ms: u64) -> Result<(), StoreError>;
    pub(crate) fn invalidate_row(&mut self, table: TableId, row_key: &RowKey) -> Result<(), StoreError>;
    pub(crate) fn invalidation_failures(&self) -> u64;
}
```

- **前置条件**：`open` 时 `dir` 可写；若被占用 → `CacheLocked`；若不可写 → 返回**降级形态**（`enabled=false`，不报错）。
- **后置条件**：`put` 成功不保证立即可见（写事务提交后即可见）；`invalidate_row` 失败会写墓碑。
- **异常映射**：`CacheNotAllowed` / `InvalidCacheKey` / `CacheLocked` / `Upstream`（IO 失败且不可降级时）。
- **调用示例**：

```rust
let key = CacheKey::build(CURRENT_CACHE_FORMAT, TableId::ModelCapability, &row_key, ProjectionId::Models)?;
match cache.get(&key, now_ms)? {
    CacheOutcome::Hit(hit) if !hit.expired => { /* 命中 */ }
    _ => { /* 回源 */ }
}
```

#### 2.2.2.5 账本门面

```rust
// ledger/mod.rs（pub）
pub struct DebitRequest {
    pub run_id: RunId, pub step: Step, pub tool: String,
    pub amount: CreditAmount, pub idempotency_key: IdempotencyKey,
    pub request_id: String, pub occurred_at_ms: u64, pub reason: String,
}
pub struct ReversalRequest {
    pub original_ledger_id: LedgerId, pub idempotency_key: IdempotencyKey,
    pub occurred_at_ms: u64, pub reason: String,
}

pub struct LedgerEntry { /* 十字段 + original_ledger_id + request_id */ }
pub struct RunSummary { pub run_id: RunId, pub entries: u32, pub debit_total: u64,
                        pub reversal_total: u64, pub net: i64 }
pub struct ReconcileReport { pub ledger: i64, pub materialized: i64, pub matched: bool }

impl Ledger {
    pub fn debit(&mut self, req: DebitRequest) -> Result<DebitOutcome, StoreError>;
    pub fn reverse(&mut self, req: ReversalRequest) -> Result<DebitOutcome, StoreError>;
    pub fn summary_by_run(&self, run_id: RunId) -> Result<RunSummary, StoreError>;
    pub fn reconcile(&self) -> Result<ReconcileReport, StoreError>;
    pub fn pending_count(&self) -> Result<usize, StoreError>;
    pub fn flush_pending(&mut self, now_ms: u64, max_batch: usize) -> Result<FlushReport, StoreError>;
}
pub struct DebitOutcome { pub ledger_id: LedgerId, pub balance_after: u64, pub duplicate: bool }
```

- **前置条件**：`run_id`/`step`/`amount` 形态合法；`debit` 必带 `request_id`。
- **后置条件**：成功 → 余额头与账本各写一次（非单事务，见 D-L1）；失败 → 见 §2.1.4.4 的补偿路径。
- **异常映射**：`LedgerFieldMissing` / `InsufficientCredit` / `OutOfOrder` / `VersionConflict` / `PendingRecorded` / `BalanceMismatch` / `LedgerImmutable`。
- **调用示例**：

```rust
let out = ledger.debit(DebitRequest { run_id, step: Step::new(2)?, tool: "kp_extract".into(),
                                      amount: CreditAmount::new(3)?, idempotency_key: key,
                                      request_id: rid, occurred_at_ms: now_ms,
                                      reason: "单步抽取".into() })?;
assert_eq!(out.duplicate, false);
```

#### 2.2.2.6 云端口（`pub(crate)`，不作为公共承诺）

```rust
// crud/port.rs（pub(crate)）
pub(crate) struct CloudRequest { /* table 文本, op, condition, payload, expected_version, limit, offset, order */ }
pub(crate) struct CloudResponse { /* rows: Vec<RawRow>, affected: u64, request_id: Option<String> */ }
pub(crate) enum CloudError { /* 前缀 + request_id + retry_hint */ }

pub(crate) trait CloudPort {
    fn select(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn insert(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn update(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
    fn delete(&self, req: &CloudRequest) -> Result<CloudResponse, CloudError>;
}
pub(crate) trait SessionPort { fn current_user(&self) -> Option<String>; }
```

- **前置条件**：无（实现在上层/桥侧）。
- **后置条件**：`sc-store` 只调用一次、不重试（`SC2-E-54`）。
- **异常映射**：`CloudError` 的四类前缀在 `crud.rs` 内一次性映射为 `StoreError`（`SC2-E-18`），`request_id` 保留。
- **为什么 `pub(crate)`**：`SC2-E-53` 要求 Q-4 未定稿前不把端口固化为公共 API。代价已登记为 U-04：本轮上层无法接线，行为靠内联/集成测试验证。

## 2.3 数据模型

### 2.3.1 设计目标

| 目标 | 具体口径 |
| --- | --- |
| 与领域概念对齐 | 只出现 `spec.md` §2 的术语 + U-01/U-02/U-07 三个新增实现术语；**不造业务列** |
| 不重复领域规则 | 实体合法性完全由 `sc-core` 判定；`sc-store` 只判"能否安全存取" |
| 支持查询与分页 | 行信封提供 `row_key`/`version`/`schema_version`/`updated_at_ms`/`deleted_at_ms` 五个可查询字段 |
| 容量与扩展 | 账本按 `run_id` 分页聚合；对账按 `ledger_id` 游标全表扫（显式声明 + `limit`） |
| 存量兼容 | 旧行（schema=1）可读；新增可选列不影响旧行（`SC2-E-56`）；废弃列保留一个版本的只读支持 |
| 缓存可重建 | 缓存中不存任何"只存在于缓存"的事实；账本、余额头、批次意图都有云侧或本地耐久副本 |

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0

class RowEnvelope {
  row_key: RowKey
  version: u64
  schema_version: SchemaVersion
  updated_at_ms: u64
  deleted_at_ms: Option<u64>
  payload: PayloadBytes
  + decode(table, meta, bytes): Result
  + check_shape(): Result
}

class Query {
  table: TableId
  conditions: Vec<Condition>
  limit: u32
  offset: u64
  order: Vec<(FieldId, OrderKey)>
  view: RowView
  + validate(): Result<ValidatedQuery>
}

class Page {
  rows: Vec<RowEnvelope>
  next_cursor: Option<Cursor>
}

class LedgerEntry {
  ledger_id: LedgerId
  run_id: RunId
  step: Step
  tool: String
  amount: CreditAmount
  direction: LedgerDirection
  balance_after: u64
  idempotency_key: IdempotencyKey
  occurred_at_ms: u64
  reason: String
  original_ledger_id: Option<LedgerId>
  request_id: Option<String>
  + check_fields(): Result
}

class BalanceHead {
  row_key: RowKey
  balance: u64
  last_ledger_id: Option<LedgerId>
  version: u64
}

class CacheEntry {
  key: CacheKey
  format_version: u32
  payload_hash: u64
  expires_at_ms: u64
  last_used_seq: u64
  payload: Vec<u8>
}

class PendingRecord {
  pending_id: PendingId
  entry: LedgerEntry
  attempts: u32
  created_at_ms: u64
}

RowEnvelope "1" *-- "1" SchemaVersion
Query "1" --> "0..*" Condition
Page "1" o-- "0..*" RowEnvelope
LedgerEntry "0..*" --> "0..1" LedgerEntry : original_ledger_id
BalanceHead "1" --> "0..1" LedgerEntry : last_ledger_id
PendingRecord "1" *-- "1" LedgerEntry
CacheEntry "1" *-- "1" CacheKey
@enduml
```

**对象生命周期**

| 对象 | 创建 | 销毁/失效 |
| --- | --- | --- |
| `RowEnvelope` | 每次读取时解码构造；写入时由 `InsertSpec/UpdateSpec` 编码 | 随 `Page` 释放；无持久身份 |
| `CacheEntry` | `put` 成功时 | TTL 到期、被 LRU 淘汰、被失效（删除或墓碑）、格式重置（整份） |
| `LedgerEntry` | `debit`/`reverse` 成功后 | **永不销毁**（append-only，`SC2-E-35`） |
| `BalanceHead` | 首次扣减前由初始化入口创建（balance=0） | 永不删除；只 CAS 更新 |
| `PendingRecord` | `debit` 失败但模型已成功时 | 补记成功后删除；不设过期（宁可长期残留也要可追溯） |

**持久化策略（不写表结构、不写 DDL）**

| 数据 | 归属 | 一致性策略 |
| --- | --- | --- |
| 业务行（信封 + 载荷） | 云表 | 乐观锁 + 幂等键；批量用意图 + 补偿 |
| `credit_ledger` | 云表（真相源，Q-5） | 只追加；幂等键去重；`step` 单调 |
| `credit_balance` | 云表（派生，U-02） | CAS + 对账 |
| 缓存（`model_capability`/`render_recent`） | 本地 redb | 可重建；TTL + LRU；格式版本不符整份丢弃 |
| 待补记 / 批次意图 | 本地 redb（`Durability::Immediate`） | 崩溃不丢；补记幂等 |

## 2.4 外部依赖白名单机制与 T-06 AC-05 修订方案

> 本节**只给方案与补丁文本**；**不修改** `docs/specs/workspace_skeleton/*`、`scripts/*`、`Cargo.toml`、`Cargo.lock`（硬约束）。落地由后续编码阶段按 §2.4.3 的顺序执行。

### 2.4.1 白名单机制设计（`scripts/scverify/contracts.py` + `scripts/verify_deps.py`）

**新增常量（UPPER_SNAKE_CASE，只放数据不做判定）**

```python
# scripts/scverify/contracts.py —— 新增；条目在引入后按实测回填，未实测前不得预填

class ExternalDependency(NamedTuple):
    name: str        # 包名，如 "redb"
    version: str     # 实测后钉住的确切版本（"X.Y.Z"）
    license: str     # 实测 SPDX 标识，如 "MIT"
    owner_task: str  # 引入该依赖的任务号，如 "T-08"
    kind: str        # "direct" | "transitive"

EXTERNAL_DEPENDENCY_WHITELIST = (
    # ExternalDependency(name="redb", version="<未实测>", license="<未实测>",
    #                    owner_task="T-08", kind="direct"),
    # 传递依赖：cargo metadata 实测后逐条追加，禁止估算条数
)
```

**`check_external_deps` 的新判定（保持函数名不变，语义升级为"白名单内"）**

| 项 | 旧语义（现状 `:231-243`） | 新语义 |
| --- | --- | --- |
| 判定 | `external == 0` | `unlisted == 0` **且** `stale == 0` |
| `external` | 非成员包数 | 非成员包数（仅统计，不再直接判红） |
| `unlisted` | — | `实际外部包名集合 − 白名单名集合` |
| `stale` | — | `白名单名集合 − 实际外部包名集合`（防止白名单腐烂） |
| 证据行 | `packages=<n> external=<n>` | `packages=<n> external=<n> whitelisted=<n> unlisted=0 stale=0` |
| 失败明细 | `外部依赖 <name>` | `未登记外部依赖 <name>` / `白名单条目未出现 <name>` |

**为什么 `stale == 0` 也要判**：若只判 `unlisted`，则白名单会无限膨胀成"永久豁免表"，删掉依赖后条目仍留着，下一轮评审无从判断"这条豁免是否还需要"。双向差集使**白名单必须与真实依赖逐条相等**，与 T-06 `check_edge_set` 的双向差集哲学一致。

**为什么不改 `check_dev_edges`**：`redb` 必须是 `[dependencies]` 的普通依赖；若有人把它写进 `[dev-dependencies]`，`check_dev_edges` 会红——这条**保持原样**，正好守住"测试零 dev 依赖"（Q-12）。

**`SC2-E-33` 的四项登记证据**（报告必填，缺项即失败）：

```text
redb=<version>            # U-01 实测后回填；未实测前写 "未实测"
transitive=<n>            # cargo metadata 实测计数；未实测前写 "未实测"
external=<n>              # 非成员包总数（含 redb 与其传递依赖）
license=<SPDX>            # 与 deny.toml allow 列表核对结果
```

### 2.4.2 T-06 `spec.md` 修订补丁文本（**仅提案，本轮不落盘**）

> 定位方式：以 `old` 文本精确匹配；行号仅供人工核对（`workspace_skeleton/spec.md` 当前 **716 逻辑行**，sha256 `49815440…7aea4d8`）。**本节任一条被应用后，该文件 sha256 必然改变**，须同步重算 T-06 的落盘基线并在 T-08 报告中并列登记。

**补丁 1 · §5.2.1-7（外部依赖政策）**

- `old`（语义）：

  ```markdown
  7. **骨架期不引入第三方依赖**：`Cargo.lock` 的外部包计数必须为 0……
     a. 验收条件：……（EARS：普遍型）
  ```

- `new`（语义）：

  ```markdown
  7. **外部依赖受白名单管辖**：`Cargo.lock` 的外部包必须**全部**出现在
     `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST` 中，且白名单条目与
     实际外部包**逐条相等**（未登记为 0、未出现为 0）。白名单条目必须同时登记
     包名、确切版本、许可证与引入任务号；传递依赖逐条登记，**禁止估算条数**。
     a. 验收条件：`check_external_deps` 输出 `unlisted=0 stale=0`；`external` 与白名单条数相等。
        （EARS：普遍型）
  ```

**补丁 2 · §5.6.2 A5（验收期望）**

- `old`：

  ```markdown
  | A5 | 外部依赖为 0 | `external=0` | 包名清单 |
  ```

- `new`：

  ```markdown
  | A5 | 外部依赖在白名单内 | `unlisted=0 stale=0`；`external=<白名单条数>` | `deps=<n> external=<n> whitelisted=<n> unlisted=0 stale=0` |
  ```

**补丁 3 · 新增记录（不新增条款编号，仅登记裁决）**

```markdown
> 裁决留痕（2026-11-19）：Q-1 = A（允许引入 redb 作为 sc-store 的本地缓存后端）。
> 随之 §5.2.1-7 与 A5 的期望由 "external=0" 改为 "白名单内"；白名单条目与传递依赖
> 数量必须实测登记（见 T-08 spec §5.2.1-11 与 SC2-E-33）。
```

> **不做的事**：不改 `EXPECTED_MEMBER_COUNT`（仍 9）、不改 `EXPECTED_ALLOWED_EDGE_COUNT`（仍 21）、不改 `FROZEN_CONTRACT_SHA256`（仍 `1a813c76…5dcdc9`）、不放宽 `deny.toml` 的 `allow` 列表（`redb` 若为 MIT/Apache-2.0 则已覆盖；实测后再定）。

### 2.4.3 落地顺序（消除"红窗口"）

| 步 | 动作 | 完成后状态 | 若顺序颠倒的后果 |
| --- | --- | --- | --- |
| 1 | 实测 `redb` 版本 / 许可证 / 传递依赖（`cargo add --dry-run`、`cargo metadata`、`cargo tree`） | 得到可登记的三项事实 | 无（只读探测） |
| 2 | 改 `contracts.py`：加 `EXTERNAL_DEPENDENCY_WHITELIST`（**先留空元组**） | `unlisted=0 stale=0`（此时 external=0）仍绿 | — |
| 3 | 改 `verify_deps.py`：`check_external_deps` 换成双向差集 | 门禁仍绿（`external=0`）；语义已就位 | 先加依赖则 `verify-deps` 立刻红 |
| 4 | 补 `scripts/tests/test_verify_deps.py`：M-17（注入未登记外部包 → 红）、M-18（白名单条目未出现 → 红） | `verify-self` 仍 31+N 全绿 | 后补测试等于让新判定裸奔 |
| 5 | `Cargo.toml` 加 `redb = "=X.Y.Z"`；回填白名单（direct + 逐条 transitive） | `external=N`、`unlisted=0`、`stale=0` | — |
| 6 | `cargo deny check`（本机无 `cargo-deny`，**记未验证**） | 许可证/公告面确认 | 若在第 5 步之前做，无对象可查 |
| 7 | CI 加 `sc-store` 性能步（§2.7.3） | `check_ci_contract` 7 条仍绿 | 先加步骤后改脚本无冲突，但步骤会因无测试而红 |

**同一 PR 原则（R-9）**：第 2–5 步必须在**同一个 PR** 内完成；任何中间提交都要保证"提交时刻的门禁是绿的"。若无法拆分，备选是**单提交 + PR 描述里贴 `unlisted=0 stale=0` 证据**。

## 2.5 与 `sc-core` / `sc-gateway` 的边界

| 边界 | 规则 | 落地手段 | 验收证据 |
| --- | --- | --- | --- |
| 不重写 `sc-core` 规则（`SC2-E-49`） | `sc-store` 只做存储形态检查；业务判定符号命中 0 | `registry.rs` 的字段集不含业务列；`crud`/`codec` 只调用 `try_new`/`parse`，不 `match` 业务枚举内部 | `grep -rnE 'KpType\|difficulty\|CycleDetected\|DuplicateSiblingTitle' crates/sc-store/src` = 0 |
| `DomainError` 原样上抛（`SC2-E-50`） | `StoreError::Domain(DomainError)` 单层包装 | 解码后统一走 `try_new`；`code()` 透传 `inner.code()`；`Display` 含原始码 | 注入 `EmptyField` 脏行 → `domain_code="domain.empty_field"`（与 `sc-core` 一致） |
| 错误码命名空间分离（`SC2-E-51`） | `store.*` 与 `domain.*` 不相交 | `StoreError` 全体 `code()` 前缀断言；`Domain` 透传内层 | 变体表逐条断言 + 与 `sc-core` 码集合交集为空 |
| 云访问只经端口（`SC2-E-52`） | 不持有 SDK/客户端/凭据；写路径要求会话非空 | `CloudPort` 是唯一出口（`crud.rs` 独占）；`SessionPort` 在写入口第一步判定 | 红线词扫描 0；空会话写入 → `NotAuthenticated` 且下游调用 0 次 |
| 端口不固化（`SC2-E-53`） | 端口 `pub(crate)`；公共 API 不出现端口类型名 | 构造入口 `pub(crate)`；`Store` 内部持有 trait 对象 | 公共 API 签名中不含 `CloudPort`/`SessionPort`/`CloudRequest`（人工核对 + §2.6.1 的 public_contract 用例） |
| 不重试（`SC2-E-54`） | 单次调用；只标注 `retryable` | `crud.rs` 内每个端口调用**只出现一次**（代码审查点）；无退避/熔断/loop | 注入一次可重试错误 → 下游调用次数恰 1、`retryable=true` |
| 决策归 A3（Q-7） | 何时扣、扣多少、是否暂停 → `sc-gateway`/`sc-agent` | `sc-store` 只提供"扣减必须余额非负"的持久化约束 | 账本模块无"策略/阈值/暂停"符号 |

**关于 `sc-gateway` 现状的如实说明**：`crates/sc-gateway/src/lib.rs` 仍为 3 行注释（F-2），**端口尚未定义**（Q-4）。因此本设计把端口定义在 `sc-store` 内部并标 `pub(crate)`；`sc-gateway` 定稿后，`port.rs` 的 trait 应由 `sc-gateway` 提供、`sc-store` 只实现适配（届时需新增跨 crate 契约条款，属后续任务）。

## 2.6 测试设计与 `SC2-A1…A14` 落点

### 2.6.1 测试组织与用例清单

**原则**：测试只依赖 `std` + `sc_core` + `sc_store`（Q-12）；临时目录自建（`std::env::temp_dir()` + 进程号 + 原子计数）；随机值用**确定性向量**；时钟由参数注入。

| 位置 | 用例组 | 数量 | 覆盖 |
| --- | --- | --- | --- |
| `src/error.rs`（内联） | `test_error_codes` / `test_error_display_single_line` / `test_retryable_map` / `test_redact_boundary` | 4 | `SC2-E-05`/`-51`/`-54` |
| `src/registry.rs`（内联） | `test_unknown_table` / `test_unknown_field` / `test_cache_whitelist_membership` / `test_limits_defaults` / `test_projection_uniqueness` | 5 | `SC2-E-11`/`-13`/`-23` |
| `src/envelope.rs`（内联） | `test_row_key_bounds` / `test_schema_missing` / `test_schema_too_new` / `test_updated_at_monotonic` / `test_soft_delete_views` / `test_forward_compatible_rows` | 6 | `SC2-E-20`/`-21`/`-55`/`-56` |
| `src/codec.rs`（内联） | `test_payload_roundtrip_all_types` / `test_length_overflow` / `test_truncated_input` / `test_hash_stability` / `test_no_untyped_payload` | 5 | `SC2-E-10`/`-21`/`-03` |
| `src/query.rs`（内联） | `test_default_limit_200` / `test_limit_1000_ok` / `test_limit_1001_rejected` / `test_offset_span` / `test_unbounded_rejected` / `test_order_default` / `test_cursor_page` / `test_unknown_field_condition` | 8 | `SC2-E-12`/`-13` |
| `src/crud.rs`（内联） | `test_insert_idempotent_100` / `test_insert_duplicate_returns_first` / `test_update_expected_version` / `test_update_conflict` / `test_update_not_found` / `test_write_then_invalidate_order` / `test_corrupt_row_domain_passthrough` / `test_not_authenticated_zero_calls` / `test_no_retry_single_call` / `test_cloud_error_mapping_4kinds` / `test_batch_fail_index_49` / `test_batch_compensation` / `test_batch_intent_recovery` / `test_soft_delete_no_hard_api` / `test_shape_checks` | 15 | `SC2-E-03`/`-09`/`-14`/`-15`/`-16`/`-17`/`-18`/`-22`/`-50`/`-52`/`-54` |
| `src/cache/mod.rs`（内联） | `test_hit_no_resoure` / `test_miss_resources` / `test_miss_upstream_not_notfound` / `test_expired_by_injected_clock` / `test_three_segment_key_rejected` / `test_cache_not_allowed` / `test_invalidate_only_related` / `test_invalidate_failure_tombstone` / `test_readonly_dir_degrades` / `test_second_process_locked` | 10 | `SC2-E-23`/`-24`/`-25`/`-26`/`-28`/`-29`/`-31`/`-22` |
| `src/cache/backend.rs`（内联） | `test_put_is_atomic` / `test_lru_evict_201_to_200` / `test_durable_survives_reopen` / `test_seq_monotonic_after_reopen` / `test_truncated_db_rebuilt` / `test_format_version_reset` | 6 | `SC2-E-08`/`-27`/`-30`/`-43` |
| `src/ledger/mod.rs`（内联） | `test_field_missing_10cases` / `test_immutable_second_write` / `test_idempotent_100` / `test_duplicate_returns_first` / `test_insufficient_no_entry` / `test_balance_never_negative` / `test_out_of_order` / `test_step_monotonic_ok` / `test_concurrent_120_serialized` / `test_reversal_keeps_original` / `test_run_summary` / `test_reconcile_mismatch` / `test_head_rollback_pending` | 13 | `SC2-E-35`…`-45` |
| `src/ledger/pending.rs`（内联） | `test_pending_recorded` / `test_flush_clears` / `test_flush_idempotent` / `test_pending_count_zero` | 4 | `SC2-E-43` |
| `tests/public_contract.rs`（集成） | `test_error_codes_prefixed` / `test_error_code_unique` / `test_domain_codes_disjoint` / `test_query_validate_public` / `test_envelope_shape_public` / `test_registry_public_surface` / `test_limits_as_documented` / `test_row_view_public` | 8 | `SC2-E-07`/`-51` |
| `tests/determinism.rs`（集成） | `test_100_repeat_fingerprint_single` / `test_page_order_stable` / `test_batch_output_stable` / `test_error_output_stable` | 4 | `SC2-E-03` |
| `tests/perf_budget.rs`（集成，全 `#[ignore]`） | `perf_cache_hit_p95` / `perf_crud_p95` / `perf_batch100` / `perf_ledger_append_p95` | 4 | `SC2-E-01`/`-02` |
| **合计** | — | **92 个 `#[test]`**（其中 4 个 `#[ignore]`） | — |

**编号与命名约定**：用例名一律 `test_<主题>_<期望>`；性能用例前缀 `perf_`（便于 `cargo test -p sc-store --release perf_` 过滤，与 T-07 的 `perf_` 约定一致）。

### 2.6.2 `SC2-A1…A14` 落点与证据形式

| # | 命令（本机等价形态） | 期望 | 实现侧落点 | 证据形式 |
| --- | --- | --- | --- | --- |
| `SC2-A1` | `grep -c '^\| SC2-E-' docs/specs/sc_store/spec.md` | **56**；类型 21/16/7/5/7 | 规格本体（本轮已满足） | `ears=56 ubiquitous=21 unwanted=16 event=7 state=5 optional=7` |
| `SC2-A2` | `cargo test -p sc-store` | exit 0；`test result: ok` | 全部内联 + 集成测试 | 测试计数行 |
| `SC2-A3` | `cargo test -p sc-store -- --list` | 用例数 = 本设计登记数（**92**）；四类边界各 ≥1 | §2.6.1 | 用例名清单 + `total=92` |
| `SC2-A4` | `cargo tree -p sc-store` | 含且仅含 `sc-core`、`sc-gateway`、`redb`（+ 其逐条登记的传递依赖） | `Cargo.toml` 依赖段 | `tree_lines=<n>` + 包名清单 |
| `SC2-A5` | `cargo metadata --no-deps` + `Cargo.lock` 统计 | `external=N`、`unlisted=0 stale=0`、`redb=<version>` | §2.4.1 | `deps=<n> external=<n> redb=<ver> transitive=<m>` |
| `SC2-A6` | 分项 `grep -rnE` | 红线词 0；非登记模块表名字面量 0；`sc-core` 业务判定符号 0 | 全部源码 | 多行 `hits=0` |
| `SC2-A7` | `cargo fmt --all -- --check` + `cargo clippy -p sc-store --all-targets -- -D warnings` | exit 0；`#![deny(missing_docs)]` 生效无告警 | 全部 `pub` 项带 `///` | 两条命令摘要 |
| `SC2-A8` | 幂等边界（插入 100 次 / 账本 100 次） | `rows=1 entries=1`、指纹单一、`duplicate=true` | `crud.rs`/`ledger/mod.rs` 内联用例 | `rows=1 entries=1 fnv1a64=<hex> runs=100`（U-06） |
| `SC2-A9` | 并发写 + 批量冲突 | 恰 1 成功 1 `VersionConflict`；批量新增 0 行、`failed_index=49` | `crud.rs` 内联 | `conflicts=1 batch_rollback=100/100` |
| `SC2-A10` | 账本边界（乱序/冲正/补记/聚合） | `OutOfOrder`、冲正后余额恢复且原条目不变、`pending=0`、聚合相等 | `ledger/*` 内联 | 四条断言 + 数值 |
| `SC2-A11` | 缓存边界（命中/回源/过期/截断/只读/双进程） | 六种场景符合 §2.1.4.3 | `cache/*` 内联 | 六行 `case=<name> ok=true` |
| `SC2-A12` | `cargo test -p sc-store --release perf_ -- --ignored --nocapture` + 并发扣减 | 四值在预算内；100 初始 / 120 并发 → 成功 100、余额 0 | `tests/perf_budget.rs` + `ledger` 并发用例 | 四行实测 + `success=100 balance=0 negative=0` |
| `SC2-A13` | `python3 -B scripts/verify_deps.py && python3 -B scripts/check_repo_hygiene.py` | exit 0；`unlisted=0 stale=0`；`I-1` 与报告一致 | §2.4 的白名单机制 | `SUMMARY passed=9 failed=0` + `checked=8` + `I-1` 行 |
| `SC2-A14` | 7 文件 sha256 + `find crates -name '*.rs' \| wc -l` | 7 个 sha256 = 落盘前基线；`.rs` 计数如实登记 | 本文档不改任何源码 | 七行 sha256 + `rs=23`（本轮）/`rs=N`（实现轮） |

### 2.6.3 本机可跑 vs 仅 CI（如实划分）

| 类别 | 判据 | 原因 |
| --- | --- | --- |
| **本机可跑（7 项）** | `SC2-A1`、`SC2-A4`、`SC2-A5`、`SC2-A6`、`SC2-A7`、`SC2-A13`、`SC2-A14`；以及 `cargo check -p sc-store --all-targets`（编译级） | 不需要链接测试二进制；`cargo tree/metadata/fmt/clippy/check` 与 Python 脚本均可用（F-4…F-7 实测） |
| **仅 CI（7 项）** | `SC2-A2`、`SC2-A3`、`SC2-A8`、`SC2-A9`、`SC2-A10`、`SC2-A11`、`SC2-A12`（其中 `A12` 还需 `--release`） | 本机 `cargo test` 全族 exit 101（链接阶段 `/dev/null` 权限）；T-07 `report.md` §0.3 已取证 |
| **本机不可验证的工具** | `just`、`cargo-nextest`、`cargo-deny` | 未安装（F-4 的等价调用为直接 `python3 -B`/`cargo`）；报告中必须写"本地等价调用"，不得写"经 just 验证" |

> `SC2-A3` 的"用例数 = 92"是**设计登记数**；实现期若增删用例，必须同步更新本表与报告，**不得**让清单与 `--list` 输出漂移。

### 2.6.4 零 dev 依赖的实现手法（R-2 / Q-12）

| 需求 | 手法 | 禁忌 |
| --- | --- | --- |
| 临时目录 | `std::env::temp_dir().join(format!("sc-store-{}-{}", process::id(), COUNTER.fetch_add(1)))` + 自写 `TempDir`（`Drop` 里 `remove_dir_all`） | 不用 `tempfile`；不写仓库目录（R-3） |
| 唯一值 | 确定性向量表 + 计数器（`[u8; 10]` 常量数组） | 不用 `rand`；不读系统熵 |
| 时间 | 参数注入 `now_ms`，用例内自增 `+1 000` | 不读 `SystemTime::now()` |
| ULID | 复用 `sc_core::ulid::Ulid::from_parts` + 固定随机位 | 不自实现 Base32 |
| 断言辅助 | 本地 `fn assert_code(err, expected)` | 不用 `rstest`/`proptest`/`insta` |
| 指纹 | 自实现 `fnv1a64` | 不引 `sha2`（U-06） |

## 2.7 对 `verify_deps` / `check_repo_hygiene` / `check_ci_contract` 的影响与回滚

### 2.7.1 `verify_deps.py`

| 检查 | T-08 影响 | 处置 |
| --- | --- | --- |
| `check_member_set` / `check_member_paths` | 无（仍 9 成员） | 不改 |
| `check_edge_set` | 无（`redb` 非 `sc-*`，不进边集） | 不改 |
| `check_reverse_edges` / `check_no_cycle` | 无 | 不改 |
| `check_leaf_purity` | 无（`redb` 挂在 `sc-store`） | 不改 |
| `check_agent_no_store` | 无 | 不改 |
| `check_dev_edges` | 必须保持 `dev_edges=0 build_edges=0` | 不改；测试零 dev 依赖 |
| **`check_external_deps`** | **必红** → 必须改语义 | §2.4.1 的双向差集方案；**唯一被修改的检查** |
| `print_contract_sha256` | 不变（`workspace_skeleton/spec.md` 不改） | 期望仍 `1a813c76…5dcdc9` |

**证据对照（改前 → 改后）**

```text
改前：packages=9  external=0
改后：packages=9+K external=1+K whitelisted=1+K unlisted=0 stale=0
（K = redb 的传递依赖数，未实测，不得估算）
```

### 2.7.2 `check_repo_hygiene.py`

| 检查 | T-08 影响 | 处置 |
| --- | --- | --- |
| `check_file_whitelist` | 新增 17 个 `.rs` 全部归 L1 → 允许 | 不改 |
| `check_forbidden_artifacts` | 缓存 DB / 待补记文件若落仓库则红 | **U-09**：路径注入，绝不默认仓库；测试用 `temp_dir()` |
| `check_cloud_keyword` | 源码/注释不得出现 4 个词 | R-5；文档与代码分开表述 |
| `check_abs_path` | 不得写死本机路径 | 测试用 `env::temp_dir()` |
| `check_crate_header` | 保留三要素原文 | 不改 |
| `check_skeleton_size` | `sc-store` 仍在 `SKELETON_PHASE_CRATES` → 入口必须 ≤15 行 | 入口设计 15 行；`checked=8` 不变 |
| `check_script_stdlib_only` | 若改 `contracts.py`/`verify_deps.py`，只能用标准库 | 允许（`typing.NamedTuple` 已在用） |
| `check_py_deps_empty` | 不改 `pyproject.toml` | 保持 `[]` |
| `invariant_lines` | `I-1` 从 23 → N；`I-2/I-3` 不变 | **不改脚本**；报告并列三个时点（`spec.md` §5.5.4-3、C-5） |

### 2.7.3 `check_ci_contract.py`

| 检查 | T-08 影响 | 处置 |
| --- | --- | --- |
| 7 条断言 | 新增 CI 步骤不删除现有 7 个 `just <task>` 引用、不出现禁用的掩盖写法、不写 `1.85` → 全部保持绿 | 不改脚本 |

**CI 步骤插入方案（不改 `ci.yml` 的既有 16 步语义）**：

| 位置 | 步骤名 | 命令 | 说明 |
| --- | --- | --- | --- |
| 原第 12 步（`sc-core` 性能）之后 | `13 性能预算（sc-store，release，仅 ignored）` | `cargo test -p sc-store --release perf_ -- --ignored --nocapture` | 复制第 12 步范式；直接 `cargo`（不经 `just`，与第 12 步一致，不触发 `check_no_duplicate_logic`） |
| 原 13–16 步 | 顺延为 14–17 | 不变 | 三个 `[skipped][...]` 标记与摘要步骤文本**逐字保留** |

- 新增步骤**不得**包裹 `continue-on-error` / `|| true` / `set +e`（`check_ci_no_masking`）。
- 新增步骤**不得**写 `1.85`（`check_toolchain_pin`）。
- 新增步骤不影响 `hashFiles` 两行（`check_ci_cache_key`）。
- **可选**：若希望本地也能一键跑，可加 `just perf-store`；但该任务名不在 `REQUIRED_JUST_TASKS` 内，且**不是 `verify-*` 前缀**，故不触发 `check_no_duplicate_logic`。**本设计不新增该任务**（最小改动原则）。

### 2.7.4 回滚序列

> 仓库现为 git 仓库（F-12），回滚可用 `git revert`；下列为"逐文件回滚"口径，用于无法 revert 的场景。

| 序 | 动作 | 完成后应恢复的状态 |
| --- | --- | --- |
| 1 | 删除 `crates/sc-store/tests/*.rs`（3 个） | — |
| 2 | 删除 `crates/sc-store/src/**` 新增的 14 个 `.rs`，`lib.rs` 还原为 3 行 | `wc -l lib.rs` = 3；`.rs` 计数 23 |
| 3 | 移除 `crates/sc-store/Cargo.toml` 的 `redb` 行 | 依赖 2 条（`sc-core`、`sc-gateway`） |
| 4 | 清空 `EXTERNAL_DEPENDENCY_WHITELIST` 为 `()` | `external=0` |
| 5 | 还原 `check_external_deps` 为 `external == 0` 判定 | `verify_deps` 9/9 |
| 6 | 删除 `test_verify_deps.py` 的 M-17/M-18 | `verify-self` 回到 31 |
| 7 | 删除 CI 第 13 步，13–17 步复原为 12–16 | `check_ci_contract` 7/7 |
| 8 | 删除本地缓存目录（`CacheConfig.dir` 指向的路径） | 无残留 DB 文件 |
| 9 | 复跑四门禁 | `verify_deps` 9/9（`external=0`）、`hygiene` 8/8（`I-1=23`）、`ci_contract` 7/7、`unittest` OK |
| 10 | 更新报告：删除 `redb` 登记证据，登记回滚时间与验证输出 | 报告不出现"已引入 redb"的残留表述 |

## 2.8 `SC2-E` 条款映射（56 条全覆盖）

> 计数口径：`spec.md` 附录 A 的 56 行；本表逐行对应，**不合并、不漏项**。表中"落点"指向本文档章节，"载体"指向实现模块。

| 条款 | 落点 | 实现载体 | 验收 |
| --- | --- | --- | --- |
| `SC2-E-01` | §2.1.4.7 性能约束 | `cache/*`、`crud`、`codec`、`ledger/model` | `SC2-A12` |
| `SC2-E-02` | §2.6.1 `tests/perf_budget.rs`；§2.9 登记 | 报告四行实测 | `SC2-A12` |
| `SC2-E-03` | §2.1.4.2 幂等矩阵；§2.6.1 `determinism.rs` | `crud`（幂等复核）、`ledger`（同键返回首次） | `SC2-A8` |
| `SC2-E-04` | §2.1.4.3 缓存可重建 | `cache/backend`（缓存表 `Durability::None`） | `SC2-A11` |
| `SC2-E-05` | §2.1.4.7 日志截断 | `redact` | `SC2-A6` |
| `SC2-E-06` | §2.1.1 边界 2；R-5 | 全 crate（无凭据面） | `SC2-A6` |
| `SC2-E-07` | §2.2.1 稳定性表；§2.1.3 入口 15 行 | 全部 `pub` 项 `///` + `#![deny(missing_docs)]` | `SC2-A7` |
| `SC2-E-08` | §2.1.4.3 格式版本与重置 | `cache/backend`（`cache_state`） | `SC2-A11` |
| `SC2-E-09` | §2.1.1 边界 1；§2.1.2 规则 3 | `crud/port.rs`（唯一 `db.*` 面）+ `crud` | `SC2-A4` |
| `SC2-E-10` | §2.1.4.1 载荷编译期封闭 | `codec::StorePayload`（sealed） | `SC2-A3` |
| `SC2-E-11` | §2.1.2 规则 5；§2.1.4.1 信封 | `registry` | `SC2-A6` |
| `SC2-E-12` | §2.1.4.2 查询校验 | `query::validate` | `SC2-A3` |
| `SC2-E-13` | §2.1.4.2 分页上限 | `registry` 常量 + `query` | `SC2-A3` |
| `SC2-E-14` | §2.1.4.2 插入幂等 | `crud::insert` | `SC2-A8` |
| `SC2-E-15` | §2.1.4.2 乐观锁 | `crud::update` | `SC2-A9` |
| `SC2-E-16` | §2.1.4.2 影响行数 0 | `crud`（补查区分 `NotFound`/`VersionConflict`） | `SC2-A9` |
| `SC2-E-17` | §2.1.4.2 批量意图 + 补偿 | `crud::write_batch` + `local_durable` | `SC2-A9` |
| `SC2-E-18` | §2.2.2.6 错误映射 | `crud` 的四类前缀映射 | `SC2-A3` |
| `SC2-E-19` | §2.1.4.2 明确不做 | `query`（无条件语言）、无 join 符号 | `SC2-A6` |
| `SC2-E-20` | §2.1.4.2 软删除 | `crud::soft_delete` + `RowView` | `SC2-A3` |
| `SC2-E-21` | §2.1.4.1 解码后交 `sc-core` | `codec` + `envelope` | `SC2-A3` |
| `SC2-E-22` | §2.1.4.1 写路径状态机；§2.1.4.3 墓碑 | `crud` + `cache::invalidate_row` | `SC2-A11` |
| `SC2-E-23` | §2.1.4.3 白名单 | `registry::CACHE_WHITELIST` | `SC2-A6` |
| `SC2-E-24` | §2.1.4.3 四段键 | `cache::CacheKey::build` | `SC2-A11` |
| `SC2-E-25` | §2.1.4.3 未命中回源 | `cache` 读路径 | `SC2-A11` |
| `SC2-E-26` | §2.1.4.3 TTL 注入时钟 | `cache/policy` | `SC2-A11` |
| `SC2-E-27` | §2.1.4.3 损坏处理 | `cache/backend`（单键 vs 整份） | `SC2-A11` |
| `SC2-E-28` | §2.1.4.3 降级矩阵 | `cache/policy::DegradeReason` | `SC2-A11` |
| `SC2-E-29` | §2.1.4.3 写后失效 | `cache::invalidate_row` | `SC2-A11` |
| `SC2-E-30` | §2.1.4.3 LRU 200 | `cache/policy` + `cache_lru` 区间 | `SC2-A11` |
| `SC2-E-31` | §2.1.4.3 单选锁（D-13） | `cache/backend`（redb 文件锁） | `SC2-A11` |
| `SC2-E-32` | §2.4（Q-1=A 后转为"已裁决"）；§0.2 | `Cargo.toml`（本轮参考写法，未落盘） | `SC2-A5` |
| `SC2-E-33` | §2.4.1 四项证据 | `contracts.EXTERNAL_DEPENDENCY_WHITELIST` | `SC2-A5` |
| `SC2-E-34` | §0.2：Q-1=A 后**不适用**（自实现格式未被选择） | — | — |
| `SC2-E-35` | §2.1.4.4 只追加 | `ledger`（无 update/delete）+ `LedgerImmutable` | `SC2-A10` |
| `SC2-E-36` | §2.1.4.4 十字段 | `ledger/model::check_fields`（固定顺序） | `SC2-A10` |
| `SC2-E-37` | §2.1.4.4 幂等 | `ledger::debit` 幂等查询 | `SC2-A8` |
| `SC2-E-38` | §2.1.4.4 返回首次 | `DebitOutcome{duplicate}` | `SC2-A8` |
| `SC2-E-39` | §2.1.4.4 预检 | `ledger` 读余额头 | `SC2-A12` |
| `SC2-E-40` | §2.1.4.4 余额非负 | 预检 + `balance_after` 形态检查 | `SC2-A12` |
| `SC2-E-41` | §2.1.4.4 顺序单调 | `ledger` 查 `max(step)` | `SC2-A10` |
| `SC2-E-42` | §2.1.4.4 串行化 | 进程内互斥 + 余额头 CAS | `SC2-A12` |
| `SC2-E-43` | §2.1.4.5 待补记 | `ledger/pending`（`Durability::Immediate`） | `SC2-A10` |
| `SC2-E-44` | §2.1.4.4 冲正 | `ledger::reverse` | `SC2-A10` |
| `SC2-E-45` | §2.1.4.4 按 run 聚合 | `ledger::summary_by_run` | `SC2-A10` |
| `SC2-E-46` | §2.1.4.4 余额真相源 + 对账 | 余额头（派生）+ `reconcile` | `SC2-A12` |
| `SC2-E-47` | §2.1.4.4 位置（Q-5） | 账本只在云表；本地只有意图 | `SC2-A10` |
| `SC2-E-48` | §2.1.4.4 金额整数 | `CreditAmount(u64)`（类型层排除浮点） | `SC2-A3` |
| `SC2-E-49` | §2.1.4.7 形态检查清单；§2.5 | `envelope::check_shape` + `ledger/model` | `SC2-A6` |
| `SC2-E-50` | §2.5 `DomainError` 原样 | `error::StoreError::Domain` | `SC2-A3` |
| `SC2-E-51` | §2.1.4.6 变体表 | `error::code()` | `SC2-A3` |
| `SC2-E-52` | §2.5 云访问边界 | `crud/port.rs` + 会话判定 | `SC2-A6` |
| `SC2-E-53` | §2.2.1 可见性列；§2.2.2.6 | `pub(crate)` 端口 | `SC2-A3` |
| `SC2-E-54` | §2.5 不重试 | `crud` 单次调用 + `is_retryable` | `SC2-A3` |
| `SC2-E-55` | §2.1.4.1 schema 判定 | `envelope::decode` | `SC2-A3` |
| `SC2-E-56` | §2.1.4.1 向前兼容；§2.6.1 `test_forward_compatible_rows` | `envelope`（新增可选列不丢弃旧行） | `SC2-A13` |

**映射计数**：56 / 56。其中 `SC2-E-34` 因 Q-1=A **不适用**（自实现文件格式未被选择），在报告中须写"不适用（Q-1=A）"，**不得**写"已实现"或"未验证"。

## 2.9 未验证项、覆盖缺口与已知风险（如实登记，不修饰）

| 编号 | 项 | 现状 | 影响 |
| --- | --- | --- | --- |
| V-1 | 本机 `cargo test` 不可执行 | `/dev/null` 权限导致链接失败 exit 101（T-07 §0.3） | 7 项 `SC2-A` 只能记"仅 CI"；本机最多给"编译可过"证据 |
| V-2 | `redb` 版本 / 许可证 / 传递依赖数 | **未实测**（F-10：本机无 registry 缓存） | `SC2-E-33` 的四项证据缺失；`SC2-A5` 无法给出 `redb=<ver>` |
| V-3 | 云端是否支持唯一约束 / 事务 / 条件更新 | 未知（Q-2、`architecture.md` §9 M0 假设 5） | 幂等去重是"尽力"；批量原子性是"补偿"（U-03/U-07） |
| V-4 | CI 第 7 步 `cargo-deny 0.21.0` 结果 | 结果未确认（C-10） | 引入 `redb` 后 advisory 面变大，第 7 步必须复跑；本报告不得假设已绿 |
| V-5 | `credit_balance` 表是否被云端接受 | 未定义（U-02） | 若不允许新建表，余额只能靠"每次扫账本"，与 `SC2-E-12` 冲突 |
| V-6 | 软删除标记列是否存在 | 未定义（U-05、Q-10） | 默认视图可能退化为客户端过滤 |
| V-7 | `SC2-A8` 的 `sha256` 字面要求 | 用 `fnv1a64` 替代（U-06） | 报告须写 `fnv1a64=`；否则构成口径造伪 |
| V-8 | `.rs` 计数预测 | 本设计预测 40（23 + 17）；**未发生，不能当证据** | 实现期回填实测值 |
| V-9 | 跨 crate 接线 | 本轮 `pub(crate)`（U-04） | `sc-tools`/`sc-agent` 无法真正调用；`SC2-E-09` 的"单一出口"只证明"仅 sc-store 有 `db.*` 面" |
| V-10 | 无 `just`/`nextest`/`deny` | 未安装 | 相关判据用"本地等价调用"，不得写"经 just 验证" |
| G-1 | `thiserror` 未引入（`development.md` §4.1 要求） | 手写 `Display`/`Error`（沿用 T-07 Q-2 口径） | 与开发指南的已知偏差，须在报告登记 |
| G-2 | `serde` 未引入（Q-3） | 自实现编解码（§2.1.4.1） | 跨语言/跨端读同一份云表时，编码规则须另行文档化（后续任务） |
| G-3 | `unused_crate_dependencies` 未启用 | 沿用 T-07 Q-11 | `sc-store` 真实使用了两条依赖，风险低于 `sc-cli` |
| G-4 | 端到端时延未定义 | `SC2-E-01` 只覆盖自身消耗 | 若要端到端 SLA，须新增裁决项（不得沿用 §4.1 数值） |
| G-5 | 多账户余额头 | 本轮单账户常量行 | 多账户需追加行键策略与对账维度（后续切片） |

---

## 结论（一句话级，供快速评审）

`sc-store` 本轮设计＝**一个 `pub(crate)` 云端口 + 一个门面 + 三个能力域（CRUD/缓存/账本）**；CRUD 用行信封与乐观锁/幂等/补偿保证"可靠存取"，缓存用 redb 的原子事务 + 四段键 + TTL/LRU 保证"可重建加速"，账本用"余额头 CAS 闸门 + 只追加 + 待补记"保证"不静默漏账"。唯一跨规格代价是 `check_external_deps` 必须由 `external==0` 改为白名单判定（§2.4，只给方案，不改 T-06 文件）。