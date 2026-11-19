# T-07 实现方案 · `sc-core` 领域核心首个业务切片

> 版本：**v1.0** ｜ 日期：**2026-11-19** ｜ 状态：**待用户确认**
> 上游需求：`docs/specs/sc_core_domain/spec.md` v1.1（787 行 / 60,508 B / sha256 `3b1ba9716eb29bce26a3f24c723e36288b8a9eaf60a0b670feaa2b795ac03603`）
> 上游基线：`docs/specs/workspace_skeleton/{spec.md,design.md,tasks.md}` v1.2（本轮**只读**，未做任何修改）
> 工程背景：`docs/architecture.md` §2（A7）· ADR-03 · `docs/development.md` §4.1 §4.2 §4.3 §4.5 §6
> 本文档的职责边界：**只回答"怎么做"**。不创建、不修改任何 Rust 源码；不生成 `tasks.md`（由 spec-task-agent 负责）；不写逐行实现代码。

## 0. 事实基线（本文档全部结论的证据起点）

### 0.1 本轮实测（2026-11-19，命令原文 + 退出码）

| # | 命令 | 实测输出 | 退出码 | 与任务书给定事实的关系 |
| --- | --- | --- | --- | --- |
| F-1 | `rustc --version` | `rustc 1.85.0 (4d91de4e4 2025-02-17)` | 0 | **与任务书"本机 1.99.1、1.85.0 未安装"不一致**，见 §0.2 |
| F-2 | `cargo --version` | `cargo 1.85.0 (d73d2caf9 2024-12-31)` | 0 | 同上 |
| F-3 | `rustup toolchain list` | `stable-aarch64-apple-darwin (default)` / `1.85.0-aarch64-apple-darwin (active)` | 0 | **G-05 已闭合**：锁定版本已安装且为活动工具链 |
| F-4 | `python3 --version` | `Python 3.15.2` | 0 | 一致 |
| F-5 | `cargo tree -p sc-core` | 仅 `sc-core v0.1.0 (<repo>/crates/sc-core)` 一行（仓库根已脱敏） | 0 | 一致（SC-A4 基线成立） |
| F-6 | `cargo metadata --no-deps` 解析 | `sc-core` `deps=0`、`targets=[["lib"]]`、`edition=2024`、`rust_version=1.85` | 0 | 一致（SC-A5 基线成立） |
| F-7 | `Cargo.lock` 解析 | `lock_packages=9`，全部为 `sc-*` 成员，`external=0` | 0 | 一致 |
| F-8 | `cargo check -p sc-core` | `Finished dev profile` | 0 | 可用 |
| F-9 | `cargo clippy -p sc-core --all-targets -- -D warnings` | `Finished dev profile`（零告警） | 0 | 可用 |
| F-10 | `cargo fmt --all -- --check` | 无输出 | 0 | 可用 |
| F-11 | `python3 -B scripts/check_repo_hygiene.py` | `SUMMARY passed=8 failed=0`；`entries=9 checked=9`；`I-1 rust_sources=9`、`I-2 tool_sources=16` | 0 | 一致 |
| F-12 | `python3 -B scripts/verify_deps.py` | `SUMMARY passed=9 failed=0`；`allowed=21 actual=21`；`CONTRACT_SHA256=1a813c76…5dcdc9` | 0 | 一致 |
| F-13 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 31 tests` / `OK` | 0 | 一致 |
| F-14 | `cargo test -p sc-core` | `error: linking with cc failed: exit status: 72`；`xcode-select: Failed to locate 'clang'`；`sh: /dev/null: Operation not permitted` | **101** | **新增阻塞，任务书未列**，见 §0.3 |
| F-15 | `cargo test -p sc-core --no-run` | 同上链接错误 | **101** | 确认失败发生在**链接阶段**，非编译阶段 |
| F-16 | `CC=/usr/bin/clang cargo test -p sc-core --no-run` | 同上（`cc` 仍走 `xcodebuild … 2> /dev/null` 探测） | **101** | 绕过失败，根因是沙箱禁用 `/dev/null` |

### 0.2 版本事实的修正（如实记录，不修饰）

任务书给定"本机 rustc/cargo **1.99.1**（实测），`rust-toolchain.toml` 锁定的 **1.85.0 未安装**（G-05）"。本轮实测与该陈述**不符**：`rustup toolchain list` 显示 `1.85.0-aarch64-apple-darwin (active)`，`rustc --version` 输出 `1.85.0`。

处置口径：

1. 本文档**以本轮实测为准**：工具链一致性问题（G-05、SC-E-09）在本机已可验证，`cargo check` / `clippy` / `fmt` 均在 **1.85.0** 下取得退出码 0。
2. 任务书所述 1.99.1 的结论**不删改**，在 §2.10 的"未验证项"中并列登记为 `V-1`：两份事实并列，供用户复核是"上一轮之后安装了 1.85.0"还是"上一轮记录有误"。
3. 本文档**不把 1.99.1 写成已实测**，也**不把 1.85.0 的可用性推及 CI**：CI 侧仍无结果（用户已提交但本地不可读）。

### 0.3 新增阻塞：本机无法完成链接（`cargo test` 全族不可执行）

`cargo test -p sc-core` 与 `--no-run` 均以退出码 101 终止，失败点在链接器驱动：

```
cc: error: sh -c '/Applications/Xcode.app/Contents/Developer/usr/bin/xcodebuild -sdk …
              -find clang 2> /dev/null' failed with exit code 256
sh: /dev/null: Operation not permitted
```

`/usr/bin/clang` 与 `/usr/bin/cc` 均存在（`-rwxr-xr-x`），`xcode-select -p` 指向 `/Applications/Xcode.app/Contents/Developer`；`CC=/usr/bin/clang` 覆盖无效，因为驱动内部仍以 `sh -c … 2> /dev/null` 探测。判定为**执行环境（沙箱）对 `/dev/null` 的限制**，非工具缺失、非代码缺陷。

后果（必须写进 T-07 的验收口径）：

- `SC-A2`（`cargo test`）、`SC-A3`（`--list`）、`SC-A9`（边界用例）、`SC-A10`（100 次确定性）、`SC-A11`（ULID 向量）、`SC-A12`（p95）、`SC-A13`（doctest 负向）**在本机当前状态下不可执行**，只能登记"未验证"。
- 可在本机执行的是：`SC-A1`、`SC-A4`、`SC-A5`、`SC-A6`、`SC-A7`（fmt+clippy）、`SC-A8`、`SC-A14`，以及全部静态扫描。
- 详见 §2.7 的两栏表与 §2.10 的 `V-2`。

---

# 一、需求与存量功能关系分析

## 1.1 需求功能与存量功能对比

### 1.1.1 已实现功能

> 判定依据：代码中存在可复用的契约载体（类型/常量/校验器/配置），且与需求条款语义一致。匹配度不足 100% 的项必须写明差异，不得四舍五入为"已实现"。

| 需求功能 | 存量功能 | 代码位置 | 匹配度 |
| --- | --- | --- | --- |
| SC-E-48 `sc-core` 零 `sc-*` 依赖 | `sc-core` 成员清单无 `[dependencies]`；依赖图校验器含 `check_leaf_purity` | `crates/sc-core/Cargo.toml:1-10`；`scripts/verify_deps.py:161-175` | 100% |
| SC-E-49 零第三方依赖 | `Cargo.lock` 仅 9 个 workspace 包；校验器含 `check_external_deps` | `Cargo.lock:1-40`；`scripts/verify_deps.py:231-244` | 100% |
| SC-E-10 只新增 L1 层 `.rs` | L1–L5 分层白名单校验 `check_file_whitelist` | `scripts/check_repo_hygiene.py:36-60` | 100% |
| SC-E-07 入口"不做"声明 | `lib.rs` 三要素 `//!` 注释；`check_crate_header` 断言含 `//!` 与"不做" | `crates/sc-core/src/lib.rs:1-3`；`scripts/check_repo_hygiene.py:96-107` | 50%（已有"不做"注释，尚无任何公共 API 的 `///`） |
| SC-E-09 edition 2024 / MSRV 1.85 / 无 nightly | workspace 继承 `edition = "2024"`、`rust-version = "1.85"`；`rust-toolchain.toml` 锁 1.85.0 | `Cargo.toml:11-16`；`rust-toolchain.toml:1-4`；`crates/sc-core/Cargo.toml:2-6` | 100%（本轮实测 1.85.0 下 `check`/`clippy` 退出码 0） |
| SC-E-04 多错误聚合的判定器 | 依赖/卫生校验器均为"收集全部违规再一次输出"的实现范式（`passed/failed` 汇总 + 逐条 detail） | `scripts/check_repo_hygiene.py:210-226`；`scripts/verify_deps.py:270-294` | 25%（仅提供范式，非 `sc-core` 内部实现） |
| SC-E-06 无凭据面 | 云调用红线词扫描 `check_cloud_keyword` + 禁止产物扫描 | `scripts/check_repo_hygiene.py:80-93` | 100%（扫描器已就位，T-07 需保持命中 0） |
| SC-E-53 测试无副作用 | 校验器测试只用标准库 `unittest` + 临时目录复制 | `scripts/tests/support.py:27-32`；`scripts/tests/test_repo_hygiene.py:14-17` | 100%（仅覆盖 Python 轨；Rust 测试轨待新增） |
| SC-A14 依赖方向证据 | 9 项断言 + 契约指纹；实测 `passed=9 failed=0` | `scripts/verify_deps.py:248-268` | 100% |
| SC-A1 条款计数复核 | spec 附录 A 54 行表格 | `docs/specs/sc_core_domain/spec.md:658-715` | 100% |

### 1.1.2 需要扩展的功能

| 需求功能 | 存量功能 | 差异说明 | 扩展方向 |
| --- | --- | --- | --- |
| 允许 `sc-core` 出现业务结构（类型/函数/模块） | `check_skeleton_size` 对**全部 9 个成员**断言"入口 ≤ 15 行且无 `struct /enum /impl /trait /use /const /static` 关键字" | 存量口径把 `sc-core` 当骨架期 crate；T-07 必然违反（`lib.rs` 需声明 5 个 `pub mod`） | 把 `sc-core` 从 `SKELETON_PHASE_CRATES` 移除（`scripts/check_repo_hygiene.py:17` 改 1 行）。**不改断言本身**，保留其余 8 个 crate 的骨架约束 |
| 校验器自测在"`sc-core` 已移出骨架集合"下仍成立 | `test_skeleton_phase_crate_can_exit_scope` 默认假设 `sc-core` **在**集合内（先断言红、再 discard 断言绿） | 移除后第一条 `assertFalse` 会失败（集合内已无 `sc-core`，跳过检查即不再红）→ **31 个用例会变 30 通过 1 失败** | 改为"显式 `add("sc-core")` 造红 → `discard` 断言绿"，或用局部常量注入；改后仍 31 个用例全绿（`scripts/tests/test_repo_hygiene.py:89-103`） |
| I-1 `rust_sources` 计数基线 | `I-1 rust_sources=9`（动态计算） | T-07 新增 6 个源文件 + 8 个测试文件 → `rust_sources=23` | 断言已动态化（`scripts/tests/test_repo_hygiene.py:79-87` 用 `rglob("*.rs")` 计数），**不会变红**；T-07 报告并列记录"T-06 基线 9 / T-07 实测 23" |
| `check_crate_header` 的入口约束 | 要求入口含 `//!` 与"不做" | `lib.rs` 将从 3 行增至约 20 行（含 `#![deny(missing_docs)]` 与 5 条 `pub mod`） | 保留三要素注释原文（`crates/sc-core/src/lib.rs:1-3`），仅在其后追加；`check_crate_header` 不看行数，故不受影响 |
| 依赖边界断言的覆盖面 | `check_leaf_purity` 只查 `sc-core` 的 `sc-*` 边与 `reqwest/tokio/tauri` 命中 | 需求还要求零 `std::fs/net/process/env`、零 `SystemTime::now`、零 `static mut`（SC-E-50/-51） | 不新增脚本；用 spec §5.6.1 SC-A6 既定 `grep -rnE` 命令取证（避免把 L2 层脚本面扩大） |
| 测试模块 `unwrap` 放行面 | `clippy.toml` 仅 `allow-unwrap-in-tests = true` | 新增的 `tests/*.rs` 属"测试目标"，`--all-targets` 下该配置生效；但 `src` 内 `#[cfg(test)]` 模块同样适用 | 直接沿用（`clippy.toml:1-3`），无需改配置；生产代码仍禁 `unwrap`（workspace lint `unwrap_used = "deny"`） |

### 1.1.3 需要新增的功能或接口

按业务模块分组；每项给出输入、输出与核心逻辑，并标注依赖关系。

**A. ID 层（新增 `src/ulid.rs`、`src/id.rs`）**

1. **ULID 编解码**：输入 `(timestamp_ms: u64, randomness: [u8; 10])` 或 `&str`；输出 `Ulid`（128 位 `u128`）或 `String`（26 字符大写）；核心逻辑为 Crockford Base32 5 位分组编解码 + 长度/字符集/溢出/Nil 四类校验。无依赖。
2. **单调生成器**：输入调用方注入的 `(timestamp_ms, randomness)` 与生成器内部 `(last_ms, last_random)`；输出严格递增的 `Ulid`；核心逻辑为同毫秒取 `max(injected, last+1)`、随机位耗尽进位时间戳、时间回拨拒绝。依赖 A-1。
3. **实体 ID newtype**：`KpId` / `NodeId` / `SourceId` 三个独立类型；输入 26 字符文本或 `Ulid`；输出强类型 ID；核心逻辑为 Nil 拒绝 + 委托 A-1 校验。依赖 A-1、C。

**B. 实体层（新增 `src/knowledge.rs`）**

4. **知识点（Kp）构造与校验**：输入 `KpInput`（规范名、定义、类型、难度、别名、标签、来源引用、时间戳、版本）；输出 `Kp` 或 `ValidationErrors`；核心逻辑为 11 类字段规则 + 归一化 + 跨字段约束（别名≠规范名、时间戳有序）。依赖 A-3、C。
5. **标签（Tag）规范化**：输入 `&str`；输出 `Tag`（已规范化的 newtype）；核心逻辑为 trim → 内部空白折叠 → 小写映射 → 长度 1–50。依赖 E。
6. **来源（Source）构造与校验**：输入 `SourceInput`（平台、URL、标题、作者、采集时间、内容指纹）；输出 `Source`；核心逻辑为平台枚举封闭、URL 前缀、4 类长度上限。依赖 A-3、C。

**C. 错误层（新增 `src/error.rs`）**

7. **`DomainError` 枚举**：20 个变体（§2.4）；输入无（由校验路径构造）；输出稳定 `code()`、单行 `Display`、`std::error::Error`；核心逻辑为构造期截断原文 + 稳定排序键。依赖 A-1（持有 `Ulid`/ID 值）。
8. **`ValidationErrors` 聚合器**：输入逐条 `push(err, hint)`；输出**保证已排序、已去重**的错误序列；核心逻辑为唯一构造路径 `finish()` 内执行 `sort_by_key` + `dedup`。依赖 C-7。

**D. 树层（新增 `src/tree.rs`）**

9. **节点（KnowledgeNode）本地构造**：输入 `NodeInput`（ID、父 ID、标题、路径、深度、排序键）；输出 `KnowledgeNode` 或错误；核心逻辑为标题非空/长度、自引用、深度范围。依赖 A-3、C。
10. **知识树（KnowledgeTree）结构校验**：输入节点集合；输出 `KnowledgeTree` 或错误；核心逻辑为规模、重复 ID、父存在性、环检测、深度上限、路径一致、同级标题唯一、子节点稳定排序。依赖 D-9、C-8。

**E. 文本归一化层（新增 `src/text.rs`）**

11. **规范化原语**：`trim` / `char_count` / `fold_case` / `collapse_whitespace` / `truncate_display`；输入 `&str`；输出 `Cow<str>` 或 `usize`；全部纯函数，无分配上限外行为。无依赖（仅 `std`）。

**F. 测试层（新增 `crates/sc-core/tests/*.rs`）**

12. 8 个集成测试文件 + 2 处内联单元测试（§2.6），只依赖 `std` 与 `sc_core` 本身。

## 1.2 存量功能详细分析

### 1.2.1 `check_repo_hygiene.py` 的 8 条契约（T-07 必须不破坏）

