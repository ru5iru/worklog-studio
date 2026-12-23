import copy
import importlib.util
import json
from pathlib import Path
import unittest

from check_repository import check_plan, check_revision
from render_roadmap import render


ROOT = Path(__file__).resolve().parents[1]


class ProjectPlanTests(unittest.TestCase):
    def setUp(self):
        self.plan = json.loads((ROOT / "docs/TASKS.json").read_text(encoding="utf-8"))

    def test_baseline_dependency_graph_and_coverage(self):
        self.assertEqual(check_plan(self.plan, brownfield=True), [])

    def test_replanning_preserves_prior_ids_requirements_and_statuses(self):
        old = json.loads((ROOT / "docs/history/2026-12-23-initial-TASKS.json").read_text(encoding="utf-8"))
        self.assertEqual(check_revision(old, self.plan, allow_project_rename=True), [])

    def test_required_local_workflows_have_mvp_entry_points(self):
        for rid in ("FR-024", "FR-025", "FR-026", "FR-030", "FR-031", "FR-032", "FR-033"):
            self.assertTrue(any(rid in t["requirements"] and t["release"] == "MVP" and t["surface"] != "internal" for t in self.plan["tasks"]), rid)

    def test_unreachable_mvp_requirement_is_rejected(self):
        plan = copy.deepcopy(self.plan)
        for task in plan["tasks"]:
            task["requirements"] = [req for req in task["requirements"] if req != "FR-004"]
        self.assertTrue(any("FR-004" in error for error in check_plan(plan, brownfield=True)))

    def test_roadmap_is_deterministic_and_current(self):
        self.assertEqual(render(self.plan), (ROOT / "docs/IMPLEMENTATION_ROADMAP.md").read_text(encoding="utf-8"))

    def test_every_phase_ends_in_a_real_walkthrough(self):
        phases = {}
        for task in self.plan["tasks"]:
            phases[task["phase"]] = task
        for last in phases.values():
            self.assertIn("Walk through", last["title"])
            self.assertNotEqual(last["surface"], "internal")

    def test_internal_features_have_reachable_callers(self):
        tasks = {task["id"]: task for task in self.plan["tasks"]}
        for task in tasks.values():
            if task["kind"] == "feature" and task["surface"] == "internal":
                self.assertIn(task["id"], tasks[task["wiredBy"]]["dependsOn"])

    def test_no_authentic_secrets_in_synthetic_fixtures(self):
        fixture = json.loads((ROOT / "fixtures/reference-scenarios.json").read_text(encoding="utf-8"))
        self.assertIn("Synthetic", fixture["classification"])
        self.assertEqual(fixture["issueCase"]["tenant"], "example.atlassian.net")


if __name__ == "__main__":
    unittest.main()
