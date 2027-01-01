# Implementation roadmap

`docs/TASKS.json` is canonical for task content and state. This rendering has no duplicate status column.

The owner-confirmed Worklog Studio revisions retain historical JWD IDs. File order is dependency order, not numeric order. TASKS.json owns current task statuses; completed records are preserved. Use brownfield validation; later tasks are not selected automatically.

Run `python tools/render_roadmap.py --write` after an approved plan change. One task per invocation; prerequisites require accepted integration, not candidate-branch DONE.

## Phase dependency overview

```mermaid
flowchart LR
  P0["0 - Design baseline and native readiness"]
  P1["1 - First offline workspace milestone"]
  P2["2 - Jira publication and guided recovery"]
  P3["3 - Persistent timer and Windows lifecycle"]
  P4["4 - Pending maintenance, conflicts and transitions"]
  P5["5 - On-demand Summary and export"]
  P6["6 - Personal tools, backups and data lifecycle"]
  P7["7 - Public Windows release readiness"]
  P8["8 - Optional desktop and authentication expansion"]
  P9["9 - Android application (later)"]
  P10["10 - iOS application (later)"]
  P0 --> P1
  P0 --> P2
  P0 --> P3
  P0 --> P4
  P0 --> P5
  P0 --> P6
  P0 --> P7
  P0 --> P9
  P0 --> P10
  P1 --> P2
  P1 --> P4
  P1 --> P5
  P1 --> P6
  P1 --> P7
  P2 --> P3
  P2 --> P4
  P2 --> P5
  P2 --> P9
  P2 --> P10
  P3 --> P4
  P3 --> P9
  P3 --> P10
  P4 --> P5
  P4 --> P6
  P4 --> P9
  P4 --> P10
  P5 --> P6
  P6 --> P7
  P6 --> P8
  P6 --> P9
  P6 --> P10
  P7 --> P8
  P7 --> P9
  P7 --> P10
```

Per-task prerequisites below are authoritative. MVP phases: 0, 1, 2, 3, 4, 5, 6, 7. Later/owner-selected phases: 8, 9, 10. The first offline milestone precedes Jira publication; authentication applicability is a public-release check.

## 0 - Design baseline and native readiness

### JWD-115 - Define security requirements and acceptance rules

- Release / kind: MVP / docs
- Dependencies: None
- Requirements: NFR-017, NFR-007, NFR-013
- Surface: Documentation: docs/SECURITY_REQUIREMENTS.md -> control/evidence matrix
- Deliverable: docs/SECURITY_REQUIREMENTS.md with project-specific security traceability, responsibility, release/exception criteria and a short secure-development checklist aligned to SSDLC_PLAN.md.
- Gate: Owner accepts security/release criteria and unresolved policy details before dependent work; no new hosted service, license or external action is implied.

Acceptance:

- Map existing/new security requirements and assets to controls, task owners, verification surfaces and retained evidence; preserve the approved desktop/local-data/provider model.
- Define practical responsibilities, severity/release blockers and documented time-bound risk exceptions; exact response targets and cadence remain owner-reviewed policy choices, not invented commitments.
- Include targeted Rust/React/native IPC, credentials, dependency, file/backup and publication guidance; walk representative safe/denied/exception decisions and record unresolved policy details.
- No policy document claims an unimplemented control, active disclosure channel, hosted scan or framework certification.

Verification:

- Open the security requirements/control/evidence matrix and trace representative publication, cross-connection, credential and restore cases to real planned consumers.
- Exercise a blocking finding and a proposed exception through the documented owner-decision rules with synthetic examples.
- Run bun run check and the brownfield repository checker; record review limitations in the task learning record.

### JWD-117 - Harden the repository and build environment

- Release / kind: MVP / security
- Dependencies: JWD-115
- Requirements: NFR-018, NFR-003, NFR-007
- Surface: Engineering: reviewed workflows and repository protection evidence
- Deliverable: Reviewed engineering/workflow controls and docs/ENGINEERING_SECURITY.md covering actual local/CI/repository/release-access protections.
- Gate: Owner authorizes remote administrative changes separately and accepts any equivalent-control decision; unavailable required protections cannot be silently passed.

Acceptance:

- Pin reviewed CI actions to immutable revisions, keep minimal token/job permissions and isolate untrusted change execution from trusted secrets, caches/artifacts and signing/release jobs.
- Document actual repository review/required-check protections, maintainer access/recovery responsibilities and signing/release access controls; distinguish configured policy from observed remote enforcement.
- Exercise allowed/denied paths and workflow safety with synthetic inputs; do not expose credentials or claim a local workflow check proves hosted settings.
- Use compatible free controls where available; required remote setting/account/secret changes need explicit authorization, and an unavailable control needs owner-approved equivalent evidence before acceptance.

Verification:

- Review the exact workflows and dependency/action provenance; run applicable local workflow/permission checks with recorded tool versions.
- Verify repository protections read-only where authorized and record concrete evidence or an owner-approved equivalent gate; do not change remote administration silently.
- Exercise an untrusted-change scenario without real secrets; run bun run check and the brownfield checker.

### JWD-124 - Establish vulnerability triage and remediation

- Release / kind: MVP / docs
- Dependencies: JWD-115
- Requirements: NFR-017, NFR-020
- Surface: Documentation/tracker: vulnerability workflow and synthetic finding walkthrough
- Deliverable: docs/VULNERABILITY_MANAGEMENT.md and tracking/evidence conventions for contextual severity, remediation, exceptions, root-cause analysis and verification.
- Gate: Owner accepts severity, targets, maintenance cadence and exception authority before findings are relied upon; do not invent continuous monitoring or fixed response promises.

Acceptance:

- Track safe finding ID/source, affected versions, contextual impact/severity, owner, response/fix targets, due dates and release disposition without storing secrets.
- Define triage, duplicate/false-positive handling, expiring risk acceptance, fix verification, root-cause review, regression and advisory/release linkage; actual targets/cadence require owner approval.
- Walk synthetic dependency/source/report findings including a release blocker, a rejected suppression and an expiring exception through the documented process.
- Setup acceptance proves the workflow is usable; real later findings/maintenance runs create their own tracked evidence and are never fabricated as completed incidents.

Verification:

- Exercise representative synthetic findings through triage -> fix/exception -> regression verification -> closure/advisory decision and inspect retained fields.
- Check unresolved/overdue/expired-exception release handling and the connection to JWD-047/JWD-051.
- Run bun run check and the brownfield checker; record policy choices and responsible maintenance owner.

### JWD-118 - Automate secret detection

- Release / kind: MVP / setup
- Dependencies: JWD-117, JWD-124
- Requirements: NFR-018, NFR-003
- Surface: Local/CI: documented secret-detection command and redacted report
- Deliverable: Versioned compatible local/CI secret detection, redacted source/history baseline and per-change checks with documented exposure handling.
- Gate: Required findings are fixed or dispositioned under JWD-115/JWD-124; suspected real exposures must not be reproduced in evidence.

Acceptance:

- Scan the repository and relevant source history without printing or retaining discovered secret values; distinguish authentic findings from reviewed synthetic/benign material.
- An isolated ephemeral synthetic positive case fails and a reviewed benign case passes through the real check entry point; scanner errors are visible failures, not clean results.
- Document findings, reviewable scoped suppressions and the exposure-response link to JWD-124/JWD-125; no history rewrite, provider contact or credential revocation occurs without authorization.
- Record official free tool provenance, exact version, data sharing, coverage and integration; do not assume a paid hosted feature is available.

Verification:

- Run the pinned source/history baseline with redacted output and the real changed-content check.
- Demonstrate positive, benign and tool-failure cases without committing real or synthetic secret values to ordinary application fixtures.
- Run bun run check and the brownfield repository checker; record actual local/hosted execution separately.

### JWD-093 - Establish diagram conventions, catalog and local rendering

- Release / kind: MVP / docs
- Dependencies: None
- Requirements: NFR-016, NFR-007, NFR-010
- Surface: Documentation: docs/diagrams/README.md -> Establish diagram conventions, catalog and local rendering
- Deliverable: A navigable docs/diagrams/README.md, versioned source/SVG convention, diagram catalog/coverage matrix and reproducible local render/freshness checks following DIAGRAM_PLAN.md.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Define stable diagram IDs, source/render paths, notation legends, assumptions, requirement/ADR/consumer links and distinct proposed/reviewed/implementation-verified/later status; no fake completed views.
- Verify exact free official renderer distributions, licenses and compatible local commands for formal UML/Chen EER and Mermaid views; no paid service, hosted upload, remote includes or application runtime dependency.
- Render small synthetic notation examples including use case, Chen/EER, sequence/state and ERD; inspect legibility and record actual versions/outputs. Examples are tooling evidence, not application design.
- Check missing sources/exports, invalid syntax, stale renders and broken catalog references with a meaningful failing example; document regeneration and text alternatives. Apply required source/export checks to authored views; explicitly planned TODO catalog entries do not claim artifacts or fail the authoring setup gate.

Verification:

- Run documented local renderer/provenance/version checks and render the synthetic notation examples without public upload.
- Exercise valid and deliberately invalid/missing/stale artifacts through the real diagram-check entry point; record observed failures and recovery.
- Run bun run check and python tools/check_repository.py . --brownfield; open the index/SVG examples and record visual inspection.

### JWD-094 - Draw system context and container boundaries

- Release / kind: MVP / docs
- Dependencies: JWD-093
- Requirements: NFR-016, NFR-001, NFR-009, NFR-010
- Surface: Documentation: docs/diagrams/README.md -> G01
- Deliverable: G01 context.md and containers.md: focused C4 system context and runtime/container views with editable sources and SVG.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show user, desktop app, Jira, OS facilities and selected files, with labelled protocols/data flows and explicit external/system/process boundaries.
- Distinguish React webviews, Tauri host, Rust services, SQLite, bounded RAM and OS credentials without claiming separate services, Docker, an app cloud or hosted helper.
- Explain observed metadata starter separately from proposed target and map boundaries to ARCHITECTURE.md/ADRs.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-095 - Model actors and complete Windows use cases

- Release / kind: MVP / docs
- Dependencies: JWD-094, JWD-115
- Requirements: NFR-016, FR-021, FR-024, FR-025, FR-040, FR-041
- Surface: Documentation: docs/diagrams/README.md -> G02
- Deliverable: G02 use-cases.md: formal UML overview and focused local work, Jira, reporting and recovery use-case diagrams plus a use-case/scenario mapping.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Cover the active MVP feature requirements and canonical reference parity with one personal-user role and relevant supporting OS/provider actors; internal databases/modules are not external actors.
- Separate local save/stage from individually confirmed publication and status changes; cover Needs checking, conflicts, timer, tools, reports, backups, lock, disconnect and erasure.
- Define meaningful include/extend relationships and preconditions; mark mobile/optional expansion later and do not invent team/manager/Marketplace workflows.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-096 - Draw component interfaces and package dependencies

- Release / kind: MVP / docs
- Dependencies: JWD-094
- Requirements: NFR-016, FR-028, NFR-001, NFR-003, NFR-009
- Surface: Documentation: docs/diagrams/README.md -> G03
- Deliverable: G03 components.md and packages.md: UML component/port and package dependency views tied to planned Rust/React/adapter boundaries.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show narrow commands/events, application use cases, portable core, storage/provider/clock/credential/file ports and native composition; distinguish compile-time dependencies from runtime calls.
- Core depends on contracts rather than Tauri, Windows, Jira JSON or SQLite connections; webviews have no direct HTTP/SQL/filesystem authority.
- Map interface responsibilities, connection scope, timer authority and capability boundaries to JWD-006/JWD-059 without inventing unused crates or generic relays.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-097 - Model domain classes, value objects and invariants

- Release / kind: MVP / docs
- Dependencies: JWD-095, JWD-096
- Requirements: NFR-016, FR-023, FR-028, FR-029, FR-037, FR-042
- Surface: Documentation: docs/diagrams/README.md -> G04
- Deliverable: G04 domain.md: UML domain/value-object diagrams and glossary mapped to requirements and portable Rust contracts.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Model profile/project/task/unassigned draft, destination, connection identity, revision, pending change, attempt, receipt, association, conflict, timer and range/coverage values with multiplicity and ownership.
- Distinguish domain concepts, tagged operation variants and persistent tables; state invariants for one destination, positive durations, isolated connections and original split identity.
- Show full active payload versus minimal confirmed identity and memory-only remote history; do not model a hidden permanently counted published ledger.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-098 - Design the conceptual enhanced entity relationship model

- Release / kind: MVP / docs
- Dependencies: JWD-097
- Requirements: NFR-016, FR-021, FR-027, FR-029, FR-037
- Surface: Documentation: docs/diagrams/README.md -> G05
- Deliverable: G05 conceptual-eer.md: genuine Chen/EER conceptual model, notation legend and business-rule mapping before relational design.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show entities, keys, relationship cardinality and mandatory/optional participation for all DATA_MODEL.md entity groups, with profile/connection ownership and receipt/association identity after cleanup.
- Assess meaningful specialization/generalization, categories and weak entities; state disjointness/completeness where used or explain why an extension is unnecessary rather than inventing subtypes.
- Keep conceptual remote worklogs/session coverage outside durable data; distinguish state transitions from EER inheritance and map the conceptual model to the domain glossary.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-099 - Design normalized logical ER relationships

- Release / kind: MVP / docs
- Dependencies: JWD-098
- Requirements: NFR-016, FR-027, FR-037, FR-038, NFR-013
- Surface: Documentation: docs/diagrams/README.md -> G06
- Deliverable: G06 logical-erd.md: logical crow's-foot ER overview/focused views, candidate/composite keys and conceptual-to-relational mapping.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Cover every durable entity group and meaningful relationship in DATA_MODEL.md with cardinality, optionality, ownership and normalized keys; justify deliberate denormalization.
- Receipt and association references survive full draft deletion without dangling foreign keys; assigned-query membership is separate from shared issue entities.
- Show remote worklog history and coverage outside the SQL boundary and exclude secrets; test representative two-connection, unassigned draft, pending split and receipt-only identity examples.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-101 - Draw trust boundaries and privacy data flows

- Release / kind: MVP / docs
- Dependencies: JWD-094, JWD-096, JWD-115
- Requirements: NFR-016, FR-022, FR-027, FR-038, NFR-003, NFR-010, NFR-012, NFR-013
- Surface: Documentation: docs/diagrams/README.md -> G08
- Deliverable: G08 security-data-flows.md: context/level-1 DFDs with data classifications, trust boundaries, permitted storage/flows and control references.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Trace credential input/native verification/OS storage/use, profile lock authorization, connection scope/generation and typed IPC across renderer/native/OS/Jira/file boundaries.
- Distinguish durable unpublished payload, minimal receipts, bounded RAM history, explicit CSV and encrypted snapshots; show exclusion of tokens/keys/history from backups and redacted diagnostics.
- Review synthetic denied/stale/cross-connection requests and local-file authority; use established cryptographic library interfaces only, without primitive design or cryptanalysis.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-102 - Model worklog and publication state transitions

- Release / kind: MVP / docs
- Dependencies: JWD-097, JWD-098
- Requirements: NFR-016, FR-025, FR-026, FR-037, FR-040, FR-041, FR-042, NFR-005
- Surface: Documentation: docs/diagrams/README.md -> G09
- Deliverable: G09 publication-states.md: separate UML worklog/change and publication-attempt state machines with guard/action tables.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Distinguish local-only/draft, staged operations, confirmation invalidation, prepared/sending/rejected/unknown, conflicts, confirmed minimal receipt/cleanup and restored-draft holds; map UI labels to durable states.
- Show exact-entry/revision/target approval, atomic claim and local receipt/cleanup boundaries, storage failure and crash-after-send recovery; never infer an external transaction or exactly-once guarantee.
- A possible remote commit retains necessary content as Needs checking; retry requires supported resolution and fresh approval. Partial splits keep known step IDs and unfinished payload; no automatic resend or fuzzy auto-link.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-100 - Design the proposed SQLite physical ERD and constraints

- Release / kind: MVP / docs
- Dependencies: JWD-099, JWD-101, JWD-102
- Requirements: NFR-016, FR-037, FR-040, FR-042, NFR-008, NFR-013
- Surface: Documentation: docs/diagrams/README.md -> G07
- Deliverable: G07 physical-erd.md: proposed SQLite column/key/constraint/index diagram with lifecycle/deletion and migration mapping; actual DDL reconciliation belongs to JWD-007.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Define proposed SQLite types/nullability, PK/FK/UNIQUE/CHECK constraints, indexes and deletion policies; distinguish database-enforced from application-enforced rules.
- Represent unique entry/revision publication ownership, connection-scoped remote IDs, one timer, surviving receipts/associations and active conflict/operation bodies without retaining completed payloads.
- Walk cleanup, rejection/unknown, partial split, disconnect/erase and backup logical selection through the proposed schema; record unresolved decisions and avoid claiming existing migrations or performance measurements.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-104 - Design Jira connection, publication and uncertain-outcome sequences

- Release / kind: MVP / docs
- Dependencies: JWD-095, JWD-096, JWD-100, JWD-101, JWD-102
- Requirements: NFR-016, FR-001, FR-027, FR-037, FR-040, FR-041, FR-042
- Surface: Documentation: docs/diagrams/README.md -> G11
- Deliverable: G11 jira-sequences.md: separately readable connection, successful publish, rejection/unknown and guided-recovery interaction diagrams.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Verify identity before credential persistence and bind multiple connections safely; each publication uses exact entry confirmation, durable claim, one send, atomic minimal receipt/cleanup and readback.
- Model stale approval/competing send, known rejection/conflict, timeout/drop/crash/cancel after send, acknowledged remote write with local commit failure, and readback failure after durable success.
- Show no-ID unknown creation and stale restored drafts held for read-only evidence-backed reconciliation; explicit linking commits cleanup without mutation, unclear cases stay held, and retry needs fresh confirmation.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-105 - Design maintenance, conflict, bulk and split interactions

- Release / kind: MVP / docs
- Dependencies: JWD-104
- Requirements: NFR-016, FR-005, FR-006, FR-007, FR-008, FR-009, FR-010, FR-026, FR-030, FR-041
- Surface: Documentation: docs/diagrams/README.md -> G12
- Deliverable: G12 maintenance-sequences.md: focused activity/sequence views for edit/delete/duplicate/Undo, conflicts, bulk, split and status transition.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Save/stage/compare/resolve are local/read-only until fresh exact-entry confirmation; estimate behavior, duplicate review and separate per-issue transition confirmation follow reference contracts.
- Bulk has separate approvals/outcomes and bounded sends; split gets both result-entry approvals before either ordered request, preserves original ID/positive total and retains partial/unknown recovery data.
- Show rejection/cancel/conflict/external race and safe retry, transient session-limited Undo and new draft recreation; no blind retry, compensating split deletion or reconstruction from a minimal receipt.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-106 - Design timer states and Windows lifecycle sequences

- Release / kind: MVP / docs
- Dependencies: JWD-096, JWD-101, JWD-102
- Requirements: NFR-016, FR-011, FR-012, FR-034, FR-035, FR-044
- Surface: Documentation: docs/diagrams/README.md -> G13
- Deliverable: G13 timer-lifecycle.md: UML timer state machine and main/floating/tray, sleep/restart, lock and Quit sequences.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Define start/pause/resume/review/save/discard and one revisioned Rust session across windows; local persistence resolves once without publication.
- Show sleep-gap include/exclude accounting, restart/crash recovery, lock and close-to-tray as distinct events; stale window events cannot overwrite newer state.
- Explicit Quit offers Save locally and quit, Pause and quit, or Cancel; failed save keeps the app/session usable. Avoid timer-tick report reloads or unmeasured timing guarantees.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-107 - Design complete reads, report scopes and export interactions

- Release / kind: MVP / docs
- Dependencies: JWD-099, JWD-102, JWD-104
- Requirements: NFR-016, FR-002, FR-013, FR-014, FR-015, FR-016, FR-038, FR-039, NFR-004
- Surface: Documentation: docs/diagrams/README.md -> G14
- Deliverable: G14 reporting-sequences.md: coverage state/read interactions, report aggregation activities and CSV interaction diagrams.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show complete pagination, bounded read retries/concurrency, one month at a time, partial/cancelled ranges and generation invalidation; assigned membership remains independent of shared issue entities.
- Only report opening/manual refresh/affected publication triggers history reads; fetched records/coverage stay in bounded RAM with last-refresh metadata and no background/tray polling.
- Walk trusted-identity deduplication, known-ID overlays, separate unknown amounts and Local entries only; Jira history unavailable fallback including labelled CSV; explain selected-period versus heatmap/Jira-wide scopes.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-108 - Design backup, restore, migration and data-removal flows

- Release / kind: MVP / docs
- Dependencies: JWD-100, JWD-101, JWD-102
- Requirements: NFR-016, FR-020, FR-031, FR-032, FR-033, FR-043, NFR-008, NFR-012
- Surface: Documentation: docs/diagrams/README.md -> G15
- Deliverable: G15 recovery-sequences.md: activities/sequences for automatic/manual backup, validated restore, migration recovery and disconnect/erase.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show allowed logical snapshot -> established encryption -> completed artifact/catalog -> successful-copy rotation; Daily/three defaults, configurable Never, manual exports not pruned, last-good artifact retained on failure.
- Cover wrong password, corruption, missing key, partial write/disk full, restore validation/recovery copy/commit failure and rollback; Never requires explicit approval for a one-off recovery copy or safe cancel.
- Restored provider drafts stay held and timers do not auto-resume; exclude secrets/session history, disclose earlier snapshots retaining former drafts, distinguish disconnect/erase and invalidate late reads without deleting Jira work.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-110 - Design Windows deployment and delivery artifact flows