| 检查（中文名 / 函数名） | 接口契约 | 对 T-07 的约束 | 扩展点 |
| --- | --- | --- | --- |
| 文件类型符合 L1–L5 分层 / `check_file_whitelist` | 入参 `root: Path`；出参 `(ok: bool, evidence: str, details: tuple)`；遍历 `iter_files(root)` 按 `layer_of` 归层 | `crates/**` 下只允许 `.rs` 与 `Cargo.toml`（L1）；`tests/*.rs` 同样归 L1 | 无（无需改） |
| 禁止产物计数为 0 / `check_forbidden_artifacts` | 同上；匹配 `node_modules`、`.*` 后缀与文件名 | 不得生成 `package.json`/`*.sh`/`*.js` 等 | 无 |
| 云调用红线词计数为 0 / `check_cloud_keyword` | 扫描 `contracts.CLOUD_KEYWORDS` | 新增源码不得含 `createWorkBuddyCloud` / `/.cloud/llm/` / API Key 字段 | 无 |
| 无绝对路径残留 / `check_abs_path` | 扫描 `/Users/`、`/home/` | 源码注释与测试不得写死本机绝对路径（测试用 `CARGO_MANIFEST_DIR` 也不必要，因为无 IO） | 无 |
| 入口注释含职责与不做 / `check_crate_header` | 断言 `crates/*/src/{lib.rs,main.rs}` 共 9 个且各含 `//!` 与"不做" | `lib.rs` 必须保留 `//!` 与"本 crate 不做"原文 | 无 |
| 入口体积与业务关键字达标 / `check_skeleton_size` | 仅对 `SKELETON_PHASE_CRATES` 内的 crate 断言 `≤ ENTRY_MAX_LINES(15)` 且无 7 类关键字（注释行剔除） | **T-07 唯一的脚本改动点** | `SKELETON_PHASE_CRATES` 支持按 crate 退出（已在 docstring 中声明该用法，`:111-115`） |
| 脚本仅使用标准库 / `check_script_stdlib_only` | AST 扫描 `scripts/**/*.py` 的 import 根名 ∈ stdlib ∪ `LOCAL_TOOL_MODULES` | 不得为 T-07 新增第三方 Python 依赖 | 无 |
| pyproject 零第三方依赖 / `check_py_deps_empty` | `scripts/pyproject.toml` 的 `project.dependencies == []` | 同上 | 无 |

**关键约束（必须写进实现注意）**：`check_skeleton_size` 的 evidence 含 `checked=` 计数（`:136`）。把 `sc-core` 移出后，证据行将从 `entries=9 checked=9 violations=0` 变为 `entries=9 checked=8 violations=0`。T-06 spec §5.6.2 A10 只要求 I-1…I-4 与黑名单命中，**不要求 `checked=9`**，故 T-06 的 8/8 仍判绿。

### 1.2.2 `verify_deps.py` 的 9 条契约（T-07 必须不破坏）

| 检查（中文名 / 函数名） | 契约要点 | 对 T-07 的约束 |
| --- | --- | --- |
| 成员集合精确为 9 / `check_member_set` | `EXPECTED_MEMBER_COUNT = 9`，名称集合精确匹配 | 不新增 crate |
| 成员路径符合 `crates/<name>` / `check_member_paths` | 每个成员 `manifest_path` 解析为 `crates/<name>/Cargo.toml` | 不移动/复制清单 |
| 依赖边双向差集为空 / `check_edge_set` | 允许边 21 条（从 T-06 spec 表格解析，`EXPECTED_ALLOWED_EDGE_COUNT = 21`） | `sc-core` 出度必须保持 0；不得新增 dev/build 依赖 |
| 无反向或同级依赖 / `check_reverse_edges` | 由允许矩阵推导 rank（最长路径），同 rank 依赖即违规 | `sc-core` 为 rank 最低层，只被依赖 |
| `sc-core` 为叶子且无禁用库 / `check_leaf_purity` | `sc-core` 的 `sc-*` 边数 = 0；`cargo tree` 中 `reqwest/tokio/tauri` 命中 = 0 | 零依赖 + 零禁用库 |
| `sc-agent` 不依赖 `sc-store`（R3） / `check_agent_no_store` | 边与树双重判定 | 与 T-07 无交集，但不得引入 `sc-store` |
| 依赖图无环 / `check_no_cycle` | DFS 三色标记 | 同 `sc-core` 出度 0 |
| 无 dev/build 依赖边 / `check_dev_edges` | `dep_kinds` 中 `dev`/`build` 计数 = 0 | **测试只能用 `tests/` 目录 + `std`，不得声明 `[dev-dependencies]`** |
| 无外部依赖 / `check_external_deps` | 成员以外的包数 = 0 | 零第三方 |

**对 T-07 的直接约束（重要）**：`check_dev_edges` 要求 `dev_edges=0`。这意味着 **`trybuild`、`proptest`、`rstest`、`serde_json` 等一切 dev-dependency 都不能引入**；这正好与任务书"不引入 `trybuild`""仅标准库"一致，但它是**校验器级硬约束**，不只是任务书偏好。§2.6 的测试设计必须在这一约束下成立。

### 1.2.3 存量约束的边界与风险

| # | 约束 | 证据 | 对设计的硬性影响 |
| --- | --- | --- | --- |
| R-1 | 零第三方依赖（含 dev） | `verify_deps.py:231-244` + `check_dev_edges:220-229` | ULID 必须自实现；测试不能用任何 crate；哈希不能用 SHA-2 |
| R-2 | `sc-core` 出度 0 | `verify_deps.py:161-175` | 实体层不得依赖 `sc-parser` 等任何 `sc-*` |
| R-3 | L1 层只允许 `.rs` | `check_repo_hygiene.py:36-60` | 不能加 `build.rs`（`.rs` 允许但属业务构建脚本，且会引入构建期依赖判定）、不能加 `.md` 说明文件到 `crates/` |
| R-4 | 9 个成员入口必须存在且含三要素注释 | `check_repo_hygiene.py:96-107` | `lib.rs` 三要素注释不可删改 |
| R-5 | 入口最小性仅对骨架期 crate | `check_repo_hygiene.py:110-136` | `sc-core` 退出集合后可正常声明类型；其余 8 个 crate 仍受限 |
| R-6 | `unwrap_used = "deny"`（workspace lint） | `Cargo.toml:30-31`；`clippy.toml:1-3` | 生产代码用 `match`/`?`；测试模块可 `unwrap`（`allow-unwrap-in-tests`） |
| R-7 | 工具链 = 1.85.0（active） | `rust-toolchain.toml:1-4`；F-1/F-3 | 不得使用 1.85 之后稳定的 API；edition 2024 已可用（1.85 是首个支持 edition 2024 的稳定版） |
| R-8 | 本机 `cargo test` 不可用 | F-14/F-15/F-16 | 测试设计必须能"写得出、CI 可跑"；本机只能做编译级证据（`cargo check --all-targets`） |

> R-8 的补充：`cargo check --all-targets` 会编译测试目标但**不链接**，因此可在本机给出"测试代码可编译"的证据；`cargo test` 的运行结果只能由可链接环境（CI 或修复沙箱后）提供。这一区分贯穿 §2.7。

---

# 二、增量设计方案

## 2.1 实现模型

### 2.1.1 上下文视图

```plantuml
@startuml
left to right direction
skinparam componentStyle rectangle

package "进程内调用方（未来 crate，本切片不实现）" {
  [sc-parser]
  [sc-index]
  [sc-gateway]
  [sc-store]
  [sc-tools]
  [sc-agent]
  [sc-ingest]
  [sc-cli]
}

node "sc-core v0.1.0\n(A7 领域核心)" as Core {
  [ulid] 
  [id]
  [error]
  [text]
  [knowledge]
  [tree]
}

node "Rust 工具链 1.85.0\nrustc / cargo / clippy / rustfmt" as Tool
node "Python 3.15.2\nverify_deps / repo_hygiene" as Py
node "GitHub Actions" as CI

[sc-parser] ..> Core : 函数调用（同步、纯函数）
[sc-index] ..> Core : 函数调用
[sc-gateway] ..> Core : 函数调用
[sc-store] ..> Core : 函数调用
[sc-tools] ..> Core : 函数调用
[sc-agent] ..> Core : 函数调用
[sc-ingest] ..> Core : 函数调用
[sc-cli] ..> Core : 函数调用

Core --> Tool : 构建期（无运行时依赖）
Py --> Core : 只读静态扫描
CI --> Tool : 门禁调用
@enduml
```

| 交互方 | 协议 | 频率 | 说明 |
| --- | --- | --- | --- |
| 上层业务 crate | 进程内同步函数调用 | 每次抽取/建树/落库 | 传值，无 trait 对象，无回调 |
| Rust 工具链 | 构建期 | 每提交 | 只在 `cargo check/test/clippy/fmt` 时接触 |
| Python 校验器 | 文件系统只读 | 每次门禁 | 不进入 `sc-core` 的运行时路径 |
| 外部世界（时钟/熵/网络/文件） | **无** | **0** | `sc-core` 不持有任何句柄（SC-E-50/-51/-54） |

### 2.1.2 服务/组件总体架构

```plantuml
@startuml
skinparam componentStyle rectangle
package "crates/sc-core/src" {
  component "lib.rs\ncrate 根\n#![deny(missing_docs)]" as Lib
  component "ulid.rs\n128 位编解码 + 单调生成" as Ulid
  component "error.rs\nDomainError / ValidationErrors" as Err
  component "id.rs\nKpId / NodeId / SourceId" as Id
  component "text.rs (pub(crate))\n归一化原语" as Text
  component "knowledge.rs\nKp / Tag / Source" as Kp
  component "tree.rs\nKnowledgeNode / KnowledgeTree" as Tree
}

Lib --> Ulid
Lib --> Err
Lib --> Id
Lib --> Kp
Lib --> Tree

Ulid ..> Err : 构造 InvalidId / ClockWentBackwards
Id ..> Ulid : 复用编码/比较
Id ..> Err : NilIdForbidden / InvalidId
Err ..> Ulid : 持有 Ulid 值（类型引用）
Kp ..> Id : KpId / SourceId
Kp ..> Err
Kp ..> Text : trim / char_count / fold_case
Tree ..> Id : NodeId
Tree ..> Err
Tree ..> Text : collapse_whitespace / fold_case
@enduml
```

**模块依赖规则（写进实现约定）**

1. `ulid.rs` 只依赖 `std` 与 `error.rs`；`error.rs` 可以 `use crate::ulid::Ulid` 作为**字段类型**，但**不调用 `ulid.rs` 的任何函数**（避免语义双向依赖）。
2. `text.rs` 为 `pub(crate)`，只被 `knowledge.rs` / `tree.rs` 使用；不导出到公共 API。
3. `knowledge.rs` 与 `tree.rs` 互不依赖（知识点不引用树，树不引用知识点——符合规格 §2 "本切片只建模节点自身与父子结构，不建模挂载关系"）。
4. 公共 API 的**唯一入口**是 `lib.rs` 的 5 个 `pub mod`；**不使用 `pub use` 顶层重导出**（见 §2.1.4）。

### 2.1.3 目录与文件清单

| # | 文件 | 状态 | 职责 | 模块可见性 | 行数上限（含 `///`，不含内联测试） | 主要对外项 |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `crates/sc-core/src/lib.rs` | 修改（现 3 行） | crate 文档、`#![deny(missing_docs)]`、5 个 `pub mod` 声明 | 根 | **≤ 40**（保留原 3 行三要素注释） | — |
| 2 | `crates/sc-core/src/ulid.rs` | 新增 | Crockford Base32 编解码、`Ulid`、`UlidGenerator`、常量表 | `pub mod` | **≤ 520** | `Ulid`、`UlidGenerator`、`CROCKFORD_ALPHABET`、`ULID_TEXT_LEN`、`ULID_TIMESTAMP_MAX` |
| 3 | `crates/sc-core/src/error.rs` | 新增 | `DomainError`（20 变体）、`ValidationErrors`、`code()`、`Display`/`Error` 手写 | `pub mod` | **≤ 480** | `DomainError`、`ValidationErrors`、`ErrorCode` |
| 4 | `crates/sc-core/src/id.rs` | 新增 | `KpId` / `NodeId` / `SourceId` newtype（`#[repr(transparent)]`） | `pub mod` | **≤ 260** | 3 个 ID 类型 + 各自 `parse`/`from_parts`/`to_text`/`as_ulid` |
| 5 | `crates/sc-core/src/text.rs` | 新增 | trim、字符计数、大小写映射、空白折叠、展示截断 | **`pub(crate)`** | **≤ 200** | 5 个 `pub(crate) fn` |
| 6 | `crates/sc-core/src/knowledge.rs` | 新增 | `Kp`、`Tag`、`Source`、`KpType`、`Difficulty`、`KpInput`、`SourceInput`、全部知识点常量 | `pub mod` | **≤ 620** | 实体 + 输入结构 + `try_new`/`validate` |
| 7 | `crates/sc-core/src/tree.rs` | 新增 | `KnowledgeNode`、`KnowledgeTree`、`NodeInput`、树常量、环/深度/路径算法 | `pub mod` | **≤ 660** | 实体 + 输入结构 + `try_new` |
| 8 | `crates/sc-core/tests/ulid_vectors.rs` | 新增 | SC-A11 向量、往返、Ord/字典序/整数序一致、单调、回拨、进位 | 集成测试 | ≤ 320 | 8 个 `#[test]` |
| 9 | `crates/sc-core/tests/id_rules.rs` | 新增 | SC-A9-9 长度/字符集/溢出/Nil、类型隔离正向用例 | 集成测试 | ≤ 220 | 7 个 `#[test]` |
| 10 | `crates/sc-core/tests/kp_rules.rs` | 新增 | SC-A9-1…5、别名/标签规范化、来源边界、时间戳有序 | 集成测试 | ≤ 420 | 14 个 `#[test]` |
| 11 | `crates/sc-core/tests/node_rules.rs` | 新增 | SC-A9-6 标题/根/深度 32–33 | 集成测试 | ≤ 200 | 6 个 `#[test]` |
| 12 | `crates/sc-core/tests/tree_rules.rs` | 新增 | SC-A9-7 / SC-A9-8 重复 ID、父缺失、同级同名、path 篡改、自环、互指、三节点环 | 集成测试 | ≤ 460 | 11 个 `#[test]` |
| 13 | `crates/sc-core/tests/error_contract.rs` | 新增 | SC-A9：20 变体 `code()` 前缀、`Display` 单行、`source()` 为 `None`、截断 ≤ 33、可定位 | 集成测试 | ≤ 300 | 6 个 `#[test]` |
| 14 | `crates/sc-core/tests/determinism.rs` | 新增 | SC-A10：100 次重复输出指纹单一、子节点顺序稳定 | 集成测试 | ≤ 240 | 4 个 `#[test]` |
| 15 | `crates/sc-core/tests/perf_budget.rs` | 新增 | SC-A12：`#[ignore]`，release 下跑 p95 与 1 万节点 | 集成测试 | ≤ 260 | 3 个 `#[test]`（全 `#[ignore]`） |

**合计**：新增 6 个 `src/*.rs`（含 1 个 `pub(crate)` 模块）+ 8 个 `tests/*.rs`；修改 1 个 `lib.rs`、1 个脚本（`check_repo_hygiene.py`）、1 个脚本测试（`test_repo_hygiene.py`）。**不新增** `Cargo.toml` 依赖、不新增 crate、不新增非 `.rs` 业务文件。

**行数上限的来源与意义**：上限不是规格条款，而是"单文件可被一次评审读完"的工程约束（评审粒度 ≈ 600 行）。超限时应拆 `tests/*.rs` 而不是拆 `src`（`src` 拆分会让私有类型跨模块，增加可见性面）。

### 2.1.4 模块组织与命名空间决策

**决策 D-1：使用 5 个 `pub mod`，不使用 `pub use` 顶层重导出。**

| 方案 | 优点 | 缺点 | 结论 |
| --- | --- | --- | --- |
| ① `pub use ulid::Ulid;` 等顶层重导出 | 调用方写 `sc_core::KpId` | 与 T-06 骨架期 `BUSINESS_KEYWORDS` 中的 `use ` 冲突（C-1）；重导出需额外 `///` 文档或 `#[doc(inline)]`，`missing_docs` 处理更繁琐；同一类型有两条导入路径，文档与 IDE 提示歧义 | **不采用** |
| ② 只声明 `pub mod`，调用方写 `sc_core::id::KpId` | 路径唯一、文档树与源码树同构、无关键字冲突、未来可整体改名不破坏语义 | 调用方路径略长 | **采用** |
| ③ 扁平单文件 `lib.rs` | 无模块路径 | 2000+ 行单文件，评审不可读，且 `missing_docs` 下难以定位 | 不采用 |

**理由补充**：C-1 记载的冲突已在脚本侧解除（`sc-core` 移出 `SKELETON_PHASE_CRATES` 后 `use ` 关键字不再被扫描），因此 `pub use` 在**校验层面**已不再被拒绝；本设计仍选 ②，是因为**可维护性**（唯一路径、无重导出文档负担），而不是为了绕开校验器。这一点必须写明，避免读者误以为"因为脚本禁止所以不写 `pub use`"。

**决策 D-2：`text.rs` 用 `pub(crate)`，不进公共 API。**

归一化原语是"实现细节"，调用方不该自行决定 `fold_case` 的口径（否则同一字符串在调用方与库内会得到两种规范化结果）。公共 API 只暴露"已规范化的值"（`Tag`、`Kp::aliases()` 等）。

**决策 D-3：`is_root` 不存字段，由 `parent_id.is_none()` 派生。**

规格 §6.2-7 要求"`is_root` 与 `parent_id` 为空严格等价"。若 `is_root` 是入参字段，就必须定义"标记为根但带父"之外的另一类错误（"父为空但未标记根"），而 §5.4.3 没有对应变体。删除该字段可**在类型层面消除非法状态**，不需要新增错误变体，也不违反 §5.4.3 的清单一致性（SC-E-42）。

