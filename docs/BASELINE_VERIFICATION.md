# Baseline comparison

Input: b29f7f92e982e92640c2dcd34800dbc5b14714e7, clean main tracking origin/main. Planning branch: docs/plan-critique-decisions.

Before edits, sandboxed bun run check hit four pre-existing Windows temporary-folder PermissionErrors. The normal-filesystem rerun passed 46 Python tooling tests, seven IPC tests, TypeScript and Vite production build. This is a sandbox execution limitation, not an observed source regression.

This revision changes documentation, tracker, task instructions, roadmap rendering and focused planning-tool tests only. It preserves all application sources, manifests/locks, fixtures, CI, task statuses and historical requirement descriptions. Pre-critique tracker/specification/decisions are archived byte-for-byte.

Current results and source/history verification are in [CRITIQUE_REVISION_VERIFICATION.md](evidence/CRITIQUE_REVISION_VERIFICATION.md). Earlier [requirements revision](evidence/REQUIREMENTS_REVISION_VERIFICATION.md) and [starter verification](evidence/STARTER_VERIFICATION.md) remain historical. Their branch/remote statements and counts are not reclassified as current results.

Native compilation/IPC/installer/mobile/provider/backup product behavior remain unverified. JWD-001 must establish native readiness and generate a real Cargo.lock. A structural checker or unchanged renderer build cannot establish product acceptance.
