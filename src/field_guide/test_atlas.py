"""Check the distributed in-game plates against the self-contained source atlas."""
import base64
import io
import json
import re
import unittest
from html import unescape
from pathlib import Path
from urllib.parse import unquote, urlsplit

from PIL import Image


ROOT = Path(__file__).resolve().parents[2]
ASSETS = ROOT / 'assets' / 'field_guide'


class AtlasTest(unittest.TestCase):
    def test_all_64_photographs_have_their_own_caption_source_and_correct_crop(self):
        catalogue = ASSETS / 'gallery.json'
        self.assertTrue(catalogue.is_file(), 'the in-game photo catalogue is missing')
        albums = json.loads(catalogue.read_text(encoding='utf-8'))
        original = (ROOT / 'docs' / 'guppy-photo-atlas.ru.html').read_text(encoding='utf-8')
        sections = re.findall(r'<section id="([^"]+)">(.*?)</section>', original, re.S)
        self.assertEqual([item['id'] for item in albums], [slug for slug, _ in sections])
        total = 0
        for album, (_, section) in zip(albums, sections, strict=True):
            card_html = re.findall(r'<figure\b[^>]*>(.*?)</figure>', section, re.S)
            with Image.open(ASSETS / (album['id'] + '.png')) as plate:
                self.assertLessEqual(max(plate.size), 2048, 'WebGL texture limit')
                for photo, card in zip(album['photos'], card_html, strict=True):
                    with self.subTest(album=album['id'], photo=photo['title']):
                        title, caption, source = re.search(
                            r'<h3>(.*?)</h3><p>(.*?)</p><a class="source"[^>]*>(.*?)</a>',
                            card, re.S).groups()
                        self.assertEqual([photo['title'], photo['caption'], photo['source']],
                                         [unescape(v) for v in (title, caption, source)])
                        href = re.search(r'<a class="source" href="([^"]+)"', card)[1]
                        filename = unquote(urlsplit(unescape(href)).path).rsplit('/', 1)[-1]
                        self.assertEqual(photo.get('origin', photo['source']), filename)
                        data = re.search(r'data:image/webp;base64,([^"]+)', card)[1]
                        with Image.open(io.BytesIO(base64.b64decode(data))) as reference:
                            x, y, w, h = photo['rect']
                            self.assertEqual((w, h), reference.size)
                            crop = plate.crop((x, y, x+w, y+h)).convert('RGB')
                            self.assertEqual(crop.tobytes(), reference.convert('RGB').tobytes())
                        total += 1
        self.assertEqual(total, 64)


if __name__ == '__main__':
    unittest.main()
