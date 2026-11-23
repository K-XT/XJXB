# 需求规格 · sc-parser 文档格式解析切片（T-10）

> 版本：v0.1 ｜ 2026-11-22 ｜ 状态：**待用户确认** ｜ EARS 条款：**45 条**（`SC4-E-01…SC4-E-45`，连续编号；类型分布见附录 A）
> 特性锚点：**F2**（内容提纯与解析）；承接 T-09 的 HTML 正文抽取，扩展 PDF / DOCX / Markdown 三种文档格式；对应 `docs/todo.md` 第 60 行的 **T-10**，crate 仍为 `sc-parser`
> 回归锚点：**RT-03**（双栏论文 PDF、扫描件 PDF、DOCX、MD；原文口径见 `docs/development.md` 第 172 行）
> 关联：`docs/architecture.md` §2 A6（`sc-parser` 负责 PDF/DOCX/MD 解析，**不调用模型**）· `docs/development.md` §1.2、§2、§3.1、§4.1–§4.5、§7（RT-03）· `docs/user-guide.md` §3.3（本地文件导入）· `docs/todo.md` 第 60 行
> 上游规格：`docs/specs/sc_parser/spec.md`（T-09，`SC3-E-01…71` / `SC3-A1…A16`）· `docs/specs/sc_parser/design.md`（T-09，`D-05…D-19` / `U-01…U-11`）· `docs/specs/workspace_skeleton/spec.md`（T-06）

> **隔离声明（硬约束）**
> 1. 本规格使用**独立编号空间**：EARS `SC4-E-01…SC4-E-45`、验收项 `SC4-A-01…SC4-A-12`、开放问题 `SC4-Q-01…SC4-Q-13`、缺口 `SC4-G-01…SC4-G-08`。**不复用、不改写、不重编号** T-09 的 `SC3-E-*` / `SC3-A*` / `Q-*` / `C-*` / `G-*`，也不改写 T-06/T-07/T-08 的任何编号。
> 2. 本规格**不得修改** `docs/specs/sc_parser/**`、`.codeartsdoer/specs/sc_parser/**`、`docs/todo.md`、`docs/development.md`、`docs/architecture.md`、`docs/user-guide.md`。发现冲突只在本规格登记，不回写上游。
> 3. 本规格**只描述“做什么”**，不写 `design.md`、不写 `tasks.md`、不创建或修改任何 `.rs` / `Cargo.toml` / `Cargo.lock`、不运行 `cargo` / 测试。实现归第二阶段。
> 4. 本规格**不假设**已有 T-10 代码、已有 PDF/DOCX/MD 解析库、已有 `fixtures/docs/`。当前 `fixtures/` 下只有 `web/`，`fixtures/docs/` **不存在**（0 文件）。
> 5. 本规格**不默认引入任何第三方 crate**。解析库是否引入、选哪个、版本、许可证、MSRV、传递依赖，统一列为 `SC4-Q-13`，**第二阶段实测裁决**；裁决前不得写入 `Cargo.toml`。

> **起始状态（2026-11-22 只读核对）**
> - T-10 **没有任何规格文档**；`docs/specs/` 下只有 `workspace_skeleton`、`sc_core_domain`、`sc_store`、`sc_parser` 四套。
> - T-09 的 `spec.md` / `design.md` / `tasks.md` 在 `docs/specs/sc_parser/` 与 `.codeartsdoer/specs/sc_parser/` 两侧 `cmp` 无输出；`report.md` 无镜像，沿用前序惯例。
> - T-09 报告记载 **113 例**登记用例、`--list` 为 **115**（含 canary 与 mutation 两个固定名额）；本规格**只引用记录值，不在本轮复核**，也不得据此声称 T-10 已验证。
> - `fixtures/docs/` 不存在，RT-03 的样例集必须在实现阶段自建（见 §8.3 与 `SC4-G-02`）。

> **范围**：只覆盖 **PDF / DOCX / Markdown 字节 → 结构化文本** 的解析切片，以及与 T-09 统一入口、块模型、失败语义、统计的衔接。**不含** OCR/多模态/图片（T-13）、不含知识点抽取（T-15）、不含落库（T-08）、不含 Agent 编排（T-20）、不含渲染（HTML/Markdown→页面）、不含 `sc-cli` 子命令。

---

# 1. 范围与组件定位

## 1.1 核心职责

本组件负责把 PDF、DOCX、Markdown 的原始字节转换为与 T-09 同构的正文块序列、纯文本、元数据、置信度与统计，并在扫描件 PDF 上只返回“需要 OCR”的结构化信号。

## 1.2 核心输入

| # | 输入 | 来源 | 内容概要 |
| --- | --- | --- | --- |
| I-1 | 文档原始字节 | `sc-ingest`（本地接收）/ `sc-cli`（后续任务）/ 测试 fixture | PDF / DOCX / Markdown 的完整字节，未经转码、未经解压、未经清洗 |
| I-2 | 内容类型声明 | 同上 | `Content-Type`（如 `application/pdf`、`application/vnd.openxmlformats-officedocument.wordprocessingml.document`、`text/markdown`）；可空 |
| I-3 | 格式提示 | 同上 | 可选的文件名或扩展名，**仅作提示**，不得覆盖字节嗅探结果（`SC4-E-09`） |
| I-4 | 来源 URL | 同上 | 仅作元数据回填；**不**用于抓取、不用于格式分派 |
| I-5 | 解析选项 | 调用方 / 测试 | 复用 T-09 `ParseOptions`；T-10 新增的可选阈值见 §7.4 |
| I-6 | 金标期望 | `fixtures/docs/expected/*.json`（实现阶段自建） | 每个样例的块序列摘要、标题、双栏顺序锚点、扫描件信号期望 |

> 本组件**没有**用户直接操作入口、定时任务、消息订阅；它是同步 CPU 组件，由上层放到 `spawn_blocking`（`development.md` §4.2）。

## 1.3 核心输出

| # | 输出 | 目标 | 内容概要 |
| --- | --- | --- | --- |
| O-1 | 正文块序列 | `sc-tools`（`source_parse`）/ `sc-cli` / 测试 | 复用 T-09 的 `Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow` 七类块，稳定顺序 |
| O-2 | 正文纯文本 | 同上 / 快照 | 块序列的线性渲染，块间单个换行，块内保留软换行 |
| O-3 | 元数据 | 同上 / `sc-core::Source` 字段映射 | `title`、`byline`、`published_at`、`language`，均可空（标题除外） |
| O-4 | 置信度 | 上层判定与人工抽检 | 0..100 整数，沿用 T-09 的整数加权口径 |
| O-5 | 失败原因 | 上层错误映射 | **优先复用** T-09 的 `FailureCode`；新增码见 §6 与 `SC4-Q-06` |
| O-6 | 统计与告警 | 报告 / 人工抽检 | 复用 T-09 `stats` 十项；T-10 新增可选的“格式/页数/扫描件”统计 |
| O-7 | 扫描件信号 | 上层多模态编排 | `needs_ocr = true`、`scanned_page_count`、`text_layer_chars`、`page_count`；**不返回正文** |

## 1.4 职责边界

**本组件负责：**

1. **三种格式的字节解析**：PDF 文本层、DOCX OOXML 正文、Markdown 结构语法 → 七类块。
2. **格式识别与统一入口**：按 `content_type` 与字节魔数分派，未知格式给出稳定失败口径。
3. **阅读顺序**：PDF 双栏阅读顺序、页眉/页脚/页码剥离、跨页段落合并。
4. **结构保真**：DOCX 标题层级 1..6、列表、表格、脚注、图片 alt；Markdown 标题、列表、引用、代码块、表格、脚注。
5. **扫描件检测**：只检测“无可用文本层”，返回结构化信号与统计；**不做 OCR、不调模型、不联网**。
6. **与 T-09 契约同构**：复用 `ParseRequest` / `ParseOutcome` / `ParseDocument` / `Block` / `Metadata` / `Stats` / `FailureCode`，不造平行模型。

**本组件不做以下事项：**

1. **不做 OCR / 多模态**：不把 PDF 页面栅格化、不识别扫描图像、不调用任何模型；多模态由上层负责（`SC4-E-16`、`SC4-E-42`）。
2. **不做 Markdown/HTML 渲染**：不把 Markdown 渲染为 HTML，不执行 HTML 片段中的脚本，不加载远程资源。
3. **不做 DOCX/PDF 版式还原**：不还原字体、颜色、分页样式、页边距、浮动对象位置；只产出文本结构。
4. **不写文件、不写数据库、不缓存**：不落盘原文、不写临时文件；原文是否落盘由 A1/A3 的 `storage.put` 决定。
5. **不联网**：不做 DNS、不建连接、不跟随重定向、不下载字体/图片/外部实体。
6. **不生成领域实体**：不生成 ULID、不构造 `sc-core::Source`/`Kp`；只提供字段映射。
7. **不做图片预处理**：缩放、截图 OCR、图像理解归 T-13。
8. **不做跨文档去重与合并**：归 F4/T-17。
9. **不做旧格式**：不解析 `.doc`（OLE 复合文档）、RTF、ODT、EPUB、XPS、XFA 动态表单。

> 边界判定口径：凡是“需要触碰 crate 之外的世界（网络、文件写、数据库、模型、时钟、页面渲染器）”的行为，一律不属于本切片。

---

# 2. 领域术语

> 本章术语与 T-09 `spec.md` §2 **严格一致**；T-10 只补充文档格式相关术语，**不另造同义词**。

**正文（body text）**
: 文档中承载主要阅读内容的连续文本块序列，不含页眉、页脚、页码、批注、修订删除内容、导航与广告。

**正文块（block）**
: 正文的最小结构单位，具有封闭类型（`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow`）与归一化文本。

**正文根（content root）**
: 评分选中并最终承载块序列的容器；T-10 中 PDF 的正文根是“按阅读顺序排序后的文本页集合”，DOCX 的正文根是 `document.xml` 的 `body`，Markdown 的正文根是整篇文档。

**块序列（block sequence）**
: 按阅读顺序排列的正文块集合；T-10 的阅读顺序对 PDF 指“双栏先左后右、同栏自上而下”，对 DOCX/Markdown 指源文档顺序。

**`text` 渲染**
: 把块序列线性化为纯文本的固定规则：块间单个 `\n`，块内保留软换行；`Heading` 不加 `#`，`TableRow` 以 `" | "` 连接单元格。

