# ADR-0006: Encrypted automatic and portable backups

Date: 2026-12-23. Status: owner-confirmed behavior; format/library and exact OS key implementation gated by JWD-069.

## Decision
Encrypt automatic local snapshots and portable workspace exports. Portable exports use a separate user-chosen backup password, exclude provider tokens/device keys and restore with disconnected connections. Automatic snapshots use OS-protected device/profile keys without repeated prompts. No cloud recovery/escrow or automatic restore publication.

## Alternatives and trade-offs
Manual-only backup and generated recovery-key UX were not selected. Device-only encryption would prevent independent portable recovery; password-protected exports provide that path. Automatic backups and portable exports therefore have distinct key lifecycles. Use an established authenticated format/library; do not design primitives or treat a ZIP password flag as an accepted implementation.

## Verification and consequences
JWD-069 must prove format/library/key suitability and error handling before implementation. JWD-070 through JWD-072/JWD-048 cover consistent snapshots, finalized atomic output, last-good retention, wrong password/corruption/interruption rejection, clean-profile restore and zero external writes. Live database encryption is not implied by backup encryption or an optional app lock.

## 2026-12-23 critique amendment

Automatic backups default to Daily and three successful copies with configurable frequency/retention including Never. Manual export remains available. Exclude transient Jira history, preserve unresolved local data/receipts, and hold restored provider-bound drafts for remote reconciliation. Never is not silently overridden by an automatic safety copy; see BACKUP_RECOVERY.md.
