# Security finding index and maintenance reviews

JWD-124 policy status: **accepted by ru5iru on 2026-12-24**, under [ADR-0010](../adr/0010-vulnerability-management-policy.md). Follow [the workflow](../VULNERABILITY_MANAGEMENT.md) and [finding template](../templates/SECURITY_FINDING.md). This index contains safe metadata only; TASKS.json remains the roadmap source of truth.

## Real findings

No real findings were opened, assessed or closed by JWD-124. JWD-120 subsequently ran the first actual scoped package-advisory baseline: zero findings in the supported Cargo/npm graphs; see the technical review below. This does not assert OS/runtime security. Synthetic records live only in [the walkthrough](../evidence/JWD-124-walkthrough.md), use DEMO IDs, and must never enter this live list.

| Finding / safe record | Source / affected version | Severity / state / owner | Original triage / fix due UTC | Exception review / expiry UTC | Gate / remediation / advisory references |
| --- | --- | --- | --- | --- | --- |
| [WLS-SEC-2026-001](WLS-SEC-2026-001.md) | Private integration guard at 940e771; live visibility unchecked | Proposed Low / IN_REMEDIATION / ru5iru | 2027-01-10T05:15:10Z / 2027-03-27T05:15:10Z | None | Local guard fix/tests; [public review](../evidence/PUBLIC_VISIBILITY_REVIEW.md); owner review/integration pending; public transition HOLD |

Allocate WLS-SEC-YYYY-NNN only on real intake. Before a gate, open each linked record and inspect current evidence; the index is not enough to establish a fix or valid exception. Preserve closed/duplicate references and decision history.

## Operational maintenance reviews

At JWD-124 acceptance, no operational review had been performed under this policy. Setup document checks and synthetic walkthroughs are not advisory scans, active monitoring or future completed reviews. The first real operational review is required before findings/checks are relied upon; record its actual time and next due date.

For each real review append: reviewedAt UTC; reviewer; exact source/native/frontend/build graphs, tool/advisory freshness and coverage; new/open/overdue/expired references and dispositions; root-cause/age/renewal observations; owner decisions/actions pending; nextReviewDue UTC. Record failures/unknown coverage visibly and preserve earlier entries. Do not prefill future reviews as PASS or schedule automation implicitly.

## 2026-12-25 - Initial dependency technical review (JWD-120)

- reviewedAt: 2026-12-25T12:12:21.329561+00:00; reviewer: Codex executing ru5iru's explicit JWD-120 task request; accountable maintenance/risk owner: ru5iru. This records the performed technical assessment, not independent human review or assistant risk approval.
- Inputs: accepted main 427f27d; Cargo.lock SHA-256 77fc6a24f425436a08569bb17055ce4c60a6783022009ebf0ad615754643deb2; bun.lock SHA-256 1edf5666c0f3b4866975fcce9ca3bd43cc0fbcc6052d4dc45326df67365b99f3. No production dependency was changed. Full retained [scope/source report](../evidence/JWD-120-dependency-report.json).
- Tools/data: official digest-pinned cargo-audit 0.23.0; Bun 1.4.4; RustSec bc59f0e1a3b483937cc168f612e1fee83e0216ec (2026-12-24T13:07:25+01:00, 1691 advisories), fresh clone; live official npm query at 2026-12-25T12:12:21.329575+00:00, with upstream snapshot time unavailable.
- Coverage/outcome: 379 Cargo lock entries (377 registry plus two source-owned workspace members) and 79 npm lock entries (six direct); direct/transitive/build/dev/optional/all locked targets. Zero package advisories; no live finding IDs, open/overdue findings, renewals or exceptions to disposition. Real safe/unsafe Rust/npm probes and complete Bun request coverage passed; fictional test approvals remain outside this live index.
- Limits/actions: registry-yank status, OS/WebView2, opaque embedded native code, tool/action internals and actual final binary composition are not established clean by these scans. Follow [the unsupported-component/update process](../DEPENDENCY_SECURITY.md), record official upstream/manual review at the applicable weekly/release scope, and use JWD-047/122 for final component evidence. No Critical/High downgrade, suppression, exception, closure, public advisory or release approval is granted.
- nextReviewDue: 2027-01-01T12:12:21.329561+00:00. ru5iru retains the accepted seven-day responsibility and earlier advisory/change/release/resumption triggers; missed required review holds the affected decision. No scheduler or future review is claimed.

## Existing separate engineering decision

[ADR-0009](../adr/0009-free-integration-gate.md) is an owner-approved alternative to unavailable private hosted branch protection. Review due 2027-01-17; expiry 2027-01-24; integration blocks from review due date. It is not a vulnerability finding, new risk approval or operational review created by JWD-124. Its dates and administrator-bypass limit are unchanged.
