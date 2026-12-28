"""Render the human roadmap from canonical JSON; no dependency installation."""
import argparse
import json
from pathlib import Path


def render(plan):
    lines = ["# Implementation roadmap", "", "`docs/TASKS.json` is canonical for task content and state. This rendering has no duplicate status column.", "", "The owner-confirmed Worklog Studio revisions retain historical JWD IDs. File order is dependency order, not numeric order. TASKS.json owns current task statuses; completed records are preserved. Use brownfield validation; later tasks are not selected automatically.", "", "Run `python tools/render_roadmap.py --write` after an approved plan change. One task per invocation; prerequisites require accepted integration, not candidate-branch DONE.", "", "## Phase dependency overview", "", "```mermaid", "flowchart LR"]
    phases = {}
    for task in plan["tasks"]:
        key = int(task["phase"].split(" ", 1)[0])
        phases.setdefault(key, task["phase"])
    for key, label in phases.items():
        lines.append(f'  P{key}["{label}"]')
    task_phases = {task["id"]: int(task["phase"].split(" ", 1)[0]) for task in plan["tasks"]}
    edges = set()
    for task in plan["tasks"]:
        target = task_phases[task["id"]]
        for dependency in task["dependsOn"]:
            source = task_phases[dependency]
            if source != target:
                edges.add((source, target))
    for source, target in sorted(edges):
        lines.append(f"  P{source} --> P{target}")
    mvp = sorted({task_phases[t["id"]] for t in plan["tasks"] if t["release"] == "MVP"})
    later = sorted({task_phases[t["id"]] for t in plan["tasks"] if t["release"] == "LATER"})
    lines += ["```", "", "Per-task prerequisites below are authoritative. MVP phases: " + ", ".join(map(str, mvp)) + ". Later/owner-selected phases: " + ", ".join(map(str, later)) + ". The first offline milestone precedes Jira publication; authentication applicability is a public-release check."]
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
