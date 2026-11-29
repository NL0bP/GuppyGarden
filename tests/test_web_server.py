import functools
import http.client
import tempfile
import threading
import unittest
from http.server import ThreadingHTTPServer
from pathlib import Path

from web.serve import GameFiles, GameServer, is_game_server


class LocalGameServerTests(unittest.TestCase):
    def test_launcher_refuses_a_port_already_listening_for_a_different_service(self):
        with ThreadingHTTPServer(('127.0.0.1', 0), GameFiles) as other:
            with self.assertRaises(OSError):
                with GameServer(other.server_address, GameFiles):
                    pass

    def test_serves_browser_modules_wasm_and_audio_with_their_content_types(self):
        with tempfile.TemporaryDirectory() as directory:
            assets = [('game.js', 'text/javascript'),
                      ('save-lock.mjs', 'text/javascript'),
                      ('game_bg.wasm', 'application/wasm'),
                      ('aquarium-ambient.wav', 'audio/wav')]
            for name, _ in assets:
                Path(directory, name).write_bytes(b'test')
            handler = functools.partial(GameFiles, directory=directory)
            with ThreadingHTTPServer(('127.0.0.1', 0), handler) as server:
                thread = threading.Thread(target=server.serve_forever, daemon=True)
                thread.start()
                try:
                    self.assertTrue(is_game_server(*server.server_address))
                    for name, mime in assets:
                        conn = http.client.HTTPConnection(*server.server_address, timeout=2)
                        try:
                            conn.request('GET', '/' + name)
                            reply = conn.getresponse()
                            self.assertEqual(reply.status, 200)
                            self.assertEqual(reply.getheader('Content-Type'), mime)
                            self.assertEqual(reply.read(), b'test')
                        finally:
                            conn.close()
                finally:
                    server.shutdown()
                    thread.join()

    def test_different_local_http_service_is_not_reused_as_the_game(self):
        from http.server import SimpleHTTPRequestHandler

        with ThreadingHTTPServer(('127.0.0.1', 0), SimpleHTTPRequestHandler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                self.assertFalse(is_game_server(*server.server_address))
            finally:
                server.shutdown()
                thread.join()
