# G17 — Build, Verification, and Delivery Artifact Flow (`DIAG-G17`)

- **Status:** `proposed` (authored by JWD-110; explicitly separates observed starter capabilities from proposed future native/installer release gates).
- **Owner task:** `JWD-110` | **First consumers:** `JWD-004`, `JWD-047`, `JWD-049`, `JWD-122`, `JWD-050`, `JWD-051`
- **Requirements:** `NFR-002`, `NFR-007`, `NFR-011`, `NFR-016`, `NFR-018`, `NFR-019`, `NFR-020`
- **ADRs:** [ADR-0003](../adr/0003-windows-first-and-verification.md), [ADR-0009](../adr/0009-free-integration-gate.md), [ADR-0010](../adr/0010-vulnerability-management-policy.md)

## Diagram

- Editable source: [g17-delivery-flow.mmd](g17-delivery-flow.mmd)
- Rendered SVG: [g17-delivery-flow.svg](g17-delivery-flow.svg)

![G17 Build, Verification and Delivery Artifact Flow](g17-delivery-flow.svg)

## Text alternative: observed starter vs. proposed release pipeline

1. **Observed current starter (active today):** Checked-in `bun.lock` (`Cargo.lock` still pending `JWD-001`), read-only hosted CI & local `bun run check` (workflow guard, Gitleaks secret detection, diagram freshness, repo checks, tooling/IPC tests, strict TypeScript/Vite build), and starter `bun run desktop:build` with `--no-bundle` (bundling explicitly disabled; **no installer artifact exists yet**).
2. **Proposed future native & release pipeline (not yet implemented):**
   - `JWD-001`: generates real `Cargo.lock` and activates locked native CI (`cargo fmt`, `cargo clippy`, `cargo test`).
   - `JWD-047` / `JWD-119` / `JWD-120` / `JWD-121`: SAST, locked dependency audits, native abuse corpus, and full license/capability review.
   - `JWD-049`: enables Windows NSIS installer packaging behind a separate owner signing/trust gate.
   - `JWD-122`: generates machine-readable SBOM and provenance manifest bound to the exact final installer bytes (regenerated after any rebuild or signing).
   - `JWD-050` / `JWD-051` / `JWD-123` / `JWD-125`: clean-Windows install, upgrade, uninstall, and recovery acceptance plus disclosure/support policy and incident rehearsal.
   - **Owner publication gate:** Manual download distribution only (no automatic updater or telemetry); every external signing or publication step requires explicit owner authorization.