**置信度（confidence）**
: 0–100 的整数，表示“输出正文即文档主要内容”的可信程度；沿用 T-09 的整数加权口径，不依赖随机数与外部服务。

**strip（剥离）**
: 把非正文内容从输出中移除的动作；T-10 的剥离对象是页眉/页脚/页码、DOCX 批注/修订/域代码、Markdown HTML 脚本等。剥离必须可解释（`reason` + 位置摘要）。

**`ParseOutcome` 互斥**
: 结果只能是 `Ok(ParseDocument)` 或 `Err(ParseFailure)`，不得用“空字段 + 布尔标记”表示失败，也不得返回“部分正文 + 失败码”。

**文本层（text layer）**
: PDF 中可由内容流与字体映射还原出的字符序列；无文本层的 PDF 称为扫描件。

**扫描件（scanned PDF）**
: 页面主要由位图构成、每页可还原字符数低于阈值或文本覆盖率低于阈值的 PDF；本组件只检测并返回信号，不识别图像。

**阅读顺序（reading order）**
: PDF 页面内文本的阅读先后；双栏文档必须先读完左栏再读右栏，同栏内自上而下、同行自左向右。

**栏（column）**
: PDF 页面内由文本块的水平区间聚类得到的纵向区域；本规格至少支持 1 栏与 2 栏，3 栏及以上列为开放问题。

**页眉/页脚/页码（running header/footer/page number）**
: 在页面顶部或底部重复出现、且不承载正文的短行；纯数字、罗马数字或“第 N 页”形态的页码必须剥离。

**跨页段落（cross-page paragraph）**
: 在上一页末尾未结束、在下一页开头继续的段落；合并后必须保持单一 `Paragraph` 块。

**标题层级（heading level）**
: DOCX 中由样式名、大纲级别或编号层级映射到 `Heading.level = 1..6` 的层级；不得压平为统一段落。

**解压炸弹（zip bomb）**
: DOCX 压缩包通过高压缩比、超大解压体积或超多条目耗尽资源的输入；本组件必须在解压前/解压中设上限并拒绝。

**金标（golden）**
: 与 fixture 一一对应的期望文件，记录元数据、块序列摘要、阅读顺序锚点与扫描件信号；用于替代第三方快照库。

**格式嗅探（format sniffing）**
: 仅依据字节特征（PDF `%PDF-`、DOCX ZIP 头 `PK`、Markdown 文本特征）判定格式，不依赖文件名、URL 或站点。

---

# 3. 用户故事

| # | 角色 | 故事 | 对应能力 | 验收 |
| --- | --- | --- | --- | --- |
| US-1 | 学生/研究者 | 我导入一篇双栏论文 PDF，希望正文按“先左栏、后右栏”的顺序出现，页眉页脚和页码不混进正文 | PDF 阅读顺序、页眉页脚剥离 | `SC4-A-03`、`SC4-A-04` |
| US-2 | 学生 | 我导入一份扫描件 PDF，希望系统明确告诉我“这是扫描件、需要 OCR”，而不是返回空正文或乱码 | 扫描件检测信号 | `SC4-A-05` |
| US-3 | 职场学习者 | 我导入一份 DOCX 课程资料，希望标题 1/2/3 的层级被保留，列表、表格、脚注不丢失 | DOCX 结构与标题层级 | `SC4-A-07`、`SC4-A-08` |
| US-4 | 开发者/写作用户 | 我导入一份 Markdown 笔记，希望标题、列表、引用、代码块、表格、脚注按原结构进入知识库 | Markdown 语法覆盖 | `SC4-A-09`、`SC4-A-10` |
| US-5 | 上层调用方 | 我用同一个入口提交不同格式的字节，希望不用关心格式分支，只拿到统一的 `ParseOutcome` | 统一入口与分派 | `SC4-A-02` |
| US-6 | 测试/评审者 | 我要证明 T-10 没有改动 T-09 的 113 例与 RT-01 口径，且 T-10 用例独立可数 | 隔离与独立编号 | `SC4-A-01`、`SC4-A-12` |

---

# 4. 功能需求（EARS）

> 编号 `SC4-E-01…SC4-E-45` 连续。每条规则后的 `SC4-A-xx` 为验收落点；附录 A 给出反向索引与类型分布。本章只写业务口径，不含库选型、算法实现与数据结构。

## 4.1 统一入口与格式分派

### 4.1.1 业务规则

1. **请求载体复用（SC4-E-07）**：The sc-parser shall 复用 T-09 的 `ParseRequest` 作为唯一入口请求，`html_bytes` 字段在 T-10 语义上表示“待解析文档的原始字节”，字段名保持不变以避免破坏 T-09 的既有调用方；`url` 与 `content_type` 仍为可选，新增的格式提示必须为可选且默认 `None`。
   a. 验收条件：`SC4-A-02` → 同一份 PDF 字节用“无格式提示”和“错误扩展名提示”提交，输出块序列 `sha256` 相同（`hint_variance=0`）。
2. **格式分派顺序（SC4-E-08）**：When 收到非空字节，the sc-parser shall 按“字节魔数优先、`content_type` 次之、格式提示最后”的顺序判定格式：PDF 以 `%PDF-` 开头、DOCX 以 ZIP 本地文件头 `PK` 且包含 `[Content_Types].xml` 与 `word/document.xml` 判定、Markdown 以文本特征判定；魔数与声明冲突时以魔数为准并追加 `format_declaration_mismatch` 告警。
   a. 验收条件：`SC4-A-02` → PDF 字节 + `content_type=text/markdown` → 按 PDF 解析且含该告警；DOCX 字节 + 错误扩展名 → 按 DOCX 解析。
3. **嗅探不受来源影响（SC4-E-09）**：The sc-parser shall 只依据字节与 `content_type` 判定格式，不依据 URL 域名、文件名、目录名或站点；文件名只作提示，不得单独决定格式。
   a. 验收条件：`SC4-A-02` → 同一字节改 URL、改文件名、改目录后，`blocks` / `text` / `metadata` / `confidence` 逐字节相同（`source_variance=0`）。
4. **统一输出契约（SC4-E-10）**：The sc-parser shall 对三种格式统一产出 `ParseDocument { blocks, text, metadata, confidence, warnings, stats }`；`text` 必须等于块序列按固定规则渲染的结果，块间单个 `\n`，`TableRow` 单元格以 `" | "` 连接。
   a. 验收条件：`SC4-A-02` → 三种格式各 1 例，`stats.block_count == blocks.len()`、`stats.char_count == text.chars().count()`、`text` 可由块序列重算。
5. **成功失败互斥（SC4-E-11）**：The sc-parser shall 用单一 `ParseOutcome` 表达结果；失败时 `blocks` 与 `text` 必须为空，不得返回“部分正文 + 失败码”的混合结果，也不得用空字段加布尔标记表示失败。
   a. 验收条件：`SC4-A-11` → 全部失败用例 `text.is_empty() && blocks.is_empty()`（`partial_on_fail=0`）；不存在同时成功且失败码非空的实例。

### 4.1.2 交互流程

```plantuml
@startuml
participant "调用方\n(sc-ingest / sc-tools)" as C
participant "sc-parser" as P
participant "格式分派" as D

C -> P : ParseRequest(document_bytes, content_type, hint, options)
P -> P : 选项校验（越界即 invalid_option）
P -> P : 长度闸门（> 上限即 too_large）
P -> D : 字节魔数嗅探
alt 魔数与声明冲突
  D --> P : 以魔数为准 + format_declaration_mismatch
end
alt PDF
  P -> P : PDF 文本层 + 阅读顺序
else DOCX
  P -> P : OOXML 正文 + 标题层级
else Markdown
  P -> P : CommonMark/GFM 子集
else 未知
  P --> C : Err(no_content) + unsupported_format
end
P --> C : Ok(ParseDocument) 或 Err(ParseFailure)
@enduml
```

### 4.1.3 异常场景

1. **声明与字节冲突**
   a. 触发条件：`content_type=text/markdown`，字节以 `%PDF-` 开头。
   b. 系统行为：按 PDF 解析；不按声明走 Markdown；记录 `format_declaration_mismatch`。
   c. 用户感知：成功结果 + 1 条告警；若 PDF 解析失败，失败码来自 PDF 分支。
2. **未知格式**
   a. 触发条件：字节不是 PDF/DOCX/Markdown，且无可用文本特征。
   b. 系统行为：不进入任何解析分支，不尝试按 HTML 解析。
   c. 用户感知：`parse.no_content` + `unsupported_format` 告警（默认口径；新增专用码见 `SC4-Q-06`）。
3. **只有文件名提示**
   a. 触发条件：字节为空，扩展名为 `.pdf`。
   b. 系统行为：空字节优先返回 `empty_input`，不以扩展名推断内容。
   c. 用户感知：`parse.empty_input`。

## 4.2 PDF 解析

### 4.2.1 业务规则

1. **文本层提取（SC4-E-12）**：The sc-parser shall 从 PDF 内容流与字体映射中提取可还原字符，按文本对象的出现顺序保留词间空格与行边界；无法映射的字形不得伪造字符，必须计入 `unmapped_glyph_count` 并追加 `unmapped_glyph` 告警。
   a. 验收条件：`SC4-A-03` → 单栏文本 PDF 的 `text` 去除空白后与金标相等（`text_match=true`）；`unmapped_glyph_count` 可由输入复核。
2. **双栏阅读顺序（SC4-E-13）**：When 页面被判定为 2 栏，the sc-parser shall 先输出左栏全部文本块、再输出右栏全部文本块；同栏内按自上而下、同行自左向右排序；跨栏不得交错。1 栏页面按自上而下、自左向右排序。
   a. 验收条件：`SC4-A-03` → 双栏论文 fixture 的块序列与金标阅读顺序锚点全部命中（`order_hits = N/N`）；左栏末块之后不得出现右栏块再回到左栏（`interleave=0`）。
3. **页眉/页脚/页码剥离（SC4-E-14）**：The sc-parser shall 剥离每页顶部/底部区域中重复出现且不承载正文的短行，以及纯数字、罗马数字、`第 N 页`、`Page N of M` 形态的页码；剥离必须记录 `reason=running_header` / `running_footer` / `page_number` 与页码。
   a. 验收条件：`SC4-A-04` → 双栏论文 fixture 的页眉、页脚、页码在 `text` 中命中 0；`stats.stripped_regions` 含上述三类 `reason` 各 ≥ 1。
