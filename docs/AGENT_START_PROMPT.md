# Agent start prompt

Purpose: start against accepted current plans rather than obsolete starter instructions.
Update when: the planning revision or task-execution prerequisites change.

Read AGENTS.md and use .agents/skills/worklog-studio-task/SKILL.md (byte-identical to root SKILL.md). Inspect accepted main, history and TASKS.json. The corrective revision is a planning candidate until owner acceptance/integration; do not execute dependents from an unaccepted branch.

## First task after corrective-plan integration

~~~text
Use $worklog-studio-task. Execute only JWD-132 from docs/TASKS.json.
Read STYLE_GUIDE.md, DESIGN.md, CURRENT_STATE.md, REPOSITORY_ANALYSIS.md and
TEST_STRATEGY.md under docs plus predecessor evidence. Fix shared modal focus
lifetime so typing, caret edits and parent/timer updates preserve active focus.
Retain topmost Tab/Escape/restoration and all Rust/publication/timer invariants.
Use rendered behavioral tests and actual exact-candidate native interaction
verification; source-string assertions alone are insufficient. Update affected
contracts/diagrams, complete the task record, hand off and stop.
~~~

## Subsequent invocation

~~~text
Use $worklog-studio-task. Resume active work or select the first eligible MVP
TODO in dependency/file order with prerequisites accepted on main. Read the
style guide and screen mapping for UI tasks. Implement one task, run checks and
its real entry-point exercise, update affected design/security evidence and task
record, then hand off and stop.
~~~

Preserve DONE history. JWD-126..131 style adoption is completed; corrective
JWD-132..138 requires its own evidence. JWD-137 owns the compact floating timer
working targets and native sizing checks. Honor current integration policy and
exact-candidate native requirements. This prompt authorizes no remote Git/admin
operation, real Jira write, global install, signing or release. Mobile/optional
phases remain owner-selected later work.
