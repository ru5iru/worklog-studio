# Third-party components and feasibility sources

Accessed on 2026-12-23. Official documentation/registry facts are researched, not runtime compatibility evidence. JWD-001/JWD-047 own lockfile resolution, native compatibility, transitive inventory, audit findings and license review. Product license is owner-pending; all packages are private/non-publishable meanwhile.

## Direct starter dependencies

| Dependency | Pin | Purpose | License status |
| --- | --- | --- | --- |
| Rust toolchain | 1.100.1 | Native compiler/rustfmt/clippy | Official stable channel metadata queried; install not performed |
| tauri | 2.13.1 | Native shell/IPC | Registry version verified; full locked dependency/license review pending |
| tauri-build | 2.8.1 | Native metadata and command permission generation | Registry/API verified; native build pending |
| serde | 1.0.230 | Safe bootstrap DTO serialization | Registry verified; full transitive review pending |
| keyring | 3.6.3 | Windows Credential Manager native adapter (`windows-native`, `JWD-003`) | `MIT OR Apache-2.0` (`open-source-cooperative/keyring-rs`); audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories) |
| cocoon | 0.6.0 | Established encrypted backup container format (`JWD-069`, `ADR-0012`) | `MIT` (`fadeevab/cocoon`); audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories; `age 0.13.0` rejected due to transitive `basic-toml` `RUSTSEC-2026-0374`) |
| jiff | 1.1.1 | Bundled IANA timezone database and explicit DST disambiguation (`JWD-012`) | `Unlicense OR MIT` (`BurntSushi/jiff`, `tzdb-bundle-always`); audited in `Cargo.lock` via `JWD-120` (6 crates added, 0 RustSec advisories) |
| single-instance | 0.3.3 | Windows OS named mutex for single-instance startup ownership (`JWD-089`) | `MIT`; audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories; `tauri-plugin-single-instance 2.5.5` rejected due to transitive `zbus`/`zvariant` advisories `RUSTSEC-2026-0370`/`0371`/`0372`) |
| interprocess | 2.4.11 | Local Windows Named Pipe focus routing for duplicate launches (`JWD-089`, zero HTTP relay) | `0BSD OR Apache-2.0`; audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories) |
| rusqlite | 0.44.0 | Bundled SQLite storage engine and transactional schema migrations (`JWD-007`, `bundled` feature) | `MIT` (bundled SQLite public domain); audited in `Cargo.lock` via `JWD-120` (8 crates added, 0 RustSec advisories) |
| windows | 0.101.0 | Official Microsoft WinRT `UserConsentVerifier` bindings for optional Windows app lock (`JWD-061`, `Security_Credentials_UI`, `Foundation`) | `MIT OR Apache-2.0`; audited in `Cargo.lock` via `JWD-120` (9 crates added, 0 RustSec advisories) |
| reqwest | 0.13.5 | Bounded native Jira HTTPS transport (`JWD-008`, `blocking`, `json`, `native-tls` via Windows SChannel; redirects disabled) | `MIT OR Apache-2.0`; audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories) |
| serde_json | 1.0.157 | Strict Jira REST JSON parsing (`JWD-008`–`JWD-011`) | `MIT OR Apache-2.0`; audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories) |
| base64 | 0.23.1 | Basic-auth header encoding for Jira API-token verification (`JWD-008`/`JWD-009`) | `MIT OR Apache-2.0`; audited in `Cargo.lock` via `JWD-120` (0 RustSec advisories) |
| @tauri-apps/api | 2.13.0 | Narrow webview IPC | Exact installed version recorded in bun.lock |
| @tauri-apps/cli | 2.13.1 | Desktop developer CLI | Exact installed version recorded in bun.lock |
| Vite | 8.4.5 | Local frontend development/build only | Exact installed version recorded in bun.lock |
| TypeScript | 7.1.2 | Strict presentation code checks | Exact installed version recorded in bun.lock |
| react / react-dom | 19.3.1 | Product presentation UI library (`JWD-087`) | `MIT`; exact installed versions recorded in `bun.lock` and audited via `JWD-120` (0 advisories) |
| @types/react / @types/react-dom | 19.3.4 / 19.3.0 | Strict TypeScript definitions for React (`JWD-087`, dev only) | `MIT` (DefinitelyTyped `@types` scope approved in `tools/dependency-scanner.json`); audited via `JWD-120` |
| @vitejs/plugin-react | 6.4.0 | Vite 8 React transform plugin (`JWD-087`, dev/build only) | `MIT` (`@vitejs` scope approved in `tools/dependency-scanner.json`); audited via `JWD-120` |
| @fontsource/ibm-plex-sans | 5.3.1 | Bundled Latin font, no CDN | Registry reports OFL-1.1; package license files must accompany distributed font assets |
| @fontsource/ibm-plex-mono | 5.3.2 | Bundled IDs/keys font, no CDN | Registry reports OFL-1.1; package license files must accompany distributed font assets |

