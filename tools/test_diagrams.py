"""Catalog, freshness, security, and syntax-failure tests for JWD-093 diagram tooling."""
from __future__ import annotations

import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "tools" / "check_diagrams.py"
CATALOG = ROOT / "docs" / "diagrams" / "catalog.json"
MANIFEST = ROOT / "tools" / "diagram-renderers.json"


def run_cli(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(SCRIPT), *args],
        cwd=ROOT,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=90,
    )


def copy_minimal_fixture(tmp_dir: Path) -> tuple[Path, Path]:
    """Create a self-contained temp repo copy with catalog, tasks, and one authored example."""
    (tmp_dir / "docs" / "diagrams" / "examples").mkdir(parents=True)
    (tmp_dir / "docs" / "adr").mkdir(parents=True)
    shutil.copy2(ROOT / "docs" / "TASKS.json", tmp_dir / "docs" / "TASKS.json")
    for p in ("synthetic-use-case.puml", "synthetic-use-case.svg", "synthetic-erd.mmd", "synthetic-erd.svg"):
        shutil.copy2(ROOT / "docs" / "diagrams" / "examples" / p, tmp_dir / "docs" / "diagrams" / "examples" / p)

    full_catalog = json.loads(CATALOG.read_text(encoding="utf-8"))
    subset = {
        "schemaVersion": full_catalog["schemaVersion"],
        "updatedOn": full_catalog["updatedOn"],
        "statusDefinitions": full_catalog["statusDefinitions"],
        "entries": [
            # Keep one planned entry (with no artifacts) and two authored examples
            {**full_catalog["entries"][0], "adrs": []},
            next(e for e in full_catalog["entries"] if e["id"] == "TOOL-01"),
            next(e for e in full_catalog["entries"] if e["id"] == "TOOL-04"),
        ],
    }
    cat_path = tmp_dir / "docs" / "diagrams" / "catalog.json"
    cat_path.write_text(json.dumps(subset, indent=2) + "\n", encoding="utf-8")
    return cat_path, tmp_dir / "docs" / "TASKS.json"


class DiagramToolingTests(unittest.TestCase):
    def test_repository_catalog_passes(self) -> None:
        res = run_cli("--mode", "check")
        self.assertEqual(res.returncode, 0, msg=res.stdout + res.stderr)
        self.assertIn("PASS:", res.stdout)

    def test_renderer_manifest_provenance(self) -> None:
        data = json.loads(MANIFEST.read_text(encoding="utf-8"))
        self.assertIn("none", data["dataSharing"].lower())
        puml = data["renderers"]["plantuml"]
        self.assertEqual(puml["license"], "MIT")
        self.assertRegex(puml["sha256"], r"^[a-f0-9]{64}$")
        mmd = data["renderers"]["mermaid"]
        self.assertEqual(mmd["license"], "MIT")
        self.assertRegex(mmd["tarballSha256"], r"^[a-f0-9]{64}$")
        self.assertRegex(mmd["bundleSha256"], r"^[a-f0-9]{64}$")

    def test_missing_source_fails(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-src-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            (repo / "docs/diagrams/examples/synthetic-use-case.puml").unlink()
            res = run_cli("--mode", "check", "--catalog", str(cat_path), "--tasks", str(tasks_path), "--repo", str(repo))
            self.assertEqual(res.returncode, 1)
            self.assertIn("missing diagram source", res.stderr)

    def test_missing_svg_export_fails(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-svg-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            (repo / "docs/diagrams/examples/synthetic-use-case.svg").unlink()
            res = run_cli("--mode", "check", "--catalog", str(cat_path), "--tasks", str(tasks_path), "--repo", str(repo))
            self.assertEqual(res.returncode, 1)
            self.assertIn("missing rendered SVG export", res.stderr)

    def test_stale_render_fails_when_source_changes(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-stale-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            src = repo / "docs/diagrams/examples/synthetic-use-case.puml"
            src.write_text(src.read_text(encoding="utf-8") + "\n' edited without re-render\n", encoding="utf-8")
            res = run_cli("--mode", "check", "--catalog", str(cat_path), "--tasks", str(tasks_path), "--repo", str(repo))
            self.assertEqual(res.returncode, 1)
            self.assertIn("stale", res.stderr.lower())

    def test_broken_catalog_references_fail(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-ref-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            cat = json.loads(cat_path.read_text(encoding="utf-8"))
            cat["entries"][0]["requirements"].append("FR-999")
            cat["entries"][0]["ownerTask"] = "JWD-999"
            cat_path.write_text(json.dumps(cat, indent=2) + "\n", encoding="utf-8")
            res = run_cli("--mode", "check", "--catalog", str(cat_path), "--tasks", str(tasks_path), "--repo", str(repo))
            self.assertEqual(res.returncode, 1)
            self.assertIn("unknown requirement 'FR-999'", res.stderr)
            self.assertIn("unknown ownerTask 'JWD-999'", res.stderr)

    def test_remote_include_is_rejected(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-inc-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            src = repo / "docs/diagrams/examples/synthetic-use-case.puml"
            src.write_text("@startuml\n!include https://example.invalid/evil.puml\nA -> B\n@enduml\n", encoding="utf-8")
            res = run_cli("--mode", "check", "--catalog", str(cat_path), "--tasks", str(tasks_path), "--repo", str(repo))
            self.assertEqual(res.returncode, 1)
            self.assertIn("Remote !include URL is forbidden", res.stderr)

    def test_invalid_plantuml_syntax_fails_verify_syntax(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-puml-err-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            src = repo / "docs/diagrams/examples/synthetic-use-case.puml"
            src.write_text("@startuml\n!pragma layout smetana\nthis is definitely invalid syntax ??? !!!\n@enduml\n", encoding="utf-8")
            res = run_cli(
                "--mode", "check",
                "--catalog", str(cat_path),
                "--tasks", str(tasks_path),
                "--repo", str(repo),
                "--verify-syntax",
            )
            self.assertEqual(res.returncode, 1)
            self.assertIn("PlantUML syntax/render failed", res.stderr)

    def test_invalid_mermaid_syntax_fails_verify_syntax(self) -> None:
        with tempfile.TemporaryDirectory(prefix="wls-diag-mmd-err-") as tmp:
            repo = Path(tmp)
            cat_path, tasks_path = copy_minimal_fixture(repo)
            src = repo / "docs/diagrams/examples/synthetic-erd.mmd"
            src.write_text("erDiagram\n  NOT VALID ===> ???\n", encoding="utf-8")
            res = run_cli(
                "--mode", "check",
                "--catalog", str(cat_path),
                "--tasks", str(tasks_path),
                "--repo", str(repo),
                "--verify-syntax",
            )
            self.assertEqual(res.returncode, 1)
            self.assertIn("Mermaid syntax/render failed", res.stderr)


if __name__ == "__main__":
    unittest.main()
