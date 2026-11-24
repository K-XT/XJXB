# 需求规格 · sc-parser 截图/图片预处理与多模态取文（T-13）

> **任务**：T-13「截图/图片预处理（缩放至长边 1600）+ 多模态取文」，归属 `sc-parser`（F1 F2）。
> **溯源锚点**：F1（四入口采集，`project-overview.md` §5）· F2（内容提纯与解析）· A6（`sc-parser`，`architecture.md` §2）· RT-02 / RT-03（`development.md` §7）。
> **上游基线**：`docs/specs/workspace_skeleton/spec.md`（§4.5、§5.1.1、§5.2.1、§5.5.1）、`docs/specs/sc_parser/spec.md`（`SC3-E-58/59/64/65/66`、§6.3）、`docs/specs/sc_parser_docs/spec.md`（`SC4-E-16/40/41/42/45`）、`docs/specs/sc_ingest/spec.md` v0.3（§1.4-8、§7.1、§7.3）、`docs/specs/sc_extension/spec.md`（§1.4-7、`EX-Q-05`）。
> **版本**：v0.2（由 v0.1 回填，2026-11-24；v0.1 无显式版本行，本次补记）。
> **状态**：IM-Q-01…15 已全部裁决（A）；IM-U-01/02 的 spec 侧修正已落地。
> **本轮口径**：只写需求规格。**不写 design、不写 tasks、不写代码、不改任何既有文件**。实现期判据一律标「未开始」，不得写成「已验证」。
> **实测环境**：macOS（本机）；`rust-toolchain.toml` = `1.89.0`；`Cargo.toml` = `edition 2024` / `rust-version 1.89`；离线依赖探测命令与输出见附录 F。

---

# 1. 组件定位

## 1.1 核心职责

本组件负责把**内存中的图片字节**规范化为可投喂的最小载荷（解码、EXIF 转正、等比缩放至长边 1600、按策略编码），并通过**由上层注入的取文端口**把返回文本纳入现有 `Block`/`text`/`Metadata` 流程。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 图片原始字节 | `sc-tools`（T-14 `image_understand`）/ `sc-agent` / `sc-cli` / 测试 fixture | 单个图片文件的完整字节；**不**接受多图拼接、不接受目录、不接受 URL |
| I-2 | 图片元数据（可选） | 同上 | `file_name`、`source_url`、`declared_mime`；仅用于标题兜底、告警与端口提示，**不**用于抓取、不用于格式判定 |
| I-3 | 预处理选项 | 同上 | 上限、缩放长边、输出格式、alpha 模式、EXIF 开关；默认值见 §6.2 |
| I-4 | 取文端口实现 | `sc-agent`（上层）注入；测试用确定性桩 | 实现 `VisionPort` 契约（§5.6）；`sc-parser` **不自带实现**、不持有全局单例 |
| I-5 | 金标期望 | `fixtures/images/expected/*.json`（实现阶段自建） | 逻辑格式、输入/输出尺寸、方向、alpha、帧数、解码像素摘要、取文文本摘要 |
| I-6 | 调用方日志端口（可选） | 同 I-1 调用方 | 由调用方注入的观察者；本组件不自带日志框架（沿用 `SC3-E-05`） |

> 本组件**没有**用户直接操作入口、定时任务、消息订阅；它是**同步 CPU 组件**（`development.md` §4.2：`sc-parser` 放 `spawn_blocking`），由上层决定并发与超时。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 归一化图片 | 上层（端口调用）/ 测试 | 解码后的像素缓冲 + 编码后的 PNG/JPEG 字节 + 输出宽高 + 逻辑格式 |
| O-2 | 图片文档结果 | `sc-tools` / `sc-agent` / `sc-cli` / 测试 | `ImageDocument`：`blocks`（七类块子集）、`text`、`metadata`、`confidence`、`warnings`、`stats` |
| O-3 | 与现有契约的转换 | 同上 | `ImageDocument` 到 T-09 `ParseDocument` 的**字段级无损转换**（不改既有类型） |
| O-4 | 失败结果 | 上层错误映射 | `ImageFailure` + 封闭 `image.*` 失败码 + 可选 `detail`（≤32 字符）+ 部分统计 |
| O-5 | 统计与告警 | 报告 / 人工抽检 | 图片专用 `stats`（格式、声明像素、输出像素、比例、帧数、方向、alpha、文本字符数）+ `warnings` |
| O-6 | 依赖与门禁证据 | 验收 / 评审 | 依赖树、白名单双向差集、零外访/零写盘/日志检索结果 |

## 1.4 职责边界

**本组件负责：**

1. **图片字节解码与规范化**：格式嗅探（魔数）、解码、EXIF 方向转正、alpha 处理、动画首帧取用、等比缩放、输出编码。全部在内存完成。
2. **尺寸与资源边界**：字节上限、像素上限、解压输出上限、帧数上限、输出字符与载荷体积上限；超限可诊断失败，不 panic、不 OOM。
3. **取文端口的契约与编排**：定义 `VisionPort` 的输入/输出/错误封闭集合；调用一次、不重试、不做超时计时；端口未注入时的稳定失败码。
4. **与既有解析契约的衔接**：把取文文本映射为 `Paragraph` 块序列，按现有渲染口径生成 `text`，按兜底链生成 `Metadata`，并提供到 `ParseDocument` 的转换。

**本组件不做以下事项：**

1. **不调用模型、不构造 prompt、不内嵌权重**：`sc-parser` 不持有任何模型客户端；取文由上层注入的端口完成（`workspace_skeleton/spec.md` §5.1.1 表「`sc-parser` 不调用模型」、`sc_parser/spec.md` `SC3-E-65`）。
2. **不联网**：不做 DNS、不建连接、不跟随重定向、不下载图片/字体/配置；不接受 URL 作为图片来源（`SC3-E-66`、`SC3-E-09`）。
3. **不写盘**：不写临时文件、不写缓存、不写日志文件、不写 EXIF 回写；图片字节只在进程内存处理（`SC3-E-06`）。
4. **不做 OCR 引擎**：不引入 Tesseract / ONNX / 任何本地识别模型与权重；本轮取文只经端口（见 §2.3 已决 · IM-Q-11=A）。
5. **不做截图捕获与剪贴板读取**：系统截图、浏览器截图、剪贴板取图、拖拽取图属宿主/UI（T-01/T-24/T-34）；本组件只接收字节（见 §2.3 已决 · IM-Q-10=A）。
6. **不做 PDF 栅格化**：扫描件 PDF 的页面渲染不在本任务；T-10 只返回 `needs_ocr` 信号，消费链路另立（见 §2.3 已决 · IM-Q-12=A；`sc_parser_docs/spec.md` `SC4-E-16`）。
7. **不做持久化与领域实体**：不生成 `SourceId`/`KpId`/`ULID`、不构造 `sc-core::Source`、不计算 `content_hash`、不落库（`SC3-E-64/67`）。
8. **不改 T-11 本地接收契约**：图片**不经** `{url, html}` 的 5 MiB 入口；不新增 `ingest.*` 拒绝码（`sc_ingest/spec.md` §1.4-8、§7.3）。
9. **不做图片编辑与多尺寸导出**：不提供裁剪、旋转持久化、滤镜、缩略图批量生成、EXIF 写回；缩放只服务于取文载荷。

> 边界判定口径：凡是「需要触碰 crate 之外的世界（网络、文件、数据库、模型、时钟、剪贴板、UI）」的行为，一律不属于本组件；本组件只接收字节、返回值对象。

---

# 2. 领域术语

## 2.1 领域术语表

**截图（Screenshot）**
: 由操作系统或浏览器产生的屏幕像素副本，通常为 PNG，可能含设备像素比导致的超大尺寸；在本组件内等价于「一份图片字节」。

**图片预处理（Image Preprocessing）**
: 把图片字节解码为像素、按 EXIF 转正、按上限缩放并重新编码为可投喂载荷的**纯内存**过程。

**长边（Long Edge）**
: 图片宽高中的较大者，`long_edge = max(width, height)`；经 EXIF 方向转正后计算。

**归一化载荷（Normalized Payload）**
: 经预处理后得到的、带确定宽高与编码格式的字节序列；是端口唯一允许接收的图片形态。

**取文端口（VisionPort）**
: 由上层注入的同步接口，接收归一化载荷与提示元数据，返回纯文本结果；`sc-parser` 只定义契约，不实现、不持有全局实例。

**取文结果（VisionText）**
: 端口返回的纯文本与可选标题、语言、置信度、告警；不含图片字节、不含模型调用细节。

**等比缩放（Proportional Resize）**
: 保持宽高比、把长边调整到目标值；**不放大**（长边已不大于目标值时保持原尺寸）。

**首帧（First Frame）**
: 动画图片（GIF / 动画 WebP）按容器顺序的第 1 帧；本组件只取首帧，不做帧间合成播放。

**预乘 alpha（Premultiplied Alpha）**
: 颜色分量已与 alpha 相乘的表示；缩放必须在该空间进行，避免透明边缘出现暗边。

**解压炸弹（Decompression Bomb）**
: 输入字节很小但声明像素或解压输出极大的图片；本组件必须在解压前按声明尺寸判定，并在解压中按行上限中止。

**像素上限（Pixel Cap）**
: 允许参与解码的 `width × height` 最大值；超过即拒绝，不进入解码。

**图片失败码（Image Failure Code）**
: 本组件封闭的 `image.*` 命名空间失败码集合；与 T-09 的 `parse.*` 集合并列，不混用。

## 2.2 编号体系与裁决状态（v0.2）

1. **编号只增不改语义**：`EX-*`（T-12）、`SC*`（T-09/T-10）、`IM-*`（T-13）三套编号并行，互不覆盖；本规格只使用 `IM-*`。
2. **数量冻结**：`IM-E-01…IM-E-49`（49 条）、`IM-A-01…IM-A-16`（16 条）、`IM-Q-01…IM-Q-15`（15 条）、`IM-G-01…IM-G-12`（12 条）。v0.2 只改措辞与数值口径，不增删编号。
3. **`IM-Q` 已闭环**：15 条全部裁决为 A，正文引用统一改写为「见 §2.3 已决」；不得再按「默认口径」实现。
4. **`IM-G` 是事实记录**：缺口不因裁决消失，仍须在实现报告中逐条登记；裁决只决定「如何处理该缺口」。
5. **`IM-U` 属于设计侧**：`IM-U-01/02` 两项需回落到 spec 正文的口径已在 v0.2 修正；其余 `IM-U-*` 留在 `design.md`，不在本文件裁决。

## 2.3 IM-Q 裁决定稿（v0.2）

> 用户裁决：`IM-Q-01…IM-Q-15` **全部采信推荐 A**。下列 15 条为唯一定稿口径；正文引用一律以本节为准。

1. **IM-Q-01 → A → 影响 `IM-E-46/47`、`IM-A-03`** → 落地方式：联网拉取 `image`（精确版本 `=X.Y.Z`）并登记 `EXTERNAL_DEPENDENCY_WHITELIST`（`owner_task="T-13"`）；`default-features=false` 只开四格式解码与 JPEG/PNG 编码；未拉取时编译期阻断（事实见 `IM-G-01`）。
2. **IM-Q-02 → A → 影响 `IM-E-18/19`、`IM-A-07`** → 落地方式：格式白名单固定为 PNG / JPEG / WebP / GIF（动画容器只取首帧），一律按魔数判定，不看扩展名与 `declared_mime`。
3. **IM-Q-03 → A → 影响 `IM-E-06/31`、`IM-A-08/13`** → 落地方式：`max_pixels=24,000,000`（6000×4000），声明宽高乘积超限在解码前返回 `image.too_large_pixels`；内存预算按 24 MP 计（约 144 MiB）。
4. **IM-Q-04 → A → 影响 `IM-E-29`、`IM-A-04`** → 落地方式：默认 `output_format=Jpeg`、质量固定 85、RGB8 无 alpha；`Png` 为可选无损输出；不跟随输入格式。
5. **IM-Q-05 → A → 影响 `IM-E-24`、`IM-A-06`** → 落地方式：默认 `alpha_mode=FlattenWhite`（白底合成、输出不透明 RGB）；`Preserve` 可选且强制 `Png`；缩放仍在预乘 alpha 空间。
6. **IM-Q-06 → A → 影响 `IM-E-27/28`、`IM-A-04`** → 落地方式：面积平均（box/area）滤波、`round_half_up` 取整到 8 位；禁用最近邻与双线性替代。
7. **IM-Q-07 → A → 影响 `IM-E-43`、`IM-A-10`** → 落地方式：端口缺 `confidence` 时置 `100` 并置 `warnings: confidence_absent`；`>100` 仍按 `image.vision_failed` 处理。
8. **IM-Q-08 → A → 影响 `IM-E-40/44`、`IM-A-11`** → 落地方式：独立 `image.*` 15 码 + `ImageOutcome`；不扩展 T-09 `FailureCode`、不实现 `From<ImageFailure>`、不复用 `parse.*`。
9. **IM-Q-09 → A → 影响 `IM-E-14/45`、`IM-A-09/12`** → 落地方式：只提供库层字节入口（上层取图后传 `&[u8]`）；不扩 `sc-ingest` 载荷、不开本地 HTTP 端点、不新增 token/限额。
10. **IM-Q-10 → A → 影响 `IM-E-14`、§1.4-5** → 落地方式：截图、剪贴板、拖拽取图由宿主/UI 采集后传字节；本组件不读剪贴板、不截屏、不读窗口句柄。
11. **IM-Q-11 → A → 影响 `IM-E-34/36`、§1.4-4** → 落地方式：不引入 Tesseract / ONNX / `ocrs` 或任何模型权重；取文只经注入的 `VisionPort`，未注入即 `image.vision_unavailable`。
12. **IM-Q-12 → A → 影响 `IM-E-14`、`IM-G-10`** → 落地方式：不在本任务做 PDF 页面栅格化；T-10 只返回 `needs_ocr` 信号，消费链路另立任务。
13. **IM-Q-13 → A → 影响 `IM-E-25`、`IM-A-06`** → 落地方式：动画 GIF / 动画 WebP 只解码并输出首帧；`frame_count` 与 `animated` 仅记录，不改变单载荷单文本口径。
14. **IM-Q-14 → A → 影响 `IM-E-29`、`IM-A-04`** → 落地方式：编码后超过 `max_output_bytes`（默认 8,388,608 B）返回 `image.payload_too_large`；不自动降质、不自动再缩。
15. **IM-Q-15 → A → 影响 `IM-E-18/19`、`IM-G-08`** → 落地方式：HEIC/AVIF 不支持，按 `image.unsupported_format` 返回；不引入解码器、不按 JPEG/PNG 兜底。

