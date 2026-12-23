# Data model and lifecycle

Status: proposed schema, implemented by JWD-007 and feature tasks. No database or business repository exists in the starter. SQLite is local per-user app data; credentials are held separately by the OS.

## Entities and keys

| Entity/table | Key and main fields | Lifecycle |
| --- | --- | --- |
| schema_migrations | version, checksum, applied_at | Transactional migration history; verify integrity before startup |
| accounts | account_key derived from canonical tenant/accountId; email, display name, timezone, auth mode, credential reference | Save only after /myself verifies; never store token |
| preferences | scope_kind, scope_key, name, typed value | Explicit global appearance vs account target/timezone/streak |
| issue_entities | account_key, issue_key, Jira id, typed fields, fetched_at | Read snapshot; not the assigned-query membership |
| assigned_queries / assigned_members | account_key, query_hash, generation, complete, ordered issue keys | Valid empty completion; replace membership only after successful full query |
| worklog_entities | account_key, Jira worklog id, issue key, started instant/offset, seconds, comment representation, author | Jira authority; preserve scope and ID |
| worklog_months | account_key, timezone/query scope, month, generation, state, failure details | Complete only after all pages/issues succeed; distinguish stale/partial/failed |
| active_timer | account_key, session UUID, issue key/summary, started instant, paused_at, accumulated pause, revision | One active session per app policy; atomic revisioned updates and restart recovery |
| operation_journal | operation UUID, account_key, kind, input snapshot, state, known Jira IDs, step, generation, timestamps | Write intent before network send; unknown is never auto-replayed |
| issue_notes | account_key, issue_key, text, updated_at | Durable local tool; bounded text and explicit file exchange |
| templates | account_key, UUID, name, issue key optional, seconds, description, order | Apply opens shared review; no network write until save |
| recent_issues | account_key, issue_key, last_used_at | Bounded/de-duplicated; mutation confirmation updates recency |
| linked_note_files | account_key, approved native file reference, last_confirmed_write | OS adapter owns handles/paths; UI cannot submit arbitrary writes |

## State transitions

Operation states: `prepared -> sending -> confirmed | rejected | unknown`; reconciliation may confirm/reject with explicit evidence. A crash leaving `sending` is recovered as unknown until reviewed. Split uses distinct step records and preserves the original/known new IDs. It cannot be made atomic across Jira and SQLite; do not treat a local SQL transaction as a remote transaction.

Month states: `missing -> loading -> complete | partial/failed`; a generation change discards stale workers before storage and notification. An account erase removes complete markers as well as entities. Cache keys include all scope inputs that change membership or dates.

## Time and units

Persist UTC instants plus IANA zone configuration and necessary original Jira offset/representation. Durations are checked integer seconds; local calendar dates are separate date values, not UTC midnight guesses. Use local inclusive date boundaries or mathematically equivalent half-open instant ranges; test both midnight edges and DST. Never encode elapsed time as the count of UI refresh ticks.

## Retention, disconnect and erase

Disconnect deletes OS credentials and connection identity availability; retained local tools are inaccessible under another account namespace. Erase advances the generation, stops ownership/subscriptions, removes owned SQLite records/files and OS credentials, and reports partial cleanup. Jira worklogs and user-exported files remain unaffected. SQLite deletion is logical data removal; secure physical erasure from SSDs/backups is not promised. Logs are minimized/redacted with bounded retention defined before release.

## Backup and upgrade

Use schema version/checksums and transactional migrations with pre-upgrade backup when required. Test interruption and recovery on synthetic prior databases. Backups do not include OS-held tokens; restore may require reconnection. Unsupported newer schemas must fail safely, not auto-reset. Final retention/backup UX is reviewed in JWD-048.
