# 编码任务清单 · sc-core 领域核心首个业务切片（T-07）

> 版本：**v1.0** ｜ 日期：**2026-11-19** ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_core_domain/spec.md` v1.1（788 行 / 60,508 B / sha256 `3b1ba9716eb29bce26a3f24c723e36288b8a9eaf60a0b670feaa2b795ac03603`，54 条 SC-E）
> 上游实现方案：`docs/specs/sc_core_domain/design.md` v1.0（1598 行 / 111,599 B / sha256 `63404abf5e59b973125e8f153dedd9e00cfd457bf76a15d064fa036f89a847de`）
> 任务范围：`crates/sc-core` 的实体 + ID（ULID 自实现）+ 错误 + 纯函数校验；**不含**树挂载算法、去重合并、FSRS、持久化、Agent 工具。
> **隔离声明（硬约束）**：本清单只描述"做什么"与"如何验收"，**不创建、不修改任何 Rust 源码**；不改 `docs/specs/workspace_skeleton/**` 与 `.codeartsdoer/specs/workspace_skeleton/**`；不新增 crate；不新增任何第三方依赖（含 dev-dependency）。
> 执行状态（2026-11-19）：37 项已落地；本机 7 项 SC-A 有证据，7 项需链接环境的 SC-A 待 CI；T-07 不得标完成。
> 编号规则：主任务 1–8 递增，子任务 `主.子`；每个子任务一个 checkbox，共 **37 个可勾选任务**。

---

## 0. 前置口径与已裁决项

### 0.1 本轮实测基线（2026-11-19，本机，命令原文 + 真实退出码）

| # | 命令 | 实测输出 | 退出码 |
| --- | --- | --- | --- |
| B-1 | `find crates -name '*.rs' \| wc -l` | `9`（`sc-core/src/lib.rs` 仅 3 行 `//!`） | 0 |
| B-2 | `rustc --version` / `cargo --version` | `1.85.0` / `1.85.0`（`rust-toolchain.toml` 锁定的版本已安装且 active） | 0 |
| B-3 | `cargo tree -p sc-core` | 仅 `sc-core v0.1.0` 一行 | 0 |
| B-4 | `cargo metadata --no-deps` 解析 | `deps=0 edition=2024 rust_version=1.85` | 0 |
| B-5 | `Cargo.lock` 解析 | `lock_packages=9 external=0` | 0 |
| B-6 | `cargo check -p sc-core --all-targets` | `Finished dev profile` | 0 |
| B-7 | `cargo fmt --all -- --check` | 无输出 | 0 |
| B-8 | `cargo clippy -p sc-core --all-targets -- -D warnings` | `Finished dev profile`（零告警） | 0 |
| B-9 | `python3 -B scripts/check_repo_hygiene.py` | `SUMMARY passed=8 failed=0`；`entries=9 checked=9`；`I-1 rust_sources=9`、`I-2 tool_sources=16` | 0 |
| B-10 | `python3 -B scripts/verify_deps.py` | `SUMMARY passed=9 failed=0`；`allowed=21 actual=21`；`external=0`；`dev_edges=0 build_edges=0` | 0 |
| B-11 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 31 tests` / `OK` | 0 |
| B-12 | `python3 -B -c "print(sum(1 for l in open('docs/specs/sc_core_domain/spec.md',encoding='utf-8') if l.startswith(chr(124)+' SC-E-')))"` | `54` | 0 |
| B-13 | `cargo test -p sc-core --no-run` | `error: linking with 'cc' failed: exit status: 72`；`sh: /dev/null: Operation not permitted` | **101** |
| B-14 | T-06 基线 sha256（只读复核） | `spec.md=49815440…7aea4d8`、`design.md=bbc4cedc…ec2e570`、`tasks.md=db014f42…cc8bda6`，两侧副本逐字节一致 | 0 |

> B-13 为**环境阻塞**，非代码缺陷：`cargo test` 全族（含 `--no-run`、`--doc`）在本机均不产生可运行结果。本清单据此把验收命令分为"本机"与"仅 CI"两类（§0.3），实现阶段不得用 `cargo check` 冒充测试通过。

### 0.2 用户裁决登记（全部按建议值执行）

| 编号 | 裁决内容 | 采用值（状态） | 影响任务 |
| --- | --- | --- | --- |
| **U-1** | `DomainError` 变体数 | **20**（含 `TimestampOrder`、`TreeTooLarge`）— **已采用建议值** | 3.2、6.3、8.4 |
| **U-2** | 是否实现 `Source` 实体（§6.4 无 EARS） | **实现** — **已采用建议值** | 4.4、4.6、8.4 |
| **U-3** | 根集合形态 | **推导式根集合**（`parent_id` 为空；不设 `root_ids` 入参）— **已采用建议值** | 5.2、5.4 |
| **U-4** | 是否保留 `declared_root: bool` | **保留**（承载 `RootHasParent`）— **已采用建议值** | 5.1、5.5 |
| **U-5** | 大小写折叠口径 | **`to_lowercase()`**（lowercase mapping，非 casefold）— **已采用建议值** | 4.1、8.4 |
| **U-6** | 是否允许改 `scripts/tests/test_repo_hygiene.py` | **允许**（M-2，否则 31 用例有 1 失败）— **已采用建议值** | 2.2、7.3 |
| **U-7** | SC-A10 指纹算法 | **`fnv1a64`**（标准库无 SHA-256 且零依赖）— **已采用建议值** | 6.4、8.2 |
| **U-8** | 原文截断时机 | **构造期截断**（错误持有已截断 `String`）— **已采用建议值** | 3.2、4.1、6.3 |
| **U-9** | 本机 7 项无证据是否接受 | **接受**（T-07 状态保持"进行中"，待 CI 补齐）— **已采用建议值** | 8.1、8.2、8.4 |
| **U-10** | `InvalidId.kind` 形态 | **强类型 `InvalidIdKind` 四子变体** — **已采用建议值** | 3.2、6.2 |
| **Q-1** | 是否引入 `ulid` crate | **不引入**；零依赖自实现 Crockford Base32 — **已采用建议值** | 3.1、3.3、3.4 |

> 其余规格待确认项按既有裁决执行：Q-2/Q-3 = 不引入 `thiserror`/`serde`（手写 `Display`/`Error`）；Q-4 = 支持多根；Q-5 = 深度上限 32；Q-6 = `SourceId` 用 ULID、`Tag` 无独立 ID；Q-7 = 不做全局唯一；Q-8 = 不做删除/移动/撤销；Q-9 = 不改 T-06 文件，报告并列"基线 9 / 当前 N"；Q-10 = 时间/随机直接传值；Q-11 = 不启用 `unused_crate_dependencies`。

### 0.3 验收命令分类（T-07 共 14 项）

| 分类 | SC-A | 根因 | 本清单标注 |
| --- | --- | --- | --- |
| **本机可执行**（7 项） | SC-A1、A4、A5、A6、A7、A8、A14 | 不需要链接 | `本机` |
| **仅 CI**（7 项） | SC-A2、A3、A9、A10、A11、A12、A13 | 需链接环境（B-13） | `仅 CI`（本机 `exit 101`） |
| 附加（3 条） | hygiene、unittest、`Cargo.lock` 解析 | 不需要链接 | `本机` |

> 本机替代口径：涉及测试的 7 项，本机只做**编译级**证据 `cargo check -p sc-core --all-targets`（编译测试目标但不链接）；其运行结果一律登记为"未验证（V-2）"，不得写"通过"。

### 0.4 全局回滚约定

1. **新增文件**：删除该文件（未跟踪用 `rm -f`，已跟踪用 `git rm -f`），并移除 `lib.rs` 中对应的 `pub mod` / `pub(crate) mod` 行。
2. **修改既有的两个脚本**：按任务条目给出的"回滚原文"逐行还原。**禁止 `git checkout -- scripts/*.py`**——开工时 `scripts/check_repo_hygiene.py` 与 `scripts/tests/test_repo_hygiene.py` 已带未提交改动，整文件还原会连带丢弃既有改动。
3. **修改 `lib.rs`**：仅移除本任务新增的属性行与模块声明行，保留原始 3 行 `//!` 注释原文（回滚原文见 3.1）。
4. **回滚顺序**：按任务号逆序（8→1），先删 `tests/*.rs`，再删 `src/*.rs`，最后还原 C-1 脚本改动。
5. **回滚后必跑**：`cargo check -p sc-core --all-targets`（exit 0）、`python3 -B scripts/check_repo_hygiene.py`（8/0）、`python3 -B scripts/verify_deps.py`（9/0）、`python3 -B -m unittest discover -s scripts/tests -t scripts`（31 OK）。

### 0.5 任务总览（分组、计数与文件映射）

| 组 | 主任务 | 子任务 | 覆盖文件 | 一句话目标 |
| --- | --- | --- | --- | --- |
| A 基线取证 | 1 | 2 | 0（只读） | 固化开工事实与链接阻塞 |
| B 解禁骨架约束（C-1） | 2 | 3 | 2 改 | `sc-core` 退出骨架集合，其余 8 crate 仍受限 |
| C ID 与错误底座 | 3 | 6 | `lib.rs`、`ulid.rs`、`error.rs`、`id.rs` | 128 位 ULID 自实现 + 20 变体错误层 |
| D 文本归一化与知识点 | 4 | 6 | `text.rs`、`knowledge.rs`、`tests/kp_rules.rs` | 11 类字段规则 + 两阶段归一化 |
| E 知识树 | 5 | 6 | `tree.rs`、`tests/node_rules.rs`、`tests/tree_rules.rs` | 11 条结构不变量 + 迭代式环检测 |
| F 测试矩阵补齐 | 6 | 6 | `tests/ulid_vectors.rs`、`tests/id_rules.rs`、`tests/error_contract.rs`、`tests/determinism.rs`、`tests/perf_budget.rs` | 69 个用例落齐 |
| G 跨规格校验 | 7 | 4 | 0 新建（只跑校验器） | 8/8、9/9、31/31、计数口径并列 |
| H 最终验收与交付 | 8 | 4 | 0 新建（报告与证据） | 本机 7 项取证 + CI 7 项登记 + 回滚手册 |
| **合计** | **8** | **37** | design §2.1.3 的 15 个文件全覆盖 | — |

**文件映射核对**：15 个文件 = 1 `lib.rs`（3.1）+ 6 `src/*.rs`（`ulid.rs` 3.1/3.3/3.4、`error.rs` 3.2、`id.rs` 3.5、`text.rs` 4.1、`knowledge.rs` 4.2–4.4、`tree.rs` 5.1–5.4）+ 8 `tests/*.rs`（4.5、4.6、5.5、5.6、6.1–6.5）；另改 2 个脚本（2.1、2.2）、新增 1 份报告 `docs/specs/sc_core_domain/report.md`（L4 文档层，不计入上述 15 个实现文件）。

### 0.6 关键依赖链

```
1 ──► 2 ──► 3.1 ──► 3.2 ──► 3.3 ──► 3.4 ──► 3.5 ──► 3.6
                       │                              │
                       └──────────► 4.1 ──► 4.2 ──► 4.3 ──► 4.4 ──► 4.5 ──► 4.6
                                                          │
                                                          └──► 5.1 ──► 5.2 ──► 5.3 ──► 5.4 ──► 5.5 ──► 5.6
                                                                                                   │
        6.1 ◄── 3.3/3.4      6.2 ◄── 3.5      6.3 ◄── 3.2      6.4 ◄── 3.2/5.4      6.5 ◄── 4.3/5.4
         └──────────────────────────────► 6.6 ──► 7.1 ──► 7.2 ──► 7.3 ──► 7.4 ──► 8.1 ──► 8.2 ──► 8.3 ──► 8.4
```

**串行硬依赖**：2 → 3.1（`sc-core` 未退出骨架集合前，`lib.rs` 一旦出现 `pub mod` 即令 hygiene 判红）；3.2 ↔ 3.3（`error.rs` 持有 `Ulid` 类型、`ulid.rs` 构造 `InvalidId`，同 crate 内互引合法，但两者同时存在才可编译）；4.3 → 4.4（`Kp` 的 `sources` 引用 `SourceId`，`Source` 与 `Kp` 互不依赖，可并行）；5.2 → 5.3 → 5.4（同一 `try_new` 的三阶段，必须累积错误而非短路）。
**可并行**：4.1 与 5.1 无依赖；6.1/6.2/6.3 在 3.6 完成后可并行编写。

---

## 1. 开工基线与链接阻塞登记

### 1.1 基线证据快照（只读，不写文件）

- [x] 记录 T-07 开工基线：9 个 `.rs`、`cargo tree` 1 行、`deps=0`、`external=0`、hygiene 8/0、verify_deps 9/0、unittest 31 OK、SC-E 行数 54，作为后续任务的比对基线

  - 验收（本机）：`find crates -name '*.rs' | wc -l` → `9`；`cargo tree -p sc-core | wc -l` → `1`；`python3 -B -c "import tomllib;d=tomllib.load(open('Cargo.lock','rb'));pk=d['package'];print('lock_packages=%d external=%d'%(len(pk),len([p for p in pk if not p['name'].startswith('sc-')])))"` → `lock_packages=9 external=0`；`grep -c '^| SC-E-' docs/specs/sc_core_domain/spec.md` → `54`
  - 条款/设计：SC-E-48、SC-E-49；SC-A4、SC-A5；design §0.1 F-5–F-7、§2.8.2
  - 回滚：无（只读，不落盘）

### 1.2 复现并登记 `cargo test` 链接阻塞

- [x] 复现 B-13 并写入交付报告的"未验证"栏，明确 `cargo test` 全族在本机不可执行

  - 验收（本机，预期失败）：`cargo test -p sc-core --no-run` → 退出码 `101`，stderr 含 `linking with 'cc' failed: exit status: 72` 与 `sh: /dev/null: Operation not permitted`；`cargo check -p sc-core --all-targets` → 退出码 `0`（证明失败发生在链接阶段而非编译阶段）
  - 条款/设计：SC-A2/A3/A9/A10/A11/A12/A13 的可执行性判定；design §0.3、§2.7.1、V-2
  - 回滚：无（只读）

---

## 2. 解禁 `sc-core` 骨架约束（C-1）

> 目的：`check_skeleton_size` 目前对 9 个成员一律断言"入口 ≤ 15 行且无 `struct/enum/impl/trait/use/const/static` 关键字"。T-07 必须让 `sc-core` 退出该集合，**但不删除断言**，其余 8 个 crate 继续受限（R-5、C-1）。

### 2.1 M-1：把 `sc-core` 从 `SKELETON_PHASE_CRATES` 移出

- [x] 修改 `scripts/check_repo_hygiene.py:17`，把 `SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES)` 改为 `set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core"}`

  - 涉及文件：`scripts/check_repo_hygiene.py`（1 行替换）
  - 验收（本机）：`PYTHONPATH=scripts python3 -B -c "import check_repo_hygiene as h;print(len(h.SKELETON_PHASE_CRATES), 'sc-core' in h.SKELETON_PHASE_CRATES)"` → `8 False`；`python3 -B scripts/check_repo_hygiene.py` → `entries=9 checked=8 violations=0` 且 `SUMMARY passed=8 failed=0`（此刻 `sc-core` 仍 3 行，`files=43`、`I-1=9`）
  - 条款/设计：SC-E-10；C-1；design §1.2.1、§2.8.1 M-1、§2.8.2
  - 回滚：把该行改回 `SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES)`；`checked` 证据随之回到 `checked=9`

### 2.2 M-2：修正 `test_skeleton_phase_crate_can_exit_scope`

- [x] 修改 `scripts/tests/test_repo_hygiene.py:89-103`，把"默认集合包含 `sc-core` 再 `discard`"改为"显式 `add('sc-core')` 造红 → `discard` 断言绿 → `finally` 还原"，**不放宽任何断言**

  - 涉及文件：`scripts/tests/test_repo_hygiene.py`（约 3 行）
  - 验收（本机）：`python3 -B -m unittest discover -s scripts/tests -t scripts` → `Ran 31 tests` / `OK`；`python3 -B -m unittest discover -s scripts/tests -t scripts -p 'test_repo_hygiene.py' -v` → `test_skeleton_phase_crate_can_exit_scope ... ok`
  - 条款/设计：U-6 裁决；C-1；design §2.8.1 M-2（含失败机理四步复现）
  - 回滚：把 `add('sc-core')` 行还原为原始 `original = set(...)` + `discard('sc-core')` 形式（M-1 未回滚时该形态仍成立）

### 2.3 其余 8 个 crate 仍受限的负向验证（mutation）

- [x] 在临时目录注入违规入口，证明 `sc-core` 已豁免而其余 8 个 crate 仍判红（不修改工作区）

  - 验收（本机，两条命令，预期分别为"红"与"绿"）：
    ```
    PYTHONPATH=scripts python3 -B -c "import pathlib,shutil,tempfile,check_repo_hygiene as h;d=pathlib.Path(tempfile.mkdtemp());shutil.copytree('crates',d/'crates');p=d/'crates/sc-parser/src/lib.rs';p.write_text(p.read_text()+'\npub struct Probe;\n');print(h.check_skeleton_size(d))"
    ```
    预期 `(False, 'entries=9 checked=8 violations=1', ['crates/sc-parser/src/lib.rs :: 出现业务关键字 struct'])`；
    同一命令把 `sc-parser` 换成 `sc-core`，预期 `(True, 'entries=9 checked=8 violations=0', [])`。
  - 条款/设计：SC-E-10、R-5；design §1.2.3 R-5、§2.8.2"其余 8 个 crate 的骨架约束仍然生效"
  - 回滚：无（临时目录，自动随进程退出）

---

## 3. ID 与错误底座（`ulid.rs`、`error.rs`、`id.rs`）

> 零第三方（Q-1、Q-2）：Crockford Base32 编解码、128 位比较、单调生成、`Display`/`Error` 全部手写。`error.rs` 与 `ulid.rs` 同 crate 内互引（`DomainError` 持有 `Ulid`，`Ulid::parse` 构造 `InvalidId`）属合法，但必须在 3.2 与 3.3 都完成后才可编译。

### 3.1 `lib.rs` 属性 + `ulid.rs` 数据底座

- [x] 在 `crates/sc-core/src/lib.rs` 保留原 3 行 `//!` 注释并追加 `#![deny(missing_docs)]`、`#![forbid(unsafe_code)]`、`pub mod ulid;`；创建 `crates/sc-core/src/ulid.rs` 的常量与值类型（`ULID_TEXT_LEN`、`CROCKFORD_ALPHABET`、`ULID_TIMESTAMP_MAX`、`Ulid{value:u128}` + 派生 `Clone/Copy/PartialEq/Eq/PartialOrd/Ord/Hash`、`NIL`、6 个 `const fn`）

  - 涉及文件：`crates/sc-core/src/lib.rs`（≤ 40 行）、`crates/sc-core/src/ulid.rs`（≤ 520 行，不含内联测试）
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`cargo clippy -p sc-core --all-targets -- -D warnings` → exit `0`；`grep -c 'pub mod ulid;' crates/sc-core/src/lib.rs` → `1`；`grep -c '^pub const ' crates/sc-core/src/ulid.rs` → `3`（`NIL` 为关联常量，不计入）
  - 条款/设计：SC-E-07、SC-E-09、SC-E-31（类型底座）、SC-E-36；design §2.1.5.1、§2.1.5.2、§2.1.3#2、§2.2.2
  - 回滚：`rm -f crates/sc-core/src/ulid.rs`；`lib.rs` 回滚原文 = 仅保留
    `//! 职责：提供知识点与知识树等领域实体、树操作、FSRS 排程与 ID 规则。` / `//! 组件：A7 领域核心。` / `//! 本 crate 不做：任何 IO、持久化、网络与模型调用，保持为零依赖叶子。`

### 3.2 `error.rs`：20 变体 + `ValidationErrors`

- [x] 创建 `crates/sc-core/src/error.rs`：`DomainError`（20 变体，`#[non_exhaustive]`）、`InvalidIdKind`（`Length/Charset/Overflow/TimestampOverflow`）、`code()/entity()/field()`、手写 `Display`（`<code>: <k>=<v> …`，单行）与 `std::error::Error`（`source()` 恒 `None`）、`Validation` 别名、`ValidationErrors`（唯一构造 `finish()` 内 `sort_by_key` + `dedup`，对外只读）；`lib.rs` 追加 `pub mod error;`

  - 涉及文件：`crates/sc-core/src/error.rs`（≤ 480 行）、`crates/sc-core/src/lib.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -oE '"domain\.[a-z_]+"' crates/sc-core/src/error.rs | sort -u | wc -l` → `20`；`grep -c 'pub enum DomainError' crates/sc-core/src/error.rs` → `1`；`grep -rn 'anyhow' crates/sc-core/src | wc -l` → `0`
  - 条款/设计：SC-E-08、SC-E-41、SC-E-42、SC-E-43、SC-E-44、SC-E-46；U-1（20 变体）、U-8（构造期截断）、U-10（强类型 `kind`）；design §2.4.1–§2.4.3、§2.1.7、V-3
  - 回滚：`rm -f crates/sc-core/src/error.rs` + 移除 `lib.rs` 的 `pub mod error;`

### 3.3 `ulid.rs` 编解码 + 4 个内联用例

- [x] 补齐 `Ulid::from_parts/parse/to_text`、`Display`（26 字符大写）、`Debug`（同 Display 形）、`FromStr`（`Err = DomainError`）；解码严格按"长度 → 字符集 → 首字符 > `7` → 数值还原"顺序，不做 `O→0`/`I→1` 容错；`parse` **不拒绝 Nil**；内联 `#[cfg(test)]` 4 用例（时间戳 `0`、`2^48-1`、随机全 `0xFF`、首字符 `7`）

  - 涉及文件：`crates/sc-core/src/ulid.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`cargo clippy -p sc-core --all-targets -- -D warnings` → exit `0`；`grep -c '#\[test\]' crates/sc-core/src/ulid.rs` → `4`；`grep -rnE 'std::fs|std::env|SystemTime::now' crates/sc-core/src/ulid.rs | wc -l` → `0`；运行结果 **仅 CI**：`cargo test -p sc-core --lib ulid` 本机 `exit 101`
  - 条款/设计：SC-E-31、SC-E-32、SC-E-33、SC-E-34、SC-E-35、SC-E-36；design §2.1.5.1、§2.1.5.2、§2.6.1（内联 4 例）
  - 回滚：反向补丁移除新增的 `impl` 块与内联测试模块（保留 3.1 的类型底座）

### 3.4 `ulid.rs`：`UlidGenerator` 单调生成

- [x] 实现 `UlidGenerator{last_ms: Option<u64>, last_random: u128}` 与 `new/generate/last_timestamp_ms`：判定顺序 `TimestampOverflow → ClockWentBackwards → ms > last_ms → ms == last_ms 时取 max(randomness, last+1)`，`last_random == 2^80-1` 时进位时间戳，进位再加超出 `2^48-1` 报 `TimestampOverflow`；不等待、不重试、不读时钟

  - 涉及文件：`crates/sc-core/src/ulid.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub fn generate' crates/sc-core/src/ulid.rs` → `1`；`grep -c 'pub fn last_timestamp_ms' crates/sc-core/src/ulid.rs` → `1`；行为断言 **仅 CI**（6.1）
  - 条款/设计：SC-E-37、SC-E-38、SC-E-51、SC-E-54；Q-10；design §2.1.5.3（状态机与判定顺序）
  - 回滚：移除 `UlidGenerator` 结构与 `impl` 块

### 3.5 `id.rs`：三个独立 newtype + 类型隔离

- [x] 创建 `crates/sc-core/src/id.rs`：`KpId` / `NodeId` / `SourceId`（`#[repr(transparent)]`，字段私有），各提供 `new/from_parts/parse/as_ulid/to_text`，`new/parse` 对 Nil 返回 `NilIdForbidden{entity}`；**不提供**任何互转 `From`/`Into`；`KpId` 文档内放 1 个 `compile_fail` 块 + 1 个正向可编译块；`lib.rs` 追加 `pub mod id;`

  - 涉及文件：`crates/sc-core/src/id.rs`（≤ 260 行）、`crates/sc-core/src/lib.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub struct' crates/sc-core/src/id.rs` → `3`；`grep -rnE 'impl From<(KpId|NodeId|SourceId)>' crates/sc-core/src/id.rs | wc -l` → `0`；`grep -c 'compile_fail' crates/sc-core/src/id.rs` → `1`；`cargo test -p sc-core --doc` **仅 CI**（本机 `exit 101`）
  - 条款/设计：SC-E-39、SC-E-40；U-10；design §2.2.4、§2.6.5（含"正反对照"局限说明）
  - 回滚：`rm -f crates/sc-core/src/id.rs` + 移除 `lib.rs` 的 `pub mod id;`

### 3.6 边界静态断言（本机可执行的 SC-A6/A8 子集）

- [x] 对 `src` 全量执行禁用符号与 nightly 扫描，并确认无 `pub use` 顶层重导出

  - 涉及文件：`crates/sc-core/src/**/*.rs`
  - 验收（本机）：`grep -rnE 'std::fs|std::net|std::process|std::env|SystemTime::now|Instant::now|reqwest|tokio|tauri|anyhow|static mut' crates/sc-core/src | wc -l` → `0`；`grep -rn '#!\[feature' crates/sc-core/src | wc -l` → `0`；`grep -rn 'pub use' crates/sc-core/src | wc -l` → `0`；`grep -rnE '\bunsafe \{' crates/sc-core/src | wc -l` → `0`
  - 条款/设计：SC-E-06、SC-E-45（本切片无外部错误入口，扫描应为 0）、SC-E-50、SC-E-51；design §2.5.1–§2.5.3、D-1
  - 回滚：无（只读检查）

---

## 4. 文本归一化与知识点（`text.rs`、`knowledge.rs`）

### 4.1 `text.rs`：5 个 `pub(crate)` 原语 + 6 个内联用例

- [x] 创建 `crates/sc-core/src/text.rs`（`pub(crate) mod text;`）：`trim`、`char_count`（`chars().count()`）、`fold_case`（`to_lowercase()`，U-5）、`collapse_whitespace`（内部连续空白折叠为单空格）、`truncate_display`（`c ≤ 32` 原样；`c ≥ 33` 取前 32 个 `char` + `…`，输出 33 字符）；内联 6 用例（截断 32/33、多字节计数、空白折叠、小写映射、trim）

  - 涉及文件：`crates/sc-core/src/text.rs`（≤ 200 行）、`crates/sc-core/src/lib.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub(crate) fn' crates/sc-core/src/text.rs` → `5`；`grep -c '#\[test\]' crates/sc-core/src/text.rs` → `6`；`grep -rn '^pub fn' crates/sc-core/src/text.rs | wc -l` → `0`；运行结果 **仅 CI**
  - 条款/设计：SC-E-05、SC-E-16、SC-E-17、SC-E-51；U-5、U-8；design §2.1.3#5、§2.4.2 截断规则、D-2
  - 回滚：`rm -f crates/sc-core/src/text.rs` + 移除 `lib.rs` 的 `pub(crate) mod text;`

