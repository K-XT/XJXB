# sc_index 验收报告（T-16）

> 取证日期：2026-11-25；7 个测试文件共 36 例（35 passed + 1 ignored）；`fixtures/index/` 5 篇语料 + 25 条金标就位，`recall@3=25 top1=25`。

## 1. 结论

- `sc-index` 已实现：`IndexDoc`/`Query`/`SearchResult`/`Index` 门面；jieba-rs 0.11.0 分词、字符级归一、倒排构建、定点 BM25 评分、确定性排序。
- `cargo test -p sc-index --offline`：**35 passed / 0 failed / 1 ignored**；`idx_` **36**（build 7 / norm 6 / tokenize 5 / search 8 / contract 6 / eval 3 / perf 1）。
- 召回金标：`fixtures/index/{tech_blog,indie_blog,media_column,forum_qna,wiki_entry}.txt` + `expected/queries.json`（25 条）；实测 `recall@3=25/25`、`top1=25/25`（门槛 0.80 / 0.60）。
- 通过：构建/重复拒绝/失败原子/重建替换、归一、分词、召回、排序、错误码、契约版本、确定性 100 次、8 线程并发。
- `src` **584 ≤ 600**；`tests`（`support/mod.rs` + 7 文件）**144 ≤ 500**。
- T-16 记**进行中 96%**：余字段通道与构建期警告两项登记偏差。

## 2. 门禁

| 项 | 实测 |
| --- | --- |
| `cargo fmt -p sc-index -- --check` | 0 |
| `cargo clippy -p sc-index --all-targets -- -D warnings` | 0 |
| `cargo test -p sc-index --offline` | 35 passed / 0 failed / 1 ignored |
| `cargo test -p sc-index --offline -- --list \| grep -c '^idx_'` | 36 |
| `check_repo_hygiene` | `passed=8` |
| `verify_deps` | `passed=9`；`unlisted=0 stale=0` |
| `cargo deny --offline check` | 四类 ok |

## 3. 交付物与行数

| 文件 | 行数 |
| --- | --- |
| `src/lib.rs` | 10 |
| `src/api.rs` | 187 |
| `src/rules.rs` | 34 |
| `src/normalize.rs` | 37 |
| `src/tokenize.rs` | 39 |
| `src/inverted.rs` | 258 |
| `src/score.rs` | 22 |
| **src 合计** | **584 ≤600** |
| `tests/support/mod.rs` + `tests/idx_*.rs` | **144 ≤500** |
| `fixtures/index/{5 txt, expected/queries.json}` | 6 文件 |

## 4. 本轮修正

| 项 | 变化 |
| --- | --- |
| 用例 | 单文件 24 例 → 7 文件 36 例，按 tasks 4.2–4.6 签名逐条落地 |
| 金标 | 新建 5 篇派生语料 + 25 条查询金标；召回 25/25 |
| 注入 | 新增 `Index::build_with_tokenizer`（`Arc<dyn Tokenizer>`），`build_with` 委托 jieba |
| 校验 | `doc_id` 空/纯空白/129 字符/NUL/DEL；`text` >1,048,576 字符；常量入 `rules` |
| 评分 | `bm25_milli` 去掉 `/1000` 二次缩放，避免 canonical/text 同分（D-16-04 部分） |

## 5. 偏差登记

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| D-16-01 | **已关闭** | 36 例达成；7 个 `idx_*` 文件按任务书拆分 |
| D-16-02 | **已关闭** | `fixtures/index/` 与 25 条金标建成；`recall@3=25`、`top1=25` |
| D-16-03 | 字段通道仅 canonical/text | `IndexDoc` 无 alias/tag 输入；`Fields.alias/tag` 恒 false |
| D-16-04 | BM25 内部浮点 | `idf_milli`/`bm25_milli` 仍用 f64 计算后转 u32；仅修正输出缩放 |
| D-16-05 | 构建期截断无警告 | `terms` 超 20 只截断不产 `idx.term_dropped`；`IndexData.truncated` 可查 |

## 6. 回滚

1. 删除 `crates/sc-index/src/{api,rules,normalize,tokenize,inverted,score}.rs` 与 `tests/`；`git restore crates/sc-index/src/lib.rs`。
2. 删除 `fixtures/index/`；`git restore crates/sc-index/Cargo.toml Cargo.lock scripts/scverify/contracts.py`。
3. `docs/todo.md` 对应行回「未开始 0%」；删除本报告与 `docs/specs/sc_index/`。

## 7. 状态

**进行中 96%**：核心实现、36 例、金标召回、`src 584≤600`、`tests 144≤500` 均通过；余 D-16-03/04/05 三项口径登记。