# Security-Focused Source Analysis

Date: 2026-12-26. Task: `JWD-119`. Policy: [ADR-0010](adr/0010-vulnerability-management-policy.md) and [VULNERABILITY_MANAGEMENT.md](VULNERABILITY_MANAGEMENT.md).

## Selected Free Offline Tooling

No paid service or cloud code-upload scanner is used. Security source analysis combines three pinned, offline layers:

| Layer | Tool & Exact Version | Target Scope | Execution Surface | Data Sharing |
| --- | --- | --- | --- | --- |
| Custom security source & config rules | `tools/check_security_source.py` `v1.0.0` (Python `3.13.14` stdlib) | `frontend/src/**/*.{ts,tsx}`, `crates/**/*.rs`, `src-tauri/src/**/*.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/*.json`, `frontend/index.html` | Local (`bun run check:security-source`, `bun run check`) & CI (`baseline-quality.yml`) | Zero (100% offline local read) |
| Native Rust compiler & Clippy lints | `rustc 1.100.1`, `clippy 0.1.100` (`unsafe_code = "forbid"`, `clippy::unwrap_used = "deny"`, `clippy::expect_used = "deny"`, `-D warnings`) | Entire Rust workspace (`worklog-core`, `worklog-studio`) | Hosted Windows CI (`native-readiness.yml` `windows-native-clippy`, `ADR-0011`) | Zero (100% offline) |
| Strict TypeScript type checker | `typescript 7.1.2` (`tsc --noEmit`) | `frontend/src/**/*.{ts,tsx}`, `frontend/tests/**/*.ts` | Local (`bun run ui:build`) & CI (`baseline-quality.yml`) | Zero (100% offline) |

## Rule Coverage (`check_security_source.py`)

| Rule ID | Severity | Surface | Property Checked |
| --- | --- | --- | --- |
| `SEC-TS-001` | High | React / TS | Blocks `dangerouslySetInnerHTML`, `innerHTML`, `outerHTML`, `insertAdjacentHTML`, `document.write`, `eval(`, `new Function(`. |
| `SEC-TS-002` | High | React / TS | Blocks `javascript:` URLs and unreviewed `window.open(`. |
| `SEC-TS-003` | High | React / TS | Blocks `localStorage`, `sessionStorage`, `indexedDB`, and `document.cookie` (enforces Rust/OS credential & storage boundaries). |
| `SEC-TS-004` | High | React / TS | Blocks direct renderer `fetch(`, `XMLHttpRequest`, and `WebSocket(` (enforces Rust-only network boundary). |
| `SEC-TS-005` | Medium | React / TS | Flags `target="_blank"` missing `noopener` and `noreferrer`. |
| `SEC-RS-001` | Critical | Rust | Blocks `unsafe` blocks/functions and `#[allow(unsafe_code)]` overrides. |
| `SEC-RS-002` | High | Rust | Flags `std::process::Command` / `tokio::process::Command` subprocess execution. |
| `SEC-RS-003` | High | Rust | Flags dynamic SQL `format!("SELECT|INSERT|UPDATE|DELETE|DROP|ALTER ...")` injection patterns. |
| `SEC-RS-004` | High | Rust | Blocks TLS verification bypasses (`danger_accept_invalid_certs`, `danger_accept_invalid_hostnames`, `accept_invalid_certs`). |
| `SEC-RS-005` | High | Rust | Blocks local HTTP/TCP server listeners (`TcpListener::bind`, `HttpServer::new`, `axum::serve`, `warp::serve`) per `FR-042`. |
| `SEC-CFG-001` | Critical | Tauri Config | Enforces explicit CSP forbidding `'unsafe-inline'`, `'unsafe-eval'`, external `https://`, wildcards, and requiring `object-src 'none'` and `frame-ancestors 'none'`. |
| `SEC-CFG-002` | Critical | Tauri Capabilities | Forbids wildcard `*`, `shell:allow-execute`, `shell:default`, `fs:allow-write`, `http:default`, and `remote` URL capabilities. |
| `SEC-CFG-003` | High | Frontend HTML | Forbids external CDN `<script src="http...">` and `<link href="http...">` in `frontend/index.html`. |

## Failure Handling & Suppression Policy (`ADR-0010`)

- **Findings (`exit 1`):** Output is sanitized (rule ID, severity, repo-relative path, line number, generic message — never raw secret values).
- **Tool / Policy Errors (`exit 2`):** Missing source directories, malformed JSON, unknown policy version, blanket/wildcard exception paths, non-owner approver, or due/expired exceptions (`now >= reviewDue` or `now >= expiresAt`) fail visibly with exit code `2` and are never treated as clean scans.
- **Scoped Suppressions (`tools/security-source-exceptions.json`):** Default list is empty (`[]`). Every suppression requires an exact repo-relative file path, `WLS-SEC-YYYY-NNN` finding ID, `approver: "ru5iru"`, justification, UTC `reviewDue`, UTC `expiresAt`, and `removalTrigger`.
- **Native Coverage Honesty (`ADR-0011`):** On standard-user Windows hosts without MSVC Build Tools, local `cargo clippy` cannot link build scripts. Native Rust Clippy coverage is established by the hosted `windows-native-clippy` CI job on the exact candidate commit and is never substituted by a browser-only frontend check.

## Known Coverage Gaps & Disposition

1. **Line-based heuristic analysis:** `check_security_source.py` is a fast, deterministic pattern and config analyzer, not an interprocedural taint engine. It supplements — and never replaces — Clippy, strict TypeScript, manual security review, and `JWD-121` native abuse tests.
2. **Third-party dependency internals:** Covered by `JWD-120` (`check_dependencies.py`) rather than source scanning.
3. **Current codebase disposition (2026-12-26):** 0 active findings, 0 suppressions across all React/TS, Rust, and Tauri configuration files. Gate disposition: **ELIGIBLE FOR OWNER DECISION / PASS** (proceeding to `JWD-089` and `JWD-007`).
