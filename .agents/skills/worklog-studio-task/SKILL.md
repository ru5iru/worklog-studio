---
name: worklog-studio-task
description: Execute exactly one Worklog Studio roadmap task with focused implementation, testing, engineering learning documentation, Conventional Commits and a review-ready handoff.
---

# Execute one task

Paths relative to repo root. Read AGENTS.md and relevant docs. This skill applies to implementation, research, testing and docs tasks.

1. Inspect Git status/history, the accepted integration branch (main by default), docs/TASKS.json, matching roadmap, predecessor evidence and relevant contracts. Choose first eligible TODO or resume active task; verify prerequisites accepted and no unrelated conflicting changes. Stop on blocker. State objective, scope, risks and checks. Create task/<id>-<slug> branch; copy docs/templates/TASK_RECORD.md to docs/evidence/<ID>.md; set IN_PROGRESS.
2. Implement smallest coherent solution. Use project conventions, tests, synthetic fixtures and security boundaries. Record significant decisions in ADR; request owner approval when necessary. Avoid unrelated work and unnecessary patterns/dependencies.
3. Run acceptance checks and configured quality commands: bun run check; python tools/check_repository.py . --brownfield; cargo fmt --all -- --check; cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked -- -D warnings; bun run desktop:build. Native checks are mandatory for native acceptance; missing Rust/MSVC/Cargo.lock means NOT RUN/BLOCKED on that host, never PASS. Under owner-approved ADR-0011, Windows CI runs the native checks and this standard-user client exercises the verified exact-commit native artifact. Require both exact-candidate CI workflows and actual local native evidence per docs/NATIVE_READINESS.md; a browser preview is insufficient. JWD-001 owns native readiness. Then use the result through the task's real entry point (its `surface` in docs/TASKS.json) and record the input and the output you actually observed; for an `internal` task say so and name the `wiredBy` task. Review actual diff. Investigate failures within task scope, record attempts/fixes. Never fabricate or skip required checks silently.
4. Complete task record under docs/evidence/ with file/symbol references, applied practices and why, alternatives and consequences, patterns or justified absence, risks/failures/security mitigations, exact observed test results, lessons, follow-ups and handoff. List stand-ins you introduced and the task that removes each, and update every design document, README and AGENTS.md line your change made inaccurate (or write None with the reason). Set Local acceptance: PASS only if all criteria pass; do not record integration approval in the record, the pull request and merge are the evidence. Mark DONE for local candidate, BLOCKED/IN_PROGRESS otherwise. Run plan/evidence checker.
5. Stage explicit task files, review staged diff, create Conventional Commit with Task: <ID> if authorized. Follow docs/GIT_WORKFLOW.md for owner review and CI/local integration. Never auto-merge or fabricate review. Return task, local outcome, integration status, branch/commit, changed files, evidence link, tests, risks and next eligible task conditional on acceptance. Stop.

## Batches
One task per invocation, unless the owner approves a batch of consecutive tasks from one phase. Then run steps 1-5 for each task in order, each with its own record, commit and checks, and stop at the first failure, blocker or gate.

## If this is an adopted project
Use the agreed existing integration branch, tracker and documented checker command (including --brownfield if the canonical adopted contract is used). Preserve historical IDs and evidence; SUPERSEDED is never eligible or a satisfied prerequisite. Compare checks against the recorded baseline; report pre-existing failures separately and do not bypass acceptance.

## Worklog Studio boundaries

All authoritative validation, provider networking, mutation decisions, timer state, date ranges, aggregation, persistence and export content run in Rust. The planned React + TypeScript webview may format prepared values, collect input and invoke narrow commands; JWD-087 owns the actual conversion. Never add direct frontend HTTP, localStorage credentials, raw SQL, arbitrary filesystem or shell commands. Use the reference specification, not the old repository as a runtime dependency. Product work is gated by native readiness JWD-001/JWD-005. The offline milestone JWD-090 precedes Jira tasks. JWD-073 is a public-release applicability check, not a product-development dependency. Rust dependency checks cannot be substituted with a passing browser preview. JWD-115 defines docs/SECURITY_REQUIREMENTS.md; read it with docs/SSDLC_PLAN.md for security criteria and lifecycle gates, and select the next task from accepted canonical state. Read docs/DIAGRAM_PLAN.md; JWD-111 accepts the target diagram baseline before product modeling, while JWD-001 native feasibility has no diagram prerequisite.

