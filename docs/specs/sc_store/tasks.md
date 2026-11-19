# 编码任务清单 · sc-store 存储访问首个切片（T-08）

> 版本 **v1.0** ｜ 日期 **2026-11-19** ｜ 状态：**待用户确认** ｜ 任务 **9 个主任务 / 60 个子任务**
> 上游需求：`docs/specs/sc_store/spec.md` v1.0（`wc -l` **848** / 文本行 **849**（末行无换行）/ **74,293 B** / sha256 `5a10b4f6efe9781b4e60103b18710e3bc99c54e3d5ae73e12dfa02aefa33fe64`；`SC2-E-01…56` / `SC2-A1…A14` / `Q-1…Q-12` / `C-1…C-10`）
> 上游方案：`docs/specs/sc_store/design.md` v1.0（`wc -l` **1616** / 文本行 **1617** / **118,390 B** / sha256 `a0b1f3c510f8eea8689a7f2ac7d013defb1bfc6886cca191c300e02236503b39`）
> 上游基线（本轮**只读**）：`docs/specs/workspace_skeleton/{spec,design,tasks}.md` v1.2 · `docs/specs/sc_core_domain/{spec,design,tasks,report}.md`
> 用户裁决（**10 项全部按推荐，无遗留裁决**）：Q-1=A（引入 `redb` 并建立外部依赖白名单）、Q-2（只定义行信封与查询语义）、Q-5（云表为真相源）、U-01（redb 版本在任务 1 第一步实测钉住）、U-02（采用余额头表）、U-03（读写复核幂等）、U-04（门面 `pub(crate)`）、U-05（缺软删列则客户端过滤 + 强制 `limit`）、U-06（`fnv1a64` 替代 `sha256` 字面）、U-07（补偿 + batch intent）、U-08（命中更新 LRU）、U-09（缓存目录配置注入）；其余 Q-3/Q-4/Q-6…Q-12 按 `spec.md` 附录 B 默认口径。
> 编号规则：主任务递增（1→9），子任务 `主.子`，**只有两层**；一个子任务只改一处关注点，可单独验收、可单独回滚。
> 本清单**不新增、不改写**任何 `SC2-E-*`、`SC2-A*`、`Q-*`、`C-*`、`U-*`、`D-*`、T-06 的 `A1–A12`/`S-01…S-10`、T-07 的 `SC-E-*`/`SC-A*`。

---

## 0. 基线、执行口径与写入边界

### 0.1 起始事实（2026-11-19 实测，命令原文 + 真实输出 + 退出码）

| # | 命令 | 实测输出（摘要） | 退出码 |
| --- | --- | --- | --- |
| G-1 | `find crates -name '*.rs' \| wc -l` | `23` | 0 |
| G-2 | `wc -l crates/sc-store/src/lib.rs` | `3` | 0 |
| G-3 | `python3 -B -c` 解析 `Cargo.lock` | `lock_packages=9 externals=[]` | 0 |
| G-4 | `grep -rn redb Cargo.toml Cargo.lock crates/sc-store/Cargo.toml` | 命中 **0** | 1 |
| G-5 | `python3 -B scripts/verify_deps.py` | `SUMMARY passed=9 failed=0 exit=0`；`packages=9 external=0`；`CONTRACT_SHA256=1a813c76…5dcdc9` | **0** |
| G-6 | `python3 -B scripts/check_repo_hygiene.py` | `SUMMARY passed=8 failed=0 exit=0`；`files=57`；`I-1 rust_sources=23`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`；`check_skeleton_size → entries=9 checked=8 violations=0` | **0** |
| G-7 | `python3 -B scripts/check_ci_contract.py` | `SUMMARY passed=7 failed=0 exit=0`；`verify_tasks=6 violations=0` | **0** |
| G-8 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 31 tests` / `OK` | **0** |
| G-9 | `command -v just cargo-nextest cargo-deny` | **无输出**（三者均未安装） | 1 |
| G-10 | `wc -l scripts/tests/test_verify_deps.py` | `80`（现有 5 个用例：`test_m01_*`…`test_m04_*`、`test_m16_*`） | 0 |
| G-11 | `wc -l crates/sc-store/Cargo.toml` | 依赖仅 `sc-core`、`sc-gateway`；**无** `[dev-dependencies]` | 0 |
| G-12 | `grep -n 'T-06\|T-07\|T-08' docs/todo.md` | T-06 `[■■■■■■■■□□] 75%`；T-07 `[■■■■■■■■■□] 93%`；T-08 `[□□□□□□□□□□] 0%` | 0 |
| G-13 | `.github/workflows/ci.yml:47` | `cargo-deny@0.21.0`；`git log -1` = `6466c7d ci: upgrade cargo-deny to 0.21.0 …` | 0 |

**两条不可含糊的口径（本清单全文遵守）**：

1. **本机 `cargo test` 全族不可执行**——链接阶段因 `/dev/null` 权限失败，`exit 101`（T-07 `report.md` §0.3 已取证）。因此任何"需要运行测试二进制"的判据**一律标记为"仅 CI"**，本机最多给 `cargo check --all-targets` / `cargo clippy --all-targets` 的编译级证据。**不得**用 `cargo check` 冒充测试通过。
2. **CI 第 7 步结果未确认**——`cargo-deny` 已由 `0.16.3` 升级到 `0.21.0` 并推送（`6466c7d`），但本轮**未取得** Actions 结论。报告只能写"未取得结果"，**不得**推测绿或红。

### 0.2 执行口径标记

| 标记 | 含义 | 判定方式 |
| --- | --- | --- |
| `[本机]` | 当前环境可直接跑出真实退出码 | `cargo check/tree/metadata/clippy/fmt`、`python3 -B` 脚本、`grep/sh` 静态扫描 |
| `[仅 CI]` | 必须链接或运行测试二进制 / 需要本机缺失工具 | `cargo test*`、`cargo nextest`、`cargo deny check`、`just <task>` |
| `[手工]` | 人工核对后留痕，不可自动化 | 公共 API 符号清单、`///` 文档副作用说明、端口可见性 |

> `[仅 CI]` 项在本机必须写"**未验证**"，并附"补齐命令"；`[手工]` 项必须写核对人与核对结论。三者不得互相顶替（`spec.md` §5.5.3-4、§5.5.4-1/-2）。

### 0.3 本清单的写入边界

| 对象 | 本清单**产出阶段**（写 `tasks.md`） | 本清单**任务执行阶段** |
| --- | --- | --- |
| `docs/specs/sc_store/{spec,design}.md` | 不改 | **任何任务都不得改**（硬约束） |
| `docs/specs/workspace_skeleton/**`、`docs/specs/sc_core_domain/**` | 不改 | **任何任务都不得改**；仅任务 2.5 输出"补丁提案文本"到 T-08 报告，不落盘 |
| `.codeartsdoer/specs/{workspace_skeleton,sc_core_domain}/**` | 不改 | 不改 |
| 根 `Cargo.toml`（members / workspace.dependencies） | 不改 | **任何任务都不得改**（`EXPECTED_MEMBER_COUNT=9`） |
| `crates/sc-store/Cargo.toml` + `Cargo.lock` | 不改 | **仅任务 2.4** 可改（新增 `redb` 一行；`Cargo.lock` 由 cargo 重算） |
| `crates/**` 其余源码 | 不改（`.rs` 仍 23） | 任务 3–7 新建 17 个 `.rs`、修改 `lib.rs` |
| `docs/specs/sc_store/report.md` | **不创建** | 任务 9.1 创建 |
| `docs/todo.md` | 不改 | **仅任务 9.3** 可改 T-08 一行 |

**产出阶段自检命令（本清单落盘后必须仍成立）**：

```bash
find crates -name '*.rs' | wc -l                      # → 23
wc -l crates/sc-store/src/lib.rs                      # → 3
python3 -B -c 'import tomllib,pathlib;d=tomllib.loads(pathlib.Path("Cargo.lock").read_text());print(len(d["package"]))'  # → 9
shasum -a 256 docs/specs/workspace_skeleton/spec.md   # → 49815440…7aea4d8
shasum -a 256 docs/specs/sc_core_domain/spec.md       # → 3b1ba971…ac03603
shasum -a 256 docs/specs/sc_store/spec.md             # → 5a10b4f6…33fe64
shasum -a 256 docs/specs/sc_store/design.md           # → a0b1f3c5…6503b39
```

### 0.4 待确认项（执行期必须回填或裁决，不得静默）

| 编号 | 项 | 现状 | 处理任务 |
| --- | --- | --- | --- |
| **P-1** | T-06 `AC-05` 的**定位偏差** | `workspace_skeleton/spec.md:554` 的 A5 是 `just verify-deps → 实际依赖边 ⊆ 允许矩阵 → 差集为空 + 退出码 0`，判定对象是 `check_edge_set`；`external=0` 属于第 9 条 `check_external_deps`，**不是** A5 的判定式。design §2.4.2 的补丁 1 `old` 文本（"骨架期不引入第三方依赖：`Cargo.lock` 的外部包计数必须为 0"）在现行 `workspace_skeleton/spec.md` 中**不存在**（现行 §5.2.1-7 是"外部依赖最小化"，无 `external=0` 字面）；补丁 2 的 `old`（表格行为「A5 / 外部依赖为 0 / external=0 / 包名清单」）**也不存在** | 任务 2.5 按 2.5.1 的三方案处理（默认方案 A，不改 T-06 文件），并在 T-08 报告登记该偏差 |
| **P-2** | `redb` 版本、传递依赖数、许可证 | **未实测**（G-9 无 registry 元数据；F-10） | 任务 1.1–1.3 实测回填；未实测前一律写"未实测" |
| **P-3** | 7 项 `SC2-A` 仅 CI 可判 | 本机 `cargo test` exit 101 | 任务 7、8.2 标记；报告 §9.2 登记 |
| **P-4** | CI 第 7 步 `cargo-deny 0.21.0` 结果 | 未取得 | 任务 2.6、8.2、9.2 记"未取得结果" |
| **P-5** | `SC2-A8` 字面要求 `sha256` | 采用 `fnv1a64`（U-06） | 任务 7.6 报告写 `fnv1a64=`，**不得**写 `sha256=` |
| **P-6** | `CacheConfig.dir` 默认值 | 由配置注入（U-09），默认具体路径未定 | 任务 5.1 以 `StoreConfig::default()` 占位，报告中登记为"可配置项，非规格常量" |
| **P-7** | 云端唯一约束 / 事务 / 软删列是否存在 | Q-2 未定义（U-03/U-05/U-07） | 任务 4.6/4.8/4.9/6.3 按"尽力去重 + 补偿 + 客户端过滤"落地，报告登记最坏窗口 |
| **P-8** | 余额头仅单账户常量行 | G-5（design §2.9） | 任务 6.2 落地；多账户留后续切片 |

---

### 0.5 任务总览

**总览-1 分组、计数与文件映射**

| 组 | 主任务 | 子任务数 | 覆盖文件 | 一句话目标 |
| --- | --- | --- | --- | --- |
| A 依赖实测与钉版本 | 1 | 4 | 0（仅临时目录） | 得到 `redb=X.Y.Z` / `transitive=K` / `license=SPDX` 三项事实 |
| B 外部依赖白名单与 T-06 AC-05 口径 | 2 | 6 | 改 3（`contracts.py`、`verify_deps.py`、`test_verify_deps.py`）+ 改 2（store 清单、lock） | 把"零外部依赖"升级为"白名单双向差集"，且门禁全程绿 |
| C 模块骨架 | 3 | 10 | 14 新建 + 1 修改（`lib.rs`） | 15 行入口 + 14 个模块文件就位，`cargo check` 绿 |
| D 云表 CRUD 行信封 | 4 | 10 | 8 个 src 文件 | 信封 / 编解码 / 查询 / 端口 / 幂等 / 乐观锁 / 软删 / 批量补偿 |
| E redb 缓存 | 5 | 7 | 3 个 cache 文件 | 6 张表、四段键、TTL/LRU、失效墓碑、降级、`local_durable` |
| F 积分账本 | 6 | 8 | 3 个 ledger 文件 | 十字段、余额头 CAS、扣减协议、冲正、对账、待补记 |
| G 测试 | 7 | 6 | 3 个 tests 文件 + 各文件内联 | **92 个 `#[test]`**（**4 个 `#[ignore]`**），零 dev 依赖 |
| H 跨规格校验 | 8 | 5 | 改 1（`ci.yml`） | 四道门禁 + `SC2-A1…A14` 取证 + 隔离核对 + 回滚演练 |
| I 报告 | 9 | 4 | 1 新建（`report.md`） | 四项 redb 证据 + 14 项验收 + 缺口清单 |
| **合计** | **9** | **60** | **17 新建 `.rs` + 1 修改 `lib.rs` + 5 处配置/脚本/CI** | — |

**文件数核对**：`src/**` 新增 14 + 修改 1（`lib.rs`）；`tests/**` 新增 3；合计 `.rs` 新增 17。`.rs` 总数 **23 + 17 = 40** —— 该数字是**设计预测**（design §2.1.3 末段），实测后必须回填，不得当证据（V-8）。