4. **跨页段落合并（SC4-E-15）**：When 上一页最后一个正文段落在语义上未结束（末行无句末标点或下一行以小写/连接词开头），且下一页第一个正文段落同属一个段落，the sc-parser shall 合并为单一 `Paragraph` 块，合并处插入单个空格；标题、列表项、代码块与表格行不得合并。
   a. 验收条件：`SC4-A-04` → 跨页 fixture 的段落块数为 1（`merged_blocks=1`）；标题块数不因合并减少。
5. **扫描件检测信号（SC4-E-16）**：If 每页可还原字符数低于 `min_text_layer_chars_per_page`（默认 20）或页面文本覆盖率低于 `min_text_coverage`（默认 0.02），then the sc-parser shall 判定为扫描件并返回 `needs_ocr=true`、`scanned_page_count`、`page_count`、`text_layer_chars`，**不得 OCR、不得调用模型、不得联网**；默认口径为 `parse.no_content` + `scanned_pdf` 告警 + 上述统计。
   a. 验收条件：`SC4-A-05` → 扫描件 fixture 返回 `needs_ocr=true`、`scanned_page_count = page_count`、`text` 为空；源码与依赖树中模型/网络命中 0（`SC4-A-11`）。
6. **加密 PDF 失败口径（SC4-E-17）**：If PDF 被加密且无空密码可解密，then the sc-parser shall 返回 `parse.no_content`（默认口径）并追加 `encrypted_document` 告警与 `detail=encrypted`；不得尝试破解、不得请求密码、不得联网。
   a. 验收条件：`SC4-A-06` → 加密 fixture 返回失败、`blocks`/`text` 为空、`encrypted_document` 命中 1。
7. **损坏与空页口径（SC4-E-18）**：If PDF 结构损坏（交叉引用表不可恢复、页面树缺失、内容流截断）或全部页面无文本层且无图像，then the sc-parser shall 返回 `parse.no_content` 并追加 `corrupt_document` 或 `empty_document` 告警；不得 panic、不得返回半页正文。
   a. 验收条件：`SC4-A-06` → 损坏 fixture 不 panic；返回失败；`partial_on_fail=0`。
8. **PDF 元数据与标题兜底（SC4-E-19）**：Where PDF 信息字典或 XMP 提供标题/作者/创建时间/语言，the sc-parser shall 按“信息字典 > XMP > 文件名主干”的固定优先级填充 `title`/`byline`/`published_at`/`language`；三者全缺失时用文件名主干（去扩展名、去首尾空白）作为标题；文件名主干也为空则返回 `parse.title_missing`。
   a. 验收条件：`SC4-A-03` → 标题与金标相等；无信息字典 fixture 用文件名主干；同名文件改名后标题随之变化，但 `blocks` 不变。
9. **页数与输出上限（SC4-E-20）**：If 页数超过 `max_pdf_pages`（默认 500）、单页字符数超过 `max_chars_per_page`（默认 200,000）或归一化正文字符数超过 `max_output_chars`，then the sc-parser shall 返回 `parse.too_large` 并给出 `detail=page_count` / `page_chars` / `output_chars`；不得静默截断后返回成功。
   a. 验收条件：`SC4-A-06` → 501 页 fixture 返回 `too_large`；500 页恰好通过；超限用例 `truncated=false`。

### 4.2.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "PDF 解析" as PDF

P -> PDF : 打开文档（校验加密/损坏/页数）
alt 加密或损坏
  PDF --> P : Err(no_content + encrypted/corrupt)
else 可读
  loop 每页
    PDF -> PDF : 提取文本层 / 统计字符与覆盖率
    alt 文本层不足
      PDF -> PDF : 标记 scanned_page
    else 有文本
      PDF -> PDF : 识别栏与文本块
      PDF -> PDF : 剥离页眉/页脚/页码
    end
  end
  alt 全部页面为扫描件
    P --> P : needs_ocr=true + 统计（不 OCR）
  else 有正文
    PDF -> PDF : 按栏排序 + 跨页合并
    PDF --> P : blocks / text / metadata
    P --> P : 置信度 + stats
  end
end
@enduml
```

### 4.2.3 异常场景

1. **字体缺 ToUnicode 映射**
   a. 触发条件：PDF 字体无 ToUnicode CMap，字符不可还原。
   b. 系统行为：不伪造字符；保留可还原部分；计 `unmapped_glyph_count`；若可还原字符低于扫描件阈值 → 按扫描件信号处理。
   c. 用户感知：成功正文 + `unmapped_glyph` 告警，或 `needs_ocr=true`。
2. **双栏但含通栏标题**
   a. 触发条件：论文顶部有跨两栏的标题，下方为双栏正文。
   b. 系统行为：通栏块先输出，再左栏、右栏；不得把标题放进左栏。
   c. 用户感知：标题在正文之前，阅读顺序锚点命中。
3. **页码混入正文**
   a. 触发条件：页脚只有数字 `12`，且正文含相同数字。
   b. 系统行为：按“页面底部区域 + 重复形态”判定，不按全局数字删除。
   c. 用户感知：页码不出现，正文数字保留。

## 4.3 DOCX 解析

### 4.3.1 业务规则

1. **正文提取（SC4-E-21）**：The sc-parser shall 从 `word/document.xml` 的 `body` 提取段落、文本运行、换行与制表，按源文档顺序输出；只读取必要部件，不执行宏、不解析外部关系、不加载远程模板。
   a. 验收条件：`SC4-A-07` → 正文段落的 `text` 与金标相等（`text_match=true`）；`blocks` 顺序与 `document.xml` 先序一致。
2. **标题层级映射（SC4-E-22）**：When 段落样式名为 `Heading 1..6`、本地化标题样式 `标题 1..6`，或其大纲级别为 0..5，the sc-parser shall 输出 `Heading { level = 1..6 }`；层级来源冲突时按“显式样式名 > 大纲级别 > 编号层级”取值；不得把标题压平为 `Paragraph`，也不得产生 `level=0` 或 `level>6`。
   a. 验收条件：`SC4-A-07` → DOCX fixture 的标题序列与金标 `[1,2,3,2,1]` 相等（`heading_levels_match=true`）；`Heading.level ∈ 1..=6` 断言 0 失败。
3. **列表（SC4-E-23）**：When 段落带项目符号或编号属性，the sc-parser shall 输出 `ListItem { ordered }`，有序列表 `ordered=true`、无序列表 `ordered=false`；嵌套列表按源顺序展开，层级信息不新增块类型，必要时以缩进文本或告警保留。
   a. 验收条件：`SC4-A-08` → 有序/无序/嵌套列表 fixture 的 `ListItem` 数量与 `ordered` 序列与金标相等；不出现第 8 类块。
4. **表格（SC4-E-24）**：When 遇到表格，the sc-parser shall 把每个 `w:tr` 输出为 `TableRow`，单元格文本去首尾空白后放入 `cells`；表头行原样保留，不合并跨行/跨列单元格的文本重复计入。
   a. 验收条件：`SC4-A-08` → 3×3 表格 → 3 个 `TableRow`、每块 3 个单元格；合并单元格 fixture 不产生重复文本（`cell_dup=0`）。
5. **脚注（SC4-E-25）**：Where DOCX 含脚注/尾注，the sc-parser shall 把正文引用保留为行内 `[n]`，把 `footnotes.xml` / `endnotes.xml` 的定义按文档顺序输出为 `Footnote` 块；编号按文档出现顺序重编为 1..N，不保留内部 id。
   a. 验收条件：`SC4-A-08` → 2 个引用 + 2 条定义 → 引用为 `[1]`/`[2]`，定义块 2 个，顺序 `1,2`。
6. **图片替代文本（SC4-E-26）**：Where 图片带非空 `descr` 或 `title`，且不属于纯装饰词（`image`/`photo`/`图片`/`配图`/`logo`/`icon`），the sc-parser shall 把替代文本作为独立 `Paragraph` 插入原位；纯装饰或空替代文本丢弃；不得读取图片二进制、不得联网取图。
   a. 验收条件：`SC4-A-08` → `descr="增长漏斗示意图"` 保留、`descr="logo"` 丢弃（`alt_kept=1 alt_dropped=1`）。
7. **样式噪声排除（SC4-E-27）**：The sc-parser shall 排除批注（`comments.xml`）、修订删除内容（`w:del`）、修订插入标记（保留插入文本但去掉标记）、页眉/页脚、脚注引用标记以外的域代码、隐藏文字（`w:vanish`）、书签与目录域；排除必须记录 `reason` 与位置摘要。
   a. 验收条件：`SC4-A-08` → 批注文本、删除修订文本、页眉页脚文本在 `text` 中命中 0；插入修订文本保留（`insert_kept=1`）。
8. **包安全与失败口径（SC4-E-28）**：If DOCX 不是有效 ZIP、缺少 `word/document.xml`、为旧 `.doc` 加密容器、解压后总字节超过 `max_docx_uncompressed_bytes`（默认 64 MiB）、压缩比超过 `max_docx_compression_ratio`（默认 100:1）或条目数超过 `max_docx_entries`（默认 10,000），then the sc-parser shall 在解压前或解压中拒绝，返回 `parse.too_large`（资源超限）或 `parse.no_content`（格式/加密/损坏），且不得写临时文件。
   a. 验收条件：`SC4-A-06` → zip 炸弹 fixture 返回 `too_large` 且未解压到磁盘（`tmp_writes=0`）；`.doc` 字节返回 `no_content` + `unsupported_format`。

### 4.3.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "DOCX 包" as Z

P -> Z : 读取 ZIP 目录（条目数/解压体积/压缩比）
alt 超限或非 ZIP
  Z --> P : Err(too_large / no_content)
else 合法
  Z -> Z : 读 [Content_Types].xml 与 word/document.xml
  Z -> Z : 读 styles / numbering / footnotes / comments（按需）
  P -> P : body 先序遍历
  P -> P : 标题层级 / 列表 / 表格 / 脚注 / alt
  P -> P : 排除批注 / 删除修订 / 页眉页脚 / 域代码
  P --> P : blocks / text / metadata / stats
end
@enduml
```

### 4.3.3 异常场景

1. **标题样式缺失**
   a. 触发条件：DOCX 只有加粗大字段落，无 `Heading` 样式与大纲级别。
   b. 系统行为：不猜测标题，按 `Paragraph` 输出；置信度可下调；不产生 `Heading`。
   c. 用户感知：正文可读；`heading_levels_match` 以金标为准（该 fixture 金标标题为空）。
