# Jira Worklog Desktop

A new Windows-first Jira time tracker with business logic in Rust and a Tauri desktop shell. The existing browser application is a behavioral reference only; this project does not embed it or require its proxy.

**Status: pre-development starter, version 0.0.0.** Product features are planned, not implemented. The supplied screen is startup diagnostics only. It has no Jira account, no worklog data and no working timer. Every roadmap task begins TODO.

## Stack and execution boundary

- Rust 1.100.1; Tauri 2.13.1 native application, CLI 2.13.1 and webview API 2.13.0.
- New vanilla TypeScript/Vite presentation shell; Bun 1.4.4 with the checked-in text `bun.lock`.
- Planned Rust adapters: Tokio/reqwest for Jira, rusqlite/SQLite for local persistence, Windows Credential Manager behind a replaceable credential port. These product dependencies are added and locked by their tasks, not preinstalled as unused scaffolding.
- `crates/worklog-core` is independent of the desktop toolkit. `src-tauri` owns command registration and OS adapters; `frontend` displays results and collects input.

Rust owns validation, requests/retries/pagination, worklog decisions, timer state, date calculations, aggregation, persistence and export contents. The webview has no direct Jira/SQL/filesystem/credential APIs. A local web server is not part of the installed product.

## Start here

1. Read [the specification](docs/PROJECT_SPECIFICATION.md), [architecture](docs/ARCHITECTURE.md) and [decisions](docs/DECISIONS.md).
2. Review [the captured business rules](docs/REFERENCE_BUSINESS_RULES.md). They preserve intentional behavior while labelling proposed changes.
3. Use [the roadmap](docs/IMPLEMENTATION_ROADMAP.md) and canonical [TASKS.json](docs/TASKS.json).
4. Execute **JWD-001** first using [the task skill](SKILL.md). Stop after that task for owner review.

## Prerequisites

For frontend/docs checks: Bun 1.4.4, Node 22.12+ and Python 3.11+. Python is development tooling, not an installed-app dependency.

For Windows native development: pinned Rust with the MSVC target, rustfmt/clippy, Microsoft C++ Build Tools with Desktop development with C++, a Windows SDK and a usable WebView2 runtime. Consult [official Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Machine-wide installations require explicit authorization.

The generation environment did not have Rust/Cargo or verified MSVC tools. **Cargo.lock is deliberately absent rather than fabricated. JWD-001 must generate/review it and pass the locked native build before feature work.** See [actual verification](docs/evidence/STARTER_VERIFICATION.md).

## Setup and checks

Run commands from this repository root in PowerShell:

```powershell
bun install --frozen-lockfile --ignore-scripts
bun run check
python tools/check_repository.py . --baseline
python tools/check_environment.py --native
```

The `--baseline` checker is for the initial all-TODO delivery only. Subsequent task runs use `python tools/check_repository.py .` and `bun run check`.

Frontend preview only:

```powershell
bun run ui:dev
```

Open `http://127.0.0.1:1420`. Browser preview explicitly cannot verify native runtime. It is not an alternative supported Jira client.

After JWD-001 establishes native prerequisites and generates Cargo.lock:

```powershell
bun run desktop:dev
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
bun run desktop:build
```

`desktop:build` creates an unpackaged executable using `--no-bundle`. Installer production is intentionally disabled until JWD-049. Do not treat this baseline as an installable product or a successful native build.

## Repository map

| Path | Responsibility |
| --- | --- |
| `crates/worklog-core/` | Toolkit-independent Rust boundary; metadata only initially |
| `src-tauri/` | Desktop application, one non-secret diagnostic command and narrow main-window capability |
| `frontend/` | New diagnostic screen, IPC response validation and locally bundled fonts |
| `fixtures/` | Synthetic expected business examples and notes exchange sample |
| `tools/` | Offline repository/roadmap validators, environment discovery and their tests |
| `.agents/skills/jira-worklog-desktop-task/` | Discoverable one-task execution skill, identical to root SKILL.md |
| `.github/workflows/` | Baseline docs/frontend checks and separate manual native-readiness workflow |
| `docs/evidence/` | Actual starter verification and future per-task engineering records |

## Scope and workflow

The plan contains 57 tasks: 51 MVP tasks across phases 0–6 and six optional phase-7 tasks. No task is DONE. Each phase ends with a real application walk-through. Start the next task only after its prerequisites are accepted on main; passing unit tests or candidate-branch DONE alone is insufficient.

See [contributing](CONTRIBUTING.md), [development workflow](docs/DEVELOPMENT_WORKFLOW.md), [test strategy](docs/TEST_STRATEGY.md), [release plan](docs/RELEASE.md) and [agent invocation](docs/AGENT_START_PROMPT.md).

No remote, hosted CI run, code signing, production Jira call, product license selection or publication is included in this delivery. Future macOS/Linux packages, OAuth/scoped-token modes, offline writes, browser-data import and opt-in desktop conveniences are explicitly LATER.
