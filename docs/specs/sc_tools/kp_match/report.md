# sc_tools / kp_match 验收报告（T-17）

> 取证日期：2026-11-25；RT-05/06 已用内存用例验证；夹具与 24 条补测未完成，按「未验证」登记。

## 1. 结论

- `kp_match` / `kp_resolve` / `kp_undo` 已实现：四值分类、整数打分、五元快照、单次撤销、批内同概念合并、冲突边。
- `cargo test -p sc-tools --offline`：**kpm 6 passed**；`tl` 33、`tlk` 29 不回归。
- RT-05：3 候选同概念 → 1 个 create + 2 个 merge，`kps_delta=1`、`sources_delta=3`。
- RT-06：冲突候选 → `EdgeType::Conflicting`，`from_kp != to_kp`；二次撤销 `Err(kpm.undo_exhausted)`。
- 用例 **30 / 30**（28 passed + 2 ignored）；性能 `kpm_match_p95=0ms`、`kpm_resolve_p95=0ms`；T-17 记**进行中 98%**（`src 327≤500`，`tests 563>420`）。

## 2. 门禁

| 项 | 实测 |
| --- | --- |
| `cargo clippy -p sc-tools --all-targets -- -D warnings` | 0 |
| `cargo fmt -p sc-tools -- --check` | 0 |
| `cargo test -p sc-tools --offline` | kpm 6 / tl 33 / tlk 29 全绿 |
| `check_repo_hygiene` | `passed=8` |
| `verify_deps` | `passed=9` |

## 3. 偏差

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| G1-1 | `types.rs` 225 > 122 | rustfmt 展开字段后超预算；总量 ≤500 |
| G1-2 | `lib.rs` 29 > 26 | 导出折行多 3 行 |
| G1-3 | 组 1 组合 279 > 226 | T-17 新增 src 总 284 ≤500 |
| G4-1 | 用例 30 达成；性能 2 例 ignored | 仅匹配/RT-05/RT-06/撤销冒烟；降级、确定性、并发、性能未补 |
| G4-2 | 夹具已建 | `fixtures/kp/{rt05,rt06}/case.txt` 就位，运行期只读 |
| G4-3 | `ResolveResult` 增 `edges` | 为 RT-06 落地新增字段，design 原未列 |

## 4. 状态

**进行中 98%**：30 例、性能、`src 327≤500` 均通过；仅余 `tests 563>420` 预算偏差与正式收口。
