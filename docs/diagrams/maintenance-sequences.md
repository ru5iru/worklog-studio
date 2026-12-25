# G12 — Maintenance, Conflict, Bulk, Split, and Transition Sequences (`DIAG-G12`)

- **Status:** `proposed` (authored by JWD-105; awaiting semantic baseline review in JWD-111 and native reconciliation in JWD-021–JWD-028, JWD-067, and JWD-068).
- **Owner task:** `JWD-105` | **First consumers:** `JWD-021`–`JWD-028`, `JWD-067`, `JWD-068`
- **Requirements:** `FR-005`–`FR-010`, `FR-026`, `FR-030`, `FR-041`, `NFR-005`, `NFR-013`, `NFR-016`
- **ADRs:** [ADR-0005](../adr/0005-explicit-publication-and-conflicts.md)

## 1. Stage edit/delete/duplicate, conflict preflight, and session-transient Undo

- Editable source: [g12-seq-edit-conflict-undo.puml](g12-seq-edit-conflict-undo.puml) | Rendered SVG: [g12-seq-edit-conflict-undo.svg](g12-seq-edit-conflict-undo.svg)
- Text alternative: Staging edits, deletes, or duplicates writes only to local SQLite (zero remote mutations). Before publishing an edit/delete, Rust compares the staged base against a fresh read-only Jira baseline; mismatches enter `ConflictDetected` and block send until explicit resolution + fresh confirmation (noting APIs without conditional writes still allow an external race). Confirmed deletion purges full payloads and may keep a session-limited expiring Undo buffer in RAM only (never reconstructed from a minimal receipt after restart; Undo creates a new draft requiring fresh review).

![G12 Sequence — Stage Edit/Delete/Duplicate, Conflict Preflight and Session-Transient Undo](g12-seq-edit-conflict-undo.svg)

## 2. Bulk per-entry approval and ordered split preserving original ID

- Editable source: [g12-seq-bulk-split.puml](g12-seq-bulk-split.puml) | Rendered SVG: [g12-seq-bulk-split.svg](g12-seq-bulk-split.svg)
- Text alternative: Bulk review collects an explicit individual confirmation for every entry; skipped/cancelled entries send zero requests, and approved writes stay bounded (provisional max 4 concurrent, serializing same-issue estimate updates) with independent per-item outcomes and zero blind retries. Ordered split requires separate confirmations for BOTH result entries before either send: Step 1 creates the second worklog (`POST`) and records its ID, then Step 2 updates the original worklog (`PUT`, preserving the original remote ID and positive total). Partial/unknown failures retain known step IDs and unfinished group data with zero compensating deletion.

![G12 Sequence — Bulk Per-Entry Approval and Ordered Split](g12-seq-bulk-split.svg)

## 3. Separate per-issue-confirmed status transition

- Editable source: [g12-seq-transition.puml](g12-seq-transition.puml) | Rendered SVG: [g12-seq-transition.svg](g12-seq-transition.svg)
- Text alternative: Issue status transitions (`FR-010`) are completely separate from worklog publication. Rust fetches current available transitions for the verified connection/issue, obtains explicit per-issue confirmation, dispatches one transition request (zero auto-retry), and refreshes session state on confirmation.

![G12 Sequence — Separate Per-Issue-Confirmed Status Transition](g12-seq-transition.svg)
