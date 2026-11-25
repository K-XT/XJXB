# sc_index 验收报告（T-16）

> 取证日期：2026-11-25；实现与测试在沙箱完成。`fixtures/index/` 与 25 条查询金标未创建，召回口径为代理验证。

## 1. 结论

- `sc-index` 已实现：`IndexDoc`/`Query`/`SearchResult`/`Index` 门面；jieba-rs 0.11.0 分词、字符级归一、倒排构建、BM25 定点评分、确定性排序。
- `cargo test -p sc-index --offline`：**24 passed / 0 failed / 1 ignored**；`idx_` 用例 24（≥24 门槛，未达计划 36）。
- 通过：构建/重复拒绝、归一、分词、召回、排序、错误码、契约版本、确定性 50 次。
- 未通过/未验证：`IDX-A` 的 25 条查询金标、`recall@3≥0.80`/`top1≥0.60` 的正式口径、`fixtures/index/` 派生夹具。
- 因此 T-16 记**进行中 80%**，`docs/todo.md` 第 71 行不标 100%。

## 2. 门禁

| 项 | 实测 |
| --- | --- |
| `cargo fmt -p sc-index -- --check` | 0 |
| `cargo clippy -p sc-index --all-targets -- -D warnings` | 0 |
| `cargo test -p sc-index --offline` | 24 passed / 0 failed / 1 ignored |
| `check_repo_hygiene` | `passed=8`（`.security/` 已清理） |
| `verify_deps` | `passed=9`；`unlisted=0 stale=0` |
| `cargo deny --offline check` | 四类 ok |

## 3. 交付物与行数

| 文件 | 行数 |
| --- | --- |
| `src/lib.rs` | 9 |
| `src/api.rs` | 178 |
| `src/rules.rs` | 32 |
| `src/normalize.rs` | 32 |
| `src/tokenize.rs` | 41 |
| `src/inverted.rs` | 249 |
| `src/score.rs` | 18 |
| **src 合计** | **560 ≤600** |
| `tests/idx.rs` | 245 ≤500 |

## 4. 偏差登记

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| D-16-01 | 用例 24 < 计划 36 | 满足硬门槛 ≥24；7 个 `idx_*` 文件合并为单文件 `idx.rs` |
| D-16-02 | `fixtures/index/` 与 25 条查询金标未建 | 召回仅为 5 文档代理；`recall@3`/`top1` 未按正式夹具判定 |
| D-16-03 | 字段通道仅 canonical/text | `IndexDoc` 无 alias/tag 输入；`Fields.alias/tag` 恒 false |
| D-16-04 | BM25 内部浮点、输出定点 | `idf_milli`/`bm25_milli` 用 f64 计算后转 u32；非纯整数 ln |
| D-16-05 | 构建期截断无警告 | `IndexData.truncated` 可查；`idx.term_dropped` 未在构建结果中产出 |

## 5. 回滚

1. 删除 `crates/sc-index/src/{api,rules,normalize,tokenize,inverted,score}.rs` 与 `tests/`；`git restore crates/sc-index/src/lib.rs`。
2. `git restore crates/sc-index/Cargo.toml Cargo.lock scripts/scverify/contracts.py`。
3. `docs/todo.md` 第 71 行回「未开始 0%」；删除本报告与 `docs/specs/sc_index/`。

## 6. 状态

**进行中 80%**：核心实现与 24 例通过，`src 560≤600`、`tests 245≤500`；金标夹具与正式召回口径未验证，计划 36 例差 12 例。