### 4.2 `knowledge.rs`：8 个常量 + 标量类型

- [x] 创建 `crates/sc-core/src/knowledge.rs`：8 个 `MAX_*` 常量、`KP_TYPE_ALLOWED`、`KpType`（4 值，`parse` 区分大小写精确匹配）、`Difficulty`（`new(u8)` 仅 `1..=5`，`MIN/MAX`）、`Tag`（`parse` = trim → 空白折叠 → 小写 → 长度 1–50）；`lib.rs` 追加 `pub mod knowledge;`

  - 涉及文件：`crates/sc-core/src/knowledge.rs`（≤ 620 行，含 4.3/4.4）、`crates/sc-core/src/lib.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -oE 'pub const MAX_[A-Z_]+' crates/sc-core/src/knowledge.rs | sort -u | wc -l` → `8`；`grep -c 'pub enum KpType' crates/sc-core/src/knowledge.rs` → `1`
  - 条款/设计：SC-E-14、SC-E-15、SC-E-17；design §2.1.6.2 KP-5/KP-6/KP-11/KP-12、§2.2.5、§6.5
  - 回滚：`rm -f crates/sc-core/src/knowledge.rs` + 移除 `lib.rs` 的 `pub mod knowledge;`

### 4.3 `knowledge.rs`：`Kp` 校验流水线（KP-1…KP-18）

