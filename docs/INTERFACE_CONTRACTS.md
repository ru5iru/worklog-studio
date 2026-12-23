# Native application interface contracts

## Implemented starter command

`bootstrap_info()` is the only registered command, allowed for the main window by generated allow-bootstrap-info permission. It returns non-secret metadata:

```json
{"schemaVersion":1,"kind":"starter","appVersion":"0.0.0","businessLogicRuntime":"rust"}
```

This says nothing about provider connectivity, profiles, data, timers or encryption. Browser preview cannot invoke a native Rust process. Native execution remains unverified until JWD-001/JWD-002.

## Planned command groups

These names are contracts to finalize in JWD-006/JWD-059, not callable starter commands. A command expresses a use case, never generic HTTP, SQL, path access or shell execution.

| Group | Rust-owned behavior |
| --- | --- |
| profile_create/open/lock/unlock | One device-local identity; optional OS verification; native authorization of all sensitive commands |
| project/task management | Provider-independent local entities and historical archival |
| connections_list/verify/add/test/disconnect | Multiple profile-owned connections; safe identity/status and native OS token reference; no stored token readback |
| work_items_load/find/inspect | Connection-bound complete collections/snapshots and available capabilities |
| worklog_validate/save_draft/stage_update/stage_delete/stage_split/duplicate/bulk_draft | Persist local desired revisions and preview; **zero external mutations** |
| publication_preview/publish_selected | Exact selected revisions, targets and operation groups; explicit reviewed send intent and per-step outcome |
| conflict_compare/resolve and operation_reconcile | Base/local/latest differences, explicit decisions and fresh preflight; unknown outcomes cannot masquerade as retryable rejections |
| issue_transition | Separate explicit online Jira action; not automatically applied by worklog Publish |
| timer_start/pause/resume/review/save_local/discard/resolve_sleep_gap | One persistent profile session with expected revision and local draft save semantics |
| summary_load/filter/export_csv | Native selected-period views, deduplicated ledger totals and explicit incomplete/provider-wide scope |
| notes/templates/recents/preferences | Durable local tools with explicit local-item or connection-scoped references |
| backup_status/configure/export/restore_preview/restore_commit | Encrypted data, native file selection, transient export password, validation and recoverable replacement |
| erase_local_data / window_show / app_quit | Explicit consequences, generation boundaries, tray/timer lifecycle and partial-failure feedback |

Use bounded typed DTOs, expected local revision and trusted profile/connection resolution. Do not use a renderer-supplied account to select another account's token. Do not return secrets, raw upstream bodies or backup passwords. Export/import dialogs return purpose-bound native handles rather than arbitrary write authority.

## Publication inputs and outcomes

A reviewed operation binds operation ID, local entry/revision, connection ID, external item and optional base snapshot/version. Repeated submission of the same in-progress/confirmed intent returns its current result, not another send. A later local edit creates a separate revision and invalidates stale review.

Outcomes are `confirmed` (known remote ID/state), `rejected` (known not applied), `conflict` (detected preflight mismatch) or `unknown` (may have applied after send). Persist each independently. A partial split records every step and known ID. Before a user's explicit retry, revalidate/preflight; an unknown operation requires reconciliation first. A follow-up refresh failure does not turn a confirmed mutation into failure.

Suggested safe errors: INVALID_INPUT, PROFILE_LOCKED, NOT_CONNECTED, UNSUPPORTED_CAPABILITY, AUTH_REJECTED, FORBIDDEN, RATE_LIMITED, INCOMPLETE_COLLECTION, NETWORK_UNAVAILABLE, CONFLICT, OUTCOME_UNKNOWN, STALE_REVISION, STORAGE_UNAVAILABLE, CREDENTIAL_STORE_UNAVAILABLE, BACKUP_INVALID, BACKUP_PASSWORD_REJECTED, CANCELLED and INTERNAL_ERROR. Include safe message, correlation/operation ID and retry/reconcile guidance.

## Provider/network and time rules

The [provider API](PROVIDER_API.md) owns external representations. Jira retains validated paths, complete pagination, approximately 30-second budgets, bounded bodies, maximum three attempts, reference status-specific retries and four global concurrent reads/bulk writes. Never replay ambiguous mutation transport failures. Final tuning requires measured evidence.

Durations: `30` means 1800 seconds, `45m` 2700, `1.5h` 5400, `1h 30m` 5400. Reject nonpositive/overflow/unsupported day units. Rust owns configured-zone conversion and explicit DST ambiguity/nonexistent-time handling. At publication, apply reference Jira estimate formulas using fresh supported totals; split retains estimates and original ID.

Events carry schema, safe profile/connection/session scope, generation and revision. Consumers ignore stale revisions. Lock/disconnect/erase suppress invalid sensitive events; secondary windows fetch a fresh authoritative snapshot on reopening. All timer surfaces share one service; they do not maintain elapsed tick counters.
