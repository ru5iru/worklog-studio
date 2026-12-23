# Agent start prompt

Open this repository as the workspace. Read AGENTS.md and use the project-specific task skill at `.agents/skills/worklog-studio-task/SKILL.md` (identical to root SKILL.md).

Before task execution, the owner integrates the Worklog Studio planning revision into accepted main. The current planning branch is not evidence that its changes are already integrated.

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
then hand off and stop. Do not begin a dependent task or later phases 7-9.
```

Remote Git actions, integration, publishing, real Jira writes and machine-wide prerequisite installation are not implied by these prompts. Use existing session authorization where it actually covers an action; do not ask for redundant approvals for routine reversible work.