- [x] 实现 `SourceQuoteInput`/`KpInput`/`SourceQuote`/`Kp` 与 `validate`/`try_new` + getter：三阶段（标量 → 集合 → 跨字段）**全部执行完毕**，错误累积不短路；别名 5 步归一（trim → 丢空 → 小写 → 去重 → 码点升序）且归一后不得等于规范名；标签 5 步归一；`sources` 1–50、`quote` 1–2000、`SourceId` 重复**不静默去重**；`updated_at_ms < created_at_ms` → `TimestampOrder`；`created_at_ms > 2^48-1` → `InvalidId{TimestampOverflow}`

  - 涉及文件：`crates/sc-core/src/knowledge.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`cargo clippy -p sc-core --all-targets -- -D warnings` → exit `0`；`grep -c 'pub fn try_new' crates/sc-core/src/knowledge.rs` → `1`；`grep -c 'pub fn validate' crates/sc-core/src/knowledge.rs` → `1`；`grep -c 'sort_by' crates/sc-core/src/knowledge.rs` → `≥ 2`；行为断言 **仅 CI**（4.5/4.6）
  - 条款/设计：SC-E-04、SC-E-11、SC-E-12、SC-E-13、SC-E-16、SC-E-18、SC-E-19、SC-E-20；§6.1-1…§6.1-11；design §2.1.6.1、§2.1.6.2、§2.2.5
  - 回滚：移除 `KpInput`/`Kp`/`SourceQuote` 与其 `impl`，保留 4.2 的标量类型

### 4.4 `knowledge.rs`：`Source` 实体（§6.4 八类约束）

- [x] 实现 `SourcePlatform`（4 值，区分大小写）、`SOURCE_PLATFORM_ALLOWED`、`SourceInput`/`Source` + `try_new`：平台封闭、`url` 前缀 `http://`/`https://` 且长度 1–2,048、`LocalFile`/`Screenshot` 允许空 `url`、`title ≤ 300`（trim 空按未提供）、`author ≤ 100`、`captured_at_ms ≤ 2^48-1`、`content_hash` 1–128、`id` 非 Nil

  - 涉及文件：`crates/sc-core/src/knowledge.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub enum SourcePlatform' crates/sc-core/src/knowledge.rs` → `1`；`grep -c 'SOURCE_PLATFORM_ALLOWED' crates/sc-core/src/knowledge.rs` → `≥ 2`（定义 + 使用）；行为断言 **仅 CI**
  - 条款/设计：§6.4-1…-7（**无 EARS 条款**，V-4）、SC-E-40（Nil）；U-2 裁决；design §2.1.6.3 S-1…S-8
  - 回滚：移除 `Source` 相关类型与 `impl`

