> Historical starter-generation and Git-identity correction evidence. Current Worklog Studio requirements-revision checks are in [REQUIREMENTS_REVISION_VERIFICATION.md](REQUIREMENTS_REVISION_VERIFICATION.md). Historical names, commands, screenshots and task counts below describe the prior baseline.

# Starter verification

Date: 2026-12-23, using the owner's Asia/Colombo date context. Scope: pre-development baseline only. All 57 roadmap tasks remain TODO; 51 MVP and six LATER across eight phases. No product feature or phase gate is marked accepted.

## Environment and reference

Windows x64, reported build 10.0.26300; PowerShell; Bun 1.4.4; Node v22.22.1; Python 3.13.14; Git 2.52.0.windows.1. Installed Tauri CLI 2.13.1. Tauri detects WebView2 159.0.4402.78. Rust/rustup/Cargo are absent and no suitable MSVC/Windows SDK installation was detected. Machine-wide installations were not performed.

Reference source: jira-time-tracker commit bc99b2b13779082dd39c276c3737d266677c5f9d. Only behavior was characterized. Its code/history/private data are not copied into this starter. Prior reference-app web/proxy checks are not counted as native starter evidence.

## Executed checks

| Command / activity | Actual result | Meaning / limitation |
| --- | --- | --- |
| Official npm, crates.io and Rust stable-channel metadata queries | PASS | Pinned versions exist; registry lookup alone is not native compatibility proof |
| bun install --ignore-scripts | PASS | Generated real bun.lock; 23 installed packages; package lifecycle scripts disabled |
| bun install --frozen-lockfile --ignore-scripts | PASS | Existing lock installs/checks without changes |
| python tools/check_repository.py . --baseline | PASS | Required structure, all-TODO plan, valid ordered dependencies/coverage, matching task-skill copies |
| python tools/check_project.py | PASS | Canonical roadmap equality, requirement presence, local Markdown links and basic frontend/core boundaries |
| python -m unittest discover -s tools -p "test_*.py" | PASS: 42 tests | Structural checker regressions, project graph/roadmap checks and cross-platform path escape validation |
| bun run ui:test | PASS: 7 tests | IPC response trust-boundary tests; no native process or Jira call |
| bun run ui:build | PASS | TypeScript strict checking and Vite 8.4.5 production assets; locally bundled fonts/notices |
| bun run check | PASS | Complete configured docs/frontend baseline gate; not a native gate |
| bun run tauri --version | PASS | Installed developer CLI executes and reports 2.13.1 |
| bun run tauri icon frontend/public/app-icon.svg --output src-tauri/icons | PASS | Locally authored provisional desktop icons generated; only four required desktop outputs retained |
| bun run tauri info | Report completed | Recognizes the app/config/CLI/API and WebView2; explicitly reports Rust/Cargo/MSVC unavailable |
| python tools/check_environment.py --native | BLOCKED, expected | Missing rustup/rustc/cargo, real Cargo.lock and verified MSVC tools; no native PASS claimed |
| Frontend design static lint | 0 FAIL, 1 justified WARN | Monospace warning applies only to the JWD-001 identifier; allowed by app-screen rules |
| Real renderer inspection at 1440x900, 768x1024, 390x844 | PASS: 0 FAIL, 0 WARN | Local IBM Plex fonts loaded; no horizontal overflow; screenshots visually inspected |
| Real renderer keyboard/fallback exercise | PASS | Tab focuses runtime check; Enter reports Native runtime not verified, button recovers, no console errors or external resources |

The render and interaction checks used the design skill's headless Edge/CDP inspector from the isolated authoring workspace. Their helper scripts are not product dependencies. See [measurement summary](renderer-inspection.json), [keyboard observations](renderer-keyboard-check.json) and screenshots: [desktop](renderer/desktop-fold.jpg), [tablet](renderer/tablet-fold.jpg), [narrow](renderer/mobile-fold.jpg).

## Issues found and corrected during baseline verification

- Bun's shell expands an unquoted test_*.py glob before Python sees it. Quoted the test discovery pattern in package.json and reran the complete gate.
- The copied path checker treated POSIX rooted /etc as non-absolute on Windows. Added host-independent POSIX/Windows rooted/drive/traversal rejection and a regression test; all checker tests pass. The source skill distribution was not modified.
- Initial sandboxed Python temporary-directory tests hit filesystem restrictions. The unchanged tests passed outside the sandbox; those environmental errors are not presented as product regressions.
- The first automation Enter event lacked native character data. Repeated with complete key data; observed actual activation and honest browser fallback. No UI code was changed to simulate native success.

## Native and product checks not run

Cargo.lock generation, cargo fmt/test/clippy, Rust native compilation, actual Tauri IPC, Windows credential operations, SQLite product persistence, Jira calls/writes, native multi-window timer/lifecycle tests, installer, product scenarios and hosted CI are NOT RUN. The supplied Rust/config source is uncompiled. The first eligible task is JWD-001; its acceptance requires genuine native locks/builds and activation of automatic native CI. WebView2 detection is not a substitute for native application launch.

No remote was configured, hosted protection provisioned, signing certificate used, provider account created, real token requested, product license granted or artifact published. The baseline source ZIP is not an installer.

## Baseline delivery verification

The final delivery steps verify Git whitespace, explicit staged files, a dedicated-identity local main baseline, no remote, clean working tree and ZIP entry/integrity/dotfile exclusions. Delivery-specific command results are appended after execution; this section alone is not a claim those steps already ran.


## Observed delivery checks

- Repeated frozen installation, all 42 Python tests, all seven IPC tests, TypeScript/Vite production build and baseline checker in the final requested repository folder: PASS.
- Initialized local main and created dedicated-identity baseline commit 63d4249. Reviewed 82 explicitly staged files and Git whitespace checks: PASS. No remote configured; clean main after commit: PASS.
- `git fsck --no-dangling`: PASS.
- Generated a source ZIP from that initial baseline and verified ZIP CRC/integrity, exact Git tree membership and every file's blob hash: PASS, 82 tracked files. Confirmed dotfiles/task skill are present; .git/dependencies/build outputs/caches are absent; all 57 task states are TODO; skill copies are identical.
- The original jira-time-tracker repository remains clean at bc99b2b13779082dd39c276c3737d266677c5f9d: PASS.

This delivery-evidence update is documentation only. The final source ZIP is regenerated from the resulting commit and independently checked using the same full blob/integrity checks. Its final commit/checksum and observed results are written to the adjacent delivery verification JSON and SHA-256 file, outside the source archive, to avoid a self-referential archive checksum.

## Owner-requested Git identity correction — 2026-12-23

The owner requested using the existing configured Git identity instead of the agent role identity. Both original local baseline commits were recreated with the configured author and committer, preserving their exact trees, messages and dates; main was updated atomically without deleting starter files or changing Git configuration. Original commit IDs above remain historical observations, not current main references.

- Historical `63d4249` is replaced by `cacd21a` on the corrected local history.
- Historical `382d049` is replaced by `00120f7` on the corrected local history.

The Git workflow and identical task-skill copies now require the existing configured identity for future work. A separate documentation commit records this policy correction under that same identity. No product behavior, requirements, architecture, name or roadmap was changed; those await the requested requirements session. Delivery artifacts are regenerated from corrected main and independently verified.