**决策 D-4：根集合由 `parent_id == None` 推导，不作为 `KnowledgeTree::try_new` 的入参。**

规格 §6.3-2 要求 `root_ids` 必填且"每个元素必须存在于 `nodes`"，但 §5.4.3 没有"root 不在树中"或"根未登记"的变体。若保留 `root_ids` 入参，就必须新增 2 个变体，从而违反 SC-E-42 的"变体集合与 §5.4.3 清单一一对应"。推导式根集合：

- 满足 Q-4（多根支持：推导天然可得多个根）；
- 覆盖 ADR-03 的"加载全树到内存，按 `parent_id` 重建层级"；
- 把 §6.3-2 的"存储契约"与"API 契约"分开：**存储层（`sc-store`，后续任务）负责持久化的 `root_ids` 列**，`sc-core` 只保证"内存树结构合法"。

该决策列入 §2.11 的待确认项 `U-2`。

### 2.1.5 ULID 自实现算法设计

#### 2.1.5.1 编码表与位布局

| 项 | 取值 | 说明 |
| --- | --- | --- |
| 字符表 | `0123456789ABCDEFGHJKMNPQRSTVWXYZ`（32 字符） | 缺 `I`/`L`/`O`/`U`；与规格 §2 术语表一致 |
| 文本长度 | 26 | `26 × 5 = 130 位` |
| 有效位数 | 128 位 | 前 2 位恒 0 → 首字符只能取 `0`–`7` |
| 位布局 | `[时间戳 48 位][随机 80 位]` | `value = (ms << 80) | randomness` |
| 时间戳上限 | `2^48 - 1 = 281_474_976_710_655` | 约公元 10889 年 |
| Nil | `value == 0` | 文本为 26 个 `0` |

**编码算法（逻辑描述，不写实现）**

1. 取 `value: u128`。
2. 对 `i in 0..26`：`digit = (value >> (125 - 5*i)) & 0x1F`，输出 `CROCKFORD_ALPHABET[digit]`。
   - `i = 0` 时右移 125 位 → 只保留最高 3 位有效（因为 130 位布局中最高 2 位为 0），所以首字符必在 `0..=7`。
3. 输出恒为 26 个 ASCII 大写字符。

**解码算法（逻辑描述）**

1. **长度检查**：按 `text.len()`（字节数）判定；ULID 只含 ASCII，故字节数 = 字符数。`!= 26` → `InvalidId { kind: Length { actual } }`。不做 trim、不补零。
2. **字符集检查**：逐字符（0 基索引）查表；接受 `0-9`、`A-Z`、`a-z` 中的合法字符（大小写折叠由查表等价实现）。命中非法字符（含 `I`、`L`、`O`、`U`、`-`、空格、任何非 ASCII）→ `InvalidId { kind: Charset { position } }`，`position` = 第一个非法字符的 0 基索引。
   - **不做** Crockford 的官方容错（`O→0`、`I/L→1`）：SC-E-33 明确"严格拒绝"。
3. **溢出检查**：取首字符值 `first`；`first > 7` → `InvalidId { kind: Overflow { first_char } }`。该检查必须在数值累加**之前**完成，避免 130 位静默截断成 128 位。
4. **数值还原**：`value = (first as u128) << 125`，随后 25 个字符依次 `value |= digit << (120 - 5*j)`（`j = 0..25`）。
5. 还原后若 `value == 0`，**解析本身不报错**（Nil 是合法 ULID 值）；Nil 的拒绝发生在实体构造（`KpId::new` 等）阶段，错误为 `NilIdForbidden { entity }`（SC-E-40）。

**为什么"解析不拒绝 Nil、构造才拒绝"**：`Ulid` 要能表示"未初始化占位"（例如测试中的 `Ulid::NIL`），而规格只禁止"作为持久化实体 ID"。把两条规则放在两层，可以同时满足 SC-E-40 与"不把 Nil 混入实体"。

#### 2.1.5.2 比较与序列化契约

| 契约 | 实现依据 | 验证方式（§2.6） |
| --- | --- | --- |
| `Ord` = 128 位无符号整数序 | `Ulid(u128)` 派生 `PartialOrd/Ord` | 32 组向量两两比较 |
| 文本字典序 = 整数序 | 字符表在 ASCII 中严格升序（`'0'..='9'` < `'A'` < `'B'` … `'Z'`，且被跳过的 `I/L/O/U` 不破坏相邻顺序），固定长度 26 无前缀干扰 | 对同一组向量比较 `to_text()` 的 `str::cmp` 与 `Ulid::cmp` |
| `Eq` / `Hash` 与 `Ord` 一致 | 均由 `u128` 派生 | `Eq` 为真时 `Hash` 相等 |
| `Display` 输出 26 字符大写 | `Display` 委托 `to_text()` | 长度断言 + ASCII 大写断言 |
| 解析接受大小写混合 | 查表时对 `'a'..='z'` 先转大写 | 小写/混合输入解析结果相等 |

#### 2.1.5.3 单调生成器状态机

**接口形态（Q-10 裁决：直接传值注入，不引入 `trait Clock` / `trait Entropy`）**

```
UlidGenerator::new() -> UlidGenerator                 // 未发出任何值
UlidGenerator::generate(&mut self, timestamp_ms: u64, randomness: [u8; 10])
    -> Result<Ulid, DomainError>
```

**内部状态**

| 字段 | 类型 | 含义 | 初值 |
| --- | --- | --- | --- |
| `last_ms` | `Option<u64>` | 已发出的最大毫秒时间戳 | `None` |
| `last_random` | `u128`（低 80 位有效） | 与 `last_ms` 同毫秒内已发出的最大随机值 | `0` |

```plantuml
@startuml
[*] --> 未发出
未发出 --> 正常 : "generate(ms, r) → 发出 (ms, r)"
正常 --> 正常 : "generate(ms, r) 且 ms > last_ms → 发出 (ms, r)"
正常 --> 正常 : "generate(ms, r) 且 ms == last_ms 且 last_random < 2^80-1 → 发出 (ms, max(r, last_random+1))"
正常 --> 进位 : "ms == last_ms 且 last_random == 2^80-1"
进位 --> 正常 : 内部 last_ms += 1\n发出 (last_ms+1, r)
正常 --> 拒绝 : ms < last_ms\n返回 ClockWentBackwards
进位 --> 拒绝 : last_ms == 2^48-1\n返回 InvalidId(Overflow)
拒绝 --> 正常 : 下一次 generate（状态不变）
@enduml
```

**判定顺序（必须严格按此顺序，否则错误码会漂移）**

1. `timestamp_ms > 2^48 - 1` → `InvalidId { kind: TimestampOverflow { injected_ms } }`。该错误是 `InvalidId` 的 `kind` 载荷，**不新增顶层变体**，因此 §5.4.3 的顶层清单不受影响（详见 §2.4 的 `InvalidIdKind`）。
2. `Some(last_ms)` 且 `timestamp_ms < last_ms` → `ClockWentBackwards { last_ms, injected_ms: timestamp_ms }`。
3. `timestamp_ms > last_ms`（或首次）→ 发出 `(timestamp_ms, randomness)`，更新状态。
4. `timestamp_ms == last_ms`：
   - `last_random < 2^80 - 1` → 候选 `next = max(randomness, last_random + 1)`；因 `last_random + 1 ≤ 2^80-1`，`next` 必在 80 位内且严格大于 `last_random`。
   - `last_random == 2^80 - 1` → 进位：`next_ms = last_ms + 1`。
     - `next_ms > 2^48 - 1` → `InvalidId { kind: TimestampOverflow { injected_ms: last_ms } }`（无法再进位）。
     - 否则发出 `(next_ms, randomness)`，状态变为 `last_ms = next_ms`。

**语义要点（写进 `///` 文档）**

- 同毫秒内**不是**"每次直接用注入随机值"，而是"取注入值与 `last+1` 的较大者"。这样既保留调用方对熵的控制权，又保证 SC-E-37 的严格递增。
- 进位后的 ULID 时间戳**大于**调用方注入的时间戳。这是 SC-E-37 允许的行为（"必须进位到时间戳"），但调用方须知道"生成值的毫秒字段可能超前于本次注入值"。
- 生成器**不等待**、不重试、不读时钟（SC-E-38 要求"由本组件等待重试"以外的行为：直接失败）。

**与 Q-10 的一致性**：`UlidGenerator` 是**值对象**（持有状态，但状态由调用方持有实例并通过 `&mut` 传入），不是 trait；时间与熵都是 `generate` 的参数。`sc-core` 内**不存在** `trait Clock` / `trait Entropy`（SC-E-54）。

### 2.1.6 实体不变量与校验算法

#### 2.1.6.1 校验流水线（统一形态）

```plantuml
@startuml
start
:接收输入结构（KpInput / NodeInput / 节点集合）;
:创建 ValidationErrors 收集器;
:阶段 1 标量字段\n（非空 / 长度 / 枚举 / 范围）;
:阶段 2 集合字段\n（逐元素校验 + 索引定位）;
:阶段 3 跨字段/结构\n（唯一性 / 父存在 / 环 / 深度 / 路径）;
if (收集器为空?) then (是)
  :构造实体（字段已归一化）;
  :Ok(实体);
else (否)
  :errors.sort_by_key(稳定键) + dedup;
  :Err(ValidationErrors);
endif
stop
@enduml
```

**不短路的证据要求**：三个阶段**全部执行完毕**才判定（SC-E-04）。例如规范名为空时，仍继续校验定义、类型、难度、来源（§5.1.3-1 明确要求）。

#### 2.1.6.2 知识点（Kp）不变量表

| # | 不变量 | 触发错误 | 归一化/存储 | 对应条款 |
| --- | --- | --- | --- | --- |
| KP-1 | `canonical_name` trim 后非空 | `EmptyField { field: "kp.canonical_name" }` | 存储 trim 后的值 | SC-E-11 |
| KP-2 | `canonical_name` trim 后 ≤ 200 Unicode 字符 | `FieldTooLong { field, max: 200, actual }` | `actual = char_count(trimmed)` | SC-E-12 |
| KP-3 | `definition` trim 后非空 | `EmptyField { field: "kp.definition" }` | 存储 trim 后值 | SC-E-13 |
| KP-4 | `definition` trim 后 ≤ 4,000 Unicode 字符 | `FieldTooLong { field, max: 4000, actual }` | 规格 §6.1-3 | §6.1-3（**无 EARS 条款**，见 §2.10 `V-3`） |
| KP-5 | `kp_type` ∈ `{Concept, Method, Case, Tool}`（**区分大小写精确匹配**） | `InvalidEnumValue { field: "kp.kp_type", allowed }` | 内部为枚举，不保留原文 | SC-E-14 |
| KP-6 | `difficulty` ∈ `1..=5` | `InvalidEnumValue { field: "kp.difficulty", allowed: ["1","2","3","4","5"] }` | `Difficulty(u8)` | SC-E-15 |
| KP-7 | 别名数量 ≤ 20 | `FieldTooLong { field: "kp.aliases", max: 20, actual }` | — | §6.1-6（无 EARS 条款） |
| KP-8 | 每个别名 trim 后 1–100 字符 | `EmptyField`（0 长度）/ `FieldTooLong`（>100） | 丢弃空别名（SC-E-16 要求"丢弃空值"）后再计数 | SC-E-16 + §6.1-6 |
| KP-9 | 别名归一步骤 = trim → 丢弃空 → 小写映射 → 去重 → 按码点升序 | 结果存储为 `Vec<String>` | 去重后长度仍 ≤ 20 | SC-E-16 |
| KP-10 | 别名（归一后）不得等于规范名（归一后） | `AliasEqualsCanonical { alias }`（`alias` 为已截断展示串） | — | SC-E-16 |
| KP-11 | 标签数量 ≤ 20 | `FieldTooLong { field: "kp.tags", max: 20, actual }` | — | §6.1-7 |
| KP-12 | 标签规范化 = trim → 内部连续空白折叠 → 小写映射 → 去重 → 按码点升序 | 空标签 → `EmptyField { field: "kp.tags[]" }`；长度 > 50 → `FieldTooLong` | 存储 `Vec<Tag>`（值已规范化） | SC-E-17 + §6.5-1 |
| KP-13 | 来源数 1–50 | 0 → `EmptyCollection { field: "kp.sources" }`；>50 → `FieldTooLong` | — | SC-E-18 + §6.1-8 |
| KP-14 | 每个 `quote` trim 后 1–2000 字符 | `FieldLengthOutOfRange { field: "kp.sources[i].quote", min: 1, max: 2000, actual }` | 存储 trim 后的 quote | SC-E-19 |
| KP-15 | 同一 Kp 内 `SourceId` 唯一 | `DuplicateReference { field: "kp.sources", id }` | **不去重**（SC-E-20 明确禁止静默去重） | SC-E-20 |
| KP-16 | `updated_at_ms >= created_at_ms` | `TimestampOrder { field: "kp.updated_at_ms" }` | 二者均为 `u64`（天然非负） | §6.1-10（无 EARS 条款） |
| KP-17 | `created_at_ms <= 2^48-1` | `InvalidId { kind: TimestampOverflow }` | 规格 §6.1-9 | §6.1-9（无 EARS 条款） |
| KP-18 | `version` 非负 | `u64` 类型天然满足，不做运行时校验 | 存储 `u64` | §6.1-11 |

**关键口径：枚举文本的大小写**

SC-E-14 的异常场景 2 明确"传入……大小写变体 `concept`……判定为非法枚举值，不做同义词映射"。因此：

- 合法文本 = `"Concept"` / `"Method"` / `"Case"` / `"Tool"`（PascalCase，**区分大小写**）；
- `allowed` 字段输出这 4 个**原始文本**；
- 推荐调用方直接使用枚举变体（`KpType::Concept`），文本解析只用于边界适配（云表回读、CLI 参数）。

同理，难度以整数 `u8` 表达（`1..=5`），不做"简单/困难"文本映射。

#### 2.1.6.3 来源（Source）不变量表

| # | 不变量 | 触发错误 | 对应条款 |
| --- | --- | --- | --- |
| S-1 | `platform` ∈ `{BrowserExtension, MobileShare, LocalFile, Screenshot}`（区分大小写） | `InvalidEnumValue { field: "source.platform", allowed }` | §6.4-2 |
| S-2 | `url` 存在时以 `http://` 或 `https://` 开头，长度 1–2,048 | 前缀不符 → `InvalidEnumValue`（`allowed: ["http://", "https://"]`）；长度 → `FieldLengthOutOfRange` | §6.4-3 |
| S-3 | `LocalFile` / `Screenshot` 允许 `url` 为空 | 不报错 | §6.4-3 |
| S-4 | `title` ≤ 300 字符（trim 后为空按"未提供"处理，不报错） | `FieldTooLong { max: 300 }` | §6.4-4 |
| S-5 | `author` ≤ 100 字符 | `FieldTooLong { max: 100 }` | §6.4-5 |
| S-6 | `captured_at_ms <= 2^48-1` | `InvalidId { kind: TimestampOverflow }` | §6.4-6 |
| S-7 | `content_hash` trim 后 1–128 字符 | `EmptyField` / `FieldTooLong { max: 128 }` | §6.4-7 |
| S-8 | `source_id` 非 Nil | `NilIdForbidden { entity: "source" }` | §6.4-1 + SC-E-40 |

> §6.4 共 8 类约束，**在 EARS 中没有任何一条对应条款**（附录 A 的 54 条不含 Source 字段规则）。这是规格的**覆盖缺口**：`O-1` 明确把 `Source` 列为输出实体，但 §5 的 EARS 只覆盖 Kp/Node/Tree/ID/Error。处置见 §2.10 `V-4`。

#### 2.1.6.4 节点（KnowledgeNode）本地不变量

| # | 不变量 | 触发错误 | 对应条款 |
| --- | --- | --- | --- |
| N-1 | `title` trim 后非空 | `EmptyField { field: "node.title" }` | SC-E-21 |
| N-2 | `title` trim 后 ≤ 200 字符 | `FieldTooLong { max: 200 }` | §6.2-3（EARS 未写上限，见 `V-5`） |
| N-3 | `depth` ∈ `1..=32`（声明值） | `DepthExceeded { node_id, depth, max: 32 }` | SC-E-28 |
| N-4 | `parent_id != Some(node_id)` | `SelfParent { node_id }` | SC-E-24 |
| N-5 | `path` 非空且末元素 = `node_id` | `PathMismatch { node_id }` | SC-E-27 |
| N-6 | `path.len() == depth` | `PathMismatch { node_id }` | SC-E-27 |
| N-7 | `node_id` 非 Nil | `NilIdForbidden { entity: "node" }` | SC-E-40 |
| N-8 | `is_root` 与 `parent_id` 为空等价 | **不存字段**，由 `parent_id.is_none()` 派生（D-3） | SC-E-22 / §6.2-7 |

