import unittest
from html.parser import HTMLParser

from web.build import ROOT
from web.manual import render_manual


class Outline(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []
        self.chapters = []
        self.scripts = []
        self.texts = []

    def handle_starttag(self, tag, attrs):
        attributes = dict(attrs)
        if tag == "a":
            self.links.append(attributes["href"])
        if tag == "h2":
            self.chapters.append(attributes["id"])
        if tag == "script":
            self.scripts.append(tag)

    def handle_data(self, data):
        self.texts.append(data)


class BrowserManualTests(unittest.TestCase):
    def test_all_chapters_including_beginner_genetics_are_linked_without_starting_the_game(self):
        source = (ROOT / "docs" / "Help.ru.md").read_text(encoding="utf-8")
        page = Outline()
        page.feed(render_manual(source))
        self.assertEqual(len(set(page.chapters)), 13)
        self.assertEqual(page.chapters[:2], ["start", "basics"])
        self.assertEqual([link[1:] for link in page.links if link.startswith("#")], page.chapters)
        self.assertIn("mendel", page.chapters)
        self.assertIn("standards", page.chapters)
        self.assertIn("blue-grass", page.chapters)
        self.assertIn("./", page.links)
        self.assertFalse(page.scripts)
        self.assertIn("Гольфстрим", " ".join(page.texts))

    def test_contextual_help_is_readable_without_exposing_its_internal_marker(self):
        source = "# Help\n<!-- help:blue-grass -->\n## Blue Grass\n<!-- tip:blue-grass -->\n### Which parents?\n- Choose a pair."
        html = render_manual(source, "en")
        self.assertIn('<a href="#blue-grass">Blue Grass</a>', html)
        self.assertIn('<h2 id="blue-grass">Blue Grass</h2>', html)
        self.assertIn("<h3>Which parents?</h3>", html)
        self.assertIn("<li>Choose a pair.</li>", html)
        self.assertNotIn("tip:blue-grass", html)

    def test_source_text_is_escaped_and_numbered_steps_remain_a_list(self):
        html = render_manual("# Справка\n<!-- help:start -->\n## Начало\n1. Самка < самца\n2. Проверить A & B")
        self.assertIn("<ol>", html)
        self.assertIn("<li>Самка &lt; самца</li>", html)
        self.assertIn("<li>Проверить A &amp; B</li>", html)

    def test_english_help_has_matching_topics_and_opens_the_english_presentation(self):
        russian = Outline()
        russian.feed(render_manual((ROOT / "docs" / "Help.ru.md").read_text(encoding="utf-8")))
        english = Outline()
        english.feed(render_manual((ROOT / "docs" / "Help.en.md").read_text(encoding="utf-8"), "en"))
        self.assertEqual(english.chapters, russian.chapters)
        self.assertIn("./presentation.html?lang=en", english.links)
        self.assertIn("./help.html", english.links)

    def test_long_windows_save_paths_in_the_article_can_wrap_on_a_narrow_screen(self):
        path = r"%LOCALAPPDATA%\GuppyGarden\GuppyGarden\data\blond.json"
        page = render_manual("# Справка\n<!-- help:saving -->\n## Сохранения\n" + path)
        self.assertIn("<p>" + path + "</p>", page)
        self.assertRegex(page, r"article\s*\{[^}]*overflow-wrap:\s*anywhere")
