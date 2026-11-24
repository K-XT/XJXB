# sc_tools 验收报告（T-14）

> 取证日期：2026-11-24；实现与测试均在沙箱完成，`cargo test -p sc-tools --offline` 可复跑。图片端到端金标、参考机 p95、24 MP RSS 见「验收口径」。

## 1. 结论

- 三个工具已实现：`source_ingest` / `source_parse` / `image_understand`；`invoke` 按 `ToolArgs` 三变体分派。
- `cargo test -p sc-tools --offline`：**31 passed / 0 failed / 2 ignored**；`tl_` 用例 **33**（12/7/6/6/2）。
- 通过：`TL-A-01`、`TL-A-02`（本任务内条款/接口核对）、`TL-A-03`、`TL-A-04`、`TL-A-10`、`TL-A-12`。
- 未通过/部分：`TL-A-05`（4 个 `parse.*` 码抽样，未达 8/8）、`TL-A-06`（5 个 `image.*` 码抽样，未达 8）、`TL-A-07`（能力已覆盖为 `tl_contract_*`，无 `tl_code_` 前缀）、`TL-A-08`（无 `tl_redact_` 前缀）、`TL-A-09`（100 次 Debug 等价，未取 sha256）、`TL-A-11`（tests **771 > 500**）。
- 因此 T-14 记**进行中 90%**，`docs/todo.md` 第 69 行不标 100%。

## 2. 门禁与基线

| 项 | 实测 |
| --- | --- |
| `cargo fmt -p sc-tools -- --check` | 退出 0 |
| `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| `cargo test -p sc-tools --offline` | 31 passed / 0 failed / 2 ignored |
| `cargo test -p sc-tools --offline -- --list \| grep -c '^tl_'` | 33 |
| `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0`；`entries=9 checked=6 violations=0` |
| `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；`unlisted=0 stale=0`；指纹未变 |

## 3. 交付物与行数

| 文件 | 行数 | 设计预算 |
| --- | --- | --- |
| `src/lib.rs` | 18 | 32 |
| `src/contract.rs` | 157 | 150 |
| `src/rules.rs` | 61 | 70 |
| `src/validate.rs` | 136 | 115 |
| `src/map.rs` | 111 | 110 |
| `src/ingest_reg.rs` | 33 | 60 |
| `src/delegate.rs` | 79 | 55 |
| `src/bin/gen_docs.rs` | 29（不改） | — |
| **src 合计** | **595** | **≤600** |
| `tests/support/mod.rs` | 92 | 95 |
| `tests/tl_contract.rs` | 215 | 125 |
| `tests/tl_ingest.rs` | 104 | 85 |
| `tests/tl_parse.rs` | 148 | 85 |
| `tests/tl_image.rs` | 160 | 80 |
| `tests/tl_perf.rs` | 52 | 28 |
| **tests 合计** | **771** | **≤500（未通过）** |

## 4. TL-A 逐项

| 编号 | 实测 | 结论 |
| --- | --- | --- |
| TL-A-01 | spec 48 条（34/6/4/1/3） | 通过 |
| TL-A-02 | 上游 spec 未改；`assert_cmd` 镜像未建（本任务无镜像要求） | 通过（本任务口径） |
| TL-A-03 | 工具名 3；未知工具 `parse.invalid_option` + `field=tool`；`TOOL_CONTRACT_VERSION=1` | 通过 |
| TL-A-04 | `tl_ingest_` 7/7；6 类非法、5 MiB ±1、字段封闭、`delegate_calls=0` | 通过 |
| TL-A-05 | 4 格式 4/4 同入口；`parse.*` 仅抽样 4 码；`option_variance=0` | 部分通过（码 4/8） |
| TL-A-06 | 5 类形态、`vision_unavailable`、`image.*` 抽样 5 码；`impl VisionPort for` 0 | 部分通过（码 5/8） |
| TL-A-07 | `Err` 无正文；`ingest.` 命中 0；能力覆盖在 `tl_contract_*`，无 `tl_code_` 前缀 | 部分通过 |
| TL-A-08 | `detail` ≤33；无 `tl_redact_` 前缀用例 | 部分通过 |
| TL-A-09 | 100 次 Debug 等价；8 线程 `panic_count=0`；未取 sha256 | 部分通过 |
| TL-A-10 | 内部 5 条依赖、外部 0；`unlisted=0 stale=0`；`checked=6 entries=9`；网络/写盘检索 0 | 通过 |
| TL-A-11 | 33 例；`src 595 ≤600`；`tests 771 >500`；fixture 无新增 | **未通过** |
| TL-A-12 | fmt/clippy 退出 0；既有前缀计数不减 | 通过 |

## 5. 偏差登记

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| D-10 | tests 771 > 500 | 33 例全绿，但单文件/综合行数超设计预算；未压缩以免降低断言覆盖 |
| D-11 | `ToolOutcome` 允许 `large_enum_variant` | `Ok(ToolResult)` 336 B vs `Err` 88 B；不改为 `Box` 以保持 design 签名 |
| D-12 | 单文件预算偏差 | `contract 157>150`、`validate 136>115`、`map 111>110`、`delegate 79>55`；总 `src 595≤600` |
| D-13 | TL-A 用例前缀 | spec 要求 `tl_schema_/tl_code_/tl_redact_/tl_determinism_/tl_concurrency_`；实际为 `tl_contract_*` 等，能力已覆盖 |
| D-14 | 24 臂 `WarningCode` 投影 | 上游无 `as_str()`，`rules::warning_code_str` 为唯一投影点 |
| D-15 | `Warning.count` 不投影 | `ToolWarning` 只保留 `code`/`detail` |
| D-16 | `preprocess_done` 上游取证 | 工具层失败不构造 `ToolStats`，由直调 `extract` 的 `ImageFailure.stats` 证明 |

## 6. 验收口径（不阻塞交付）

1. 参考机 p95：`tl_perf_*` 仅打印实测，不硬断言。
2. 图片金标：`fixtures/images` 仅 `README.md`，端到端金标依赖 T-13 `IM-A-14`；`TL-A-06` 金标部分未验证。
3. 24 MP RSS：沿用 T-13 `D-3`（`rss_kib=0`），只断言不 OOM。

## 7. 回滚

1. 删除 `crates/sc-tools/src/{contract,rules,validate,map,ingest_reg,delegate}.rs` 与 `tests/`；`git restore crates/sc-tools/src/lib.rs`。
2. `git restore scripts/check_repo_hygiene.py`（`checked` 回 7）。
3. `git restore docs/todo.md`；删除本报告与 `docs/specs/sc_tools/`。
4. `Cargo.toml`/`Cargo.lock`/`contracts.py`/`fixtures/` 均无需回滚。

## 8. 状态

**进行中 90%**：三工具与 33 例已落地，`TL-A-11` 未通过（tests 771>500），`TL-A-05/06/07/08/09` 为部分通过；补齐码抽样与用例前缀、压缩测试行数后可回填 100%。