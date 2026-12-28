# Worklog Studio

A standalone personal worklog tool with a portable Rust business core and Tauri 2 shell. Windows 11 x64 first; Android/iOS later. Local projects/tasks and entries work without providers; optional multiple Jira connections support explicitly reviewed publication.

**Status: in development, version 0.0.0; no accepted installer/release is claimed.** React/native foundations, local work, Jira publication/recovery, timers and maintenance are implemented with task evidence through phase 4. Full Summary, personal tools, backup UI and release work remain pending. [Current state](docs/CURRENT_STATE.md) distinguishes source, recorded evidence and this planning revision.

## Visual direction and next development

The owner selected canonical Jira Time Tracker React as the reusable-screen wireframe and visual baseline on 2026-12-28. Preserve its colors, themes, typography and component treatments while adapting Worklog Studio's local/multiple-connection workflows. Start with the [style guide](docs/STYLE_GUIDE.md) and [screen adoption map](docs/DESIGN.md). The current UI still has transitional teal/framed-sheet styling; the guide is the target, not a claim of visual parity.

New tasks JWD-126 through JWD-131 migrate tokens, shared controls, local workspace, issues/publication and timers, then verify actual Windows/reference comparisons before JWD-030 Summary work. All previous statuses and completed task objects stay unchanged. The [tracker](docs/TASKS.json) owns state/dependencies; the [roadmap](docs/IMPLEMENTATION_ROADMAP.md) is generated. After owner acceptance/integration, JWD-126 is first eligible. This update changes plans/documentation, not product behavior.

## Product contracts

Read the [requirements brief](docs/REQUIREMENTS_BRIEF.md), [specification](docs/PROJECT_SPECIFICATION.md), [architecture](docs/ARCHITECTURE.md), [data model](docs/DATA_MODEL.md), [provider API](docs/PROVIDER_API.md) and [IPC contracts](docs/INTERFACE_CONTRACTS.md).

Save locally first. Every entry/retry receives its own final approval before Jira sends, including bulk/split. Confirmed publication leaves minimal receipts and removes completed full payloads; uncertain sends retain Needs checking recovery data without automatic replay. Published history is fetched on demand into bounded memory; unavailable coverage is labelled local-only. Rust owns validation, networking, storage, timer accounting, aggregates and exports; React owns presentation/input only.

[Backups](docs/BACKUP_RECOVERY.md) are planned as encrypted, configurable Daily/Never with three-copy default and independent portable export. One native instance owns timer/publication; close hides to tray and active Quit has explicit save/pause/cancel choices. No app cloud sync, hosted signup/helper or automatic updater is added.

## Setup and verification

Use checked-in tool/dependency pins and Bun's text lockfile. Python/Node/Bun are development tools, not user runtimes.

~~~powershell
bun install --frozen-lockfile --ignore-scripts
bun run check
python tools/check_repository.py . --brownfield
python tools/check_environment.py --native
~~~

For this planning revision only, compare `--previous-plan docs/history/2026-12-28-pre-ui-style-TASKS.json`. Do not use planning comparison during task execution, which legitimately advances status. [Planning verification](docs/evidence/UI_STYLE_PLANNING_VERIFICATION.md) records actual results/limitations.

~~~powershell
bun run ui:dev
# Browser preview supports presentation checks; it does not prove native IPC.
bun run desktop:dev
bun run desktop:build
~~~

Native build/runtime acceptance follows [NATIVE_READINESS.md](docs/NATIVE_READINESS.md) and the current integration policy: exact-candidate Windows CI plus actual local artifact exercise. The client lacks verified local MSVC/SDK; a browser build is not native acceptance. Bundling remains disabled pending JWD-049; retained development artifacts are not releases.

## Repository and contribution map

- `frontend/`: React views, shared UI/overlay state and typed native bridge.
- `crates/worklog-core/`: portable domain rules, provider ports and native transformations.
- `src-tauri/`: native composition, SQLite, provider/OS/window/lifecycle adapters.
- `docs/`: contracts, style guide, diagrams, decisions and task evidence; `docs/history/` retains snapshots.
- `AGENTS.md` and root/discoverable `SKILL.md`: one-task execution and checks; both skill copies must match.

Read [workflow](docs/DEVELOPMENT_WORKFLOW.md), [Git policy](docs/GIT_WORKFLOW.md), [test strategy](docs/TEST_STRATEGY.md), [decisions](docs/DECISIONS.md), [reference parity](docs/REFERENCE_PARITY.md) and [change inventory](docs/REPLANNING_CHANGES.md). The original reference is read-only and never a runtime/build dependency. Its frozen standalone HTML is excluded from visual/functional authority.

[SSDLC](docs/SSDLC_PLAN.md), [engineering security](docs/ENGINEERING_SECURITY.md), [dependency policy](docs/DEPENDENCY_SECURITY.md), [vulnerability handling](docs/VULNERABILITY_MANAGEMENT.md) and [public repository transition](docs/PUBLIC_REPOSITORY_TRANSITION.md) retain their existing gates. Consult current task/policy evidence rather than historical starter claims; no hosted settings, scan freshness, signing or release acceptance was reverified by this UI planning revision.
