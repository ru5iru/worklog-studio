# Implementation roadmap

`docs/TASKS.json` is canonical for task content and state. This rendering has no duplicate status column.

The owner-confirmed Worklog Studio revision retains historical JWD IDs. File order is dependency order, not numeric order. All product tasks remain TODO at delivery. Use brownfield validation; later tasks are not selected automatically.

Run `python tools/render_roadmap.py --write` after an approved plan change. One task per invocation; prerequisites require accepted integration, not candidate-branch DONE.

## Phase dependency overview

```mermaid
flowchart LR
  P0["0 - Native readiness and feasibility gates"]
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
  P0 --> P6
  P1 --> P2
  P1 --> P4
  P1 --> P5
  P1 --> P6
  P2 --> P3
  P2 --> P4
  P2 --> P5
  P2 --> P9
  P2 --> P10
  P3 --> P4
  P3 --> P9
  P3 --> P10
  P4 --> P5
  P4 --> P9
  P4 --> P10
  P5 --> P6
  P6 --> P7
  P6 --> P9
  P6 --> P10
  P7 --> P8
  P7 --> P9
  P7 --> P10
```

Per-task prerequisites below are authoritative. MVP phases: 0, 1, 2, 3, 4, 5, 6, 7. Later/owner-selected phases: 8, 9, 10. The first offline milestone precedes Jira publication; authentication applicability is a public-release check.

## 0 - Native readiness and feasibility gates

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

### JWD-069 - Prove encrypted backup and recovery key handling

- Release / kind: MVP / spike
- Dependencies: JWD-002, JWD-003
- Requirements: FR-031, FR-032, FR-033, NFR-012
- Surface: Windows: developer backup proof with synthetic data
- Deliverable: A synthetic-data proof and ADR selecting an established encrypted format/library and local/portable key lifecycle.
- Gate: Owner accepts format/key/recovery trade-offs and dependency provenance before backup implementation.

Acceptance:

- Compare maintained library/format options without custom cryptographic primitives; record license, provenance and target constraints.
- Prove unattended local-key encryption and user-password portable export/restore; tokens/device keys are excluded from portable content.
- Wrong password, truncation/tampering and interrupted writes leave the original data and last good backup intact; finalize streams and avoid leftover plaintext backups.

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
- Dependencies: JWD-005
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
- Dependencies: JWD-058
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
- Dependencies: JWD-006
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

Verification:

- Run frozen Bun installation, frontend contract checks, typecheck and production build.
- Launch the Windows artifact and exercise keyboard focus and real bootstrap IPC.

### JWD-089 - Establish single-instance startup ownership

- Release / kind: MVP / feature
- Dependencies: JWD-005, JWD-087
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
- Dependencies: JWD-006, JWD-089
- Requirements: NFR-008, FR-019, FR-020, FR-021, FR-024, FR-027, NFR-013
- Surface: Desktop: storage diagnostics
- Deliverable: Versioned per-profile SQLite storage for local projects/tasks/unpublished work, connections, minimal receipts and unresolved operation payloads; no permanent published-history tables.
- Gate: Standard owner review and required checks.

Acceptance:

- A new database initializes once and survives application restart.
- Failed migration preserves the previous database and reports recovery instructions.
- Diagnostics disclose actual schema status without reading business data into the frontend.
- Use atomic operation claims and uniqueness constraints for connection/remote IDs and entry/revision publication ownership. Historical worklog bodies and completion caches are session memory, not SQL tables.

Verification:

- Run migration tests against temporary databases, including injected failure.
- Restart the desktop app and inspect its storage diagnostics.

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

### JWD-090 - Walk through the first offline workspace milestone

- Release / kind: MVP / test
- Dependencies: JWD-088, JWD-061
- Requirements: FR-021, FR-022, FR-023, FR-024, FR-045, NFR-007, NFR-015
- Surface: Desktop: offline workspace -> save -> list/total -> restart
- Deliverable: Real Windows evidence for a usable offline product before any Jira integration task becomes eligible.
- Gate: Owner accepts the offline milestone before Jira work; full public-release parity remains required.

