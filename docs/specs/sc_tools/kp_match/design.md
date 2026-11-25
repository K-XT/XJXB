# 实现方案 · sc-tools 知识点匹配与合并工具切片（T-17）

> 版本：v0.1 ｜ 2026-11-25 ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_tools/kp_match/spec.md`（66 条 `KPM-E`、14 条 `KPM-A`、**18 条 `KPM-Q` 全采信推荐 A**、12 条 `KPM-G`）
> 特性锚点：**F4**；crate `sc-tools`（A5）；`docs/todo.md` 第 **72** 行 T-17。
> 本文只做**设计**：不写任何 `.rs`、不写 `tasks.md`、不改 `docs/specs/**` 其他文件、不改 `docs/*.md`、不改 `crates/**`、`Cargo.*`、`scripts/**`、`fixtures/**`。术语沿用需求规格 §2（候选输入包/现有知识点视图/比较键/判定分数/三分类/对立标记/合并/决策记录/合并前快照/撤销句柄/如实登记）。

## 0. 口径声明（先读）

### 0.1 `KPM-Q-01…18` 落点（全 A，不重开）

| 编号 | 裁决（全 A）→ 本方案落点 |
| --- | --- |
| Q-01 | 四值 `same/related/conflicting/new` → `MatchClass` 四变体（§2.2.2 I-2） |
| Q-02 | 独立 `kpm.*` 8 码、`source=Tool` → §2.6.1；`ToolError` 原样复用 |
| Q-03 / Q-17 | 不调 `sc-index`，匹配域=入参 → §2.8；依赖边声明但零调用 |
| Q-04 / Q-05 | 不调模型；标记表 ≤16、召回写「未验证」 → §2.4.3、§2.9 R-5 |
| Q-06 | 调用方侧 `CandidateInput` 包装 → I-1（`KpCandidate` 8 字段不动） |
| Q-07 / Q-08 | 工具侧逻辑视图；`EdgeType{Related,Conflicting}` → I-3；不改 `sc-core` |
| Q-09 / Q-10 | `snapshot_id: u64` 注入；二次撤销显式失败 → §2.5 |
| Q-11 / Q-12 | 不持久化、只生成 `DecisionRecord` → §2.5.3；`ResolveResult.decisions` |
| Q-13 | 900/600 为规则表默认值，可被选项覆盖 → `DEFAULT_*_THRESHOLD` |
| Q-14 | 合并后 `definition`/`difficulty`/`kp_type` 保留既有 → §2.4.5 |
| Q-15 / Q-16 | 共享 support + 新增 `support/kpm.rs`；夹具人工冻结 → §2.7.1/2.7.2 |
| Q-18 | `kp_id` 全由调用方提供 → §2.5.2 |

### 0.2 只读事实基线（2026-11-25 实测）

| 事实 | 证据位置 | 实测 |
| --- | --- | --- |
| `sc-tools` 入口 | `crates/sc-tools/src/lib.rs` | 18 行：7 `mod` + 4 组 `pub use`，**已含 `pub mod kp;`** |
| `KpCandidate` | `src/kp/mod.rs:69-78` | 8 字段；**`definition: Option<String>`** |
| 归一可复用 | `kp/extract.rs:289` + `lib.rs:25` | **`pub fn kp_normalize(&str) -> String` 已导出** |
| 符号白名单 | `kp/mod.rs` 的 `pub mod rules` | `KEEP_SYMBOLS` 7 项（`+ # . _ - / &`） |
| 错误契约 | `src/contract.rs:93-124` | `ToolError{code,source,detail,field,limit}`；`ToolErrorSource::{Parse,Image,Tool}`；`ToolName` 3 变体 |
| 领域类型/上限 | `sc-core/src/knowledge.rs:37-100,9-23` | `KpType` 四值 + `parse`；`Difficulty(1..=5)`；200/4 000/20×100/20×50/2 000 |
| `Kp.sources` | `knowledge.rs:166-176,185-197` | `Vec<SourceQuote>{ id: SourceId, quote: String }`（私有 + 访问器）；无 `Edge` 系类型 |
| `sc-core::text` | `sc-core/src/lib.rs:11` | `pub(crate)` → 跨 crate 不可复用 |
| 门禁 | `check_repo_hygiene.py:17` | `SKELETON_PHASE_CRATES` = 9 − `{sc-core,sc-ingest,sc-tools}` → **`sc-tools` 在集合外，`checked=6`** |
| 依赖 | `crates/sc-tools/Cargo.toml:8-13` | 内部 5 边、外部 0；`sc-index` 已声明 |
| 测试支撑/存量 | `tests/support/mod.rs:17,90`；`tests/` | `fixtures_root()`/`read_fixture()`/`debug_digest`；`tl_` 33 例、`tlk` 29 例；**无 `kpm_`** |
| 夹具 | `fixtures/` | 仅 `web/`、`docs/`、`images/`；**无 `kp/`、`rt05/`、`rt06/`** |
| 架构/RT | `architecture.md:88-93,160-177,245`；`development.md:174-175` | ADR-04（召回+模型判定）；三表；快照 7 天；RT-05/06 口径 |

### 0.3 三条由实测倒推的落地修正（详见 §2.10）

1. **归一不必写第三套**：`kp_normalize` 已 `pub` 且已导出 → 直接复用，`KPM-G-04` 的「第三处等价实现」就地消解（D-17-01）。
2. **`definition` 是 `Option<String>`**：`None` 视为无定义、`def_milli=0`，不报错（D-17-02）；spec §6.1「必填」与 T-15 交付不一致，以交付为准。
3. **E-34 公式与 E-31 区间不可同时满足**：`name_exact=0` 时 `score ≤ 400 < 600`，related 必须补「跨名称通道」（D-17-09），否则 RT-05 与 E-31 均无法落地。

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| 失败结构复用（E-22） | `ToolError` + `ToolErrorSource` 已公开 | `src/contract.rs:93-124` | 100% |
| 类型校验（E-21） | `KpType` 四值 + `parse` 精确匹配 | `sc-core/src/knowledge.rs:37-72` | 100% |
| 难度校验（E-21） | `Difficulty::new` 只接受 `1..=5` | `knowledge.rs:74-100` | 100% |
| 名/定义/别名/引用上限（E-55） | 5 个 `pub const` 上限 | `knowledge.rs:9-23` | 100% |
| 比较键逐字符等价（E-23/27） | `kp_normalize`（全半角/小写/空白/符号白名单） | `kp/extract.rs:289` | 100%（可直接调用） |
| 只读消费候选 8 字段（E-16） | `KpCandidate` 8 字段全 `pub` | `kp/mod.rs:69-78` | 75%（`definition` 为 `Option`） |
| 确定性证据模式（E-04） | `support::debug_digest` 的 `Debug` 摘要法 | `tests/support/mod.rs:90` | 75%（需为两个新 Outcome 各写同形辅助） |
| 夹具定位（E-62） | `fixtures_root()`/`read_fixture()` | `tests/support/mod.rs:17-25` | 100% |
| 门禁已在集合外（E-61） | `sc-tools ∉ SKELETON_PHASE_CRATES` | `check_repo_hygiene.py:17` | 100% |
| 依赖零新增（E-60） | 内部 5 边、外部 0 | `Cargo.toml:8-13` | 100% |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 入口导出（E-59） | `lib.rs` 已导出 `kp::*` | 无 `kpm` 模块与匹配符号 | 追加 `pub mod kpm;` + 1 组 `pub use`（保留 3 行 `//!` 与既有导出） |
| 候选来源包装（Q-06） | `KpCandidate` 无 `source_id`/目标位 | 需「候选 + 来源 + `kp_id`」三元组 | 新增 `CandidateInput`；`KpCandidate` 0 改动 |
| 结果承载（E-51） | `ToolResult` 9 字段固定；`KpExtractResult` 面向候选 | 判定/动作/快照语义不同 | 新增 `KpMatchResult`/`ResolveResult`；复用 `ToolError` |
| 现有视图（Q-07） | `Kp` 字段私有、含时间戳与 `SourceQuote` | 不能构造 `Kp`、不能读私有字段 | 新增 `ExistingKp` 8 字段只读投影 |
| 测试支撑（Q-15） | `support/mod.rs` 92 行、`support/kp.rs` 89 行 | 缺两个新 Outcome 的构造器与摘要 | 新增 `tests/support/kpm.rs`；`mod.rs` 仅 +1 行 |
| 归一能力 | `kp_normalize` 仅 T-15 内部使用 | 无匹配侧调用点 | 直接引用 `crate::kp::kp_normalize`，**不新建归一模块** |

### 1.1.3 需要新增的功能（按模块分组）

| 组 | 功能点 | 输入 → 输出 | 核心逻辑 | 依赖 |
| --- | --- | --- | --- | --- |
| G1 | 契约类型（选项/输入/判定/动作/快照/句柄/结果） | 调用方/内部 → 值类型 | 23 个类型（7 枚举：4 值枚举 + 3 Outcome）、`Default`、`as_str` | `KpType`/`Difficulty`/`ToolError` |
| G2 | 规则表（≤64 项） | — → 只读常量 | 权重 6、阈值 4、标记 16、上限 13、理由码 6、类别 4（合计 49） | 无 |
| G3 | 校验（两阶段） | 切片 + 选项 → `Result` | 选项 → 规模 → 字段 → 唯一性；失败不进打分 | G2、`sc-core` |
| G4 | 打分与分类 | 候选×现有 → `MatchDecision` | 归一键 + 集合 Jaccard（整千分比）+ 4 类判据 + 优先级 | G2、`kp_normalize` |
| G5 | 备选与全序 | 配对集 → `alternatives` | `score` 降序、`kp_id` 字节序、截断 | G4 |
| G6 | 批内归并 + 动作 + 决策 | 判定 + 候选批 → 计划/动作 | 贪心、冲突优先、共享别名通道 | G4 |
| G7 | 快照 + 撤销 | 动作前状态 → 快照/句柄 | `Arc` 单份 + `AtomicBool` 单次生效 | 无 |
| G8 | 错误与降级 | 失败点 → `Err`/`truncated` | 8 码封闭 + 脱敏 ≤32+`…` | 无 |

## 1.2 存量功能详细分析

**1.2.1 `ToolError`**：`code: &'static str`、`source`、`detail: Option<String>`、`field: Option<String>`、`limit: Option<u64>`；`Display` 只印 `code` 与 `source`。约束：只允许 `kpm.*` 8 码（`source=Tool`）；不新增 `ToolName` 变体、不改 `ToolResult` 9 字段（E-22）；`detail ≤32` 字符 + `…`，不含正文（E-09）；`Err` 不携带判定/动作/快照/统计（E-53）。

**1.2.2 领域类型与上限**：`KpType::parse` 精确匹配四值、`Difficulty::new` 只接受 `1..=5`、上限常量为 `pub const`。约束：入参类型已由类型层封闭，运行期**只校验不派生**、不夹取（E-16/21）；上限直接复用 `sc-core` 常量，**不复制数值**；不调 `Kp::try_new`/`Kp::validate`、不构造实体、不生成 `KpId`/`SourceId`/ULID/`content_hash`（E-57）。

**1.2.3 `kp_normalize` 可复用性**：`pub fn kp_normalize(&str) -> String`，实现为「全半角（`U+FF01..=U+FF5E` 减 `0xFEE0`、`U+3000`→空格）→ 逐 `char::to_lowercase` → 空白折叠 → 剔除 ASCII 非字母数字且非 `KEEP_SYMBOLS` 字符 → 首尾 trim」。约束：作为**唯一**比较键来源，不写第三套（D-17-01）；归一结果只作比较键，不用于切片下标；仍保留 12 组等价 + 50 样本幂等作为回归锁（E-23/27）。

**1.2.4 `KpCandidate` 与 `definition: Option<String>`**：字段全 `pub`、`Clone`+`PartialEq`。约束：`None` 视为空词集 → `def_milli=0`（两侧均 `None` 也记 0，不记 1000，避免「都无定义」被当同义）；`signals`/`block_index` 只读、不参与判据与分数（E-34）。

**1.2.5 `Kp` 与 `SourceQuote`**：`Kp` 字段私有且含 `created_at_ms`/`updated_at_ms`/`version`；`SourceQuote{id, quote}`。约束：只承接**语义**——`KpSourceLink` 对应 `kp_source`、`EdgeDraft` 对应 `edge`、`DecisionRecord` 对应 `decision_log`（Q-07）；**不构造** `Kp`（其 `sources` 为 `Vec<SourceQuote>`，本组件无时间源、不生成 ID）。

**1.2.6 测试支撑与门禁**：`fixtures_root()`/`read_fixture()` 可复用，`support/kp.rs` 面向解析文档不复用；`sc-tools` 已在骨架期集合外，`lib.rs` 无 15 行限制但**不得改脚本**（E-61）；`fixtures/kp/` 不存在 → 实现期人工构造并冻结、测试只读（E-62）；工作区 `unwrap_used="deny"` → 全用 `match`/`if let`/`.get()`。

**存量约束清单（设计必须服从）**：①依赖 5 内边/0 外部，不改 `Cargo.toml`/`Cargo.lock`；②不引 `serde`/`regex`/`sha2`/`jieba`；③不改 T-14 的 `ToolName`/`ToolArgs`/`ToolOutcome`/`ToolResult`/`invoke`；④不改 `KpCandidate`、`kp_normalize`、`tl_`(33)/`tlk_`(29)；⑤`support/mod.rs` 仅 +1 行；⑥夹具只读，运行期零写盘/零持久化/零网络/零模型。

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle
actor "调用方\n(T-20 / 测试桩)" as UP
component "sc-tools\nkpm::kp_match / kp_resolve / kp_undo" as K
component "sc-tools\nkp::kp_normalize（T-15 只读复用）" as N
component "sc-core\nKpType / Difficulty / 上限" as C
component "sc-tools\nToolError（T-14）" as E
UP --> K : CandidateInput[] + ExistingKp[] + EdgeDraft[] + MatchOptions\n[同进程同步，CPU 密集]
K --> N : 比较键（≤25 200 次/次调用）
K --> C : 只读常量 / 类型校验
K --> E : kpm.* 8 码（source=Tool）
K --> UP : KpMatchOutcome / ResolveOutcome(+snapshot,undo) / UndoOutcome
note right of K : 零网络/零模型/零写盘/零持久化/零时钟\n不生成 KpId/SourceId/ULID/hash；快照仅内存单份
@enduml
```

**通信与频率**：全部同进程函数调用，无 IPC/序列化/队列/缓存。对 `sc-index`/`sc-store`/`sc-gateway` 调用 **0** 次；对 `kp_normalize` 上界 `200×21 + 1 000×21 = 25 200` 次（现有侧预计算后为 `1 000×21 + 200×21×2`）。

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "crates/sc-tools/src/kpm" {
  [mod.rs\nre-export + 契约版本 + 常量] as M
  [types.rs\n22 类型 / 4 枚举 / Default] as T
  [rules.rs\n权重/阈值/标记/上限/理由码] as R
  [match.rs\n校验 + 打分 + 分类 + 备选] as X
  [merge.rs\n批内归并 + 动作 + 决策] as G
  [snapshot.rs\n快照 + 撤销 + 单次生效] as S
}
[lib.rs\npub mod kpm + pub use] as L
[kp::kp_normalize（T-15）] as N
L --> M
M --> T
X --> R
X --> N
G --> X
G --> T
S --> T
@enduml
```

| # | 文件（相对 `crates/sc-tools/`） | 动作 | 职责 | 预算 |
| --- | --- | --- | --- | --- |
| M-1 | `src/lib.rs` | 追加 **2** 行 | `pub mod kpm;` + 1 组 `pub use kpm::{...}` | +2 |
| M-2 | `src/kpm/mod.rs` | 新增 | re-export、`KP_MATCH_CONTRACT_VERSION`、默认阈值/上限、模块级 `//!` | 48 |
| M-3 | `src/kpm/types.rs` | 新增 | 23 个公开类型（7 枚举）+ `Default` + `as_str` | 122 |
| M-4 | `src/kpm/rules.rs` | 新增 | 权重 6、阈值 4、标记表 16、上限 13、理由码、表长自检 | 56 |
| M-5 | `src/kpm/match.rs` | 新增 | 校验、集合构造、打分、分类、备选、全序、`kp_match`、2 个测试缝 | 116 |
| M-6 | `src/kpm/merge.rs` | 新增 | 批内归并、动作/决策装配、`kp_resolve`、原子装配 | 94 |
| M-7 | `src/kpm/snapshot.rs` | 新增 | 快照五元、`Arc` 单份、`AtomicBool` 单次、`kp_undo` | 52 |
| **合计（T-17 新增 src）** | | | | **490 ≤ 500** |

> **预算纪律**：超支只能在**同文件内**压缩（合并同构分支/删临时变量/把逐条 `///` 降为模块级说明），不得把业务塞进 `mod.rs`/`lib.rs`，不得删断言；实测 >500 即按 E-02/63 判 `KPM-A-13` 未通过（T-15 教训 `src 621>450`，见 R-7）。

### 2.1.3 实现设计文档

**（a）无状态、幂等、无部分输出**：①无 `static mut`/`OnceLock`/`lazy_static`，工作结构全部局部构造、不跨调用缓存（E-28）；②同入参 + 同选项 + 同 `snapshot_id` → 两个 Outcome 的 `Debug` 逐字节相同（E-04）；③`Err` 只构造 `ToolError`，匹配判定/统计与解析工作副本全部丢弃（E-46/53）；④业务路径不读时钟，计时仅 `kpm_perf_*`（E-03）。

**（b）校验顺序（契约的一部分）**

| 序 | 检查 | 失败码 | `field` | `limit` | 适用 |
| --- | --- | --- | --- | --- | --- |
| V-1 | `max_alternatives ∈ 1..=20` | `kpm.invalid_option` | `max_alternatives` | 20 | 两者 |
| V-2 | 两阈值 ∈ `0..=1000` 且 `related ≤ same` | `kpm.invalid_option` | 阈值字段名 | 1000 | 两者 |
| V-3 | `merge_enabled` 为布尔 | —（类型层） | — | — | 两者 |
| V-4 | `candidates` 非空 | `kpm.empty_candidates` | `None` | — | 两者 |
| V-5 | `candidates ≤200`、`existing ≤1 000` | `kpm.limit_exceeded` | `candidates`/`existing` | 200/1000 | 两者 |
| V-6 | `source_id` 去空白 1–128；`quote` 1–2 000；`kp_id`（`Some`）1–128 | `kpm.invalid_value` | 对应字段 | 2000 | 两者 |
| V-7 | `existing.kp_id` 唯一；`(kp_id,source_id)` 配对唯一 | `kpm.duplicate_id` | `kp_id`/`source_id` | — | 两者 |
| V-8 | 类型/难度合法、`canonical` 1–200、`aliases ≤20`/每项 1–100、归一键非空 | `kpm.invalid_value` | 字段名 | 200/20/100 | 两者 |
| V-9 | `definition`（`Some`）1–4 000 | `kpm.invalid_value` | `definition` | 4000 | 两者 |
| V-10 | `snapshot_id` 为 `Some` | `kpm.invalid_option` | `snapshot_id` | — | 仅 resolve |
| V-11 | `decisions` 与候选等长、`candidate_index` 连续全序、非 `new` 的 `kp_id` 存在 | `kpm.invalid_value` | `decisions`/`kp_id` | — | 仅 resolve |
| V-12 | 快照容量 `kps ≤1000`/`sources ≤5000`/`edges ≤5000`/`decisions ≤1000` | `kpm.snapshot_limit` | 容量字段 | 1000/5000 | 仅 resolve |
| V-13 | 归并计划中每个 `create` 组的 `kp_id` 为 `Some` | `kpm.missing_kp_id` | `kp_id` | — | 仅 resolve |
| V-14 | 合并后单 Kp `sources ≤50` | `kpm.limit_exceeded` | `sources` | 50 | 仅 resolve |

**短路**：V-1→…→V-14 首错即返，多处越界返回序号最小者；V-1/V-2 失败时不读切片元素，故 `decisions_out=0`。V-13 延后到归并计划之后，因为 RT-05 的被合并候选（B/C）不建 Kp、`kp_id` 可为 `None`（D-17-05）。

**（c）`kp_match` 逐候选流程**：①预处理现有集合：每条预计算 `K(canonical)`、`A(x)`（归一去重码点升序）、`D(x)`（空白切分取前 64 词）；②逐候选（`candidate_index` 升序）× 逐现有（`kp_id` 字节序）算 `name_exact`/`alias_milli`/`def_milli`/`score`/`marker_hits`；③按 §2.4.3 判 `(class, reason)`，按优先级取唯一主判定；④该候选全部 `score>0` 配对按 `(score desc, kp_id asc)` 截前 `max_alternatives` → `alternatives[i]`；⑤装配统计与 `truncated`。

**（d）`kp_resolve` 流程（事务边界）**

```plantuml
@startuml
start
:V-1…V-12 校验（含 decisions 对齐）;
if (非法?) then (是)
  :Err(ToolError)（无任何输出）; stop
endif
:构造 KpSnapshot（动作前五元，分配 1 份 Arc）;
:构造工作副本（kps/sources/edges 局部 Vec）;
:批内归并计划（贪心、冲突优先、共享别名通道）;
if (计划含 create 缺 kp_id?) then (是) :Err(kpm.missing_kp_id); stop
endif
if (合并后单 Kp sources>50?) then (是) :Err(kpm.limit_exceeded); stop
endif
:应用计划到工作副本（merge/attach_related/record_conflict/create）;
:装配 actions / decisions / stats / truncated;
:Ok(ResolveResult{actions, snapshot, undo, decisions, stats, truncated});
stop
@enduml
```

**事务边界 = 单次调用**：快照在任何写动作之前完成；所有写只落在局部工作副本；任一步 `Err` 直接返回、副本释放（E-46）。函数无跨调用状态，故「先失败后成功」不污染（`mixed_state=0`）。`merge_enabled=false` 时 `same` 动作降级为 `create`（`kps_delta` 相应增加），`related`/`conflicting` 不变（仅在默认 `true` 下判定 E-39）。

**（e）快照与撤销时序**

```plantuml
@startuml
actor "调用方" as UP
participant "kp_resolve" as R
participant "snapshot" as S
UP -> R : candidates + existing + edges + decisions + options(snapshot_id)
R -> S : build（动作前五元）
S --> R : Arc<KpSnapshot>（分配 1 份）
R -> R : 工作副本应用动作
R --> UP : Ok{snapshot: Arc::clone, undo: UndoHandle{snapshot: Arc, consumed}}
UP -> S : kp_undo(&handle)
alt consumed.compare_exchange(false→true) 成功
  S --> UP : Ok(UndoResult)（= 快照 kps/sources/edges 逐字节）
else 已被消费（含并发）
  S --> UP : Err(kpm.undo_exhausted)（不读写数据）
end
@enduml
```

## 2.2 接口设计

### 2.2.1 总体设计

| 接口 | 分类 | 稳定性 | 说明 |
| --- | --- | --- | --- |
| `kp_match` / `kp_resolve` / `kp_undo` | 入口 | 稳定（`KP_MATCH_CONTRACT_VERSION=1`） | 同步；无副作用；无全局状态；`kp_undo` 只消费一次 |
| `MatchOptions`/`CandidateInput`/`ExistingKp` | 输入值类型 | 稳定 | 新增字段须可选且有默认值（E-12） |
| `MatchClass`/`ReasonCode`/`ActionKind`/`EdgeType` | 封闭枚举 | 稳定 | 变体数 4/6/4/2，不加 `#[non_exhaustive]` |
| `MatchDecision`/`Alternative`/`KpMatchResult`/`KpMatchOutcome` | 输出 | 稳定 | 与 `Err` 互斥 |
| `ResolveAction`/`KpSourceLink`/`EdgeDraft`/`DecisionRecord` | 输出 | 稳定 | 工具侧逻辑视图（非 `sc-core` 实体） |
| `KpSnapshot`/`UndoHandle`/`ResolveResult`/`UndoResult`/`ResolveStats` | 输出 | 稳定 | 快照五元封闭；`UndoHandle` 字段私有 |
| `kpm_validate_raw`/`kpm_plan_digest` | 测试缝（`#[doc(hidden)]`） | 不稳定 | 仅供 `kpm_` 用例验证非法类型/难度与归并计划可复算 |

**命名对照（全文统一，偏好同名）**：spec §2 的「合并前快照 `PreMergeSnapshot`」→ 本文 `KpSnapshot`；spec `KpResolveOutcome` → 本文 `ResolveOutcome`；撤销结果（spec 未命名）→ 本文 `UndoOutcome`。字段与语义不变，仅统一命名。

**变更策略**：新增可选字段 → 保持主版本并登记默认值；删字段、改枚举语义、改打分公式或阈值含义 → 升主版本并回写 `spec.md`。

### 2.2.2 接口清单

**I-1 输入**

```rust
pub struct CandidateInput {
    pub candidate: crate::kp::KpCandidate, // T-15 只读值，8 字段不动
    pub kp_id: Option<String>,             // 1..=128；create 组必填
    pub source_id: String,                 // 1..=128，调用方提供
    pub quote: String,                     // 去空白 1..=2000，超限截断
}
pub struct ExistingKp {
    pub kp_id: String, pub canonical_name: String, pub aliases: Vec<String>,
    pub kp_type: sc_core::knowledge::KpType, pub difficulty: sc_core::knowledge::Difficulty,
    pub definition: String, pub source_ids: Vec<String>, pub tags: Vec<String>,
}
pub struct MatchOptions {
    pub max_alternatives: u8,   // 1..=20，默认 5
    pub same_threshold: u16,    // 0..=1000，默认 900
    pub related_threshold: u16, // 0..=1000，默认 600，且 ≤ same
    pub merge_enabled: bool,    // 默认 true
    pub snapshot_id: Option<u64>, // kp_match 忽略；kp_resolve 必填
}
impl Default for MatchOptions { /* 5 / 900 / 600 / true / None */ }
```

- **业务**：`CandidateInput` 是 T-15 候选的「来源 + 目标」包装（Q-06）；`ExistingKp` 是 `Kp` 的只读投影，不含时间戳/版本（§6.2-9）。
- **前置**：V-1…V-10。**后置**：入参不被修改（不排序、不改 `aliases`、不追加 `source_id`）。
- **异常**：`kpm.invalid_value`/`invalid_option`/`limit_exceeded`/`duplicate_id`/`empty_candidates`。
- **示例**：`let m = kp_match(&candidates, &existing, &MatchOptions::default());`

**I-2 匹配输出**

```rust
pub enum MatchClass { Same, Related, Conflicting, New }
pub enum ReasonCode { SameNameExact, SameScoreHigh, RelatedPartial,
                      ConflictMarkerHit, NewBelowThreshold, NewNoExisting }
