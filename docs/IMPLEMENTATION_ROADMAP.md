# Implementation roadmap

`docs/TASKS.json` is canonical for task content and state. This rendering deliberately has no duplicate status column.

Run `python tools/render_roadmap.py --write` after an approved plan change. One task per invocation; prerequisites require accepted integration on main, not merely a local DONE.

## Dependency overview

```mermaid
flowchart LR
  P0["0: Native readiness"] --> P1["1: Connect/find/log"]
  P1 --> P2["2: Timer"]
  P2 --> P3["3: Maintenance"]
  P3 --> P4["4: Summary"]
  P4 --> P5["5: Personal tools"]
  P5 --> P6["6: Release"]
  P6 --> P7["7: Optional expansion"]
```

The per-task prerequisites below are the precise dependency graph. File order is a stable topological execution order; optional phase 7 is never selected automatically.

## 0 - Native readiness and risk gates

### JWD-001 - Verify Windows toolchain and lock the native workspace

- Release / kind: MVP / setup
- Dependencies: None
- Requirements: NFR-002, NFR-007
- Surface: PowerShell: bun run desktop:build
- Deliverable: A real Cargo.lock, verified MSVC/WebView2 prerequisites, exact compatible versions and active locked native CI.
- Gate: Native readiness blocks product work. Owner authorizes any machine-wide prerequisite installation separately; do not install system tools silently.

Acceptance:

- Rust 1.100.1 with rustfmt/clippy, MSVC C++ tools and WebView2 are verified, not inferred from a folder.
- Generate and review Cargo.lock using Cargo; a clean locked build and workspace tests pass.
- Move native compilation from manual readiness workflow into automatic required Windows quality checks; no skipped job is counted as native PASS.

Verification:

- python tools/check_environment.py --native
- cargo generate-lockfile
- cargo fmt --all -- --check
- cargo test --workspace --locked
- cargo clippy --workspace --all-targets --locked -- -D warnings
- bun run desktop:build

### JWD-002 - Exercise the real Rust command boundary on Windows

- Release / kind: MVP / spike
- Dependencies: JWD-001
- Requirements: NFR-001, NFR-003
- Surface: Desktop: startup diagnostics
- Deliverable: An evidence-producing IPC spike with real command invocation, denied invalid requests and verified production CSP.
- Gate: IPC and local-only asset policy must pass in a real Windows executable before credential/network features.

Acceptance:

- The packaged diagnostic screen displays the real Rust bootstrap response.
- Unexpected payloads and unauthorized window invocations are denied.
- A plain-browser preview remains visibly unable to report native success.

Verification:

- bun run desktop:dev
- Exercise Check native runtime in the built Windows executable.
- Record a denied command attempt and inspect packaged CSP/network requests.

### JWD-003 - Prove the Windows credential adapter with synthetic secrets

- Release / kind: MVP / spike
- Dependencies: JWD-002
- Requirements: FR-001, NFR-003
- Surface: Desktop: developer credential diagnostics
- Deliverable: A replaceable credential-store adapter and evidence for create/read/replace/delete/unavailable behavior using synthetic data.
- Gate: Credential lifecycle must pass before storing a real Jira token; remove developer-only secret test commands from release builds.

Acceptance:

- A synthetic credential round-trip and deletion are exercised through an explicitly labelled diagnostic command.
- Secrets never appear in returned DTOs, application logs or SQLite.
- A locked/unavailable credential store returns an actionable typed error without persisting plaintext.

Verification:

- Run adapter integration tests on Windows under a temporary application-specific credential name.
- Use the native diagnostic entry point and confirm cleanup; inspect sanitized output.

### JWD-004 - Prove secondary-window events and lifecycle behavior

- Release / kind: MVP / spike
- Dependencies: JWD-002
- Requirements: FR-012, NFR-002, NFR-003
- Surface: Desktop: developer window diagnostics
- Deliverable: A labelled diagnostic two-window spike with core-owned sequence state and window-specific permissions.
- Gate: Owner reviews actual window behavior before the floating-timer design is finalized.

Acceptance:

- Both windows observe the same Rust-owned diagnostic sequence without relying on shared browser globals.
- Closing and reopening the child window cleans subscriptions; unauthorized commands remain denied.
- Record Windows minimize/restore and suspend/resume observations; identify support gaps before timer implementation.

Verification:

- Exercise the native diagnostic windows manually, including suspend/resume.
- Run window/event contract tests and verify the child capability excludes credential mutations.

### JWD-005 - Walk through the native readiness scenarios

- Release / kind: MVP / test
- Dependencies: JWD-003, JWD-004
- Requirements: NFR-002, NFR-003, NFR-007
- Surface: Desktop: installed or unpacked Windows diagnostic executable
- Deliverable: A real-entry-point phase report and stop/go decision for the selected stack.
- Gate: Owner accepts Windows feasibility evidence before phase 1 begins.

Acceptance:

