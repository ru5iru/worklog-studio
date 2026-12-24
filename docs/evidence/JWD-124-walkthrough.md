# JWD-124 - Synthetic vulnerability handling walkthrough

Date exercised: 2026-12-24. Surface: [policy](../VULNERABILITY_MANAGEMENT.md) -> [finding template](../templates/SECURITY_FINDING.md) -> [safe index](../security/FINDINGS.md) -> affected gate decision.

**All cases, affected components/versions, dates, fixes, approvals and reporter facts below are synthetic inputs.** Future January/February dates are the simulated clock, not future work claimed completed. TEST-OWNER represents a hypothetical owner decision inside a case; it is not ru5iru's real policy/risk approval. Observed outputs are manual documentation decisions made by applying the proposed policy/template. No scanner, application bug, fix commit, incident, public advisory or native/release test is represented as real. DEMO IDs never enter the live finding index.

## DEMO-D01 - Dependency finding: blocker to verified-fix disposition

### Intake and scope

- Record kind/state input: SYNTHETIC WALKTHROUGH / NEW. Source: fictional dependency report DEP-DEMO-01, scanner `demo-audit` version `fixture-only`, data timestamp 2027-01-04T09:00:00Z. No real package, CVE or detector execution is implied.
- Received: 2027-01-04T10:00:00Z. Affected: fictional bundled parser component `demo-parser@fixture-v1`, graph `demo-lock-v1`, candidate `DEMO-CANDIDATE-A`, Windows archive-input path. No released application version; this is an unimplemented scenario.
- Control/task/gates: SEC-17/20; future JWD-120/047/051. Owner/implementer/risk approver: TEST-OWNER. Evidence: safe scenario facts here, no restricted proof or private payload.

### Assessment and deadlines

- Hypothetical reproduction input: user selects an untrusted archive; the bundled parser path is reachable with sensitive native authority. Fictional before-fix reproduction is supplied as a case fact, not an executed test.
- Context: user interaction required, limited to that component/path, possible sensitive local read, recovery does not undo disclosure. Upstream numeric rating absent; contextual severity High, not downgraded for being unreleased.
- Calculated triage due: 2027-01-07T10:00:00Z; original verified-fix due: 2027-01-18T10:00:00Z. Hypothetical triage at 2027-01-05T10:00:00Z is within target. Output: CONFIRMED / HOLD affected integration and JWD-047/051 immediately.

### Investigation, disposition and verification

- Hypothetical remediation follows the JWD-120/follow-up ownership convention. Input: `demo-parser@fixture-v2` at marker `DEMO-FIX-A`, exact graph `demo-lock-v2`, supplied before/after negative archive case, permitted archive case and detecting-command rerun all pass in the scenario. These labels are not real Git objects, tool results or product acceptance.
- Root cause input: transitive component reviewed only by name without checking the actual shipped graph/authority; related archive consumers searched. Proposed prevention: graph-aware dependency review and native denied-path regression in the actual implementing tasks.
- Applying the workflow to those supplied verification facts at simulated 2027-01-10T10:00:00Z gives FIX_VERIFIED, then CLOSED_FIXED only with TEST-OWNER's hypothetical review of root cause/regressions/scope. First fixed version: fixture-v2 only, not released; no user delivery claimed. With absent verification, the observed decision instead stays IN_REMEDIATION / HOLD.

### Exception, release and history

- Exception/suppression: not applicable; this case takes the fix path. No allowlist entry is created.
- Decision history: NEW -> TRIAGED/CONFIRMED -> IN_REMEDIATION -> FIX_VERIFIED -> CLOSED_FIXED, conditional only on the explicit synthetic facts above. Original deadlines retained. Advisory/affected-user decision: no released version in the case, no real advisory; JWD-123/125 must assess actual affected users when applicable. JWD-047/051 still require all other current checks and exact artifacts; this record cannot approve them.

## DEMO-S02 - Source finding: reject suppression that waives consent

### Intake and scope