### 4.5 `tests/kp_rules.rs`：前 7 个用例（SC-A9-1/2/3）

- [x] 创建 `crates/sc-core/tests/kp_rules.rs` 的前 7 个 `#[test]`：`empty_canonical_name`（`""`/`"   "`/`"\t\n"` → `EmptyField{field:"kp.canonical_name"}`）、`blank_definition`、`canonical_name_len_200_ok`、`canonical_name_len_201_err`（`actual=201`）、`kp_type_all_legal`（4 值）、`kp_type_illegal`（`""`/`"概念"`/`"Other"`/`"concept"` → `InvalidEnumValue`）、`difficulty_bounds`（`1/5` Ok、`0/6` Err；`-1` 以"`u8` 不可表达"登记，不伪造用例）

  - 涉及文件：`crates/sc-core/tests/kp_rules.rs`（≤ 420 行，全 14 例）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/kp_rules.rs` → `7`；运行 **仅 CI**：`cargo test -p sc-core --test kp_rules`
  - 条款/设计：SC-E-11、SC-E-12、SC-E-13、SC-E-14、SC-E-15；SC-A9-1/-2/-3；design §2.6.2、§2.6.8 口径注意 1/2
  - 回滚：`rm -f crates/sc-core/tests/kp_rules.rs`（若 4.6 已执行，先回滚 4.6 的 7 例）

### 4.6 `tests/kp_rules.rs`：后 7 个用例（SC-A9-4/5 + 上限 + 聚合）

- [x] 追加 7 个 `#[test]`：`alias_normalization`（`[" 增长 ","GROWTH","growth",""]` → `["growth","增长"]`）、`tag_normalization`（空标签 → `EmptyField{field:"kp.tags[]"}`；无空标签 → `["ai","machine learning"]`）、`alias_equals_canonical`、`sources_empty`、`quote_length_bounds`（`0/1/2000/2001`）、`duplicate_source_id`（错误中 `id` 等于重复值、`occurrences` 类断言不适用）、`multi_error_and_limits`（3 违规 `errors.len()==3` + 定义 4000/4001 + 别名 20/21 + 标签 20/21 + 来源 50/51 + `TimestampOrder`）

  - 涉及文件：`crates/sc-core/tests/kp_rules.rs`
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/kp_rules.rs` → `14`；运行 **仅 CI**
  - 条款/设计：SC-E-04、SC-E-16、SC-E-17、SC-E-18、SC-E-19、SC-E-20；`TimestampOrder`（V-3）；SC-A9-4/-5；design §2.6.2、§2.6.6
  - 回滚：删除本任务追加的 7 个 `#[test]` 块

