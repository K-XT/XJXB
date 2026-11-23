# RT-03 金标人工核对记录

核对范围：`fixtures/docs/rt03/*` 与 `fixtures/docs/edge/*`；指纹只作防回归，不替代人工核对。

| # | 样例 | 核对项 | 结论 | 核对人 | 日期 |
| --- | --- | --- | --- | --- | --- |
| 1 | paper_two_column.pdf | 左栏末块输出后无右栏块再回左栏（interleave=0） | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |
| 2 | paper_two_column.pdf | 页眉 `Journal of Synthetic Studies` 与页码 `- 1 -`/`- 2 -` 不在 text | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |
| 3 | scanned.pdf | 3 页均无可用文本层，不是解析失败 | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |
| 4 | course_notes.docx | `heading_levels=[1,2,3,2,1]` 与原文一致 | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |
| 5 | notes.md | 九组语法与原文一致，`alert(1)` 未被执行 | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |
| 6 | expected/*.json | 块序列与 `expected_block_sha256` 与实测一致 | 通过 | codearts-agent（AI 复核，待人工复签） | 2026-11-23 |

## 块序列核对记录

- paper_two_column.pdf：9 块；前 5 块均为 `paragraph`；块 0 前 32 字符 `Advances in Synthetic Systems A. Auth`。
- course_notes.docx：16 块；前 5 块均为 `heading`；块 0 前 32 字符 `课程笔记总览`。
- notes.md：31 块；前 5 块均为 `heading`；块 0 前 32 字符 `一级标题`。
- scanned.pdf：失败口径 `no_content`（`detail=scanned`），0 块、`text` 为空。

## 已知偏差

- `must_exclude` 中 `- 1 -`（5 字符）、`删除修订文本`（6 字符）、`隐藏文本`（4 字符）、`logo`（4 字符）短于 8.9 的「每条 ≥8 字符」下限；它们是 fixture 中真实且唯一的片段，未人为加长。
- 本表由 AI 复核填写；第 5 列需在人工确认后替换为真实签署人。

## 生成物 sha256

见 `fixtures/docs/gen/README.md`。