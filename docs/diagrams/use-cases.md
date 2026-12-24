# G02 — UML Use-Case Overview and Focused Workflow Views (`DIAG-G02`)

- **Status:** `proposed` (authored by JWD-095; awaiting semantic baseline review in JWD-111 and later phase-walkthrough reconciliation).
- **Owner task:** `JWD-095` | **First consumers:** `JWD-060`–`JWD-065`, parity walkthroughs
- **Requirements:** `FR-001`–`FR-045` (excluding retired `FR-036`), `NFR-016`
- **ADRs:** [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0005](../adr/0005-explicit-publication-and-conflicts.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## Actors and scope boundary

- **Primary actor:** `Individual User` (one personal user managing their own local and optional provider worklogs).
- **Supporting external actors:** `Optional Jira Sites (1..N Connections)`, `Windows OS Facilities` (Credential Manager, optional OS unlock, tray, native file pickers), and `Selected Local Files` (encrypted backups, CSV, note files).
- **Explicit exclusions:** Internal modules (`worklog-core`, SQLite, session RAM) are **not** external actors. No team roles, manager approval workflows, cloud accounts, or Atlassian Marketplace actors exist. Later mobile (`LFR-006`/`LFR-007`, `JWD-113`/`JWD-114`) and optional OAuth/automation (`LFR-001`/`LFR-002`/`LFR-008`) remain out of MVP scope.

## 1. Overview diagram

- Editable source: [g02-use-cases-overview.puml](g02-use-cases-overview.puml) | Rendered SVG: [g02-use-cases-overview.svg](g02-use-cases-overview.svg)
- Text alternative: `Individual User` invokes seven top-level capability areas inside Worklog Studio: local profile/lock, local work & shared timer, personal tools, Jira connections, staged/confirmed publication, reporting/CSV, and backup/restore/disconnect/erase, interacting only with the supporting Jira, Windows OS, and selected-file actors where needed.

![G02 UML Use-Case Overview](g02-use-cases-overview.svg)

## 2. Local work, timer, and personal tools

- Editable source: [g02-use-cases-local.puml](g02-use-cases-local.puml) | Rendered SVG: [g02-use-cases-local.svg](g02-use-cases-local.svg)
- Text alternative: Covers profile initialization (`UC_L01`), optional OS app lock (`UC_L02`), local projects/tasks (`UC_L03`), manual/unassigned entry save (`UC_L04`, `<<include>>` `UC_L05` bounds validation), shared timer (`UC_L06`) with floating/tray controls (`UC_L07` `<<include>>` `UC_L06`), once-only sleep-gap extension (`UC_L08` `<<extend>>` `UC_L06`), active-timer Quit choices (`UC_L09`, `<<extend>>` `UC_L04` when choosing Save locally and quit), notes/files (`UC_L10`), and templates/recents/command palette (`UC_L11`).

![G02 Local Work, Timer and Personal Tools](g02-use-cases-local.svg)

## 3. Jira connections, publication, maintenance, and guided recovery

- Editable source: [g02-use-cases-jira.puml](g02-use-cases-jira.puml) | Rendered SVG: [g02-use-cases-jira.svg](g02-use-cases-jira.svg)
- Text alternative: Covers verified Jira connection setup (`UC_J01`), assigned issues/inspector (`UC_J02`), local staging of create/edit/delete/duplicate/split (`UC_J03`), session-transient delete Undo (`UC_J04` `<<extend>>` `UC_J03`), publishing (`UC_J06` unconditionally `<<include>>`s `UC_J05` exact single/bulk/split per-entry confirmation), conflict compare/resolution (`UC_J07` `<<extend>>` `UC_J06`), guided `Needs checking` reconciliation (`UC_J08` `<<extend>>` `UC_J06` and directly invocable by the user), and separate per-issue-confirmed status transitions (`UC_J09`).

![G02 Jira Connections, Publication and Recovery](g02-use-cases-jira.svg)

## 4. Reporting, backups, disconnect, and erasure

- Editable source: [g02-use-cases-reporting-recovery.puml](g02-use-cases-reporting-recovery.puml) | Rendered SVG: [g02-use-cases-reporting-recovery.svg](g02-use-cases-reporting-recovery.svg)
- Text alternative: Covers Summary metrics/grid/heatmap/estimates (`UC_R01`), optionally extended by on-demand Jira history fetch into RAM (`UC_R02`) or labelled local-only fallback when unavailable (`UC_R03`); user-directed CSV export (`UC_R04` `<<include>>` `UC_R01`); encrypted automatic backups (`UC_R05`, Daily/3 default, configurable including Never); manual portable password-encrypted export (`UC_R06`); validated restore holding provider-bound drafts (`UC_R07`); account disconnect retaining labelled local work (`UC_R08`); and local erasure invalidating late workers (`UC_R09`).

![G02 Reporting, Backups, Disconnect and Erasure](g02-use-cases-reporting-recovery.svg)

## Use-case, precondition, and requirement mapping

| Use case(s) | Preconditions & invariants | Active MVP requirements | Connected diagrams |
| --- | --- | --- | --- |
| `UC_L01`–`UC_L05` | Single Windows instance; unlocked profile when lock enabled; zero provider writes on save. | `FR-021`, `FR-022`, `FR-023`, `FR-024`, `FR-045` | `DIAG-G01`, `DIAG-G10` |
| `UC_L06`–`UC_L09` | One Rust-owned timer session across main/floating/tray; sleep gap applied once; failed Quit save retains session. | `FR-011`, `FR-012`, `FR-020`, `FR-044` | `DIAG-G13` |
| `UC_L10`–`UC_L11` | Purpose-bound native file handles; notes/templates never trigger publication. | `FR-017`, `FR-018`, `FR-019` | `DIAG-G16` |
| `UC_J01`–`UC_J02` | Identity verified before credential persistence; assigned-query membership kept separate from issue entities. | `FR-001`, `FR-002`, `FR-003`, `FR-027`, `FR-028`, `FR-029` | `DIAG-G08`, `DIAG-G11`, `DIAG-G14` |
| `UC_J03`–`UC_J07` | Staging sends zero writes; every entry/retry/split part needs exact final confirmation; atomic claim + receipt/cleanup; no auto-retry. | `FR-004`–`FR-009`, `FR-025`, `FR-026`, `FR-030`, `FR-037`, `FR-041`, `FR-042` | `DIAG-G09`, `DIAG-G11`, `DIAG-G12` |
| `UC_J08` | Unknown post-send outcome retained through restart; guided recovery uses supported identity evidence only (no fuzzy auto-match). | `FR-040` | `DIAG-G09`, `DIAG-G11` |
| `UC_J09` | Separate per-issue confirmation; never bundled implicitly into worklog publication. | `FR-010` | `DIAG-G12` |
| `UC_R01`–`UC_R04` | Passive history stays in bounded RAM; unavailable coverage yields `Local entries only; Jira history unavailable` and labelled local-only CSV. | `FR-013`–`FR-016`, `FR-038`, `FR-039` | `DIAG-G14` |
| `UC_R05`–`UC_R09` | Backups exclude RAM history/tokens/OS keys; `Never` never overridden; manual exports never pruned; restore holds provider drafts; erase rejects late generations. | `FR-031`–`FR-035`, `FR-043` | `DIAG-G08`, `DIAG-G15` |
