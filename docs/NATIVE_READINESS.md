# Native development: CI builds and local runtime verification

Owner-approved environment: [ADR-0011](adr/0011-ci-build-and-local-runtime.md), 2026-12-25. Build host: GitHub `windows-2025`; editing/runtime client: standard-user Windows 11 x64 without MSVC. Current task proof is in [JWD-001](evidence/JWD-001.md). The decision approves the model; actual build/runtime evidence is separately required before task completion.

## Host responsibilities

The validated client uses Python 3.13.14, Node 22.22.1 and Bun 1.4.4. Artifact retrieval requires Python 3.12+ for junction detection. The client can edit, run Bun/Python repository/secret/diagram/frontend checks and use the installed Rust formatter. A browser preview is presentation evidence only. `python tools/check_environment.py --native` correctly exits nonzero here because no MSVC exists. No system installation, automatic elevation or security-policy change is needed or attempted under this model.

The CI build host must verify actual Rust/MSVC/Windows SDK compatibility, compile and execute the fixed temporary link probe, and run every native command below. Hosted image software changes independently; record actual job environment/tool output rather than assuming a directory proves readiness. Existing exact pins are Rust 1.100.1 with rustfmt/Clippy, Tauri 2.13.1, tauri-build 2.8.1, serde 1.0.230, Bun 1.4.4, Node 22.22.1 and Python 3.13.14. Cargo.lock is real Cargo output, with 379 packages at initial resolution, not hand-authored dependency data.

## Required automatic checks

Both workflows run on push, ordinary pull_request and manual dispatch without path filters or privileged events. Empty workflow permissions, contents:read jobs, no persisted checkout token, bounded time/concurrency and reviewed full action SHAs remain mandatory.

The baseline workflow runs `bun run check`. The native workflow runs:

~~~powershell
bun install --frozen-lockfile --ignore-scripts
python tools/check_environment.py --native
cargo fmt --all -- --check
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
bun run desktop:build
git diff --exit-code -- Cargo.lock bun.lock
python tools/package_native.py
~~~

`desktop:build` forwards `--locked` to Cargo through the installed Tauri CLI and retains `--no-bundle`. This is a release-mode starter executable, not an NSIS/MSI installer or accepted product. The workflow guard requires all native commands once, in order, before its final narrow upload step. The integration guard requires successful latest exact-candidate push evidence from **both** workflows; a green baseline cannot cover missing/skipped/failed native CI.

## Private development artifact

Visibility boundary: the repository is now public; see [ADR-0013](adr/0013-public-repository-transition.md) and the [public transition runbook](PUBLIC_REPOSITORY_TRANSITION.md). Retained development downloads are public despite the historical `private-native-development` purpose string. Align purpose/verifier/workflow documentation before activating public integration; one-day retention does not provide confidentiality. Existing downloads remain unsigned development evidence, not releases.

Current D-075 parallel jobs mean the build artifact can exist before test/Clippy completion; availability alone is not acceptance. `fetch_native.py` still requires the whole exact native workflow to complete successfully before accepting a runtime candidate. The privacy review inspects retained packages as data, including those from unsuccessful runs, without executing them.

The reviewed official upload-artifact v7.0.2 action uses immutable commit cf430e030ddbb5b0abf93d22962f4752f3646cd9 (MIT; Node 24; metadata/license reviewed 2026-12-25). Its only allowed path is `target/readiness-artifact/*`, containing exactly the starter EXE and JSON source/run/input/executable metadata. Packaging refuses unexpected files, links, malformed identity or oversized/non-Windows-header input. Retention is one day; hidden files, overwrite, workspace upload, caches and release/signing consumers are forbidden. Action source pinning is not a complete dependency audit or publisher authenticity guarantee.

After a successful exact native run, fetch it with:

~~~powershell
python tools/fetch_native.py --candidate <full-40-character-commit> --run-id <native-push-run-id>
~~~

The stdlib-only command reads the existing Git credential into process memory, uses it only at the fixed GitHub API origin, and downloads the signed storage redirect without forwarding credentials. It verifies workflow/repository/run/commit, one unexpired named artifact, SHA-256 archive digest, two flat bounded regular ZIP members, EXE digest/size/header and three lock/toolchain input hashes from the exact Git commit. No URL credential, signed storage URL, secret or raw report is printed/persisted. Files go only into a fresh unlinked `output/native/<commit>/` directory; no file is executed by downloading. An expired/missing/mismatched artifact fails visibly and needs new valid build evidence.

## Local native runtime surface

Run only the verified EXE from that exact candidate directory under this standard account. Open the actual Worklog Studio window and activate **Check native runtime**. Require the rendered response **Rust runtime responded**, starter version 0.0.0 and the explicit no-Jira-implementation message. Record candidate/run/executable identity, actual window/result and WebView2 runtime version. This crosses the native Tauri IPC boundary; opening the same HTML in a browser does not.

Automation may attach to that native WebView2 instance for the same button/response and screenshot, with any temporary diagnostic endpoint restricted to loopback and removed on exit. It is not a product remote-debugging/configuration change. Do not bypass an OS security prompt or fabricate a render/IPC result if the EXE cannot run. Closing the tested starter and removing temporary per-process diagnostic settings leaves no background app or network listener.

## Completion and future tasks

JWD-001 can be DONE only with real CI/native runtime evidence; its task record links the observed setup run and local result. The final task candidate must pass local applicable checks, both exact-commit hosted workflows and the live integration guard before the authorized normal fast-forward/push. No missing client compiler is relabelled as installed. Future Rust changes use the same approved host/client surfaces and retain their own feature/native acceptance; JWD-120 separately owns advisory scanning, not this setup task.

The original local installation attempt executed no installer and changed no machine-wide component. Administrator access is unavailable; do not keep retrying it. No public release, signing identity, app credentials, repository administration or independent review is established here.

## Local automation reference

The setup walkthrough uses the official Apache-2.0 Playwright CLI 0.1.27 (Microsoft repository; npm registry metadata reviewed 2026-12-25) as a temporary test tool, with its exact upstream Playwright/core 1.67.0-alpha-2026-12-17 dependencies. It is not a product dependency, browser install or global installation. The CLI supports `attach --cdp=http://127.0.0.1:<port>`, snapshot, button activation and screenshot of the actual WebView2 target. Only the spawned test process receives the diagnostic arguments and isolated ignored profile; no system registry/environment setting is changed.

Official references: [Playwright CLI](https://github.com/microsoft/playwright-cli) and [Microsoft WebView2 environment/debugging reference](https://learn.microsoft.com/en-us/microsoft-edge/webview2/reference/win32/webview2-idl). Tool availability and these references are not runtime acceptance; the task record must contain the actual result.

## Dependency prerequisite

JWD-120 adds `bun run check:dependencies` and `bun run check:dependency-probes` immediately after native CI installation, before the environment/format/test/Clippy/build commands above. Both are mandatory in the workflow guard. The gate/probes are engineering CLI surfaces described in [DEPENDENCY_SECURITY.md](DEPENDENCY_SECURITY.md); they do not replace the actual locked native commands or a product task's native runtime surface.