**根节点校验的落地**：`RootHasParent { node_id }` 在本设计中的触发点是"`root_ids` 等价语义"——即"调用方显式声明某节点为根，但该节点 `parent_id` 非空"。由于 D-4 取消了 `root_ids` 入参，`RootHasParent` 的触发点变为 `KnowledgeNode` 的构造入口：`KnowledgeNode::try_new(payload, declared_root: bool)` 中 `declared_root == true` 且 `parent_id.is_some()`。这样保留 SC-E-22 的错误语义与 §5.2.3-2 的"根节点带父 + 自引用两条都保留"的行为。

#### 2.1.6.5 知识树（KnowledgeTree）结构不变量与算法

| # | 不变量 | 触发错误 | 复杂度上限 | 对应条款 |
| --- | --- | --- | --- | --- |
| T-1 | 节点数 ≤ 10,000 | `TreeTooLarge { count, max: 10000 }` | O(1) | §6.3-5 |
| T-2 | `NodeId` 唯一 | `DuplicateId { entity: "node", id, occurrences }` | O(n log n) | SC-E-30 |
| T-3 | 非根节点父 ID 存在 | `ParentMissing { node_id, parent_id }` | O(n log n) | SC-E-23 |
| T-4 | 无自环 | `SelfParent { node_id }` | O(n) | SC-E-24 |
| T-5 | 无间接环 | `CycleDetected { node_id, ancestor_id, path }` | O(n·d)，d ≤ 33 | SC-E-25 |
| T-6 | 声明 `depth` == 真实链长 | `PathMismatch { node_id }` | O(n·d) | SC-E-27 |
| T-7 | 声明 `path` == 真实父链（含自身） | `PathMismatch { node_id }` | O(n·d) | SC-E-27 |
| T-8 | 真实链长 ≤ 32 | `DepthExceeded { node_id, depth, max: 32 }` | O(n·d) | SC-E-28 |
| T-9 | 同级标题（trim + 小写映射后）唯一 | `DuplicateSiblingTitle { parent_id, title }` | O(n log n) | SC-E-26 |
| T-10 | 所有非根节点可上溯到根 | 由 T-3 / T-5 覆盖（父缺失或环即不可达） | O(n·d) | §6.3-3 |
| T-11 | 子节点按 `(order_key, NodeId)` 升序 | 不产生错误；由 `children_of` 排序保证 | O(k log k) | SC-E-29 |

**算法要点（防栈溢出与确定性）**

1. **索引**：把节点按 `NodeId` 排序后建立 `Vec<(Ulid, usize)>`，父查找用 `binary_search_by_key`。**不使用 `HashMap`**（SC-E-52 要求遍历顺序稳定；虽然查找顺序不影响结果，但避免任何哈希迭代进入输出路径）。
2. **重复 ID**：排序后线性扫描，`occurrences` = 连续相同 ID 的计数（SC-E-30 要求"实际出现次数"）。
3. **上溯（迭代式）**：对每个节点维护 `stack: Vec<Ulid>` 与 `visited_walk: Vec<Ulid>`：
   - 每步：若 `parent` 不存在 → `ParentMissing`，终止该节点的上溯；
   - 若 `parent` 在当前 `visited_walk` 中 → `CycleDetected { node_id: 起点, ancestor_id: parent, path: visited_walk + [parent] }`（`path` 首尾相同）；
   - 若步数 > 33 → 停止（防止病态输入拖死），并根据"是否已检出环"决定报 `DepthExceeded` 还是 `CycleDetected`（环优先，见下）；
   - 若 `parent == None` → 得到根的路径，反向即真实父链。
4. **环优先于深度**：SC-E-25 要求检出 2 节点互指与多节点间接环。若先判深度，长环（>33）会被误报为 `DepthExceeded`。因此**先做环检测（最多 n 步 + 访问集）**，环检测通过后再判深度。实现上用一次上溯同时完成两者：先跑"最多 min(n, 33) 步"的环检测，命中环即报环；未命中环且步数到 33 仍未见根 → `DepthExceeded`。
5. **深度/路径比对**：真实父链（根 → 自身）算出后：
   - `真实链长 != 声明的 depth` → `PathMismatch`；
   - `真实链 != 声明的 path`（逐元素）→ `PathMismatch`；
   - `真实链长 > 32` → `DepthExceeded`（`depth` 字段填真实链长，便于定位"第 33 层"）。
6. **同级标题唯一**：构造 `Vec<(Option<Ulid> /*parent*/, String /*折叠标题*/, Ulid /*id*/)>`，按 `(parent, title)` 排序后线性扫描相邻重复；每组重复只报 1 条（`parent_id` 取该组父 ID，`title` 取折叠后标题的截断串）。`parent == None` 的根节点归入同一组（"根的同级"）。
7. **子节点稳定顺序**：`children_of(&self, parent: Option<NodeId>) -> Vec<&KnowledgeNode>`，先按 `order_key` 再按 `node_id` 升序（`sort_by_key` 是稳定排序，两次键合成元组一次排序）。

**复杂度推导（支撑 SC-E-01 的 50 ms 预算）**：`n = 10^4`，`d ≤ 33`。上溯总步数 ≤ `n × 33 = 3.3 × 10^5`；每步为一次二分查找（`log2(10^4) ≈ 14` 次比较）→ 约 `4.6 × 10^6` 次比较，现代 CPU 上 < 10 ms。排序两项各 `O(n log n) ≈ 1.3 × 10^5` 次比较。合计预算余量充足；实测数值由 `perf_budget.rs` 在 release 下给出（§2.7）。

### 2.1.7 错误收集与稳定排序

**排序键（SC-E-44）**：`(entity_rank: u8, field: &'static str, id: u128, hint: u32)`

| 分量 | 取值 | 说明 |
| --- | --- | --- |
| `entity_rank` | `kp = 0`、`source = 1`、`node = 2`、`tree = 3`、`id = 4` | 与规格"实体类型 → 字段名 → 实体 ID"一致 |
| `field` | 变体的 `field()`，无字段时为 `""` | 字典序（`&'static str` 的字节序） |
| `id` | 变体携带的 ID 的 `u128`；无 ID 时为 0 | 字节序 |
| `hint` | 集合元素索引（`sources[i]`、`aliases[i]`、`nodes[i]`），标量字段为 0 | 区分同字段的多条错误 |

**唯一构造路径**：`ValidationErrors` 的字段私有，只能由 `ValidationErrors::finish(Vec<DomainError>)` 构造；`finish` 内部执行：

1. `sort_by_key(sort_key)`（稳定排序，保持同键的收集顺序）；
2. `dedup()`（去掉完全相等的重复项；`DomainError` 派生 `PartialEq`）。

调用方拿到的是 `&[DomainError]` / `impl Iterator`，**无法构造未排序的集合**。这是把"SC-E-44 的排序不变量"从约定提升为**类型保证**的手段（决策 D-5）。

**为什么不依赖 `HashMap`**：SC-E-52 要求同一逻辑集合多次遍历输出稳定顺序。校验路径上所有分组/去重都用 `Vec + sort`，不使用任何哈希容器进入输出路径（决策 D-6）。

**确定性链**：相同输入 → 相同的输入遍历顺序（`Vec` 顺序 + 索引）→ 相同的错误构造顺序 → 稳定排序 → 相同字节序列。SC-E-03 的"逐字节相同"由此成立。

### 2.1.8 性能预算的落地约束

| 预算 | 约束 | 实现约束 |
| --- | --- | --- |
| 单实体校验 p95 ≤ 1 ms（SC-E-01） | 单次 Kp 校验只做线性遍历 + 一次排序（`aliases`/`tags` ≤ 20，`sources` ≤ 50） | 不得在热路径做 `String` 克隆；归一化只产生一次 `String`（`Cow` 借用优先） |
| 1 万节点树 ≤ 50 ms（SC-E-01） | 上溯 + 3 次排序 | 不得递归；不得为每个节点分配独立 `Vec`（父链缓冲复用一个 `Vec`，用长度截断而非重新分配） |
| 错误数量不设上限（SC-E-04） | 全错输入（1 万节点全违规）时不得 OOM | 收集器预分配 `Vec::with_capacity(min(n, 1024))`；不设截断上限（截断会违反 SC-E-04） |
| 原文截断 ≤ 32 字符（SC-E-05） | 构造期一次 | 截断在错误构造时完成，`Display` 不再计算 |

## 2.2 接口设计

### 2.2.1 总体设计

**接口分类（按稳定性分级）**

| 类别 | 接口 | 稳定性 | 变更策略 |
| --- | --- | --- | --- |
| ID 编解码 | `Ulid::parse` / `to_text` / `from_parts` / `from_u128` / `to_u128` / `timestamp_ms` / `randomness` / `is_nil` / `NIL` | **稳定** | 只增不改；语义变更须走新类型 |
| ID 生成 | `UlidGenerator::new` / `generate` / `last_timestamp_ms` | **稳定** | 只增不改 |
| 实体 ID | `KpId` / `NodeId` / `SourceId` 的 `new` / `from_parts` / `parse` / `as_ulid` / `to_text` | **稳定** | 只增不改 |
| 实体构造 | `Kp::try_new` / `validate`、`Source::try_new`、`Tag::parse`、`KnowledgeNode::try_new`、`KnowledgeTree::try_new` | **实验**（首个业务切片，T-11+ 会因持久化需求扩展输入结构） | 允许新增可选字段；删除须走新入口 |
| 实体读取 | 各实体 getter、`KnowledgeTree::roots` / `children_of` / `get` / `path_of` | **稳定** | 只增不改 |
| 错误 | `DomainError`（`#[non_exhaustive]`）、`code()` / `entity()` / `field()`、`ValidationErrors` | **稳定**（错误码永不改名，SC-E-08） | 只增变体 |
| 内部 | `text::*`（`pub(crate)`） | 不对外 | 自由重构 |

**接口继承体系**：无。`sc-core` 不对外暴露 trait（SC-E-54 已裁决"直接传值注入"），因此不存在 `trait Clock` / `trait Entropy` / `trait Repository` 这类抽象面。

**为什么 `DomainError` 标注 `#[non_exhaustive]`（决策 D-7）**

`#[non_exhaustive]` 让下游 crate 的 `match` 必须带通配分支，从而允许**将来新增变体而不破坏编译**。这与 SC-E-42 的"同一变体不得重命名"互为补充：老的错误码永不改，新的错误码可以加。代价是下游无法穷尽匹配——但下游的正确用法是读 `code()` 做 UI 映射（规格 §5.4.2 交互流程），而不是穷尽 `match`。

### 2.2.2 `sc_core::ulid` 接口清单

```rust
// 常量
pub const ULID_TEXT_LEN: usize = 26;
pub const CROCKFORD_ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
pub const ULID_TIMESTAMP_MAX: u64 = 0x0000_FFFF_FFFF_FFFF; // 2^48 - 1

// 值类型（内部仅一个私有 u128 字段；不派生 Default，避免与"实体 ID 禁 Nil"冲突）
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ulid { /* 私有 */ }

impl Ulid {
    pub const NIL: Ulid;
    pub const fn from_u128(value: u128) -> Ulid;
    pub const fn to_u128(self) -> u128;
    pub const fn is_nil(self) -> bool;
    pub const fn timestamp_ms(self) -> u64;     // 高 48 位
    pub const fn randomness(self) -> u128;      // 低 80 位
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<Ulid, DomainError>;
    pub fn parse(text: &str) -> Result<Ulid, DomainError>;
    pub fn to_text(self) -> String;
}

impl core::fmt::Display for Ulid;   // 26 字符大写
impl core::fmt::Debug for Ulid;     // 与 Display 同形，便于日志
impl core::str::FromStr for Ulid;   // Err = DomainError

// 生成器（有状态值对象；状态由调用方持有）
pub struct UlidGenerator { /* 私有：last_ms: Option<u64>, last_random: u128 */ }
impl UlidGenerator {
    pub const fn new() -> UlidGenerator;
    pub fn generate(
        &mut self,
        timestamp_ms: u64,
        randomness: [u8; 10],
    ) -> Result<Ulid, DomainError>;
    pub fn last_timestamp_ms(&self) -> Option<u64>;
}
```

| 接口 | 业务说明 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- | --- |
| `Ulid::from_parts` | 用外部注入的时间戳与随机值直接编码 | `timestamp_ms ≤ 2^48-1` | 返回值的 `timestamp_ms()` / `randomness()` 与入参逐位相等 | `InvalidId { kind: TimestampOverflow }` |
| `Ulid::parse` | 解析 26 字符文本（大小写混合） | 无 | 失败时不产生部分结果（无部分解析状态） | `InvalidId` 的 `Length` / `Charset` / `Overflow` |
| `Ulid::to_text` | 输出规范文本 | 无 | 恒为 26 个 ASCII 大写字符 | 无 |
| `UlidGenerator::generate` | 单调生成 | 首次调用无前置；之后 `timestamp_ms` 不得小于已发出的最大时间戳 | 返回值**严格大于**上次返回值（按 `Ord`） | `ClockWentBackwards` / `InvalidId { kind: TimestampOverflow }` |
| `UlidGenerator::last_timestamp_ms` | 只读观测 | 无 | 首次调用返回 `None` | 无 |

**调用示例（调用方视角，非实现代码）**

```rust
use sc_core::ulid::{Ulid, UlidGenerator};

// 1) 边界适配层从系统时钟与熵源取值（sc-core 之外）
let now_ms: u64 = 1_731_000_000_000;
let entropy: [u8; 10] = [7u8; 10];

// 2) 解析外部文本（例如云表回读）
let id = Ulid::parse("01JAVN2Y6Z8Q4K3M5P7R9T1VWX")?;
assert_eq!(id.to_text().len(), 26);

// 3) 单调生成
let mut generator = UlidGenerator::new();
let first = generator.generate(now_ms, entropy)?;
let second = generator.generate(now_ms, entropy)?;
assert!(second > first);
```

### 2.2.3 `sc_core::error` 接口清单

```rust
pub type Validation<T> = Result<T, ValidationErrors>;

#[non_exhaustive]
pub enum DomainError { /* 20 个变体，见 §2.4 */ }

impl DomainError {
    pub fn code(&self) -> &'static str;        // 形如 "domain.empty_field"
    pub fn entity(&self) -> &'static str;      // "kp" / "source" / "node" / "tree" / "id"
    pub fn field(&self) -> &'static str;       // 无字段定位时为 ""
}

impl core::fmt::Display for DomainError;        // 单行，见 §2.4.3
impl std::error::Error for DomainError;         // source() 返回 None

pub struct ValidationErrors { /* 私有：Vec<DomainError>，构造时已排序去重 */ }
impl ValidationErrors {
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn as_slice(&self) -> &[DomainError];
    pub fn iter(&self) -> core::slice::Iter<'_, DomainError>;
    pub fn contains_code(&self, code: &str) -> bool;
    pub fn into_vec(self) -> Vec<DomainError>;
}
impl<'a> IntoIterator for &'a ValidationErrors;  // Item = &'a DomainError
impl From<DomainError> for ValidationErrors;     // 单错误 → 单元素集合（便于在聚合入口使用 `?`）
```

**两级错误形态的约定（决策 D-11）**

| 层级 | 接口 | 返回类型 | 理由 |
| --- | --- | --- | --- |
| 标量构造器 | `Ulid::parse`、`KpId::parse`、`Difficulty::new`、`KpType::parse`、`Tag::parse` | `Result<T, DomainError>` | 单个值只可能有一个失败原因，`DomainError` 是精确类型 |
| 聚合入口 | `Kp::try_new`、`Source::try_new`、`KnowledgeNode::try_new`、`KnowledgeTree::try_new` | `Validation<T>` | 必须一次返回全部违规（SC-E-04） |

`impl From<DomainError> for ValidationErrors` 让聚合入口内部可以用 `?` 调用标量构造器（失败即"一条错误"），而对外仍然是集合类型。这避免了"标量构造器也返回 `Vec`"的过度设计（每条标量错误都要分配一个 `Vec`）。

| 接口 | 业务说明 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- | --- |
| `code()` | UI 映射与日志检索的稳定键 | 无 | 对同一变体恒定；前缀恒为 `domain.` | 无 |
| `entity()` | 排序与展示分组的实体名 | 无 | 与 §2.4.1 的 `entity` 列一致 | 无 |
| `field()` | 定位字段 | 无 | 变体无字段定位时返回 `""`（SC-E-43 由"字段非空或 ID 非 Nil"二选一保证） | 无 |
| `ValidationErrors::as_slice()` | 只读访问已排序集合 | 无 | 切片顺序即稳定排序序 | 无 |

**调用示例（调用方视角）**

```rust
use sc_core::error::{DomainError, ValidationErrors};
use sc_core::knowledge::{Kp, KpInput};

match Kp::try_new(input) {
    Ok(kp) => { /* 消费实体 */ }
    Err(errors) => {
        for error in errors.iter() {
            // UI 只依赖稳定错误码，不解析文案
            ui_binding(error.code(), error.field());
        }
    }
}
```

### 2.2.4 `sc_core::id` 接口清单

```rust
// 三个独立 newtype，字段私有，零开销包装
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct KpId(/* Ulid */);
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(/* Ulid */);
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(/* Ulid */);

impl KpId {
    pub fn new(value: Ulid) -> Result<KpId, DomainError>;      // Nil → NilIdForbidden{entity:"kp"}
    pub fn from_parts(timestamp_ms: u64, randomness: [u8; 10]) -> Result<KpId, DomainError>;
    pub fn parse(text: &str) -> Result<KpId, DomainError>;     // 委托 Ulid::parse + Nil 检查
    pub fn as_ulid(self) -> Ulid;
    pub fn to_text(self) -> String;
}
// NodeId / SourceId 同形，仅 entity 名分别为 "node" / "source"
```