**代码规模上限（design §2.1.3，评审粒度约束，非规格条款）**：`lib.rs` ≤15（恰好 15、零余量）；`error.rs` ≤460、`registry.rs` ≤300、`envelope.rs` ≤380、`codec.rs` ≤400、`query.rs` ≤320、`crud.rs` ≤620、`crud/port.rs` ≤240、`cache/mod.rs` ≤460、`cache/backend.rs` ≤420、`cache/policy.rs` ≤240、`ledger/mod.rs` ≤520、`ledger/model.rs` ≤340、`ledger/pending.rs` ≤300、`error/redact.rs` ≤140、`tests/public_contract.rs` ≤320、`tests/determinism.rs` ≤260、`tests/perf_budget.rs` ≤260。超限应拆子模块，**不得**把 `lib.rs` 写成 16 行。

**总览-2 关键依赖链（含 `redb` 落地的顺序硬约束）**

```
1 ─► 2.1 ─► 2.2 ─► 2.3 ─► 2.4 ─► 2.5 ─► 2.6
                            │
                            └─► 3.1 ─► 3.2 … 3.9 ─► 3.10 ─► 4 ─► 5 ─► 6 ─► 7 ─► 8 ─► 9
```

**顺序硬约束（design §2.4.3 + R-9，违反即产生"红窗口"）**：

| 步 | 必须在此顺序 | 若颠倒的后果 |
| --- | --- | --- |
| ① 实测依赖（任务 1） | 最先，**只读** | 无法钉版本；估算传递依赖数直接违反 `SC2-E-33` |
| ② 空白名单（2.1） | 在 2.2 之前 | `check_external_deps` 改判定后无常量可引用 |
| ③ 换判定（2.2） | 在 2.3、2.4 之前 | 先加依赖则 `verify-deps` 立刻红 |
| ④ 补 mutation（2.3） | 在 2.4 之前 | 新判定裸奔，M-17/M-18 缺失 |
| ⑤ 再加依赖（2.4） | 最后 | — |

> **同一 PR 原则**：2.1–2.4 必须在**同一个 PR** 内完成，任一中间提交时刻的门禁都必须是绿的。无法拆分时采用"单提交 + PR 描述贴 `unlisted=0 stale=0` 证据"。
> **禁止估算**：`K`（`redb` 传递依赖数）未实测前，文档、注释、报告一律写"未实测"，**不得**写"约 N 个""估计 2–3 个"。
> **任务 3 与 2.4 的关系**：`cache/backend.rs` 会 `use redb`，故任务 3 整体**在 2.4 之后**；`3.10` 的门禁要求 2.x 已全绿。

**总览-3 通用探针（在仓库根执行，后文直接引用名称）**