- Launch the built app from Explorer, exercise runtime/credential/window diagnostics and capture observations.
- Dependency licenses, Rust/CLI compatibility and deferred decisions are recorded.
- Remove misleading diagnostic stand-ins or tie each retained developer diagnostic to its removal task.

Verification:

- Walk scenarios S0 and S9 in docs/PROJECT_SPECIFICATION.md using the Windows artifact.
- python tools/check_repository.py .
- bun run check

## 1 - Connect, find and log a worklog

### JWD-006 - Define Rust application ports and command result contracts

- Release / kind: MVP / setup
- Dependencies: JWD-005
- Requirements: NFR-001, NFR-003
- Surface: Cargo: workspace contract tests
- Deliverable: Typed account keys, DTOs, error envelopes, cancellation boundaries and clock/credential/storage/Jira ports.
- Gate: Standard owner review and required checks.

Acceptance:

- Domain code has no Tauri, DOM or SQLite dependencies.
- Every error includes a stable code and retry/reconcile guidance without secret/raw upstream bodies.
- Document concrete callers and validation limits before adding feature commands.

Verification:

- cargo test --workspace --locked
- Review docs/INTERFACE_CONTRACTS.md and architecture dependency boundaries.

### JWD-007 - Initialize versioned SQLite application storage

- Release / kind: MVP / setup
- Dependencies: JWD-006
- Requirements: NFR-008, FR-019, FR-020
- Surface: Desktop: storage diagnostics
- Deliverable: Per-user app-data SQLite initialization, migrations, atomic transactions and account namespaces.
- Gate: Standard owner review and required checks.

Acceptance:

- A new database initializes once and survives application restart.
- Failed migration preserves the previous database and reports recovery instructions.
- Diagnostics disclose actual schema status without reading business data into the frontend.

Verification:

- Run migration tests against temporary databases, including injected failure.
- Restart the desktop app and inspect its storage diagnostics.

### JWD-008 - Implement the bounded Jira HTTP transport

- Release / kind: MVP / feature
- Dependencies: JWD-006
- Requirements: NFR-003, NFR-004, NFR-005
- Surface: Desktop: developer transport diagnostics
- Deliverable: A reqwest/Tokio adapter with tenant validation, limits, timeouts, redaction and one shared retry policy.
- Gate: Standard owner review and required checks.

Acceptance:

- Production requests use validated HTTPS Atlassian tenant REST v3 paths and reject redirects.
- At most three attempts follow the documented status policy; Retry-After above 30 seconds returns to the user.
- Timeouts/transport failures on mutations return outcome-unknown and are never silently replayed.

Verification:

- Run local synthetic HTTP integration tests for 429, 5xx, timeout, redirects and oversized responses.
- Capture redacted results through the developer transport diagnostic entry point.

### JWD-009 - Connect and verify an account through desktop setup

- Release / kind: MVP / feature
- Dependencies: JWD-003, JWD-007, JWD-008
- Requirements: FR-001, FR-019, NFR-001, NFR-003
- Surface: Desktop: Setup and Settings > Connection
- Deliverable: A real setup flow calling Rust, verifying /myself and persisting account metadata plus OS-held credentials.
- Gate: Standard owner review and required checks.

Acceptance:

- Failed verification leaves previous credentials/account untouched.
- Connection status is derived from a real verification result and discloses authentication mode.
- The webview never receives a stored API token; save/test errors remain visible and retryable.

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

Verification:

- Exercise valid, absent and malformed keys through Find by key.
- Check assigned membership before and after lookup, and inspect external-navigation denial cases.

### JWD-012 - Specify duration and timezone worklog input rules

- Release / kind: MVP / feature
- Dependencies: JWD-006
- Requirements: FR-004, FR-013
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

### JWD-013 - Record and execute a single worklog creation intent

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-012
- Requirements: FR-004, NFR-005
- Surface: internal
- Deliverable: A Rust create-worklog use case with a durable mutation journal and distinct confirmed/rejected/unknown outcomes.
- Wired by: JWD-014
- Gate: Standard owner review and required checks.

Acceptance:

- The intent is persisted before sending and linked to its account and operation ID.
- Confirmed worklog ID resolves the intent; a failed follow-up issue refresh cannot repeat a successful POST.
- A lost response preserves unknown status for explicit reconciliation after restart.

Verification:

- Run synthetic Jira tests for success, known rejection, committed-then-disconnected and crash recovery.
- Inspect resulting temporary-database journal entries without tokens.

### JWD-014 - Log work from the issue inspector and review form

- Release / kind: MVP / feature
- Dependencies: JWD-011, JWD-012, JWD-013
- Requirements: FR-004, NFR-001, NFR-005, NFR-006
- Surface: Desktop: Issue inspector > Log work
- Deliverable: The first complete UI-to-Rust-to-Jira-to-storage-to-UI worklog flow.
- Gate: Standard owner review and required checks.

Acceptance:

- The form displays Rust validation and resulting duration/estimate preview.
- A confirmed save closes the form and refreshes affected data; failure preserves entered values.
- Unknown outcomes expose reconciliation guidance and do not present an automatic retry action.