## Git identity

Use the owner's existing configured Git author/committer identity; never override it with an agent or placeholder identity. If missing, ask instead of inventing one.


## Local workspace and publication rules

Read docs/REQUIREMENTS_BRIEF.md, DATA_MODEL.md, PROVIDER_API.md, BACKUP_RECOVERY.md and REFERENCE_PARITY.md. Use the active critique decisions, not the superseded permanent imported ledger.

- Save/stage/read/reconcile/restore never publishes. Successful local timer save resolves the session.
- Every entry and retry needs its own exact confirmation, even in bulk. Approve both split result entries before either request; no automatic write retries.
- Atomically claim the operation and, after confirmation, save minimal receipt/associations while deleting completed full worklog/pending/journal payloads. Preserve only necessary unresolved content.
- Keep possible unconfirmed commits as Needs checking through crash/drop/timeout/cancellation. Guided recovery uses supported identity evidence; no fuzzy automatic match or replay.
- Read existing history on demand in bounded session memory; no durable historical import, automatic backup of fetched history or periodic polling. Reports deduplicate active overlays and label unavailable coverage/local-only exports explicitly.
- Enforce one native instance before storage/publication. Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel.
- Default encrypted backups Daily and three successful automatic copies; expose frequency/retention including Never. Manual export stays available. Restore holds provider-bound drafts for reconciliation.
- Keep token mode initially; JWD-073 independently assesses standalone desktop applicability before public release without invented approval/prohibition or silent OAuth/helper substitution.
- Android/iOS remain later. Use portable core/OS adapters and real native evidence.
- Historical IDs/text/evidence stay intact. FR-036 is retired. New task IDs exceed JWD-131; file/dependency order is authoritative.

Validate with python tools/check_repository.py . --brownfield. For a planning-only revision, compare against its actual pre-change tracker with --previous-plan; the original-name snapshot also requires --allow-project-rename. Do not use planning-only history comparison during task execution, where status advancement is legitimate. No roadmap task was completed by the historical planning revisions.

## Diagram contract

Read docs/DIAGRAM_PLAN.md and relevant diagram groups before dependent work. Keep proposed/reviewed/implementation-verified views distinct. Update affected editable sources, SVG, catalog and requirement/consumer mappings in the same task, recording them under Documents affected. JWD-093 owns local authoring/render checks, JWD-111 baseline consistency and JWD-112 pre-candidate reconciliation; real phase/installer walkthroughs update observed evidence. Later Android/iOS diagram work is JWD-113/JWD-114. Native/feature checks remain required for native/feature acceptance, not invented for a documentation-only task.

## SSDLC contract

Follow docs/SSDLC_PLAN.md and the applicable JWD-115 through JWD-125 controls. Maintain security requirement/threat/mitigation/test traceability in affected changes. Extend the real JWD-121 corpus as native/provider/file/restore features appear; no test claims absent behavior. Dependency/source/secret checks and release evidence use exact compatible tools/artifacts, reviewed findings and valid expiring exceptions. JWD-047/049/050/051 retain their real review/install/acceptance surfaces. Initial setup does not finish ongoing disclosure, advisory, triage or incident work; no live external security action is implied.

Read docs/DEPENDENCY_SECURITY.md for the live Cargo/Bun gate in bun run check, metadata disclosure limits, freshness and exact exception rules. Native CI also runs bun run check:dependency-probes against isolated metadata-only locks. Unknown scopes/sources, stale data, tool failures and due exceptions remain failures. Repeat actual checks on dependency changes and releases; the owner's seven-day maintenance responsibility creates no implicit scheduler.


## Reference visual contract

Before UI tasks, read docs/STYLE_GUIDE.md and DESIGN.md: canonical Jira Time Tracker React is the visual and reusable-screen wireframe baseline, extended for local work and multiple connections. Preserve native/business behavior and accepted DONE history. Execute JWD-126 through JWD-131 in dependency order before Summary; later screens extend shared components and visual/native acceptance. Bundle assets, review dependencies, keep diagnostics out of product copy and never auto-bless mismatches. Durable theme/density preferences remain JWD-043.
