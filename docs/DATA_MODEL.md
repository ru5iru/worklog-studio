# Data model and lifecycle

Proposed schema owned by JWD-007/JWD-058 and feature tasks. No database exists in the starter. Local profile IDs and local worklog IDs are independent of Jira.

| Entity | Identity and fields | Ownership/lifecycle |
| --- | --- | --- |
| local_profile | UUID, display name, created_at | One personal profile per installation; no hosted identity |
| schema_migrations | version, checksum, applied_at | Transactional, recoverable version history |
| local_projects / local_tasks | UUID, profile_id, name, project_id when applicable, archived_at | Provider-independent; archival preserves historical references |
| connections | UUID, profile_id, provider_key, canonical site/resource, verified remote user ID, safe display name, credential reference, state, generation | Many per provider; unique profile/provider/resource/verified-account binding; token never stored in SQLite |
| preferences | profile or connection scope, typed key/value | Profile reporting timezone/daily target/weekend rule/display; connection API metadata never redefines the combined calendar |
| external_work_items | connection_id plus external_id, display key, provider project reference, typed normalized fields, optional capability metadata, fetched_at | Keys can collide across connections; provider JSON is adapter-owned |
| assigned_queries / members | connection_id, query scope/hash, generation, completion, ordered item references | Membership separate from shared external entities |
| local_worklogs | UUID, profile_id, optional local project/task, started instant/zone, integer seconds, plain description, local revision, working state | Includes local-only drafts and imported records; one counted ledger row per identity |
| publication_links | local_worklog_id unique, connection_id, work_item_id, remote_worklog_id when known, acknowledged snapshot/version | At most one external destination per worklog; remote key unique within connection |
| pending_changes | UUID, entry revision, kind create/update/delete/split, base snapshot, desired snapshot, group_id, review state | Local only until explicit Publish; an edit while an operation is in flight cannot mutate that reviewed operation |
| remote_snapshots | connection_id, remote worklog ID, latest content/version, author, fetched_at, deletion marker | Retain base separately while a local edit is dirty; avoid duplicate ledger rows |
| month_sync | connection_id, query/zone/month, generation, missing/loading/complete/partial/failed | Complete only after all required pages/items succeeded |
| publication_operations / steps | UUID, connection_id, source entry/revision, target, kind, prepared/sending/confirmed/rejected/unknown, known IDs, generation, timestamps | Durable intent and outcome; split steps are separate and ordered |
| conflicts | change_id, base/local/latest safe snapshots, detected_at, resolution/review revision | User resolution followed by fresh preflight; no silent remote overwrite |
| active_timer / pause_intervals / sleep_gaps | session UUID, profile, local/external work reference, start, pauses, revision, unresolved gap and include/exclude decision | One per device/profile; saved local draft resolves timer; no remote dependency |
| notes / templates / recents | profile ID, local item or connection-scoped external reference, content and update metadata | Local tools survive unrelated disconnects; no secret fields |
| linked_note_files | approved native file reference and last write outcome | OS adapter owns selection; renderer cannot submit arbitrary paths |
| backup_catalog | safe backup ID/type/schema/time/status/location, key reference when device-bound | No password/key/token in catalogue; entries correspond to completed encrypted artifacts |

## Data authority and reporting

`local_worklogs` is the counted ledger. For an app-created published worklog, import matches `(connection_id, remote_worklog_id)` to its publication link and updates the acknowledged snapshot instead of appending a second row. External-only worklogs obtain a local ID on first import. Repeated imports are idempotent. Never merge entries merely because two accounts have matching keys, descriptions or duration.

Personal totals include the verified connection user's remote worklogs. Other authors visible in an issue inspector remain read-only provider snapshots outside the counted personal ledger; provider-wide estimate/spent reports keep their explicit separate scope. Duplicate connections to the same provider/resource/user are detected rather than counted twice.

A local draft may have no external link. Binding a target is explicit and cannot silently move an already published record between accounts. A local project label and an external Jira project reference are separate; assigning a local project never creates/renames a remote project.

While dirty, keep base, desired local and latest available remote content. Refresh cannot erase a pending edit, deletion or split. Summary uses the current local working view with state/scope filters; pending-delete effects and draft time are labelled. The external-estimate report retains provider-wide totals, separate from local period totals. A disconnected cached view is stale, never a live zero.

## State machines

Local workflow: `local draft -> ready for review -> publishing -> published`, with explicit `rejected`, `conflict` and `unknown` paths. Editing published content creates a pending desired revision; deletion creates a tombstone until acknowledged. Undo before remote deletion cancels the pending deletion. Undo after confirmed deletion creates a new local draft that needs explicit publication and receives a new remote ID.

Operation workflow: `prepared -> sending -> confirmed | rejected | unknown`. Crash after send is unknown. Explicit reconciliation can record observed evidence; no automatic replay. Split groups preserve the original remote ID and known second ID. Local SQL atomicity cannot make provider requests atomic.

Keep local revision, provider version and connection generation distinct. Use conditional provider writes when supported and fresh comparison otherwise; no guaranteed race-free update without provider support. All IDs/scopes and bounded inputs are revalidated in Rust.

## Time, retention and recovery

Persist UTC instants, IANA zone and needed original provider representation. Use checked integer seconds and separate local calendar dates. Retain explicit pause/sleep-gap decisions and reject negative/overflow durations. Restore never silently resumes a historical timer.

Disconnect removes only that connection's secret, advances its generation and leaves labelled local work/history. Reconnection must verify the same remote identity before reusing links. Removing connection metadata or local data requires stated retention choices for pending/unknown operations. Erasure never deletes provider worklogs. Clear automatic backup/key consequences explicitly; user-exported files remain user-controlled.

Encrypted backup payloads include consistent profile/project/task/ledger/pending/journal/tool state and safe connection identities. They exclude API tokens, device-held keys and app-unlock material. Restore validates bounds/schema/references before replacing the active workspace, uses an encrypted pre-restore snapshot, starts connections disconnected and requires fresh remote comparison. No restored queue auto-runs. See [backup contract](BACKUP_RECOVERY.md).