---

# 3. 角色与边界

## 3.1 核心角色

1. **上层调用方**：`sc-tools`（T-14 的 `image_understand`）、`sc-agent`、`sc-cli`；负责取得图片字节、注入 `VisionPort`、决定并发/超时/重试与落库。
2. **宿主/UI**：桌面端与移动端负责截图捕获、文件选择、剪贴板读取与拖拽；只把字节交给上层，不直接调用本组件。
3. **测试与评审者**：构造 fixture、签署金标、执行验收命令。

## 3.2 外部系统

**本组件没有外部系统依赖。** 明确如下：

1. 无模型服务：取文经端口注入，端口实现方（上层）才可能访问模型网关。
2. 无网络服务：无 DNS、无出站连接、无远程图片/字体加载。
3. 无存储：不访问文件系统、数据库、云表。
4. 无平台能力：不读剪贴板、不截屏、不读窗口句柄。

> 因此 §3.3 的上下文图只出现调用方与「端口实现（注入方）」，不出现任何网络/存储/模型节点。

## 3.3 交互上下文

```plantuml
@startuml
actor "用户" as U
participant "宿主/UI\n(T-01/T-24/T-34)" as HOST
participant "上层调用方\n(sc-tools / sc-agent)" as UP
participant "sc-parser\n(T-13 图片切片)" as P
participant "VisionPort 实现\n(注入方，crate 之外)" as VP

U -> HOST : 截图 / 选图 / 粘贴
HOST -> UP : 图片字节 + 来源元数据（内存）
UP -> P : preprocess(image_bytes, meta, options)
P --> UP : NormalizedImage（PNG/JPEG 字节 + 宽高）
UP -> P : extract(normalized, options, Some(&port))
P -> VP : extract(normalized, vision_meta)
VP --> P : VisionText / VisionError
P --> UP : ImageOutcome（blocks/text/metadata/stats）
note right of P
  纯 CPU、同步、零网络、零写盘
  不自带端口实现、不持有全局状态
end note
@enduml
```

---

# 4. DFX 约束

> 本章 13 条均为 EARS 条款（`IM-E-01…IM-E-13`），验收落点见 §7。数值为预算值；若实现期确认不可达，必须按 `IM-E-02` 记录实测并申请修订，不得把测试改成「只打印不断言」。

## 4.1 性能

1. **预处理时延预算（IM-E-01）**（普遍型）：The sc-parser shall 在 release 构建、8 核 / 16 GB 参考机上，把「解码 + EXIF 转正 + 缩放 + 输出编码」的单图耗时控制在：1 MP PNG ≤ 60 ms（p95）；10 MP JPEG ≤ 250 ms（p95）；24 MP JPEG ≤ 800 ms（p95）；且不含端口取文耗时。
   a. 触发条件：单张图片、默认选项、`max_pixels=24,000,000`、`max_long_edge=1600`。
   b. 系统行为：全部步骤在内存完成；端口调用不进入该计时区间。
   c. 可复核证据：`cargo test -p sc-parser --release im_perf_ -- --ignored --nocapture` 打印 `png_1mp_p95_ms`、`jpeg_10mp_p95_ms`、`jpeg_24mp_p95_ms` 三个实测值，任一超预算即该项不通过。
   d. 验收落点：`IM-A-13`。

2. **超预算如实登记（IM-E-02）**（异常型）：If 任一时延或内存指标超过 `IM-E-01` 的预算，then the 验收报告 shall 记录实测值、样本量、构建 profile、是否含 fixture 文件 IO，并把该项判为「未通过」，不得写「接近预算」「基本满足」。
   a. 触发条件：任一预算超限。
   b. 系统行为：报告分「实测 / target / budget / verdict」四列，不修改预算以凑绿。
   c. 可复核证据：报告中每个性能数字都能由命令原文复核；缺任一列即判失败。
   d. 验收落点：`IM-A-13`。

3. **计时不由组件内部承担（IM-E-03）**（普遍型）：The sc-parser shall 不读取系统时钟、不使用 `Instant::now`/`SystemTime::now` 作为业务逻辑或统计来源；耗时测量只允许出现在 `#[cfg(test)]` 或 `tests/` 内。
   a. 触发条件：任何源码审查。
   b. 系统行为：`stats` 只包含可复算的像素/字节/字符计数，不包含时间字段。
   c. 可复核证据：`grep -rn "Instant::now\|SystemTime::now" crates/sc-parser/src` → 命中 0（排除 `#[cfg(test)]` 段，需逐处说明）。
   d. 验收落点：`IM-A-12`。

## 4.2 可靠性

4. **确定性（IM-E-04）**（状态型）：While 输入字节、元数据、选项与端口返回完全相同，the sc-parser shall 产生逐字节相同的 `NormalizedImage` 字节、`blocks`、`text`、`metadata`、`confidence` 与 `stats`，不得依赖哈希容器迭代顺序、随机数、线程调度或系统时间。
   a. 触发条件：同一输入重复执行 100 次（输出编码用 `Png` 口径）。
   b. 系统行为：缩放与编码路径无可变全局状态；端口桩返回值固定。
   c. 可复核证据：`sha256` 单一；`out_width/out_height` 恒等；`determinism_runs=100`。
   d. 验收落点：`IM-A-16`。

5. **失败面不 panic（IM-E-05）**（普遍型）：The sc-parser shall 把全部错误路径表达为 `ImageOutcome::Err(ImageFailure)`，不得使用 `unwrap()`/`expect()`/`panic!`/`unreachable!`/`unimplemented!`，不得因索引越界、整数除法或 `as` 截断而 panic（测试模块内断言除外）。
   a. 触发条件：任何截断文件、非法头、超限输入、端口返回异常。
   b. 系统行为：错误落到封闭失败码；不返回半成品。
   c. 可复核证据：`grep` 源码命中 0；1,000 个确定性变异输入后 `panic_count=0`、`abort_count=0`。
   d. 验收落点：`IM-A-08`。

6. **有界资源（IM-E-06）**（状态型）：While 输入字节 ≤ `max_input_bytes` 且声明像素 ≤ `max_pixels`，the sc-parser shall 正常返回或返回可诊断失败，不得因资源耗尽 abort 或 OOM；解码过程峰值内存 ≤ `4 × 声明像素 + 2 × 输入字节 + 8 MiB`。
   a. 触发条件：默认选项、上限内输入。
   b. 系统行为：逐行解码/缩放，避免整块中间缓冲；输出编码前释放中间缓冲（实现期可按等价路径达成）。
   c. 可复核证据：24 MP + 20 MiB 输入 → `peak_mem_mb ≤ 144`（`4×24M + 2×20MiB + 8MiB ≈ 144 MiB`）；`oom=false`。
   d. 验收落点：`IM-A-13`。

## 4.3 安全性

7. **零外访（IM-E-07）**（普遍型）：The sc-parser shall 不包含 `std::net`、HTTP 客户端、`TcpStream`、DNS 查询、远程 URL 加载；`source_url` 只作元数据字符串，不解析、不请求。
   a. 触发条件：任何构建与运行。
   b. 系统行为：依赖树无网络客户端；源码无网络关键字。
   c. 可复核证据：`grep -rn "std::net\|reqwest\|ureq\|TcpStream\|lookup_host\|ToSocketAddrs" crates/sc-parser/src` → 0；`cargo tree -p sc-parser` 中网络客户端命中 0。
   d. 验收落点：`IM-A-12`。

8. **零写盘（IM-E-08）**（普遍型）：The sc-parser shall 不创建、不写入、不删除任何文件或目录；不使用临时文件、不写缓存、不写日志文件、不回写 EXIF。
   a. 触发条件：任何运行阶段（成功、失败、超限、端口异常）。
   b. 系统行为：全部缓冲驻留内存；日志只经注入端口或标准流。
   c. 可复核证据：`grep -rn "std::fs\|File::\|OpenOptions\|create_dir\|tempfile" crates/sc-parser/src` → 0；运行前后工作树（排除 `target/`）与 `$TMPDIR` 新增条目 0。
   d. 验收落点：`IM-A-12`。

9. **日志最小暴露（IM-E-09）**（普遍型）：The sc-parser shall 在错误 `Display`、`warnings[].detail` 与调用方日志端口中把文本、文件名、URL 截断到不超过 32 个 Unicode 字符并追加 `…`；不得输出图片字节、base64 片段、取文全文。
   a. 触发条件：任何错误或告警输出。
   b. 系统行为：只输出失败码、字段名、上限值与截断摘要。
   c. 可复核证据：500 字符输入触发失败时 `detail` 内片段长度 ≤ 33；`base64`/`data:image` 关键字在源码命中 0。
   d. 验收落点：`IM-A-12`。

## 4.4 可维护性

10. **规则集中登记（IM-E-10）**（普遍型）：The sc-parser shall 把格式魔数、EXIF 方向映射、上限默认值、缩放取整规则、失败码表集中在单一规则模块内，不得散落在分支中，不得出现站点/设备名硬编码。
   a. 触发条件：源码审查。
   b. 系统行为：规则表可被单元用例读取；失败码与文档 §6.7 一一对应。
   c. 可复核证据：`rules_table_found=true`；`grep` 设备名/站点名命中 0；失败码枚举变体数 = 文档登记数。
   d. 验收落点：`IM-A-11`。

11. **公共 API 契约文档（IM-E-11）**（普遍型）：The sc-parser shall 为每个公共类型、公共常量、公共入口提供 `///` 文档注释，并写明「是否有副作用、是否幂等、失败时是否已产生部分输出、是否持有全局状态」。
   a. 触发条件：`cargo clippy -p sc-parser --all-targets -- -D warnings`。
   b. 系统行为：`#![deny(missing_docs)]` 保持生效。
   c. 可复核证据：`cargo fmt --all -- --check` 与上述 clippy 均退出 0。
   d. 验收落点：`IM-A-15`。

## 4.5 兼容性

12. **契约版本与新增字段（IM-E-12）**（可选型）：Where `ImageOptions` 或输出结构新增字段，the sc-parser shall 以 `image_contract_version` 常量标识（初始 `1`），新增字段必须可选且有默认值；删除或改义字段必须提升主版本并在本规格登记。
   a. 触发条件：后续任务扩展选项或输出。
   b. 系统行为：旧调用方不传新字段仍可编译运行；默认值写明。
   c. 可复核证据：`grep -rn "image_contract_version" crates/sc-parser/src` → 常量存在且为 `1`；规格 §6.2 字段表与实现一致。
   d. 验收落点：`IM-A-02`。

13. **工具链与 MSRV（IM-E-13）**（普遍型）：The sc-parser shall 使用 workspace 统一的 `edition = "2024"` 与 `rust-version`；新增依赖的 MSRV 不得高于仓库实测工具链 `1.89.0`。
   a. 触发条件：引入任何新依赖。
   b. 系统行为：依赖选型记录实测 MSRV；不满足即不引入。
   c. 可复核证据：`rustc --version` 输出；`cargo metadata` 中 `rust-version`；新依赖 MSRV 实测行。
   d. 验收落点：`IM-A-03`。

---

# 5. 核心能力

> 条款编号与类型分布见附录 A。本章规则均为**业务口径**，不含具体算法实现与库内 API 名称（`VisionPort` 除外，它是必须固定的对外契约）。

## 5.1 输入契约与预处理入口

### 5.1.1 业务规则

1. **输入是单张图片字节（IM-E-14）**（普遍型）：The sc-parser shall 只接受「一份完整图片字节 + 可选元数据 + 选项」作为输入；不得接受 URL、文件路径、目录、多图数组、HTML 内嵌图片集合；图片只能从**库层字节入口**进入（见 §2.3 已决 · IM-Q-09=A）。
   a. 触发条件：任何调用。
   b. 系统行为：`source_url` 与 `file_name` 仅作字符串提示；本组件不打开文件、不发起请求。
   c. 可复核证据：接口签名只含 `&[u8]`；`grep` 源码无路径打开/网络调用；传入 URL 作为字节时按格式嗅探失败。
   d. 验收落点：`IM-A-09`、`IM-A-12`。

2. **必填与空输入（IM-E-15）**（普遍型）：The sc-parser shall 要求 `image_bytes` 必填且非空；`meta` 与 `options` 缺省取默认值；0 字节必须返回 `image.empty_input`。
   a. 触发条件：空数组、0 字节文件。
   b. 系统行为：不解码、不调用端口；`stats.input_bytes=0`。
   c. 可复核证据：0 字节用例 `code == image.empty_input`、`blocks.is_empty()`、`vision_calls=0`。
   d. 验收落点：`IM-A-07`。

3. **选项越界即拒绝（IM-E-16）**（异常型）：If `options` 含未登记字段或取值越界（含 `alpha_mode=Preserve` 与 `output_format=Jpeg` 的组合冲突），then the sc-parser shall 返回 `image.invalid_option` 并给出字段名，不进入解码。
   a. 触发条件：越界值、类型错误、非法组合。
   b. 系统行为：字段名进入 `detail`（≤32 字符）；不返回部分结果。
   c. 可复核证据：逐字段越界用例（≥10 组）全部命中 `image.invalid_option`；`vision_calls=0`。
   d. 验收落点：`IM-A-07`。

4. **两种入口可独立使用（IM-E-17）**（普遍型）：The sc-parser shall 提供「仅预处理」与「预处理 + 取文」两个入口；仅预处理入口不依赖端口，不产生 `text`/`blocks`。
   a. 触发条件：上层只想先归一化、稍后再取文。
   b. 系统行为：`preprocess()` 返回 `NormalizedImage`；`extract()` 在其结果上调用端口并组装文档。
   c. 可复核证据：不注入端口时 `preprocess()` 成功；`extract()` 返回 `image.vision_unavailable`。
   d. 验收落点：`IM-A-09`。

**输入来源矩阵（对 `IM-E-14` 的展开，不新增条款）**

| 来源 | 本任务是否支持 | 进入通道 | 说明 |
| --- | --- | --- | --- |
| 截图字节（系统/浏览器截屏） | **支持** | 宿主/UI 截屏后把字节直接传给上层，再传入本组件 | 本组件不截屏、不感知窗口；字节内容按 §5.2 嗅探 |
| 用户上传的本地图片 | **支持** | 宿主/文件选择器读取文件字节后传入 | 本组件**不接收路径**、不打开文件；文件读取属宿主 |
| 剪贴板图片 | **间接支持** | 宿主读取剪贴板图片字节后传入，与本组件无直接关系 | 本组件不读剪贴板；只要字节形态合法即可处理（见 §2.3 已决 · IM-Q-10=A） |
| `sc-ingest` 本地 HTTP（`{url, html}`） | **不支持** | 不经此通道 | 图片**不**嵌入 HTML、不新增 `image` 字段；与 T-11 v0.3 的差异见下表 |
| 远程图片 URL | **不支持** | 无 | 本组件不下载；`source_url` 只是提示字符串（`IM-E-07`） |