Verification:

- Exercise create through the real desktop UI with synthetic Jira outcomes.
- Record the confirmed ID and visible handling of timeout without replay.

### JWD-015 - Walk through connection, lookup and manual logging

- Release / kind: MVP / test
- Dependencies: JWD-014
- Requirements: FR-001, FR-002, FR-003, FR-004, NFR-007, NFR-008
- Surface: Desktop: Setup -> Issues -> Log work
- Deliverable: Phase 1 scenario evidence using a real Windows artifact and persisted application data.
- Gate: Owner accepts the thin end-to-end slice before timer expansion.

Acceptance:

- Complete S1 and S2, restart the app, and verify saved connection metadata and Jira worklog state.
- Exercise empty issues, rejected credentials and unknown-save recovery through the UI.
- No phase-0 diagnostic is mistaken for working product functionality.

Verification:

- Walk S1/S2/S9 from the specification; use synthetic Jira first.
- Run the full configured quality gate and attach redacted native evidence.

## 2 - Persistent desktop timer

### JWD-016 - Build the persistent Rust timer state machine

- Release / kind: MVP / feature
- Dependencies: JWD-015
- Requirements: FR-011, FR-012, NFR-005
- Surface: internal
- Deliverable: An account-scoped timer service with durable state, revisioned events and an injected clock.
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
- Requirements: FR-011, NFR-006
- Surface: Desktop: Issues and active timer review
- Deliverable: Main-window start/pause/resume/stop-review/switch/discard interactions backed by the timer service.
- Gate: Standard owner review and required checks.

Acceptance:

- Cancel or failed save preserves the exact current session.
- Confirmed save clears the reviewed timer and starts any selected next issue exactly once.
- Explicit confirmed discard resolves without creating a Jira worklog; stale revisions are rejected.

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

### JWD-019 - Verify timer recovery across desktop lifecycle changes

- Release / kind: MVP / feature
- Dependencies: JWD-018
- Requirements: FR-011, FR-012, NFR-002, NFR-008
- Surface: Desktop: launch, quit, restore and timer recovery
- Deliverable: Restart, quit, sleep/resume and duplicate-instance policy with recovery evidence.
- Gate: Standard owner review and required checks.

Acceptance:

- Recovered timers preserve paused accounting and account identity.
- Reference wall-clock elapsed behavior across sleep/closed-app intervals is explicit; clock rollback never yields negative duration.
- Duplicate instances cannot independently own/write active timer state.

Verification:

- Exercise Windows suspend/resume, kill/relaunch, normal quit and second launch.
- Run persistence/concurrency tests and document any intentional behavioral change for owner review.

### JWD-020 - Walk through timer review and two-window recovery

- Release / kind: MVP / test
- Dependencies: JWD-019
- Requirements: FR-011, FR-012, NFR-007
- Surface: Desktop: main and floating timer
- Deliverable: Phase 2 real-entry-point evidence for S3 and S4.
- Gate: Owner accepts timer lifecycle behavior before worklog expansion.

Acceptance:

- Run start, multiple pauses, review cancellation, failed save, confirmed save and switch.
- Repeat across floating-window reopen and app restart without duplicate logging.
- Document native support limitations with screenshots and observed state.

Verification:

- Walk S3/S4 on the built Windows artifact.
- Run full quality gate.

## 3 - Worklog maintenance and transitions

### JWD-021 - Edit a worklog with the reference estimate calculation

- Release / kind: MVP / feature
- Dependencies: JWD-020
- Requirements: FR-005, NFR-005
- Surface: Desktop: Worklog details > Edit
- Deliverable: Edit form and Rust update use case with current Jira totals and mutation journaling.
- Gate: Standard owner review and required checks.

Acceptance:

- When original estimate is positive, remaining is max(0, original - (currentSpent - oldDuration + newDuration)).
- No-estimate fallback and leave-estimate mode follow the reference contract.
- Unknown PUT results require reconciliation; a refresh failure does not replay the update.

Verification:

- Use edit through the desktop on estimated/no-estimate synthetic issues.
- Run estimate-boundary and unknown-response integration cases.

### JWD-022 - Delete a worklog and explicitly recreate it on undo

- Release / kind: MVP / feature
- Dependencies: JWD-021
- Requirements: FR-006, NFR-005, NFR-006
- Surface: Desktop: Worklog details > Delete and Undo
- Deliverable: Focus-managed deletion confirmation, estimate adjustment and explicit recreation undo.
- Gate: Standard owner review and required checks.

Acceptance:

- Cancel makes no Jira call; confirmed delete updates estimates according to reference rules.
- Undo creates a new worklog and shows its new ID; it never claims the deleted ID was restored.
- Unknown delete/recreation outcomes are journaled and require review.

Verification:

- Exercise cancel, delete, undo success, permission failure and lost-response cases through UI.
- Verify keyboard focus restoration and Jira ID changes.

