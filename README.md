# Worklog Studio

A standalone personal worklog tool with a portable Rust business core and Tauri 2 shell. Windows 11 x64 first; Android/iOS later. Local projects/tasks and entries work without a provider. Users can optionally connect multiple Jira accounts and explicitly publish work.

**Status: pre-development starter, version 0.0.0.** Only native startup metadata and vanilla TypeScript diagnostics exist. React, worklogs, storage, providers, timer and backups are planned, not implemented.

## Agreed product and data lifecycle

Read the [requirements brief](docs/REQUIREMENTS_BRIEF.md). The first internal milestone is offline entry -> saved list/daily total -> restart. Jira publishing follows; all agreed canonical reference workflows remain in the public Windows release.

Save locally first. Every entry/retry has its own final Jira confirmation, including bulk entries. Confirmed publication atomically leaves a minimal receipt/required associations and removes completed full worklog/pending/operation content. Possible unconfirmed commits retain the draft as Needs checking with guided recovery and no automatic resend.

Existing Jira history is fetched on demand into bounded memory for reporting/inspection; it is not imported into the database or automatic backups. Show last refresh. Unavailable coverage gives clearly labelled local-only totals/CSV containing durable unpublished/local-only work. User-directed CSV can intentionally include fetched history.

Backups default to Daily and three successful automatic copies, with configurable frequency/retention including Never. Manual encrypted export remains available. One Windows instance owns the timer/publisher; close hides to tray and active-timer Quit offers Save locally and quit, Pause and quit, or Cancel.

No hosted app account, cloud sync, authentication helper, periodic Jira polling or Marketplace distribution is planned. API-token mode stays first; browser OAuth stays later. JWD-073 independently assesses token-guidance applicability to this desktop model before public release, without claiming either vendor approval or a proven prohibition.

## Stack and boundaries

- Actual pins remain Rust 1.100.1, Tauri/CLI 2.13.1, webview API 2.13.0 and Bun 1.4.4 with checked-in text bun.lock.
- Planned product UI: React + TypeScript/Vite. JWD-087 resolves and locks reviewed exact React/build dependencies; this docs revision adds none.
- Planned native adapters: Tokio/reqwest, rusqlite/SQLite, OS credentials/verification/files/lifecycle and an established encrypted-backup format/library.
- Rust owns validation, network/retries, timer accounting, data lifecycle, report aggregation and export content. UI owns presentation/input. No generic HTTP/SQL/filesystem/shell IPC or local proxy.

See [architecture](docs/ARCHITECTURE.md), [data model](docs/DATA_MODEL.md), [provider API](docs/PROVIDER_API.md), [IPC](docs/INTERFACE_CONTRACTS.md) and [backup](docs/BACKUP_RECOVERY.md).

## Plan and workflow

The [canonical tracker](docs/TASKS.json) has **125 tasks: 105 MVP across phases 0-7 and 20 later across phases 8-10**. Current task state and [task evidence](docs/evidence/README.md) distinguish local candidates from accepted integration. IDs/history are stable; use dependency/file order. The [roadmap](docs/IMPLEMENTATION_ROADMAP.md) is generated, not a second status source.

The [change inventory](docs/REPLANNING_CHANGES.md), [decision ledger](docs/DECISIONS.md), [reference parity](docs/REFERENCE_PARITY.md) and [critique verification](docs/evidence/CRITIQUE_REVISION_VERIFICATION.md) explain the planning history. The [diagram plan](docs/DIAGRAM_PLAN.md) and [diagram-planning verification](docs/evidence/DIAGRAM_PLANNING_VERIFICATION.md) cover that design revision. The current [SSDLC plan](docs/SSDLC_PLAN.md) and [verification](docs/evidence/SSDLC_PLANNING_VERIFICATION.md) cover lifecycle additions. Prior planning snapshots/evidence remain historical. No product task was completed.

Security requirements JWD-115, engineering controls JWD-117, vulnerability handling JWD-124, and secret detection JWD-118 are integrated through main at c974571. The [engineering controls](docs/ENGINEERING_SECURITY.md) include pinned read-only CI, workflow policy tests and the owner-approved free integration alternative, with review due 2027-01-17 and expiry 2027-01-24; administrator bypass remains possible. JWD-124 supplies the [vulnerability-handling policy](docs/VULNERABILITY_MANAGEMENT.md), [finding template](docs/templates/SECURITY_FINDING.md), safe index and synthetic walkthroughs, accepted by the owner on 2026-12-24. JWD-118 adds [automated secret detection](docs/SECRET_DETECTION.md) using pinned Gitleaks v8.30.1 (`bun run check:secrets` in `bun run check` and CI, plus `bun run check:secrets:baseline`). JWD-093 establishes [diagram conventions, catalog, coverage matrix, and local rendering](docs/diagrams/README.md) (`bun run check:diagrams`, `bun run diagrams:render`) with pinned PlantUML MIT and Mermaid renderers and synthetic tooling examples; all application design views (`DIAG-G01`–`DIAG-G17`) remain `planned` until `JWD-094`–`JWD-111`. Consult TASKS.json before starting work. JWD-001 independently proves native readiness, and JWD-090 accepts the offline milestone before Jira. JWD-073 remains independent public-release research.

