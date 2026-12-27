# G07 — Proposed SQLite Physical ERD and Constraint/Index Map (`DIAG-G07`)

- **Status:** `proposed` (authored by JWD-100; **schema is proposed only** — actual SQLite DDL migrations, triggers, and synthetic schema inspection belong to `JWD-007`; no migrations or performance measurements exist yet).
- **Owner task:** `JWD-100` | **First consumers:** `JWD-007`, `JWD-013`, `JWD-070`
- **Requirements:** `FR-023`, `FR-024`, `FR-037`, `FR-040`, `FR-042`, `NFR-008`, `NFR-013`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## 1. Proposed physical ERD — Core, connections, timer, and backups

- Editable source: [g07-physical-erd-core.mmd](g07-physical-erd-core.mmd) | Rendered SVG: [g07-physical-erd-core.svg](g07-physical-erd-core.svg)
- Text alternative: SQLite `TEXT`/`INTEGER` physical schema with `PRAGMA foreign_keys = ON`. `local_profile` owns `local_projects` → `local_tasks`, `connections` (unique `(provider_kind, resource_id, verified_user_id)`, `credential_ref` only), `active_timer` (`UNIQUE(profile_id)` enforcing one timer, cascading to `timer_pauses` and `timer_sleep_gaps`), and `backup_catalog`. `schema_migrations` records transactional schema versions and checksums.

![G07 Proposed SQLite Physical ERD — Core, Connections, Timer and Backups](g07-physical-erd-core.svg)

## 2. Proposed physical ERD — Active publication and surviving minimal identity

- Editable source: [g07-physical-erd-publication.mmd](g07-physical-erd-publication.mmd) | Rendered SVG: [g07-physical-erd-publication.svg](g07-physical-erd-publication.svg)
- Text alternative: `local_worklogs` (`CHECK(duration_secs > 0)`, optional `connection_id`) cascades to `pending_changes` (`UNIQUE(local_id)`), `publication_operations` (`UNIQUE(attempt_id)`), `publication_operation_steps`, and `conflicts` (`UNIQUE(change_id)`). `publication_receipts` (`original_local_id TEXT NOT NULL` as value with **no FK** to `local_worklogs`) and `external_associations` (`PRIMARY KEY (connection_id, remote_worklog_id)`) survive confirmed full-row deletion without dangling references.

![G07 Proposed SQLite Physical ERD — Active Publication and Surviving Minimal Identity](g07-physical-erd-publication.svg)

## Proposed constraints, indexes, and deletion policies

| Table | Key Indexes / Unique Constraints | Deletion Policy |
| --- | --- | --- |
| `connections` | `UNIQUE(provider_kind, resource_id, verified_user_id)` | `RESTRICT` while drafts/receipts/associations exist; disconnect retains rows and removes OS token only. |
| `active_timer` | `UNIQUE(profile_id)` (one active timer per profile) | `CASCADE` to `timer_pauses` and `timer_sleep_gaps` on local save/discard. |
| `local_worklogs` | `IDX(profile_id, start_utc)`, `IDX(connection_id)` | Deleted inside atomic confirmation transaction (`FR-037`), cascading `pending_changes`/`conflicts`/`publication_operations`. |
| `publication_operations` | `UNIQUE(attempt_id)`, partial `UNIQUE(change_id, bound_revision) WHERE state IN ('prepared','sending')` | Atomic claim prevents two concurrent callers sending one entry revision (`FR-042`). |
| `publication_receipts` | `PK(operation_id)`, `IDX(connection_id, remote_worklog_id)` | **No FK to `local_worklogs`**; never stores duration, description, or provider JSON. |
| `external_associations` | `PK(connection_id, remote_worklog_id)` | `SET NULL` on optional `local_project_id`/`local_task_id` if ever purged; survives `local_worklogs` deletion. |

## SQLite-enforced vs. application-enforced rules

- **SQLite-enforced (`JWD-007` DDL):** `PRAGMA foreign_keys = ON`, `NOT NULL`, `CHECK(duration_secs > 0)`, state/kind enum `CHECK`s, `UNIQUE(profile_id)` on `active_timer`, `UNIQUE(provider_kind, resource_id, verified_user_id)` on `connections`, and partial unique active-claim index on `publication_operations`.
- **Application-enforced (`worklog-core` / Rust services):** Valid IANA timezone & DST resolution, exact confirmation hash verification before send, single-instance OS mutex, exclusion of `A1` tokens and `A4` RAM history from SQLite/backups, generation-safe cache invalidation, and holding restored provider-bound drafts for reconciliation.

