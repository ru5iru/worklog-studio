# Test strategy

## Current baseline and limitations

Source and historical task evidence now cover React/native foundation, local work, Jira publication/recovery, timers and maintenance through JWD-028; see CURRENT_STATE.md. Full Summary/tools/backup/release acceptance remains pending. This planning revision checks documents/history, not a fresh product walkthrough. Exact current commands are in package.json and AGENTS.md.

Use `python tools/check_repository.py . --brownfield` during task execution. `--previous-plan` is specifically for planning-only revisions and deliberately rejects status advancement; the historical SSDLC comparison used docs/history/2026-12-24-pre-ssdlc-TASKS.json, while the initial pre-rename comparison additionally needs --allow-project-rename. See [historical planning evidence](evidence/SSDLC_PLANNING_VERIFICATION.md) and current task records; structural validation does not establish application correctness.

## Required verification

| Layer | Evidence |
| --- | --- |
| Pure core | Neutral identities, durations/timezones/ranges, timer decisions, local state and transient-view merge/overlays |
| Provider | Same contract for Jira-shaped/non-Jira fixtures, paging, read-only retry bounds, unsupported correlation/conditional write, author filtering and ID collisions |
| SQLite/repository | Migrations, connection isolation, atomic publication claims, minimal receipt plus complete payload cleanup, active pending durability and zero passive-history inserts |
| Unknown recovery | Create committed without returned ID, edit/delete/split partial results, timeout/drop/crash/cancel after send, supported/manual evidence and no automatic resend |
| Confirmation/UI | Separate approval for each bulk entry and retry; changed revision/target invalidates approval; both split entries approved before first step; focus-managed keyboard controls |
| Reports | Complete combined scope, local-only fallback/CSV, last-refresh time, no periodic polling, unknown amounts separate and clean external edits/deletions reflected only on demand |
| OS/lifecycle | Native credentials/lock, duplicate-launch routing before storage/publishers, main/floating/tray state, sleep decisions and all active-timer Quit outcomes |
| Backup/recovery | Daily/Never/configurable retention with three-copy default, manual export availability, no transient history/tokens, last-good retention and old-draft reconciliation after restore |
| Real native E2E | Every phase walkthrough through actual artifact; local milestone accepted before Jira; full canonical reference workflows before public release |
| Performance | Production Windows startup, idle CPU/RAM, local save/list, large requested ranges and backup bounds with documented hardware/build/dataset and measured budgets |
| Later mobile | Actual target artifacts, secure storage/files, suspension/restart, touch/accessibility, per-entry publication and independent-device semantics |

## Essential regressions

- Save/stage/read/reconciliation/restore sends zero mutations. Cancelled, stale or blanket batch approval cannot send.
- Concurrent callers cannot publish one revision twice; confirmed receipt/cleanup is one recoverable local transaction.
- Confirmed full content is absent from all active durable worklog/pending/journal tables. Necessary unresolved payloads remain until resolution.
- Historical data fetched for reports/recovery is absent from SQL/automatic backup, tested with synthetic distinctive marker content. Explicit CSV is the intentional export exception.
- Lost-create acknowledgement without remote ID does not trigger fuzzy matching or replay. Needs checking survives restart; verified totals never silently double-count unknown candidates.
- Read retries stay bounded; write rate limiting/transport failures do not trigger automatic retry. Same-issue estimate writes stay ordered.
- Jira failure/incomplete range gives labelled local-only totals/export; future refresh never writes or erases pending edits.
- Confirmation followed by failed readback remains success; local receipt/cleanup failure preserves recovery data.
- Backup Never creates no automatic file; failed new backup never prunes last-good files; retention never deletes manual exports.
- Restoring a draft backed up before later remote publication cannot auto-send, even if its old snapshot said unsent.
- Timer local-save failure keeps the app/session during Quit. Save locally and quit never publishes.
- Cover Colombo midnight, DST, repeated/missing cursors, author/connection collisions, CSV formula-leading values, nested overlay focus and generation races.

