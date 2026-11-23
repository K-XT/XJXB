# sc_parser_docs 验收报告（T-10）

> 取证日期：2026-11-23；HEAD `8fdbbc2`（已推送 `origin/main`）。
> 本文只记录**本机可复现**的结论；未验证项单列，不以“通过”表述。

## 1. 结论

- 40 个 `sc4_` 用例全部通过；`--list` 计数 `155 = 115 + 40`。
- 任务 8 的 21 份 `fixtures/docs` 与任务 9 的 4 套测试已落地，加密 PDF 三态（owner/R6/非空用户密码）均取得真实结论。
- 任务 10 的 12 项验收完成取证；`SC4-A-03…A-10` 的金标已由 xttian 于 2026-11-23 签署，整体状态为**完成**，`todo.md` 已回填 100%。
- 文件计数存在 1 处已授权偏差（`DV-10`，见 §7）：`RS_ALL=99`、`RS_SRC=44`、`lib.rs=14`，新增 2 个生成器文件。

## 2. 依赖四证

| 项 | 实测 | 证据 |
| --- | --- | --- |
| 直接依赖 3 版本 | `pulldown-cmark 0.13.0`、`quick-xml 0.37.5`、`flate2 1.1.1` | `crates/sc-parser/Cargo.toml`、`Cargo.lock` |
| K=7（含传递） | 3 直接 + 4 传递 | `python3 -B scripts/verify_deps.py` |
| external | `packages=69 external=60 whitelisted=59 unlisted=0 stale=0` | 同上，`passed=9 failed=0 exit=0` |
| license 集合 | `advisories ok, bans ok, licenses ok, sources ok` | `cargo deny --offline check` → exit 0；`deny.toml` 含 4 条 advisory 例外与 7 条白名单 |

`CONTRACT_SHA256=1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9`（本机复核一致）。

## 3. 12 项验收

| # | 命令 | 实测 | 结论 |
| --- | --- | --- | --- |
| SC4-A-01 | 条款计数 + `sc4_nf_contract_closed` | 45 条 E / 12 条 A；`unknown_block_kinds=0`、`unknown_code=0` | 通过 |
| SC4-A-02 | `--test sc4_entry` | 5 passed；mismatch 1；source_variance=0 | 通过 |
| SC4-A-03 | `--test sc4_pdf` 的 text/layout_two_column/meta | 11 passed（含 2 text、1 two_column、1 meta） | 通过 |
| SC4-A-04 | `--test sc4_pdf` 的 layout | 3 passed；三类 `StripReason` 各 ≥1；`merged_blocks=1` | 通过 |
| SC4-A-05 | `--test sc4_pdf` 的 scan | 1 passed；口径为 `no_content(detail=scanned)` | 通过 |
| SC4-A-06 | `--test sc4_pdf` + `--test sc4_docx` 的 failure | 11 + 2 passed；加密成功 2、PDF 失败 3、DOCX 失败 2 | 通过 |
| SC4-A-07 | `--test sc4_docx` 的 heading | 2 passed；`[1,2,3,2,1]`；`level∈1..=6` | 通过 |
| SC4-A-08 | `--test sc4_docx` | 11 passed；三行表 3×3；脚注 2；噪声 0 | 通过 |
| SC4-A-09 | `--test sc4_md` | 9 passed；九组语法；`url_leak=0` | 通过 |
| SC4-A-10 | `--test sc4_md` 的 html | 1 passed；`alert(1)=0`；`net_hits=0` | 通过 |
| SC4-A-11 | `sc4_nf_ -- --skip perf` + release perf | 3 + 1 passed；九项扫描 0；四行 pass | 通过 |
| SC4-A-12 | `shasum` 三件 + `cmp` 镜像 + `--list` + `DEPS` | spec/design sha256 与 T-09 基线一致；镜像无输出；155/40/115；external=60 | 通过（文件计数子项见 `DV-10`） |

### 性能四行（release，本机 10 核 arm64 / 24 GiB；含 fixture 读取）

```
pdf_p95_ms=0.06   budget=2000   verdict=pass
docx_p95_ms=0.08  budget=500    verdict=pass
md_p95_ms=0.02    budget=200    verdict=pass
peak_mem_mb=0.04  budget=32.03  verdict=pass
```

`peak_mem_mb` 为堆分配峰值（全局分配器计数，非 RSS，与 T-09 同口径）。

## 4. 40 用例分布

| 文件 | 数量 | 实测 |
| --- | --- | --- |
| `sc4_entry.rs` | 5 | 5 passed |
| `sc4_pdf.rs` | 11 | 11 passed |
| `sc4_docx.rs` | 11 | 11 passed |
| `sc4_md.rs` | 9 | 9 passed |
| `sc4_nf.rs` | 4（1 ignored = perf） | 3 passed + 1 ignored；release 下 perf 1 passed |
| 合计 | **40** | 149 passed / 6 ignored（全仓 debug） |

