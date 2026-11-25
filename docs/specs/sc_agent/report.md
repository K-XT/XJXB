# sc_agent 验收报告（T-20）

> 取证日期：2026-11-25；RT-11 主轨迹通过；计划 49 例，落地 54 例（52 可执行 + 2 ignored）。

## 1. 结论

- `Agent::run` / `resume` 已实现：7 态状态机、计划校验、工具串行循环、repeated 阻断、确认挂起、步数/轮次/预算/超时/轨迹守卫、反射记录、取消信号 + 5 个检查点。
- `cargo test -p sc-agent --offline`：**89 passed / 2 ignored**（`ag_` 52）。
- RT-11：12 步 / 7 工具 / `goal_reached` / 4 次 reflecting；3 例（主轨迹 / 100 次确定性 / 轨迹上限）通过。
- 通过：AG-A-02…A-11 的核心主路径；`agent.*` 10 码；取消不留副作用；确认挂起与拒绝路径。
- 未完成：轨迹精确字节（D-20-02）、resume 续跑后续循环（D-20-06）、Planning 分支反射出口（D-20-04）。
- T-20 记**进行中 97%**。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 89 passed / 2 ignored |
| `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `check_repo_hygiene` | `passed=8`（`sc-agent` 已移出骨架期，`checked=5`） |

## 3. 用例分布

| 文件 | 例 |
| --- | --- |
| `ag_state` | 10 |
| `ag_plan` | 6 |
| `ag_loop` | 9 |
| `ag_guard` | 21 |
| `ag_rt11` | 3 |
| `ag_smoke` | 3 |
| `ag_perf` | 2（ignored） |
| `ctx` + `ctx_more`（T-21） | 37 |

## 4. 偏差

- D-20-01：**已关闭**。守卫 6 → 21，RT-11 1 → 3，累计 54 例超计划 5 例（守卫细化拆得更细）。副作用：`ag_guard.rs` 增至约 400 行，超 tasks 的 103 行上限。
- D-20-02：轨迹字节为 `text_chars` 近似，未做 canonical 渲染精确扣减。
- D-20-03：RT-11 由内联 Mock 脚本驱动，`fixtures/replay/rt11` 仅人类快照。
- D-20-04：反射仅记录 `Executing` 出口；Planning 分支未实现。
- D-20-05：**已关闭**。`PortSet` 扩为 5 字段，`CancelSignal` 在入口 / 回合 / 调用前 / 观察后 / resume 五处生效；取消返回 `Ok(state=Cancelled)` 且 `steps` 不增。
- D-20-06：`resume` 仅执行 pending 一次，未继续后续工具循环（`AgentTrace` 未存 goal）。
- D-20-07：`loop` 模块改名 `runner`（关键字冲突）。

## 5. 状态

**进行中 97%**：用例与取消端口收口；余 D-20-02/04/06 三项语义深化。