Acceptance:

- Launch with no provider/network, create local/project/unassigned work, check list/daily total and recover after restart.
- Exercise lock, invalid input, failed storage and duplicate launch without losing entered work.
- Record actual performance observations and proposed budgets, including limitations; do not substitute browser mocks for native evidence.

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
- Dependencies: JWD-011, JWD-059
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

Verification:

- Run two-account collision, pagination, bounded-memory and generation-race tests with synthetic provider history.
- Exercise the read path through JWD-065 and inspect a temporary database/backup payload for absence of fetched history.

### JWD-013 - Execute an explicitly selected draft publication intent

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-012, JWD-063, JWD-064, JWD-089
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

Verification:

- Walk S1/S2/S9 from the specification; use synthetic Jira first.
- Run the full configured quality gate and attach redacted native evidence.

## 3 - Persistent timer and Windows lifecycle

### JWD-016 - Build the persistent Rust timer state machine

- Release / kind: MVP / feature
- Dependencies: JWD-015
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

Verification:

- Walk S3/S4 on the built Windows artifact.
- Run full quality gate.

## 4 - Pending maintenance, conflicts and transitions

### JWD-026 - Create bulk drafts and publish with bounded per-item outcomes

- Release / kind: MVP / feature
- Dependencies: JWD-020, JWD-063, JWD-065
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
- Dependencies: JWD-020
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
- Dependencies: JWD-066, JWD-092, JWD-020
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
- Dependencies: JWD-021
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

Verification:

- Walk S5 using a synthetic Jira server; separately authorize live sandbox mutation checks.
- Run full quality gate.

## 5 - On-demand Summary and export

### JWD-030 - Load complete requested history ranges on demand

- Release / kind: MVP / feature
- Dependencies: JWD-007, JWD-008, JWD-028, JWD-066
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
- Requirements: FR-013, FR-014, NFR-004, NFR-006, FR-039, FR-038, FR-040, NFR-014, NFR-015
- Surface: Desktop: Summary > List
- Deliverable: React Summary combining durable unpublished work and on-demand in-memory Jira records, with explicit scope/completeness and last-refresh state.
- Gate: Standard owner review and required checks.

Acceptance:

- Rust merges local-only/unpublished work with verified-user remote records by trusted connection/remote identity, using active pending overlays once and never counting receipt rows as work.
- Unknown creates without a reliable remote match remain separately labelled Needs checking; their minutes are not silently added to verified combined totals.
- Show complete combined totals only for successfully fetched coverage. Jira failure/offline mode shows Local entries only; Jira history unavailable, with unpublished/local-only entries still usable.
- Preserve focus while loading, filtering and retrying; refresh makes zero mutations. Existing Jira edits/deletions appear on the next successful on-demand read.
- Record representative production UI/resource measurements; no full ledger is repeatedly copied through IPC for display ticks.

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
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.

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
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.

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
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Request the independent heatmap window on demand into bounded memory; do not turn navigation into persistent history import or background polling.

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
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Provider-wide totals require a successful on-demand read; unavailable totals are labelled unavailable rather than inferred from local drafts.

Verification:

- Exercise report with issue totals larger than selected-period worklogs.
- Verify labels and zero-estimate handling through the UI.

### JWD-036 - Export selected-period CSV through Rust and a native dialog

- Release / kind: MVP / feature
- Dependencies: JWD-031
- Requirements: FR-016, NFR-003, FR-039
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

Verification:

- Save CSV from Summary, inspect selected fixtures and cancellation behavior.
- Test quotes/newlines/formula-leading values, denied path input and file errors.

### JWD-037 - Walk through Summary scopes and exports

- Release / kind: MVP / test
- Dependencies: JWD-032, JWD-033, JWD-034, JWD-035, JWD-036
- Requirements: FR-013, FR-014, FR-015, FR-016, NFR-007, FR-038, FR-039, NFR-015
- Surface: Desktop: Summary and saved CSV
- Deliverable: Phase 4 evidence for S6 using real date controls, view switching and exported files.
- Gate: Owner accepts metrics/scoping and actual export behavior.