### JWD-023 - Duplicate a worklog through an editable review

- Release / kind: MVP / feature
- Dependencies: JWD-021
- Requirements: FR-007
- Surface: Desktop: Worklog details > Duplicate
- Deliverable: Duplicate action prefilled from the source worklog using the shared create command.
- Gate: Standard owner review and required checks.

Acceptance:

- The original is untouched and no POST occurs before explicit save.
- Editing the draft uses the shared Rust duration/timezone validation.
- Confirmed save returns a new ID; cancel preserves original and timer state.

Verification:

- Exercise duplicate/edit/cancel/save through the native form.
- Inspect one creation intent and unchanged original fixture.

### JWD-024 - Implement a split transaction with explicit partial outcomes

- Release / kind: MVP / feature
- Dependencies: JWD-021
- Requirements: FR-008, NFR-005
- Surface: internal
- Deliverable: A Rust split coordinator preserving the original ID and persisting known new IDs and unknown steps.
- Wired by: JWD-025
- Gate: Standard owner review and required checks.

Acceptance:

- Both positive durations sum exactly to the original and the second starts after the first.
- Create second with estimates left unchanged, then update original with estimates left unchanged.
- An ambiguous result never triggers blind retry or compensating deletion.

Verification:

- Run synthetic committed-then-disconnected cases for each split step.
- Restart between steps and inspect reconciliation metadata.

### JWD-025 - Expose split review and reconciliation guidance

- Release / kind: MVP / feature
- Dependencies: JWD-024
- Requirements: FR-008, NFR-005
- Surface: Desktop: Worklog details > Split and operation review
- Deliverable: A split review form showing the two parts and explicit reconciliation states.
- Gate: Standard owner review and required checks.

Acceptance:

- Invalid totals cannot be submitted, including forged IPC input.
- After uncertainty, show original/new known IDs and block an accidental duplicate split.
- Reopening unresolved operation details uses persisted journal data.

Verification:

- Exercise split success and both ambiguous failure positions through UI.
- Verify original ID retention and no destructive retry.

### JWD-026 - Bulk-log with bounded per-item outcomes

- Release / kind: MVP / feature
- Dependencies: JWD-020
- Requirements: FR-009, NFR-005
- Surface: Desktop: Issues > Bulk log
- Deliverable: Rust bulk operation orchestration and a UI reporting each selected issue outcome.
- Gate: Standard owner review and required checks.

Acceptance:

- At most four POSTs are in flight and progress derives from actual outcomes.
- Confirmed items are not resubmitted; known failures may be selected for explicit retry.
- Unknown outcomes are separated from known failures and require reconciliation.

Verification:

- Exercise mixed success/rejection/unknown responses with more than four issues.
- Assert observed peak concurrency and per-item intent counts.

### JWD-027 - Transition issue status through current Jira options

- Release / kind: MVP / feature
- Dependencies: JWD-020
- Requirements: FR-010
- Surface: Desktop: Issue inspector > Status
- Deliverable: Rust transition discovery/execution and searchable UI destinations.
- Gate: Standard owner review and required checks.

Acceptance:

- Duplicate destinations remain distinguishable by transition ID while the selection is clear.
- Failure preserves the open selection/error; confirmed mutation refreshes the issue.
- Reopening obtains fresh transitions and unknown results do not automatically replay.

Verification:

- Exercise transitions with duplicate names, changed permissions and lost response.
- Check subsequent reopen uses fresh Jira options.

### JWD-028 - Walk through worklog maintenance and transitions

- Release / kind: MVP / test
- Dependencies: JWD-022, JWD-023, JWD-025, JWD-026, JWD-027
- Requirements: FR-005, FR-006, FR-007, FR-008, FR-009, FR-010, NFR-007
- Surface: Desktop: worklog maintenance and operation review
- Deliverable: Phase 3 evidence covering S5 and all mutation recovery paths.
- Gate: Owner accepts mutation and reconciliation behavior before summary rollout.

Acceptance:

- Edit/delete/undo/duplicate/split/bulk/status are used through the real app.
- Reconcile synthetic committed-but-disconnected operations without duplicates.
- Record permission failures, estimate outcomes and exact entry points.

Verification:

- Walk S5 using a synthetic Jira server; separately authorize live sandbox mutation checks.
- Run full quality gate.

## 4 - Summary and export

### JWD-029 - Implement timezone ranges and period metrics in Rust

- Release / kind: MVP / feature
- Dependencies: JWD-028
- Requirements: FR-013
- Surface: internal
- Deliverable: Pure range/date-key/metric/streak rules with IANA timezone and DST fixtures.
- Wired by: JWD-031
- Gate: Standard owner review and required checks.

Acceptance:

- Monday-Sunday, month and normalized custom ranges include the correct local dates.
- Average is per logged day; on-target uses 90 percent of target and all selected weekdays including future dates.
- Grid and CSV selection share the same range; timezone/DST boundaries match the characterized cases.

Verification:

