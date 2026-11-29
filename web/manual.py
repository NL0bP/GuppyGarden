"""Render the same chaptered guide as the aquarium, for reading and printing."""

from html import escape
import re


STYLE = """
:root { color-scheme: light; font: 17px/1.62 system-ui, sans-serif; color: #183c39; background: #f5faf7; }
body { max-width: 1160px; margin: auto; padding: 24px clamp(16px, 4vw, 56px) 56px; }
header { border-bottom: 1px solid #adc8bb; padding-bottom: 12px; margin-bottom: 24px; }
header a + a { margin-inline-start: 1em; }
main { display: grid; grid-template-columns: minmax(210px, 30%) 1fr; gap: clamp(20px, 5vw, 72px); align-items: start; }
nav { position: sticky; top: 12px; max-height: 94vh; overflow: auto; }
nav a { display: block; padding: 4px 0; }
a { color: #126052; text-underline-offset: 3px; }
h1, h2, h3 { line-height: 1.2; text-wrap: balance; }
h1 { margin: .35em 0; } h2 { margin: 1.8em 0 .6em; scroll-margin-top: 14px; }
article h2:first-child { margin-top: 0; } li { margin-bottom: .45em; }
article { min-width: 0; overflow-wrap: anywhere; }
@media (max-width: 700px) { main { display: block; } nav { position: static; max-height: none; margin-bottom: 30px; } }
@media print { :root { font-size: 11pt; color: black; background: white; } body { padding: 0; } main { display: block; } nav, header a { display: none; } h2,h3 { break-after: avoid; } }
"""


def render_manual(source, language="ru"):
    english = language == "en"
    title = "Guppy Garden Help" if english else "Справка питомника гуппи"
    game = '<a href="./?lang=en">Open game</a>' if english else '<a href="./">Открыть игру</a>'
    if english:
        presentation = '<a href="./presentation.html?lang=en">Open presentation</a>'
        alternate = '<a href="./help.html" lang="ru">Русский</a>'
    else:
        presentation = '<a href="./presentation.html">Презентация по работе с игрой</a>'
        alternate = '<a href="./help.en.html" lang="en">English</a>'
    toc = "Contents" if english else "Оглавление"
    chapter_id = ""
    contents = []
    body = []
    current_list = None
    for raw in source.splitlines():
        line = raw.strip()
        if not line:
            continue
        if re.fullmatch(r"<!-- tip:[a-z_-]+ -->", line):
            continue
        marker = re.fullmatch(r"<!-- help:([a-z_-]+) -->", line)
        numbered = re.fullmatch(r"\d+\. (.+)", line)
        list_tag = "ol" if numbered else "ul" if line.startswith("- ") else None
        if list_tag != current_list:
            if current_list:
                body.append(f"</{current_list}>")
            if list_tag:
                body.append(f"<{list_tag}>")
            current_list = list_tag
        if marker:
            chapter_id = marker[1]
        elif line.startswith("# "):
            title = escape(line[2:])
        elif line.startswith("## "):
            heading = escape(line[3:])
            contents.append(f'<a href="#{chapter_id}">{heading}</a>')
            body.append(f'<h2 id="{chapter_id}">{heading}</h2>')
        elif line.startswith("### "):
            body.append(f"<h3>{escape(line[4:])}</h3>")
        elif list_tag:
            item = numbered[1] if numbered else line[2:]
            body.append(f"<li>{escape(item)}</li>")
        else:
            body.append(f"<p>{escape(line)}</p>")
    if current_list:
        body.append(f"</{current_list}>")
    return f"""<!doctype html>
<html lang="{language}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title><style>{STYLE}</style></head>
<body><header>{game}{presentation}{alternate}<h1>{title}</h1></header>
<main><nav aria-label="{toc}">{''.join(contents)}</nav>
<article>{''.join(body)}</article></main></body></html>"""