---

## 5. 知识树（`tree.rs`）

### 5.1 `tree.rs`：常量 + `NodeInput` + 节点本地校验（N-1…N-8）

- [x] 创建 `crates/sc-core/src/tree.rs`：`MAX_DEPTH=32`、`MAX_TREE_NODES=10_000`、`MAX_NODE_TITLE_CHARS=200`、`NodeInput`（含 `declared_root: bool`）、`KnowledgeNode`（6 私有字段）；`try_new` 校验标题非空/≤200、`parent_id != Some(id)`、`depth` 声明值 `1..=32`、`path` 非空且末元素 = `id` 且 `len == depth`、Nil 拒绝、`declared_root && parent_id.is_some()` → `RootHasParent`；`is_root()` 由 `parent_id.is_none()` 派生；`lib.rs` 追加 `pub mod tree;`

  - 涉及文件：`crates/sc-core/src/tree.rs`（≤ 660 行，含 5.2–5.4）、`crates/sc-core/src/lib.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub const MAX_' crates/sc-core/src/tree.rs` → `3`；`grep -c 'declared_root' crates/sc-core/src/tree.rs` → `≥ 2`；`grep -c 'pub fn is_root' crates/sc-core/src/tree.rs` → `1`
  - 条款/设计：SC-E-21、SC-E-22、SC-E-24、SC-E-27、SC-E-28、SC-E-40；U-3、U-4；design §2.1.6.4 N-1…N-8、D-3、D-8、§2.2.6
  - 回滚：`rm -f crates/sc-core/src/tree.rs` + 移除 `lib.rs` 的 `pub mod tree;`

### 5.2 `tree.rs`：树阶段 A（规模 / 重复 ID / 父存在 / 自环）

- [x] 实现 `KnowledgeTree::try_new` 的阶段 A：节点数 > 10,000 → `TreeTooLarge{count,max:10000}`；按 `NodeId` 排序后线性扫描重复 → `DuplicateId{entity:"node",id,occurrences}`（真实出现次数）；父 ID 不存在 → `ParentMissing{node_id,parent_id}`；`parent == self` → `SelfParent`；两阶段（逐节点本地校验 + 全树结构）错误**合并返回**

  - 涉及文件：`crates/sc-core/src/tree.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'pub fn try_new' crates/sc-core/src/tree.rs` → `≥ 2`（节点 + 树）；`grep -c 'binary_search_by_key' crates/sc-core/src/tree.rs` → `≥ 1`（父查找不用 `HashMap`）；行为断言 **仅 CI**（5.6）
  - 条款/设计：SC-E-23、SC-E-24、SC-E-30；§6.3-1/-5；design §2.1.6.5 T-1/T-2/T-3/T-4、§2.1.7
  - 回滚：移除 `KnowledgeTree::try_new` 的阶段 A 逻辑（保留结构与签名，返回 `unimplemented` 不可接受，需整体回退到 5.1）

### 5.3 `tree.rs`：树阶段 B（环检测 / 深度 / 路径）

- [x] 实现迭代式上溯（复用单个 `Vec`，**不递归**）：每步二分查父；命中访问集 → `CycleDetected{node_id,ancestor_id,path}`（`path` 首尾相同）；环检测**先于**深度判定（长环不得误报 `DepthExceeded`）；步数 > 33 且未见根 → `DepthExceeded{node_id,depth:真实链长,max:32}`；真实链长 ≠ 声明 `depth` 或 ≠ 声明 `path` → `PathMismatch`

  - 涉及文件：`crates/sc-core/src/tree.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c 'CycleDetected' crates/sc-core/src/tree.rs` → `≥ 1`；`grep -c 'visited' crates/sc-core/src/tree.rs` → `≥ 2`；`grep -cE 'fn .*cycle|CycleDetected' crates/sc-core/src/tree.rs` → `≥ 1`；行为断言 **仅 CI**
  - 条款/设计：SC-E-25、SC-E-27、SC-E-28；§6.6 行 5/6/7（无间接环 / 路径与父链一致 / 可达根）；design §2.1.6.5 T-5…T-8 与"环优先于深度"要点
  - 回滚：移除阶段 B，保留阶段 A（此时 5.6 的环用例会失败，属预期中间态）

### 5.4 `tree.rs`：树阶段 C（同级标题唯一 + 读取 API）

- [x] 实现同级标题归一（trim + 小写映射）唯一 → `DuplicateSiblingTitle{parent_id,title}`（每组 1 条；根节点归入同组）、`children_of` 按 `(order_key, NodeId)` 升序、`roots`/`get`/`path_of`/`len`/`is_empty`

  - 涉及文件：`crates/sc-core/src/tree.rs`
  - 验收（本机）：`cargo check -p sc-core --all-targets` → exit `0`；`cargo clippy -p sc-core --all-targets -- -D warnings` → exit `0`；`grep -c 'pub fn children_of' crates/sc-core/src/tree.rs` → `1`；`grep -c 'pub fn roots' crates/sc-core/src/tree.rs` → `1`；`grep -rn 'HashMap' crates/sc-core/src/tree.rs | wc -l` → `0`
  - 条款/设计：SC-E-26、SC-E-29、SC-E-52；Q-4（多根）；design §2.1.6.5 T-9/T-10/T-11、D-6、§2.2.6
  - 回滚：移除阶段 C 与读取 API（保留 5.2/5.3 的校验）

### 5.5 `tests/node_rules.rs`：6 个用例

- [x] 创建 `crates/sc-core/tests/node_rules.rs`（6 个 `#[test]`）：`blank_title`（`""`/`"  "` Err、`"增长"` Ok）、`title_len_200_ok`、`title_len_201_err`、`root_with_parent`（`declared_root=true` + `parent_id=Some` → `RootHasParent`）、`depth_32_ok`、`depth_33_err`（`DepthExceeded{depth:33,max:32}`）

  - 涉及文件：`crates/sc-core/tests/node_rules.rs`（≤ 200 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/node_rules.rs` → `6`；运行 **仅 CI**
  - 条款/设计：SC-E-21、SC-E-22、SC-E-28；§6.2-3；SC-A9-6；design §2.6.1、§2.6.2
  - 回滚：`rm -f crates/sc-core/tests/node_rules.rs`

### 5.6 `tests/tree_rules.rs`：11 个用例

- [x] 创建 `crates/sc-core/tests/tree_rules.rs`（11 个 `#[test]`）：`duplicate_node_id_occurrences_2`、`duplicate_node_id_occurrences_3`、`parent_missing`（两个 ID 均出现、恰 1 条）、`duplicate_sibling_title_same_parent`（`"Python"` vs `" python "`）、`duplicate_sibling_title_diff_parent_ok`、`path_tampered_middle`、`path_tampered_length`、`self_loop`、`mutual_loop`（A↔B）、`three_node_cycle`（A→B→C→A，`path` 首尾相同）、`multi_root_and_tree_too_large`（多根 Ok + 10,001 → `TreeTooLarge`）

  - 涉及文件：`crates/sc-core/tests/tree_rules.rs`（≤ 460 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/tree_rules.rs` → `11`；运行 **仅 CI**
  - 条款/设计：SC-E-23、SC-E-25、SC-E-26、SC-E-27、SC-E-30；SC-A9-7/-8；§6.3-5/-6；design §2.6.1、§2.6.2
  - 回滚：`rm -f crates/sc-core/tests/tree_rules.rs`

---

## 6. 测试矩阵补齐

### 6.1 `tests/ulid_vectors.rs`：8 个用例（SC-A11）

- [x] 创建 `crates/sc-core/tests/ulid_vectors.rs`：32 组固定向量（4 时间戳 × 4 随机值 + 16 组 SplitMix64 伪随机）往返；大小写混合解析等价；`Ord` = 整数序 = 文本字典序（1,000 对）；`Eq`/`Hash` 一致；同毫秒 1,000 次严格递增；`2^80-1` 后时间戳 +1；时钟回拨 `ClockWentBackwards{last_ms:1000,injected_ms:999}`；Nil 文本 26 个 `0`（`is_nil()` 真、`to_text()` 26 位）

  - 涉及文件：`crates/sc-core/tests/ulid_vectors.rs`（≤ 320 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/ulid_vectors.rs` → `8`；`grep -rnE 'std::fs|std::net|std::process|std::env' crates/sc-core/tests/ulid_vectors.rs | wc -l` → `0`；运行 **仅 CI**：`cargo test -p sc-core --test ulid_vectors -- --nocapture` → `vectors=32 monotonic=1000 backwards=ok`
  - 条款/设计：SC-E-31、SC-E-35、SC-E-36、SC-E-37、SC-E-38；SC-A11；design §2.6.3、§2.6.4、§2.6.7
  - 回滚：`rm -f crates/sc-core/tests/ulid_vectors.rs`

