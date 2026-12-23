# Decision ledger

Date: 2026-12-23. Owner messages in this session establish the confirmed choices. Delegated implementation defaults remain reversible until their named gate.

| ID | Topic | Decision | Status | Source / rationale / gate |
| --- | --- | --- | --- | --- |
| D-001 | Product relationship | New independent app; existing repo is behavioral reference only | Confirmed | Owner explicitly rejected reusing the application implementation |
| D-002 | Platform | Windows first, possible other platforms later | Confirmed | Owner answer: start from Windows, could migrate after |
| D-003 | Core | Rust owns all authoritative application/business logic | Confirmed | Owner requested Rust and accepted the proposed stack |
| D-004 | Desktop shell | Tauri 2; webview is presentation/input only | Confirmed | Owner accepted the proposed Rust/Tauri stack |
| D-005 | Data/network | SQLite through rusqlite; Tokio/reqwest; OS-backed credential adapter | Confirmed direction | Accepted proposed stack; exact product crate versions are reviewed when needed |
| D-006 | Starter scope | Plans, contracts, minimal diagnostics and tooling only; all tasks TODO | Confirmed | Owner invoked project-architect to prepare the initial repository |
| D-007 | Name/path | jira-worklog-desktop under the requested Projects directory | Delegated default | New isolated name; no existing directory overwritten |
| D-008 | Frontend starter | Vanilla TypeScript/Vite, no framework or browser-domain state | Delegated default | Smallest starter; revisit with an ADR only if UI complexity warrants |
| D-009 | Tool versions | Rust 1.100.1; Bun 1.4.4; exact Tauri/Vite/TypeScript versions in manifests | Verified registry/default | Official registry/release queries on 2026-12-23; native compatibility awaits JWD-001 |
| D-010 | Agent client | Codex-compatible .agents/skills task discovery, root skill byte-identical | Inferred from environment | Current client is Codex; no external planning-skill dependency in the generated repo |
| D-011 | Git | Local main baseline; one short task branch; owner controls integration | Default policy | No remote configured; hosted protection is not provisioned |
| D-012 | UI direction | Framed sheet, locally bundled IBM Plex; starter diagnostics only | Delegated default | Seed 827296153; no fake product dashboard or data |
| D-013 | Authentication | Preserve email/API-token flow for a validated tenant; verify current token-mode compatibility before live use | Assumption | Reference behavior; OAuth/scoped gateway is LATER and must not be silently accepted by a generic relay |
| D-014 | Local data scope | Namespace mutable tools and cached data by tenant/account; global display preferences explicit | Assumption | Prevent cross-account contamination; review JWD-007/JWD-044 retention UX |
| D-015 | Offline behavior | Persist local tools/timer and read snapshots; no automatic offline writes | Proposed MVP boundary | Unknown Jira mutation outcomes make silent replay unsafe; JWD-052 is gated |
| D-016 | Date behavior | IANA zones, explicit DST ambiguity/invalid-time errors | Proposed refinement | Rust must not silently normalize worklog times; review JWD-012 |
| D-017 | Timer lifecycle | Preserve reference wall-clock elapsed behavior; one Rust owner; no implicit pause on sleep | Assumption | Review measured Windows behavior at JWD-019; clock policy changes need approval |
| D-018 | Installer | NSIS first; bundling disabled in starter; no updater or signing secret | Proposed default | Review JWD-049 before enabling installers |
| D-019 | Application identity | cc.rusiru.jira-worklog-desktop is a provisional local identifier | Open before distribution | Owner confirms stable identifier/icon before OS credential names and release identity are finalized |
| D-020 | Product license | Not selected; private/non-publishable starter | Open release gate | Owner controls licensing; no license grant or fabricated copyright attribution is added |
| D-021 | CI provider | GitHub Actions definitions supplied, no remote or hosted execution | Delegated default | Matches reference-repo tooling; JWD-001 activates automatic native gates after Cargo.lock exists |
| D-022 | Rust/MSVC installation | Not performed by starter generation | Environment limitation | Rust/Cargo unavailable and MSVC workload unverified; no global installation authorized |

## ADRs and owner gates

- [ADR-0001](adr/0001-native-rust-core.md): accepted owner direction for native Rust and presentation-only Tauri.
- [ADR-0002](adr/0002-local-data-and-unknown-writes.md): proposed local storage, account scope and unknown-write recovery.
- [ADR-0003](adr/0003-windows-first-and-verification.md): proposed reproducibility/readiness and portable adapters.

JWD-005 is the stack-feasibility stop/go gate. Each phase walk-through is reviewed before dependent work. Machine-wide installs, provider accounts, public release, signing and remote Git actions require separate authorization. Routine reversible choices within a selected task do not require repeated permission.
