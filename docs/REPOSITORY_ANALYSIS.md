# Repository analysis

Purpose: record source-backed UI/reference findings and their corrective ownership.
Update when: new observations or an accepted migration task change a finding; preserve earlier audit scope.

## 2026-12-29 prototype-first planning finding

Accepted input fd11b91 includes the earlier corrective plan, not an approved complete HTML screen baseline. The owner now requires an inventory and separate prototype task set before further development.

| Finding | Evidence / impact | Planned disposition |
| --- | --- | --- |
| RA-027 Complete screen/flow approval is missing | Verified in accepted plan/evidence: style adoption and source findings exist, but no complete standalone HTML prototype or exact-artifact owner approval; continuing implementation can lock in unresolved layouts/flows | PROTOTYPE_PLAN inventories 54 review surfaces/all 44 active MVP FRs; NFR-022 and JWD-139..150 gate every old TODO on explicit design approval and implementation-plan alignment |

This revision assesses requirements/task/diagram/source contracts; it creates no rendered prototype, native run or design acceptance. The earlier RA-020..026 findings and historical evidence remain unchanged. UI inventory includes native OS handoffs only as future labelled proxies. Browser approval will not establish native/provider/security correctness.

## 2026-12-29 UI/UX follow-up

Inspected clean main 7bcdf16 and reference bc99b2b. All 28 Dark/Light reference HSL values match; fonts, controls, shell and saved native Summary/tools captures show substantial visual adoption. The earlier teal migration findings below are historical. The audit ran 34 frontend tests and typecheck (PASS), and an Impeccable source scan returned no pattern findings. Source assertions/detector silence did not expose the interaction defects below.

| Finding | Priority / evidence | Impact and source | Corrective owner / verification |
| --- | --- | --- | --- |
| RA-020 Modal focus resets on rerender | P1; verified source path, not freshly exercised live | OverlayDialog effect focuses Close and depends on onClose; JiraWorkspace/PersonalWorkspace pass inline callbacks. Typing/state updates recreate callbacks and rerun initialization | JWD-132; actual multi-character typing/caret/async update and nested overlay tests |
| RA-021 Fixture calendar defaults and lost timezone context | P1; verified source | PersonalWorkspace initializes 2026-12-28T09:00/UTC and daily date, Summary fixes its anchor date, Heatmap fixes December 2026. Week-to-entry callback omits the selected Summary zone; JiraWorkspace bulk/edit/duplicate/split/conflict staging also submits fixture start/timezone values, risking unintended start changes. Raw ISO timestamps appear in everyday copy | JWD-133, consumed by JWD-043; injected native clock/zone boundaries, Asia/Colombo handoff/save and maintenance source-instant regressions |
| RA-022 Dirty notes can be replaced | P1; verified source | JiraWorkspace note-loading effect replaces noteBody when inspected changes; dirty comparison only displays a badge. Same-issue metadata refresh/import can also replace it | JWD-134; Save/Discard/Cancel, failed save and async identity regressions |
| RA-023 Keyboard/inspector gaps | P1; verified source | Assigned li rows have onClick without keyboard selection. Custom aria-modal inspector drawer bypasses shared focus/Escape management; template trash action lacks a name | JWD-135; native keyboard drawer/list and rendered name/focus/unique-ID checks |
| RA-024 Inherited text contrast | P1; calculated from source HSL, rendered verification pending | Approximate ratios: dark white/primary 3.2:1, dark hint/card 4.3:1; light hint/card 3.69:1. These are normal-size text usages | JWD-136; composited pair measurements and accessible semantic token choices, retaining reference identity |
| RA-025 Floating timer occupies too much space | P2; owner-observed, source bounds verified | lib.rs sets 360x220 default/300x180 minimum logical client pixels. FloatingTimerView includes separate header/body, both Pause and Resume, theme/ACL diagnostics and raw pause counts | JWD-137; compact STYLE_GUIDE working targets and actual native state/DPI/client-bound evidence |
| RA-026 Daily workflow hierarchy and timer clutter | P2; source/capture review recommendation | Full template creation sits before saved daily entries; main timer exposes secondary window/sleep-gap actions continuously. Core daily work becomes harder to scan/reach | JWD-138; on-demand template management/contextual controls and default/minimum native walkthrough |

Source locations: frontend/src/components/OverlayDialog.tsx; PersonalWorkspace.tsx; JiraWorkspace.tsx; SummaryWorkspace.tsx; summary/SummaryHeatmapView.tsx; frontend/src/styles.css; frontend/src/App.tsx; src-tauri/src/lib.rs::open_floating_timer_window. Scope is synthetic/local source and committed captures, with no new native session, performance/DPI measurement or live provider/hosted-state check. Reviewed PNGs are 1920x1013, not proof of minimum/floating acceptance. DONE evidence remains valid for its recorded scope and is not rewritten. JWD-045/046/050 consolidate new acceptance; fixes are TODO until implemented and independently exercised.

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