## Lifecycle walkthroughs and unresolved decisions

1. **Confirmed cleanup:** Single `BEGIN IMMEDIATE ... COMMIT` inserts `publication_receipts` + `external_associations` and deletes completed `local_worklogs` (cascading active `pending_changes`/`conflicts`/`publication_operations`).
2. **Rejection / Unknown:** `local_worklogs` and `pending_changes` remain untouched; `publication_operations.state` transitions to `rejected` or `unknown` (UI `Needs checking`) while retaining known `publication_operation_steps` IDs.
3. **Partial split:** `split_group_id` keeps unfinished split rows and known step IDs alive until all steps resolve; completed payload cleanup only runs on confirmed steps.
4. **Disconnect vs. erase:** Disconnect bumps `connections.generation` and removes only the OS token; explicit erase deletes owned rows in transaction order and invalidates late workers.
5. **Backup logical selection:** Backup reads allowed logical rows from SQLite (`local_profile`..`external_associations` excluding secrets/RAM history) rather than copying raw WAL/free pages (`SEC-13`, `JWD-069`/`JWD-070`).
6. **Unresolved decisions for `JWD-007`/`JWD-037`:** Exact SQLite journal mode (`WAL` checkpoint cadence, `VACUUM`/compaction threshold) and query index tuning require real native measurements; none are claimed here.

## JWD-007 Schema Reconciliation (Implemented v1 DDL)

Reconciled `G06`/`G07` against `crates/worklog-core/src/storage.rs` (`SCHEMA_V1_SQL`, `v1-g07-reconciled-initial-schema`) and `src-tauri/src/storage.rs`:
- **Implemented in `v1` (17 tables):** `schema_migrations`, `local_profile`, `local_projects`, `local_tasks`, `connections`, `preferences`, `active_timer`, `timer_pauses`, `timer_sleep_gaps`, `backup_catalog`, `local_worklogs`, `pending_changes`, `publication_operations`, `publication_operation_steps`, `conflicts`, `publication_receipts`, and `external_associations`.
- **Reconciled additions vs. compact `G07` diagram:** Added `connections.safe_name TEXT NOT NULL DEFAULT ''` and `preferences (profile_id, connection_id, pref_key, pref_value)` per `docs/DATA_MODEL.md`.
- **Deferred to later feature migrations (`v2+`):** `external_work_items`, `assigned_queries`, `notes`, `templates`, `recents`, and `linked_note_files` will be added by their implementing Phase 1/2 tasks (`JWD-060`, `JWD-016`, etc.) rather than shipping unused tables early.
- **Verified SQLite invariants:** `PRAGMA foreign_keys = ON`, `PRAGMA journal_mode = WAL`, `PRAGMA busy_timeout = 5000`, `UNIQUE(provider_kind, resource_id, verified_user_id)` on `connections`, `UNIQUE(profile_id)` on `active_timer`, partial unique active-claim index `idx_pub_ops_active_claim` on `publication_operations(change_id, bound_revision) WHERE state IN ('prepared', 'sending')`, `CHECK(duration_secs > 0)` on `local_worklogs`, zero FK from `publication_receipts`/`external_associations` to `local_worklogs`, and zero published-history tables.

## JWD-064 Schema Migration (`v2`) & JWD-016 Timer Target Metadata (`v3`)

- **Implemented in `v2` (`v2-jwd064-draft-target-issue-key`):** `ALTER TABLE local_worklogs ADD COLUMN target_issue_key TEXT;` binds a local draft to zero or one validated Jira issue key paired with `connection_id` without introducing any published-history table. Upgraded transactionally from `v1` with a pre-migration `.bak` safety copy.
- **Implemented in `v3` (`v3-jwd016-timer-target-metadata`):** Adds optional `project_id`, `task_id`, `connection_id`, `target_issue_key`, and `description` columns to `active_timer` so persistent timers recover their exact local or external target and draft notes across restarts.