Python stdlib repository checker/tests are adapted from the explicitly invoked MIT-licensed project-architect skill; provenance is retained in tools/NOTICE.md. No Python runtime ships in the desktop app. The generated product's own license remains unselected.

## Dependency selection policy

Existing native packages are recorded in the actual dependency table and lockfiles. Add any further adapter/helper only in the task that needs it, with reviewed compatibility and licensing. A latest upstream version is not a promise of compatibility with the locked graph; do not add unused crates merely to match a diagram.

## Sources and decisions

| Official source | Fact used / limit |
| --- | --- |
| [Tauri process model](https://v2.tauri.app/concept/process-model/) | Rust core and webview are separate; business state can stay in the core |
| [Calling Rust](https://v2.tauri.app/develop/calling-rust/) | Commands/events connect presentation to native use cases |
| [Capabilities](https://v2.tauri.app/security/capabilities/) | Native access is scoped by capability/window; actual enforcement needs native tests |
| [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) | Windows needs Rust/MSVC tooling and WebView2; folder existence is insufficient evidence |
| [Windows installer](https://v2.tauri.app/distribute/windows-installer/) | Windows installer packaging is separate from a development executable |
| [Tauri WebDriver guidance](https://v2.tauri.app/develop/tests/webdriver/) | Native automation differs from renderer-only tests; exact integration is selected in the risk gate |
| [tauri-build AppManifest](https://docs.rs/tauri-build/latest/tauri_build/struct.AppManifest.html) | Command allow/deny permissions can be autogenerated |
| [Tokio](https://tokio.rs/) and [reqwest](https://docs.rs/reqwest/latest/reqwest/) | Candidate native async/HTTP adapters; no Jira behavior is implemented by choosing a library |
| [rusqlite](https://docs.rs/rusqlite/latest/rusqlite/) | Candidate native SQLite adapter; migrations/recovery remain application responsibilities |
| [Windows credentials API](https://learn.microsoft.com/en-us/windows/win32/api/wincred/nf-wincred-credwritew) | Native user credential store boundary; Rust binding choice and synthetic round-trip still gated |
| [Atlassian basic authentication](https://developer.atlassian.com/cloud/jira/platform/basic-auth-for-rest-apis/) | Reference email/API-token model; target token mode and distribution need compatibility review |
| [Jira issue worklogs](https://developer.atlassian.com/cloud/jira/platform/rest/v3/api-group-issue-worklogs/) | Worklog REST contract and permissions; live tenant behavior not verified |
| [Iced](https://iced.rs/) | Simpler no-webview Rust alternative considered; owner selected Tauri |

Exact npm versions were queried from registry.npmjs.org, native versions from crates.io/api/v1/crates and Rust from the official static.rust-lang.org stable channel manifest. No dependency vulnerability scan, legal approval, native ABI compatibility or hosted CI PASS is inferred from those registry queries.

## Included notices

Full font licenses are bundled in `frontend/public/notices/` and copied into frontend builds. The copied checker's MIT license is included in `tools/licenses/project-architect-MIT.txt`. Installed npm metadata reports Tauri API/CLI as Apache-2.0 OR MIT, Vite as MIT and TypeScript as Apache-2.0; transitive/native license review remains JWD-047.


## Requirements-revision research

See [RESEARCH_NOTES.md](RESEARCH_NOTES.md) for dated primary-source mobile, authentication, Windows verification and backup-format observations. No product network/encryption/mobile crates were added or resolved in this planning revision. Exact existing dependency pins stay unchanged; the text Bun lock's workspace name follows the approved rename. Public API-token support is a release feasibility question, not established by a successful mock request.

## Historical critique revision (2026-12-23): then selected, not installed

The following two paragraphs record that planning snapshot, before JWD-087/JWD-089 implementation. They do not describe current packages; use the actual dependency table/lockfiles and CURRENT_STATE.md.

React + TypeScript/Vite is the owner-selected product frontend (JWD-087). The actual diagnostic remains vanilla and package.json/bun.lock are unchanged. Resolve reviewed exact React/renderer/build-plugin versions, license inventory and compatible type definitions only during JWD-087; no latest-version or benchmark promise is made here.

Single-instance startup JWD-089 may use the reviewed official Tauri mechanism or an equivalent narrow OS adapter. Its exact dependency/capabilities and licensing are selected/tested in that task, not silently added by planning. Likewise no networking, SQLite or encryption crate was installed/resolved during this revision.

JWD-073 is now a standalone desktop release applicability check rather than an assumption that Marketplace policy applies or an upstream native-development gate. See current RESEARCH_NOTES.md and RELEASE.md; earlier source observations are not vendor approval.

## Historical pre-JWD-093 tooling plan

The next paragraph records the original plan. JWD-093 has since established the pinned toolchain documented below and in diagrams/README.md.

JWD-093 will verify exact official free PlantUML/Mermaid rendering distributions, licenses, local commands and any supporting runtime/layout requirements before adoption. These are documentation tools only; this revision installs none and changes no manifests/lockfiles. Sources and version compatibility are recorded in [DIAGRAM_PLAN.md](DIAGRAM_PLAN.md). No paid renderer or hosted upload is required.

## Planned SSDLC tools and component evidence

JWD-118/119/120 select and verify maintained free secret/source/dependency tooling, exact versions, advisory data, compatible native/frontend/build coverage and allowed data sharing. JWD-122 selects/validates release SBOM/provenance generation from actual built/bundled components and notes OS/runtime exclusions. No scanner, dependency, workflow, signing mechanism or reporting channel is installed/configured by this planning update. See [SSDLC_PLAN.md](SSDLC_PLAN.md); tools do not guarantee a vulnerability-free result or formal certification.

## JWD-117 CI action inventory

The six free MIT-licensed CI actions are recorded at exact official commits with source/license URLs and metadata hashes in [tools/ci-actions.json](../tools/ci-actions.json). They are engineering executors, not bundled app dependencies. Metadata/license inspection and pinned source are provenance evidence, not a complete audit of their downloaded runtimes or transitive dependencies. Bun 1.4.4 already supplies the YAML parser; this task adds no package/global tool and does not change bun.lock or product dependencies. See [engineering security](ENGINEERING_SECURITY.md) for reviewed versions, caching/token restrictions and actual compatibility evidence.

## JWD-118 secret detection tool

Gitleaks `v8.30.1` (MIT license, tag commit `83d9cd684c87d95d656c1458ef04895a7f1cbd8e`, published `2026-03-21T02:17:58Z`) is pinned by official archive and executable SHA-256 in [tools/secret-scanner.json](../tools/secret-scanner.json) and invoked locally and in CI via [tools/check_secrets.py](../tools/check_secrets.py). It runs offline against local files and Git objects with zero data sharing, is cached outside Git, is not bundled into the desktop application, and does not change `bun.lock` or product dependencies. See [SECRET_DETECTION.md](SECRET_DETECTION.md).

## JWD-093 local diagram rendering tools

PlantUML MIT `1.2026.10` (MIT license, tag `v1.2026.10`, commit `a00eddaf700c0681a642ddd11c4f95e0ade8cdc9`, pure-Java Smetana layout) and Mermaid `13.0.0` (MIT license, official npm tarball `mermaid-13.0.0.tgz` / `dist/mermaid.min.js`, rendered locally via system Edge/Chrome headless with `securityLevel: 'strict'`) are pinned by SHA-256 in [tools/diagram-renderers.json](../tools/diagram-renderers.json) and invoked via [tools/check_diagrams.py](../tools/check_diagrams.py). Both are cached outside Git, run locally with zero data sharing/uploads, are not bundled into the desktop application, and do not modify `bun.lock` or product dependencies. See [docs/diagrams/README.md](diagrams/README.md).

## JWD-001 native setup additions

Rust 1.100.1 is installed on the editing client; Cargo generated the 379-package workspace lock. Native compilation/runtime results are separately recorded in [JWD-001](evidence/JWD-001.md); full advisory/license inventory remains JWD-120/JWD-047. The official MIT-licensed actions/upload-artifact v7.0.2 action (commit cf430e030ddbb5b0abf93d22962f4752f3646cd9, Node 24) was reviewed at its exact source/license/metadata on 2026-12-25 and added to the action inventory. Its metadata SHA-256 is c5979822866a72362e609844b6ebe77d4b7e759af68cc1c2c425dcf51481fab4. It transfers only the bounded one-day private development artifact under ADR-0011, with no release/signing consumer or product dependency addition.

The JWD-001 native walkthrough temporarily uses official Apache-2.0 @playwright/cli 0.1.27 and its exact upstream playwright/playwright-core 1.67.0-alpha-2026-12-17 tool dependencies (official npm metadata/Microsoft repository reviewed 2026-12-25). npm verifies the registry integrity during ephemeral npx resolution. This attaches only to the spawned native WebView2, installs no browser/global tool and changes no product dependency/lock. See NATIVE_READINESS.md and actual task evidence.

## JWD-120 dependency advisory tooling

Official cargo-audit 0.23.0 (released 2026-11-10; RustSec source commit e3cf3703ed640854af152d019c976ae78211aa22) is Apache-2.0 OR MIT. Source, CLI and both license texts were inspected at that commit on 2026-12-25. The Windows x64 ZIP is pinned to aafeb61206730029601a72e669a12231f8674427e6248d02f6cb382cb36d56b4 and cargo-audit.exe to da6176c4ff085a66c3c56053d373b9599f72dabad90fc8e318f0f054929cbb5a in [dependency-scanner.json](../tools/dependency-scanner.json). The verified tool runs from ignored output without a system/global installation or product dependency. Existing Bun 1.4.4 supplies lock parsing, semver and npm audit; no new npm/Cargo dependency or production lock change is required.

RustSec advisory-db defaults to CC0-1.0, with individually labelled imported CC-BY-4.0 advisories; database files are fetched temporarily, not redistributed here. npm advisory data stays within the scoped live check. Reports retain source/commit/timestamps and safe IDs/links, with unsupported OS/runtime/embedded-code coverage explicit. [DEPENDENCY_SECURITY.md](DEPENDENCY_SECURITY.md) records metadata sharing, policy, compatible real probes and ongoing review; a source pin is not a full audit of the scanner's own compiled internals.


## JWD-126 & JWD-127 reference visual assets (2026-12-28)

[STYLE_GUIDE.md](STYLE_GUIDE.md) selects existing `@fontsource/ibm-plex-sans@5.3.1` (OFL-1.1), `@fontsource/jetbrains-mono@6.0.1` (OFL-1.1, zero runtime dependencies, exact-pinned in `package.json` and `bun.lock`, notice bundled at `frontend/public/notices/jetbrains-mono-LICENSE.txt`), and `lucide-react@1.96.0` (ISC license, zero runtime dependencies, exact-pinned in `package.json` and `bun.lock`, notice bundled at `frontend/public/notices/lucide-react-LICENSE.txt`). Unused `@fontsource/ibm-plex-mono` and its notice were removed after migrating all monospace declarations to JetBrains Mono. No remote font stylesheet or icon CDN transport is used. Final branding remains JWD-049.


## JWD-036 & JWD-039 native file dialog crate (2026-12-29)

`rfd` `0.18.0` (MIT license, exact-pinned in `src-tauri/Cargo.toml` and `Cargo.lock`) provides safe Rust bindings to native OS file Open/Save dialogs (`IFileOpenDialog` / `IFileSaveDialog` on Windows) without `unsafe` code in the workspace or OS subprocess invocation. Verified with `bun run check:dependencies` (`0` RustSec advisories).
