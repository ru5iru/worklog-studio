# Repository analysis

Purpose: record source-backed findings for reference-style adoption.
Update when: new observations or an accepted migration task change a finding; preserve earlier audit scope.

## 2026-12-28 assessment

Studio base c055428 (clean main); canonical reference bc99b2b (clean main). Read-only source/evidence assessment; no application execution, external provider call or remote-state check. Current capability inventory is [CURRENT_STATE.md](CURRENT_STATE.md).

| Finding | Priority / evidence status | Observed evidence and impact | Mitigation / verification |
| --- | --- | --- | --- |
| RA-015 Visual authority omitted | High; verified | AGENTS called the reference behavioral-only; DESIGN chose a separate framed-sheet. New UI could drift despite functional parity | NFR-021, STYLE_GUIDE and D-077 now define authority; JWD-126/131 implement/check it |
| RA-016 Shared styling differs | High; verified in source | Reference index.css plus final workspace.css define coordinated themes/blue components/compact geometry/JetBrains Mono; Studio styles.css uses light teal/black/IBM Plex Mono | JWD-126/127; compare computed tokens/fonts/components in both themes |
| RA-017 Reusable structure not migrated | High; verified in source | App/PersonalWorkspace/JiraWorkspace render working features as diagnostic settings sections; no exact source-screen adoption map | DESIGN maps existing and future screens; JWD-128/129/130 migrate real paths with behavior regressions |
| RA-018 Visual evidence gate absent | Medium; verified in tracker | Navigation diagrams and phase E2E cover behavior, not reference tokens/appearance | JWD-131 comparisons/native keyboard/window walkthrough; later screen acceptance extends it |
| RA-019 Current documentation stale | Medium; verified | README/DESIGN/CURRENT_STATE/architecture/spec still described vanilla bootstrap despite 77 DONE task records and React/native/product source | This authorized docs revision corrects active summaries; historical records remain capture-time evidence |

The reference's final CSS overrides are material: older globals hex colors and Inter declarations are superseded. Frozen standalone HTML, browser credential/proxy mechanisms, remote font transport and incidental defects are excluded. Reuse appearance/structure with the safe native architecture. No performance, security or runtime claim is inferred from this source comparison.

## Historical 2026-12-24 findings

The following prior inventory is retained verbatim as capture-time history, not the current application state.


Scope: owner-authorized SSDLC planning from pushed diagram commit 2040a62; local main remains 87cf482. The SSDLC branch is stacked on the pending diagram revision, not represented as integrated main. Existing product source, dependencies, fixtures and CI remain unchanged. No roadmap implementation, live provider calls or remote operations are authorized by this documentation update.

| Finding | Evidence | Planned disposition |
| --- | --- | --- |
| RA-001: metadata starter, no product implementation | frontend/src, crates/worklog-core and src-tauri bootstrap | Preserve observed honesty; all 125 tasks remain TODO |
| RA-002: first publication expected importer behavior scheduled later | Pre-critique JWD-065/015 versus JWD-066 | Owner selected no persistent import; transient reader JWD-066 now precedes JWD-065 |
| RA-003: permanent published ledger adds unwanted storage/mirroring | Prior DATA_MODEL/FR-036; owner decision interview | Retire FR-036; atomic minimal receipt/cleanup and bounded session history |
| RA-004: no-ID lost-create response cannot be matched by receipt ID alone | Prior DATA_MODEL publication-link contract | JWD-091/092 guided evidence-backed reconciliation; never guess or resend |
| RA-005: process ownership was only deferred lifecycle coverage | Earlier JWD-019/074 | JWD-089 before storage/publishing plus JWD-013 durable atomic claim |
| RA-006: provisional vanilla UI for a substantial interface | Earlier D-008; owner chose React | JWD-087 planned; no React dependency or source implementation now |
| RA-007: first daily-use feedback arrived late | Earlier full Summary phase and no initial local list/total | JWD-088/090 first offline milestone, JWD-029 shared range rules earlier |
| RA-008: backup/lifecycle defaults unconfirmed | Earlier daily/seven proposal and D-041 | Owner selected configurable Daily/Never, three-copy retention and Quit choices |
| RA-009: token guidance scope ambiguous for local independent tool | REST warning and Marketplace-scoped requirements | JWD-073 is a release applicability assessment; no invented approval/prohibition or native-product block |
| RA-010: current-state docs described earlier checkout state | Git main/origin at inspected base | Current instructions/evidence now distinguish present facts from historical records |
| RA-011: phase renderer hard-coded earlier phase numbers | tools/render_roadmap.py | Derive diagram edges/release phase labels from canonical dependencies; protect with focused tooling tests |
| RA-012: native feasibility unverified | Missing Cargo.lock and tool-discovery result | JWD-001 remains first native task; JWD-115 is first documentation task; no claimed native PASS |

The original jira-time-tracker remains read-only behavioral reference. Pre-critique task/spec/decision snapshots and prior evidence are preserved; history validation and source hashes are verification of planning scope, not proof that the proposed application works.

Diagram finding RA-013: only ARCHITECTURE.md target overview and the generated roadmap graph exist; a formal model set, conceptual/relational views and scenario failure diagrams are absent. [DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) inventories required/conditional views. JWD-093 through JWD-114 address this gap without product or dependency changes. The planning tools are unchanged; the existing baseline passed 51 Python tests, seven IPC tests and frontend type/build checks before edits.

SSDLC finding RA-014: planned security features/design/release review exist, but formal threat/finding lifecycle, early security automation, artifact-bound SBOM/provenance and post-release disclosure/response readiness were not explicit backlog deliverables. JWD-115 through JWD-125 address those gaps and extend existing consumers. This update changes plans/docs only; no security control is implemented or hosted setting verified. The current tracker has 125 TODO tasks and 74 requirements.
