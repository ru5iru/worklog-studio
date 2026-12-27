# ADR-0011: Windows CI build host and local runtime client

Date: 2026-12-25. Status: accepted by owner on 2026-12-25. Task: JWD-001.

## Context and owner decision

The existing client has Rust 1.100.1 and WebView2 registration but no MSVC/Windows SDK. The owner approved a scoped Microsoft Build Tools installation; Windows canceled elevation before an installer process started, and the owner confirmed no administrator access is available. Local native compilation therefore remains unavailable.

The owner then explicitly approved the proposed alternative: compile/test on GitHub's Windows runner, download the private development artifact, exercise WebView2/native IPC on this PC, and commit/push/merge after required evidence passes. This is an explicit development-environment revision, not permission to bypass Windows elevation or call a missing compiler PASS. The original task definition is preserved in [the accepted-plan snapshot](../history/2026-12-25-pre-ci-native-TASKS.json); IDs, requirements and dependency edges are unchanged.

## Decision and acceptance

Use the existing `windows-2025` hosted runner as the native build host and this standard-user Windows 11 machine as the editor/runtime-test client. Preserve the exact Rust/Tauri/Bun pins and Cargo-generated lock. Both baseline and native push workflows must actually succeed for the exact integration candidate. The native workflow verifies MSVC/SDK through a temporary Rust compile-link-run probe, then runs format, locked workspace tests/Clippy and the locked unbundled desktop build. No skipped/missing native result counts.

Permit one narrowly scoped private development artifact after successful native checks: `worklog-studio.exe` and `native-evidence.json`, with exact source/run/input/executable digests and one-day retention. Pin the reviewed official MIT-licensed upload action; keep jobs read-only, credentials unpersisted, no secrets/environments/shared caches, and no downstream CI/release/signing consumer. This is the explicit artifact exception to the earlier no-artifact profile, not permission to upload a workspace, private user data or release installer.

The download command verifies the authenticated run/repository/workflow/commit, artifact expiry/digest, bounded flat ZIP contents and executable/lockfile bindings before saving in ignored output. It never executes a download. Exercise the actual native diagnostic on the client and retain observed WebView2/Rust IPC evidence. Missing local MSVC still makes `check_environment.py --native` fail correctly on the client; its successful run belongs on the CI build host. Task acceptance combines actual CI build evidence with actual local native runtime evidence under this approved model.

## Alternatives and limits

2026-12-27 follow-up: [ADR-0013](0013-public-repository-transition.md) requires a separate owner decision before development artifacts become public downloads. The original private-transfer decision remains in effect; short retention and a private-purpose metadata string do not preserve confidentiality after a visibility change.

Installing locally is unavailable without an administrator. Changing to a GNU target or accepting a browser preview would not establish the approved MSVC/Tauri native boundary. The CI model preserves that boundary while depending on hosted availability, account quotas and short-lived artifacts; it does not promise unlimited free minutes, identical runner images or reproducible binary bytes. Record observed versions and checks. No paid upgrade, repository visibility change, signing, publication, auto-updater or app feature is added.

The artifact is executable development output, not independently signed publisher proof or a public release. Trust requires owner-reviewed source, the exact authenticated workflow/run and digest verification together. Final installer/authenticity/support gates remain with JWD-047/049/050/051/122/123/125. Existing ADR-0009 review/expiry dates remain unchanged; its scoped artifact-transfer addition records this decision without renewal.

## Verification and maintenance

See [NATIVE_READINESS.md](../NATIVE_READINESS.md) and [JWD-001 evidence](../evidence/JWD-001.md). The task record links actual CI build and local native runtime proof; final candidate integration still requires its exact hosted checks and live guard. Acceptance is never supplied by this ADR itself. Update workflow guards, input/action provenance, artifact verifier/tests, G17 delivery source/render/catalog and task records in the same change. Future native tasks use the same build-host/client split and still exercise their real native surface.
