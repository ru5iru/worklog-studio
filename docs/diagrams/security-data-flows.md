# G08 — Security and Privacy Data-Flow Diagrams (`DIAG-G08`)

- **Status:** `proposed` (authored by JWD-101; input to threat model JWD-116 and baseline review JWD-111; reconciled in JWD-003, JWD-061, JWD-047, and JWD-112).
- **Owner task:** `JWD-101` | **First consumers:** `JWD-116`, `JWD-003`, `JWD-061`, `JWD-047`
- **Requirements:** `FR-001`, `FR-022`, `FR-027`, `FR-031`–`FR-035`, `FR-038`, `NFR-003`, `NFR-010`, `NFR-012`, `NFR-013`, `NFR-016`, `NFR-017`
- **Security Controls:** `SEC-01`–`SEC-04`, `SEC-11`–`SEC-15`, `SEC-16` ([SECURITY_REQUIREMENTS.md](../SECURITY_REQUIREMENTS.md))
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0006](../adr/0006-encrypted-local-and-portable-backups.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## Data classifications and trust boundaries

Data classifications match [SECURITY_REQUIREMENTS.md](../SECURITY_REQUIREMENTS.md):
- **`A1` Secrets & unlock material:** API tokens, authorization headers, OS-held backup keys, portable backup passwords, unlock results. Native/transient only; zero UI readback, SQL, logs, diagnostics, or backup payload inclusion.
- **`A2` Durable local work:** Local profile, projects/tasks, unpublished drafts, active staged/Needs checking payloads, notes/templates, timer state.
- **`A3` Publication authority:** Per-entry exact confirmation bindings, atomic send claims, operation journals, minimal receipts.
- **`A4` Temporary provider content:** On-demand fetched Jira issues/worklogs, reconciliation candidates, coverage/last-refresh metadata. Bounded session RAM only; cleared on lock/disconnect/erase/quit.
- **`A5` Selected local files:** Encrypted automatic/portable backups (logical `A2` only, using an established authenticated encryption library interface — no custom cryptographic primitives) and user-directed CSV/notes exports.

## 1. Level-0 Context DFD

- Editable source: [g08-dfd-context.mmd](g08-dfd-context.mmd) | Rendered SVG: [g08-dfd-context.svg](g08-dfd-context.svg)
- Text alternative: `Individual User` enters transient `A1` credentials/passwords and `A2` work/confirmations into `Worklog Studio`, receiving redacted views without token readback. `Worklog Studio` interacts with `Windows Credential Manager & OS Auth` for `A1` native storage/unlock, `Optional Jira Sites` over direct HTTPS (no redirects) for `A3` confirmed writes and `A4` on-demand reads, and `Selected Local Files` for `A5` encrypted backups and user-selected CSV/notes.

![G08 Level-0 Security and Privacy Context DFD](g08-dfd-context.svg)

## 2. Level-1 Process, Store, and Redaction DFD

- Editable source: [g08-dfd-level1.mmd](g08-dfd-level1.mmd) | Rendered SVG: [g08-dfd-level1.svg](g08-dfd-level1.svg)
- Text alternative: Untrusted `P1` WebView2 UI communicates solely through `P2` Typed IPC, Profile Lock & Connection Generation Guard (window-scoped capabilities). `P3` Workspace/Publication/Report Engine uses parameterized SQL against `D2` SQLite (`A2`/`A3` only), generation-scoped `D3` Bounded Session RAM (`A4` only), `D1` Windows Credential Manager (`A1` only), and `D5` Redacted Diagnostics. `P4` Direct Jira HTTPS Adapter retrieves `A1` tokens in native RAM only, enforces host/path allowlists and redirect rejection, and places bounded `A4` snapshots in `D3`. `P5` Backup & Export Engine encrypts logical `A2` records from `D2` using an established library + OS key or transient portable password (never reading `D3` for automatic backups; dotted edge shows explicit user-directed CSV only).

![G08 Level-1 Security and Privacy Data-Flow Diagram](g08-dfd-level1.svg)

## Synthetic denied and boundary review cases

| Synthetic Case | Boundary Enforced | Expected Outcome | Control / Task |
| --- | --- | --- | --- |
| Locked profile receives sensitive workspace/export IPC call | `P2` Profile Lock Guard | Denied with `PROFILE_LOCKED`; zero `D2`/`D1` access; floating window suppresses sensitive details. | `SEC-02`, `JWD-061` |
| Connection-A worklog reference submitted with Connection-B credentials | `P2` / `P3` Connection Scope | Denied before credential lookup or network send; isolated work preserved. | `SEC-02`, `JWD-009` |
| Stale worker returns Jira history after disconnect/erase/lock | `P2` / `D3` Generation Counter | Rejected as stale generation; cleared `D3` RAM stays empty. | `SEC-11`, `SEC-15`, `JWD-044` |
| Jira endpoint returns HTTP 302 redirect to foreign host | `P4` Direct HTTPS Adapter | Redirect rejected before forwarding `A1` Authorization header. | `SEC-04`, `JWD-008` |
| Renderer submits arbitrary filesystem path for note/CSV/backup | `P2` / `P5` Native File Handle | Denied; only purpose-bound OS picker handles are accepted. | `SEC-01`, `SEC-12`, `JWD-036` |
| Automatic backup triggered while `D3` contains fetched Jira history | `P5` Logical Backup Selection | Only allowed `D2` logical records are encrypted; `A1` tokens/keys and `A4` RAM history are excluded. | `SEC-13`, `JWD-069`/`JWD-070` |

*Note: This DFD is an input to threat modeling (`JWD-116`), not a completed threat model or runtime security verification.*
