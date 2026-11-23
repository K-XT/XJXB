"""生成 Markdown 样例：notes.md、invalid_utf8.md、front_matter.md。

只使用标准库；不联网、不写临时文件。
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "fixtures" / "docs"


def notes() -> str:
    lines = [
        "# 一级标题",
        "",
        "二级 Setext",
        "==========",
        "",
        "三级 Setext",
        "----------",
        "",
        "## 二级标题",
        "### 三级标题",
        "#### 四级标题",
        "##### 五级标题",
        "###### 六级标题",
        "",
        "第一段包含软换行与硬换行。",
        "软换行应折叠为空格。",
        "硬换行在此处。  ",
        "下一行保留换行。",
        "",
        "第二段用于验证普通段落边界。",
        "",
        "第三段包含链接与图片。",
        "[示例链接](https://example.invalid/a) 只保留文本。",
        "![增长漏斗示意图](https://example.invalid/b.png)",
        "![logo](https://example.invalid/logo.png)",
        "",
        "有序列表：",
        "",
        "1. 第一项",
        "2. 第二项",
        "   - 嵌套无序一",
        "   - 嵌套无序二",
        "3. 第三项",
        "",
        "无序列表：",
        "",
        "- 苹果",
        "- 香蕉",
        "",
        "> 引用第一行",
        "> 引用第二行",
        "> 引用第三行",
        "> > 嵌套引用",
        "",
        "```rust",
        "fn main() {",
        "        println!(\"indent kept\");",
        "",
        "}",
        "```",
        "",
        "| 列一 | 列二 | 列三 |",
        "| --- | --- | --- |",
        "| a1 | a2 | a3 |",
        "| b1 | b2 | b3 |",
        "| c1 | c2 |",
        "",
        "脚注引用一[^n1]。",
        "",
        "脚注引用二[^n2]。",
        "",
        "[^n1]: 第一条脚注定义",
        "[^n2]: 第二条脚注定义",
        "",
        "<script>alert(1)</script>",
        "",
        "<b>粗体</b> 与 &amp; 实体。",
        "",
    ]
    return "\n".join(lines)


def main() -> None:
    (DOCS / "rt03").mkdir(parents=True, exist_ok=True)
    (DOCS / "edge").mkdir(parents=True, exist_ok=True)
    (DOCS / "expected").mkdir(parents=True, exist_ok=True)
    (DOCS / "gen").mkdir(parents=True, exist_ok=True)

    (DOCS / "rt03" / "notes.md").write_text(notes(), encoding="utf-8")
    (DOCS / "edge" / "invalid_utf8.md").write_bytes(b"# bad\n\x80\x80")
    (DOCS / "edge" / "front_matter.md").write_text(
        "---\ntitle: 样例\n---\n\n# 正文标题\n\nfront matter 默认按普通文本保留。\n",
        encoding="utf-8",
    )
    print("markdown fixtures written")


if __name__ == "__main__":
    main()