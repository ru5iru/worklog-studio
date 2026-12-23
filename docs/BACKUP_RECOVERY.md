# Encrypted backup and recovery contract

Confirmed settings: Daily automatic backups by default, configurable frequency including Never, latest three successful automatic copies by default and configurable retention. Manual password-protected encrypted export remains available. No implementation exists yet.

## Formats and keys

JWD-069 selects a maintained established authenticated format/library, locks versions and records provenance/license/Windows and future-target compatibility using synthetic integration evidence. The age ecosystem is a candidate only. Do not design cryptographic primitives, password derivation, nonce protocols or a custom format.

Automatic snapshots use an application/profile key protected by OS credentials, separate from API tokens. Portable exports use the established format's human-password mode with a separately entered/confirmed user password. Never persist/log/send that password or reuse app-unlock credentials. Portable exports exclude device-held keys. Device-bound snapshots may need the original OS profile/key; portable password exports support independent recovery with no app-operated password reset/escrow.

## Payload and exclusions

Include a consistent versioned snapshot of durable local profile/projects/tasks/local-only and unpublished work, active pending/conflict/Needs checking payloads, minimal receipts, required associations, timer state, user tools/preferences and safe connection identities.

Exclude all session-only Jira history, clean published worklog bodies, report/month caches, API/access/refresh tokens, Authorization headers, device keys, app-unlock material, raw logs and arbitrary linked file contents. Inert linked-file metadata never authorizes following a path during restore. Live database encryption is not implied by backup encryption or app lock.

Serialize only the allowed logical records from a consistent snapshot. A raw SQLite file/backup copy can include free-page remnants, so it is not by itself proof that completed payloads are excluded. The selected snapshot/export path must omit unreachable free/WAL content without leaving a plaintext artifact, and prove this with synthetic marker tests.

An earlier snapshot can legitimately contain a draft published later. Active-database cleanup never silently rewrites prior snapshots or user exports. Automatic retention eventually rotates older copies; manual exports remain user controlled. Restoring such a draft cannot establish that it was never published.

## Frequency, retention and output

- Default frequency Daily after local changes; expose a bounded validated frequency choice including Never and persist it locally. Exact additional intervals are implemented/reviewed in JWD-070.
- Never disables automatic creation, including startup catch-up. It does not delete existing backups or disable manual export.
- While the app is running and the key is available, perform due changed-data snapshots; report last success/failure/disabled status. Missed due work can be handled on a later launch when enabled. No Windows service, launch-at-login or background process is implied.
- Default retention is the latest three successful automatic copies, with a validated user-configurable count. Never prune existing copies until the new encrypted artifact completes successfully. Failed output/key access leaves the last good copies.
- Retention applies only to owned automatic files, never user-created backup/CSV/notes exports. User-requested removal has explicit consequences.
- Use SQLite's supported consistent backup/snapshot mechanism, including WAL state. Encrypt through an established API with measured bounded memory or protected spooling, finalize, flush/close and atomically promote output. No plaintext backup artifact may remain.

## Restore and risky migration

1. Select through a purpose-specific native picker; request portable password transiently.
2. Authenticate/decrypt and validate all bounds, schema, relations and allowed entries before changing live data; reject traversal, malformed IDs and unsupported newer schemas.
3. Preview replacement consequences, local timer handling and the fact that provider data is not rolled back. No automatic multi-device merge.
4. Obtain an approved verified encrypted recovery point before risky replacement. Never must not be silently overridden: offer an explicit one-off manual recovery copy, or cancel safely if no approved recovery point is available. Apply the same principle to risky upgrades.
5. Close handles and replace/migrate with interruption-safe recovery. Reopen connections disconnected and timer inactive pending review.
6. Hold restored provider-bound drafts/operations as Needs checking until identity-matched reconnection and remote reconciliation, including older apparently unsent drafts. No restored queue runs; any later send requires fresh per-entry confirmation.

Wrong password, corruption, invalid schema/references, cancellation and interrupted replacement preserve or recover the prior workspace. Local restore cannot undo remote writes. It is safe to cancel instead of discarding a last-good recovery point.

## Removal and evidence

Disconnect removes a connection token, not unrelated workspace/backup keys. Erasure states whether owned automatic files and keys are removed and reports partial failures; user exports and provider worklogs remain untouched. No forensic SSD/OS-backup erasure promise.

JWD-069 proves established format/key integration; JWD-070 settings/schedule/three-copy retention; JWD-071 manual portable export; JWD-072 restore; JWD-048 upgrade/interruption rehearsal. Test Daily/Never/custom frequency and retention, unavailable key, disk full, failed pruning, cancelled manual output, wrong password, corrupt/truncated input, clean-profile restore and old-draft replay prevention. Verify transient-history/token exclusions and zero provider writes with synthetic data.
