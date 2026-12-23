# Release and recovery plan

Worklog Studio is intended for public individual-user download. No installer/product release exists yet. The starter keeps bundle.active false and desktop:build uses --no-bundle. Public-download intent does not authorize publishing, provider registration, accounts, signing or a product license.

## Initial Windows release gates

- Complete and integrate all MVP tasks and the canonical reference parity checklist. Native unit/adapter tests and actual installed-app scenarios must pass; docs/frontend CI alone is insufficient.
- JWD-001: real Cargo.lock, pinned Rust/MSVC/SDK/WebView2 compilation and automatic native gates.
- JWD-069/JWD-070 through JWD-072/JWD-048: proven established encryption/key integration, consistent backups, password-protected portable recovery, interruption safety and upgrade/downgrade behavior.
- JWD-073: supported public Jira Cloud API-token integration for this desktop deployment, documented endpoint/token modes and expiry/reconnection. Current compatibility is unresolved. If unavailable, return to the owner; OAuth and hosted helpers cannot be added silently.
- JWD-047: actual dependency/license/audit disposition, bundled notices, reviewed capabilities/CSP, no debug/mock/WebDriver interfaces or secrets in the binary.
- Owner selects product license, accepts final app/bundle identity, signing/distribution policy and explicitly authorizes publication. Proposed identifier cc.rusiru.worklogstudio is not an app-store registration claim.

## Windows acceptance

Install on a clean supported Windows system without Node/Bun/Rust. Launch offline, create local work, add two authorized sandbox Jira connections, Save locally and explicitly Publish. Exercise complete timer/manual/maintenance/Summary/tools workflows, tray close and Quit, sleep-gap review, optional lock, keyboard/high-DPI, disconnect isolation, upgrade, encrypted backup/restore and uninstall retention. Record exact artifact hash, platform and observed results.

No telemetry, app cloud database, hosted auth helper, auto-publishing or updater service is included. Release downloads are manual initially; any automatic update or external data boundary needs a separate decision.

## Later releases

Browser Jira sign-in is a separate authentication project with provider registration and an explicit decision about any required hosted helper. Android and iOS each have feasibility, native/local slice, lifecycle/timer, publishing, encrypted file exchange and full parity/release tasks. iOS builds require macOS/Xcode. Platform distribution/store/signing requirements are researched again at those gates. Mobile does not imply cloud sync or a shared timer across devices.

## Rollback and recovery

Use a verified encrypted pre-change snapshot for risky migrations/restores; unsupported newer schemas fail without reset. Revert/correct application code through normal reviewed history and restore compatible local data. Rolling back a binary or backup cannot undo external writes: inspect receipts and reconcile unknown outcomes before explicit publication. Reconnect secrets separately after restore. App erasure leaves provider records and user-exported files intact.

## Source archive

A starter ZIP is source/docs/configuration, not an installer. Include .agents/.github and the exact reviewed tree; exclude .git, dependencies, build outputs, logs, credentials, databases and user backups. Verify membership, blob contents, integrity and checksum. Prior-generation archives remain historical evidence; only a matching revision receipt identifies the updated source snapshot.