- Run fixture parity tests for Asia/Colombo and America/New_York DST boundaries.
- Compare Rust outputs to documented expected results, not browser calls.

### JWD-030 - Synchronize complete account-scoped worklog months

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-028
- Requirements: NFR-004, FR-013, FR-020
- Surface: internal
- Deliverable: Rust month loading with cursor/offset integrity, author filtering, completeness markers and generation-safe invalidation.
- Wired by: JWD-031
- Gate: Standard owner review and required checks.

Acceptance:

- Issue searches/worklog pages are complete; one month and four issue-worklog reads are bounded.
- Only all-success months become complete; failed subsets remain retryable.
- Invalidation/account change prevents late writes from repopulating erased or other-account data.

Verification:

- Run partial-month, empty-month, repeated-page, generation-race and account-switch tests.
- Inspect actual progress/completeness through the Summary load path in JWD-031.

### JWD-031 - Display selected-period Summary metrics and list

- Release / kind: MVP / feature
- Dependencies: JWD-029, JWD-030
- Requirements: FR-013, FR-014, NFR-004, NFR-006
- Surface: Desktop: Summary > List
- Deliverable: Summary presets/custom range, scoped metrics/list and honest load/error/retry behavior.
- Gate: Standard owner review and required checks.

Acceptance:

- Rust returns period DTOs; JavaScript never recalculates totals or range membership.
- Failed/partial months are identified and retryable rather than shown as complete zero totals.
- Filtering preserves focus and the existing worklog maintenance actions remain reachable.

Verification:

- Exercise period selection, query filtering and per-month retry in the real desktop app.
- Verify displayed totals against synthetic fixtures.

### JWD-032 - Display the weekly grid with logging entry points

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-014, FR-004
- Surface: Desktop: Summary > Week
- Deliverable: A keyboard-accessible seven-local-date worklog grid using Rust-provided dates and totals.
- Gate: Standard owner review and required checks.

Acceptance:

- Navigation uses the backend selected-week contract.
- A grid date opens the shared logging form and uses the selected local day.
- Cell/issue details retain edit, duplicate, split and delete actions.

Verification:

- Exercise week navigation and cell creation across a DST week.
- Check keyboard selection and actions against the shared worklog flow.

### JWD-033 - Display project totals for the selected range

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-014
- Surface: Desktop: Summary > Projects
- Deliverable: A project grouping view driven by Rust aggregation and shared range selection.
- Gate: Standard owner review and required checks.

Acceptance:

- Project totals reconcile with selected-period total and the list rows.
- Missing project data is explicit and grouping is deterministic.
- An empty range displays a real zero/empty state without fake data.

Verification:

- Use project view with mixed projects, missing metadata and empty fixtures.
- Assert shown totals sum to the backend selected-period total.

### JWD-034 - Display the independent three-month heatmap

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-015
- Surface: Desktop: Summary > Heatmap
- Deliverable: A three-month heatmap using Rust day summaries, target thresholds and distinct-issue counts.
- Gate: Standard owner review and required checks.

Acceptance:

- Moving its window changes only the independent heatmap period.
- Hours/issue-count modes use the reference thresholds and keyboard-accessible day details.
- Zero, missing and failed-load states remain distinguishable.

Verification:

- Exercise month navigation, both modes, day details and failed-load retry.
- Compare all threshold edges to fixtures.

### JWD-035 - Display report rows with Jira-wide estimate totals

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-015
- Surface: Desktop: Summary > Report
- Deliverable: Estimate report with explicit distinction between selected-period row membership and Jira-wide issue totals.
- Gate: Standard owner review and required checks.

Acceptance:

- Selected worklogs determine eligible rows according to the reference behavior.
- Original/spent/remaining fields use Jira issue totals with clear labels.
- No frontend calculation substitutes selected-period hours for Jira-wide totals.

Verification:

- Exercise report with issue totals larger than selected-period worklogs.
- Verify labels and zero-estimate handling through the UI.

### JWD-036 - Export selected-period CSV through Rust and a native dialog

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-016, NFR-003
- Surface: Desktop: Summary > Export CSV
- Deliverable: Rust CSV serialization and a user-selected native save flow.
- Gate: Standard owner review and required checks.

Acceptance:

- Only the selected-period dataset is exported, with correct timezone dates and escaped content.
- CSV spreadsheet-formula handling is explicit and tested; cancellation writes no file.
- The frontend cannot request arbitrary filesystem paths or write arbitrary content.

Verification:

- Save CSV from Summary, inspect selected fixtures and cancellation behavior.
- Test quotes/newlines/formula-leading values, denied path input and file errors.

### JWD-037 - Walk through Summary scopes and exports

- Release / kind: MVP / test
- Dependencies: JWD-032, JWD-033, JWD-034, JWD-035, JWD-036
- Requirements: FR-013, FR-014, FR-015, FR-016, NFR-007
- Surface: Desktop: Summary and saved CSV
- Deliverable: Phase 4 evidence for S6 using real date controls, view switching and exported files.
- Gate: Owner accepts metrics/scoping and actual export behavior.

