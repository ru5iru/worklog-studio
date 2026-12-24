# Data model and lifecycle

Target schema for JWD-007/JWD-058 and feature tasks. No database exists in the starter. This revision replaces the permanent imported/published ledger described in the [pre-critique specification](history/2026-12-23-pre-critique-PROJECT_SPECIFICATION.md).

## Durable local entities

| Entity | Identity / content | Lifecycle |
| --- | --- | --- |
| local_profile | UUID, display name, created_at | One device-local personal profile; no hosted identity |
| schema_migrations | Version, checksum, applied_at | Recoverable transactional schema history |
| local_projects / local_tasks | Profile-scoped UUIDs, labels, archival | Provider independent; historical associations survive archival |
| connections | UUID, profile, provider/resource, verified user, safe name, credential reference, generation | Multiple connections; duplicate provider/resource/user bindings detected; no token in SQL |
| preferences | Typed profile/connection values | Reporting timezone/target/weekend/display plus backup frequency/retention |
| external_work_items / assigned_queries / members | Connection-scoped item metadata and separate assigned-query membership | Preserve assigned-list identity. This is not a worklog-history table; bound retained issue metadata independently |
| local_worklogs | UUID, profile, optional project/task/target, UTC start/zone, checked seconds, description, revision/state | Complete content only for local-only/unpublished work, including rejected, active conflict and Needs checking cases |
| pending_changes | Entry revision, create/update/delete/split, necessary base/desired payload, group, confirmation state | Only active unpublished changes; never silently overwritten by passive refresh |
| publication_operations / steps | Operation/attempt IDs, entry/revision, target, prepared/sending/rejected/unknown state, known step IDs and necessary payload | Atomic durable owner before send; full intent retained only while unresolved or needed by an unfinished group |
| publication_receipts | Operation ID, original local ID, connection/remote worklog IDs, kind/outcome, timestamps and minimal association references | Durable confirmation metadata; no published duration/description/full base or provider JSON; not a counted worklog |
| external_associations | Connection/remote worklog ID -> local project/task/note references as needed | Keep local meaning independently of the deleted full worklog row; references cannot require a nonexistent local-worklog foreign key |
| conflicts | Active change ID and necessary base/local/latest comparison plus revision | Only while unresolved; purge completed payload with publication cleanup |
| active_timer / pauses / sleep_gaps | One session ID/profile, reference, timestamps, revision, pause/gap decisions | Shared main/floating/tray authority; local save resolves once |
| notes / templates / recents | Profile/local-item or connection-scoped references and user content | Durable local tools, not a back door for automatically persisting fetched worklogs |
| linked_note_files | Purpose-bound native reference and last write outcome | No renderer-submitted arbitrary path authority |
| backup_catalog | Backup ID/type/schema/time/status/location and safe key reference | Completed encrypted artifacts only; no passwords/tokens/keys |

Original local IDs survive in receipts as identity values after their full row is removed. Do not create dangling SQL foreign keys. Connection IDs/generations, entry revisions, operation attempts and provider versions are distinct types.

## Session-only data

Remote worklog collections, published record snapshots, recent reconciliation candidates, requested-range/month coverage, last-refresh metadata and report indexes live in bounded process memory. They are never automatically inserted into SQLite, logs, diagnostic dumps or backup payloads. History is cleared on relevant lock/disconnect/erase and app quit. Last-refresh time describes the current session/read result, not a durable offline history promise.

Passive fetching and reporting have zero external mutations and zero historical worklog inserts. Explicitly choosing Edit, Duplicate or Split may create a local unpublished payload from selected remote content; explain that active edits are durable and backed up until resolved. Local issue notes entered by the user remain durable independently.

User-directed CSV is an explicit export of selected content and can contain fetched history. It is not an automatic cache.

## Publication cleanup transaction

1. Save/stage creates or updates a full local unpublished entry without provider mutation.
2. Final per-entry approval binds exact revision, connection, target, changes and attempt; a stale approval cannot send.
3. Atomically claim and journal the intent before network send. Unique constraints plus ownership checks prevent two callers sending one entry revision.
4. A confirmed remote result supplies known IDs/outcome. In one local transaction write the minimal receipt/required associations and delete completed worklog content, pending/base/conflict snapshots and full operation/step bodies no longer needed.
5. Return durable success only after local commit. A cleanup failure must leave recoverable data, not a half-deleted draft. Restart converts an unresolved sending boundary into Needs checking.
6. Definite rejection retains the draft/error. A send that may have applied without confirmation retains the draft/full necessary payload as Needs checking. Do not clean it or automatically resend.
7. Partial splits keep known IDs and payloads needed by unfinished steps; an acknowledged part does not justify discarding unresolved group recovery data.