| 探针 | 命令 | 期望 |
| --- | --- | --- |
| `DEPS` | `python3 -B scripts/verify_deps.py` | `SUMMARY passed=9 failed=0 exit=0` + `CONTRACT_SHA256=1a813c76…5dcdc9` |
| `HYGIENE` | `python3 -B scripts/check_repo_hygiene.py` | `SUMMARY passed=8 failed=0 exit=0` + `I-1 rust_sources=<N>` |
| `CIC` | `python3 -B scripts/check_ci_contract.py` | `SUMMARY passed=7 failed=0 exit=0` |
| `UNIT` | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran <N> tests` + `OK` |
| `CHECK` | `cargo check -p sc-store --all-targets` | 退出码 0 |
| `CLIPPY` | `cargo clippy -p sc-store --all-targets -- -D warnings` | 退出码 0 |
| `FMT` | `cargo fmt --all -- --check` | 退出码 0 |
| `RSCOUNT` | `find crates -name '*.rs' \| wc -l` | 实现前 `23`；实现后按实测登记 |
| `LIBLINE` | `wc -l crates/sc-store/src/lib.rs` | `15`（实现后）；`3`（回滚后） |
| `SHAPE` | `python3 -B -c` 解析 `crates/sc-store/Cargo.toml` | `deps=[('redb','=X.Y.Z'),('sc-core',…),('sc-gateway',…)]` |
| `TREESTORE` | `cargo tree -p sc-store --edges normal --prefix none \| sort -u` | 含 `sc-core`、`sc-gateway`、`redb` + 逐条登记的传递依赖 |

---


## 1. 实测 `redb` 并钉住版本（U-01 / `SC2-E-33`）

**目标**：把"引入哪个版本、带多少传递依赖、什么许可证"从**未知**变成**实测事实**，且**不修改仓库任何文件**。
**组内依赖**：1.1 → 1.2 → 1.3 → 1.4。**组外前置**：无。
**组级验收**：留痕给出 `redb=<X.Y.Z>`、`transitive=<K>`、`external=<K+1>`、`msrv<=1.85`、`license=<SPDX>` 五项；探测前后 `Cargo.toml`/`Cargo.lock` 的 sha256 **不变**。
**禁止**：本组任何子任务都不得执行 `cargo add`（会写清单）；只能 `--dry-run` 或在**临时目录**内操作。

### 1.1 确认包索引可达并取候选版本
- [ ] 记录 `redb` 候选版本清单，判定"可实测 / 离线不可测"
  - **目标**：得到"候选版本存在"这一事实，或明确"离线不可测"。
  - **文件**：无（只读探测）。
  - **验收 `[本机]`**：`cargo search redb --limit 5` → 首行形如 `redb = "X.Y.Z"`，退出码 0；若退出码非 0，记 `redb=未实测`，**不得**填任何版本号。
  - **条款**：`SC2-E-33`；design §2.4.3 步 1、§0.1 F-10。
  - **回滚**：无（无写入）。

### 1.2 `cargo add --dry-run` 取解析结果与 MSRV
- [ ] 在 `sc-store` 上下文执行 dry-run，读取待加版本与 `rust-version`
  - **目标**：确认将加入的**确切版本**，并确认其 MSRV ≤ 1.85（`rust-toolchain.toml` 锁定 1.85.0，R-7）。
  - **文件**：无（`--dry-run` 不落盘）。
  - **验收 `[本机]`**：`cargo add redb --dry-run -p sc-store` → 输出含 `Adding redb vX.Y.Z`；随后 `shasum -a 256 crates/sc-store/Cargo.toml Cargo.lock` 与执行前**逐字节相同**（探测无副作用）。MSRV **不在本步读取**（`--dry-run` 不生成 metadata），由 1.3 的 `meta.json` 取 `redb.rust_version`，必须 `<= 1.85`。
  - **条款**：`SC2-E-33`；design §2.4.3 步 1；R-7。
  - **回滚**：无；若 dry-run 已写文件（异常），立即 `git checkout -- crates/sc-store/Cargo.toml Cargo.lock` 并记失败。

### 1.3 在临时目录实测传递依赖数与许可证
- [ ] 用一次性临时 crate 做完整解析，统计 `transitive=K` 与 `external=K+1`
  - **目标**：用**真实解析**（不是估算）得到传递依赖条数与许可证清单。
  - **文件**：无（全部在 `$TMPDIR` 的一次性子目录内；用完删除）。
  - **验收 `[本机]`**：
    ```bash
    tmp=$(mktemp -d) && cd "$tmp" && cargo new probe --lib >/dev/null
    # 在 probe/Cargo.toml 写入 redb = "=X.Y.Z"，然后：
    cargo metadata --format-version 1 > meta.json
    python3 -B -c 'import json;m=json.load(open("meta.json"));ps=[p["name"] for p in m["packages"]];print("redb=",[p["version"] for p in m["packages"] if p["name"]=="redb"],"transitive=",len(ps)-2,"external=",len(ps)-1)'
    ```
    → 打印 `redb= ['X.Y.Z'] transitive= K external= K+1`；`cargo tree -p probe --edges normal` 的包名集合可与 `K` 逐条对照。许可证：从 `meta.json` 的 `license` 字段取，必须 ⊆ `deny.toml` 的 `allow` 列表（MIT/Apache-2.0/Apache-2.0 WITH LLVM-exception/BSD-2/BSD-3/ISC/Unicode-3.0/Zlib）。
  - **条款**：`SC2-E-33`（"传递依赖数量必须实测，不得估算"）；design §2.4.1 四项证据、§2.4.3 步 1。
  - **回滚**：`rm -rf "$tmp"`；仓库零变更（用 `git status --short` 证明）。

### 1.4 形成钉版本决议单（写入 T-08 报告的任务 9.1 输入）
- [ ] 产出一行可复核的登记证据，供 2.1/2.4 使用
  - **目标**：把 1.1–1.3 的三项事实固化为**唯一取值来源**，后续任务只能引用、不得另行估算。
  - **文件**：无（决议单内容进任务 9.1 的 `report.md` 草稿区）。
  - **验收 `[手工]`**：留痕含且仅含五项：`redb=X.Y.Z`、`transitive=K`、`external=K+1`、`msrv=<x.y>`、`license=<SPDX>`；任一项缺失即判本任务未完成。
  - **条款**：`SC2-E-33`；design §2.4.1（4 项证据）、U-01。
  - **回滚**：无。

---

## 2. 外部依赖白名单机制与 T-06 `AC-05` 口径修订（`SC2-E-32/33`、`SC2-A5`）

**目标**：把 `check_external_deps` 的判定从"`external == 0`"升级为"**未登记为 0 且白名单未出现为 0**"，并让门禁在引入 `redb` 前后**始终为绿**。
**组内依赖**：2.1 → 2.2 → 2.3 → 2.4 → 2.5 → 2.6（严格串行，见总览-2）。**组外前置**：任务 1。
**组级验收**：`DEPS` 输出 `packages=<9+K+1> external=<K+1> whitelisted=<K+1> unlisted=0 stale=0`；`UNIT` → `Ran 33 tests OK`；`SHAPE` 含 `redb='=X.Y.Z'`；`CIC` 7/7 保持绿。
**唯一被修改的检查**：`check_external_deps`。其余 8 条断言的**判定语义、函数名、条数**一律不动。

### 2.1 `contracts.py` 新增白名单常量（**先留空**）
- [ ] 在 `scripts/scverify/contracts.py` 增加 `ExternalDependency`（`NamedTuple`：`name/version/license/owner_task/kind`）与 `EXTERNAL_DEPENDENCY_WHITELIST = ()`
  - **目标**：先建立**空的**数据载体，使 2.2 的判定有对象可引用，而当时的 `external` 仍为 0。
  - **文件**：`scripts/scverify/contracts.py`（只加数据，不加判定）。
  - **验收 `[本机]`**：`python3 -B -c 'import sys;sys.path.insert(0,"scripts");from scverify import contracts as c;print(len(c.EXTERNAL_DEPENDENCY_WHITELIST), c.ExternalDependency._fields)'` → `0 ('name', 'version', 'license', 'owner_task', 'kind')`；`DEPS` 仍 `external=0`。
  - **条款**：`SC2-E-33`；design §2.4.1 常量块、§2.4.3 步 2；`check_script_stdlib_only`（只用标准库）。
  - **回滚**：删除该常量与 `NamedTuple`（`git checkout -- scripts/scverify/contracts.py`）。

### 2.2 `verify_deps.py` 把 `check_external_deps` 改为双向差集
- [ ] 改写判定为 `unlisted == 0 且 stale == 0`，证据行追加 `whitelisted/unlisted/stale`
  - **目标**：语义升级但**函数名与 9 条断言计数不变**；证据行向后兼容。
  - **文件**：`scripts/verify_deps.py`（仅 `check_external_deps` 函数体 + 该条断言的报告文案）。
  - **验收 `[本机]`**：`DEPS` → `SUMMARY passed=9 failed=0 exit=0`，且第 9 行含 `packages=9 external=0 whitelisted=0 unlisted=0 stale=0`；`CONTRACT_SHA256` 仍 `1a813c76…5dcdc9`。
  - **验收 `[本机]`（一次性手工负向，不留改动）**：临时把白名单塞一条不存在的包 → `[FAIL]` 且消息含 `白名单条目未出现 <name>`、`stale=1`；随即还原。
  - **条款**：`SC2-E-33`、`SC2-A5`、`SC2-A13`；design §2.4.1 新判定表、§2.4.3 步 3。
  - **边界**：不改 `check_edge_set`（边集）、不改 `EXPECTED_MEMBER_COUNT`/`EXPECTED_ALLOWED_EDGE_COUNT`/`FROZEN_CONTRACT_SHA256`。
  - **回滚**：还原为 `ok = not external`（`git checkout -- scripts/verify_deps.py`）。

### 2.3 补 M-17 / M-18 两条 mutation
- [ ] 在 `scripts/tests/test_verify_deps.py` 新增两条用例，命名 `test_m17_*` / `test_m18_*`
  - **目标**：让"新判定"具备负向证明——未登记外部包必红、白名单条目不出现必红。
  - **文件**：`scripts/tests/test_verify_deps.py`（现有 80 行 / 5 用例）。
  - **验收 `[本机]`**：`UNIT` → `Ran 33 tests` / `OK`；`python3 -B -m unittest discover -s scripts/tests -t scripts -k test_m17` → `OK`（断言消息含 `unlisted=1`）；`-k test_m18` → `OK`（含 `stale=1`）。
  - **条款**：`SC2-E-33`；design §2.4.3 步 4（M-17/M-18）。
  - **边界**：每条用例只允许**目标检查**变红；若同时触发其他断言，视为断言边界不清，必须修正。
  - **回滚**：删除两条用例（`UNIT` 回到 `Ran 31`）。

### 2.4 加 `redb` 依赖并回填白名单（**唯一允许改清单的任务**）
- [ ] 在 `crates/sc-store/Cargo.toml` 的 `[dependencies]` 加 `redb = "=X.Y.Z"`；在 `contracts.py` 回填 direct 1 条 + transitive `K` 条
  - **目标**：依赖落地，且门禁同刻为绿（消除"红窗口"）。
  - **文件**：`crates/sc-store/Cargo.toml`、`Cargo.lock`（cargo 自动重算）、`scripts/scverify/contracts.py`。
  - **验收 `[本机]`**：`SHAPE` → 含 `('redb', '=X.Y.Z')`；`DEPS` → `external=<K+1> whitelisted=<K+1> unlisted=0 stale=0` 且 `passed=9 failed=0`；`TREESTORE` 的包名集合与白名单**逐条相等**；`python3 -B -c` 解析 `Cargo.lock` → `lock_packages=<9+K+1>`；`HYGIENE` → `I-1 rust_sources=23`（此步未加 `.rs`）。
  - **验收 `[仅 CI]`**：第 7 步 `just check`（内含 `cargo deny check`）与第 8 步 `just test` 的结论——本机记"未验证"。
  - **条款**：`SC2-E-32`（已裁决引入，转为登记义务）、`SC2-E-33`；`SC2-A4`、`SC2-A5`；design §2.4.3 步 5、§2.7.1。
  - **边界**：版本必须 `=` 精确钉住（`deny.toml` 的 `wildcards = "deny"` 禁止 `*`/`^`/`~`）；必须是 `[dependencies]` 常规依赖，**不得**写成 `[dev-dependencies]`（`check_dev_edges` 必须保持 `dev_edges=0`）；根 `Cargo.toml` 不动。
  - **回滚**：删 `redb` 行；`EXTERNAL_DEPENDENCY_WHITELIST` 归 `()`；`Cargo.lock` 用 `git checkout -- Cargo.lock` 复原（或 `cargo update` 重解析）；复跑 `DEPS` 应回到 `external=0`。

### 2.5 T-06 `AC-05` 口径修订：影响面与证据可比性（**只提案，不改 T-06 文件**）

**2.5.0 事实与偏差（必须先读）**

1. **T-06 的 A5 判定对象是"依赖边"，不是"外部依赖"**：`workspace_skeleton/spec.md:554` 原文为 `| A5 | just verify-deps | 实际依赖边 ⊆ 允许矩阵 | 差集为空 + 退出码 0 |`，对应 `check_edge_set`（`allowed=21 actual=21 missing=0 unexpected=0`）。
2. **`external=0` 的载体是第 9 条断言**：`check_external_deps` 的证据行是 `packages=9 external=0`，它是 `passed=9 failed=0` 的**组成部分**，不是 A5 的判定式。
3. **design §2.4.2 的两条补丁 `old` 文本与现状不匹配**（P-1）：
   - 补丁 1 的 `old` 写"骨架期不引入第三方依赖：`Cargo.lock` 的外部包计数必须为 0"；现行 `§5.2.1-7` 是"**外部依赖最小化**：骨架期不得引入网络客户端、异步运行时、GUI 框架的实际能力依赖……任何新增须先问"。
   - 补丁 2 的 `old` 写 `| A5 | 外部依赖为 0 | external=0 | 包名清单 |`；现行 A5 是边矩阵行（见上）。
   - **结论**：不能按 `old` 文本精确匹配直接套用；必须先裁决落法。

**2.5.1 三种落法（默认 A）**

| 方案 | 做法 | 改动范围 | 风险 |
| --- | --- | --- | --- |
| **A（默认，推荐）** | **不改 T-06 任何文件**。在 T-08 报告中把口径拆成 `AC-05a`（依赖边双向差集，语义不变）与 `AC-05b`（外部依赖白名单双向差集，语义新增），并声明"`check_external_deps` 由 `external==0` 升级为 `unlisted==0 && stale==0`" | 仅 T-08 `report.md` | 与 T-06 原文的"A5 只有一行"存在表述差异，需在报告中显式解释 |
| B | 改 `workspace_skeleton/spec.md` 的 `§5.2.1-7` 与 `§5.6.2 A5` 两处文本 | T-06 规格文件 | 该文件 sha256 必变（现 `49815440…7aea4d8`），T-06 落盘基线与 T-08 隔离核对基线**同时失效**；须由 T-06 规格负责人执行并同步 T-06 报告 |
| C | 在 `§5.6.2` 追加 `A5b` 行，保留 A5 原样 | T-06 规格文件 | 同上，但 A5 语义不受影响；T-06 验收分母需说明"不计入 A1–A12" |

> **本清单采用方案 A**。若用户在 2.5 执行时点选择 B/C，必须先由 T-06 侧完成修订、重算 sha256、更新 T-06 报告，T-08 才能引用新基线；**T-08 不越权修改 T-06 文件**。

**2.5.2 影响面（5 条，逐条可核对）**

| # | 影响 | 证据/机制 |
| --- | --- | --- |
| IMP-1 | **`external` 从 `0` 变为 `K+1`** | 任何把 `external=0` 当字面期望的证据行（T-06/T-07 报告、旧 `SUMMARY`）**不再适用于 T-08 时点** |
| IMP-2 | **`passed/failed` 条数与断言名不变**（仍 9 条、仍叫 `check_external_deps`） | `DEPS` 输出行数不变 → T-06 的 `passed=9` 与 T-08 的 `passed=9` 可直接比 |
| IMP-3 | **`CONTRACT_SHA256` 不变**（仍 `1a813c76…5dcdc9`） | 该指纹只对 `workspace_skeleton/spec.md` §5.2 表格块取 sha256；方案 A 不改该文件 → 指纹必须原样 |
| IMP-4 | **`check_dev_edges` 不受影响**（必须仍 `dev_edges=0 build_edges=0`） | `redb` 必须在 `[dependencies]`；若误写 `[dev-dependencies]`，此断言直接红——这是"零 dev 依赖"的结构守卫 |
| IMP-5 | **`check_leaf_purity` / `check_edge_set` / `check_no_cycle` 不受影响** | `redb` 是非 `sc-*` 外部包，不进 `normal_edges` 与 rank 推导（design §1.2.1） |

**2.5.3 保持 T-06/T-07 证据可比的 3 条机制**

1. **字段向后兼容**：新证据行**保留** `packages=`、`external=` 两个既有字段，只在尾部追加 `whitelisted=`、`unlisted=`、`stale=`。任何按旧字段做人工核对的记录仍可读。
2. **三时点并列表（报告强制格式）**：

   | 时点 | 提交 | packages | external | whitelisted | unlisted | stale | passed/failed |
   | --- | --- | --- | --- | --- | --- | --- | --- |
   | T-06 | 2026-11-16 | 9 | 0 | —（机制未引入） | — | — | 9 / 0 |
   | T-07 | 2026-11-19 | 9 | 0 | —（机制未引入） | — | — | 9 / 0 |
   | T-08 | 本次实测 | 9+K+1 | K+1 | K+1 | 0 | 0 | 9 / 0 |

   `—` 表示"该时点机制不存在"，**不得**回填为 0（否则构成口径造伪）。
3. **不可改写历史**：T-06/T-07 的报告与 `SUMMARY` 输出**一律不改**；T-08 报告只**并列**新时点。T-06 的 `I-1 rust_sources=9` 基线、T-07 的 `23` 与 T-08 的实测值三行并列（`spec.md` §5.5.4-3、C-5）。

- [ ] 在 T-08 报告草稿中落 `AC-05a` / `AC-05b` 双行口径 + 三时点并列表
  - **目标**：让"引入 `redb` 后 `external>0`"成为**已解释的跨规格后果**，而不是缺陷。
  - **文件**：无（内容进任务 9.1 的 `report.md`；本子任务不改 T-06/T-07 文件）。
  - **验收 `[本机]`**：`shasum -a 256 docs/specs/workspace_skeleton/spec.md` = `49815440…7aea4d8`（证明未改）；`grep -c 'whitelisted=' scripts/verify_deps.py` ≥1；报告草稿中三时点表与上表逐格一致。
  - **验收 `[手工]`**：评审确认"AC-05a 的边集语义未被改写"。
  - **条款**：`SC2-E-33`、`SC2-A5`、`SC2-A13`；design §2.4.1/§2.4.2/§2.4.3；`spec.md` C-1、§5.5.1 口径说明 1。
  - **回滚**：仅文档留痕，无代码回滚；若采纳方案 B/C，按 T-06 变更流程整体回滚。

### 2.6 `cargo deny check` 与许可证确认
- [ ] 在依赖落地后核对许可证与公告面
  - **目标**：确认 `redb` 及其传递依赖的许可证 ⊆ `deny.toml` 的 `allow`，且无阻断性公告。
  - **文件**：无（只读）。若需改 `deny.toml` 的 `allow` 列表，**必须先提修订申请**（本任务默认不改）。
  - **验收 `[仅 CI]`**：CI 第 7 步 `just check` 中 `cargo deny check` 退出 0；证据为步骤日志。
  - **验收 `[本机]`**：`command -v cargo-deny` → 无输出 → 记"**未验证**（工具未安装）"，附补齐命令 `cargo install cargo-deny --version 0.21.0`。
  - **条款**：`SC2-E-33`；design §2.4.3 步 6、§2.9 V-4；`deny.toml` 现状。
  - **回滚**：无写入；若 `deny.toml` 被误改，`git checkout -- deny.toml`。

---

## 3. 模块骨架（`SC2-E-07`、R-4、`SC2-E-10`）

**目标**：先把 15 行入口与 14 个模块文件**结构**立起来，`cargo check` 绿；此阶段**不实现行为**，只声明类型、常量与 `///` 文档。
**组内依赖**：3.1 → 3.2 → 3.3 → 3.4 → 3.5 → 3.6 → 3.7 → 3.8 → 3.9 → 3.10。**组外前置**：任务 2（2.4 已加 `redb`）。
**组级验收**：`CHECK` 退出 0；`LIBLINE` = 15；`HYGIENE` `entries=9 checked=8 violations=0`；`RSCOUNT` = 23+14 = 37（本组新增 14 个源文件，`lib.rs` 为修改不计数，`tests/` 未建）。
**口径说明（重要）**：本组**不以 `CLIPPY` 为门禁**——骨架期必然出现 `dead_code` 告警，`-D warnings` 会红。`CLIPPY` 从任务 4.10 起恢复为门禁。这一"临时放宽"必须写进任务 3.10 的验收备注，**不得**在报告中省略。

### 3.1 `lib.rs`：15 行入口（零余量）
- [ ] 改写 `crates/sc-store/src/lib.rs` 为"3 行三要素 + 1 空行 + 2 行 crate 属性 + 1 空行 + 8 行 `pub mod`"
  - **目标**：入口恰好 15 行、零业务关键字、无 `pub use`。
  - **文件**：`crates/sc-store/src/lib.rs`（现 3 行，**前 3 行原文保留**）。
  - **验收 `[本机]`**：`LIBLINE` → `15`；`python3 -B -c 'import re,pathlib;t=pathlib.Path("crates/sc-store/src/lib.rs").read_text();print(len(re.findall(r"(?m)^(use |struct |enum |impl |trait |const |static |pub use)",t)))'` → `0`；`HYGIENE` → `check_skeleton_size :: entries=9 checked=8 violations=0`。
  - **条款**：`SC2-E-07`；design §2.1.3（15 行布局）、§1.2.2（R-4）；`spec.md` C-2 / Q-11。
  - **边界**：恰好 15 行 = 上限（`line_count > 15` 才触发）；若需第 9 个顶层模块，只能合并 `codec`→`envelope` 或 `query`→`registry`，**不得**写 16 行、**不得**删三要素注释。
  - **回滚**：还原为 3 行 `//!` 注释（`git checkout -- crates/sc-store/src/lib.rs`）。

### 3.2 `error.rs` + `error/redact.rs`：错误模型骨架
- [ ] 新建 `error.rs`（`StoreError` 25 变体占位、`code()`、`is_retryable()`、`request_id()`）与子模块 `error/redact.rs`（`truncate_for_log` / `redact`）
  - **目标**：错误类型与截断原语就位，供 4–6 全部模块引用。
  - **文件**：`crates/sc-store/src/error.rs`（≤460）、`crates/sc-store/src/error/redact.rs`（≤140）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -c 'store\.' crates/sc-store/src/error.rs` ≥25（25 个码）；每个 `pub` 项有 `///`（`CLIPPY` 在 4.10 才门禁，此处用 `grep -c '///'` 计数 > 变体数）。
  - **条款**：`SC2-E-05`、`SC2-E-51`；design §2.1.4.6、§2.1.4.7。
  - **边界**：手写 `Display`/`Error`（不引 `thiserror`，C-3）；`#[non_exhaustive]`；`Domain` 变体**透传** `inner.code()`。
  - **回滚**：删除 2 文件 + `lib.rs` 去掉 `pub mod error;`（回到 14 行，仍 ≤15）。