### 6.2 `tests/id_rules.rs`：7 个用例（SC-A9-9 + SC-E-39 正向）

- [x] 创建 `crates/sc-core/tests/id_rules.rs`（7 个 `#[test]`）：`length_0_25_27`（`actual` 正确）、`charset_i_l_o_u`（`position` 0 基）、`charset_symbol_and_space`、`first_char_overflow`（`8/9/Z` Err、`0/7` Ok）、`nil_forbidden_kp`、`nil_forbidden_node_source`（`entity` 分别为 `node`/`source`）、`type_isolation_positive`（三个 newtype 各自构造、`as_ulid`/`to_text` 往返，证明正向可编译）

  - 涉及文件：`crates/sc-core/tests/id_rules.rs`（≤ 220 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/id_rules.rs` → `7`；运行 **仅 CI**：`cargo test -p sc-core --test id_rules` → 7 passed
  - 条款/设计：SC-E-32、SC-E-33、SC-E-34、SC-E-39、SC-E-40；SC-A9-9、SC-A13（负向部分见 8.2）；U-10；design §2.6.2、§2.6.5
  - 回滚：`rm -f crates/sc-core/tests/id_rules.rs`

### 6.3 `tests/error_contract.rs`：6 个用例

- [x] 创建 `crates/sc-core/tests/error_contract.rs`（6 个 `#[test]`）：`all_codes_prefix_and_count`（`ALL_CODES` 20 项、每项 `domain.` 前缀）、`codes_unique`（排序后相邻不等）、`display_single_line`（20 变体不含 `\n`/`\r`）、`source_is_none`、`truncation_le_33`（500 字符 alias → 片段 ≤ 33）、`locatable`（每变体 `field()` 非空或 ID/索引载荷非空）

  - 涉及文件：`crates/sc-core/tests/error_contract.rs`（≤ 300 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/error_contract.rs` → `6`；`grep -o '"domain\.' crates/sc-core/tests/error_contract.rs | wc -l` → `≥ 20`（`ALL_CODES`）；运行 **仅 CI**
  - 条款/设计：SC-E-05、SC-E-08、SC-E-41、SC-E-42、SC-E-43、SC-E-46；U-1（20 变体，与 §5.4.3 的 18 条差集 = 2，须在报告中写明）；design §2.4.1–§2.4.3、§2.6.6、V-3
  - 回滚：`rm -f crates/sc-core/tests/error_contract.rs`

### 6.4 `tests/determinism.rs`：4 个用例（SC-A10，FNV-1a 64）

- [x] 创建 `crates/sc-core/tests/determinism.rs`（4 个 `#[test]`）：`fnv1a64_runs_100_unique`（同一 Kp 违规输入重复 100 次，错误序列指纹单一，输出 `fnv1a64=<hex> runs=100`）、`shuffled_input_same_output`（节点乱序输入同一结果）、`children_order_stable`（`order_key` 相同按 `NodeId` 升序）、`error_order_stable`（多错误排序键稳定）；`fnv1a64` 为本文件内私有 `fn`（12 行，种子固定）

  - 涉及文件：`crates/sc-core/tests/determinism.rs`（≤ 240 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[test\]' crates/sc-core/tests/determinism.rs` → `4`；`grep -c 'fnv1a64' crates/sc-core/tests/determinism.rs` → `≥ 2`；运行 **仅 CI**：`cargo test -p sc-core --test determinism -- --nocapture` → 单行 `fnv1a64=… runs=100`
  - 条款/设计：SC-E-03、SC-E-29、SC-E-44、SC-E-52；SC-A10；U-7 裁决（**不得写 `sha256=`**，V-9）；design §2.6.7、§2.1.7、D-5/D-6
  - 回滚：`rm -f crates/sc-core/tests/determinism.rs`

### 6.5 `tests/perf_budget.rs`：3 个 `#[ignore]` 用例（SC-A12）

- [x] 创建 `crates/sc-core/tests/perf_budget.rs`（3 个用例全部 `#[ignore]`）：`perf_single_kp_p95`（固定语料重复 1,000 次取 p95，输出 `p95_ms=<实测> budget_ms=1`）、`perf_tree_10k`（10,000 节点结构校验，输出 `tree_10k_ms=<实测> budget_ms=50`）、`perf_report_lines`（自检 `budget_ms` 常量分别为 `1`/`50`，并在超预算时 panic，不以"两行输出齐全"跨用例断言）

  - 涉及文件：`crates/sc-core/tests/perf_budget.rs`（≤ 260 行）
  - 验收（本机编译级）：`cargo check -p sc-core --all-targets` → exit `0`；`grep -c '#\[ignore\]' crates/sc-core/tests/perf_budget.rs` → `3`；运行 **仅 CI**：`cargo test -p sc-core --release perf_ -- --ignored --nocapture` → `p95_ms<=1`、`tree_10k_ms<=50`
  - 条款/设计：SC-E-01、SC-E-02；SC-A12；**口径修正**：design §2.7.1 的 `cargo test … perf_ -- --nocapture` 缺 `--ignored`，`#[ignore]` 用例会被跳过，本清单补 `--ignored`（附录 C-P1）
  - 回滚：`rm -f crates/sc-core/tests/perf_budget.rs`

### 6.6 69 用例计数与测试副作用扫描

- [x] 汇总 10 个测试载体（8 集成 + 2 内联）的 `#[test]` 数量至 69，并扫描测试侧 IO/进程符号

  - 涉及文件：`crates/sc-core/src/ulid.rs`、`crates/sc-core/src/text.rs`、`crates/sc-core/tests/*.rs`
  - 验收（本机）：`grep -rho '#\[test\]' crates/sc-core/src crates/sc-core/tests | wc -l` → `69`；`grep -rnE 'std::fs|std::net|std::process|std::env|TcpStream|File::|Command::' crates/sc-core/tests | wc -l` → `0`；`cargo test -p sc-core -- --list` **仅 CI**（本机 `exit 101`），期望 69 条 `: test`
  - 条款/设计：SC-E-53；SC-A2、SC-A3；design §2.6.1（69 = 59 集成 + 10 内联）、§2.6.8
  - 回滚：无（只读统计；用例本身由 4.5–6.5 各自回滚）

---

## 7. 跨规格校验与计数口径

### 7.1 仓库卫生复核（hygiene 8/8，`checked=8`，`I-1=23`）

- [x] 全量源码落盘后复跑卫生校验，确认 `sc-core` 退出骨架集合后其余断言仍全绿

  - 涉及文件：0 新建（只跑校验器）
  - 验收（本机）：`python3 -B scripts/check_repo_hygiene.py` → `SUMMARY passed=8 failed=0`；`check_skeleton_size` 证据为 `entries=9 checked=8 violations=0`；`check_file_whitelist` 为 `files=57 violations=0`（43 + 14 个新 `.rs`）；`I-1 rust_sources=23`、`I-2 tool_sources=16`、`I-3 non_rust_sources=16 all_in=tool_layer`、`I-4 forbidden_hits=0`
  - 条款/设计：SC-E-10、SC-E-06；C-1、C-2；design §2.8.2（计数表）、§2.8.4
  - 回滚：无（只读）；若判红，先按 `details` 定位到对应任务回滚

### 7.2 依赖方向与零第三方复核（9/9，`edges=21`）

