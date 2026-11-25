# sc_agent_context 验收报告（T-21）

> 取证日期：2026-11-25；40 个 `ctx_` 用例通过；RT-12 精确口径与真实夹具均已落地（`485000 → 314400`）。

## 1. 结论

- 五分区预算与压缩纯函数已实现：`assemble` / `plan_compression` / `compress`。
- 配额 8/8/55/25/4，`u64` floor + 余数补工具观察；默认 80,000 tokens → 320,000 B。
- UTF-8 边界安全；压缩差序 工具观察→检索→简报；system/output 永不裁。
- **RT-12 精确命中**（`ctx_rt12_bytes`）：`bytes_used=314400`、`system=20000`（不裁）、`brief=25600`、`obs=176000`、`ret=80000`、`truncated=true`。
- **RT-12 真实夹具**（`ctx_rt12_fixture_shape`）：`system 20000`、`brief 45000`、`context-80k 300000`、`retrieval 145391 / 50 行`、`trace 12 行`，合计 510,856 B。
- **压缩失败可触发**（`ctx_compress_failed_oversized`）：单条观察固定开销超配额时返回 `ctx.compress_failed`；截断上限已扣除固定开销，`after ≤ quota` 不变量成立。
- `cargo test -p sc-agent`：**93 passed / 2 ignored**；`ctx` 40（ctx 8 + ctx_more 32）全绿。
- `context` 六模块合计 **218 ≤ 400**；`sc-agent` 总 src **586 ≤ 600**。
- T-21 记**进行中 99%**：仅余 `missing_input` 无触发路径。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 93 passed / 2 ignored |
| `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `check_repo_hygiene` | `passed=8` |

## 3. 交付

| 文件 | 行数/体积 |
| --- | --- |
| `src/context/mod.rs` | 48（`Partition` + 重导出） |
| `src/context/rules.rs` | 24（9 常量 + 5 度量） |
| `src/context/types.rs` | 49（11 值类型 + `ContextError`） |
| `src/context/budget.rs` | 27（校验/折算/配额） |
| `src/context/assemble.rs` | 18 |
| `src/context/compress.rs` | 52（计划/执行/失败路径） |
| **context 合计** | **218 ≤ 400** |
| `tests/ctx.rs` + `tests/ctx_more.rs` | 40 例 |
| `fixtures/replay/rt12/*.txt` | 5 文件 / 510,856 B（真实数据，非占位） |

## 4. 偏差

| 编号 | 偏差 |
| --- | --- |
| D-21-01 | **已关闭**。按设计拆为 `types/budget/assemble/compress/rules` 六模块 |
| D-21-02 | **已关闭**。`ctx_rt12_bytes` 实测 `485000 → 314400` |
| D-21-03 | **已关闭**。`system 20000` 不裁、压缩后四分区精确命中 |
| D-21-04 | **已关闭**。RT-12 5 个真实夹具落盘并由 `ctx_rt12_fixture_shape` 校验 |
| D-21-05 | 移除 1 个语义不成立的“观察+输出预留”总数用例 |
| D-21-06 | `compress_failed` **已可触发**；`missing_input` 仍无触发路径（规格未定义输入缺失条件） |

## 5. 状态

**进行中 99%**：40 例、模块拆分、RT-12 精确字节与真实夹具、`compress_failed` 路径均通过；余 `missing_input` 语义定义。