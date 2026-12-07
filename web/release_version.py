"""Read the current release from the changelog and check its documentation."""

from pathlib import Path
import re


def build_headings(path: Path, heading: str) -> list[int]:
    text = path.read_text(encoding="utf-8")
    versions = re.findall(rf"^## (?:{heading}) ([1-9][0-9]*)[ \t]*$", text, re.MULTILINE)
    if not versions:
        raise ValueError(f"{path.name}: no build headings found")
    return [int(version) for version in versions]


def release_number(project: Path) -> int:
    english = build_headings(project / "CHANGELOG.en.md", "Build")
    russian = build_headings(project / "CHANGELOG.ru.md", "Сборка")
    current = english[0]
    if russian[0] != current:
        raise ValueError(f"CHANGELOG.ru.md: expected Build {current}, found {russian[0]}")

    overview = build_headings(project / "README.md", "Что нового в сборке|В сборке|What's New in Build|Build")
    if len(overview) > 3:
        raise ValueError("README.md: keep at most three build descriptions")
    if overview != english[:len(overview)] or overview != russian[:len(overview)]:
        raise ValueError(f"README.md: list the most recent builds in order, starting with {current}")
    return current


if __name__ == "__main__":
    try:
        print(release_number(Path(__file__).resolve().parents[1]))
    except (OSError, ValueError) as error:
        raise SystemExit(str(error)) from error