## 5. 文件计数

| 项 | 附录 H 目标 | 实测 | 判定 |
| --- | --- | --- | --- |
| `find crates -name '*.rs'` | 97 | **99** | 偏差 `DV-10` |
| `find crates/sc-parser/src -name '*.rs'` | 43 | **44** | 偏差 `DV-10` |
| `find crates/sc-parser/tests -name '*.rs'` | 14 | **14** | 通过 |
| `wc -l src/lib.rs` | 12 | **14** | 偏差 `DV-10` |
| `wc -l src/api.rs` | ≤640 | **603** | 通过 |
| `grep -rn '#\[test\]' src \| wc -l` | 86 | **86** | 通过 |
| `find fixtures/docs -type f` | 21 | **21** | 通过 |

## 6. 缺口与未验证

| 编号 | 内容 | 处置 |
| --- | --- | --- |
| V-01 | PDF/DOCX 专用库候选（`lopdf`/`docx-rs`）未接入、未对比 | 保持自建解析，候选未验证 |
| V-02 | `cargo deny` 的 4 条 advisory 例外依赖补偿控制 | 已固定 `quick-xml` 只用 `Reader`、`pulldown-cmark` 配置 |
| V-13 | 真实 R2–R6 加密样本覆盖为零 | 仅合成样本；不声称真实文档覆盖 |
| SC4-G-07 | 真实文档覆盖 | 零；只有合成 fixture |
| SC4-G-03 | RT-03 原文未回写 | 保持合成样例，不回写真实文档 |
| — | `REVIEW.md` 已由 xttian 于 2026-11-23 签署 | `SC4-A-03…A-10` 签署完成 |
| — | `ParseFailure` 不携带 stats/warnings | `scan_all_pages` 的 `needs_ocr`、`encrypted_document` 计数只能以 `code+detail` 间接断言 |
| — | `cargo test -p sc-parser rt01` 过滤词不成立 | 用例名为 `test_*`，改用 `--test rt01` 取 8 passed |
| — | `unittest` 实测 39 项 | 附录 H 写 41；以实测为准 |

## 7. 偏差登记

| 编号 | 偏差 | 原因 | 判定 |
| --- | --- | --- | --- |
| DV-4 | design 列 38 个用例 / 清单 40 | 清单以附录 B 为准 | 采信 40 |
| DV-5 | 回滚设计 7 步 / 执行 12 步 | 按附录 G 逆序 | 采信 12 步 |
| DV-6 | 不把 3,613 与 7,460 相加 | 上界和口径 | 沿用 |
| **DV-10** | `RS_ALL 97→99`、`RS_SRC 43→44`、`lib.rs 12→14`；新增 2 个 `.rs`；`src` 上界和 7,460→7,680（超 7,500 预算 180） | 任务 8.6 的 B 方案（用户 2026-11-23 批准）：`fixture_gen.rs`（156 行）与 `gen_docs.rs`（29 行） | 已授权扩展；`SC4-A-12` 文件计数子项记偏差，不写“通过” |

内联：设计 60 / 实测 0 新增（`INLINE=86` 与 T-09 一致）。

## 8. 回滚（12 步，逆序）

1. CI 零改动：仅核对，不执行。
2. 删 `tests/sc4_*.rs` 与 `tests/support/docsfix.rs` → `--list` 回 115。
3. 清空 4 份 `expected_block_sha256`。
4. 删 `fixtures/docs/`（须先于第 6 步）。
5. 删 `fixtures/docs/gen/README.md`。
6. 删 `scripts/fixtures_docs/*.py`。
7. 删 `contracts.py` 的 L6 3 项后缀。
8. 删 7 条白名单（与第 9 步同提交）。
9. 删 3 条依赖 + `git checkout -- Cargo.lock`（与第 8 步同提交：先删依赖后删白名单会留下 `stale=7`，反之 `unlisted>0`）。
10. 删 `src/internal/documents/**` + `format.rs` + `api_documents.rs`。
11. `git checkout` `api.rs`/`stats.rs`/`pipeline.rs`/`lib.rs`/`internal/mod.rs`/`rules.rs`。
12. 核对 `RSCOUNT=64` / `LIBLINE=11` / `INLINE=86` / `LIST=115` / `RT-01=8`。

最小回滚：只回退第 8–11 步，保留 fixtures 与 `sc4_` 用例。

## 9. 状态

**完成**。`SC4-A-03…A-10` 的金标已由 xttian 于 2026-11-23 签署；`DV-10` 为 8.6 授权（用户 2026-11-23 批准 B 方案）的文件计数偏差，已在本报告 §7 登记。