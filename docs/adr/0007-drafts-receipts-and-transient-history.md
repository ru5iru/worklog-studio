# ADR-0007: Durable drafts, minimal receipts and transient history

Date: 2026-12-23. Status: owner-confirmed direction; implementation pending.
Supersedes the permanently imported/published ledger portion of ADR-0002/ADR-0005 and retires FR-036. Their local transactions, isolation and no-blind-retry rules remain.

## Context

The owner prioritizes limiting durable worklog storage, selected temporary Jira history for reports, then explicitly chose to remove confirmed published content locally. Keeping two complete durable versions would add mirror synchronization and offline-history storage that the owner does not want.

## Decision

Keep local-only/unpublished work and necessary active pending/Needs checking payloads. After remote confirmation, atomically store a minimal receipt/required local associations and remove completed full payloads from every durable table. Fetch published history on demand into bounded native memory, showing last refresh. Reports deduplicate trusted identities/active overlays and show labelled local-only data when Jira coverage is unavailable. Explicit CSV may contain requested history.

## Alternatives

The previous local ledger provided offline published history at the cost of storage and mirror reconciliation. A pure remote client would lose durable offline drafts and uncertain-send recovery. The chosen middle ground keeps drafts/recovery metadata, not a permanent published mirror.

## Consequences

Published history needs network access. Active user-staged remote edits are deliberate durable unpublished content; passive fetching is not. Lost acknowledgements still require guided identity reconciliation, never content-based automatic guessing. Older backups may reintroduce already-published drafts, so restore holds them for remote verification. Logical cleanup does not promise forensic erasure or rewriting prior encrypted exports.

## Verification

JWD-013/JWD-015 prove atomic receipt/cleanup and readback. JWD-066/JWD-030/JWD-031/JWD-036 prove memory-only reads, combined/local-only scopes and explicit exports. JWD-091/JWD-092 prove no-ID uncertain-create recovery without duplicate sends. JWD-070/JWD-072/JWD-048 prove excluded transient history and safe stale-draft restore.