**与 `sc-ingest` v0.3 契约的差异（若将来复用，必须另行修订 T-11）**

| 维度 | `sc-ingest` v0.3 | T-13 图片输入 | 差异处理 |
| --- | --- | --- | --- |
| 载荷形状 | JSON `{url, html}`，未知字段一律拒绝 | 单张图片二进制字节 + 元数据 | 不复用；二进制不能塞入 `html` 字符串字段 |
| 体积上限 | 5 MiB（5,242,880 B） | 20 MiB（默认） | 超 5 MiB 的截图/照片无法经 T-11 进入 |
| 内容类型 | 仅 `application/json` | `image/png`、`image/jpeg`、`image/webp`、`image/gif` | T-11 会以 415 拒绝 |
| 凭据与来源 | 一次性 token + Host/Origin 白名单 | 无 HTTP、无 token | 来源校验语义不可平移 |
| 失败码 | 封闭 20 个 `ingest.*` 码 | 封闭 15 个 `image.*` 码 | 不得混用（附录 C-6/C-12） |
| 时序 | 接收后由宿主取走载荷 | 同步 CPU 处理 | 若复用需新增「二进制载荷」阶段与限额 |

### 5.1.2 交互流程

```plantuml
@startuml
participant "上层调用方" as UP
participant "sc-parser" as P
participant "VisionPort（可选）" as VP

UP -> P : preprocess(image_bytes, meta, options)
P -> P : 校验字节/选项/格式/上限
P -> P : 解码 → EXIF 转正 → alpha 处理 → 缩放 → 编码
P --> UP : NormalizedImage
UP -> P : extract(normalized, options, port?)
alt 端口已注入
  P -> VP : extract(normalized, vision_meta)
  VP --> P : VisionText / VisionError
  P -> P : 文本分段 → blocks/text/metadata/stats
  P --> UP : Ok(ImageDocument)
else 端口未注入
  P --> UP : Err(image.vision_unavailable)
end
@enduml
```

### 5.1.3 异常场景

1. **上层把 URL 直接当图片**
   a. 触发条件：只传了 URL 字符串，未下载字节。
   b. 系统行为：按魔数嗅探失败，返回 `image.unsupported_format`；不发起任何请求。
   c. 用户感知：稳定失败码 + 「请由上层下载后传入字节」的边界说明。
2. **上层传了多图拼接字节**
   a. 触发条件：多张图片首尾相接。
   b. 系统行为：只识别首个图片并解码；尾部剩余字节记 `trailing_bytes` 告警，不拼接、不逐张返回。
   c. 用户感知：`warnings: trailing_bytes` + 首图结果。
3. **端口未注入就调用取文入口**
   a. 触发条件：`extract()` 的端口参数为 `None`。
   b. 系统行为：预处理仍完成并回填统计，然后返回 `image.vision_unavailable`；`text`/`blocks` 为空。
   c. 用户感知：可诊断失败码 + 由 `preprocess()` 取得的载荷可直接复用。

## 5.2 格式白名单与解码

### 5.2.1 业务规则

5. **格式白名单（IM-E-18）**（普遍型）：The sc-parser shall 只接受 PNG、JPEG、WebP、GIF 四类格式，按**字节魔数**判定，不以文件扩展名或 `declared_mime` 为准（见 §2.3 已决 · IM-Q-02=A）。
   a. 触发条件：任何输入。
   b. 系统行为：识别签名（PNG `89 50 4E 47`、JPEG `FF D8 FF`、GIF `GIF87a/GIF89a`、WebP `RIFF....WEBP`）；其他一律拒绝。
   c. 可复核证据：四类正例全部通过；BMP/TIFF/HEIC/AVIF/SVG/PDF 各 1 例全部返回 `image.unsupported_format`；`format` 统计等于嗅探结果。
   d. 验收落点：`IM-A-07`。

6. **未知格式与不支持格式（IM-E-19）**（异常型）：If 魔数不属于白名单，then the sc-parser shall 返回 `image.unsupported_format`，且 `detail` 只含 8 字节以内的十六进制前缀摘要与上限，不含完整字节；HEIC/AVIF 同此路径，不按其内容兜底（见 §2.3 已决 · IM-Q-15=A）。
   a. 触发条件：未知容器、加密/私有格式、文本文件。
   b. 系统行为：不做二次猜测（不按扩展名兜底、不按 MIME 兜底）；`vision_calls=0`。
   c. 可复核证据：`code == image.unsupported_format`；`detail` 长度 ≤ 32 字符。
   d. 验收落点：`IM-A-07`。

7. **元数据不一致只告警（IM-E-20）**（可选型）：Where `declared_mime` 或 `file_name` 的扩展名与魔数不一致，the sc-parser shall 以魔数为准解码，并置 `warnings: mime_mismatch`。
   a. 触发条件：`.png` 文件实际为 JPEG，或 `declared_mime=image/png` 而字节为 WebP。
   b. 系统行为：正常解码；告警只含「声明值 vs 嗅探值」的短标签，不含原文件名全文。
   c. 可复核证据：`mime_mismatch` 命中 1；结果与按真实格式解码逐字节一致。
   d. 验收落点：`IM-A-07`。

8. **解码失败（IM-E-21）**（异常型）：If 头部合法但解码失败（截断、CRC 错误、非法 Huffman 表、越界索引、损坏帧），then the sc-parser shall 返回 `image.decode_failed`，保留已完成的字节/声明尺寸统计，不返回部分像素或半张图。
   a. 触发条件：损坏 fixture（每格式至少 2 例）。
   b. 系统行为：中止解码、释放缓冲；`partial_output=false`。
   c. 可复核证据：全部损坏用例 `code == image.decode_failed`、`blocks.is_empty()`、`panic_count=0`。
   d. 验收落点：`IM-A-07`、`IM-A-08`。

### 5.2.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "格式规则表" as R

P -> P : 读首 16 字节
P -> R : 魔数 → 逻辑格式
alt 未命中
  P --> P : image.unsupported_format
else 命中
  P -> P : 解析头部（宽高/帧数/位深）
  P -> P : 上限判定（字节/像素）
  P -> P : 逐行解码（含 EXIF 段扫描）
  alt 解码失败或解压上限
    P --> P : image.decode_failed / image.too_large_pixels
  else 成功
    P --> P : 像素缓冲（RGBA8/灰度）
  end
end
@enduml
```

### 5.2.3 异常场景

1. **伪造扩展名**
   a. 触发条件：文本文件改名 `.png`。
   b. 系统行为：魔数不匹配 → `image.unsupported_format`，不做二次解码尝试。
   c. 用户感知：稳定失败码，无异常堆栈。
2. **JPEG 尾部混入其他数据**
   a. 触发条件：合法 JPEG + 随机尾部。
   b. 系统行为：解码首图成功，`trailing_bytes` 告警；不把尾部当第二张图。
   c. 用户感知：成功 + 告警。
3. **WebP 动画/多帧**
   a. 触发条件：动画 WebP。
   b. 系统行为：按 §5.3-3 只取首帧；`frame_count` 记录真实帧数（≤ 上限时）。
   c. 用户感知：成功 + `animated` 告警。

## 5.3 EXIF 方向、透明通道与动画帧

### 5.3.1 业务规则

9. **EXIF 方向 1..8 全支持（IM-E-22）**（普遍型）：The sc-parser shall 读取 JPEG 的 EXIF `Orientation` 标签（0x0112），按标准把像素转正后再计算长边与缩放；输出载荷不再携带方向信息。
   a. 触发条件：`exif_orientation=Apply`（默认）且输入为带 EXIF 的 JPEG。
   b. 系统行为：1=不变、2=水平翻转、3=旋转 180°、4=垂直翻转、5=主对角线转置、6=顺时针 90°、7=副对角线转置、8=逆时针 90°；**先转正后缩放**。
   c. 可复核证据：8 个方向 fixture 的四个角标记色块位置与金标一致；`out_width/out_height` 在 90°/270° 情形交换；`stats.exif_orientation_applied = 1..8`。
   d. 验收落点：`IM-A-05`。

10. **EXIF 无效值与忽略开关（IM-E-23）**（异常型）：If `Orientation` 缺失、为 0 或 > 8，then the sc-parser shall 视为 1（不转正）并置 `warnings: exif_orientation_invalid`；当 `exif_orientation=Ignore` 时不得读取/应用该标签。
   a. 触发条件：异常方向值、未注入 EXIF、显式 Ignore。
   b. 系统行为：不因异常 EXIF 失败；不修改、不回写 EXIF。
   c. 可复核证据：3 类异常值均成功且告警 1 次；`Ignore` 下同一 fixture 输出与「方向 1」一致。
   d. 验收落点：`IM-A-05`。

11. **透明通道处理（IM-E-24）**（普遍型）：The sc-parser shall 按 `alpha_mode` 处理 alpha：默认 `FlattenWhite` 把半透明/透明像素合成到白底并输出不透明 RGB；`Preserve` 保留 alpha 并强制输出 PNG；缩放必须在预乘 alpha 空间进行（见 §2.3 已决 · IM-Q-05=A）。
   a. 触发条件：PNG/GIF/WebP 含 alpha。
   b. 系统行为：合成公式 `out = src × a + 255 × (1 − a)`（逐通道，四舍五入）；预乘/反预乘不得导致透明区颜色泄漏。
   c. 可复核证据：全透明 fixture 在 `FlattenWhite` 下全白（`255,255,255`）；50% alpha 灰块输出 `(191,191,191)` ±1；`Preserve` 下 alpha 通道与金标一致（`alpha_sha256` 相同）。
   d. 验收落点：`IM-A-06`。

12. **动画只取首帧（IM-E-25）**（可选型）：Where 输入为动画 GIF 或动画 WebP，the sc-parser shall 只解码并输出首帧；`stats.frame_count` 记录容器声明帧数，`animated=true` 进入告警（见 §2.3 已决 · IM-Q-13=A）。
   a. 触发条件：动画容器。
   b. 系统行为：不合成后续帧、不播放、不返回多图；首帧画布尺寸即输出基准，未覆盖区域按透明处理后再合成白底。
   c. 可复核证据：动画 fixture 输出与「首帧单独导出」金标一致；`frame_count ≥ 2`、`animated=true`；`vision_calls=1`。
   d. 验收落点：`IM-A-06`。

### 5.3.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "EXIF 规则表" as E

P -> P : 解码得到像素
alt 存在 EXIF Orientation 且 Apply
  P -> E : 1..8 → 变换矩阵
  P -> P : 转正像素（宽高可能交换）
else 缺失/非法/Ignore
  P -> P : 保持原方向（非法值告警）
end
alt 含 alpha 且 alpha_mode=FlattenWhite
  P -> P : 预乘空间缩放 → 白底合成 → RGB8
else Preserve
  P -> P : 预乘空间缩放 → 反预乘 → RGBA8
end
alt 动画容器
  P -> P : 只保留首帧 + frame_count/animated 告警
end
P --> P : 进入缩放阶段（长边以转正后尺寸为准）
@enduml
```

### 5.3.3 异常场景

1. **方向 6 截图被当成横图**
   a. 触发条件：手机竖拍 JPEG（存储 4032×3024 + Orientation=6）。
   b. 系统行为：先转正为 3024×4032，再按长边 4032 缩放到 1600×1200。
   c. 用户感知：输出方向正确；`out_width/out_height` 与金标一致。
2. **透明 PNG 出现黑边**
   a. 触发条件：直接在非预乘空间双线性缩放。
   b. 系统行为：违反 `IM-E-24`，透明边缘像素出现暗边，金标色差超容差。
   c. 用户感知：`alpha_edge_delta > 2` 判失败。
3. **动画 GIF 只拿到第 2 帧**
   a. 触发条件：实现跳过首帧或按「最后一帧」输出。
   b. 系统行为：违反 `IM-E-25`，首帧金标比对失败。
   c. 用户感知：`first_frame_match=false`。

## 5.4 尺寸与缩放

### 5.4.1 业务规则

13. **不放大（IM-E-26）**（状态型）：While 转正后的 `long_edge ≤ max_long_edge`（默认 1600），the sc-parser shall 保持原始宽高，不放大、不插值、不补边。
   a. 触发条件：小图（如 800×600、1600×900）。
   b. 系统行为：跳过滤波缩放，仅做必要的编码；`scale_ratio = 1/1`。
   c. 可复核证据：`out_width == in_width && out_height == in_height`；像素摘要与输入解码结果一致（PNG 输出）。
   d. 验收落点：`IM-A-04`。

14. **等比缩放与取整（IM-E-27）**（普遍型）：The sc-parser shall 在 `long_edge > max_long_edge` 时等比缩放，使长边恰为 `max_long_edge`；短边按 `round_half_up(short_edge × max_long_edge / long_edge)` 计算，最小为 1，最大不超过 `max_long_edge`（见 §2.3 已决 · IM-Q-06=A）。
   a. 触发条件：长边超限。
   b. 系统行为：整数运算实现取整（避免浮点漂移）；宽高比误差 ≤ 1 像素；不裁切、不补边。
   c. 可复核证据：`4000×3000 → 1600×1200`；`4000×2999 → 1600×1200`；`3000×4000 → 1200×1600`；`1001×1000 → 1001×1000`（长边 ≤1600，不放大）；`1601×1600 → 1600×1599`；`5000×1 → 1600×1`（短边下限 1）。
   d. 验收落点：`IM-A-04`。

15. **缩放滤波与 alpha（IM-E-28）**（普遍型）：The sc-parser shall 使用面积平均（box/area）滤波缩放：每个目标像素等于其覆盖的源区域按面积加权平均；alpha 在预乘空间参与加权；结果按 half-up 取整到 8 位（见 §2.3 已决 · IM-Q-06=A）。
   a. 触发条件：需要缩放且含 alpha 或不含 alpha。
   b. 系统行为：不改变色相/不锐化/不加抖动；不引入依赖随机数的噪声。
   c. 可复核证据：4 角 8×8 块均色与金标色差 ≤ 2/255；全图平均色差 ≤ 1/255；不使用最近邻（最近邻会产生超容差锯齿）。
   d. 验收落点：`IM-A-04`。

