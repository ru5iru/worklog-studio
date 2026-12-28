# G01 — C4 Container and Runtime Boundaries (`DIAG-G01`)

- **Status:** `proposed` (authored by JWD-094; awaiting semantic baseline review in JWD-111 and later native implementation reconciliation).
- **Owner task:** `JWD-094` | **First consumers:** `JWD-002`, `JWD-058`, `JWD-059`
- **Requirements:** `NFR-001`, `NFR-002`, `NFR-003`, `NFR-009`, `NFR-010`, `NFR-014`, `NFR-016`
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0003](../adr/0003-windows-first-and-verification.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0006](../adr/0006-encrypted-local-and-portable-backups.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## Diagram

- Editable source: [g01-containers.mmd](g01-containers.mmd)
- Rendered SVG: [g01-containers.svg](g01-containers.svg)

![G01 C4 Container and Runtime Boundaries](g01-containers.svg)

## Clarification on C4 "containers"

In C4 notation, "containers" represent **independently deployable/runnable runtime and storage units** within the desktop installation — **not Docker containers, microservices, or remote cloud services**. Worklog Studio runs as one native Windows desktop process hosting WebView2 windows, an embedded SQLite file, and bounded in-process session memory.

## Historical starter snapshot and target model

- **Initial authoring snapshot (historical, not current):** `frontend/` is vanilla TypeScript diagnostics calling only `bootstrap_info`; `crates/worklog-core/` contains metadata constants; `src-tauri/` exposes only `bootstrap_info` with restrictive CSP and narrow capabilities. React (`JWD-087`), single-instance startup (`JWD-089`), SQLite (`JWD-007`), OS credentials (`JWD-003`), Jira networking (`JWD-008`), and backups (`JWD-069`) are not yet implemented.
- **Current implementation:** See [CURRENT_STATE.md](../CURRENT_STATE.md), TASKS.json and actual task records. The target model below is broader than implemented scope; this documentation clarification does not change diagram status or claim fresh runtime acceptance.
- **Proposed target (shown above):** Clean separation between presentation-only React webviews and native Rust authority, aligned with [ARCHITECTURE.md](../ARCHITECTURE.md).

## Text alternative and boundary mapping

| Container / external | Responsibility | Boundary / architecture reference |
| --- | --- | --- |
| **Planned React + TypeScript Webviews** | Main workspace and floating timer windows; owns form text, focus, overlays, and rendering only. | No direct HTTP, SQL, filesystem, shell, or credential persistence (`ADR-0001`, `ADR-0008`, `JWD-087`). |
| **Tauri 2 Native Host** | Window-specific capabilities, single-instance focus routing, tray lifecycle, typed IPC commands, and revisioned events. | Narrow typed IPC only; no generic relay (`ADR-0001`, `JWD-002`, `JWD-089`). |
| **Rust Application Services & Portable Core** | Authoritative validation, timer accounting, per-entry confirmation, atomic send claim, conflict/recovery, reporting, and backup orchestration. | `crates/worklog-core` imports no Tauri, Win32, SQLite, or Jira HTTP code (`ADR-0001`, `ADR-0004`). |
| **Local SQLite Database** | Durable local profile, projects/tasks, unpublished drafts, active staged/Needs checking payloads, minimal receipts, and notes/templates. | Confirmed publication atomically saves minimal receipt/associations and removes full completed payloads; zero passive history (`ADR-0002`, `ADR-0007`). |
| **Bounded Session Memory** | On-demand fetched Jira history, reconciliation candidates, last-refresh metadata, and generation-scoped report indexes. | Never written to SQLite or automatic backups; cleared on lock/disconnect/erase/quit (`ADR-0007`). |
| **Bundled Provider Adapter** | Direct reviewed HTTPS client for Jira; rejects redirects; bounded paging/read retries (provisional max 4 reads/writes, 1 month at a time). | Never auto-retries mutations; ships with app updates behind provider ports (`ADR-0004`, `ADR-0005`). |
| **Windows Credential Manager & OS Auth** | Stores verified API tokens and OS-held backup keys; supports optional app-lock verification. | Tokens verified before persistence; never returned to UI, logs, exports, or backups (`ADR-0003`, `ADR-0006`). |
| **Selected Local Files** | Encrypted automatic/portable backups (logical SQLite data only) and user-directed CSV/notes exports. | Purpose-bound native file handles; manual exports never auto-pruned (`ADR-0006`). |

## Legend, assumptions, and invariants

- **Notation:** C4 Container diagram (`mermaid-c4`) inside a single desktop installation boundary.
- **Assumptions:** Windows 11 x64 with WebView2 is the initial target (`JWD-001` verifies native prerequisites); Android/iOS reuse `worklog-core` with separate later designs (`DIAG-L01`, `DIAG-L02`).
- **Invariants:**
  - Renderer compromise cannot bypass Rust validation, credential isolation, or per-entry confirmation.
  - Database-to-backup excludes transient RAM history, tokens, and device keys; explicit CSV is the separate user-directed export that may intentionally include fetched history.
  - No installed-app HTTP server, browser proxy, cloud backend, or periodic tray Jira polling exists.
