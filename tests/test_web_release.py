import tempfile
import unittest
from pathlib import Path

from web.release_version import release_number


class ReleaseNumberTests(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        self.write_versions("CHANGELOG.en.md", "Build", [107, 106, 105, 104])
        self.write_versions("CHANGELOG.ru.md", "Сборка", [107, 106, 105, 104])
        self.write_versions("README.md", "Что нового в сборке", [107, 106, 105])

    def write_versions(self, file, heading, versions):
        (self.root / file).write_text(
            "\n".join(f"## {heading} {version}" for version in versions), encoding="utf-8"
        )

    def test_release_number_does_not_depend_on_archived_builds(self):
        (self.root / "guppy-garden-build-999.zip").touch()
        self.assertEqual(release_number(self.root), 107)

    def test_localized_changelogs_require_the_same_current_build(self):
        self.write_versions("CHANGELOG.ru.md", "Сборка", [106, 105])
        with self.assertRaisesRegex(ValueError, "CHANGELOG.ru.md.*107"):
            release_number(self.root)

    def test_readme_rejects_a_fourth_build_description(self):
        self.write_versions("README.md", "Что нового в сборке", [107, 106, 105, 104])
        with self.assertRaisesRegex(ValueError, "README.md.*three"):
            release_number(self.root)

    def test_readme_contains_the_most_recent_builds_in_order(self):
        self.write_versions("README.md", "Что нового в сборке", [107, 104])
        with self.assertRaisesRegex(ValueError, "README.md.*most recent"):
            release_number(self.root)

    def test_readme_can_show_fewer_than_three_builds(self):
        self.write_versions("README.md", "Что нового в сборке", [107])
        self.assertEqual(release_number(self.root), 107)
