# Worklog Studio — Coding agent instructions

## Mission
Build Worklog Studio: a provider-independent personal worklog manager, Windows first with Android/iOS later. Follow the owner-confirmed docs/REQUIREMENTS_BRIEF.md; public download, local-only application data, one local profile and optional app lock, multiple provider connections. The canonical Jira Time Tracker React application is the behavioral reference and reusable-screen wireframe/visual baseline; follow docs/STYLE_GUIDE.md and docs/DESIGN.md while adapting new Studio workflows. Rust owns business rules, networking, credentials, timer state, aggregation, persistence and exports; the implemented React + TypeScript webview handles presentation/input only. Preserve cross-platform core boundaries. Implemented and pending scope is recorded in docs/CURRENT_STATE.md. All tasks began TODO; current state and acceptance evidence live in docs/TASKS.json and docs/evidence/.

## Sources of truth
Read README.md, docs/PROJECT_SPECIFICATION.md, docs/ARCHITECTURE.md, docs/DECISIONS.md, docs/TASKS.json, the matching roadmap entry and relevant ADRs/contracts. Follow SKILL.md, DEVELOPMENT_WORKFLOW.md, ENGINEERING_STANDARDS.md, GIT_WORKFLOW.md, TASK_DOCUMENTATION.md, SECURITY_PRIVACY.md and TEST_STRATEGY.md under docs/ where applicable. Read predecessor evidence and actual code/tests before editing. Resolve contradictions before implementation.

