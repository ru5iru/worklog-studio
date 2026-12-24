# Automated secret detection

Date: 2026-12-24. Task: JWD-118. Accepted base: `main` at `dd8ac6f` (including JWD-115, JWD-117, and JWD-124). Apply SEC-03 and SEC-17 in [SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md) together with the owner-approved [vulnerability policy](VULNERABILITY_MANAGEMENT.md) ([ADR-0010](adr/0010-vulnerability-management-policy.md)).

## Tool provenance, license, and data sharing

Worklog Studio uses **Gitleaks v8.30.1** as a local and CI engineering check tool, pinned in [tools/secret-scanner.json](../tools/secret-scanner.json) and invoked through [tools/check_secrets.py](../tools/check_secrets.py). It is not bundled into the desktop application and adds no npm, Bun, or Cargo dependency (`bun.lock` is unchanged).

| Property | Verified value |
| --- | --- |
| Tool and version | Gitleaks `v8.30.1` (`2026-03-21T02:17:58Z`) |
| Official repository | [gitleaks/gitleaks](https://github.com/gitleaks/gitleaks) |
| Release tag and commit | [v8.30.1](https://github.com/gitleaks/gitleaks/releases/tag/v8.30.1) (`83d9cd684c87d95d656c1458ef04895a7f1cbd8e`) |
| License | [MIT License](https://github.com/gitleaks/gitleaks/blob/83d9cd684c87d95d656c1458ef04895a7f1cbd8e/LICENSE) |
| Official Windows x64 archive | `gitleaks_8.30.1_windows_x64.zip` (SHA-256 `d29144deff3a68aa93ced33dddf84b7fdc26070add4aa0f4513094c8332afc4e`, verified against official `gitleaks_8.30.1_checksums.txt`) |
| Extracted binary | `gitleaks.exe` (SHA-256 `17157e2ee8b76fc8b1d8bee607a250e34b8a8023c8bc81822d4b5ee4d78fcb7c`) |
| Cost / platform assumption | Free, open-source CLI; does not rely on paid GitHub Advanced Security or hosted secret scanning |
| Data sharing | None. Scans execute 100% locally against local files and Git objects with no telemetry, cloud upload, or external API calls during scanning |

Every invocation verifies the binary's SHA-256 against `tools/secret-scanner.json` before execution. When the binary is absent from the user-local cache outside Git, the wrapper downloads only from the pinned HTTPS release URL (restricting redirects to GitHub release hosts and bounding size to 32 MiB), verifies both the archive SHA-256 and the extracted executable SHA-256, and stores it outside the repository so working trees remain clean.

## Commands and CI integration

- `bun run check:secrets` (`python tools/check_secrets.py --mode changes`): per-change check scanning `HEAD` (`git --log-opts=-1`), staged changes (`git --staged`), and unstaged modified/untracked non-gitignored working-tree files. Runs automatically inside `bun run check` and in hosted CI ([baseline-quality.yml](../.github/workflows/baseline-quality.yml)).
- `bun run check:secrets:baseline` (`python tools/check_secrets.py --mode baseline`): scans full Git history (`gitleaks git`) and all Git-tracked files (`git ls-files`). Rejects shallow clones visibly unless `--allow-shallow` is explicitly requested so a shallow checkout cannot masquerade as a full-history baseline.
- `bun run test:tools` includes [tools/test_secrets.py](../tools/test_secrets.py), which exercises ephemeral synthetic positive, reviewed benign, redaction, narrowly scoped suppression, and scanner-error paths outside Git.

## Coverage and explicit limits

**Covered:** Gitleaks `v8.30.1` default detection rules across Git commit history, staged diffs, and tracked/untracked non-gitignored text/source/configuration/documentation files.

**Not covered (limits):**
- Encrypted or binary files, runtime process memory, external OS credential stores, and gitignored local files (`*.local`, `.env`).
- Secret formats, custom tokens, or obfuscated credentials that do not match Gitleaks' default ruleset.
- Server-side push protection (unavailable on the current private GitHub tier without paid/visibility changes; see [ENGINEERING_SECURITY.md](ENGINEERING_SECURITY.md)).
- Passing a secret scan never proves the absence of exposed credentials or replaces native credential handling (SEC-03, JWD-003/JWD-009).

## Redacted baseline result

On 2026-12-24, `bun run check:secrets:baseline` scanned the repository at accepted base `dd8ac6f` (11 commits on `HEAD`, 129 tracked files) and `--range=--all` confirmed all 11 commits across local refs:

- **Real findings:** `0`
- **Active suppressions:** `0` ([.gitleaks.toml](../.gitleaks.toml) extends defaults with zero allowlist entries)
- **Raw secrets retained:** None. All scanner invocations run with `--redact`, temporary JSON reports are deleted immediately in `finally`, and the wrapper strips `Secret`, `Match`, `Email`, and `Message` fields before emitting any output.

## Synthetic verification

[tools/test_secrets.py](../tools/test_secrets.py) creates temporary fixtures strictly outside the Git repository (`tempfile.TemporaryDirectory`) and removes them after each test. Synthetic tokens are assembled dynamically at runtime so no secret-shaped literal is committed to the repository. Verified cases:

1. **Detecting case:** an ephemeral synthetic GitHub PAT triggers exit code `1`, reports `RuleID: github-pat` and file location, and omits the secret value from stdout, stderr, and JSON output.
2. **Reviewed benign case:** ordinary documentation/placeholder text passes with exit code `0` and `0` findings.
3. **Scoped suppression case:** a temporary path-scoped allowlist suppresses only the reviewed file while a synthetic secret in an unscoped file still fails with exit code `1`.
4. **Per-change Git case:** an ephemeral Git repository detects both unstaged working-tree leaks and committed `HEAD` leaks.
5. **Visible scanner errors:** malformed TOML config, tampered binary SHA-256, and missing binary with `--no-download` each fail visibly with exit code `2` (`ERROR:`) rather than passing.

## Finding handling, suppressions, and exposure response

Follow [VULNERABILITY_MANAGEMENT.md](VULNERABILITY_MANAGEMENT.md) (JWD-124) and [SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md) (JWD-115):

- **Never print or commit discovered secret values or raw sensitive scanner reports.** Store only redacted metadata (`RuleID`, file, line, commit, fingerprint) in [docs/security/FINDINGS.md](security/FINDINGS.md) under the next unused `WLS-SEC-YYYY-NNN` ID. Keep real findings strictly separate from synthetic tests.
- **Suppressions:** [.gitleaks.toml](../.gitleaks.toml) forbids blanket project, directory, or credential-shaped allowlists. Any future suppression must target an exact rule, path, and/or commit/fingerprint, have affirmative false-positive evidence or a valid owner-approved deferral under ADR-0010, reference its `WLS-SEC-YYYY-NNN` ID, name approver `ru5iru`, and record UTC `reviewDue`, `expiresOn`, and removal trigger.
- **Suspected real exposure:** hold the affected integration or release gate immediately, record the safe redacted reference and affected scope, and escalate to `ru5iru` for containment decisions. Credential revocation/rotation, Git history rewriting, provider/reporter contact, and public notices each require separate explicit owner authorization. JWD-125 owns the later incident and emergency-patch response rehearsal; JWD-118 does not perform or authorize live containment actions.
