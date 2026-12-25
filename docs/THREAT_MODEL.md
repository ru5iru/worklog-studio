# Threat Model and Abuse Cases

Date: 2026-12-25. Task: JWD-116. Accepted base: `main` at `8f9191c` (including JWD-115 security requirements and G01–G17 proposed design views). Inputs: [SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md), [G08 Security DFDs](diagrams/security-data-flows.md), [G09 State Machines](diagrams/publication-states.md), [G10–G15](diagrams/README.md), [G17 Deployment/Delivery](diagrams/windows-deployment.md), and [VULNERABILITY_MANAGEMENT.md](VULNERABILITY_MANAGEMENT.md) (ADR-0010).

*Status: proposed pre-implementation threat model for JWD-111 baseline review. No product feature, native runtime check, cryptographic primitive design, cryptanalysis, or live provider attack is claimed here.*

## Scope, attackers, and explicit trust-boundary limits

Worklog Studio is a personal Windows 11 x64 desktop application (portable Rust core + Tauri 2 + planned React/TS webviews) with device-local SQLite storage, OS-backed credentials, direct optional Jira HTTPS, encrypted backups, and manual downloads.

**Considered threat actors and abuse sources:**
1. **Malicious or compromised remote Jira content / MITM / redirect:** Untrusted issue summaries, worklog text, pagination cursors, HTTP redirects, oversized responses, or external concurrent edits.
2. **Compromised or buggy renderer (WebView2):** Malicious markup or script attempting arbitrary IPC, credential readback, silent publication, or filesystem traversal.
3. **Untrusted local files:** Crafted, corrupted, truncated, path-traversal, or newer-schema backup/note files opened by the user; CSV formula injection when exports open in spreadsheets.
4. **Accidental / concurrency / crash faults:** Duplicate launches, competing callers, timeout/drop/crash/cancel after send, stale approvals, late background workers after lock/disconnect/erase, or old backups predating publication.
5. **Supply-chain / repository / delivery tampering:** Compromised CI actions, leaked secrets, vulnerable locked dependencies, or unsigned/tampered installer binaries.

**Explicit desktop boundary limits (residual assumptions):**
- **Same-OS-user malware and local OS administrators** are outside what an optional app lock or desktop process can defeat. Optional app lock is UI/application access control, **not** live-database encryption.
- **Logical deletion** in SQLite (`FR-037`, `FR-035`) is not forensic removal from WAL/free pages, SSD wear-leveling blocks, or OS snapshots.
- **Private repository admin bypass:** Per [ADR-0009](adr/0009-free-integration-gate.md), the free integration gate is owner-run rather than server-enforced branch protection (review due `2027-01-17`, expiry `2027-01-24`).
- **Established cryptography only:** Backups integrate an established authenticated encryption library via its supported APIs (`JWD-069`); primitive design and cryptanalysis are out of scope.

## Prioritized threat and abuse-case register