Acceptance:

- All views reconcile to their documented scope across UTC, Colombo and a DST fixture.
- List/grid/create/maintenance remain connected and keyboard usable.
- CSV is opened and inspected as a real saved artifact.

Verification:

- Walk S6 on the native artifact, including partial-load recovery.
- Run full quality gate and record the exported file checksum.

## 5 - Personal tools and complete interaction

### JWD-038 - Persist and edit per-issue notes

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-017, NFR-008
- Surface: Desktop: Issue inspector > Notes
- Deliverable: Account-scoped notes service and issue note editor with durable save/error states.
- Gate: Standard owner review and required checks.

Acceptance:

- Notes survive restart and do not leak across accounts.
- Input limits and transaction failures are enforced by Rust.
- Dirty state and save failure are visible without losing typed text.

Verification:

- Edit/reopen notes through the desktop; restart and switch synthetic accounts.
- Inject storage failures and inspect recovery.

### JWD-039 - Exchange notes through selected native files

- Release / kind: MVP / feature
- Dependencies: JWD-038
- Requirements: FR-017, NFR-003
- Surface: Desktop: Notes > Import, Export and Link file
- Deliverable: Native notes import/export and explicit linked-file update behavior matching the reference format.
- Gate: Standard owner review and required checks.

Acceptance:

- Import parses the reference section format with bounded size and validated issue keys.
- Export/link/write failure/cancel flows disclose exactly which local file is affected.
- No arbitrary frontend path access or automatic browser profile reads are introduced.

Verification:

- Import fixtures/reference-notes.txt, export and reimport through native dialogs.
- Exercise malformed input, missing linked file, denied writes and cancellation.

### JWD-040 - Create and apply reusable worklog templates

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018
- Surface: Desktop: Templates
- Deliverable: Rust template CRUD plus apply-to-reviewed-log workflow.
- Gate: Standard owner review and required checks.

Acceptance:

- Template duration uses the shared native validator and survives restart.
- Applying a template resolves its issue and opens the shared worklog form without saving.
- Delete/cancel behavior preserves unrelated notes, worklogs and timer state.

Verification:

- Create/apply/edit/delete a synthetic template through the UI.
- Verify stale/missing issue and lookup failure handling.

### JWD-041 - Reopen recent issues through the issue service

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018
- Surface: Desktop: Issues > Recent issues
- Deliverable: Bounded, deduplicated recent issue history with Rust-owned persistence and lookup.
- Gate: Standard owner review and required checks.

Acceptance:

- Successful logging updates recency; cancellation does not.
- A cache miss resolves through Jira before opening the same inspector.
- Recent entries are account-scoped and keyboard reachable.

Verification:

- Log/reopen/restart with fixtures and verify recency order.
- Exercise missing issue and account switch.

### JWD-042 - Expose existing actions through a command palette

- Release / kind: MVP / feature
- Dependencies: JWD-040, JWD-041
- Requirements: FR-018, NFR-006
- Surface: Desktop: command palette
- Deliverable: A keyboard palette invoking existing Rust-backed lookup/log/template actions.
- Gate: Standard owner review and required checks.

Acceptance:

- The slash shortcut ignores editable fields and existing overlays.
- Empty/error results are labelled and keyboard focus remains contained/restored.
- Palette actions preserve the exact timer review/logging workflows.

Verification:

- Use only the keyboard for lookup and logging via the palette.
- Verify nested-overlay Escape ownership and cancellation.

### JWD-043 - Persist reporting and display preferences

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-019
- Surface: Desktop: Settings > Preferences
- Deliverable: Native settings commands for IANA timezone, daily target, weekend streak and display preferences.
- Gate: Standard owner review and required checks.

Acceptance:

- Invalid values are rejected in Rust and previous valid preferences remain intact.
- Changes propagate to windows and recompute reports using one native rule set.
- Preferences survive restart and have explicit account/application scope.

Verification:

- Change each preference in Settings and inspect corresponding UI behavior after restart.
- Test timezone boundary and target validation failures.

### JWD-044 - Disconnect, switch accounts and erase local data safely

- Release / kind: MVP / feature
- Dependencies: JWD-038, JWD-040, JWD-041, JWD-043
- Requirements: FR-020, NFR-003, NFR-004, NFR-008
- Surface: Desktop: Settings > Disconnect and Erase local data
- Deliverable: Distinct disconnect/erase workflows, credential cleanup and generation-safe cross-window invalidation.
- Gate: Standard owner review and required checks.

Acceptance:

- Disconnect removes credentials while retaining the documented local conveniences.
- Erase removes owned credentials/data/cache/timer and stops late repopulation; Jira records and exported files are unaffected.
- Partial erasure/credential-store failure is reported honestly and can be resumed.

Verification:

- Exercise S8 with pending network requests and a floating timer.
- Restart and inspect only application-owned records; verify synthetic other-account isolation.