Acceptance:

- All views reconcile to their documented scope across UTC, Colombo and a DST fixture.
- List/grid/create/maintenance remain connected and keyboard usable.
- CSV is opened and inspected as a real saved artifact.
- Include local work and connection filters where applicable; preserve explicit provider-wide scope for external estimates and do not duplicate linked records.
- Walk online combined reports, offline local-only reports/CSV, remote edits/deletions, partial coverage and unknown identities without permanent history rows.

Verification:

- Walk S6 on the native artifact, including partial-load recovery.
- Run full quality gate and record the exported file checksum.

## 6 - Personal tools, backups and data lifecycle

### JWD-038 - Persist and edit per-issue notes

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-017, NFR-008, FR-023, FR-027
- Surface: Desktop: Issue inspector > Notes
- Deliverable: Profile-owned local project/task notes and connection-scoped external-item notes, with durable save/error states.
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
- Bind legacy issue-key notes files to an explicitly selected connection; never merge equal keys from different accounts. Version any local-ID-aware notes extension separately.

Verification:

- Import fixtures/reference-notes.txt, export and reimport through native dialogs.
- Exercise malformed input, missing linked file, denied writes and cancellation.

### JWD-040 - Create and apply reusable worklog templates

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018, FR-023, FR-024, FR-025
- Surface: Desktop: Templates
- Deliverable: Rust template CRUD plus apply-to-reviewed-log workflow.
- Gate: Standard owner review and required checks.

Acceptance:

- Create/update templates for local/unassigned or externally linked work using the shared validator.
- Applying a template opens review without saving or publishing; missing external items resolve only within their verified connection.
- Deletion/cancellation preserves unrelated records and the active timer; templates survive restart.

Verification:

- Create/apply/edit/delete a synthetic template through the UI.
- Verify stale/missing issue and lookup failure handling.

### JWD-041 - Reopen recent issues through the issue service

- Release / kind: MVP / feature
- Dependencies: JWD-037
- Requirements: FR-018, FR-023, FR-027
- Surface: Desktop: Issues > Recent issues
- Deliverable: Bounded, deduplicated recent issue history with Rust-owned persistence and lookup.
- Gate: Standard owner review and required checks.

Acceptance:

- Keep bounded, deduplicated recent local tasks and external items with explicit connection identity.
- A successful local draft save updates recency; cancellation does not publish or change unrelated recents.
- Resolve external cache misses within the correct connection; offline local shortcuts remain keyboard reachable.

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
- Expose local quick-entry/project/task actions and connection-qualified external items; applying actions never bypasses local review or explicitly selected publication.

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
- Preferences survive restart. Reporting timezone/daily target/weekend rule are profile-wide; connection-specific API metadata cannot redefine the combined personal calendar.

Verification:

- Change each preference in Settings and inspect corresponding UI behavior after restart.
- Test timezone boundary and target validation failures.

### JWD-070 - Create encrypted automatic local backups

- Release / kind: MVP / feature
- Dependencies: JWD-038, JWD-040, JWD-041, JWD-043, JWD-069
- Requirements: FR-031, NFR-008, NFR-012, FR-043, FR-037, FR-038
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

Verification:

- Exercise backup status, disk-full, locked-key and interrupted-write scenarios.
- Decrypt/inspect a synthetic snapshot through the established-library integration harness; verify durable local records and absence of transient history. Native restore UI is accepted in JWD-072.

### JWD-071 - Export password-protected portable backups

- Release / kind: MVP / feature
- Dependencies: JWD-070
- Requirements: FR-032, NFR-012
- Surface: Desktop: Settings -> Backups -> Export encrypted backup
- Deliverable: Native-dialog export of a versioned encrypted workspace archive using a separately entered backup password.
- Gate: Standard owner review and required checks.

Acceptance:

- Confirm a user-chosen backup password for export; never persist/log it or send it to a provider.
- Include local data, pending changes and publication references; exclude connection tokens, OS keys and app-unlock material.
- Show success only after encryption finalization and durable file completion; cancelled/failed exports leave no successful-looking artifact.
- Manual export remains available with automatic frequency Never and excludes memory-only Jira history. Older exported drafts are not evidence that their remote work was never published.

Verification:

- Export synthetic data, inspect that payload metadata/content are encrypted, and restore on a clean test profile.
- Test cancellation, unwritable paths and interrupted output.

### JWD-072 - Validate and safely restore encrypted backups

- Release / kind: MVP / feature
- Dependencies: JWD-071
- Requirements: FR-033, NFR-008, NFR-012
- Surface: Desktop: Settings -> Backups -> Restore and review
- Deliverable: Password/decryption validation, import preview and recoverable workspace replacement without automatic remote writes.
- Gate: Standard owner review and required checks.

Acceptance:

- Wrong password, corrupt payload, invalid references, traversal and unsupported schemas cannot change the live workspace.
- Take an encrypted recovery snapshot before replacement; preserve data if restore is interrupted.
- Restore connections as disconnected; require identity-matched reconnection and fresh preflight. Preserve unknown operations without replay, and never resume a restored timer silently.
- Never is not silently overridden: offer an explicitly approved one-off encrypted recovery copy before replacement, or cancel safely if no approved recovery point is available.
- Restore provider-bound pending drafts into a held Needs checking state until remote reconciliation, including apparently unsent drafts from a snapshot predating later publication.

Verification:

- Walk same-device and clean-profile restores plus every rejection path.
- Record zero outbound mutations during export/restore/reconnection.

### JWD-044 - Disconnect connections and erase local data without losing unrelated work

- Release / kind: MVP / feature
- Dependencies: JWD-038, JWD-040, JWD-041, JWD-043, JWD-061, JWD-072
- Requirements: FR-020, NFR-003, NFR-004, NFR-008, FR-021, FR-027, FR-031, FR-033, NFR-013
- Surface: Desktop: Settings > Disconnect and Erase local data
- Deliverable: Distinct disconnect/erase workflows, credential cleanup and generation-safe cross-window invalidation.
- Gate: Standard owner review and required checks.

Acceptance:

- Disconnect removes only the selected connection token, advances generation, clears its memory-only history, and retains its unpublished work, minimal receipts and other connections.
- Explain pending/Needs checking operations before removal; never retarget saved changes to another identity or delete remote records.
- Explicit local erasure handles owned data/backups/keys according to BACKUP_RECOVERY, reports partial cleanup, and preserves manual backup/CSV/notes exports.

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
- Dependencies: JWD-045, JWD-070, JWD-071, JWD-072
- Requirements: FR-017, FR-018, FR-019, FR-020, NFR-006, NFR-007, FR-031, FR-032, FR-033, NFR-012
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
- Dependencies: JWD-046
- Requirements: NFR-003, NFR-007, FR-028, NFR-010, NFR-011, NFR-012, NFR-013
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
- Dependencies: JWD-046, JWD-072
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

### JWD-049 - Prepare and install a Windows NSIS candidate

- Release / kind: MVP / release
- Dependencies: JWD-047, JWD-048, JWD-073
- Requirements: NFR-002, NFR-007, NFR-011
- Surface: Windows: NSIS installer and installed application
- Deliverable: Product icon/identifier, NSIS configuration and clean-machine install/upgrade/uninstall evidence.
- Gate: Owner accepts the API-token distribution evidence from JWD-073, product license, final identifiers and installer/signing plan before a public candidate. No hosted auth service or OAuth may be silently added.

Acceptance:

- Bundling is explicitly enabled only after readiness and packaging review.
- A clean Windows machine launches the installed app and handles WebView2 prerequisites.
- Signing/public update channels remain gated; uninstall data behavior is explicit.
- Update the packaging command/configuration deliberately to produce NSIS; the starter desktop:build --no-bundle command alone cannot produce installer evidence.

