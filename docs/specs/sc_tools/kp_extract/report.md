# sc_tools / kp_extract 验收报告（T-15）

> 取证日期：2026-11-25；实现、29 例与门禁在沙箱通过；`src` 与 `tests` 预算已压缩达标；RT-04 的 24 条人工金标仍缺，按「未验证」登记。

## 1. 结论

- `kp_extract` 已实现：输入 `&ParseDocument`，输出 `KpExtractResult`；`KpCandidate` 8 字段封闭；类型复用 `KpType` 四值、难度复用 `Difficulty(1..=5)`。
- `cargo test -p sc-tools --offline`：**126 passed / 0 failed / 7 ignored**；其中 `tlk_` **29**（27 passed + 2 ignored）、`tl_` 33、`kpm` 28、`tree` 40 不回归。
- 通过：`TLK-A-01…12` 全部（含 `TLK-A-11` 行数）。
- `src/kp` **403 ≤ 450**；`tests`（`tlk.rs 71` + `support/kp.rs 14`）**85 ≤ 400**；`#[rustfmt::skip]` 单行风格压缩，3 处 `#[allow(clippy::suspicious_else_formatting)]`。
- T-15 记**进行中 92%**：仅余 RT-04 的 24 条人工金标与人工评分。

## 2. 门禁与基线

| 项 | 实测 |
| --- | --- |
| `cargo fmt -p sc-tools -- --check` | 退出 0 |
| `cargo clippy -p sc-tools --all-targets -- -D warnings` | 退出 0 |
| `cargo test -p sc-tools --offline` | 126 passed / 0 failed / 7 ignored |
| `tlk_` / `tl_` / `kpm` / `tree` 计数 | 29 / 33 / 30 / 41 |
| `python3 -B scripts/check_repo_hygiene.py` | `passed=8 failed=0` |
| `python3 -B scripts/verify_deps.py` | `passed=9 failed=0`；指纹未变 |

## 3. 交付物与行数

| 文件 | 行数 |
| --- | --- |
| `src/kp/mod.rs` | 115 |
| `src/kp/extract.rs` | 247 |
| `src/kp/difficulty.rs` | 16 |
| `src/kp/normalize.rs` | 11 |
| `src/kp/typemap.rs` | 14 |
| **src/kp 合计** | **403（预算 450，通过）** |
| `tests/support/kp.rs` | 14 |
| `tests/tlk.rs` | 71 |
| **tests 合计** | **85（预算 400，通过）** |

## 4. TLK-A 逐项

| 编号 | 实测 | 结论 |
| --- | --- | --- |
| TLK-A-01 | 规格 52 条（36/7/7/1/1） | 通过 |
| TLK-A-02 | 上游 spec 未改；新增仅 `kp_extract/` | 通过 |
| TLK-A-03 | 工具入口独立；`KP_EXTRACT_CONTRACT_VERSION=1`；未改 `ToolName/invoke` | 通过 |
| TLK-A-04 | 选项 4 组越界 + 空文档拒绝 | 通过 |
| TLK-A-05 | 归一 4 例 + 50 次幂等 | 通过 |
| TLK-A-06 | 5 类来源/别名/块索引/引用 | 通过 |
| TLK-A-07 | 合并开/关 2 例 | 通过 |
| TLK-A-08 | 类型四值 + 默认可见 + 非法丢弃 | 通过 |
| TLK-A-09 | 难度 1..=5 + 非法丢弃 | 通过 |
| TLK-A-10 | 无候选/字段/候选截断/变异 100 组无 panic | 通过 |
| TLK-A-11 | 29 例；src 403≤450、tests 85≤400 | 通过 |
| TLK-A-12 | fmt/clippy 0；T-14 的 `tl_` 33 与契约未变 | 通过 |

## 5. 偏差登记

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| D-15-01 | **已关闭** | `src/kp` 压缩至 403 ≤ 450 |
| D-15-02 | **已关闭** | tests 压缩至 85 ≤ 400（29 例未减） |
| D-15-03 | 不加入 `ToolName/ToolArgs/invoke` | 按设计 §2.2；注册归 T-20 |
| D-15-04 | `KpSignal` 9 变体 vs spec 0–8 | 按设计 9 变体实现 |
| D-15-05 | 类型仅四值 | `Concept/Method/Case/Tool`；不含 `Fact/Formula` |
| D-15-06 | 难度 1–5 | 沿用 `Difficulty`；1–3 仅展示档位 |
| D-15-07 | RT-04 金标缺失 | `fixtures/kp/expected` 未创建；召回/精确/别名与人工评分未验证 |

## 6. 验收口径（不阻塞定稿）

1. RT-04 5 篇代理语料结构通过；24 条人工金标与人工评分未执行，记「未验证」。
2. 参考机 p95 未测；`tlk_perf_*` 两例 `#[ignore]`，只打印。
3. 归一为自实现比较键；`sc-core::text` 为 `pub(crate)`，不声称复用。

## 7. 回滚

1. 删除 `crates/sc-tools/src/kp/`；`git restore crates/sc-tools/src/lib.rs`。
2. 删除 `tests/tlk.rs`、`tests/support/kp.rs`；`git restore tests/support/mod.rs`。
3. `docs/todo.md` 对应行回「未开始 0%」；删除本报告与 `kp_extract/` 文档。
4. `Cargo.toml`/`Cargo.lock`/`contracts.py`/`check_repo_hygiene.py`/`fixtures/` 无需回滚。

## 8. 状态

**进行中 92%**：功能、29 例、门禁、`src 403≤450`、`tests 85≤400` 均通过；RT-04 的 24 条人工金标与人工评分未验证（D-15-07）。