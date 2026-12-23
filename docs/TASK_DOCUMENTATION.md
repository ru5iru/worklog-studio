# Task documentation and engineering learning

Create `docs/evidence/JWD-NNN.md` from docs/templates/TASK_RECORD.md for every started task, including research, documentation, failure or blocked work. Do not create fake completed records for TODO tasks. Baseline verification is separate from task completion.

Required sections: Objective and scope; Implementation; Best practices followed; Decisions and alternatives; Design patterns and principles; Errors and vulnerabilities; Verification; Exercised through; Stand-ins introduced; Documents affected; Transferable learning; Risks and follow-ups; Handoff.

Use concrete file/symbol/test references and explain how the implementation works, why a practice helps here, realistic alternatives/trade-offs, actual pattern participants or why no pattern is needed, observed versus hypothetical failures, exact commands/results and transferable lessons. Keep depth proportional; generic lists of KISS/SOLID/security words are insufficient.

Record the declared surface's actual input/output and environment. An internal task says internal and names wiredBy. List every mock/stub/static value that stands in for behavior, its visible label and removal owner. List updated design/README/AGENTS documents or explain why none changed. Mark missing tools/live credentials/native validation NOT RUN rather than copying prior results.

Local acceptance PASS means all checks succeeded locally. Review/integration belongs to the owner and is evidenced outside the candidate record; do not fabricate a future merged-PR field or self-referential commit hash. BLOCKED records state attempted commands, cause and unblock action. End with an exact handoff and stop.

Use docs/templates/ADR.md for significant long-lived decisions. Assign the next stable ADR ID and preserve superseded history. Owner controls scope, architecture/license/security exceptions and external actions. Small reversible implementation choices stay in the task record.

See [the illustrative record](examples/ILLUSTRATIVE_TASK_RECORD.md), which is not actual evidence and is not a task in the backlog.
