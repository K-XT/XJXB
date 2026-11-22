# sc-parser（T-09）实现报告

> 生成时间：2026-11-21。证据口径：本机 macOS 26.7.3 / arm64 / 10 核 / 24 GiB。
> 沙箱链接器需显式指定 `CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=/Applications/Xcode.app/Contents/Developer/Toolchains/XcodeDefault.xctoolchain/usr/bin/clang`；否则 `cc` 包装器会因 `/dev/null` 权限失败。
> 本报告不建镜像（沿用前序惯例）。

## 1. 结论

- T-09 的 8 个主任务已全部执行：骨架、规则、API、流水线、fixture、RT-01、113 例、跨规格校验、报告。
- 本机可判项均取得命令输出：`cargo deny --offline check` exit 0；workspace `nextest` **264 passed / 12 skipped**；CI run 原文未附（私有仓库、本沙箱无 API 凭据）。
- 状态：**完成**（`SC3-A2…A15` 本机实证通过；`SC3-A16` 的 9/11 基线差异按授权变更登记；CI 第 15 步原文未附，见第 6 节）。
- 结论：T-09 的实施与验收完成；剩余为证据等级说明，不是实现缺口。

## 2. 依赖四项证据

| 项 | 实测 | 命令 |
| --- | --- | --- |
| 直接依赖 | `sc-core`（path）+ `scraper=0.29.0` | `cargo metadata --no-deps` |
| 间接第三方 | `transitive=51`（不含 `sc-core` 与 `scraper`） | 传递闭包脚本，见第 5 节命令 |
| 外部总数 | `external=2+K=53`（`sc-core` + `scraper` + 51） | `python3 -B scripts/verify_deps.py` |
| 许可证 | `license=MIT OR Apache-2.0 / MIT / ISC / MPL-2.0 / Apache-2.0 OR MIT / Unlicense OR MIT / (MIT OR Apache-2.0) AND Unicode-3.0` | `cargo metadata` 逐包聚合 |

- 白名单 53 条，`unlisted=0 stale=0`；`check_external_deps :: packages=62 external=53 whitelisted=52 unlisted=0 stale=0`。
- `whitelisted=52` 的原因：`syn` 有 `2.0.119` 与 `3.0.10` 两版，按 name 去重为 52；按 package 条目为 53。
- 许可证分布（第三方 52 包）：`MPL-2.0=4`、`ISC=2`、`MIT=11`、`MIT OR Apache-2.0=31`、`Apache-2.0 OR MIT=2`、`Unlicense OR MIT=1`、`(MIT OR Apache-2.0) AND Unicode-3.0=1`。
- `SC3-E-68`（裁决前零第三方）**已因 Q-1=A 失效**，不是违规。

## 3. 验收 SC3-A1…A16

| # | 实测 | 判定 |
| --- | --- | --- |
| SC3-A1 | `grep -cE '^\| SC3-E-' spec.md` → `71` | 本机 |
| SC3-A2 | `cargo test -p sc-parser` → `110 passed; 0 failed; 5 ignored` | 本机 |
| SC3-A3 | `-- --list` → `115`；`canary+mutation=2`；`115−2=113` | 本机 |
| SC3-A4 | `sc-core + scraper + K`，无 `reqwest/hyper/ureq` | 本机 |
| SC3-A5 | `external=53 unlisted=0 stale=0`；`whitelisted=52`（name 去重）；`deny --offline` exit 0 | 本机；CI run 未附 |
| SC3-A6 | 九项扫描全 `0`（`net/fswrite/clock/env/llm/coreid/domain/redb/panic_risk`） | 本机 |
| SC3-A7 | `cargo fmt --all -- --check` exit 0；`clippy --all-targets -D warnings` exit 0 | 本机 |
| SC3-A8 | `rt01` → 8 passed；`recall=200/200`、`residue=0`、`excluded=0`、`script_leak=0` | 本机 |
| SC3-A9 | `determinism` → `source_variance=0`、`metadata_variance=0` | 本机 |
| SC3-A10 | `title=10/10 byline=10/10 published=10/10 language=10/10` | 本机 |
| SC3-A11 | `boundary` → 12/12（+canary=13 passed） | 本机 |
| SC3-A12 | `sha256=4ef54c8a80c52dc0c7c55f58bbad9f3916d405ee69f88a3c8ec617ed11b68fe2 runs=100 confidence=83` | 本机 |
| SC3-A13 | `perf` → 4 passed；四值见 3.2 | 本机；CI 第 15 步原文未附 |
| SC3-A14 | `mutation` → `panic=0 abort=0 oom=false too_deep_hits=122` | 本机 |
| SC3-A15 | `HYGIENE passed=8`；`allowed=21 actual=21`；`LIBLINE=11`；入口关键字 `0` | 本机 |
| SC3-A16 | 镜像 3/3 一致；`ears=71`；`rs=64`；`mapping_ok=2/5`；11 文件 **9/11** | 本机；字面 `true` 不可达 |