- Record kind/state input: SYNTHETIC WALKTHROUGH / NEW. Source: fictional source review SRC-DEMO-02 on branch marker `DEMO-SOURCE-B`; tool/version/data not applicable because manual scenario review, not a scan.
- Received: 2027-01-05T10:00:00Z. Affected: fictional bulk-publish path in fixture-v1, candidate DEMO-CANDIDATE-B, no actual implemented/released version. Controls SEC-06/07/20; future JWD-013/065 and JWD-047/051. Owner/implementer/approver: TEST-OWNER. Evidence: only these sanitized scenario facts.

### Assessment and deadlines

- Input: a production-reachable bulk branch sends a second entry without its own final revision-bound confirmation. User initiated the first entry; that does not grant authority for the second. Sensitive provider mutation may be irreversible and a dropped response remains uncertain.
- Contextual severity High; no numeric score. Triage due 2027-01-08T10:00:00Z; original verified-fix due 2027-01-19T10:00:00Z. Simulated triage at 2027-01-06T10:00:00Z -> CONFIRMED / HOLD immediately, even before the fix deadline.

### Investigation, exception and release decision

- Proposed suppression input: ignore all publication rules in the bulk directory because the app is unreleased or label the reachable branch "test only". Requested review/expiry absent; no tested compensation or owner approval. Observed decision: REJECTED; no scanner configuration changed. Unreleased status does not waive an approved invariant.
- Adding hypothetical owner permission and dates without preserving per-entry consent still does not qualify as a routine exception. Change the requirements only through explicit replanning; keep the current gate HOLD. No automatically retried write or compensating remote delete is an acceptable response.
- Root cause input: shared bulk path bypassed the per-entry check; related single/split/retry paths need review. Remediation: future JWD-013/065 or an owner-scoped follow-up; reproduce before-fix behavior, bind each entry to its exact revision/target and add meaningful native regressions. Exact fixed commit/detecting rerun/regression/closure: NOT AVAILABLE in this case; do not invent a fix or mark CLOSED.
- History ends NEW -> TRIAGED -> CONFIRMED, with rejected suppression recorded and remediation still open. Advisory decision remains pending affected-version analysis in a real case; no released version or communication exists here. Both JWD-047 and JWD-051 remain HOLD for an affected candidate.

## DEMO-R03 - User report: proposed deferral, owner decision and date boundaries

### Intake and scope

- Record kind/state input: SYNTHETIC WALKTHROUGH / NEW. Source: fictional sanitized user report REPORT-DEMO-03; reporter identity omitted. Tool/version/advisory freshness not applicable to manual report intake.
- Received: 2027-01-06T10:00:00Z. Affected: fictional CSV preview formatter fixture-v1, synthetic candidate DEMO-CANDIDATE-C; no shipped/implemented release. Controls SEC-12/20; future JWD-036/047/051. Owner/implementer/approver: TEST-OWNER. Evidence is this synthetic record, with no real CSV content.

### Assessment and deadlines

- Input: a large explicitly selected report makes a preview slow; assessment establishes bounded availability impact, no publication, no data loss/disclosure and recoverability by closing the preview. Contextual severity Medium; no upstream score. This is a supplied premise, not a measured application performance result.
- Triage due: 2027-01-13T10:00:00Z. Original verified-fix due: 2027-02-05T10:00:00Z. Simulated triage 2027-01-06T11:00:00Z records CONFIRMED and an owner-reviewed disposition is required before the affected gate; no automatic Medium pass.

### Exception fields and observed decisions

