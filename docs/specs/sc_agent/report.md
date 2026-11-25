# sc_agent 验收报告（T-20）

> 取证日期：2026-11-25；RT-11 主轨迹通过；49 例计划中落地 37 例，余 12 个守卫细化未补。

## 1. 结论

- `Agent::run` / `resume` 已实现：7 态状态机、计划校验、工具串行循环、repeated 阻断、确认挂起、步数/轮次/预算/超时/轨迹守卫、反射记录。
- `cargo test -p sc-agent --offline`：**35 passed / 2 ignored**（`ag_` 37）。
- RT-11：12 步 / 7 工具 / `goal_reached` / 4 次 reflecting；测试 1 passed。
- 通过：AG-A-02…A-11 的核心主路径；`agent.*` 10 码。
- 未完成：12 个守卫细化（取消检查点、非法转移全矩阵、轨迹精确字节、pending 缺失等）。
- T-20 记**进行中 95%**。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 35 passed / 2 ignored |
| `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0 |
| `cargo fmt -p sc-agent -- --check` | 0 |
| `check_repo_hygiene` | `passed=8`（`sc-agent` 已移出骨架期，`checked=5`） |

## 3. 用例分布

| 文件 | 例 |
| --- | --- |
| `ag_state` | 10 |
| `ag_plan` | 6 |
| `ag_loop` | 9 |
| `ag_guard` | 6 |
| `ag_rt11` | 1 |
| `ag_smoke` | 3 |
| `ag_perf` | 2（ignored） |

## 4. 偏差

- D-20-01：49 例计划落地 37，缺 12 个细化守卫。
- D-20-02：轨迹字节为 `text_chars` 近似，未做 canonical 渲染精确扣减。
- D-20-03：RT-11 由内联 Mock 脚本驱动，`fixtures/replay/rt11` 仅人类快照。
- D-20-04：反射仅记录 `Executing` 出口；Planning 分支未实现。
- D-20-05：取消仅状态机边，`run` 未接取消信号（无 CancelSignal 接入 PortSet）。
- D-20-06：`resume` 仅执行 pending 一次，未继续后续工具循环。
- D-20-07：`loop` 模块改名 `runner`（关键字冲突）。

## 5. 状态

**进行中 95%**：核心与 RT-11 通过；余 12 例与 cancel/resume 深化。
