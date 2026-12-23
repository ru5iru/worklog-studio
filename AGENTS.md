# Worklog Studio — Coding agent instructions

## Mission
Build Worklog Studio: a provider-independent personal worklog manager, Windows first with Android/iOS later. Follow the owner-confirmed docs/REQUIREMENTS_BRIEF.md; public download, local-only application data, one local profile and optional app lock, multiple provider connections. The browser application is a behavioral reference only. Rust owns business rules, networking, credentials, timer state, aggregation, persistence and exports; the new TypeScript webview handles presentation/input only. Preserve cross-platform core boundaries. This is a pre-development baseline; all roadmap tasks begin TODO.

## Sources of truth
Read README.md, docs/PROJECT_SPECIFICATION.md, docs/ARCHITECTURE.md, docs/DECISIONS.md, docs/TASKS.json, the matching roadmap entry and relevant ADRs/contracts. Follow SKILL.md, DEVELOPMENT_WORKFLOW.md, ENGINEERING_STANDARDS.md, GIT_WORKFLOW.md, TASK_DOCUMENTATION.md, SECURITY_PRIVACY.md and TEST_STRATEGY.md under docs/ where applicable. Read predecessor evidence and actual code/tests before editing. Resolve contradictions before implementation.

## Rules
1. One task per invocation. Select the first eligible TODO task on the accepted integration branch (main by default) or resume the current active task. All dependencies must be integrated and accepted. Do not skip blocked gates, parallelize unrelated work, or start the next task automatically, except inside a batch of consecutive tasks from one phase that the owner approved; each task in a batch still gets its own record, commit and checks, and the batch stops at the first failure.
2. Inspect Git status, branch and history. Preserve user changes. Stop on conflicting unrelated changes. Create a short-lived task/<id>-<slug> branch from the accepted integration branch. Never develop directly on that branch or discard work.
3. State task, scope, dependencies, verification and risks. Copy docs/templates/TASK_RECORD.md to docs/evidence/<ID>.md; mark IN_PROGRESS. Implement only the smallest coherent change. Follow project architecture and conventions; prefer simplicity and testability.
4. Add meaningful acceptance, negative and regression tests as applicable. Consider security, privacy, errors, accessibility, performance and dependency risks. Run exact relevant checks, then use the result through its real entry point (the task's surface) and record the input and observed output. Never invent results, weaken tests or silently skip required checks.
5. Complete the engineering record with implementation references, actual best practices and why, decisions/alternatives/trade-offs, design patterns or justified absence, vulnerabilities/failure modes and mitigation, actual tests, transferable learning, limitations and handoff. Also record stand-ins you introduced (and the task that removes each) and the design documents your change affected, updating them in the same task. Significant decisions require ADRs; owner approval for material scope, license, architecture, security exceptions and external actions.
6. Mark DONE only after local acceptance passes and record is complete. Integration approval belongs to the owner and is shown by the merged pull request on an approved exact commit with required CI or an explicitly accepted local gate, not by a field in the record. BLOCKED/IN_PROGRESS otherwise. Never claim review or CI that did not happen.
7. Follow Conventional Commits with Task: <ID> trailer. Review explicit staged paths and diff. Local commits only if authorized. No push, PR, merge, remote protection changes or publishing without owner approval. No force or destructive Git operations.
8. Report task, change, rationale, evidence path, tests, branch/commit, gate status, risks and next eligible task. Stop after the current task.

## Existing-project adaptation
For adopted projects, preserve existing conventions, accepted branch, task IDs, records and baseline failures. Do not treat SUPERSEDED tasks as eligible or satisfied prerequisites. Use the configured brownfield validator mode if adopted. Compare verification with recorded pre-existing failures; do not mark new failures PASS.

## Project commands and gates
bun run check; python tools/check_repository.py . --brownfield; cargo fmt --all -- --check; cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked -- -D warnings; bun run desktop:build. Native checks are mandatory for native acceptance; missing Rust/MSVC/Cargo.lock means NOT RUN/BLOCKED, never PASS. JWD-001 owns native readiness.

## Enforced desktop boundaries

- Keep `crates/worklog-core` independent of Tauri and OS APIs. `src-tauri` adapts narrow commands to Rust services. Add concrete modules only when a task needs them.
- Keep dependency state in `bun.lock` and, after JWD-001, a real Cargo-generated `Cargo.lock`. Never hand-author a resolved lockfile or run a non-locked install in CI.
- Keep Jira REST collections complete, retries/concurrency bounded, account scope explicit and month completeness all-success. A generation boundary prevents late writes after erase/account change.
- Journal mutation outcomes. A timeout or disconnect after send is unknown, not a confirmed failure. No blind mutation retry, compensating split deletion or exactly-once claim.
- The floating timer uses the same Rust-owned persistent session and revisioned events. UI intervals only request/render readings.
- Never add webview HTTP/SQL/filesystem access, frontend credential persistence, remote executable code or generic IPC relays. Tauri capabilities are window-specific.
- Use prepared Rust Summary DTOs: selected-period metrics/grid/CSV share ranges; heatmap keeps its independent window; report labels Jira-wide totals.
- Keep diagnostics honest and clearly development-only. The starter bootstrap response is metadata, not working Jira connectivity.
- The old repository is read-only reference material and is not part of this repository, build, ZIP or history.

## Git identity

Use the owner's existing configured Git author/committer identity; never override it with an agent or placeholder identity. If missing, ask instead of inventing one.


## Owner-confirmed Worklog Studio invariants

- Read REQUIREMENTS_BRIEF.md and REFERENCE_PARITY.md under docs before product tasks. All canonical reference workflows belong to the initial Windows release.
- A local Save/stage/import/restore must make zero external mutations. Only explicit reviewed Publish sends selected worklog changes. Timer Save resolves on successful local draft persistence.
- Use provider-neutral IDs/entities and the capability-aware contract in docs/PROVIDER_API.md. New adapters ship in app updates. Never assume a global current Jira account or use bare remote IDs across connections.
- One external destination per worklog. Match provider receipts on import so published time is counted once; preserve pending local state during refresh.
- Resolve detected conflicts explicitly; persist unknown remote outcomes without automatic replay. Status transitions are distinct explicit online actions.
- Encrypt automatic and portable backups through an established format/library. Portable exports use a separate user password and exclude API tokens, OS keys and unlock material; restoration never sends queued work.
- Windows main close hides to tray; Quit is separate. Sleep-gap inclusion is a user decision. Keep OS-specific lifecycle/credentials/files behind adapters for later mobile targets.
- API-token Jira connection is MVP; browser OAuth is LATER. JWD-073 must establish supported public distribution. Do not add OAuth/hosted helpers or claim vendor approval to bypass this gate.
- This is a replanned starter: use brownfield validation and dependency/file order. Retain JWD IDs, original requirement descriptions and archived evidence. New task IDs exceed JWD-086 after this revision.
