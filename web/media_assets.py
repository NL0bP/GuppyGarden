"""Media files distributed with the browser build."""

import json
from pathlib import Path
import re


def aquarium_files(root: Path) -> dict[str, Path]:
    directory = root / "assets" / "aquariums" / "adaptive"
    return {
        f"aquariums/{path.relative_to(directory).as_posix()}": path
        for path in sorted(directory.glob("*/*.jpg"))
    }


def atlas_comparison_files(root: Path) -> dict[str, Path]:
    docs = root / "docs"
    directory = docs / "visual-review"
    files = {
        f"visual-review/{path.relative_to(directory).as_posix()}": path
        for path in sorted(directory.glob("atlas-[0-9]*/**/*"))
        if path.is_file()
    }
    files["visual-review/background-table.png"] = docs / "guppy-background-table.png"
    return files


def media_files(root: Path, *, include_clips: bool = True) -> list[str]:
    paths = clip_files(root) if include_clips else []
    readings = root / "media" / "readings"
    paths.extend(p.relative_to(root).as_posix() for p in sorted(readings.iterdir()) if p.is_file())
    for name in paths:
        if not (root / name).is_file():
            raise FileNotFoundError(root / name)
    return paths


def clip_files(root: Path) -> list[str]:
    paths = ["media/clips.json", "media/local-clips.json"]
    paths.extend(clips_from_manifest(root, paths[0], optional=False))
    paths.extend(clips_from_manifest(root, paths[1], optional=True))
    return paths


def clips_from_manifest(root: Path, manifest: str, *, optional: bool) -> list[str]:
    clips = json.loads((root / manifest).read_text(encoding="utf-8"))
    paths = []
    for series, seconds in clips.items():
        if not re.fullmatch(r"[A-Za-z0-9_-]{11}", series) or not seconds:
            raise ValueError(f"Invalid video entry: {series}")
        for second in seconds:
            if type(second) is not int or second < 0:
                raise ValueError(f"Invalid timestamp: {series}/{second}")
            name = f"media/{series}/{second}.mp4"
            if not optional or (root / name).is_file():
                paths.append(name)
    return paths
