# G17 — UML Windows Deployment Topology (`DIAG-G17`)

- **Status:** `proposed` (authored by JWD-110; awaiting semantic baseline review in JWD-111 and native/installer reconciliation in JWD-004, JWD-089, JWD-049, JWD-050, and JWD-112).
- **Owner task:** `JWD-110` | **First consumers:** `JWD-004`, `JWD-089`, `JWD-047`, `JWD-049`
- **Requirements:** `FR-042`, `NFR-002`, `NFR-003`, `NFR-007`, `NFR-008`, `NFR-011`, `NFR-016`
- **ADRs:** [ADR-0003](../adr/0003-windows-first-and-verification.md)

## Diagram

- Editable source: [g17-windows-deployment.puml](g17-windows-deployment.puml)
- Rendered SVG: [g17-windows-deployment.svg](g17-windows-deployment.svg)

![G17 UML Windows 11 x64 Deployment Topology](g17-windows-deployment.svg)

## Text alternative and boundary distinctions

- **Single Windows 11 x64 workstation:** Runs one native `worklog-studio.exe` process (Tauri 2 host + Rust core/services + bundled Jira HTTPS adapter + bounded in-process Session RAM) communicating with WebView2 renderer processes (`Main Window UI`, `Floating Timer UI`) via narrow window-scoped IPC, and with the Windows System Tray.
- **Three distinct concurrency/lifecycle boundaries:**
  1. **Single app instance** (`JWD-089`, OS mutex): prevents two desktop processes from opening the same workspace; second launch focuses the existing locked-safe window.
  2. **Multiple UI windows** (Main + Floating Timer + Tray): share one native process and one revisioned Rust timer session.
  3. **Durable send ownership** (`FR-042`, SQLite partial unique claim): prevents competing callers from sending the same entry revision even within one process.
- **Local storage & external boundary:** SQLite DB in Local AppData (active drafts, claims, minimal receipts), Windows Credential Manager (`A1` tokens/backup keys), user-selected local files (encrypted backups, CSV/notes), and direct outbound HTTPS to optional Jira sites (zero local proxy, zero hidden HTTP server, zero cloud helper).
- **Mobile note:** Windows tray and floating-window semantics are not assumed for later Android (`DIAG-L01`) or iOS (`DIAG-L02`) deployments.
