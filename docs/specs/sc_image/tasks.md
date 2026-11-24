# T-13 任务清单（图片预处理 + 多模态取文接口）

> 输入：`docs/specs/sc_image/spec.md` v0.2（1267 行，IM-E 49 / IM-A 16 / IM-Q 15 / IM-G 12）、`docs/specs/sc_image/design.md` v0.2（813 行，IM-D 24 / IM-U 15）。
> 硬前置：`image` 家族离线不可得（`IM-G-01`）→ 组 1 需用户联网拉取；未拉取时 `cargo build --offline` 编译期失败。

## 0. 执行口径

- 用例前缀 `im_`；不改 `pipeline::parse`/`ParseOptions`/`format::dispatch`；不碰 T-09/T-10/T-11/T-12 既有用例。
- 模块上限：`image/{mod 260, decode 420, exif 260, scale 420, port 320}`、`api_image.rs 420`、`rules.rs +80`（内部 1680、新增可编译 2180）；tests ≤1480。
- 每步先写 `im_*` 用例（红基线）再实现；行数越界即失败。

## 1. 依赖拉取与白名单（阻塞前置）

**目标**：让 `image` 及其传递依赖可离线解析并登记，`verify_deps` 回绿且 `CONTRACT_SHA256` 不变。
**依赖**：无（用户执行 1.1）。
**验收**：`cargo build -p sc-parser --offline` 成功；`verify_deps` → `passed=9 unlisted=0 stale=0`；`CONTRACT_SHA256=1a813c76e47c23f221dd4c7d7e2092a580cf6db9f3f24d15671e83ed355dcdc9`；`check_repo_hygiene` → `passed=8`；`cargo deny --offline check` → 四类 ok。
**回滚**：`git restore` `Cargo.toml`/`Cargo.lock`/`contracts.py`；删 `image` 相关缓存不动。

- [ ] 1.1 用户在有网环境执行（**AI 不可代跑**）：
  `cargo add image -p sc-parser --no-default-features --features png,jpeg,gif,webp && cargo fetch`
- [ ] 1.2 记录 `Cargo.lock` 的 `image` 精确版本、全部传递包名与版本、`cargo metadata` 的 license 集合。
- [ ] 1.3 `scripts/scverify/contracts.py` 逐条追加 `ExternalDependency(owner_task="T-13", kind=...)`；`version` 用 `=x.y.z`；条数 = 外部包数。
- [ ] 1.4 `cargo tree -p sc-parser --edges normal --depth 2` 确认内部仅 `sc-core`。
- [ ] 1.5 若 license 有 allow 外项 → 只加单包 `deny.toml` `licenses.exceptions`（需记录理由）；否则不改 `deny.toml`。
- [ ] 1.6 跑 `verify_deps`/`hygiene`/`ci_contract`/`deny` 并记录输出。

## 2. 公开类型与格式枚举（`api_image.rs`）

**目标**：`ImageOptions`/`ImageMeta`/`NormalizedImage`/`ImageStats`/`ImageWarning`/`ImageOutcome`/`ImageFailure`/`VisionPort` 与 `OutputFormat::Image`。
**依赖**：组 1。
**验收**：`cargo test -p sc-parser --offline im_types_`（≥6 例）；`grep -rn 'OutputFormat::Image' crates/sc-parser/src | wc -l` = **4**（内部构造）；`grep -rn 'impl VisionPort for' crates/sc-parser/src | wc -l` = **0**。
**回滚**：删 `api_image.rs`、还原 `api_documents.rs`/`lib.rs`。

