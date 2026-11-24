# sc_image fixture 清单（T-13 / IM-A-14）

> **现状：未成立。** 本目录尚无 `input/`、`expected/` 文件，`REVIEW.md` 未创建；`docs/specs/sc_image/report.md` 据此记 `IM-A-14` 未成立，T-13 不标 100%。
>
> 本清单是人工素材入口：fixture 必须为**仓库内自建/合成**或**用户提供并授权**，不得联网抓图；报告中须写「合成 fixture，非真实站点/设备抓取」。

## 1. 落盘约束

1. 输入：`fixtures/images/input/`，一律 `.bin` 后缀（内容是真实图片字节），不得出现 `.png/.jpg/.jpeg/.webp/.gif` 扩展名。
2. 金标：`fixtures/images/expected/`，一律 `.json`；签署：`fixtures/images/REVIEW.md`。
3. 每个 fixture ≤ 20 MiB。
4. `REVIEW.md` 逐行：`case | reviewer | date | verdict(ok|fix) | notes`；`fix` 计数为 0 才可判通过。

## 2. 最小 fixture 集（≥24 个输入）

| # | 文件名前缀 | 必含特征 | 金标要点 |
| --- | --- | --- | --- |
| 1–2 | `img_png_rgb_` / `img_png_rgba_` | 8-bit RGB、RGBA；非方形 | 解码像素摘要、输出尺寸 |
| 3–4 | `img_png_palette_` / `img_png_interlace_` | 调色板 + tRNS、Adam7 | alpha 行为、`interlace_supported` |
| 5 | `img_png_16bit_` | 16-bit 通道 | 下降为 8-bit 的口径 |
| 6–8 | `img_jpeg_base_` / `img_jpeg_progressive_` / `img_jpeg_gray_` | 基线、渐进、灰度 | 解码摘要、尺寸 |
| 9–16 | `img_exif_o1_` … `img_exif_o8_` | 四角色块 + Orientation 1..8 | 四角颜色位置、交换宽高 |
| 17–18 | `img_exif_invalid_` / `img_exif_ignore_` | 0/9/缺失；Ignore 开关 | 不转正 + 告警；Ignore 等价方向 1 |
| 19–20 | `img_webp_lossy_` / `img_webp_lossless_` | 有损/无损 | 尺寸 + 色差容差 |
| 21–23 | `img_gif_static_` / `img_gif_alpha_` / `img_gif_anim_` | 静态、透明、动画（≥3 帧） | 首帧一致、`frame_count`、`animated` |
| 24–26 | `img_bad_truncated_` / `img_bad_crc_` / `img_bomb_` | 截断/CRC/解压炸弹 | 对应失败码、内存上限 |
| 27+ | `img_limit_` / `img_unsupported_` / `im_scale_1601x1600` | 9999×9999 声明、BMP/HEIC 魔数、`1601×1600` 缩放边界 | 失败码 + 耗时上限；`1601×1600 → 1600×1599` |

## 3. 金标字段（每个 `.json`）

1. `logical_format`（`png`/`jpeg`/`webp`/`gif`）与 `sha256`（输入字节摘要）。
2. `declared_width` / `declared_height` / `declared_pixels`。
3. `expected_out_width` / `expected_out_height` / `scale`（分子/分母）。
4. `orientation_expected`（0..8）与 `corner_checks`（四角期望主色，容差 ±2）。
5. `alpha_expected`（`none`/`flattened_white`/`preserved`）与 `alpha_sha256`（仅 Preserve）。
6. `frame_count` / `animated`。
7. `decode_pixel_sha256`（缩放前解码结果；PNG 口径）。
8. `vision_text_sha256`（确定性桩返回固定文本；不调模型）。
9. `failure_code`（负例必填；正例为 `null`）。

## 4. 金标生成与签署

1. `decode_pixel_sha256` 由参考实现产出后人工核对写入；**禁止**由被测实现自动生成（自证无效）。
2. 缩放结果的像素级判据只允许「尺寸精确 + 四角块均色 ±2 + 全图平均色 ±1」；不得逐字节比对。
3. 金标一旦签署，实现期不得为了变绿而修改；确需修改须在 `REVIEW.md` 记录理由与复核人。
4. 签署完成后，将 `IM-A-14` 的实测与 `REVIEW.md` 行数回填 `report.md`，并把 `docs/todo.md` 第 63 行更新为 100%。

## 5. 当前阻塞

- 部分格式（有损 WebP、渐进 JPEG、调色板/Adam7 PNG）无法在本仓现有编码器内合成，需用户提供素材或外部工具产出。
- 人工签署（`REVIEW.md`）必须由 xttian 完成，AI 不得代签。