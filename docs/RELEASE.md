# Release and recovery plan

There is no product release or installer in this baseline. `bundle.active` is false; `bun run desktop:build` explicitly uses `--no-bundle`. Enabling NSIS and selecting final identifier/icon/signing/update policy belongs to JWD-049 and owner review.

## Required release evidence

Complete all accepted MVP tasks and phase scenarios. Verify frozen Bun/Cargo locks, compiler/MSVC/WebView2 compatibility, dependency license/notices/audit disposition, least-privilege capabilities/CSP, no developer IPC/mock/WebDriver backend in production, no secrets/private fixtures, and the exact binary hash. Do not treat baseline frontend CI as native readiness.

On a clean Windows test system, install and launch without Node/Bun/Rust, connect with explicitly authorized sandbox data, exercise manual logging/timer/maintenance/Summary/local tools, restart/suspend/resize/high-DPI/keyboard flows, upgrade from a prior data schema, simulate failure/recovery, and uninstall with documented local-data retention. Record actual results per artifact/OS architecture.

## Distribution gates

Owner selects product license, confirms stable identifier, approves real signing certificate use and explicitly authorizes any remote publishing/updater/provider setup. Never commit signing files/secrets or create release accounts automatically. Unsigned developer artifacts must be identified honestly. No public update channel is configured in the starter.

## Recovery and rollback

Back up local data before risky schema changes; verify restore without credentials and reconnect separately. Unsupported newer schemas fail safely. Roll back code with a reviewed revert/corrective release plus compatible data recovery, never a destructive Git reset. Jira writes cannot be undone by rolling back the executable; use operation review and explicit Jira reconciliation. App erasure does not remove exported files or remote worklogs.

## Baseline ZIP

The starter ZIP is a source/documentation archive from the baseline Git commit, including .agents/.github and excluding .git, dependency folders, targets/dist, logs, credentials and user data. It is not an installer. Verify entries, integrity and hash before delivery. Local Git history is in the created repository; the ZIP intentionally excludes that history.