- [ ] 2.1 写 `im_types_` 用例：`ImageOptions::default()` 的 10 字段；`ImageMeta` 4 个 `Option`；`pixel_count()` 派生；15 个 `image.*` 码唯一；`VisionPort` 不可在 crate 内实现（编译期用 trait 对象测试桩）。
- [ ] 2.2 `ImageStats` 21 字段（17 + `preprocess_done` + 3 投影）与 `Stats` 的 4/4 复制 + 7 组丢失登记（design §2.3.2）。
- [ ] 2.3 新增 `OutputFormat::Image`（4 处内部构造：`into_parse_document`、`format_name`、`Display`、`FromStr`）。
- [ ] 2.4 `ImageWarning` → `WarningCode::Other` + `detail="img:<code>"`，原码保留在 `ImageDocument.warnings`。

## 3. 解码（`image/decode.rs`）

**目标**：魔数 + 四格式头 + `Limits` 首帧 + 24 MP 预判 + 8 MiB 载荷 + Adam7/16-bit。
**依赖**：组 2。
**验收**：`cargo test -p sc-parser --offline im_decode_`（≥8 例）；`im_limits_`（≥6 例）。
**回滚**：删 `decode.rs` 与相应用例。

- [ ] 3.1 `im_decode_` 用例：PNG/JPEG/WebP/GIF 各 1 正例；未知魔数 → `image.unsupported_format`；HEIC/AVIF → 同码。
- [ ] 3.2 `im_limits_` 用例：24 MP 边界（24 000 000 通过、24 000 001 失败）；8 MiB 载荷边界；解压炸弹中止；损坏头。
- [ ] 3.3 实现：先读声明宽高做 24 MP 预判，再 `Limits` 解码首帧；16-bit 取高字节；Adam7 原生支持。
- [ ] 3.4 首帧：GIF/WebP 动画只取首帧并记录 `frame_count`。

## 4. EXIF 方向（`image/exif.rs`）

**目标**：JPEG APP1 + TIFF IFD0 `0x0112` + 8 方向；5–8 整幅转置 ≤124 MiB。
**依赖**：组 3。
**验收**：`cargo test -p sc-parser --offline im_exif_`（≥9 例：8 方向 + 无 EXIF）。
**回滚**：删 `exif.rs` 与用例（方向退回 1）。

- [ ] 4.1 `im_exif_` 用例：8 个方向各 1（含像素断言）；无 APP1 → orientation=1；PNG `eXIf`/WebP `EXIF` **不读**（登记 `IM-G-09`）。
- [ ] 4.2 实现 APP1 扫描与 IFD0 读取；1–4 流式、5–8 整幅转置；峰值峰值断言 ≤124 MiB（`im_perf_`）。

## 5. 缩放与编码（`image/scale.rs`）

**目标**：面积平均 + 预乘 alpha + 白底/保 alpha + half-up + 不放大 + JPEG q85/PNG。
**依赖**：组 4。
**验收**：`cargo test -p sc-parser --offline im_scale_`（≥10 例）；尺寸表 `1001×1000 → 1001×1000`、`1601×1600 → 1600×1599`、`5000×1 → 1600×1`。
**回滚**：删 `scale.rs`。

- [ ] 5.1 `im_scale_` 用例：不放大 4 例、缩放 6 例（含极扁图与 1 像素短边）、half-up 边界、比例误差 ≤1 像素。
- [ ] 5.2 输出编码：默认 JPEG q85；`AlphaMode::Preserve` 强制 PNG；输出体积 ≤8 MiB，超限 → `image.payload_too_large`（不降质/不再缩）。
- [ ] 5.3 透明合成：默认白底；预乘空间计算面积平均。

## 6. 端口（`image/port.rs`）

**目标**：1 次调用、4 类错误、文本清洗、3 个码。
**依赖**：组 2。
**验收**：`cargo test -p sc-parser --offline im_vision_`（≥6 例）。
**回滚**：删 `port.rs`。

- [ ] 6.1 `im_vision_` 用例：未注入 → `image.vision_unavailable`；空文本 → `image.vision_empty`；超 `max_output_chars` → `image.text_too_long`；端口 4 类错误映射；缺 `confidence` → 100 + 告警；panic 不捕获（用例只验证不发生）。
- [ ] 6.2 实现只调 1 次、不重试、不计时；`stats.vision_used/preprocess_done` 正确。

