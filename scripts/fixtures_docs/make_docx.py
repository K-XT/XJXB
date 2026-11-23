"""生成 DOCX 样例：course_notes.docx、missing_document.docx、zip_bomb.docx。

只使用标准库；不联网、不写临时文件。
"""

from pathlib import Path
import zipfile

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "fixtures" / "docs"
RT03 = DOCS / "rt03"
EDGE = DOCS / "edge"

CONTENT_TYPES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
<Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
<Override PartName="/word/numbering.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.numbering+xml"/>
<Override PartName="/word/footnotes.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.footnotes+xml"/>
<Override PartName="/docProps/core.xml" ContentType="application/vnd.openxmlformats-package.core-properties+xml"/>
</Types>"""

RELS = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties" Target="docProps/core.xml"/>
</Relationships>"""

STYLES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:style w:styleId="H1"><w:name w:val="heading 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style>
<w:style w:styleId="H2"><w:name w:val="heading 2"/><w:pPr><w:outlineLvl w:val="1"/></w:pPr></w:style>
<w:style w:styleId="H3"><w:name w:val="heading 3"/><w:pPr><w:outlineLvl w:val="2"/></w:pPr></w:style>
<w:style w:styleId="T1"><w:name w:val="标题 1"/><w:pPr><w:outlineLvl w:val="0"/></w:pPr></w:style>
<w:style w:styleId="T2"><w:name w:val="标题 2"/><w:pPr><w:outlineLvl w:val="1"/></w:pPr></w:style>
<w:style w:styleId="T3"><w:pPr><w:outlineLvl w:val="2"/></w:pPr></w:style>
<w:style w:styleId="L1"><w:name w:val="List"/><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr></w:style>
<w:style w:styleId="L2"><w:name w:val="List"/><w:pPr><w:numPr><w:ilvl w:val="1"/><w:numId w:val="1"/></w:numPr></w:pPr></w:style>
</w:styles>"""

NUMBERING = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:numbering xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:abstractNum w:abstractNumId="1">
<w:lvl w:ilvl="0"><w:numFmt w:val="decimal"/></w:lvl>
<w:lvl w:ilvl="1"><w:numFmt w:val="bullet"/></w:lvl>
</w:abstractNum>
<w:num w:numId="1"><w:abstractNumId w:val="1"/></w:num>
</w:numbering>"""

FOOTNOTES = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:footnotes xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
<w:footnote w:id="-1"><w:p><w:r><w:t>separator</w:t></w:r></w:p></w:footnote>
<w:footnote w:id="1"><w:p><w:r><w:t>第一条脚注定义</w:t></w:r></w:p></w:footnote>
<w:footnote w:id="2"><w:p><w:r><w:t>第二条脚注定义</w:t></w:r></w:p></w:footnote>
</w:footnotes>"""

CORE = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
 xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:dcterms="http://purl.org/dc/terms/"
 xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<dc:title>课程笔记：增长模型</dc:title>
<dc:creator>xttian</dc:creator>
<dcterms:created xsi:type="dcterms:W3CDTF">2024-10-01T09:00:00Z</dcterms:created>
<dc:language>zh-CN</dc:language>
</cp:coreProperties>"""


def heading(style: str, text: str) -> str:
    return (
        f'<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr>'
        f'<w:r><w:t>{text}</w:t></w:r></w:p>'
    )


def list_item(style: str, level: str, text: str) -> str:
    return (
        '<w:p><w:pPr><w:pStyle w:val="' + style + '"/>'
        '<w:numPr><w:ilvl w:val="' + level + '"/><w:numId w:val="1"/></w:numPr></w:pPr>'
        '<w:r><w:t>' + text + '</w:t></w:r></w:p>'
    )


def table() -> str:
    rows = []
    for row in range(3):
        cells = []
        for column in range(3):
            if row == 1 and column == 1:
                merge = '<w:tcPr><w:vMerge w:val="continue"/><w:gridSpan w:val="2"/></w:tcPr>'
                text = ""
            else:
                merge = ""
                text = f"r{row + 1}c{column + 1}"
            cells.append(f"<w:tc>{merge}<w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>")
        rows.append("<w:tr>" + "".join(cells) + "</w:tr>")
    return "<w:tbl>" + "".join(rows) + "</w:tbl>"


def document() -> str:
    body = [
        heading("H1", "课程笔记总览"),
        heading("H2", "增长模型"),
        heading("T3", "漏斗拆解"),
        heading("T2", "渠道对比"),
        heading("T1", "结论"),
        list_item("L1", "0", "有序列表第一项"),
        list_item("L1", "0", "有序列表第二项"),
        list_item("L2", "1", "无序嵌套项"),
        table(),
        '<w:p><w:r><w:t>插入前文本</w:t></w:r>'
        '<w:ins><w:r><w:t>保留插入文本</w:t></w:r></w:ins>'
        '<w:del><w:r><w:delText>删除修订文本</w:delText></w:r></w:del>'
        '<w:r><w:vanish><w:t>隐藏文本</w:t></w:vanish></w:r>'
        '<w:r><w:commentReference w:id="0"/></w:r></w:p>',
        '<w:p><w:r><w:drawing><wp:docPr descr="增长漏斗示意图"/></w:drawing></w:r>'
        '<w:r><w:drawing><wp:docPr descr="logo"/></w:drawing></w:r></w:p>',
        '<w:p><w:r><w:t>脚注引用一</w:t></w:r><w:r><w:footnoteReference w:id="1"/></w:r>'
        '<w:r><w:t>脚注引用二</w:t></w:r><w:r><w:footnoteReference w:id="2"/></w:r></w:p>',
        '<w:sectPr><w:headerReference w:type="default" r:id="rId1"/></w:sectPr>',
    ]
    return (
        '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>'
        '<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">'
        "<w:body>" + "".join(body) + "</w:body></w:document>"
    )


def write_docx(path: Path, parts: dict[str, str]) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, content in parts.items():
            archive.writestr(name, content)


def main() -> None:
    write_docx(
        RT03 / "course_notes.docx",
        {
            "[Content_Types].xml": CONTENT_TYPES,
            "_rels/.rels": RELS,
            "word/document.xml": document(),
            "word/styles.xml": STYLES,
            "word/numbering.xml": NUMBERING,
            "word/footnotes.xml": FOOTNOTES,
            "docProps/core.xml": CORE,
        },
    )
    write_docx(
        EDGE / "missing_document.docx",
        {"[Content_Types].xml": CONTENT_TYPES},
    )
    zip_bomb = EDGE / "zip_bomb.docx"
    zip_bomb.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(zip_bomb, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("[Content_Types].xml", CONTENT_TYPES)
        archive.writestr("word/document.xml", b"\0" * (64 * 1024 * 1024))
    print("docx fixtures written")


if __name__ == "__main__":
    main()