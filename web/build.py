"""Build the release WebAssembly bundle and copy the browser entry point."""

import argparse
import os
import shutil
import subprocess
import tomllib
from hashlib import sha256
from pathlib import Path

if __package__:
    from .media_assets import aquarium_files, atlas_comparison_files, media_files
    from .manual import render_manual
    from .presentation import PRESENTATION_NAME, render_presentation
else:
    from media_assets import aquarium_files, atlas_comparison_files, media_files
    from manual import render_manual
    from presentation import PRESENTATION_NAME, render_presentation


SOURCE = Path(__file__).resolve().parent
ROOT = SOURCE.parent
TARGET = ROOT / 'target'
DIST = TARGET / 'web'
PLATFORM = 'wasm32-unknown-unknown'
AUDIO_NAME = 'aquarium-ambient.wav'


def wasm_bindgen_version() -> str:
    with (ROOT / 'Cargo.lock').open('rb') as lockfile:
        packages = tomllib.load(lockfile)['package']
    return next(p['version'] for p in packages if p['name'] == 'wasm-bindgen')


def bindgen():
    version = wasm_bindgen_version()
    candidates = []
    if os.name == 'nt':
        package = f'wasm-bindgen-{version}-x86_64-pc-windows-msvc'
        candidates.append(TARGET / 'web-tools' / package / 'wasm-bindgen.exe')
    installed = shutil.which('wasm-bindgen')
    if installed:
        candidates.append(Path(installed))
    for binary in candidates:
        if binary.is_file():
            reported = subprocess.check_output([binary, '--version'], text=True).strip()
            if reported == f'wasm-bindgen {version}':
                return binary
    raise SystemExit(f'Установите wasm-bindgen командой cargo install wasm-bindgen-cli --locked --version {version}')


def page_bundle_version(dist: Path) -> str:
    digest = sha256()
    for name in ('guppy-garden_bg.wasm', 'guppy-garden.js', 'save-lock.mjs', AUDIO_NAME):
        digest.update((dist / name).read_bytes())
    return digest.hexdigest()[:16]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--pages', action='store_true', help='build the GitHub Pages site')
    args = parser.parse_args()
    dist = TARGET / 'pages' if args.pages else DIST
    binary = bindgen()
    subprocess.run(['cargo', 'build', '--locked', '--release', '--target', PLATFORM,
                    '--target-dir', TARGET, '--bin', 'guppy-garden'], cwd=ROOT, check=True)
    dist.mkdir(exist_ok=True)
    subprocess.run([binary, '--target', 'web', '--no-typescript', '--remove-name-section',
                    '--out-dir', dist, TARGET / PLATFORM / 'release' / 'guppy-garden.wasm'], check=True)
    shutil.copyfile(ROOT / 'assets/fonts/open-sans-license.txt', dist / 'open-sans-license.txt')
    shutil.copyfile(SOURCE / 'save-lock.mjs', dist / 'save-lock.mjs')
    if not args.pages:
        shutil.copyfile(SOURCE / 'range_handler.py', dist / 'range_handler.py')
    shutil.copyfile(ROOT / 'assets' / AUDIO_NAME, dist / AUDIO_NAME)
    assets = aquarium_files(ROOT) | atlas_comparison_files(ROOT)
    for name, source in assets.items():
        destination = dist / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source, destination)
    if args.pages:
        bundle_version = page_bundle_version(dist)
    for name in ['index.html', 'favicon.svg', *media_files(SOURCE, include_clips=not args.pages)]:
        destination = dist / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        source = SOURCE / name
        if args.pages and name in ('index.html', 'media/readings/wgcv-2024.html'):
            html = source.read_text(encoding='utf-8')
            html = html.replace('data-video-source="local"', 'data-video-source="youtube"', 1)
            if name == 'index.html':
                html = html.replace('data-video-source="youtube"',
                    f'data-video-source="youtube" data-bundle-version="{bundle_version}"', 1)
            destination.write_text(html, encoding='utf-8')
        else:
            shutil.copyfile(source, destination)
    guide = (ROOT / 'docs' / 'Help.ru.md').read_text(encoding='utf-8')
    (dist / 'help.html').write_text(render_manual(guide), encoding='utf-8')
    english_guide = (ROOT / 'docs' / 'Help.en.md').read_text(encoding='utf-8')
    (dist / 'help.en.html').write_text(render_manual(english_guide, 'en'), encoding='utf-8')
    (dist / PRESENTATION_NAME).write_text(render_presentation(ROOT / 'docs' / 'presentation'), encoding='utf-8')
    print(dist / 'index.html')


if __name__ == '__main__':
    main()
