# Owner-approved requirements revision

Date: 2026-12-23. Accepted input: 37174174c5559cb7a198f1a010470d4223ca7541. Source: iterative owner answers followed by **No additions; use the gathered requirements**. Scope: starter documentation, backlog/contracts, app-name metadata and necessary validator alignment. No roadmap feature implementation.

## Before and after

| Before | Approved revision |
| --- | --- |
| Jira Worklog Desktop, Jira account needed to start | Worklog Studio, independent local workspace and optional connections |
| Single current Jira account context | One local profile with multiple simultaneous connection identities |
| Save writes Jira | Save persists locally; selected Publish applies reviewed external changes |
| Cache/journal around remote worklogs | Unified local ledger, pending revisions, remote snapshots and receipts |
| Conflict recovery primarily for unknown outcomes | Preflight conflict comparison/resolution plus distinct unknown-outcome reconciliation |
| Backup implementation left to release rehearsal | Encrypted automatic backups and password-protected portable export/restore in MVP |
| Tray optional later; sleep assumption inherited | Close-to-tray and explicit sleep-gap inclusion decision in MVP |
| Other desktop systems optional | Windows first; Android and iOS explicitly planned later |

## History handling

Initial TASKS/specification/decisions are retained in history and original Git history. JWD-001 through JWD-057 are not renumbered or removed; unstarted task details/dependencies are updated for the approved requirements. New IDs begin JWD-058. The JWD prefix is historical and is deliberately unchanged. Dependency order, not numeric order, is executable.

Original requirement descriptions/releases remain unchanged. Retired LFR-001/LFR-005 retain their text and explicit reasons; new requirements record materially new behavior. All task statuses remain TODO. No fake completed task records are created.

New task groups: neutral/local workspace and provider contract JWD-058 through JWD-068; encrypted backup gate/features JWD-069 through JWD-072; public token feasibility JWD-073; tray lifecycle JWD-074; Android JWD-075 through JWD-080; iOS JWD-081 through JWD-086. Existing maintenance/reporting/tools tasks are adapted to local-save/publish and connection-aware data.

## Review and next action

The working branch is docs/worklog-studio-requirements. Product implementation starts only after this revision is accepted on the integration branch and JWD-001 through feasibility gates pass. This task does not merge/push/publish or install native toolchains. See [verification](evidence/REQUIREMENTS_REVISION_VERIFICATION.md) for actual checks and limitations.