- Release / kind: MVP / docs
- Dependencies: JWD-094, JWD-096, JWD-101
- Requirements: NFR-016, FR-042, NFR-002, NFR-003, NFR-007, NFR-008, NFR-011
- Surface: Documentation: docs/diagrams/README.md -> G17
- Deliverable: G17 windows-deployment.md and delivery-flow.md: formal UML runtime deployment and source-to-binary/installer/recovery flow.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Show Windows 11 x64, WebView2 windows/tray, native process/services, SQLite/OS credentials/local backup files and outbound Jira HTTPS with protocol/data boundaries.
- Distinguish single app instance from multiple windows and durable send ownership; no local proxy, hidden server, helper/cloud or assumed mobile tray semantics.
- Trace checked-in locks -> automated/manual native checks -> binary -> proposed NSIS/install/upgrade/uninstall/recovery; identify current bundling-disabled starter and owner signing/publication gates without claiming artifacts exist.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-103 - Design offline, startup and lock interactions

- Release / kind: MVP / docs
- Dependencies: JWD-095, JWD-096, JWD-102, JWD-110
- Requirements: NFR-016, FR-021, FR-022, FR-024, FR-042, FR-045
- Surface: Documentation: docs/diagrams/README.md -> G10
- Deliverable: G10 offline-sequences.md: user activities and interaction sequences for first local use, restart, duplicate launch and optional lock.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Walk profile -> project/task or unassigned entry -> native validation/transaction -> saved list/daily total -> restart without a provider or any external mutation.
- Show single-instance routing/focus before storage/publication startup, including hidden/locked main window, rejected sensitive commands and unavailable optional OS verification.
- Show failed save, stale revision, cancel and reopen paths with the data/session that survives; map scenarios to JWD-089/JWD-090 acceptance.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-109 - Map product navigation and user activity paths

- Release / kind: MVP / docs
- Dependencies: JWD-095, JWD-103, JWD-104, JWD-105, JWD-106, JWD-107, JWD-108
- Requirements: NFR-016, FR-014, FR-017, FR-018, FR-019, FR-045, NFR-006, NFR-014
- Surface: Documentation: docs/diagrams/README.md -> G16
- Deliverable: G16 navigation.md: product navigation map and focused user activities/journeys with keyboard/overlay/error-state annotations, not a visual redesign.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Map first local use, entries/projects, optional Jira/inspector, Pending changes/Needs checking/conflicts, timer, all Summary scopes, personal tools/preferences and backup/data-removal screens.
- Show actual planned entry points, back/cancel, empty/loading/failed/offline/locked states, focus restoration and nested overlay ownership; publication remains individually confirmed.
- Include notes/text exchange/linked-file disclosure, templates/recents/command palette and native CSV/file boundaries; cross-reference existing sequences instead of contradictory duplicates.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-001 - Verify Windows toolchain and lock the native workspace

- Release / kind: MVP / setup
- Dependencies: None
- Requirements: NFR-002, NFR-007
- Surface: Windows CI PowerShell: locked bun run desktop:build -> verified private artifact -> native startup diagnostic on the standard-user Windows client
- Deliverable: A real Cargo.lock, verified MSVC Windows CI build host, actual runtime verification on the standard-user Windows client, and automatic locked native CI under owner-approved ADR-0011.
- Gate: Owner approved the CI-build/local-runtime environment and private artifact transfer in ADR-0011 on 2026-12-25. Native readiness still blocks product work until actual CI build/test and local artifact runtime evidence exist; system installation still requires separate authorization and administrator access.

Acceptance:

- Rust 1.100.1 with rustfmt/clippy and MSVC C++/SDK compile-link-run are verified on the Windows CI build host; WebView2 and native bootstrap IPC are exercised on the client using the exact CI-built artifact. Missing client MSVC remains explicitly unavailable, never PASS.
- Generate and review Cargo.lock using Cargo; clean locked CI builds and workspace tests pass, with commit/run/artifact digest and executable identity verified before local runtime testing.
- Automatic Windows quality checks run for every push and pull request; both baseline and native workflows must succeed for the exact candidate. Private one-day development artifacts are bounded, with no skipped job counted as native PASS or release/signing claim.

Verification:

- python tools/check_environment.py --native
- cargo generate-lockfile
- cargo fmt --all -- --check
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- bun run desktop:build

### JWD-116 - Perform threat modeling and document abuse cases

- Release / kind: MVP / security
- Dependencies: JWD-115, JWD-101
- Requirements: NFR-017, NFR-003, NFR-005, NFR-013
- Surface: Documentation: docs/THREAT_MODEL.md -> abuse-case review
- Deliverable: docs/THREAT_MODEL.md with attacker/access assumptions, prioritized threats/abuse cases, mitigation/test ownership and residual decisions using the G08 design.
- Gate: Material design risks require approved mitigation or explicit valid risk disposition before JWD-111; no invented security approval or scope replacement.

Acceptance:

- Cover native/webview/OS/provider/file/build boundaries, untrusted provider content, unauthorized publication, cross-connection confusion, stale approvals/generations, malformed restore inputs and distribution tampering.
- Map each material threat to a control, implementation/verification task, status and reviewed residual risk; record assumptions about same-OS-user/admin access and app-lock/data-at-rest limits.
- Use existing diagrams as inputs and propose only necessary updates; a trust-boundary drawing alone does not complete threat modeling.
- Review significant threats/mitigations before JWD-111, and define triggers to revisit the model after design or platform changes; no cryptographic primitive analysis or live provider attack is included.

Verification:

- Walk representative abuse cases through G08/G09 and relevant interaction/deployment views using synthetic data.
- Check threat -> mitigation -> task/test/evidence links, including an unresolved material risk through the approved decision process.
- Run bun run check and the brownfield repository checker; record actual review findings and owner decisions.

### JWD-111 - Review diagram coverage and the pre-product design baseline

- Release / kind: MVP / docs
- Dependencies: JWD-094, JWD-095, JWD-096, JWD-097, JWD-098, JWD-099, JWD-100, JWD-101, JWD-102, JWD-103, JWD-104, JWD-105, JWD-106, JWD-107, JWD-108, JWD-109, JWD-110, JWD-116
- Requirements: NFR-016, NFR-001, NFR-007
- Surface: Documentation: docs/diagrams/README.md -> Review diagram coverage and the pre-product design baseline
- Deliverable: A reviewed G01-G17 diagram index/coverage matrix, recorded model walkthroughs and resolved contradiction ledger; all product tasks remain unimplemented.
- Gate: Owner accepts the exact design baseline before product modeling JWD-058. Native feasibility JWD-001 and independent authentication research JWD-073 retain no diagram prerequisite.

Acceptance:

- Open every rendered view from the index and check notation, legends, source/render freshness, readability, proposed-versus-observed labels and contract consistency across all groups.
- Trace every active MVP requirement to the useful diagram/scenario groups and existing implementation/acceptance tasks, or give a reviewed no-diagram-needed rationale; exclude retired requirements from live scope.
- Walk offline reopen, two connections, cleanup, no-ID unknown/local-commit failure, conflict/partial split/cancelled bulk, incomplete/stale reads, stale restored draft/failed restore, sleep and Quit failure through connected models.
- Record and resolve material contradictions/open decisions before JWD-058; documentation review is not native/provider/product acceptance and does not select new product scope.
- Review JWD-116 threats, mitigation/test ownership and valid residual-risk decisions under JWD-115/JWD-124 alongside diagram consistency; material unresolved risks cannot pass by diagram review alone.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-120 - Establish continuous dependency vulnerability checks

- Release / kind: MVP / setup
- Dependencies: JWD-001, JWD-117, JWD-118, JWD-124
- Requirements: NFR-018, NFR-007
- Surface: Local/CI: native/frontend/build dependency security gate
- Deliverable: Versioned native/frontend/build dependency advisory checks using actual lockfiles, with coverage/freshness reports and an ongoing update/unsupported-component process.
- Gate: A real Cargo.lock from JWD-001 is required; unsupported/stale scans and unacceptable findings cannot be silently waived. No external monitoring automation is created without authorization.

Acceptance:

- Inspect actual Cargo.lock and bun.lock graphs including direct/transitive and build dependencies; document bundled versus OS/runtime components and any unsupported tool coverage.
- Run compatible maintained free advisory tooling at relevant dependency changes, releases and the owner-approved maintenance cadence; scanner/advisory-data failures cannot masquerade as clean scans.
- Use isolated unsafe/safe dependency cases to prove the real gate and policy handling without introducing a vulnerable production dependency; record source freshness and exact versions.
- Track findings, expiring exceptions and update verification through JWD-124; new dependencies remain locked/reviewed and scans are repeated when later features change the graph.

Verification:

- Run pinned native/frontend/build dependency checks against the actual lockfiles and inspect advisory coverage/freshness.
- Exercise isolated failing, reviewed-safe, stale-advisory and tool-failure cases through the real gate.
- Run bun run check and locked native checks; record reviewable finding disposition and ongoing responsibility.

### JWD-002 - Exercise the real Rust command boundary on Windows

- Release / kind: MVP / spike
- Dependencies: JWD-001, JWD-120
- Requirements: NFR-001, NFR-003
- Surface: Desktop: startup diagnostics
- Deliverable: An evidence-producing IPC spike with real command invocation, denied invalid requests and verified production CSP.
- Gate: IPC and local-only asset policy must pass in a real Windows executable before credential/network features.

Acceptance:

- The packaged diagnostic screen displays the real Rust bootstrap response.
- Unexpected payloads and unauthorized window invocations are denied.
- A plain-browser preview remains visibly unable to report native success.
- Review any added/changed dependency or engineering boundary under the applicable JWD-115/JWD-117/JWD-120 process; prerequisite/tool availability and later analysis coverage remain explicit rather than a fabricated clean scan.

Verification:

- bun run desktop:dev
- Exercise Check native runtime in the built Windows executable.
- Record a denied command attempt and inspect packaged CSP/network requests.

### JWD-003 - Prove the Windows credential adapter with synthetic secrets

- Release / kind: MVP / spike
- Dependencies: JWD-002, JWD-101
- Requirements: FR-001, NFR-003
- Surface: Desktop: developer credential diagnostics
- Deliverable: A replaceable credential-store adapter and evidence for create/read/replace/delete/unavailable behavior using synthetic data.
- Gate: Credential lifecycle must pass before storing a real Jira token; remove developer-only secret test commands from release builds.

Acceptance:

- A synthetic credential round-trip and deletion are exercised through an explicitly labelled diagnostic command.
- Secrets never appear in returned DTOs, application logs or SQLite.
- A locked/unavailable credential store returns an actionable typed error without persisting plaintext.
- Review any added/changed dependency or engineering boundary under the applicable JWD-115/JWD-117/JWD-120 process; prerequisite/tool availability and later analysis coverage remain explicit rather than a fabricated clean scan.

Verification:

- Run adapter integration tests on Windows under a temporary application-specific credential name.
- Use the native diagnostic entry point and confirm cleanup; inspect sanitized output.

### JWD-004 - Prove secondary-window events and lifecycle behavior

- Release / kind: MVP / spike
- Dependencies: JWD-002, JWD-110
- Requirements: FR-012, NFR-002, NFR-003
- Surface: Desktop: developer window diagnostics
- Deliverable: A labelled diagnostic two-window spike with core-owned sequence state and window-specific permissions.
- Gate: Owner reviews actual window behavior before the floating-timer design is finalized.

Acceptance:

- Both windows observe the same Rust-owned diagnostic sequence without relying on shared browser globals.
- Closing and reopening the child window cleans subscriptions; unauthorized commands remain denied.
- Record Windows minimize/restore and suspend/resume observations; identify support gaps before timer implementation.
- Review any added/changed dependency or engineering boundary under the applicable JWD-115/JWD-117/JWD-120 process; prerequisite/tool availability and later analysis coverage remain explicit rather than a fabricated clean scan.

Verification:

- Exercise the native diagnostic windows manually, including suspend/resume.
- Run window/event contract tests and verify the child capability excludes credential mutations.

### JWD-069 - Prove encrypted backup and recovery key handling

- Release / kind: MVP / spike
- Dependencies: JWD-002, JWD-003, JWD-108
- Requirements: FR-031, FR-032, FR-033, NFR-012
- Surface: Windows: developer backup proof with synthetic data
- Deliverable: A synthetic-data proof and ADR selecting an established encrypted format/library and local/portable key lifecycle.
- Gate: Owner accepts format/key/recovery trade-offs and dependency provenance before backup implementation.

Acceptance:

- Compare maintained library/format options without custom cryptographic primitives; record license, provenance and target constraints.
- Prove unattended local-key encryption and user-password portable export/restore; tokens/device keys are excluded from portable content.
- Wrong password, truncation/tampering and interrupted writes leave the original data and last good backup intact; finalize streams and avoid leftover plaintext backups.
- Review any added/changed dependency or engineering boundary under the applicable JWD-115/JWD-117/JWD-120 process; prerequisite/tool availability and later analysis coverage remain explicit rather than a fabricated clean scan.

Verification:

- Run synthetic round-trip and failure tests using the selected established library.
- Record actual Windows behavior and mobile compatibility as verified or pending.

### JWD-005 - Walk through the native readiness scenarios

- Release / kind: MVP / test
- Dependencies: JWD-003, JWD-004, JWD-069
- Requirements: NFR-002, NFR-003, NFR-007, NFR-009, NFR-012
- Surface: Desktop: installed or unpacked Windows diagnostic executable
- Deliverable: A real-entry-point phase report and stop/go decision for the selected stack.
- Gate: Owner accepts actual native runtime, credential/window behavior and backup feasibility. JWD-073 is a standalone authentication applicability check before public Jira release, not a prerequisite for offline or native product development.

Acceptance:

- Launch the built app from Explorer, exercise runtime/credential/window diagnostics and capture observations.
- Dependency licenses, Rust/CLI compatibility and deferred decisions are recorded.
- Remove misleading diagnostic stand-ins or tie each retained developer diagnostic to its removal task.

Verification:

- Walk S0 and native-boundary parts of S9 using the Windows diagnostic artifact; publication recovery is exercised later in JWD-015.
- python tools/check_repository.py . --brownfield
- bun run check

## 1 - First offline workspace milestone

### JWD-058 - Define provider-neutral local worklog entities

- Release / kind: MVP / setup
- Dependencies: JWD-005, JWD-111
- Requirements: FR-021, FR-023, FR-024, FR-027, FR-029, NFR-009, NFR-013
- Surface: internal
- Deliverable: Rust domain types for local profile/project/task/worklog, external references, pending revisions and publication receipts.
- Gate: Standard owner review and required checks.

Acceptance:

- Local IDs never depend on Jira keys; a worklog may omit a project, task and external target.
- Connection IDs distinguish identical issue/worklog IDs from different accounts; allow at most one external target per entry.
- The pure core has no Tauri, Windows, provider JSON, SQL or UI imports.

Verification:

- Run Rust entity/invariant tests with two providers and colliding remote IDs.
- Review the public type dependency graph and DATA_MODEL.md.

### JWD-006 - Define Rust application ports and command result contracts

- Release / kind: MVP / setup
- Dependencies: JWD-058, JWD-096
- Requirements: NFR-001, NFR-003
- Surface: Cargo: workspace contract tests
- Deliverable: Typed profile/connection/entity IDs, bounded DTOs, safe errors and application ports independent of Tauri, OS APIs, provider JSON and SQLite.
- Gate: Standard owner review and required checks.

Acceptance:

- Domain code has no Tauri, DOM or SQLite dependencies.
- Every error includes a stable code and retry/reconcile guidance without secret/raw upstream bodies.
- Document concrete callers and validation limits before adding feature commands.

Verification:

- cargo test --workspace --locked
- Review docs/INTERFACE_CONTRACTS.md and architecture dependency boundaries.

### JWD-087 - Establish React and TypeScript product presentation

- Release / kind: MVP / setup
- Dependencies: JWD-006, JWD-109
- Requirements: NFR-014, NFR-001, NFR-003, NFR-006
- Surface: Desktop: React startup diagnostics
- Deliverable: A React/Vite presentation foundation with typed native bridge, scoped UI state and bundled assets; diagnostic honesty remains intact.
- Gate: Standard owner review and required checks.

Acceptance:

- Resolve reviewed exact React and build-plugin versions using Bun, update the text lockfile and THIRD_PARTY, and keep all authoritative rules in Rust.
- Render the existing honest native diagnostic through React without adding worklog features or remote scripts.
- Establish reusable form/overlay/focus boundaries and narrow native DTO subscriptions; do not add a framework server or general frontend persistence.
- Production bundle analysis records actual assets and sizes; no runtime or memory advantage is asserted without measurements.
- Extend frontend boundary checks to React TSX/JSX sources when introducing them, so native-only networking/storage rules remain checked.
- Review any added/changed dependency or engineering boundary under the applicable JWD-115/JWD-117/JWD-120 process; prerequisite/tool availability and later analysis coverage remain explicit rather than a fabricated clean scan.

Verification:

- Run frozen Bun installation, frontend contract checks, typecheck and production build.
- Launch the Windows artifact and exercise keyboard focus and real bootstrap IPC.

### JWD-012 - Specify duration and timezone worklog input rules

- Release / kind: MVP / feature
- Dependencies: JWD-006
- Requirements: FR-004, FR-013, FR-024
- Surface: internal
- Deliverable: Pure Rust duration/start-time validation with reference fixtures and explicit DST ambiguity policy.
- Wired by: JWD-014
- Gate: Standard owner review and required checks.

Acceptance:

- 30 means 1800 seconds; 1.5h and 1h 30m mean 5400 seconds; zero, negatives, unsupported d units and overflow are rejected.
- Local date/time uses the configured IANA zone; nonexistent/ambiguous DST times require an explicit resolution instead of silent normalization.
- Reference quarter-hour defaults carry date rollover correctly.

Verification:

- Run table-driven Rust tests using fixtures/reference-scenarios.json and added boundaries.
- Document DST and rounding examples in contracts.

### JWD-029 - Implement timezone ranges and period metrics in Rust

- Release / kind: MVP / feature
- Dependencies: JWD-012
- Requirements: FR-013
- Surface: internal
- Deliverable: Pure timezone ranges, daily and selected-period metrics reusable by the first offline list and later transient-history Summary.
- Wired by: JWD-088
- Gate: Standard owner review and required checks.

Acceptance:

- Monday-Sunday, month and normalized custom ranges include the correct local dates.
- Average is per logged day; on-target uses 90 percent of target and all selected weekdays including future dates.
- Grid and CSV selection share the same range; timezone/DST boundaries match the characterized cases.

Verification:

- Run fixture parity tests for Asia/Colombo and America/New_York DST boundaries.
- Compare Rust outputs to documented expected results, not browser calls.

### JWD-119 - Automate security-focused source analysis

- Release / kind: MVP / setup
- Dependencies: JWD-001, JWD-087, JWD-117, JWD-124
- Requirements: NFR-018, NFR-001, NFR-003, NFR-014
- Surface: Local/CI: security-source-analysis gate for native and React sources
- Deliverable: Compatible versioned Rust/TypeScript/React/configuration security analysis integrated with existing quality commands and documented finding/suppression rules.
- Gate: Required findings and coverage gaps need disposition before further workspace feature work; no paid/cloud code-upload service is silently adopted.

Acceptance:

- Analyze actual native and React source/configuration after JWD-087; retain Clippy, strict TypeScript and existing tests rather than treating them as proof of all security properties.
- Select maintained free tools/checks with verified target/language compatibility; record rule coverage, exclusions, tool failure handling and narrowly scoped reviewed suppressions.
- Demonstrate a meaningful isolated unsafe-source failure and a corrected pass through the real analysis command; no deliberately vulnerable application behavior ships.
- Use the accepted finding/exception criteria; unavailable or failed native analysis remains visible and cannot be substituted by a successful browser-only build.

Verification:

- Run the documented pinned analysis checks on real Rust/React/configuration sources and inspect sanitized findings.
- Exercise isolated negative/corrected/tool-failure examples and suppression expiry/justification handling.
- Run bun run check and the established locked native gates; record local and hosted results honestly.

### JWD-089 - Establish single-instance startup ownership

- Release / kind: MVP / feature
- Dependencies: JWD-005, JWD-087, JWD-103, JWD-110, JWD-119
- Requirements: FR-042, NFR-003
- Surface: Windows: launch and duplicate launch
- Deliverable: A native startup guard that routes duplicate launches to the existing process before storage or publication services start.
- Gate: Standard owner review and required checks.

Acceptance:

- A second launch focuses the existing app without creating another timer, database worker or publisher.
- The main and floating windows remain supported inside the one application instance; focusing a locked app never unlocks it.
- Crash/relaunch releases ownership safely; no generic local HTTP relay is introduced.

Verification:

- Launch twice from Explorer while main is visible, hidden and locked.
- Kill/relaunch the synthetic artifact and inspect process/service ownership.

### JWD-007 - Initialize versioned SQLite application storage

- Release / kind: MVP / setup
- Dependencies: JWD-006, JWD-089, JWD-100, JWD-102
- Requirements: NFR-008, FR-019, FR-020, FR-021, FR-024, FR-027, NFR-013
- Surface: Desktop: storage diagnostics
- Deliverable: Versioned per-profile SQLite storage for local projects/tasks/unpublished work, connections, minimal receipts and unresolved operation payloads; no permanent published-history tables.
- Gate: Standard owner review and required checks.

Acceptance:

- A new database initializes once and survives application restart.
- Failed migration preserves the previous database and reports recovery instructions.
- Diagnostics disclose actual schema status without reading business data into the frontend.
- Use atomic operation claims and uniqueness constraints for connection/remote IDs and entry/revision publication ownership. Historical worklog bodies and completion caches are session memory, not SQL tables.
- Reconcile G06/G07 logical/physical ERD and constraints with actual migration DDL and synthetic schema inspection; record differences before acceptance.

Verification:

- Run migration tests against temporary databases, including injected failure.
- Restart the desktop app and inspect its storage diagnostics.