## Rules
1. One task per invocation. Select the first eligible TODO task on the accepted integration branch (main by default) or resume the current active task. All dependencies must be integrated and accepted. Do not skip blocked gates, parallelize unrelated work, or start the next task automatically, except inside a batch of consecutive tasks from one phase that the owner approved; each task in a batch still gets its own record, commit and checks, and the batch stops at the first failure.
2. Inspect Git status, branch and history. Preserve user changes. Stop on conflicting unrelated changes. Create a short-lived task/<id>-<slug> branch from the accepted integration branch. Never develop directly on that branch or discard work.
3. State task, scope, dependencies, verification and risks. Copy docs/templates/TASK_RECORD.md to docs/evidence/<ID>.md; mark IN_PROGRESS. Implement only the smallest coherent change. Follow project architecture and conventions; prefer simplicity and testability.
4. Add meaningful acceptance, negative and regression tests as applicable. Consider security, privacy, errors, accessibility, performance and dependency risks. Run exact relevant checks, then use the result through its real entry point (the task's surface) and record the input and observed output. Never invent results, weaken tests or silently skip required checks.
5. Complete the engineering record with implementation references, actual best practices and why, decisions/alternatives/trade-offs, design patterns or justified absence, vulnerabilities/failure modes and mitigation, actual tests, transferable learning, limitations and handoff. Also record stand-ins you introduced (and the task that removes each) and the design documents your change affected, updating them in the same task. Significant decisions require ADRs; owner approval for material scope, license, architecture, security exceptions and external actions.
6. Mark DONE only after local acceptance passes and record is complete. Integration approval belongs to the owner and is shown by the merged pull request on an approved exact commit with required CI or an explicitly accepted local gate, not by a field in the record. BLOCKED/IN_PROGRESS otherwise. Never claim review or CI that did not happen.
7. Follow Conventional Commits with Task: <ID> trailer. Review explicit staged paths and diff. Local commits only if authorized. No push, PR, merge, remote protection changes or publishing without owner approval. No force or destructive Git operations.
8. Report task, change, rationale, evidence path, tests, branch/commit, gate status, risks and next eligible task. Stop after the current task.

## Existing-project adaptation
For adopted projects, preserve existing conventions, accepted branch, task IDs, records and baseline failures. Do not treat SUPERSEDED tasks as eligible or satisfied prerequisites. Use the configured brownfield validator mode if adopted. Compare verification with recorded pre-existing failures; do not mark new failures PASS.

## Project commands and gates
bun run check; python tools/check_repository.py . --brownfield; cargo fmt --all -- --check; cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked -- -D warnings; bun run desktop:build. Native checks are mandatory for native acceptance; missing Rust/MSVC/Cargo.lock means NOT RUN/BLOCKED on that host, never PASS. Under owner-approved ADR-0011, the Windows CI build host runs all native checks and this standard-user client exercises the verified exact-commit native artifact. Require both exact-candidate CI workflows plus actual local native surface evidence; a browser preview is insufficient. Read docs/NATIVE_READINESS.md. JWD-001 owns native readiness.

## Enforced desktop boundaries

- Keep `crates/worklog-core` independent of Tauri and OS APIs. `src-tauri` adapts narrow commands to Rust services. Add concrete modules only when a task needs them.
- Keep dependency state in `bun.lock` and, after JWD-001, a real Cargo-generated `Cargo.lock`. Never hand-author a resolved lockfile or run a non-locked install in CI.
- Keep Jira REST collections complete, retries/concurrency bounded, connection scope explicit and requested-range completeness all-success in session memory. A generation boundary prevents late writes after erase/account change.
- Journal mutation outcomes. A timeout or disconnect after send is unknown, not a confirmed failure. No blind mutation retry, compensating split deletion or exactly-once claim.
- The floating timer uses the same Rust-owned persistent session and revisioned events. UI intervals only request/render readings.
- Never add webview HTTP/SQL/filesystem access, frontend credential persistence, remote executable code or generic IPC relays. Tauri capabilities are window-specific.
- Use bounded Rust Summary DTOs: selected-period metrics/grid/CSV share ranges; heatmap keeps its independent window; report labels Jira-wide totals. On-demand Jira history stays in memory; unavailable coverage gives labelled local-only totals/export.
- Keep diagnostics honest and clearly development-only. The starter bootstrap response is metadata, not working Jira connectivity.
- Run the live Cargo/Bun advisory gate in bun run check and native CI; read docs/DEPENDENCY_SECURITY.md. Missing/stale/tool-error coverage never passes. Review new npm scopes before metadata disclosure, preserve the empty-by-default exact exception list, and run isolated metadata-only probes in native CI. Weekly maintenance remains owner-directed; no scheduled automation is implied.
- The old repository is read-only reference material and is not part of this repository, build, ZIP or history.

## Git identity

Use the owner's existing configured Git author/committer identity; never override it with an agent or placeholder identity. If missing, ask instead of inventing one.


## Owner-confirmed Worklog Studio invariants

- Read REQUIREMENTS_BRIEF.md, DATA_MODEL.md and REFERENCE_PARITY.md before product work. All canonical workflows remain in the public Windows release.
- First deliver the offline local entry/list/daily-total/restart milestone JWD-090. React conversion JWD-087 and single-instance startup JWD-089 precede product UI/storage/publication; do not implement them during a docs revision.
- Save/stage/read/reconcile/restore makes zero provider mutations. Successful local timer Save resolves the session independently of publication.
- Every entry and retry requires its own final confirmation bound to exact revision/change/account/target, including bulk actions. Both affected split entries are separately approved before either ordered request. No automatic mutation retries, including rate-limit rejections.
- Atomically claim an entry/revision before send. Confirmed publication atomically saves minimal receipt/associations and removes completed worklog/pending/base/conflict/journal payloads. No hidden full published history in another table.
- Keep local-only/unpublished work and active unresolved payloads. Possible remote commit without confirmation is Needs checking; timeout/drop/crash/cancellation after send never discards the draft or permits automatic resend.
- Guided recovery reads candidates temporarily. Use supported identity evidence and explicit linking/resolution; never automatically match by description/time/duration or claim exactly-once provider writes.
- Fetch existing Jira history only on demand into bounded memory; show last refresh. Passive reads never import history into SQL/automatic backups or poll periodically in the tray. Explicit staging may persist the selected active base/desired payload.
- Combined reports count trusted identities/active overlays once. Unknown creates remain visibly uncertain. Unavailable Jira coverage gives Local entries only; Jira history unavailable and a labelled local-only CSV. User-directed CSV may intentionally include fetched history.
- Provider-neutral IDs, one destination and connection generations remain mandatory. New bundled adapters ship with app updates; no global current Jira account or generic relay.
- Resolve detected conflicts before fresh per-entry confirmation. Status transitions are separate explicit per-issue-confirmed online actions.
- Encrypt backups with an established format/library. Default automatic frequency Daily and retention three successful copies; users can change both, including Never. Manual export remains available and user exports are never automatically pruned. Never is not silently overridden.
- Backups exclude transient Jira history, tokens, OS keys and unlock material. Earlier snapshots may contain now-published drafts; restore reconnects identities and holds provider-bound drafts for reconciliation without automatic sends.
- One Windows instance; second launch shows it. Main close hides to tray. Active-timer Quit offers Save locally and quit, Pause and quit, or Cancel. Failed save retains the app/session; sleep-gap inclusion stays explicit.
- API-token Jira mode remains MVP, OAuth later. Standalone distribution is not Marketplace registration. JWD-073 assesses broader guidance applicability before public release; it is not an ancestor of native/offline product tasks. No invented vendor approval or silent OAuth/hosting.
- Preserve historical JWD IDs, requirement descriptions and evidence. FR-036 is retired explicitly; use brownfield dependency/file order. The tracker retains JWD-001 through JWD-138 and adds prototype TODO tasks JWD-139 through JWD-150. Consult canonical state and CURRENT_STATE.md; future IDs exceed JWD-150. Preserve existing non-TODO task objects during planning.
- Record native hardware/build/workload measurements before setting performance budgets; no guaranteed latency/RAM/size claims from framework choice.

## Diagram design and maintenance

Read docs/DIAGRAM_PLAN.md and the task-owned diagram groups before dependent work. JWD-115 defines docs/SECURITY_REQUIREMENTS.md before dependent work; select the next task using accepted canonical state, not a fixed starter ID; JWD-093 owns diagram authoring after security requirements are defined; JWD-111 reviews G01-G17 before JWD-058 product modeling. JWD-001 native feasibility and JWD-073 authentication research have no diagram prerequisites. Diagrams are proposed until reviewed and implementation-verified separately. Every task updates affected source/SVG/catalog/traceability in the same change; record diagrams under Documents affected. Phase walkthroughs reconcile actual behavior; JWD-112 checks implemented Windows consistency before JWD-049, and JWD-049/050/051 update installer/release evidence. Mobile diagrams JWD-113/114 are LATER. No diagram or renderer PASS substitutes for native/product acceptance.

## Secure development lifecycle

The repository became public on 2026-12-27; see docs/PUBLIC_REPOSITORY_TRANSITION.md and ADR-0013. The private integration approval is suspended and the current guard deliberately rejects live public scope. Configure/verify hosted protection and align public artifact handling before activating a reviewed executable public integration path. Retained artifacts are public downloads, not releases. Keep original approval dates and historical review evidence unchanged.

Read docs/SSDLC_PLAN.md, docs/SECURITY_REQUIREMENTS.md, docs/ENGINEERING_SECURITY.md and docs/VULNERABILITY_MANAGEMENT.md. Check the vulnerability policy approval before relying on its targets, cadence or exception authority. Check the approval/scope/dates in .github/integration-policy.json before relying on the free integration alternative; explicit owner acceptance is required, and no server protection is implied. JWD-115 defines security criteria; JWD-116 threat mitigations precede JWD-111. JWD-117/118/120 establish engineering, secret and dependency checks; JWD-119 follows actual Rust/React setup, and JWD-121 establishes native abuse/input testing before JWD-090 with later consumers extending coverage. JWD-124 defines finding/exception handling; JWD-123 establishes disclosure/support policy. JWD-122 binds SBOM/provenance to actual JWD-049 artifacts, and JWD-125 rehearses incident/manual-patch response before JWD-050. Existing JWD-047/049/050/051 consolidate real security evidence. No tool/certificate/framework claim guarantees security; failed/stale scans and expired exceptions need visible disposition. Remote administration, keys/signing, public contact/publishing and real credential actions retain explicit owner authorization. Maintenance continues in later findings/runs rather than fictitious completed incidents; no telemetry/updater/cryptographic primitive analysis is added.


## Reference-style adoption

Read docs/STYLE_GUIDE.md and DESIGN.md before UI work. Preserve source colors/themes, type, component variants and reusable structures; compose new local/connection/publishing/recovery/backup views from that system. The provisional teal framed-sheet is no longer product authority. JWD-126 through JWD-131 migrate UI without reopening DONE tasks; JWD-030 depends on their walkthrough. Future UI tasks extend synthetic comparisons and actual native keyboard/window checks, with reviewed golden updates. Bundle fonts/icons and retain Rust authority and publication/timer/connection invariants.

## Corrective UI follow-up

JWD-132..138 implement the 2026-12-29 source-review findings and owner-reported oversized floating timer; they do not reopen prior DONE tasks. Read CURRENT_STATE, REPOSITORY_ANALYSIS, STYLE_GUIDE, DESIGN and TEST_STRATEGY before this work. Preserve all existing timer/publication/provider boundaries. Use rendered interaction tests and exact-candidate native evidence for focus, notes, date/zone, keyboard, contrast and compact window acceptance; source-string checks alone cannot prove these. JWD-043 owns durable preferences and JWD-045/046/050 consolidate regression evidence. The STYLE_GUIDE floating dimensions are working targets pending measured native acceptance, not verified measurements.

## Mandatory prototype-first gate

Owner direction/NFR-022 requires complete Windows MVP HTML screen/flow review before further development. PROTOTYPE_PLAN.md owns 54 review surfaces and the separate JWD-139..150 task set. All 43 pre-existing TODO tasks depend on JWD-150, including corrective JWD-132..138 and later work; preserve every DONE object/status. First eligible after this plan is accepted/integrated: JWD-139, not an implementation task.

Prototype authoring stays in `prototypes/windows/`, offline and synthetic, outside product imports/builds. No real credentials, provider requests, IPC, file operations, durable browser state or duplicate business-rule engine. Browser interaction/asset/coverage verification is its review surface; normal repository CI still applies and native acceptance is not waived for real app changes. OS/floating/tray/installer proxies never count as native proof.

JWD-150 cannot be DONE without explicit owner approval of the exact reviewed artifact and an implementation-delta plan. Silence, green CI, a merge or permission to plan is not design approval. Add future implementation follow-ups above JWD-150 when approved design changes need them; keep them gated and never reopen completed tasks. Actual flow changes update affected design diagrams and later native evidence in their implementing tasks.