- [x] 复跑依赖校验并确认 `sc-core` 出度 0、无 dev/build 边、无外部包

  - 涉及文件：0 新建（只跑校验器）
  - 验收（本机）：`python3 -B scripts/verify_deps.py` → `SUMMARY passed=9 failed=0`、`allowed=21 actual=21`、`core_sc_deps=0`、`external=0`、`dev_edges=0 build_edges=0`、`CONTRACT_SHA256=1a813c76…5dcdc9`；`cargo tree -p sc-core | wc -l` → `1`；`python3 -B -c "import tomllib;d=tomllib.load(open('Cargo.lock','rb'));pk=d['package'];print(len(pk), len([p for p in pk if not p['name'].startswith('sc-')]))"` → `9 0`
  - 条款/设计：SC-E-48、SC-E-49；SC-A4、SC-A5、SC-A14；Q-1（不引入 `ulid`）；design §1.2.2、§2.5.2 A-1…A-6
  - 回滚：无（只读）；`edges=21` 与 `external=0` 任一变化即判定 T-07 越界，需回滚引入依赖的任务

### 7.3 校验器自测 31/31 全绿

- [x] 复跑 Python 轨自测，确认 C-1 的两处脚本改动未降低覆盖

  - 涉及文件：0 新建
  - 验收（本机）：`python3 -B -m unittest discover -s scripts/tests -t scripts` → `Ran 31 tests` / `OK`（退出码 0）
  - 条款/设计：C-1；U-6；design §0.3、§2.8.1 M-2
  - 回滚：无（只读）；任一失败即回滚 2.1/2.2 并重跑

### 7.4 三行口径报告（I-1 基线 / 当前并列）

- [x] 在交付报告写明三项跨规格口径，不改 T-06 任何文件

  - 涉及文件：0 新建（报告文字）
  - 验收（本机）：`grep -c 'T-06 基线 9' docs/specs/sc_core_domain/report.md` → `≥ 1` 且 `grep -c 'I-1 rust_sources=23' docs/specs/sc_core_domain/report.md` → `≥ 1`；`shasum -a 256 docs/specs/workspace_skeleton/spec.md` → `49815440…7aea4d8`（与 0.1 B-14 一致）；`shasum -a 256 .codeartsdoer/specs/workspace_skeleton/spec.md` → 同一值
  - 条款/设计：C-2、C-5、Q-9、Q-11；U-9；design §2.8.3、§2.8.4（三行：I-1 23 / `checked=8` / `unused_crate_dependencies` 未启用）
  - 回滚：无（只读 + 报告文字）

---

## 8. 最终验收与交付

### 8.1 本机 7 项 SC-A 取证

- [x] 逐条执行本机可执行的 7 项验收并记录命令原文、退出码、计数

  - 涉及文件：0 新建
  - 验收（本机）：
    - SC-A1：`grep -c '^| SC-E-' docs/specs/sc_core_domain/spec.md` → `54`
    - SC-A4：`cargo tree -p sc-core | wc -l` → `1`（无第二个 `sc-`）
    - SC-A5：`deps=0`、`lock_third_party=0`（命令见 7.2）
    - SC-A6：0.1 的 grep 命令 → `0`
    - SC-A7：`cargo fmt --all -- --check && cargo clippy -p sc-core --all-targets -- -D warnings` → exit `0`
    - SC-A8：`grep -rn '#!\[feature' crates/sc-core/src | wc -l` → `0`
    - SC-A14：`python3 -B scripts/verify_deps.py` → `passed=9 failed=0`、`edges=21`
  - 条款/设计：SC-A1/A4/A5/A6/A7/A8/A14；design §2.7.1"本机"栏
  - 回滚：无（只读）

### 8.2 仅 CI 7 项登记（不得写"通过"）

- [x] 登记 7 项依赖链接环境的验收，并给出各自的 CI 命令与预期输出形态

  - 涉及文件：0 新建
  - 验收（**仅 CI**，本机 `exit 101`）：`cargo test -p sc-core`（SC-A2，`0 failed`）、`cargo test -p sc-core -- --list`（SC-A3，69 条）、`cargo test -p sc-core --test kp_rules --test node_rules --test tree_rules --test id_rules --test error_contract`（SC-A9，9 组边界全断言语义正确）、`cargo test -p sc-core --test determinism -- --nocapture`（SC-A10，`fnv1a64=<hex> runs=100`）、`cargo test -p sc-core --test ulid_vectors -- --nocapture`（SC-A11，`vectors=32 monotonic=1000 backwards=ok`）、`cargo test -p sc-core --release perf_ -- --ignored --nocapture`（SC-A12，`p95_ms<=1`、`tree_10k_ms<=50`）、`cargo test -p sc-core --doc`（SC-A13，负向失败 + 正向通过）
  - 条款/设计：SC-A2/A3/A9/A10/A11/A12/A13；U-9、U-7；V-2、V-9；design §2.7.1"CI"栏、§2.7.2
  - 回滚：无（只读登记）

### 8.3 回滚手册与反向补丁演练

- [x] 输出"文件 → 回滚动作"一览表，并对脚本改动做 `git apply -R --check` 演练（不改工作区）

  - 涉及文件：`crates/sc-core/src/*.rs`（7）、`crates/sc-core/tests/*.rs`（8）、`scripts/check_repo_hygiene.py`、`scripts/tests/test_repo_hygiene.py`
  - 验收（本机）：`git diff -- scripts/check_repo_hygiene.py | git apply -R --check; echo $?` → `0`（仅演练，不实际应用）；`find crates -name '*.rs' | wc -l` → `23`（9 − 1 + 7 + 8）；`git status --short` 中新增项只含 `.rs`（无 `.js/.ts/.py` 等）
  - 条款/设计：SC-E-10；0.4 全局回滚约定；design §2.12 第 1 条
  - 回滚：无（演练使用 `--check`，不落地）

### 8.4 交付报告与未验证项登记

- [x] 输出 T-07 交付报告：54 条 SC-E 覆盖、69 用例分布、7 项本机证据、7 项 CI 待验、全部偏差与未验证项，**不得把 T-07 标"完成"**

  - 涉及文件：`docs/specs/sc_core_domain/report.md`（报告，L4 文档层，不计入 design §2.1.3 的 15 个实现文件）
  - 验收（本机）：报告含 `ears=54 verified=<n> ci_pending=7` 三列；含 V-1…V-12 与 U-1…U-10 的逐条登记；`grep -c 'V-[0-9]' docs/specs/sc_core_domain/report.md` → `≥ 12`
  - 条款/设计：SC-E-02（超限须记录实测）、SC-E-42（18 vs 20 差集 = 2）、SC-E-47（不适用）、SC-E-54；V-1…V-12、U-9；design §2.10、§2.11、§2.12
  - 回滚：无

---

## 附录 A SC-E 覆盖矩阵（54 条，与 spec 附录 A 一一对应）

