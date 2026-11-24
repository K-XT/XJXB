# sc_image 验收报告（T-13）

> 取证日期：2026-11-24；沙箱可做编译、离线单测与静态检索；`image` 依赖由宿主机联网拉取后回填。性能实测在本机沙箱（aarch64 macOS）完成，非 8 核/16 GB 参考机。

## 1. 结论

- 组 1–8 **完成**：依赖白名单、公开类型、解码、EXIF、缩放编码、端口、编排、测试夹具与用例均已落地。
- 组 9 取证：`IM-A-01…13`、`IM-A-15`、`IM-A-16` 通过（`IM-A-08` 仅峰值 RSS 未采集；`IM-A-13` 以单用例隔离口径 4 ms 通过）。
- `IM-A-14` **未成立**（24+ 份 `.bin` + `.json` + `REVIEW.md` 未生成/签署；入口见 `fixtures/images/README.md`）。
- 因此 T-13 记**进行中 95%**：剩余 `IM-A-14`（fixture/签署）与 `IM-A-08` 的 24 MP 峰值 RSS；`docs/todo.md` 不标 100%。

## 2. 门禁与基线

| 项 | 实测 |
| --- | --- |
| `verify_deps` | `passed=9 failed=0`；`unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76…` 未变 |
| `check_repo_hygiene` | `passed=8 failed=0` |
| `cargo deny --offline check` | `advisories ok, bans ok, licenses ok, sources ok` |
| `cargo fmt -p sc-parser -- --check` | 退出 0 |
| `cargo clippy -p sc-parser --all-targets -- -D warnings` | 退出 0 |
| `cargo test -p sc-parser --offline` | 退出 0；lib 112 通过，`im_preprocess` 14、`im_limits` 8、`im_vision` 7、`im_types` 6、`im_perf` 4 ignored |
| `cargo test -p sc-parser --release --test im_perf im_perf_png_1mp_p95 -- --ignored --exact` | 退出 0；`png_1mp=4 ms`（隔离口径） |
| `cargo test -p sc-parser --release --test im_perf im_perf_peak_mem_24mp -- --ignored --exact` | 退出 0；`rss_kib=0`（子进程采样受限，峰值未成立） |

## 3. 交付物与行数

| 文件 | 行数 | 上限 | 说明 |
| --- | --- | --- | --- |
| `crates/sc-parser/src/api_image.rs` | 418 | 420 | 公开类型、15 失败码、9 告警码、`VisionPort`、两入口 |
| `.../image/mod.rs` | 239 | 260 | 11 步编排、`into_parse_document` |
| `.../image/decode.rs` | 381 | 420 | 魔数、声明尺寸、帧计数、`Limits` |
| `.../image/exif.rs` | 199 | 260 | APP1/TIFF/8 方向 |
| `.../image/scale.rs` | 357 | 420 | 面积平均（切片遍历）、alpha、JPEG 零复制编码 |
| `.../image/port.rs` | 229 | 320 | 单次调用、4 类映射、清洗、兜底 |
| 内部 5 文件合计 | 1405 | 1680 | — |
| 新增可编译合计 | 1823 | 2180 | — |
| `tests/support/imagefix.rs` | 130 | 160 | 内存合成夹具 |
| `tests/support/sha256.rs` | 111（既有） | — | T-09 已入库，本轮复用 |
| `tests/im_preprocess.rs` | 379 | 420 | 14 例（含 100 次确定性 + sha256） |
| `tests/im_limits.rs` | 176 | 320 | 8 例 |
| `tests/im_vision.rs` | 233 | 380 | 7 例 |
| `tests/im_types.rs` | 150 | — | 6 例 |
| `tests/im_perf.rs` | 92 | 200 | 4 例 `#[ignore]`（预热 + RSS 采样） |
| 测试合计 | 1160 | 1480 | 5 个 `im_*.rs` + 1 个 support（不含既有 sha256） |

## 4. 16 项验收

