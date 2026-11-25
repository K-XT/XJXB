# sc_agent_context 验收报告（T-21）

> 取证日期：2026-11-25；38 个 `ctx_` 用例通过；RT-12 精确口径已用内存脚本验证（`485000 → 314400`）；`context` 已拆 6 模块。

## 1. 结论

- 五分区预算与压缩纯函数已实现：`assemble` / `plan_compression` / `compress`。
- 配额 8/8/55/25/4，`u64` floor + 余数补工具观察；默认 80,000 tokens → 320,000 B。
- UTF-8 边界安全；压缩差序 工具观察→检索→简报；system/output 永不裁。
- **RT-12 精确命中**（`ctx_rt12_bytes`）：`bytes_used=314400`、`system=20000`（不裁）、`brief=25600`、`obs=176000`、`ret=80000`、`truncated=true`。
- `cargo test -p sc-agent`：**91 passed / 2 ignored**；`ctx` 38（ctx 8 + ctx_more 30）全绿。
- `context` 六模块合计 **217 ≤ 400**；`sc-agent` 总 src **585 ≤ 600**。
- T-21 记**进行中 98%**：余 `fixtures/replay/rt12` 占位与 2 个未触发错误码。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 91 passed / 2 ignored |
| `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `check_repo_hygiene` | `passed=8` |

## 3. 交付

| 文件 | 行数 |
| --- | --- |
| `src/context/mod.rs` | 48（`Partition` + 重导出） |
| `src/context/rules.rs` | 24（9 常量 + 5 度量） |
| `src/context/types.rs` | 49（11 值类型 + `ContextError`） |
| `src/context/budget.rs` | 27（校验/折算/配额） |
| `src/context/assemble.rs` | 18 |
| `src/context/compress.rs` | 22（计划/执行） |
| **context 合计** | **217 ≤ 400** |
| `tests/ctx.rs` + `tests/ctx_more.rs` | 38 例 |
| `fixtures/replay/rt12/*.txt` + README | 占位快照 |

## 4. 偏差

| 编号 | 偏差 |
| --- | --- |
| D-21-01 | **已关闭**。按设计拆为 `types/budget/assemble/compress/rules` 六模块 |
| D-21-02 | **已关闭**。`ctx_rt12_bytes` 实测 `485000 → 314400` |
| D-21-03 | **已关闭**。`system 20000` 不裁、压缩后总量与四分区精确命中 |
| D-21-04 | `fixtures/replay/rt12` 为占位快照；精确口径已由内存脚本覆盖，夹具复跑待补 |
| D-21-05 | 移除 1 个语义不成立的“观察+输出预留”总数用例 |
| D-21-06 | `ctx.*` 6 码中 `compress_failed` / `missing_input` 尚无触发路径 |

## 5. 状态

**进行中 98%**：38 例、模块拆分、RT-12 精确字节与门禁通过；余 D-21-04 夹具与 D-21-06 两码触发路径。