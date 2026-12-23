# Security and privacy

## Scope, assets and trust boundaries

Personal Jira token/email/account identity, private issue/worklog content, notes/templates, active timer, local files and mutation history are sensitive assets. Boundaries are user input/webview → Rust IPC; Rust → Jira HTTPS; Rust → SQLite/files; Rust → OS credential store; main → secondary window; package/update → installed application.

Plausible threats include hostile Jira text rendered as executable content, compromised renderer invoking broad native commands, token leakage through logs/SQLite/errors, arbitrary-destination relaying, cross-account cache exposure, repeated writes after lost responses, stale workers after erase, path injection, and unsafe migration/update handling. These are design threats, not claims that an exploit was observed in this starter.

## Controls to implement and verify

- Local bundled code/fonts; restrictive CSP; deny remote navigation/unapproved windows; never render Jira text as raw HTML.
- Window-specific least-privilege capabilities and explicit bounded commands. Child timer receives only timer operations/safe snapshots. No generic fetch/shell/SQL/path IPC.
- Verify tenant/path/auth mode and TLS, reject redirects and arbitrary hosts; apply timeout/body/response/concurrency/retry bounds in Rust. Production has no local relay/listener.
- OS credential adapter stores tokens; never return persisted secrets to the renderer, commit them or include them in telemetry. Connection verification uses submitted credentials transiently and replaces stored state only after success.
- Account-scoped keys, generation boundaries and atomic local transactions. Parameterized SQL and explicit schema migration/recovery.
- Persist operation intent/outcomes; never replay unknown writes. A local journal helps review but cannot make Jira and SQLite one atomic transaction.
- Native dialogs restrict file purposes; validate import sizes/format; test formula-leading CSV values. No arbitrary frontend file access.

## Lifecycle and user controls

No telemetry or remote error upload is planned. Logs are redacted/local/bounded and a release task sets actual retention. Read caches are snapshots; refresh/completeness is explicit. Disconnect and erase have distinct stated consequences. Exported notes/CSV and backups are sensitive user-controlled files; app erasure does not delete them. OS credentials are separate from database backups and may need re-entry after restore.

Logical erase is not a guarantee of forensic deletion from SQLite pages, SSDs, OS backups or exported files. OS secret storage is not protection against all software running as the same user. These limits must be represented accurately if exposed in product copy.

## Verification and release gates

JWD-002 checks command/CSP behavior; JWD-003 tests synthetic credential lifecycle; JWD-030/JWD-044 test invalidation and isolation; JWD-047 checks dependencies/capabilities/release builds. Remove debug/test IPC drivers from production. No security or compliance certification is claimed.

Never contact production Jira or request real secrets during starter verification. A live sandbox exercise requires separately authorized disposable data and sanitized evidence. Product license, signing keys, remote provider setup and publication remain owner decisions.