pub struct MatchDecision { pub candidate_index: usize, pub kp_id: Option<String>,
    pub class: MatchClass, pub score: u16, pub reason: ReasonCode }
pub struct Alternative { pub kp_id: String, pub score: u16 }
pub struct KpMatchStats { pub candidates_in: usize, pub existing_in: usize,
    pub same_out: usize, pub related_out: usize, pub conflicting_out: usize,
    pub new_out: usize, pub alternatives_out: usize }
pub struct KpMatchResult { pub decisions: Vec<MatchDecision>,
    pub alternatives: Vec<Vec<Alternative>>, pub stats: KpMatchStats, pub truncated: bool }
pub enum KpMatchOutcome { Ok(KpMatchResult), Err(ToolError) }
```

- **后置**：`decisions.len()==candidates.len()`；`class==New ⇒ kp_id.is_none()`；`reason` 恰 1 个；`score ∈ 0..=1000`；`alternatives[i].len() ≤ max_alternatives`。
- **示例**：`assert_eq!(r.decisions[0].class, MatchClass::Same);`

**I-3 解析动作与决策记录**

```rust
pub enum ActionKind { Merge, AttachRelated, RecordConflict, Create }
pub struct ResolveAction { pub seq: u32, pub action_kind: ActionKind,
    pub target_kp_id: String, pub candidate_index: usize,
    pub merged_aliases: Option<Vec<String>>, pub added_source_ids: Vec<String> }
