"""Synthetic positive, benign, redaction, scoping, and tool-failure tests for JWD-118."""
from __future__ import annotations

import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools" / "check_secrets.py"
MANIFEST = ROOT / "tools" / "secret-scanner.json"


def build_synthetic_token(seed: str = "A") -> str:
    """Construct an ephemeral synthetic GitHub PAT shape at runtime without storing a literal."""
    prefix = "".join(["g", "h", "p", "_"])
    body = (seed + "1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8S")[:36]
    return prefix + body


def run_cli(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(SCRIPT), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=60,
    )


class SecretDetectionTests(unittest.TestCase):
    def test_manifest_provenance_is_pinned_and_complete(self) -> None:
        data = json.loads(MANIFEST.read_text(encoding="utf-8"))
        self.assertEqual(data["tool"], "gitleaks")
        self.assertEqual(data["version"], "8.30.1")
        self.assertEqual(data["license"], "MIT")
        self.assertIn("none", data["dataSharing"].lower())
        win = data["platforms"]["windows_x64"]
        self.assertTrue(win["downloadUrl"].startswith("https://github.com/gitleaks/gitleaks/releases/download/"))
        self.assertRegex(win["archiveSha256"], r"^[a-f0-9]{64}$")
        self.assertRegex(win["binarySha256"], r"^[a-f0-9]{64}$")

    def test_synthetic_positive_fails_and_never_prints_secret(self) -> None:
        token = build_synthetic_token("X")
        with tempfile.TemporaryDirectory(prefix="wls-sec-pos-") as tmp:
            leak_file = Path(tmp) / "ephemeral_config.txt"
            leak_file.write_text(f"token = \"{token}\"\n", encoding="utf-8")

            res = run_cli("--mode", "dir", "--target", tmp, "--no-download")
            self.assertEqual(res.returncode, 1, msg=res.stderr)
            self.assertIn("FAIL:", res.stdout)
            self.assertIn("github-pat", res.stdout)
            self.assertNotIn(token, res.stdout)
            self.assertNotIn(token, res.stderr)

            res_json = run_cli("--mode", "dir", "--target", tmp, "--no-download", "--json")
            self.assertEqual(res_json.returncode, 1, msg=res_json.stderr)
            self.assertNotIn(token, res_json.stdout)
            self.assertNotIn(token, res_json.stderr)
            payload = json.loads(res_json.stdout)
            self.assertEqual(payload["status"], "fail")
            self.assertTrue(payload["redacted"])
            self.assertGreaterEqual(payload["findingCount"], 1)
            for finding in payload["findings"]:
                self.assertNotIn("Secret", finding)
                self.assertNotIn("Match", finding)
                self.assertEqual(finding["RuleID"], "github-pat")

    def test_reviewed_benign_case_passes(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-sec-benign-") as tmp:
            benign = Path(tmp) / "README.md"
            benign.write_text(
                "# Benign example\n\nConfigure your personal token in OS credential storage.\n"
                "Placeholder: <your-jira-api-token>\n",
                encoding="utf-8",
            )
            res = run_cli("--mode", "dir", "--target", tmp, "--no-download")
            self.assertEqual(res.returncode, 0, msg=res.stdout + res.stderr)
            self.assertIn("PASS:", res.stdout)
            self.assertIn("0 findings", res.stdout)

    def test_malformed_config_fails_visibly_as_error(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-sec-badcfg-") as tmp:
            bad_cfg = Path(tmp) / "broken.toml"
            bad_cfg.write_text("[extend\nuseDefault = invalid\n", encoding="utf-8")
            res = run_cli("--mode", "dir", "--target", tmp, "--config", str(bad_cfg), "--no-download")
            self.assertEqual(res.returncode, 2)
            self.assertIn("ERROR:", res.stderr)

    def test_tampered_binary_checksum_fails_visibly(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-sec-badbin-") as tmp:
            fake_bin = Path(tmp) / "gitleaks.exe"
            fake_bin.write_bytes(b"not-the-pinned-gitleaks-binary")
            res = run_cli("--mode", "dir", "--target", tmp, "--binary", str(fake_bin), "--no-download")
            self.assertEqual(res.returncode, 2)
            self.assertIn("SHA-256 mismatch", res.stderr)

    def test_missing_binary_with_no_download_fails_visibly(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-sec-nocache-") as tmp:
            res = run_cli("--mode", "dir", "--target", tmp, "--cache-dir", tmp, "--no-download")
            self.assertEqual(res.returncode, 2)
            self.assertIn("missing and downloads disabled", res.stderr)

    def test_scoped_suppression_only_allows_exact_reviewed_path(self) -> None:
        token_allowed = build_synthetic_token("Q")
        token_blocked = build_synthetic_token("Z")
        with tempfile.TemporaryDirectory(prefix="wls-sec-scope-") as tmp:
            tmp_path = Path(tmp)
            reviewed_file = tmp_path / "reviewed_fixture.txt"
            reviewed_file.write_text(f"sample = \"{token_allowed}\"\n", encoding="utf-8")

            scoped_cfg = tmp_path / "scoped.toml"
            scoped_cfg.write_text(
                'title = "Scoped test"\n'
                "[extend]\n"
                "useDefault = true\n"
                "[[allowlists]]\n"
                'description = "Temporary synthetic test suppression"\n'
                'paths = [''' + json.dumps(r"reviewed_fixture\.txt$") + "]\n",
                encoding="utf-8",
            )

            pass_res = run_cli("--mode", "dir", "--target", tmp, "--config", str(scoped_cfg), "--no-download")
            self.assertEqual(pass_res.returncode, 0, msg=pass_res.stdout + pass_res.stderr)

            unscoped_file = tmp_path / "other_file.txt"
            unscoped_file.write_text(f"leak = \"{token_blocked}\"\n", encoding="utf-8")
            fail_res = run_cli("--mode", "dir", "--target", tmp, "--config", str(scoped_cfg), "--no-download")
            self.assertEqual(fail_res.returncode, 1, msg=fail_res.stdout + fail_res.stderr)
            self.assertNotIn(token_blocked, fail_res.stdout)
            self.assertNotIn(token_blocked, fail_res.stderr)
            self.assertIn("other_file.txt", fail_res.stdout)

    def test_changes_mode_detects_working_tree_and_commit_leaks(self) -> None:
        token = build_synthetic_token("M")
        with tempfile.TemporaryDirectory(prefix="wls-sec-git-") as tmp:
            repo = Path(tmp)
            def git(*cmd: str) -> None:
                subprocess.run(["git", *cmd], cwd=repo, check=True, capture_output=True, text=True)

            git("init")
            git("config", "user.name", "Synthetic Test")
            git("config", "user.email", "synthetic@example.invalid")
            (repo / "benign.txt").write_text("hello worklog studio\n", encoding="utf-8")
            git("add", "benign.txt")
            git("commit", "-m", "chore: benign baseline")

            clean_res = run_cli("--mode", "changes", "--repo", str(repo), "--no-download")
            self.assertEqual(clean_res.returncode, 0, msg=clean_res.stdout + clean_res.stderr)

            # Unstaged non-ignored file with synthetic token must fail changes mode.
            (repo / "draft.txt").write_text(f"api_token = \"{token}\"\n", encoding="utf-8")
            wt_res = run_cli("--mode", "changes", "--repo", str(repo), "--no-download")
            self.assertEqual(wt_res.returncode, 1, msg=wt_res.stdout + wt_res.stderr)
            self.assertNotIn(token, wt_res.stdout)
            self.assertNotIn(token, wt_res.stderr)
            self.assertIn("working-tree", wt_res.stdout)

            # Committing the synthetic token must also fail HEAD commit scan.
            git("add", "draft.txt")
            git("commit", "-m", "test: ephemeral synthetic token")
            head_res = run_cli("--mode", "changes", "--repo", str(repo), "--no-download")
            self.assertEqual(head_res.returncode, 1, msg=head_res.stdout + head_res.stderr)
            self.assertNotIn(token, head_res.stdout)
            self.assertNotIn(token, head_res.stderr)
            self.assertIn("git:-1", head_res.stdout)


if __name__ == "__main__":
    unittest.main()
