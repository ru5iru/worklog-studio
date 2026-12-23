# Security and privacy

## Assets and boundaries

Sensitive assets are local worklogs/projects/tasks, provider records, credentials, pending changes/conflicts, notes/templates, timer state and encrypted backups/keys/passwords. Boundaries: webview to native commands; native use cases to OS secrets and SQLite; provider adapters to selected HTTPS APIs; native file selection/export/restore; main/floating/tray surfaces; packages to the installed app.

The product has no app-operated cloud data store, account service, telemetry upload or authentication helper in MVP. Provider reads and explicit user-requested external mutations are expected network activity. No automatic cross-device synchronization exists. Tokens/passwords/raw provider bodies must never enter logs, diagnostics, backups or renderer state after submission.

## Controls to implement

- Keep core/business logic native and toolkit-independent. Bundle local UI assets/fonts, use restrictive CSP, deny remote navigation and render external text safely.
- Give each window only required commands. Validate unlocked local-profile authorization, connection ownership, revisions, lengths and enum variants in Rust. No generic network/SQL/filesystem/shell IPC.
- Keep connection secrets in OS-backed storage and verify identity before replacing them. Optional application locking is an in-app access control, not a claim that the live SQLite files are encrypted or protected against all same-user software.
- Scope external IDs/credentials/worker generations by connection. Prevent late writes/events after disconnect, lock or erase. Protect the timer while suppressing sensitive locked-window content.
- Use validated provider hosts/paths/auth modes, TLS, redirect rejection, body/time/concurrency/pagination/retry limits and redacted typed errors. Never accept an arbitrary user-supplied HTTP relay destination.
- Local save/staging performs no provider mutation. Explicit publish binds reviewed revisions and journals outcomes. Detect available conflicts; use conditional versions when supported; document residual remote races. Never replay unknown operations automatically.
- Parameterize SQL and validate migration/restore schemas. Backups use an established authenticated format/library and OS-protected or user-password keys. No custom cryptographic primitives or recovery escrow.
- Use purpose-specific native file selection, bounded input parsing and safe CSV/import handling. Restore validates complete authenticated content before replacing live data and cannot trigger external writes.

## Lifecycle

Disconnect removes only selected connection credentials and retains clearly labelled local work/history. Reconnecting to a different remote identity cannot inherit old links. Local erasure states consequences for owned automatic backups/keys and reports partial cleanup. Provider records and user-exported backup/CSV/notes files are unaffected. Do not promise physical erasure from SSD/OS backup remnants.

Portable backup passwords are transient and unrecoverable through the app. Device-bound automatic backup keys are separate from API tokens and need explicit deletion/rotation/recovery policy. A last-good backup must survive failed replacements. Set actual local-log retention and backup limits before release; no remote error collection is planned.

## Evidence and gates

JWD-002 IPC/CSP; JWD-003 OS secret adapter; JWD-061 lock authorization; JWD-059 provider contract; JWD-067/JWD-068 conflict handling; JWD-069 through JWD-072 backup correctness/recovery; JWD-044 invalidation; JWD-047 production capability/dependency review. All remain TODO.

Public Jira API-token distribution compatibility is not established. JWD-073 must obtain evidence for this deployment model; do not treat user-selected scope as vendor approval. OAuth/hosted services remain later/unapproved. No live production calls, real credentials, signing or public distribution occur as part of planning verification. A separately authorized sandbox is required for provider runtime acceptance. No security/compliance certification is claimed.