## 7. 编排（`image/mod.rs` + `rules.rs`）

**目标**：11 步顺序 + `fail_image` 单点 + `into_parse_document` 投影。
**依赖**：组 3–6。
**验收**：`cargo test -p sc-parser --offline im_pipeline_`（≥6 例）；`grep -c 'fn fail_image' rules.rs` = 1；`im_perf_` 四行。
**回滚**：删 `mod.rs` 的 image 分支、`rules.rs` 的 `IMAGE_*` 段。

- [ ] 7.1 `im_pipeline_` 用例：成功链路（PNG → 1600 长边 → 端口 → `blocks/text`）；各失败码在正确步短路。
- [ ] 7.2 实现 11 步顺序（字节 → 魔数 → 24 MP → 尺寸 → 解码 → EXIF → 缩放 → 编码 → 端口 → 文本 → 装配）。
- [ ] 7.3 `into_parse_document`：`blocks/text/metadata/confidence` 4/4 复制；`Stats` 15 字段定值口径；`format=Image`。

## 8. 测试支撑与夹具（`tests/`）

**目标**：`support/imagefix.rs` + `im_preprocess/im_limits/im_vision/im_perf`。
**依赖**：组 2–7。
**验收**：`find crates/sc-parser/tests -name 'im_*.rs' | wc -l` = **5**（含 `imagefix`）；`--list | grep -c '^im_'` 与组 9 登记一致；行数 ≤1480。
**回滚**：删 5 个测试文件与 `support/imagefix.rs`。

- [ ] 8.1 `imagefix.rs`：内存合成 PNG/JPEG/WebP/GIF、EXIF 8 方向、24 MP 边界图、8 MiB 边界、损坏样本；**不写盘**。
- [ ] 8.2 `im_preprocess`（≥10）、`im_limits`（≥6）、`im_vision`（≥6）、`im_perf`（≥4，含 `#[ignore]` 例外需登记）。

## 9. 验收取证与回填

**目标**：`IM-A-01…16` 逐项取证；`report.md`；`todo.md` 第 63 行；镜像。
**依赖**：组 1–8。
**验收**：`cargo test -p sc-parser --offline im_` 全绿；`--list` 计数；`python3 -B scripts/check_repo_hygiene.py` → `passed=8`；`verify_deps` → `passed=9`。
**回滚**：删 `report.md`/镜像，`todo.md` 回 `未开始 0%`。

- [ ] 9.1 逐项跑 `IM-A-01…16` 并记录命令/实测/结论；不可执行项标「未成立」。
- [ ] 9.2 写 `docs/specs/sc_image/report.md`（结论/依赖/16 项/偏差/未验证/回滚/状态）。
- [ ] 9.3 `docs/todo.md` 第 63 行按实测回填（未全部通过不得标 100%）。
- [ ] 9.4 建 `.codeartsdoer/specs/sc_image/{spec,design,tasks}.md` 镜像并 `cmp`。
- [ ] 9.5 提交两笔：`feat(sc-parser): T-13 图片预处理与 VisionPort 接口`、`docs(image): T-13 规格、设计、任务与验收报告`。

## 10. 已知阻塞与偏差

| 编号 | 内容 | 处置 |
| --- | --- | --- |
| B-1 | `image` 离线不可得 | 组 1.1 由用户拉取；未拉取时编译期阻断 |
| B-2 | `spec-task-agent` 两次中断 | 本清单由主线代写，后续如需子代理重生成须回第三阶段 |
| B-3 | `EXIF` 仅 JPEG APP1 | `IM-G-09` 缺口，PNG/WebP 的 EXIF 不读 |
| B-4 | `im_perf` 的 RSS 口径 | 与 T-11 一致（`rss_kib=0` 时跳过） |