| 接口 | 业务说明 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- | --- |
| `KpId::new` | 从 `Ulid` 构造实体 ID | 无 | 结果永不等于 `NIL` | `NilIdForbidden { entity: "kp" }` |
| `KpId::parse` | 从文本构造实体 ID | 无 | 大小写混合可接受，`to_text()` 输出大写 | `InvalidId` / `NilIdForbidden` |
| `as_ulid` | 降级到通用 ULID（用于排序、序列化） | 无 | 值不变 | 无 |

**类型隔离的落地（SC-E-39）**：三个 newtype **不提供**任何互相转换的 `From`/`Into`，也不提供 `From<Ulid>`（必须显式 `new`/`parse`，以便检查 Nil）。因此 `let kp: KpId = node_id;` 必然编译失败，错误信息为 `expected KpId, found NodeId`。验证方式为 `compile_fail` doctest（§2.6.5）。

### 2.2.5 `sc_core::knowledge` 接口清单

```rust
// 常量（所属模块 = knowledge.rs，本文档 §2.1.3 的"常量归属表"）
pub const MAX_CANONICAL_NAME_CHARS: usize = 200;
pub const MAX_DEFINITION_CHARS: usize = 4_000;
pub const MAX_ALIASES: usize = 20;
pub const MAX_ALIAS_CHARS: usize = 100;
pub const MAX_TAGS: usize = 20;
pub const MAX_TAG_CHARS: usize = 50;
pub const MAX_SOURCES_PER_KP: usize = 50;
pub const MAX_QUOTE_CHARS: usize = 2_000;

// 类型（区分大小写的精确文本）
pub enum KpType { Concept, Method, Case, Tool }
pub const KP_TYPE_ALLOWED: [&str; 4] = ["Concept", "Method", "Case", "Tool"];
impl KpType {
    pub fn as_str(self) -> &'static str;
    pub fn parse(text: &str) -> Result<KpType, DomainError>;
}

// 难度（闭区间 1..=5）
pub struct Difficulty(/* u8 */);
impl Difficulty {
    pub const MIN: u8 = 1;
    pub const MAX: u8 = 5;
    pub fn new(value: u8) -> Result<Difficulty, DomainError>;
    pub fn value(self) -> u8;
}

// 标签（值即规范名，Q-6：不引入 TagId）
pub struct Tag(/* String，构造时已规范化 */);
impl Tag {
    pub fn parse(text: &str) -> Result<Tag, DomainError>;
    pub fn as_str(&self) -> &str;
}

// 输入结构（借用，校验期零拷贝；通过后由实体持有 owned 值）
pub struct SourceQuoteInput<'a> {
    pub source_id: SourceId,
    pub quote: &'a str,
}
pub struct KpInput<'a> {
    pub id: KpId,
    pub canonical_name: &'a str,
    pub definition: &'a str,
    pub kp_type: KpType,
    pub difficulty: Difficulty,
    pub aliases: &'a [&'a str],
    pub tags: &'a [&'a str],
    pub sources: &'a [SourceQuoteInput<'a>],
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
    pub version: u64,
}

// 实体（字段私有，只读访问）
pub struct SourceQuote { /* id: SourceId, quote: String */ }
impl SourceQuote {
    pub fn id(&self) -> SourceId;
    pub fn quote(&self) -> &str;
}

pub struct Kp { /* 11 个私有字段 */ }
impl Kp {
    pub fn validate(input: &KpInput<'_>) -> Result<(), ValidationErrors>;
    pub fn try_new(input: KpInput<'_>) -> Validation<Kp>;
    pub fn id(&self) -> KpId;
    pub fn canonical_name(&self) -> &str;
    pub fn definition(&self) -> &str;
    pub fn kp_type(&self) -> KpType;
    pub fn difficulty(&self) -> Difficulty;
    pub fn aliases(&self) -> &[String];
    pub fn tags(&self) -> &[Tag];
    pub fn sources(&self) -> &[SourceQuote];
    pub fn created_at_ms(&self) -> u64;
    pub fn updated_at_ms(&self) -> u64;
    pub fn version(&self) -> u64;
}

// 来源实体（F1 四入口的元数据载体）
pub enum SourcePlatform { BrowserExtension, MobileShare, LocalFile, Screenshot }
pub const SOURCE_PLATFORM_ALLOWED: [&str; 4] =
    ["BrowserExtension", "MobileShare", "LocalFile", "Screenshot"];
impl SourcePlatform {
    pub fn as_str(self) -> &'static str;
    pub fn parse(text: &str) -> Result<SourcePlatform, DomainError>;
}

pub struct SourceInput<'a> {
    pub id: SourceId,
    pub platform: SourcePlatform,
    pub url: Option<&'a str>,
    pub title: Option<&'a str>,
    pub author: Option<&'a str>,
    pub captured_at_ms: u64,
    pub content_hash: &'a str,
}

pub struct Source { /* 7 个私有字段 */ }
impl Source {
    pub fn try_new(input: SourceInput<'_>) -> Validation<Source>;
    pub fn id(&self) -> SourceId;
    pub fn platform(&self) -> SourcePlatform;
    pub fn url(&self) -> Option<&str>;
    pub fn title(&self) -> Option<&str>;
    pub fn author(&self) -> Option<&str>;
    pub fn captured_at_ms(&self) -> u64;
    pub fn content_hash(&self) -> &str;
}
```

| 接口 | 业务说明 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- | --- |
| `Kp::validate` | 只校验不构造（用于"先检查再决定是否落库"） | 无 | 返回的错误集合已排序去重 | 全部 Kp 相关变体 |
| `Kp::try_new` | 校验并构造 | 无 | 成功时实体字段均已归一化（trim / 折叠 / 排序 / 去重） | 同上 |
| `KpType::parse` | 文本 → 枚举 | 文本必须精确匹配 PascalCase | 失败不降级为 `Concept`（SC-E-14） | `InvalidEnumValue { field: "kp.kp_type" }` |
| `Tag::parse` | 文本 → 规范标签 | 无 | 长度 1–50；内部空白已折叠 | `EmptyField` / `FieldTooLong` |
| `Source::try_new` | 校验并构造来源 | 无 | `url` 为 `None` 时仅允许 `LocalFile` / `Screenshot` | 见 §2.1.6.3 |

**调用示例（调用方视角）**

> 示例位于返回 `Validation<T>` 的函数内；`?` 依赖 `From<DomainError> for ValidationErrors`（§2.2.3）。

```rust
use sc_core::knowledge::{Difficulty, Kp, KpInput, KpType, SourceQuoteInput};
use sc_core::id::{KpId, SourceId};

let input = KpInput {
    id: kp_id,
    canonical_name: "  增长黑客  ",
    definition: "以数据驱动快速验证增长假设的方法体系",
    kp_type: KpType::Method,
    difficulty: Difficulty::new(3)?,
    aliases: &["  Growth Hacking ", "GROWTH HACKING"],
    tags: &[" AI ", "增长 ", "增长"],
    sources: &[SourceQuoteInput { source_id: source_id, quote: "第一章……" }],
    created_at_ms: 1_731_000_000_000,
    updated_at_ms: 1_731_000_060_000,
    version: 0,
};

let kp = Kp::try_new(input)?;
assert_eq!(kp.canonical_name(), "增长黑客");
assert_eq!(kp.aliases(), ["growth hacking"]);  // 归一 + 去重 + 码点排序
```

### 2.2.6 `sc_core::tree` 接口清单

```rust
pub const MAX_DEPTH: u32 = 32;
pub const MAX_TREE_NODES: usize = 10_000;
pub const MAX_NODE_TITLE_CHARS: usize = 200;

pub struct NodeInput<'a> {
    pub id: NodeId,
    pub parent_id: Option<NodeId>,
    pub title: &'a str,
    pub path: &'a [NodeId],
    pub depth: u32,
    pub order_key: i64,
    /// 仅参与 `RootHasParent` 判定，不存入实体（§2.1.6.4，决策 D-8）
    pub declared_root: bool,
}

pub struct KnowledgeNode { /* 6 个私有字段 */ }
impl KnowledgeNode {
    pub fn try_new(input: NodeInput<'_>) -> Validation<KnowledgeNode>;
    pub fn id(&self) -> NodeId;
    pub fn parent_id(&self) -> Option<NodeId>;
    pub fn title(&self) -> &str;
    pub fn path(&self) -> &[NodeId];
    pub fn depth(&self) -> u32;
    pub fn order_key(&self) -> i64;
    pub fn is_root(&self) -> bool;   // parent_id().is_none()，无存储字段
}

pub struct KnowledgeTree { /* 私有：Vec<KnowledgeNode>，按 NodeId 升序 */ }
impl KnowledgeTree {
    /// 一站式构造：逐节点本地校验 + 全树结构校验，两阶段错误合并返回
    pub fn try_new(inputs: &[NodeInput<'_>]) -> Validation<KnowledgeTree>;
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;                       // 恒 false（树至少 1 节点）
    pub fn get(&self, id: NodeId) -> Option<&KnowledgeNode>;
    pub fn roots(&self) -> Vec<&KnowledgeNode>;           // 由 parent_id 为空推导
    pub fn children_of(&self, parent: Option<NodeId>) -> Vec<&KnowledgeNode>;
    pub fn path_of(&self, id: NodeId) -> Option<&[NodeId]>;
}
```

| 接口 | 业务说明 | 前置条件 | 后置条件 | 异常映射 |
| --- | --- | --- | --- | --- |
| `KnowledgeNode::try_new` | 单节点本地校验 | 无 | 成功时标题已 trim、`path` 末元素 = `id` | `EmptyField` / `FieldTooLong` / `SelfParent` / `PathMismatch` / `DepthExceeded` / `RootHasParent` |
| `KnowledgeTree::try_new` | 全树校验 | `inputs.len() ≥ 1` | 成功时 `roots()` 至少 1 个，`children_of` 顺序稳定 | 全部树变体 |
| `children_of` | 取同级子节点 | 无 | 按 `(order_key, NodeId)` 升序 | 无 |
| `roots` | 取根集合 | 无 | 按 `NodeId` 升序（多根，Q-4） | 无 |

**`declared_root` 的设计代价（如实登记）**：该字段是"调用方意图"的声明，仅用于触发 `RootHasParent`（SC-E-22）。它带来一个可在调用方误填的字段（`parent_id = None` 且 `declared_root = false`），此时实体仍按"根"处理（`is_root()` 派生），不产生错误。这不是规格冲突（§6.2-7 要求"父为空 ⇔ 根"，派生实现天然成立），但**输入面多了一个 bool**，列入 §2.11 的 `U-4`。

**调用示例（调用方视角）**

```rust
use sc_core::tree::{KnowledgeTree, NodeInput};

let inputs = [
    NodeInput { id: r, parent_id: None, title: "增长运营", path: &[r], depth: 1,
                order_key: 0, declared_root: true },
    NodeInput { id: c, parent_id: Some(r), title: "获客", path: &[r, c], depth: 2,
                order_key: 10, declared_root: false },
];

let tree = KnowledgeTree::try_new(&inputs)?;
assert_eq!(tree.roots().len(), 1);            // 多根时可为 > 1
assert_eq!(tree.children_of(Some(r)).len(), 1);
```

## 2.3 数据模型

### 2.3.1 设计目标

| 目标 | 具体要求 | 落地手段 |
| --- | --- | --- |
| 非法状态不可表示 | 构造出的实体必定满足全部不变量 | 字段私有 + 唯一构造入口 `try_new` + `Input` 校验 |
| 术语与规格一致 | 类型名与 §2 术语表逐项对应 | `Kp` / `KnowledgeNode` / `KnowledgeTree` / `Source` / `Tag` / `KpId` / `NodeId` / `SourceId` |
| 零 IO / 零持久化知识 | 不出现表名、列类型、索引、迁移 | 只在 `Input`/实体层建模；存储契约留给 `sc-store` |
| 规模与容量 | 单树 ≤ 10,000 节点；单 Kp 来源 ≤ 50 | 常量集中在所属模块；树构造首步即做规模判定 |
| 与存量数据兼容 | 只承诺字符串契约（26 字符 ULID、规范名） | `to_text()` / `parse()` 成对；不承诺 JSON 编码（Q-3） |

### 2.3.2 模型实现

```plantuml
@startuml
skinparam classAttributeIconSize 0
hide circle

class Ulid {
  +NIL : Ulid
  +from_u128(value) : Ulid
  +to_u128() : u128
  +from_parts(ms, randomness) : Result<Ulid>
  +parse(text) : Result<Ulid>
  +to_text() : String
  +timestamp_ms() : u64
  +randomness() : u128
}

class KpId
class NodeId
class SourceId

class Kp {
  canonical_name : String
  definition : String
  kp_type : KpType
  difficulty : Difficulty
  aliases : Vec<String>
  tags : Vec<Tag>
  sources : Vec<SourceQuote>
  created_at_ms : u64
  updated_at_ms : u64
  version : u64
  +try_new(input) : Validation<Kp>
}

class SourceQuote {
  quote : String
}

class Tag {
  name : String
}

class Source {
  platform : SourcePlatform
  url : Option<String>
  title : Option<String>
  author : Option<String>
  captured_at_ms : u64
  content_hash : String
}

class KnowledgeNode {
  parent_id : Option<NodeId>
  title : String
  path : Vec<NodeId>
  depth : u32
  order_key : i64
  +is_root() : bool
}

class KnowledgeTree {
  +try_new(inputs) : Validation<KnowledgeTree>
  +roots() : Vec<KnowledgeNode>
  +children_of(parent) : Vec<KnowledgeNode>
}

class DomainError
class ValidationErrors

Ulid <|-- KpId
Ulid <|-- NodeId
Ulid <|-- SourceId

Kp "1" *-- "1..50" SourceQuote : sources
Kp "1" *-- "0..20" Tag : tags
Kp "1" --> "1" KpId : id
SourceQuote "1" --> "1" SourceId : source_id
Source "1" --> "1" SourceId : id

KnowledgeTree "1" *-- "1..10000" KnowledgeNode : nodes
KnowledgeNode "1" --> "0..1" KnowledgeNode : parent_id
KnowledgeNode "1" --> "1" NodeId : id
KnowledgeNode "1" --> "1..33" NodeId : path

Kp ..> DomainError : 失败时
KnowledgeTree ..> DomainError : 失败时
ValidationErrors "1" o-- "0..*" DomainError
@enduml
```

**对象生命周期（四段式）**

```plantuml
@startuml
[*] --> 输入态 : 调用方构造 KpInput / NodeInput / SourceInput
输入态 --> 校验态 : try_new / validate
校验态 --> 实体态 : 无错误 → 归一化并接管所有权
校验态 --> 错误态 : 有错误 → ValidationErrors（已排序）
错误态 --> [*] : 调用方按 code() 处理
实体态 --> [*] : 只读消费（getter），无 setter
@enduml
```

**创建与销毁策略**

| 策略 | 规则 | 理由 |
| --- | --- | --- |
| 创建 | 只能经 `try_new`；`Input` 结构字段 `pub` 但**不实现 `Default`** | 迫使调用方逐字段显式赋值，避免"空值实体" |
| 销毁 | 无 `Drop` 实现；实体随作用域释放 | 无句柄、无外部资源 |
| 复制 | 实体不实现 `Copy`（含 `String`/`Vec`），但实现 `Clone` | 复制成本显式可见；ID 类型是 `Copy` |
| 变更 | **本切片不提供任何变更 API**（Q-8：不做删除/移动/撤销） | 变更语义属 F5/T-18 |

**持久化策略（明确"不设计"的部分）**

| 项 | 本切片 | 后续归属 |
| --- | --- | --- |
| 表名 / 列名 / 列类型 | **不定义** | `sc-store`（T-11+） |
| 索引 / 迁移 | **不定义** | `sc-store` |
| 序列化格式（JSON/二进制） | **不定义**（Q-3 禁 `serde`） | 由 `sc-store` 引入并登记 |
| `root_ids` 的持久化列 | **不定义**（D-4：内存树按 `parent_id` 推导根） | `sc-store` |
| 乐观锁字段的递增语义 | 只校验"非负"（`u64`） | F5 挂载流程 |

## 2.4 错误类型设计

### 2.4.1 变体清单（20 条）与 `code()` 映射

> **口径差异（如实登记）**：规格 §5.4.3 的表格列 **18 条**；但 §6.1-10 要求 `TimestampOrder`（错误码 `domain.timestamp_order`）、§6.3-5 要求 `TreeTooLarge`（`domain.tree_too_large`）。二者**不在** §5.4.3 表内。本文档按"正文优先"实现 **20 条**，并把"18 vs 20"登记为 `V-3`（§2.10）。SC-E-42 的验收"变体集合与 §5.4.3 清单一一对应"因此会产生 2 条差集，需在 T-07 报告中如实写明。

