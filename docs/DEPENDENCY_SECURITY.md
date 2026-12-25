# Dependency advisory checks

JWD-120 implements SEC-17 / NFR-018 and NFR-007. Follow the owner-approved [vulnerability policy](VULNERABILITY_MANAGEMENT.md), [finding index](security/FINDINGS.md) and [task evidence](evidence/JWD-120.md). A successful package audit is scoped evidence, not absence of vulnerabilities or release approval.

## Commands and triggers

~~~powershell
bun run check:dependencies
python tools/check_dependencies.py --report output/dependency-report.json
bun run check:dependency-probes
~~~

`bun run check` includes the live dependency gate on every local quality run and baseline CI push/ordinary PR/manual run. Native CI repeats it and the real isolated probes before the existing locked native build/tests. Workflow guards reject removal of the baseline quality command or either native dependency command. Run the same gate on dependency/source changes and exact release candidates. No path filter, severity threshold, automatic fix or unattended maintenance schedule is added.

Exit 0 means complete supported package-advisory coverage with no unaccepted findings; exit 1 means findings HOLD the gate; exit 2 means missing/stale/unsupported/invalid tool, input, data or policy (coverage UNKNOWN). Neither 1 nor 2 passes CI. Reports are generated afresh each time and never reused to bypass a live query. A retained report older than 24 hours requires a new scan even if the locks have not changed.

## Exact tools, provenance and disclosure