### 3.3 `registry.rs`：表/字段/投影登记与常量
- [ ] 新建 `registry.rs`：`TableId`（17 变体）、`FieldId`（仅信封字段）、`ProjectionId`、`CACHE_WHITELIST`、6 个上限常量
  - **目标**：全 crate **唯一**出现表标识字面量的地方。
  - **文件**：`crates/sc-store/src/registry.rs`（≤300）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`python3 -B -c` 统计 `pub const` = **7**（`DEFAULT_LIMIT`/`MAX_LIMIT`/`MAX_OFFSET_SPAN`/`CACHE_CAP_PER_PROJECTION`/`CACHE_TTL_MS`/`SUPPORTED_SCHEMA_MAX`/`CURRENT_CACHE_FORMAT`）。
  - **条款**：`SC2-E-11`、`SC2-E-13`、`SC2-E-23`；design §2.1.2 规则 5、§2.2.2.1。
  - **边界**：`FieldId` **不得**包含业务列（Q-2）；`CACHE_WHITELIST` 只含 `model_capability`、`render_recent` 两类。
  - **回滚**：删除文件 + 去掉 `pub mod registry;`。

### 3.4 `envelope.rs`：行信封与 schema 判定
- [ ] 新建 `envelope.rs`：`RowKey`、`IdempotencyKey`、`SchemaVersion`、`EnvelopeMeta`、`RowView`、`RowEnvelope`、`ShapeRule`
  - **目标**：信封六字段（`row_key`/`version`/`schema_version`/`updated_at_ms`/`deleted_at_ms`/`payload`）+ 存储形态检查入口。
  - **文件**：`crates/sc-store/src/envelope.rs`（≤380）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -c 'deleted_at_ms' crates/sc-store/src/envelope.rs` ≥1；`grep -c 'RowView' …` ≥2（`ExcludeDeleted`/`IncludeDeleted`）。
  - **条款**：`SC2-E-20`、`SC2-E-21`、`SC2-E-55`、`SC2-E-56`、`SC2-E-49`；design §2.1.4.1 信封表、§2.2.2.2。
  - **边界**：不定义任何业务列；`schema_version` 上限 `SUPPORTED_SCHEMA_MAX=1`。
  - **回滚**：删除文件 + 去掉 `pub mod envelope;`。

### 3.5 `codec.rs`：零依赖编解码 + `fnv1a64` + 密封载荷 trait
- [ ] 新建 `codec.rs`：`StorePayload`（sealed，仅 6 个实现）、`encode`/`decode`、`fnv1a64`
  - **目标**：编译期封闭载荷类型（`SC2-E-10`），字节布局 `魔数(4B)+格式版本(1B)+字段数(2B)+[字段号(2B)+长度(4B)+字节]×n`。
  - **文件**：`crates/sc-store/src/codec.rs`（≤400）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -c 'fnv1a64' …` ≥1；`python3 -B -c` 统计 `impl StorePayload for` = 6。
  - **条款**：`SC2-E-10`、`SC2-E-21`、`SC2-E-03`；design §2.1.4.1 编解码表、U-06。
  - **边界**：不引 `serde`（Q-3）、不引 `sha2`（U-06）；`StorePayload` 定义在**私有子模块**，外部无法实现。
  - **回滚**：删除文件 + 去掉 `pub mod codec;`。

### 3.6 `query.rs`：条件/分页/排序/游标
- [ ] 新建 `query.rs`：`Query`、`ValidatedQuery`、`Page`、`Cursor`、`OrderKey`
  - **目标**：把"无界查询""上限""跨度""未知字段"四类拒绝**收敛到 `validate()` 单点**。
  - **文件**：`crates/sc-store/src/query.rs`（≤320）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -c 'pub fn validate' …` = 1。
  - **条款**：`SC2-E-12`、`SC2-E-13`、`SC2-E-19`；design §2.1.4.2 查询校验表、§2.2.2.2。
  - **边界**：`Cursor` 文档必须写明"**不携带版本，不保证跨页快照一致性**"；默认排序 `row_key` 升序。
  - **回滚**：删除文件 + 去掉 `pub mod query;`。

### 3.7 `crud.rs` + `crud/port.rs`：门面与内部端口
- [ ] 新建 `crud.rs`（`Store`、`InsertSpec`、`UpdateSpec`、`DeleteSpec`、`BatchSpec`、`WriteOutcome`、`BatchOutcome`）与 `crud/port.rs`（`CloudPort`、`SessionPort`、`CloudRequest/Response/Error`，`pub(crate)`）
  - **目标**：`crud` 是**唯一**调用 `CloudPort` 的模块；端口**不出现在任何 `pub` 签名**里。
  - **文件**：`crates/sc-store/src/crud.rs`（≤620）、`crates/sc-store/src/crud/port.rs`（≤240，`pub(crate) mod port;` 写在 `crud.rs`）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -c 'pub(crate)' crates/sc-store/src/crud/port.rs` ≥5；`grep -rn 'CloudPort' crates/sc-store/src --include=*.rs` 的命中**只出现在** `crud.rs`/`crud/port.rs`。
  - **验收 `[手工]`**：`Store` 的 `pub fn` 签名中无 `CloudPort`/`SessionPort`/`CloudRequest`（`SC2-E-53`）。
  - **条款**：`SC2-E-09`、`SC2-E-52`、`SC2-E-53`、`SC2-E-54`；design §2.1.2 规则 2/3、§2.2.2.3、§2.2.2.6、U-04。
  - **边界**：`Store::new` 为 `pub(crate)`；端口 trait 方法各只有 1 处调用点（不重试）。
  - **回滚**：删除 2 文件 + 去掉 `pub mod crud;`。

### 3.8 `cache/{mod,backend,policy}.rs`：缓存三件套骨架
- [ ] 新建 `cache/mod.rs`（`Cache`、`CacheKey`、`CacheConfig`、`CacheHit`、`CacheOutcome`）、`cache/backend.rs`（`CacheDb` + 6 张表常量，**唯一** `use redb`）、`cache/policy.rs`（`Policy`、`DegradeReason`）
  - **目标**：把"换后端只改一个文件"变成**结构事实**（`backend.rs` 独占 `redb`）。
  - **文件**：`cache/mod.rs`（≤460）、`cache/backend.rs`（≤420，`pub(crate)`）、`cache/policy.rs`（≤240，`pub(crate)`）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -rc 'redb' crates/sc-store/src --include=*.rs` 中**只有** `cache/backend.rs` 命中 >0；`grep -c 'cache_meta\|cache_payload\|cache_lru\|cache_seq\|cache_state\|local_durable' cache/backend.rs` ≥6。
  - **条款**：`SC2-E-04`、`SC2-E-08`、`SC2-E-23`、`SC2-E-24`；design §2.1.2 规则 4、§2.1.4.3 六表布局。
  - **边界**：`CacheConfig.dir` 必须由调用方注入，**默认不指向仓库目录**（U-09 / R-3）。
  - **回滚**：删除 3 文件 + 去掉 `pub mod cache;`。

### 3.9 `ledger/{mod,model,pending}.rs`：账本三件套骨架
- [ ] 新建 `ledger/mod.rs`（`Ledger`、`DebitRequest`、`ReversalRequest`、`RunSummary`、`ReconcileReport`、`DebitOutcome`）、`ledger/model.rs`（`LedgerEntry` 十字段、`LedgerDirection`、`CreditAmount`、`LedgerId`、`RunId`、`Step`）、`ledger/pending.rs`（`PendingQueue`、`PendingId`、`PendingRecord`，`pub(crate)`）
  - **目标**：账本类型就位；**公共 API 中不存在任何 update/delete 账本符号**。
  - **文件**：`ledger/mod.rs`（≤520）、`ledger/model.rs`（≤340）、`ledger/pending.rs`（≤300）。
  - **验收 `[本机]`**：`CHECK` 退出 0；`grep -rniE 'fn (update|delete|remove)_ledger' crates/sc-store/src` → 0；`grep -c 'amount\|direction\|balance_after\|idempotency_key\|occurred_at_ms\|reason' ledger/model.rs` ≥6。
  - **条款**：`SC2-E-35`、`SC2-E-36`、`SC2-E-48`；design §2.1.4.4、§2.2.2.5。
  - **边界**：`CreditAmount(u64)` —— 浮点在**类型层**不存在；`pending.rs` 仅用 `backend.rs` 的表常量与事务包装，不直接 `use redb`。
  - **回滚**：删除 3 文件 + 去掉 `pub mod ledger;`。

### 3.10 骨架期门禁复核（并显式声明 `CLIPPY` 暂缓）
- [ ] 复跑结构类门禁，记录本阶段允许的临时放宽
  - **目标**：证明"结构就位且未破坏存量门禁"。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`CHECK` → 0；`LIBLINE` → 15；`HYGIENE` → `passed=8 failed=0`、`checked=8 violations=0`、`I-1 rust_sources=37`；`DEPS` → `passed=9 failed=0`（`external=K+1 unlisted=0 stale=0`）；`FMT` → 0。
  - **验收备注（必须写入报告）**：`CLIPPY` 在本阶段**不作为门禁**（`dead_code` 预期）；从 4.10 起恢复 `-D warnings`。
  - **条款**：`SC2-E-07`；design §2.1.3、§2.6.3（本机可跑 7 项）。
  - **回滚**：删除全部新增模块 + `lib.rs` 回 3 行 → `RSCOUNT` 回 23、`I-1` 回 23。

---

## 4. 云表 CRUD 行信封（`SC2-E-09…-22`、`-48…-56`）

**目标**：把"行信封 + 单次云调用 + 幂等 + 乐观锁 + 批量补偿"落到可验收的单一出口。
**组内依赖**：4.1 → 4.2 → 4.3 → 4.4 → 4.5 → 4.6 → 4.7 → 4.8 → 4.9 → 4.10。**组外前置**：任务 3。
**组级验收**：`CHECK` + `CLIPPY` 退出 0；`grep -rnE 'db\.(select|insert|update|delete)' crates/sc-store/src` 命中 >0，而 `crates/{sc-tools,sc-agent,sc-cli}/src` 命中 = 0；`grep -rnE 'KpType|difficulty|CycleDetected|DuplicateSiblingTitle' crates/sc-store/src` = 0。

### 4.1 `error.rs` 完整化：25 变体 + 码表冻结
- [ ] 实现全部 25 个变体的 `code()`/`is_retryable()`/`request_id()`/手写 `Display`/`std::error::Error`
  - **目标**：错误码稳定、命名空间与 `domain.*` 不相交。
  - **文件**：`crates/sc-store/src/error.rs`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`python3 -B -c` 统计 `store.` 前缀常量 24 个（`Domain` 透传），全部 `code()` 以 `store.` 或内层 `domain.` 开头；`grep -c 'is_retryable' error.rs` ≥2。
  - **条款**：`SC2-E-05`、`SC2-E-50`、`SC2-E-51`、`SC2-E-54`；design §2.1.4.6 变体表。
  - **边界**：`Display` **单行**、用户内容经 `redact` 截断 ≤32 字符 + `…`；`#[non_exhaustive]`。
  - **回滚**：`git checkout` 该文件（回到 3.2 骨架态）。

### 4.2 `registry.rs` 完整化：登记表与白名单断言
- [ ] 补齐 17 个 `TableId`、`FieldId` 信封字段映射、`ProjectionId`、`CACHE_WHITELIST`、`TryFrom<&str>`
  - **目标**：表名字面量只在本文件出现；未知表 → `UnknownTable`。
  - **文件**：`crates/sc-store/src/registry.rs`。
  - **验收 `[本机]`**：`grep -rnE '"(kp|node|edge|source|credit_ledger|credit_balance|model_capability|render_recent)"' crates/sc-store/src --include=*.rs | grep -v registry.rs` → 命中 **0**；`CACHE_WHITELIST` 恰 2 个 `TableId`（`model_capability`、`render_recent`）。
  - **条款**：`SC2-E-11`、`SC2-E-13`、`SC2-E-23`；design §2.1.2 规则 5、§2.1.4.3 白名单。
  - **边界**：`credit_ledger`/`credit_balance`/`decision_log` **不得**进白名单。
  - **回滚**：`git checkout` 该文件。

