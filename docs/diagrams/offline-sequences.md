# G10 — Offline, Startup, and Lock Interaction Sequences (`DIAG-G10`)

- **Status:** `proposed` (authored by JWD-103; awaiting semantic baseline review in JWD-111 and native walkthrough reconciliation in JWD-089 and JWD-090).
- **Owner task:** `JWD-103` | **First consumers:** `JWD-060`–`JWD-063`, `JWD-089`, `JWD-090`
- **Requirements:** `FR-021`–`FR-024`, `FR-042`, `FR-045`, `NFR-001`, `NFR-008`, `NFR-016`
- **ADRs:** [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## 1. Single-instance startup, duplicate launch, and optional app lock

- Editable source: [g10-seq-startup-lock.puml](g10-seq-startup-lock.puml) | Rendered SVG: [g10-seq-startup-lock.svg](g10-seq-startup-lock.svg)
- Text alternative: Primary launch acquires the OS single-instance mutex before initializing SQLite or publication services (`JWD-089`). When optional app lock is enabled, sensitive IPC commands return `PROFILE_LOCKED` with zero DB reads, and unavailable/cancelled OS verification keeps the app safely locked without bypass. A duplicate launch detects the existing mutex, focuses the primary window (even when hidden in the tray) without unlocking it, and exits cleanly without touching storage.

![G10 Sequence — Single-Instance Startup, Duplicate Launch and Optional App Lock](g10-seq-startup-lock.svg)

## 2. First local profile, offline save/list/daily total, failure, and restart

- Editable source: [g10-seq-offline-save.puml](g10-seq-offline-save.puml) | Rendered SVG: [g10-seq-offline-save.svg](g10-seq-offline-save.svg)
- Text alternative: Walks the `JWD-090` offline milestone with zero configured providers: local profile → optional project/task or unassigned entry → `worklog-core` validation (`NonZeroU32` seconds, valid IANA timezone) → transactional SQLite commit → updated saved list and daily total → restart/reopen continuity. Validation errors, stale revisions, and SQLite write failures preserve both the active form draft and prior saved entries.

![G10 Sequence — Offline Local Profile, Save/List/Daily Total and Restart](g10-seq-offline-save.svg)