### JWD-045 - Verify keyboard focus, overlays and feedback across screens

- Release / kind: MVP / test
- Dependencies: JWD-039, JWD-042, JWD-044
- Requirements: NFR-006
- Surface: Desktop: all MVP screens
- Deliverable: Accessible navigation and consistent focus-managed confirmation/error feedback.
- Gate: Standard owner review and required checks.

Acceptance:

- Nested overlays route Escape to the topmost and restore the correct focus.
- All controls have names, visible focus and keyboard activation at supported window sizes.
- Destructive actions use app dialogs; transient failures remain visible without blocking browser dialogs.

Verification:

- Walk keyboard-only setup/issues/logging/timer/summary/settings with a screen reader spot check.
- Capture focus, resize, high-DPI and reduced-motion findings.

### JWD-046 - Walk through personal tools and account lifecycle

- Release / kind: MVP / test
- Dependencies: JWD-045
- Requirements: FR-017, FR-018, FR-019, FR-020, NFR-006, NFR-007
- Surface: Desktop: personal tools and account lifecycle
- Deliverable: Phase 5 evidence for S7 and S8 with local files and restarted application state.
- Gate: Owner accepts the complete reference workflow before release preparation.

Acceptance:

- Use notes exchange, templates, recents, palette and preferences through the real UI.
- Verify disconnect versus erase and late-request boundaries.
- Update product instructions and evidence from actual behavior.

Verification:

- Walk S7/S8 in the built Windows app.
- Run full quality gate and sanitized file checks.

## 6 - Release readiness

### JWD-047 - Review dependency licenses and desktop trust boundaries

- Release / kind: MVP / security
- Dependencies: JWD-046
- Requirements: NFR-003, NFR-007
- Surface: Windows release candidate: permission and dependency audit
- Deliverable: Locked dependency/license inventory, vulnerability findings and negative capability/CSP tests.
- Gate: Owner approval is required for license choice and any unresolved high-impact security exception.

Acceptance:

- Inventory direct/transitive dependencies and bundled font notices using actual lockfiles.
- Production build has no developer secret/mock IPC commands, remote executable code or broad OS access.
- Owner resolves product license and any dependency/security exceptions before distribution.

Verification:

- Run available Rust/Bun dependency audit tools with exact versions recorded.
- Attempt unauthorized IPC/navigation/file/network actions on the release candidate.

### JWD-048 - Rehearse local database upgrade and recovery

- Release / kind: MVP / test
- Dependencies: JWD-046
- Requirements: NFR-008
- Surface: Desktop: startup recovery and backup/restore procedure
- Deliverable: Verified backup/restore, failed-upgrade recovery and downgrade compatibility policy.
- Gate: Standard owner review and required checks.

Acceptance:

- Upgrading a synthetic prior schema preserves account scope, notes, templates and timer.
- Interrupted migration and corrupt database return recovery instructions without destructive reset.
- Backup/restore excludes OS credentials or clearly documents their separate reconnection lifecycle.

Verification:

- Run migration fault-injection tests and manually restore a synthetic backup through the documented entry point.
- Verify old executable behavior against newer schema is a safe refusal when unsupported.

### JWD-049 - Prepare and install a Windows NSIS candidate

- Release / kind: MVP / release
- Dependencies: JWD-047, JWD-048
- Requirements: NFR-002, NFR-007
- Surface: Windows: NSIS installer and installed application
- Deliverable: Product icon/identifier, NSIS configuration and clean-machine install/upgrade/uninstall evidence.
- Gate: Owner approves final application identity, signing certificate use and any publication separately.

Acceptance:

- Bundling is explicitly enabled only after readiness and packaging review.
- A clean Windows machine launches the installed app and handles WebView2 prerequisites.
- Signing/public update channels remain gated; uninstall data behavior is explicit.

Verification:

- bun run desktop:build
- Install/upgrade/uninstall the NSIS artifact on a clean Windows test system and inspect retained data.

### JWD-050 - Run release acceptance against synthetic and sandbox Jira

- Release / kind: MVP / test
- Dependencies: JWD-049
- Requirements: NFR-004, NFR-005, NFR-006, NFR-007
- Surface: Windows release candidate and authorized Jira sandbox
- Deliverable: Scenario-complete native acceptance and separately authorized live Jira compatibility evidence.
- Gate: Unverified live compatibility cannot be declared PASS or silently waived.

Acceptance:

- Exercise all S0-S9 on the native artifact, including timeout/reconciliation and permission failures.
- Live writes use an owner-selected disposable Jira sandbox only with explicit test authorization.
- No test-only webview automation backend ships in the production artifact.

Verification:

- Execute the native E2E suite and manual high-DPI/keyboard/sleep scenarios.
- Run the owner-approved sandbox script and record redacted IDs/outcomes; otherwise mark live compatibility NOT RUN.

### JWD-051 - Walk through final release readiness and hand off

