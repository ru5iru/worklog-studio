# Contributing

This is an independent pre-development Rust/Tauri repository. Read AGENTS.md and SKILL.md before changing it. The canonical task state is docs/TASKS.json; regenerate its human rendering after an approved content change.

## Local setup

Use Bun 1.4.4 and `bun install --frozen-lockfile --ignore-scripts`. Run `bun run check`. Install/verify the native prerequisites only when authorized and follow JWD-001; missing tools or Cargo.lock are blockers for native acceptance, not reasons to silently omit native checks.

## One-task contribution

1. Inspect clean/dirty state, current branch, main and predecessor evidence. Do not erase or stash other work.
2. Select the first eligible TODO task, or resume the active/blocked task. Optional phase 7 requires owner selection.
3. Branch `task/jwd-NNN-short-description` from accepted main. Mark IN_PROGRESS and create `docs/evidence/JWD-NNN.md` from the template.
4. Implement the narrow task, meaningful tests, any affected documents and actual-entry-point exercise. Do not build the next feature.
5. Run task checks plus configured quality gates. Record PASS/FAIL/NOT RUN honestly and complete the engineering learning record.
6. Mark locally DONE only if every acceptance criterion passed. Commit explicit reviewed paths if authorized, with a Conventional Commit and `Task: JWD-NNN` trailer.
7. Hand off the exact candidate for owner review and required CI or an explicitly approved local gate. Stop.

The owner controls acceptance, integration, publication, license choice and external actions. A new commit invalidates prior candidate approval. No push, PR, merge or signing service is authorized merely by creating a local task commit.

See [Git policy](docs/GIT_WORKFLOW.md), [engineering standards](docs/ENGINEERING_STANDARDS.md) and [task documentation](docs/TASK_DOCUMENTATION.md).
