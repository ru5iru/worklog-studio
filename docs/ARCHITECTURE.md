# Worklog Studio architecture

## Observed baseline and intended system

The code currently contains metadata-only worklog-core, one Tauri bootstrap command and a presentation diagnostic screen. The architecture below is the implementation target, not a claim of working providers, persistence, backup encryption or mobile builds.

```mermaid
flowchart TD
  UI["Windows UI / later mobile UI"] --> IPC["Typed Tauri commands and events"]
  IPC --> APP["Rust application use cases"]
  APP --> CORE["Provider-neutral Rust worklog rules"]
  APP --> PORT["Capability-aware provider interface"]
  PORT --> JIRA["Bundled Jira adapter"]
  PORT --> FUTURE["Later service adapters"]
  JIRA --> REMOTE["Selected provider HTTPS APIs"]
  FUTURE --> REMOTE
  APP --> DB["Local SQLite ledger / pending changes / snapshots"]
  APP --> OS["OS credentials, verification, files and lifecycle"]
  APP --> BACKUP["Encrypted backup / validated restore"]
  OS --> WIN["Windows adapter first"]
  OS --> MOBILE["Android / iOS adapters later"]
```

## Boundaries

`crates/worklog-core` defines neutral IDs/entities, validation, timer/range/reporting rules, desired revisions and application-facing ports. It imports no Tauri, Windows APIs, DOM, SQLite connection types or Jira JSON. The native application layer coordinates those rules, repository transactions, provider adapters, revision/generation checks and outcomes. Start as cohesive Rust modules; split crates only when dependencies justify it.

`src-tauri` is the composition root and platform bridge. Provider adapters translate external representations, authentication, pagination and optional capabilities. SQLite implements local repositories; OS adapters implement credential protection, local verification, file selection, windows/tray and lifecycle. `frontend/src/bridge.ts` exposes narrow typed use cases. Frontend state is limited to input/focus/presentation; authoritative validation/filtering/aggregation/export content stays native.

There are two distinct API layers: application commands for the UI, and provider interfaces for integrations. Neither requires a local HTTP server. Rust makes direct HTTPS calls; the installed application has no generic relay, arbitrary fetch command or browser proxy. Vite is development-only and loopback-bound.

## Identity and local-first authority

One local profile owns local projects/tasks/worklogs and many connections. Each connection has a provider key, verified remote identity/site and OS credential reference. Display selection never becomes an ambient authorization source. Every use case resolves trusted profile/connection ownership; external IDs are always connection-scoped.

SQLite is authoritative for local drafts and desired changes. External services remain authoritative for their published records. Retain base snapshot, local working copy and latest remote snapshot separately while dirty. Successful publication records its remote ID/revision on the same local entry. Imports match that receipt so a local hour is never added a second time. Personal totals retain verified-user author filtering; other authors visible in issue inspection stay outside the personal counted ledger. Duplicate profile/provider/resource/user connections are detected. Independent records from distinct external accounts remain distinct worklogs; do not deduplicate by text/duration alone.

## First vertical slice

Phase 1 starts offline: local profile -> project/optional task or unassigned quick entry -> Rust validation -> SQLite local save -> restart/reopen. Then add two Jira connections, find an issue, bind a draft to one destination and explicitly publish selected entries. Show the returned receipt and refresh into the same ledger entry. JWD-015 exercises the entire native path before timer expansion. Zero-provider use must not redirect to Jira setup.

## Publishing and recovery

Local save stages desired state without external writes. Publish review binds exact entry revision, account/target and operation kind. Validate again in Rust, preflight published records, then persist a durable send intent before network I/O. Distinguish confirmed, known rejection and outcome unknown. A crash after send recovers as unknown; it does not replay. A follow-up refresh failure cannot undo a confirmed result.

Worklog edits/deletions/splits share this path. Before send, compare the available remote baseline or conditional version; a detected conflict requires user resolution. Recheck after resolution. Without provider conditional writes, preflight is best effort and another writer can still race; disclose this limitation and serialize our own same-connection/issue writes. Split is an ordered operation group, not an atomic remote transaction. Explicit issue status changes are separate online actions; they never hitchhike on a worklog Publish batch.

## Concurrency and invalidation

Do not block the async/UI thread with database/backup work or hold a mutex across network awaits. Use short transactions and a bounded blocking boundary. Apply global read/write ceilings and fair connection scheduling. Complete a connection/month only when every required request succeeded.

Each connection has a generation/cancellation boundary. Disconnect/erase advances it before credential removal and local state changes; late workers check it before persistence or events. Display account switches do not discard other connections or retarget records. Profile locking prevents sensitive commands/event content while a timer may remain active.

## Timer and platform isolation

One Rust-owned session per local device/profile supplies revisioned snapshots to main, floating and tray surfaces. Persist timestamps/pauses and derive elapsed time rather than counting UI ticks. Main close hides to tray; Quit is explicit. Detect sleep gaps and persist a once-only include/exclude decision. Screen lock, inactivity, application backgrounding and computer sleep are distinct events.

Mobile reuses domain and provider use cases, with touch layouts and native credential/file/lifecycle/notification adapters. Android/iOS may suspend execution; recovery uses persisted state. Desktop tray/floating-window behavior is replaced by appropriate mobile controls, selected at the target feasibility gate. iOS builds require macOS/Xcode. Mobile does not add cross-device synchronization: local drafts/notes/timers remain on each device, while service records can be fetched on either.

## Backup and alternatives

See [backup/recovery](BACKUP_RECOVERY.md) for encrypted snapshot/export/restore boundaries. Encryption uses an established format/library selected by JWD-069, never custom primitives. No product encryption implementation exists yet.

Bundled Rust adapters are the selected extension mechanism. Runtime plugins would add a separate distribution/trust/compatibility system; a universal no-code mapper cannot represent every provider's authentication, pagination or write semantics. Both are outside MVP. A single native process with modules and background tasks meets current scope; no microservice or Windows service is needed. Rust/Iced was considered as a no-webview alternative; the selected Tauri approach also supports later mobile targets while preserving native business rules.

See [provider API](PROVIDER_API.md), [data model](DATA_MODEL.md), [commands](INTERFACE_CONTRACTS.md), [security](SECURITY_PRIVACY.md) and [ADRs](DECISIONS.md).
