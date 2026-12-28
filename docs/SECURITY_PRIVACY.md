# Security and privacy

Purpose: retain security/privacy invariants while distinguishing implemented controls from remaining release scope. Update when: boundaries or actual task evidence change. Reference-style migration must preserve these controls; visual state is never an authorization decision.

## Assets and trust boundaries

Protect local unpublished work/projects/tasks, active pending/conflict/Needs checking payloads, minimal receipts/associations, user tools, timer state, provider credentials and backup keys/passwords. Fetched Jira history is sensitive transient data. Boundaries are React -> typed native IPC -> trusted use cases -> OS/SQLite/provider/file adapters, plus main/floating/tray and installed packages.

No hosted app account/cloud store, telemetry upload, cloud sync or hosted authentication helper is planned. Network activity consists of selected direct provider reads and explicitly confirmed writes.

## Required controls

- Keep authoritative rules/secrets native, assets bundled, CSP restrictive and navigation denied. Render provider text safely. No generic network/SQL/filesystem/shell IPC.
- Validate unlocked profile, trusted connection ownership, revision/attempt and bounded DTOs in Rust. Window capabilities are narrow; a second launch focuses the existing locked app without unlocking.
- Store verified connection tokens in OS-backed storage. No token/password/header/raw response bodies in logs, backups, safe errors or frontend state after submission. App lock is access control, not live-database encryption or protection against all same-user software.
- Enforce one process before storage/publishers and an atomic durable claim per entry/revision. Every entry/retry needs its own final confirmation, including bulk entries and both affected split entries before send. Confirmations bind immutable changes/account/target and are invalidated by edits.
- Use reviewed HTTPS hosts/paths/auth modes, reject redirects and bound requests/bodies/pages/memory/concurrency. Retry reads only within budget. A generic HTTP retry layer must never resend a mutation.
- Retain possibly applied unconfirmed operations as Needs checking after timeout/drop/crash/cancellation. Preserve necessary recovery payloads and IDs; no automatic replay, guessed identity matching or compensating split deletion.
- Confirmed publication atomically stores minimal receipt/associations and removes full completed worklog/pending/base/conflict/operation bodies. Do not relocate published content into another table or success log.
- Passive Jira history/report/reconciliation reads stay in bounded session memory, with no persistent historical worklog, snapshot or month cache. Explicitly staged active changes are the documented durable exception. User-directed CSV can intentionally persist selected fetched content.
- Parameterize SQL, version migrations, restrict native file handles, validate restore bounds/schema/paths and prevent CSV formula injection. Restored provider-bound work is held for reconciliation and never auto-published.
- Use established authenticated backup libraries/formats and OS-held or transient user-password keys, never custom primitives. Never is not silently overridden; manual recovery approval or safe cancellation precedes risky replacement.

## Lifecycle and privacy limits

Lock/disconnect/erase/quit clear the applicable transient history and reject late-generation results/events. An already-sent operation still needs durable outcome recovery; hiding UI content cannot erase uncertainty. Disconnect removes only its token and retains labelled local work/receipts; another verified identity cannot inherit old references.

Erasure states effects on owned automatic snapshots/keys, reports partial failures and leaves provider records and manual exports untouched. Logical cleanup does not promise physical removal from SQLite free/WAL pages, SSDs or OS backups. Earlier encrypted snapshots may retain former draft content until retention rotates them; user exports remain user controlled.

Backups default Daily with latest three successful automatic copies, configurable frequency/count including Never. Manual encrypted export remains available. Last-good copies survive failed output/key access; manual files are never silently pruned. Set bounded local diagnostic retention at release without storing worklog/remote response payloads.

## Verification and release applicability

JWD-002/003/061 cover native IPC, secrets and lock; JWD-087 React; JWD-089 process ownership; JWD-013 per-entry claim/cleanup; JWD-091/092 unknown identity recovery; JWD-030 transient ranges; JWD-069 through JWD-072 backup correctness; JWD-044 invalidation; JWD-047 production capability/dependency review. These tasks now have mixed completed/pending states: consult TASKS.json and CURRENT_STATE.md. This scope overview does not override their actual records or establish new security acceptance.

