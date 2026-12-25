# Supported-Version and Security Update Policy

Date: 2026-12-25. Task: `JWD-123`. Approved by owner `ru5iru`.

> **Pre-release status:** No public Worklog Studio release exists yet. These commitments take effect when the first public Windows release is published (`JWD-051`) and are **best-effort maintainer commitments**, not a commercial SLA or 24/7 response guarantee.

## Supported Versions

| Release Line | Supported | Security Updates | Notes |
| --- | --- | --- | --- |
| Latest released minor version (`vX.Y.z`) | Yes | Best-effort security patches & dependency updates | Only the latest minor release line receives security fixes. |
| Earlier minor versions (`< vX.Y`) | No | None (upgrade to latest minor release) | Users on unsupported versions must upgrade to the latest signed/verified manual download. |
| Pre-release / `main` development snapshots | Best-effort | Addressed in development before release | Not supported for production use. |

## Platform & Dependency Assumptions

- **Operating System:** Windows 11 x64 with a current, vendor-supported Microsoft Edge WebView2 runtime and Windows Credential Manager.
- **Third-Party Providers:** Direct HTTPS connectivity to supported Atlassian Jira Cloud or self-hosted Jira Data Center instances using user-managed API tokens / PATs (see [AUTH_APPLICABILITY.md](AUTH_APPLICABILITY.md)).
- **Dependencies:** Security updates cover the locked Rust workspace (`Cargo.lock`), frontend (`bun.lock`), and Tauri/WebView2 integration layers. Upstream OS, WebView2, or Jira server vulnerabilities remain outside Worklog Studio's direct control, though affected-user mitigations will be documented when relevant.

## Update & Delivery Model

- **Manual downloads only:** Worklog Studio does **not** include an automatic background updater or telemetry. Users obtain security updates by manually downloading the latest verified Windows installer from the official release page and verifying its release authenticity/checksums per [RELEASE.md](RELEASE.md) (`JWD-049`/`JWD-122`).
- **Triage & fix handling:** Security reports received via the approved route in [SECURITY.md](../SECURITY.md) are triaged under [VULNERABILITY_MANAGEMENT.md](VULNERABILITY_MANAGEMENT.md) (`ADR-0010`) using owner-approved best-effort internal targets (Critical 1d/7d, High 3d/14d, Medium 7d/30d, Low 14d/90d).

## End-of-Support (EOS) Policy

- **Minor-version transition:** When a new minor release (`vX.(Y+1).0`) is published, the previous minor release (`vX.Y.z`) enters end-of-support.
- **Project or major-platform EOS:** If a release line or platform target is retired without a direct replacement, the owner (`ru5iru`) will publish a minimum **30-day end-of-support notice** in repository release notes and `docs/SUPPORT_POLICY.md` before ceasing security updates.
- **Unsupported-version reports:** Reports affecting only an already unsupported version will be checked for applicability to the latest minor release; if the latest release is unaffected, the reporter is advised to upgrade and no backport is promised.

## Synthetic Walkthroughs (Policy Verification)

1. **Synthetic reporter walkthrough:** A reporter discovers a local CSV formula-injection edge case on the latest minor release (`v1.0.0`, synthetic). They open [SECURITY.md](../SECURITY.md), use the approved GitHub Private Vulnerability Reporting route with synthetic reproduction steps (omitting tokens and real worklogs), and `ru5iru` logs a sanitized finding under `docs/security/FINDINGS.md` (`WLS-SEC-YYYY-NNN`) following `ADR-0010` triage targets.
2. **Synthetic unsupported-version walkthrough:** A user on an older minor release (`v0.9.0`, synthetic) reports an issue already fixed in `v1.0.0`. Per this policy, `ru5iru` confirms `v1.0.0` is unaffected, directs the user to manually download and verify `v1.0.0`, and does not backport to `v0.9.0`.

## Maintenance Trigger

Review and re-verify [SECURITY.md](../SECURITY.md) and `docs/SUPPORT_POLICY.md` at `JWD-051` (candidate release readiness, including verifying live GitHub Private Vulnerability Reporting after making the repository public), upon any change to supported OS/release lines, or upon owner/contact changes.
