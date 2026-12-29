# Agent start prompt

Purpose: start against accepted current plans rather than obsolete starter instructions.
Update when: the planning revision or task-execution prerequisites change.

Read AGENTS.md and use .agents/skills/worklog-studio-task/SKILL.md (byte-identical to root SKILL.md). Inspect accepted main, history and TASKS.json. This prototype plan remains a candidate until owner acceptance/integration; do not execute dependents from an unaccepted branch.

## First task after prototype-plan integration

~~~text
Use $worklog-studio-task. Execute only JWD-139 from docs/TASKS.json.
Read PROTOTYPE_PLAN.md, STYLE_GUIDE.md, DESIGN.md, CURRENT_STATE.md and
TEST_STRATEGY.md plus predecessor evidence. Build only the isolated offline HTML
prototype shell/catalogue and shared states under prototypes/windows/. Use
synthetic precomputed fixtures and local licensed assets; no production entry,
Tauri bridge, native command, business-rule or persistent-data implementation.
Review the shell wireframe before styled interactions. Exercise the local HTML
in a real browser, record coverage/observations and owner feedback, then stop.
Final complete-design approval belongs to JWD-150, not this first increment.
~~~

## Subsequent invocation

~~~text
Use $worklog-studio-task. Resume active work or select the first eligible TODO
in accepted dependency/file order. Until JWD-150 has actual explicit owner
approval and accepted integration, work only on the prototype task set. Review
one workflow at a time, run applicable checks and real browser exercise, update
its coverage/review evidence, then hand off and stop after the current task.
~~~

Preserve every existing status/DONE object. Product corrections JWD-132..138
remain TODO behind the design gate; this plan implements neither corrections
nor prototype screens. Native/security/release gates remain separate. No remote
Git/admin action, real Jira write, global install, signing or release is implied.
