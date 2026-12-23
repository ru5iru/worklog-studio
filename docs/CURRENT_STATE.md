# Current state

Inspected base: b29f7f92e982e92640c2dcd34800dbc5b14714e7, clean main tracking origin/main. The current docs revision is on docs/plan-critique-decisions. No commit, push, merge, signing or publication is performed. Older no-remote/uncommitted-branch descriptions are historical evidence, not current state.

| Capability | Actual state |
| --- | --- |
| Rust/Tauri | Metadata-only core and bootstrap_info; no verified native compilation |
| Frontend | Unchanged vanilla TypeScript diagnostics and seven bootstrap tests; React selected for future JWD-087 |
| Product features | Local profile/worklogs/providers/timer/backups/reports absent |
| Planning | Agreed critique decisions applied to requirements, contracts, ADRs and dependency-ordered tracker |
| Tracker | 92 TODO tasks: 74 MVP in phases 0-7, 18 later in phases 8-10; zero implemented/completed tasks |
| History | Existing evidence unchanged; pre-critique TASKS/specification/decisions archived byte-for-byte |
| Dependencies/code | Product sources, manifests, lockfile, fixtures and CI unchanged by planning; verify hashes in the new evidence |
| Native environment | Last discovery lacks Rust/Cargo on PATH and Cargo.lock; MSVC/WebView2 readiness not established |
| Remote/runtime evidence | Origin exists; hosted CI state unverified. No live Jira, native product, installer, mobile, backup or app-lock acceptance is claimed |

New direction: full local content only for local-only/unpublished/active unresolved work; confirmed minimal receipt/cleanup; existing Jira history on demand in memory; per-entry confirmation and guided Needs checking; first offline milestone; Daily/configurable Never backup frequency and three-copy configurable retention; one instance and explicit Quit choices.

See [change inventory](REPLANNING_CHANGES.md), [baseline](BASELINE_VERIFICATION.md) and [current evidence](evidence/CRITIQUE_REVISION_VERIFICATION.md). JWD-001 remains the first eligible product task after owner integration. Do not manufacture native PASS or a resolved Cargo.lock.
