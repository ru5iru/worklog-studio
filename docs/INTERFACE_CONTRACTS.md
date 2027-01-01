# Native application interface contracts

## Implemented starter and core ports (`JWD-002`–`JWD-006`)

- **Native diagnostic commands (`JWD-002`–`JWD-004`):** `bootstrap_info`, `diagnostic_ipc_probe`, `dev_credential_roundtrip_probe` (main only; remove before `JWD-049`), and `diagnostic_sequence_*` / `open_diagnostic_child_window` / `close_diagnostic_child_window` (main vs restricted `diagnostic-child` capability).
- **Portable Rust core contracts & ports (`JWD-006`):** Defined in [crates/worklog-core/src/contracts.rs](../crates/worklog-core/src/contracts.rs) and [crates/worklog-core/src/ports.rs](../crates/worklog-core/src/ports.rs) with zero Tauri, DOM, SQLite, or provider JSON dependencies.
  - **Validation limits:** `MAX_NAME_LEN = 120`, `MAX_DESCRIPTION_LEN = 4_000`, `MAX_PAGE_LIMIT = 200`, `MAX_ERROR_MESSAGE_LEN = 256`, `MAX_ID_LEN = 96`, `MAX_WORKLOG_DURATION_SECS = 2_678_400` (31 days).
  - **Concrete callers:** React UI (implemented in `JWD-087`) calls Tauri command handlers in `src-tauri`; Tauri handlers invoke `worklog-core` use cases; core use cases call `ClockPort`, `IdGeneratorPort`, `ProfileRepository`, `WorklogRepository`, `ConnectionRepository`, `CredentialStore`, and `BackupPort` implemented by native adapters (`JWD-007`+).
  - **Error sanitization:** `AppError` pairs every canonical `AppErrorCode` with actionable `ErrorGuidance`, optional `OperationId`, bounded single-line text, and automatic redaction of `Bearer`/`Basic`/`Authorization:` secret headers. Implementation now covers the local/Jira/timer/maintenance subset; see [CURRENT_STATE.md](CURRENT_STATE.md), [bridge.ts](../frontend/src/bridge.ts), [contracts.ts](../frontend/src/contracts.ts) and native handlers. Summary/export and notes/templates/recents now have source/task evidence through JWD-041; remaining palette/preferences/backup and corrective native context commands remain task-owned. This summary changes no DTO or command behavior.

## Product command contracts and implementation coverage

JWD-006/JWD-059 established the core/provider boundaries; implementing tasks own concrete bounded DTOs. The table includes implemented and future use cases; TASKS.json and source define coverage. These contracts never grant generic HTTP/SQL/path/shell authority. Visual adoption uses the existing bridge, adding a narrow reviewed preference interface only if its implementing task actually needs one.

| Group | Native behavior |
| --- | --- |
| profile create/open/lock/unlock | One local identity and optional OS verification; enforce sensitive-command authorization |
| projects/tasks and local entries | Durable provider-independent local work; saved list/daily total works offline |
| connections verify/add/test/disconnect | Multiple trusted identities and OS credential references, no token readback |
| work items find/search/inspect | Complete connection-bound collections; separate assigned membership |
| worklog validate/save/stage edit/delete/split/duplicate/bulk | Necessary durable unpublished payloads only, with zero external mutations |
| publication preview/confirm entry/publish confirmed | One entry/revision/attempt approval; exact target and payload; durable claim and outcome |
| operation check/link/resolve not applied | Guided Needs checking recovery using read-only temporary candidates and explicit evidence |
| conflict compare/resolve | Active base/local/latest comparison, explicit resolution and fresh preflight |
| issue transition | Separate explicit per-issue confirmation and online action |
| timer start/pause/resume/review/save locally/discard/resolve sleep | Persistent revisioned session; local save resolves, no provider dependency |
| report load range/refresh/filter/export CSV | Bounded session history, local merge, scope/completeness and last-refresh metadata |
| notes/templates/recents/preferences | Durable local user tools and safe references |
| backup status/configure/export/restore preview/commit | Daily/three defaults, configurable Never, native file selection and validated encrypted replacement |
| window show / app quit / erase | Single-instance routing, explicit active-timer Quit choices and generation-safe removal |

UI may retain presentation state, not credentials or a durable history mirror. Use trusted native profile/connection lookup, expected revisions, bounds/enums and purpose-bound native file handles. Do not accept arbitrary URLs, credential lookup keys, SQL, paths or request bodies.

## Confirmation and publication

A confirmation binds profile/connection, local entry/revision, operation/attempt, destination, kind and exact change summary. Each bulk entry gets its own confirmation; skipped/cancelled approvals cannot send. Changed data invalidates approval. A retry requires a new explicit approval after safe resolution/preflight; rate limiting does not authorize silent resend.

Split review obtains separate approvals for both affected result entries before the first ordered step. Each step records known IDs/outcome; unresolved group data survives a partial split. A repeated submission returns the existing intent status rather than sending again. Native transaction/uniqueness checks enforce ownership even with competing callers.

