# G04 — UML Domain Classes, Value Objects, and Invariants (`DIAG-G04`)

- **Status:** `proposed` (authored by JWD-097; awaiting semantic baseline review in JWD-111 and portable core modeling in JWD-058).
- **Owner task:** `JWD-097` | **First consumers:** `JWD-058`, `JWD-006`, `JWD-012`
- **Requirements:** `FR-021`, `FR-023`, `FR-024`, `FR-025`, `FR-027`, `FR-028`, `FR-029`, `FR-037`, `FR-038`, `FR-040`, `FR-042`, `NFR-001`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## Domain concepts vs. database tables and tagged variants

These UML diagrams model **portable Rust domain concepts and value objects** inside `crates/worklog-core` — **not** SQLite table layouts (which belong to `G06`/`G07`). Rust algebraic enums (`PendingChangeKind`, `OperationState`, `ReportScope`) represent tagged variants rather than object-oriented inheritance hierarchies.

## 1. Workspace, connections, timer, and value objects

- Editable source: [g04-domain-workspace.puml](g04-domain-workspace.puml) | Rendered SVG: [g04-domain-workspace.svg](g04-domain-workspace.svg)
- Text alternative: `LocalProfile` owns zero-or-more `LocalProject` (grouping `LocalTask`), zero-or-more isolated `ProviderConnection` (storing only a `CredentialRef`, never a raw token), zero-or-more `LocalWorklogDraft`, and at most one `TimerSession` (owning `PauseSegment` and once-only `SleepGapDecision` values). Each `LocalWorklogDraft` carries a `ZonedStartInstant`, a positive `CheckedDurationSecs`, optional `LocalProject`/`LocalTask`, and at most one `DestinationBinding` scoped to a `ProviderConnection`.

![G04 Workspace, Connections, Timer and Value Objects](g04-domain-workspace.svg)

## 2. Publication attempts, minimal receipts, and RAM-only reporting

- Editable source: [g04-domain-publication-reporting.puml](g04-domain-publication-reporting.puml) | Rendered SVG: [g04-domain-publication-reporting.svg](g04-domain-publication-reporting.svg)
- Text alternative: Separates three lifecycle boundaries: (1) durable active payloads (`PendingChange`, `PendingChangeKind` enum, `ConfirmationBinding`, `PublicationOperation`, `OperationState` enum, `OperationStep`, `ConflictRecord`) which are purged atomically on confirmation; (2) durable minimal identity (`PublicationReceipt` storing `original_local_id` as a value rather than a foreign key, and `ExternalAssociation`) which survives cleanup without retaining duration/description/JSON; and (3) session-memory-only reporting (`RemoteWorklogSnapshot`, `RangeCoverage`, `ReportScope`) excluded from SQLite and automatic backups.

![G04 Publication, Minimal Receipts and RAM-Only Reporting](g04-domain-publication-reporting.svg)

## Domain glossary and core invariants

| Concept / Value Object | Kind | Core Invariants |
| --- | --- | --- |
| `LocalProfile` | Entity | Exactly one device-local personal profile (`FR-021`); optional OS-backed lock. |
| `LocalWorklogDraft` | Entity | Unassigned or project/task-linked; at most one `DestinationBinding` (`FR-029`); positive `CheckedDurationSecs` (`NonZeroU32`); full payload exists only while local-only or unresolved (`FR-037`). |
| `ProviderConnection` | Entity | Isolated by `ConnectionId` + `ConnectionGeneration` (`FR-027`); duplicate `(provider, resource, verified_user)` bindings rejected; stores `CredentialRef` only, never tokens. |
| `ConfirmationBinding` | Value | Binds exact `EntryRevision`, `AttemptId`, `ConnectionId`, and target summary; any edit invalidates approval (`FR-026`); both split results require separate approvals before either step (`FR-009`). |
| `PublicationOperation` / `OperationStep` | Entity | Atomic durable claim before send (`FR-042`); `Unknown` maps to UI `Needs checking` (`FR-040`); split step 2 preserves original remote worklog ID and positive total (`FR-009`). |
| `PublicationReceipt` | Entity | Minimal confirmation identity/outcome only (`FR-037`); zero duration/description/JSON; `original_local_id` is a retained value (never a dangling FK); **never counted in worklog totals**. |
| `ExternalAssociation` | Entity | Maps `(ConnectionId, RemoteWorklogId)` to local project/task/note references independently of deleted full drafts. |
| `RemoteWorklogSnapshot` / `RangeCoverage` | Transient | Lives strictly in bounded session RAM (`FR-038`); cleared on lock/disconnect/erase/quit; unavailable coverage defaults to `Local entries only; Jira history unavailable` (`FR-039`). |