| ID | Threat / Abuse Case & Surface | Assets / Impact | Planned Mitigations & Controls | Implementation & Test Owners | Status & Residual Risk |
| --- | --- | --- | --- | --- | --- |
| **TM-01** | **Renderer compromise / XSS via untrusted Jira text** attempting unauthorized IPC, SQL, HTTP, or credential access (`G08` `P1`→`P2`) | `A1`, `A2`, `A3` (Critical/High) | Bundled executable assets, restrictive CSP, context-safe text rendering, narrow window-scoped Tauri capabilities, zero generic HTTP/SQL/FS/shell IPC (`SEC-01`). | `JWD-002`, `JWD-006`, `JWD-059`, `JWD-087`, `JWD-119`, `JWD-121`, `JWD-047` | Planned; starter has CSP + `bootstrap_info` only. Native capability/XSS negative tests required before release. |
| **TM-02** | **Unauthorized or duplicate Jira publication** via stale approval, blanket bulk confirmation, unapproved split part, or competing send (`G09`, `G11`, `G12`) | `A3` (High) | Rust validates exact `ConfirmationBinding` (revision/target/connection/attempt); both split parts approved before Step 1; OS single-instance mutex + SQLite partial unique active-claim index (`SEC-06`, `SEC-07`). | `JWD-089`, `JWD-007`, `JWD-013`, `JWD-065`, `JWD-024`, `JWD-026` | Planned; external APIs without conditional writes still allow remote races (`G12`). |
| **TM-03** | **Cross-connection authority confusion or colliding remote IDs** sending Connection-A work with Connection-B credentials (`G08`, `G11`) | `A1`, `A3`, `A4` (High) | Explicit `connection_id` + `generation` scoping everywhere; unique `(provider, resource, verified_user)` binding; zero ambient global Jira account (`SEC-02`). | `JWD-009`, `JWD-064`, `JWD-015`, `JWD-121` | Planned; verified by cross-connection negative tests. |
| **TM-04** | **Credential leakage** via HTTP redirect, UI readback, logs/diagnostics, repository commits, or backups (`G08`, `G11`, `G15`) | `A1`, `A6` (Critical) | Verify identity before OS Credential Manager write; reject HTTP redirects; clear UI token on submit; zero tokens in SQL/logs/backups; automated Gitleaks secret scanning (`SEC-03`, `SEC-04`, `SEC-17`). | `JWD-118` (active), `JWD-003`, `JWD-008`, `JWD-069`, `JWD-047` | Repo secret scanning active (`JWD-118`); native OS credential/redaction tests pending `JWD-003`/`JWD-008`. |
| **TM-05** | **Uncertain post-send outcome (`Needs checking`) mishandled** into silent resend, fuzzy auto-match, or lost recovery ID on local commit failure (`G09`, `G11`) | `A2`, `A3` (High) | Crash/timeout/drop/cancel after send enters `Unknown` (`Needs checking`); zero automatic mutation retry; guided recovery uses supported ID/marker only; local commit failure preserves known remote ID (`SEC-08`). | `JWD-013`, `JWD-091`, `JWD-092`, `JWD-015` | Planned; no distributed exactly-once claim exists across backups/devices. |
| **TM-06** | **Stale background worker repopulating cleared RAM** after lock, disconnect, or local erase (`G08`, `G14`, `G15`) | `A4` (Medium/High) | Monotonic `connections.generation` checked before any RAM write; lock/disconnect/erase bump generation and purge Session RAM (`SEC-11`, `SEC-15`). | `JWD-066`, `JWD-044`, `JWD-061` | Planned; verified by late-worker race tests. |
| **TM-07** | **Malformed/tampered backup restore or stale restored draft auto-sending** (`G08`, `G15`) | `A2`, `A3`, `A5` (High) | Authenticated encryption library; validate schema/bounds/relations/paths before transactional replacement; rollback on failure; hold restored provider drafts in `RestoredHeld`; never override `Never` (`SEC-13`, `SEC-14`). | `JWD-069`–`JWD-072`, `JWD-048`, `JWD-121` | Planned; earlier encrypted snapshots may retain former unpublished drafts until rotation. |
| **TM-08** | **Passive Jira history leaking into SQLite/backups or CSV formula execution** (`G08`, `G14`) | `A4`, `A5` (Medium) | Session-RAM-only passive history; logical backup selection excludes `A4` and raw WAL/free pages; CSV neutralizes formula-leading cells (`=`, `+`, `-`, `@`) (`SEC-11`, `SEC-12`, `SEC-13`). | `JWD-030`, `JWD-036`, `JWD-069`, `JWD-070` | Planned; user-directed CSV intentionally persists selected content when chosen. |
| **TM-09** | **Arbitrary filesystem path authority** via renderer-supplied paths for notes, CSV, or backups (`G08`, `G16`) | `A2`, `A5` (High) | Purpose-bound OS native file picker handles only; reject arbitrary renderer path strings and traversal (`SEC-01`, `SEC-12`). | `JWD-036`, `JWD-038`, `JWD-069`, `JWD-121` | Planned; verified by out-of-scope path negative tests. |
| **TM-10** | **Resource exhaustion or infinite pagination** from hostile/buggy Jira responses (`G14`) | `A7` (Medium) | Bounded payloads, cursor validation (reject missing/repeated cursors), 1 month at a time, provisional max 4 concurrent reads, max 3 read retries, cancellation support (`SEC-04`, `SEC-18`). | `JWD-008`, `JWD-066`, `JWD-121`, `JWD-037` | Planned; final budgets require measured native workloads (`JWD-090`/`JWD-037`). |
| **TM-11** | **CI/supply-chain/dependency/installer tampering** (`G17`) | `A6` (Critical) | Immutable SHA-pinned read-only CI (`JWD-117`), pinned Gitleaks (`JWD-118`), locked `bun.lock`/`Cargo.lock` (`JWD-001`), SAST (`JWD-119`), dep audit (`JWD-120`), SBOM/provenance bound to final installer bytes (`JWD-122`), owner signing gate (`JWD-049`/`JWD-051`). | `JWD-117`/`JWD-118` (active); `JWD-001`, `JWD-119`, `JWD-120`, `JWD-122`, `JWD-049`, `JWD-051` | CI/secret controls active; native lockfile, dep audit, signing, and SBOM remain open pre-release gates. |
| **TM-12** | **Same-OS-user malware, local admin, or private-repo admin bypass** (`G08`, `G17`) | `A1`–`A6` (Residual) | OS user isolation, optional app lock for casual local access, owner MFA/recovery hygiene, and `ADR-0009` free integration gate (`reviewOn: 2027-01-17`, `expiresOn: 2027-01-24`). | Owner (`ru5iru`) | **Accepted residual boundary**; never claimed eliminated by app lock or local scripts. |

