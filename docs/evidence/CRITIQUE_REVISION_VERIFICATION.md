# Critique-decision planning revision - verification

Date: 2026-12-23 (Asia/Colombo). Input: b29f7f92e982e92640c2dcd34800dbc5b14714e7, clean main tracking origin/main. Branch: docs/plan-critique-decisions. Owner approved the discussed decisions, then explicitly requested updating plan/documents.

## Objective and scope

Apply the agreed critique decisions to active plans/contracts/ADRs/instructions and canonical roadmap. Preserve history and all TODO states; no product implementation, dependency installation, commit/push/merge, provider contact or publication.

## Implementation

Update the concise brief/specification, data/provider/IPC/backup contracts, architecture, security/test/release/workflow/design/reference guidance, current-state/traceability docs and both identical task skills. Add two ADRs and explicit supersession amendments. Archive the prior TASKS/specification/decisions byte-for-byte. Update only the roadmap renderer and focused planning-tool tests outside documentation.

Canonical tracker: 92 TODO tasks, 74 MVP and 18 later across 11 phases. Preserve 86 prior task IDs; add JWD-087 through JWD-092. Preserve all historical requirement descriptions/releases, explicitly retire FR-036, add FR-037 through FR-045 and NFR-014/NFR-015. No roadmap task is completed by this work.

## Best practices followed

Use dependency/file order, real native milestone gates, explicit active versus historical evidence and original descriptions with traceable retirement. Distinguish actual vanilla diagnostics from planned React. Keep SQL/publication and provider commit boundaries honest.

## Decisions and alternatives

Owner selected the offline milestone, React, temporary Jira history, confirmed-content cleanup/minimal receipts, local-only offline reports/CSV, guided unknown recovery, individual confirmation, one instance, Daily/configurable Never backups with three-copy retention and active-timer Quit choices. The prior permanent published ledger and batch-confirmation interpretations are superseded. Authentication applicability is a release check, not a claimed policy determination.

## Design patterns and principles

Cohesive native use cases/ports remain. Pending intents and minimal receipts support recovery without claiming exactly-once remote writes. Session-only report data separates durable local work from requested published history. No new service/runtime plugin system or speculative app abstraction was implemented.

## Errors and vulnerabilities

The initial sandbox run hit four Windows temporary-folder PermissionErrors already seen at baseline. Normal-access baseline checks passed. Local branch/protected skill writes also needed normal authorized filesystem access; no source permissions or security controls were changed.

Plan-specific risks now explicit: no-ID lost-create reconciliation, failed receipt/cleanup transaction, pending-overlay totals, stale-backup replay, transient-history persistence leakage and per-entry confirmation in bulk/split/retry paths. These are planned tests/contracts, not verified product defenses.

## Verification

| Check | Result | Observation |
| --- | --- | --- |
| Pre-change bun run check in sandbox | FAIL, exit 1 | Four temporary-folder access errors in existing tooling tests |
| Pre-change bun run check with normal temp access | PASS, exit 0 | 46 Python tooling tests, seven IPC tests, TypeScript and Vite build |
| Revised graph/requirement coverage check | PASS, exit 0 | Dependency order and active MVP surfaces structurally valid |
| Final bun run check with normal temp access | PASS, exit 0 | 51 Python tooling/plan tests, seven IPC tests, strict TypeScript and Vite production build; same diagnostic output/assets |
| python -B tools/check_project.py | PASS, exit 0 | Roadmap equality, active local links, specification IDs and basic source boundaries |
| python -B tools/check_repository.py . --brownfield --previous-plan docs/history/2026-12-23-pre-critique-TASKS.json | PASS, exit 0 | Preserved prior IDs/descriptions/releases/TODO states; new IDs above 86; explicit FR-036 retirement; valid acyclic dependency order and MVP surfaces |
| Same history comparison against the external pre-change snapshot | PASS, exit 0 with normal temp access | Independent pre-edit snapshot agrees; sandbox-only temp access was denied, then normal access passed |
| python -B tools/check_repository.py . --brownfield --previous-plan docs/history/2026-12-23-initial-TASKS.json --allow-project-rename | PASS, exit 0 | Original history preserved with explicit historical display-name exception only |
| python -B tools/render_roadmap.py | PASS, exit 0 | Generated content equals canonical tracker; diagram/release phases derive from dependencies |
| SHA-256 application/manifest/lock/fixture/CI comparison | PASS | All 33 captured files match pre-edit hashes; corresponding Git diff has no paths |
| Three pre-critique historical snapshots | PASS | Byte-for-byte equality with accepted Git blobs at b29f7f9 |
| Root/discoverable task skill | PASS | Byte-identical after synchronization |
| Existing history/evidence preservation | PASS | No pre-existing historical/evidence file changed; only evidence index updated and new receipt added |
| git diff --check | PASS, exit 0 | No tracked whitespace errors |
| python -B tools/check_environment.py --native | BLOCKED, exit 1 | rustup/rustc/cargo absent from discovered PATH, Cargo.lock missing, vswhere unavailable; usable MSVC/WebView2/native launch not established |
| Native product/installer/mobile/provider/encryption runtime acceptance | NOT RUN | No product implementation, native prerequisites or live credentials; future tasks own these gates |
| Hosted CI, provider contact, commits/push/merge, signing/publication | NOT RUN | No such actions performed; hosted-run state unverified |

Observed tooling: Python 3.13.14, Bun 1.4.4, Node v22.22.1 and Git 2.52.0.windows.1.

Five focused planning regressions cover offline-before-Jira order, startup ownership/reader/recovery prerequisites, authentication as a release-only gate, per-entry confirmation traceability, retired-ledger replacement and the corrected phase diagram (ownership/order share one test). Existing history unit checks now preserve IDs/requirement text without freezing future implementation statuses at TODO; the explicit planning-only --previous-plan commands still enforce unchanged statuses for this revision.

The final storage review also records SQLite free-page reuse/file-size limits and requires logical backup payload exclusion of unreachable remnants; these are future acceptance requirements, not measurements made on a product database.

## Exercised through

The actual planning-tool entry points are the repository/history checker and roadmap renderer, plus existing docs/frontend quality commands. Native scenarios are future acceptance requirements and were not exercised by documentation changes.

## Stand-ins introduced

None. Product code remains the existing clearly labelled diagnostic starter. React/native/provider/backup behavior is explicitly future work.

## Documents affected

Active requirements, decisions/ADRs, architecture, data/API/backup/security/testing/release guidance, reference parity, workflows, root instructions/skill, canonical/generated roadmap, current-state/gap/replanning/baseline docs and changelog. Prior evidence and history stay immutable.

## Transferable learning

Changing whether published data is durable affects reporting, journal cleanup, undo, backup payloads and restored-draft replay, not just one table. Confirmation granularity also changes retry/split/bulk contracts. Structural graph success cannot discover all semantic wiring gaps.

## Risks and follow-ups

Native prerequisites/Cargo.lock/runtime, live sandbox compatibility, established backup integration, app-lock availability, performance budgets, licensing/signing and public authentication applicability remain unverified. No new versions, performance numbers, hosted CI PASS or vendor permission is invented.

## Handoff

Review/integrate the exact planning candidate before product implementation. First eligible product task remains JWD-001. No commit or remote operation is performed by this revision.
