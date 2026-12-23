# Worklog Studio — agreed requirements

Owner-confirmed during the interactive requirements session on 2026-12-23. The owner selected **No additions; use the gathered requirements** after reviewing the consolidated baseline. This is the concise product agreement; the specification and contracts supply implementation detail. Features remain planned.

| Topic | Agreed requirement |
| --- | --- |
| Audience | Anyone may download the released app; each person uses an independent personal workspace. No team management or approvals in the initial release. |
| Platforms | Windows first; Android and iOS in later releases. Keep the shared Rust core portable now. |
| Identity | One local profile per device installation, with an optional app lock. No hosted application account is required. |
| Data | Application data stays on the user's device. No app cloud sync or hosted authentication helper in MVP. Providers supply external records and receive explicitly published changes. |
| Local work | Local projects, optional tasks, and quick entries without a project/task or connection. |
| Initial functionality | All functional workflows in the canonical React reference app, including timer/manual entry, floating timer, worklog maintenance, issue tools, Summary/report/export and personal tools. |
| Connections | Multiple accounts/sites for the same provider and multiple provider types within one local profile. Jira is the first adapter; other services follow later. |
| Jira authentication | Email/API-token connection only initially. Browser-based Sign in with Jira is LATER. |
| Extensibility | Documented capability-aware Rust provider interface. Developers ship new adapters in application updates; no downloaded runtime plugins or generic no-code API mapper in MVP. |
| Publishing | Save locally, review, then explicitly publish selected new entries, edits, splits or deletions. A local save is never an external mutation. |
| Destination | Zero or one external connection/work-item destination per worklog initially. |
| Conflicts | Show local and latest external versions when a conflict is detected; require resolution before applying the affected change. |
| Backup | Automatic encrypted local backups plus encrypted portable export/restore. Portable exports use a separate user-chosen backup password and exclude connection tokens. No cloud password recovery. |
| Windows lifecycle | Main-window close hides to the tray and keeps timing. Quit is separate. On wake, ask whether to include or exclude a detected sleep interval. |
| Name | Worklog Studio; repository folder worklog-studio. |

## Boundaries and open release matters

- Published worklogs can be read from a connected service on another device. Local drafts, notes and timers do not synchronize between devices. Backup/restore is manual transfer, not multi-device merge.
- Functional parity refers to the canonical React application. Frozen standalone-only drag rescheduling and inline grid duration editing are historical extras, not newly agreed requirements. Known bugs and browser-specific mechanisms are not requirements.
- API-token connectivity is technically direct from Rust to Jira. Public distribution compatibility with current Atlassian requirements remains **unresolved**, owned by JWD-073. Do not silently replace the chosen token mode with OAuth, collect provider passwords, or add a hosted service.
- Product license, final release identifier/icon, signing and publication authorization remain release gates. Public download does not itself select an open-source license.
- Exact backup library/key implementation, app-lock availability, automatic-backup schedule/retention and active-timer Quit details are documented implementation defaults/gates, not additional owner confirmations.

See [specification](PROJECT_SPECIFICATION.md), [decisions](DECISIONS.md), [parity checklist](REFERENCE_PARITY.md) and [revision changes](REPLANNING_CHANGES.md).
