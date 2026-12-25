# G15 — Backup, Restore, Migration, and Data-Removal Sequences (`DIAG-G15`)

- **Status:** `proposed` (authored by JWD-108; awaiting semantic baseline review in JWD-111 and native reconciliation in JWD-044, JWD-048, and JWD-069–JWD-072).
- **Owner task:** `JWD-108` | **First consumers:** `JWD-069`–`JWD-072`, `JWD-044`, `JWD-048`
- **Requirements:** `FR-020`, `FR-031`–`FR-035`, `FR-043`, `NFR-008`, `NFR-012`, `NFR-016`
- **ADRs:** [ADR-0006](../adr/0006-encrypted-local-and-portable-backups.md)

## 1. Encrypted automatic and portable manual backup

- Editable source: [g15-seq-backup.puml](g15-seq-backup.puml) | Rendered SVG: [g15-seq-backup.svg](g15-seq-backup.svg)
- Text alternative: Automatic backups default to Daily / latest 3 successful copies (configurable including `Never`); manual portable exports use a separate transient user password and are never auto-pruned. Rust snapshots only allowed logical SQLite records (excluding `A1` tokens/keys and `A4` RAM history, never raw WAL/free pages), encrypts via an established authenticated library, writes atomically, and rotates only on success — preserving all last-good copies on disk-full, partial-write, or missing-key failures.

![G15 Sequence — Encrypted Automatic and Portable Manual Backup](g15-seq-backup.svg)

## 2. Validated restore and safe schema upgrade

- Editable source: [g15-seq-restore-migration.puml](g15-seq-restore-migration.puml) | Rendered SVG: [g15-seq-restore-migration.svg](g15-seq-restore-migration.svg)
- Text alternative: Decrypts and authenticates the selected backup (wrong password, corruption, truncation, traversal, or unsupported newer schema aborts safely without modifying the prior workspace). When automatic backups are `Never`, requires explicit user approval for a one-off verified encrypted recovery copy or safe cancel. Atomic transactional replacement holds restored provider-bound drafts as `RestoredHeld` (zero auto-send; earlier snapshots may retain former drafts) and leaves any historical timer inactive.

![G15 Sequence — Validated Restore and Safe Schema Upgrade](g15-seq-restore-migration.svg)

## 3. Account disconnect vs. local data erasure

- Editable source: [g15-seq-disconnect-erase.puml](g15-seq-disconnect-erase.puml) | Rendered SVG: [g15-seq-disconnect-erase.svg](g15-seq-disconnect-erase.svg)
- Text alternative: Disconnect bumps `connections.generation`, purges that connection's Session RAM history, removes only its OS token, and retains labelled local work, minimal receipts, and associations. Local erasure discloses pending/unknown work, owned automatic backups, and logical-deletion limits, bumps all generations to invalidate late workers, clears RAM, removes owned tokens/keys/DB/automatic backups (never manual user exports or remote Jira records), and reports partial cleanup failures visibly.

![G15 Sequence — Account Disconnect vs. Local Data Erasure](g15-seq-disconnect-erase.svg)
