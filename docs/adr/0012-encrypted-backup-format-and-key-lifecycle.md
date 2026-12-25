# ADR-0012: Encrypted Backup Format and Key Lifecycle (`JWD-069`)

Date: 2026-12-25. Status: Proposed for owner review (`JWD-069`, verified by `JWD-120` dependency gate and Windows CI integration tests).

## Context

`ADR-0006`, `FR-031`–`FR-033`, `FR-043`, and `NFR-012` require:
1. Unattended encrypted automatic local backups (default Daily, latest 3 successful copies, configurable including Never).
2. Portable encrypted manual export/restore protected by a user-supplied passphrase.
3. Zero custom cryptographic primitives, zero plaintext backup files on disk, exclusion of Jira tokens and local device keys from portable exports, and failure-safe atomic writes that preserve the last-good backup on wrong password, tampering, truncation, or unavailable key store.

## Options Compared

| Option | Version / License / Provenance | Cryptographic Construction | Dependency & Advisory Audit (`JWD-120`) | Target Portability |
| --- | --- | --- | --- | --- |
| **`cocoon` (Selected)** | `0.6.0`, `MIT`, official `github.com/fadeevab/cocoon` (updated `2026-11-13`) | Established `Cocoon` authenticated container format using RustCrypto ChaCha20-Poly1305 AEAD + PBKDF2-HMAC-SHA256 | **PASS** — 20 pure-Rust crates added (411 total Cargo packages), **0 RustSec advisories** | Pure Rust (`worklog-core`); Windows x64 verified, macOS/Linux/Android/iOS pending later target tasks |
| `age` (`str4d/rage`) | `0.13.0`, `MIT OR Apache-2.0`, official `github.com/str4d/rage` | Standard `age` format (X25519 / scrypt + ChaCha20-Poly1305) | **HOLD** — added 85 crates including transitive `i18n-embed-fl` → `basic-toml 0.1.10` flagged by **`RUSTSEC-2026-0374` (`unmaintained`)** | Pure Rust; blocked by `JWD-120` gate without an exception |
| Raw `chacha20poly1305` + `argon2` | RustCrypto crates (`MIT OR Apache-2.0`) | Custom header/envelope framing required | Clean, but requires designing/maintaining a custom container format | Pure Rust; rejected to avoid bespoke envelope framing |

## Decision

Adopt **`cocoon = "=0.6.0"`** inside portable `crates/worklog-core/src/backup.rs` as the established encrypted backup container library:

1. **Unattended local automatic backups:** Generate a high-entropy 32-byte device key stored exclusively in the OS credential store (`CredentialStore` / Windows Credential Manager under `TB-3`). Never embed the device key inside backup containers or SQLite. Disclose to users that losing the Windows user profile/Credential Manager without a portable password export makes local-key backups unrecoverable.
2. **Portable manual export/restore:** Derive encryption from a user-supplied passphrase (minimum 8 characters) through `cocoon`'s PBKDF2-HMAC-SHA256 + AEAD container. Explicitly reject payloads containing Jira tokens, PATs, or device backup keys (`ForbiddenSecretInPayload`).
3. **Atomic write & failure-safe rollback:** Encrypt in memory, zeroize transient plaintext buffers, write and `sync_all()` a sibling `.tmp.<pid>` file, and atomically swap into place only after full container finalization. On wrong password, truncation, bit-flip tampering, or unavailable/locked `CredentialStore`, fail closed with typed `BackupError` while preserving existing data and the last-good backup byte-for-byte.

## Consequences & Target Status

- **Windows 11 x64:** Verified via `worklog-core` unit tests and a real Windows Credential Manager integration test in `src-tauri` on `windows-2025` CI (`JWD-069`).
- **macOS / Linux / Android / iOS:** Pure-Rust `worklog-core` encryption compiles portably, but non-Windows runtime and OS keystore integration remain **pending** their respective later platform tasks (`JWD-055`, `JWD-113`, `JWD-114`).
- **Implementation follow-ups:** `JWD-070` (automatic daily/retention scheduling), `JWD-071` (portable export UI), and `JWD-072` (restore UI with held provider-bound drafts) build on this verified `worklog-core::backup` boundary.
