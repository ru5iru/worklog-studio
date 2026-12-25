# G17 - Build, verification, and delivery artifact flow (`DIAG-G17`)

- **Status:** reviewed target design (JWD-111); JWD-001 updates the approved development path under ADR-0011. Actual run/runtime evidence is separate; the whole release pipeline is not implementation-verified.
- **Owner task:** JWD-110 | **Consumers:** JWD-001, JWD-120, JWD-004, JWD-047, JWD-049, JWD-122, JWD-050, JWD-051
- **Requirements:** NFR-002, NFR-007, NFR-011, NFR-016, NFR-018, NFR-019, NFR-020
- **ADRs:** [ADR-0003](../adr/0003-windows-first-and-verification.md), [ADR-0009](../adr/0009-free-integration-gate.md), [ADR-0010](../adr/0010-vulnerability-management-policy.md), [ADR-0011](../adr/0011-ci-build-and-local-runtime.md)

Editable source: [g17-delivery-flow.mmd](g17-delivery-flow.mmd). Rendered SVG: [g17-delivery-flow.svg](g17-delivery-flow.svg).

![G17 build, verification and delivery artifact flow](g17-delivery-flow.svg)

## Text alternative

1. Exact Git source includes Bun and real Cargo-generated locks. The baseline CI and applicable local checks cover workflow/secrets/live Cargo and npm advisory/diagram/repository/tooling/IPC/TypeScript/frontend checks. JWD-120 records source/lock identity, freshness and explicit unsupported coverage; known findings, stale data and tool errors block acceptance.
2. The approved Windows CI build host verifies an actual MSVC/SDK compile-link-run probe and runs the live advisory gate with isolated metadata-only unsafe/safe probes, format, locked tests/Clippy and the locked unbundled desktop build. It uploads only the private development EXE plus exact source/run/input/executable digests, retained for one day. There is no release/signing consumer.
3. The client verifies authenticated exact-run identity, ZIP and EXE digests, bounded flat files and lock/toolchain bindings before actual native WebView2 rendering and Rust bootstrap IPC. This standard-user PC still has no MSVC. A browser preview cannot satisfy the native surface.
4. Integration requires both exact-candidate push workflows, native evidence, current owner authorization and the live integration guard. Configuration and this reviewed diagram do not supply execution evidence; see [JWD-001](../evidence/JWD-001.md) and [native workflow](../NATIVE_READINESS.md).
5. Product phases and JWD-047/119/121 supply feature/security/advisory/license/abuse evidence. JWD-049 separately enables an installer and owner-selected signing/trust gate. No installer exists from `--no-bundle`.
6. JWD-122 binds SBOM/provenance to final installer bytes after any rebuild/sign. JWD-050/051/123/125 supply actual clean-Windows install/upgrade/recovery, support/disclosure and incident evidence. Owner authorization precedes manual publication; no auto-updater is added.

JWD-120: [dependency gate and maintenance contract](../DEPENDENCY_SECURITY.md); the actual lock/advisory graph is checked, while final binary component inventory remains JWD-122. This adds development advisory traffic to official RustSec/npm sources, not an application network service.
