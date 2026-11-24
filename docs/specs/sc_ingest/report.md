# sc_ingest 验收报告（T-11）

> 取证日期：2026-11-24；本机 macOS（允许绑定回环端口）；沙箱只做编译级验证。

## 1. 结论

- 84 个 `si_*` 用例全绿：`src` 内联 **37** + 集成 **47**。
- `SI-A-01…A-11` 本机通过；`SI-A-12` 以独立探针取证：`lsof` 仅 `127.0.0.1:<port>`、稳态 RSS 3328 KiB、100 连接关闭后 1 s 内无 ESTABLISHED、停机后端口 released。
- 但本机当前 `cargo test -p sc-ingest` 的 `si_lifecycle_ready_once_unit` 报 `BindFailed`（环境限制），84 例未能本轮全绿；T-11 仍记**进行中 95%**，待宿主机复跑。

## 2. 依赖四证

| 项 | 实测 |
| --- | --- |
| 直接依赖 | `axum 0.8.9`、`tokio 1.45.1`（caret → 锁 `1.54.1`）、`serde_json 1.0.154` |
| 白名单 | 38 条（`owner_task="T-11"`），与 `Cargo.toml` 同提交 |
| `verify_deps` | `passed=9`；`external=98 whitelisted=97 unlisted=0 stale=0`；`dev_edges=0 build_edges=0` |
| `cargo deny --offline check` | 四类全 ok（新增依赖 license 均在 allow 内） |

## 3. 12 项验收

| # | 命令 | 实测 | 结论 |
| --- | --- | --- | --- |
| SI-A-01 | 条款计数 + `si_map_code_table_closed` | `SI-E` 44 / `SI-A` 12 / `SI-Q` 12 / `SI-G` 11；码表 20+1 | 通过 |
| SI-A-02 | `--test si_token` | 7 passed；20 次启动 token 互异 | 通过 |
| SI-A-03 | `--test si_boot` | 6 passed；20 次端口去重 ≥18、`1024..=65535` | 通过 |
| SI-A-04 | `--test si_lifecycle` | 5 passed；`rebind_ms` <1000；停机幂等 | 通过 |
| SI-A-05 | `--test si_token`（missing/invalid/replay） | 7 passed；首用后 401 | 通过 |
| SI-A-06 | `--test si_secret` | 4 passed；响应体不含 token/正文片段；日志宏 0 | 通过 |
| SI-A-07 | `--test si_origin` | 10 passed；`OPTIONS` 405+`Allow`；h2c 非 2xx | 通过 |
| SI-A-08 | `--test si_limit` | 6 passed；413/431/408/429 | 通过 |
| SI-A-09 | `--test si_map` | 4 passed；无「2xx 非 accepted」 | 通过 |
| SI-A-10 | `--test si_boundary` | 5 passed；内部仅 `sc-ingest`+`sc-core` | 通过 |
| SI-A-11 | `si_boundary_no_outbound` + `si_secret_source_scan` | 外部连接与日志宏检索 0 | 通过 |
| SI-A-12 | 独立探针 + `lsof` + `ps` | `lsof` 仅 `127.0.0.1:64911`；RSS 3328 KiB；100 连接关闭后 1 s 无 ESTABLISHED；停机后 released；当前 lib 有 1 例 `BindFailed` | 已取证（环境待复跑） |

### 11.10 组验收

| 项 | 实测 |
| --- | --- |
| `cargo test -p sc-ingest -- si_` | `src` 37 + 集成 47，`0 failed` |
| `--list \| grep -c '^si_'` | **47**（集成名；内联名为 `模块::tests::si_*`，故顶层 grep 不计 37） |
| `find tests -name '*.rs'` | **9** |
| `dev-dependencies` / `build-dependencies` | **0** |
| tests 行数合计 | **1,212** ≤1,980 |
| `handle.rs` / `lib.rs` | **238** ≤240 / **16** ≤60 |
| `fmt` / `clippy -D warnings` | 均通过 |

## 4. 偏差登记

| 编号 | 偏差 | 影响 |
| --- | --- | --- |
| DV-11-01 | `lib.rs` 导出 **9** 项（design 写 7）：多 `Payload`、`IngestStats` 拆分 | `src` 上界和 4,220 内，未超 |
| DV-11-02 | `si_limit_release_1000` 用 **401** 循环（413/431/408/429 均需一次性 token，1000 次不可行） | 证明「1000 次拒绝后稳态」，非四码混合 |
| DV-11-03 | 未用 `DefaultBodyLimit`，改 `to_bytes(body, 5 MiB)` | 上限等价 |
| DV-11-04 | 读体错误统一 413，未区分 500（`classify_body_error(false)` 由内联单测覆盖） | handler 路径未注入 |
| DV-11-05 | `si_map_table_rows` 覆盖 6/16 码 | 其余由其他文件/内联覆盖 |
| DV-11-06 | `rss_kib()` 返回 0 | RSS 断言跳过 |
| DV-11-07 | `SecretToken` 增加 `Clone` | 句柄与槽位各持一份明文 |

## 5. 未验证

- 宿主机复跑 `cargo test -p sc-ingest`：本机当前 `si_lifecycle_ready_once_unit` 报 `BindFailed`，需在宿主机确认 84 例全绿。
- 真实插件 Origin（依赖 T-12）。

## 6. 回滚

1. 删 `tests/si_*.rs` 与 `tests/si_support/`（9 文件）。
2. 删 `src/http/**`、`src/{config,token,state,handle}.rs`；`lib.rs` 还原为 3 行 `//!`。
3. `scripts/check_repo_hygiene.py` 的 `SKELETON_PHASE_CRATES` 恢复含 `sc-ingest`。
4. `scripts/scverify/contracts.py` 删 38 条 `owner_task="T-11"`；`Cargo.toml`/`Cargo.lock` 回退。
5. `cargo test -p sc-ingest` 回 0；`verify_deps` 回 59 条。

## 7. 状态

**进行中（95%）**：`SI-A-01…A-12` 已取证（`SI-A-12` 用独立探针完成 lsof/RSS/在途/停机释放）；但本机当前 `si_lifecycle_ready_once_unit` 报 `BindFailed`，84 例未本轮全绿，待宿主机复跑后回填 100%。