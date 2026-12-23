# Architecture

## Current baseline versus intended product

The baseline has two Rust workspace members, a Tauri metadata command and a new TypeScript diagnostic screen. There is no implemented Jira client, database, credential adapter, timer or reporting service. The following product architecture is the implementation target, owned by named tasks.

```mermaid
flowchart TD
  UI["New presentation-only webview"] --> IPC["Narrow Tauri commands and events"]
  IPC --> APP["Rust application use cases"]
  APP --> CORE["Pure Rust business rules"]
  APP --> JIRA["Jira adapter: reqwest / Tokio"]
  APP --> DB["Local repositories: rusqlite / SQLite"]
  APP --> CLOCK["Injected clock and lifecycle adapter"]
  JIRA --> CRED["Credential port / Windows Credential Manager"]
  JIRA --> CLOUD["Validated Jira Cloud HTTPS API"]
  APP --> EVENTS["Revisioned state snapshots/events"]
  EVENTS --> IPC
```

## Boundaries and ownership

- `crates/worklog-core` begins dependency-free. Add pure duration/range/estimate/timer rules and application-facing ports only when tasks require them. It must not depend on Tauri, Windows APIs or UI types.
- `src-tauri` is the composition root: app-data location, credential/file/window adapters, native networking/runtime and command registration. Concrete application/infrastructure modules are planned, not empty fake implementations.
- `frontend/src/bridge.ts` is the IPC adapter; screens render typed DTOs and send commands. Rust supplies authoritative validation, sort/filter results, date keys, totals, formatted duration/date labels where needed and export content. Local search-field/focus/open-dialog state remains presentation state.
- A secondary timer window subscribes to one core-owned session with monotonically increasing revisions. It never owns a second timer or uses browser storage as synchronization.

The installed application contains no HTTP listener or generic Jira relay. Browser CORS does not apply to Rust's direct outbound HTTP client. The development-only Vite listener remains loopback-bound and is absent from packaged execution.

## User-to-storage vertical slice

Phase 1 connects Setup to Rust verification, OS credentials and SQLite; Issues calls paginated Jira search; Log work validates a date/duration, persists an operation intent, performs one bounded mutation and returns a typed outcome. The UI reflects confirmed/failed/unknown and refreshes only after a confirmed save. This full path is exercised by JWD-015 before the timer is expanded.

## State and concurrency

One application state owns repositories, account context, cancellation/generation state, timer and native tasks. Database access uses short transactions through a dedicated blocking boundary; SQLite work must not block the async runtime or UI thread. Never hold an application mutex across a network await. Bound reads/bulk writes; serialize conflicting same-issue estimate-changing operations or explicitly reconcile stale Jira totals.

Account changes/erase first advance a generation and invalidate work, then remove owned local records/credentials. Late responses check the generation before any cache/DB/event write. A complete-month marker is committed only after all pages/issues succeed.

## Data, errors and recovery

Jira remains authoritative for issues/worklogs; SQLite stores local tools, read snapshots, timer and mutation journal. OS storage holds tokens. An intent/outcome journal explains interrupted operations, not an automatic retry queue. Unknown remote outcomes require explicit reconciliation; this application cannot guarantee exactly-once Jira mutation.

DTOs have schema versions and bounded fields. Errors carry a stable code, safe user message, correlation ID and outcome/retry guidance; raw HTTP bodies and tokens never cross IPC. UI overlays own focus and display errors without blocking system/browser dialogs.

## Alternatives and portability

Rust + Iced would remove the webview but needs separate feasibility for this grid/report-heavy UI. The owner selected Rust + Tauri; business rules remain in an independent crate so the UI choice can change. A single process with clear modules and background tasks is simpler than adding local microservices or a Windows service. No always-running service is required to reconstruct an elapsed timer from persisted timestamps.

Cross-platform work replaces credentials, paths, dialogs, startup integration and packaging. It still requires per-OS verification; portability of Rust source is not evidence that a package works.

See [contracts](INTERFACE_CONTRACTS.md), [data model](DATA_MODEL.md), [security](SECURITY_PRIVACY.md) and [reference rules](REFERENCE_BUSINESS_RULES.md).