2. **修订模式**
   a. 触发条件：文档处于修订状态，含 `w:ins` 与 `w:del`。
   b. 系统行为：保留插入文本，排除删除文本；不保留修订标记。
   c. 用户感知：正文为“接受修订后”的文本。
3. **批注含正文**
   a. 触发条件：批注内容与正文段落文本相同。
   b. 系统行为：只输出正文一次；批注不进入 `text`。
   c. 用户感知：无重复段落。

## 4.4 Markdown 解析

### 4.4.1 业务规则

1. **标题（SC4-E-29）**：The sc-parser shall 把 ATX 标题（`#`..`######`）与 Setext 标题（`===` / `---`）输出为 `Heading`；ATX 层级为 1..6，Setext 为 1 或 2；标题文本去除首尾空白与可选闭合 `#`。
   a. 验收条件：`SC4-A-09` → 6 级 ATX + 2 级 Setext 的层级序列与金标相等；`Heading.level ∈ 1..=6`。
2. **段落与硬换行（SC4-E-30）**：When 遇到普通段落，the sc-parser shall 把连续非空行合并为一个 `Paragraph`；行尾两个及以上空格或反斜杠后换行产生硬换行 `\n`；空行结束段落；不得把软换行保留为块内换行。
   a. 验收条件：`SC4-A-09` → 三段 fixture 产生 3 个 `Paragraph`；硬换行 fixture 产生 1 个块且含 `\n`。
3. **列表（SC4-E-31）**：When 遇到 `-`/`*`/`+` 项目符号或 `1.`/`1)` 编号，the sc-parser shall 输出 `ListItem`，有序列表 `ordered=true`、无序 `false`；嵌套列表按源顺序展开，不新增块类型。
   a. 验收条件：`SC4-A-09` → 有序/无序/嵌套列表的 `ListItem` 数量与 `ordered` 序列与金标相等。
4. **引用（SC4-E-32）**：When 遇到 `>` 前缀，the sc-parser shall 输出 `Quote`；连续引用行合并为一个 `Quote`，嵌套 `>>` 不新增块类型，文本保留去除前缀后的内容。
   a. 验收条件：`SC4-A-09` → 3 行连续引用 → 1 个 `Quote`；嵌套引用文本不含 `>` 前缀。
5. **围栏代码块（SC4-E-33）**：When 遇到 ``` 或 ~~~ 围栏，the sc-parser shall 输出 `CodeBlock { lang }`；`lang` 取围栏后的首个标记（长度 ≤ 32），缺失为 `None`；代码内容保留行首缩进、内部空格与空行，不做空白折叠。
   a. 验收条件：`SC4-A-09` → 带 `rust` 标记的代码块 `lang=Some("rust")`；缩进与空行逐字符保留（除换行归一）。
6. **表格（SC4-E-34）**：When 遇到 GFM 管道表格，the sc-parser shall 把每个数据行输出为 `TableRow`；分隔行（`|---|:---:|`）不作为数据行；单元格去除首尾空白与对齐冒号；表头行原样保留。
   a. 验收条件：`SC4-A-09` → 3×3 表格 → 3 个 `TableRow`、每块 3 个单元格；分隔行不产生块。
7. **脚注（SC4-E-35）**：Where Markdown 含 `[^id]` 引用与 `[^id]:` 定义，the sc-parser shall 把引用保留为行内 `[n]`，把定义输出为 `Footnote` 块；编号按引用出现顺序重编为 1..N，定义顺序按源文档顺序。
   a. 验收条件：`SC4-A-09` → 2 个引用 + 2 条定义 → 引用 `[1]`/`[2]`，`Footnote` 2 块，顺序 `1,2`。
8. **HTML 片段安全边界（SC4-E-36）**：If Markdown 含内联或块级 HTML，then the sc-parser shall 不执行脚本、不加载外部资源、不解析外部实体；默认剥离 `script`/`style`/`iframe`/`object`/`embed` 的内容与标签，其余 HTML 标签剥离后保留文本并做实体解码；不得把 HTML 原样作为正文输出。
   a. 验收条件：`SC4-A-10` → 含 `<script>alert(1)</script>` 的 Markdown 输出中脚本片段命中 0；`<b>粗体</b>` 输出 `粗体`；`<img src=...>` 不产生网络访问（`net_hits=0`）。
9. **链接、图片与强调文本化（SC4-E-37）**：The sc-parser shall 把链接 `[文本](url)` 输出为文本、丢弃 URL；把图片 `![alt](url)` 的非装饰 alt 作为独立 `Paragraph` 插入原位，装饰 alt 丢弃；把强调标记（`*`/`_`/`~~`）剥离、行内代码反引号剥离后保留文本；不解析 URL、不联网。
   a. 验收条件：`SC4-A-09` → 链接只留文本（`url_leak=0`）；图片 alt 保留/丢弃各 1；强调与行内代码标记命中 0。

### 4.4.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "Markdown 解析" as MD

P -> MD : 读取 UTF-8 文本（复用 BOM/换行归一）
MD -> MD : 块级语法：标题/段落/列表/引用/围栏/表格/脚注
loop 每个块
  MD -> MD : 行内语法：链接/图片/强调/行内代码
  alt HTML 片段
    MD -> MD : 剥离脚本与标签，保留文本
  end
end
MD --> P : blocks / text / metadata
P --> P : 置信度 + stats
@enduml
```

### 4.4.3 异常场景

1. **未闭合围栏**
   a. 触发条件：``` 开始后到文末无闭合。
   b. 系统行为：按到文末为代码块内容，记 `unclosed_fence` 告警；不吞掉后续块（后续块已在围栏内）。
   c. 用户感知：代码块到文末，告警 1 条。
2. **表格列数不一致**
   a. 触发条件：表头 3 列、某数据行 2 列。
   b. 系统行为：按实际单元格输出该行；不补空列、不报失败；记 `table_column_mismatch` 告警。
   c. 用户感知：该行 2 个单元格，其余行 3 个。
3. **HTML 片段含正文**
   a. 触发条件：`<div>正文</div>`。
   b. 系统行为：剥离标签，保留“正文”并作为 `Paragraph`；不保留标签字面。
   c. 用户感知：正文可读，无 `<div>`。

## 4.5 契约复用、隔离与依赖

### 4.5.1 业务规则

1. **七类块封闭（SC4-E-38）**：The sc-parser shall 对三种格式只输出 T-09 的七类块（`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow`），不得新增第 8 类块；DOCX 的标题、列表、表格、脚注与 Markdown 的语法元素必须映射到既有七类。
   a. 验收条件：`SC4-A-01` → 全部 T-10 fixture 的块类型集合 ⊆ 七类（`unknown_block_kinds=0`）。
2. **元数据统一（SC4-E-39）**：The sc-parser shall 对三种格式输出同一 `Metadata` 结构（`title`/`byline`/`published_at`/`language`）；标题缺失时按各格式的兜底规则处理，仍为空才返回 `title_missing`；不得为某格式另造元数据结构。
   a. 验收条件：`SC4-A-02` → 三种格式的 `metadata` 字段集合一致；标题缺失 fixture 返回 `title_missing`。
3. **T-09 隔离（SC4-E-40）**：The sc-parser shall 不修改 T-09 的 113 例登记用例、`SC3-A1…A16` 验收口径与 RT-01 的 fixture/金标；T-10 的实现只能新增用例与 fixture，不得改写或删除 T-09 用例。
   a. 验收条件：`SC4-A-12` → T-09 `--list` 基线仍为 113 登记（115 含两个固定名额）；T-09 文件 sha256 与本规格落盘前记录一致；RT-01 口径未变。
4. **T-10 用例独立编号（SC4-E-41）**：The sc-parser shall 为 T-10 用例使用独立前缀 `sc4_`，并按能力分组（`sc4_entry_`/`sc4_pdf_`/`sc4_docx_`/`sc4_md_`/`sc4_nf_`）；用例计数必须能与 T-09 的 113 例分开统计。
   a. 验收条件：`SC4-A-01` → `cargo test -p sc-parser -- --list | grep -c 'sc4_'` 得到 T-10 登记数 N（≥ 12）；`--list` 总数 = T-09 的 115 + N。
5. **零网络/零文件写/零模型（SC4-E-42）**：The sc-parser shall 不包含 `std::net`、HTTP 客户端、模型网关、`std::fs::write`、`File::create`、`OpenOptions`、临时目录写入、`std::env`、`SystemTime::now`、`Instant::now`（测试的性能计时除外）；不执行脚本、不解析外部实体、不加载远程字体或图片。
   a. 验收条件：`SC4-A-11` → 上述关键字在 `crates/sc-parser/src` 命中 0；执行解析后工作目录与 `CARGO_TARGET_DIR` 无新增文件。
6. **日志最小暴露（SC4-E-43）**：The sc-parser shall 在错误 `Display`、`warnings[].detail` 与调用方日志端口中把正文、URL、标题等内容截断到不超过 32 个 Unicode 字符并追加 `…`；不得输出正文全文、prompt、密钥或原始文档片段。
   a. 验收条件：`SC4-A-11` → 500 字符失败输入触发时 `detail` 内容片段长度 ≤ 33；`prompt`/`api_key`/`token` 命中 0。
7. **依赖候选与选型准则（SC4-E-44）**：Where 需要引入 PDF/DOCX/Markdown 解析库，the sc-parser shall 先按“功能覆盖、许可证、MSRV、传递依赖数量、纯 Rust 优先、维护活跃度、安全面（无 C 绑定/无 unsafe 暴露）”七项准则登记候选与实测证据；裁决前不得在 `Cargo.toml` 写任何第三方依赖。
   a. 验收条件：`SC4-A-12` → 第二阶段的选型记录含 ≥ 3 个候选与七项对比；裁决前 `cargo tree -p sc-parser` 的第三方包数为 0（T-09 已引入的 `scraper` 除外，按 T-09 白名单口径）。
8. **失败码复用优先（SC4-E-45）**：The sc-parser shall 优先把 T-10 的失败场景映射到 T-09 的既有 `FailureCode`（`empty_input`/`too_large`/`no_content`/`title_missing`/`extraction_below_threshold`/`invalid_option`），并通过 `warnings` 与 `stats` 提供格式专用信号；若确需新增失败码，必须单列“码名 + 理由 + 是否破坏 T-09 的 9 变体口径”并作为开放问题裁决。
   a. 验收条件：`SC4-A-01` → 本规格默认口径下 T-10 用例的失败码 ∈ T-09 既有集合（`unknown_code=0`）；新增码候选仅出现在 `SC4-Q-06`，不得写成已生效。

### 4.5.2 交互流程

```plantuml
@startuml
participant "sc-parser" as P
participant "T-09 契约" as OLD
participant "上层" as UP
participant "网络/模型/存储" as EXT

