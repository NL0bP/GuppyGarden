"""Serve the built game on the same loopback origin on every launch."""

import argparse
import functools
import http.client
import os
import sys
import webbrowser
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

if __package__:
    from .range_handler import MediaRequestHandler
else:
    from range_handler import MediaRequestHandler


HOST, PORT = '127.0.0.1', 8765
ADDRESS = f'http://{HOST}:{PORT}/'
DIST = Path(__file__).resolve().parents[1] / 'target' / 'web'


class GameServer(ThreadingHTTPServer):
    allow_reuse_address = os.name != 'nt'
    allow_reuse_port = False


class GameFiles(MediaRequestHandler):
    server_version = 'GuppyGarden/1'
    extensions_map = {
        **SimpleHTTPRequestHandler.extensions_map,
        '.js': 'text/javascript',
        '.mjs': 'text/javascript',
        '.wasm': 'application/wasm',
        '.wav': 'audio/wav',
        ".mp4": "video/mp4",
        ".pdf": "application/pdf",
    }

    def end_headers(self):
        self.send_header('Cache-Control', 'no-cache')
        super().end_headers()


def is_game_server(host, port):
    connection = http.client.HTTPConnection(host, port, timeout=2)
    try:
        connection.request('HEAD', '/')
        response = connection.getresponse()
        return response.getheader('Server', '').split(' ', 1)[0] == GameFiles.server_version
    except (OSError, http.client.HTTPException):
        return False
    finally:
        connection.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--no-browser', action='store_true')
    args = parser.parse_args()
    files = ['index.html', 'guppy-garden.js', 'guppy-garden_bg.wasm', 'save-lock.mjs', 'aquarium-ambient.wav']
    if not all((DIST / name).is_file() for name in files):
        print('Сначала соберите игру командой python web/build.py', file=sys.stderr)
        return 1

    if is_game_server(HOST, PORT):
        print(f'Питомник уже запущен. {ADDRESS}', flush=True)
        if not args.no_browser:
            webbrowser.open(ADDRESS)
        return 0

    handler = functools.partial(GameFiles, directory=str(DIST))
    try:
        server = GameServer((HOST, PORT), handler)
    except OSError as error:
        print(f'Не удалось открыть {ADDRESS} {error}', file=sys.stderr)
        return 1

    with server:
        print(f'Питомник гуппи · {ADDRESS}\nДля остановки закройте это окно или нажмите Ctrl+C.', flush=True)
        if not args.no_browser:
            webbrowser.open(ADDRESS)
        try:
            server.serve_forever()
        except KeyboardInterrupt:
            pass
    return 0


if __name__ == '__main__':
    sys.exit(main())