### JWD-060 - Create and reopen the local personal workspace

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-087
- Requirements: FR-021, FR-024, NFR-010, NFR-013
- Surface: Desktop: first launch -> Personal workspace
- Deliverable: First-launch local profile creation and durable workspace reopening without provider setup.
- Gate: Standard owner review and required checks.

Acceptance:

- Launch offline, create one local profile and reopen it after restart.
- No hosted account, email verification or Jira connection is required.
- Show genuine local storage failures without resetting existing data.

Verification:

- Exercise first launch/restart/offline from the real Windows artifact.
- Run storage and profile-isolation tests.

### JWD-061 - Add the optional Windows application lock

- Release / kind: MVP / feature
- Dependencies: JWD-060, JWD-003
- Requirements: FR-022, NFR-013
- Surface: Desktop: Settings -> Privacy -> App lock
- Deliverable: Opt-in OS-backed local app verification with Rust command authorization and explicit availability handling.
- Gate: Verify an actual desktop-compatible Windows verification API and safe unavailable-state behavior.

Acceptance:

- Enabling requires genuine Windows verification; unsupported/unavailable verification cannot be presented as an active lock.
- Locking blocks available business commands and sensitive windows/events; keep authorization extensible so the later Rust timer can continue safely, verified in JWD-019.
- No new hosted identity or custom local password database is introduced; disclose that app locking does not encrypt the live database.

Verification:

- Exercise lock/unlock/cancel/OS-verifier-unavailable through Windows.
- Attempt available business commands while locked and verify denied DTO/event content; later JWD-019 extends this to the actual timer.

### JWD-062 - Manage local projects and optional tasks

- Release / kind: MVP / feature
- Dependencies: JWD-060, JWD-058
- Requirements: FR-023
- Surface: Desktop: Workspace -> Projects and tasks
- Deliverable: Native-backed project/task CRUD and selection usable with no connections.
- Gate: Standard owner review and required checks.

Acceptance:

- Create/rename/archive local projects and optional tasks and retain them after restart.
- Entries without project/task remain valid; archival preserves historical worklogs.
- Local operations do not create or rename external projects/issues.

Verification:

- Exercise project/task creation, selection and archival offline.
- Test invalid hierarchy references and historical retention.

### JWD-063 - Save and reopen provider-independent worklog drafts

- Release / kind: MVP / feature
- Dependencies: JWD-062, JWD-012
- Requirements: FR-024, FR-025, FR-029, NFR-010
- Surface: Desktop: Quick entry -> Save locally
- Deliverable: A durable local-entry service and quick-entry UI with shared native validation.
- Gate: Standard owner review and required checks.

Acceptance:

- Create unassigned and project/task entries offline and recover them after restart.
- Save and local edit make zero provider requests; local errors retain form values.
- Expose stable IDs, revisions and draft state for later publication and timer callers.

Verification:

- Run local-entry transaction/revision tests.
- Use quick entry on the native artifact with networking unavailable.

### JWD-088 - Display saved local entries and the daily total

- Release / kind: MVP / feature
- Dependencies: JWD-063, JWD-029, JWD-087
- Requirements: FR-024, FR-045, FR-013, NFR-014, NFR-015
- Surface: Desktop: Local workspace -> Saved entries and daily total
- Deliverable: A useful offline React workspace listing saved local entries and the Rust-calculated daily total.
- Gate: Standard owner review and required checks.

Acceptance:

- Create local/project/task/unassigned entries, see saved values and the daily total, and reopen after restart without Jira setup.
- Use shared Rust time/range rules and bounded list DTOs; React owns only presentation and input state.
- Label local-only/unpublished work truthfully; the list never invents a published history or a zero Jira total.
- Record production startup, idle resource use and local-save/list response for a documented synthetic dataset; provisional budgets await measured evidence.

Verification:

- Exercise offline save, list, daily total and restart on the Windows artifact.
- Record build mode, hardware, dataset and observed resource/timing measurements.

### JWD-121 - Add security abuse tests and bounded fuzz testing

- Release / kind: MVP / test
- Dependencies: JWD-116, JWD-119, JWD-061, JWD-063
- Requirements: NFR-017, NFR-018, NFR-003, NFR-013, FR-022
- Surface: Native test/diagnostic harness: implemented authorization and input boundaries
- Deliverable: A real native abuse-regression and bounded input-exploration harness for implemented local/IPC/lock/input boundaries, extended by later provider/file/restore features.
- Gate: Initial native security evidence precedes JWD-090; later consumers must extend the corpus when implemented. Tests never assess cryptographic hardness or use live third-party attack targets.

Acceptance:

- Exercise denied/stale/oversized/malformed IPC and local inputs, profile/connection authorization where implemented, optional lock and available synthetic backup-proof parsing; name absent feature coverage honestly.
- Use bounded reproducible fuzz/property input exploration on application-owned validators/parsers with retained minimized synthetic regressions and documented resource budgets/toolchain support.
- Verify rejection leaves durable state/secrets/timer/publication authority safe; production artifacts contain no fuzz/mock/developer authority, and no cryptographic primitive/hardness analysis is included.
- Establish extension/coverage ownership for real Jira transport/read/publication, note files, restore and erase tasks; initial acceptance before JWD-090 does not claim those later implementations tested.

Verification:

- Run the real native security-regression entry point against implemented IPC/profile/lock/input paths and exercise denied/allowed cases.
- Run bounded input campaigns with recorded corpus/seeds/time or case budgets; demonstrate one failing application-owned validation example and corrected retained regression in isolation.
- Run bun run check and locked native checks; record production exclusion and the later-feature coverage matrix.

### JWD-090 - Walk through the first offline workspace milestone

- Release / kind: MVP / test
- Dependencies: JWD-088, JWD-061, JWD-121
- Requirements: FR-021, FR-022, FR-023, FR-024, FR-045, NFR-007, NFR-015
- Surface: Desktop: offline workspace -> save -> list/total -> restart
- Deliverable: Real Windows evidence for a usable offline product before any Jira integration task becomes eligible.
- Gate: Owner accepts the offline milestone before Jira work; full public-release parity remains required.

Acceptance:

- Launch with no provider/network, create local/project/unassigned work, check list/daily total and recover after restart.
- Exercise lock, invalid input, failed storage and duplicate launch without losing entered work.
- Record actual performance observations and proposed budgets, including limitations; do not substitute browser mocks for native evidence.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.

Verification:

- Walk S10 and the local part of S6 on the native artifact.
- Run configured quality checks and record production Windows measurements with synthetic data.

## 2 - Jira publication and guided recovery

### JWD-059 - Define and contract-test the provider adapter interface

- Release / kind: MVP / setup
- Dependencies: JWD-006, JWD-058, JWD-090
- Requirements: FR-028, NFR-009, NFR-013
- Surface: internal
- Deliverable: Capability-aware Rust provider traits, a bundled registry and a synthetic second provider used only by contract tests.
- Gate: Standard owner review and required checks.

Acceptance:

- Define identity/verification, work-item lookup, complete worklog reads, explicit mutation outcomes and optional estimates/transitions.
- A non-Jira fake adapter passes the same contract suite without Jira IDs or status assumptions in the core.
- Publish developer guidance; unsupported capabilities return typed results and do not create inert product controls.

Verification:

- Run the adapter contract suite for Jira-shaped and non-Jira synthetic fixtures.
- Check that IPC commands invoke use cases and cannot dispatch arbitrary HTTP.

### JWD-008 - Implement the bounded Jira HTTP transport

- Release / kind: MVP / feature
- Dependencies: JWD-006, JWD-059
- Requirements: NFR-003, NFR-004, NFR-005, FR-028, NFR-010, FR-040, FR-041
- Surface: Desktop: developer transport diagnostics
- Deliverable: A bounded Rust Jira transport with endpoint validation, read-only retries, per-attempt write authorization and redaction.
- Gate: Standard owner review and required checks.

Acceptance:

- Validate tenant/gateway policy, HTTPS, path, redirects, timeout, response size and cancellation through the provider contract.
- Read retries retain bounded reference 429/5xx behavior and complete pagination. A write is sent only under its exact per-entry confirmation; even a known 429 rejection requires explicit confirmation before a later write attempt.
- Never automatically replay a mutation after timeout, disconnect or cancellation after send; preserve Needs checking outcomes.
- Bound global reads/bulk writes to four and serialize conflicting same-connection/issue estimate writes; no credential/raw-body logging.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.

Verification:

- Run local synthetic HTTP integration tests for 429, 5xx, timeout, redirects and oversized responses.
- Capture redacted results through the developer transport diagnostic entry point.

### JWD-009 - Connect and verify multiple Jira accounts from Connections

- Release / kind: MVP / feature
- Dependencies: JWD-003, JWD-007, JWD-008, JWD-059, JWD-060
- Requirements: FR-001, FR-019, NFR-001, NFR-003, FR-027, FR-028, NFR-013
- Surface: Desktop: local workspace -> Connections -> Add Jira / Test connection
- Deliverable: Profile-owned connection management with independent Jira site/account identities and OS-held API tokens.
- Gate: Standard owner review and required checks.

Acceptance:

- The app remains usable with zero connections; add two distinct synthetic Jira accounts/sites and retain both across restart.
- Verify /myself before saving each connection; rejected credentials cannot replace another connection or an existing working token.
- Disclose API-token mode, never return stored tokens to the webview, and scope all requests/entities to a trusted connection ID.
- Detect duplicate provider/resource/verified-account connections within the profile; update the existing connection explicitly rather than importing the same identity twice.

Verification:

- Exercise setup against the synthetic Jira server and restart the desktop app.
- With separately supplied sandbox credentials, verify identity only; never include credentials in evidence.

### JWD-010 - Load and browse the complete assigned issue query

- Release / kind: MVP / feature
- Dependencies: JWD-009
- Requirements: FR-002, NFR-004
- Surface: Desktop: Issues
- Deliverable: A Rust issue service and Issues view with complete search pagination, account membership, sorting/filtering and retry.
- Gate: Standard owner review and required checks.

Acceptance:

- The reference due-date-filtered JQL is explicit and complete across cursor pages.
- Assigned membership is separate from shared issue entities and a valid empty list remains complete.
- Repeated/missing cursors surface an incomplete-load error; UI focus survives filtering.

Verification:

- Exercise Issues against multi-page/empty/error fixtures.
- Verify key, updated, due-date and priority sorting plus keyboard text filtering.

### JWD-011 - Find and inspect an issue by key

- Release / kind: MVP / feature
- Dependencies: JWD-010
- Requirements: FR-003
- Surface: Desktop: Issues > Find by key and inspector
- Deliverable: Direct lookup, issue inspector and validated external Jira navigation.
- Gate: Standard owner review and required checks.

Acceptance:

- Assigned and unassigned issues can be inspected without redefining the assigned list.
- Invalid keys fail in Rust without an outgoing Jira call.
- Only a validated HTTPS Jira issue URL opens in the system browser.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.

Verification:

- Exercise valid, absent and malformed keys through Find by key.
- Check assigned membership before and after lookup, and inspect external-navigation denial cases.

### JWD-064 - Bind drafts to one verified external destination

- Release / kind: MVP / feature
- Dependencies: JWD-011, JWD-063
- Requirements: FR-027, FR-029, NFR-013
- Surface: internal
- Deliverable: Rust target-binding service shared by the issue inspector and local draft editor.
- Wired by: JWD-014
- Gate: Standard owner review and required checks.

Acceptance:

- Selecting a target validates profile ownership, connection and external work item.
- A draft may have zero or one destination; reject forged/cross-account targets.
- Changing a target never silently moves an already published remote record or retargets an unknown operation.

Verification:

- Run destination/revision tests with colliding external IDs.
- Exercise both entry points through JWD-014.

### JWD-066 - Fetch worklogs into bounded session memory

- Release / kind: MVP / feature
- Dependencies: JWD-011, JWD-059, JWD-107
- Requirements: FR-004, FR-027, FR-038
- Surface: internal
- Deliverable: Provider worklog readers returning complete or explicitly incomplete, connection-scoped in-memory collections without inserting historical worklog content into SQLite.
- Wired by: JWD-065
- Gate: Standard owner review and required checks.

Acceptance:

- Fetch existing and just-published worklogs through the same bounded read service; preserve author identity and collision-safe remote IDs.
- Reporting uses verified-user worklogs; all-author inspector data remains read-only and outside personal totals.
- Fetch and confirmation-refresh never create a durable imported row, raw history snapshot, persistent month cache or automatic backup payload.
- Apply generation/revision checks and purge transient history on lock, disconnect, erase and app termination. An explicitly staged edit/duplicate may persist its necessary unpublished payload.
- Expose strong provider correlation evidence where available for reconciliation; content similarity alone cannot prove two records are the same.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.

Verification:

- Run two-account collision, pagination, bounded-memory and generation-race tests with synthetic provider history.
- Exercise the read path through JWD-065 and inspect a temporary database/backup payload for absence of fetched history.

### JWD-013 - Execute an explicitly selected draft publication intent

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-012, JWD-063, JWD-064, JWD-089, JWD-104
- Requirements: FR-004, NFR-005, FR-025, FR-029, NFR-010, NFR-013, FR-037, FR-040, FR-041, FR-042
- Surface: internal
- Deliverable: A per-entry confirmed publication executor with atomic durable ownership, minimal receipts and confirmed payload cleanup.
- Wired by: JWD-065
- Gate: Standard owner review and required checks.

Acceptance:

- Local save makes zero mutations; each send consumes the matching explicit entry confirmation bound to revision, connection, destination and changes.
- Atomically claim an entry/revision before send. Repeating the same intent returns its existing outcome; another process/caller cannot send it concurrently.
- After remote confirmation, one local transaction saves the minimal receipt/associations and removes completed worklog, pending, base/conflict and operation payloads. Never leave a full published copy in another table.
- If send may have applied but confirmation is lost, retain the full draft and operation as Needs checking. Definite rejections retain the draft with the known error.
- A failed local receipt/cleanup commit cannot discard the only recovery data; restart reconciles uncertain sending records. A later refresh failure cannot undo durable confirmed success.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.

Verification:

- Run synthetic Jira tests for success, known rejection, committed-then-disconnected and crash recovery.
- Inspect resulting temporary-database journal entries without tokens.
- Measure SQLite/WAL growth and free-page reuse across repeated synthetic publish/cleanup cycles; document checkpoint/compaction trade-offs without an immediate-shrink or forensic-erasure promise.

### JWD-014 - Save local drafts from quick entry and the issue inspector

- Release / kind: MVP / feature
- Dependencies: JWD-011, JWD-012, JWD-063, JWD-064
- Requirements: FR-004, NFR-001, NFR-005, NFR-006, FR-024, FR-025, FR-029
- Surface: Desktop: Issue inspector > Log work
- Deliverable: One reviewed form for local/unassigned entries and externally linked entries, with Rust validation and durable local save.
- Gate: Standard owner review and required checks.

Acceptance:

- Local quick entry works without Jira or a network connection; externally linked entry pre-fills a trusted destination.
- Saving commits the local draft and gives local-save feedback; no Jira write or published badge appears.
- Failed local save retains entered values; the Publish review entry point remains separate and keyboard reachable.

Verification:

- Exercise the shared local draft form through the native issue inspector and quick-entry UI.
- Record the local draft ID; inject local storage failure and verify values/session remain without any Jira mutation.

### JWD-065 - Confirm each entry and publish with minimal receipts

- Release / kind: MVP / feature
- Dependencies: JWD-013, JWD-014, JWD-066
- Requirements: FR-025, FR-027, FR-029, NFR-010, NFR-013, FR-037, FR-038, FR-041, NFR-014
- Surface: Desktop: Pending changes -> Review -> Publish
- Deliverable: Per-entry confirmation UI showing exact content, changes and destination, then confirmed/rejected/Needs checking results.
- Gate: Standard owner review and required checks.

Acceptance:

- Each worklog has its own final confirmation; one batch approval never authorizes all selected entries. Cancellation makes zero writes for the unapproved entry.
- Changed revisions/destinations invalidate approval. Every later retry needs a fresh per-entry confirmation, and unresolved unknown intents cannot retry.
- After success show the durable receipt, remove local worklog content, fetch the published record temporarily and observe one counted entry.
- Unlinked local entries remain local. Disconnected entries remain pending. Reports/read-only recovery checks never publish.
- The confirmation and result flow is React-rendered, keyboard operable and specific about which account receives the change.

Verification:

- Use the native UI and a recording synthetic provider: saving and cancelled confirmations make zero writes; each approved entry sends only its exact intent.
- Publish then refresh, inspect SQL payload cleanup and confirm temporary history is not persisted.

### JWD-091 - Reconcile uncertain publication identities without replay

- Release / kind: MVP / feature
- Dependencies: JWD-013, JWD-066
- Requirements: FR-040, NFR-005, FR-037
- Surface: internal
- Deliverable: A native reconciliation service preserving unresolved payloads and associating an observed remote outcome only with sufficient evidence.
- Wired by: JWD-092
- Gate: Standard owner review and required checks.

Acceptance:

- Timeout, lost connection, crash, or cancellation after send retains Needs checking; failures known to occur before send remain unsent.
- For lost create acknowledgements with no remote ID, inspect bounded recent remote candidates in memory. Use a supported operation marker/known ID when available; never automatically match by description/time/duration alone.
- An explicit evidence-backed link records the remote ID and completes the same atomic receipt/cleanup transaction; uncertainty remains unresolved if evidence is insufficient.
- Explicit resolution that a send did not apply returns a draft to review; a fresh per-entry confirmation is still required. Local SQL cannot establish exactly-once provider writes.
- Restored older provider-bound drafts require remote reconciliation before any publish, including drafts backed up before a later successful send.

Verification:

- Inject commit-before-disconnect and process-crash boundaries, with and without provider correlation support.
- Verify no reconciliation action sends a mutation and no ambiguous content match cleans the draft.

### JWD-092 - Guide users through Needs checking recovery

- Release / kind: MVP / feature
- Dependencies: JWD-091, JWD-065
- Requirements: FR-040, FR-041, FR-037, NFR-006
- Surface: Desktop: Pending changes -> Needs checking -> Check publication
- Deliverable: A guided native-backed comparison screen for uncertain sends, separate from remote-edit conflict resolution.
- Gate: Standard owner review and required checks.

Acceptance:

- Show retained local work, target account, known IDs and safe outcome evidence beside temporarily fetched recent Jira entries.
- Let the user select a supported matching remote record or keep the case unresolved; require explicit evidence/decision before marking not applied.
- Linking confirmed work saves a minimal receipt and removes completed payloads; it never publishes or counts local and remote candidates twice.
- Keep unresolved amounts separate from verified combined totals and clearly label their uncertainty; no automatic resend button path.
- After explicit resolution to an unsent draft, require normal per-entry confirmation before publishing.

Verification:

- Use the Windows UI for lost create/update/delete acknowledgements, no-ID matches, cancellation and unavailable Jira.
- Restart in Needs checking and verify the draft survives without network writes.

### JWD-015 - Walk through first Jira publication and recovery

- Release / kind: MVP / test
- Dependencies: JWD-014, JWD-065, JWD-092, JWD-090
- Requirements: FR-001, FR-002, FR-003, FR-004, NFR-007, NFR-008, FR-021, FR-022, FR-023, FR-024, FR-025, FR-027, FR-028, FR-029, NFR-009, NFR-010, NFR-013, FR-037, FR-038, FR-040, FR-041, FR-042
- Surface: Desktop: Setup -> Issues -> Log work
- Deliverable: Real Windows evidence for two connections, per-entry publication, receipt cleanup, temporary refresh and unknown-outcome recovery.
- Gate: Owner accepts publication, cleanup and guided recovery before timer expansion.

Acceptance:

- Complete S1/S2/S9 after the accepted offline milestone: verify two synthetic accounts and publish only individually confirmed entries.
- Inspect confirmed receipt/atomic content cleanup; refresh the new record into memory with one contribution and no historical SQL rows.
- Drop a response after remote commit; retain Needs checking across restart and resolve through the guided screen without a duplicate send.
- Exercise cancelled confirmation, changed revision, known rejection, duplicate launch and follow-up refresh failure.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.

Verification:

- Walk S1/S2/S9 from the specification; use synthetic Jira first.
- Run the full configured quality gate and attach redacted native evidence.

## 3 - Persistent timer and Windows lifecycle

### JWD-016 - Build the persistent Rust timer state machine

- Release / kind: MVP / feature
- Dependencies: JWD-015, JWD-106
- Requirements: FR-011, FR-012, NFR-005, FR-021, FR-024
- Surface: internal
- Deliverable: One profile/device-scoped Rust timer supporting local, unassigned or externally linked work with durable revisions and an injected clock.
- Wired by: JWD-017
- Gate: Standard owner review and required checks.

Acceptance:

- Repeated pause/resume is idempotent and paused intervals never add elapsed work.
- Elapsed time is derived from state/clock, not UI tick count; one authoritative writer updates state atomically.
- Restart recovers state and opening review does not finalize the timer.

Verification:

- Run deterministic clock/state transition tests for pause/resume/restart/races.
- Inspect persisted timer state via the integration harness.

### JWD-017 - Wire timer controls and review-before-resolution

- Release / kind: MVP / feature
- Dependencies: JWD-016
- Requirements: FR-011, NFR-006, FR-024, FR-025
- Surface: Desktop: Issues and active timer review
- Deliverable: Main-window start/pause/resume/stop-review/switch/discard interactions backed by the timer service.
- Gate: Standard owner review and required checks.

Acceptance:

- Cancel or failed local save preserves the exact current session.
- Successful LOCAL draft save resolves the reviewed timer and starts any selected next task exactly once; publication is a later explicit action.
- Discard requires confirmation and creates neither a local worklog nor a provider write; reject stale revisions.

Verification:

- Exercise S3 using the real UI and synthetic Jira failures.
- Race a stale review against pause/resume and verify actionable conflict handling.

### JWD-018 - Connect a floating timer to shared Rust state