pub struct KpSourceLink { pub kp_id: String, pub source_id: String, pub quote: String }
pub enum EdgeType { Related, Conflicting }
pub struct EdgeDraft { pub from_kp: String, pub to_kp: String, pub edge_type: EdgeType }
pub struct DecisionRecord { pub seq: u32, pub action_kind: ActionKind,
    pub target_kp_id: String, pub candidate_index: usize, pub class: MatchClass,
    pub score: u16, pub reason: ReasonCode, pub snapshot_id: u64 }
pub struct ResolveStats { pub candidates_in: usize, pub existing_in: usize,
    pub same_out: usize, pub related_out: usize, pub conflicting_out: usize,
    pub new_out: usize, pub sources_added: usize, pub edges_added: usize,
    pub decisions_out: usize, pub kps_delta: isize }
```

- **业务**：`Merge` = 并入既有或批内主记录；`AttachRelated` = 只建 `related` 边；`RecordConflict` = 建 `conflicting` 边 + 新建对侧 Kp；`Create` = 新建 Kp（用调用方 `kp_id`）。
- **后置**：`actions`/`decisions` 按 `seq` 升序且 0 基连续；`decisions.len() ≥ actions.len()`；`reason` 非空。

**I-4 快照与撤销**

```rust
pub struct KpSnapshot { pub kps: Vec<ExistingKp>, pub sources: Vec<KpSourceLink>,
    pub edges: Vec<EdgeDraft>, pub decisions: Vec<DecisionRecord>, pub version: u32 }