A durable confirmed result atomically stores minimal receipt/associations and removes completed full worklog, base, pending/conflict and operation payloads. Return safe outcome metadata and a refresh instruction, not a second permanent published ledger entry.

Outcomes:
- Confirmed: known remote outcome plus committed local receipt/cleanup.
- Rejected: known not applied; retain draft with safe error.
- Conflict: detected preflight mismatch; no mutation until explicit resolution and new approval.
- Unknown / Needs checking: may have applied after send; keep necessary draft/operation data without automatic retry.

If provider confirmation arrives but the local commit fails, preserve recoverability and distinguish the storage failure; do not lose the only known ID. Crash recovery treats an unresolved sending boundary as uncertain. A failed follow-up read does not turn a durable confirmed mutation into failure.

## Guided recovery

Check publication reads bounded candidates without mutation. Known IDs or provider-supported markers can establish identity; similarity alone is insufficient. A user's supported matching-record selection links the remote ID and commits receipt/cleanup. Unclear evidence stays Needs checking. An explicit not-applied resolution returns to normal review, not an immediate send.

Unknown candidates and amounts remain separate from verified combined totals until identity is resolved. Restored provider-bound drafts are held for checking even if the older snapshot predates the actual publication.

## Report response

Return schema, source scopes/connection generations, requested range, coverage, last-success time, bounded rows/page cursor, prepared metrics and unresolved counts/amount labels. The native session owns fetched history and coverage; no report/history command writes those bodies to SQL/backups.

Complete combined mode merges verified-user remote rows and local unpublished overlays once. Unavailable/incomplete Jira coverage gives local-only mode with Local entries only; Jira history unavailable. Local-only exports use explicit scope/state/source fields, labelled filename and native save feedback. CSV may intentionally include history only under the user's selected export.

Opening reports, manual refresh and affected confirmed publication trigger reads. There is no periodic/tray poll. Heatmap uses its independent window and estimate reports label provider-wide totals.

## Errors, time and events

Safe error codes include INVALID_INPUT, PROFILE_LOCKED, NOT_CONNECTED, UNSUPPORTED_CAPABILITY, AUTH_REJECTED, FORBIDDEN, RATE_LIMITED, INCOMPLETE_COLLECTION, NETWORK_UNAVAILABLE, CONFLICT, OUTCOME_UNKNOWN, STALE_REVISION, STORAGE_UNAVAILABLE, CREDENTIAL_STORE_UNAVAILABLE, BACKUP_INVALID, BACKUP_PASSWORD_REJECTED, CANCELLED and INTERNAL_ERROR. Include safe guidance and correlation/operation ID; never raw bodies, secrets or passwords.

Read timeouts/bodies/pages/retries remain bounded; provisional limits are approximately 30-second budgets, up to three read attempts, four global reads/writes and one month at a time. No automatic write attempts. Final tuning needs measured evidence.

Duration examples (`crates/worklog-core/src/time_input.rs`, `JWD-012`): `30` means `1800` seconds; `45m` means `2700`; `1.5h` and `1h 30m` mean `5400`. Reject zero, negatives, overflow, and day/week/second units (`d`, `w`, `s`). Rust owns configured IANA-zone conversion (`jiff 1.1.1` bundled TZDB): nonexistent spring-forward DST gaps (e.g. `America/New_York` `2026-03-08T02:30`) and repeated fall-back folds (e.g. `America/New_York` `2026-11-01T01:30`) fail closed under `DstResolutionPolicy::RejectAmbiguous` and require explicit `UseEarlierOffset` / `UseLaterOffset` resolution rather than silent normalization. Quarter-hour default rounding (`round_quarter_hour_default`) rounds half-up (`:07` -> `:00`, `:08` -> `:15`, `:53` -> next hour `:00`) with full day/month/year rollover (e.g. `2026-12-31 23:55` -> `2027-01-01 00:00`).

Events carry schema, safe scope, generation and revision. Ignore stale revisions, suppress locked sensitive events and purge transient history on lock/disconnect/erase/quit. Main/floating/tray share one timer service. Quit offers Save locally and quit, Pause and quit, or Cancel; failed local save keeps the session and app open.

## Planned interaction diagrams

[DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) G03/G08 map ports and trust; G09-G15 specify state, offline/lock, Jira/publication/recovery, maintenance, timer, reporting and backup interactions. Every sequence labels confirmations, authorization, revision/generation checks, local transactions, uncertain send boundaries and failure recovery. JWD-006/JWD-059 and subsequent implementations reconcile actual DTOs/events/capabilities with the diagrams; rendering alone does not validate interface behavior.

## Start values (JWD-151)

Every `startLocalIso` request field accepts a local `YYYY-MM-DDTHH:MM` or an exact source instant, which is stored unchanged. `LocalWorklog.startLocalIso` is the Rust-rendered local value. `clock_now { ianaZone }` returns `{ schemaVersion, ianaZone, localIso }`, falling back to UTC for an unknown zone.
