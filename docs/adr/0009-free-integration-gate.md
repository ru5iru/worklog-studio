# ADR-0009: Free integration gate for the private single-owner repository

Date: 2026-12-24. Status: accepted by owner on 2026-12-24. Task: JWD-117.

## Context

Read-only GitHub inspection found private main unprotected. Branch-protection/ruleset APIs return HTTP 403 requiring an upgrade or public visibility. The owner requested free controls and authorized JWD-117 implementation/commit/push/merge; its explicit gate separately requires an approved alternative when a required hosted capability is unavailable. No upgrade, public visibility or remote administration is authorized by this proposal.

## Decision

Use the scoped process and real checks in [ENGINEERING_SECURITY.md](../ENGINEERING_SECURITY.md): owner reviews each exact candidate and authorizes integration; read-only immutable-action workflows run the guard/negative tests; [check_integration.py](../../tools/check_integration.py) validates clean exact commit/base/prerequisites, current single-owner/no-secret environment, valid approval and exact-candidate successful hosted checks. Only then perform an authorized fast-forward/non-force push.

The owner explicitly answered yes to the approval question identifying this free gate, its administrator-bypass limit, review due 2027-01-17 and expiry 2027-01-24. The [approval record](../../.github/integration-policy.json) records that scoped decision on 2026-12-24. The guard fails from review due date and on scope changes. These specific dates are not a general support/remediation commitment. This approval accepts the alternative; it does not establish hosted protection, account MFA/recovery verification or independent review.

## Alternatives and consequences

2026-12-27 follow-up: [ADR-0013](0013-public-repository-transition.md) prepares a possible public transition without changing this private approval or its dates. The live guard now verifies private visibility/identity/default branch and zero variables. Public integration requires a separately reviewed protected-main policy and actual hosted evidence; changing visibility invalidates this path.

Paid protected private hosting would provide stronger server enforcement but adds unapproved cost. Making the repository public changes its visibility without authorization. Silently treating an unavailable check as PASS defeats the accepted security criteria. The proposed free controls reduce mistakes and make exact evidence repeatable, but an admin can bypass/alter them or directly push; independent review and server prevention are not claimed.

Re-review on due date, collaborator/credential/environment/authority changes and before signing/public release. Missing, stale or out-of-scope approval blocks integration; no broader exception or paid action is inferred. JWD-124 will own continuing policy and finding handling.

## Verification

Workflow positive/negative tests and integration evidence/expiry/identity tests use synthetic inputs, without real secrets. The local guard and real hosted candidate run must pass, and actual remote observations remain linked separately. The review commit 706df80 passed hosted baseline run 51604212997; final integration still requires a clean completed candidate and successful hosted evidence for that exact commit, followed by the live integration guard. The owner's alternative approval does not replace those checks.
