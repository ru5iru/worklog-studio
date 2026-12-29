# Worklog Studio architecture

## Actual code and target

Purpose: describe runtime boundaries and target design. Update when: a component, contract, data flow or UI composition boundary changes.

At inspected base 7bcdf16, React/Rust/SQLite/OS foundations, Jira/publication, timer/maintenance, reference styling, Summary/export and notes/templates/recents exist. [CURRENT_STATE.md](CURRENT_STATE.md) owns the implementation inventory and remaining work. JWD-132..138 are planned corrective changes; this revision changes no runtime behavior.

~~~mermaid
flowchart TD
  UI["React / TypeScript presentation"] --> IPC["Typed Tauri commands and revisioned events"]
  IPC --> APP["Rust application use cases"]
  APP --> CORE["Portable worklog / timer / range rules"]
  APP --> DB["SQLite: unpublished work, active changes, minimal receipts, local tools"]
  APP --> MEM["Bounded session memory: requested Jira history and coverage"]
  APP --> PORT["Capability-aware bundled provider interface"]
  PORT --> JIRA["Jira adapter: direct reviewed HTTPS"]
  APP --> OS["Credentials, verification, files, single-instance, windows / lifecycle"]
  APP --> BACKUP["Encrypted local snapshot / manual export / validated restore"]
  DB --> BACKUP
~~~

The database-to-backup edge intentionally excludes memory-only history. Explicit CSV is a separate user-directed export and can include the selected fetched history.

## Boundaries and stack

Keep the Rust/Tauri/SQLite direction and existing React + TypeScript/Vite implementation. Shared semantic tokens and presentation primitives follow [STYLE_GUIDE.md](STYLE_GUIDE.md); [DESIGN.md](DESIGN.md) maps reference wireframes to Studio routes. JWD-126/127 own reviewed font/icon dependency changes during implementation; this revision changes no manifest/lockfile. Visual adoption does not move business logic into React.

The portable core defines neutral IDs/entities, validation, timer/range/reporting transformations and ports. It imports no Tauri, Windows APIs, DOM, SQLite connections or Jira JSON. Cohesive native application modules coordinate transactions, providers, generations and outcomes; split crates only for actual dependency needs. Tauri composes OS adapters and narrow use cases.

React manages form text, focus, selection, overlays and rendering. Rust owns authoritative validation, filters/aggregates/ranges, credentials, HTTP, durable state and export content. Give views bounded result DTOs and scoped subscriptions; a timer tick must not reload a complete history or rerender unrelated screens. No generic HTTP/SQL/filesystem/shell IPC, remote executable UI assets, installed-app HTTP server or browser proxy is needed.

## Data authority

SQLite owns local-only entries, unpublished creates, staged changes and unresolved payloads. Jira owns confirmed published worklogs. After confirmation, one local transaction records the minimal receipt/associations and removes completed worklog, base/conflict and operation bodies. Do not move the same payload into another durable table.

Existing history is read on demand into bounded native session memory. Reports combine that history with local work using connection-scoped IDs and active-change overlays once. Receipt rows are identity/outcome metadata, never counted worklog rows. Pending known-ID edits replace the remote contribution; pending deletion/split effects are explicit. Unknown creates with no reliable match are shown separately as uncertain rather than silently added twice.

Persist a remote base only when the user explicitly stages a change that needs it. That active payload survives restart until resolution. Local notes/projects/tasks and remote-to-local associations can survive cleanup without retaining published duration, text or full snapshots.

## Milestones and ownership

Phase 0 proves native compilation, credential/window boundaries and established backup/key feasibility. Phase 1 delivers local profile -> project/task or unassigned entry -> Rust validation -> SQLite -> saved list/daily total -> restart. JWD-090 is the offline walkthrough; Jira tasks depend on its acceptance.

JWD-087 establishes React and JWD-089 establishes one app instance before storage and publication services. Duplicate launch focuses the existing app, including when hidden in the tray, without bypassing its lock. A durable atomic claim also prevents concurrent sends of one entry revision; a window guard alone is insufficient.

Phase 2 adds two verified connections, per-entry confirmation, confirmed cleanup/receipt, temporary readback and guided Needs checking recovery. JWD-066 is a transient reader, not a historical importer, and directly precedes its first UI caller JWD-065. JWD-015 verifies this native path before timer expansion. Later phases widen parity. New style tasks JWD-126 through JWD-131 precede phase-5 Summary; completed phases remain accepted history. JWD-073 independently assesses authentication applicability before public release and is not an ancestor of local/product development.

## Publication and recovery

Save never writes to a provider. A final confirmation binds one entry's exact revision, changes, connection, target and attempt. Bulk publication collects individual approvals; unapproved entries cannot send. For a split, obtain separate approvals for both affected entries before sending either ordered step. A later retry needs new approval; no automatic write retry, including after a known rate-limit rejection.

Persist and claim the intent before send. Outcomes are confirmed, known rejected, conflict or unknown. Any possibly applied send lacking confirmation becomes Needs checking, including timeout, connection loss, crash or cancellation after send. Keep the full unresolved draft/operation and known step IDs. A definite pre-send failure stays unsent; a definite provider rejection keeps a retryable draft with its error. A confirmed mutation remains confirmed when readback fails.

Guided recovery reads recent remote candidates into memory. Use known remote IDs or a supported operation marker as evidence when available; never automatically identify a worklog by similar description/time/duration. Explicitly linking a supported matching record completes the same receipt/cleanup transaction without a mutation. Unclear cases remain unresolved; an explicit not-applied resolution returns to normal per-entry review. No exactly-once claim or destructive split compensation.