- Release / kind: MVP / feature
- Dependencies: JWD-004, JWD-017
- Requirements: FR-012, NFR-003
- Surface: Desktop: Timer > Pop out
- Deliverable: A native secondary timer window with revisioned subscriptions and restricted commands.
- Gate: Standard owner review and required checks.

Acceptance:

- Pause/resume in either window changes the same persisted session.
- Main/child close and reopen clean subscriptions and never fork a second timer.
- The child cannot access credentials, arbitrary files or unrelated mutations.

Verification:

- Exercise main/floating window synchronization and denied capabilities.
- Verify pause and elapsed values across repeated open/close cycles.

### JWD-074 - Keep the Windows timer running in the system tray

- Release / kind: MVP / feature
- Dependencies: JWD-017, JWD-018
- Requirements: FR-034, FR-044, FR-042
- Surface: Windows: Close main window -> system tray -> Show / Quit
- Deliverable: Main-window close-to-tray behavior and explicit Show/Pause/Resume/Quit actions over the same timer owner.
- Gate: Standard owner review and required checks.

Acceptance:

- Closing main hides to tray without stopping the timer; Show and duplicate launch focus the existing instance.
- Tray actions respect locking and expose safe status; no unnecessary work content in notifications.
- Explicit Quit with an active session offers Save locally and quit, Pause and quit, or Cancel. Failed local save prevents exit and preserves the session; saving makes zero Jira writes.

Verification:

- Close/reopen main and floating windows while timing, then pause from the tray.
- Exercise explicit Quit/restart, locked state and duplicate launch.

### JWD-019 - Verify timer recovery across desktop lifecycle changes

- Release / kind: MVP / feature
- Dependencies: JWD-018, JWD-074
- Requirements: FR-011, FR-012, NFR-002, NFR-008, FR-034, FR-035
- Surface: Desktop: launch, quit, restore and timer recovery
- Deliverable: Restart, quit, sleep/resume and duplicate-instance policy with recovery evidence.
- Gate: Standard owner review and required checks.

Acceptance:

- Restart recovers local profile, destination and paused accounting; handle clock changes without negative elapsed time.
- On wake, show the detected sleep interval and persist the include/exclude decision exactly once; never equate screen lock with sleep.
- Main-window close keeps the same timer in the tray; explicit Quit, crash/restart and duplicate-instance behavior follow documented recovery rules.

Verification:

- Exercise Windows suspend/resume, kill/relaunch, normal quit and second launch.
- Run persistence/concurrency tests and document any intentional behavioral change for owner review.

### JWD-020 - Walk through timer review and two-window recovery

- Release / kind: MVP / test
- Dependencies: JWD-019
- Requirements: FR-011, FR-012, NFR-007, FR-034, FR-035
- Surface: Desktop: main and floating timer
- Deliverable: Phase 2 real-entry-point evidence for S3 and S4.
- Gate: Owner accepts timer lifecycle behavior before worklog expansion.

Acceptance:

- Run start, multiple pauses, review cancellation, failed save, confirmed save and switch.
- Repeat across floating-window reopen and app restart without duplicate logging.
- Document native support limitations with screenshots and observed state.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.

Verification:

- Walk S3/S4 on the built Windows artifact.
- Run full quality gate.

## 4 - Pending maintenance, conflicts and transitions

### JWD-026 - Create bulk drafts and publish with bounded per-item outcomes

- Release / kind: MVP / feature
- Dependencies: JWD-020, JWD-063, JWD-065, JWD-105
- Requirements: FR-009, NFR-005, FR-024, FR-025, FR-027, FR-041, FR-037
- Surface: Desktop: Issues > Bulk log
- Deliverable: Rust bulk operation orchestration and a UI reporting each selected issue outcome.
- Gate: Standard owner review and required checks.

Acceptance:

- Bulk entry creates local drafts with separate trusted targets; it performs zero POSTs until the user publishes selected drafts.
- At explicit publication at most four writes are in flight globally; serialize estimate-changing writes for the same connection/issue.
- Do not replay confirmed items; distinguish known rejections from unknown outcomes and preserve each result after restart.
- Require individual confirmation for every selected entry and every retry; a blanket bulk confirmation cannot authorize writes.

Verification:

- Exercise mixed success/rejection/unknown responses with more than four issues.
- Assert observed peak concurrency and per-item intent counts.

### JWD-027 - Transition issue status through current Jira options

- Release / kind: MVP / feature
- Dependencies: JWD-020, JWD-105
- Requirements: FR-010, FR-027, FR-041, FR-037
- Surface: Desktop: Issue inspector > Status
- Deliverable: Rust transition discovery/execution and searchable UI destinations.
- Gate: Standard owner review and required checks.

Acceptance:

- Display only the current Jira-offered transitions for the selected connection and issue.
- A status transition is a distinct explicit online action, outside the worklog Publish queue; show destination before execution.
- Retain typed confirmed/rejected/unknown outcomes and refresh the same connection after success.
- Use a separate per-issue confirmation for this explicit status action; never include it implicitly in a worklog Publish.

Verification:

- Exercise transitions with duplicate names, changed permissions and lost response.
- Check subsequent reopen uses fresh Jira options.

### JWD-067 - Preflight pending changes against remote baselines

- Release / kind: MVP / feature
- Dependencies: JWD-066, JWD-092, JWD-020, JWD-105
- Requirements: FR-026, FR-030, NFR-005, FR-041, FR-037
- Surface: internal
- Deliverable: Fresh provider comparison and active pending-change baselines without maintaining a durable remote history mirror.
- Wired by: JWD-068
- Gate: Standard owner review and required checks.

Acceptance:

- Keep base, local desired and latest available remote representations separately.
- A detected concurrent change/deletion blocks that mutation and produces a bounded conflict DTO.
- Use provider conditional revisions where available; document the remaining race when comparison and send cannot be atomic.

Verification:

- Test remote changes/deletion, stale local revisions, no conditional-write support and unknown previous outcomes.
- Verify no rejected preflight case sends a provider mutation.

### JWD-021 - Stage edits and publish with the reference estimate policy

- Release / kind: MVP / feature
- Dependencies: JWD-020, JWD-067
- Requirements: FR-005, NFR-005, FR-026, FR-030, FR-041, FR-037
- Surface: Desktop: Worklog details > Edit
- Deliverable: Local edit staging plus provider update execution through the shared publishing flow.
- Gate: Standard owner review and required checks.

Acceptance:

- Save edit changes only the local working copy and keeps its original provider baseline; show a pending-update badge.
- Explicit publication checks the latest available remote snapshot; detected conflicts prevent that update until resolved.
- At send time use fresh Jira totals for the reference remaining-estimate formula; unknown PUT remains unresolved and cannot be blindly retried.
- Stage from an on-demand remote record; persist only the active change/base. Confirmed publication removes completed payloads and leaves a minimal receipt.

Verification:

- Use edit through the desktop on estimated/no-estimate synthetic issues.
- Run estimate-boundary and unknown-response integration cases.

### JWD-022 - Stage deletion and provide state-aware undo

- Release / kind: MVP / feature
- Dependencies: JWD-021
- Requirements: FR-006, NFR-005, NFR-006, FR-026, FR-041, FR-037
- Surface: Desktop: Worklog details > Delete and Undo
- Deliverable: Focus-managed deletion review with pending-delete cancellation and explicit post-publication recreation.
- Gate: Standard owner review and required checks.

Acceptance:

- Staging deletion persists only its unresolved payload/base and makes no provider call; undo before send cancels that pending change.
- A separate entry confirmation and fresh preflight precede deletion. After durable confirmation remove full operation/worklog content.
- Post-delete recreation requires a new local draft and later per-entry confirmation. Any deleted-content Undo buffer is transient, explicitly time/session limited and cleared on lock/quit; restart cannot promise recreation from a minimal receipt.
- Retain uncertain delete/recreation payloads as Needs checking. Do not infer remote deletion solely from a permission-dependent missing record.

Verification:

- Exercise cancel, delete, undo success, permission failure and lost-response cases through UI.
- Verify keyboard focus restoration and Jira ID changes.

### JWD-023 - Duplicate a worklog through an editable review

- Release / kind: MVP / feature
- Dependencies: JWD-021
- Requirements: FR-007, FR-024, FR-025, FR-041, FR-037
- Surface: Desktop: Worklog details > Duplicate
- Deliverable: Duplicate into a new editable local draft while preserving the source worklog.
- Gate: Standard owner review and required checks.

Acceptance:

- The original remains untouched and saving the duplicate only creates a new local ID.
- Use shared duration/timezone validation; allow users to review or clear the proposed external destination.
- Only a subsequent explicit Publish creates a remote ID; cancellation preserves the original and active timer.

Verification:

- Exercise duplicate/edit/cancel/save through the native form.
- Inspect one creation intent and unchanged original fixture.

### JWD-024 - Stage and execute a split with explicit partial outcomes

- Release / kind: MVP / feature
- Dependencies: JWD-021, JWD-105
- Requirements: FR-008, NFR-005, FR-026, FR-030, FR-041, FR-037
- Surface: internal
- Deliverable: A Rust split coordinator preserving the original ID and persisting known new IDs and unknown steps.
- Wired by: JWD-025
- Gate: Standard owner review and required checks.

Acceptance:

- Validate two positive parts summing to the source and persist a pending split group without calling Jira.
- At explicit publication preflight the original, create the second part, then update the original while leaving estimates unchanged and retaining its remote ID.
- Persist per-step results; unknown steps block repeat split/compensation until reviewed. Local SQL transactions never imply remote atomicity.
- Obtain separate confirmations for both affected result entries before the first split request. Keep known IDs and unfinished/unknown payloads for a partial group; never automatically replay or compensate.

Verification:

- Run synthetic committed-then-disconnected cases for each split step.
- Restart between steps and inspect reconciliation metadata.

### JWD-025 - Expose split review and reconciliation guidance

- Release / kind: MVP / feature
- Dependencies: JWD-024
- Requirements: FR-008, NFR-005, FR-026, FR-030, FR-041, FR-037
- Surface: Desktop: Worklog details > Split and operation review
- Deliverable: A split review form showing the two parts and explicit reconciliation states.
- Gate: Standard owner review and required checks.

Acceptance:

- The form previews both parts and saves a pending split for review without network mutation.
- Publish review identifies the split as an ordered group; stale source revisions/invalid totals are rejected in Rust.
- After partial/unknown publication show known IDs and reconciliation guidance; reopening uses durable operation details.
- Review each resulting entry separately before authorizing the group; cancellation before full approval sends neither step.

Verification:

- Exercise split success and both ambiguous failure positions through UI.
- Verify original ID retention and no destructive retry.

### JWD-068 - Resolve detected conflicts from publishing review

- Release / kind: MVP / feature
- Dependencies: JWD-021, JWD-067, JWD-065
- Requirements: FR-030, FR-041, FR-037
- Surface: Desktop: Pending changes -> Conflict -> Compare and resolve
- Deliverable: User-facing comparison and explicit per-entry resolution, followed by a fresh publication review.
- Gate: Standard owner review and required checks.

Acceptance:

- Show local versus latest service content and identify the affected connection.
- Let the user keep remote or revise local content explicitly; do not silently force an overwrite.
- Refresh the accepted baseline and revalidate before sending; preserve unresolved/unknown operation evidence.

Verification:

- Create a synthetic external edit between local save and Publish; resolve through the native screen.
- Test remote deletion, cancellation and a second remote change after initial review.

### JWD-028 - Walk through worklog maintenance and transitions

- Release / kind: MVP / test
- Dependencies: JWD-022, JWD-023, JWD-025, JWD-026, JWD-027, JWD-068
- Requirements: FR-005, FR-006, FR-007, FR-008, FR-009, FR-010, NFR-007, FR-026, FR-030, FR-041, FR-037
- Surface: Desktop: worklog maintenance and operation review
- Deliverable: Phase 3 evidence covering S5 and all mutation recovery paths.
- Gate: Owner accepts mutation and reconciliation behavior before summary rollout.

Acceptance:

- Use edit/delete/undo/duplicate/split/bulk through the real app; local saves cause no external mutations.
- Use Publish review to apply selected changes, resolve a detected remote conflict, and reconcile a committed-but-disconnected synthetic operation without duplication.
- Exercise a direct explicit Jira status transition separately and record permissions, estimate outcomes and connection isolation.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.

Verification:

- Walk S5 using a synthetic Jira server; separately authorize live sandbox mutation checks.
- Run full quality gate.

## 5 - On-demand Summary and export

### JWD-126 - Adopt reference color, typography and window theme tokens

- Release / kind: MVP / maintenance
- Dependencies: JWD-028
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: main and floating-window theme presentation
- Deliverable: Reference-aligned semantic tokens, locally bundled typefaces and coordinated dark/light/system presentation for existing main and floating views.
- Gate: Standard owner review and required checks.

Acceptance:

- Implement docs/STYLE_GUIDE.md tokens from the pinned effective React source, replacing provisional light teal/black styling without changing business rules or reopening DONE work.
- Review/pin and bundle JetBrains Mono alongside existing IBM Plex Sans; migrate current monospace uses and remove unused assets only after all views are checked. Update lockfile/notices and run dependency/security review; no remote font assets.
- Support dark/light/system rendering, semantic interaction/state tokens and identical themes in main/overlays/floating views. Theme changes cannot recreate the native timer or issue provider requests.
- Keep durable preferences behind native APIs. JWD-043 owns restart-persistent theme/density; any temporary session-only theme choice is labelled and recorded as a stand-in removed by JWD-043.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Inspect computed colors and actually loaded fonts in both themes and main/floating windows; exercise theme/system-theme changes, focus and validation states using synthetic local data.

### JWD-127 - Establish reference-styled reusable React controls

- Release / kind: MVP / maintenance
- Dependencies: JWD-126
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: quick entry and shared confirmation controls
- Deliverable: Shared presentation controls, surfaces, overlays and feedback wired into existing quick-entry/dialog paths.
- Gate: Standard owner review and required checks.

Acceptance:

- Follow STYLE_GUIDE.md geometry/states for default/primary/ghost/icon/destructive buttons, labelled fields/help/error, tabs/filters, key/status badges, panels and feedback. Keep account/target labels meaningful.
- Retain topmost overlay ownership, focus containment/restoration and app-managed confirmations. Primitives own no networking, SQL, credentials, publication approvals or business calculation.
- Review/pin a locally bundled Lucide-family icon package or licensed subset, notices and lockfile under existing security policy; no CDN scripts, emoji action icons or unnecessary component framework.
- Use deterministic fixtures for component states and wire at least quick entry and a real confirmation to shared primitives. Any gallery is development/test-only; update the guide from actual choices.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Use keyboard-only entry and a nested dialog; verify hover/focus/disabled/loading/error/selected states in both themes and accessible destructive/status feedback.

### JWD-128 - Apply the reference workspace shell and local-work wireframes

- Release / kind: MVP / maintenance
- Dependencies: JWD-127
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: product navigation, local workspace and entry forms
- Deliverable: Reference-aligned product navigation and local profile/project/task/entry views using shared controls.
- Gate: Standard owner review and required checks.

Acceptance:

- Adapt reference navigation/toolbars/status bar, compact rows/key badges and entry forms to local-first Today/Entries, Projects/Tasks and optional providers; preserve Worklog Studio identity and zero-provider usefulness.
- Replace the diagnostic sidebar/inset-sheet product template, separate developer diagnostics and remove task IDs/schema revisions/diagnostic jargon from normal product flows. Do not hide account/publication/source state or add inert navigation.
- Preserve profile/lock, hierarchy, unassigned entry, save/list/daily total, edit and restart semantics; retain input/selection/focus through validation/navigation. Save locally still sends zero provider mutations.
- Keep detail access reachable at the native minimum 720px width and high DPI; use accessible drawers/overflow as needed. Absent Summary/tools remain clearly pending.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Compare reference shell/entry controls in both themes; exercise offline unassigned/project/task saves, navigation, restart and resize without changing stored data contracts.

### JWD-129 - Apply reference styles to issues and publication workflows

- Release / kind: MVP / maintenance
- Dependencies: JWD-128
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: Issues, inspector, connections and Pending changes
- Deliverable: Reference-derived Issues filters/list/inspector plus coherent multi-connection review, conflict and recovery surfaces.
- Gate: Standard owner review and required checks.

Acceptance:

- Reuse assigned-list toolbar/filter/sort/density, aligned rows/status/urgency/progress and inspector/quick-entry wireframes. Preserve complete assigned-query membership and connection-scoped selection.
- Compose connection chooser, Pending changes, conflicts, Needs checking, duplicate/delete/undo/bulk and split review from shared primitives; no single-account assumptions or task-ID product headings.
- Keep each entry/retry confirmation bound to exact changes/revision/account/target; separately approve both split entries before either request. Never introduce blanket approval, write retries or implicit remote Save.
- Use text plus semantic cues for incomplete/empty/error/unknown states; preserve local/base/latest distinctions, original split ID, verified-author scope and read-only recovery. Compact inspector/drawer/actions remain keyboard reachable.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Compare reference issue/inspector/review states, then exercise multi-account and synthetic conflict/unknown/split cases on Windows; assert zero sends on navigation, staging, cancel and theme change.

### JWD-130 - Apply reference timer styles across native windows

- Release / kind: MVP / maintenance
- Dependencies: JWD-129
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: timer chip, floating timer and lifecycle dialogs
- Deliverable: Compact reference-derived timer chip, floating view and lifecycle review dialogs using shared themes/controls.
- Gate: Standard owner review and required checks.

Acceptance:

- Use reference elapsed typography, blue running emphasis, paused state and controls in main/floating views; update presentation without changing the single Rust-owned session.
- Use shared dialogs for review/save/discard/switch, sleep decisions and Save locally and quit/Pause and quit/Cancel, retaining cancel/failure safety and local-save-only semantics.
- Preserve close-to-tray, second-launch focus and lock-safe visibility. Native tray/menu chrome follows Windows conventions; webview components retain the shared design.
- Record accessibility/OS adaptations against the source; differing native window decorations need no pixel clone.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Exercise one session through start/pause/resume/review/cancel/save, main/floating theme changes, resize/lock/tray and active Quit choices; compare Rust-provided elapsed values.

### JWD-131 - Verify the implemented reference-style adoption before Summary

- Release / kind: MVP / test
- Dependencies: JWD-130
- Requirements: NFR-021, NFR-006, NFR-014
- Surface: Desktop: all currently implemented product screens and both timer windows
- Deliverable: Reviewed synthetic visual/component comparisons and real Windows keyboard/window evidence for restyled implemented screens.
- Gate: Owner reviews reference-style and native regression evidence before dependent Summary work; no unreviewed golden refresh or reopening DONE tasks.

Acceptance:

- Record exact reference/Studio commits, themes, viewport/DPI and intended adaptations in deterministic synthetic fixtures/captures; compare tokens/fonts/components and reusable structure, not identical whole-product pixels.
- Cover both themes at 1440x900, 1120x760 and native minimum 720x540, plus Windows scaling, reduced motion, keyboard, overflow and main/floating theme propagation in STYLE_GUIDE.md.
- Exercise all implemented local, issue/inspector, publish/conflict/unknown and timer surfaces/states. Re-run their synthetic behavior acceptance: unchanged provider calls, local-save boundaries, approvals, identity scope and timer state.
- Establish maintained comparisons and focused regression checks; baseline changes need review, never automatic approval. Future UI tasks extend captures/states; absent Summary/tools/backups/mobile are not verified here.
- Update DESIGN.md/style mappings/current-state evidence and preserve historical task records. Any unresolved material style or behavior regression fails this gate; other release/remote gates remain unchanged.

Verification:

- Run relevant component/contract and existing behavior regressions, typecheck/production build and applicable repository/security checks. Require exact-candidate native CI and a real Windows artifact exercise; browser snapshots alone do not prove native acceptance.
- Perform the actual Windows walkthrough and document comparisons/mismatch dispositions, keyboard/high-DPI findings and exact native artifact identity.

### JWD-030 - Load complete requested history ranges on demand

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-028, JWD-066, JWD-107, JWD-131
- Requirements: NFR-004, FR-013, FR-020, FR-027, NFR-013, FR-038, FR-039, NFR-015
- Surface: internal
- Deliverable: Rust range/month loading into bounded session memory with complete coverage, progress, last-refresh time and generation-safe invalidation.
- Wired by: JWD-031
- Gate: Standard owner review and required checks.

Acceptance:

- Load only requested report/heatmap ranges on opening a report, explicit refresh, or affected confirmed publication; there is no periodic/tray background Jira polling.
- Use complete pagination, verified-user filtering, at most four global reads and one month at a time; only all-success requested coverage enables combined totals.
- Keep remote worklog content and month completeness exclusively in session memory. Bound large custom ranges with progress/cancellation or explicit incomplete results instead of silently truncating.
- On Jira unavailability or incomplete requested coverage, present local-only totals with the exact unavailable scope and last-success time, without a misleading complete Jira zero.
- Lock/disconnect/erase/quit clear the affected transient data and prevent late worker repopulation. A normal refresh updates or removes clean remote records from the in-memory view without touching active local changes.

Verification:

- Run partial-month, empty-month, repeated-page, generation-race and account-switch tests.
- Inspect actual progress/completeness through the Summary load path in JWD-031.

### JWD-031 - Display selected-period Summary metrics and list

- Release / kind: MVP / feature
- Dependencies: JWD-029, JWD-030, JWD-088
- Requirements: FR-013, FR-014, NFR-004, NFR-006, FR-039, FR-038, FR-040, NFR-014, NFR-015, NFR-021
- Surface: Desktop: Summary > List
- Deliverable: React Summary combining durable unpublished work and on-demand in-memory Jira records, with explicit scope/completeness and last-refresh state.
- Gate: Standard owner review and required checks.

Acceptance:

- Rust merges local-only/unpublished work with verified-user remote records by trusted connection/remote identity, using active pending overlays once and never counting receipt rows as work.
- Unknown creates without a reliable remote match remain separately labelled Needs checking; their minutes are not silently added to verified combined totals.
- Show complete combined totals only for successfully fetched coverage. Jira failure/offline mode shows Local entries only; Jira history unavailable, with unpublished/local-only entries still usable.
- Preserve focus while loading, filtering and retrying; refresh makes zero mutations. Existing Jira edits/deletions appear on the next successful on-demand read.
- Record representative production UI/resource measurements; no full ledger is repeatedly copied through IPC for display ticks.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise period selection, query filtering and per-month retry in the real desktop app.
- Verify displayed totals against synthetic fixtures.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-032 - Display the weekly grid with logging entry points

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-014, FR-004, NFR-021
- Surface: Desktop: Summary > Week
- Deliverable: A keyboard-accessible seven-local-date worklog grid using Rust-provided dates and totals.
- Gate: Standard owner review and required checks.

Acceptance:

- Navigation uses the backend selected-week contract.
- A grid date opens the shared logging form and uses the selected local day.
- Cell/issue details retain edit, duplicate, split and delete actions.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise week navigation and cell creation across a DST week.
- Check keyboard selection and actions against the shared worklog flow.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-033 - Display project totals for the selected range

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-014, NFR-021
- Surface: Desktop: Summary > Projects
- Deliverable: A project grouping view driven by Rust aggregation and shared range selection.
- Gate: Standard owner review and required checks.

Acceptance:

- Project totals reconcile with selected-period total and the list rows.
- Missing project data is explicit and grouping is deterministic.
- An empty range displays a real zero/empty state without fake data.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Use project view with mixed projects, missing metadata and empty fixtures.
- Assert shown totals sum to the backend selected-period total.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-034 - Display the independent three-month heatmap

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-015, NFR-021
- Surface: Desktop: Summary > Heatmap
- Deliverable: A three-month heatmap using Rust day summaries, target thresholds and distinct-issue counts.
- Gate: Standard owner review and required checks.

Acceptance:

- Moving its window changes only the independent heatmap period.
- Hours/issue-count modes use the reference thresholds and keyboard-accessible day details.
- Zero, missing and failed-load states remain distinguishable.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Request the independent heatmap window on demand into bounded memory; do not turn navigation into persistent history import or background polling.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise month navigation, both modes, day details and failed-load retry.
- Compare all threshold edges to fixtures.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-035 - Display report rows with Jira-wide estimate totals

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-015, NFR-021
- Surface: Desktop: Summary > Report
- Deliverable: Estimate report with explicit distinction between selected-period row membership and Jira-wide issue totals.
- Gate: Standard owner review and required checks.

Acceptance:

- Selected worklogs determine eligible rows according to the reference behavior.
- Original/spent/remaining fields use Jira issue totals with clear labels.
- No frontend calculation substitutes selected-period hours for Jira-wide totals.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Provider-wide totals require a successful on-demand read; unavailable totals are labelled unavailable rather than inferred from local drafts.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise report with issue totals larger than selected-period worklogs.
- Verify labels and zero-estimate handling through the UI.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-036 - Export selected-period CSV through Rust and a native dialog

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-016, NFR-003, FR-039, NFR-021
- Surface: Desktop: Summary > Export CSV
- Deliverable: Rust CSV serialization and a user-selected native save flow.
- Gate: Standard owner review and required checks.

Acceptance:

- Only the selected-period dataset is exported, with correct timezone dates and escaped content.
- CSV spreadsheet-formula handling is explicit and tested; cancellation writes no file.
- The frontend cannot request arbitrary filesystem paths or write arbitrary content.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Offer explicitly labelled local-only export when Jira coverage is unavailable. Scope/state/source fields and filename distinguish it from a complete combined export; exclude unresolved amounts from verified totals or label them explicitly.
- CSV is an intentional user-directed persistent export and may include fetched history; this does not authorize SQL caching or automatic backup of that history.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Save CSV from Summary, inspect selected fixtures and cancellation behavior.
- Test quotes/newlines/formula-leading values, denied path input and file errors.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-037 - Walk through Summary scopes and exports

- Release / kind: MVP / test
- Dependencies: JWD-032, JWD-033, JWD-034, JWD-035, JWD-036
- Requirements: FR-013, FR-014, FR-015, FR-016, NFR-007, FR-038, FR-039, NFR-015, NFR-021
- Surface: Desktop: Summary and saved CSV
- Deliverable: Phase 4 evidence for S6 using real date controls, view switching and exported files.
- Gate: Owner accepts metrics/scoping and actual export behavior.

Acceptance:

- All views reconcile to their documented scope across UTC, Colombo and a DST fixture.
- List/grid/create/maintenance remain connected and keyboard usable.
- CSV is opened and inspected as a real saved artifact.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Walk online combined reports, offline local-only reports/CSV, remote edits/deletions, partial coverage and unknown identities without permanent history rows.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Walk S6 on the native artifact, including partial-load recovery.
- Run full quality gate and record the exported file checksum.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

## 6 - Personal tools, backups and data lifecycle

### JWD-038 - Persist and edit per-issue notes

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-017, NFR-008, FR-023, FR-027, NFR-021
- Surface: Desktop: Issue inspector > Notes
- Deliverable: Profile-owned local project/task notes and connection-scoped external-item notes, with durable save/error states.
- Gate: Standard owner review and required checks.

Acceptance:

- Notes survive restart and do not leak across accounts.
- Input limits and transaction failures are enforced by Rust.
- Dirty state and save failure are visible without losing typed text.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Edit/reopen notes through the desktop; restart and switch synthetic accounts.
- Inject storage failures and inspect recovery.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-039 - Exchange notes through selected native files

- Release / kind: MVP / feature
- Dependencies: JWD-038
- Requirements: FR-017, NFR-003, NFR-021
- Surface: Desktop: Notes > Import, Export and Link file
- Deliverable: Native notes import/export and explicit linked-file update behavior matching the reference format.
- Gate: Standard owner review and required checks.

Acceptance:

- Import parses the reference section format with bounded size and validated issue keys.
- Export/link/write failure/cancel flows disclose exactly which local file is affected.
- No arbitrary frontend path access or automatic browser profile reads are introduced.
- Bind legacy issue-key notes files to an explicitly selected connection; never merge equal keys from different accounts. Version any local-ID-aware notes extension separately.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Import fixtures/reference-notes.txt, export and reimport through native dialogs.
- Exercise malformed input, missing linked file, denied writes and cancellation.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-040 - Create and apply reusable worklog templates

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018, FR-023, FR-024, FR-025, NFR-021
- Surface: Desktop: Templates
- Deliverable: Rust template CRUD plus apply-to-reviewed-log workflow.
- Gate: Standard owner review and required checks.

Acceptance:

- Create/update templates for local/unassigned or externally linked work using the shared validator.
- Applying a template opens review without saving or publishing; missing external items resolve only within their verified connection.
- Deletion/cancellation preserves unrelated records and the active timer; templates survive restart.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Create/apply/edit/delete a synthetic template through the UI.
- Verify stale/missing issue and lookup failure handling.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-041 - Reopen recent issues through the issue service

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018, FR-023, FR-027, NFR-021
- Surface: Desktop: Issues > Recent issues
- Deliverable: Bounded, deduplicated recent issue history with Rust-owned persistence and lookup.
- Gate: Standard owner review and required checks.

Acceptance:

- Keep bounded, deduplicated recent local tasks and external items with explicit connection identity.
- A successful local draft save updates recency; cancellation does not publish or change unrelated recents.
- Resolve external cache misses within the correct connection; offline local shortcuts remain keyboard reachable.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Log/reopen/restart with fixtures and verify recency order.
- Exercise missing issue and account switch.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-139 - Build the offline HTML prototype shell and review catalogue

- Release / kind: MVP / setup
- Dependencies: JWD-131, JWD-041, JWD-111
- Requirements: NFR-006, NFR-021, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-001, UI-054
- Deliverable: A locally runnable linked HTML review artifact for UI-001, UI-054 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Create prototypes/windows/index.html, local shared components/assets and a linked UI-001..054 catalogue. Deliver UI-001/UI-054 with deep-link review locations and scenario reset; unbuilt surfaces stay explicitly planned.
- Open locally without a build/install/Tauri server or CDN. Bundle permitted font/icon assets/notices. Propose measured contrast-safe semantic text pairings and one recommended shell wireframe while retaining the reference visual language.
- Create the coverage/review ledger structure; record unresolved layout/flow choices and the slash-versus-Ctrl+K inconsistency between JWD-042 and G16 for owner resolution before final approval.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-140 - Prototype first launch, lock and startup recovery

- Release / kind: MVP / feature
- Dependencies: JWD-139
- Requirements: FR-021, FR-022, FR-024, FR-042, FR-045, NFR-008, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-002, UI-003, UI-004
- Deliverable: A locally runnable linked HTML review artifact for UI-002, UI-003, UI-004 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-002..004: offline first profile and useful local workspace, optional provider setup later, validation/failure; no hosted signup or local profile picker.
- Show storage/migration recovery and OS lock verification success/cancel/failure as fixtures. Hide sensitive content in locked snapshots and communicate active-timer continuity without actual native calls.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-141 - Prototype Today, projects and saved local entries

- Release / kind: MVP / feature
- Dependencies: JWD-140
- Requirements: FR-004, FR-005, FR-006, FR-023, FR-024, FR-025, FR-029, FR-037, FR-039, FR-045, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-005, UI-006, UI-007, UI-008, UI-009, UI-010
- Deliverable: A locally runnable linked HTML review artifact for UI-005, UI-006, UI-007, UI-008, UI-009, UI-010 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-005..010: Quick Entry and saved daily work prominent, local project/optional task management, unassigned work and a one-destination selector.
- Walk entry validation/save/edit/removal/undo and binding with truthful local/publication copy. Use precomputed current/midnight/DST snapshots; no JavaScript business clock/conversion/aggregation engine.
- Review information hierarchy before JWD-138; keep full template management out of the default daily flow and preserve drafted inputs when navigating.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-142 - Prototype timer lifecycle and compact floating window

- Release / kind: MVP / feature
- Dependencies: JWD-141
- Requirements: FR-011, FR-012, FR-017, FR-034, FR-035, FR-042, FR-044, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-011, UI-012, UI-013, UI-014, UI-015, UI-016
- Deliverable: A locally runnable linked HTML review artifact for UI-011, UI-012, UI-013, UI-014, UI-015, UI-016 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-011..016 with one simulated session across main/floating states, local-save/failure/cancel/switch/discard and all three active-timer Quit choices.
- Review STYLE_GUIDE compact floating targets with running/paused/long-duration/no-session/error fixtures and one Pause/Resume; separate logical content from browser/native decoration and remove developer diagnostics.
- Model floating/tray/second-launch/OS behavior as labelled previews/storyboards. Any optional browser pop-out is user-triggered with a blocked-popup fallback; it is not always-on-top/native proof.
- Compose dirty-note and active-timer Quit decisions; main close-to-tray retains edits without an unnecessary discard prompt. Sleep choices appear only for an unresolved gap.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-143 - Prototype multiple Jira connections and disconnect

- Release / kind: MVP / feature
- Dependencies: JWD-142
- Requirements: FR-001, FR-020, FR-027, FR-028, NFR-013, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-017, UI-018, UI-019
- Deliverable: A locally runnable linked HTML review artifact for UI-017, UI-018, UI-019 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-017..019 with two Jira accounts/sites, identity/capability verification, invalid token/timeout and selected-account disconnect retaining other accounts and unpublished/unknown data.
- Use sample masked credentials and simulated verification; no real token lookup/input, outbound request, OAuth or pretend future-provider integration. Keep provider-neutral structure and Jira API-token-only MVP scope.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-144 - Prototype Issues, inspector and protected notes

- Release / kind: MVP / feature
- Dependencies: JWD-143
- Requirements: FR-002, FR-003, FR-004, FR-005, FR-010, FR-011, FR-017, FR-027, FR-029, FR-038, NFR-006, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-020, UI-021, UI-022, UI-023, UI-024, UI-025, UI-026
- Deliverable: A locally runnable linked HTML review artifact for UI-020, UI-021, UI-022, UI-023, UI-024, UI-025, UI-026 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-020..026: assigned-list controls, separately scoped direct lookup, keyboard selection, responsive inspector, on-demand worklogs and separate transition confirmation.
- Use same-key different-account notes and Save/Discard/Cancel/failure/late-read/refresh fixtures; mock file exchange and linked-file disclosure including overwrite/cancel/validation errors.
- Exercise sustained typing and nested drawer/dialog Tab/Escape/restoration with unique active fields. Navigation neither publishes nor drops dirty content.
- Link selected issue/account to Log locally (UI-006) and Start/Switch timer (UI-011/012). Simulate Open in Jira with an account-specific validated destination, invalid/unavailable destination, cancelled handoff and launch failure; never navigate externally or contact Jira.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-145 - Prototype edit, duplicate, split and bulk staging

- Release / kind: MVP / feature
- Dependencies: JWD-144
- Requirements: FR-005, FR-006, FR-007, FR-008, FR-009, FR-026, FR-029, FR-041, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-030, UI-031, UI-032, UI-033
- Deliverable: A locally runnable linked HTML review artifact for UI-030, UI-031, UI-032, UI-033 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-030..033: editable source-prefilled review, intended start/zone/estimate preservation, explicit delete/Undo effects, split original-ID/total/timing semantics and per-row bulk validation.
- Navigate precomputed local-stage success/error outcomes and visible date/zone review without implementing domain rules. Hand drafts to Pending; no direct/real publication or blanket approval.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-146 - Prototype Pending, exact approvals and recovery

- Release / kind: MVP / feature
- Dependencies: JWD-145
- Requirements: FR-008, FR-009, FR-025, FR-026, FR-030, FR-037, FR-040, FR-041, FR-042, NFR-005, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-034, UI-035, UI-036, UI-037, UI-038, UI-039
- Deliverable: A locally runnable linked HTML review artifact for UI-034, UI-035, UI-036, UI-037, UI-038, UI-039 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-034..039 with exact per-entry/retry confirmation, stale/changed approval rejection and separately approved split parts before ordered execution.
- Walk known rejection/conflict/partial split/unknown-after-send/local-cleanup-failure/restored-held fixtures; retain recovery paths and separate unresolved amounts without blind resend or destructive compensation.
- Guided checking uses labelled supported sample identity/manual evidence and explicit link/not-applied/unresolved decisions. Confirmed results show minimal receipts, never a permanent full published-worklog mirror.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-147 - Prototype all Summary views and CSV scopes

- Release / kind: MVP / feature
- Dependencies: JWD-146
- Requirements: FR-004, FR-005, FR-013, FR-014, FR-015, FR-016, FR-026, FR-038, FR-039, FR-040, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-040, UI-041, UI-042, UI-043, UI-044, UI-045, UI-046
- Deliverable: A locally runnable linked HTML review artifact for UI-040, UI-041, UI-042, UI-043, UI-044, UI-045, UI-046 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-040..046: range/KPIs, List/Week/Projects, independent Heatmap/day detail, explicitly Jira-wide estimates and combined/local-only CSV/save proxy.
- Use coherent precomputed DTO-shaped fixtures for totals/ranges/source/account/coverage/last-refresh/unknown labels. Week-to-Quick-Entry carries the same selected local date and IANA zone.
- Show offline/incomplete/empty/no-results/year-boundary/DST cases without implementing aggregation, paging, CSV serialization or timezone business rules.
- Wire Summary creation/local-entry editing to UI-006 and fetched-entry editing to local staging through UI-030/Pending. Review save/stage, cancel and failure returns that preserve period, zone, account, filter and source context; explain read-only/unavailable actions. Reuse existing maintenance surfaces without live mutation.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-148 - Prototype templates, recents and command palette

- Release / kind: MVP / feature
- Dependencies: JWD-147
- Requirements: FR-018, FR-019, NFR-006, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-027, UI-028, UI-029
- Deliverable: A locally runnable linked HTML review artifact for UI-027, UI-028, UI-029 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-027..029 linked to Today/Issues: on-demand template create/remove, compact Apply, bounded account-qualified recents and keyboard palette using shared review/cancel behavior.
- Resolve the slash-versus-Ctrl+K discrepancy with the owner, record the chosen shortcut/editor/overlay exclusions and align the approved navigation contract; do not silently introduce both.
- Apply/reopen only prefills or navigates; preserve dirty data and account identity. Show missing/disconnected/empty/error results and contextually named icon controls.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-149 - Prototype settings, backups, privacy and OS handoffs

- Release / kind: MVP / feature
- Dependencies: JWD-148
- Requirements: FR-019, FR-020, FR-031, FR-032, FR-033, FR-043, NFR-002, NFR-008, NFR-010, NFR-011, NFR-012, NFR-019, NFR-020, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; UI-047, UI-048, UI-049, UI-050, UI-051, UI-052, UI-053
- Deliverable: A locally runnable linked HTML review artifact for UI-047, UI-048, UI-049, UI-050, UI-051, UI-052, UI-053 with wireframes, styled scenarios and review evidence.
- Gate: Review this workflow with the owner and record feedback; final complete-design approval belongs to JWD-150, not a screenshot or synthetic success.

Acceptance:

- Author only the isolated, locally runnable HTML/CSS/JavaScript prototype under prototypes/windows using synthetic precomputed fixtures and local assets. No application bridge, business-rule engine, live provider/file/credential operation or durable browser state.
- Follow PROTOTYPE_PLAN and STYLE_GUIDE: review low-fidelity layout/flow wireframes before styled clickable variants. Keep screen IDs, entry/exit/cancel paths and review feedback current; show one workflow at a time.
- Exercise applicable normal/empty/loading/success/validation/error/offline/incomplete/unsaved states, Dark/Light/System, density, keyboard/topmost focus and 1440x900, 1120x760, 720x540 layouts. Label native/OS interactions as simulations; browser zoom/resize is not native DPI acceptance.
- Deliver UI-047..053: preference validation/restart snapshots and theme/density propagation with one profile calendar and compact floating composition.
- Model Daily/Never/three-copy defaults, configurable retention, portable password-confirmed export and safe restore preview/recovery-copy consent, validation/interruption failure, disconnected identities/held drafts. Mock files/password outcomes only; no cryptography or filesystem implementation.
- Show disconnect versus erasure, owned data/backups/keys versus preserved user exports, timer/unknown guards and partial cleanup. Never retains manual export; restore never resumes a timer or replays sends automatically.
- Provide license/privacy/help/manual-update access and labelled installer/Windows trust/upgrade recovery storyboards. Keep undecided contact/signing/release values pending; no invented endorsement, telemetry or automatic updater.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.

### JWD-150 - Review and obtain owner approval of the HTML design baseline

- Release / kind: MVP / test
- Dependencies: JWD-149
- Requirements: NFR-006, NFR-016, NFR-021, NFR-022
- Surface: HTML prototype: prototypes/windows/index.html; complete inventory and explicit owner approval
- Deliverable: A locally runnable Windows desktop HTML prototype with 55 review surfaces, including keyboard help, a cohesive window/menu/workspace hierarchy and exact-artifact review evidence.
- Gate: Explicit owner approval of the exact reviewed artifact and required review evidence is mandatory before DONE; existing development waits for accepted integration of this gate.

Acceptance:

- Complete a linked surface/state/requirement/cross-flow manifest for UI-001..054, all 44 active MVP FRs and S1..S12, with reasons for inapplicable states. S0 and actual native acceptance remain separate.
- Independently review real browser-rendered flows, captures, keyboard/overlay/contrast/resize and all RA-020..026 responses. Resolve blocking findings and open scope/shortcut/navigation choices; review the compact floating composition specifically with the owner.
- Record explicit owner approval of the exact prototype revision/tree/artifact hashes, covered states and dated decisions in prototypes/windows/review.md and baseline.json. Silence, green checks, a merge or this planning request is not design approval.
- Mark this task DONE only after explicit approval and real review evidence; require accepted-main integration before existing TODO work resumes. Future changes to approved screens/flows require explicit review of deviations.
- Update DESIGN/STYLE_GUIDE, implementation mappings and affected G16/G13/G14/G15 sources/renders/catalog where approved flows actually change, retaining historical DONE evidence and native verification distinctions.
- Later mobile, OAuth and provider expansion retain their own owner-selected designs. The Windows baseline does not approve new scope or satisfy native/provider/storage/security/performance/release gates.
- Before closing the gate, reconcile approved screens/states against the existing implementation backlog and record an owner-reviewed implementation delta. Add narrowly scoped TODO follow-ups with new IDs above JWD-150 if needed, or refine existing TODO scope; every new implementation task depends on JWD-150. Never reopen DONE tasks or implement product changes to finish prototype review.
- Resolve the owner-rejected website framing using docs/DESKTOP_UX_REDESIGN.md: desktop menus, commands, navigation pane, owned dialogs, window/OS previews and keyboard interactions across all 55 surfaces. Obtain fresh approval of baseline 2.0 or its successor.

Verification:

- Open the local HTML entry in a real browser without build/install/remote assets; use keyboard and linked scenarios, capture reviewed states and record exact artifact revision and observations.
- Check screen/state links, account context, focus/cancellation and zero network/IPC/persistent storage using synthetic fixtures. Run applicable repository/secret/license checks; no native/provider/crypto/durability claim follows from HTML behavior.
- Walk S1..S12 end to end and independently reconcile every screen/active functional requirement, explicit owner decision, artifact hash and implementation consumer. No product task is implemented or advanced by prototype acceptance.

### JWD-151 - Keep real date, time and zone on every write path

- Release / kind: MVP / maintenance
- Dependencies: JWD-150
- Requirements: FR-005, FR-007, FR-008, FR-009, FR-011, NFR-001
- Surface: Desktop: entry, timer, Quit, Issues and Pending maintenance
- Deliverable: No write path substitutes a fixture start, zone or duration.
- Gate: Owner approved stage 1 (JWD-151..155) as one batch on 2027-01-01; stop at the first failure. Windows native acceptance remains required before integration.

