# Test strategy

## Baseline checks that exist now

`bun run check` runs the offline project validator, supplied Python checker tests, project plan/roadmap regression tests, seven frontend IPC-response boundary tests and the TypeScript/Vite build. `python tools/check_repository.py . --baseline` additionally enforces initial all-TODO status. `python tools/check_environment.py --native` reports missing prerequisites without installing anything.

The Rust skeleton has no business tests because no business features are implemented. `cargo test --workspace --locked` is a required future native gate, not an observed PASS. A successful frontend build or screenshot cannot substitute for native compilation/IPC.

## Product test levels

| Level | Focus | Evidence owner |
| --- | --- | --- |
| Pure Rust | Duration/estimate/range/streak/timer transitions with injected clocks and table fixtures | Tasks introducing rules |
| Rust adapter integration | Temporary SQLite, migration failures, synthetic Jira server, bounded concurrency/retries, credential round-trip | Owning adapter tasks |
| IPC contracts | Schema/types/limits/account scope, authorization, safe errors and command registration | Each command task |
| Frontend | Rendering/input/focus/state and correct command arguments; no duplicated business rules | Each UI task |
| Native end-to-end | Real Tauri/WebView2 artifact, file dialogs, two windows, lifecycle, capabilities | Phase walk-throughs and JWD-050 |
| Live Jira compatibility | Owner-authorized disposable sandbox, permissions and actual IDs/estimate behavior | JWD-050, otherwise NOT RUN |

Use an actual native automation approach verified against current Tauri guidance during JWD-002; browser-only IPC mocks remain renderer tests. Do not add debug WebDriver/command APIs to release artifacts. Manual Explorer launch/interaction, native dialogs, sleep/resume and clean-machine installation remain explicit where automation cannot prove them.

## Required failure cases

Pagination repeats/missing cursor/empty partial page; 429 delay limits; 5xx GET versus mutation; response/body limits; timeout after commit; cancellation after send; crash between intent/send/confirmation; partial split and bulk outcomes; same-issue estimate races; account switch/erase with late workers; partial month not complete; lost native credential store; storage/migration failure; DST gap/overlap and Colombo midnight; duplicate window/instance timer ownership; CSV/import malformed/oversized input; focus restoration in nested overlays.

All data is synthetic by default. Temporary test stores/credentials are application-prefixed and cleaned up. Unit fixture expectations live in fixtures/reference-scenarios.json; those fixtures do not prove implementation. New tests must check observable behavior and failure semantics, not mirror function internals.

## Commands and CI meaning

Frontend/docs: `bun install --frozen-lockfile --ignore-scripts`, `bun run check`, `python tools/check_repository.py .`.

Native after JWD-001: `cargo fmt --all -- --check`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `bun run desktop:build`, plus actual declared surface exercise.

The baseline Actions workflow is labelled docs/frontend only. A separate manual native-readiness workflow deliberately fails if Cargo.lock is missing. JWD-001 must activate automatic native gates after real lock generation. No hosted workflow has run and no skipped native job counts as product acceptance. Record exact command, environment, PASS/FAIL/NOT RUN, observed output and residual limits in every task record.