The standalone tool has no planned Marketplace listing. Broader REST token-guidance applicability is assessed in [AUTH_APPLICABILITY.md](AUTH_APPLICABILITY.md) (`JWD-073`) as a public-release check, not a native/offline development prerequisite or established vendor approval/prohibition. No silent OAuth/hosted-helper addition. Live runtime tests need an owner-authorized disposable sandbox; no credentials, vendor contact, signing or publication are performed by this planning revision.

## Diagram review inputs

[DIAGRAM_PLAN.md](DIAGRAM_PLAN.md) G08/JWD-101 models trust/data flows before credential and lock implementation; G09/G11/G15 cover publication/restore uncertainty and cleanup. JWD-047 compares implemented permissions, actual interfaces and data boundaries with those views; JWD-112 performs pre-candidate cross-view reconciliation. Only local rendering with synthetic data is planned; no public diagram upload or cryptographic primitive design is required.

## Secure development lifecycle

[SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md) provides the JWD-115 control/evidence matrix and proposed acceptance rules, with [local candidate evidence](evidence/JWD-115.md). [SSDLC_PLAN.md](SSDLC_PLAN.md) defines JWD-116 threat assessment and JWD-117 through JWD-121 early engineering/check/test gates. JWD-124 tracks contextual severity, root cause, verification and expiring risk decisions. JWD-123 defines owner-approved disclosure/support policy, JWD-122 artifact-specific SBOM/provenance, and JWD-125 a synthetic incident/manual-patch rehearsal. Completed control/runtime/support tasks have their own evidence; remaining release/runtime scope is still task-owned. A requirements document alone does not establish implementation, a live reporting channel or current security assurance. Consult TASKS.json for actual task state. Existing JWD-047/049/050/051 remain real security/installer/release evidence gates. Full policy, tool compatibility and owner decisions are task outputs; no cryptographic primitive design/analysis, paid service, app telemetry, live incident action or auto-updater is implied.

JWD-117 provides [engineering-security controls](ENGINEERING_SECURITY.md): pinned read-only workflows, policy/negative tests and exact-commit integration evidence. The original private free-alternative approval dated 2026-12-24 is historical. Consult PUBLIC_REPOSITORY_TRANSITION.md, GIT_WORKFLOW.md and the live integration-policy scope before relying on any executable path; no hosted setting/protection was reverified by this style-plan update. Retain original review/expiry dates and owner approval requirements; administrator bypass remains possible. These controls do not substitute for later secret/source/dependency scans or native security acceptance.

## Vulnerability handling execution

The [JWD-124 policy](VULNERABILITY_MANAGEMENT.md), [safe index](security/FINDINGS.md) and [single finding template](templates/SECURITY_FINDING.md) define contextual assessment, original deadlines, fix/root-cause verification, rejected suppressions and due/expired exception handling. [ADR-0010](adr/0010-vulnerability-management-policy.md) records the owner's explicit 2026-12-24 acceptance of the numerical targets, weekly cadence and owner-only exception authority. Synthetic walkthroughs are document decisions, not real vulnerabilities, operational reviews, scanner results or live incident actions. [SECURITY.md](../SECURITY.md) and [SUPPORT_POLICY.md](SUPPORT_POLICY.md) (`JWD-123`) record the owner-approved reporting route and supported-version policy (with live PVR enablement required at public release `JWD-051`); JWD-125 owns the later response rehearsal.

## Secret detection execution

JWD-118 establishes [automated secret detection](SECRET_DETECTION.md) using pinned MIT-licensed Gitleaks v8.30.1 ([tools/secret-scanner.json](../tools/secret-scanner.json)) with SHA-256 verification, zero data sharing, redacted history/working-tree scanning, and ephemeral synthetic verification outside Git. Suspected real exposures follow JWD-124 finding triage and require separate explicit owner authorization for credential rotation, history rewriting, or external communications.

## Threat modeling execution

JWD-116 establishes [docs/THREAT_MODEL.md](THREAT_MODEL.md) using G08–G17 and `SECURITY_REQUIREMENTS.md`, recording desktop boundary limits (same-OS-user/admin access, logical deletion, app-lock scope), twelve prioritized threats/abuse cases (`TM-01`–`TM-12`) mapped to controls and verification owners, synthetic walkthroughs, and revisit triggers ahead of `JWD-111` design acceptance.