## Commands and phase gates

Frontend/docs: bun run check and python tools/check_repository.py . --brownfield. Install only when needed with bun install --frozen-lockfile --ignore-scripts.

After native readiness: cargo fmt --all -- --check; cargo test --workspace --locked; cargo clippy --workspace --all-targets --locked -- -D warnings; bun run desktop:build; then the task's actual native surface. JWD-001 owns a real Cargo.lock and verified automatic native CI. Under owner-approved [ADR-0011](adr/0011-ci-build-and-local-runtime.md), these commands run on the Windows CI build host and the verified exact-commit native artifact runs on this standard-user client; see [NATIVE_READINESS.md](NATIVE_READINESS.md). Both exact-candidate workflows must succeed. Missing tools on a host remain BLOCKED/NOT RUN there, never PASS.

JWD-090 accepts offline save/list/daily-total/restart and initial measurements. JWD-015 accepts per-entry publication/cleanup/recovery. JWD-037 widens online/offline reports and resource workloads. JWD-050 runs S0-S11 and separately authorized live sandbox tests. Production artifacts exclude test/mock/WebDriver backends. Record exact commands/results/limits; mocks and browser screenshots cannot establish native acceptance. Hosted CI is not claimed by a supplied workflow.

## Diagram planning and validation

[DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) separates syntax/render/freshness checks from semantic design walkthroughs and native acceptance. JWD-093 establishes meaningful render/catalog checks; JWD-111 checks G01-G17 traceability and synthetic failure scenarios. Each real phase walkthrough JWD-090/015/020/028/037/046 reconciles relevant views against observed behavior. JWD-007 checks physical ERD versus actual migrations, JWD-112 reviews implemented Windows consistency, and JWD-049/050/051 update final installer evidence. This planning revision uses existing plan/history/link/tests only; no renderer or native result is invented.

## SSDLC verification

[SSDLC_PLAN.md](SSDLC_PLAN.md) separates planned controls from setup, per-change, release and maintenance evidence. JWD-118/119/120 must demonstrate meaningful positive/negative/tool-failure cases and visible stale/unsupported coverage. JWD-121 begins with real implemented native/local/lock/input boundaries before JWD-090; Jira transport/publication/read, note files, backups/restore and erase extend the actual corpus when those features appear. Use bounded synthetic fuzz/property input exploration of application-owned parsing/authorization; do not test cryptographic hardness or claim unavailable features tested. JWD-122 checks exact SBOM/provenance/artifact identity; JWD-125 rehearses local response/manual upgrade without publishing. JWD-047/050/051 consolidate the threat, test, finding/exception and support evidence. No security scanner or framework label proves absence of vulnerabilities.

## Security requirement decisions

[SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md) maps active MVP requirements to controls, implementing tasks and evidence. Its W01-W12 cases are synthetic policy walkthroughs recorded in [JWD-115](evidence/JWD-115.md), not runtime security tests. Later tasks supply actual positive/negative native evidence, and JWD-124 establishes owner-approved operational finding targets/cadence. Local document acceptance does not approve the proposed policy or satisfy dependent integration gates.

## Engineering guard verification

`bun run check:workflows` validates the two current YAML workflows; `bun run test:workflows` covers allowed profiles plus privilege, secrets, cache/artifact, credential persistence, interpolation, bypass and malformed/inventory failures. Existing Python discovery includes tools/test_integration.py, which tests exact candidate/repository/workflow identity, newest-result handling, prerequisite/ref conditions and approval expiry. These are engineering boundary tests, not product/native security evidence. The real integration guard also reads current GitHub settings/CI when explicitly invoked with --github; a mock success never proves remote enforcement. See [JWD-117](evidence/JWD-117.md).

## Vulnerability workflow verification

