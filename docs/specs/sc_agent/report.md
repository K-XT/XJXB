# sc_agent 验收报告（T-20）

> 取证日期：2026-11-25；RT-11 主轨迹通过；计划 49 例，落地 56 例（54 可执行 + 2 ignored）；`resume` 续跑与反射双出口已闭环。

## 1. 结论

- `Agent::run` / `resume` 已实现：7 态状态机、计划校验、工具串行循环、repeated 阻断、确认挂起、步数/轮次/预算/超时/轨迹守卫、反射记录、取消信号 + 5 个检查点。
- `resume` 确认后继续驱动后续回合（`AgentTrace` 新增 `goal` 字段，`drive` 复用执行循环；已执行集合与连续失败计数从 `steps` 重建）。
- 反射双出口：下一回合收到 `Plan` 时把最近一条 reflection 的 `exit` 由 `Executing` 改写为 `Planning`，由 `ag_guard_reflect_replan_exit` 断言。
- `cargo test -p sc-agent --offline`：**94 passed / 2 ignored**（`ag_` 54）。
- RT-11：12 步 / 7 工具 / `goal_reached` / 4 次 reflecting；3 例通过。
- 通过：AG-A-02…A-11 的核心主路径；`agent.*` 10 码；取消不留副作用；确认挂起 / 拒绝 / 续跑；反射双出口。
- 未完成：轨迹精确字节（D-20-02）。
- T-20 记**进行中 99%**。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-agent` | 94 passed / 2 ignored |
| `cargo clippy -p sc-agent --all-targets -- -D warnings` | 0 |
| `cargo fmt --all -- --check` | 0 |
| `check_repo_hygiene` | `passed=8`（`sc-agent` 已移出骨架期，`checked=5`） |
| `src` 合计 | 560 ≤ 600（`runner.rs` 90） |

## 3. 用例分布

| 文件 | 例 |
| --- | --- |
| `ag_state` | 10 |
| `ag_plan` | 6 |
| `ag_loop` | 9 |
| `ag_guard` | 23 |
| `ag_rt11` | 3 |
| `ag_smoke` | 3 |
| `ag_perf` | 2（ignored） |
| `ctx` + `ctx_more`（T-21） | 40 |

## 4. 偏差

- D-20-01：**已关闭**。守卫扩至 23 例，RT-11 3 例，累计 56；`ag_guard.rs` 约 570 行超 tasks 的 103 行上限。
- D-20-02：轨迹字节为 `text_chars` 近似，未做 canonical 渲染精确扣减。
- D-20-03：RT-11 由内联 Mock 脚本驱动，`fixtures/replay/rt11` 仅人类快照。
- D-20-04：**已关闭**。`Plan` 分支回写最近 reflection 的 `exit=Planning`。
- D-20-05：**已关闭**。`PortSet` 5 字段，取消在入口 / 回合 / 调用前 / 观察后 / resume 五处生效。
- D-20-06：**已关闭**。`AgentTrace.goal` + `drive` 提取；`resume` Confirm 后续跑，`ag_guard_resume_continues` 断言 steps 2 / Done。
- D-20-07：`loop` 模块改名 `runner`（关键字冲突）。

## 5. 状态

**进行中 99%**：用例、取消端口、续跑、反射双出口收口；余 D-20-02 轨迹精确字节。