### 4.3 `envelope.rs` 完整化：形态检查 + schema 判定 + 软删视图
- [ ] 实现 `RowEnvelope::decode`/`check_shape`、`SchemaVersion` 判定、`RowView` 两种视图
  - **目标**：六类形态检查（非空/长度/ID 文本/schema/金额整数/引用长度不查）与两种视图。
  - **文件**：`crates/sc-store/src/envelope.rs`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'SUPPORTED_SCHEMA_MAX' envelope.rs` ≥1；`grep -c 'ExcludeDeleted\|IncludeDeleted' envelope.rs` = 2。
  - **条款**：`SC2-E-20`、`SC2-E-21`、`SC2-E-49`、`SC2-E-55`、`SC2-E-56`；design §2.1.4.1 信封表、§2.1.4.7 形态检查清单、U-05。
  - **边界**：**不判**枚举取值/难度/引用长度/树结构/同级标题唯一（`SC2-E-49`）；缺 schema → `CorruptRow`，过高 → `UnsupportedSchema{found,supported}`。
  - **回滚**：`git checkout` 该文件。

### 4.4 `codec.rs` 完整化：编解码往返与失败语义
- [ ] 实现 6 个实体的编码/解码、长度溢出拒绝、截断输入拒绝、`fnv1a64` 稳定性
  - **目标**：解码失败返回 `CorruptRow{table,row_id,domain_code:"store.codec"}`，**不 panic、不返回部分字段**。
  - **文件**：`crates/sc-store/src/codec.rs`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'store.codec' codec.rs` ≥1；`grep -c '64 \* 1024\|65536' codec.rs` ≥1（64 KiB 上限）。
  - **条款**：`SC2-E-10`、`SC2-E-21`；design §2.1.4.1 编解码表、Q-3。
  - **边界**：字段序**由登记表固定**，不按名称查找；解码后**一律**交 `sc-core` 的 `try_new`/`parse` 重新校验。
  - **回滚**：`git checkout` 该文件。

### 4.5 `crud/port.rs` + 错误映射 + 会话判定
- [ ] 实现 `CloudPort`/`SessionPort` 的四类前缀映射、`request_id` 保留、空会话短路
  - **目标**：`NotAuthenticated` 时**下游调用次数 0**；四类云错误分别映射到 `NotAuthenticated`/`BadRequest`/`QuotaExhausted`/`Upstream`。
  - **文件**：`crates/sc-store/src/crud/port.rs`、`crates/sc-store/src/crud.rs`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'auth_\|request_\|quota_\|internal_' crud.rs` ≥4；`grep -rnE 'db\.(select|insert|update|delete)' crates/sc-store/src | wc -l` >0。
  - **条款**：`SC2-E-18`、`SC2-E-52`、`SC2-E-54`；design §2.2.2.6、§2.5、`spec.md` §5.1.3-1。
  - **边界**：每个端口调用**只出现一次**（禁止 loop/退避/熔断）；`retryable` 只标注不消费。
  - **回滚**：`git checkout` 两个文件。

### 4.6 `insert`：读写复核幂等（U-03）
- [ ] 实现"幂等查询 → 未命中提交 → **复核** → 返回首次行"三段式
  - **目标**：同键 100 次插入 → 行数 1、`duplicate=true`（第 2–100 次）、`row_version` 与首次一致。
  - **文件**：`crates/sc-store/src/crud.rs`。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store test_insert_idempotent_100 -- --nocapture` → `ok`，打印 `rows=1 runs=100`。
  - **验收 `[本机]`**：`CHECK` + `CLIPPY` → 0；`grep -c 'limit 2\|limit: 2' crud.rs` ≥1（幂等查询取 2 条以识别重复）。
  - **条款**：`SC2-E-03`、`SC2-E-14`；design §2.1.4.2 幂等矩阵、U-03。
  - **边界**：命中 2 条时取 `(updated_at_ms, row_key)` 最小者 + `duplicate=true` + `ledger_dup_key_detected` 日志；**最坏窗口**（并发同键双写）须登记。
  - **回滚**：`git checkout` 该文件。

### 4.7 `update`：乐观锁与影响行数 0 的区分
- [ ] 实现 `expected_version` 必填、条件含 `version == expected`、影响行数 0 时补查区分 `NotFound`/`VersionConflict`
  - **目标**：成功后 `version = expected + 1`；影响行数 >1 记 `dirty_batch` 并返回 `Upstream{retryable:false}`。
  - **文件**：`crates/sc-store/src/crud.rs`。
  - **验收 `[仅 CI]`**：`test_update_expected_version` / `test_update_conflict` / `test_update_not_found` 全 `ok`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'expected_version' crud.rs` ≥3。
  - **条款**：`SC2-E-15`、`SC2-E-16`；design §2.1.4.2 乐观锁表。
  - **边界**：`expected_version` **不给默认值**（类型上必填）；**不得**返回 `Ok(0)`。
  - **回滚**：`git checkout` 该文件。

### 4.8 `soft_delete` 与两种视图（U-05）
- [ ] 实现只写 `deleted_at_ms` 的软删除入口，无硬删除符号
  - **目标**：删除后默认视图 → `NotFound`；`IncludeDeleted` 视图可见且带标记。
  - **文件**：`crates/sc-store/src/crud.rs`、`envelope.rs`。
  - **验收 `[仅 CI]`**：`test_soft_delete_no_hard_api` / `test_soft_delete_views` 全 `ok`。
  - **验收 `[本机]`**：`grep -rniE 'fn (hard_)?delete' crates/sc-store/src` → 只有 `soft_delete`（命中 1）；`grep -c 'deleted_at_ms' crud.rs` ≥1。
  - **条款**：`SC2-E-20`；design §2.1.4.2 软删除、U-05。
  - **边界**：若云端**无**删除标记列（P-7），默认视图退化为"**客户端过滤 + 强制 `limit` + 游标续页**"，并在 `///` 与日志中写明；证据形式改为"过滤后集合"。
  - **回滚**：`git checkout` 两个文件。

### 4.9 `write_batch`：批次意图 + 逆序补偿 + 启动恢复（U-07）
- [ ] 实现阶段 0–4（形态检查 → before 快照 → 落 `batch:<id>` 意图 → 逐行提交 → 逆序补偿）
  - **目标**：全成功或全不生效；失败返回 `BatchFailed{failed_index, cause}`，`failed_index` **0 基**，`SC2-A9` 期望 `49`。
  - **文件**：`crates/sc-store/src/crud.rs`、`cache/backend.rs`（`local_durable` 表）。
  - **验收 `[仅 CI]`**：`test_batch_fail_index_49` / `test_batch_compensation` / `test_batch_intent_recovery` 全 `ok`，打印 `batch_rollback=100/100`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'failed_index' crud.rs` ≥2；`grep -c 'batch:' crud.rs` ≥1。
  - **条款**：`SC2-E-17`；design §2.1.4.2 批量原子性状态机、U-07。
  - **边界**：补偿只覆盖"已成功提交的行"；补偿失败**保留意图** + `dirty_batch=true`；100 行的 before 快照是云调用，**不计入**性能预算。
  - **回滚**：`git checkout` 两个文件。

### 4.10 写后失效接线与 `CLIPPY` 门禁恢复
- [ ] 在写路径末尾调用 `cache.invalidate_row`；失败写墓碑 + `cache_invalidate_failed`，**不回滚**已提交写
  - **目标**：顺序固定为"云表提交 → 缓存失效"；失效失败只标记。
  - **文件**：`crates/sc-store/src/crud.rs`、`cache/mod.rs`。
  - **验收 `[仅 CI]`**：`test_write_then_invalidate_order` / `test_invalidate_failure_tombstone` 全 `ok`。
  - **验收 `[本机]`**：`CLIPPY` → 0（本子任务起 `-D warnings` 重新成为门禁）；`FMT` → 0。
  - **条款**：`SC2-E-22`、`SC2-E-29`；design §2.1.4.1 写路径状态机、§2.1.4.3 墓碑。
  - **边界**：**不得**先改缓存再写云表；**不得**因失效失败回滚云写。
  - **回滚**：`git checkout` 两个文件；`CLIPPY` 恢复暂缓口径（并记录）。

---

## 5. `redb` 缓存（`SC2-E-04`、`-08`、`-23…-31`）

**目标**：把"可重建加速层"落到 6 张表的显式布局与三种失败姿态（命中/LRU、损坏重建、降级直连）。
**组内依赖**：5.1 → 5.2 → 5.3 → 5.4 → 5.5 → 5.6 → 5.7。**组外前置**：任务 4（回源依赖 `crud`）。
**组级验收**：`[仅 CI]` 10 个缓存用例 + 4 个 backend 用例全 `ok`；`[本机]` `grep -c 'redb' crates/sc-store/src` 只在 `cache/backend.rs` 命中。

### 5.1 `cache/backend.rs`：6 张表 + 打开/重建/格式重置/单选锁
- [ ] 定义 `cache_meta`/`cache_payload`/`cache_lru`/`cache_seq`/`cache_state`/`local_durable`，实现 open/create/drop-rebuild
  - **目标**：版本不符整份重建（不做就地迁移）；第二进程 → `CacheLocked{path}`。
  - **文件**：`crates/sc-store/src/cache/backend.rs`。
  - **验收 `[仅 CI]`**：`test_truncated_db_rebuilt` / `test_format_version_reset` / `test_second_process_locked` 全 `ok`。
  - **验收 `[本机]`**：`CLIPPY` → 0；`grep -c 'Durability::None\|Durability::Immediate' backend.rs` ≥2。
  - **条款**：`SC2-E-04`、`SC2-E-08`、`SC2-E-27`、`SC2-E-31`；design §2.1.4.3 表布局、D-13（单选锁）、U-09。
  - **边界**：**同一 DB 文件两种耐久等级**——缓存表 `Durability::None`、`local_durable` `Durability::Immediate`，必须写进模块文档；`dir` 由注入，不默认仓库路径。
  - **回滚**：`git checkout` 该文件；删除本地缓存目录（`CacheConfig.dir` 指向处）。

### 5.2 `CacheKey`：四段式 + 白名单
- [ ] 实现 `format_version:table:row_key:projection`，缺段/超长/非法分隔符构造期拒绝
  - **目标**：四段缺一 → `InvalidCacheKey{segment}`；非白名单 → `CacheNotAllowed{table,projection}`。
  - **文件**：`crates/sc-store/src/cache/mod.rs`。
  - **验收 `[仅 CI]`**：`test_three_segment_key_rejected` / `test_cache_not_allowed` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'InvalidCacheKey\|CacheNotAllowed' cache/mod.rs` ≥2。
  - **条款**：`SC2-E-23`、`SC2-E-24`；design §2.1.4.3 键与白名单、`spec.md` §6.3-1。
  - **边界**：总长 ≤256；`row_key` 不含 `:`（编码时替换或拒绝）。
  - **回滚**：`git checkout` 该文件。

### 5.3 读路径：三重校验 + 命中更新 LRU（U-08）
- [ ] 实现"meta 一次 get → 版本/过期两判 → payload get → 指纹/长度/解码校验 → 命中则轻量写 `last_used_seq`"
  - **目标**：未命中 ≠ 不存在（回源失败返回 `Upstream`）；单键损坏只丢该键。
  - **文件**：`crates/sc-store/src/cache/mod.rs`、`cache/policy.rs`。
  - **验收 `[仅 CI]`**：`test_hit_no_resoure`（命名沿用 design）/ `test_miss_resources` / `test_miss_upstream_not_notfound` / `test_expired_by_injected_clock` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'now_ms' cache/mod.rs` ≥3（**不读系统时钟**）。
  - **条款**：`SC2-E-25`、`SC2-E-26`、`SC2-E-04`；design §2.1.4.3 读路径、U-08。
  - **边界**：命中路径只做 2 次 `get` + 1 次 `fnv1a64` + 1 次轻量写，**不做 fsync、不做范围扫描**（p95 ≤2 ms 的前提）。
  - **回滚**：`git checkout` 两个文件。

### 5.4 LRU 200 与淘汰
- [ ] 实现"每投影 200 条、`cache_lru` 前缀区间取首键淘汰、seq 重启后恢复"
  - **目标**：写入第 201 条 → 条目数 200、最久未使用被淘汰、读取该条目未命中并回源；**超限不失败**。
  - **文件**：`crates/sc-store/src/cache/policy.rs`、`cache/backend.rs`。
  - **验收 `[仅 CI]`**：`test_lru_evict_201_to_200` / `test_seq_monotonic_after_reopen` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'CACHE_CAP_PER_PROJECTION' cache/policy.rs` ≥1。
  - **条款**：`SC2-E-30`；design §2.1.4.3 LRU 表、Q-8。
  - **边界**：淘汰与插入在**同一写事务**内（meta/payload/lru 三处同删）；配置校验 `1..=10_000`。
  - **回滚**：`git checkout` 两个文件。

