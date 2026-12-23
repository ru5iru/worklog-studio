# Engineering standards

## Rust and architecture

Prefer small cohesive modules, explicit types, composition, KISS/YAGNI and deterministic domain functions. Introduce ports only for actual clock/network/storage/OS boundaries. Do not create decorative repositories or services with no caller. Internal features name their wiring task. Avoid panics/unwrap/expect for recoverable runtime conditions; return typed safe errors. No unsafe code in application/core crates; isolate any future reviewed OS binding exception in an adapter ADR.

Keep `worklog-core` free of Tauri/OS dependencies. Use checked integer seconds, separate instants/local dates/zones, explicit account keys and versioned state. Async I/O never blocks the UI; CPU/SQLite blocking work has a bounded blocking boundary. Do not hold locks over awaits. Cancelled or late tasks check generation before committing state. Same-issue estimate mutations require ordering/reconciliation.

## Webview

Use TypeScript strict mode, semantic labelled controls, textContent or context-safe rendering for untrusted data, predictable keyboard/focus behavior and explicit loading/empty/error states. UI may own focus, field text and overlay state. Authoritative validation, filters/aggregates/date selection, timer accounting, credential access, HTTP/SQL/filesystem and export content belong in Rust. No CDN scripts/fonts; bundle local assets. No arbitrary URL/SQL/path/command IPC bridges.

## Dependencies and reproducibility

Use exact top-level versions, Bun 1.4.4 and the text bun.lock. JWD-001 must generate Cargo.lock with real Cargo and validate the pinned toolchain/MSRV/native ABI. Normal installs/CI are frozen/locked. Do not hand-author resolved lock data, add unused product crates or run downloaded scripts blindly. Review licenses, origin, compatibility and audit findings when adding a dependency; maintain THIRD_PARTY.md. Pin reviewed CI actions more tightly during supply-chain review.

## Security, correctness and testing

Validate input/output at the Rust IPC and Jira boundaries, parameterize SQL, restrict destinations/redirects, bound memory/concurrency/retries, protect credentials with the OS and redact logs/errors. Verify original IDs, totals and unknown outcomes for writes. Do not automatically retry a mutation simply because a generic HTTP middleware can retry it.

Write meaningful success/boundary/failure/regression tests tied to acceptance. Use synthetic data and injected clocks/faults. Tests must cover native behavior and real surfaces, not simply mirror implementation. An integration harness is not a UI walk-through. Tests/audits never prove the absence of vulnerabilities; record residual risks.

Each task updates the design documents it makes inaccurate and keeps its learning record complete. ADRs cover significant architecture, auth/data/security, license and compatibility changes; owner approval is required for material scope changes and exceptions. See TASK_DOCUMENTATION.md and SECURITY_PRIVACY.md.


## Worklog Studio domain and integration rules

Use neutral profile/connection/local entity IDs and capability-aware provider ports. Save/stage/import/restore is local; explicit reviewed Publish owns external worklog mutations. Preserve source snapshots and receipt deduplication, and keep conflict resolution distinct from unknown-outcome reconciliation. No ambient global Jira account in core rules.

Use established encryption libraries/formats and OS-backed key protection; record provenance and a real round-trip/failure proof before adding backup dependencies. Keep portable exports independent of device-bound keys. Separate mobile/desktop OS adapters and do not assume continuous background execution. See PROVIDER_API.md and BACKUP_RECOVERY.md.