P --> UP : ParseOutcome（复用 T-09 类型）
P -> OLD : 复用 Block / Metadata / Stats / FailureCode
P -> P : 新增可选 stats（格式/页数/扫描件）
P -[hidden]-> EXT
note right of P
  边界：不落盘、不联网、不调模型、不生成实体
  扫描件只返回 needs_ocr 信号，多模态由上层负责
end note
@enduml
```

### 4.5.3 异常场景

1. **实现新增第 8 类块**
   a. 触发条件：为 DOCX 脚注或表格新增 `FootnoteRef`/`Table` 块类型。
   b. 系统行为：T-10 的块类型封闭断言失败。
   c. 用户感知：`unknown_block_kinds>0`，退回映射到七类。
2. **实现改写 T-09 用例**
   a. 触发条件：为复用断言修改 `tests/rt01.rs` 或 T-09 内联用例。
   b. 系统行为：违反 `SC4-E-40`，隔离验收失败。
   c. 用户感知：T-09 文件 sha256 不一致 + 113 例基线漂移。
3. **扫描件偷偷 OCR**
   a. 触发条件：为让扫描件“有正文”引入 OCR 库或模型调用。
   b. 系统行为：违反 `SC4-E-16`/`SC4-E-42`，依赖与源码扫描失败。
   c. 用户感知：`net_hits>0` 或模型关键字命中。

---

# 5. 非功能需求

> 本章只写可量化、可验证的约束；数值为预算值，若实现阶段确认不可达，必须记录实测并申请修订，不得把测试改成“只打印不断言”。

## 5.1 性能

1. **单文档时延（SC4-E-01）**：在 release 构建、8 核 / 16 GB 参考机上，PDF ≤ 50 页的 p95 ≤ 2 s、DOCX ≤ 10 MB 的 p95 ≤ 500 ms、Markdown ≤ 1 MB 的 p95 ≤ 200 ms；单文档峰值内存 ≤ 12 × 输入字节 + 32 MiB。
   a. 验收条件：`SC4-A-11` → 打印 `pdf_p95_ms`、`docx_p95_ms`、`md_p95_ms`、`peak_mem_mb` 四个实测值；任一项超预算即判该项不通过。
2. **超限如实登记（SC4-E-02）**：If 任一时延或内存指标超过 §5.1-1 的预算，then 验收报告 shall 记录实测值、样本量、构建 profile、是否含 fixture 文件 IO，并把该项判为“未通过”，不得写“接近预算”或“基本满足”。
   a. 验收条件：`SC4-A-11` → 报告含“实测”与“预算”两列；缺任一列即判失败。

## 5.2 可靠性

3. **确定性（SC4-E-03）**：While 输入字节、`content_type`、格式提示与 `options` 完全相同，the sc-parser shall 产生逐字节相同的 `blocks`、`text`、`metadata`、`confidence`、`warnings` 与 `stats`；不得依赖哈希容器迭代顺序、随机数、系统时钟或线程调度。
   a. 验收条件：`SC4-A-11` → 同一 PDF/DOCX/MD 各重复 50 次，输出序列 `sha256` 单一；`warnings` 顺序稳定。
4. **有界资源（SC4-E-04）**：The sc-parser shall 在输入字节 ≤ `max_input_bytes`、PDF 页数 ≤ `max_pdf_pages`、DOCX 解压后 ≤ `max_docx_uncompressed_bytes`、输出字符 ≤ `max_output_chars` 时正常返回，不得因资源耗尽 panic、abort 或触发 OOM。
   a. 验收条件：`SC4-A-11` → 深嵌套 PDF 对象、DOCX zip 炸弹、超长 Markdown 三类输入执行后 `panic_count=0`、`abort_count=0`、`oom=false`。
5. **不 panic 的失败面（SC4-E-05）**：The sc-parser shall 把全部错误路径表达为 `ParseOutcome::Err(ParseFailure)`；不得使用 `unwrap()`、`expect()`、索引越界、整数除法或 `as` 截断导致 panic（测试模块内的断言除外）。
   a. 验收条件：`SC4-A-11` → `grep` 检索 `unwrap()`/`expect(`/`panic!`/`unreachable!`/`unimplemented!` 在 `crates/sc-parser/src`（去 `#[cfg(test)]` 段）命中 0；恶意输入 `panic_count=0`。

## 5.3 安全性

6. **原始文档不落盘（SC4-E-06）**：The sc-parser shall 不把原始字节、解压后的 DOCX 部件、PDF 页面快照、中间文本写入任何文件、临时目录、日志或环境变量；`options.store_raw` 固定为 `false` 且不可由调用方置真。
   a. 验收条件：`SC4-A-11` → `std::fs::write`/`File::create`/`OpenOptions`/`create_dir`/`tempfile` 命中 0；执行解析后工作目录与 `CARGO_TARGET_DIR` 无新增文件。
7. **零网络与零执行面（沿用 T-09 `SC3-E-09`，T-10 扩展文档格式）**：The sc-parser shall 不包含 `std::net`、`reqwest`、`hyper`、`ureq`、`TcpStream`、`socket`、`http://`、`https://` 字面量；不执行 PDF 内嵌 JavaScript、不执行 DOCX 宏、不执行 Markdown HTML 脚本、不解析外部实体（XXE）、不加载远程字体/图片/模板。
   a. 验收条件：`SC4-A-11` → 上述关键字与协议字面量在 `crates/sc-parser/src` 命中 0；`cargo tree -p sc-parser` 中网络库命中 0。

## 5.4 可维护性

8. **公共 API 契约文档（沿用 T-09 `SC3-E-07`，T-10 扩展）**：The sc-parser shall 为 T-10 新增的每个公共类型、公共常量、公共选项提供 `///` 文档注释，并显式写明“是否有副作用、是否幂等、失败时是否已产生部分输出、是否持有全局状态”。
   a. 验收条件：`SC4-A-12` → `cargo clippy -p sc-parser --all-targets -- -D warnings` 退出码 0；启用 `#![deny(missing_docs)]` 后无告警。

## 5.5 兼容性

9. **契约版本与向前兼容（沿用 T-09 `SC3-E-08`，T-10 扩展）**：Where T-10 为 `ParseOptions`、`Stats` 或 `ParseDocument` 新增字段，the sc-parser shall 以 `contract_version` 常量标识版本变化：新增可选字段且有默认值时提升次版本；删除或改义字段必须提升主版本并在规格中登记；不得静默改变 T-09 既有字段语义。
   a. 验收条件：`SC4-A-12` → 规格 §7 的字段表与实现期 `contract_version` 一致；T-09 既有字段名与语义不变。

---

# 6. 失败码口径

> 默认口径：**优先复用 T-09 的 `FailureCode`**。T-09 当前为 **9 个变体 = 8 个解析码 + `InvalidOption`（参数码，单列）**；本规格不得在默认口径下增加变体。

## 6.1 复用映射

| 场景 | 复用码 | 附加信号 | 备注 |
| --- | --- | --- | --- |
| 0 字节 / 仅空白 | `parse.empty_input` | 无 | 三格式共用 |
| 输入字节、页数、解压后体积、输出字符超限 | `parse.too_large` | `detail=input_bytes` / `page_count` / `uncompressed_bytes` / `output_chars` | DOCX 解压炸弹归此码 |
| 扫描件 PDF（无可用文本层） | `parse.no_content` | `warnings: scanned_pdf`；`stats.scan.needs_ocr=true` | **不 OCR、不调模型**；默认口径 |
| 加密 PDF / 加密 DOCX | `parse.no_content` | `warnings: encrypted_document`；`detail=encrypted` | 不请求密码、不破解 |
| 损坏 PDF / 非法 ZIP / 缺 `document.xml` | `parse.no_content` | `warnings: corrupt_document` | 不返回半页正文 |
| 未知/不支持格式（`.doc`/RTF/ODT/EPUB） | `parse.no_content` | `warnings: unsupported_format` | 不按 HTML 兜底 |
| 标题全部候选为空且文件名主干为空 | `parse.title_missing` | 无 | 三格式共用 |
| 置信度低于 `min_confidence` | `parse.extraction_below_threshold` | `confidence` + `stats` | 沿用 T-09 |
| 选项越界 / 未登记 | `parse.invalid_option` | `detail=字段名` | T-09 的参数码，不计入 8 个解析码 |

## 6.2 新增码候选（仅开放问题，不生效）

| 候选码 | 理由 | 是否破坏 T-09 的 9 变体口径 | 状态 |
| --- | --- | --- | --- |
| `parse.unsupported_format` | 未知格式与“无正文”语义不同，便于上层提示“不支持该文件” | **是**：9 → 10，且破坏 `SC3-E-58` 的封闭集合 | `SC4-Q-06` 待裁决 |
| `parse.encrypted_document` | 加密是可诊断的输入状态，不是“正文为空” | **是**：9 → 11 | `SC4-Q-06` 待裁决 |
| `parse.corrupt_document` | 损坏是可诊断的输入状态，便于重试/提示 | **是**：9 → 12 | `SC4-Q-06` 待裁决 |
| `parse.scanned_document` | 扫描件需要上层 OCR，专用码比 `no_content` 更明确 | **是**：9 → 13 | `SC4-Q-06` 待裁决 |

> 若 `SC4-Q-06` 裁决为“新增”，必须同步提升 `contract_version`、登记到 T-09 的失败码封闭条款修订、并在 T-09/T-10 的用例中断言新变体；**本规格默认不新增**。

---

# 7. 数据约束

## 7.1 解析请求（ParseRequest）

1. **document_bytes**：必填；PDF/DOCX/Markdown 原始字节；0 字节返回 `empty_input`；不做前置转码。
2. **content_type**：可选；长度 ≤ 128 字符；只用于格式声明与冲突告警，不覆盖字节嗅探。
3. **format_hint**：可选；长度 ≤ 255 字符；仅作提示，不得单独决定格式。
4. **url**：可选；仅作元数据回填；不得用于网络访问或格式分派。
5. **options**：必填（缺省用默认值）；T-10 新增字段见 §7.4；未登记字段或越界值 → `invalid_option`。

## 7.2 元数据（Metadata）

1. **title**：成功时必填；去除首尾空白后 1–500 Unicode 字符；PDF 按“信息字典 > XMP > 文件名主干”，DOCX 按 `core.xml` 标题 > 首个 Heading > 文件名主干，Markdown 按首个 H1 > 文件名主干。
2. **byline**：可选；0–100 字符；PDF 取信息字典/XMP 作者，DOCX 取 `core.xml` 作者，Markdown 取 front matter（若启用）或可见作者行；不得为“匿名”。
3. **published_at**：可选；`YYYY-MM-DD` 或 `YYYY-MM-DDTHH:MM:SS(Z|±HH:MM)`；保留原偏移；不可解析则 `None` + 告警。
4. **language**：必填；BCP-47 子集；缺失写 `und`；统一小写。

## 7.3 正文块（Block）

1. **kind**：必填；七类之一（`Heading`/`Paragraph`/`ListItem`/`Quote`/`CodeBlock`/`Footnote`/`TableRow`）。
2. **text**：必填；0–1,048,576 字符；非 `CodeBlock` 的块去空白后非空；`CodeBlock` 允许空行但不得全为空白。
3. **level**：仅 `Heading`；1–6；其他类型必须为 `None`。
4. **ordered**：仅 `ListItem`；布尔；其他类型必须为 `None`。
5. **lang**：仅 `CodeBlock`；可选；≤ 32 字符；来自 Markdown 围栏信息串。
6. **cells**：仅 `TableRow`；1–64 个单元格；每个 ≤ 4,096 字符。
7. **顺序**：PDF 按阅读顺序，DOCX/Markdown 按源文档顺序；同一位置不得重复块。

## 7.4 解析选项（ParseOptions）的 T-10 扩展

| 字段 | 默认 | 允许范围 | 越界行为 | 说明 |
| --- | --- | --- | --- | --- |
| `max_pdf_pages` | 500 | 1..=2,000 | `invalid_option` | PDF 页数上限 |
| `max_chars_per_page` | 200,000 | 1..=1,000,000 | `invalid_option` | 单页字符上限 |
| `min_text_layer_chars_per_page` | 20 | 0..=10,000 | `invalid_option` | 扫描页判定阈值 |
| `min_text_coverage` | 0.02 | 0.00..=1.00 | `invalid_option` | 页面文本覆盖率阈值 |
| `max_docx_uncompressed_bytes` | 67,108,864 | 1..=268,435,456 | `invalid_option` | DOCX 解压后总字节 |
| `max_docx_compression_ratio` | 100 | 1..=1,000 | `invalid_option` | 压缩比上限 |
| `max_docx_entries` | 10,000 | 1..=100,000 | `invalid_option` | ZIP 条目数上限 |
| `enable_md_front_matter` | `false` | 布尔 | 类型错误即拒绝 | 是否解析 front matter（`SC4-Q-08`） |

> 新增字段必须可选且有默认值（`SC4-E-08` 的兼容条款）；是否把 `min_text_coverage` 用整数万分比表示，列为设计阶段决策，但**业务语义必须可复算**。

## 7.5 统计（Stats）的 T-10 扩展

1. **format**：必填；`pdf`/`docx`/`markdown` 之一；未知格式不进入成功结果。
2. **page_count**：PDF 必填；其他格式为 `0`。
3. **scan**：可选；含 `needs_ocr`、`scanned_page_count`、`text_layer_chars`、`unmapped_glyph_count`；非 PDF 为 `None`。
4. **docx_uncompressed_bytes**：可选；DOCX 解压后总字节；非 DOCX 为 `None`。
5. **T-09 十项统计**：`input_bytes`/`node_count`/`max_depth_seen`/`block_count`/`char_count`/`stripped_region_count`/`stripped_char_count`/`unknown_entity_count`/`truncated`/`metadata_sources` 保持语义不变；T-10 只新增可选字段，不改变既有字段定义。

---

# 8. 验收口径

> 本节为验收口径，不新增 EARS 条款。`SC4-A-01…SC4-A-12` 为 T-10 的通过判据；严格按“命令 + 退出码 + 计数”取证。**本轮只产出规格：`SC4-A-01` 与 `SC4-A-12` 的隔离项可核对；其余 10 项为实现阶段判据，不得写成“已验证”。**

## 8.1 验收清单

| # | 命令（草案） | 期望 | 证据形式 |
| --- | --- | --- | --- |
| SC4-A-01 | `grep -cE '^\| SC4-E-' docs/specs/sc_parser_docs/spec.md`；`grep -c '^| SC4-A-'`；块类型封闭用例 | 条款 = **45**；验收 = **12**；`unknown_block_kinds=0`；`unknown_code=0` | 计数行 + 断言输出 |
| SC4-A-02 | `cargo test -p sc-parser sc4_entry_` | PDF/DOCX/MD/未知格式各 ≥ 1 例；魔数优先；`source_variance=0`；三格式元数据字段一致 | 用例计数 + 逐例断言 |
| SC4-A-03 | `cargo test -p sc-parser sc4_pdf_text_` | 单栏文本 `text_match=true`；双栏 `order_hits=N/N`、`interleave=0`；标题与金标相等 | 逐页阅读顺序表 |
| SC4-A-04 | `cargo test -p sc-parser sc4_pdf_layout_` | 页眉/页脚/页码命中 0；三类 `reason` 各 ≥ 1；跨页段落 `merged_blocks=1` | 剥离记录 + 块数 |
| SC4-A-05 | `cargo test -p sc-parser sc4_pdf_scan_` | 扫描件 `needs_ocr=true`、`scanned_page_count=page_count`、`text` 为空；模型/网络命中 0 | 信号统计行 |
| SC4-A-06 | `cargo test -p sc-parser sc4_pdf_failure_`；`sc4_docx_failure_` | 加密/损坏/空页/超页数/zip 炸弹各自稳定失败；`partial_on_fail=0`；`tmp_writes=0` | 失败码 + 告警计数 |
| SC4-A-07 | `cargo test -p sc-parser sc4_docx_heading_` | 标题层级序列与金标相等；`level ∈ 1..=6`；标题不压平 | 标题序列表 |
| SC4-A-08 | `cargo test -p sc-parser sc4_docx_` | 列表/表格/脚注/alt/噪声五组断言全过；批注/删除修订/页眉页脚命中 0 | 分组计数 |
| SC4-A-09 | `cargo test -p sc-parser sc4_md_` | 标题/段落/列表/引用/代码/表格/脚注/链接/图片九组断言全过 | 分组计数 |
| SC4-A-10 | `cargo test -p sc-parser sc4_md_html_` | 脚本片段命中 0；标签剥离保留文本；`net_hits=0`；实体解码正确 | 安全断言输出 |
| SC4-A-11 | `cargo test -p sc-parser sc4_nf_`；`grep`/`cargo tree` 分项 | 确定性 `sha256` 单一；`panic_count=0`；零网络/零写/零模型；四项性能打印实测与预算 | 四行实测 + 九行 `hits=0` |
| SC4-A-12 | T-09 文件 sha256；`cmp` 镜像；`--list` 计数；依赖候选记录 | T-09 文件未改；镜像逐字节一致；T-09 113 例基线不变；T-10 `sc4_` 用例 ≥ 12；候选 ≥ 3 | 哈希表 + 计数行 |

## 8.2 命令草案与 `--list` 计数目标

```bash
# T-10 全量（用例统一前缀 sc4_）
cargo test -p sc-parser sc4_

# 按能力过滤
cargo test -p sc-parser sc4_entry_
cargo test -p sc-parser sc4_pdf_text_
cargo test -p sc-parser sc4_pdf_layout_
cargo test -p sc-parser sc4_pdf_scan_
cargo test -p sc-parser sc4_pdf_failure_
cargo test -p sc-parser sc4_docx_heading_
cargo test -p sc-parser sc4_docx_
cargo test -p sc-parser sc4_md_
cargo test -p sc-parser sc4_md_html_
cargo test -p sc-parser sc4_nf_

# 计数目标（实现阶段填真实 N）
cargo test -p sc-parser -- --list | grep -c 'sc4_'
```

- **计数口径**：`SC4-A-01…SC4-A-12` 每项至少 1 个用例 → T-10 登记数 **N ≥ 12**；`--list` 总数 = T-09 记录的 **115** + N。N 的最终值由第二阶段 `tasks.md` 锁定，本规格只给下限，**不得预填实测值**。
- **过滤名约定**：所有 T-10 用例名以 `sc4_` 开头；T-09 用例保持 `test_` 前缀，二者不混用。
- **RT-03 快照**：沿用 T-09 的“块序列 `sha256` + 金标 JSON”口径，不引入第三方快照库；`fixtures/docs/expected/*.json` 的 `expected_block_sha256` 由实现产出、人工核对后写入。

## 8.3 RT-03 四条 → SC4-A 映射

| RT-03 原文（`development.md:172`） | 本规格口径（用户已裁决） | 主验收 | 支撑验收 |
| --- | --- | --- | --- |
| 双栏论文 PDF → 双栏阅读顺序正确 | 双栏先左后右；页眉/页脚/页码剥离；跨页段落合并 | `SC4-A-03` | `SC4-A-04`、`SC4-A-06` |
| 扫描件 PDF → “走多模态且返回正文” | **改为**只检测无文本层，返回 `needs_ocr=true` + 统计；**不调模型、不 OCR、不联网**；多模态由上层负责 | `SC4-A-05` | `SC4-A-11` |
| DOCX → 保留标题层级 | `Heading.level = 1..6` 映射；列表/表格/脚注/alt 一并验收 | `SC4-A-07` | `SC4-A-08` |
| MD → 快照 | CommonMark/GFM 子集；块序列 `sha256` 比对；HTML 片段安全边界 | `SC4-A-09` | `SC4-A-10` |

> 说明：RT-03 第 2 条的“返回正文”与 `architecture.md` §2 A6“不调用模型”冲突，已由用户裁决为“本层只检测并返回信号”。RT-03 的通过定义应相应修订为“扫描件返回明确 OCR 信号且不调模型”，该修订**由上层/主线在后续阶段回写**，本规格不改 `docs/development.md`。

## 8.4 通过定义

1. **实现阶段必过**：`SC4-A-02…SC4-A-11` 全部通过，`SC4-A-01` 与 `SC4-A-12` 的计数/隔离项通过，方可判定 T-10 达成。
2. **本轮判据**：本轮只写规格，`SC4-A-01`（条款计数）与 `SC4-A-12`（隔离核对与镜像）可核对；其余 10 项标记“未开始”，不得写成“已验证”。
3. **不得提前标完成**：任一项未通过或未验证，T-10 状态必须保持“未开始/进行中”；本规格**不修改** `docs/todo.md`（T-10 的第 60 行由编码阶段回填）。
4. **fixture 成立前提**：`fixtures/docs/rt03/` 的 PDF/DOCX/MD 样例与 `expected/*.json` 全部就位，人工签署完成；缺一即 RT-03“未成立”，不得用内联最小样例冒充“真实文档”。
5. **证据等级**：每条验收必须区分“本机实测 / 仅 CI / 未验证”；不得用 `cargo check` 冒充测试通过。

## 8.5 异常场景

1. **解析库不可用**
   a. 触发条件：第二阶段无外网、无法拉取 PDF/DOCX/MD 库。
   b. 系统行为：T-10 记“阻塞”，不得先斩后奏引入未裁决依赖；可先做格式嗅探与 Markdown 手写子集，但必须在报告中登记范围缩减。
   c. 用户感知：阻塞清单 + 需要的裁决项。
2. **扫描件 fixture 缺失**
   a. 触发条件：`fixtures/docs/rt03/` 无扫描件 PDF。
   b. 系统行为：`SC4-A-05` 记“未开始”；不得用普通 PDF 冒充扫描件。
   c. 用户感知：缺口 + 建样例集清单。
3. **T-09 基线漂移**
   a. 触发条件：T-10 为复用 `Stats` 而修改 T-09 既有字段。
   b. 系统行为：违反 `SC4-E-40`，隔离验收失败。
   c. 用户感知：T-09 sha256 不一致 + 113 例基线变化。

---

# 9. 开放问题

| 编号 | 问题 | 默认口径（未裁决时按此编写） | 需用户裁决的影响 |
| --- | --- | --- | --- |
| **SC4-Q-01** | 统一入口是否复用 `ParseRequest.html_bytes` 作为通用字节载体，还是新增 `document_bytes`/`format_hint` 字段？ | 复用 `html_bytes` 字段名，语义扩展为“待解析字节”；新增可选 `format_hint` | 若要求改名字段：破坏 T-09 既有调用方，需提升 `contract_version` 主版本 |
| **SC4-Q-02** | 扫描件信号形态：`no_content + warning + stats`、成功空正文、还是新增 `scanned_document` 码？ | `no_content + scanned_pdf warning + stats.scan` | 若要求“成功 + 空正文”：违反 T-09 “成功至少 1 块”，需改 `ParseDocument` 约束 |
| **SC4-Q-03** | DOCX 修订/批注：删除修订是否排除、插入修订是否保留、批注是否进入正文或脚注？ | 排除删除修订与批注；保留插入文本但去标记 | 若要求批注入正文：需新增块类型或段落前缀，破坏七类块封闭 |
| **SC4-Q-04** | 双栏排序验收强度：块序列 `sha256` 精确比对、阅读顺序锚点命中、还是人工抽检？是否要求 3 栏？ | 2 栏 + 阅读顺序锚点 + 块序列 `sha256`；3 栏列后续 | 若要求 3 栏：需新增栏聚类规则与 fixture，验收强度上升 |
| **SC4-Q-05** | 解压炸弹上限：解压后总字节、单部件字节、压缩比、条目数各取多少？ | 64 MiB / 100:1 / 10,000 条目（§7.4） | 若调低：大 DOCX 可能被拒；若调高：资源风险上升 |
| **SC4-Q-06** | 是否新增 `unsupported_format`/`encrypted_document`/`corrupt_document`/`scanned_document` 四个失败码？ | **不新增**，复用 `no_content` + 告警 | 新增会使 T-09 的 9 变体变为 13，破坏 `SC3-E-58` 的封闭集合，需提升 `contract_version` |
| **SC4-Q-07** | Markdown HTML 片段：剥离标签保留文本、整段保留原文、还是整段丢弃？ | 剥离脚本与标签，保留文本；不执行、不联网 | 若要求保留原文：安全问题与“不执行脚本”冲突；若丢弃：正文可能缺失 |
| **SC4-Q-08** | Markdown front matter：解析 YAML/TOML 元数据、剥离不解析、还是作为正文？ | 默认不解析；`enable_md_front_matter=false` 时按普通文本处理（建议剥离，`SC4-Q-08` 待裁决） | 若解析：需新增最小 YAML/TOML 扫描器与安全约束；若作为正文：会产生噪声块 |
| **SC4-Q-09** | PDF 加密但空密码可解密：继续解析还是统一失败？ | 空密码可解密则继续；否则失败 | 若统一失败：部分“仅权限加密”的论文无法解析 |
| **SC4-Q-10** | PDF/DOCX 标题缺失：用文件名主干兜底，还是返回 `title_missing`？ | 文件名主干兜底；主干为空才失败 | 若要求严格：无标题文档大量失败；若兜底：标题可能不是文档内标题 |
| **SC4-Q-11** | PDF 页数/单页字符/输出字符上限的具体数值是否认可（500 页 / 200,000 / 2,000,000）？ | 认可 §7.4 默认值 | 若调整：需同步 `SC4-A-06` 与 `SC4-E-20` |
| **SC4-Q-12** | DOCX 脚注编号：按引用出现顺序重编 1..N，还是保留原内部 id？ | 按引用顺序重编 | 若保留原 id：编号可能跳号，`Footnote` 顺序验收需改写 |
| **SC4-Q-13** | PDF/DOCX/Markdown 解析库的最终选型、版本、许可证、MSRV、传递依赖数？ | **不选型、不锁版本**；第二阶段实测裁决 | 决定 `Cargo.toml`、白名单、`deny.toml`、CI；未裁决前不得写依赖 |

---

# 10. 缺口登记

| 编号 | 缺口 | 现状 | 影响 |
| --- | --- | --- | --- |
| **SC4-G-01** | T-10 无任何规格/设计/任务文档 | 本文件为首版规格；无 `design.md`、`tasks.md`、`report.md` | 实现阶段必须另起设计与任务拆解 |
| **SC4-G-02** | `fixtures/docs/` 不存在 | `fixtures/` 下只有 `web/`（T-09 的 10 页 + 边界） | RT-03 无样例，`SC4-A-03…A-05`、`A-07…A-09` 无法成立 |
| **SC4-G-03** | RT-03 的“扫描件走多模态返回正文”与 A6“不调模型”冲突 | 用户已裁决本层只检测并返回信号 | `docs/development.md` 的 RT-03 原文尚未回写；需主线后续修订 |
| **SC4-G-04** | PDF/DOCX/Markdown 解析库未选型、未实测 | 无 `Cargo.toml` 变更，无版本/K/许可证/MSRV 证据 | 实现可能受阻；依赖治理与 `deny.toml` 结论待补 |
| **SC4-G-05** | 库的 MSRV 未知 | workspace 当前 MSRV 1.89（`development.md` §1） | 若候选库 MSRV > 1.89，需降版本或升 MSRV（属 T-06 范围） |
| **SC4-G-06** | 扫描件/加密/损坏缺少专用失败码 | 默认复用 `no_content` + 告警 | 诊断粒度不足；新增码会破坏 T-09 的 9 变体口径（`SC4-Q-06`） |
| **SC4-G-07** | 真实文档样本覆盖为零 | 尚无 `fixtures/docs/` | RT-03 只能证明“结构等价样例”，不能证明“对真实文档全集” |
| **SC4-G-08** | T-10 对 T-09 `Stats`/`ParseOptions` 的扩展可能影响 T-09 的 113 例 | 本规格只用可选字段；T-09 未复核 | 若实现改既有字段语义，T-09 回归可能红；需在 `SC4-A-12` 拦截 |

---

# 附录 A EARS 条款索引（唯一计数口径：45 条）

| 编号 | 类型 | 条款摘要 | 章节 | 验收 |
| --- | --- | --- | --- | --- |
| SC4-E-01 | 普遍型 | 三种格式的单文档时延与内存预算 | §5.1 | SC4-A-11 |
| SC4-E-02 | 异常型 | 超限须记录实测并判未通过 | §5.1 | SC4-A-11 |
| SC4-E-03 | 状态型 | 同输入同选项输出逐字节一致 | §5.2 | SC4-A-11 |
| SC4-E-04 | 普遍型 | 上限内不 panic / 不 OOM | §5.2 | SC4-A-11 |
| SC4-E-05 | 异常型 | 错误路径不 panic、不用 unwrap | §5.2 | SC4-A-11 |
| SC4-E-06 | 普遍型 | 原始文档不落盘、store_raw 固定 false | §5.3 | SC4-A-11 |
| SC4-E-07 | 普遍型 | 请求载体复用与可选格式提示 | §4.1 | SC4-A-02 |
| SC4-E-08 | 状态型 | 魔数优先的格式分派顺序 | §4.1 | SC4-A-02 |
| SC4-E-09 | 状态型 | 嗅探不依赖 URL/文件名 | §4.1 | SC4-A-02 |
| SC4-E-10 | 普遍型 | 三格式统一输出契约 | §4.1 | SC4-A-02 |
| SC4-E-11 | 异常型 | 成功失败互斥、不返回半成品 | §4.1 | SC4-A-11 |
| SC4-E-12 | 普遍型 | PDF 文本层提取与未映射字形 | §4.2 | SC4-A-03 |
| SC4-E-13 | 普遍型 | 双栏先左后右、跨栏不交错 | §4.2 | SC4-A-03 |
| SC4-E-14 | 普遍型 | 页眉/页脚/页码剥离 | §4.2 | SC4-A-04 |
| SC4-E-15 | 事件型 | 跨页段落合并 | §4.2 | SC4-A-04 |
| SC4-E-16 | 异常型 | 扫描件只检测并返回信号 | §4.2 | SC4-A-05 |
| SC4-E-17 | 异常型 | 加密 PDF 失败口径 | §4.2 | SC4-A-06 |
| SC4-E-18 | 异常型 | 损坏/空页 PDF 失败口径 | §4.2 | SC4-A-06 |
| SC4-E-19 | 可选型 | PDF 元数据优先级与标题兜底 | §4.2 | SC4-A-03 |
| SC4-E-20 | 异常型 | PDF 页数与输出上限 | §4.2 | SC4-A-06 |
| SC4-E-21 | 普遍型 | DOCX 正文提取 | §4.3 | SC4-A-07 |
| SC4-E-22 | 普遍型 | DOCX 标题层级 1..6 映射 | §4.3 | SC4-A-07 |
| SC4-E-23 | 普遍型 | DOCX 列表与有序性 | §4.3 | SC4-A-08 |
| SC4-E-24 | 普遍型 | DOCX 表格线性化 | §4.3 | SC4-A-08 |
| SC4-E-25 | 可选型 | DOCX 脚注引用与定义 | §4.3 | SC4-A-08 |
| SC4-E-26 | 可选型 | DOCX 图片 alt 保留与装饰丢弃 | §4.3 | SC4-A-08 |
| SC4-E-27 | 普遍型 | DOCX 批注/修订/页眉页脚排除 | §4.3 | SC4-A-08 |
| SC4-E-28 | 异常型 | DOCX 包安全与失败口径 | §4.3 | SC4-A-06 |
| SC4-E-29 | 事件型 | Markdown ATX/Setext 标题 | §4.4 | SC4-A-09 |
| SC4-E-30 | 普遍型 | Markdown 段落与硬换行 | §4.4 | SC4-A-09 |
| SC4-E-31 | 普遍型 | Markdown 列表与有序性 | §4.4 | SC4-A-09 |
| SC4-E-32 | 普遍型 | Markdown 引用 | §4.4 | SC4-A-09 |
| SC4-E-33 | 事件型 | Markdown 围栏代码块 | §4.4 | SC4-A-09 |
| SC4-E-34 | 普遍型 | Markdown 表格 | §4.4 | SC4-A-09 |
| SC4-E-35 | 可选型 | Markdown 脚注 | §4.4 | SC4-A-09 |
| SC4-E-36 | 异常型 | Markdown HTML 片段安全边界 | §4.4 | SC4-A-10 |
| SC4-E-37 | 普遍型 | Markdown 链接/图片/强调文本化 | §4.4 | SC4-A-09 |
| SC4-E-38 | 普遍型 | 七类块封闭 | §4.5 | SC4-A-01 |
| SC4-E-39 | 普遍型 | 元数据结构统一 | §4.5 | SC4-A-02 |
| SC4-E-40 | 普遍型 | 不改 T-09 的 113 例与 RT-01 口径 | §4.5 | SC4-A-12 |
| SC4-E-41 | 普遍型 | T-10 用例独立编号 `sc4_` | §4.5 | SC4-A-01 |
| SC4-E-42 | 普遍型 | 零网络/零写/零模型/零时钟 | §4.5 | SC4-A-11 |
| SC4-E-43 | 普遍型 | 日志内容截断 32 字符 | §4.5 | SC4-A-11 |
| SC4-E-44 | 可选型 | 依赖候选与七项选型准则 | §4.5 | SC4-A-12 |
| SC4-E-45 | 普遍型 | 失败码复用优先与新增裁决 | §4.5 | SC4-A-01 |

**类型分布（合计 45）**

| 类型 | 数量 | 编号 |
| --- | --- | --- |
| 普遍型（The） | 25 | SC4-E-01, 04, 06, 07, 10, 12, 13, 14, 21, 22, 23, 24, 27, 30, 31, 32, 34, 37, 38, 39, 40, 41, 42, 43, 45 |
| 异常型（If） | 9 | SC4-E-02, 05, 11, 16, 17, 18, 20, 28, 36 |
| 事件型（When） | 3 | SC4-E-15, 29, 33 |
| 状态型（While） | 3 | SC4-E-03, 08, 09 |
| 可选型（Where） | 5 | SC4-E-19, 25, 26, 35, 44 |

> 计数校验：25 + 9 + 3 + 3 + 5 = 45，与附录 A 的 45 行一一对应。

---

# 附录 B RT-03 覆盖矩阵

| RT-03 子项 | 输入 | 期望（本规格口径） | 主验收 | 支撑 |
| --- | --- | --- | --- | --- |
| 双栏论文 PDF | `fixtures/docs/rt03/paper_two_column.pdf` | 左栏→右栏；页眉/页脚/页码不入正文；跨页段落合并；块序列 `sha256` 与金标一致 | SC4-A-03 | SC4-A-04、A-06 |
| 扫描件 PDF | `fixtures/docs/rt03/scanned.pdf` | `needs_ocr=true`、`scanned_page_count=page_count`、`text` 空；不调模型/不联网 | SC4-A-05 | SC4-A-11 |
| DOCX | `fixtures/docs/rt03/course_notes.docx` | `Heading.level` 序列与金标一致；列表/表格/脚注/alt/噪声五组通过 | SC4-A-07 | SC4-A-08 |
| Markdown | `fixtures/docs/rt03/notes.md` | 标题/段落/列表/引用/代码/表格/脚注/链接/图片九组通过；HTML 安全边界 | SC4-A-09 | SC4-A-10 |

> `fixtures/docs/` 当前不存在；上表路径是**实现阶段目标路径**，不是已存在文件。

---

# 附录 C 依赖候选与对比维度（第二阶段实测裁决）

> 本节只登记**候选与准则**，**不锁定版本、不写 Cargo.toml、不给出选型结论**。版本、许可证、MSRV、传递依赖数、性能，全部由第二阶段实测填写。

| 领域 | 候选（3–5 个） | 定位 | 备注 |
| --- | --- | --- | --- |
| PDF | `pdf-extract` | 文本抽取 | 需实测双栏顺序、字体映射、许可证、MSRV |
| PDF | `lopdf` | 低层对象/内容流 | 需自建阅读顺序与文本布局；依赖面待实测 |
| PDF | `pdfium-render` | C 绑定渲染/取文 | **非纯 Rust**，与“纯 Rust 优先”冲突；需裁决 |
| PDF | `mupdf` / `pdf-rs` | 渲染/解析候选 | 许可证与 MSRV 未实测 |
| DOCX | `docx-rs` | OOXML 读写 | 需确认是否支持读取标题样式、脚注、表格 |
| DOCX | `zip` + `quick-xml` | 解压 + XML 解析组合 | 纯 Rust 面较好；需自建 OOXML 语义层 |
| DOCX | `roxmltree` + `zip` | 只读 XML + 解压 | 需实测大文档内存与命名空间处理 |
| Markdown | `pulldown-cmark` | CommonMark 解析 | 需实测 GFM 表格/脚注扩展、MSRV、许可证 |
| Markdown | `comrak` | CommonMark + GFM | 功能全；传递依赖与体积待实测 |
| Markdown | `markdown-rs` | CommonMark 解析 | 需实测性能与扩展支持 |

**七项对比维度（每候选必填）**

1. 功能覆盖：PDF 文本层/双栏/加密检测；DOCX 标题/列表/表格/脚注/alt；MD 表格/脚注/HTML。
2. 许可证：必须 ⊆ `deny.toml` 的 allow 列表（MIT / Apache-2.0 / Apache-2.0 WITH LLVM-exception / BSD-2-Clause / BSD-3-Clause / ISC / Unicode-3.0 / Zlib）；不在列表内需单独裁决。
3. MSRV：必须 ≤ workspace 的 MSRV（当前 `development.md` 记录 1.89）；超限需降版本或升 MSRV。
4. 传递依赖数量 K：必须实测，不得估算；登记到 `EXTERNAL_DEPENDENCY_WHITELIST`，`owner_task="T-10"`。
5. 纯 Rust 优先：C 绑定（如 pdfium/mupdf）需额外裁决；不得引入需要系统库或运行时的依赖。
6. 维护活跃度：最近发布、issue 响应、安全公告记录。
7. 安全面：是否暴露 unsafe、是否解析外部实体、是否支持远程资源、是否有已知 advisory。

> 裁决记录必须在第二阶段 `design.md`/`report.md` 中逐项填写实测值；**本规格不预填版本号、不预填 K、不预填 SPDX**。

---

# 附录 D 本轮隔离核对

| 核对项 | 方法 | 结果 |
| --- | --- | --- |
| T-10 规格不存在 | `ls docs/specs/sc_parser_docs` | 不存在（本文件创建） |
| T-09 镜像 | `cmp docs/specs/sc_parser/{spec,design,tasks}.md ↔ .codeartsdoer/specs/sc_parser/` | 三件均无输出（一致） |
| T-09 `report.md` 无镜像 | `ls .codeartsdoer/specs/sc_parser/` | 只有 `spec/design/tasks`，与 T-09 报告口径一致 |
| `fixtures/docs/` 不存在 | `find fixtures -maxdepth 2 -type d` | 只有 `fixtures/web/` |
| 未改 T-09 文档 | 本规格只写 `docs/specs/sc_parser_docs/` 与其镜像 | 未写 `docs/specs/sc_parser/**`、`.codeartsdoer/specs/sc_parser/**` |
| 未写代码/未跑测试 | 本轮只调用读写与 `cmp`/`ls`/`wc`/`sha256` | 未写 `.rs`/`Cargo.toml`，未执行 `cargo`/测试 |

**本轮不动清单**：`docs/specs/sc_parser/**`、`.codeartsdoer/specs/sc_parser/**`、`docs/todo.md`、`docs/development.md`、`docs/architecture.md`、`docs/user-guide.md`、`crates/**`、`Cargo.toml`、`Cargo.lock`、`deny.toml`、`justfile`、`scripts/**`。

---

# 附录 E 编写期自检（落盘后复核）

| 核对项 | 方法 | 目标 |
| --- | --- | --- |
| 条款编号连续 | `grep -cE '^\| SC4-E-' docs/specs/sc_parser_docs/spec.md` | 45 |
| 类型分布一致 | 附录 A 类型列分项计数 | 25 / 9 / 3 / 3 / 5 = 45 |
| 正文条款与附录一一对应 | 抽取正文 `（SC4-E-NN）` 与附录 A 编号做集合差 | 差集为空 |
| 验收项连续 | `grep -c '^| SC4-A-'` | 12 |
| 与 T-09 编号空间隔离 | 检索 `SC3-E-` / `SC3-A` 是否被重新定义 | 0 条新定义；仅引用 |
| 未声称已验证 | 检索“已验证/已通过/已实测” | 仅出现在禁止性/否定表述中（如“不得写成已验证”），无肯定断言；T-09 记录明确标注“未复核” |
| 镜像逐字节一致 | `cmp docs/specs/sc_parser_docs/spec.md .codeartsdoer/specs/sc_parser_docs/spec.md` | 无输出 |
| 未改 T-09 文件 | 落盘前后 sha256 对照 | 一致 |