import hashlib
import json
from pathlib import Path
import tempfile
import unittest

from package_native import package

SHA = 'a' * 40


class NativePackageTests(unittest.TestCase):
    def fixture(self, root):
        (root / 'target/release').mkdir(parents=True)
        (root / 'target/release/worklog-studio.exe').write_bytes(b'MZsynthetic-package-fixture')
        for name in ('Cargo.lock', 'bun.lock', 'rust-toolchain.toml'):
            (root / name).write_text('synthetic input', encoding='utf-8')

    def test_package_exact_two_files_and_bind_bytes_to_commit_run(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder); self.fixture(root)
            evidence = package(root, SHA, '123')
            output = root / 'target/readiness-artifact'
            self.assertEqual({p.name for p in output.iterdir()}, {'worklog-studio.exe', 'native-evidence.json'})
            self.assertEqual(evidence['sourceCommit'], SHA)
            self.assertEqual(evidence['workflowRunId'], '123')
            self.assertEqual(evidence['executable']['sha256'], hashlib.sha256((output / 'worklog-studio.exe').read_bytes()).hexdigest())
            self.assertEqual(json.loads((output / 'native-evidence.json').read_text())['target'], 'x86_64-pc-windows-msvc')

    def test_reject_invalid_identity_or_non_executable(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder); self.fixture(root)
            for sha, run in [('--unsafe', '123'), (SHA, '../123'), (SHA, '0')]:
                with self.assertRaises(ValueError): package(root, sha, run)
            (root / 'target/release/worklog-studio.exe').write_bytes(b'not an executable')
            with self.assertRaises(ValueError): package(root, SHA, '123')

    def test_reject_extra_artifact_file(self):
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder); self.fixture(root)
            output = root / 'target/readiness-artifact'; output.mkdir()
            (output / 'private.txt').write_text('synthetic unwanted file')
            with self.assertRaises(ValueError): package(root, SHA, '123')


if __name__ == '__main__':
    unittest.main()
