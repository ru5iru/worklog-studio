# Security Policy

Date: 2026-12-25. Task: `JWD-123`. Approved by owner `ru5iru`.

> **Policy readiness vs. public availability:** This policy defines the owner-approved reporting route and vulnerability handling expectations for Worklog Studio. As of `2026-12-25`, the repository (`ru5iru/worklog-studio`) is **private** during pre-release development and no public release exists yet. GitHub Private Vulnerability Reporting must be enabled by the owner when the repository is made public ahead of candidate readiness (`JWD-051`). This document does not claim a live public response service or completed incident response.

## Reporting a Vulnerability

**Do not open a public GitHub issue, pull request, or discussion for a suspected security vulnerability.**

- **Owner-approved private reporting route:** [GitHub Private Vulnerability Reporting](https://github.com/ru5iru/worklog-studio/security/advisories/new) on `ru5iru/worklog-studio` (triaged by the project owner, `ru5iru`).
- **Route availability check (`2026-12-25`):** Verified read-only against GitHub API; currently unavailable (`HTTP 404`) because `ru5iru/worklog-studio` is private. Re-verify availability after enabling Private Vulnerability Reporting at public release (`JWD-051`).

### What to Include (Safe Reporting Guidance)

Please include enough safe, minimal detail to reproduce and assess the issue:
- Affected Worklog Studio version (or commit SHA) and Windows version (e.g., Windows 11 x64).
- Clear step-by-step reproduction using **synthetic or non-sensitive data** only.
- Impact summary (which trust boundary, requirement, or user data is affected).
- Any suggested fix or mitigation if known.

### What Never to Send

**Never include** any of the following in a report or public issue:
- Real Jira API tokens, Personal Access Tokens (PATs), `Authorization` headers, or Windows Credential Manager exports.
- Private Jira worklog exports, issue keys/comments from real employer/customer sites, or real SQLite databases.
- Backup archive passwords or real encrypted backup files.
- Live exploit payloads targeting third-party Jira tenants.

## Triage & Remediation Expectations

Reports are triaged by `ru5iru` using the contextual severity and remediation workflow in [docs/VULNERABILITY_MANAGEMENT.md](docs/VULNERABILITY_MANAGEMENT.md) (`ADR-0010`).

- **Internal best-effort triage targets (not a public SLA):** Critical 1 calendar day, High 3 calendar days, Medium 7 calendar days, Low 14 calendar days from recorded UTC receipt.
- **Internal best-effort fix targets (not a public SLA):** Critical 7 calendar days, High 14 calendar days, Medium 30 calendar days, Low 90 calendar days.
- Coordinated disclosure timelines and public advisory notices are decided by `ru5iru` per finding once a verified fix or mitigation is ready.

## Supported Versions & Updates

See [docs/SUPPORT_POLICY.md](docs/SUPPORT_POLICY.md) for the exact supported-version scope, manual download update model, platform/dependency assumptions, and end-of-support notice policy.
