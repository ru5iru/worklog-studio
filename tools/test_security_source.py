#!/usr/bin/env python3
"""Unit and negative/positive/policy tests for check_security_source.py (JWD-119)."""

from __future__ import annotations

import datetime as dt
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_security_source as sec


def make_clean_workspace(root: Path) -> None:
    (root / "frontend" / "src").mkdir(parents=True)
    (root / "crates" / "worklog-core" / "src").mkdir(parents=True)
    (root / "src-tauri" / "src").mkdir(parents=True)
    (root / "src-tauri" / "capabilities").mkdir(parents=True)
    (root / "tools").mkdir(parents=True)

    (root / "frontend" / "index.html").write_text(
        '<!doctype html><html><head><title>App</title></head><body><script type="module" src="/src/main.tsx"></script></body></html>\n',
        encoding="utf-8",
    )
    (root / "frontend" / "src" / "App.tsx").write_text(
        "export function App() { return <main>Safe</main>; }\n",
        encoding="utf-8",
    )
    (root / "crates" / "worklog-core" / "src" / "lib.rs").write_text(
        "pub fn ok() -> u32 { 1 }\n",
        encoding="utf-8",
    )
    (root / "src-tauri" / "src" / "lib.rs").write_text(
        "pub fn run() {}\n",
        encoding="utf-8",
    )
    (root / "src-tauri" / "tauri.conf.json").write_text(
        json.dumps(
            {
                "app": {
                    "security": {
                        "csp": "default-src 'self'; script-src 'self'; object-src 'none'; frame-ancestors 'none'"
                    }
                }
            }
        ),
        encoding="utf-8",
    )
    (root / "src-tauri" / "capabilities" / "main.json").write_text(
        json.dumps({"identifier": "main", "windows": ["main"], "permissions": ["allow-bootstrap-info"]}),
        encoding="utf-8",
    )
    (root / "tools" / "security-source-exceptions.json").write_text(
        json.dumps({"policy": "ADR-0010", "exceptions": []}),
        encoding="utf-8",
    )


class SecuritySourceAnalysisTests(unittest.TestCase):
    def test_clean_workspace_passes(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_clean_workspace(root)
            code = sec.main(["--root", str(root)])
            self.assertEqual(code, 0)

    def test_unsafe_react_and_corrected_pass(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_clean_workspace(root)
            app = root / "frontend" / "src" / "App.tsx"
            app.write_text(
                "export function App() { localStorage.setItem('k','v'); return <div dangerouslySetInnerHTML={{__html: 'x'}} />; }\n",
                encoding="utf-8",
            )
            active, _, _ = sec.scan_repository(root, root / "tools" / "security-source-exceptions.json")
            rule_ids = {f.rule_id for f in active}
            self.assertIn("SEC-TS-001", rule_ids)
            self.assertIn("SEC-TS-003", rule_ids)
            self.assertEqual(sec.main(["--root", str(root)]), 1)

            # Corrected safe source passes
            app.write_text("export function App() { return <div>Safe</div>; }\n", encoding="utf-8")
            self.assertEqual(sec.main(["--root", str(root)]), 0)

    def test_unsafe_rust_and_sql_interpolation_fail(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_clean_workspace(root)
            rs = root / "crates" / "worklog-core" / "src" / "lib.rs"
            rs.write_text(
                'pub fn bad(id: &str) { let _q = format!("SELECT * FROM t WHERE id = {}", id); unsafe { } }\n',
                encoding="utf-8",
            )
            active, _, _ = sec.scan_repository(root, root / "tools" / "security-source-exceptions.json")
            rule_ids = {f.rule_id for f in active}
            self.assertIn("SEC-RS-001", rule_ids)
            self.assertIn("SEC-RS-003", rule_ids)
            self.assertEqual(sec.main(["--root", str(root)]), 1)

    def test_unsafe_tauri_csp_and_capability_fail(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_clean_workspace(root)
            (root / "src-tauri" / "tauri.conf.json").write_text(
                json.dumps({"app": {"security": {"csp": "default-src 'self' 'unsafe-inline'"}}}),
                encoding="utf-8",
            )
            (root / "src-tauri" / "capabilities" / "main.json").write_text(
                json.dumps({"identifier": "main", "permissions": ["shell:allow-execute"]}),
                encoding="utf-8",
            )
            active, _, _ = sec.scan_repository(root, root / "tools" / "security-source-exceptions.json")
            rule_ids = {f.rule_id for f in active}
            self.assertIn("SEC-CFG-001", rule_ids)
            self.assertIn("SEC-CFG-002", rule_ids)

    def test_valid_scoped_exception_and_expired_or_blanket_rejection(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            make_clean_workspace(root)
            app = root / "frontend" / "src" / "App.tsx"
            app.write_text('export function App() { return <a target="_blank">x</a>; }\n', encoding="utf-8")
            exc = root / "tools" / "security-source-exceptions.json"
            now = dt.datetime(2026, 12, 26, 12, 0, tzinfo=dt.timezone.utc)

            # Valid scoped exception
            exc.write_text(
                json.dumps(
                    {
                        "policy": "ADR-0010",
                        "exceptions": [
                            {
                                "id": "EXC-001",
                                "ruleId": "SEC-TS-005",
                                "path": "frontend/src/App.tsx",
                                "findingId": "WLS-SEC-2026-001",
                                "approver": "ru5iru",
                                "justification": "Reviewed temporary synthetic exception.",
                                "reviewDue": "2026-12-30T00:00:00Z",
                                "expiresAt": "2027-01-05T00:00:00Z",
                                "removalTrigger": "Add rel=noopener noreferrer",
                            }
                        ],
                    }
                ),
                encoding="utf-8",
            )
            active, suppressed, _ = sec.scan_repository(root, exc, now_utc=now)
            self.assertEqual(len(active), 0)
            self.assertEqual(len(suppressed), 1)

            # Due/expired exception fails visibly (ValueError -> exit 2)
            later = dt.datetime(2026, 12, 30, 0, 0, tzinfo=dt.timezone.utc)
            with self.assertRaises(ValueError):
                sec.scan_repository(root, exc, now_utc=later)

            # Blanket directory wildcard fails visibly
            exc.write_text(
                json.dumps(
                    {
                        "policy": "ADR-0010",
                        "exceptions": [
                            {
                                "id": "EXC-002",
                                "ruleId": "SEC-TS-005",
                                "path": "frontend/src/*",
                                "findingId": "WLS-SEC-2026-002",
                                "approver": "ru5iru",
                                "justification": "Blanket attempt",
                                "reviewDue": "2026-12-30T00:00:00Z",
                                "expiresAt": "2027-01-05T00:00:00Z",
                                "removalTrigger": "Never",
                            }
                        ],
                    }
                ),
                encoding="utf-8",
            )
            with self.assertRaises(ValueError):
                sec.scan_repository(root, exc, now_utc=now)

    def test_missing_directory_fails_visibly_exit_2(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            code = sec.main(["--root", str(root)])
            self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