Acceptance:

- A duration-only edit leaves the stored start instant unchanged.
- Timer save records the timer's own start; tray Quit pre-fills the elapsed duration.
- No fixture dates remain in product code.

Verification:

- Add regression tests that fail before the change; run worklog-core, Tauri crate and frontend tests, typecheck and project checks. Record Windows CI and native artifact exercise, or NOT RUN.

### JWD-152 - Treat unknown write outcomes as Needs checking

- Release / kind: MVP / maintenance
- Dependencies: JWD-150
- Requirements: FR-025, FR-040, NFR-003
- Surface: Desktop: exact-entry publication and split send
- Deliverable: Ambiguous results never permit a blind resend and failures before send never leave an operation stuck.
- Gate: Owner approved stage 1 (JWD-151..155) as one batch on 2027-01-01; stop at the first failure. Windows native acceptance remains required before integration.

Acceptance:

- 5xx, 408 and unreadable success responses are Needs checking.
- A failure before sending releases the claim so the entry can be retried.

Verification:

- Add regression tests that fail before the change; run worklog-core, Tauri crate and frontend tests, typecheck and project checks. Record Windows CI and native artifact exercise, or NOT RUN.

### JWD-153 - Persist split steps and conflicts

- Release / kind: MVP / maintenance
- Dependencies: JWD-150
- Requirements: FR-008, FR-030, FR-040
- Surface: Desktop: split publication and conflict detection
- Deliverable: Split step outcomes and preflight conflicts are stored and storage errors are not discarded silently.
- Gate: Owner approved stage 1 (JWD-151..155) as one batch on 2027-01-01; stop at the first failure. Windows native acceptance remains required before integration.

Acceptance:

- Both records survive a restart on a new and on an existing database.

Verification:

- Add regression tests that fail before the change; run worklog-core, Tauri crate and frontend tests, typecheck and project checks. Record Windows CI and native artifact exercise, or NOT RUN.

### JWD-154 - Link split recovery to the correct part

- Release / kind: MVP / maintenance
- Dependencies: JWD-153
- Requirements: FR-008, FR-040
- Surface: Desktop: Needs checking reconciliation
- Deliverable: Reconciliation links the part that was actually sent and rejects invalid links.
- Gate: Owner approved stage 1 (JWD-151..155) as one batch on 2027-01-01; stop at the first failure. Windows native acceptance remains required before integration.

Acceptance:

- Failing either split step never loses or double counts time.
- Linking requires an unresolved operation and a non-empty remote ID.

Verification:

- Add regression tests that fail before the change; run worklog-core, Tauri crate and frontend tests, typecheck and project checks. Record Windows CI and native artifact exercise, or NOT RUN.

### JWD-155 - Keep app lock enabled across restarts

- Release / kind: MVP / maintenance
- Dependencies: JWD-150
- Requirements: FR-022
- Surface: Desktop: startup and app lock
- Deliverable: The stored lock preference is written on enable or disable and applied at startup.
- Gate: Owner approved stage 1 (JWD-151..155) as one batch on 2027-01-01; stop at the first failure. Windows native acceptance remains required before integration.

Acceptance:

- After enable and restart the app starts locked.
- A failed or cancelled verification changes nothing.

Verification:

- Add regression tests that fail before the change; run worklog-core, Tauri crate and frontend tests, typecheck and project checks. Record Windows CI and native artifact exercise, or NOT RUN.

### JWD-156 - Match loaded worklogs by account and issue

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: FR-027, NFR-013
- Surface: Desktop: Issues and Pending
- Deliverable: Loaded Jira worklogs are matched by connection and issue key, and Pending shows the account it will publish to.
- Gate: Stage 2 of the owner-reviewed fix plan (2027-01-01). Reported by code review and not independently re-checked: reproduce before fixing.

Acceptance:

- Two connected sites that both have the same issue key never show or act on each other's worklogs.
- Every Pending row and its publish review name the account; publishing binds to the account shown.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-157 - Keep the window responsive during Jira calls

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-004, NFR-013, FR-022
- Surface: Desktop: Summary, Issues and Pending during network calls
- Deliverable: Jira requests, including Summary history loads, run off the main thread without holding the storage lock.
- Gate: Stage 2 of the owner-reviewed fix plan (2027-01-01). Reported by code review and not independently re-checked: reproduce before fixing. Start at the network command handlers in src-tauri/src/lib.rs.

Acceptance:

- A slow or stalled Jira server leaves the window and timer usable.
- Locking or disconnecting while a request is in flight discards its result; a cleared cache is not refilled.
- Publication claims and per-entry confirmation behaviour are unchanged.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-158 - Show results of Issues actions and block double submit

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: FR-005, FR-006, FR-007, FR-008, NFR-006
- Surface: Desktop: Issues tab actions and Needs checking
- Deliverable: Edit, delete, duplicate and split report success or failure, cannot be submitted twice, and Rename asks for a name.
- Gate: Stage 2 of the owner-reviewed fix plan (2027-01-01). Reported by code review and not independently re-checked: reproduce before fixing.

Acceptance:

- Each action shows a success or error message that names the entry.
- A double click or repeated Enter creates one draft.
- Rename asks for the new name and no longer appends "(Renamed)".
- After split recovery, the leftover update draft says why it still needs publishing.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-159 - Store Jira credentials per site and account

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: FR-001, FR-027, FR-020
- Surface: Desktop: Settings > Connections
- Deliverable: Credential storage is keyed by site and account, with existing entries migrated.
- Gate: Stage 2 of the owner-reviewed fix plan (2027-01-01). Reported by code review and not independently re-checked: reproduce before fixing.

Acceptance:

- Connecting one Atlassian account to a second site keeps both tokens working.
- Existing connections keep working after upgrade; no token is written to the database or logs.
- Disconnecting one site leaves the other connected.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-160 - Detect real sleep gaps

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: FR-035, FR-012
- Surface: Desktop: timer after sleep and wake
- Deliverable: Windows wake detection supplies the real gap for the include or exclude decision.
- Gate: Stage 2 of the owner-reviewed fix plan (2027-01-01). Reported by code review and not independently re-checked: reproduce before fixing.

Acceptance:

- Excluding removes exactly the detected interval; with no sleep, nothing is removed.
- The invented five-minute include and exclude buttons are hidden until a gap has been detected.
- The decision survives restart.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-132 - Keep modal editing focus stable across rerenders

- Release / kind: MVP / maintenance
- Dependencies: JWD-131, JWD-150
- Requirements: NFR-006, NFR-021, FR-005, FR-007, FR-008, FR-011
- Surface: Desktop: shared dialogs and timer/edit/duplicate/split review
- Deliverable: Stable shared modal lifecycle: editing and background timer updates retain the active field, selection and topmost focus ownership.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Correct OverlayDialog focus-effect lifetime and callback handling so controlled-field updates, validation, busy state and timer events do not refocus Close or reorder the overlay stack.
- Initial focus is intentional; Tab and Shift+Tab stay in the topmost visible dialog, Escape closes only that layer, and actual close restores the correct still-connected trigger.
- Cover timer review, remote edit, duplicate, split and both approval checkboxes without changing cancellation, failed-save retention or per-entry publication gates.
- Update STYLE_GUIDE/DESIGN and affected G16 interaction diagrams if implementing behavior changes their focus/close flow.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- In rendered interaction tests, type a multi-character duration and description, move the caret, rerender the parent/change callback identity, trigger a timer update and continue typing without losing focus or selection.
- Exercise nested dialogs, disabled/hidden controls, Shift+Tab, Escape, cancellation and focus restoration in the exact Windows artifact at default and minimum window sizes.

### JWD-134 - Protect unsaved issue notes when changing context

- Release / kind: MVP / maintenance
- Dependencies: JWD-041, JWD-132, JWD-150
- Requirements: FR-017, NFR-006, NFR-013
- Surface: Desktop: issue notes, navigation and note file replacement
- Deliverable: An explicit Save/Discard/Cancel guard for dirty notes before changing or replacing their issue/connection context.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Keep an editor associated with the full profile/connection/issue identity. Before row selection, Find, Recent, account change, route change or app close would discard dirty text, offer Save, Discard or Cancel using the shared focus-managed dialog.
- Save waits for success against the original identity before navigation; a failure preserves both text and context. Cancel retains the editor; Discard explicitly loads the requested destination.
- Same-issue metadata refresh/status transition must not reset dirty text. Late note reads/saves and imported note replacement cannot overwrite another editor or silently replace dirty changes.
- No automatic provider writes or new durable published-history storage; note persistence stays behind the existing narrow native service. Main close-to-tray retains the editor without discarding or demanding an unnecessary prompt; explicit Quit protects dirty notes alongside the existing active-timer Quit/save-failure rules.
- Update the note/navigation contract and affected G16 diagrams in-task; do not mark note content saved before Rust acknowledges it.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Test dirty row/Find/Recent/account/route changes, same-issue refresh, explicit discard/cancel, failed save, slow/out-of-order reads and a same issue key in two connections.
- Exercise typing a note then switching context in the native artifact; restart confirms only successfully saved content. Verify nested note/timer confirmation ownership and no provider mutations.

### JWD-161 - Bind prototype approval and recovery to the chosen entry

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022, FR-041, FR-040
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: Approval and recovery dialogs always show the entry the user picked.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- Resolving the EX-58 conflict and choosing fresh approval asks about EX-58, not EX-42 (seen at pending.js near line 114).
- Recovery opens the case for the chosen entry, including split and bulk, not always the PN-7 delete case.
- Publish review keeps UTC start and approval digest (default; owner has not decided otherwise).

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-162 - Fix blank prototype dialogs and dead controls

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: No dialog opens blank and every visible control does something.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- Template Apply, an empty Week cell and "Log more on" open filled dialogs without script errors (local-work.js near line 24).
- Summary Last Week chip, Pending filters, issue sort direction, heatmap day, report filter and split Approve Part 1 work (workflow-kit.js near line 53).

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-163 - Keep row, account and date context in the prototype

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022, FR-014, FR-018, FR-027
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: Summary, maintenance, quick log, templates, recents and palette act on the chosen row, account and date.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- Summary Edit and Remove use the clicked row; remote edit and split show that worklog, not always WL-9041.
- Quick log keeps duration and date, and a typed note never moves to another account's issue.
- Applying a template, recent or palette item keeps its target.
- Issues keeps context and sorts by due date and priority, including empty values.

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-164 - Add prototype validation and safety consents

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022, FR-016, FR-020, FR-033
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: Inputs are validated and destructive or incomplete operations require the right warnings.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- Quick Entry rejects an empty or invalid duration.
- Combined CSV export is unavailable when data is incomplete or offline; the local-only export is labelled.
- Erase all warns about a running timer and Needs checking items; restore with backups set to Never asks for consent.
- Linking needs strong evidence and Not applied needs a checkbox, as the app already requires.

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-165 - Add the missing prototype actions

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022, FR-006, FR-009, FR-026
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: Screens and actions the product needs and the prototype lacks are drawn.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- Recreate a deleted worklog after Undo expires.
- Staged edits, deletes and duplicates appear in Pending; items can be edited, discarded or unstaged, and a ready deletion can be approved.
- Release a held draft after reconnecting; view publication receipts; choose issues for bulk log; change project or issue at timer review.
- Test connection and the app lock setting are available under Settings.
- Duplicate and split for local drafts stay out of scope unless the owner adds a requirement.

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-166 - Fix prototype layout, contrast and documents

- Release / kind: MVP / maintenance
- Dependencies: JWD-150, JWD-151, JWD-152, JWD-154, JWD-155
- Requirements: NFR-022, NFR-006
- Surface: HTML prototype: prototypes/windows/index.html
- Deliverable: The prototype is usable at small size and the design documents agree with each other.
- Gate: Stage 3 of the fix plan: prototype revision 2.1. Changes prototypes/windows only; the approved 2.0 baseline stays until JWD-167.

Acceptance:

- At 720x540 the sidebar collapses to icons, Pending is not truncated and Issues filters take one row.
- Light heatmap on-target days reach 4.5:1 (measured 2.88:1); labels are at least 12px and controls 24px high.
- The account is shown wherever an action is taken; success messages name the entry and offer Undo or View.
- Documents agree on the surface count, on Ctrl+K, on the design approval state, on staging first for FR-005/006/008 against FR-026, and on FR-009 against per-entry approval (default one write at a time).

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-167 - Verify and approve prototype revision 2.1

- Release / kind: MVP / test
- Dependencies: JWD-161, JWD-162, JWD-163, JWD-164, JWD-165, JWD-166
- Requirements: NFR-022, NFR-016
- Surface: HTML prototype: owner review
- Deliverable: Click-through tests and owner approval of the exact revision 2.1.
- Gate: Explicit owner approval is required. A merge or green CI is not approval.

Acceptance:

- Tests walk each changed flow and assert the right entry and a visible change.
- The owner explicitly approves the exact revision; prototypes/windows/review.md and baseline.json record it.
- Any further implementation work found is added as TODO tasks with new IDs.

Verification:

- Exercise the changed flows in a real browser from prototypes/windows/index.html with assertions that the right entry is shown and something visibly changes.
- Confirm no network, IPC or durable storage; run repository, secret and license checks. No native behaviour follows from prototype checks.

### JWD-133 - Preserve date and timezone context across worklog flows

- Release / kind: MVP / maintenance
- Dependencies: JWD-037, JWD-041, JWD-028, JWD-132, JWD-150, JWD-167
- Requirements: FR-004, FR-013, FR-014, FR-015, FR-019, NFR-001, NFR-006, FR-005, FR-007, FR-008, FR-009
- Surface: Desktop: Quick Entry, daily totals, Summary/Heatmap and edit/duplicate/split/bulk/conflict staging
- Deliverable: Native current calendar defaults and explicit timezone/source-instant context across entry, reports and maintenance staging, with readable timestamps.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Remove fixed 2026-12-28/December-2026 product defaults from Quick Entry, daily totals, Summary and independent heatmap. Resolve current date/time and the validated device timezone through Rust; retain an explicit labelled UTC fallback if OS zone resolution fails.
- Pass the selected Summary IANA timezone with the local date and connection/issue when opening Quick Entry from Week cells; saving uses that same context unless the user explicitly changes it. Keep the heatmap window independent.
- Remove fixture start/timezone payloads from JiraWorkspace bulk creation, staged edit, duplicate, split and conflict revision. Preserve existing intended instants when editing/revising/splitting unless the user explicitly changes them; keep approved split timing and original-ID semantics. Duplicate and bulk creation expose a valid reviewable date/time/zone rather than silently substituting a fixture.
- Use the native clock/timezone seam for deterministic tests. JavaScript may format typed DTOs for display but must not become authority for business dates, ranges or timezone conversions.
- Show readable local dates/times with an explicit zone or offset where relevant, retaining exact UTC details on demand; avoid raw RFC3339/nanosecond strings as everyday report/refresh copy.
- Durable preference storage remains JWD-043; until then expose a valid session default rather than a fixture date. No local save or context change publishes or starts background history polling.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Test an injected current date across year/month boundaries, Asia/Colombo midnight, UTC, and a DST zone including ambiguous/nonexistent local input through existing Rust validation.
- In the native artifact, select Asia/Colombo in Summary, open a Week cell, verify the entry zone/date and saved instant, then reopen reports and compare Rust totals. Verify offline startup and the labelled timezone-resolution fallback.
- Stage edit, duplicate, split, bulk and conflict-revise actions on synthetic worklogs with non-default instants/zones. Inspect resulting native drafts/typed requests to prove intended source instants and split rules preserved, user date changes applied and zero provider mutations; do not rely only on a search for the old fixture literal.

### JWD-135 - Make issue selection and inspector drawers keyboard accessible

- Release / kind: MVP / maintenance
- Dependencies: JWD-129, JWD-132, JWD-150, JWD-167
- Requirements: FR-002, FR-003, FR-018, NFR-006, NFR-021
- Surface: Desktop: Issues list, inspector/drawer, tabs and icon-only tools
- Deliverable: Keyboard-operable issue selection, shared accessible inspector drawer lifecycle and named icon actions.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Make issue rows reachable with visible focus and Enter/Space activation without interfering with their nested Log local action; expose selection semantics and the issue identity.
- When the inline inspector is hidden below the responsive breakpoint, keep a discoverable keyboard-reachable Inspector action and move focus into its accessible drawer. Escape, Tab containment and trigger restoration use the same topmost overlay mechanism as dialogs.
- Avoid duplicate active editor IDs/labels when the inline and drawer inspector render the same body. Background content is excluded from modal interaction while the drawer is active.
- Give all icon-only actions meaningful context, including template Delete; implement expected arrow/Home/End focus behavior for controls declared as tabs or use appropriate simpler semantics.
- Update STYLE_GUIDE/DESIGN and G16 for the actual interaction; preserve assigned-query membership and account-qualified selection.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Use keyboard-only navigation from assigned list to inspector, notes, local logging and back at 1120x760 and 720x540; test nested drawer/dialog Escape and focus restoration.
- Run rendered accessibility/interaction checks for names, selection, unique IDs, focus order and tab behavior, with a native screen-reader spot check; do not substitute source text assertions.

### JWD-136 - Correct text contrast while retaining reference themes

- Release / kind: MVP / maintenance
- Dependencies: JWD-131, JWD-037, JWD-041, JWD-150, JWD-167
- Requirements: NFR-006, NFR-021
- Surface: Desktop: shared theme tokens and text/action states across windows
- Deliverable: Accessible semantic text/surface pairings for both themes, preserving the reference blue/neutral identity.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Measure rendered normal-size button, hint/metadata, badge, link, validation and focus states on their actual composited surfaces. Normal text reaches 4.5:1, large text 3:1 and applicable focus/control indicators 3:1; distinguish genuinely disabled controls.
- Correct the verified approximately 3.2:1 white-on-dark-primary and 3.69:1 light hint-on-card pairings through semantic action-foreground/readable-secondary tokens or documented role-specific adjustments. Do not retain an inaccessible pairing merely for exact HSL parity.
- Use shared tokens in main, dialogs, drawer, Summary and floating timer. Keep meaning available through labels/icons as well as color and preserve running/paused/local/Needs checking distinctions.
- Record before/after ratios, exact foreground/background/compositing and accessibility rationale in STYLE_GUIDE; update reviewed visual comparisons without rewriting historical screenshots.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Add contrast checks for the relevant resolved token pairs and verify actual rendered states in both themes, including hover/focus/error and colored washes.
- Check real Windows captures at native scale/zoom and screen-reader/keyboard spot checks; record exceptions explicitly rather than equating detector silence with accessibility acceptance.

### JWD-137 - Reduce the floating timer to a compact desktop widget

- Release / kind: MVP / maintenance
- Dependencies: JWD-130, JWD-135, JWD-136, JWD-150, JWD-167
- Requirements: FR-011, FR-012, NFR-001, NFR-002, NFR-006, NFR-021
- Surface: Windows: actual floating timer native window and shared timer presentation
- Deliverable: A compact native floating timer with measured window bounds and a minimal reference-styled presentation.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Address the owner-observed oversized window and current native 360x220 default/300x180 minimum client bounds. Use STYLE_GUIDE working targets of 320x96 logical client pixels (minimum 280x88) at normal text size, excluding OS decorations; adjust only with recorded native clipping/accessibility evidence and owner visual review.
- Use a compact identity/context line, prominent tabular elapsed time, clear running/paused state and one state-appropriate Pause/Resume control. Bound long descriptions with accessible full context in the main app; do not reserve space for inactive controls or empty status areas.
- Remove Verify child ACL, raw pause counters and theme diagnostics from normal product presentation; retain capability-denial verification in the development/test harness. Use concise recoverable error feedback without permanently enlarging the idle widget.
- Coordinate native initial/minimum bounds, content CSS and resize behavior; fit supported monitor work areas and verify 100/125/150/200 percent Windows scaling. Record logical client size separately from physical screenshot pixels and outer native frame. Scope any necessary shared body/min-width overrides to the floating route; its compact minimum must not retain a larger webview CSS minimum or change the main window limits.
- Preserve the existing restricted floating capability set, one Rust-owned revisioned timer, pause accounting, always-on-top behavior, theme sync, close/reopen and main/tray review/save flows. Compactness grants no publication, credential, filesystem or generic window-command authority.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Capture running, paused, long issue/description, elapsed time above 24 and 100 hours, no-session and error states in Dark/Light on the exact native artifact. Measure client bounds, clipping, focus targets and scaling; a main-window screenshot is not floating acceptance.
- Exercise pause/resume from both windows and close/reopen/sleep/main-tray transitions; compare the same Rust session/revision, verify denied floating commands and zero provider mutations.

### JWD-138 - Keep daily entry and timer actions prominent

- Release / kind: MVP / maintenance
- Dependencies: JWD-041, JWD-133, JWD-135, JWD-136, JWD-137, JWD-150, JWD-167
- Requirements: FR-004, FR-011, FR-018, NFR-006, NFR-021
- Surface: Desktop: Today & Entries, main timer actions and template management
- Deliverable: A focused Today & Entries composition with concise timer actions and on-demand template management.
- Gate: Owner reviews actual interaction evidence; preserve existing local-save, exact-entry publication, connection and single-session timer invariants.

Acceptance:

- Keep Quick Entry and saved daily entries prominent. Move the full template-creation/management form out of the default daily vertical flow behind a named Manage templates action; retain compact Apply/recent shortcuts and the existing Rust template service.
- Expose one state-appropriate Pause/Resume action and Stop & Review; place secondary timer operations behind discoverable keyboard-accessible controls. Show include/exclude sleep-gap decisions only when an unresolved gap exists.
- Keep local-save/publish distinction and connection/issue context clear; applying a template only prefills review, and no layout action saves, publishes, discards or changes timer accounting implicitly.
- Use the same shared components and reference palette. Use bounded expansion/drawers rather than another permanent dashboard card; preserve form contents and restore focus when managing templates.
- Update DESIGN and actual affected G16 navigation/interaction diagrams. Avoid exposing engineering details such as zero-call counts, raw IDs/hashes or pause counters as routine product copy.