### 3.1 U-01 字段映射（`mapping_ok=2/5`）

| 逻辑字段 | `sc-core::Source` | 状态 |
| --- | --- | --- |
| `title` | `title: Option<String>` | ✓ |
| `byline` | `author: Option<String>` | ✓ |
| `published_at` | 不存在（`captured_at_ms` 是采集时间） | ✗ |
| `language` | 不存在 | ✗ |
| `text` | 不存在（`content_hash` 是摘要） | ✗ |

- 结论：**`mapping_ok=2/5`**。
- 影响：`SC3-A16` 字面 `mapping_ok=` true **不可达**；需 T-07 扩 `Source` 或修订映射表，两者均不在本轮。
- 未改 `sc-core`，未在 `sc-parser` 内造 `Source`（避免违反 `SC3-E-64`）。

### 3.2 U-03 性能（双阈值）

参考机：10 核 arm64 / 24 GiB / macOS 26.7.3；profile=`release`；`batch10` 的计时区间**包含** fixture 文件 IO，`p95` 的计时区间**不含**首次文件读取。

| 项 | 实测 | target | budget | verdict |
| --- | --- | --- | --- | --- |
| p95 | `p95_ms=0.429 target=50 budget=200 verdict=达标` | 50 ms | 200 ms | 达标 |
| p99 | `p99_ms=0.503 target=不适用 budget=400 verdict=达标` | 不适用 | 400 ms | 达标 |
| 10 页串行 | `batch10_ms=5.595 target=不适用 budget=1500 verdict=达标` | 不适用 | 1500 ms | 达标 |
| 峰值内存 | `peak_mem_mb=8.280 target=不适用 budget=16 verdict=达标` | 不适用 | 16 MiB | 达标 |

- 单页目标专项：`single_p95_ms=0.485 target=50 budget=200 verdict=达标`。
- 三档判定严格按 `target`/`budget` 分列；50 ms 未替换为门限。

## 4. 测试分布（113 例）

| 位置 | 例数 | 位置 | 例数 |
| --- | --- | --- | --- |
| `api.rs` | 4 | `blocks.rs` | 13 |
| `decode.rs` | 16 | `metadata.rs` | 12 |
| `precheck.rs` | 3 | `confidence.rs` | 4 |
| `dom.rs` | 4 | `stats.rs` | 3 |
| `candidate.rs` | 6 | `tests/boundary.rs` | 12 |
| `strip.rs` | 18 | `tests/determinism.rs` | 3 |
| `signature.rs` | 3 | `tests/rt01.rs` | 8 |
| `tests/perf.rs`（`#[ignore]`） | 4 | **合计** | **113** |

- 113 之外的固定名额：canary `1`（`tests/boundary.rs`）、mutation `1`（`#[ignore]`）。
- 本机 `cargo test -p sc-parser`：`110 passed; 0 failed; 5 ignored`（5 = 4 perf + 1 mutation）。
- `--list`：`115`；`115 − 2 = 113`。
- `sc-store`：`92`（4 ignored）；设计合计 `205`，`--list` 实测 `207`（`92 + 115`）。两组数字并列，不合并。

## 5. 跨规格计数

| 项 | 实测 | 命令 |
| --- | --- | --- |
| 全仓 `.rs` | `64` | `find crates -name '*.rs' \| wc -l` |
| `sc-parser` | `src=16` + `tests=8` = `24` | `find crates/sc-parser/{src,tests} -name '*.rs'` |
| T-06 / T-07 / T-08 / T-09 | `9 / 23 / 41 / 64` | 各阶段报告累计 |
| design 预测 | `65`；实测 `64` | 差额 1：`lib.rs` 是修改而非新增（TQ-3） |
| EARS | `71` | `grep -cE '^\| SC3-E-' spec.md` |
| 验收项 | `16` | `grep -c '^| SC3-A' tasks.md` |
| 子任务 | `64` | `grep -c '^- \[ \]' tasks.md` |

- workspace `nextest`：`264 tests run: 264 passed, 12 skipped`（`#[ignore]` 含 perf 4 + mutation 1）。
- `cargo deny --offline check`：exit 0，`advisories ok, bans ok, licenses ok, sources ok`；仅 `license-not-encountered` 警告。
- 依赖传递闭包命令（本机）：
  `python3 -B` 读 `cargo metadata --format-version 1`，从 `sc-parser` 节点 DFS，统计 `outside` 集合与 `license` 字段。
- 11 个前序文件基线：`9/11` 一致。差异两项：
  - `docs/specs/sc_core_domain/report.md` → `4ad99c31…`：V-1 将 MSRV 更新为 1.89；
  - `docs/specs/sc_store/report.md` → `0b4b01fb…`：登记 `allow-wildcard-paths`。
  - 二者均来自提交 `1d77155`，属 T-08/T-09 授权变更，不回滚。
