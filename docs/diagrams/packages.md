# G03 — UML Package Dependency Diagram (`DIAG-G03`)

- **Status:** `proposed` (authored by JWD-096; awaiting semantic baseline review in JWD-111 and workspace/build verification in JWD-001, JWD-006, JWD-059, and JWD-087).
- **Owner task:** `JWD-096` | **First consumers:** `JWD-006`, `JWD-059`, `JWD-087`
- **Requirements:** `FR-028`, `NFR-001`, `NFR-002`, `NFR-003`, `NFR-009`, `NFR-014`, `NFR-016`
- **ADRs:** [ADR-0001](../adr/0001-native-rust-core.md), [ADR-0004](../adr/0004-neutral-workspace-and-providers.md), [ADR-0008](../adr/0008-react-and-offline-first-milestone.md)

## Diagram (Compile-Time Dependency Direction)

- Editable source: [g03-packages.puml](g03-packages.puml)
- Rendered SVG: [g03-packages.svg](g03-packages.svg)

![G03 UML Package Dependency Diagram](g03-packages.svg)

## Compile-time dependencies vs. runtime calls

This diagram shows **compile-time dependency direction**, distinct from the runtime call graph in [components.md](components.md):

1. **`frontend` (Webview TypeScript package):** `ui.views` imports `ui.ipc`, which shares only the serialized IPC schema contract with `src-tauri::commands`. `frontend` has zero compile-time or runtime imports of HTTP clients (`fetch`/`XMLHttpRequest`), browser credential storage (`localStorage`/`indexedDB`), SQLite, or native filesystem APIs (enforced by `tools/check_project.py`).
2. **`src-tauri` (Native composition root):** Owns `shell` (capabilities, single-instance, windows/tray), `commands` (narrow IPC handlers), `services` (use-case orchestration, shared timer, bounded session RAM), and `adapters` (SQLite, Jira HTTPS, WinCred/app lock, encrypted backups, native file pickers). `src-tauri` depends inward on `crates/worklog-core` and outward on platform libraries (`tauri`, Win32, `rusqlite`, encryption library, `tokio`/`reqwest`).
3. **`crates/worklog-core` (Portable library crate):** Owns `domain`, `rules`, and `ports`. Depends **only** on pure Rust stdlib, `serde`, and pure time/validation crates. It has **zero** compile-time dependency on `src-tauri`, `tauri`, Win32/OS APIs, `rusqlite`, `reqwest`, or Jira wire JSON.

## Workspace discipline and portability

- **Two-crate workspace preserved:** Keeps the existing Cargo workspace (`crates/worklog-core` + `src-tauri`) without inventing speculative extra crates. Cohesive modules inside `src-tauri` and `worklog-core` stay simple until a real dependency boundary justifies another crate.
- **Cross-platform readiness (`NFR-009`):** Because `crates/worklog-core` depends only on contracts and pure libraries, future Android (`JWD-113` / `JWD-075`–`JWD-080`) and iOS (`JWD-114` / `JWD-081`–`JWD-086`) adapters can reuse `worklog-core` unchanged while replacing `src-tauri::adapters` and `src-tauri::shell`.
- **Initial authoring snapshot (historical):** The core then contained starter metadata and Cargo.lock awaited JWD-001. Current source contains product modules and a real lockfile; see [CURRENT_STATE.md](../CURRENT_STATE.md) and task evidence. This clarification does not promote model status or replace implementation/release verification.
