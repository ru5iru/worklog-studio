"""Project-specific offline checks in addition to the structural plan checker."""
import json
from pathlib import Path
import re
import tomllib

from check_repository import check_repository
from render_roadmap import render


def check(root):
    errors = check_repository(root, brownfield=True)
    plan = json.loads((root / "docs/TASKS.json").read_text(encoding="utf-8"))
    roadmap = (root / "docs/IMPLEMENTATION_ROADMAP.md").read_text(encoding="utf-8")
    if roadmap != render(plan):
        errors.append("Roadmap content differs from canonical TASKS.json")
    for requirement in plan["requirements"]:
        if requirement["id"] not in (root / "docs/PROJECT_SPECIFICATION.md").read_text(encoding="utf-8"):
            errors.append("Specification missing requirement " + requirement["id"])
    for pattern in ("*.ts", "*.tsx", "*.js", "*.jsx"):
        for source in (root / "frontend/src").rglob(pattern):
            text = source.read_text(encoding="utf-8")
            if re.search(r"\bfetch\s*\(|\blocalStorage\b|\bindexedDB\b|\bXMLHttpRequest\b", text):
                errors.append("Direct frontend network/storage access: " + str(source.relative_to(root)))
    core = tomllib.loads((root / "crates/worklog-core/Cargo.toml").read_text(encoding="utf-8"))
    if any("tauri" in key for key in core.get("dependencies", {})):
        errors.append("Core must not depend on Tauri")
    for path in root.rglob("*.md"):
        if path.is_relative_to(root / "docs/history"):
            continue  # Archived original documents keep their original relative context.
        if any(part in ("node_modules", "target", ".git", "output", ".taste-skill") for part in path.parts):
            continue
        content = path.read_text(encoding="utf-8")
        if "templates" not in path.parts and re.search(r"\{\{[^\n]+?\}\}", content):
            errors.append("Unresolved template token: " + str(path.relative_to(root)))
        for target in re.findall(r"\[[^\]]*\]\(([^)]+)\)", content):
            if "://" in target or target.startswith(("#", "mailto:", "<")):
                continue
            candidate = target.split("#", 1)[0]
            if candidate and not (path.parent / candidate).exists():
                errors.append(f"Broken local Markdown link in {path.relative_to(root)}: {target}")
    return errors


if __name__ == "__main__":
    problems = check(Path(__file__).resolve().parents[1])
    for problem in problems:
        print("ERROR: " + problem)
    if not problems:
        print("PASS: project plan, roadmap, local links and basic frontend/core boundaries.")
    raise SystemExit(1 if problems else 0)
