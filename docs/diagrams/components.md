# G03 — UML Component and Port Boundaries (`DIAG-G03`)

- **Status:** `proposed` (authored by JWD-096; awaiting semantic baseline review in JWD-111 and interface/code reconciliation in JWD-006, JWD-059, JWD-087, and JWD-112).
- **Owner task:** `JWD-096` | **First consumers:** `JWD-006`, `JWD-059`, `JWD-087`
- **Requirements:** `FR-028`, `NFR-001`, `NFR-002`, `NFR-003`, `NFR-009`, `NFR-014`, `NFR-016`
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## Diagram (Runtime Calls and Provided/Required Ports)

- Editable source: [g03-components.puml](g03-components.puml)
- Rendered SVG: [g03-components.svg](g03-components.svg)

![G03 UML Component and Port Boundaries](g03-components.svg)

## Historical starter snapshot and target model

- **Initial authoring snapshot (historical, not current):** Only `bootstrap_info` is registered in `src-tauri`, allowed solely for the `main` window by generated `allow-bootstrap-info` permission, reading static metadata from `crates/worklog-core`. `frontend/` is vanilla TypeScript diagnostics. None of the product services, ports, or native adapters below exist yet.
- **Current implementation:** See [CURRENT_STATE.md](../CURRENT_STATE.md), TASKS.json and actual task records. The target model below is broader than implemented scope; this documentation clarification does not change diagram status or claim fresh runtime acceptance.
- **Proposed target (shown above):** Narrow window-scoped IPC commands/events connect planned React webviews to `Tauri 2 Host` and `Application Services`, which delegate pure rules to `crates/worklog-core` and invoke native adapters exclusively through explicit port traits.

## Text alternative and port responsibilities

| Interface / Port | Owner / Provider | Responsibilities & Security Boundary | Consumer Tasks |
| --- | --- | --- | --- |
| **Main IPC Commands & Events** | `Tauri 2 Host` (main window capability) | Bounded typed DTOs for profile/lock, local workspace, connections, staging, per-entry confirmation, guided recovery, reporting, notes/templates, and backup/restore. No generic HTTP/SQL/FS/shell relay. | `JWD-002`, `JWD-006`, `JWD-059`, `JWD-087` |
| **Timer-Scoped IPC & Events** | `Tauri 2 Host` (floating timer capability) | Narrow subset for shared timer snapshots (`start`/`pause`/`resume`/review) bound to one Rust timer service; suppresses sensitive details when locked. | `JWD-016`–`JWD-020` |
| **`StoragePort`** | `SQLite Repository` | Transactional local CRUD, atomic durable send claims, atomic minimal receipt + full-payload cleanup, and schema migrations. Zero passive Jira history inserts. | `JWD-007`, `JWD-013`, `JWD-062` |
| **`ProviderPort`** | `Jira HTTPS Adapter` | Connection-scoped capability queries, complete bounded pagination (max 4 concurrent reads, 1 month at a time), direct HTTPS without redirects, and individually confirmed writes with zero automatic retries. | `JWD-008`, `JWD-010`, `JWD-013`, `JWD-066` |
| **`CredentialPort`** | `Windows Credential & App-Lock Adapter` | Stores verified connection tokens and OS backup keys; verifies optional app lock; never returns raw tokens to UI, logs, exports, or backups. | `JWD-003`, `JWD-009`, `JWD-061` |
| **`ClockPort`** | `OS System Clock` | Authoritative UTC instants, configured timezone/DST boundaries, and injectable synthetic clocks for deterministic tests. | `JWD-012`, `JWD-016` |
| **`FileBackupPort`** | `Encrypted Backup & Native File Adapter` | Purpose-bound native file handles, authenticated backup encryption/decryption (Daily/3/Never + portable exports), and safe CSV/note file writing. | `JWD-036`, `JWD-069`–`JWD-072` |

## Connection scope, timer authority, and invariants

- **Connection scope:** Every provider call, cache generation, and receipt association carries an explicit `connection_id` and generation counter; no ambient global Jira account exists.
- **Timer authority:** One Rust-owned timer service in `Application Services` publishes revisioned snapshots to main, floating, and tray surfaces; UI timers only render readings and never reload history on ticks.
- **No generic relay:** All commands are typed use cases mapped in [INTERFACE_CONTRACTS.md](../INTERFACE_CONTRACTS.md); webviews cannot pass arbitrary URLs, SQL, filesystem paths, or credential keys.
