# Test strategy

## Existing baseline checks

`bun run check` runs the project/history/roadmap validators, Python tooling tests, seven frontend IPC contract tests and strict TypeScript/Vite build. `python tools/check_repository.py . --brownfield` checks structure. Historical comparison uses `--previous-plan docs/history/2026-12-23-initial-TASKS.json --allow-project-rename`. The explicit rename allowance never permits task-prefix/history changes. See actual [revision verification](evidence/REQUIREMENTS_REVISION_VERIFICATION.md).

No worklog/provider/backup product tests exist yet because those features are unimplemented. Rust/MSVC readiness and Cargo.lock remain JWD-001. A browser build or mocked IPC test cannot prove a native application works.

## Required levels and scenarios

| Level | Required evidence |
| --- | --- |
| Pure Rust | Neutral entities, one-target constraint, validation, revisions, ranges, estimate rules, local/pending state, deduplicated totals and timer/sleep decisions |
| Provider contract | Same contract suite for Jira and a synthetic non-Jira adapter; capability differences, colliding external IDs, complete paging, bounded retries, commit-before-disconnect and conflicts |
| Repository integration | Temporary SQLite, profile/connection isolation, migrations, import/receipt matching, dirty refresh, operation outcomes and generation-safe disconnect/erase |
| Native OS integration | Synthetic credential lifecycle, actual optional verification/lock, file selection, encrypted key access, floating/main/tray events and sleep recovery |
| Backup/recovery | Established-library round trips; wrong password, truncation/tampering, unavailable key, interrupted output/restore, disk full, last-good retention, schema/path validation, clean-profile restore and excluded tokens |
| IPC/presentation | Locked-profile authorization, bounds/types, correct selected IDs/revisions, safe errors, focus/keyboard/touch states and honest unsupported/incomplete feedback |
| Native end-to-end | Real installed/artifact entry points for every phase and the complete parity checklist, zero-provider offline use, two Jira accounts and separate Save/Publish |
| Provider runtime | Only owner-authorized disposable sandbox data, actual API/token modes, permissions, IDs and estimates; no production data in automated tests |
| Later mobile | Real Android/iOS artifacts, secure storage/files, suspension/termination/restart, touch/accessibility, backup exchange and independent device state |

Critical regressions: a local save/restore/import makes zero external mutations; a selected Publish cannot send an unselected/stale entry; imported receipts do not double time; account A cannot use B's token; dirty state survives refresh; conflicts stop affected mutations; unknown outcomes never auto-replay; encryption failure cannot destroy live/last-good data; timer resolves on successful LOCAL save and one sleep decision applies once.

Reference compatibility additionally covers repeated/missing pagination cursors, incomplete months, retry limits, mutation versus read retry policy, same-issue estimate ordering, split IDs/partial steps, bulk per-item outcomes, DST/Colombo midnight, CSV formula-leading text, nested focus ownership, disconnected cache labels and generation invalidation.

## Commands and evidence

Frontend/docs: `bun install --frozen-lockfile --ignore-scripts`, `bun run check`, `python tools/check_repository.py . --brownfield`.

After JWD-001: `cargo fmt --all -- --check`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `bun run desktop:build`, then the declared real native surface. Add native acceptance tests with the feature that introduces behavior. Do not write tests that merely repeat implementation.

The existing Actions workflow is docs/frontend only. Native readiness is manual and deliberately blocked without Cargo.lock; JWD-001 must activate verified automatic native gates. Hosted CI has not run. Each record lists command/environment/observed output/PASS/FAIL/NOT RUN and limits. Every phase ends with a real walkthrough; passing an internal integration harness does not replace it.
