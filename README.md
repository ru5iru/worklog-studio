# Worklog Studio

A personal, local-first worklog manager with Rust business logic and a Tauri 2 presentation shell. Windows is the first release; Android and iOS follow later. Users manage local projects, optional tasks and worklogs, and may connect multiple Jira accounts. Future service adapters use the same provider contract.

**Status: pre-development starter, version 0.0.0.** The supplied screen is startup diagnostics. Worklog management, local profiles, integrations, timer, backups and mobile applications are planned, not implemented. All roadmap tasks remain TODO.

## Agreed product

Read the short [requirements brief](docs/REQUIREMENTS_BRIEF.md) first. The first release includes all canonical reference-web-app workflows plus provider-independent local work, review-before-publishing, account isolation, conflict resolution, encrypted backups and Windows tray/sleep behavior.

Saving an entry or editing a published entry changes local state only. A separate Publish review applies selected changes to one external destination per worklog. No application cloud sync, hosted app account or authentication helper is planned initially. Jira uses API tokens; browser-based Jira sign-in is later. Public Jira token-distribution compatibility must pass JWD-073 before the integration/release is approved.

## Stack and boundaries

- Rust 1.100.1; Tauri 2.13.1 native shell, CLI 2.13.1, webview API 2.13.0.
- Vanilla TypeScript/Vite presentation starter; Bun 1.4.4 and checked-in text bun.lock.
- Planned native adapters: Tokio/reqwest, rusqlite/SQLite, OS credential/verification APIs, native file/window/lifecycle services and an established encrypted-backup format/library.
- `crates/worklog-core` owns provider-neutral types and rules. Native application use cases coordinate persistence, adapters and publication. `src-tauri` composes them; `frontend` collects input and displays typed results.

Rust owns validation, credentials, HTTP, pagination/retries, pending changes, timer accounting, reporting and file/backup content. The webview receives no general HTTP/SQL/filesystem interface. No local Jira proxy or installed-app HTTP server is required.

## Read and develop

1. [Specification](docs/PROJECT_SPECIFICATION.md), [architecture](docs/ARCHITECTURE.md), [decisions](docs/DECISIONS.md).
2. [Provider API](docs/PROVIDER_API.md), [data model](docs/DATA_MODEL.md), [IPC contracts](docs/INTERFACE_CONTRACTS.md), [backup/recovery](docs/BACKUP_RECOVERY.md).
3. [Reference parity](docs/REFERENCE_PARITY.md), [roadmap](docs/IMPLEMENTATION_ROADMAP.md), canonical [TASKS.json](docs/TASKS.json).
4. [Current state](docs/CURRENT_STATE.md), [revision verification](docs/evidence/REQUIREMENTS_REVISION_VERIFICATION.md) and [task skill](SKILL.md).

After owner integration of this planning revision into accepted main, the first task is **JWD-001**. The plan contains 86 TODO tasks: 68 MVP tasks across phases 0-6 and 18 later tasks across phases 7-9. Historical JWD task IDs are deliberately retained after renaming; use dependency/file order rather than numeric ID order. One task per invocation; stop for review.

## Setup and checks

Frontend/docs tooling: Bun 1.4.4, Node 22.12+ and Python 3.11+. Python is development tooling only.

```powershell
bun install --frozen-lockfile --ignore-scripts
bun run check
python tools/check_repository.py . --brownfield
python tools/check_repository.py . --brownfield --previous-plan docs/history/2026-12-23-initial-TASKS.json --allow-project-rename
python tools/check_environment.py --native
```

The revision uses brownfield validation because IDs/history are preserved and dependencies may have higher-numbered prerequisites. `--allow-project-rename` explicitly permits the owner-approved display-name change during historical comparison; task-prefix changes remain rejected.

Windows native prerequisites are pinned Rust/MSVC, rustfmt/clippy, Microsoft C++ Build Tools, Windows SDK and WebView2. [Official prerequisites](https://v2.tauri.app/start/prerequisites/). Rust/Cargo and verified MSVC readiness were unavailable during generation/revision. **Cargo.lock is absent deliberately. JWD-001 must generate it with real Cargo and verify native compilation before product development.** Do not invent a native lockfile or native PASS.

```powershell
bun run ui:dev
# Browser-only diagnostics at http://127.0.0.1:1420
# After native readiness:
bun run desktop:dev
bun run desktop:build
```

`desktop:build` uses `--no-bundle`; installer production remains disabled until JWD-049. Browser diagnostics cannot prove Rust IPC or product readiness.

## Repository and verification

| Path | Role |
| --- | --- |
| `frontend/` | Honest presentation/IPC diagnostics |
| `crates/worklog-core/` | UI/OS-independent Rust boundary; metadata only so far |
| `src-tauri/` | Native composition/commands and provisional app identity |
| `docs/` | Product agreement, architecture, contracts, backlog, decisions and evidence |
| `.agents/skills/worklog-studio-task/` | Discoverable task skill, byte-identical to root SKILL.md |
| `docs/history/` | Preserved initial plan/specification/decisions |
| `tools/` | Repository, roadmap and history validators |

The [verification record](docs/evidence/REQUIREMENTS_REVISION_VERIFICATION.md) contains exact observed checks and limitations. No product task is completed by this planning revision. Native Windows, Android and iOS builds, hosted CI, live Jira calls, signing and publication remain unverified/unperformed.

This folder is an independent checkout with the corrected original Git history. Windows blocked renaming the open prior starter; `jira-worklog-desktop` remains the unchanged prior baseline. The original `jira-time-tracker` application remains read-only reference material and is not a runtime dependency or bundled source.