## Setup and checks

Frontend/docs tooling: Bun 1.4.4, Node 22.12+ and Python 3.11+. Python/Node/Bun are development tools, not required user runtimes.

~~~powershell
bun install --frozen-lockfile --ignore-scripts
bun run check
python tools/check_repository.py . --brownfield
python tools/check_environment.py --native
~~~

The initial pre-rename comparison instead uses docs/history/2026-12-23-initial-TASKS.json with --allow-project-rename. History validation is structural, not proof of actual product correctness. `--previous-plan` is for planning-only revisions; omit it during task execution because legitimate task status progression is not a planning change.

JWD-001 generated the real Cargo.lock. The owner approved [Windows CI builds and local native runtime verification](docs/NATIVE_READINESS.md) in [ADR-0011](docs/adr/0011-ci-build-and-local-runtime.md): this standard-user PC has Rust but no MSVC/SDK; both exact-commit CI workflows and the verified native artifact must pass their actual surfaces. See [task evidence](docs/evidence/JWD-001.md) for current results. A browser preview or registered runtime alone proves neither native compilation nor usable WebView2.

~~~powershell
bun run ui:dev
# Browser-only diagnostics at http://127.0.0.1:1420
# After native readiness:
bun run desktop:dev
bun run desktop:build
~~~

The starter desktop build uses --no-bundle and bundling is disabled. JWD-049 must deliberately enable/configure an installer-producing command; a browser build is not an NSIS artifact.

## Repository state and evidence

frontend/ is the unchanged diagnostic starter; crates/worklog-core/ is the metadata-only portable boundary; src-tauri/ composes the one bootstrap command. docs/ contains active plans, ADRs and evidence; docs/history/ preserves prior plans. Root SKILL.md and .agents/skills/worklog-studio-task/SKILL.md must remain byte-identical.

The diagram and SSDLC planning revisions are integrated through c66c6c4, followed by accepted JWD-115 and JWD-117 through d6d4954. JWD-124 uses task/jwd-124-vulnerability-management; its policy is owner-approved, and its completed candidate needs hosted checks and the live integration guard before the owner-authorized main update. Use Git history and TASKS.json for current integration/task state; planning evidence retains its historical capture-time state. The original jira-time-tracker remains a read-only behavior reference, not a runtime or bundled dependency.

## Secure development lifecycle

[SSDLC_PLAN.md](docs/SSDLC_PLAN.md) maps JWD-115 through JWD-125 to security requirements/threat modeling, engineering and scanning controls, native abuse/fuzz tests, release SBOM/provenance and disclosure/triage/incident readiness. Existing design/security/installer acceptance tasks are extended. All are planned; [verification](docs/evidence/SSDLC_PLANNING_VERIFICATION.md) checks this revision without claiming any security tool/control implemented. Manual downloads and device-local application data remain unchanged.

## Dependency advisory gate

JWD-120 adds [live locked dependency checks](docs/DEPENDENCY_SECURITY.md) with official pinned cargo-audit 0.23.0 and existing Bun 1.4.4. `bun run check:dependencies` runs within `bun run check`; native CI also runs `bun run check:dependency-probes` against isolated metadata-only safe/unsafe locks. Reports distinguish findings from unknown/stale/tool-error coverage and document RustSec/npm freshness, metadata disclosure and OS/runtime limits. Actual findings and seven-day maintenance evidence belong in [the index](docs/security/FINDINGS.md); no scheduled automation or product feature is added.

## Public repository integration

The repository is public as of 2026-12-27. The [public repository transition runbook](docs/PUBLIC_REPOSITORY_TRANSITION.md) and historical [privacy review](docs/evidence/PUBLIC_VISIBILITY_REVIEW.md) describe the inspected material and remaining work. The private integration approval is suspended; hosted protection and an executable public integration path still need to be configured and verified. Retained development artifacts are public downloads, not accepted releases.
