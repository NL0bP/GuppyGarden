import base64
import unittest
from html.parser import HTMLParser
from pathlib import Path

from web.build import ROOT
from web.manual import render_manual
from web.presentation import PRESENTATION_NAME, render_presentation


class Deck(HTMLParser):
    def __init__(self):
        super().__init__()
        self.media = []
        self.slides = []
        self.resources = []
        self.translated_slides = []
        self.translated_media = []
        self.english_images = {}
        self.in_template = False

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "template":
            self.in_template = True
        if self.in_template:
            if tag == "section":
                self.translated_slides.append(attrs["id"])
            for name in ("data-src", "data-poster"):
                if name in attrs:
                    self.translated_media.append(attrs[name])
            if tag == "img" and "src" in attrs:
                self.english_images[attrs["data-original-src"]] = attrs["src"]
            return
        if tag == "section" and "slide" in attrs.get("class", "").split():
            self.slides.append(attrs["id"])
        if tag in ("img", "video"):
            self.media.append(attrs["src"])
            if "poster" in attrs:
                self.media.append(attrs["poster"])
            if tag == "img" and "alt" not in attrs:
                raise ValueError("Illustrations need a text description")
        if tag == "script" and "src" in attrs:
            self.resources.append(attrs["src"])
        if tag == "link" and attrs.get("rel") == "stylesheet":
            self.resources.append(attrs["href"])

    def handle_endtag(self, tag):
        if tag == "template":
            self.in_template = False


class BrowserPresentationTests(unittest.TestCase):
    def test_game_and_both_help_pages_link_to_the_same_english_filename(self):
        self.assertEqual(PRESENTATION_NAME, "presentation.html")
        game = (ROOT / "web" / "index.html").read_text(encoding="utf-8")
        self.assertIn(f"./{PRESENTATION_NAME}?lang=", game)
        for language, query in (("ru", ""), ("en", "?lang=en")):
            self.assertIn(f'href="./{PRESENTATION_NAME}{query}"', render_manual("# Help", language))

    def test_every_illustration_clip_and_poster_travels_in_the_single_html_file(self):
        folder = ROOT / "docs" / "presentation"
        source, published = Deck(), Deck()
        source.feed((folder / "index.html").read_text(encoding="utf-8"))
        published.feed(render_presentation(folder))
        self.assertTrue(source.media)
        self.assertEqual(len(source.media), len(published.media))
        for path, data_url in zip(source.media, published.media):
            with self.subTest(path=path):
                header, encoded = data_url.split(",", 1)
                expected_type = "video/mp4" if path.endswith(".mp4") else "image/webp"
                self.assertEqual(header, f"data:{expected_type};base64")
                self.assertEqual(base64.b64decode(encoded, validate=True), (folder / path).read_bytes())
        self.assertEqual(published.resources, [])

    def test_sections_have_unique_bookmarks_and_manual_links_to_the_published_name(self):
        deck = Deck()
        deck.feed(render_presentation(ROOT / "docs" / "presentation"))
        self.assertEqual(len(set(deck.slides)), len(deck.slides))
        self.assertTrue({"start", "editor", "mendel", "outcome", "standard", "aquarium", "saver"} <= set(deck.slides))
        self.assertIn(f'href="./{PRESENTATION_NAME}"', render_manual("# Справка"))

    def test_english_view_has_matching_bookmarks_and_localized_interface_screenshots(self):
        folder = ROOT / "docs" / "presentation"
        source, published = Deck(), Deck()
        source.feed((folder / "index.html").read_text(encoding="utf-8"))
        published.feed(render_presentation(folder))
        self.assertEqual(published.translated_slides, source.slides)
        shared = {"male", "fan", "tank", "feeding-poster", "feeding-display"}
        shared_media = [path for path in source.media if Path(path).stem in shared]
        self.assertCountEqual(published.translated_media, shared_media)
        localized = [path.replace(".webp", ".en.webp") for path in source.media if path not in shared_media]
        self.assertCountEqual(published.english_images, localized)
        for path, data_url in published.english_images.items():
            header, encoded = data_url.split(",", 1)
            self.assertEqual(header, "data:image/webp;base64")
            image = base64.b64decode(encoded, validate=True)
            self.assertEqual(image, (folder / path).read_bytes())
            self.assertNotEqual(image, (folder / path.replace(".en.webp", ".webp")).read_bytes())
