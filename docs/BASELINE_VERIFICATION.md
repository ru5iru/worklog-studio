# Baseline comparison

Accepted input: 37174174c5559cb7a198f1a010470d4223ca7541. Before-change working tree was clean. Initial sandboxed bun run check encountered Windows temporary-directory permission errors; rerunning with approved normal filesystem access passed all 42 Python tests, 7 IPC tests and TypeScript/Vite build. This was an execution-permission issue, not an observed product regression.

The revision changes planning/docs, validator support for an explicit approved name change, and starter name metadata. It preserves task/requirement history, dependency pins, bootstrap schema and source reference. Current revision checks and remaining limitations are recorded in [REQUIREMENTS_REVISION_VERIFICATION.md](evidence/REQUIREMENTS_REVISION_VERIFICATION.md).

The original [starter verification](evidence/STARTER_VERIFICATION.md) remains historical generation evidence. Its screenshots and native limitations are not reclassified as tests of the new product requirements. Native checks require real Rust/Cargo/MSVC and remain unavailable until JWD-001.
