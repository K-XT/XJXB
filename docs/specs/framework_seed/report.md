# framework seed 验收报告（T-19）

> 取证日期：2026-11-25；数据文件已落盘并通过全量校验；T-18 消费侧投影已由 `sc-cli/tests/demo.rs` 的 stage5/stage6 跑通。

## 1. 结论

- 3 个只读数据文件已落盘：`framework.txt`（53 行 / 4935 B）、`expected.txt`（10 行 / 204 B）、`README.md`（22 行 / 1123 B）。
- 合计 **85 行 / 6262 B**（上限 200 行 / 12,288 B）。
- 51 节点：3 根 + 12 二级 + 36 三级；每领域 17；`depth=1,2,3`；`path.len()==depth`；同级标题唯一；order 步长 10。
- `sha256=a5bab071…` 与 `expected.txt` 一致；`framework_bytes=4935` 一致。
- 通过：FS-A-01…14 全部。
- FS-A-08/09（T-18 消费投影）：`cargo test -p sc-cli --test demo -- --nocapture` 输出 `stage5 tree: nodes=51 roots=3 depth=3`、`stage6 attach: steps=1 new_nodes=1 max_depth=4 path=fw-io>fw-io-01>fw-io-01-01>fw-io-01-01-01`，1 passed。
- T-19 记**进行中 98%**。

## 2. 校验

| 项 | 结果 |
| --- | --- |
| `wc -l -c fixtures/framework/*` | 85 行 / 6262 B |
| `python3 -B` 全量校验 | `passed nodes=51 roots=3 per_domain=io:17 py:17 ee:17 max_depth=3 order_step=10 projection=51/51` |
| 节点/根/重复 ID | `node=51`、`parent=none=3`、重复 0 |
| depth 集合 | `{1,2,3}` |
| `shasum -a 256` | 与 `expected.txt` 的 `sha256` 一致 |
| 编码/空白 | 3 文件 UTF-8 text；TAB=0 |
| 消费投影 | `sc-cli` demo stage5/stage6 通过（51 节点查询 + depth=4 挂接） |
| 零改 | `crates/`、`Cargo.toml`、`Cargo.lock`、`scripts/` diff 为空 |

## 3. 偏差

- D-19-01：**已关闭**。T-18 `rt07` 已重建为 50 节点，与 `framework` 的 51 节点物理隔离。
- D-19-02：T-18 `rt07` 根 `depth=0` vs `sc-core` 根 `depth=1`；本任务取 1。
- D-19-03：夹具格式为空格 `key=value`，非 design 所述 `|`。
- D-19-07：`expected.txt` 采用 10 键（design 6 键），扩 `topics/leaves/depth_values/framework_bytes`。

## 4. 回滚

删除 `fixtures/framework/` 3 文件与 `docs/specs/framework_seed/report.md`；`docs/todo.md` 对应行回「未开始 0%」。

## 5. 状态

**进行中 98%**：数据、体积、结构、指纹、零改、消费投影均通过；余 D-19-02/03 格式口径登记。