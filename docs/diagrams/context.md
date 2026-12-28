# G01 — C4 System Context (`DIAG-G01`)

- **Status:** `proposed` (authored by JWD-094; awaiting semantic baseline review in JWD-111 and later native implementation reconciliation).
- **Owner task:** `JWD-094` | **First consumers:** `JWD-002`, `JWD-058`, `JWD-059`
- **Requirements:** `NFR-001`, `NFR-002`, `NFR-003`, `NFR-009`, `NFR-010`, `NFR-014`, `NFR-016`
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0003](../adr/0003-windows-first-and-verification.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0006](../adr/0006-encrypted-local-and-portable-backups.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## Diagram

- Editable source: [g01-context.mmd](g01-context.mmd)
- Rendered SVG: [g01-context.svg](g01-context.svg)

![G01 C4 System Context](g01-context.svg)

## Historical starter snapshot and target model

- **Initial authoring snapshot (historical, not current):** Metadata-only `crates/worklog-core`, a single `bootstrap_info` Tauri command in `src-tauri`, and vanilla TypeScript diagnostics in `frontend/`. No local database, Jira networking, OS credential storage, or backup implementation exists yet.
- **Current implementation:** See [CURRENT_STATE.md](../CURRENT_STATE.md), TASKS.json and actual task records. The target model below is broader than implemented scope; this documentation clarification does not change diagram status or claim fresh runtime acceptance.
- **Proposed target (shown above):** A standalone, single-instance Windows 11 x64 personal desktop application that works fully offline with zero configured providers and optionally connects directly to one or more user-selected Jira sites.

## Text alternative and boundary explanation

1. **Individual User → Worklog Studio Desktop App:** One local human user manages local projects, tasks, unassigned drafts, timers, notes, templates, optional provider connections, reports, and backups via keyboard/mouse and tray controls. No teams, manager approvals, or multi-user workspace roles exist.
2. **Worklog Studio → Optional Jira Sites (1..N Connections):** Direct HTTPS REST requests with connection-scoped API tokens (`JWD-073` independently assesses standalone desktop authentication applicability before public release; OAuth stays later). Reads are on-demand only; writes require individual per-entry confirmation.
3. **Worklog Studio → Windows OS Facilities:** Native OS APIs provide Windows Credential Manager (verified API tokens and OS-held backup keys), optional OS-backed app-lock verification, WebView2 runtime, system tray, single-instance focus routing, and purpose-bound native file pickers.
4. **Worklog Studio → Selected Local Files:** Encrypted automatic backups (Daily / latest 3 successful copies by default, configurable including Never), portable password-encrypted manual exports (never auto-pruned), and user-directed CSV/notes exports.
5. **Explicit absent boundaries (constraints):** There is **no** Worklog Studio cloud account, cloud sync server, telemetry endpoint, hosted authentication helper, browser proxy server, or Atlassian Marketplace backend.

## Legend, assumptions, and invariants

- **Notation:** C4 System Context (`mermaid-c4`) — separate from formal UML diagrams. Blue boxes denote the system under design; grey boxes denote external systems/facilities outside our source boundary.
- **Invariants:**
  - Save, stage, read, reconcile, and restore make zero provider mutations.
  - Every worklog write and retry requires its own final confirmation bound to exact revision, changes, connection, and target.
  - Passive Jira history stays in bounded session memory and is excluded from SQLite and automatic backups.
  - No secrets, tokens, or authorization headers enter logs, diagnostics, exports, or backups.