| # | 变体 | 载荷（类型安全） | `code()` | `entity()` | `field()` | 触发来源 | 条款 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1 | `EmptyField` | `field: &'static str` | `domain.empty_field` | `kp` / `node` | `kp.canonical_name` 等 | 规范名/定义/标签/标题为空 | SC-E-11 / SC-E-13 / SC-E-17 / SC-E-21 |
| 2 | `FieldTooLong` | `field, max: usize, actual: usize` | `domain.field_too_long` | `kp` / `node` / `source` | 同上 | 规范名 201、定义 4001、别名 >100、标题 >200 等 | SC-E-12 |
| 3 | `FieldLengthOutOfRange` | `field, min: usize, max: usize, actual: usize` | `domain.field_length_out_of_range` | `kp` / `source` | `kp.sources[i].quote` | 引用 0 或 2001；URL 长度越界 | SC-E-19 |
| 4 | `InvalidEnumValue` | `field: &'static str, allowed: &'static [&'static str]` | `domain.invalid_enum_value` | `kp` / `source` | `kp.kp_type` / `kp.difficulty` / `source.platform` | 类型/难度/平台不在枚举内 | SC-E-14 / SC-E-15 |
| 5 | `EmptyCollection` | `field: &'static str` | `domain.empty_collection` | `kp` | `kp.sources` | 来源数为 0 | SC-E-18 |
| 6 | `DuplicateReference` | `field: &'static str, id: SourceId` | `domain.duplicate_reference` | `kp` | `kp.sources` | 同一 Kp 内重复 `SourceId` | SC-E-20 |
| 7 | `AliasEqualsCanonical` | `alias: String`（已截断） | `domain.alias_equals_canonical` | `kp` | `kp.aliases` | 别名归一后等于规范名 | SC-E-16 |
| 8 | `RootHasParent` | `node_id: NodeId` | `domain.root_has_parent` | `node` | `node.parent_id` | `declared_root && parent_id.is_some()` | SC-E-22 |
| 9 | `ParentMissing` | `node_id: NodeId, parent_id: NodeId` | `domain.parent_missing` | `node` | `node.parent_id` | 父 ID 不在节点集合内 | SC-E-23 |
| 10 | `SelfParent` | `node_id: NodeId` | `domain.self_parent` | `node` | `node.parent_id` | `parent_id == Some(id)` | SC-E-24 |
| 11 | `CycleDetected` | `node_id: NodeId, ancestor_id: NodeId, path: Vec<NodeId>` | `domain.cycle_detected` | `node` | `node.parent_id` | 自环 / 互指 / 间接环；`path` 首尾相同 | SC-E-25 |
| 12 | `DuplicateSiblingTitle` | `parent_id: NodeId, title: String`（已截断） | `domain.duplicate_sibling_title` | `node` | `node.title` | 同父下归一标题相同 | SC-E-26 |
| 13 | `DuplicateId` | `entity: &'static str, id: Ulid, occurrences: usize` | `domain.duplicate_id` | `node` | `node.id` | 重复 `NodeId` | SC-E-30 |
| 14 | `PathMismatch` | `node_id: NodeId` | `domain.path_mismatch` | `node` | `node.path` | `path`/`depth` 与父链不一致 | SC-E-27 |
| 15 | `DepthExceeded` | `node_id: NodeId, depth: u32, max: u32` | `domain.depth_exceeded` | `node` | `node.depth` | 声明或真实深度 > 32 | SC-E-28 |
| 16 | `InvalidId` | `kind: InvalidIdKind` | `domain.invalid_id` | `id` | `""` | 长度/字符集/首字符溢出/时间戳溢出 | SC-E-32/-33/-34 |
| 17 | `NilIdForbidden` | `entity: &'static str` | `domain.nil_id_forbidden` | `id` | `""` | Nil ULID 作为实体 ID | SC-E-40 |
| 18 | `ClockWentBackwards` | `last_ms: u64, injected_ms: u64` | `domain.clock_went_backwards` | `id` | `""` | 注入时间戳小于已发出最大值 | SC-E-38 |
| 19 | `TimestampOrder` | `field: &'static str` | `domain.timestamp_order` | `kp` / `source` | `kp.updated_at_ms` | `updated_at_ms < created_at_ms` | §6.1-10（无 EARS） |
| 20 | `TreeTooLarge` | `count: usize, max: usize` | `domain.tree_too_large` | `tree` | `""` | 节点数 > 10,000 | §6.3-5（无 EARS） |

```rust
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum InvalidIdKind {
    /// 长度 ≠ 26（不做 trim、不补零）
    Length { actual: usize },
    /// 出现 Crockford 字符集之外的字符（0 基索引）
    Charset { position: usize },
    /// 首字符 > '7'（130 位布局溢出 128 位）
    Overflow { first_char: char },
    /// 时间戳 > 2^48 - 1（生成入口）
    TimestampOverflow { injected_ms: u64 },
}
```

### 2.4.2 `Display` / `std::error::Error` 的手写契约（零依赖，Q-2 裁决）

**`Display` 输出格式（单行，无换行、无堆栈、无 debug 缩进）**

```
<code>: <k>=<v>[ <k>=<v>]*
```

| 变体 | 输出样例 | 说明 |
| --- | --- | --- |
| `EmptyField { field: "kp.canonical_name" }` | `domain.empty_field: field=kp.canonical_name` | 不含原值 → 无泄露风险 |
| `FieldTooLong { field: "kp.canonical_name", max: 200, actual: 201 }` | `domain.field_too_long: field=kp.canonical_name max=200 actual=201` | `actual` 为真实计数 |
| `FieldLengthOutOfRange { field: "kp.sources[0].quote", min: 1, max: 2000, actual: 0 }` | `domain.field_length_out_of_range: field=kp.sources[0].quote min=1 max=2000 actual=0` | 定位到索引 |
| `InvalidEnumValue { field: "kp.kp_type", allowed: &["Concept","Method","Case","Tool"] }` | `domain.invalid_enum_value: field=kp.kp_type allowed=Concept\|Method\|Case\|Tool` | 允许值用 `\|` 分隔，避免与空格混淆 |
| `CycleDetected { node_id, ancestor_id, path }` | `domain.cycle_detected: node_id=01H… ancestor_id=01H… path=01H…>01H…>01H…` | `path` 用 `>` 连接，首尾相同 |
| `DuplicateId { entity: "node", id, occurrences: 2 }` | `domain.duplicate_id: entity=node id=01H… occurrences=2` | — |
| `InvalidId { kind: Charset { position: 3 } }` | `domain.invalid_id: kind=charset position=3` | `kind` 用小写标识 |
| `InvalidId { kind: TimestampOverflow { injected_ms: 281_474_976_710_656 } }` | `domain.invalid_id: kind=timestamp_overflow injected_ms=281474976710656` | — |
| `ClockWentBackwards { last_ms: 1000, injected_ms: 999 }` | `domain.clock_went_backwards: last_ms=1000 injected_ms=999` | 两个时间戳都出现 |

**手写实现的四条硬规则**

1. `fmt` 内**不分配**（除既有 `String` 字段外），不调用可能失败的格式化器；所有分支都返回 `fmt::Result`。
2. `Display` 的**任何分支**不得输出 `'\n'`；不调用 `Debug` 的派生格式（`{:?}` 对 `Vec` 会产生换行）。
3. `std::error::Error::source()` 恒为 `None`（无嵌套错误，SC-E-46）。
4. 原文字段（`alias`、`title`）**在构造时已截断**，`Display` 直接输出；`ValidationErrors` 只保存 `DomainError`，不再保存原始输入。

**截断规则（SC-E-05）**：`truncate_display(&str) -> String`

| 输入字符数 `c` | 输出 | 输出字符数 |
| --- | --- | --- |
| `c ≤ 32` | 原样 | `c` |
| `c ≥ 33` | 前 32 个 `char` + `'…'` | **33** |

- 计数单位是 **Unicode 标量值**（`chars().count()`），不是字节；
- 只在 `AliasEqualsCanonical.alias` 与 `DuplicateSiblingTitle.title` 两处使用（其余变体不含原文）；
- 因"`Display` 输出为单行"，`'…'`（U+2026）是单字符，不影响行数。

### 2.4.3 可定位性（SC-E-43）的判定方式

SC-E-43 要求"每个错误至少携带一个字段名或实体 ID"。本设计中：

| 分组 | 变体 | 定位依据 |
| --- | --- | --- |
| 有字段名 | #1–#6、#8–#12、#14、#15、#19 | `field()` 非空 |
| 有实体 ID | #8–#15、#16（`position`）、#17（`entity`）、#18（时间戳） | ID/索引/实体名非空 |
| 有集合规模 | #20 | `count` + `max` |

**校验方式**：`error_contract.rs` 对 20 个变体逐一断言 `!field().is_empty() || 定位载荷非空`（§2.6.6）。

## 2.5 纯函数边界与依赖断言

### 2.5.1 允许 / 禁止清单

| 类别 | 允许 | 禁止 | 条款 |
| --- | --- | --- | --- |
| `std` 模块 | `core::fmt`、`core::str`、`core::cmp`、`core::iter`、`core::convert`、`std::error::Error`、`std::string::String`、`std::vec::Vec`、`std::borrow::Cow`、`std::collections::BTreeMap`（如需有序映射） | `std::fs`、`std::net`、`std::process`、`std::env`、`std::time::{SystemTime, Instant}`、`std::thread`、`std::sync::{Mutex, OnceLock, atomic}`、`std::os` | SC-E-50 / SC-E-51 |
| 第三方 crate | 无 | `ulid`、`thiserror`、`serde`、`rand`、`anyhow`、`reqwest`、`tokio`、`tauri`、`proptest`、`trybuild`、`rstest`、`insta` | SC-E-49 / Q-1 / Q-2 / Q-3 |
| workspace crate | 无（`sc-core` 出度 0） | 任何 `sc-*` | SC-E-48 |
| 全局可变状态 | 无 | `static mut`、`OnceLock` 缓存、`thread_local!` | SC-E-51 |
| 时间 / 随机 | 仅作为**参数**或生成器**实例状态** | 读取系统时钟、采集系统熵 | SC-E-51 / SC-E-54 |
| 文件 / 网络 / 进程 | 无 | 任何句柄、路径字面量、URL 字面量（注释与测试同禁） | SC-E-06 / SC-E-50 |
| 分配 | `String` / `Vec`（`std` 堆分配） | 全局分配器替换、`Box<dyn Trait>` 抽象面 | — |

> **"零 IO"的判定口径**：不是"运行时不产生副作用"，而是**代码中不出现任何 IO 符号**（可静态扫描）。这样才可被 §2.5.2 的命令证伪。

### 2.5.2 六条断言（本机可执行）

| # | 命令 | 期望 | 本轮基线（改动前） | 实现后期望 |
| --- | --- | --- | --- | --- |
| A-1 | `cargo tree -p sc-core` | 输出仅 1 行且不含第二个 `sc-` | 1 行（F-5） | 仍 1 行 |
| A-2 | `cargo metadata --no-deps --format-version 1` 解析 `sc-core.dependencies` | 数组长度 = 0 | 0（F-6） | 0 |
| A-3 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`core_sc_deps=0`；`external=0`；`dev_edges=0 build_edges=0` | 9/0（F-12） | 9/0 |
| A-4 | `grep -rnE 'std::fs\|std::net\|std::process\|std::env\|SystemTime::now\|Instant::now\|reqwest\|tokio\|tauri\|anyhow\|static mut' crates/sc-core/src` | 命中 0 | 0 | 0 |
| A-5 | `grep -rn '#!\[feature' crates/sc-core/src` | 命中 0 | 0 | 0 |
| A-6 | `python3 -B -c "import tomllib;d=tomllib.load(open('Cargo.lock','rb'));print(len([p for p in d['package'] if p['name'].startswith('sc-')]))"` | 9（全部为 workspace 成员） | 9（F-7） | 9 |

**为什么用 `grep` 而不是新写脚本（决策 D-10）**

规格 SC-A6 已把这条命令写成验收口径（`spec.md:531`）；新增 Python 校验器会扩大 L2 层的脚本面，并需要在 T-06 的 `check_script_stdlib_only` / `check_py_deps_empty` 之外再登记，属于不必要的范围扩张。**保持"验收命令 = spec 原文命令"** 可以避免"脚本自证脚本"的空转。

### 2.5.3 编译期自证（比 grep 更强的一层）

| 手段 | 作用 | 落地位置 |
| --- | --- | --- |
| `#![deny(missing_docs)]` | 强制每个公共项有 `///`（SC-E-07） | `lib.rs` 顶部 |
| `#![forbid(unsafe_code)]` | 排除 `static mut`、裸指针、FFI 的整类风险 | `lib.rs` 顶部 |
| `#![no_implicit_prelude]`？ | **不采用**：会让 `Vec`/`String` 全部显式导入，可读性代价大于收益 | — |
| workspace `clippy::unwrap_used = "deny"` | 生产代码无裸 `unwrap` | `Cargo.toml:30-31` |
| `clippy.toml` 的 `allow-unwrap-in-tests` | 测试内可用 `unwrap` | `clippy.toml:1-3` |

> `#![forbid(unsafe_code)]` 不改变任何验收口径，但能让"零 IO"的论证更硬：没有 `unsafe` 就无法绕过类型系统去触碰文件描述符或环境指针。

## 2.6 测试设计

### 2.6.1 测试文件的职责划分

| 文件 | 覆盖条款 | 用例数（设计值） | 关键断言 |
| --- | --- | --- | --- |
| `tests/ulid_vectors.rs` | SC-E-31/-35/-36/-37/-38 | 8 | 32 组向量往返；大小写等价；三方序一致；1000 次单调；`2^80-1` 后进位；回拨错误；Nil 文本 |
| `tests/id_rules.rs` | SC-E-32/-33/-34/-40 | 7 | 长度 0/25/27；`I/L/O/U/-/空格`；首字符 `8/9/Z` 拒绝、`0/7` 接受；Nil 拒绝 |
| `tests/kp_rules.rs` | SC-E-11…-20 + §6.1 | 14 | 9 组边界（SC-A9-1…5）+ 定义 4000/4001 + 别名 20/21 + 标签 20/21 + 来源 50/51 + `TimestampOrder` |
| `tests/node_rules.rs` | SC-E-21/-22/-24/-28 | 6 | 标题空/空白/200/201；`declared_root` 带父；深度 32/33 |
| `tests/tree_rules.rs` | SC-E-23/-25/-26/-27/-30 | 11 | 重复 ID（`occurrences=2/3`）；父缺失；同级同名（同父/异父）；path 篡改（中间/长度）；自环；A↔B；A→B→C→A；多根；规模 10001 |
| `tests/error_contract.rs` | SC-E-05/-08/-41/-42/-43/-46 | 6 | 20 变体 `code()` 前缀；`Display` 无 `\n`；`source()` 为 `None`；截断 ≤ 33；可定位；变体清单差集 |
| `tests/determinism.rs` | SC-E-03/-29/-44/-52 | 4 | 100 次输出指纹唯一；乱序输入同结果；子节点顺序唯一；错误序列同序 |
| `tests/perf_budget.rs` | SC-E-01/-02 | 3 | `p95_ms ≤ 1`、`tree_10k_ms ≤ 50`，全部 `#[ignore]` |
| `src/ulid.rs`（内联 `#[cfg(test)]`） | SC-E-31/-34 | 4 | 位运算边界（`0`、`2^48-1`、全 `0xFF` 随机、首字符 `7`） |
| `src/text.rs`（内联 `#[cfg(test)]`） | SC-E-05/-16/-17 | 6 | 截断 32/33；多字节字符计数；空白折叠；小写映射 |

**合计设计值**：69 个用例（59 个集成 + 10 个内联）。实现阶段以 `cargo test -p sc-core -- --list` 的实际输出登记（SC-A3 要求"用例数 = 实现阶段登记数"）。

### 2.6.2 SC-A9 九组边界的用例映射

