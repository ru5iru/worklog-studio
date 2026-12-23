# Encrypted backup and recovery contract

Owner-confirmed: automatic encrypted local backups and encrypted portable export/restore. Portable exports use a separate user-chosen backup password and exclude connection tokens. No cloud storage, password reset or key escrow is planned. This document specifies planned behavior; encryption is not implemented.

## Formats and keys

JWD-069 must select and lock an established authenticated file-encryption format and maintained Rust library, record provenance/license/target compatibility and prove the integration with synthetic data. The age format/Rust ecosystem is a candidate, not an accepted production dependency. Do not invent primitives, password derivation, nonce protocols or cryptographic formats.

- Automatic local snapshots use an application/profile encryption identity or key protected by the OS credential adapter. They run unattended after configuration. The automatic-backup key is not a connection API token.
- Portable exports use the established format's human-password mode with a separately entered and confirmed backup password. Do not reuse/persist the app-unlock credential or send the password to a service.
- A device-bound local backup may need that device/Windows profile's protected key to restore. Password-protected portable exports provide independent transfer/recovery. Losing both the relevant key/password and all usable copies has no app-operated recovery path.
- Review exact library versions, supported password/recipient modes, finalization, resource limits and mobile targets at the feasibility gate. Native tests, not chosen terminology, establish functional correctness.

## Payload

Include a versioned manifest and consistent profile/project/task/worklog ledger, safe connection identities, pending changes, remote links/baselines, operation journal, notes/templates/recents and preferences. Treat manifests as sensitive and keep payload metadata inside encryption where possible.

Exclude API/access/refresh tokens, Authorization headers, device encryption identities/private keys, app-lock material, raw logs and arbitrary linked files. Linked notes locations may be represented as inert metadata; never follow them or export their contents implicitly. Restored connections start disconnected. Current local database files are not claimed to be encrypted merely because backups are encrypted.

## Snapshot and output safety

Take a consistent SQLite snapshot through its supported backup/snapshot APIs; never copy a live database file while ignoring WAL state. Stream through the established encryption API using a measured bounded-memory or protected-spooling approach. No plaintext backup artifact may be left behind. Finalize encryption, flush/close durably and atomically promote a temporary encrypted output before reporting success.

Keep the last good backup when a new backup, key retrieval or disk write fails. Proposed initial schedule is once daily after local changes and before risky migrations/restores; proposed retention is the seven latest successful daily snapshots plus the required pre-change recovery point. Confirm exact scheduling/size policy at JWD-070; these are defaults, not additional owner answers. Automatic backups stay in owned local app data and expose last-success/error state. User-directed exports use a native file picker and remain user-controlled.

## Restore procedure

1. Select a backup through a purpose-specific native picker; obtain its password transiently if portable.
2. Decrypt/authenticate and validate complete content before altering the active workspace. Bound file/manifest/entry sizes; reject traversal, unexpected files, invalid relations, malformed IDs and unsupported newer schema versions.
3. Show a safe restore preview and explicit replacement consequences. Never merge two independently modified device workspaces automatically.
4. Create a verified encrypted pre-restore recovery point, close active handles and replace/migrate through an interruption-safe strategy.
5. Reopen with connections disconnected, old timer inactive pending review, external links preserved, and no operations scheduled for send. Reconnection must verify the same provider account/resource. Before any explicit Publish, refresh remote baselines and reconcile unknown operations.

Wrong password, truncated/tampered content, validation error, cancellation or failed replacement preserves/recoverably restores the current workspace. Completing a local restore cannot roll back Jira records already changed remotely.

## Data removal and evidence

Disconnect removes a connection token and leaves local backup keys/workspace intact. Erasing local application data must explicitly state whether owned automatic snapshots and their keys are removed. User-exported backups/CSV/notes are never deleted as a side effect. Do not promise physical erasure from SSDs or OS backups.

JWD-069 proves the format/key path; JWD-070 automatic snapshots; JWD-071 portable export; JWD-072 restore; JWD-048 interruption/upgrade rehearsal. Required cases include wrong password, corruption, truncated stream, unavailable key, disk full, cancel, crash, invalid schema/references, clean-profile restore and zero provider writes during restore. Tests use synthetic data only.
