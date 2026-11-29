"""Embed the workshop's illustrations and video in a single offline HTML file."""

import base64
import re
from pathlib import Path


PRESENTATION_NAME = "presentation.html"


def render_presentation(folder: Path) -> str:
    page = (folder / "index.html").read_text(encoding="utf-8")
    styles = (folder / "viewer.css").read_text(encoding="utf-8")
    script = (folder / "viewer.js").read_text(encoding="utf-8")
    media_types = {".webp": "image/webp", ".mp4": "video/mp4"}

    def embed(match):
        attribute, relative_path = match.groups()
        asset = folder / relative_path
        mime = media_types[asset.suffix]
        encoded = base64.b64encode(asset.read_bytes()).decode("ascii")
        return f'{attribute}="data:{mime};base64,{encoded}" data-original-{attribute}="{relative_path}"'

    # Only actual media attributes are embedded. The English template uses
    # data-src/data-poster for language-neutral media already in the main deck.
    media_attribute = r'(?<![\w-])(src|poster)="(media/[\w.-]+)"'
    page = re.sub(media_attribute, embed, page)
    english = (folder / "slides.en.html").read_text(encoding="utf-8")
    english = re.sub(media_attribute, embed, english)
    page = page.replace("<!-- english-slides -->", f'<template id="english-slides">{english}</template>')
    page = page.replace('<link rel="stylesheet" href="viewer.css">', f"<style>{styles}</style>")
    return page.replace('<script src="viewer.js"></script>', f"<script>{script}</script>")