| 验收编号 | 边界 | 用例名（设计值） | 断言 |
| --- | --- | --- | --- |
| SC-A9-1 | 空值 | `kp::empty_canonical_name`、`kp::blank_definition`、`node::blank_title` | 三种空白输入均 `EmptyField`，字段名正确 |
| SC-A9-2 | 长度边界 | `kp::canonical_name_len_200_ok`、`kp::canonical_name_len_201_err` | 200 → Ok；201 → `FieldTooLong{max:200,actual:201}` |
| SC-A9-3 | 枚举边界 | `kp::kp_type_all_legal`、`kp::kp_type_illegal`、`kp::difficulty_bounds` | 4 合法值 Ok；`""`/`"概念"`/`"Other"`/`"concept"` 失败；难度 `1,5` Ok、`0,6` 失败（`u8` 无 `-1`，见 §2.6.8 注） |
| SC-A9-4 | 规范化 | `kp::alias_normalization`、`kp::tag_normalization`、`kp::alias_equals_canonical` | `[" 增长 ","GROWTH","growth",""]` → `["growth","增长"]`；空标签 → `EmptyField`；别名=规范名 → `AliasEqualsCanonical` |
| SC-A9-5 | 来源边界 | `kp::sources_empty`、`kp::quote_length_bounds`、`kp::duplicate_source_id` | 0 条 → `EmptyCollection`；quote 1/2000 Ok、0/2001 Err；重复 ID → `DuplicateReference{id}` |
| SC-A9-6 | 根与深度 | `node::root_with_parent`、`node::depth_32_ok`、`node::depth_33_err` | `RootHasParent`；32 Ok；33 → `DepthExceeded{depth:33,max:32}` |
| SC-A9-7 | 重复 ID 与父缺失 | `tree::duplicate_node_id`、`tree::parent_missing`、`tree::duplicate_sibling_title`、`tree::path_tampered` | `DuplicateId{occurrences:2}`；`ParentMissing{两个 ID}`；同父同名 Err、异父同名 Ok；篡改 path → `PathMismatch` |
| SC-A9-8 | 自引用与环 | `tree::self_loop`、`tree::mutual_loop`、`tree::three_node_cycle` | `SelfParent`；`CycleDetected{path 首尾相同}`；`CycleDetected`（3 节点） |
| SC-A9-9 | 非法 ULID | `id::length_0_25_27`、`id::charset_i_l_o_u`、`id::first_char_overflow`、`id::nil_forbidden` | `InvalidId{kind=Length/Charset/Overflow}`；26 个 `0` → `NilIdForbidden` |

### 2.6.3 表驱动（仅标准库）

ULID 向量表以常量数组形式内嵌，不做外部文件读取（SC-E-53 禁 IO）：

```rust
// 设计形态（调用方视角的测试数据，非实现）
const VECTORS: &[(u64, [u8; 10], &str)] = &[
    (0, [0u8; 10], "00000000000000000000000000"),
    (0, [0xFFu8; 10], "0000000000ZZZZZZZZZZZZZZZZ"),
    (0x0000_FFFF_FFFF_FFFF, [0u8; 10], "7ZZZZZZZZZ0000000000000000"),
    // …共 32 组：时间戳 {0, 1, 2^47, 2^48-1} × 随机值 {全 0, 全 1, 单字节 1, 交替}
];
```

| 表驱动维度 | 规模 | 断言 |
| --- | --- | --- |
| 时间戳边界 | `0`、`1`、`2^47`、`2^48-1` | 编码后首字符 ∈ `0..=7` |
| 随机值边界 | 全 `0`、全 `0xFF`、最低字节 1、最高字节 1 | 往返一致 |
| 文本变体 | 大写 / 小写 / 混合 | 解析结果相等，`to_text()` 恒大写 |

**32 组的构成**：`4 时间戳 × 4 随机值 = 16` 组 + 16 组"伪随机（SplitMix64 生成）"。共 32，与 SC-A11 的 `vectors=32` 对齐。

### 2.6.4 属性式验证（自实现 SplitMix64，仅标准库）

| 属性 | 生成方式 | 迭代次数 | 判定 |
| --- | --- | --- | --- |
| 往返 | `ms ∈ [0, 2^48-1]`、`rand ∈ [0, 2^80-1]` 伪随机 | 10,000 | `Ulid::parse(&from_parts(ms, r).to_text()).to_u128() == expected` |
| 序一致性 | 同上，两两比较 | 1,000 对 | `a.cmp(b)` 与 `a.to_text().cmp(&b.to_text())` 同号 |
| 生成单调 | 固定 `ms`，随机值伪随机 | 1,000 | 序列严格递增 |
| 截断幂等 | 随机 `String`（1–200 字符） | 1,000 | `truncate_display(x).chars().count() ≤ 33` 且对结果再截断不变 |

SplitMix64 是 12 行、无依赖、可复现的确定性伪随机生成器（种子固定，便于失败复现）。**不引入 `proptest`** 的原因不只是"未安装"，而是 `check_dev_edges` 要求 `dev_edges=0`（§1.2.2）。

### 2.6.5 类型隔离的 `compile_fail` doctest（SC-A13，零工具）

`trybuild` 未安装且不允许引入，改用 Rust 内建的负向编译测试：

| 手段 | 位置 | 验证命令 | 局限（如实登记） |
| --- | --- | --- | --- |
| `compile_fail` doctest | `id.rs` 的 `KpId` 文档块 | `cargo test -p sc-core --doc` | 需要链接环境（本机 F-14 阻塞）；只能断言"编译失败"，不能断言失败**原因** |
| 正向用例 | `tests/id_rules.rs` | `cargo test -p sc-core` | 同上 |

设计决定在 `KpId` 的文档中放置一段：

````text
/// ```compile_fail
/// use sc_core::id::{KpId, NodeId};
/// let node = /* 构造一个 NodeId */;
/// let kp: KpId = node;   // 期望编译失败：类型不兼容
/// ```
````

