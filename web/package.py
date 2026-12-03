"""Package the browser build as the next numbered Guppy Garden archive."""

from hashlib import sha256
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
from zipfile import ZIP_DEFLATED, ZipFile


if __package__:
    from .media_assets import aquarium_files, atlas_comparison_files, media_files
else:
    from media_assets import aquarium_files, atlas_comparison_files, media_files


PROJECT = Path(__file__).resolve().parents[1]
WORKSPACE = PROJECT.parent
WEB_BUILD = PROJECT / "target" / "web"
PUBLISHED_FOLDER = WORKSPACE / "publish" / "guppy-garden"
ARCHIVE_PREFIX = "guppy-garden-build-"

WEB_FILES = (
    "index.html",
    "favicon.svg",
    "range_handler.py",
    "guppy-garden.js",
    "guppy-garden_bg.wasm",
    "help.html",
    "help.en.html",
    "presentation.html",
    "save-lock.mjs",
    "open-sans-license.txt",
    "aquarium-ambient.wav",
)
LAUNCH_FILES = ("INSTALL.txt", "README.txt", "serve_local.py", "start-local.cmd")


def next_build_number() -> int:
    numbered_archives = []
    pattern = re.compile(r"guppy-garden-build-(\d+)\.zip$")
    for archive in WORKSPACE.glob("guppy-garden-build-*.zip"):
        match = pattern.fullmatch(archive.name)
        if match:
            numbered_archives.append(int(match.group(1)))

    return max(numbered_archives, default=0) + 1


def main() -> None:
    build_number = next_build_number()
    destination = WORKSPACE / f"{ARCHIVE_PREFIX}{build_number}.zip"
    assert not destination.exists(), f"Archive already exists: {destination}"
    for name in ("README.txt", "INSTALL.txt"):
        path = PUBLISHED_FOLDER / name
        content = path.read_text(encoding="utf-8")
        content, replacements = re.subn(
            r"(?m)^Guppy Garden · Build \d+$",
            f"Guppy Garden · Build {build_number}",
            content,
            count=1,
        )
        if replacements != 1:
            raise SystemExit(f"Expected one build label in {path}")
        path.write_text(content, encoding="utf-8")
    subprocess.run(
        [sys.executable, PROJECT / "web" / "build.py"],
        cwd=PROJECT,
        env={**os.environ, "GUPPY_GARDEN_BUILD": str(build_number)},
        check=True,
    )

    assert all((WEB_BUILD / name).is_file() for name in WEB_FILES)
    assert all((PUBLISHED_FOLDER / name).is_file() for name in LAUNCH_FILES)
    assert {file.name for file in PUBLISHED_FOLDER.iterdir() if file.is_file()} <= {
        *WEB_FILES,
        *LAUNCH_FILES,
    }
    assert "Наблюдение перед родами" in (WEB_BUILD / "help.html").read_text(encoding="utf-8")
    assert "Before birth" in (WEB_BUILD / "help.en.html").read_text(encoding="utf-8")

    wasm = (WEB_BUILD / "guppy-garden_bg.wasm").read_bytes()
    for label in ("Возраст выводка", "Brood age", "Откуда берётся оранжевый цвет?", "Before birth"):
        assert label.encode() in wasm, label

    # cmd.exe can misread parts of LF-only lines as standalone commands.
    launcher = PUBLISHED_FOLDER / "start-local.cmd"
    launcher_bytes = launcher.read_bytes()
    windows_script = "\r\n".join(launcher_bytes.decode("ascii").splitlines()) + "\r\n"
    if launcher_bytes != windows_script.encode("ascii"):
        launcher.write_bytes(windows_script.encode("ascii"))

    staged_archive = WORKSPACE / f".{destination.stem}.tmp.zip"
    sources = {name: WEB_BUILD / name for name in WEB_FILES}
    media = [*media_files(PROJECT / "web"), *aquarium_files(PROJECT), *atlas_comparison_files(PROJECT)]
    sources.update({name: WEB_BUILD / name for name in media})
    sources.update({name: PUBLISHED_FOLDER / name for name in LAUNCH_FILES})
    assert not staged_archive.exists(), f"Remove the incomplete archive: {staged_archive}"

    with ZipFile(staged_archive, "x", compression=ZIP_DEFLATED, compresslevel=6) as archive:
        for name, source in sorted(sources.items()):
            archive.write(source, f"guppy-garden/{name}")

    expected_names = {f"guppy-garden/{name}" for name in sources}
    with ZipFile(staged_archive) as archive:
        assert archive.testzip() is None
        assert set(archive.namelist()) == expected_names
        for name, source in sources.items():
            assert archive.read(f"guppy-garden/{name}") == source.read_bytes()

    for name in (*WEB_FILES, *media):
        (PUBLISHED_FOLDER / name).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(WEB_BUILD / name, PUBLISHED_FOLDER / name)
    os.rename(staged_archive, destination)

    with ZipFile(destination) as archive:
        assert archive.testzip() is None
        assert all(
            archive.read(f"guppy-garden/{name}") == (PUBLISHED_FOLDER / name).read_bytes()
            for name in (*WEB_FILES, *LAUNCH_FILES, *media)
        )
    digest = sha256((PUBLISHED_FOLDER / "guppy-garden_bg.wasm").read_bytes()).hexdigest()
    print(f"{destination} · {destination.stat().st_size} bytes · WASM SHA256 {digest}")


if __name__ == "__main__":
    main()