### 5.5 `invalidate_row` 与墓碑
- [ ] 实现按 "表 + 主键" 前缀失效**全部投影**，失败写 `expires_at_ms=0` 墓碑
  - **目标**：写 A 后 A 的所有投影回源、B 仍命中；失效失败记 `cache_invalidate_failed` 且不回滚云写。
  - **文件**：`crates/sc-store/src/cache/mod.rs`、`cache/backend.rs`。
  - **验收 `[仅 CI]`**：`test_invalidate_only_related` / `test_invalidate_failure_tombstone` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'cache_invalidate_failed' crates/sc-store/src` ≥1。
  - **条款**：`SC2-E-29`、`SC2-E-22`；design §2.1.4.3 写后失效。
  - **边界**：**不做全量清空**；墓碑的 `payload_len=0` 使下次必判过期。
  - **回滚**：`git checkout` 两个文件。

### 5.6 降级矩阵（只读 / 磁盘满 / 锁）
- [ ] 实现 `DegradeReason` 分类与"降级直连"路径
  - **目标**：缓存目录只读时一次写 + 一次读**均成功**，`cache_degraded=true` 出现 ≥2 次。
  - **文件**：`crates/sc-store/src/cache/policy.rs`、`cache/mod.rs`。
  - **验收 `[仅 CI]`**：`test_readonly_dir_degrades` `ok`，断言计数 ≥2。
  - **验收 `[本机]`**：`grep -c 'DegradeReason' cache/policy.rs` ≥1。
  - **条款**：`SC2-E-28`；design §2.1.4.3 打开/重建/降级表、§5.2.3-3。
  - **边界**：降级**不阻断主流程**、不重试到阻塞；`CacheLocked` 与"降级"是两条不同分支（锁 → 返回错误；不可写 → 降级）。
  - **回滚**：`git checkout` 两个文件。

### 5.7 `local_durable`：待补记与批次意图（`Durability::Immediate`）
- [ ] 实现 `pending:<pending_id>` / `batch:<batch_id>` 两类前缀的写入、按前缀扫描、删除
  - **目标**：这是**唯一必须抗崩溃丢失**的本地表（`SC2-E-43` 的物理保证）。
  - **文件**：`crates/sc-store/src/cache/backend.rs`。
  - **验收 `[仅 CI]`**：`test_durable_survives_reopen` `ok`（重开后条目仍在）。
  - **验收 `[本机]`**：`grep -c 'pending:\|batch:' cache/backend.rs` ≥2；`grep -c 'Immediate' cache/backend.rs` ≥1。
  - **条款**：`SC2-E-43`；design §2.1.4.5、§2.1.4.3 耐久分级。
  - **边界**：`local_durable` **不是账本副本**（`SC2-E-23`/`-47`）；只存"尚未成功写入云表的意图"。
  - **回滚**：`git checkout` 该文件。

---

## 6. 积分账本 `credit_ledger`（`SC2-E-35…-48`）

**目标**：以"余额头 CAS 闸门 + 只追加 + 待补记"保证不静默漏账，且云表为**唯一**真相源（Q-5）。
**组内依赖**：6.1 → 6.2 → 6.3 → 6.4 → 6.5 → 6.6 → 6.7 → 6.8。**组外前置**：任务 4（云表读写）、任务 5.7（`local_durable`）。
**组级验收**：`[仅 CI]` 13 个 `ledger/mod` 用例 + 4 个 `pending` 用例全 `ok`；`[本机]` 账本模块无 update/delete 符号。

### 6.1 `ledger/model.rs`：十字段 + 固定顺序校验
- [ ] 实现 12 字段（10 必填 + 2 条件）与**自上而下固定顺序**的缺失判定
  - **目标**：逐字段删除构造 10 组用例，每组返回**对应**的 `LedgerFieldMissing{field}`；只返回第一个缺失字段。
  - **文件**：`crates/sc-store/src/ledger/model.rs`。
  - **验收 `[仅 CI]`**：`test_field_missing_10cases` `ok`。
  - **验收 `[本机]`**：`grep -c 'LedgerFieldMissing' model.rs` ≥2；`grep -c 'u64' model.rs` ≥3（金额/余额/时间戳整数）。
  - **条款**：`SC2-E-36`、`SC2-E-48`、`SC2-E-49`；design §2.1.4.4 字段表与"顺序即契约"注。
  - **边界**：浮点在类型层不存在（`CreditAmount(u64)`）；`Reversal` 必填 `original_ledger_id`、`Debit` 必填 `request_id`。
  - **回滚**：`git checkout` 该文件。

### 6.2 余额头 `BalanceHead` 与初始化（U-02）
- [ ] 在 `credit_balance` 上实现单账户常量行的读/初始化（`balance=0`、`version`）
  - **目标**：首次扣减前可创建；余额头是**派生投影**，不是真相源。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`、`registry.rs`（`TableId::CreditBalance`）。
  - **验收 `[本机]`**：`grep -c 'credit_balance\|CreditBalance' ledger/mod.rs registry.rs` ≥2。
  - **条款**：`SC2-E-46`；design §2.1.4.4 余额头表、U-02、G-5。
  - **边界**：仅**单账户**；多账户留给后续切片（须在 `///` 写明）。
  - **回滚**：`git checkout` 两个文件。

### 6.3 `debit`：幂等 → step 单调 → 预检 → CAS → 追加 → 补偿（D-L1）
- [ ] 实现"先余额头后账本"的六段协议
  - **目标**：余额 5、扣 6 → `InsufficientCredit{balance:5,required:6}` 且**条目不增**；追加失败 → CAS 回滚 + `PendingRecorded{pending_id}`。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`。
  - **验收 `[仅 CI]`**：`test_insufficient_no_entry` / `test_idempotent_100` / `test_duplicate_returns_first` / `test_head_rollback_pending` / `test_out_of_order` / `test_step_monotonic_ok` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'InsufficientCredit\|OutOfOrder\|PendingRecorded' ledger/mod.rs` ≥3。
  - **条款**：`SC2-E-37`、`SC2-E-38`、`SC2-E-39`、`SC2-E-40`、`SC2-E-41`、`SC2-E-43`、`SC2-E-47`；design §2.1.4.4 扣减协议与 D-L1 推理表。
  - **边界**：`incoming_step <= max_step` 一律拒绝（**`= max` 也拒**）；进程内互斥锁在 6.4 接入。
  - **回滚**：`git checkout` 该文件。

### 6.4 并发扣减串行化（互斥 + CAS）
- [ ] 接入"每账户互斥量 + 余额头 `version` CAS"
  - **目标**：初始 100、120 并发各扣 1 → 成功 **100**、余额 **0**、`negative=0`；失败 20 全为 `InsufficientCredit`。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`。
  - **验收 `[仅 CI]`**：`test_concurrent_120_serialized` `ok`，打印 `success=100 balance=0 negative=0`。
  - **验收 `[本机]`**：`grep -c 'VersionConflict' ledger/mod.rs` ≥1（跨进程冲突路径）。
  - **条款**：`SC2-E-42`、`SC2-E-40`；design §2.1.4.4 并发串行化表。
  - **边界**：**不做**重试、不排队重放、不做分布式锁（`SC2-E-54`）。
  - **回滚**：`git checkout` 该文件。

### 6.5 `reverse`：冲正而非改写
- [ ] 实现 `append_reversal`：读原条目 → 幂等 → CAS `+amount` → 追加 `Reversal`
  - **目标**：原条目字段**字节不变**；余额恢复；两条通过 `original_ledger_id` 互相定位。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`。
  - **验收 `[仅 CI]`**：`test_reversal_keeps_original` / `test_immutable_second_write` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'reversal_of_reversal\|duplicate_ledger_id' ledger/mod.rs` ≥2。
  - **条款**：`SC2-E-44`、`SC2-E-35`；design §2.1.4.4 冲正五步。
  - **边界**：冲正原条目本身为 `Reversal` → `LedgerImmutable{reason:"reversal_of_reversal"}`。
  - **回滚**：`git checkout` 该文件。

### 6.6 `summary_by_run`：按 `run_id` 聚合
- [ ] 实现分页读（`order by step asc`、`limit ≤1000`、游标续页）+ 本地代数和聚合
  - **目标**：5 步 run 的聚合总额 = 5 条金额之和；任一条缺 `request_id` 即判失败。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`。
  - **验收 `[仅 CI]`**：`test_run_summary` `ok`。
  - **验收 `[本机]`**：`grep -c 'RunSummary' ledger/mod.rs` ≥2。
  - **条款**：`SC2-E-45`；design §2.1.4.4 按 run 对账。
  - **边界**：读取期**再校验**一次 `request_id`（写入期已拒）。
  - **回滚**：`git checkout` 该文件。

### 6.7 `reconcile`：账本聚合 vs 物化余额
- [ ] 实现 `ledger_id` 游标全表扫（显式声明 + `limit=500`）与 `BalanceMismatch{ledger,materialized}`
  - **目标**：人为篡改物化余额 → 返回该变体并给出两个数值；正常 → `matched=true`；对账**不修复**。
  - **文件**：`crates/sc-store/src/ledger/mod.rs`。
  - **验收 `[仅 CI]`**：`test_reconcile_mismatch` `ok`。
  - **验收 `[本机]`**：`grep -c 'BalanceMismatch' ledger/mod.rs` ≥1。
  - **条款**：`SC2-E-46`；design §2.1.4.4 全局对账。
  - **边界**：全表扫描必须**显式声明**并带 `limit`（否则违反 `SC2-E-12`）。
  - **回滚**：`git checkout` 该文件。

### 6.8 `pending.rs`：待补记队列与 `flush_pending`
- [ ] 实现入队、`pending_count()`、`flush_pending(now_ms, max_batch=50)`（按 `created_at_ms` 升序重投）
  - **目标**：注入账本故障 → `PendingRecorded`；恢复后补记 → 总额一致、`pending` 归 0；重投**不产生**第二条。
  - **文件**：`crates/sc-store/src/ledger/pending.rs`。
  - **验收 `[仅 CI]`**：`test_pending_recorded` / `test_flush_clears` / `test_flush_idempotent` / `test_pending_count_zero` 全 `ok`。
  - **验收 `[本机]`**：`grep -c 'attempts' pending.rs` ≥1（失败保留并 `attempts+1`）。
  - **条款**：`SC2-E-43`；design §2.1.4.5。
  - **边界**：每条成功即删除；不设过期（宁可长期残留也要可追溯）。
  - **回滚**：`git checkout` 该文件。

---

## 7. 测试：92 个 `#[test]`（4 个 `#[ignore]`）

**目标**：把 `SC2-A2/A3/A8/A9/A10/A11/A12` 变成**可复现用例**，且**零 dev 依赖**。
**组内依赖**：7.5 → 7.1 → 7.2 → 7.3 → 7.4 → 7.6（测试基础设施先建）。**组外前置**：任务 4–6。
**组级验收**：`[仅 CI]` `cargo test -p sc-store -- --list` → **92** 条；`cargo test -p sc-store` → 88 passed / 4 ignored / 0 failed；`[本机]` `DEPS` 仍 `dev_edges=0 build_edges=0`。

### 7.1 内联测试 76 个（`#[cfg(test)] mod tests`）
- [ ] 在 `error/registry/envelope/codec/query/crud/cache-mod/cache-backend/ledger-mod/ledger-pending` 各文件内建内联测试
  - **目标**：行为测试主体放内联（可访问 `pub(crate)` 项）；按 design §2.6.1 的 10 组共 **76** 条。
  - **文件**：`src/error.rs`(4)、`src/registry.rs`(5)、`src/envelope.rs`(6)、`src/codec.rs`(5)、`src/query.rs`(8)、`src/crud.rs`(15)、`src/cache/mod.rs`(10)、`src/cache/backend.rs`(6)、`src/ledger/mod.rs`(13)、`src/ledger/pending.rs`(4)。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store -- --list | grep -c ': test$'` ≥76；`cargo test -p sc-store` → 0 failed。
  - **验收 `[本机]`**：`grep -rc '#\[test\]' crates/sc-store/src --include=*.rs | awk -F: '{s+=$2} END {print s}'` → 76。
  - **条款**：`SC2-E-03/05/10/11/12/13/14/15/16/17/18/20/21/22/23/24/25/26/27/28/29/30/31/35…45/49/50/51/52/54/55`；design §2.6.1 用例清单。
  - **边界**：用例名一律 `test_<主题>_<期望>`；每条只断言一个关注点；`crud` 用例必须有"下游调用次数"断言（证明不重试 / 空会话 0 次调用）。
  - **回滚**：删除各文件 `#[cfg(test)]` 块（不影响生产代码）。

