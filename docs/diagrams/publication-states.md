# G09 — UML Worklog, Change, and Publication-Attempt State Machines (`DIAG-G09`)

- **Status:** `proposed` (authored by JWD-102; awaiting semantic baseline review in JWD-111 and implementation reconciliation in JWD-007, JWD-013, JWD-067, JWD-091, and JWD-112).
- **Owner task:** `JWD-102` | **First consumers:** `JWD-007`, `JWD-013`, `JWD-067`, `JWD-091`
- **Requirements:** `FR-004`–`FR-009`, `FR-025`, `FR-026`, `FR-030`, `FR-037`, `FR-040`, `FR-041`, `FR-042`, `NFR-005`, `NFR-013`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0005](../adr/0005-explicit-publication-and-conflicts.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## 1. Worklog and staged-change state machine

- Editable source: [g09-worklog-change-states.puml](g09-worklog-change-states.puml) | Rendered SVG: [g09-worklog-change-states.svg](g09-worklog-change-states.svg)
- Text alternative: Entries start as `LocalOnlyDraft` (offline save, zero writes) or `RestoredHeld` (provider-bound restored drafts held for reconciliation). Staging enters `StagedChange` (edits increment revision and invalidate approvals). Preflight mismatch enters `ConflictDetected` (resolution returns to `StagedChange`). Exact per-entry confirmation (and both split approvals before either step) enters `ApprovedForSend`, leading to `MinimalReceiptTerminal` (atomic receipt + full payload cleanup), `StagedChange` on definite rejection, or `NeedsChecking` on unknown outcome (resolved only via supported identity linking or explicit not-applied return to review).

![G09 UML Worklog and Staged Change State Machine](g09-worklog-change-states.svg)

## 2. Publication operation attempt state machine

- Editable source: [g09-publication-attempt-states.puml](g09-publication-attempt-states.puml) | Rendered SVG: [g09-publication-attempt-states.svg](g09-publication-attempt-states.svg)
- Text alternative: Begins at `Prepared` via an atomic durable claim (`unique(entry_revision, attempt_id)`) before any network I/O; pre-send failures abort cleanly. Dispatching enters `Sending` (zero generic HTTP retry). Definite provider errors (including rate limits) enter `Rejected` (no auto-retry). Timeout, disconnect, cancellation, or crash after send enters `Unknown` (UI `Needs checking`). Remote acknowledgement enters `Confirmed`, which executes one atomic local transaction writing minimal receipt/associations and deleting completed payloads (while preserving known IDs on local commit failure and retaining unfinished split group data on partial splits).

![G09 UML Publication Operation Attempt State Machine](g09-publication-attempt-states.svg)

## Durable states vs. UI labels and guard/action contract

| Durable State | UI Label | Atomic / Guard Rules |
| --- | --- | --- |
| `LocalOnlyDraft` | `Local` | Zero provider target; persists offline; never auto-published. |
| `RestoredHeld` | `Needs checking (Restored)` | Restored provider-bound draft held after backup restore (`FR-033`); zero auto-send. |
| `StagedChange` | `Pending` (`Create`/`Edit`/`Delete`/`Split`) | Durable unpublished payload; edits increment `entry_revision` and invalidate prior approval (`FR-026`). |
| `ConflictDetected` | `Conflict` | Fresh preflight mismatch (`FR-030`); blocks send until explicit resolution + fresh confirmation. |
| `Prepared` / `Sending` | `Publishing` | Atomic durable claim before send (`FR-042`); single confirmed request; crash in `Sending` recovers as `Unknown`. |
| `Rejected` | `Failed (Not Applied)` | Definite provider rejection or rate limit; draft/error retained; **no automatic retry** (`FR-041`). |
| `Unknown` | `Needs checking` | Possible remote commit without confirmation (`FR-040`); retains full draft + known split step IDs; guided recovery uses supported identity evidence only (never fuzzy auto-match or blind resend). |
| `Confirmed` → `MinimalReceiptTerminal` | `Published` (transient confirmation) | One local SQLite transaction writes minimal receipt/associations and deletes completed full worklog/pending/conflict/operation payloads (`FR-037`). No external distributed transaction or exactly-once guarantee is claimed. |
