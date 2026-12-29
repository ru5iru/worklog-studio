# Corrective UI planning verification - 2026-12-29

Purpose: record actual checks for the authorized corrective plan, separately from future product acceptance.
Update when: this planning candidate is reviewed or its verification changes; retain historical task evidence.

## Scope and baseline

Owner authorized task/reference-document updates for the reported UI findings and oversized floating timer, preserving DONE statuses. Clean accepted Studio main began at 7bcdf16b7db79bfb4bc846cdfa81e639ae21428c; canonical reference main is bc99b2b13779082dd39c276c3737d266677c5f9d. Planning branch: docs/plan-ui-ux-corrections. No application implementation or remote action is authorized/performed here.

Before edits, an independent temporary snapshot captured the tracker and SHA-256 manifests of all 459 tracked Studio files and 188 tracked reference files. docs/history/2026-12-29-pre-ui-ux-TASKS.json preserves the exact tracker. All existing statuses/requirements and completed objects must remain identical.

## Baseline observed

- python tools/check_repository.py . --brownfield: PASS, exit 0.
- python tools/check_project.py: PASS, exit 0.
- python tools/render_roadmap.py: PASS, exit 0; generated roadmap matched.
- Clean main; tracker 95 DONE/36 TODO. The preceding audit ran 34 frontend tests and typecheck successfully, compared source colors and saved native captures, and ran a source detector with no pattern findings. It did not repeat a live native interaction/DPI session.

## Change boundary

Seven new TODOs JWD-132..138; five existing TODO tasks extended additively (JWD-042/043/045/046/050). Current counts: 138 tasks, 95 DONE/43 TODO, 118 MVP/20 LATER and 75 unchanged requirements. Reuse existing native walkthrough/release tasks. The compact timer dimensions are proposed working targets pending implementation measurement/visual review. Updating docs does not fix the actual defects.

## Candidate verification

| Check | Observed result |
| --- | --- |
| `python tools/check_repository.py . --brownfield --previous-plan docs/history/2026-12-29-pre-ui-ux-TASKS.json` | PASS, exit 0; structural/history contract, not runtime correctness |
| `python tools/check_project.py` | PASS, exit 0; roadmap/requirement/local-link and frontend/core boundary checks |
| `python tools/render_roadmap.py` | PASS, exit 0; generated roadmap matches canonical tracker |
| `python tools/check_diagrams.py --mode check` | PASS, exit 0; catalog/traceability/security/SVG freshness; diagram implementation status unchanged |
| `python -m unittest discover -s tools -p test_project.py` | PASS, 13 tests, exit 0 |
| `python -m unittest discover -s tools -p test_checker.py` | PASS, 37 tests, exit 0 after authorized temporary-fixture access; initial restricted run had four permission errors, not an accepted run |
| Independent snapshot/Git/archive comparison | PASS: archive byte-equal independent pre-edit snapshot and accepted Git object; 131 old statuses, all 95 DONE objects, all 75 requirement objects and all prior dependency/acceptance/verification items preserved |
| Scope manifest | PASS: all 459 original tracked Studio files accounted for; tracked changes limited to Markdown/canonical tracker. Application source/tests/config/locks/tools/CI, old evidence/history and all 188 tracked reference files unchanged; task skill copies identical |
| Final tracker/order | PASS: seven TODO additions; five old TODO tasks extended; 138 tasks, 95 DONE/43 TODO, 118 MVP/20 LATER. First eligible MVP in file order is JWD-132, conditional on owner acceptance/integration |
| Independent fresh-agent planning QA | PASS after extending JWD-133 to all bulk/maintenance fixture-date paths and explicitly encoding referenced JWD-042/043 dependencies. Reviewer independently checked source/contrast, history/scope and structural/project/roadmap/whitespace results. Product acceptance was not reviewed |
| `git diff --check` | PASS, exit 0 |

The reviewed plan also corrects stale agent-start/parity summaries and the G13 timer diagram reference. Dates/instants in edit/split/conflict staging preserve intended values unless explicitly changed; bulk/duplicate inputs are reviewable. Compact floating targets include route-scoped CSS/native minima and a measured accessibility escape condition. Main close-to-tray retains dirty notes; explicit Quit composes note protection with existing timer safety.

The initial restricted temporary-snapshot read also failed on filesystem permissions; the authorized read/manifest comparison then passed. No test/assertion was weakened. Full bun quality/advisory refresh, frontend/native build and hosted CI were NOT RUN for this documentation-only revision. The earlier frontend audit results are baseline evidence only. No commit/push/merge was made.

## Not exercised

No native build or live application walkthrough, minimum-size/DPI/floating geometry measurement, live Jira/provider mutation, current hosted policy/CI, advisory refresh, backup/restore, signing or release. No new screenshots or visual goldens are accepted by this plan. Historical DONE tasks and their evidence remain intact; each corrective task must demonstrate actual native behavior and update affected contracts/diagrams when implemented.
