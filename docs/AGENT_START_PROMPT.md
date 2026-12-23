# Agent start prompt

Open this repository as the workspace. Read AGENTS.md and use the project-specific task skill at `.agents/skills/worklog-studio-task/SKILL.md` (identical to root SKILL.md).

Before task execution, the owner integrates the critique-decision planning revision into accepted main. The current planning branch is not evidence that its changes are already integrated.

## First task

```text
Use $worklog-studio-task. Execute only JWD-001 from docs/TASKS.json.
Inspect Git/main and the starter verification first. Verify authorized native
prerequisites, generate Cargo.lock with real Cargo, run the locked native gates,
and activate automatic Windows checks only after they actually work. Create the
engineering learning record, update affected docs, hand off and stop. If tools
are unavailable, document BLOCKED and the precise unblock action; never invent
native PASS or begin product features.
```

## Later invocation

```text
Use $worklog-studio-task. Resume the active task or execute the first
eligible MVP TODO whose prerequisites are accepted on main. Implement one task,
run its checks and actual surface exercise, document the engineering learning,
then hand off and stop. Do not begin a dependent task or later phases 8-10.
```

Remote Git actions, integration, publishing, real Jira writes and machine-wide prerequisite installation are not implied by these prompts. Use existing session authorization where it actually covers an action; do not ask for redundant approvals for routine reversible work.

## Current product contracts

Read the amended brief/data model: React is planned for JWD-087; JWD-090 delivers the offline list/daily-total/restart milestone before Jira. Confirm every entry/retry individually. Keep full unpublished/active unresolved payloads only; confirmed publication leaves minimal receipts, not full worklogs. History is on-demand session memory, with local-only fallback/export and guided Needs checking. Backups default Daily/three with configurable Never. Single-instance startup precedes storage; active-timer Quit offers save/pause/cancel. JWD-073 is a public-release applicability check, not a native-product dependency.

The first product task is still JWD-001. Do not treat a docs/tooling PASS as native or feature acceptance.
