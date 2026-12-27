# Public visibility review and integration-policy maintenance

Historical review snapshot: the results and HOLD below describe the review before the visibility operation. The repository subsequently became public; the [transition runbook](../PUBLIC_REPOSITORY_TRANSITION.md) contains current operational status and the reconciled 18/18 retained-artifact preflight. Public integration remains pending.

Local acceptance: PASS — requested review/policy maintenance completed with the coverage limitation below. Public transition: HOLD. [Sanitized machine-readable summary](PUBLIC_VISIBILITY_REVIEW-summary.json).

## Objective and scope

Owner request, 2026-12-27: review history, logs and artifacts for private information and update integration policy. Accepted base: `940e771da1205ef95c2104eb8461d7058cb7a994`; initially clean main; isolated branch `chore/public-readiness-review`. This is explicitly requested JWD-117/JWD-118 policy maintenance, not execution of the next product task. No roadmap state or remote setting changed.

## Implementation

Fetched all branches/tags without pruning. Reviewed all reachable Git objects and metadata with the pinned Gitleaks policy and broader privacy patterns; visually inspected all 14 evidence screenshots. Enumerated GitHub runs/attempts, repository and per-run artifacts, branches/tags, PRs/releases and access-setting counts. Raw downloads, scripts and detailed sanitized scans remain in ignored local output. Credentials stay in process memory; signed storage URLs are neither logged nor saved. Downloaded artifacts are not executed.

The policy adds an inactive public proposal. `repository_scope_errors` in [check_integration.py](../../tools/check_integration.py) now verifies live private identity/visibility/default branch before other hosted evidence. Added/unknown repository variables also hold integration. [ADR-0013](../adr/0013-public-repository-transition.md) and the [runbook](../PUBLIC_REPOSITORY_TRANSITION.md) prepare protected-main integration and require a separate public-artifact decision.

## Best practices followed

Scan historical exposure, not only current files. Reconcile complete inventories and every workflow attempt. Keep matched values out of evidence. Use bounded downloads, safe ZIP-member inspection and allowlisted HTTPS storage without forwarding GitHub credentials. Reuse the reviewed free scanner; no new tool installation or third-party source upload. Errors and unknown coverage never become clean results.

## Decisions and alternatives

Preserve original private approval dates. Public hosting makes free main protection available, so propose protected PRs rather than silently broadening the private fast-forward exception. A sole owner's review is not independent approval. History rewrite, identity changes, remote deletion and credential rotation are outside this request. Removing a current file does not remove its historical versions or commit metadata.

## Design patterns and principles

Small pure scope validation plus live-function regression tests; no new service or framework. Privacy-pattern matches are reviewed in context rather than automatically labelled secrets. Public preparation remains explicitly inactive instead of inventing an approval.

## Errors and vulnerabilities

- **Owner disclosure decision: Git identity.** All 79 reachable commits use one existing workplace-domain email identity in author/committer metadata. Publication exposes that address and author name. No value is repeated here; Git identity remains unchanged. Accept disclosure or separately authorize a remediation plan before publication.
- **Owner disclosure decision: name across source/evidence.** [JWD-060-062-063-workspace.png](JWD-060-062-063-workspace.png) contains a profile label with the owner's first name. The same label occurs in JWD-060/Phase 1 reports and storage tests. The owner name also appears in the provisional bundle/single-instance identifier, the profile-input example, historical decisions, Git-identity evidence and the task-skill license credit. The identifier/UI example are compiled into development binaries. These are identity/credit disclosures rather than credentials; accept them or choose remediation before publication. Other screenshots show diagnostics/synthetic data; the Jira screenshot uses loopback synthetic accounts/issues. No visible credential or private worklog was found.
- **Control gap:** the old guard trusted a private policy string without checking live visibility. [WLS-SEC-2026-001](../security/WLS-SEC-2026-001.md) tracks local remediation, not a claimed active breach or owner-approved closure.
- **Unresolved count inconsistency:** repository artifact API initially reported 23 but returned 22; all 164 per-run inventories returned the same 22 in union. A later response agreed at 21/21, but the final snapshot reports 20 and returns 19 as one-day retention removes older uploads. Every final returned artifact is among the 21 inspected downloads. The reported-but-unreturned item is not represented as inspected or proven absent. Publication remains held for fresh reconciliation; no fictional artifact is counted as reviewed.

## Verification