Verification:

- bun run desktop:build
- Install/upgrade/uninstall the NSIS artifact on a clean Windows test system and inspect retained data.

### JWD-050 - Run release acceptance against synthetic and sandbox Jira

- Release / kind: MVP / test
- Dependencies: JWD-049
- Requirements: NFR-004, NFR-005, NFR-006, NFR-007, FR-021, FR-022, FR-023, FR-024, FR-025, FR-026, FR-027, FR-029, FR-030, FR-031, FR-032, FR-033, FR-034, FR-035, NFR-010, NFR-011, NFR-012, NFR-013, FR-037, FR-038, FR-039, FR-040, FR-041, FR-042, FR-043, FR-044, FR-045, NFR-014, NFR-015
- Surface: Windows release candidate and authorized Jira sandbox
- Deliverable: Scenario-complete native acceptance and separately authorized live Jira compatibility evidence.
- Gate: Unverified live compatibility cannot be declared PASS or silently waived.

Acceptance:

- Exercise S0-S11 on the native artifact, including per-entry confirmations, memory-only history, local-only CSV, receipt cleanup, Needs checking, Never/daily/three-backup settings, and Quit choices.
- Live writes use an owner-selected disposable Jira sandbox only with explicit test authorization; any exception needs a release decision.
- No test-only webview automation backend ships in production; record actual resource measurements and disposition of unmet performance targets.

Verification:

- Execute the native E2E suite and manual high-DPI/keyboard/sleep scenarios.
- Run the owner-approved sandbox script and record redacted IDs/outcomes; otherwise mark live compatibility NOT RUN.

### JWD-051 - Walk through final release readiness and hand off

- Release / kind: MVP / release
- Dependencies: JWD-050
- Requirements: NFR-007, NFR-008, NFR-011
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

## 8 - Optional desktop and authentication expansion

### JWD-052 - Gate any optional automatic publication proposal

- Release / kind: LATER / spike
- Dependencies: JWD-051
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
- Dependencies: JWD-051
- Requirements: LFR-002
- Surface: Desktop: Setup > approved authentication mode
- Deliverable: A separate authentication adapter with provider registration, host policy and expiry/reconnection UX.
- Gate: Owner approves provider registration and any required hosted authentication boundary before implementation; local-only data remains the default.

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

### JWD-056 - Add optional global shortcuts and launch-at-login

- Release / kind: LATER / feature
- Dependencies: JWD-051
- Requirements: LFR-009
- Surface: Desktop: Settings > Desktop integration and tray
- Deliverable: Explicit desktop convenience settings behind OS adapters.
- Gate: Standard owner review and required checks.

Acceptance:

- MVP tray close/quit behavior already exists through JWD-074 and is retained.
- No startup registration or global shortcut is enabled without explicit user choice.
- Disabling/uninstalling removes only owned registrations.

Verification:

- Exercise opt-in/disable/conflict/uninstall paths on Windows.
- Verify main/floating/tray timer state convergence.

### JWD-057 - Walk through the owner-selected expansion scope

- Release / kind: LATER / test
- Dependencies: JWD-052, JWD-053, JWD-054, JWD-055, JWD-056
- Requirements: LFR-008, LFR-002, LFR-003, LFR-004, LFR-009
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

## 9 - Android application (later)

### JWD-075 - Prove the Android target and native adapter boundaries

- Release / kind: LATER / spike
- Dependencies: JWD-051, JWD-059, JWD-072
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
- Dependencies: JWD-075
- Requirements: LFR-006, FR-021, FR-023, FR-024, NFR-009
- Surface: Android: workspace -> Quick entry -> local save
- Deliverable: Android profile/storage/credential adapters and a touch-first local-entry vertical slice.
- Gate: Standard owner review and required checks.

Acceptance:

- Create and reopen a device-local profile with zero providers.
- Create local projects/tasks and unassigned drafts offline through the shared Rust use cases.
- Verify OS storage, interruption recovery, touch navigation and screen-reader labels.

Verification:

- Exercise first launch, local save and restart on Android.
- Run shared domain tests and platform storage/lock checks.

### JWD-077 - Adapt timer lifecycle and controls for Android

- Release / kind: LATER / feature
- Dependencies: JWD-076, JWD-019
- Requirements: LFR-006, FR-011, FR-012, NFR-009
- Surface: Android: Timer and lifecycle recovery
- Deliverable: Mobile timer controls and lifecycle recovery using the shared persistent session model.
- Gate: Standard owner review and required checks.

Acceptance:

- Start/pause/review/save local time without assuming continuous webview/background execution.
- Handle OS suspension, process termination and clock discontinuities without duplicate sessions or lost pause state.
- Use platform-appropriate notifications/controls and permissions; do not promise desktop floating-window/tray behavior.

Verification:

- Exercise background/foreground, lock, OS termination and restart on Android.
- Verify no publication occurs from timer recovery.

### JWD-078 - Connect providers and publish reviewed work on Android

- Release / kind: LATER / feature
- Dependencies: JWD-077, JWD-065, JWD-068
- Requirements: LFR-006, FR-025, FR-026, FR-027, FR-030, FR-037, FR-038, FR-039, FR-040, FR-041
- Surface: Android: Connections -> Work -> Pending changes
- Deliverable: Mobile connection, issue lookup and pending-change/conflict review through existing Rust provider contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Connect multiple verified accounts with the authentication modes approved for this release.
- Review and publish selected work; editing/importing never silently sends mutations.
- Resolve conflicts and unknown outcomes with the same service semantics and separate per-device local state.
- Preserve per-entry confirmations, confirmed-payload cleanup/minimal receipts, Needs checking recovery and on-demand memory-only history with labelled offline local-only reporting.

Verification:

- Walk connect/find/save/publish/conflict using a synthetic provider on Android.
- Run provider/IPC isolation and revision tests.

### JWD-079 - Exchange encrypted backups and files on Android

- Release / kind: LATER / feature
- Dependencies: JWD-078, JWD-072
- Requirements: LFR-006, FR-031, FR-032, FR-033
- Surface: Android: Settings -> Backups; Notes / CSV export
- Deliverable: Mobile document-picker/secure-storage integration for established backup, restore, notes and CSV contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Export/restore portable encrypted data using the same supported schema and backup password.
- Reconnect accounts after restore and retain zero automatic mutation behavior.
- Handle platform file permissions, cancellation and interrupted output without data loss.

Verification:

- Exchange a synthetic password-protected backup between Windows and Android.
- Test wrong passwords, permissions and cancellation through native file selection.

### JWD-080 - Walk through Android feature parity and release readiness

- Release / kind: LATER / release
- Dependencies: JWD-079, JWD-046, JWD-050
- Requirements: LFR-006, NFR-007, NFR-009, NFR-011
- Surface: Android: installed candidate scenario walkthrough
- Deliverable: Observed mobile parity matrix and a reviewed Android release candidate with remaining platform differences disclosed.
- Gate: Owner reviews target-specific parity, distribution and recovery evidence before publication.

Acceptance:

- Exercise every applicable reference and local-first scenario, including Summary, templates, notes, shortcuts equivalents and accessibility.
- Resolve missing mobile surfaces before acceptance; shared unit tests alone are insufficient.
- Review platform distribution/signing/provider requirements and local-data behavior; publishing needs separate owner authorization.

Verification:

- Use a clean Android install for the full scenario walkthrough and upgrade/restore rehearsal.
- Record artifact hashes, target versions and actual PASS/FAIL/NOT RUN.

## 10 - iOS application (later)

### JWD-081 - Prove the iOS target and native adapter boundaries

- Release / kind: LATER / spike
- Dependencies: JWD-051, JWD-059, JWD-072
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
- Dependencies: JWD-081
- Requirements: LFR-007, FR-021, FR-023, FR-024, NFR-009
- Surface: iOS: workspace -> Quick entry -> local save
- Deliverable: iOS profile/storage/credential adapters and a touch-first local-entry vertical slice.
- Gate: Standard owner review and required checks.

