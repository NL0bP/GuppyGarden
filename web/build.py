"""Build the release WebAssembly bundle and copy the browser entry point."""

import os
import shutil
import subprocess
import tomllib
from pathlib import Path

if __package__:
    from .media_assets import media_files
    from .manual import render_manual
    from .presentation import PRESENTATION_NAME, render_presentation
else:
    from media_assets import media_files
    from manual import render_manual
    from presentation import PRESENTATION_NAME, render_presentation


SOURCE = Path(__file__).resolve().parent
ROOT = SOURCE.parent
TARGET = ROOT / 'target'
DIST = TARGET / 'web'
PLATFORM = 'wasm32-unknown-unknown'


def bindgen():
    with (ROOT / 'Cargo.lock').open('rb') as lockfile:
        packages = tomllib.load(lockfile)['package']
    version = next(p['version'] for p in packages if p['name'] == 'wasm-bindgen')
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


def main():
    binary = bindgen()
    subprocess.run(['cargo', 'build', '--locked', '--release', '--target', PLATFORM,
                    '--target-dir', TARGET, '--bin', 'guppy-garden'], cwd=ROOT, check=True)
    DIST.mkdir(exist_ok=True)
    subprocess.run([binary, '--target', 'web', '--no-typescript', '--remove-name-section',
                    '--out-dir', DIST, TARGET / PLATFORM / 'release' / 'guppy-garden.wasm'], check=True)
    for name in ['index.html', 'save-lock.mjs', 'range_handler.py']:
        shutil.copyfile(SOURCE / name, DIST / name)
    shutil.copyfile(ROOT / 'assets' / 'aquarium-ambient.wav', DIST / 'aquarium-ambient.wav')
    for name in media_files(SOURCE):
        destination = DIST / name
        destination.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / name, destination)
    guide = (ROOT / 'docs' / 'Help.ru.md').read_text(encoding='utf-8')
    (DIST / 'help.html').write_text(render_manual(guide), encoding='utf-8')
    english_guide = (ROOT / 'docs' / 'Help.en.md').read_text(encoding='utf-8')
    (DIST / 'help.en.html').write_text(render_manual(english_guide, 'en'), encoding='utf-8')
    (DIST / PRESENTATION_NAME).write_text(render_presentation(ROOT / 'docs' / 'presentation'), encoding='utf-8')
    print(DIST / 'index.html')


if __name__ == '__main__':
    main()