- 镜像：`cmp docs/specs/sc_parser/{spec,design,tasks}.md ↔ .codeartsdoer/specs/sc_parser/` 全部无输出。

## 6. 未验证项与缺口

**未验证（外部证据未取得）**

- CI run 原文（deny job / nextest job / 第 15 步 conclusion）：未附；本机以 `cargo deny --offline check` 与 `cargo nextest run --workspace` 等价复核，均 exit 0。
- 私有仓库 API 需凭据：本沙箱无 `GH_TOKEN`，`GET /repos/K-XT/XJXB` 返回 `404`，无法读取 run id。

**已完成的人工环节**

- `5.4` 的 `REVIEW.md` 人工签署：已由 `xttian` 于 2026-11-21 签署；10 行数据、`fix=0`，`rt01` 的 `test_review_verdict_zero_fix` 实测通过。

**已定位的规格/实现缺口**

1. `SC3-A16` 字面失败：11 文件基线 `9/11`，两项为授权更新（见第 5 节）。
2. `SC3-A5`：`whitelisted=52` 与 `external=53` 的差来自 `syn` 双版本 name 去重。
3. `SC3-A15`：卫生扫描 `files=131`，高于 tasks 旧基线 `108`（`33` fixture + `98` 其他）；旧值属 T-09 落盘前口径。
4. 真实站点覆盖为零（G-7）：全部为**合成 fixture，非真实站点抓取**；不得声称“实测 10 个真实站点”。
5. 运行时不做 Unicode NFC（U-06）；fixture 建库时人工保证 NFC。
6. 编码面仅 UTF-8（Q-2）；GBK/非法字节一律 `invalid_encoding`。
7. `FailureCode` 为 9 变体：8 个解析码 + `InvalidOption` 单列（TQ-7 / D-19）。
8. `reference_year` 为新增可选字段，未登记进 `spec.md` §6.5（TQ-8 / U-04）。
9. `wordlist` 命名偏差：`spec.md` 字面列 `wordlist`，实现无该变体，阶段 2 并入 `structural`；`design.md` 已按 TQ-12=A 说明 9 变体。
10. TQ-2=B 已落地：5 个字节夹具用 `.bin/.txt`、7 个结构夹具用 `.html`；不再存在“`gbk_page.html` 后缀偏差”。
11. O-1=B 已落地：fixture 位于仓库根 `fixtures/web/`；`crates/sc-parser/fixtures` 已移除。
12. TQ-13=A **已实现**：`PartialStats.confidence: Option<u8>` 与 G-12 回填均已落地。`tasks.md` 8.4 中“实现待补”为旧表述，以本报告为准。
13. 行数（TQ-11=A 放宽后）：`api 506/520`、`pipeline 478/500`、`dom 438/440`、`strip 420/440`、`blocks 359/440`、`confidence 120/180`；测试文件 `boundary 290/320`、`determinism 93/160`、`perf 103/120`、`rt01 299/300`、`support/fixture 136/140`。
14. `SC3-E-57` 的 confidence 保留已具备；`SC3-E-68` 因 Q-1=A 失效。
15. `docs/todo.md`：工作区 diff 为 **1 file / 2 lines**——T-06 行是先前 T-06 完成时的授权变更，本轮仅改 T-09 行。sha256：基线 `6646d4aa…` → 本轮前 `f1db468a…` → 本轮后 `ab8a734a…`。

## 7. 回滚序列（逆序，逐步可独立回滚）

1. 删 CI 第 15 步 `sc-parser` 性能步，并把 T-24/T-01/摘要编号还原为 15/16/17。
2. 删 `tests/perf.rs` 的 4 例与 `tests/boundary.rs` 的 `mutation_1000_deterministic`。
3. 先删 `fixtures/`，再删 `scripts/scverify/contracts.py` 的 L6 规则；顺序颠倒会留下 `unlisted` 文件。
4. 先从 `crates/sc-parser/Cargo.toml` 删 `scraper`，再删白名单 53 条；**顺序颠倒会 `stale=1` 红**。
5. 删 `src/internal/dom.rs` 及其下游（`candidate/signature/strip/blocks/confidence/pipeline`），最后删入口模块声明。

## 8. 状态

- 状态：**完成**。
- 本机证据：`cargo deny --offline check` exit 0；`cargo nextest run --workspace` → **264 passed / 12 skipped**；`fmt check` / `clippy` exit 0；`rt01` 8 passed；`HYGIENE` 8/8。
- 登记：`SC3-A16` 基线 9/11（两份前序 `report.md` 为授权更新）；CI run 原文未附。
- 下一步：如需补齐 CI 原文，提供 run id 或第 15 步 conclusion；否则 T-09 关闭。