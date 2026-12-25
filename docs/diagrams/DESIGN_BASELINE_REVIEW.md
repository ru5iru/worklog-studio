# Pre-Product Design Baseline Review (`DIAG-G01`–`DIAG-G17` + `JWD-116`)

Date: 2026-12-25. Task: `JWD-111`. Base: accepted `main` (`d989b27`).

**Review status: `reviewed` (pre-product design baseline).** All 17 Windows MVP diagram groups (`DIAG-G01` through `DIAG-G17`, 39 Windows MVP SVGs + 5 synthetic tooling proof SVGs = 44 total SVGs) and the `JWD-116` threat model ([THREAT_MODEL.md](../THREAT_MODEL.md)) have been semantically audited against [TASKS.json](../TASKS.json), [SECURITY_REQUIREMENTS.md](../SECURITY_REQUIREMENTS.md), [VULNERABILITY_MANAGEMENT.md](../VULNERABILITY_MANAGEMENT.md) (`ADR-0010`), and [DIAGRAM_PLAN.md](../DIAGRAM_PLAN.md).

> **Scope boundary:** This is a pre-product documentation baseline review. It is **not** native Windows build acceptance (`JWD-001`), live Jira provider acceptance, or product implementation acceptance (`JWD-058`+), and it introduces **no new product scope**. All product tasks remain unimplemented; diagrams remain `reviewed` (not `implementation-verified`) until reconciled against real code and migrations.

## 1. G01–G17 Inventory, Notation & Freshness Audit

Every rendered view in [catalog.json](catalog.json) was checked from [README.md](README.md) for notation fidelity, legends, source/SVG SHA-256 freshness (`python tools/check_diagrams.py --mode check --verify-syntax`), plain-text alternatives, proposed-vs-observed labels, and cross-group contract consistency:

| ID | Group | Owner | Views | Notation | Freshness & Legend Check | Status after `JWD-111` |
| --- | --- | --- | --- | --- | --- | --- |
| `DIAG-G01` | G01 | JWD-094 | `context.md`, `containers.md` | `mermaid-c4` | PASS (no cloud/helper boundary; native boundary explicit) | `reviewed` |
| `DIAG-G02` | G02 | JWD-095 | `use-cases.md` (4 SVGs) | `plantuml-uml` | PASS (`<<include>>`/`<<extend>>`, active FRs, `FR-036` excluded) | `reviewed` |
| `DIAG-G03` | G03 | JWD-096 | `components.md`, `packages.md` | `plantuml-uml` | PASS (React presentation-only vs Rust core/adapters) | `reviewed` |
| `DIAG-G04` | G04 | JWD-097 | `domain.md` | `plantuml-uml` | PASS (at-most-one destination, `SendClaim`, `PublicationReceipt`) | `reviewed` |
| `DIAG-G05` | G05 | JWD-098 | `conceptual-eer.md` | `plantuml-chen-eer` | PASS (`@startchen`, disjointness/completeness, RAM vs durable) | `reviewed` |
| `DIAG-G06` | G06 | JWD-099 | `logical-erd.md` | `mermaid-erd` | PASS (PK/FK/UK, generation fencing, connection isolation) | `reviewed` |
| `DIAG-G07` | G07 | JWD-100 | `physical-erd.md` | `mermaid-erd` | PASS (SQLite WAL/schema, no secret columns, RAM-only Jira cache) | `reviewed` |
| `DIAG-G08` | G08 | JWD-101 | `security-data-flows.md` | `mermaid-dfd` | PASS (trust boundaries `TB-1`–`TB-6`, redaction, CSP) | `reviewed` |
| `DIAG-G09` | G09 | JWD-102 | `publication-states.md` | `plantuml-uml` | PASS (explicit approval binding, `Needs checking`, no auto-retry) | `reviewed` |
| `DIAG-G10` | G10 | JWD-103 | `offline-sequences.md` | `plantuml-uml` | PASS (offline save/reopen, optional app lock, zero remote calls) | `reviewed` |
| `DIAG-G11` | G11 | JWD-104 | `jira-sequences.md` | `plantuml-uml` | PASS (connect, durable send claim, cleanup, guided recovery) | `reviewed` |
| `DIAG-G12` | G12 | JWD-105 | `maintenance-sequences.md` | `plantuml-uml` | PASS (edit conflict, delete/Undo, split ID preservation, bulk cancel) | `reviewed` |
| `DIAG-G13` | G13 | JWD-106 | `timer-lifecycle.md` | `plantuml-uml` | PASS (Rust timer state, floating window, sleep gap, Quit choices) | `reviewed` |
| `DIAG-G14` | G14 | JWD-107 | `reporting-sequences.md` | `plantuml-uml` | PASS (bounded paging, deduped totals, exact local-only fallback) | `reviewed` |
| `DIAG-G15` | G15 | JWD-108 | `recovery-sequences.md` | `plantuml-uml` | PASS (Daily/3 encrypted backups, restore hold, disconnect/erasure) | `reviewed` |
| `DIAG-G16` | G16 | JWD-109 | `navigation.md` | `mermaid-flow` | PASS (lock gate, `Ctrl+K`, topmost-overlay `Escape` stack) | `reviewed` |
| `DIAG-G17` | G17 | JWD-110 | `windows-deployment.md`, `delivery-flow.md` | `plantuml-uml` | PASS (Windows 11 x64 runtime, manual download, SBOM/signing gates) | `reviewed` |