### 7.2 `tests/public_contract.rs`：8 条公开契约用例
- [ ] 覆盖错误码前缀/唯一性/与 `domain.*` 不相交、`Query::validate` 公开面、信封形态、登记面、常量、`RowView`
  - **目标**：只测**公开类型**（`Store`/`Cache`/`Ledger` 的构造是 `pub(crate)`，集成测试**不得**调用它们，否则编译失败）。
  - **文件**：`crates/sc-store/tests/public_contract.rs`（≤320）。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store --test public_contract` → 8 passed。
  - **验收 `[本机]`**：`CHECK` 含该 `--all-targets` 编译 → 0；`grep -c '#\[test\]' tests/public_contract.rs` = 8。
  - **条款**：`SC2-E-07`、`SC2-E-51`；design §2.1.3（行 16）、§2.6.1。
  - **边界**：不引入 `tempfile`/`rand`/`rstest`；不写死本机路径（`check_abs_path`）。
  - **回滚**：删除该文件。

### 7.3 `tests/determinism.rs`：4 条确定性用例
- [ ] 覆盖 100 次重复投递指纹单一、分页顺序稳定、批量输出稳定、错误输出稳定
  - **目标**：`SC2-E-03` 的"逐字节一致"有可复现证据。
  - **文件**：`crates/sc-store/tests/determinism.rs`（≤260）。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store --test determinism` → 4 passed；`test_100_repeat_fingerprint_single` 输出 `fnv1a64=<hex> runs=100`。
  - **验收 `[本机]`**：`grep -c '#\[test\]' tests/determinism.rs` = 4。
  - **条款**：`SC2-E-03`；design §2.6.1、U-06。
  - **边界**：指纹统一用 `fnv1a64`；**不得**写 `sha256=`（P-5）。
  - **回滚**：删除该文件。

### 7.4 `tests/perf_budget.rs`：4 条 `#[ignore]` 性能用例
- [ ] 覆盖 `cache_hit_p95_ms` / `crud_p95_ms` / `batch100_ms` / `ledger_append_p95_ms`
  - **目标**：四项 p95 与预算对照，**超限即断言失败**（不得"只打印不断言"）。
  - **文件**：`crates/sc-store/tests/perf_budget.rs`（≤260，4 条全 `#[ignore]`）。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store --release perf_ -- --ignored --nocapture` → 4 条通过，打印四行 `budget=`/`实测值=`。
  - **验收 `[本机]`**：`grep -c '#\[ignore\]' tests/perf_budget.rs` = 4；`grep -c 'perf_' tests/perf_budget.rs` ≥4。
  - **条款**：`SC2-E-01`、`SC2-E-02`；design §2.6.1、§2.1.4.7 性能约束、§2.7.3 第 13 步。
  - **边界**：只在 `--release` 下有意义；测量边界必须写明"是否含文件系统缓存"；1000 次取 p95。
  - **回滚**：删除该文件；CI 第 13 步随之删除（任务 8.3）。

### 7.5 测试基础设施（零 dev 依赖）
- [ ] 建 `TempDir`（`Drop` 清理）、确定性向量表、`assert_code` 助手
  - **目标**：临时目录 = `std::env::temp_dir() + 进程号 + 原子计数`；随机值来自常量数组；时间由参数注入。
  - **文件**：各内联测试模块内的 `mod support`（**不新增顶层文件**，避免 `lib.rs` 超 15 行）。
  - **验收 `[本机]`**：`python3 -B -c 'import tomllib,pathlib;d=tomllib.loads(pathlib.Path("crates/sc-store/Cargo.toml").read_text());print(d.get("dev-dependencies"))'` → `None`；`DEPS` → `dev_edges=0 build_edges=0`；`grep -rnE 'tempfile|rand::|uuid::|rstest|proptest|insta' crates/sc-store` → 0。
  - **条款**：`SC2-E-06`（无第三方辅助）、`SC2-L`；design §2.6.4、Q-12、C-4、R-2。
  - **边界**：**不读** `SystemTime::now()`；**不写**仓库目录（R-3）。
  - **回滚**：删除各 `mod support`。

### 7.6 用例计数核对与 `SC2-A8` 指纹口径
- [ ] 出具 `--list` 计数与四类边界覆盖矩阵
  - **目标**：证明"用例数 = 92"且"四类边界各 ≥1"；指纹口径统一为 `fnv1a64`。
  - **文件**：无（证据进任务 9.1）。
  - **验收 `[仅 CI]`**：`cargo test -p sc-store -- --list` → `total=92`；四类边界（重复请求/并发写/账本回滚/缓存命中失效）各 ≥1。
  - **验收 `[本机]`**：`grep -rc '#\[test\]' crates/sc-store --include=*.rs` 合计 92（其中 `#[ignore]` 4）。
  - **条款**：`SC2-A3`、`SC2-A8`；design §2.6.1、§2.6.2；U-06。
  - **边界**：若增删用例，必须同步更新本表与报告，**不得**让清单与 `--list` 漂移。
  - **回滚**：无。

---

## 8. 跨规格校验与回滚演练

**目标**：把"没破坏 T-06/T-07 的既有契约"变成可复核的计数与 sha256。
**组内依赖**：8.1 → 8.2 → 8.3 → 8.4 → 8.5。**组外前置**：任务 7。
**组级验收**：`DEPS` 9/9、`HYGIENE` 8/8、`CIC` 7/7、`UNIT` 33/33；七个冻结文件 sha256 与 `spec.md` 附录 E 逐条一致。

### 8.1 三道 Python 门禁复跑
- [ ] 复跑 `verify_deps` / `check_repo_hygiene` / `check_ci_contract`，记录计数
  - **目标**：确认新增 17 个 `.rs` 与 `redb` 未破坏任何既有断言；`I-1` 如实登记。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`DEPS` → `passed=9 failed=0`、`external=K+1 whitelisted=K+1 unlisted=0 stale=0`；`HYGIENE` → `passed=8 failed=0`、`I-1 rust_sources=<实测>`、`checked=8 violations=0`；`CIC` → `passed=7 failed=0`。
  - **条款**：`SC2-A13`、`SC2-E-33`；design §2.7.1/§2.7.2/§2.7.3；`spec.md` §5.5.4-3。
  - **边界**：`I-1` 从 23 变为 40（预测）——报告必须并列"T-06 基线 9 / T-07 实测 23 / T-08 实测 N"，**不改脚本、不改 T-06 文件**。
  - **回滚**：无（只读）。

### 8.2 `SC2-A1…A14` 逐项取证（本机 / 仅 CI 分离）
- [ ] 按附录 B 的表逐项产出"命令 + 退出码 + 计数"
  - **目标**：14 项都有归属：**本机 7 项**、**仅 CI 7 项**，不得混记。
  - **文件**：无（证据进任务 9.1）。
  - **验收 `[本机]`**：`SC2-A1`（`ears=56`）、`A4`、`A5`、`A6`、`A7`、`A13`、`A14` 七项各有一行真实输出。
  - **验收 `[仅 CI]`**：`SC2-A2`、`A3`、`A8`、`A9`、`A10`、`A11`、`A12` 七项本机记"**未验证**"，附补齐命令（`cargo test …` / `cargo test --release perf_ …`）。
  - **条款**：`SC2-A1…A14`；design §2.6.2/§2.6.3。
  - **边界**：`A12` 需 `--release`；`A8` 的指纹写 `fnv1a64=`。
  - **回滚**：无。

### 8.3 CI 第 13 步：`sc-store` 性能预算
- [ ] 在原第 12 步之后插入 `13 性能预算（sc-store，release，仅 ignored）`
  - **目标**：复制第 12 步范式，直接调 `cargo`（不经 `just`），原 13–16 步顺延为 14–17。
  - **文件**：`.github/workflows/ci.yml`。
  - **验收 `[本机]`**：`CIC` → `passed=7 failed=0`；`python3 -B -c` 计数 `run: cargo test -p sc-store --release perf_` 出现 1 次；`grep -c 'continue-on-error\|set +e' .github/workflows/ci.yml` = 0；`grep -c '1\.85' .github/workflows/ci.yml` = 0。
  - **验收 `[仅 CI]`**：第 13 步退出 0、四行实测输出。
  - **条款**：`SC2-A12`、`SC2-E-01/02`；design §2.7.3。
  - **边界**：三个 `[skipped][…]` 标记文本**逐字保留**；不得加 `if:`/`continue-on-error`/`|| true`。
  - **回滚**：删除该步，14–17 复原为 13–16；`CIC` 仍 7/7。

### 8.4 隔离核对：七个冻结文件 + `.rs` 计数
- [ ] 复核 `workspace_skeleton` 3 文件、`sc_core_domain` 4 文件的 sha256
  - **目标**：证明 T-08 未越界改上游规格。
  - **文件**：无（只读）。
  - **验收 `[本机]`**：`shasum -a 256` 七个值逐条等于 `spec.md` 附录 E 基线（`49815440…`/`bbc4cedc…`/`db014f42…`/`3b1ba971…`/`63404abf…`/`687421b3…`/`bceb4295…`）；`RSCOUNT` → 40（实测）；`LIBLINE` → 15。
  - **条款**：`SC2-A14`；`spec.md` 附录 E；design §2.6.2。
  - **边界**：若任务 2.5 采纳方案 B/C，`workspace_skeleton/spec.md` 的 sha256 **必然改变**，本项须改为"新基线 + 变更说明"，不得沿用旧值。
  - **回滚**：无。

### 8.5 回滚演练（逐文件口径）
- [ ] 按 design §2.7.4 的 10 步执行一次完整回滚，记录每步后的门禁状态
  - **目标**：证明"可回退到 `external=0`、`.rs=23`、`lib.rs=3`"。
  - **文件**：涉及全部新增文件（演练后恢复）。
  - **验收 `[本机]`**：回滚后 `DEPS` → `external=0 passed=9`；`HYGIENE` → `I-1=23`；`LIBLINE` → 3；`RSCOUNT` → 23；`UNIT` → `Ran 31`；`CIC` → 7/7。
  - **条款**：design §2.7.4；`SC2-A14`。
  - **边界**：回滚需同时清空 `EXTERNAL_DEPENDENCY_WHITELIST` 为 `()`、还原 `check_external_deps`、删除 M-17/M-18、删除本地缓存目录。
  - **回滚**：演练本身即回滚；完成后按 `git` 恢复实现态。

---

## 9. 交付报告

**目标**：让"绿 / 黄 / 红"与"未验证"互不混淆，且每个数字都能由命令原文复核。
**组内依赖**：9.1 → 9.2 → 9.3 → 9.4。**组外前置**：任务 8。
**组级验收**：`docs/specs/sc_store/report.md` 存在；含四项 redb 证据、14 项验收表、未验证项清单、三时点并列表。

### 9.1 `report.md` 主体：四项证据 + 14 项验收
- [ ] 新建 `docs/specs/sc_store/report.md`
  - **目标**：`SC2-E-33` 的四项证据（`redb=`/`transitive=`/`external=`/`license=`）**缺一即判失败**；`SC2-A1…A14` 逐行给命令、退出码、计数。
  - **文件**：`docs/specs/sc_store/report.md`。
  - **验收 `[本机]`**：`grep -c 'redb=\|transitive=\|external=\|license=' report.md` ≥4；`grep -c 'SC2-A' report.md` ≥14；三时点并列表存在（方案 A）。
  - **条款**：`SC2-E-33`、`SC2-A1…A14`；design §2.4.1、§2.6.2；`spec.md` §5.5.3。
  - **边界**：不得写"已完成/已验证"替代未验证项；`SC2-E-34` 必须写"不适用（Q-1=A）"。
  - **回滚**：删除该文件。

### 9.2 未验证项与覆盖缺口（如实登记）
- [ ] 登记 GAP-1…GAP-10 的现状（编号与 design §2.9 的 V-*/G-* 并列对照）
  - **目标**：本机链接失败、CI 第 7 步未确认、云端能力未知、`fnv1a64` 替代口径**全部显式列出**。
  - **文件**：`docs/specs/sc_store/report.md`（§未验证项）。
  - **验收 `[本机]`**：`grep -c '未验证' report.md` ≥7；`grep -c '未取得结果' report.md` ≥1；`grep -c 'fnv1a64=' report.md` ≥1；**幂等指纹行**（含 `runs=100`）不得出现 `sha256`——即 `grep -c 'runs=100.*sha256' report.md` = 0；而**文件校验**的 sha256 必须存在（`SC2-A14` 的七行）——即 `grep -c '| .*`sha256`\|` ≥7。
  - **口径区分（必须写进报告）**：`sha256` 只用于"上游文件隔离核对"；`fnv1a64` 只用于"重复投递的序列指纹"。两者**不得互换**（U-06 / P-5）。
  - **条款**：`SC2-E-02`；design §2.9；`spec.md` §5.5.4-1/-2。
  - **边界**：**不得**出现"CI 已绿""测试已通过（本机）"等表述；黄色项必须写"仅 CI 待复跑"。
  - **回滚**：无（文档章节，随 9.1 一起回滚）。

### 9.3 进度与 `docs/todo.md`（仅 T-08 行）
- [ ] 按通过项数更新 T-08 状态与进度条
  - **目标**：只改 T-08 一行，T-06/T-07 的 75%/93% **原样保留**。
  - **文件**：`docs/todo.md`。
  - **验收 `[本机]`**：`grep -c 'T-06.*75%' docs/todo.md` = 1；`grep -c 'T-07.*93%' docs/todo.md` = 1；T-08 行进度按 `floor(通过项/14×100)%` 计算，未通过的项**不得**计入；报告中必须同时给出"分母 14（A1…A14）"与"spec §5.5.3-1 的 12 项必过口径"两行，**不得只给一个数**。
  - **条款**：`spec.md` §5.5.3-2/-3；design §2.9。
  - **边界**：任一项未验证 → T-08 **不得**写"完成"。
  - **回滚**：`git checkout -- docs/todo.md`。

