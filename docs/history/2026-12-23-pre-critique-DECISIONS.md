# Decision ledger

Date: 2026-12-23. The owner confirmed the concise requirements recap with **No additions; use the gathered requirements**. This file distinguishes confirmed product choices from implementation defaults and unresolved gates. The initial ledger is preserved in [history](history/INITIAL_DECISIONS.md).

## Current product decisions

| ID | Decision | Status / source |
| --- | --- | --- |
| D-023 | Public download for individual users; no teams/managers/approvals initially | Confirmed, owner |
| D-024 | One local profile, optional application lock; local projects, optional tasks and unassigned entries | Confirmed, owner |
| D-025 | Multiple accounts/sites per provider within the profile; future provider types | Confirmed, owner; supersedes single-account assumptions |
| D-026 | New entries, edits, splits and deletions save/stage locally; explicitly publish selected changes | Confirmed, owner; supersedes immediate external Save |
| D-027 | Zero or one external destination per worklog in MVP | Confirmed, owner |
| D-028 | Bundled developer-built Rust adapters with a documented capability-aware provider contract | Confirmed, owner |
| D-029 | Show local/latest external versions on detected conflict; user resolves before sending | Confirmed, owner |
| D-030 | Jira email/API-token mode first; browser Sign in with Jira later; no hosted auth helper initially | Confirmed, owner; public compatibility is separately open |
| D-031 | Local application data only; no app cloud sync; selected provider reads and explicit publication | Confirmed, owner |
| D-032 | Automatic encrypted local backups plus portable encrypted export/restore | Confirmed, owner |
| D-033 | Separate user-chosen password for portable exports; exclude connection tokens; no cloud recovery | Confirmed, owner |
| D-034 | Windows main close hides to tray, timing continues, Quit is separate | Confirmed, owner |
| D-035 | On wake ask whether to include/exclude a detected sleep interval | Confirmed, owner; supersedes inherited sleep inclusion |
| D-036 | Windows first; Android and iOS later; shared native rules and replaceable platform adapters | Confirmed, owner |
| D-037 | Worklog Studio; folder worklog-studio | Confirmed, owner; supersedes D-007 |
| D-038 | All canonical React reference functional workflows are required in initial Windows release | Confirmed, owner |
| D-039 | Timer Save resolves on local persistence; Publish is separate; dirty refresh/receipt matching preserves one counted entry | Derived contract from D-026; review real surfaces in JWD-015/JWD-017/JWD-031 |
| D-040 | Automatic snapshots use OS-protected device/profile keys; proposed daily/7-copy retention | Proposed implementation default; JWD-069/JWD-070 gate |
| D-041 | Explicit Quit offers active-session local-save/pause/cancel; lock/sleep/idle are distinct events | Proposed lifecycle detail; JWD-074/JWD-019 review |
| D-042 | Provisional identifier cc.rusiru.worklogstudio and existing ledger glyph | Reversible local metadata default; owner finalizes before distribution |
| D-043 | Established authenticated backup format/library; age ecosystem is a candidate only | Open JWD-069 dependency/key/recovery proof; no custom primitives |
| D-044 | Supported publicly distributed API-token Jira path | Unresolved JWD-073; owner-selected scope is not provider approval |
| D-045 | Native application IPC and provider API are separate contracts; no local HTTP server | Derived architecture; explicit typed use cases |
| D-046 | Use existing configured Git author/committer identity, without agent overrides | Confirmed, owner correction request |
| D-047 | Profile-wide reporting timezone/target/weekend rule; preserve verified-user filtering and separately labelled all-author inspector/provider totals | Derived reference-preservation default for unified reporting; JWD-030/JWD-043 |

## Initial decisions retained and superseded explicitly

The following retain their original IDs. Original wording/status is archived; current disposition is shown here so superseded assumptions cannot be read as active instructions.

| ID | Current disposition |
| --- | --- |
| D-001 | Independent application; old repo is read-only behavioral reference — confirmed and retained |
| D-002 | Windows first — retained; later Android/iOS added by D-036 |
| D-003 | Native Rust business logic — confirmed and retained |
| D-004 | Tauri 2 presentation shell — confirmed and retained |
| D-005 | SQLite/rusqlite and Tokio/reqwest direction, OS-backed credentials — retained; exact product dependency gates remain |
| D-006 | Pre-development starter only; all product tasks TODO — retained |
| D-007 | Initial jira-worklog-desktop name/path — superseded by D-037 |
| D-008 | Vanilla TypeScript/Vite diagnostics starter — retained provisional frontend default; framework choice may be revisited with evidence/ADR |
| D-009 | Existing exact pins — retained; no new latest-version claim; real native compatibility still pending |
| D-010 | Codex .agents/skills discoverability and identical root skill — retained with worklog-studio-task name |
| D-011 | Accepted main, short task branches, owner integration — retained; current revision is a planning branch |
| D-012 | Quiet framed-sheet diagnostic design — retained; no claim of implemented product UI |
| D-013 | Reference Jira email/token assumption — refined/confirmed by D-030; compatibility open in D-044 |
| D-014 | Account-scoped local data assumption — refined: local tools belong to profile/local items, external references/credentials to connections |
| D-015 | Read cache/timer only offline assumption — superseded by D-026 local drafts and pending changes; automatic external publication remains excluded |
| D-016 | IANA zones and explicit invalid/ambiguous local-time resolution — retained implementation refinement |
| D-017 | Implicit sleep inclusion — superseded by D-035; timestamp-based persistence retained |
| D-018 | NSIS first, bundling disabled in starter — retained proposed release default |
| D-019 | Initial provisional Jira-specific identifier — superseded by D-042 |
| D-020 | Product license unselected — open owner release gate |
| D-021 | Supplied GitHub Actions config, no remote/hosted run — retained |
| D-022 | No native toolchain installation performed — retained environment limitation, JWD-001 |

## Replanning and review

Retain JWD task IDs and original requirement descriptions/releases. LFR-001 and LFR-005 retain explicit retirement reasons; new IDs record changed behavior. All tasks remain TODO. [Replanning changes](REPLANNING_CHANGES.md) records the old/new scope and [historical TASKS](history/2026-12-23-initial-TASKS.json) permits comparison with an explicit approved-name exception only.

ADRs: [native core](adr/0001-native-rust-core.md), [initial local/journal assumptions](adr/0002-local-data-and-unknown-writes.md), [Windows/readiness](adr/0003-windows-first-and-verification.md), [neutral providers](adr/0004-neutral-workspace-and-providers.md), [explicit publication](adr/0005-explicit-publication-and-conflicts.md), [encrypted backups](adr/0006-encrypted-local-and-portable-backups.md).

JWD-005 is the readiness/feasibility stop-go. Real surface acceptance and owner integration precede dependent work. Provider registration/communications, global installs, signing, remote Git and publication require separate authorization. Routine reversible choices inside an accepted task do not require repeated approval.