- Proposed scope: only that preview path in formatter fixture-v1; not export content, credential handling, native file authority or provider writes. Immediate fix unavailable in the case; TEST-OWNER assigns the JWD-036/follow-up convention and planned remediation 2027-01-20T10:00:00Z. Original due time remains unchanged.
- Hypothetical compensation evidence: tested row cap/cancellation in that preview, with safe normal/oversized inputs supplied as scenario facts; no policy limit is imposed on the real app. Root cause input: preview allocation not bounded; related display/export paths must be inspected and a bounded regression added before closure.
- At simulated 2027-01-06T12:00:00Z with EXCEPTION_PROPOSED, review due 2027-01-13 and expiry 2027-01-25 but no approval: output HOLD for carrying the finding; complete fields alone cannot approve it.
- Add TEST-OWNER's hypothetical explicit approval at 2027-01-06T12:00:00Z for only the recorded compensation/scope/dates. At 2027-01-12T12:00:00Z: output DEFERRED, still open, eligible only for owner decision on that affected scope if other checks pass. Approval/evidence is not a verified fix or release authorization.
- At 2027-01-13T00:00:00Z with no actual re-review recorded: output HOLD (review due), although expiry is later. A review performed later that day cannot be claimed in advance.
- Supply a hypothetical new reviewed decision at 2027-01-13T12:00:00Z with review due 2027-01-20 and unchanged expiry 2027-01-25; preserve the first decision. Supply a further actual-in-scenario review on 2027-01-20T12:00:00Z, next review 2027-01-25 and unchanged expiry. At 2027-01-25T00:00:00Z: output HOLD (expiry), without a grace period or automatic renewal.
- New disclosure, unbounded impact or an unverified cap invalidates the exception immediately, even before those dates. Fix target/age never resets. Exact production fix/native regressions: unavailable, so no CLOSED_FIXED state. Advisory/support decision remains unestablished under JWD-123/125; no notice is sent.

## Additional denied/allowed boundaries exercised manually

| Case input | Observed document decision |
| --- | --- |
| DEMO-D04 duplicate of D01, identical advisory/component/scope | Keep intake reference and canonical D01 link; inherit its blocker rather than close the canonical finding. New affected versions/greater impact require expanded reassessment. |
| DEMO-F05 suspected false positive, only a failed reproduction offered | Keep uncertain; absence of reproduction is insufficient. With supplied affirmative exact-graph/rule/path proof and hypothetical owner review, record FALSE_POSITIVE and evidence; do not add a blanket suppression. No real graph was scanned. |
| DEMO-U06 required scanner cannot parse actual graph or data freshness is unknown | BLOCKED coverage; no zero-findings/clean-result claim or false-positive shortcut. JWD-118/119/120 must establish their real tools/freshness and finding disposition. |
| DEMO-O07 Medium received 2027-01-01T10:00:00Z; still open at 2027-01-31T10:00:00Z, no valid exception | Original 30-day fix target reached: OVERDUE / HOLD affected gate until permitted disposition. Merely editing due date does not renew the clock. |
| DEMO-H08 High received 2027-01-01T10:00:00Z; first proposed assessment at 2027-01-05T10:00:00Z | Original three-day triage target is overdue; hold affected decision, record late assessment/history. A task's general merge permission does not approve its risk. |
| DEMO-C09 Critical finding, proposed ordinary 30-day deferral | Reject under proposed no-ordinary-Critical-exception rule; hold affected gate. Suspected active compromise escalates on discovery with separately authorized containment. |
| DEMO-X10 High compensation preserves controls, hypothetical approval 2027-01-06T12:00:00Z | Require review no later than 2027-01-07T12:00:00Z and expiry no later than 2027-01-13T12:00:00Z; missing evidence or a requested later window is unusable. |
| DEMO-M11 Last actual review 2027-01-01T10:00:00Z; active development at 2027-01-08T10:00:00Z without a new review | Seven-day review is due; catch up and record actual scope/findings/next due before affected acceptance. A planned future review does not satisfy it. |
| DEMO-L12 Low, below original target, bounded impact documented | Record owner disposition/rationale and due time; no automatic acceptance, synthetic risk approval or claim of full release readiness. |
| Existing ADR-0009 read at its 2027-01-17 review boundary | Original integration guard blocks from review due date; JWD-124 does not renew or reclassify it. This is a decision trace, not a new platform API test. |

## Field and gate inspection result

Manually opened the policy and single template, populated the three cases above and followed index/traceability links. Each contains source/time/graph-or-reason, affected versions and release scope, contextual severity/owner, original triage/fix times, gate disposition, root cause/prevention and remediation/verification/advisory status. D01 exercises conditional verified-fix closure; S02 retains a blocker/rejected suppression; R03 retains explicit scope/evidence/approver/review/expiry and remains open through due/expired decisions. No missing real verification or real approval was replaced by a fixture.

All three lead through the affected JWD-047/051 checks; unrelated green checks cannot clear them. The live finding/maintenance index remains empty and contains no DEMO entries or fabricated operational review. This is observed usability of the documentation workflow, not a runtime security test or owner acceptance of the proposed numerical policy.
