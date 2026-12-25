# G11 — Jira Connection, Publication, and Guided-Recovery Sequences (`DIAG-G11`)

- **Status:** `proposed` (authored by JWD-104; awaiting semantic baseline review in JWD-111 and native walkthrough reconciliation in JWD-009, JWD-013, JWD-015, JWD-065, JWD-091, and JWD-092).
- **Owner task:** `JWD-104` | **First consumers:** `JWD-009`, `JWD-013`, `JWD-065`, `JWD-091`, `JWD-092`
- **Requirements:** `FR-001`, `FR-004`, `FR-025`–`FR-029`, `FR-037`, `FR-040`, `FR-041`, `FR-042`, `NFR-004`, `NFR-005`, `NFR-013`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0005](../adr/0005-explicit-publication-and-conflicts.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## 1. Connection verification and multi-connection binding

- Editable source: [g11-seq-connection.puml](g11-seq-connection.puml) | Rendered SVG: [g11-seq-connection.svg](g11-seq-connection.svg)
- Text alternative: User submits site URL, email, and transient API token; UI clears entry state immediately. Rust verifies remote identity (`GET /rest/api/3/myself`, direct HTTPS, no redirects) and checks `UNIQUE(provider, resourceId, accountId)` before storing the token in Windows Credential Manager and inserting `connections` (`credential_ref` only). Verification failure or duplicate binding persists zero credentials.

![G11 Sequence — Verify Jira Identity Before Credential Persistence](g11-seq-connection.svg)

## 2. Exact-confirmed publication, atomic cleanup, rejection, and uncertain outcomes

- Editable source: [g11-seq-publication.puml](g11-seq-publication.puml) | Rendered SVG: [g11-seq-publication.svg](g11-seq-publication.svg)
- Text alternative: After exact per-entry confirmation, Rust verifies `entry_revision` and acquires an atomic durable claim (`Prepared`) in SQLite before any network send; stale revisions or competing claims send zero requests. A single direct HTTPS write (`Sending`, zero generic retry) resolves to: (a) `Confirmed` → atomic local receipt/associations + full-payload deletion (local commit failure preserves known remote ID; follow-up readback failure does not revoke durable confirmation); (b) `Rejected` (4xx / 429 rate-limit) → draft/error retained with zero auto-retry; or (c) `Unknown` (timeout/drop/crash/cancel after send) → full draft/payload retained as `Needs checking`.

![G11 Sequence — Exact-Confirmed Publication, Atomic Cleanup and Uncertain Outcomes](g11-seq-publication.svg)

## 3. Guided recovery for `Needs checking` and restored drafts

- Editable source: [g11-seq-recovery.puml](g11-seq-recovery.puml) | Rendered SVG: [g11-seq-recovery.svg](g11-seq-recovery.svg)
- Text alternative: User opens a `Needs checking` entry (including no-ID unknown creates) or a restored provider-bound draft. Rust fetches bounded recent Jira candidates into Session RAM only (zero mutations, never inserted into SQLite) and evaluates supported identity evidence (known remote ID or supported operation marker; never fuzzy matching by text/time/duration). Explicit user linking commits atomic local receipt/cleanup with zero remote mutation; unclear cases remain held; explicit `Not Applied` returns the draft to `StagedChange` requiring fresh per-entry confirmation.

![G11 Sequence — Guided Recovery for Needs Checking and Restored Drafts](g11-seq-recovery.svg)
