import copy
import importlib.util
import json
from pathlib import Path
import unittest

from check_repository import check_plan
from render_roadmap import render


ROOT = Path(__file__).resolve().parents[1]


class ProjectPlanTests(unittest.TestCase):
    def setUp(self):
        self.plan = json.loads((ROOT / "docs/TASKS.json").read_text(encoding="utf-8"))

    def test_baseline_dependency_graph_and_coverage(self):
        self.assertEqual(check_plan(self.plan, brownfield=True), [])

    def test_historical_ids_and_requirement_descriptions_are_preserved(self):
        # Planning-only status invariants belong to the explicit --previous-plan
        # gate. Normal task execution must be able to advance TODO to DONE.
        current_ids = {task["id"] for task in self.plan["tasks"]}
        current_requirements = {req["id"]: req for req in self.plan["requirements"]}
        for snapshot in ("2026-12-23-initial-TASKS.json", "2026-12-23-pre-critique-TASKS.json"):
            old = json.loads((ROOT / "docs/history" / snapshot).read_text(encoding="utf-8"))
            self.assertEqual(old["taskPrefix"], self.plan["taskPrefix"])
            self.assertTrue({task["id"] for task in old["tasks"]} <= current_ids)
            for req in old["requirements"]:
                for key, value in req.items():
                    self.assertEqual(current_requirements[req["id"]][key], value)

    def prerequisites(self, task_id):
        tasks = {task["id"]: task for task in self.plan["tasks"]}
        result = set()

        def visit(current):
            for dependency in tasks[current]["dependsOn"]:
                if dependency not in result:
                    result.add(dependency)
                    visit(dependency)

        visit(task_id)
        return result

    def test_offline_milestone_and_ownership_precede_jira_work(self):
        for task_id in ("JWD-059", "JWD-008", "JWD-009", "JWD-013", "JWD-065"):
            self.assertIn("JWD-090", self.prerequisites(task_id))
        self.assertIn("JWD-089", self.prerequisites("JWD-007"))
        self.assertIn("JWD-089", self.prerequisites("JWD-013"))
        self.assertIn("JWD-066", self.prerequisites("JWD-065"))
        self.assertIn("JWD-092", self.prerequisites("JWD-015"))

    def test_authentication_applicability_gates_release_not_development(self):
        tasks = {task["id"]: task for task in self.plan["tasks"]}
        self.assertEqual(tasks["JWD-073"]["dependsOn"], [])
        for task_id in ("JWD-005", "JWD-090", "JWD-015"):
            self.assertNotIn("JWD-073", self.prerequisites(task_id))
        self.assertIn("JWD-073", self.prerequisites("JWD-049"))

    def test_publication_surfaces_trace_individual_confirmation(self):
        tasks = {task["id"]: task for task in self.plan["tasks"]}
        for task_id in ("JWD-013", "JWD-065", "JWD-021", "JWD-022", "JWD-024", "JWD-025", "JWD-026", "JWD-027", "JWD-092"):
            self.assertIn("FR-041", tasks[task_id]["requirements"])

    def test_retired_ledger_is_replaced_by_reachable_storage_contracts(self):
        requirements = {req["id"]: req for req in self.plan["requirements"]}
        self.assertTrue(requirements["FR-036"]["retiredReason"])
        for task in self.plan["tasks"]:
            if task["status"] != "SUPERSEDED":
                self.assertNotIn("FR-036", task["requirements"])
        for req_id in ("FR-037", "FR-038", "FR-039", "FR-040", "FR-045", "NFR-014", "NFR-015"):
            self.assertTrue(any(req_id in task["requirements"] and task["surface"] != "internal" for task in self.plan["tasks"]))

    def test_roadmap_diagram_includes_later_targets_and_actual_release_edge(self):
        rendered = render(self.plan)
        self.assertIn('P10["10 - iOS application (later)"]', rendered)
        self.assertIn("P7 --> P10", rendered)
        self.assertIn("MVP phases: 0, 1, 2, 3, 4, 5, 6, 7.", rendered)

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
