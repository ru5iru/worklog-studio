from pathlib import Path
import unittest

from check_repository import check_repository


class SkillPathBoundaryTests(unittest.TestCase):
    def test_foreign_and_native_path_escape_forms_are_rejected(self):
        root = Path(__file__).resolve().parents[1]
        for invalid in ("/etc", "../escape", r"..\escape", r"C:\escape", r"C:escape", r"\escape", r"\\host\share"):
            with self.subTest(path=invalid):
                errors = check_repository(root, skill_dir=invalid)
                self.assertTrue(any("--skill-dir" in error for error in errors))
