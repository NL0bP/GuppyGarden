import struct
import unittest
import wave
from pathlib import Path
from unittest.mock import patch

from web import build


class BrowserAudioTests(unittest.TestCase):
    def test_aquarium_audio_is_pcm_and_has_a_smooth_loop_boundary(self):
        asset = build.ROOT / 'assets' / build.AUDIO_NAME
        with wave.open(str(asset), 'rb') as clip:
            self.assertEqual((clip.getnchannels(), clip.getsampwidth(), clip.getframerate()),
                             (1, 2, 22050))
            self.assertEqual(clip.getcomptype(), 'NONE')
            self.assertGreater(clip.getnframes(), clip.getframerate())
            first = struct.unpack('<h', clip.readframes(1))[0]
            clip.setpos(clip.getnframes() - 1)
            last = struct.unpack('<h', clip.readframes(1))[0]
            self.assertLessEqual(abs(last - first), 32)

    def test_aquarium_audio_stays_a_continuous_background(self):
        asset = build.ROOT / 'assets' / build.AUDIO_NAME
        with wave.open(str(asset), 'rb') as clip:
            window_frames = clip.getframerate() // 10
            sample_window = struct.Struct(f'<{window_frames}h')
            powers = []
            for _ in range(clip.getnframes() // window_frames):
                samples = sample_window.unpack(clip.readframes(window_frames))
                powers.append(sum(sample * sample for sample in samples))

        powers.sort()
        quiet, loud = powers[len(powers) // 10], powers[len(powers) * 9 // 10]
        self.assertGreater(quiet, 0)
        # A spread of about 9 dB across 100 ms windows avoids sparse bursts.
        self.assertLessEqual(loud, quiet * 8)

    def test_audio_only_change_updates_published_bundle_version(self):
        dist = Path('dist')
        assets = {dist / name: name.encode() for name in (
            'guppy-garden_bg.wasm', 'guppy-garden.js', 'save-lock.mjs',
            'aquarium-ambient.wav',
        )}
        with patch.object(Path, 'read_bytes', autospec=True, side_effect=assets.__getitem__):
            old_version = build.page_bundle_version(dist)
            assets[dist / 'aquarium-ambient.wav'] = b'new audio'
            self.assertNotEqual(old_version, build.page_bundle_version(dist))

    def test_browser_uses_bundle_url_for_looping_audio(self):
        html = (build.SOURCE / 'index.html').read_text(encoding='utf-8')
        self.assertIn('<audio id="compressor" preload="none" loop></audio>',
                      [line.strip() for line in html.splitlines() if '<audio' in line])
        self.assertIn("compressor.src = bundleAsset('./aquarium-ambient.wav');", html)