**局限说明（必须写进 T-07 报告）**：`compile_fail` 只保证"这段代码不能编译"，若把它写坏成语法错误也会"通过"。因此配套一条**正向对照**：同一文档块下方再放一个 ```` ``` ````（应编译）示例，证明两个类型的构造与使用本身可编译。SC-A13 在无链接环境时登记"未验证"（`V-2`）。

### 2.6.6 错误契约的可执行断言

| 断言 | 做法 | 覆盖 |
| --- | --- | --- |
| 变体集合 | 一个 `const ALL_CODES: &[&str]` 列出 20 个码，逐个构造变体并比对 `code()` | SC-E-42 |
| 无重复码 | `ALL_CODES` 排序后相邻不等 | SC-E-08 |
| `Display` 单行 | 对 20 个变体的 `to_string()` 断言 `!s.contains('\n') && !s.contains('\r')` | SC-E-46 |
| `source()` 为 `None` | `std::error::Error::source(&e).is_none()` | SC-E-46 |
| 截断 | 500 字符的 `alias` 构造后，`Display` 中该片段的字符数 ≤ 33 | SC-E-05 |
| 可定位 | 见 §2.4.3 的三分组 | SC-E-43 |
| 聚合不丢失 | 同时构造 3 个违规的 Kp，`errors.len() == 3` | SC-E-04 |

### 2.6.7 确定性指纹（SC-A10 的口径替代）

规格 SC-A10 期望 `sha256=<hex> runs=100`。**标准库没有 SHA-256**，且零依赖下无法引入。设计采用：

| 方案 | 输出 | 可复现性 | 结论 |
| --- | --- | --- | --- |
| `std::collections::hash_map::DefaultHasher` | `u64` | 同一进程内稳定，**跨 Rust 版本不保证** | 可用作"100 次是否一致"，不能作为长期基线 |
| 自实现 FNV-1a 64 | `u64`（16 位十六进制） | 完全确定、跨版本稳定、12 行 | **采用** |
| 自实现 SHA-256 | 32 字节 | 需约 80 行 + 常量表 | 不采用（与"零依赖"无关但属无收益复杂度） |

**口径偏差登记（`V-9`）**：T-07 报告写 `fnv1a64=<hex> runs=100`，并**明确注明**"spec 的 sha256 未被满足，原因是标准库无 SHA-256 且禁第三方；FNV-1a 提供等价的'100 次一致'判定，但不具备密码学抗碰撞性"。不得把 `fnv1a64` 写成 `sha256`。

### 2.6.8 测试的副作用禁令与两处口径注意

| 检查 | 命令 | 期望 |
| --- | --- | --- |
| 测试不联网 / 不读写文件 | `grep -rnE 'std::fs|std::net|std::process|std::env|TcpStream|File::' crates/sc-core/tests` | 命中 0 |
| 测试不依赖外部进程 | 同上（`Command`） | 命中 0 |
| 用例可枚举 | `cargo test -p sc-core -- --list` | 与登记数一致（SC-A3） |

**口径注意 1**：SC-A9-3 要求难度 `-1` 失败。本设计的 `Difficulty::new(value: u8)` **无法表达 -1**（类型层面拒绝）。因此用例拆为：`Difficulty::new(0)` 与 `new(6)` 失败；"负数"以"不可构造"登记（`tests/kp_rules.rs` 的注释 + 正向对照 `new(1)`/`new(5)` 通过）。这是**强类型带来的口径收紧**，不是漏测。

**口径注意 2**：SC-A9-1 要求 `"\t\n"` 作为空白失败。`str::trim()` 按 Unicode `White_Space` 判定，`\t`/`\n` 均属其中，故 `trim()` 后为空 → `EmptyField`。

## 2.7 验收命令与预期输出

### 2.7.1 两栏表：本机可执行 / 只能 CI 或修复环境后执行

| 编号 | 命令 | 期望 | 本机当前（2026-11-19） | 归类 |
| --- | --- | --- | --- | --- |
| SC-A1 | `grep -c '^| SC-E-' docs/specs/sc_core_domain/spec.md` | `54` | 可执行（spec 未改动） | **本机** |
| SC-A2 | `cargo test -p sc-core` | 退出码 0，`0 failed` | **不可执行**（链接失败，F-14） | **CI / 修复环境** |
| SC-A3 | `cargo test -p sc-core -- --list` | 用例数 = 登记数 | 不可执行（同上） | CI |
| SC-A4 | `cargo tree -p sc-core` | 1 行，无第二个 `sc-` | 可执行（F-5） | **本机** |
| SC-A5 | `cargo metadata --no-deps` + `Cargo.lock` 解析 | `deps=0`、`lock_third_party=0` | 可执行（F-6/F-7） | **本机** |
| SC-A6 | `grep -rnE 'std::fs\|…\|static mut' crates/sc-core/src` | 命中 0 | 可执行 | **本机** |
| SC-A7 | `cargo fmt --all -- --check && cargo clippy -p sc-core --all-targets -- -D warnings` | 退出码 0 | 可执行（F-9/F-10）；`--all-targets` 会编译测试但**不链接** | **本机** |
| SC-A8 | `grep -rn '#!\[feature' crates/sc-core/src` | 命中 0 | 可执行 | **本机** |
| SC-A9 | 边界用例 9 组 | 全通过 | 不可执行（F-14） | CI |
| SC-A10 | 确定性 100 次 | 单一指纹（`fnv1a64`，见 §2.6.7） | 不可执行 | CI |
| SC-A11 | ULID 向量 | `vectors=32 monotonic=1000 backwards=ok` | 不可执行 | CI |
| SC-A12 | `cargo test -p sc-core --release perf_ -- --nocapture` | `p95_ms ≤ 1`、`tree_10k_ms ≤ 50` | 不可执行 | CI |
| SC-A13 | `cargo test -p sc-core --doc` | 负向失败、正向通过 | 不可执行 | CI |
| SC-A14 | `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`、`edges=21` | 可执行（F-12） | **本机** |
| 附加 | `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0` | 可执行（F-11） | **本机** |
| 附加 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | `Ran 31 tests` / `OK` | 可执行（F-13） | **本机** |

**结论（不得修饰）**：T-07 的 14 项验收中，**7 项可在本机取得证据**（SC-A1、A4、A5、A6、A7、A8、A14）+ 2 项附加；**7 项依赖链接环境**（SC-A2、A3、A9、A10、A11、A12、A13）。因此**本机无法独立判定 T-07 达成**，必须由 CI 或修复后的本机补齐。

### 2.7.2 可执行的链接环境修复路径（供用户选择，不作为本设计的前提）

| 路径 | 操作 | 风险 |
| --- | --- | --- |
| ① 修复沙箱对 `/dev/null` 的限制 | 允许 `cc` 的 `sh -c … 2> /dev/null` 正常执行 | 需环境管理员介入；不改代码 |
| ② 换用不依赖 `xcodebuild` 探测的链接器 | `RUSTFLAGS="-C linker=/usr/bin/clang"` + `CC=/usr/bin/clang` | **本轮实测无效**（F-16），`cc` 仍在内部探测 |
| ③ 在 CI（`ubuntu-latest`）执行 | `cargo test -p sc-core` 于 Linux 链接器下运行 | 与本地 macOS 存在平台差异；需接受"仅 CI 证据" |
| ④ 交叉编译到非 macOS 目标 | 不推荐：会掩盖本机缺陷 | — |

## 2.8 对 T-06 校验器与基线的影响

### 2.8.1 必须修改的 2 个脚本文件（最小面）

| # | 文件 | 改动 | 行数变化 | 为什么必须改 |
| --- | --- | --- | --- | --- |
| M-1 | `scripts/check_repo_hygiene.py:17` | `SKELETON_PHASE_CRATES = set(contracts.EXPECTED_MEMBER_NAMES) - {"sc-core"}` | 1 行（替换） | `sc-core` 需要声明 `struct`/`fn`/`pub mod`，否则 `check_skeleton_size` 判红 |
| M-2 | `scripts/tests/test_repo_hygiene.py:89-103` | `test_skeleton_phase_crate_can_exit_scope` 改为"显式 `add("sc-core")` 造红 → `discard` 断言绿" | 约 3 行 | **不改会失败**：该用例第一步假设 `sc-core` 在集合内并断言"红"；M-1 之后集合内已无 `sc-core`，`assertFalse` 会失败 |

**M-2 的失败机理（复现步骤）**

1. 应用 M-1。
2. 运行 `python3 -B -m unittest discover -s scripts/tests -t scripts`。
3. 预期（当前代码）：`test_skeleton_phase_crate_can_exit_scope` **FAIL**，因为 `check_skeleton_size` 对 `sc-core` 已不再检查（`crate not in SKELETON_PHASE_CRATES` 即 `continue`），`lines` 中的 `pub struct KpId;` 不再违规 → 返回 `ok=True`，而用例断言 `ok=False`。
4. 修复后：用例在 `setUp` 中 `SKELETON_PHASE_CRATES.add("sc-core")`，恢复"红"的前提，再 `discard` 验证"绿"，`tearDown` 还原。31 个用例恢复全绿。

> M-2 是"改测试以适配被改的实现"，容易被误读为"为了让测试变绿而改测试"。必须写明：**断言对象没有放宽**（仍验证"集合内红、集合外绿"两种行为），只是把"默认集合包含 `sc-core`"这一**测试前置**改为**显式声明**。若不改 M-2，T-07 会带着 1 个失败用例交付，属于不可接受的债务。

### 2.8.2 计数变化（跨规格证据）

| 不变量 | T-06 基线（F-11） | T-07 实现后（预计） | 是否触发判红 |
| --- | --- | --- | --- |
| `I-1 rust_sources` | 9 | **23**（9 + 6 个 `src/*.rs` + 8 个 `tests/*.rs`） | **否**：断言已动态化（`scripts/tests/test_repo_hygiene.py:79-87`） |
| `I-2 tool_sources` | 16 | 16（不改脚本数量） | 否 |
| `I-3 non_rust_sources` | 16 `all_in=tool_layer` | 16 `all_in=tool_layer` | 否 |
| `I-4 forbidden_hits` | 0 | 0 | 否 |
| `check_skeleton_size` 的 `checked` | 9 | **8** | 否（T-06 spec §5.6.2 A10 不要求 `checked=9`） |
| `files`（`check_file_whitelist`） | 43 | **57**（43 + 14 个新 `.rs`） | 否（只判违规数 = 0） |
| 允许依赖边 | 21 | 21 | 否（不改 spec 表格） |
| `CONTRACT_SHA256` | `1a813c76…5dcdc9` | 不变 | 否（不改 T-06 spec） |

### 2.8.3 不改的基线文件（硬约束）

| 文件 | 状态 | 复核命令 |
| --- | --- | --- |
| `docs/specs/workspace_skeleton/spec.md` | **未改** | `shasum -a 256` 与 T-06 记录的 `49815440…a7aea4d8` 比对 |
| `docs/specs/workspace_skeleton/design.md` | **未改** | `bbc4cedc…ec2e570` |
| `docs/specs/workspace_skeleton/tasks.md` | **未改** | `db014f42…cc8bda6` |
| `.codeartsdoer/specs/workspace_skeleton/*` | **未改**，且与权威目录逐字节一致 | 两侧 `shasum` 成对比较 |
| `docs/specs/sc_core_domain/spec.md` | **未改** | `3b1ba971…03603` |

### 2.8.4 报告口径（T-07 交付时必须写清的三行）

1. `I-1 rust_sources=23`（**T-07 实测**），并注明"T-06 基线 9 为 T-06 时点值，未修改 T-06 文件"。
2. `check_skeleton_size: entries=9 checked=8`（`sc-core` 已退出骨架集合），并注明"其余 8 个 crate 的骨架约束仍然生效"。
3. `unused_crate_dependencies` **未启用**（Q-11 裁决），并注明与 T-06 spec §5.2.1-8 的**已知偏差**（该条款要求"T-07 起必须启用"，本切片按用户裁决不启用）。

## 2.9 SC-E 映射矩阵（54 条）

> 计数口径：以下表格恒为 54 行；"实现落点"列为文件/类型/常量，"验证落点"列为 §2.6 的用例或 §2.7 的命令。

| SC-E | 摘要 | 设计落点（章节） | 实现落点 | 验证落点 |
| --- | --- | --- | --- | --- |
| SC-E-01 | 单实体 1 ms / 万节点 50 ms | §2.1.8 | `knowledge.rs`、`tree.rs` | SC-A12 / `perf_budget.rs` |
| SC-E-02 | 超限须记录实测值 | §2.7.1 | 报告（非代码） | SC-A12 输出行 |
| SC-E-03 | 相同输入逐字节确定 | §2.1.7 | `error.rs`（唯一构造 + 稳定排序） | `determinism.rs` |
| SC-E-04 | 一次返回全部违规 | §2.1.6.1 | `ValidationErrors` | `kp_rules.rs::three_violations` |
| SC-E-05 | 原文截断 ≤ 32 + `…` | §2.4.2 | `text.rs::truncate_display` | `error_contract.rs::truncation` |
| SC-E-06 | 无凭据 / 无 endpoint / 无 URL 字面量 | §2.5.1 | 全部源文件 | SC-A6 + `check_cloud_keyword` |
| SC-E-07 | 公共 API 必须 `///` | §2.5.3 | `lib.rs` 的 `#![deny(missing_docs)]` | SC-A7 |
| SC-E-08 | 错误码稳定 | §2.4.1 | `DomainError::code` | `error_contract.rs::codes_unique` |
| SC-E-09 | edition 2024 / MSRV 1.85 / 无 nightly | §0.1 F-1、§2.5.3 | `Cargo.toml`、`rust-toolchain.toml` | SC-A7 / SC-A8 |
| SC-E-10 | 只新增 L1 层 `.rs` | §2.1.3 | 文件清单 | `check_file_whitelist` |
| SC-E-11 | 规范名为空 → `EmptyField` | §2.1.6.2 KP-1 | `knowledge.rs` | SC-A9-1 |
| SC-E-12 | 规范名 > 200 → `FieldTooLong` | KP-2 | 同上 | SC-A9-2 |
| SC-E-13 | 定义必填非空 | KP-3 | 同上 | SC-A9-1 |
| SC-E-14 | 类型枚举封闭 | KP-5 | `KpType::parse` | SC-A9-3 |
| SC-E-15 | 难度 1–5 | KP-6 | `Difficulty::new` | SC-A9-3 |
| SC-E-16 | 别名归一为有序去重集合 | KP-9 / KP-10 | `knowledge.rs` + `text.rs` | SC-A9-4 |
| SC-E-17 | 标签归一为有序去重集合 | KP-11 / KP-12 | `Tag::parse` | SC-A9-4 |
| SC-E-18 | 至少 1 条来源 | KP-13 | `knowledge.rs` | SC-A9-5 |
| SC-E-19 | 引用 1–2000 字符 | KP-14 | 同上 | SC-A9-5 |
| SC-E-20 | `SourceId` 唯一 | KP-15 | 同上 | SC-A9-5 |
| SC-E-21 | 节点标题非空 | N-1 | `tree.rs` | SC-A9-6 |
| SC-E-22 | 根节点父为空 | N-8 / D-3 / D-8 | `KnowledgeNode::try_new` | SC-A9-6 |
| SC-E-23 | 父节点必须存在 | T-3 | `KnowledgeTree::try_new` | SC-A9-7 |
| SC-E-24 | 禁止自引用 | N-4 / T-4 | 同上 | SC-A9-8 |
| SC-E-25 | 环检测含间接环与 `path` | T-5 | `tree.rs`（迭代上溯 + 访问集） | SC-A9-8 |
| SC-E-26 | 同级标题归一后唯一 | T-9 | `tree.rs` | SC-A9-7 |
| SC-E-27 | `path` 与父链、深度一致 | N-5 / N-6 / T-6 / T-7 | `tree.rs` | SC-A9-7 |
| SC-E-28 | 深度 > 32 拒绝 | N-3 / T-8 | 同上 | SC-A9-6 |
| SC-E-29 | 子节点稳定排序 | T-11 | `children_of` | SC-A10 / `determinism.rs` |
| SC-E-30 | 重复 `NodeId` 返回次数 | T-2 | `tree.rs` | SC-A9-7 |
| SC-E-31 | ULID 生成与往返一致 | §2.1.5.1 | `ulid.rs` | SC-A11 |
| SC-E-32 | 长度 ≠ 26 | §2.1.5.1 步骤 1 | 同上 | SC-A9-9 |
| SC-E-33 | 非 Crockford 字符 | §2.1.5.1 步骤 2 | 同上 | SC-A9-9 |
| SC-E-34 | 首字符 > 7 | §2.1.5.1 步骤 3 | 同上 | SC-A9-9 |
| SC-E-35 | 大小写不敏感、大写输出 | §2.1.5.2 | `Ulid::parse` / `to_text` | SC-A11 |
| SC-E-36 | `Ord` = 整数序 = 字典序 | §2.1.5.2 | `Ulid` 派生 + 编码表 | SC-A11 |
| SC-E-37 | 同毫秒严格单调、耗尽进位 | §2.1.5.3 | `UlidGenerator::generate` | SC-A11 |
| SC-E-38 | 时钟回拨拒绝 | §2.1.5.3 步骤 2 | 同上 | SC-A11 |
| SC-E-39 | `KpId`/`NodeId` 类型隔离 | §2.2.4 | `id.rs` 独立 newtype（无互转） | SC-A13 / `compile_fail` |
| SC-E-40 | 禁止 Nil ID | §2.1.5.1 步骤 5 / §2.2.4 | `id.rs` | SC-A9-9 |
| SC-E-41 | 单一 `DomainError` | §2.4.1 | `error.rs` | `error_contract.rs` |
| SC-E-42 | 稳定 `domain.*` 错误码 | §2.4.1 | `code()` | `error_contract.rs` |
| SC-E-43 | 错误可定位 | §2.4.3 | `field()` + ID 载荷 | `error_contract.rs` |
| SC-E-44 | 多错误稳定排序 | §2.1.7 / D-5 | `ValidationErrors::finish` | SC-A10 |
| SC-E-45 | 外部错误在边界转换 | §2.5.1 | 本切片无此类入口（扫描应为 0） | SC-A6 衍生检查 |
| SC-E-46 | `Display` 单行、无堆栈 | §2.4.2 | `impl Display` / `impl Error` | SC-A9 错误契约 |
| SC-E-47 | 可选 `thiserror` | §2.4.2（**不适用**） | 手写实现 | `V-6` |
| SC-E-48 | 零 `sc-*` 依赖 | §2.5.2 A-1/A-3 | `Cargo.toml` | SC-A4 / SC-A14 |
| SC-E-49 | 零第三方依赖 | §2.5.2 A-2/A-6 | 同上 | SC-A5 |
| SC-E-50 | 禁止 IO/网络/运行时符号 | §2.5.1 | 全部源文件 | SC-A6 |
| SC-E-51 | 只依赖入参、不读环境 | §2.5.1 / §2.1.5.3 | `UlidGenerator` 参数注入 | SC-A6 |
| SC-E-52 | 集合遍历顺序稳定 | §2.1.7 / D-6 | 无哈希容器进入输出路径 | SC-A10 |
| SC-E-53 | 测试无副作用 | §2.6.8 | `tests/*.rs` | SC-A2 + grep |
| SC-E-54 | 时间/随机由调用方注入 | §2.1.5.3 / Q-10 | `generate(ms, randomness)` | SC-A6 |

**映射计数复核**：本表行数 = **54**，与 `docs/specs/sc_core_domain/spec.md` 附录 A 的 54 行一一对应；类型分布仍为 5/3/20/2/24（未改动 spec）。

**按条款簇的落点统计**

| 簇 | 条款 | 主落点 | 条款数 |
| --- | --- | --- | --- |
| DFX | SC-E-01…10 | §2.1.8、§2.4.2、§2.5 | 10 |
| 知识点 | SC-E-11…20 | §2.1.6.2 | 10 |
| 树 | SC-E-21…30 | §2.1.6.4、§2.1.6.5 | 10 |
| ID | SC-E-31…40 | §2.1.5 | 10 |
| 错误 | SC-E-41…47 | §2.4 | 7 |
| 纯函数 | SC-E-48…54 | §2.5 | 7 |
| **合计** | | | **54** |

## 2.10 覆盖缺口与未验证项（如实登记，不修饰）

| 编号 | 类别 | 内容 | 影响 | 处置 |
| --- | --- | --- | --- | --- |
| **V-1** | 事实冲突 | 任务书称本机 `1.99.1`、1.85.0 未安装；本轮实测为 `1.85.0` 且 active（F-1/F-3） | 若不核对，G-05 会被错误地标为"未闭合" | 以实测为准，两份事实并列；请用户复核 |
| **V-2** | 环境阻塞 | 本机 `cargo test` 全族不可执行（F-14/F-15/F-16） | SC-A2/A3/A9/A10/A11/A12/A13 共 **7 项**无本机证据 | 归入 CI；§2.7.2 给出 4 条修复/替代路径 |
| **V-3** | 规格内部不一致 | §5.4.3 表 18 条 vs 正文新增 2 条（`TimestampOrder`、`TreeTooLarge`） | 实现 20 条后，SC-E-42 的"与 §5.4.3 清单一一对应"差集 = 2 | 按正文实现 20 条；报告中写明差集；`U-1` 请用户裁决是否回退到 18 |
| **V-4** | 规格覆盖缺口 | §6.4（Source 的 8 类约束）**无任何 EARS 条款**，但 `O-1` 把 `Source` 列为输出实体 | 若实现，属于"实现超出 EARS 表面"；若不实现，`O-1` 缺失一个实体 | **实现**，并在报告中标注"§6.4 约束无 EARS 对应"；`U-2` |
| **V-5** | 规格覆盖缺口 | §6.2-3 的"标题 ≤ 200 字符"、§6.1 的多项数量上限（别名/标签/来源）无 EARS 条款 | 同上 | **实现**，用已有的 `FieldTooLong`/`FieldLengthOutOfRange`，不新增变体 |
| **V-6** | 条款不适用 | SC-E-47（可选 `thiserror`） | Q-2 裁定不允许 → 条款不适用 | 报告中写"不适用（Q-2）"，不写"通过" |
| **V-7** | 工具缺失 | `just` / `cargo-nextest` / `cargo-deny` / `trybuild` 均未安装 | `just check`、`nextest`、`deny` 路径无证据 | 用等价命令；报告中注明"本地等价调用"（T-06 spec §5.6.3-4 允许） |
| **V-8** | CI 不可读 | GitHub Actions 结论本地不可读取 | CI 项无证据 | 只报本地实测；CI 记"未取得结果" |
| **V-9** | 验收口径偏差 | SC-A10 期望 `sha256`，标准库无 SHA-256 且禁第三方 | 报告不能写 `sha256=` | 用 FNV-1a 64，写 `fnv1a64=… runs=100`，并注明偏差 |
| **V-10** | 语义口径 | "大小写折叠"在 Unicode 严格定义下是 *case folding*（`ß→ss`），而 `to_lowercase()` 是 *lowercase mapping* | 若调用方期望 casefold 语义，`ß` 相关用例会不一致 | 采用 `to_lowercase()`（std 可用、确定性好），在 `text.rs` 文档写明口径；`U-5` |
| **V-11** | 范围裁决 | Q-7：规范名全局唯一**不在本切片** | 不提供跨 Kp 唯一校验 | 报告中写明"本切片无跨实体唯一性"，留给 F4 |
| **V-12** | 范围裁决 | Q-8：不做删除/移动/撤销 | `KnowledgeTree` 只读 | 无变更 API；不提供 `remove`/`move` |

## 2.11 待用户确认项

| 编号 | 问题 | 本文档默认口径 | 若否决的影响 |
| --- | --- | --- | --- |
| **U-1** | `DomainError` 变体数取 **20**（含 `TimestampOrder`、`TreeTooLarge`）还是 **18**（严格按 §5.4.3 表）？ | **20**（正文优先） | 改 18 则 §6.1-10 与 §6.3-5 的两条约束无错误可报，只能"静默接受非法输入"，与 SC-E-04 冲突 |
| **U-2** | `Source` 实体是否在本切片实现（§6.4 无 EARS 条款）？ | **实现** | 不实现则 `O-1` 只有 4 个实体，`Kp.sources` 退化为裸 `SourceId` + `quote`，丢失平台/URL/指纹校验 |
| **U-3** | `KnowledgeTree` 是否用"推导式根集合"（D-4）替代 `root_ids` 入参？ | **推导式** | 保留 `root_ids` 需新增 2 个错误变体，SC-E-42 的清单一致性进一步偏离 |
| **U-4** | `NodeInput` 是否保留 `declared_root: bool`（D-8）以承载 `RootHasParent`？ | **保留** | 去掉则 SC-E-22 无触发入口，`RootHasParent` 变体成为死代码 |
| **U-5** | "大小写折叠"采用 `to_lowercase()`（lowercase mapping）？ | **是** | 若要 casefold 语义，需自实现约 40 行的特殊映射表，且与 `std` 结果不一致 |
| **U-6** | 是否允许修改 `scripts/tests/test_repo_hygiene.py`（M-2）？ | **允许**（否则 31 个用例会 1 失败） | 不允许则 T-07 交付时 `verify-self` 非全绿，必须先把该用例改成"跳过"（等同降低覆盖） |
| **U-7** | SC-A10 用 `fnv1a64` 替代 `sha256` 是否接受？ | **接受**（零依赖下的唯一选择） | 不接受则需引入 SHA-256 实现（约 80 行）或第三方 crate（违反 Q-1/Q-3 的零依赖口径） |
| **U-8** | 原文截断在**构造期**完成（错误持有已截断 `String`）而非 `Display` 期？ | **构造期** | 改 `Display` 期需错误借用原始输入（引入生命周期参数），并使错误无法跨层传递 |
| **U-9** | 本机 7 项验收无证据，是否接受"T-07 状态保持进行中，待 CI 补齐"？ | **接受** | 不接受则需先修复沙箱（§2.7.2 路径 ①/②），本轮无法给出时间点 |
| **U-10** | `InvalidId` 的 `kind` 用强类型枚举 `InvalidIdKind`（4 子变体）而非字符串？ | **强类型** | 改字符串则 `kind` 值域不受编译器约束，且 `position`/`actual` 需用 `Option` 哑值 |

## 2.12 交付自检清单（实现阶段的准入条件）

| # | 检查 | 命令 | 通过判据 |
| --- | --- | --- | --- |
| 1 | 只新增 `.rs` | `git status --short`（或 `glob crates/sc-core/**/*.rs`） | 新增文件后缀全为 `.rs` |
| 2 | 零依赖 | `cargo tree -p sc-core` | 1 行 |
| 3 | 零外部包 | `Cargo.lock` 解析 | 9 包 |
| 4 | 无 IO 符号 | SC-A6 grep | 0 |
| 5 | 无 nightly | SC-A8 grep | 0 |
| 6 | 文档齐全 | `cargo clippy -p sc-core --all-targets -- -D warnings` | 0（`missing_docs` 生效） |
| 7 | 卫生校验 | `python3 -B scripts/check_repo_hygiene.py` | 8/0，`checked=8` |
| 8 | 依赖校验 | `python3 -B scripts/verify_deps.py` | 9/0，`edges=21` |
| 9 | 脚本自测 | `python3 -B -m unittest discover -s scripts/tests -t scripts` | 31/0 |
| 10 | fmt | `cargo fmt --all -- --check` | 0 |
| 11 | 测试 | `cargo test -p sc-core` | 0（**本机不可执行，见 V-2**） |
| 12 | 变体清单 | `error_contract.rs` 的 `ALL_CODES` 与 §2.4.1 比对 | 20/20 |

---

## 附录 A 与上游规格的引用对照（便于评审逐条回查）

| 规格位置 | 本文档位置 | 关系 |
| --- | --- | --- |
| §1.2 核心输入 I-1…I-5 | §2.2.5 `KpInput`/`SourceInput`、§2.1.5.3 `generate` | I-5（外部错误）在本切片无入口 |
| §1.3 核心输出 O-1…O-5 | §2.2.4–§2.2.6 | O-4 对应 `ValidationErrors` |
| §1.4 职责边界 1–8 | §2.5.1、§2.3.2"持久化策略" | 逐条落地 |
| §5.1.1 10 条 | §2.1.6.2 KP-1…KP-15 | 一一对应 |
| §5.2.1 10 条 | §2.1.6.4 N-1…N-8、§2.1.6.5 T-1…T-11 | 一一对应 |
| §5.3.1 10 条 | §2.1.5.1–§2.1.5.3 | 一一对应 |
| §5.4.1 7 条 + §5.4.3 表 | §2.4.1–§2.4.3 | 表 18 条 vs 实现 20 条，见 V-3 |
| §5.5.1 7 条 | §2.5.1–§2.5.3 | 一一对应 |
| §6.1–§6.5 数据约束 | §2.1.6.2–§2.1.6.4、§2.3.1 | 无 EARS 的部分见 V-4 / V-5 |
| 附录 B Q-1…Q-11 | §2.11 U-1…U-10 | 用户已裁决的 6 项沿用裁决；本设计新增 10 项待确认 |
| 附录 C C-1…C-5 | §2.8.1、§2.10 | C-1 已由 `SKELETON_PHASE_CRATES` 承接；C-2 由动态计数承接；C-5 = Q-11 |

---

**本文档到此结束。** 下一步（不在本代理职责内）：由 spec-task-agent 生成 `tasks.md`；由实现阶段按 §2.12 的 12 条准入条件逐项取证。