[JWD-124-walkthrough.md](evidence/JWD-124-walkthrough.md) records manual decisions through the [policy](VULNERABILITY_MANAGEMENT.md), [finding template](templates/SECURITY_FINDING.md) and [safe index](security/FINDINGS.md): dependency fix/closure, a consent-bypass blocker with rejected suppression, a Medium exception before/at review/expiry, duplicate/false-positive, overdue/unknown tool coverage and final-release holds. Fictional fixes/approvals are supplied case inputs, never executed native/scanner results or real owner risk decisions. Runtime consumers must add their own detecting, benign, tool-failure and regression evidence. The owner accepted the response/cadence/authority policy in ADR-0010 on 2026-12-24; no automatic tests merely mirror this document or claim ongoing monitoring.

## Secret detection verification

`bun run check:secrets` runs the pinned Gitleaks v8.30.1 per-change check (`HEAD`, staged, and non-gitignored working-tree changes) inside `bun run check` and hosted CI; `bun run check:secrets:baseline` runs the full-history and tracked-tree baseline. `bun run test:tools` includes [tools/test_secrets.py](../tools/test_secrets.py), exercising ephemeral synthetic positive detection with verified redaction, reviewed benign pass, scoped suppression, Git working-tree/commit detection, and visible exit-code-2 failures on malformed config, tampered binary SHA-256, or missing cache without downloads. See [SECRET_DETECTION.md](SECRET_DETECTION.md) and [JWD-118](evidence/JWD-118.md).

## Diagram authoring verification

`bun run check:diagrams` validates [catalog.json](diagrams/catalog.json) schema, requirement/task/ADR traceability, forbidden remote includes/scripts, and SVG source-hash freshness inside `bun run check` and hosted CI; `bun run diagrams:render` renders authored PlantUML/Mermaid sources locally to SVG. `bun run test:tools` includes [tools/test_diagrams.py](../tools/test_diagrams.py), testing valid catalogs alongside missing source, missing SVG, stale render, broken catalog references, forbidden remote `!include`, and invalid PlantUML/Mermaid syntax failures. See [docs/diagrams/README.md](diagrams/README.md) and [JWD-093](evidence/JWD-093.md).

## Dependency advisory verification

JWD-120 adds `bun run check:dependencies` to `bun run check` and both CI workflows; native CI also runs `bun run check:dependency-probes`. [test_dependencies.py](../tools/test_dependencies.py) exercises stale/absent/future timestamps, missing/tampered executables, invalid/partial/filtered/inconsistent reports, unsupported sources/scopes, all real Bun lock entries in the observed audit request, and exact synthetic exception review/expiry boundaries. [probe_dependencies.py](../tools/probe_dependencies.py) uses real tools on separately resolved safe, vulnerable Rust and vulnerable npm locks; fixtures install/compile/run no package code and production inputs must remain unchanged. These are engineering gate tests, not product vulnerability or behavior claims. See [DEPENDENCY_SECURITY.md](DEPENDENCY_SECURITY.md) and [JWD-120 evidence](evidence/JWD-120.md).


## Reference-style and wireframe acceptance (NFR-021)

[STYLE_GUIDE.md](STYLE_GUIDE.md) defines source commit, tokens/components and the synthetic/native window/theme/DPI comparison matrix. JWD-126 through JWD-130 verify each migrated real path; JWD-131 establishes the reviewed baseline before JWD-030. Later UI tasks extend synthetic reference/Studio fixtures, both themes and meaningful loading/empty/error/focus/selected states; JWD-037/JWD-045/JWD-050 consolidate full Windows scope.

Assert tokens, loaded fonts, component variants and adapted structure. Review content/OS differences rather than requiring identical product pixels. Keep regression checks meaningful; golden updates require review, never automatic blessing. Browser rendering supports comparison; actual exact-candidate native evidence proves keyboard/focus/resize/scaling and main/floating propagation. Mobile needs real target acceptance later. Check zero writes on Save/cancel/theme/navigation and unchanged per-entry/split approvals, connection scoping and Rust timer state.

Planning verification compares the exact pre-style tracker, all original statuses/non-TODO objects and requirements, regenerates the roadmap, checks source/config/lock/history/evidence hashes and identical skill copies. Structural PASS proves no runtime visual acceptance.