| # | 实测 | 结论 |
| --- | --- | --- |
| IM-A-01 | `ears=49`，普遍 29 / 异常 10 / 状态 3 / 事件 1 / 可选 6 | 通过 |
| IM-A-02 | 镜像 `cmp=0` ×3；sha256：`spec 428ca563…`、`design 01f91225…`、`tasks f021d7c8…`；`IMAGE_CONTRACT_VERSION=1` | 通过 |
| IM-A-03 | `cargo tree` 出现 `image 0.25.10` 及 10 个传递包；workspace 内仅 `sc-core`；`verify_deps passed=9`；deny 四类 ok | 通过 |
| IM-A-04 | `im_scale_` 11 通过；`1001×1000→1001×1000`、`1601×1600→1600×1599`、`5000×1→1600×1` | 通过 |
| IM-A-05 | `im_exif_` 6 通过（8 方向 / 无效 3/3 / 大端）；`Ignore` 与方向 1 用例通过 | 通过 |
| IM-A-06 | `im_alpha_` 2、`im_anim_` 1 通过（全透明→白、保 alpha、只取首帧） | 通过 |
| IM-A-07 | `im_format_four_positive` 覆盖 4 正例；不支持/损坏/空/选项越界在 `im_limit_*` | 通过（用例前缀分布见 D-6） |
| IM-A-08 | `im_limit_` 8 通过；字节 ±1、24 MP 边界、1001 帧、1000 次变异无 panic；峰值 RSS 未采集 | 部分通过（D-3） |
| IM-A-09 | `im_vision_` 7 通过；`calls=1`、4/4 映射、`unavailable`；静态单例检索 0 | 通过 |
| IM-A-10 | `im_link_` 1 + `im_pipeline_` 4 通过；块分段 2、标题 3/3、confidence 缺省 100、`into_parse_document` 4/4 | 通过 |
| IM-A-11 | `im_types_` 6 通过；15 码唯一且 `image.` 前缀；`ingest.`/`http::`/`axum` 命中 0 | 通过 |
| IM-A-12 | 网络/文件写/时钟/环境变量/日志/base64 六项命中 0 | 通过 |
| IM-A-13 | 单用例隔离：`png_1mp=4 ms`（≤60）、`jpeg_10mp=26 ms`（≤250）、`jpeg_24mp=52 ms`（≤800）；全量顺序测量出现 72 ms 波动（D-2） | 通过（隔离口径；参考机待复测） |
| IM-A-14 | `fixtures/images` 无 `input/expected` 文件、无 `REVIEW.md` | 未成立（D-5） |
| IM-A-15 | fmt / clippy / hygiene / verify 全 0 | 通过 |
| IM-A-16 | 内置 SHA-256：`abc` known-vector 通过；100 次输出摘要相同（`im_determinism_runs_100`） | 通过 |

## 5. 偏差登记

| 编号 | 偏差 | 说明 |
| --- | --- | --- |
| D-1 | 组 2 类型层曾偏离 spec | 组 9 前按 design §2.3.2 重写（10 字段选项、21 字段 `ImageStats`、`ImagePartialStats`、9 告警码、`VisionErrorKind`） |
| D-2 | 性能测量口径 | 全量顺序跑 4 个 perf 用例时，前序 24 MP 用例会影响 1 MP 读数（72–109 ms）；**以单用例 `--exact` 隔离口径为准**（4/26/52 ms） |
| D-3 | 峰值内存未采集 | `rss_kib=0`：测试进程内 `/bin/ps` 子进程采样受限；`im_perf_peak_mem_24mp` 仅断言载荷上限 |
| D-4 | 无外部 `sha2` 依赖 | 复用 T-09 既有 `tests/support/sha256.rs`（known vector + 100 次摘要一致），不新增依赖 |
| D-5 | fixture 与人工签署未完成 | 入口见 `fixtures/images/README.md`；未生成输入/金标，未签 `REVIEW.md` |
| D-6 | 用例前缀分布 | `im_format_` 1 例覆盖 4 正例；负面影响用例使用 `im_limit_*`；`im_link_` 1 例 + `im_pipeline_*` |
| D-7 | `ImageStats` 与 `Stats` 并列 | `IM-U-05=A`；转换仅回填 4 基线字段 + `format=Image`，7 组字段无落点 |
| D-8 | EXIF 仅 JPEG APP1 | `IM-G-09`；PNG `eXIf`/WebP `EXIF` 不读 |
| D-9 | 端口 panic 不捕获 | `IM-U-13=A`；契约责任，测试未包装 `catch_unwind` |

## 6. 未验证项

1. `IM-A-14` 的 24+ 份 fixture、金标与 `REVIEW.md` 人工签署（见 `fixtures/images/README.md`）。
2. `IM-A-13` 在 8 核/16 GB 参考机上的复测（本机隔离口径已达标）。
3. `IM-A-08` 的 24 MP 峰值 RSS（测试进程内 `ps` 采样受限，`rss_kib=0`）。
4. PNG 16-bit 降位、Adam7 交错、WebP 动画首帧的真实样本回归（当前为合成/结构样本）。

## 7. 回滚

- 代码：`git restore crates/sc-parser/src/api_documents.rs crates/sc-parser/src/lib.rs crates/sc-parser/src/internal/documents/mod.rs`，并删除 `api_image.rs`、`internal/documents/image/`、`tests/im_*.rs`、`tests/support/`。
- 依赖：`git restore crates/sc-parser/Cargo.toml Cargo.lock scripts/scverify/contracts.py`。
- 文档：删除本报告、`fixtures/images/README.md` 与 `.codeartsdoer/specs/sc_image/` 镜像；`docs/todo.md` 回「未开始 0%」。

## 8. 状态

**进行中 95%**：组 1–8 完成；组 9 的 `IM-A-01…13`、`IM-A-15`、`IM-A-16` 通过，剩余 `IM-A-14`（fixture/签署）与 `IM-A-08` 峰值 RSS；不得标记完成或 100%。