Acceptance:

- Create and reopen a device-local profile with zero providers.
- Create local projects/tasks and unassigned drafts offline through the shared Rust use cases.
- Verify OS storage, interruption recovery, touch navigation and screen-reader labels.

Verification:

- Exercise first launch, local save and restart on iOS.
- Run shared domain tests and platform storage/lock checks.

### JWD-083 - Adapt timer lifecycle and controls for iOS

- Release / kind: LATER / feature
- Dependencies: JWD-082, JWD-019
- Requirements: LFR-007, FR-011, FR-012, NFR-009
- Surface: iOS: Timer and lifecycle recovery
- Deliverable: Mobile timer controls and lifecycle recovery using the shared persistent session model.
- Gate: Standard owner review and required checks.

Acceptance:

- Start/pause/review/save local time without assuming continuous webview/background execution.
- Handle OS suspension, process termination and clock discontinuities without duplicate sessions or lost pause state.
- Use platform-appropriate notifications/controls and permissions; do not promise desktop floating-window/tray behavior.

Verification:

- Exercise background/foreground, lock, OS termination and restart on iOS.
- Verify no publication occurs from timer recovery.

### JWD-084 - Connect providers and publish reviewed work on iOS

- Release / kind: LATER / feature
- Dependencies: JWD-083, JWD-065, JWD-068
- Requirements: LFR-007, FR-025, FR-026, FR-027, FR-030, FR-037, FR-038, FR-039, FR-040, FR-041
- Surface: iOS: Connections -> Work -> Pending changes
- Deliverable: Mobile connection, issue lookup and pending-change/conflict review through existing Rust provider contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Connect multiple verified accounts with the authentication modes approved for this release.
- Review and publish selected work; editing/importing never silently sends mutations.
- Resolve conflicts and unknown outcomes with the same service semantics and separate per-device local state.
- Preserve per-entry confirmations, confirmed-payload cleanup/minimal receipts, Needs checking recovery and on-demand memory-only history with labelled offline local-only reporting.

Verification:

- Walk connect/find/save/publish/conflict using a synthetic provider on iOS.
- Run provider/IPC isolation and revision tests.

### JWD-085 - Exchange encrypted backups and files on iOS

- Release / kind: LATER / feature
- Dependencies: JWD-084, JWD-072
- Requirements: LFR-007, FR-031, FR-032, FR-033
- Surface: iOS: Settings -> Backups; Notes / CSV export
- Deliverable: Mobile document-picker/secure-storage integration for established backup, restore, notes and CSV contracts.
- Gate: Standard owner review and required checks.

Acceptance:

- Export/restore portable encrypted data using the same supported schema and backup password.
- Reconnect accounts after restore and retain zero automatic mutation behavior.
- Handle platform file permissions, cancellation and interrupted output without data loss.

Verification:

- Exchange a synthetic password-protected backup between Windows and iOS.
- Test wrong passwords, permissions and cancellation through native file selection.

### JWD-086 - Walk through iOS feature parity and release readiness

- Release / kind: LATER / release
- Dependencies: JWD-085, JWD-046, JWD-050
- Requirements: LFR-007, NFR-007, NFR-009, NFR-011
- Surface: iOS: installed candidate scenario walkthrough
- Deliverable: Observed mobile parity matrix and a reviewed iOS release candidate with remaining platform differences disclosed.
- Gate: Owner reviews target-specific parity, distribution and recovery evidence before publication.

Acceptance:

- Exercise every applicable reference and local-first scenario, including Summary, templates, notes, shortcuts equivalents and accessibility.
- Resolve missing mobile surfaces before acceptance; shared unit tests alone are insufficient.
- Review platform distribution/signing/provider requirements and local-data behavior; publishing needs separate owner authorization.

Verification:

- Use a clean iOS install for the full scenario walkthrough and upgrade/restore rehearsal.
- Record artifact hashes, target versions and actual PASS/FAIL/NOT RUN.