16. **输出编码与体积上限（IM-E-29）**（可选型）：Where 需要输出载荷，the sc-parser shall 按 `output_format` 编码：默认 `Jpeg`（质量 85、RGB8、无 alpha）；`Png` 为无损（alpha_mode=Preserve 时强制 PNG）；编码后字节数不得超过 `max_output_bytes`（默认 8 MiB），超限返回 `image.payload_too_large`，不得静默降质、不得自动再缩（见 §2.3 已决 · IM-Q-04=A、IM-Q-14=A）。
   a. 触发条件：任一次成功预处理。
   b. 系统行为：JPEG 编码为确定性质量参数；PNG 不做有损量化；不自动二次降尺寸。
   c. 可复核证据：24 MP 照片经缩放后 `payload_bytes ≤ 8,388,608`；`output_format=Png` 时 10 次输出 `sha256` 单一；强制 PNG 的 alpha 用例 alpha 保留。
   d. 验收落点：`IM-A-04`、`IM-A-06`。

### 5.4.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P

P -> P : 转正后 width/height
P -> P : long_edge = max(w,h)
alt long_edge <= max_long_edge
  P -> P : 保持原尺寸（不放大）
else long_edge > max_long_edge
  P -> P : short' = round_half_up(short × target / long)
  P -> P : clamp(short', 1, target)
  P -> P : 面积平均缩放（alpha 预乘）
end
P -> P : 按 output_format 编码
P -> P : payload_bytes 上限判定
P --> P : NormalizedImage（宽高/格式/字节/比例）
@enduml
```

### 5.4.3 异常场景

1. **长边 1601 的边界**
   a. 触发条件：1601×800、1601×1600。
   b. 系统行为：1601×800 → 1600×800（短边 `round_half_up(800×1600/1601)=800`）；1601×1600 → 1600×1599（短边 `round_half_up(1600×1600/1601)=1599`）。
   c. 用户感知：尺寸与金标一致，不放大也不跳过。
2. **极扁图（5000×1）**
   a. 触发条件：长边超限但短边趋近于 0。
   b. 系统行为：短边下限 1，输出 1600×1，不 panic（不出现除零）。
   c. 用户感知：成功；`out_height=1`。
3. **输出超 8 MiB**
   a. 触发条件：细节极多的高熵 24 MP 图片缩放后 PNG。
   b. 系统行为：`image.payload_too_large`；不自动降质、不自动再缩。
   c. 用户感知：可诊断失败 + 建议 `output_format=Jpeg`。

## 5.5 资源上限与恶意输入

### 5.5.1 业务规则

17. **字节上限（IM-E-30）**（普遍型）：The sc-parser shall 在解码前校验 `image_bytes.len() ≤ max_input_bytes`（默认 20 MiB），超限返回 `image.too_large_bytes`，且不把输入复制成第二份等长缓冲。
   a. 触发条件：声明或实际字节超限。
   b. 系统行为：先判长度、再嗅探魔数；超限不解码、不调用端口。
   c. 可复核证据：上限恰好通过；上限 +1 返回 `image.too_large_bytes`；`vision_calls=0`。
   d. 验收落点：`IM-A-08`。

18. **像素上限与解码前判定（IM-E-31）**（普遍型）：The sc-parser shall 从头部读取声明宽高；若 `width × height > max_pixels`（默认 24,000,000），返回 `image.too_large_pixels`，**不得先解码再判**（见 §2.3 已决 · IM-Q-03=A）。
   a. 触发条件：超大截图、拼接长图、伪造头。
   b. 系统行为：仅读头部（PNG IHDR / JPEG SOF / GIF LSD / WebP VP8X），不读像素数据；`declared_pixels` 与 `declared_width/height` 进入统计。
   c. 可复核证据：声明 100000×100000 的 200 字节文件 → `image.too_large_pixels`，`peak_mem_mb < 32`，耗时 ≤ 10 ms。
   d. 验收落点：`IM-A-08`。

19. **解压炸弹中止（IM-E-32）**（异常型）：If 解码过程中实际输出超过「声明像素对应的扫描线总量」或超过解压缓冲上限（`8 MiB`），then the sc-parser shall 立即中止并返回 `image.too_large_pixels`（PNG/GIF）或 `image.decode_failed`（结构非法），不得 panic/OOM。
   a. 触发条件：PNG IDAT 膨胀、GIF 帧数据异常、WebP 分块异常。
   b. 系统行为：逐行解压，每行输出后校验累计上限；超限即停止并释放缓冲。
   c. 可复核证据：`decompression_bomb.png`（声明 1024×1024、IDAT 解压 > 8 MiB）→ 失败码命中、`peak_mem_mb ≤ 64`、`decode_aborted=true`。
   d. 验收落点：`IM-A-08`。

20. **帧数上限（IM-E-33）**（异常型）：If 动画容器声明帧数超过 `max_frames`（默认 1000，仅用于解析防护；输出仍只取首帧），then the sc-parser shall 返回 `image.too_many_frames`，不解析全部帧。
   a. 触发条件：恶意多帧文件。
   b. 系统行为：读容器头后立即拒绝；`frame_count` 进入统计。
   c. 可复核证据：`frame_count=1001` 的 GIF → `image.too_many_frames`；`vision_calls=0`。
   d. 验收落点：`IM-A-08`。

### 5.5.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P

P -> P : len(image_bytes) ≤ max_input_bytes ?
alt 超限
  P --> P : image.too_large_bytes
else 通过
  P -> P : 魔数嗅探 + 头部解析
  P -> P : w×h ≤ max_pixels ? 帧数 ≤ max_frames ?
  alt 超限
    P --> P : image.too_large_pixels / image.too_many_frames
  else 通过
    P -> P : 逐行解码（累计输出 ≤ 上限）
    alt 解压超限/结构异常
      P --> P : image.too_large_pixels / image.decode_failed
    else 成功
      P --> P : 像素缓冲
    end
  end
end
@enduml
```

### 5.5.3 异常场景

1. **PNG 声明 1×1 实际膨胀巨大**
   a. 触发条件：IHDR 声明 1×1，IDAT 解压出大量数据。
   b. 系统行为：按扫描线上限判定，多余数据不计入像素；超 8 MiB 中止 → `image.decode_failed`；不 OOM。
   c. 用户感知：稳定失败码。
2. **JPEG SOF 声明超大尺寸**
   a. 触发条件：SOF 中 65000×65000。
   b. 系统行为：像素上限前置判定 → `image.too_large_pixels`，不分配像素缓冲。
   c. 用户感知：耗时 ≤ 10 ms，内存峰值 < 32 MiB。
3. **GIF 帧数恶意膨胀**
   a. 触发条件：容器声明 100,000 帧。
   b. 系统行为：帧数上限 → `image.too_many_frames`。
   c. 用户感知：不做全量解析。

## 5.6 多模态取文端口

### 5.6.1 业务规则

21. **端口契约（IM-E-34）**（普遍型）：The sc-parser shall 以同步接口定义取文端口，输入为归一化载荷与提示元数据，输出为 `VisionText` 或封闭的 `VisionError`；接口不得把模型客户端、prompt、密钥、网络细节暴露给本组件（见 §2.3 已决 · IM-Q-11=A）。
   a. 触发条件：任何取文调用。
   b. 系统行为：逻辑契约为 `VisionPort::extract(image: &NormalizedImage, meta: &VisionMeta) -> Result<VisionText, VisionError>`；`VisionText = { text, title?, language?, confidence?, warnings }`；`VisionError` 取值 ⊆ `{ Unavailable, Rejected, Timeout, Failed }`（每项可带 ≤32 字符 detail）。
   c. 可复核证据：`grep` 源码中端口 trait 存在且方法签名与 §6.5 一致；实现方不在本 crate（`impl VisionPort for` 在 `crates/sc-parser/src` 命中 0）。
   d. 验收落点：`IM-A-09`。

22. **注入方式与无全局状态（IM-E-35）**（普遍型）：The sc-parser shall 通过参数接收端口引用，不持有全局单例、不做静态注册、不读环境变量选择实现；同一进程可并发使用不同端口实现（由调用方保证线程安全）。
   a. 触发条件：任何取文调用。
   b. 系统行为：端口生命周期由调用方管理；本组件不缓存端口返回结果。
   c. 可复核证据：`grep -rn "static .*VisionPort\|lazy_static\|OnceLock" crates/sc-parser/src` → 0；同一输入换两个桩实现得到不同文本。
   d. 验收落点：`IM-A-09`。

23. **未注入时的行为（IM-E-36）**（异常型）：If 取文入口的端口参数为 `None`，then the sc-parser shall 完成预处理后返回 `image.vision_unavailable`，`text`/`blocks` 为空，`stats.vision_used=false`；不得降级为本地 OCR（见 §2.3 已决 · IM-Q-11=A）。
   a. 触发条件：上层未配置模型能力。
   b. 系统行为：不猜测、不降级为 OCR、不返回空成功。
   c. 可复核证据：`code == image.vision_unavailable`、`blocks.is_empty()`、`preprocess_ok=true`。
   d. 验收落点：`IM-A-09`。

24. **端口错误映射封闭（IM-E-37）**（异常型）：If 端口返回 `VisionError`，then the sc-parser shall 把四类错误映射为固定失败码：`Unavailable → image.vision_unavailable`、`Rejected → image.vision_rejected`、`Timeout → image.vision_timeout`、`Failed → image.vision_failed`；不得把端口内部错误字符串透出。
   a. 触发条件：四类端口错误。
   b. 系统行为：错误码封闭；detail 只保留 ≤32 字符的短原因；不重试。
   c. 可复核证据：4 组桩实现逐项命中对应码；响应/结果中不含端口实现名与堆栈。
   d. 验收落点：`IM-A-09`、`IM-A-11`。

25. **端口返回文本的校验（IM-E-38）**（异常型）：If 端口返回的 `text` 为空或仅空白，then the sc-parser shall 返回 `image.vision_empty`；若清洗后字符数超过 `max_output_chars`（默认 2,000,000），返回 `image.text_too_long`，不得截断后伪装成功。
   a. 触发条件：空文本、超长文本。
   b. 系统行为：清洗口径为「CRLF/CR → LF、去 NUL、去首尾空白」；超限不返回半成品（与 T-09 `SC3-E-59` 一致）。
   c. 可复核证据：空文本桩 → `image.vision_empty`；2,000,001 字符桩 → `image.text_too_long`；`partial_output=false`。
   d. 验收落点：`IM-A-10`。

26. **不重试、不超时、不持有时钟（IM-E-39）**（普遍型）：The sc-parser shall 只调用端口一次，不实现重试/退避/超时计时/取消；重试与超时由上层（`sc-agent`/`sc-gateway`）负责。
   a. 触发条件：端口返回错误或耗时较长。
   b. 系统行为：调用次数恒为 1；不做第二次调用；不读时钟。
   c. 可复核证据：桩实现计数 `vision_calls=1`（错误场景亦然）；源码无计时/重试关键字。
   d. 验收落点：`IM-A-09`。

### 5.6.2 交互流程

```plantuml
@startuml
participant "上层调用方" as UP
participant "sc-parser" as P
participant "VisionPort 桩/实现" as VP

UP -> P : extract(normalized, options, Some(&vp))
P -> P : text 清洗前置检查（max_output_chars）
P -> VP : extract(&normalized, &vision_meta)
VP --> P : Ok(VisionText) / Err(VisionError)
alt Ok 且 text 非空
  P -> P : 换行归一 → 空行分段 → Paragraph 块
  P -> P : 组装 metadata / confidence / stats
  P --> UP : Ok(ImageDocument)
else Err 或 text 空/超长
  P --> UP : Err(image.vision_*/vision_empty/text_too_long)
end
note right of P : 只调用 1 次；不重试；不读时钟
@enduml
```

### 5.6.3 异常场景

1. **端口实现偷偷联网**
   a. 触发条件：上层注入的实现访问模型网关。
   b. 系统行为：不违反本 crate 的零外访条款（网络发生在 crate 外），但 `sc-parser` 源码与依赖树仍必须无网络客户端；该实现的合规性由 `sc-gateway`/`sc-agent` 规格约束。
   c. 用户感知：本 crate 依赖树命中 0；报告中注明「网络能力在注入实现侧，不在本 crate」。
2. **端口 panic**
   a. 触发条件：桩实现故意 panic。
   b. 系统行为：本组件不捕获跨 crate panic（Rust 语义）；契约要求端口实现不得 panic；测试只验证契约文档与「本 crate 不含 panic 捕获式包装」。
   c. 用户感知：报告中登记为契约责任，不写成「已防护」。
3. **端口返回超长文本**
   a. 触发条件：3,000,000 字符。
   b. 系统行为：`image.text_too_long`；不写半成品、不截断返回。
   c. 用户感知：可诊断失败 + 上限值。

## 5.7 结果衔接与失败码映射

### 5.7.1 业务规则

27. **结果类型与转换（IM-E-40）**（普遍型）：The sc-parser shall 以 `ImageOutcome = Ok(ImageDocument) | Err(ImageFailure)` 表达结果，并提供 `ImageDocument → ParseDocument` 的无损转换（字段同名同义）；不修改 T-09 的 `ParseOutcome`/`ParseFailure` 定义。
   a. 触发条件：上层需要复用 T-09 的消费路径。
   b. 系统行为：转换逐字段复制；`blocks`/`text`/`metadata`/`confidence`/`warnings`/`stats` 一一映射（图片专用统计进入 `stats.extra` 或并列结构，实现期二选一并登记）。
   c. 可复核证据：转换前后 `blocks.len()`、`text`、`title`、`confidence` 相等（4/4）；`ParseOutcome` 源码未改动（sha256 与基线一致）。
   d. 验收落点：`IM-A-10`。

28. **块映射不新增类型（IM-E-41）**（普遍型）：The sc-parser shall 只输出 T-09 的七类块（`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow`）；取文文本按「连续非空行成段、空行分段」映射为 `Paragraph`，不得新增 `Image`/`Figure`/`Caption` 等第 8 类块。
   a. 触发条件：取文成功。
   b. 系统行为：段内保留软换行；段间一个 `\n` 渲染；单段 ≤ 1,048,576 字符；不识别 Markdown 语法、不重建标题层级。
   c. 可复核证据：`unknown_block_kinds=0`；`block_count` 等于空行分段数；`text` 等于块序列渲染结果。
   d. 验收落点：`IM-A-10`。

29. **元数据兜底链（IM-E-42）**（事件型）：When 取文成功而端口未给出标题，the sc-parser shall 依次使用「`file_name` 去扩展名并 trim」作为 `title`；两者皆空则返回 `image.title_missing`；`byline` 恒为 `None`，`published_at` 恒为 `None`，`language` 取端口值或 `und`。
   a. 触发条件：端口 `title=None`。
   b. 系统行为：不读文件系统 mtime、不读时钟、不从 URL 猜日期、不伪造作者。
   c. 可复核证据：3 组用例（端口有标题 / 仅文件名 / 两者皆空）分别得到端口标题、文件名、`image.title_missing`；`published_at_is_none=true`。
   d. 验收落点：`IM-A-10`。

30. **置信度映射（IM-E-43）**（可选型）：Where 端口未返回 `confidence`，the sc-parser shall 把 `confidence` 置为 `100` 并置 `warnings: confidence_absent`；端口返回值必须 ≤ 100，越界按 `image.vision_failed` 处理（见 §2.3 已决 · IM-Q-07=A）。
   a. 触发条件：端口 `confidence=None` 或 > 100。
   b. 系统行为：`confidence` 始终 ∈ [0,100]；不使用随机数；不因阈值再判失败（图片取文不套用 `min_confidence`）。
   c. 可复核证据：缺省用例 `confidence=100` + 告警 1；`confidence=101` → `image.vision_failed`。
   d. 验收落点：`IM-A-10`。

31. **失败码封闭（IM-E-44）**（普遍型）：The sc-parser shall 只使用 `image.*` 命名空间的失败码：`image.empty_input`、`image.unsupported_format`、`image.decode_failed`、`image.too_large_bytes`、`image.too_large_pixels`、`image.too_many_frames`、`image.payload_too_large`、`image.text_too_long`、`image.title_missing`、`image.vision_unavailable`、`image.vision_rejected`、`image.vision_timeout`、`image.vision_failed`、`image.vision_empty`、`image.invalid_option`；不得新增未登记码，不得把端口/解码库内部错误直接透出（独立 `image.*` + `ImageOutcome`，见 §2.3 已决 · IM-Q-08=A）。
   a. 触发条件：任何失败。
   b. 系统行为：枚举变体数 = 15；失败时 `blocks`/`text` 为空（不返回半成品）。
   c. 可复核证据：`image.*` 变体计数 = 15；全部用例失败码 ⊆ 集合（`unknown_code=0`）；`partial_on_fail=0`。
   d. 验收落点：`IM-A-11`。

32. **HTTP 与业务码映射（未生效声明）（IM-E-45）**（可选型）：Where 未来把图片接入某个 HTTP 入口，the 调用方 shall 按外部映射表换算；本任务**不产生 HTTP 响应**，且不得复用 `ingest.*` 拒绝码。
   a. 触发条件：未来 T-11 契约扩展（需另行修订）。
   b. 系统行为：建议映射（仅登记，未生效）：`unsupported_format → 415`、`too_large_bytes/too_large_pixels/payload_too_large → 413`、`decode_failed/vision_* → 422`、`vision_unavailable → 503`、`invalid_option → 400`。
   c. 可复核证据：本任务源码中无 HTTP 状态常量、无 `ingest.*` 字符串；`sc_ingest/spec.md` §7.3 未改动。
   d. 验收落点：`IM-A-11`。

### 5.7.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "上层(sc-tools / sc-cli)" as UP

P -> P : 取文文本清洗 + 分段
P -> P : 组装 ImageDocument（七类块子集）
alt 存在输入错误/端口错误
  P --> UP : ImageFailure（image.* 码，blocks/text 为空）
else 成功
  P --> UP : ImageDocument
  UP -> P : into_parse_document()
  P --> UP : ParseDocument（字段无损转换）
end
note right of UP : 落库/去重/取文重试均由上层负责
@enduml
```

### 5.7.3 异常场景

1. **失败却返回正文**
   a. 触发条件：端口超时但实现仍把部分文本塞进 `blocks`。
   b. 系统行为：违反 `IM-E-44`，判失败。
   c. 用户感知：`partial_on_fail>0`。
2. **新增第 8 类块**
   a. 触发条件：为图片标题新增 `Caption` 块。
   b. 系统行为：违反 `IM-E-41`，块类型封闭断言失败。
   c. 用户感知：`unknown_block_kinds=1`。
3. **标题缺失被静默填成 "image"**
   a. 触发条件：实现用固定字符串兜底。
   b. 系统行为：违反 `IM-E-42`，判失败。
   c. 用户感知：`title_fallback_ok=false`。

## 5.8 依赖治理与门禁边界

### 5.8.1 业务规则

33. **依赖必须精确版本并登记（IM-E-46）**（普遍型）：The sc-parser shall 以精确版本（`=X.Y.Z`）声明图片解码/编码依赖，并把每条直接与传递依赖登记到 `scripts/scverify/contracts.py` 的 `EXTERNAL_DEPENDENCY_WHITELIST`（`owner_task="T-13"`），保证 `cargo metadata` 与白名单双向差集为空；workspace 内依赖方向遵循 `workspace_skeleton/design.md` D2（`sc-parser` 只依赖 `sc-core`，不得依赖 `sc-agent`/`sc-tools`，端口注入不得引入反向依赖）；依赖取得方式已定为**用户联网拉取** `image`（见 §2.3 已决 · IM-Q-01=A）；**未拉取时 `cargo build --offline` 编译期阻断**（事实缺口见 `IM-G-01`）。
   a. 触发条件：引入任何外部图片依赖。
   b. 系统行为：先实测依赖树与许可证 → 再登记；不得「先加依赖后补账」。
   c. 可复核证据：`python3 -B scripts/verify_deps.py` → `unlisted=0 stale=0`；`cargo deny --offline check` 退出 0；`owner_task="T-13"` 条数 = 实测外部包数。
   d. 验收落点：`IM-A-03`。

34. **features 最小化（IM-E-47）**（普遍型）：The sc-parser shall 关闭图片依赖的默认 features，只启用 PNG、JPEG、WebP、GIF 四类解码与 JPEG/PNG 编码所需能力；不得启用 AVIF/HEIC/RAW（及其 C 绑定/汇编）、不得启用 `rayon`/多线程解码（见 §2.3 已决 · IM-Q-01=A、IM-Q-15=A）。
   a. 触发条件：`Cargo.toml` 依赖声明。
   b. 系统行为：`default-features = false` + 显式 feature 列表；传递依赖树不得出现 `rav1e`/`ravif`/`nasm`/`libde265`/`libheif`/`rayon`。
   c. 可复核证据：`cargo tree -p sc-parser` 中上述包名命中 0；`cargo metadata` 的 features 列表与规格一致。
   d. 验收落点：`IM-A-03`。

35. **门禁兼容的 fixture 落盘（IM-E-48）**（普遍型）：The sc-parser shall 把图片 fixture 以 `fixtures/images/**` + `.bin` 后缀落盘（内容为真实 PNG/JPEG/WebP/GIF 字节），金标为 `.json`；不得新增图片扩展名到既有夹具层后缀集合，不得修改 `scripts/scverify/contracts.py` 的 L6 规则。
   a. 触发条件：新增 fixture。
   b. 系统行为：逻辑格式由金标 JSON 的 `logical_format` 与字节魔数双重记录；文件名使用 `img_<case>.bin`。
   c. 可复核证据：`python3 -B scripts/check_repo_hygiene.py` → `violations=0`；`grep -c '^| IM-E-'` 与附录 A 一致；`fixtures/images` 下无 `.png/.jpg/.jpeg/.webp/.gif` 扩展名文件。
   d. 验收落点：`IM-A-15`。

36. **隔离既有基线（IM-E-49）**（普遍型）：The sc-parser shall 不改写、不删除 T-09/T-10 的既有用例与 fixture；T-13 用例使用独立前缀（`im_`），计数可单独统计。
   a. 触发条件：实现阶段写测试。
   b. 系统行为：新增文件优先；确需修改既有文件时只允许「模块声明层面」的挂接，并逐处登记。
   c. 可复核证据：`cargo test -p sc-parser -- --list` 中 T-09 的 115 基线与 T-10 的 `sc4_` 计数不减；`grep -c 'im_'` 得到 T-13 登记数 N。
   d. 验收落点：`IM-A-02`。

### 5.8.2 交互流程

```plantuml
@startuml
participant "实现者" as DEV
participant "cargo" as C
participant "verify_deps / hygiene" as V
participant "白名单" as W

DEV -> C : Cargo.toml 精确版本 + 最小 features
C --> DEV : cargo metadata / tree（离线可解析）
DEV -> W : 登记每条外部依赖（owner_task=T-13）
DEV -> V : python3 -B scripts/verify_deps.py
V -> C : 读取实测依赖集合
V --> DEV : unlisted=0 stale=0
DEV -> V : python3 -B scripts/check_repo_hygiene.py
V --> DEV : violations=0
@enduml
```

### 5.8.3 异常场景

1. **依赖未登记**
   a. 触发条件：`Cargo.toml` 新增 `image` 但未改白名单。
   b. 系统行为：`check_external_deps` 输出 `unlisted>0`，门禁红。
   c. 用户感知：未登记包名清单。
2. **白名单预留条目**
   a. 触发条件：登记了实际未出现的包。
   b. 系统行为：`stale>0`，门禁红。
   c. 用户感知：`stale` 条目列表。
3. **用 `.png` 落盘 fixture**
   a. 触发条件：为直观而使用图片扩展名。
   b. 系统行为：`check_file_whitelist` 判 L6 不允许 `.png`，门禁红。
   c. 用户感知：违规文件路径 + L6 依据（`IM-E-48`）。

---

# 6. 数据约束

> 本章只定义**逻辑约束**（语义、取值范围、格式、字段间关联、必填性），不定义内存布局、编码器实现与库内类型。

## 6.1 图片请求（ImageRequest）

1. **image_bytes**：必填；0..=20,971,520 字节（默认上限）；0 字节 → `image.empty_input`；不做前置转码、不做 base64 解码。
2. **meta**：可选；字段见 §6.3；缺省全 `None`。
3. **options**：可选；缺省用 §6.2 默认值；未登记字段或越界 → `image.invalid_option`。
4. **vision_port**：可选；仅取文入口需要；缺省 `None` → `image.vision_unavailable`。
5. **幂等性**：同一请求重复执行结果一致（`IM-E-04`）；本组件不缓存、不记忆调用历史。

## 6.2 图片选项（ImageOptions）

| 字段 | 默认值 | 允许范围 | 越界行为 | 说明 |
| --- | --- | --- | --- | --- |
| `max_input_bytes` | 20,971,520（20 MiB） | `1..=67,108,864` | `image.invalid_option` | 仅约束本组件输入，不改变 T-11 的 5 MiB |
| `max_pixels` | 24,000,000 | `1..=100,000,000` | `image.invalid_option` | 声明宽高乘积上限（解码前判定） |
| `max_long_edge` | 1600 | `64..=8192` | `image.invalid_option` | 不放大 |
| `max_frames` | 1000 | `1..=10,000` | `image.invalid_option` | 仅解析防护；输出仍只取首帧 |
| `max_output_chars` | 2,000,000 | `1..=10,000,000` | `image.invalid_option` | 取文文本上限 |
| `max_output_bytes` | 8,388,608（8 MiB） | `1..=33,554,432` | `image.invalid_option` | 归一化载荷体积上限 |
| `output_format` | `Jpeg` | `Jpeg` / `Png` | `image.invalid_option` | `Jpeg` 质量固定 85，RGB8 |
| `alpha_mode` | `FlattenWhite` | `FlattenWhite` / `Preserve` | `image.invalid_option` | `Preserve` 强制 `Png`；与 `Jpeg` 组合冲突 |
| `exif_orientation` | `Apply` | `Apply` / `Ignore` | `image.invalid_option` | `Ignore` 时不读方向标签 |
| `max_warnings` | 200 | `0..=1000` | `image.invalid_option` | 超限置 `truncated=true` |

> `max_pixels` 与内存预算的关系：`IM-E-06` 的峰值上限按 `4 × 声明像素 + 2 × 输入字节 + 8 MiB` 计算；默认值下上限约 144 MiB。

## 6.3 图片元数据（ImageMetadata / VisionMeta）

1. **file_name**：可选；1..=255 字符；用于标题兜底；不得含路径分隔符（`/`、`\`）；超长或含分隔符时按「不可用」处理并置 `warnings: file_name_invalid`。
2. **source_url**：可选；0..=2,048 字符；**仅**作为端口提示与统计；不解析、不请求；含控制字符时置`warnings: url_invalid` 并置空。
3. **declared_mime**：可选；0..=128 字符；仅用于一致性告警（`mime_mismatch`），不参与格式判定。
4. **locale_hint**：可选；BCP-47 子集（与 `SC3` §6.2-4 同口径）；仅作为端口提示；不参与语言判定。
5. **字段关联**：`file_name` 与 `source_url` 至少一个为 `None` 时仍可正常处理；两者皆无且端口无标题 → `image.title_missing`（仅取文路径）。

## 6.4 归一化载荷（NormalizedImage）

> 本对象只持有**编码后字节**与元信息，不持有像素缓冲；像素数是派生值，不落字段（IM-U-02=A）。

1. **bytes**：必填；1..=`max_output_bytes`；内容必须是 `output_format` 对应的完整图片字节。
2. **format**：必填；`Jpeg` 或 `Png`（与 `bytes` 一致）。
3. **width / height**：必填；1..=8192；`max(width,height) ≤ max_long_edge`；均不等于 0。
4. **source_format**：必填；嗅探得到的原始格式（`Png`/`Jpeg`/`WebP`/`Gif`）。
5. **scale_numerator / scale_denominator**：必填；正整数；等于「输出尺寸 / 转正后输入尺寸」的约分结果；不放大时 `1/1`。
6. **pixel_count()**：**派生方法，不是字段**；由 `width × height` 实时计算，值 ≤ `max_pixels`；不得新增 `pixels`/`pixel_count` 冗余存储字段。
7. **alpha_present**：必填；布尔；`Preserve` 且源含 alpha 时为 `true`，否则 `false`。
8. **frame_count**：必填；1..=`max_frames`；静态图为 1。
9. **exif_orientation_applied**：必填；0..=8；`0` 表示未应用（无标签/忽略/非法）。

## 6.5 取文结果（VisionText / VisionError）

1. **text**：必填；清洗后 1..=`max_output_chars` 字符；不得全为空白；不得含 NUL；必须为 UTF-8。
2. **title**：可选；1..=500 字符；去除首尾空白后非空；不得含路径分隔符。
3. **language**：可选；BCP-47 子集；缺失时由本组件置 `und`。
4. **confidence**：可选；0..=100 整数；> 100 视为契约违规。
5. **warnings**：可选；0..=200 条；每条含 `code`（登记枚举）与 `detail`（≤32 字符 + `…`）。
6. **VisionError**：必填；取值 ⊆ `{ Unavailable, Rejected, Timeout, Failed }`；`detail` 可选且 ≤32 字符；不得包含模型名、端点、密钥、堆栈。
7. **副作用声明**：端口实现可以联网、可以调用模型、可以消耗积分；这些副作用**不属于**本组件，且不得把其错误字符串原样透出。

## 6.6 图片文档与结果（ImageDocument / ImageOutcome / ImageFailure）

1. **ImageOutcome**：必填且互斥；`Ok(ImageDocument)` 或 `Err(ImageFailure)`；不得同时携带成功与失败信息。
2. **ImageDocument.blocks**：必填；≥1 块（成功且取文时）；类型 ⊆ T-09 七类；映射口径见 `IM-E-41`。
3. **ImageDocument.text**：必填；≥1 字符；等于块序列按「块间 `\n`、块内保留软换行」渲染的结果。
4. **ImageDocument.metadata**：必填；字段与 T-09 `Metadata` 一致（`title`/`byline`/`published_at`/`language`）；`byline`/`published_at` 恒为 `None`。
5. **ImageDocument.confidence**：必填；0..=100；缺省 100 + `confidence_absent` 告警（`IM-E-43`）。
6. **ImageDocument.warnings**：可选；0..=`max_warnings`；超限置 `truncated=true`。
7. **ImageDocument.stats**：必填；字段见 §6.7；每项可由输入与输出复算。
8. **ImageFailure.code**：必填；15 码之一（`IM-E-44`）。
9. **ImageFailure.detail**：可选；≤200 字符；不得含图片字节、base64 片段、文件路径、取文全文。
10. **ImageFailure.stats**：可选；失败时尽量提供 `input_bytes`、`declared_width/height`、`declared_pixels`、`source_format`、`decode_aborted`。

## 6.7 图片统计（ImageStats）

1. **input_bytes**：必填；等于 `image_bytes.len()`。
2. **source_format**：必填；嗅探值（四类之一）或 `Unknown`（失败时）。
3. **declared_width / declared_height**：必填；0 表示不可读。
4. **declared_pixels**：必填；`declared_width × declared_height`（饱和运算，不得溢出）。
5. **out_width / out_height**：必填；成功时 1..=8192；失败时为 0。
6. **out_pixels**：必填；成功时 `out_width × out_height`。
7. **scale_numerator / scale_denominator**：必填；成功时与 §6.4-5 一致；失败时为 `0/1`。
8. **frame_count**：必填；≥1（静态图 1）。
9. **animated**：必填；布尔。
10. **exif_orientation_applied**：必填；0..=8。
11. **alpha_present**：必填；布尔。
12. **payload_bytes**：必填；归一化载荷字节数；失败时为 0。
13. **vision_used**：必填；布尔；未注入或仅预处理时为 `false`。
14. **block_count**：必填；等于 `blocks.len()`。
15. **text_chars**：必填；等于 `text.chars().count()`。
16. **decode_aborted**：必填；布尔；解压/像素上限中止时为 `true`。
17. **truncated**：必填；告警被聚合/截断时为 `true`。

> 时间字段（耗时、时间戳）**不属于** `stats`；耗时只能由测试外部计时（`IM-E-03`）。

## 6.8 明确未定义项（不得自行编造）

1. **HEIC/AVIF/RAW/BMP/TIFF**：不支持；按 `image.unsupported_format` 返回；不得按其他格式兜底（IM-Q-15=A，§2.3）。
2. **PNG 16-bit**：默认下降为 8-bit（取高字节）；未定义是否保留 16-bit 精度。
3. **PNG 交错（Adam7）**：未定义实现口径；默认支持或明确拒绝，必须在实现期登记；不得静默产出错误像素。
4. **ICC 色彩管理**：未定义；默认不应用 ICC 转换，像素按 sRGB 处理。
5. **EXIF 其他标签**（拍摄时间、GPS、设备）：不读取、不输出、不写入。
6. **动图全部帧的取文**：明确不做（只取首帧）。
7. **多图输入（多文件/多帧）合并为一份文档**：明确不做。
8. **端口实现的重试/超时/积分**：明确不属于本组件。
9. **图片落库、`content_hash`、去重、`Source` 构造**：明确不属于本组件。
10. **HTTP 入口与 `ingest.*` 码**：明确不属于本任务（`IM-E-45`）。

---

# 7. 验收口径

> 本节为**验收口径**，不新增 EARS 条款。`IM-A-01…IM-A-16` 为通过判据；严格按「命令 + 退出码 + 计数」取证。**本轮（只写规格）仅 `IM-A-01`、`IM-A-02`、`IM-A-03` 的静态部分可判**；其余为实现阶段判据，不得写成「已验证」。

## 7.1 验收清单

| # | 命令（草案） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| `IM-A-01` | `grep -cE '^\| IM-E-' docs/specs/sc_image/spec.md` | 条款数 = **49**；类型分布 = **普遍型 29 / 异常型 10 / 状态型 3 / 事件型 1 / 可选型 6** | 计数行 `ears=49 ubiquitous=29 unwanted=10 state=3 event=1 optional=6` |
| `IM-A-02` | 隔离核对：前序 spec/design/report 的 sha256；镜像 `cmp`；`IM-E-12` 常量检索 | 前序文件 sha256 与落盘前一致；镜像逐字节一致；`image_contract_version=1` | sha256 清单 + `mirror=cmp-identical` |
| `IM-A-03` | `cargo tree -p sc-parser`；`cargo metadata --format-version 1`；`python3 -B scripts/verify_deps.py`；`cargo deny --offline check` | 裁决前：依赖树无图片解码库、`third_party` 与基线一致；裁决后：出现且仅出现白名单登记包；`unlisted=0 stale=0`；deny 退出 0 | `deps=<n> external=<n> whitelisted=<n> unlisted=0 stale=0` |
| `IM-A-04` | `cargo test -p sc-parser im_scale_` | 不放大 4/4（含 `1001×1000 → 1001×1000`）；缩放尺寸 6/6（含 `1601×1600 → 1600×1599`、极扁图）；比例误差 ≤1 像素；输出体积 ≤8 MiB | `cases=<n> ok=true` + 尺寸表 |
| `IM-A-05` | `cargo test -p sc-parser im_exif_` | 8 个方向全部通过；无效值 3/3 告警；`Ignore` 与方向 1 一致 | `orientations=8/8 invalid=3/3 ignore_ok=true` |
| `IM-A-06` | `cargo test -p sc-parser im_alpha_`；`cargo test -p sc-parser im_anim_` | 全透明 → 全白；50% alpha 灰块 ±1；`Preserve` 的 alpha 摘要一致；动画只取首帧 | `alpha_cases=<n> first_frame_match=true` |
| `IM-A-07` | `cargo test -p sc-parser im_format_` | 四类正例 4/4；不支持格式 ≥6 例全部 `image.unsupported_format`；损坏 ≥8 例 `image.decode_failed`；空输入 1/1；选项越界 ≥10 组 | `pos=4 neg=6 corrupt=8 option=10` |
| `IM-A-08` | `cargo test -p sc-parser im_limit_` | 字节上限 ±1 字节；声明 100000×100000 ≤10 ms；解压炸弹 `peak_mem_mb ≤ 64`；帧数 1001 拒绝；1,000 次变异 `panic_count=0 abort_count=0 oom=false` | 五行计数 |
| `IM-A-09` | `cargo test -p sc-parser im_vision_` | 桩计数 `vision_calls=1`；四类端口错误映射 4/4；未注入 `image.vision_unavailable`；不持有全局单例 | `calls=1 mapped=4/4 unavailable_ok=true` |
| `IM-A-10` | `cargo test -p sc-parser im_link_` | 七类块子集；空行分段数 = `block_count`；标题兜底 3/3；`confidence` 缺省 100 + 告警；`into_parse_document` 字段 4/4 相等 | `blocks_ok=true title=3/3 convert=4/4` |
| `IM-A-11` | `cargo test -p sc-parser im_code_` | `image.*` 变体 = 15；`unknown_code=0`；`partial_on_fail=0`；无 `ingest.*` 字符串；无 HTTP 状态常量 | `codes=15 unknown=0 partial=0` |
| `IM-A-12` | 分项 `grep`：网络/文件写/时钟/环境变量/日志泄漏/base64 | 各项 `hits=0` | 六行 `hits=0` |
| `IM-A-13` | `cargo test -p sc-parser --release im_perf_ -- --ignored --nocapture` | 三个 p95 ≤ 预算；`peak_mem_mb ≤ 144`（24 MP） | 实测/target/budget/verdict 四列 |
| `IM-A-14` | fixture 清单 + `REVIEW.md` | 输入 ≥24 个 `.bin`；金标 ≥24 个 `.json`；EXIF 8 方向齐全；`REVIEW.md` `fix=0` 且 24 行签署 | `fixtures=24 expected=24 review_fix=0` |
| `IM-A-15` | `cargo fmt --all -- --check && cargo clippy -p sc-parser --all-targets -- -D warnings && python3 -B scripts/check_repo_hygiene.py && python3 -B scripts/verify_deps.py` | 全部退出 0；`violations=0`；`unlisted=0 stale=0` | `SUMMARY passed=9 failed=0` + `violations=0` |
| `IM-A-16` | `cargo test -p sc-parser im_determinism_` | `sha256` 单一；`out_width/out_height` 恒等；`determinism_runs=100` | `sha256=<hex> runs=100` |

## 7.2 fixture 与金标要求

**落盘约束（硬）**

1. 路径固定为 `fixtures/images/input/`（输入）与 `fixtures/images/expected/`（金标）、`fixtures/images/REVIEW.md`（人工签署）。
2. 输入文件一律 `.bin` 后缀（内容为真实图片字节），金标与说明一律 `.json`/`.md`；**不得**出现 `.png/.jpg/.jpeg/.webp/.gif` 扩展名（`IM-E-48`）。
3. 来源只允许「仓库内自建/合成」或「用户提供并授权」；不得在测试中联网抓图；报告中必须写「合成 fixture，非真实站点/设备抓取」。
4. 每个 fixture ≤ 20 MiB；`REVIEW.md` 必须逐行记录 `case | reviewer | date | verdict(ok|fix) | notes`，`fix` 计数为 0 才可判定通过。

**最小 fixture 集（≥24 个输入）**

| # | 用例（文件名前缀） | 必含特征 | 金标要点 |
| --- | --- | --- | --- |
| 1–2 | `img_png_rgb_*` / `img_png_rgba_*` | 8-bit RGB、RGBA；非方形 | 解码像素摘要、输出尺寸 |
| 3–4 | `img_png_palette_*` / `img_png_interlace_*`（若支持交错） | 调色板 + tRNS、Adam7 | `alpha` 行为、`interlace_supported` |
| 5 | `img_png_16bit_*` | 16-bit 通道 | 下降为 8-bit 的口径 |
| 6–8 | `img_jpeg_base_*` / `img_jpeg_progressive_*` / `img_jpeg_gray_*` | 基线、渐进、灰度 | 解码摘要、尺寸 |
| 9–16 | `img_exif_o1_*` … `img_exif_o8_*` | 四角色块 + Orientation 1..8 | 四角颜色位置、交换宽高 |
| 17–18 | `img_exif_invalid_*` / `img_exif_ignore_*` | 0/9/缺失；Ignore 开关 | 不转正 + 告警；Ignore 等价方向 1 |
| 19–20 | `img_webp_lossy_*` / `img_webp_lossless_*` | 有损/无损 | 尺寸 + 色差容差 |
| 21–23 | `img_gif_static_*` / `img_gif_alpha_*` / `img_gif_anim_*` | 静态、透明、动画（≥3 帧） | 首帧一致、`frame_count`、`animated` |
| 24–26 | `img_bad_truncated_*` / `img_bad_crc_*` / `img_bomb_*` | 截断/CRC/解压炸弹 | 对应失败码、内存上限 |
| 27+ | `img_limit_*` / `img_unsupported_*` / `im_scale_1601x1600` | 9999×9999 声明、BMP/HEIC 魔数、`1601×1600` 缩放边界 | 失败码 + 耗时上限；`1601×1600 → 1600×1599`（IM-U-01=A） |

**金标字段（每个 `.json`）**

1. `logical_format`：`png`/`jpeg`/`webp`/`gif`；`sha256`：输入字节摘要。
2. `declared_width` / `declared_height` / `declared_pixels`。
3. `expected_out_width` / `expected_out_height` / `scale`（分子/分母）。
4. `orientation_expected`（0..8）与 `corner_checks`（四个角的期望主色，容差 ±2）。
5. `alpha_expected`（`none`/`flattened_white`/`preserved`）与 `alpha_sha256`（仅 Preserve）。
6. `frame_count` / `animated`。
7. `decode_pixel_sha256`（缩放前解码结果；PNG 口径；用于证明解码正确）。
8. `vision_text_sha256`（使用**确定性桩**返回固定文本；不调模型）。
9. `failure_code`（负例必填；正例为 `null`）。

**金标生成与签署**

1. `decode_pixel_sha256` 由参考实现产出后人工核对写入；**禁止**由被测实现自动生成（自证无效）。
2. 缩放结果的像素级判据只允许「尺寸精确 + 四角块均色 ±2 + 全图平均色 ±1」；不得逐字节比对（滤波实现差异）。
3. 金标一旦签署，实现期不得为了变绿而修改金标；确需修改须在 `REVIEW.md` 记录理由与复核人。

## 7.3 通过定义

1. **实现阶段必过**：`IM-A-02…IM-A-16` 全部通过（`IM-A-14` 的签署必须完成）；缺一即 T-13 不得判「完成」。
2. **本轮判据**：只判 `IM-A-01`（条款计数与类型分布）、`IM-A-02`（隔离与镜像）与 `IM-A-03` 的**静态部分**；其余标「未开始」。
3. **不得提前标完成**：本规格**不修改** `docs/todo.md`；T-13 状态由实现阶段回填。
4. **命令等价口径**：本机缺 `just`/`cargo-nextest`/`cargo-deny` 时，允许直接调用等价 `cargo …` / `python3 -B …`，但必须在报告中注明「本地等价调用」，不得写成「经 just 验证」。
5. **计数真实性**：报告中每个数字必须能由命令原文复核；条款数由附录 A 行数复核。
6. **裁决已闭环（替代 v0.1 的兜底条款）**：`IM-Q-01…IM-Q-15` 已全部裁决为 A（§2.3），实现一律按 A 定稿口径编写；报告中不得再出现「默认口径」或「推荐项」的表述。`IM-G-*` 缺口仍须逐条登记（尤其 `IM-G-01` 的联网拉取前置条件）。

---

# 附录 A EARS 条款索引（唯一计数口径：49 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| IM-E-01 | 普遍型 | 预处理时延四项预算 | §4.1 | IM-A-13 |
| IM-E-02 | 异常型 | 超预算如实登记并判未通过 | §4.1 | IM-A-13 |
| IM-E-03 | 普遍型 | 组件内不读时钟 | §4.1 | IM-A-12 |
| IM-E-04 | 状态型 | 同输入同端口输出逐字节一致 | §4.2 | IM-A-16 |
| IM-E-05 | 普遍型 | 错误路径不 panic | §4.2 | IM-A-08 |
| IM-E-06 | 状态型 | 上限内不 OOM 且内存预算 | §4.2 | IM-A-13 |
| IM-E-07 | 普遍型 | 零外访 | §4.3 | IM-A-12 |
| IM-E-08 | 普遍型 | 零文件写 | §4.3 | IM-A-12 |
| IM-E-09 | 普遍型 | 日志与错误最小暴露 | §4.3 | IM-A-12 |
| IM-E-10 | 普遍型 | 规则集中登记 | §4.4 | IM-A-11 |
| IM-E-11 | 普遍型 | 公共 API 契约文档 | §4.4 | IM-A-15 |
| IM-E-12 | 可选型 | 契约版本与新增字段兼容 | §4.5 | IM-A-02 |
| IM-E-13 | 普遍型 | edition/MSRV 与工具链一致 | §4.5 | IM-A-03 |
| IM-E-14 | 普遍型 | 只接单张图片字节 | §5.1 | IM-A-09/IM-A-12 |
| IM-E-15 | 普遍型 | 必填与空输入 | §5.1 | IM-A-07 |
| IM-E-16 | 异常型 | 选项越界即拒绝 | §5.1 | IM-A-07 |
| IM-E-17 | 普遍型 | 预处理与取文入口可独立使用 | §5.1 | IM-A-09 |
| IM-E-18 | 普遍型 | 四类格式白名单按魔数判定 | §5.2 | IM-A-07 |
| IM-E-19 | 异常型 | 未知格式返回 unsupported_format | §5.2 | IM-A-07 |
| IM-E-20 | 可选型 | MIME/扩展名不一致只告警 | §5.2 | IM-A-07 |
| IM-E-21 | 异常型 | 解码失败返回 decode_failed | §5.2 | IM-A-07/IM-A-08 |
| IM-E-22 | 普遍型 | EXIF Orientation 1..8 转正 | §5.3 | IM-A-05 |
| IM-E-23 | 异常型 | 非法方向值与 Ignore 开关 | §5.3 | IM-A-05 |
| IM-E-24 | 普遍型 | alpha 预乘缩放与白底合成 | §5.3 | IM-A-06 |
| IM-E-25 | 可选型 | 动画只取首帧 | §5.3 | IM-A-06 |
| IM-E-26 | 状态型 | 长边 ≤1600 不放大 | §5.4 | IM-A-04 |
| IM-E-27 | 普遍型 | 等比缩放与 half-up 取整 | §5.4 | IM-A-04 |
| IM-E-28 | 普遍型 | 面积平均滤波与 8 位取整 | §5.4 | IM-A-04 |
| IM-E-29 | 可选型 | 输出编码与载荷体积上限 | §5.4 | IM-A-04/IM-A-06 |
| IM-E-30 | 普遍型 | 输入字节上限 | §5.5 | IM-A-08 |
| IM-E-31 | 普遍型 | 像素上限且解码前判定 | §5.5 | IM-A-08 |
| IM-E-32 | 异常型 | 解压炸弹中止 | §5.5 | IM-A-08 |
| IM-E-33 | 异常型 | 帧数上限 | §5.5 | IM-A-08 |
| IM-E-34 | 普遍型 | VisionPort 接口契约 | §5.6 | IM-A-09 |
| IM-E-35 | 普遍型 | 端口注入方式与无全局状态 | §5.6 | IM-A-09 |
| IM-E-36 | 异常型 | 未注入时 vision_unavailable | §5.6 | IM-A-09 |
| IM-E-37 | 异常型 | 端口错误映射封闭 | §5.6 | IM-A-09/IM-A-11 |
| IM-E-38 | 异常型 | 端口文本空/超长处理 | §5.6 | IM-A-10 |
| IM-E-39 | 普遍型 | 不重试不超时不持时钟 | §5.6 | IM-A-09 |
| IM-E-40 | 普遍型 | ImageOutcome 与 ParseDocument 转换 | §5.7 | IM-A-10 |
| IM-E-41 | 普遍型 | 块映射不新增第七类之外类型 | §5.7 | IM-A-10 |
| IM-E-42 | 事件型 | 元数据兜底链 | §5.7 | IM-A-10 |
| IM-E-43 | 可选型 | confidence 缺省与越界 | §5.7 | IM-A-10 |
| IM-E-44 | 普遍型 | image.* 失败码封闭且无半成品 | §5.7 | IM-A-11 |
| IM-E-45 | 可选型 | HTTP/业务码映射未生效声明 | §5.7 | IM-A-11 |
| IM-E-46 | 普遍型 | 依赖精确版本与白名单双向差集 | §5.8 | IM-A-03 |
| IM-E-47 | 普遍型 | features 最小化（禁 AVIF/rayon） | §5.8 | IM-A-03 |
| IM-E-48 | 普遍型 | fixture 以 .bin 落盘、不改 L6 | §5.8 | IM-A-15 |
| IM-E-49 | 普遍型 | 隔离 T-09/T-10 基线、独立前缀 im_ | §5.8 | IM-A-02 |

**类型分布（合计 49）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 29 | IM-E-01, 03, 05, 07, 08, 09, 10, 11, 13, 14, 15, 17, 18, 22, 24, 27, 28, 30, 31, 34, 35, 39, 40, 41, 44, 46, 47, 48, 49 |
| 异常型（If） | 10 | IM-E-02, 16, 19, 21, 23, 32, 33, 36, 37, 38 |
| 状态型（While） | 3 | IM-E-04, 06, 26 |
| 事件型（When） | 1 | IM-E-42 |
| 可选型（Where） | 6 | IM-E-12, 20, 25, 29, 43, 45 |

> 计数校验：29 + 10 + 3 + 1 + 6 = 49，与附录 A 的 49 行一一对应。

---

# 附录 B 用户裁决记录（IM-Q-01…15 已全部裁决，定稿 v0.2）

> 本表由 v0.1 的问题表转为**裁决记录**。v0.1 的选项列原样保留用于回溯；「裁决（最终）」列是唯一定稿口径，15 条统一为 A，与 §2.3 一一对应。实现与验收不得再按「推荐/默认口径」解读。

| 编号 | 问题 | v0.1 选项（回溯） | 裁决（最终） | 影响 |
| --- | --- | --- | --- | --- |
| IM-Q-01 | 图片解码/编码依赖如何取得？本轮离线实测：`image`、`png`、`jpeg-decoder`、`gif`、`zune-jpeg`、`image-webp`、`lodepng`、`exif` **均不在本机 registry 索引与缓存**（附录 F）。 | **A** 联网拉取 `image`（精确版本）并登记白名单；**B** 纯手写 PNG/GIF 解码 + 手写 EXIF + 暂不支持 JPEG/WebP；**C** 缩减格式白名单至 PNG/GIF | **A（已裁决）**：功能覆盖最全、许可证可进 allow；代价：首次需联网 | 决定 `IM-E-46/47` 与格式白名单 `IM-Q-02`；**未拉取时编译期阻断（IM-G-01）** |
| IM-Q-02 | 格式白名单范围？ | **A** PNG/JPEG/WebP/GIF（首帧）；**B** 仅 PNG/JPEG；**C** 在 A 上再加 HEIC/AVIF/BMP/TIFF | **A（已裁决）**：覆盖截图与照片主流格式；B 丢 WebP，C 引入重依赖 | `IM-E-18/19`、fixture 集 |
| IM-Q-03 | 像素上限默认值？ | **A** 24 MP（6000×4000）；**B** 32 MP（8000×4000）；**C** 48 MP（手机高像素原图） | **A（已裁决）**：覆盖 12MP 照片与 4K 截图；内存预算 144 MiB 可达 | `IM-E-06/31`、IM-A-13 预算 |
| IM-Q-04 | 归一化载荷默认格式？ | **A** 默认 JPEG q85（体积可控，白底）+ 可选 PNG；**B** 统一 PNG（无损但照片膨胀）；**C** 跟随输入格式 | **A（已裁决）**：8 MiB 载荷上限在 24 MP 下更易满足 | `IM-E-29/24` |
| IM-Q-05 | 透明通道默认策略？ | **A** 默认白底合成 + 可选保留 alpha；**B** 始终保留 alpha（强制 PNG）；**C** 始终黑底 | **A（已裁决）**：多模态对透明背景不稳定；B 体积大 | `IM-E-24`、IM-A-06 |
| IM-Q-06 | 缩放滤波与取整？ | **A** 面积平均 + half-up；**B** 双线性；**C** 最近邻 | **A（已裁决）**：缩小场景质量稳定、可复核 | `IM-E-27/28`、金标容差 |
| IM-Q-07 | 端口未给 confidence 时的默认值？ | **A** 100 + `confidence_absent` 告警；**B** 30（等于 T-09 阈值）；**C** 不转换，要求端口必填 | **A（已裁决）**：取文成功即视为可信；不误判失败 | `IM-E-43` |
| IM-Q-08 | 失败码如何组织？ | **A** 独立 `image.*` + `ImageOutcome`；**B** 扩展 T-09 `FailureCode`；**C** 复用 `parse.*` 码 | **A（已裁决）**：不改 T-09 封闭集合与 9 变体口径 | `IM-E-40/44`、附录 C-2 |
| IM-Q-09 | 图片从哪个通道进入？ | **A** 仅库层字节（上层取图）；**B** 扩展 `sc-ingest` 载荷增加 `image` 字段；**C** 新开本地 HTTP 端点 | **A（已裁决）**：不改 T-11 v0.3 契约；B/C 需新 token/限额/来源校验 | `IM-E-14/45`、附录 C-6 |
| IM-Q-10 | 截图/剪贴板捕获归属？ | **A** 不在 T-13（宿主/UI 采集后传字节）；**B** T-13 内读剪贴板；**C** T-13 内做系统截屏 | **A（已裁决）**：平台绑定与权限属 L5，违反五层语言边界 | `IM-E-14`、§1.4-5 |
| IM-Q-11 | 是否在本任务内实现本地 OCR？ | **A** 不做，取文只经端口；**B** 引入 Tesseract（系统库 + 语言包）；**C** 引入纯 Rust OCR（如 `ocrs`，含权重） | **A（已裁决）**：B/C 违背零外网/零写盘/零权重，且离线不可得 | `IM-E-34/36`、§1.4-1/4 |
| IM-Q-12 | 是否在 T-13 内做 PDF 扫描页栅格化？ | **A** 不做（另立任务）；**B** 引入 PDF 渲染库栅格化后走本组件 | **A（已裁决）**：渲染库为重依赖，且 T-10 明确不栅格化 | `IM-E-14`、`SC4-E-16` 消费链路缺口 IM-G-10 |
| IM-Q-13 | 动画容器如何处理？ | **A** 只取首帧；**B** 全帧取文并拼接；**C** 直接拒绝动画 | **A（已裁决）**：单载荷单文本，成本可控 | `IM-E-25` |
| IM-Q-14 | 载荷超体积上限时？ | **A** 失败 `image.payload_too_large`；**B** 自动降质重编码；**C** 自动再缩小 | **A（已裁决）**：不静默改变视觉信息，可诊断 | `IM-E-29` |
| IM-Q-15 | HEIC/AVIF 是否支持？ | **A** 不支持并给明确失败码；**B** 引入解码器 | **A（已裁决）**：需要 C 绑定/汇编依赖，离线不可得；iPhone 截图多为 PNG | `IM-E-18/19`、IM-G-08 |

---

# 附录 C 与既有规格的冲突/张力登记（不自行裁决）

| # | 主题 | 冲突双方 | 本规格处理 | 状态 |
| --- | --- | --- | --- | --- |
| C-1 | 是否调用模型 | `workspace_skeleton/spec.md` §5.1.1 表「`sc-parser` 不调用模型」 ↔ T-13 名称含「多模态取文」 | 用 `VisionPort` 注入：本 crate 只定义契约、不实现、不持有客户端 | 已按边界收口；若实现内嵌模型即违规 |
| C-2 | 失败码封闭 | `sc_parser/spec.md` `SC3-E-58`「8 码封闭」+ `report.md`「`FailureCode` 9 变体」 ↔ 图片需要新码 | 独立 `image.*` 15 码 + `ImageOutcome`，不改 T-09 枚举 | 已收口（IM-Q-08=A，§2.3） |
| C-3 | 块类型封闭 | `sc_parser/spec.md` §6.3「七类块」 ↔ 图片标题/图注可能需要新块 | 只映射 `Paragraph`，不新增第 8 类 | 已收口（IM-E-41） |
| C-4 | 零网络边界 | `SC3-E-66`/`SC3-E-09`「零网络」 ↔ 端口实现可能联网 | 网络只发生在 crate 外的注入实现；本 crate 源码与依赖树仍为 0 | 已收口；报告须注明 |
| C-5 | 日志截断 | `SC3-E-05`「内容截断 32 字符」 ↔ 取文正文可能很长 | 截断只约束 `detail`/告警；正文进 `blocks` 受 `max_output_chars` 约束 | 已收口（IM-E-09/38） |
| C-6 | 本地接收契约 | `sc_ingest/spec.md` §1.4-8「不做图片载荷」+ §7.1 `{url,html}` 5 MiB ↔ 图片 20 MiB | 图片**不**经 `sc-ingest`；不新增 `ingest.*` 码 | 已收口（IM-Q-09=A，§2.3） |
| C-7 | 扩展载荷 | `sc_extension/spec.md` `EX-Q-05`（`data:` URI 裁剪为空）↔ 页面内嵌图片 | 页面图片不从扩展通道取；T-13 输入是独立图片字节 | 已收口（§1.4-5） |
| C-8 | 用例隔离 | `sc_parser_docs/spec.md` `SC4-E-40/41` 要求不改 T-09 用例、T-10 用 `sc4_` 前缀 | T-13 用独立 `im_` 前缀，新增为主 | 已收口（IM-E-49） |
| C-9 | 新增依赖需先问 | `workspace_skeleton/spec.md` §5.2.1-7「重量级依赖须先问」 ↔ 引入 `image` | 已裁决：联网拉取 `image`（精确版本）并按 `IM-E-46` 双向登记白名单；未拉取前不得写 `Cargo.toml` | 已裁决（IM-Q-01=A，§2.3）；事实缺口 IM-G-01 保留 |
| C-10 | MSRV 口径 | `workspace_skeleton/spec.md` §4.5-1「MSRV 1.85」 ↔ 仓库实测 `rust-version=1.89` | 按实测 1.89 记录；不改上游 | 缺口保留（IM-G-05） |
| C-11 | 回归锚点 | `development.md` RT-02（图片载荷）属 T-34；RT-03 要求「扫描件走多模态」 ↔ T-13 无专属 RT | 只以 `im_` 用例自证；端到端由 T-14/T-34/RT-03 负责 | 缺口保留（IM-G-03） |
| C-12 | HTTP 拒绝码封闭 | `sc_ingest/spec.md` §7.3「20 个拒绝码封闭」 ↔ 图片错误码 | 本任务不产生 HTTP 响应；不新增 `ingest.*` | 已收口（IM-E-45） |
| C-13 | 夹具后缀白名单 | `scripts/scverify/contracts.py` L6 允许后缀不含图片扩展名（`owner_task="T-09"`）↔ 图片 fixture | fixture 用 `.bin` 承载；不改 L6 与 contracts.py | 已收口（IM-E-48）；缺口 IM-G-02 |
| C-14 | 语言分层 | `workspace_skeleton/spec.md` §5.5.1-7「L1 源码仅 `.rs`」↔ 图片二进制资源 | 图片只作为 `fixtures/**` 测试夹具（L6），不进业务源码 | 已收口 |

---

# 附录 D 不在本任务范围（明确划出）

1. **截图捕获**：系统截屏、浏览器截屏、窗口截取、滚动长截图合成（宿主/UI，T-01/T-24）。
2. **剪贴板与拖拽取图**：读取剪贴板图片、文件拖拽（宿主/UI；见 §2.3 已决 · IM-Q-10=A）。
3. **本地 OCR 与模型权重**：Tesseract/ONNX/任何 OCR 引擎与权重（见 §2.3 已决 · IM-Q-11=A）。
4. **模型调用实现**：prompt 构造、网关调用、重试、超时、积分记账、流式聚合（`sc-gateway`/`sc-agent`）。
5. **PDF/多页文档**：PDF 页面栅格化、扫描件 PDF 的取文编排（见 §2.3 已决 · IM-Q-12=A；T-10 只返回 `needs_ocr`）。
6. **视频与文档缩略图**：视频抽帧、PDF 封面、Office 文档预览图。
7. **HEIC/AVIF/RAW/BMP/TIFF/MathML 图片**：不做（见 §2.3 已决 · IM-Q-15=A、§6.8）。
8. **图片落库与去重**：`content_hash` 计算、重复判定、`Source`/`Kp` 构造（T-08/T-17）。
9. **HTTP 入口与 T-11 契约扩展**：不改 `sc-ingest` 的 `{url,html}`、5 MiB、token 语义（C-6）。
10. **UI/交互**：缩略图展示、预览、进度、错误提示文案（T-24）。
11. **图片编辑**：裁剪、旋转持久化、滤镜、EXIF 写回、多尺寸导出。
12. **实现与设计**：本任务不产出 `design.md`、`tasks.md`、任何 `.rs` 代码。

---

# 附录 E 缺口登记（如实列出，不做修饰）

| 编号 | 缺口 | 事实 | 影响 |
| --- | --- | --- | --- |
| **IM-G-01** | 图片解码依赖离线不可得 | 实测：`cargo add image/png/jpeg-decoder/gif/zune-jpeg/image-webp/lodepng/exif --offline` 全部返回「could not be found in registry index」；`~/.cargo/registry/cache` 无相关 `.crate`；索引缓存无对应分层目录 | **IM-Q-01=A 需用户联网拉取** `image` 并登记白名单；**未拉取时编译期阻断**（`cargo build --offline` 失败）。本缺口是事实记录，不因裁决消失 |
| **IM-G-02** | 夹具层后缀不含图片 | `scripts/scverify/contracts.py` L6 `allowed_source_suffixes` = `.html/.json/.md/.bin/.txt/.pdf/.docx/.doc` | 图片 fixture 必须用 `.bin`；`.png` 等会触发 `check_file_whitelist` 失败 |
| **IM-G-03** | 无 T-13 专属回归编号 | `development.md` RT-02 属 T-34（图片载荷落库）；RT-03 属 T-10（扫描件信号） | T-13 只能以 `im_` 用例 + fixture 金标自证，端到端需 T-14/T-34 |
| **IM-G-04** | 失败码与 T-09 口径并列 | T-09 为 8 解析码 + `InvalidOption`；T-13 新增 15 个 `image.*` | 上层需做 `ImageFailure → 业务错误` 映射；两套码不得混用（C-2） |
| **IM-G-05** | MSRV 口径不一致 | 顶层 §4.5-1 写 1.85；仓库实测 `rust-version=1.89`、toolchain 1.89.0 | 依赖选型以 1.89 为准；上游未改 |
| **IM-G-06** | 无时间/文件属性元数据 | 组件不读文件系统与时钟 | `published_at` 恒 `None`；截图无法自动带拍摄时间 |
| **IM-G-07** | 真实样本缺失 | 首版 fixture 为合成/自建；真实相机/截图需用户提供并授权 | 无法声称「实测真实设备截图」 |
| **IM-G-08** | HEIC/AVIF/RAW 不支持 | 需 C 绑定/汇编/权重，离线不可得 | iPhone 高像素/HEIC 原图需上层先转码（IM-Q-15=A，§2.3） |
| **IM-G-09** | PNG 16-bit/交错/ICC 未定 | §6.8 已列未定义项 | 实现期必须逐项登记口径，不得静默错误解码 |
| **IM-G-10** | `needs_ocr` 消费链路未定义 | T-10 只返回信号；谁栅格化、谁调端口未定 | 扫描件 PDF 端到端取文仍不成立；IM-Q-12=A 已定「本任务不承载」，消费链路另立（§2.3） |
| **IM-G-11** | 无 HTTP 映射落地 | T-13 不产生 HTTP 响应；图片不经 T-11 | `IM-E-45` 的映射仅为登记，未生效 |
| **IM-G-12** | 夹具层归属标注沿用 T-09 | L6 `owner_task="T-09"` | 仅影响越界提示文案，不影响门禁判定 |

---

# 附录 F 编写期实测留痕（本轮真实执行）

## F.1 离线依赖可获取性（命令与输出原文）

```text
$ cd /tmp/im_probe && cargo add image --offline
error: the crate `image` could not be found in registry index.

$ for c in png jpeg-decoder gif zune-jpeg image-webp lodepng exif; do cargo add "$c" --offline --dry-run; done
--- png
error: the crate `png` could not be found in registry index.
--- jpeg-decoder
error: the crate `jpeg-decoder` could not be found in registry index.
--- gif
error: the crate `gif` could not be found in registry index.
--- zune-jpeg
error: the crate `zune-jpeg` could not be found in registry index.
--- image-webp
error: the crate `image-webp` could not be found in registry index.
--- lodepng
error: the crate `lodepng` could not be found in registry index.
--- exif
error: the crate `exif` could not be found in registry index.
```

补充事实：

1. `~/.cargo/registry/cache/index.crates.io-*/` 中与图片相关的 `.crate` 仅见 `webpki-roots-1.0.0.crate`（与本任务无关）；无 `image-*`/`png-*`/`jpeg-*`/`gif-*`/`zune-*`。
2. `~/.cargo/registry/index/index.crates.io-*/.cache/` 下无 `im/`、`pn/`、`jpe` 等分层目录。
3. `Cargo.lock` 中无 `image`/`png`/`jpeg-decoder`/`gif`/`zune-jpeg` 条目；现有 PNG 相关能力只有 `flate2 1.1.1`（`owner_task="T-10"`，direct，`MIT OR Apache-2.0`），可用于 zlib inflate 级别的自研 PNG。

## F.2 依赖候选与许可证判定（逐条）

> 版本列仅为「候选主版本」，补丁版本必须在联网后由 `Cargo.lock` 实测填写；**本轮未取得任何包的索引元数据**，下列许可证为各 crate 公开声明的**待核验**记录，不得写成「已核验」。

| crate | 用途 | 候选版本 | 声明许可证 | 能否进 `deny.toml` allow | 备注 |
| --- | --- | --- | --- | --- | --- |
| `image` | 统一解码/编码 | 0.25.x（联网后锁定） | MIT OR Apache-2.0 | **能**（MIT、Apache-2.0 均在 allow） | 必须 `default-features=false`；精确版本待联网实测（IM-Q-01=A） |
| `png` | PNG 解码 | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | 传递依赖 |
| `jpeg-decoder` | JPEG 解码 | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | 渐进式支持 |
| `zune-jpeg` | JPEG 解码（备选后端） | 随 `image` 锁定 | MIT OR Apache-2.0 OR Zlib | **能**（Zlib 在 allow） | 与 `jpeg-decoder` 二选一，按 `image` 版本实际依赖 |
| `zune-core` | `zune-jpeg` 基础 | 随 `image` 锁定 | MIT OR Apache-2.0 OR Zlib | **能** | 传递依赖 |
| `image-webp` | WebP 解码 | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | 动画首帧能力需核验 |
| `gif` | GIF 解码 | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | 首帧与帧数读取 |
| `weezl` | LZW（GIF/PNG 共用） | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | 传递依赖 |
| `byteorder-lite` | 字节序读取 | 随 `image` 锁定 | Unlicense OR MIT | **能**（OR 中 MIT 满足） | 白名单已有同类 `memchr`（Unlicense OR MIT） |
| `num-traits` / `half` | 数值/半精度 | 随 `image` 锁定 | MIT OR Apache-2.0 | **能** | AVIF 路径才会用到 `half`；禁用 avif 后可能不入树 |
| `moxcms`（若 0.25 引入） | 色彩管理 | 随 `image` 锁定 | 待核验（Apache-2.0/BSD 候选） | **待核验** | 若为 BSD-2/BSD-3 则在 allow 内；其他许可证必须走 `licenses.exceptions` |
| `kamadak-exif` | EXIF 解析（可选） | 0.6.x（联网后锁定） | BSD-2-Clause | **能**（BSD-2-Clause 在 allow） | **不推荐**：只需 Orientation 一个标签，手写 TIFF IFD 成本更低 |
| `ravif`/`rav1e` | AVIF 编码/解码 | — | 多种（含 BSD/ISC） | 不启用 | `image` 的 avif feature 会拉入，必须关闭 |
| `rayon` | 并行解码 | — | MIT OR Apache-2.0 | 不启用 | 关闭默认 features；单线程更可控 |

## F.3 纯 Rust 手写解码成本评估（IM-Q-01 的 B 方案，仅存档，未采纳；定稿为 A）

| 子能力 | 必须覆盖 | 估算规模 | 估算工期 | 主要风险 | 结论 |
| --- | --- | --- | --- | --- | --- |
| PNG 解码 | IHDR/PLTE/tRNS/IDAT/IEND、5 种滤波、8/16-bit、调色板、Adam7（可选） | ~500–700 行（复用 `flate2` inflate） | 2–3 人日 | 16-bit 降位、交错、CRC、边界 | 可行 |
| PNG 编码 | RGB8/RGBA8、无滤波或固定 Sub | ~150–250 行 | 0.5 人日 | 输出体积/确定性 | 可行 |
| JPEG 解码（基线） | SOI/SOF/DHT/DQT/SOS、Huffman、反量化、IDCT、YCbCr→RGB、4:2:0/4:2:2 | ~1,200–1,800 行 | 5–7 人日 | IDCT 精度、色度上采样、EXIF APP1 跳过 | 高成本 |
| JPEG 渐进式 | 多 scan、谱选择、逐次逼近 | +800–1,200 行 | +3–4 人日 | 系数缓冲与内存 | 高风险 |
| JPEG 编码 | 基线、固定量化表、4:2:0 | ~600–900 行 | 2–3 人日 | 质量/体积平衡 | 可接受但非必要 |
| WebP 解码 | VP8 关键帧（有损）、VP8L（无损）、动画容器 | ~2,500–4,000 行 | 10–15 人日 | 布尔解码器/环路滤波 | **不建议** |
| GIF 解码 | LZW、GCE、透明、首帧、帧数 | ~300–450 行 | 1–2 人日 | 帧数与画布偏移 | 可行 |
| EXIF Orientation | TIFF IFD0、0x0112、大/小端 | ~150–250 行 | 0.5–1 人日 | 损坏 IFD 的越界读取 | 可行（推荐即使引入 `image` 也自写） |

合计：仅 PNG/GIF/EXIF/JPEG 基线 ≈ 2,900–4,700 行、约 11–17 人日，且 JPEG 渐进式与 WebP 风险高；与 `image` 引入相比不具成本优势。

## F.4 门禁与夹具实测

1. `scripts/scverify/contracts.py` 的 L6（测试夹具）允许后缀：`.html`、`.json`、`.md`、`.bin`、`.txt`、`.pdf`、`.docx`、`.doc`；`owner_task="T-09"`。→ 图片 fixture 必须用 `.bin`（IM-G-02）。
2. `SKELETON_PHASE_CRATES = EXPECTED_MEMBER_NAMES − {sc-core, sc-ingest}`：`sc-parser` **不在**骨架限制集合内（T-09 已移出），T-13 无需改动该集合。
3. `FORBIDDEN_ARTIFACT_PATTERNS` 含 `.js/.ts/.tsx/.css/.swift/.kt/.sh`；图片 fixture 用 `.bin` 不触发。
4. `deny.toml` 的 `[licenses].allow` = `MIT`、`Apache-2.0`、`Apache-2.0 WITH LLVM-exception`、`BSD-2-Clause`、`BSD-3-Clause`、`ISC`、`Unicode-3.0`、`Zlib`；`MPL-2.0` 仅对 4 个既有包例外。
