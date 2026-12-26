# Security Abuse Testing and Bounded Fuzzing

Date: 2026-12-26. Task: `JWD-121`. Requirements: `NFR-017`, `NFR-018`, `NFR-003`, `NFR-013`, `FR-022`.

## Scope & Production Exclusion

- All abuse regressions and bounded deterministic fuzz harnesses live strictly in Rust test targets (`crates/worklog-core/tests/security_abuse_and_fuzz.rs` and `#[cfg(test)]` modules inside `src-tauri/src/storage.rs` and `src-tauri/src/app_lock.rs`).
- **Zero fuzzing, mock verifiers, or abuse harnesses are compiled into the production desktop executable (`worklog-studio.exe`).**
- Tests target application-owned validators, IPC/window/lock authorization, SQLite storage constraints, and synthetic backup container parsing only. They do **not** assess cryptographic primitive hardness and never contact live third-party services.

## Implemented Test Suites & Budgets

| Suite | Entry Point | Budget / Seed | Surfaces Exercised |
| --- | --- | --- | --- |
| Core abuse regressions | `crates/worklog-core/tests/security_abuse_and_fuzz.rs` | Deterministic unit cases | Window/probe IPC boundaries, instance scope traversal, `AppLockState` unavailable/canceled/locked authorization (`PROFILE_LOCKED` vs. `BackgroundTimerSafe`), synthetic backup secret rejection & tampered container rejection, retained minimized regressions (`2026-12-26T99:99`, `1.999h`, `a..b`, `>4000` desc, DST gap). |
| Bounded deterministic fuzzing | `crates/worklog-core/tests/security_abuse_and_fuzz.rs` (`bounded_deterministic_fuzz_validators_never_panic_or_break_bounds`) | Seed `0x574C_535F_4A57_4431`, `2,000` cases × 6 validators = `12,000` mutated inputs | `validate_probe_id`, `validate_instance_scope`, `parse_duration_input`, `parse_local_datetime_iso`, `validate_bounded_label`, `parse_local_date_iso` (zero panics, bounded outputs). |
| Native SQLite storage abuse | `src-tauri/src/storage.rs` (`#[cfg(test)]`, `abuse_sql_injection_and_stale_revision_leave_durable_state_safe`) | Isolated temp SQLite DBs | SQL injection payloads (`'; DROP TABLE local_profile; --`), cross-project/missing-parent hierarchy abuse, stale revision `expected_revision` rejection, schema integrity preservation (`17` tables intact, `0` published-history tables). |

## Later-Feature Coverage Ownership Matrix (Honest Gaps)

Initial `JWD-121` acceptance before `JWD-090` covers implemented Phase 0/1 boundaries only and does **not** claim untested later features verified:

| Future Surface | Implementing Owner Task(s) | Required Abuse Extension |
| --- | --- | --- |
| Jira HTTP transport, redirects, TLS, rate limits & header redaction | `JWD-008`, `JWD-059` | Redirect stripping, non-HTTPS rejection, oversized response bounds, token redaction in errors/logs. |
| Jira read collections, pagination & connection isolation | `JWD-010`, `JWD-011`, `JWD-034` | Cross-connection cache contamination, generation invalidation on disconnect/erase. |
| Per-entry publication approval, atomic claims, split & Needs checking recovery | `JWD-013`–`JWD-018` | Stale approval hash rejection, concurrent double-send prevention, partial split retention. |
| Linked note file writing & path boundaries | `JWD-040` | Path traversal, symlink escape, unauthorized renderer-submitted paths. |
| Encrypted backup restore & full workspace erase | `JWD-070`, `JWD-034` | Corrupted/downgraded backup restore, held provider-bound restored drafts (zero auto-send). |