- Release / kind: MVP / release
- Dependencies: JWD-050
- Requirements: NFR-007, NFR-008
- Surface: Windows: installed release candidate and release checklist
- Deliverable: A release-readiness report, recovery instructions and owner-reviewed exact artifact hashes.
- Gate: Owner controls release approval and distribution; this task alone does not authorize publishing.

Acceptance:

- All MVP requirements have actual user-entry-point acceptance evidence.
- Install/recovery/erase/export docs match the executable and no fake completion remains.
- Remote publishing/updater/signing are performed only under separate explicit authorization.

Verification:

- Walk the complete installed-app journey from an empty profile.
- Run all configured quality checks, verify archive contents and record artifact checksums.

## 7 - Optional expansion

### JWD-052 - Design and gate an optional offline mutation queue

- Release / kind: LATER / spike
- Dependencies: JWD-051
- Requirements: LFR-001, NFR-005
- Surface: Desktop: explicitly labelled offline prototype
- Deliverable: An approved offline/reconciliation design and limited prototype with no silent replay guarantees.
- Gate: Owner approval of write semantics before implementation.

Acceptance:

- Provider idempotency limitations and unknown outcomes are explicit.
- No queued write automatically replays without the approved policy.
- A prototype is labelled and cannot be mistaken for supported offline logging.

Verification:

- Exercise disconnected/committed-then-disconnected recovery scenarios.
- Record owner decision and acceptance or defer implementation.

### JWD-053 - Add a reviewed OAuth or scoped-token connection mode

- Release / kind: LATER / feature
- Dependencies: JWD-051
- Requirements: LFR-002
- Surface: Desktop: Setup > approved authentication mode
- Deliverable: A separate authentication adapter with provider registration, host policy and expiry/reconnection UX.
- Gate: Owner approves provider registration, distribution model and any external provisioning.

Acceptance:

- Provider requirements and credential lifecycle are verified with current official documentation.
- Redirect/token/scoped gateway behavior does not broaden arbitrary destination access.
- Existing supported token mode remains functional.

Verification:

- Exercise the selected flow in an explicitly authorized provider sandbox.
- Run auth expiry/cancellation/account isolation tests.

### JWD-054 - Import selected browser-data exports

- Release / kind: LATER / feature
- Dependencies: JWD-051
- Requirements: LFR-003
- Surface: Desktop: Settings > Import reference-app export
- Deliverable: A bounded preview/import flow for documented user-selected local-tool exports.
- Gate: Standard owner review and required checks.

Acceptance:

- No browser profile, stored token or unrelated filesystem data is read.
- Preview reports conflicts and imported account scope before confirmation.
- Cancellation/import failure leaves the local database unchanged.

Verification:

- Exercise synthetic export files through native import and preview.
- Test malformed/oversized/cross-account inputs and rollback.

### JWD-055 - Verify macOS and Linux platform adapters and packages

- Release / kind: LATER / release
- Dependencies: JWD-051
- Requirements: LFR-004, NFR-002
- Surface: macOS/Linux: installed application
- Deliverable: Platform credential/file/window adapters and independently verified packages.
- Gate: Owner selects actual supported platforms and authorizes signing/notarization/publication separately.

Acceptance:

- The existing Rust core is reused and OS behavior is isolated to adapters.
- Native timer, credential, export, accessibility and update/recovery behavior are verified per target OS.
- Unsigned/unnotarized artifacts and unsupported environments are disclosed.

Verification:

- Run OS-specific builds and real installed-app acceptance scenarios.
- Record each platform/architecture result independently.

### JWD-056 - Add opt-in tray, global shortcuts and auto-start

- Release / kind: LATER / feature
- Dependencies: JWD-051
- Requirements: LFR-005
- Surface: Desktop: Settings > Desktop integration and tray
- Deliverable: Explicit desktop convenience settings behind OS adapters.
- Gate: Standard owner review and required checks.

Acceptance:

- No startup registration or global shortcut is enabled without an explicit user choice.
- Tray close/quit behavior keeps one timer owner and clear recovery semantics.
- Uninstall and settings disable remove only owned registrations.

Verification:

- Exercise opt-in/disable/conflict/uninstall paths on Windows.
- Verify main/floating/tray timer state convergence.

### JWD-057 - Walk through the owner-selected expansion scope

- Release / kind: LATER / test
- Dependencies: JWD-052, JWD-053, JWD-054, JWD-055, JWD-056
- Requirements: LFR-001, LFR-002, LFR-003, LFR-004, LFR-005
- Surface: Installed application: owner-selected expansion scenarios
- Deliverable: Scenario evidence only for explicitly selected and accepted optional features.
- Gate: Optional scope requires explicit owner selection/replanning; do not execute phase 7 by default.

Acceptance:

- Owner replans dependencies before this task if only a subset of optional work is selected.
- Each enabled feature is used through its actual entry point on its supported platform.
- Deferred work remains honestly deferred and never acquires fabricated completion.

Verification:

- Run the agreed optional scenarios and platform gates.
- Update requirements, compatibility matrix and release notes together.