pub struct UndoHandle { /* 私有：snapshot: Arc<KpSnapshot>, consumed: Arc<AtomicBool> */ }
pub struct ResolveResult { pub actions: Vec<ResolveAction>, pub snapshot: Arc<KpSnapshot>,
    pub undo: UndoHandle, pub decisions: Vec<DecisionRecord>,
    pub stats: ResolveStats, pub truncated: bool }
pub enum ResolveOutcome { Ok(ResolveResult), Err(ToolError) }
pub struct UndoResult { pub kps: Vec<ExistingKp>, pub sources: Vec<KpSourceLink>, pub edges: Vec<EdgeDraft> }
pub enum UndoOutcome { Ok(UndoResult), Err(ToolError) }
```

- **业务**：`snapshot` 与 `undo` 共享**同一** `Arc<KpSnapshot>`（分配 1 份）；`UndoResult` 由快照 clone 三字段 → 与快照逐字节相等。
- **后置**：首次 `Ok`；后续恒 `Err(kpm.undo_exhausted)` 且不改数据。**示例**：`let u = kp_undo(&r.undo)?; assert_eq!(u.kps, r.snapshot.kps);`

**I-5 入口与契约版本**

```rust
pub const KP_MATCH_CONTRACT_VERSION: u32 = 1;
pub const DEFAULT_MAX_ALTERNATIVES: u8 = 5;
pub const DEFAULT_SAME_THRESHOLD: u16 = 900;
pub const DEFAULT_RELATED_THRESHOLD: u16 = 600;
pub fn kp_match(candidates: &[CandidateInput], existing: &[ExistingKp],
                options: &MatchOptions) -> KpMatchOutcome;
pub fn kp_resolve(candidates: &[CandidateInput], existing: &[ExistingKp],
                  existing_edges: &[EdgeDraft], decisions: &[MatchDecision],
                  options: &MatchOptions) -> ResolveOutcome;
pub fn kp_undo(handle: &UndoHandle) -> UndoOutcome;
#[doc(hidden)] pub fn kpm_validate_raw(kp_type: &str, difficulty: i16)
    -> Result<(), (&'static str, &'static str)>;
#[doc(hidden)] pub fn kpm_plan_digest(candidates: &[CandidateInput],
    existing: &[ExistingKp]) -> String;
```

**公开契约文档（E-11）**：每个公共项须写 `///`，并声明「副作用/幂等/失败是否产生部分输出/是否持有全局状态」——`kp_match`：无副作用、幂等、无部分输出、不持有；`kp_resolve`：只写内存副本、幂等、无部分输出、不持有；`kp_undo`：只消费句柄、非幂等（二次 `Err`）、无部分输出、不持有。

**`existing_edges` 的存在理由**：spec §1.2 I-2 只列 `ExistingKp`，但 §6.5-3 要求快照含「动作前边」，不提供则撤销无法还原边；缺省语义 `&[]`（RT-05/06 均空，D-17-07）。

## 2.3 数据模型

### 2.3.1 设计目标

