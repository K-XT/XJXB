# sc_tools / tree 验收报告（T-18）

> 取证日期：2026-11-25；38 个 `tr_` 用例与门禁在沙箱通过；RT-07 夹具已建，但其 50/50 ID 解析脚本未落地，按「未验证」登记。

## 1. 结论

- 四工具已实现：`tree_query`、`tree_plan_attach`（只读）、`tree_attach`、`tree_reorg`；另有 `tree_undo`。
- `cargo test -p sc-tools --offline`：`tree` **37 passed / 1 ignored**（`tr_` 38）；`kpm 30 / tl 33 / tlk 29` 不回归。
- 通过：查询 Full/Subtree/Path、计划校验（父/深度/ID/同级标题）、执行（版本绑定/快照/链接）、重组 Move/Merge/`same_state`、撤销二次 `tree.undo_exhausted`。
- `src/tree` **357 / 500**；`tests` 新增 **88 / 420**。
- T-18 记**进行中 95%**：RT-07 的 50/50 ID 与 5 新节点 `path` 逐条解析未自动化。

## 2. 门禁

| 项 | 结果 |
| --- | --- |
| `cargo test -p sc-tools --offline` | 全绿（`tr_` 38） |
| `cargo clippy -p sc-tools --all-targets -- -D warnings` | 0 |
| `cargo fmt -p sc-tools -- --check` | 0 |
| `check_repo_hygiene` | `passed=8` |
| `verify_deps` | `passed=9`，指纹未变 |

## 3. 交付

| 文件 | 行数 |
| --- | --- |
| `src/tree/{mod,types,rules,query,plan,attach,reorg}.rs` | 357 |
| `tests/tree.rs` + `tests/support/tr.rs` | 88 |
| `fixtures/tree/rt07/{tree,attach,expected}.txt` | 3 文件 |

## 4. 偏差（D-18-01…）

| 编号 | 偏差 |
| --- | --- |
| D-18-01 | RT-07 夹具仅作快照，`50/50 ID`/`5 path` 未写解析脚本 |
| D-18-02 | `lib.rs` 31 行（预算 +4，实际 +7） |
| D-18-03 | `TreeError` 为 `ToolError` 别名 + 15 个常量，无独立枚举 |
| D-18-04 | `tree_reorg` 的 `path_changed` 为近似值（全树节点数） |
| D-18-05 | 查询/计划/重组的规模上限采用 rules 常量，未逐条对齐 spec 表 |

## 5. 状态

**进行中 95%**：38 例与门禁通过；余 RT-07 夹具逐条解析与正式报告收口。
