# framework seed 验收报告（T-19）

> 取证日期：2026-11-25；数据文件已落盘并通过全量校验；T-18 消费侧投影未跑 Rust 用例，记「未验证」。

## 1. 结论

- 3 个只读数据文件已落盘：`framework.txt`（53 行 / 4935 B）、`expected.txt`（10 行 / 204 B）、`README.md`（22 行 / 1123 B）。
- 合计 **85 行 / 6262 B**（上限 200 行 / 12,288 B）。
- 51 节点：3 根 + 12 二级 + 36 三级；每领域 17；`depth=1,2,3`；`path.len()==depth`；同级标题唯一；order 步长 10。
- `sha256=a5bab071…` 与 `expected.txt` 一致；`framework_bytes=4935` 一致。
- 通过：FS-A-01…07、A-10…14；FS-A-08/09（T-18 消费投影）未验证。

## 2. 校验

| 项 | 结果 |
| --- | --- |
| `wc -l -c fixtures/framework/*` | 85 行 / 6262 B |
| `python3 -B` 全量校验 | `passed nodes=51 roots=3 per_domain=io:17 py:17 ee:17 max_depth=3 order_step=10 projection=51/51` |
| 节点/根/重复 ID | `node=51`、`parent=none=3`、重复 0 |
| depth 集合 | `{1,2,3}` |
| `shasum -a 256` | 与 `expected.txt` 的 `sha256` 一致 |
| 编码/空白 | 3 文件 UTF-8 text；TAB=0 |
| 零改 | `crates/`、`Cargo.toml`、`Cargo.lock`、`scripts/` diff 为空 |

## 3. 偏差

- D-19-01：T-18 `rt07` 仅 2 节点（非 50）；本任务独立 51。
- D-19-02：`rt07` 根 `depth=0` vs `sc-core` 根 `depth=1`；本任务取 1。
- D-19-03：`rt07` 格式为空格 `key=value`，非 design 所述 `|`。
- D-19-07：`expected.txt` 采用 10 键（design 6 键），扩 `topics/leaves/depth_values/framework_bytes`。
- FS-A-08/09：T-18 `tree_query`/`tree_plan_attach` 消费未跑 Rust 用例，未验证。

## 4. 回滚

删除 `fixtures/framework/` 3 文件与 `docs/specs/framework_seed/report.md`；`docs/todo.md:74` 回「未开始 0%」。

## 5. 状态

**进行中 95%**：数据、体积、结构、指纹、零改均通过；余 T-18 消费投影与 `fs_` 用例（后续任务）。
