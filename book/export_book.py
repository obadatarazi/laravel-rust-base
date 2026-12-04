#!/usr/bin/env python3
"""Export the book as PDF (via Google Chrome, headless) and EPUB 3.

Run after build_book.py:  python3 book/export_book.py
Outputs in book/: book.pdf, book.epub
"""
import html
import pathlib
import re
import shutil
import subprocess
import sys
import uuid
import zipfile

import build_book as b

BOOK = b.BOOK
CHROME = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
PRINT_CSS = """
@page{size:A5;margin:16mm 14mm 18mm 14mm}
body{font:10.5pt/1.55 Georgia,"Times New Roman",serif;color:#111;background:#fff}
.layout{display:block}nav{display:none}main{max-width:none;padding:0}
section.chapter{border:0;padding:0;margin:0;break-before:page}
section.chapter:first-of-type{break-before:auto}
h1{font-size:22pt}h2{font-size:16pt;margin-top:0}h3{font-size:12.5pt}
code{font-size:8.5pt;background:#f2f2f2}
pre{background:#f5f5f5;color:#111;border:1px solid #ddd;border-radius:4px;white-space:pre-wrap;word-break:break-word;font-size:7.8pt;line-height:1.35}
.codebar{background:#e9e9e9;color:#333;font-size:7.5pt}.codebar .copy{display:none}
.badge{color:#fff;font-size:7pt}
.codeblock{break-inside:avoid;border-color:#ccc}
table{font-size:9pt}th,td{border-color:#ccc}
.done-row{display:none}
h2,h3{break-after:avoid}
blockquote{background:#fafafa}
.codeblock pre{background:#1d2027;color:#e7e4dc;border:0}
.codebar{background:#15181e;color:#aab}
code.cmdline{background:#1d2027;color:#e7e4dc}
"""


def print_page(chapters):
    body = []
    for part, rel, text in chapters:
        chapter_id = "ch-" + pathlib.Path(rel).stem.split("-")[0]
        body.append(f'<section class="chapter" id="{chapter_id}">{b.convert(text, chapter_id)}</section>')
    cover = (
        '<section class="chapter" style="break-before:auto;text-align:center;padding-top:30%">'
        '<h1>From Zero to Hero</h1><p><strong>Rust and Laravel for Rust</strong></p></section>'
    )
    return (
        '<!DOCTYPE html><html lang="en"><head><meta charset="utf-8">'
        "<title>From Zero to Hero: Rust and Laravel for Rust</title>"
        f"<style>{b.CSS}{PRINT_CSS}</style></head><body><div class='layout'><main>"
        + cover + "".join(body) + "</main></div></body></html>"
    )


def export_pdf(chapters):
    src = BOOK / "book_print.html"
    src.write_text(print_page(chapters), encoding="utf-8")
    out = BOOK / "book.pdf"
    if out.exists():
        out.unlink()
    subprocess.run(
        [
            CHROME, "--headless=new", "--disable-gpu", "--no-sandbox",
            "--no-pdf-header-footer", f"--print-to-pdf={out}", src.as_uri(),
        ],
        capture_output=True, text=True, timeout=180,
    )
    src.unlink()
    if not out.exists():
        raise SystemExit("PDF export failed: Chrome did not write book.pdf")
    return out


def xhtml_chapter(title, body_html):
    body = re.sub(r"<hr>", "<hr/>", body_html)
    body = re.sub(r"<(input|br)([^>]*)>", r"<\1\2/>", body)
    return (
        '<?xml version="1.0" encoding="utf-8"?>'
        '<!DOCTYPE html>'
        '<html xmlns="http://www.w3.org/1999/xhtml" xml:lang="en" lang="en">'
        f"<head><meta charset=\"utf-8\"/><title>{html.escape(title)}</title>"
        '<link rel="stylesheet" type="text/css" href="style.css"/></head>'
        f"<body>{body}</body></html>"
    )


EPUB_CSS = """
body{font-family:Georgia,serif;line-height:1.5}
h1{font-size:1.6em}h2{font-size:1.3em}h3{font-size:1.1em}
pre{background:#f4f4f4;padding:.5em;white-space:pre-wrap;font-size:.8em;font-family:monospace}
code{font-family:monospace;font-size:.9em}
table{border-collapse:collapse}th,td{border:1px solid #bbb;padding:3px}
"""


def export_epub(chapters):
    out = BOOK / "book.epub"
    book_id = f"urn:uuid:{uuid.uuid4()}"
    title = "From Zero to Hero: Rust and Laravel for Rust"
    items, spine, nav_points = [], [], []
    files = []
    for index, (part, rel, text) in enumerate(chapters, 1):
        chapter_id = "ch-" + pathlib.Path(rel).stem.split("-")[0]
        heading = re.search(r"^#\s+(.*)$", text, flags=re.M)
        chapter_title = re.sub(r"[`*]", "", heading.group(1)) if heading else rel
        name = f"chapter{index:02d}.xhtml"
        files.append((name, xhtml_chapter(chapter_title, b.convert(text, chapter_id))))
        items.append(f'<item id="c{index:02d}" href="{name}" media-type="application/xhtml+xml"/>')
        spine.append(f'<itemref idref="c{index:02d}"/>')
        nav_points.append(f'<li><a href="{name}">{html.escape(chapter_title)}</a></li>')

    nav = (
        '<?xml version="1.0" encoding="utf-8"?><!DOCTYPE html>'
        '<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops" lang="en">'
        f"<head><meta charset=\"utf-8\"/><title>{html.escape(title)}</title></head><body>"
        '<nav epub:type="toc" id="toc"><h1>Contents</h1><ol>' + "".join(nav_points) + "</ol></nav></body></html>"
    )
    opf = (
        '<?xml version="1.0" encoding="utf-8"?>'
        '<package xmlns="http://www.idpf.org/2007/opf" version="3.0" unique-identifier="bookid">'
        '<metadata xmlns:dc="http://purl.org/dc/elements/1.1/">'
        f'<dc:identifier id="bookid">{book_id}</dc:identifier>'
        f"<dc:title>{html.escape(title)}</dc:title><dc:language>en</dc:language>"
        "<dc:creator>Obada Tarazi</dc:creator>"
        '<meta property="dcterms:modified">2026-12-04T00:00:00Z</meta>'
        "</metadata><manifest>"
        '<item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>'
        '<item id="css" href="style.css" media-type="text/css"/>'
        + "".join(items)
        + "</manifest><spine>"
        + "".join(spine)
        + "</spine></package>"
    )
    container = (
        '<?xml version="1.0"?><container version="1.0" '
        'xmlns="urn:oasis:names:tc:opendocument:xmlns:container">'
        '<rootfiles><rootfile full-path="OEBPS/content.opf" '
        'media-type="application/oebps-package+xml"/></rootfiles></container>'
    )
    if out.exists():
        out.unlink()
    with zipfile.ZipFile(out, "w") as z:
        z.writestr(zipfile.ZipInfo("mimetype"), "application/epub+zip", compress_type=zipfile.ZIP_STORED)
        z.writestr("META-INF/container.xml", container)
        z.writestr("OEBPS/content.opf", opf)
        z.writestr("OEBPS/nav.xhtml", nav)
        z.writestr("OEBPS/style.css", EPUB_CSS)
        for name, content in files:
            z.writestr(f"OEBPS/{name}", content)
    return out


def main():
    chapters = b.read_chapters()
    epub = export_epub(chapters)
    print(f"wrote {epub}")
    pdf = export_pdf(chapters)
    print(f"wrote {pdf}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