Fresh conflict preflight compares an active staged base and latest provider state. Recheck after resolution; serialize our own same-connection/issue mutations. APIs without conditional writes still permit an external race. Explicit status transitions use separate confirmation and do not hitchhike on worklog Publish.

## Reads, performance and invalidation

Fetch selected report ranges on opening the report, explicit refresh or affected confirmed publication; show last-success time and scope. There is no periodic background/tray Jira history polling. Complete a requested source/month only after all required pages/items succeed. Preserve read retry/pagination rules and the provisional global ceiling of four reads/writes and one month at a time.

Remote history and completion/progress indexes stay in memory. Large ranges use measured bounded collections, progress/cancellation and honest incomplete results; never silently truncate. Rust supplies windowed view DTOs. When requested Jira coverage is unavailable, default to labelled local-only results/CSV rather than a misleading complete zero. The heatmap requests its separate range; Jira-wide estimates keep their separate scope.

Connection generation/cancellation checks prevent late workers repopulating cleared memory or modifying another identity. Lock/disconnect/erase/quit purge applicable transient history and sensitive events. Cleanup after an already-sent operation must preserve or explicitly reconcile its durable uncertainty; suppressing UI events cannot discard the only outcome evidence.

Measure production Windows startup, idle CPU/RAM, local-save/list response and large-history/backup workloads. JWD-090 records the first local baseline; JWD-037/JWD-050 widen it. Hardware, dataset, build mode, observations and proposed budgets are evidence. No unmeasured performance promises.

## Timer, backup and platforms

One Rust session supplies main/floating/tray snapshots. Derive elapsed time from persisted timestamps and pauses; UI ticks only render readings. Close hides to tray. Active-session Quit offers Save locally and quit, Pause and quit, or Cancel; failed local save retains the timer/app and successful save never publishes. Sleep-gap decisions apply once and differ from screen lock/inactivity.

Backups default to Daily with three successful automatic copies; frequency/retention are configurable and Never disables automatic creation. Manual encrypted export remains available. Payloads contain only durable local data and exclude transient history, tokens and device keys. Earlier snapshots can retain former drafts until rotation; restore holds old provider-bound drafts for reconciliation before any confirmed send. See [backup/recovery](BACKUP_RECOVERY.md).

Mobile reuses the portable core and provider use cases with native credential/file/lifecycle adapters and explicit suspension/restart evidence. Windows tray/floating behavior is not assumed on mobile. Android/iOS remain later; iOS requires its own macOS/Xcode build evidence. No cross-device application sync is introduced.

See [data model](DATA_MODEL.md), [provider API](PROVIDER_API.md), [IPC](INTERFACE_CONTRACTS.md), [security](SECURITY_PRIVACY.md) and [decisions](DECISIONS.md).

## Planned architecture views

The overview above is a target sketch, not the complete design pack. [DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) assigns context/container G01, components/packages G03, domain G04, trust flows G08 and runtime/delivery G17, with scenario/state/data views alongside them. JWD-111 reviews cross-view consistency before product modeling. Runtime/schema/interface changes update the diagrams in the same task; JWD-112 reconciles the implemented Windows views before the release candidate. Actual native evidence remains separate.

## Native development environment

Owner-approved [ADR-0011](adr/0011-ci-build-and-local-runtime.md) separates the Windows CI build host from this standard-user editing/runtime-test client, which has no MSVC/SDK. Both exact-candidate workflows and local execution of the verified private native artifact remain required per [NATIVE_READINESS.md](NATIVE_READINESS.md). This engineering arrangement does not add a hosted application service or alter the Rust/webview runtime boundary. Actual setup evidence lives in [JWD-001](evidence/JWD-001.md).

## Planned corrective presentation boundaries

JWD-132..138 retain the architecture above; [DESIGN.md](DESIGN.md) and [STYLE_GUIDE.md](STYLE_GUIDE.md) own composition and acceptance. Shared overlay lifetime/focus and dirty editor state are presentation concerns. Note writes remain native and scoped to the original profile/connection/issue; asynchronous responses cannot replace another editor. A context change waits for explicit Save/Discard/Cancel where it would lose edits.

JWD-133 obtains current time/date and validated zone through the native clock/OS boundary and carries the selected report zone explicitly into local entry. Maintenance staging preserves intended source instants and uses reviewed native context rather than fixed date/time payloads. Use or extend narrow typed commands only as actually required; specify bounded DTO/error/fallback behavior in INTERFACE_CONTRACTS before implementation. Rust remains authoritative for range/date conversion and saved instants; React may format returned timestamps. JWD-043 subsequently supplies durable preference values through the same boundary.

JWD-137 coordinates native client/minimum geometry with compact webview content, preserving the floating capability allowlist and the one Rust timer. Removing product ACL diagnostics does not remove capability-denial tests. No webview filesystem/network/credential access, generic window relay, provider mutation, database migration or new dependency is approved by this plan. Implementing tasks update actual affected interaction/lifecycle diagrams and reviewed contracts when necessary; no diagram status is advanced here.

## Isolated prototype boundary and development gate

The owner added prototype-first NFR-022. JWD-139..150 authors the review-only HTML artifact specified by PROTOTYPE_PLAN; it is not imported by React, bundled into the app or exposed through Tauri capabilities. Precomputed fixture navigation simulates states without provider requests, native IPC, credential/file access, durable browser storage or a second business-rule implementation.

JWD-150 requires explicit approval of an exact artifact and implementation-delta review before any of the 43 prior TODO tasks resumes. Existing DONE architecture and safety behavior remain unchanged. Prototype OS handoffs, backup/password outcomes and timer/restore snapshots do not prove native/platform/security correctness. Actual implementing tasks retain narrow typed Rust services, full native acceptance and affected diagram maintenance.
