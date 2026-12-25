# G06 — Normalized Logical Crow's-Foot ERD (`DIAG-G06`)

- **Status:** `proposed` (authored by JWD-099; awaiting semantic baseline review in JWD-111 and SQLite physical DDL design in JWD-100 / JWD-007).
- **Owner task:** `JWD-099` | **First consumers:** `JWD-100`, `JWD-007`
- **Requirements:** `FR-021`, `FR-023`, `FR-024`, `FR-027`, `FR-029`, `FR-037`, `FR-038`, `FR-040`, `FR-042`, `NFR-008`, `NFR-013`, `NFR-016`
- **ADRs:** [ADR-0002](../adr/0002-local-data-and-unknown-writes.md), [ADR-0007](../adr/0007-drafts-receipts-and-transient-history.md)

## Scope and relational boundary

These logical crow's-foot diagrams normalize every durable entity group in [DATA_MODEL.md](../DATA_MODEL.md) with candidate/composite keys, cardinality, and optionality.

- **Explicitly outside the SQL boundary:** Remote Jira worklog collections, published snapshots, reconciliation candidates, requested-range coverage, last-refresh timestamps, and report indexes live **only in bounded session RAM** (`FR-038`) and are never tables here.
- **Explicitly excluded secrets:** No API tokens, authorization headers, backup passwords, or OS unlock keys appear in any logical relation (`CONNECTIONS.credential_ref` and `BACKUP_CATALOG.safe_key_ref` store non-secret references only).

## 1. Workspace, connections, assigned queries, timer, and tools

- Editable source: [g06-logical-erd-workspace.mmd](g06-logical-erd-workspace.mmd) | Rendered SVG: [g06-logical-erd-workspace.svg](g06-logical-erd-workspace.svg)
- Text alternative: `LOCAL_PROFILE` owns `LOCAL_PROJECTS` → `LOCAL_TASKS`, isolated `CONNECTIONS` (candidate unique key on `(provider_kind, resource_id, verified_user_id)`), `PREFERENCES`, at most one `ACTIVE_TIMER` (`TIMER_PAUSES`, `TIMER_SLEEP_GAPS`), `NOTES` → optional `LINKED_NOTE_FILES`, `TEMPLATES`, `RECENTS`, and `BACKUP_CATALOG`. `SCHEMA_MIGRATIONS` tracks transactional schema versions. `CONNECTIONS` scopes `EXTERNAL_WORK_ITEMS` independently from `ASSIGNED_QUERIES` and `ASSIGNED_QUERY_MEMBERS` so Summary or direct lookups never redefine the assigned Issues list.

![G06 Logical ERD — Workspace, Connections, Issues, Timer and Tools](g06-logical-erd-workspace.svg)

## 2. Active drafts, publication attempts, and surviving minimal identity

- Editable source: [g06-logical-erd-publication.mmd](g06-logical-erd-publication.mmd) | Rendered SVG: [g06-logical-erd-publication.svg](g06-logical-erd-publication.svg)
- Text alternative: `LOCAL_WORKLOGS` holds full payloads only for local-only or unresolved entries (optional `project_id`, `task_id`, and at-most-one `connection_id`). Active staged changes live in `PENDING_CHANGES` (1:0..1 per draft), owning `PUBLICATION_OPERATIONS` → `PUBLICATION_OPERATION_STEPS` and optional unresolved `CONFLICTS`. `PUBLICATION_RECEIPTS` and `EXTERNAL_ASSOCIATIONS` are keyed by `operation_id` / `(connection_id, remote_worklog_id)` and have **zero foreign key** to `LOCAL_WORKLOGS`, allowing confirmed full-row cleanup without dangling references.

![G06 Logical ERD — Active Drafts, Publication and Surviving Minimal Identity](g06-logical-erd-publication.svg)

## Conceptual-to-relational mapping and deliberate denormalization

| G05 Conceptual Entity | G06 Logical Relation(s) | Candidate / Composite Key & Normalization Notes |
| --- | --- | --- |
| `LOCAL_PROFILE` | `LOCAL_PROFILE`, `SCHEMA_MIGRATIONS`, `PREFERENCES` | `profile_id` PK; `(profile_id, pref_key)` composite PK. |
| `LOCAL_PROJECT` / `LOCAL_TASK` | `LOCAL_PROJECTS`, `LOCAL_TASKS` | Profile/project-scoped UUID PKs; archival flags preserve historical associations. |
| `CONNECTION` | `CONNECTIONS` | `connection_id` PK; unique `(provider_kind, resource_id, verified_user_id)` prevents duplicate bindings. |
| `EXTERNAL_WORK_ITEM` | `EXTERNAL_WORK_ITEMS`, `ASSIGNED_QUERIES`, `ASSIGNED_QUERY_MEMBERS` | Composite PK `(connection_id, remote_item_key)` keeps shared issue entities separate from query membership `(query_id, remote_item_key)`. |
| `ACTIVE_TIMER` / `PAUSE_SEGMENT` | `ACTIVE_TIMER`, `TIMER_PAUSES`, `TIMER_SLEEP_GAPS` | Unique `profile_id` enforces one timer; composite PKs `(session_id, paused_at_utc)` and `(session_id, gap_start_utc)`. |
| `LOCAL_TOOL_ITEM` (`NOTE`/`TEMPLATE`) | `NOTES`, `LINKED_NOTE_FILES`, `TEMPLATES`, `RECENTS` | Table-per-concrete-subtype cleanly separates purpose-bound file handles from template defaults. |
| `LOCAL_WORKLOG` / `PENDING_CHANGE` / `PUBLICATION_OPERATION` / `OPERATION_STEP` / `CONFLICT_RECORD` | `LOCAL_WORKLOGS`, `PENDING_CHANGES`, `PUBLICATION_OPERATIONS`, `PUBLICATION_OPERATION_STEPS`, `CONFLICTS` | Active unresolved rows only; unique `attempt_id` + `bound_revision` support atomic send claims (`FR-042`). |
| `PUBLICATION_RECEIPT` / `EXTERNAL_ASSOCIATION` | `PUBLICATION_RECEIPTS`, `EXTERNAL_ASSOCIATIONS` | **Deliberate denormalization:** `original_local_id` is stored as a retained value (no FK to `LOCAL_WORKLOGS`) so atomic full-payload cleanup (`FR-037`) leaves minimal confirmation identity intact without dangling keys. |

## Representative synthetic scenario walkthrough

1. **Two isolated connections:** Two `CONNECTIONS` rows with distinct `(resource_id, verified_user_id)` hold separate `EXTERNAL_WORK_ITEMS`, `PUBLICATION_RECEIPTS`, and `EXTERNAL_ASSOCIATIONS` keyed by `connection_id`; colliding Jira keys never merge.
2. **Unassigned local draft:** A `LOCAL_WORKLOGS` row with `project_id = NULL`, `task_id = NULL`, `connection_id = NULL` persists offline with zero `PENDING_CHANGES` or `PUBLICATION_OPERATIONS`.
3. **Pending split:** One `split_group_id` links two `PENDING_CHANGES` / `PUBLICATION_OPERATION_STEPS` rows (`step_index = 1, 2`), preserving `preserves_original_id = true` on the updated original worklog and retaining unresolved payloads on partial outcomes.
4. **Receipt-only identity after cleanup:** Confirmed publication atomically inserts `PUBLICATION_RECEIPTS` (`original_local_id` retained as value) + `EXTERNAL_ASSOCIATIONS` and deletes the completed `LOCAL_WORKLOGS`, `PENDING_CHANGES`, `CONFLICTS`, and `PUBLICATION_OPERATIONS` rows with zero FK violations.
