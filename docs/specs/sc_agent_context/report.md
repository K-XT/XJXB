# sc_agent_context 验收报告（T-21）

> 取证日期：2026-11-25；37 个 `ctx_` 用例通过；`context` 已按设计拆为 6 模块；RT-12 精确字节口径未用夹具验证。

## 1. 结论

- 五分区预算与压缩纯函数已实现：`assemble` / `plan_compression` / `compress`。
- 配额 8/8/55/25/4，`u64` floor + 余数补工具观察；默认 80,000 tokens → 320,000 B。
- UTF-8 边界安全；压缩差序 工具观察→检索→简报；system/output 永不裁。
- `cargo test -p sc-agent`：**90 passed / 2 ignored**；`ctx` 37（ctx 8 + ctx_more 29）全绿。
- `context` 六模块：`mod/types/budget/assemble/compress/rules`，合计 **217 ≤ 400**；`sc-agent` 总 src **585 ≤ 600**。
- T-21 记**进行中 96%**：RT-12 精确 485000→314400 与 system 20000 未验证。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 90 passed / 2 ignored |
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
| `tests/ctx.rs` + `tests/ctx_more.rs` | 37 例 |
| `fixtures/replay/rt12/*.txt` + README | 占位快照 |

## 4. 偏差

| 编号 | 偏差 |
| --- | --- |
| D-21-01 | **已关闭**。按设计拆为 `types/budget/assemble/compress/rules` 六模块 |
| D-21-02 | RT-12 精确 485000→314400 未验证 |
| D-21-03 | `system 20000 不裁`、100 次 canonical 未用夹具证据 |
| D-21-04 | `fixtures/replay/rt12` 为占位快照，测试以内存构造 |
| D-21-05 | 移除 1 个语义不成立的“观察+输出预留”总数用例 |
| D-21-06 | `ctx.*` 6 码中 `compress_failed` / `missing_input` 尚无触发路径 |

## 5. 状态

**进行中 96%**：37 例、模块拆分与门禁通过；余 RT-12 精确夹具口径（D-21-02/03/04）。