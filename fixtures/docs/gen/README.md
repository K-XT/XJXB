# fixtures/docs 生成说明

本目录只放生成命令与基线记录；生成器位于 `scripts/fixtures_docs/`。

## 约束

- 全部样例为**自建合成**，不抓取、不引用真实受版权文档。
- 生成器只使用 Python 标准库，不联网、不写临时文件。
- 每个样例有大小上限，总量不超过 2 MiB。

## 命令

```zsh
cd "$(git rev-parse --show-toplevel)"
python3 -B scripts/fixtures_docs/make_md.py
```

PDF/DOCX 生成器随后补齐；当前尚未生成加密样例与 RT-03 二进制样例。

## 红线

- 不出现 API 密钥或其字段名。
- 不出现绝对主目录路径。
- 不出现云模型私有目录。
- 不生成 JavaScript 文件；HTML 片段只作为 Markdown 文本样例。