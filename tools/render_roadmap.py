"""Render the human roadmap from canonical JSON; no dependency installation."""
import argparse
import json
from pathlib import Path


def render(plan):
    lines = ["# Implementation roadmap", "", "`docs/TASKS.json` is canonical for task content and state. This rendering deliberately has no duplicate status column.", "", "Run `python tools/render_roadmap.py --write` after an approved plan change. One task per invocation; prerequisites require accepted integration on main, not merely a local DONE.", "", "## Dependency overview", "", "```mermaid", "flowchart LR", '  P0["0: Native readiness"] --> P1["1: Connect/find/log"]', '  P1 --> P2["2: Timer"]', '  P2 --> P3["3: Maintenance"]', '  P3 --> P4["4: Summary"]', '  P4 --> P5["5: Personal tools"]', '  P5 --> P6["6: Release"]', '  P6 --> P7["7: Optional expansion"]', "```", "", "The per-task prerequisites below are the precise dependency graph. File order is a stable topological execution order; optional phase 7 is never selected automatically."]
    phase = None
    for task in plan["tasks"]:
        if phase != task["phase"]:
            phase = task["phase"]
            lines += ["", "## " + phase]
        lines += ["", "### " + task["id"] + " - " + task["title"], "", "- Release / kind: " + task["release"] + " / " + task["kind"], "- Dependencies: " + (", ".join(task["dependsOn"]) or "None"), "- Requirements: " + (", ".join(task["requirements"]) or "Infrastructure"), "- Surface: " + task.get("surface", "Not declared"), "- Deliverable: " + task["deliverable"]]
        if "wiredBy" in task:
            lines += ["- Wired by: " + task["wiredBy"]]
        lines += ["- Gate: " + (task["gate"] or "Standard owner review and required checks."), "", "Acceptance:", ""]
        lines += ["- " + value for value in task["acceptance"]]
        lines += ["", "Verification:", ""] + ["- " + value for value in task["verification"]]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[1]
    output = render(json.loads((root / "docs/TASKS.json").read_text(encoding="utf-8")))
    target = root / "docs/IMPLEMENTATION_ROADMAP.md"
    if args.write:
        target.write_text(output, encoding="utf-8", newline="\n")
        print("Wrote docs/IMPLEMENTATION_ROADMAP.md")
        return 0
    if not target.exists() or target.read_text(encoding="utf-8") != output:
        print("FAIL: roadmap differs from canonical plan; run with --write after approved edits.")
        return 1
    print("PASS: roadmap matches canonical plan.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