Later mobile groups (`DIAG-L01`, `DIAG-L02`) remain `later`. Synthetic renderer proofs (`TOOL-01`–`TOOL-04`) remain `tooling-verified`.

## 2. Active MVP Requirement Coverage Audit

- **Active MVP functional requirements (`FR-001`–`FR-045` excluding retired `FR-036`):** All **44** active FRs are mapped in [COVERAGE_MATRIX.md](COVERAGE_MATRIX.md) and [catalog.json](catalog.json) to `DIAG-G01`–`DIAG-G17` and to their owning implementation/acceptance tasks in [TASKS.json](../TASKS.json).
- **Retired requirement (`FR-036`):** Explicitly excluded from live scope and verified absent from all `DIAG-G01`–`DIAG-G17` entries in `catalog.json`.
- **Active MVP non-functional requirements (`NFR-001`–`NFR-020`):** All **20** NFRs are mapped to `DIAG-G01`–`DIAG-G17` and verified against `TASKS.json` consumer tasks.
- **Later requirements (`LFR-001`–`LFR-009`):** Retained as deferred/later (`DIAG-L01` for `LFR-006`, `DIAG-L02` for `LFR-007`, others conditional on post-MVP owner selection).

## 3. Cross-Model Synthetic Walkthroughs

All 8 mandatory failure/edge scenarios were walked end-to-end across connected views using synthetic data (`SYNTH-101`, `https://synth-a.example.invalid`, `https://synth-b.example.invalid`):

1. **Offline reopen (`G10` → `G04`/`G07` → `G16`):** Creating local project/task and unassigned draft writes only to SQLite (`entries`, `projects`, `tasks`) with zero HTTP calls; relaunching offline restores drafts identically behind the optional app-lock gate (`FR-021`–`FR-024`, `FR-045`).
2. **Two connections isolation (`G08` → `G11` → `G04`/`G06`/`G07`):** Connection A (`synth-a`) and Connection B (`synth-b`) hold distinct `connection_id` keys, isolated Windows Credential Manager targets, and separate RAM-only Jira caches; an entry binds at most one destination (`FR-027`, `FR-029`, `TM-03`).
3. **Post-publish cleanup (`G09` → `G11` → `G07`):** On confirmed HTTP 201 with Jira `worklogId`, Rust atomically writes a minimal `PublicationReceipt` and deletes the full local draft payload in one SQLite transaction (`FR-037`).
4. **No-ID unknown outcome & local-commit failure (`G09` → `G11` → `G07`):** Durable `SendClaim` is committed before the HTTP POST. If the response times out (no `worklogId`) or local post-send commit fails, the entry transitions to `Needs checking` (never auto-retried); user initiates guided read-only identity recovery to reconcile before any retry (`FR-040`–`FR-042`, `NFR-005`, `TM-02`).
5. **Conflict compare, partial split & cancelled bulk (`G09` → `G12`):** Edit fetches fresh remote worklog and opens side-by-side conflict compare on version mismatch (`FR-030`). Split updates the original `worklogId` first and creates remaining segments sequentially; an ambiguous failure stops and surfaces explicit reconciliation (`FR-009`). Cancelling a bulk batch halts unstarted items while preserving already-confirmed results cleanly (`FR-008`).
6. **Incomplete/stale reads & local-only fallback (`G14` → `G08` → `G16`):** Bounded paged reads track completion; if offline or any page fails, Summary/CSV never silently treats partial data as complete and displays the explicit local-only labelled fallback (`FR-016`, `FR-038`, `FR-039`, `NFR-004`).
7. **Stale restored draft & failed restore (`G15` → `G08` → `G09`):** Malformed, wrong-password, or oversized backup archives fail closed before touching live SQLite (`TM-06`). Valid restores hold all provider-bound drafts in unapproved `Held` state (`approval_hash` cleared) so zero automatic sends occur after restore (`FR-033`, `TM-04`).
8. **System sleep gap & active-timer Quit failure (`G13` → `G16` → `G07`):** Rust owns monotonic + wall-clock pause accounting; on Windows suspend/resume, sleep gap is surfaced explicitly for user disposition (`FR-044`). Attempting Quit with an active timer opens the topmost confirmation dialog (`Save draft & quit` / `Discard & quit` / `Cancel`); if local draft persistence fails, Quit aborts visibly without losing timer state (`FR-020`, `FR-044`).

