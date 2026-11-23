"""生成 RT-03 PDF 与 edge 样例（不含加密三件）。

只使用标准库；不联网、不写临时文件。
"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOCS = ROOT / "fixtures" / "docs"
RT03 = DOCS / "rt03"
EDGE = DOCS / "edge"


def pdf_bytes(objects: list[bytes], root: int = 1) -> bytes:
    out = bytearray(b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n")
    offsets = [0]
    for index, body in enumerate(objects, start=1):
        offsets.append(len(out))
        out.extend(f"{index} 0 obj\n".encode("ascii"))
        out.extend(body)
        out.extend(b"\nendobj\n")
    xref = len(out)
    out.extend(f"xref\n0 {len(objects) + 1}\n".encode("ascii"))
    out.extend(b"0000000000 65535 f \n")
    for offset in offsets[1:]:
        out.extend(f"{offset:010d} 00000 n \n".encode("ascii"))
    out.extend(
        f"trailer\n<< /Size {len(objects) + 1} /Root {root} 0 R >>\nstartxref\n{xref}\n%%EOF\n".encode(
            "ascii"
        )
    )
    return bytes(out)


def stream(data: bytes, extra: str = "") -> bytes:
    dictionary = f"<< /Length {len(data)}{extra} >>".encode("ascii")
    return dictionary + b"\nstream\n" + data + b"\nendstream"


def font_object() -> bytes:
    return b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"


def text_content(lines: list[tuple[int, int, int, str]]) -> bytes:
    out = [
        b"BT",
        b"/F1 12 Tf",
    ]
    for x, y, size, text in lines:
        escaped = text.replace("\\", "\\\\").replace("(", "\\(").replace(")", "\\)")
        out.append(f"/F1 {size} Tf".encode("ascii"))
        out.append(f"1 0 0 1 {x} {y} Tm".encode("ascii"))
        out.append(f"({escaped}) Tj".encode("ascii"))
    out.append(b"ET")
    return b"\n".join(out)


def paper_two_column() -> bytes:
    page1 = [
        (72, 650, 18, "Advances in Synthetic Systems"),
        (72, 634, 12, "A. Author and B. Author"),
        (72, 618, 10, "Abstract: a synthetic two-column paper for parser validation."),
    ]
    for column_x, side in ((72, "Left"), (336, "Right")):
        offset = 0 if side == "Left" else -6
        for paragraph, ys in enumerate(((590, 576), (540, 526), (490, 476)), start=1):
            for line, y in enumerate(ys, start=1):
                text = f"{side} paragraph {paragraph} line {line} alpha beta gamma"
                if line == 2 and not (side == "Right" and paragraph == 3):
                    text += "."
                page1.append((column_x, y + offset, 12, text))
    page2 = []
    for paragraph, ys in enumerate(((590, 576), (540, 526), (490, 476)), start=1):
        for line, y in enumerate(ys, start=1):
            lead = "continuing" if paragraph == 1 else "Continuing"
            text = f"{lead} paragraph {paragraph} line {line} across the page"
            if line == 2:
                text += "."
            page2.append((72, y, 12, text))
    page1.append((72, 770, 8, "Journal of Synthetic Studies"))
    page1.append((72, 40, 8, "Synthetic Systems Preprint"))
    page1.append((72, 20, 8, "- 1 -"))
    page2.append((72, 770, 8, "Journal of Synthetic Studies"))
    page2.append((72, 40, 8, "Synthetic Systems Preprint"))
    page2.append((72, 20, 8, "- 2 -"))

    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 5 0 R >> >> /Contents 6 0 R >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /Font << /F1 5 0 R >> >> /Contents 7 0 R >>",
        font_object(),
        stream(text_content(page1)),
        stream(text_content(page2)),
    ]
    return pdf_bytes(objects)


def scanned() -> bytes:
    image = stream(
        b"\x00\x00\x00",
        " /Type /XObject /Subtype /Image /Width 1 /Height 1 /ColorSpace /DeviceRGB /BitsPerComponent 8",
    )
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im1 6 0 R >> >> /Contents 9 0 R >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im2 7 0 R >> >> /Contents 10 0 R >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Resources << /XObject << /Im3 8 0 R >> >> /Contents 11 0 R >>",
        image,
        image,
        image,
        stream(b"q 612 0 0 792 0 0 cm /Im1 Do Q"),
        stream(b"q 612 0 0 792 0 0 cm /Im2 Do Q"),
        stream(b"q 612 0 0 792 0 0 cm /Im3 Do Q"),
    ]
    return pdf_bytes(objects)


def corrupt() -> bytes:
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"null",
    ]
    return pdf_bytes(objects)


def deep_objects() -> bytes:
    deep = b"[" * 300 + b"0" + b"]" * 300
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R >>",
        stream(b"BT /F1 12 Tf 72 700 Td (deep) Tj ET"),
        deep,
    ]
    return pdf_bytes(objects)


def pages_501() -> bytes:
    kids = " ".join(f"{3 + index} 0 R" for index in range(501))
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        f"<< /Type /Pages /Kids [{kids}] /Count 501 >>".encode("ascii"),
    ]
    for _ in range(501):
        objects.append(b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>")
    return pdf_bytes(objects)


def main() -> None:
    RT03.mkdir(parents=True, exist_ok=True)
    EDGE.mkdir(parents=True, exist_ok=True)
    (RT03 / "paper_two_column.pdf").write_bytes(paper_two_column())
    (RT03 / "scanned.pdf").write_bytes(scanned())
    (EDGE / "corrupt.pdf").write_bytes(corrupt())
    (EDGE / "deep_objects.pdf").write_bytes(deep_objects())
    (EDGE / "pages_501.pdf").write_bytes(pages_501())
    (EDGE / "legacy.doc").write_bytes(b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1" + b"\0" * 504)
    print("pdf fixtures written")


if __name__ == "__main__":
    main()