A refresh failure after a durable receipt does not undo confirmed publication. Confirmed delete also clears its completed full payload. A post-delete Undo buffer, if offered, is memory-only with explicit session/expiry limits; recreation creates a new draft and requires new approval. Minimal receipts cannot reconstruct content after restart.

## Reports and deduplication

Combine local-only/unpublished work with temporarily fetched verified-user remote worklogs. Trusted identity is connection plus remote worklog ID; receipt/association rows add identity/local labels only and never minutes. Independent connections are not merged by key, description or duration. Detect duplicate connections to the same verified resource/user.

Known-ID pending updates overlay their remote contribution once. Pending deletion/split effects are explicit working-view states. A lost-create acknowledgement with no reliable ID cannot be guessed from similar text/time/duration: show Needs checking amounts separately from verified combined totals until guided reconciliation resolves identity. Preserve the retained work visibly; never hide uncertainty under an exact-looking combined total.

Complete combined totals require all requested source/range coverage to succeed. If Jira is unavailable or incomplete, default to the labelled local-only scope: Local entries only; Jira history unavailable. This contains durable local-only/unpublished work and explicitly described pending effects, not a persisted published history. Local-only CSV has a scope field/filename and user-visible label. Any unresolved values remain marked uncertain.

Other authors in issue inspection remain read-only memory data outside personal totals. Provider-wide estimate/spent reports keep their distinct labels. Heatmap range stays independent; grid/metrics/CSV share native selected-period calculations.

Clean remote edits/deletions appear on the next successful on-demand read, so there is no permanent published row to mirror. Missing/forbidden responses alone are not proof of deletion for an active pending operation. Fresh comparison still protects explicitly staged edits from overwriting external changes.

## Needs checking and restore

Operation states: prepared -> sending -> confirmed | rejected | unknown. UI maps unknown to Needs checking. Only attempts known to precede send are safely unsent. Cancellation cannot retract a possible remote commit.

Guided recovery reads bounded recent candidates into memory. Known IDs or a provider-supported operation marker can supply evidence; similarity alone cannot auto-link or prove absence. Explicit supported linking commits receipt/cleanup without a mutation. Unclear cases stay held. An explicit not-applied decision returns to review and still needs a fresh per-entry approval.

Restored snapshots can predate later publication and therefore contain an apparently unsent draft already present in Jira. Hold provider-bound restored drafts for remote reconciliation; restoration/reconnection never schedules a send. A local receipt cannot establish exactly-once external writes across backups or devices.

## Retention and removal

Durable UTC instants, IANA zones and checked integer seconds apply to active local content. Never resume a restored historical timer automatically.

Disconnect removes only its token, advances generation and clears its transient history. Keep labelled local work, minimal receipts and associations unless the user explicitly erases them. Reconnection verifies the same remote identity. Erasure explains pending/unknown work, owned backups/keys and partial cleanup; it never deletes provider work or user exports.

SQLite deletion normally makes pages reusable and need not immediately shrink the database file. Measure database/WAL growth and reuse across repeated cleanup; choose checkpoint/occasional compaction policy from evidence instead of expensive compaction after every send. See the official source in RESEARCH_NOTES.md.

Logical content cleanup is not forensic erasure of WAL/free pages/OS remnants. Earlier encrypted backups may retain formerly unpublished content until their retention rotates; manual exports remain user controlled. Never promise that a local backup can undo a remote publication.

See [backup/recovery](BACKUP_RECOVERY.md), [IPC](INTERFACE_CONTRACTS.md) and [provider API](PROVIDER_API.md).

## Planned data diagrams

[Diagram groups](DIAGRAM_PLAN.md) G04-G07 separate the domain class model, conceptual EER, normalized logical ERD and proposed SQLite physical ERD (JWD-097 through JWD-100). G09 supplies lifecycle/transaction states. Remote history stays visibly outside SQL; surviving receipt IDs are values rather than dangling draft foreign keys. JWD-007 must reconcile physical columns/constraints/indexes with actual migration DDL and synthetic schema inspection. Proposed diagrams do not establish an implemented schema.