Verification:

- Run relevant behavioral/component tests, typecheck and applicable project checks. Record exact-candidate native CI and actual Windows artifact exercise; source-string assertions or browser captures alone do not prove the interaction works.
- Compare Today in empty/populated/running/paused/review and template-manager states at 1120x760 and 720x540 in both themes; record scrolling and action reachability, not just absence of horizontal overflow.
- Exercise Quick Entry, saved entries, Apply/Manage/Delete templates, timer review and a real pending sleep gap with only the keyboard. Verify saved data, timer state and zero unintended provider mutations.

### JWD-043 - Persist reporting and display preferences

- Release / kind: MVP / feature
- Dependencies: JWD-037, JWD-133, JWD-137, JWD-150, JWD-167
- Requirements: FR-019, NFR-021
- Surface: Desktop: Settings > Preferences
- Deliverable: Native settings commands for IANA timezone, daily target, weekend streak and display preferences.
- Gate: Standard owner review and required checks.

Acceptance:

- Invalid values are rejected in Rust and previous valid preferences remain intact.
- Changes propagate to windows and recompute reports using one native rule set.
- Preferences survive restart. Reporting timezone/daily target/weekend rule are profile-wide; connection-specific API metadata cannot redefine the combined personal calendar.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Persist dark/light/system theme and density through native preferences, update main/floating windows and remove JWD-126 session-only stand-ins; restart uses the saved choice without webview storage.
- Replace JWD-133 session defaults with validated persisted timezone/current-date context; preserve the selected Summary-to-entry zone, keep timestamps readable and use JWD-137 compact floating geometry when applying theme/density.
- Include the theme, density and weekend-rule settings approved in prototype revision 2.1.

Verification:

- Change each preference in Settings and inspect corresponding UI behavior after restart.
- Test timezone boundary and target validation failures.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-168 - Choose how an edit changes the remaining estimate

- Release / kind: MVP / feature
- Dependencies: JWD-167
- Requirements: FR-005, FR-041
- Surface: Desktop: edit worklog and publish review
- Deliverable: The estimate choice is stored with the staged edit, included in the approval hash and sent to Jira.
- Gate: Stage 4. Waits for JWD-167. Confirm the requirement mapping and the approved 2.1 screen before starting.

Acceptance:

- Changing the choice invalidates an earlier approval.
- An update left over from a split still leaves the estimate unchanged.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-169 - Give split part 2 its own start time

- Release / kind: MVP / feature
- Dependencies: JWD-167
- Requirements: FR-008
- Surface: Desktop: split worklog
- Deliverable: The split request carries a separate validated start for the second part.
- Gate: Stage 4. Waits for JWD-167. Confirm the requirement mapping and the approved 2.1 screen before starting.

Acceptance:

- Both starts are shown in review and bound to their approvals.
- The two durations still equal the original.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-170 - Offer local-only and account scopes in reports

- Release / kind: MVP / feature
- Dependencies: JWD-167
- Requirements: FR-039, FR-016, FR-015
- Surface: Desktop: Summary
- Deliverable: Summary, heatmap and CSV can be limited to local entries or to one account plus local entries.
- Gate: Stage 4. Waits for JWD-167. Confirm the requirement mapping and the approved 2.1 screen before starting.

Acceptance:

- Totals, grid and CSV use the same scope and label it.
- Nothing is counted twice and unavailable Jira coverage is stated.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-171 - Remove a local draft with Undo

- Release / kind: MVP / feature
- Dependencies: JWD-167
- Requirements: FR-024
- Surface: Desktop: saved entries and Pending
- Deliverable: A draft can be removed deliberately and restored right away.
- Gate: Stage 4. Waits for JWD-167. Confirm the requirement mapping and the approved 2.1 screen before starting.

Acceptance:

- Removal never touches Jira; Undo restores the same content and destination.
- Drafts with an unresolved operation cannot be removed.

Verification:

- Write a failing regression test first; run cargo test, clippy -D warnings, frontend tests, typecheck, UI build and project checks.
- Record both Windows CI workflows and an actual walkthrough of the named surface on the exact-commit native artifact, or state NOT RUN.

### JWD-070 - Create encrypted automatic local backups

- Release / kind: MVP / feature
- Dependencies: JWD-038, JWD-040, JWD-041, JWD-043, JWD-069, JWD-108, JWD-150, JWD-167
- Requirements: FR-031, NFR-008, NFR-012, FR-043, FR-037, FR-038, NFR-021
- Surface: Desktop: Settings -> Backups -> Automatic local backups
- Deliverable: Encrypted automatic local recovery snapshots with daily default, configurable frequency including Never, and configurable retention defaulting to three successful backups.
- Gate: Standard owner review and required checks.

Acceptance:

- Default to Daily after local changes and retain the latest three successful automatic backups. Users can change both frequency and retention; frequency includes Never.
- Never disables automatic backup creation without disabling manual encrypted export or silently deleting existing backups.
- Persist scheduling/preferences locally; while running, expose last-success/error/disabled status and handle missed due work on reopening without adding a Windows service.
- Take a consistent local snapshot of unpublished work, active unresolved payloads, receipts and local tools; exclude transient Jira history, secrets, plaintext backup artifacts and device keys.
- Only prune old owned automatic snapshots after a new encrypted snapshot completes successfully. Never delete manual exports; failed output/key retrieval preserves the last good copies.
- Disclose device-key recovery limits and that older encrypted snapshots can retain draft content until retention rotates them, even after active-database publication cleanup.
- Serialize only allowed logical records from a consistent snapshot; raw free-page/WAL remnants of completed payloads cannot enter a new backup. Prove exclusion with synthetic marker data without leaving plaintext artifacts.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise backup status, disk-full, locked-key and interrupted-write scenarios.
- Decrypt/inspect a synthetic snapshot through the established-library integration harness; verify durable local records and absence of transient history. Native restore UI is accepted in JWD-072.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-071 - Export password-protected portable backups

- Release / kind: MVP / feature
- Dependencies: JWD-070, JWD-150, JWD-167
- Requirements: FR-032, NFR-012, NFR-021
- Surface: Desktop: Settings -> Backups -> Export encrypted backup
- Deliverable: Native-dialog export of a versioned encrypted workspace archive using a separately entered backup password.
- Gate: Standard owner review and required checks.

Acceptance:

- Confirm a user-chosen backup password for export; never persist/log it or send it to a provider.
- Include local data, pending changes and publication references; exclude connection tokens, OS keys and app-unlock material.
- Show success only after encryption finalization and durable file completion; cancelled/failed exports leave no successful-looking artifact.
- Manual export remains available with automatic frequency Never and excludes memory-only Jira history. Older exported drafts are not evidence that their remote work was never published.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Export synthetic data, inspect that payload metadata/content are encrypted, and restore on a clean test profile.
- Test cancellation, unwritable paths and interrupted output.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-072 - Validate and safely restore encrypted backups

- Release / kind: MVP / feature
- Dependencies: JWD-071, JWD-108, JWD-150, JWD-167
- Requirements: FR-033, NFR-008, NFR-012, NFR-021
- Surface: Desktop: Settings -> Backups -> Restore and review
- Deliverable: Password/decryption validation, import preview and recoverable workspace replacement without automatic remote writes.
- Gate: Standard owner review and required checks.

Acceptance:

- Wrong password, corrupt payload, invalid references, traversal and unsupported schemas cannot change the live workspace.
- Take an encrypted recovery snapshot before replacement; preserve data if restore is interrupted.
- Restore connections as disconnected; require identity-matched reconnection and fresh preflight. Preserve unknown operations without replay, and never resume a restored timer silently.
- Never is not silently overridden: offer an explicitly approved one-off encrypted recovery copy before replacement, or cancel safely if no approved recovery point is available.
- Restore provider-bound pending drafts into a held Needs checking state until remote reconciliation, including apparently unsent drafts from a snapshot predating later publication.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Walk same-device and clean-profile restores plus every rejection path.
- Record zero outbound mutations during export/restore/reconnection.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-044 - Disconnect connections and erase local data without losing unrelated work

- Release / kind: MVP / feature
- Dependencies: JWD-038, JWD-040, JWD-041, JWD-043, JWD-061, JWD-072, JWD-108, JWD-150, JWD-167
- Requirements: FR-020, NFR-003, NFR-004, NFR-008, FR-021, FR-027, FR-031, FR-033, NFR-013, NFR-021
- Surface: Desktop: Settings > Disconnect and Erase local data
- Deliverable: Distinct disconnect/erase workflows, credential cleanup and generation-safe cross-window invalidation.
- Gate: Standard owner review and required checks.

Acceptance:

- Disconnect removes only the selected connection token, advances generation, clears its memory-only history, and retains its unpublished work, minimal receipts and other connections.
- Explain pending/Needs checking operations before removal; never retarget saved changes to another identity or delete remote records.
- Explicit local erasure handles owned data/backups/keys according to BACKUP_RECOVERY, reports partial cleanup, and preserves manual backup/CSV/notes exports.
- Extend the JWD-121 security corpus against this newly implemented native/provider/file boundary, covering relevant authorization, malformed/oversized input, failure-safe state and resource limits with synthetic data; update JWD-116 mitigation/coverage evidence.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Include renaming a connection and holding provider-bound drafts after disconnect until the user releases them.

Verification:

- Exercise S8 with pending network requests and a floating timer.
- Restart and inspect only application-owned records; verify synthetic other-account isolation.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-042 - Expose existing actions through a command palette

- Release / kind: MVP / feature
- Dependencies: JWD-040, JWD-041, JWD-132, JWD-135, JWD-133, JWD-134, JWD-150, JWD-167
- Requirements: FR-018, NFR-006, NFR-021
- Surface: Desktop: command palette
- Deliverable: A keyboard palette invoking existing Rust-backed lookup/log/template actions.
- Gate: Standard owner review and required checks.

Acceptance:

- The Ctrl+K shortcut ignores editable fields and existing overlays.
- Empty/error results are labelled and keyboard focus remains contained/restored.
- Palette actions preserve the exact timer review/logging workflows.
- Expose local quick-entry/project/task actions and connection-qualified external items; applying actions never bypasses local review or explicitly selected publication.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Build on JWD-132/135 stable overlay/keyboard behavior; palette actions preserve unsaved-note guards, date/timezone context and existing exact-entry confirmation.

Verification:

- Use only the keyboard for lookup and logging via the palette.
- Verify nested-overlay Escape ownership and cancellation.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-045 - Verify keyboard focus, overlays and feedback across screens

- Release / kind: MVP / test
- Dependencies: JWD-039, JWD-042, JWD-044, JWD-132, JWD-133, JWD-134, JWD-135, JWD-136, JWD-137, JWD-138, JWD-150, JWD-167
- Requirements: NFR-006, NFR-021
- Surface: Desktop: all MVP screens
- Deliverable: Accessible navigation and consistent focus-managed confirmation/error feedback.
- Gate: Standard owner review and required checks.

Acceptance:

- Nested overlays route Escape to the topmost and restore the correct focus.
- All controls have names, visible focus and keyboard activation at supported window sizes.
- Destructive actions use app dialogs; transient failures remain visible without blocking browser dialogs.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Reconcile all MVP shared component styles and reference-derived screens, including contrast, compact/roomier density, overflow and theme propagation; retain JWD-131 focus regressions.
- Verify every RA-020 through RA-026 correction (JWD-132..138) through its real native surface, including sustained modal typing, note guards, date/zone handoff, keyboard drawer, contrast and the compact floating window; retain historical DONE evidence unchanged.

Verification:

- Walk keyboard-only setup/issues/logging/timer/summary/settings with a screen reader spot check.
- Capture focus, resize, high-DPI and reduced-motion findings.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.
- Execute the UI regression matrix in TEST_STRATEGY.md with synthetic fixtures in the exact-candidate Windows artifact. Record logical client bounds, theme, scale and actual floating-window captures; any unresolved acceptance failure stays visible.

### JWD-046 - Walk through personal tools and account lifecycle

- Release / kind: MVP / test
- Dependencies: JWD-045, JWD-070, JWD-071, JWD-072, JWD-150, JWD-167
- Requirements: FR-017, FR-018, FR-019, FR-020, NFR-006, NFR-007, FR-031, FR-032, FR-033, NFR-012, NFR-021
- Surface: Desktop: personal tools and account lifecycle
- Deliverable: Phase 5 evidence for S7 and S8 with local files and restarted application state.
- Gate: Owner accepts the complete reference workflow before release preparation.

Acceptance:

- Use notes exchange, templates, recents, palette and preferences through the real UI.
- Verify disconnect versus erase and late-request boundaries.
- Update product instructions and evidence from actual behavior.
- Walk the relevant DIAGRAM_PLAN.md scenarios through this real phase surface; reconcile source/SVG/catalog with observed behavior and record diagram evidence/status without claiming untested views verified.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Walk note Save/Discard/Cancel and failed-save preservation, compact template management, current-date/preference restart behavior and the compact floating timer; record remaining defects without rewriting completed tasks.

Verification:

- Walk S7/S8 in the built Windows app.
- Run full quality gate and sanitized file checks.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

## 7 - Public Windows release readiness

### JWD-073 - Clarify authentication applicability for the standalone desktop release

- Release / kind: MVP / spike
- Dependencies: None
- Requirements: FR-001, NFR-010, NFR-011
- Surface: Public Jira connector feasibility evidence
- Deliverable: Dated primary-source assessment of API-token guidance for an independently distributed desktop client using device-local credentials and direct Jira HTTPS.
- Gate: Before public Jira distribution, owner reviews the applicability evidence and resolves remaining release risk. A provider prohibition requires a new owner decision; it cannot be silently waived or replaced with OAuth.

Acceptance:

- Distinguish Marketplace listing requirements, broader REST authentication guidance, and unconfirmed applicability to this exact local desktop model; do not declare either vendor approval or a proven prohibition without evidence.
- Document direct tenant/scoped-token endpoint modes, identity verification, expiry and reconnect behavior without real credentials.
- Keep API-token authentication as the MVP plan; unresolved applicability is a public-release decision, not a claim that Rust/Tauri or local development is blocked.
- Record supported, unsupported or unresolved evidence and the owner release disposition. Do not introduce OAuth, a hosted helper, Marketplace registration or provider contact without authorization.

Verification:

- Review current primary Atlassian documentation and seek provider clarification through owner-authorized channels if needed.
- Use synthetic transport fixtures for URL/auth contracts; live sandbox verification remains separately authorized.

### JWD-047 - Review dependency licenses and desktop trust boundaries

- Release / kind: MVP / security
- Dependencies: JWD-046, JWD-101, JWD-110, JWD-118, JWD-119, JWD-120, JWD-121, JWD-124, JWD-150
- Requirements: NFR-003, NFR-007, FR-028, NFR-010, NFR-011, NFR-012, NFR-013
- Surface: Windows release candidate: permission and dependency audit
- Deliverable: Locked dependency/license inventory, vulnerability findings and negative capability/CSP tests.
- Gate: Owner approval is required for license choice and any unresolved high-impact security exception.

Acceptance:

- Inventory direct/transitive dependencies and bundled font notices using actual lockfiles.
- Production build has no developer secret/mock IPC commands, remote executable code or broad OS access.
- Owner resolves product license and any dependency/security exceptions before distribution.
- Consolidate continuous source/secret/dependency findings, JWD-116 mitigations, real security-abuse corpus coverage and expiring exceptions; resolve unacceptable release risk without treating a clean scanner as a security guarantee.

Verification:

- Run available Rust/Bun dependency audit tools with exact versions recorded.
- Attempt unauthorized IPC/navigation/file/network actions on the release candidate.

### JWD-048 - Rehearse local database upgrade and recovery

- Release / kind: MVP / test
- Dependencies: JWD-046, JWD-072, JWD-108, JWD-150
- Requirements: NFR-008, FR-031, FR-032, FR-033, NFR-012
- Surface: Desktop: startup recovery and backup/restore procedure
- Deliverable: Verified backup/restore, failed-upgrade recovery and downgrade compatibility policy.
- Gate: Standard owner review and required checks.

Acceptance:

- Upgrade a prior synthetic schema without losing the profile, local drafts, remote receipts, pending operations, notes, templates or timer.
- Rehearse wrong-password/corrupt/newer-schema backup rejection and interrupted restore without changing the live workspace.
- Restore on a clean Windows profile, reconnect accounts separately, and preflight restored work without automatic publication.
- Restore a backup containing a draft that was published after the snapshot; reconciliation and fresh per-entry confirmation must prevent silent replay.

Verification:

- Run migration fault-injection tests and manually restore a synthetic backup through the documented entry point.
- Verify old executable behavior against newer schema is a safe refusal when unsupported.

### JWD-112 - Reconcile implemented Windows diagrams before the release candidate

- Release / kind: MVP / docs
- Dependencies: JWD-046, JWD-047, JWD-048, JWD-111, JWD-150
- Requirements: NFR-016, NFR-007, NFR-008, NFR-011
- Surface: Documentation: docs/diagrams/README.md -> Reconcile implemented Windows diagrams before the release candidate
- Deliverable: An evidence-backed Windows diagram/catalog consistency review, DDL/command/component/deployment mapping and open release-only delta list before JWD-049.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Compare diagrams with implemented migration schema, commands/capabilities, service/port wiring, generations, mutation outcomes and timer/read/backup behavior using real phase evidence, not source rendering alone.
- Verify no permanent full published history, automatic unknown retry, unapproved blanket publication or secret/temporary-history backup path was introduced; unresolved mismatches block acceptance.
- Inspect actual native build/artifact flow while keeping future installer/signing/publication labelled pending; JWD-049/JWD-050 update actual installer outcomes and JWD-051 verifies final freshness.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-123 - Define vulnerability disclosure and supported-version policy

- Release / kind: MVP / docs
- Dependencies: JWD-115, JWD-124
- Requirements: NFR-020, NFR-011
- Surface: Documentation: SECURITY.md -> reporting and supported-version guidance
- Deliverable: SECURITY.md and docs/SUPPORT_POLICY.md with an owner-approved private reporting route, supported-version/update/end-of-support policy and safe report guidance.
- Gate: Owner supplies/approves public contact details and support commitments before candidate readiness; no public posting or third-party contact is implied.

Acceptance:

- Use only owner-approved contact/reporting details; verify route availability without unsolicited messages or invented email addresses.
- State supported versions/platform/dependency assumptions, security update expectations and end-of-support handling consistent with manual downloads and the owner-approved response targets.
- Explain safe reporting content and how reports reach the triage owner; never request tokens, private Jira exports or backup passwords in public issues.
- Review a synthetic reporter/affected-user walkthrough and distinguish policy readiness from an actual response or public publication.

Verification:

- Open SECURITY.md and support policy from the repository/documentation entry points and exercise reporter/unsupported-version scenarios.
- Verify approved reporting-route availability read-only; record review of ownership, targets and maintenance trigger without sending external messages.
- Run bun run check and the brownfield checker; record owner-approved open policy decisions.

### JWD-049 - Prepare and install a Windows NSIS candidate

- Release / kind: MVP / release
- Dependencies: JWD-047, JWD-048, JWD-073, JWD-112, JWD-123, JWD-124, JWD-150
- Requirements: NFR-002, NFR-007, NFR-011, NFR-021
- Surface: Windows: NSIS installer and installed application
- Deliverable: Product icon/identifier, NSIS configuration and clean-machine install/upgrade/uninstall evidence.
- Gate: Owner accepts the API-token distribution evidence from JWD-073, product license, final identifiers and installer/signing plan before a public candidate. No hosted auth service or OAuth may be silently added.

Acceptance:

- Bundling is explicitly enabled only after readiness and packaging review.
- A clean Windows machine launches the installed app and handles WebView2 prerequisites.
- Signing/public update channels remain gated; uninstall data behavior is explicit.
- Update the packaging command/configuration deliberately to produce NSIS; the starter desktop:build --no-bundle command alone cannot produce installer evidence.
- Update deployment/delivery and related diagram status from actual installer/release evidence; preserve pending labels for unverified signing/publication and check final documentation freshness.
- Exercise actual artifact integrity/authenticity under the owner-selected signing/distribution policy and protect signing access; a colocated plain hash alone does not authenticate a download. JWD-122 binds final component/provenance evidence after the actual candidate exists.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- bun run desktop:build
- Install/upgrade/uninstall the NSIS artifact on a clean Windows test system and inspect retained data.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-122 - Generate release component inventory and provenance

- Release / kind: MVP / release
- Dependencies: JWD-049, JWD-120, JWD-150
- Requirements: NFR-019, NFR-007, NFR-011
- Surface: Release candidate: component/provenance manifest and artifact verification command
- Deliverable: Validated machine-readable SBOM, source/build/lock/toolchain/workflow provenance and retained release evidence bound to exact candidate binary/installer hashes.
- Gate: Exact candidate evidence is required before JWD-050/public distribution; signing, paid services or publication require their existing explicit owner decisions.

Acceptance:

- Generate the component inventory from the actual built native/frontend/bundled graph, document supplied OS/runtime exclusions and validate the selected maintained format/tool output.
- Bind evidence to the exact commit, locks, build/toolchain/workflow and artifact hashes; retain a reviewed manifest and verification instructions without secrets/private data.
- Regenerate after signing/rebuild changes artifact bytes; verify authenticity under the owner-selected trust/signing decision separately from plain hash equality.
- Exercise mismatched/tampered evidence rejection and successful verification for the real local candidate; do not claim bit-for-bit reproducibility without a proven rebuild.

Verification:

