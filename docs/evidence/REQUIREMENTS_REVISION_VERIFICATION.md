# Worklog Studio requirements revision — verification

Date: 2026-12-23. Accepted input: 37174174c5559cb7a198f1a010470d4223ca7541. Branch: docs/worklog-studio-requirements. The owner confirmed the gathered baseline with **No additions; use the gathered requirements** after selecting Worklog Studio.

## Scope and actual result

Updated the concise requirements brief, specification, decision ledger, architecture, local/provider/IPC/backup contracts, parity checklist, security/testing/release guidance, ADRs and roadmap. Renamed only starter identity metadata/diagnostic copy in product sources; added no product workflows. Aligned history-aware validators and task-skill discovery. All **86 tasks remain TODO: 68 MVP and 18 LATER across 10 phases**. Original 57 task IDs and original requirement text/releases are preserved; two historical later requirements have explicit retirement reasons.

Windows blocked renaming the open prior starter directory (WinError 32). Created an independent local checkout with copied Git objects/history (no hardlinks), removed only its temporary local-source origin, and retained the prior starter clean on main. The original jira-time-tracker reference is unchanged and clean. The new checkout has no remote. Existing configured Git identity is Rusiru Rathmina; no identity configuration was changed. **Revision changes are uncommitted and unmerged on the planning branch.** No new local commit was requested/created for this planning update.

## Observed checks

| Command/check | Result | Observation |
| --- | --- | --- |
| Pre-change bun run check | PASS, exit 0 | 42 Python tests, 7 IPC contract tests, TypeScript and Vite build on the original starter |
| bun install --frozen-lockfile --ignore-scripts | PASS, exit 0 | Restored 23 packages in new checkout; exact existing dependency pins unchanged; no install scripts |
| Final bun run check | PASS, exit 0 | 46 Python tooling/plan/history tests, 7 frontend IPC contract tests, strict TypeScript and production Vite build |
| python tools/check_repository.py . --brownfield --previous-plan docs/history/2026-12-23-initial-TASKS.json --allow-project-rename | PASS, exit 0 | Valid dependency order/coverage and preserved historical IDs/requirements/state with explicit approved name change |
| python tools/check_project.py | PASS, exit 0 | Generated roadmap equality, active local links, specification IDs and basic native/presentation boundaries |
| git diff --check | PASS, exit 0 | Changed tracked text has no whitespace errors |
| Historical files compared byte-for-byte to accepted Git input | PASS | Archived TASKS/specification/decisions equal original blobs |
| Skill/dependency/name checks | PASS | Skill copies identical, original dependency versions unchanged, native crate/lib reference consistent, JSON/TOML parse, bundling disabled |
| Reference/baseline preservation | PASS | jira-time-tracker remains clean at bc99b2b13779082dd39c276c3737d266677c5f9d; prior starter clean at accepted input |
| python tools/check_environment.py --native | BLOCKED, exit 1 | rustup/rustc/cargo and Cargo.lock missing; MSVC tools not verified because vswhere unavailable |
| Rust/native Windows build, native IPC execution and installer | NOT RUN | JWD-001 prerequisite/lock/build gate remains |
| Android/iOS artifacts and device behavior | NOT RUN | Later target-specific tasks; iOS requires macOS/Xcode |
| Real Jira connection/publication, backup encryption/restore and optional app lock | NOT RUN | No product implementation or live credentials used |
| Hosted CI, provider registration/contact, signing/publication | NOT RUN | No remote actions or infrastructure provisioned |

An initial sandboxed pre-change check hit Windows temporary-directory PermissionError in four Python tests. The approved normal-filesystem rerun passed; this was an execution-permission issue, not an observed source regression. The final suite also ran with normal access to its own temporary/build directories. Baseline renderer screenshots remain historical; no new browser/native screenshot acceptance is claimed for the rename.

## Engineering decisions and limits

Use explicit local-versus-remote authority, neutral IDs and a bundled capability-aware provider port. Save/stage/import/restore must cause zero external mutations. Publish binds selected revisions and connection identities; detected conflict and unknown outcome are different states. Import/receipt matching and verified-user filtering prevent duplicate/other-author personal totals.

Backup behavior is confirmed, but no encryption implementation exists. JWD-069 selects an established format/library and proves OS-key/password/recovery behavior with synthetic data; no custom primitives or algorithm research was performed. App locking does not claim live database encryption. Current native-source checks are static consistency checks, not compilation.

Public Jira API-token distribution compatibility remains unresolved from current provider guidance. JWD-073 is an explicit stop/go gate; this revision does not claim vendor approval or silently introduce OAuth/a hosted helper. Product licensing, final release identity/signing and publishing require owner decisions. Exact automatic-backup schedule/retention and active-session Quit details remain labelled implementation defaults.

## Handoff

Review the planning branch and the concise REQUIREMENTS_BRIEF.md before integration. After owner acceptance onto main, execute only JWD-001 with $worklog-studio-task. Do not start product features, manufacture Cargo.lock or mark native checks PASS. Every task requires its learning record and real entry-point evidence.

Any adjacent worklog-studio-starter.zip is a **working-tree source snapshot including these uncommitted planning changes**, not a Git HEAD archive or installer. Its external verification receipt records exact membership/content hashes, base commit, branch and snapshot state. It excludes Git metadata, dependencies, build outputs, credentials, databases and user backups.

## Observed tooling

- Python: `Python 3.13.14`
- Bun: `1.4.4`
- Node: `v22.22.1`
- Git: `git version 2.52.0.windows.1`