1. 结果与错误类型层互斥，`Err` 不携带判定/动作/快照/统计。
2. 判定 5 字段、动作 5(+1)、快照 5 字段封闭；非法枚举值不可表示。
3. 快照分配恰 1 份、引用 2 处（结果 + 句柄），无历史链。
4. 遍历顺序全部由显式全序决定，不依赖哈希序/插入序。
5. 值全部在单次调用内构造/释放；无全局状态、无持久化、无外部句柄。

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0
class KpMatchOutcome <<enum>> { Ok(KpMatchResult)  Err(ToolError) }
class KpMatchResult { decisions  alternatives  stats  truncated }
class MatchDecision { candidate_index  kp_id  class  score  reason }
class ResolveOutcome <<enum>> { Ok(ResolveResult)  Err(ToolError) }
class ResolveResult { actions  snapshot  undo  decisions  stats  truncated }
class KpSnapshot { kps  sources  edges  decisions  version }
class UndoHandle { snapshot  consumed }
class ResolveAction { seq  action_kind  target_kp_id  candidate_index  merged_aliases  added_source_ids }
class DecisionRecord { seq  action_kind  target_kp_id  candidate_index  class  score  reason  snapshot_id }
class ExistingKp { kp_id  canonical_name  aliases  kp_type  difficulty  definition  source_ids  tags }
class KpSourceLink { kp_id  source_id  quote }
class EdgeDraft { from_kp  to_kp  edge_type }
KpMatchResult *-- "1..*" MatchDecision
ResolveOutcome --> ResolveResult : Ok 1
ResolveResult *-- "0..*" ResolveAction
ResolveResult *-- "1" KpSnapshot
ResolveResult *-- "1" UndoHandle
ResolveResult *-- "0..*" DecisionRecord
KpSnapshot *-- "0..1000" ExistingKp
KpSnapshot *-- "0..5000" KpSourceLink
KpSnapshot *-- "0..5000" EdgeDraft
UndoHandle ..> KpSnapshot : 共享同一 Arc
@enduml
```

| 结构 | 关键约束 | 生命周期 |
| --- | --- | --- |
| `CandidateInput` / `ExistingKp` | 见 §6.1/6.2；入参借用不复制整包；`source_ids ≤50` | 借用入参；快照内 clone 一次 |
| `MatchDecision` / `Alternative` | 5 字段；`New ⇒ kp_id=None`；备选与判定同长 | 随 `KpMatchResult` |
| `KpSnapshot` | 五元；`decisions` 恒空；`version=1`；`kps` 按 `kp_id`、`sources` 按 `(kp_id,source_id)`、`edges` 按 `(from,to,type)` 升序 | `Arc` 单份，随结果与句柄 |
| `UndoHandle` | `consumed: Arc<AtomicBool>` 初始 `false`；drop 即释放 | 随结果 |
| `ResolveAction` / `DecisionRecord` | 5(+1)/8 字段；`seq` 连续；`reason` 封闭 6 值 | 随 `ResolveResult` |

**内存测算（200 候选 × 1 000 现有）**：现有关键字/集合 ≈1.6 MiB；配对中间值（逐候选复用缓冲）≈0.4 MiB；判定 + 备选 ≈37 KiB；快照 ≈1.4 MiB → **峰值额外 ≈3.4 MiB ≤ 8 MiB**（E-06）。三条边界：①快照只在 `kp_resolve` 构造一次；②不 clone 候选全量；③不建 200×1 000 持久矩阵。

## 2.4 算法

### 2.4.1 比较键与集合（可复算）

| 项 | 规则 |
| --- | --- |
| 比较键 | `K(x) = kp_normalize(x)`（复用 T-15，唯一实现） |
| 别名集合 | `A(x) = sort_uniq_codepoint({K(canonical_name)} ∪ {K(a) | a∈aliases})`，剔空串 |
| 定义集合 | `D(x) = sort_uniq_codepoint(split_whitespace(K(definition)))` 截前 64 词；`None`/空 → `∅` |
| 名称精确 | `name_exact = K(canonical_c)==K(canonical_e) ? 1 : 0` |
| 别名重合 | `alias_milli = |A_c∩A_e|*1000/|A_c∪A_e|`（并集空→0；向下取整） |
| 定义重合 | `def_milli = |D_c∩D_e|*1000/|D_c∪D_e|`（并集空→0） |
| 匹配域 | 严格等于入参 `ExistingKp` 切片；不建索引、不分词、不算 idf（E-25/28） |

**边界**：`K(K(x))==K(x)`；归一后为空（纯标点）→ `kpm.invalid_value`；别名 >20 → 取前 20 + `truncated`；定义词 >64 → 前 64（码点升序）+ `truncated`。

### 2.4.2 分数（E-34 公式 + 五因子可复算表）

```
score = 600 × name_exact + (250 × alias_milli + 150 × def_milli) / 1000   // 先加后除，向下取整
```

| 因子 | 权重 | 进入 `score` | 可复算口径 |
| --- | --- | --- | --- |
| 名称 `name_exact` | 600 | 是 | 归一键相等 → 600 |
| 别名 `alias_milli` | 250 | 是 | `250×alias_milli/1000` |
| 定义 `def_milli` | 150 | 是 | `150×def_milli/1000` |
| 类型 `kp_type` | **0** | **否** | 仅用于「类型不同不构成冲突」（E-36）与并排展示 |
| 难度 `difficulty` | **0** | **否** | 仅随 `ExistingKp` 透出，不参与判据 |
| 来源 `source_ids` | **0** | **否** | 仅用于合并并集；来源多寡**不得**当同义或冲突证据 |

> 题面写「名称/别名/类型/难度/来源」五因子，E-34 禁止按类型/难度/来源加权；本表保留五因子说明**权重为 0 的因子为何存在**，公式仍为 E-34 原式（D-17-03）。

| # | `name_exact` | `alias_milli` | `def_milli` | 演算 | **score** |
| --- | --- | --- | --- | --- | --- |
| C1 | 1 | 1000 | 1000 | 600 + (250 000+150 000)/1000 | **1000** |
| C2 | 0 | 1000 | 0 | 250 000/1000 | **250** |
| C3 | 0 | 500 | 500 | (125 000+75 000)/1000 | **200** |
| C4 | 0 | 0 | 1000 | 150 000/1000 | **150** |
| C5 | 1 | 500 | 0 | 600 + 125 000/1000 | **725** |
| C6 | 0 | 300 | 400 | (75 000+60 000)/1000 | **135** |
| C7 | 0 | 1000 | 1000 | 400 000/1000 | **400** |
| C8 | 0 | 333 | 0 | 83 250/1000 → 83 | **83** |

**关键结论**：`name_exact=0` 时 `score ≤ 400`，永远低于 600 → related 必须另有「跨名称通道」，否则 E-31 不可满足（D-17-09）。

### 2.4.3 分类判据与优先级

| 类 | 判据（全部成立） | `reason` | `kp_id` |
| --- | --- | --- | --- |
| `conflicting` | `marker_hits ≥1` 且（`name_exact=1` 或 `alias_milli ≥800`） | `conflict_marker_hit` | 现有 |
| `same` | `marker_hits=0` 且（`name_exact=1` 或 `score ≥900`） | `same_name_exact`/`same_score_high` | 现有 |
| `related` | `marker_hits=0` 且（**A**：`600 ≤ score <900`；或 **B**：`name_exact=0` 且（`alias_milli ≥300` 或 `def_milli ≥300`）） | `related_partial` | 现有 |
| `new` | `existing` 为空，或 `score <600` 且 A/B 均不成立 | `new_no_existing`/`new_below_threshold` | `None` |

**优先级**：`conflicting > same > related > new`；同候选命中多条时按批内>分数降序>`kp_id` 字节序取**唯一**主判定（E-35）。

**对立标记表（16 项，封闭、单点登记）**

| 组 | 标记 |
| --- | --- |
| 中文 8 | `并非` `但是` `相反` `不成立` `错误` `反例` `不支持` `有误` |
| 英文 8 | `however` `whereas` `contrary` `not always` `false` `myth` `contradicts` `on the contrary` |

`marker_hits` = 对 `K(候选定义)+" "+K(候选引用)+" "+K(现有定义)` 做**子串**匹配的命中条数，**任一侧命中即算**；只作 `conflicting` 的必要条件之一，单独不得判冲突（E-36）。

**分类样例**：S1 同名无标记→`same/same_name_exact`；S2 异名别名全同→`related`(B)；S3 `def_milli=400`→`related`(B)；S4 同名+候选引用含「但并非如此」→`conflicting`；S5 `alias_milli=800`+现有含「反例」→`conflicting`；S6 全不命中→`new`；S7 `existing=[]`→`new/new_no_existing`；S8 高 related + 低 conflicting→`conflicting`。同概念不同表述、无标记 → `same`/`related`；类型/难度/来源差异**不得**当冲突（`spurious_conflict=0`）。

### 2.4.4 批内归并与冲突（RT-05/RT-06 的算法）

**算法（`kpm_plan_digest` 可复算）**：按 `candidate_index` 升序遍历，维护「已建组」（组 = 主记录 + 并入候选）：

1. `Same`/`Related`/`Conflicting` 判定 → 直接按 §2.4.5 动作，**不进入**批内比较（与现有 Kp 的关系优先）。
2. `New` → 与各已建组主记录按下列判据比较，取**第一个命中组**（组序 = 建组顺序 = 最小 `candidate_index`）：
   - `conflicting` 通道：`marker_hits ≥1` 且（`name_exact=1` 或 `alias_milli ≥800`）→ 不并入，新建对侧 Kp + `conflicting` 边（RT-06）；
   - `same` 通道：`name_exact=1` 或 `score ≥900`；
   - **共享别名通道**：`|A_c ∩ A_group| ≥1`（别名集合含各自 canonical）。
3. 命中 `same`/共享别名 → `Merge`；否则 `Create`。

**为何需要共享别名通道**：RT-05 三条候选规范名为「增量学习/持续学习/incremental learning」，仅共享别名「增量学习」，`alias_milli ≤500`、`score ≤400`；只按 same 阈值则三条永不合并，RT-05 与 E-66 无法同时成立（D-17-06）。该通道**只在批内新建生效**，不影响「候选 vs 既有」的严格判据。

**RT-05 演算**（`existing=[]`，3 候选）

| 步 | 候选 | 与组 k-1 的关系 | 动作 | `kps_delta` | `sources` |
| --- | --- | --- | --- | --- | --- |
| 1 | A `增量学习`(k-1,s-1) | 首条 | `Create` | 1 | {s-1} |
| 2 | B `持续学习`(None,s-2) | `A_B∩A_A={增量学习}` | `Merge` | 1 | {s-1,s-2} |
| 3 | C `incremental learning`(None,s-3) | `A_C∩A_A={增量学习}` | `Merge` | 1 | {s-1,s-2,s-3} |

结果：1 个 Kp（`k-1`）、3 条 `kp_source`、`decisions` = 1 `create`+2 `merge`、`kps_delta=1`。

**RT-06 演算**（`existing=[]`，2 候选）

| 步 | 候选 | 关系 | 动作 | 结果 |
| --- | --- | --- | --- | --- |
| 1 | A `刻意练习`(k-1,s-1)，含「有效/必须」 | 首条 | `Create` | Kp `k-1` |
| 2 | B `刻意练习`(k-2,s-2)，含「但是/并非/反例」 | `name_exact=1` 且 `marker_hits≥1` | `RecordConflict` | Kp `k-2` + 1 条 `k-1→k-2` 冲突边 |

结果：`kps_delta=1`、两侧 `source_ids` 无交集、`edges` 恰 1 条 `conflicting`。

### 2.4.5 动作映射与确定性排序

| `class` | 动作 | 对工作副本的影响 | 边 |
| --- | --- | --- | --- |
| `same` | `Merge` | `sources` 并集（`source_id` 去重、`quote` 取首个非空）；`aliases` 并集（归一去重、码点升序、≤20）；`definition`/`difficulty`/`kp_type` **保留既有**；`kp_id` 不变 | 无 |
| `related` | `AttachRelated` | 不新建不合并（`kps_delta=0`）；`to_kp=candidate.kp_id`（必填，否则 V-13） | `from=existing → to=candidate`，`related`；`from==to` 时不建边 + `truncated` |
| `conflicting` | `RecordConflict` | 新建对侧 Kp（`candidate.kp_id`、`sources=[source_id]`），两侧 `sources` 不混 | `existing → candidate`，`conflicting` |
| `new`→命中组 | `Merge`（批内） | 同 `same` 规则 | 无（批内**不建** `related` 边） |
| `new`→未命中 | `Create` | 新建 Kp（`kp_id` 必填） | 无 |

**全序（E-52）**：判定按 `candidate_index` 升序；`alternatives` 按 `score` 降序、同分 `kp_id` UTF-8 字节序升序；`actions`/`decisions` 按 `seq` 升序；`kps` 按 `kp_id`、`sources` 按 `(kp_id,source_id)`、`edges` 按 `(from,to,type)` 字节序升序；**禁止**哈希序/插入序/未登记权重。

**备选语义**：`alternatives[i]` 为该候选全部 `score>0` 配对的排序截断结果（**含主判定目标**）；`existing` 空或全部 `score=0` → 空 `Vec`；超 `max_alternatives` → 截断 + `truncated`。
## 2.5 快照与撤销

### 2.5.1 快照五元（E-45）

| 字段 | 内容 | 来源 | 排序/边界 |
| --- | --- | --- | --- |
| `kps` | 动作前 `ExistingKp` 投影（不含 `decisions`） | 入参 `existing` clone | `kp_id` 升序；≤1 000 |
| `sources` | 动作前来源链接 `{kp_id, source_id, quote}` | 由 `existing.source_ids` 派生，`quote=""`（不可凭空生成原文，D-17-08） | `(kp_id,source_id)` 升序；≤5 000 |
| `edges` | 动作前边 `{from_kp,to_kp,edge_type}` | 入参 `existing_edges` clone | `(from,to,type)` 升序；≤5 000 |
| `decisions` | **恒为空** | — | 决策属「本次动作」，不属「动作前状态」 |
| `version` | `KP_MATCH_CONTRACT_VERSION` | 常量 | 恒 1 |

**不含**：候选定义/引用全文、`block_index`、模型字段、时间戳、`content_hash`（E-45）。

### 2.5.2 ID 注入与内存边界

- `snapshot_id`：**调用方注入 `u64`**，本组件回显到 `UndoHandle` 与每条 `DecisionRecord`；不生成、不读时钟、不哈希（Q-09）。
- `kp_id`：全由调用方提供（`ExistingKp.kp_id` 保留、`Create` 组用 `CandidateInput.kp_id`）；不生成 `KpId`/`SourceId`/ULID（E-57、Q-18）。
- 分配份数：`Arc<KpSnapshot>` **恰 1 份**，`ResolveResult.snapshot` 与 `UndoHandle.snapshot` 各持 1 个引用（`strong_count ≤2`），无历史快照链。
- 上限：`kps ≤1 000`/`sources ≤5 000`/`edges ≤5 000`/`decisions ≤1 000`，超限 `Err(kpm.snapshot_limit, field, limit)`（E-50）。
- 同一 `snapshot_id` 连续两次 `kp_resolve` → 各自独立快照，不关联历史链、不视为错误（spec 5.4 异常场景①）。

### 2.5.3 撤销语义（首次 / 二次 / 并发）

| 场景 | 判定 | 返回 | 数据状态 |
| --- | --- | --- | --- |
| 首次撤销 | `consumed.compare_exchange(false,true,AcqRel,Acquire)` 成功 | `Ok(UndoResult)`，三字段 = 快照逐字节 | 回退到快照（`decisions` 不恢复） |
| 二次撤销 | 交换失败 | `Err(kpm.undo_exhausted, source=Tool)` | **不变**（不重复回滚、不产生反向动作） |
| 2 线程并发 | 恰 1 个交换成功 | 1 个 `Ok` + 1 个 `Err` | 等于快照一次 |
| 句柄已 drop / 跨进程 | 类型层不可表示（句柄私有字段） | — | 只能重新 `kp_resolve` 取新句柄 |

**「快照缺失」不可表示**：`kp_undo` 的唯一入参是 `UndoHandle`，其内部必然携带 `Arc<KpSnapshot>`；不存在「有句柄无快照」的构造路径（审计点 A-08）。撤销**不重放**：只按快照内容返回，不回滚主表、不写 `decision_log`（E-58）。

## 2.6 错误与降级

### 2.6.1 `kpm.*` 8 码（封闭，`source=Tool`）

| 码 | 触发条件 | `field` | `limit` | 输入样例 |
| --- | --- | --- | --- | --- |
| `kpm.empty_candidates` | `candidates.is_empty()` | `None` | — | 空输入 |
| `kpm.invalid_option` | `max_alternatives ∉1..=20`；阈值越界或倒置；`snapshot_id=None` | 选项字段名 | 20/1000 | `0`/`21`/`same=600,related=900` |
| `kpm.invalid_value` | 类型/难度非法（测试缝）；名空/超长；别名超限；引用空/超长；`source_id` 空/超长；归一后空；`decisions` 与候选不对齐或 `kp_id` 不存在 | 字段名 | 200/4000/2000/20/100/128 | `"Fact"`/`0`/`6`/空名/201 字符 |
| `kpm.duplicate_id` | `existing.kp_id` 重复；`(kp_id,source_id)` 配对重复 | `kp_id`/`source_id` | — | 两条 `k-1` |
| `kpm.missing_kp_id` | 归并计划中 `create` 组缺 `kp_id`（含 `new`/`conflicting`/`related` 对侧） | `kp_id` | — | `kp_id=None` 且无组可并 |
| `kpm.limit_exceeded` | 候选 >200；现有 >1 000；单 Kp `source_ids >50`；合并后单 Kp `sources >50` | `candidates`/`existing`/`sources` | 200/1000/50 | 201/1 001/51 |
| `kpm.snapshot_limit` | 快照容量超限 | `kps`/`sources`/`edges`/`decisions` | 1000/5000 | 1 001 投影 / 5 001 链接 |
| `kpm.undo_exhausted` | 句柄已消费（含并发失败者） | `snapshot_id` | — | 连续两次 `kp_undo` |

**纪律**：不新增 `tool.*`；不引用 `parse.*`/`image.*`/`ingest.*`/`idx.*`/`domain.*`（E-22、6.6-2）；`detail` 全部经 `clamp_detail`（≤32 字符 + `…`），只写固定短语 + 字段名/数字，不写规范名全文/定义/引用/URL/堆栈（E-09）。

### 2.6.2 截断与降级矩阵

| # | 场景 | 行为 | 标记 |
| --- | --- | --- | --- |
| 1 | `quotes >2 000` | 字符边界截断 | `truncated=true` |
| 2 | `definition >4 000` | 比较键只取前 4 000 | `truncated=true`（不 `Err`） |
| 3 | `aliases >20` | 取归一后前 20 | `truncated=true` |
| 4 | 定义词 >64 | 取前 64（码点升序） | `truncated=true` |
| 5 | 配对备选 >`max_alternatives` | 取前 N（`kp_id` 升序） | `truncated=true` |
| 6 | 两条现有 Kp 归一规范名相同（脏数据） | 不 `Err`，按 `kp_id` 升序取第一条为主判定 | `truncated=true` |
| 7 | `related` 的 `from_kp==to_kp` | 不建自环边 | `truncated=true` |
| 8 | `existing=[]` | `Ok`，全 `new`/`new_no_existing`，`score=0` | — |
| 9 | 1 001 现有 / 201 候选 | **`Err(limit_exceeded)`**（上限拒绝，非截断） | — |
| 10 | 快照容量超限 | **`Err(snapshot_limit)`** | — |

**无 panic 面（E-05）**：所有字符处理用 `char_indices()`/`chars().count()`；切片只用「第 n 个字符起始字节」；`src/kpm/**` 内 `unwrap`/`expect`/`panic!`/`unreachable!` 命中 0；`as` 转换仅限已验证范围（`u16`←`u32` 前先钳位）。

## 2.7 测试设计

### 2.7.1 测试文件与预算（`kpm_` 符号 **30**、非 ignore **28**；`tests ≤420`）

| # | 文件 | 职责 | 预算 |
| --- | --- | --- | --- |
| T-1 | `tests/support/kpm.rs` | `cand()`/`existing()`/`opts()` 构造器、`match_digest()`/`resolve_digest()`、RT 夹具读取（`\|` 分隔行式解析） | 96 |
| T-2 | `tests/kpm.rs` | 30 个用例（匹配 14 / 解析 8 / 降级契约 4 / 确定性并发 2 / 性能 2 `#[ignore]`） | 312 |
| T-3 | `tests/support/mod.rs` | **仅追加 `pub mod kpm;` 1 行** | +1 |
| — | **合计** | | **409 ≤ 420** |

幂等与并发用 `format!("{outcome:?}")` 摘要（沿用 T-14 `D-07`，不引 `sha2`、不自写哈希）；夹具读取器只支持 `\|` 分隔与 `#` 注释（无 `serde`）。

### 2.7.2 用例分配（28 + 2 ignore）

| # | 用例 | 条款/验收 | 关键断言 |
| --- | --- | --- | --- |
| 1 | `kpm_match_args_options_reject` | E-17 / A-02 | 8 组越界/倒置 → `invalid_option` + `field` 名；`decisions_out=0` |
| 2 | `kpm_match_empty_duplicate_reject` | E-18/20 / A-02 | 空候选 → `empty_candidates`；重复 `kp_id`、重复 `(kp_id,source_id)` → `duplicate_id` |
| 3 | `kpm_match_invalid_value_reject` | E-21 / A-02 | 6 组（`"Fact"`/`"concept"`/`0`/`6`/空名/201 字符）+ 空 `source_id` → `invalid_value` |
| 4 | `kpm_match_empty_existing_all_new` | E-19 / A-04 | 3 候选 → 3 条 `new`/`new_no_existing`、`kp_id=None`、`score=0` |
| 5 | `kpm_match_compare_key_equivalence_idempotent` | E-23/27 / A-03 | 12 组等价（含 `Ｃ＋＋`/`C++`、`Türkçe`/`TÜRKÇE`）=12/12；50 样本幂等=50/50 |
| 6 | `kpm_match_alias_definition_overlap` | E-24/26 / A-03/05 | 别名集合顺序无关 3 组；`def_milli` 逐词复算 `diff=0`；不串接不子串 |
| 7 | `kpm_match_scope_isolated` | E-28 / A-03/10 | 两次调用（第二次少 1 条现有）互不影响；`static`/`OnceLock` 计数 0 |
| 8 | `kpm_match_class_same` | E-30 / A-04 | `name_exact=1`、`score ≥900`、`marker=0` 三项同时成立 |
| 9 | `kpm_match_class_related` | E-31 / A-04/05 | 别名交叉、异名 → `related`（B 通道）、`reason=related_partial` |
| 10 | `kpm_match_class_conflicting` | E-32 / A-04/07 | 同名 + 标记 → `conflicting`、`conflict_marker_hit`、`marker_hits ≥1` |
| 11 | `kpm_match_class_new_priority` | E-33/35 / A-04/05 | 无关 → `new`、`score<600`；高 related + 低 conflicting → 主判定 `conflicting` |
| 12 | `kpm_match_no_marker_no_conflict` | E-36 / A-04 | 同概念不同表述、无标记 → `same`/`related`；`spurious_conflict=0` |
| 13 | `kpm_match_score_recompute` | E-34 / A-05 | §2.4.2 表 C1–C8 逐条相等（`diff=0`）+ 同输入重算 |
| 14 | `kpm_match_alternatives_top5_ordering` | E-38/52 / A-05/10 | `len ≤5`；同分 `kp_id` 升序；3 组排序（同分不同 id / 逆序输入 / 重复执行）逐条相等 |
| 15 | `kpm_resolve_rt05_merge_three_sources` | E-39/40/41/66 / A-06 | `kps_delta=1`、`kp_id=k-1`、`sources.len()=3` 互异、`decisions` 含 1 `create`+2 `merge`、`reason` 非空 |
| 16 | `kpm_resolve_rt06_conflicting_edge` | E-43 / A-07 | `kps_delta=1`、2 个不同 `kp_id`、`edges` 恰 1 条 `conflicting`、两侧 `source_ids` 无交集 |
| 17 | `kpm_resolve_related_edge` | E-42 / A-06/07 | `kps_delta=0`、`edge_type=related`、`edges_delta=1`、`reason=related_partial` |
| 18 | `kpm_resolve_decision_log_reason` | E-41/58 / A-06/08 | `decisions.len() ≥3`、`empty_reason=0`、`seq` 0 基连续、`snapshot_id` 回显 |
| 19 | `kpm_resolve_snapshot_atomic_input_immutable` | E-45/46/56 / A-08/09/12 | 快照恰 5 字段且 `decisions` 空；第 2 候选注入失败 → `Err` 且 `partial_actions=0`；入参 `Debug` 前后一致 |
| 20 | `kpm_resolve_undo_restore` | E-47 / A-08 | 撤销后 `kps/sources/edges` 与快照逐字节相等（`restore_eq=true`） |
| 21 | `kpm_resolve_undo_twice_exhausted` | E-48 / A-08/09 | 第 1 次 `Ok`、第 2 次 `Err(undo_exhausted)`、第二次前后摘要一致 |
| 22 | `kpm_resolve_undo_concurrent_once` | E-49 / A-08/10 | 2 线程同撤 → 恰 1 `Ok`+1 `Err`、`double_rollback=0`、状态=快照 |
| 23 | `kpm_degrade_limits_truncate` | E-50/54/55 / A-09 | 5 组截断全置 `truncated`；4 组快照超限 → `snapshot_limit`；`missing_kp_id`；201/1 001/51 → `limit_exceeded` |
| 24 | `kpm_contract_fields_closed` | E-29/37/51/12 / A-12 | `class`=4、`reason`=6、`MatchDecision`=5、`ResolveAction`=5(+1)、快照=5；`unknown_*=0` |
| 25 | `kpm_error_reuse_detail_clamped` | E-22/09/53 / A-09/12 | 失败类型 `=ToolError`、`ToolName` 仍 3、`Err` 无部分结果、4 000 字符入参 → `detail ≤33` |
| 26 | `kpm_no_id_hash_persist` | E-57 / A-12/14 | 全用例 `generated_ids=0`；`Ulid`/`KpId::new`/`content_hash`/`redb`/`Kp::try_new` 命中 0 |
| 27 | `kpm_determinism_100` | E-04 / A-10 | 100 次 → `runs=100 identical=true`（match + resolve 两路） |
| 28 | `kpm_concurrency_8` | E-13 / A-10 | 8 线程×20 次与串行一致（`concurrency_identical=true`、`panic_count=0`） |
| 29 | `kpm_perf_p95_budget`（`#[ignore]`） | E-01 / A-11 | 1 000×200 → `kpm_match_p95_ms ≤25` |
| 30 | `kpm_perf_memory`（`#[ignore]`） | E-06 / A-11 | `peak_extra_mib ≤8`、`snapshots_held ≤1`、`oom=false` |
| — | 规则表单点自检（E-10 / A-03/05） | **并入 #5/#13 的模块内断言**（不新增用例符号）：`rules` 项数 = 49 ≤64，一次读全，无站点/夹具名 |

> 计数口径：`--list | grep -c '^kpm_'` = **30**（含 2 `#[ignore]`），非 ignore **28 ≥ 24**（E-59/63）。`tl_` 仍 33、`tlk_` 仍 29。

### 2.7.3 夹具（`fixtures/kp/rt05`、`rt06`，实现期人工冻结、只读）

每个目录 1 个 `case.txt`，行式格式（`#` 注释、`[existing]`/`[candidates]` 段、字段用 `|` 分隔）：
`label|canonical|aliases(逗号分隔)|type|difficulty|definition|source_id|kp_id`。

| 夹具 | 内容 | 期望 |
| --- | --- | --- |
| `rt05/case.txt` | `[existing]` 空；A `增量学习`/空别名/`k-1`/`s-1`；B `持续学习`/别名`增量学习`/`None`/`s-2`；C `incremental learning`/别名`增量学习`/`None`/`s-3` | 1 Kp（`k-1`）、3 `sources`、1 `create`+2 `merge` |
| `rt06/case.txt` | `[existing]` 空；A `刻意练习`/`k-1`/`s-1`，定义含「有效/必须」；B `刻意练习`/`k-2`/`s-2`，定义含「但是/并非/反例」 | 2 Kp、1 条 `conflicting`、来源不混 |

**冻结节律**：夹具为实现期一次性人工交付物，测试只读；`git status --short fixtures/` 在测试前后一致；不得由被测实现生成、不得为凑断言改夹具/阈值（E-62、RT-05/06 判定纪律）。

### 2.7.4 RT 断言映射与证据口径

| RT 口径 | 断言 | 用例 |
| --- | --- | --- |
| RT-05「合并为 1 个 kp」 | `stats.kps_delta=1` 且目标 `kp_id` 唯一 | #15 |
| RT-05「保留 3 条 kp_source」 | `sources.len()=3`、`source_id` 互异、`quote` 非空 | #15 |
| RT-05「批内合并」 | `actions` 含 1 `create`+2 `merge` | #15 |
| RT-05「decision_log 有理由」 | `decisions ≥3`、每条 `reason` ∈ 6 值 | #15/#18 |
| RT-06「不合并」 | `kps_delta=1`、两侧 `kp_id` 不同、`source_ids` 无交集 | #16 |
| RT-06「edge.type=conflicting」 | `edges` 恰 1 条 `conflicting` 连接两侧 | #16 |
| 快照/撤销 | 撤销还原逐字节相等；二次 `Err`；并发 1 次生效 | #19–#22 |
| 确定性 / 并发 | `runs=100 identical=true`；8 线程一致、`panic=0` | #27/#28 |
| **未验证** | F4「冲突识别召回 ≥70%」与 G2 口径：本切片无金标、无模型 → 报告写「未验证」，**不得**用夹具结果冒充召回率（E-65） | — |

**验收命令**：`cargo test -p sc-tools kpm_`；`cargo test -p sc-tools --release kpm_perf_ -- --ignored --nocapture`；`cargo fmt --all -- --check`；`cargo clippy -p sc-tools --all-targets -- -D warnings`；`python3 -B scripts/verify_deps.py`；`python3 -B scripts/check_repo_hygiene.py`。

## 2.8 边界、门禁与回滚

### 2.8.1 与相邻任务的边界

| 相邻 | 交界 | 本任务承诺 | 本任务不做 |
| --- | --- | --- | --- |
| T-15 `kp_extract` | `KpCandidate`、`kp_normalize` | 只读 8 字段；**调用** `kp_normalize`（唯一比较键） | 不改候选结构、不重算类型/难度、不做同文档合并、不改归一实现 |
| T-16 `sc-index` | 召回能力 | 不用；匹配域=入参（Q-03） | 不建索引/不分词/不引 `jieba`/不要求 `SearchResult`（E-25） |
| `sc-core` | `KpType`/`Difficulty`/上限/`Kp` | 只读常量与类型校验；本地逻辑视图对齐 `kp_source`/`edge`/`decision_log` 语义 | 不新增/改 `sc-core` 类型、不构造 `Kp`/`Source`、不调 `Kp::try_new`、不生成 ID/hash |
| T-14 | `ToolError` | 原样复用 | 不新增 `ToolName` 变体、不改 `ToolResult`/`invoke` |
| T-08 / T-20 | 落库与注册 | 只返回 `DecisionRecord`/快照（内存） | 不写 `decision_log` 表、不持久化、不注册工具、不调模型 |

**本地类型与 `sc-core` 的漂移边界**：`KpSourceLink`/`EdgeDraft`/`DecisionRecord` 为**工具侧逻辑视图**，字段名与 `architecture` §4.3 三表语义对齐但不共用类型；`sc-core` 后续若定义同名类型，本组件需以显式 `From` 投影（新增可选字段升主版本），不得静默改名（R-6）。

### 2.8.2 门禁（零改动）

| 项 | 结论 | 取证 |
| --- | --- | --- |
| `sc-tools` 骨架期状态 | **已移出**（`checked=6` 不变） | `check_repo_hygiene.py:17`；新增 `src/kpm/**` 不触发 15 行约束 |
| `crates/sc-tools/Cargo.toml` | **零 diff** | 内部 5 边、外部 0、无新 feature |
| `Cargo.lock` | **零 diff** | 无新增包 |
| `scripts/scverify/contracts.py` | **零 diff** | 无新依赖/新 crate/新边 |
| `scripts/check_repo_hygiene.py` | **零 diff** | `passed=8 failed=0 checked=6 violations=0` |
| `docs/specs/**`（除本文件）/`docs/*.md` | **零 diff** | 不改上游规格与 todo |
| `fixtures/**` | 仅新增 `fixtures/kp/{rt05,rt06}/case.txt`（人工冻结） | 测试前后 `git status --short fixtures/` 一致 |
| 允许改动 | `src/lib.rs`(+2)、`src/kpm/**`(新增)、`tests/kpm.rs`、`tests/support/kpm.rs`、`tests/support/mod.rs`(+1)、本文件 | — |

### 2.8.3 回滚清单

| 层 | 回滚动作 | 校验 |
| --- | --- | --- |
| 代码 | 删除 `crates/sc-tools/src/kpm/`；`git restore crates/sc-tools/src/lib.rs`（回 18 行） | `wc -l src/lib.rs` = 18；`grep -c "pub mod kpm" = 0` |
| 测试 | 删除 `tests/kpm.rs`、`tests/support/kpm.rs`；`git restore tests/support/mod.rs` | `--list \| grep -c '^kpm_'` = 0；`tl_`=33、`tlk_`=29 |
| 夹具 | 删除 `fixtures/kp/`（仅本任务新增） | `git status --short fixtures/` 空；`fixtures/web/`、`fixtures/docs/` 未动 |
| 门禁/依赖 | 无需回滚（`Cargo.toml`/`Cargo.lock`/`contracts.py`/`check_repo_hygiene.py` 均零改） | `verify_deps` 指纹不变；`checked=6` |
| 文档 | 删除本 `design.md`；`docs/todo.md` 第 72 行保持「未开始 0%」 | `git status --short docs/` 仅剩规格目录 |

## 2.9 风险登记（8 项）

| # | 风险 | 触发 | 影响 | 缓解 |
| --- | --- | --- | --- | --- |
| R-1 | **分类阈值漂移** | 900/600 被改；A/B 双通道被合并成单一分数门槛 | 大量 `new` 或大量误 `related`；E-31 与 RT-05 同时失效 | 阈值只在 `rules` 单点登记；`kpm_match_score_recompute` 8 组 + `kpm_match_class_related`/`kpm_match_class_new_priority` 双向锁；改阈值须升主版本并回写 spec |
| R-2 | **批内合并误判** | 共享别名通道把「仅少数别名相同」的不同概念并成 1 个 Kp | 用户数据被错并（架构 §8 首要风险） | 通道仅在 `existing` 外的新建批生效；冲突通道优先；`kpm_resolve_rt06` 反向锁；UI 强制确认 + 可撤销（T-25 承接） |
| R-3 | **快照泄漏** | 快照 `Arc` 被多处 clone、或按候选复制全量 | 内存超 8 MiB；`snapshots_held>1` | 快照仅 1 份 `Arc`、`strong_count ≤2`；不 clone 候选全量；`kpm_perf_memory` 断言 |
| R-4 | **undo 重放** | 调用方反复提交同一句柄或并发提交 | 重复回滚、状态倒退 | `AtomicBool::compare_exchange` 单次生效；二次 `Err`；`concurrency_once` + `undo_twice` 双用例 |
| R-5 | **conflicting 与 related 混淆** | 「但是」等高频词误命中；标记表被扩表 | 同概念被判冲突、`spurious_conflict>0`；召回率虚高 | 标记表封闭 16 项、只作必要条件；强同概念前置（`name_exact=1` 或 `alias_milli ≥800`）；无标记不判冲突；召回写「未验证」 |
| R-6 | **本地类型与 sc-core 漂移** | `sc-core` 后续定义 `KpSource`/`Edge`/`DecisionLog` | 两套字段语义分叉，落库错位 | 字段名与 §4.3 三表对齐；后续接入以显式 `From` 投影 + 升主版本；本任务不声称等价 |
| R-7 | **预算超额** | 规则表/校验分支/夹具解析膨胀（T-15 先例 `src 621>450`） | `KPM-A-13` 未通过、T-17 无法标 100% | 预算表逐文件设上限（合计 src 490 / tests 409）；只在本文件内压缩；超支如实判未通过 |
| R-8 | **空/脏数据击穿** | 空现有 + 大量同概念候选；归一规范名重复；纯标点名 | 判定错位、panic、统计错 | 空现有走全 `new` 快路；同名脏数据按 `kp_id` 升序取首 + `truncated`；归一后空 → `invalid_value`；变异用例 `panic_count=0` |

## 2.10 偏差与待确认项

| # | 偏差 | 事实 | 本设计处理 | 需确认 |
| --- | --- | --- | --- | --- |
| D-17-01 | `KPM-G-04`「归一第三套」 | `kp_normalize` 已 `pub` 且 `lib.rs` 已导出 | **直接复用**，不建 `kpm/normalize.rs`；保留 12 组等价 + 50 幂等回归锁 | 否（已消解） |
| D-17-02 | spec §6.1 写 `definition` 必填 | T-15 交付为 `Option<String>` | `None` → 空词集、`def_milli=0`；不报错 | 否 |
| D-17-03 | 题面「名称/别名/类型/难度/来源」五因子 | E-34 禁止按类型/难度/来源加权 | 五因子入表但权重 0；公式仍为 E-34 原式 | 否 |
| D-17-04 | spec §6.4 未列 `decisions` | E-58 要求返回 `DecisionRecord` | `ResolveResult` 增第 4 字段 `decisions`（快照侧仍恒空） | 否 |
| D-17-05 | E-20「同一候选内 `source_id` 重复」 | `CandidateInput` 只有单个 `source_id`，字面不可重复 | 解释为 `(kp_id, source_id)` 配对唯一；`missing_kp_id` 延后到归并计划后 | 否 |
| D-17-06 | E-66「与 same 相同的比较键与阈值」 | RT-05 三名不同、仅共享别名，按 same 阈值永不合并 | 批内增加「共享别名」通道（仅批内新建生效） | 否（否则 RT-05 不可达） |
| D-17-07 | spec §1.2 I-2 只列 `ExistingKp` | §6.5-3 要求快照含动作前边 | `kp_resolve` 增只读入参 `existing_edges`（缺省 `&[]`） | 否 |
| D-17-08 | §6.5-2 `sources.quote` | `ExistingKp` 无 `quote`，快照不得凭空造原文 | 派生链接的 `quote` 置空串 | 否 |
| D-17-09 | E-31 `score∈[600,900)` | E-34 公式下 `name_exact=0` 时 `score ≤400` | related 增 B 通道（`alias/def ≥300`），`score` 仍输出公式值 | 否 |
| D-17-10 | E-43/E-66 未写批内冲突 | RT-06 `existing` 为空，冲突只能发生在批内 | 批内复用同一分类器，`conflicting` 优先于合并 | 否 |

**需确认项：0**（KPM-Q-01…18 全采信推荐 A；以上 10 项均为实测事实倒推的落地口径，已在 §0.3 登记，不改变需求语义与验收条款）。