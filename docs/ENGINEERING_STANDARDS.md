# Engineering standards

## Rust and architecture

Prefer small cohesive modules, explicit types, composition, KISS/YAGNI and deterministic domain functions. Introduce ports only for actual clock/network/storage/OS boundaries. Do not create decorative repositories or services with no caller. Internal features name their wiring task. Avoid panics/unwrap/expect for recoverable runtime conditions; return typed safe errors. No unsafe code in application/core crates; isolate any future reviewed OS binding exception in an adapter ADR.

Keep `worklog-core` free of Tauri/OS dependencies. Use checked integer seconds, separate instants/local dates/zones, explicit account keys and versioned state. Async I/O never blocks the UI; CPU/SQLite blocking work has a bounded blocking boundary. Do not hold locks over awaits. Cancelled or late tasks check generation before committing state. Same-issue estimate mutations require ordering/reconciliation.

## Webview

Use [STYLE_GUIDE.md](STYLE_GUIDE.md) and [DESIGN.md](DESIGN.md) as the visual/wireframe contract. New UI shares tokens/components and extends synthetic comparisons plus native interaction evidence; document accessibility adaptations and retain Rust business authority. Use React + TypeScript strict mode for product UI, semantic labelled controls and context-safe rendering for untrusted data, predictable keyboard/focus behavior and explicit loading/empty/error states. UI may own focus, field text and overlay state. Authoritative validation, filters/aggregates/date selection, timer accounting, credential access, HTTP/SQL/filesystem and export content belong in Rust. No CDN scripts/fonts; bundle local assets. No arbitrary URL/SQL/path/command IPC bridges.

## Dependencies and reproducibility

Use exact top-level versions, Bun 1.4.4 and the text bun.lock. JWD-001 must generate Cargo.lock with real Cargo and validate the pinned toolchain/MSRV/native ABI. Normal installs/CI are frozen/locked. Do not hand-author resolved lock data, add unused product crates or run downloaded scripts blindly. Review licenses, origin, compatibility and audit findings when adding a dependency; maintain THIRD_PARTY.md. CI action revisions are pinned in tools/ci-actions.json and enforced by bun run check:workflows; review official source/license, restricted inputs and hosted compatibility when updating the inventory. See ENGINEERING_SECURITY.md for the current read-only boundary and scoped owner-approved free integration alternative.

## Security, correctness and testing

Validate input/output at the Rust IPC and Jira boundaries, parameterize SQL, restrict destinations/redirects, bound memory/concurrency/retries, protect credentials with the OS and redact logs/errors. Verify original IDs, totals and unknown outcomes for writes. Do not automatically retry a mutation simply because a generic HTTP middleware can retry it.

Write meaningful success/boundary/failure/regression tests tied to acceptance. Use synthetic data and injected clocks/faults. Tests must cover native behavior and real surfaces, not simply mirror implementation. An integration harness is not a UI walk-through. Tests/audits never prove the absence of vulnerabilities; record residual risks.

Each task updates the design documents it makes inaccurate and keeps its learning record complete. ADRs cover significant architecture, auth/data/security, license and compatibility changes; owner approval is required for material scope changes and exceptions. See TASK_DOCUMENTATION.md and SECURITY_PRIVACY.md.


## Worklog Studio domain and integration rules

Use neutral profile/connection/local entity IDs and capability-aware provider ports. Save/stage/read/reconcile/restore makes zero mutations. Every entry/retry needs separate exact confirmation. Confirmed publication atomically saves minimal receipts and removes completed full content; preserve necessary active pending/Needs checking payloads. Keep conflict comparison distinct from unknown-identity reconciliation. No ambient global Jira account in core rules.

Use established encryption libraries/formats and OS-backed key protection; record provenance and a real round-trip/failure proof before adding backup dependencies. Keep portable exports independent of device-bound keys. Separate mobile/desktop OS adapters and do not assume continuous background execution. See PROVIDER_API.md and BACKUP_RECOVERY.md.

## Critique contracts

Read DATA_MODEL.md before adding durable fields. Passive Jira history, clean published snapshots and month/report caches stay in bounded session memory; do not leak them into logs, local storage or backup payloads. A deliberately staged active change is the explicit persistence exception. Never auto-match uncertain creates by similar content.

One native instance precedes storage/publishers; a durable transaction/unique claim still enforces one owner per entry revision. Each bulk entry and retry needs its own approval, and both split results are approved before either step. Read retries remain bounded; no automatic write retry, even a new attempt after rate limiting.

React component state stays scoped; timer ticks cannot reload a ledger or propagate broad rerenders. Window result sets/IPC, cancel stale reads and measure production startup/idle/save/report/backup workloads before accepting budgets. Update frontend boundary checks for JSX/TSX in JWD-087 when those sources are introduced.

Backups default Daily/three successful copies with configurable frequency/retention including Never; no silent override or manual-export pruning. A restored provider-bound draft is held for reconciliation because an older backup can predate publication.

Product implementation begins with native readiness, then the offline milestone. Authentication applicability remains a standalone public-release check; no policy certainty or architecture replacement is inferred without evidence.

## SSDLC engineering and finding handling

Read [SSDLC_PLAN.md](SSDLC_PLAN.md). Changes preserve security requirement/threat/mitigation/test traceability; actual engineering, secret, source and dependency checks are established in JWD-117 through JWD-120. Select compatible maintained free tools from verified official sources with exact versions/data-sharing/coverage limits. Use JWD-115 and [JWD-124 finding rules](VULNERABILITY_MANAGEMENT.md), checking the policy approval before relying on targets/cadence/exception authority, with justified narrow suppressions and explicit expiry/review; scanner/tool/advisory-data failure cannot silently pass. Extend the real bounded security corpus for new native/provider/file boundaries. Release component/provenance evidence identifies exact built artifacts; maintenance/update and root-cause work continue after initial gate setup. Do not analyze cryptographic primitives/hardness or add unapproved hosted services/security costs.