## Synthetic abuse-case walkthroughs and unresolved-risk disposition

1. **Abuse Case A (Stale approval + competing send across `G09`/`G11`):** Attacker/bug edits entry duration after confirmation and submits two concurrent publish calls → `worklog-core` rejects the stale `entry_revision`, and SQLite's partial unique active-claim index blocks the competing caller before any HTTPS request leaves `P4`.
2. **Abuse Case B (Malicious Jira 302 redirect + XSS payload across `G08`/`G11`):** Hostile Jira response returns a `302` redirect to steal `A1` Authorization header, or injects `<script>` in issue summary → `P4` rejects redirects before sending credentials; `P1` renders summary strictly as text under restrictive CSP with zero credential readback.
3. **Abuse Case C (Tampered backup + old-draft replay across `G08`/`G15`):** Modified backup file or old snapshot containing a previously published draft is restored → `P5` rejects invalid auth tag without altering `D2`; a valid older snapshot marks provider-bound drafts `RestoredHeld` with zero automatic sends.
4. **Unresolved Material Risk Disposition (per `ADR-0010` / `VULNERABILITY_MANAGEMENT.md`):** Until `JWD-001`, `JWD-120`, `JWD-121`, `JWD-047`, `JWD-049`, and `JWD-122` supply actual native lockfile, dependency-audit, abuse-corpus, and signed-installer evidence, release readiness for **TM-01 through TM-11** stays explicitly **HOLD / NOT VERIFIED** — never silently marked PASS by this design document.

## Triggers to revisit this threat model

Revisit and update `docs/THREAT_MODEL.md` (and affected `G08`/`G09`/`G17` diagrams) whenever any of the following occur:
- Adding or changing a Tauri window, capability, IPC command, or filesystem/network permission.
- Adding a new provider adapter, OAuth/authentication mode (`JWD-052`/`JWD-073`), or automation/queue scope (`JWD-053`).
- Selecting or changing the backup encryption library, key adapter, or restore schema (`JWD-069`–`JWD-072`).
- Expanding to macOS/Linux (`JWD-055`) or Android/iOS (`JWD-113`/`JWD-114`).
- Changing CI workflow authority, signing/distribution policy (`JWD-049`), or opening a confirmed High/Critical finding (`VULNERABILITY_MANAGEMENT.md`).