| Surface | Actual coverage / result |
| --- | --- |
| Hosted state | Private; 46 branches; zero tags, PRs and releases; one owner collaborator; repository secrets/variables/environments all zero. |
| Git history | Non-shallow, all fetched refs: 79 commits and 821 unique file blobs; remote-reachable count also 79. Gitleaks 8.30.1, defaults/no suppressions, explicit `--all`: zero findings. |
| Additional Git coverage | All 67 distinct workflow source commits are locally available. Also inspected 12 local objects outside reachable refs: three commits, five blobs and four trees. Their credential scan found zero; privacy candidates were the same Git identity and synthetic negative tests. Unknown server-only orphaned objects cannot be enumerated by this local review. |
| Broader text review | Email/tenant/path/account-ID/token/key markers across blobs and metadata. Source matches were synthetic tests/docs, negative URL cases or an icon filename. No personal Jira tenant, real token, workspace database or user-provided Postman collection found in the reachable files. |
| Known-identity search | Searched all reachable file blobs for the existing Git identity's given name: 25 historical blob locations across 12 paths, classified as the owner references above. No matched values are copied into this review. |
| Images | All 14 evidence PNG/JPEG screenshots visually inspected; no extra historical screenshot variants found. Profile-name decision above remains pending. |
| Hosted logs | All 164 runs have one attempt; all 164 archives retrieved: 408 text files / 15,177,079 bytes, including failed/cancelled runs. Gitleaks: zero findings; broader privacy patterns: zero candidates. |
| Decoded text scan | Second history/log scans with maximum decode depth two: zero findings; actual scanner coverage 79 commits / approximately 4.42 MB of history and 15.31 MB of log/review text. No claim of arbitrary encoding coverage. |
| Artifacts | Attempted all 22 initial returned packages: 21 downloaded/inspected; one became unavailable and is absent from later inventories. Every inspected ZIP matched its API SHA-256 and contained only the bounded EXE plus JSON. Verified EXE digest/size and exact source/run/three input hashes. Scanned extracted ASCII/UTF-16 strings and metadata with decode depth two: approximately 15.24 MB, zero credential findings. Owner-name identifier/UI references are present; apparent email matches were the icon filename. No artifact executed. |
| Final retained inventory | API reports 20, returns 19; all 19 returned packages were inspected. Reported-versus-returned coverage gap remains one, not an assumed clean item. Earlier 21/21 snapshot and initial 23/22 are preserved separately in the summary. |
| Historical artifacts | Creation logs reference 25 additional IDs; direct metadata checks all HTTP 404. Former contents unavailable and not claimed inspected. |
| Guard tests | `python -m unittest discover -s tools -p test_integration.py`: 14 tests PASS, including actual live-function simulation of early public rejection and added/unknown-variable rejection. |
| Proposed hosted check identities | Existing successful baseline/native runs confirm the four proposed job contexts are emitted by GitHub Actions app `15368` (`github-actions`). This verifies context provenance, not configured protection or CI for this candidate. |
| Final hosted recheck | Private visibility; all 46 branch refs and 164 workflow attempt identities unchanged; one owner collaborator; secrets/variables/environments zero; zero tags/PRs/releases. These are timestamped observations in the summary, not permanent guarantees. |
| Final quality checks | `bun run check` PASS: 20 workflow tests, secret/source/advisory/diagram/plan gates, 105 Python tests, 20 frontend tests, TypeScript and Vite build. Python security negative cases intentionally print fixture errors; the suite exits zero. Brownfield structural checker, Cargo formatting and `git diff --check` PASS. New hosted CI and native build/runtime checks NOT RUN: this maintenance changes Python policy enforcement/docs, with no Rust, frontend or native behavior change. No exact-candidate hosted integration PASS is claimed. |

Initial sandboxed scanner attempts could not write/clean temporary reports; they produced no accepted result. The successful retry ran outside the restricted process sandbox with redacted output. Initial inventory pagination rejected the count mismatch, leading to complete per-run reconciliation rather than silent truncation.

A transient credential-helper failure interrupted the final recheck; a noninteractive retry succeeded and the final read-only settings/refs/attempt verification completed. Neither that failure nor the artifact total mismatch was treated as clean evidence. Artifact inspection includes packages from unsuccessful workflows; parallel build availability is not whole-workflow acceptance, as clarified in the transition runbook.

## Exercised through

Actual pinned scanner over all fetched history and downloaded log contents; live read-only GitHub enumeration/download endpoints; integration guard's real `github_errors` function with synthetic private/public responses. Actual repository scope was independently read as private. No public integration, administrative change or downloaded-artifact execution occurred.

## Stand-ins introduced

Only synthetic in-memory API responses for denial tests. They do not stand in for live protection evidence. No application stub/dependency added.

## Documents affected

Integration policy, AGENTS.md, Git/security/native workflow documentation, ADR follow-ups, decision index and README; added ADR-0013, transition runbook, this review and safe finding metadata. G17 continues to show the active private flow: no public flow is implemented or marked verified. Historical evidence, approval dates and TASKS.json are preserved.

## Transferable learning

Secret scanning does not cover personal commit identities or visible screenshot names. Policy scope must bind to live state. API count disagreement is a coverage observation rather than permission to truncate. An artifact purpose string and short retention do not make public downloads confidential.

## Risks and follow-ups

Point-in-time automated plus targeted contextual/visual review, not proof that every private detail is absent. Binary strings are not a full executable audit; inaccessible historical material cannot be inspected. Refresh after new refs/runs/artifacts. Public transition remains held for disclosure decisions, coverage reconciliation, separate visibility/settings authorization, verified protections/public guard support and a public artifact decision. Compute exhaustion does not waive failed/missing checks.

## Handoff

Local uncommitted branch `chore/public-readiness-review`; review, artifact content inspection and local quality checks completed. The count gap and owner identity/public-artifact/protection decisions keep public transition on HOLD. Repository stays private. No commit/push/merge, history rewrite, remote deletion or publication performed. No next product task was started.
