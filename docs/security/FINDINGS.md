# Security finding index and maintenance reviews

JWD-124 policy status: **accepted by ru5iru on 2026-12-24**, under [ADR-0010](../adr/0010-vulnerability-management-policy.md). Follow [the workflow](../VULNERABILITY_MANAGEMENT.md) and [finding template](../templates/SECURITY_FINDING.md). This index contains safe metadata only; TASKS.json remains the roadmap source of truth.

## Real findings

No real findings were opened, assessed or closed by JWD-124. No repository scan or clean baseline is claimed. Synthetic records live only in [the walkthrough](../evidence/JWD-124-walkthrough.md), use DEMO IDs, and must never enter this live list.

| Finding / safe record | Source / affected version | Severity / state / owner | Original triage / fix due UTC | Exception review / expiry UTC | Gate / remediation / advisory references |
| --- | --- | --- | --- | --- | --- |

Allocate WLS-SEC-YYYY-NNN only on real intake. Before a gate, open each linked record and inspect current evidence; the index is not enough to establish a fix or valid exception. Preserve closed/duplicate references and decision history.

## Operational maintenance reviews

No operational review has been performed under this accepted policy. Setup document checks and synthetic walkthroughs are not advisory scans, active monitoring or future completed reviews. The first real operational review is required before findings/checks are relied upon; record its actual time and next due date.

For each real review append: reviewedAt UTC; reviewer; exact source/native/frontend/build graphs, tool/advisory freshness and coverage; new/open/overdue/expired references and dispositions; root-cause/age/renewal observations; owner decisions/actions pending; nextReviewDue UTC. Record failures/unknown coverage visibly and preserve earlier entries. Do not prefill future reviews as PASS or schedule automation implicitly.

## Existing separate engineering decision

[ADR-0009](../adr/0009-free-integration-gate.md) is an owner-approved alternative to unavailable private hosted branch protection. Review due 2027-01-17; expiry 2027-01-24; integration blocks from review due date. It is not a vulnerability finding, new risk approval or operational review created by JWD-124. Its dates and administrator-bypass limit are unchanged.