## 4. Threat Model (`JWD-116`) & Risk Disposition Review

Reviewed [THREAT_MODEL.md](../THREAT_MODEL.md) (`TM-01`–`TM-12`) alongside `DIAG-G08`–`DIAG-G17`, [SECURITY_REQUIREMENTS.md](../SECURITY_REQUIREMENTS.md), and [VULNERABILITY_MANAGEMENT.md](../VULNERABILITY_MANAGEMENT.md) (`ADR-0010`):

- **Boundary coverage:** All 6 trust boundaries (`TB-1`–`TB-6`) align with `DIAG-G01`, `DIAG-G08`, and `DIAG-G17`. Same-OS-user/admin access, app-lock limits, and SQLite data-at-rest limits are stated honestly without overclaiming OS kernel isolation.
- **Mitigation & verification ownership:** All 12 material threats (`TM-01`–`TM-12`) reference valid `TASKS.json` implementation and verification tasks (48 unique task IDs verified). Zero unowned material threats exist.
- **Residual-risk disposition:** No risk waivers or security approvals are invented. All 12 threats remain `planned` (design-stage) and are governed by `ADR-0010` hold rules at each downstream phase/release gate (`JWD-002`–`JWD-051`, `JWD-119`–`JWD-123`).

## 5. Contradiction & Open-Decision Ledger

| Item | Area | Resolution / Status |
| --- | --- | --- |
| `CL-01` | `COVERAGE_MATRIX.md` still labelled `DIAG-G01`–`DIAG-G17` as `planned` while `catalog.json` had advanced them to `proposed`. | **Resolved in `JWD-111`:** Updated `COVERAGE_MATRIX.md`, `catalog.json`, and `README.md` together to `reviewed`. |
| `CL-02` | `G01`–`G17` cross-group naming (`Needs checking`, `SendClaim`, `PublicationReceipt`, `Held` post-restore drafts, `Daily/3` backup default, topmost-overlay `Escape` stack). | **Verified consistent** across `G04`, `G06`, `G07`, `G09`, `G11`, `G12`, `G15`, `G16`, and `THREAT_MODEL.md`. |
| `CL-03` | `FR-036` retired requirement exclusion. | **Verified excluded** from `catalog.json` and live diagrams; explicitly noted as retired in `COVERAGE_MATRIX.md`. |
| `OD-01` | Native Windows toolchain & `Cargo.lock` readiness (`JWD-001`). | **Open (outside diagram scope):** Requires verified `rustup` and MSVC C++ Build Tools; blocks product code (`JWD-002`+), not diagram review. |
| `OD-02` | Standalone desktop Jira API-token applicability (`JWD-073`). | **Open (public-release gate):** Tracked separately in `JWD-073`; does not block Phase 0 baseline review. |
| `OD-03` | Public vulnerability disclosure contact & support commitments (`JWD-123`). | **Open (release-readiness gate):** Requires owner-supplied reporting contact and support commitments. |

## 6. Gate Outcome

- **Pre-product design baseline (`JWD-111`):** Ready for owner acceptance before `JWD-058` product modeling.
- **Unchanged external gates:** Native readiness (`JWD-001`) remains required before product implementation; live Jira and installed-Windows acceptance remain future implementation/release gates.