- Generate/validate SBOM and provenance for the actual JWD-049 artifact; compare component coverage and artifact hashes.
- Run release verification on the candidate and isolated modified/mismatched artifact/manifest cases; inspect retained evidence contents.
- Run relevant build/release checks and the brownfield checker; record actual signing/trust status and remaining publication authorization.

### JWD-125 - Rehearse incident response and emergency patch delivery

- Release / kind: MVP / test
- Dependencies: JWD-122, JWD-123, JWD-124, JWD-150
- Requirements: NFR-020, NFR-019, NFR-008
- Surface: Local Windows candidate and incident-response tabletop: synthetic emergency patch scenario
- Deliverable: docs/INCIDENT_RESPONSE.md and recorded local tabletop/patch rehearsal using synthetic exposure/compromised-release scenarios and the manual-download model.
- Gate: Rehearsal and unacceptable gaps must be dispositioned before JWD-050; real publication, contacts, credential actions and remote changes require separate authorization.

Acceptance:

- Define incident ownership, assessment/containment, evidence handling, recovery decisions and review; walk a synthetic credential exposure or compromised release without disclosing secrets.
- Produce/verify a local replacement candidate/evidence and rehearse safe manual upgrade or compatible recovery; retain unknown Jira outcomes and never auto-send restored drafts.
- Draft affected-user/advisory/download-withdrawal guidance and exercise authorization boundaries; no real messages, vendor contact, credential revocation or public artifact change is sent/performed.
- Record observed gaps, response improvements and links to triage/support/release evidence; routine later incidents remain separately tracked maintenance work, not a one-time completion claim.

Verification:

- Run the documented tabletop with synthetic incident facts, record decisions/times/observed gaps and exercise safe evidence handling.
- Rehearse local replacement artifact verification and compatible manual upgrade/recovery with the real candidate and synthetic workspace.
- Run relevant native/release/regression checks and the brownfield checker; record remaining owner-only live actions and follow-ups.

### JWD-050 - Run release acceptance against synthetic and sandbox Jira

- Release / kind: MVP / test
- Dependencies: JWD-049, JWD-122, JWD-125, JWD-150
- Requirements: NFR-004, NFR-005, NFR-006, NFR-007, FR-021, FR-022, FR-023, FR-024, FR-025, FR-026, FR-027, FR-029, FR-030, FR-031, FR-032, FR-033, FR-034, FR-035, NFR-010, NFR-011, NFR-012, NFR-013, FR-037, FR-038, FR-039, FR-040, FR-041, FR-042, FR-043, FR-044, FR-045, NFR-014, NFR-015, NFR-021
- Surface: Windows release candidate and authorized Jira sandbox
- Deliverable: Scenario-complete native acceptance and separately authorized live Jira compatibility evidence.
- Gate: Unverified live compatibility cannot be declared PASS or silently waived.

Acceptance:

- Exercise S0-S11 on the native artifact, including per-entry confirmations, memory-only history, local-only CSV, receipt cleanup, Needs checking, Never/daily/three-backup settings, and Quit choices.
- Live writes use an owner-selected disposable Jira sandbox only with explicit test authorization; any exception needs a release decision.
- No test-only webview automation backend ships in production; record actual resource measurements and disposition of unmet performance targets.
- Update deployment/delivery and related diagram status from actual installer/release evidence; preserve pending labels for unverified signing/publication and check final documentation freshness.
- Require exact final component/provenance/integrity evidence, security-test/finding disposition, no expired blocking exceptions and ready disclosure/support/incident procedures. Re-sign/rebuild changes require renewed artifact-bound verification.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.
- Repeat JWD-132..138 interaction/contrast/compact-window regressions on the release candidate; JWD-045/046 historical evidence is not a substitute for final-artifact acceptance.

Verification:

- Execute the native E2E suite and manual high-DPI/keyboard/sleep scenarios.
- Run the owner-approved sandbox script and record redacted IDs/outcomes; otherwise mark live compatibility NOT RUN.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-051 - Walk through final release readiness and hand off

- Release / kind: MVP / release
- Dependencies: JWD-050, JWD-122, JWD-123, JWD-124, JWD-125, JWD-150
- Requirements: NFR-007, NFR-008, NFR-011, NFR-021
- Surface: Windows: installed release candidate and release checklist
- Deliverable: A release-readiness report, recovery instructions and owner-reviewed exact artifact hashes.
- Gate: Owner controls release approval and distribution; this task alone does not authorize publishing.

Acceptance:

- All MVP requirements have actual user-entry-point acceptance evidence.
- Install/recovery/erase/export docs match the executable and no fake completion remains.
- Remote publishing/updater/signing are performed only under separate explicit authorization.
- Update deployment/delivery and related diagram status from actual installer/release evidence; preserve pending labels for unverified signing/publication and check final documentation freshness.
- Require exact final component/provenance/integrity evidence, security-test/finding disposition, no expired blocking exceptions and ready disclosure/support/incident procedures. Re-sign/rebuild changes require renewed artifact-bound verification.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Walk the complete installed-app journey from an empty profile.
- Run all configured quality checks, verify archive contents and record artifact checksums.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

## 8 - Optional desktop and authentication expansion

### JWD-052 - Gate any optional automatic publication proposal

- Release / kind: LATER / spike
- Dependencies: JWD-051, JWD-150
- Requirements: LFR-008, NFR-005
- Surface: Desktop: explicitly labelled offline prototype
- Deliverable: A separately owner-approved assessment of automatic publication/scheduling beyond the MVP manual draft workflow.
- Gate: Owner approval of write semantics before implementation.

Acceptance:

- MVP local drafts and offline editing already work and are not deferred by this task.
- Automatic publishing is disabled unless separately approved; never automatically replay an ambiguous mutation.
- Document provider constraints and a stop/go decision using synthetic data before proposing implementation.

Verification:

- Exercise disconnected/committed-then-disconnected recovery scenarios.
- Record owner decision and acceptance or defer implementation.

### JWD-053 - Add a separately reviewed browser-based Jira sign-in mode

- Release / kind: LATER / feature
- Dependencies: JWD-051, JWD-150
- Requirements: LFR-002, NFR-021
- Surface: Desktop: Setup > approved authentication mode
- Deliverable: A separate authentication adapter with provider registration, host policy and expiry/reconnection UX.
- Gate: Owner approves provider registration and any required hosted authentication boundary before implementation; local-only data remains the default.

Acceptance:

- Provider requirements and credential lifecycle are verified with current official documentation.
- Redirect/token/scoped gateway behavior does not broaden arbitrary destination access.
- Existing supported token mode remains functional.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise the selected flow in an explicitly authorized provider sandbox.
- Run auth expiry/cancellation/account isolation tests.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-054 - Import selected browser-data exports

- Release / kind: LATER / feature
- Dependencies: JWD-051, JWD-150
- Requirements: LFR-003, NFR-021
- Surface: Desktop: Settings > Import reference-app export
- Deliverable: A bounded preview/import flow for documented user-selected local-tool exports.
- Gate: Standard owner review and required checks.

Acceptance:

- No browser profile, stored token or unrelated filesystem data is read.
- Preview reports conflicts and imported account scope before confirmation.
- Cancellation/import failure leaves the local database unchanged.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise synthetic export files through native import and preview.
- Test malformed/oversized/cross-account inputs and rollback.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-055 - Verify macOS and Linux platform adapters and packages

- Release / kind: LATER / release
- Dependencies: JWD-051, JWD-150
- Requirements: LFR-004, NFR-002, NFR-021
- Surface: macOS/Linux: installed application
- Deliverable: Platform credential/file/window adapters and independently verified packages.
- Gate: Owner selects actual supported platforms and authorizes signing/notarization/publication separately.

Acceptance:

- The existing Rust core is reused and OS behavior is isolated to adapters.
- Native timer, credential, export, accessibility and update/recovery behavior are verified per target OS.
- Unsigned/unnotarized artifacts and unsupported environments are disclosed.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Run OS-specific builds and real installed-app acceptance scenarios.
- Record each platform/architecture result independently.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-056 - Add optional global shortcuts and launch-at-login

- Release / kind: LATER / feature
- Dependencies: JWD-051, JWD-150
- Requirements: LFR-009, NFR-021
- Surface: Desktop: Settings > Desktop integration and tray
- Deliverable: Explicit desktop convenience settings behind OS adapters.
- Gate: Standard owner review and required checks.

Acceptance:

- MVP tray close/quit behavior already exists through JWD-074 and is retained.
- No startup registration or global shortcut is enabled without explicit user choice.
- Disabling/uninstalling removes only owned registrations.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise opt-in/disable/conflict/uninstall paths on Windows.
- Verify main/floating/tray timer state convergence.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-057 - Walk through the owner-selected expansion scope

- Release / kind: LATER / test
- Dependencies: JWD-052, JWD-053, JWD-054, JWD-055, JWD-056, JWD-150
- Requirements: LFR-008, LFR-002, LFR-003, LFR-004, LFR-009, NFR-021
- Surface: Installed application: owner-selected expansion scenarios
- Deliverable: Scenario evidence only for explicitly selected and accepted optional features.
- Gate: Optional scope requires explicit owner selection/replanning; do not execute phase 7 by default.

Acceptance:

- Owner replans dependencies before this task if only a subset of optional work is selected.
- Each enabled feature is used through its actual entry point on its supported platform.
- Deferred work remains honestly deferred and never acquires fabricated completion.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Run the agreed optional scenarios and platform gates.
- Update requirements, compatibility matrix and release notes together.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

## 9 - Android application (later)

### JWD-113 - Design Android deployment and platform interaction differences

- Release / kind: LATER / docs
- Dependencies: JWD-051, JWD-110, JWD-150
- Requirements: LFR-006, NFR-009
- Surface: Documentation: docs/diagrams/README.md -> Design Android deployment and platform interaction differences
- Deliverable: Later android-design.md: Android deployment and platform-specific lifecycle/secure-store/unlock/file/provider/backup interaction diagrams before JWD-075.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Reuse portable core/provider/domain identities while explicitly replacing Windows adapters; show platform lifecycle/timer recovery, secure storage, local verification and native file/backup boundaries.
- Treat device/API/background/distribution assumptions as unresolved until the Android spike; no desktop tray, unlimited background execution or unverified package behavior.
- Trace LFR-006 to JWD-075 through JWD-080 and record owner-selected Android scope; do not make Windows release depend on this task.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-075 - Prove the Android target and native adapter boundaries

- Release / kind: LATER / spike
- Dependencies: JWD-051, JWD-059, JWD-072, JWD-113, JWD-150
- Requirements: LFR-006, NFR-009
- Surface: Android: native diagnostic launch
- Deliverable: A real Android diagnostic artifact, shared-core build and platform capability inventory.
- Gate: Owner accepts target feasibility and the mobile interaction plan before mobile product work.

Acceptance:

- Build and launch on a real/emulated Android target with genuine Rust IPC.
- Record secure-storage, files, lifecycle, notifications and dependency support; label missing capabilities honestly.
- Agree mobile equivalents for desktop tray/floating controls before expanding product screens.

Verification:

- Run target-specific toolchain/build checks; use macOS/Xcode for iOS.
- Exercise native diagnostics and record exact target/device evidence.

### JWD-076 - Open the local workspace and save work on Android

- Release / kind: LATER / feature
- Dependencies: JWD-075, JWD-150
- Requirements: LFR-006, FR-021, FR-023, FR-024, NFR-009, NFR-021
- Surface: Android: workspace -> Quick entry -> local save
- Deliverable: Android profile/storage/credential adapters and a touch-first local-entry vertical slice.
- Gate: Standard owner review and required checks.

Acceptance:

- Create and reopen a device-local profile with zero providers.
- Create local projects/tasks and unassigned drafts offline through the shared Rust use cases.
- Verify OS storage, interruption recovery, touch navigation and screen-reader labels.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise first launch, local save and restart on Android.
- Run shared domain tests and platform storage/lock checks.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-077 - Adapt timer lifecycle and controls for Android

- Release / kind: LATER / feature
- Dependencies: JWD-076, JWD-019, JWD-150
- Requirements: LFR-006, FR-011, FR-012, NFR-009, NFR-021
- Surface: Android: Timer and lifecycle recovery
- Deliverable: Mobile timer controls and lifecycle recovery using the shared persistent session model.
- Gate: Standard owner review and required checks.

Acceptance:

- Start/pause/review/save local time without assuming continuous webview/background execution.
- Handle OS suspension, process termination and clock discontinuities without duplicate sessions or lost pause state.
- Use platform-appropriate notifications/controls and permissions; do not promise desktop floating-window/tray behavior.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise background/foreground, lock, OS termination and restart on Android.
- Verify no publication occurs from timer recovery.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-078 - Connect providers and publish reviewed work on Android

- Release / kind: LATER / feature
- Dependencies: JWD-077, JWD-065, JWD-068, JWD-150
- Requirements: LFR-006, FR-025, FR-026, FR-027, FR-030, FR-037, FR-038, FR-039, FR-040, FR-041, NFR-021
- Surface: Android: Connections -> Work -> Pending changes
- Deliverable: Mobile connection, issue lookup and pending-change/conflict review through existing Rust provider contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Connect multiple verified accounts with the authentication modes approved for this release.
- Review and publish selected work; editing/importing never silently sends mutations.
- Resolve conflicts and unknown outcomes with the same service semantics and separate per-device local state.
- Preserve per-entry confirmations, confirmed-payload cleanup/minimal receipts, Needs checking recovery and on-demand memory-only history with labelled offline local-only reporting.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Walk connect/find/save/publish/conflict using a synthetic provider on Android.
- Run provider/IPC isolation and revision tests.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-079 - Exchange encrypted backups and files on Android

- Release / kind: LATER / feature
- Dependencies: JWD-078, JWD-072, JWD-150
- Requirements: LFR-006, FR-031, FR-032, FR-033, NFR-021
- Surface: Android: Settings -> Backups; Notes / CSV export
- Deliverable: Mobile document-picker/secure-storage integration for established backup, restore, notes and CSV contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Export/restore portable encrypted data using the same supported schema and backup password.
- Reconnect accounts after restore and retain zero automatic mutation behavior.
- Handle platform file permissions, cancellation and interrupted output without data loss.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exchange a synthetic password-protected backup between Windows and Android.
- Test wrong passwords, permissions and cancellation through native file selection.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-080 - Walk through Android feature parity and release readiness

- Release / kind: LATER / release
- Dependencies: JWD-079, JWD-046, JWD-050, JWD-150
- Requirements: LFR-006, NFR-007, NFR-009, NFR-011, NFR-021
- Surface: Android: installed candidate scenario walkthrough
- Deliverable: Observed mobile parity matrix and a reviewed Android release candidate with remaining platform differences disclosed.
- Gate: Owner reviews target-specific parity, distribution and recovery evidence before publication.

Acceptance:

- Exercise every applicable reference and local-first scenario, including Summary, templates, notes, shortcuts equivalents and accessibility.
- Resolve missing mobile surfaces before acceptance; shared unit tests alone are insufficient.
- Review platform distribution/signing/provider requirements and local-data behavior; publishing needs separate owner authorization.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Use a clean Android install for the full scenario walkthrough and upgrade/restore rehearsal.
- Record artifact hashes, target versions and actual PASS/FAIL/NOT RUN.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

## 10 - iOS application (later)

### JWD-114 - Design iOS deployment and platform interaction differences

- Release / kind: LATER / docs
- Dependencies: JWD-051, JWD-110, JWD-150
- Requirements: LFR-007, NFR-009
- Surface: Documentation: docs/diagrams/README.md -> Design iOS deployment and platform interaction differences
- Deliverable: Later ios-design.md: iOS deployment and platform-specific lifecycle/secure-store/unlock/file/provider/backup interaction diagrams before JWD-081.
- Gate: Owner reviews the exact diagram candidate and semantic consistency before dependent work; a rendered diagram is not product acceptance.

Acceptance:

- Reuse portable core/provider/domain identities while replacing Windows adapters; show suspension/termination, timer recovery, secure storage, verification and user-selected files/backup paths.
- Keep background execution, entitlements, target devices and distribution evidence open until the iOS spike; no assumed tray or unverified App Store capability.
- Trace LFR-007 to JWD-081 through JWD-086 and record owner-selected iOS scope; no Windows prerequisite on this task.

Verification:

- Render all task-owned sources locally with the versioned JWD-093 workflow; record actual command/results and visually inspect SVG output.
- Open the documentation index and exercise the listed synthetic scenarios against requirements, contracts, consumer tasks and connected diagrams.
- Run bun run check and python tools/check_repository.py . --brownfield; record the engineering learning record and diagram coverage/limitations.

### JWD-081 - Prove the iOS target and native adapter boundaries

- Release / kind: LATER / spike
- Dependencies: JWD-051, JWD-059, JWD-072, JWD-114, JWD-150
- Requirements: LFR-007, NFR-009
- Surface: iOS: native diagnostic launch
- Deliverable: A real iOS diagnostic artifact, shared-core build and platform capability inventory.
- Gate: Owner accepts target feasibility and the mobile interaction plan before mobile product work.

Acceptance:

- Build and launch on a real/emulated iOS target with genuine Rust IPC.
- Record secure-storage, files, lifecycle, notifications and dependency support; label missing capabilities honestly.
- Agree mobile equivalents for desktop tray/floating controls before expanding product screens.

Verification:

- Run target-specific toolchain/build checks; use macOS/Xcode for iOS.
- Exercise native diagnostics and record exact target/device evidence.

### JWD-082 - Open the local workspace and save work on iOS

- Release / kind: LATER / feature
- Dependencies: JWD-081, JWD-150
- Requirements: LFR-007, FR-021, FR-023, FR-024, NFR-009, NFR-021
- Surface: iOS: workspace -> Quick entry -> local save
- Deliverable: iOS profile/storage/credential adapters and a touch-first local-entry vertical slice.
- Gate: Standard owner review and required checks.

Acceptance:

- Create and reopen a device-local profile with zero providers.
- Create local projects/tasks and unassigned drafts offline through the shared Rust use cases.
- Verify OS storage, interruption recovery, touch navigation and screen-reader labels.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise first launch, local save and restart on iOS.
- Run shared domain tests and platform storage/lock checks.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-083 - Adapt timer lifecycle and controls for iOS

- Release / kind: LATER / feature
- Dependencies: JWD-082, JWD-019, JWD-150
- Requirements: LFR-007, FR-011, FR-012, NFR-009, NFR-021
- Surface: iOS: Timer and lifecycle recovery
- Deliverable: Mobile timer controls and lifecycle recovery using the shared persistent session model.
- Gate: Standard owner review and required checks.

Acceptance:

- Start/pause/review/save local time without assuming continuous webview/background execution.
- Handle OS suspension, process termination and clock discontinuities without duplicate sessions or lost pause state.
- Use platform-appropriate notifications/controls and permissions; do not promise desktop floating-window/tray behavior.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exercise background/foreground, lock, OS termination and restart on iOS.
- Verify no publication occurs from timer recovery.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-084 - Connect providers and publish reviewed work on iOS

- Release / kind: LATER / feature
- Dependencies: JWD-083, JWD-065, JWD-068, JWD-150
- Requirements: LFR-007, FR-025, FR-026, FR-027, FR-030, FR-037, FR-038, FR-039, FR-040, FR-041, NFR-021
- Surface: iOS: Connections -> Work -> Pending changes
- Deliverable: Mobile connection, issue lookup and pending-change/conflict review through existing Rust provider contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Connect multiple verified accounts with the authentication modes approved for this release.
- Review and publish selected work; editing/importing never silently sends mutations.
- Resolve conflicts and unknown outcomes with the same service semantics and separate per-device local state.
- Preserve per-entry confirmations, confirmed-payload cleanup/minimal receipts, Needs checking recovery and on-demand memory-only history with labelled offline local-only reporting.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Walk connect/find/save/publish/conflict using a synthetic provider on iOS.
- Run provider/IPC isolation and revision tests.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-085 - Exchange encrypted backups and files on iOS

- Release / kind: LATER / feature
- Dependencies: JWD-084, JWD-072, JWD-150
- Requirements: LFR-007, FR-031, FR-032, FR-033, NFR-021
- Surface: iOS: Settings -> Backups; Notes / CSV export
- Deliverable: Mobile document-picker/secure-storage integration for established backup, restore, notes and CSV contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Export/restore portable encrypted data using the same supported schema and backup password.
- Reconnect accounts after restore and retain zero automatic mutation behavior.
- Handle platform file permissions, cancellation and interrupted output without data loss.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Exchange a synthetic password-protected backup between Windows and iOS.
- Test wrong passwords, permissions and cancellation through native file selection.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.

### JWD-086 - Walk through iOS feature parity and release readiness

- Release / kind: LATER / release
- Dependencies: JWD-085, JWD-046, JWD-050, JWD-150
- Requirements: LFR-007, NFR-007, NFR-009, NFR-011, NFR-021
- Surface: iOS: installed candidate scenario walkthrough
- Deliverable: Observed mobile parity matrix and a reviewed iOS release candidate with remaining platform differences disclosed.
- Gate: Owner reviews target-specific parity, distribution and recovery evidence before publication.

Acceptance:

- Exercise every applicable reference and local-first scenario, including Summary, templates, notes, shortcuts equivalents and accessibility.
- Resolve missing mobile surfaces before acceptance; shared unit tests alone are insufficient.
- Review platform distribution/signing/provider requirements and local-data behavior; publishing needs separate owner authorization.
- Apply docs/STYLE_GUIDE.md and DESIGN.md screen mappings using shared reference-aligned tokens/components in both themes; adapt new/local-first content without changing Rust authority or approved safety behavior.

Verification:

- Use a clean iOS install for the full scenario walkthrough and upgrade/restore rehearsal.
- Record artifact hashes, target versions and actual PASS/FAIL/NOT RUN.
- Extend JWD-131 synthetic visual/component comparisons for this surface and relevant loading/empty/error/focus states; record intended adaptations and actual native evidence. Mobile requires its real target and touch/accessibility checks.