| SC-E | 摘要（简） | 主落点任务 | 验证 | 本机/CI |
| --- | --- | --- | --- | --- |
| SC-E-01 | 单实体 1 ms / 万节点 50 ms | 4.3、5.3、6.5 | SC-A12 | CI |
| SC-E-02 | 超限须记录实测 | 6.5、8.4 | SC-A12 输出行 | CI |
| SC-E-03 | 相同输入逐字节确定 | 3.2、6.4 | `determinism` | CI |
| SC-E-04 | 一次返回全部违规 | 3.2、4.3、4.6 | `multi_error_and_limits` | CI |
| SC-E-05 | 原文截断 ≤ 32 + `…` | 4.1、3.2、6.3 | `truncation_le_33` | CI |
| SC-E-06 | 无凭据 / 无 endpoint / 无 URL 字面量 | 3.6、7.1 | SC-A6 + hygiene | 本机 |
| SC-E-07 | 公共 API 必须 `///` | 3.1–5.4 | SC-A7（`missing_docs`） | 本机 |
| SC-E-08 | 错误码稳定 | 3.2、6.3 | `codes_unique` | CI |
| SC-E-09 | edition 2024 / MSRV 1.85 / 无 nightly | 0.1、3.1、8.1 | SC-A7/A8 | 本机 |
| SC-E-10 | 只新增 L1 层 `.rs` | 2.1、8.3 | `check_file_whitelist` | 本机 |
| SC-E-11 | 规范名为空 → `EmptyField` | 4.3、4.5 | SC-A9-1 | CI |
| SC-E-12 | 规范名 > 200 → `FieldTooLong` | 4.3、4.5 | SC-A9-2 | CI |
| SC-E-13 | 定义必填非空 | 4.3、4.5 | SC-A9-1 | CI |
| SC-E-14 | 类型枚举封闭 | 4.2、4.5 | SC-A9-3 | CI |
| SC-E-15 | 难度 1–5 | 4.2、4.5 | SC-A9-3 | CI |
| SC-E-16 | 别名归一为有序去重集合 | 4.1、4.3、4.6 | SC-A9-4 | CI |
| SC-E-17 | 标签归一为有序去重集合 | 4.1、4.2、4.6 | SC-A9-4 | CI |
| SC-E-18 | 至少 1 条来源 | 4.3、4.6 | SC-A9-5 | CI |
| SC-E-19 | 引用 1–2000 字符 | 4.3、4.6 | SC-A9-5 | CI |
| SC-E-20 | 同一 Kp 内 `SourceId` 唯一 | 4.3、4.6 | SC-A9-5 | CI |
| SC-E-21 | 节点标题非空 | 5.1、5.5 | SC-A9-6 | CI |
| SC-E-22 | 根节点父为空 | 5.1、5.5 | SC-A9-6 | CI |
| SC-E-23 | 父节点必须存在 | 5.2、5.6 | SC-A9-7 | CI |
| SC-E-24 | 禁止自引用父节点 | 5.1、5.2、5.6 | SC-A9-8 | CI |
| SC-E-25 | 环检测含间接环与 `path` | 5.3、5.6 | SC-A9-8 | CI |
| SC-E-26 | 同级标题归一后唯一 | 5.4、5.6 | SC-A9-7 | CI |
| SC-E-27 | `path` 与父链、深度一致 | 5.1、5.3、5.6 | SC-A9-7 | CI |
| SC-E-28 | 深度 > 32 拒绝 | 5.1、5.3、5.5 | SC-A9-6 | CI |
| SC-E-29 | 子节点按 `order_key` + ID 稳定排序 | 5.4、6.4 | `children_order_stable` | CI |
| SC-E-30 | 重复 `NodeId` 返回次数 | 5.2、5.6 | SC-A9-7 | CI |
| SC-E-31 | ULID 生成与往返一致 | 3.1、3.3、6.1 | SC-A11 | CI |
| SC-E-32 | 长度 ≠ 26 | 3.3、6.2 | SC-A9-9 | CI |
| SC-E-33 | 非 Crockford 字符 | 3.3、6.2 | SC-A9-9 | CI |
| SC-E-34 | 首字符 > `7` | 3.3、6.2 | SC-A9-9 | CI |
| SC-E-35 | 大小写不敏感解析、大写输出 | 3.3、6.1 | SC-A11 | CI |
| SC-E-36 | `Ord` = 整数序 = 字典序 | 3.1、3.3、6.1 | SC-A11 | CI |
| SC-E-37 | 同毫秒严格单调、随机耗尽进位 | 3.4、6.1 | SC-A11 | CI |
| SC-E-38 | 时钟回拨拒绝 | 3.4、6.1 | SC-A11 | CI |
| SC-E-39 | `KpId`/`NodeId` 类型隔离 | 3.5、6.2、8.2 | SC-A13 | CI |
| SC-E-40 | 禁止 Nil ID | 3.5、6.2 | SC-A9-9 | CI |
| SC-E-41 | 单一 `DomainError` | 3.2、6.3 | `error_contract` | CI |
| SC-E-42 | 稳定 `domain.*` 错误码 | 3.2、6.3 | `code()` 20/20 | CI |
| SC-E-43 | 错误可定位 | 3.2、6.3 | `locatable` | CI |
| SC-E-44 | 多错误稳定排序 | 3.2、6.4 | SC-A10 | CI |
| SC-E-45 | 外部错误在边界转换 | 3.6 | 扫描 = 0 | 本机 |
| SC-E-46 | `Display` 单行、无堆栈 | 3.2、6.3 | `display_single_line` | CI |
| SC-E-47 | 可选 `thiserror` | 3.2（不适用） | V-6 登记 | — |
| SC-E-48 | 零 `sc-*` 依赖 | 2.1、7.2 | SC-A4/A14 | 本机 |
| SC-E-49 | 零第三方依赖 | 3.1、3.3、7.2 | SC-A5 | 本机 |
| SC-E-50 | 禁止 IO/网络/运行时符号 | 3.6、8.1 | SC-A6 | 本机 |
| SC-E-51 | 只依赖入参、不读环境 | 3.4、3.6 | SC-A6 | 本机 |
| SC-E-52 | 集合遍历顺序稳定 | 3.2、5.4、6.4 | SC-A10 | CI |
| SC-E-53 | 测试无副作用 | 6.6、8.2 | grep + SC-A2 | 本机/CI |
| SC-E-54 | 时间/随机由调用方注入 | 3.4、3.6 | SC-A6 | 本机 |

> 覆盖统计：54 条全部有实现落点与验证落点；**本机可判 10 条**（SC-E-06/07/09/10/45/48/49/50/51/54，均由 grep/clippy/fmt/verify_deps 取证），另 SC-E-02 与 SC-E-47 只在本机做"登记"（实测值登记 / 不适用登记），其余 42 条依赖 CI。SC-E-47 按 V-6 记"不适用（Q-2）"，不计入通过。

## 附录 B 69 个用例分布（与 design §2.6.1 对齐）

| 文件 | 用例数 | 覆盖 SC-E | 见任务 |
| --- | --- | --- | --- |
| `tests/ulid_vectors.rs` | 8 | 31/35/36/37/38 | 6.1 |
| `tests/id_rules.rs` | 7 | 32/33/34/39/40 | 6.2 |
| `tests/kp_rules.rs` | 14 | 04/11/12/13/14/15/16/17/18/19/20 | 4.5（7）+ 4.6（7） |
| `tests/node_rules.rs` | 6 | 21/22/28 | 5.5 |
| `tests/tree_rules.rs` | 11 | 23/25/26/27/30 | 5.6 |
| `tests/error_contract.rs` | 6 | 05/08/41/42/43/46 | 6.3 |
| `tests/determinism.rs` | 4 | 03/29/44/52 | 6.4 |
| `tests/perf_budget.rs` | 3 | 01/02 | 6.5 |
| `src/ulid.rs`（内联） | 4 | 31/34 | 3.3 |
| `src/text.rs`（内联） | 6 | 05/16/17 | 4.1 |
| **合计** | **69** | — | `grep -rho '#\[test\]'` → 69（6.6） |

> `kp_rules` 的 14 个 = 4.5 的 7 个（SC-A9-1/2/3）+ 4.6 的 7 个（SC-A9-4/5、上限、`TimestampOrder`、SC-E-04 聚合）。若实现期调整单文件数量，**总数必须保持 69**，并在报告中登记调整明细。

## 附录 C 与 design 的口径修正 / 需登记项（如实列出，不修饰）

| 编号 | 项 | design 原文 | 本清单口径 | 原因 |
| --- | --- | --- | --- | --- |
| **C-P1** | SC-A12 命令 | `cargo test -p sc-core --release perf_ -- --nocapture` | 补 `--ignored` | `#[ignore]` 用例在无 `--ignored` 时被跳过，不会输出 `p95_ms` |
| **C-P2** | `ValidationErrors::finish` 可见性 | §2.1.7 称"唯一构造路径"，§2.2.3 未列 `finish` | 定为 `pub(crate)`，公共 API 只保留 `From<DomainError>` | 避免调用方构造未排序集合；不扩大公共面 |
| **C-P3** | `kp_rules.rs` 用例数 | §2.6.1 记 14，§2.6.2 列名少于 14 | 固定为 4.5（7）+ 4.6（7） | 让 69 总数可被 `grep` 复核 |
| **C-P4** | `SC-A13` 负向 doctest | design 示例中 `let node = /* 构造 */;` 不可编译 | 任务要求写入可编译的 `NodeId::from_parts(1,[0u8;10]).unwrap()` | `compile_fail` 需真实编译失败，语法错误会假通过 |
| **C-P5** | 本机工具链 | 任务书称 1.99.1 实测、1.85.0 未装 | 以本轮实测 `1.85.0` 且 active 为准，1.99.1 并列登记 V-1 | 不修改上游记录，只并列事实 |
| **C-P6** | `I-1` 期望值 | design §2.8.2 预计 23 | 报告中写"T-06 基线 9 / T-07 当前 23"（若实测不同以实测登记） | Q-9 口径；不改 T-06 文件 |