[tools/dependency-scanner.json](../tools/dependency-scanner.json) pins official cargo-audit 0.23.0 at RustSec commit e3cf3703ed640854af152d019c976ae78211aa22 (Apache-2.0 OR MIT), its official Windows x64 ZIP SHA-256 and extracted binary SHA-256. [The MIT license](https://github.com/rustsec/rustsec/blob/e3cf3703ed640854af152d019c976ae78211aa22/cargo-audit/LICENSE-MIT), Apache alternative and source/CLI were reviewed on 2026-12-25. Only the named binary is copied from the bounded verified archive into ignored output; every invocation checks its digest/version. No system/global tool or product dependency is installed. Missing/corrupt cached binaries fail visibly; `--no-download` also tests unavailable tooling. Windows x64 is the verified tool platform; other hosts fail as unsupported.

Bun audit uses existing pinned Bun 1.4.4 and its real JSONC lock parser/semver matcher. No extra npm package is added. It runs in a temporary project containing copies of the actual manifest/lock and an explicit npm registry/scope configuration, with npm authentication/config environment overrides removed. The complete request body was checked against all 79 real lock records through a loopback fixture server, including scoped and optional platform packages. This test also observed Bun's gzip request encoding.

Cargo's graph stays local: download the public RustSec Git repository, then audit locally with `--no-fetch --no-yanked --json --deny warnings` against an explicit existing lockfile. No Cargo compilation, lock generation or registry-yank request occurs in the normal gate. Registry yank/availability checks remain separate from RustSec vulnerability advisories and must be reviewed when updating dependencies; they are explicitly excluded from the report's coverage.

Bun sends public npm package names/versions to the official npm advisory service. It sends no source code, root workspace name, tokens, worklogs, backups or report upload. Current reviewed public scopes are explicitly allowlisted. A new scope, non-registry source, private workspace/package source, unsupported lock format or unknown source-less Cargo package stops the gate before a query. Review provenance, disclosure and tool compatibility before extending the supported scope. No private-registry credential or OS/app user data is required.

## Coverage and freshness

| Layer | Actual scope and limits |
| --- | --- |
| Cargo | Real format-4 Cargo.lock: 379 entries initially, comprising 377 crates.io packages and two verified source-owned workspace members. All locked targets and direct/transitive/build entries are audited without target, advisory-ID or severity exclusions. Informational unmaintained/unsound/notice advisories also block pending disposition. |
| Bun | Real format-2 bun.lock: 79 entries initially, six direct and 73 transitive/optional entries. Includes frontend assets/API and Vite/TypeScript/Tauri CLI build dependencies, with all locked platform variants. Source-less workspaces other than the supported root and custom registry/Git/file sources are not silently skipped. |
| Bundled application | Tauri/Rust runtime dependencies and selected frontend JS/CSS/font output are candidates for bundled content. tauri-build, compilers and frontend build tools are build-time authority even when absent from the app. A full lock graph is a conservative superset, not proof that every entry is linked into the Windows EXE; JWD-122 binds the eventual SBOM to actual final artifacts. |
| Outside package-advisory coverage | Windows/SDK/MSVC, externally managed WebView2, Rust/Bun/Node/Python/Git and hosted runner/action internals; embedded C/C++ or opaque native code inside package/tool binaries may lack separate language-lock identities. Record versions and inspect official upstream security/update information at weekly and release review. A zero package finding count does not mark these components clean. JWD-047/049/122 own final component/license/capability/installer verification. |

Every normal run fetches a fresh shallow clone of the official RustSec default branch, records its exact commit/committer time and fetch time, and rejects a commit older than seven days or implausibly future-dated. A newly fetched but old database therefore fails. The scanner reports a nonempty advisory count and exact lock-entry count; absent, partial or filtered reports fail. cargo-audit currently returns null database commit/time fields for this checkout; the wrapper obtains those fields directly from the independently fetched Git checkout rather than treating null as fresh.

Each Bun run performs a new live official npm query; invalid JSON, network errors, nonempty error/warning output, unexpected response shape, unmatched package/range or inconsistent exit status fails. npm exposes no database snapshot timestamp in this interface: `queriedAt` establishes request recency, not an independently verified upstream publication horizon. This provider limitation stays explicit in reports. Do not claim an offline snapshot or freshness guarantee that the provider cannot supply.

## Findings, exceptions and updates

All new advisory findings hold the gate, including build-only dependencies. Allocate a real finding under JWD-124; retain original discovery/deadline times, actual locked version/graph, upstream advisory and contextual assessment. Never auto-run `audit fix`, change exact pins, dismiss a dev dependency or approve an exception automatically. Propose the smallest compatible update, regenerate locks with the real package manager, inspect the new graph/license/provenance, repeat the detecting gate and applicable negative/native checks, then obtain normal authorized integration.

[tools/dependency-exceptions.json](../tools/dependency-exceptions.json) starts empty. The gate only consumes an explicit owner-approved exact ecosystem/package/version/advisory record linked to a real safe finding file, with severity, reason, evidence, remediation, original fix due, approval time and review/expiry. Low/Medium records require review within seven days and expiry within 30 days; at either due boundary they fail. Duplicate/obsolete entries fail so a fixed dependency cannot retain a silent suppression. The general policy's Critical/High cases require their own owner-reviewed control design; this generic exception list deliberately cannot approve them. A false-positive disposition also needs the policy's affirmative evidence and owner decision, rather than a blanket ignore switch.

The accountable owner remains ru5iru. Review open/new findings, due/expired exceptions, actual native/frontend/build graphs, unsupported components, scanner releases and source freshness at least every seven calendar days during active development/supported maintenance, on a relevant advisory/change, and before release/resumption after a gap. Append actual technical review evidence and any required owner decisions to [FINDINGS.md](security/FINDINGS.md); an automated report is not independent human risk approval. Owner-authorized JWD-120 establishes the initial technical assessment; no risk exception or finding closure is inferred. A missed review or unresolved serious/unknown coverage holds the affected gate under JWD-124. These responsibilities create no scheduled automation or claim of 24/7 monitoring.

## Verification and maintenance

`tools/test_dependencies.py` tests malformed/partial/filtering/inconsistent reports, stale/absent/future timestamps, missing/tampered tools, unsupported sources/scopes, complete Bun request coverage and synthetic exact exception review/expiry boundaries. Fictional exception approvals are test inputs only and never enter the live list.

`tools/probe_dependencies.py` resolves separate temporary locks with real Cargo/Bun, never installs/compiles/runs their packages, and invokes the actual CLI gate. Reviewed serde/font inputs pass; time 0.1.43 fails for RUSTSEC-2020-0071; lodash 4.17.20 fails for real npm advisories. Production locks/manifests are hashed before/after and must remain unchanged. The probes are scanner tests, not application vulnerabilities or application behavior coverage.

Update the tool manifest, gate, tests/probes, workflow guard, relevant G17 source/SVG/catalog, this document, third-party provenance and task evidence together when tool/input coverage or policy changes. See [official cargo-audit documentation](https://github.com/rustsec/rustsec/tree/e3cf3703ed640854af152d019c976ae78211aa22/cargo-audit), [RustSec database](https://github.com/RustSec/advisory-db) and [Bun audit documentation](https://bun.sh/docs/pm/cli/audit); observed compatibility and fixture outcomes remain in the task evidence.
