# Phase 1 Offline Workspace Milestone Report (`JWD-090`)

- **Date:** 2026-12-26
- **Baseline Commit:** `4c86bfaaf1feaa63bf3261d16d8df0be8f087a69` (`main`, 47/125 tasks DONE prior to `JWD-090`)
- **Verified Windows Executable:** `output/native/58f81f85f9c2989e71c2ce0517082c540e48d63a/worklog-studio.exe` (`11,931,648` bytes, SHA-256 `fa36ea65de9fb487d47112b3b4a6562c2cde2d5638bd5b6100cdb51ab107edb6`, built on `windows-2025` run `51944165644`)
- **Milestone Verdict:** **GO** — All Phase 1 offline workspace, security, single-instance, SQLite storage, optional app lock, and abuse/fuzz gates verified on real Windows artifacts. Owner (`ru5iru`) authorized proceeding into Phase 2 Jira tasks (`JWD-059`, `JWD-008`–`JWD-011`) on 2026-12-26. Full public-release parity remains required before release.

## 1. Real Windows Walkthrough Results (S10 & Local S6)

| Scenario | Surface Exercised | Observed Result |
| --- | --- | --- |
| Offline first launch & profile creation (`JWD-060`) | Real `worklog-studio.exe`, `externalUrls: []` | Created `"Rusiru Offline"` / `"Benchmark Owner"` with zero Jira/email setup; reopened automatically after restart. |
| Projects & optional tasks + archival (`JWD-062`) | `PersonalWorkspace` + SQLite `local_projects`/`local_tasks` | Created, renamed, and archived projects/tasks; historical drafts survived archival and restart intact. |
| Unassigned & assigned worklog drafts + invalid input (`JWD-063`) | Quick Entry + shared `JWD-012` Rust validation | Invalid duration `"0m"` surfaced `INVALID_DURATION` while retaining entered description text; unassigned and project/task drafts saved and edited (`rev=1 -> rev=2`) offline. |
| Daily total & truthful local-only scope (`JWD-088`) | `workspace_daily_summary` (`JWD-029` timezone ranges) | Displayed `5h (10 local entries)` for `2026-12-26` (excluding prior-day entries) with scope `"Local entries only; no Jira connection configured"`; survived restart. |
| Optional Windows app lock (`JWD-061`) | Real `UserConsentVerifier::CheckAvailabilityAsync()` + `ensure_business_unlocked` | Honesty check returned `device_not_present` on this PC, refused activation (`Disabled`), displayed live-DB non-encryption disclosure, and denied locked `workspace_daily_summary` with `PROFILE_LOCKED`. |
| Single-instance ownership & crash recovery (`JWD-089`) | Windows `CreateMutexW` + Named Pipe (`worklog-studio.exe`) | Duplicate launches while visible, hidden, and locked focused primary window without unlocking (`duplicates=3`, `locked=true`, `preservedLock=true`); force-kill + relaunch cleanly released OS ownership. |
| SQLite failed-migration preservation (`JWD-007`) | `windows-native-test` (`failed_migration_preserves_previous_database_and_reports_recovery`) | Injected v2 failure rolled back atomically, preserved v1 DB + `.pre-migration-v2.bak`, and returned actionable recovery instructions. |
| Security source, secrets, dependencies & abuse/fuzz (`JWD-118`/`119`/`120`/`121`) | `bun run check` + `windows-native-test` + `windows-native-clippy` | 0 Gitleaks findings, 0 security source findings, 0 RustSec/npm advisories (`443` Cargo / `86` npm), 12,000-case deterministic fuzz suite PASS, hardened `validate_portable_payload` PASS. |

## 2. Measured Windows Performance & Proposed Provisional Budgets

Measured on Windows 11 x64 (`10.0.26300`), Intel Core i7-1065G7 (8 logical cores), 24 GB RAM, release unbundled `worklog-studio.exe` (`11.93 MB`), 12-entry synthetic dataset:

| Metric | Observed Measurement | Proposed Provisional Budget (Phase 2/3) | Limitation |
| --- | --- | --- | --- |
| Cold startup to interactive UI | `1,398 ms` | `< 2,500 ms` | Measured on SSD with warm OS file cache; cold-boot installer measurement deferred to `JWD-050`. |
| Idle main-process RAM (`worklog-studio.exe`) | `36.5 MB` | `< 80 MB` (host process) | Excludes separate Edge WebView2 renderer child processes; full process-tree budget deferred to `JWD-037`. |
| Local SQLite save (`workspace_create_worklog`) | `17.2 ms` avg (`15.5–19.5 ms`) | `< 50 ms` p95 | Measured on 12-row DB; 10k-row / WAL compaction stress deferred to `JWD-037`. |
| Daily summary list + total (`workspace_daily_summary`) | `6.7 ms` | `< 50 ms` p95 | Measured on 12-row DB; bounded to 200 items/page. |

## 3. Diagram Reconciliation (Phase 1 Scope Only)

- **`DIAG-G06` / `DIAG-G07` (Logical & Physical ERD):** Reconciled in [physical-erd.md](diagrams/physical-erd.md) against `SCHEMA_V1_SQL` (17 tables, `PRAGMA foreign_keys = ON`, `WAL`, partial unique active-claim index, zero published-history tables).
- **`DIAG-G10` (Startup, Single-Instance & Lock Sequence):** Observed single-instance OS mutex + Named Pipe routing before SQLite initialization and `PROFILE_LOCKED` denial match [g10-seq-startup-lock.puml](diagrams/g10-seq-startup-lock.puml).
- **`DIAG-G16` (Navigation & Overlay Focus):** React presentation, `Personal workspace` / `Diagnostics` navigation, and LIFO `OverlayDialog` Escape focus restoration verified on Windows WebView2.
- **Untested future views (honestly NOT claimed verified):** Jira connection/publication/recovery (`G11`–`G12`), live timer/tray (`G13`), Jira combined reporting (`G14`), full restore/erase (`G15`), and signed Windows installer (`G17` release).