### 9.4 用户确认与归档
- [ ] 提交任务清单与报告的确认请求
  - **目标**：本环节职责止于文档；**不进入编码**。
  - **文件**：无。
  - **验收 `[手工]`**：用户明确确认（"OK/确认/可以"）；未确认前不得开始编码。
  - **条款**：`agent.md` §5.3；本清单"范围边界"。
  - **回滚**：无。

---

## 附录 A `SC2-E` 条款 → 任务映射（56 / 56，逐条不漏）

| 条款 | 任务 | 验收 | 条款 | 任务 | 验收 |
| --- | --- | --- | --- | --- | --- |
| `SC2-E-01` | 5.3、7.4 | `SC2-A12` | `SC2-E-29` | 5.5、4.10 | `SC2-A11` |
| `SC2-E-02` | 7.4、9.2 | `SC2-A12` | `SC2-E-30` | 5.4 | `SC2-A11` |
| `SC2-E-03` | 4.6、7.3 | `SC2-A8` | `SC2-E-31` | 5.1、5.6 | `SC2-A11` |
| `SC2-E-04` | 5.1、5.3 | `SC2-A11` | `SC2-E-32` | 2.4 | `SC2-A5` |
| `SC2-E-05` | 4.1、9.2 | `SC2-A6` | `SC2-E-33` | 1、2.1–2.6、9.1 | `SC2-A5` |
| `SC2-E-06` | 3.1、8.1 | `SC2-A6` | `SC2-E-34` | **不适用**（Q-1=A） | — |
| `SC2-E-07` | 3.1、4.1–4.10 | `SC2-A7` | `SC2-E-35` | 6.1、6.5 | `SC2-A10` |
| `SC2-E-08` | 5.1 | `SC2-A11` | `SC2-E-36` | 6.1 | `SC2-A10` |
| `SC2-E-09` | 4.5、8.1 | `SC2-A4` | `SC2-E-37` | 6.3 | `SC2-A8` |
| `SC2-E-10` | 4.4 | `SC2-A3` | `SC2-E-38` | 6.3 | `SC2-A8` |
| `SC2-E-11` | 4.2 | `SC2-A6` | `SC2-E-39` | 6.3 | `SC2-A12` |
| `SC2-E-12` | 4.6 | `SC2-A3` | `SC2-E-40` | 6.3、6.4 | `SC2-A12` |
| `SC2-E-13` | 4.2、4.6 | `SC2-A3` | `SC2-E-41` | 6.3 | `SC2-A10` |
| `SC2-E-14` | 4.6 | `SC2-A8` | `SC2-E-42` | 6.4 | `SC2-A12` |
| `SC2-E-15` | 4.7 | `SC2-A9` | `SC2-E-43` | 5.7、6.8 | `SC2-A10` |
| `SC2-E-16` | 4.7 | `SC2-A9` | `SC2-E-44` | 6.5 | `SC2-A10` |
| `SC2-E-17` | 4.9 | `SC2-A9` | `SC2-E-45` | 6.6 | `SC2-A10` |
| `SC2-E-18` | 4.5 | `SC2-A3` | `SC2-E-46` | 6.2、6.7 | `SC2-A12` |
| `SC2-E-19` | 4.6 | `SC2-A6` | `SC2-E-47` | 6.3 | `SC2-A10` |
| `SC2-E-20` | 4.8 | `SC2-A3` | `SC2-E-48` | 6.1 | `SC2-A3` |
| `SC2-E-21` | 4.3、4.4 | `SC2-A3` | `SC2-E-49` | 4.3、6.1 | `SC2-A6` |
| `SC2-E-22` | 4.10、5.5 | `SC2-A11` | `SC2-E-50` | 4.1、4.4 | `SC2-A3` |
| `SC2-E-23` | 4.2、5.2 | `SC2-A6` | `SC2-E-51` | 4.1 | `SC2-A3` |
| `SC2-E-24` | 5.2 | `SC2-A11` | `SC2-E-52` | 4.5 | `SC2-A6` |
| `SC2-E-25` | 5.3 | `SC2-A11` | `SC2-E-53` | 3.7、4.5 | `SC2-A3` |
| `SC2-E-26` | 5.3 | `SC2-A11` | `SC2-E-54` | 4.5、4.6 | `SC2-A3` |
| `SC2-E-27` | 5.1、5.3 | `SC2-A11` | `SC2-E-55` | 4.3 | `SC2-A3` |
| `SC2-E-28` | 5.6 | `SC2-A11` | `SC2-E-56` | 4.3、7.1 | `SC2-A13` |

**映射计数**：56 / 56。其中 `SC2-E-34` 因 Q-1=A **不适用**（自实现文件格式未被选择），报告中须写"不适用（Q-1=A）"，**不得**写"已实现"或"未验证"。

---

## 附录 B `SC2-A1…A14` 落点与证据形式

| # | 命令 | 期望 | 落点 | 执行口径 |
| --- | --- | --- | --- | --- |
| `SC2-A1` | `grep -c '^\| SC2-E-' docs/specs/sc_store/spec.md` | **56**；类型 21/16/7/5/7 | 规格本体（已满足） | `[本机]` |
| `SC2-A2` | `cargo test -p sc-store` | exit 0；`test result: ok` | 7.1–7.4 | `[仅 CI]` |
| `SC2-A3` | `cargo test -p sc-store -- --list` | **92** 条；四类边界各 ≥1 | 7.6 | `[仅 CI]` |
| `SC2-A4` | `cargo tree -p sc-store` | 含且仅含 `sc-core`/`sc-gateway`/`redb` + 逐条登记传递依赖 | 2.4、8.1 | `[本机]` |
| `SC2-A5` | `cargo metadata` + `Cargo.lock` 统计 | `external=K+1`、`unlisted=0 stale=0`、`redb=X.Y.Z` | 2.1–2.4、8.1 | `[本机]` |
| `SC2-A6` | 分项 `grep -rnE` | 红线词 0；非登记模块表名 0；`sc-core` 业务判定符号 0 | 4.1–4.5、8.1 | `[本机]` |
| `SC2-A7` | `cargo fmt --all -- --check` + `cargo clippy -p sc-store --all-targets -- -D warnings` | exit 0；`deny(missing_docs)` 无告警 | 3.1–3.9、4.10 | `[本机]` |
| `SC2-A8` | 插入 100 次 / 账本 100 次 | `rows=1 entries=1`、`fnv1a64` 单一、`duplicate=true` | 7.1、7.3 | `[仅 CI]` |
| `SC2-A9` | 并发写 + 批量冲突 | 恰 1 成功 1 `VersionConflict`；批量 0 行、`failed_index=49` | 7.1 | `[仅 CI]` |
| `SC2-A10` | 账本边界（乱序/冲正/补记/聚合） | `OutOfOrder`、冲正后余额恢复、`pending=0`、聚合相等 | 7.1 | `[仅 CI]` |
| `SC2-A11` | 缓存边界（命中/回源/过期/截断/只读/双进程） | 六种场景符合 `spec.md` §5.2；只读时主流程仍成功 | 7.1 | `[仅 CI]` |
| `SC2-A12` | `cargo test -p sc-store --release perf_ -- --ignored --nocapture` + 并发扣减 | 四值在预算内；100 初始 / 120 并发 → 成功 100、余额 0 | 7.4、6.4、8.3 | `[仅 CI]` |
| `SC2-A13` | `python3 -B scripts/verify_deps.py && python3 -B scripts/check_repo_hygiene.py` | exit 0；`unlisted=0 stale=0`；`I-1` 与报告一致 | 8.1 | `[本机]` |
| `SC2-A14` | 7 文件 sha256 + `find crates -name '*.rs' \| wc -l` | 七值与基线一致；`.rs` 实测如实登记 | 8.4 | `[本机]` |

**分母与状态**：必过 12 项（`A1…A13`）+ 隔离 1 项（`A14`）= 13；`A1` 本轮已满足。**任一项未验证 → T-08 不得写"完成"**。

---

## 附录 C 92 个测试清单与落点（4 个 `#[ignore]`）

| # | 位置 | 用例数 | 覆盖条款 | 任务 |
| --- | --- | --- | --- | --- |
| 1 | `src/error.rs`（内联） | 4 | `SC2-E-05/-51/-54` | 7.1 |
| 2 | `src/registry.rs`（内联） | 5 | `SC2-E-11/-13/-23` | 7.1 |
| 3 | `src/envelope.rs`（内联） | 6 | `SC2-E-20/-21/-55/-56` | 7.1 |
| 4 | `src/codec.rs`（内联） | 5 | `SC2-E-10/-21/-03` | 7.1 |
| 5 | `src/query.rs`（内联） | 8 | `SC2-E-12/-13` | 7.1 |
| 6 | `src/crud.rs`（内联） | 15 | `SC2-E-03/-09/-14/-15/-16/-17/-18/-22/-50/-52/-54` | 7.1 |
| 7 | `src/cache/mod.rs`（内联） | 10 | `SC2-E-23/-24/-25/-26/-28/-29/-31/-22` | 7.1 |
| 8 | `src/cache/backend.rs`（内联） | 6 | `SC2-E-08/-27/-30/-43` | 7.1 |
| 9 | `src/ledger/mod.rs`（内联） | 13 | `SC2-E-35…-45` | 7.1 |
| 10 | `src/ledger/pending.rs`（内联） | 4 | `SC2-E-43` | 7.1 |
| 11 | `tests/public_contract.rs` | 8 | `SC2-E-07/-51` | 7.2 |
| 12 | `tests/determinism.rs` | 4 | `SC2-E-03` | 7.3 |
| 13 | `tests/perf_budget.rs` | **4（全 `#[ignore]`）** | `SC2-E-01/-02` | 7.4 |
| **合计** | — | **92（含 4 个 `#[ignore]`）** | — | — |

**用例命名**：一律 `test_<主题>_<期望>`；性能用例前缀 `perf_`（便于 `--release perf_` 过滤）。
**零 dev 依赖**：`[dev-dependencies]` 必须不存在；`DEPS` 的 `dev_edges=0 build_edges=0` 是结构证明；集成测试只能访问 `pub` 项（`Store`/`Cache`/`Ledger` 的构造是 `pub(crate)`，**不得**在 `tests/` 中调用）。

---

## 附录 D 覆盖缺口与未验证项（执行期必须回填，不得修饰）

| 编号 | 项 | 现状 | 回填任务 |
| --- | --- | --- | --- |
| GAP-1 | 本机 `cargo test` exit 101（链接失败） | 7 项 `SC2-A` 仅 CI | 8.2、9.2 |
| GAP-2 | `redb` 版本 / 传递依赖 / 许可证 | **未实测**（G-9） | 1.1–1.4 |
| GAP-3 | CI 第 7 步 `cargo-deny@0.21.0` 结果 | 未取得（`6466c7d`） | 2.6、8.2、9.2 |
| GAP-4 | 云端唯一约束 / 事务 / 软删列 | Q-2 未定义 | 4.6、4.8、4.9、6.3 |
| GAP-5 | `.rs` 计数 40 | **设计预测**，未发生 | 8.4 |
| GAP-6 | `SC2-A8` 的 `sha256` 字面 | 用 `fnv1a64`（U-06） | 7.3、7.6、9.2 |
| GAP-7 | 无 `just`/`nextest`/`deny` | 只能用"本地等价调用" | 8.1、9.2 |
| GAP-8 | `thiserror` / `serde` 未引入 | 手写 `Display`/`Error`、自实现编解码（C-3、Q-3） | 4.1、4.4、9.2 |
| GAP-9 | 跨 crate 接线 | `pub(crate)`（U-04） | 3.7、9.2 |
| GAP-10 | T-06 `AC-05` 定位偏差 | 见 P-1 | 2.5、9.1 |

---

## 附录 E 任务计数与验收自检（本清单落盘后核对）

| 核对项 | 方法 | 期望 |
| --- | --- | --- |
| 主任务数 | `grep -c '^## [1-9]\. ' tasks.md` | **9** |
| 子任务 checkbox 数 | `grep -c '^- \[ \]' tasks.md` | **60** |
| `SC2-E` 映射完整性 | 附录 A 中 `SC2-E-\d\d` 去重计数：`python3 -B -c 'import re,pathlib;t=pathlib.Path("tasks.md").read_text().split("## 附录 A")[1].split("## 附录 B")[0];print(len(set(re.findall(r"SC2-E-(\d\d)",t))))'` | **56**（含 `SC2-E-34` 不适用） |
| `SC2-A` 落点完整性 | 附录 B 表行数 | **14** |
| 测试总数与 ignore | 附录 C 表合计 | **92 / 4** |
| 未验证项 | 附录 D 表行数 | **10** |
| 文档镜像 | `cmp docs/specs/sc_store/tasks.md .codeartsdoer/specs/sc_store/tasks.md` | 逐字节一致 |
| 未改硬约束文件 | `shasum -a 256` 七个上游文件 + `Cargo.toml`/`Cargo.lock` | 与 §0.3 基线一致 |