# sc_tools / tree 验收报告（T-18）

> 取证日期：2026-11-25；41 个 `tr_` 用例与门禁在沙箱通过；RT-07 的 50 节点夹具已重建，`50/50` ID 交集与 5 新节点 `path` 已由 Rust 用例逐条断言。

## 1. 结论

- 四工具已实现：`tree_query`、`tree_plan_attach`（只读）、`tree_attach`、`tree_reorg`；另有 `tree_undo`。
- `cargo test -p sc-tools --offline`：`tree` **40 passed / 1 ignored**（`tr_` 41）；`kpm 30 / tl 33 / tlk 29` 不回归。
- 通过：查询 Full/Subtree/Path、计划校验（父/深度/ID/同级标题）、执行（版本绑定/快照/链接）、重组 Move/Merge/`same_state`、撤销二次 `tree.undo_exhausted`。
- RT-07：`fixtures/tree/rt07/tree.txt` 50 节点（1 根 / 10 L1 / 19 L2 / 20 L3），`attach.txt` 5 项（depth 1..4）；`tr_rt07_fixture_shape` / `tr_rt07_plan_five` / `tr_rt07_attach_ids_stable` 断言 50/50 ID 交集、5 新节点、`path.len()==depth+1`、`links_delta=5`、总数 55。
- `src/tree` **365 / 500**；`tests` 新增 **149 / 420**。
- T-18 记**进行中 98%**：余规模上限逐条对齐（D-18-05）。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-tools --offline` | 全绿（`tr_` 41） |
| `cargo clippy -p sc-tools --all-targets -- -D warnings` | 0 |
| `cargo fmt -p sc-tools -- --check` | 0 |
| `check_repo_hygiene` | `passed=8` |
| `verify_deps` | `passed=9`，指纹未变 |

## 3. 交付

| 文件 | 行数 |
| --- | --- |
| `src/tree/{mod,types,rules,query,plan,attach,reorg}.rs` | 365 |
| `tests/tree.rs` + `tests/support/tr.rs` | 149 |
| `fixtures/tree/rt07/{tree,attach,expected}.txt` | 3 文件（50 节点 / 5 挂载 / 5 断言键） |

## 4. 偏差（D-18-01…）

| 编号 | 偏差 |
| --- | --- |
| D-18-01 | **已关闭**。夹具重建为 50 节点 + 5 挂载，Rust 解析与 ID 交集断言落地 |
| D-18-02 | `lib.rs` 31 行（预算 +4，实际 +7） |
| D-18-03 | `TreeError` 为 `ToolError` 别名 + 15 个常量，无独立枚举 |
| D-18-04 | **已关闭**。`path_changed` 改为逐节点比较原 `(path, depth)`，非全树近似 |
| D-18-05 | 查询/计划/重组的规模上限采用 rules 常量，未逐条对齐 spec 表 |

## 5. 状态

**进行中 98%**：41 例与门禁通过；RT-07 与 `path_changed` 收口；余 D-18-05 上限逐条对齐。