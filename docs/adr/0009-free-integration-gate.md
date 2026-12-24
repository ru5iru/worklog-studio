# ADR-0009: Free integration gate for the private single-owner repository

Date: 2026-12-24. Status: proposed; owner approval required. Task: JWD-117.

## Context

Read-only GitHub inspection found private main unprotected. Branch-protection/ruleset APIs return HTTP 403 requiring an upgrade or public visibility. The owner requested free controls and authorized JWD-117 implementation/commit/push/merge; its explicit gate separately requires an approved alternative when a required hosted capability is unavailable. No upgrade, public visibility or remote administration is authorized by this proposal.

## Proposed decision

Use the scoped process and real checks in [ENGINEERING_SECURITY.md](../ENGINEERING_SECURITY.md): owner reviews each exact candidate and authorizes integration; read-only immutable-action workflows run the guard/negative tests; [check_integration.py](../../tools/check_integration.py) validates clean exact commit/base/prerequisites, current single-owner/no-secret environment, valid approval and exact-candidate successful hosted checks. Only then perform an authorized fast-forward/non-force push.

The [approval record](../../.github/integration-policy.json) is pending, with proposed review 2027-01-17 and expiry 2027-01-24. The guard fails from review due date and on scope changes. These are proposed specific review dates, not a general support/remediation commitment. No implementation or check can supply owner approval automatically.

## Alternatives and consequences

Paid protected private hosting would provide stronger server enforcement but adds unapproved cost. Making the repository public changes its visibility without authorization. Silently treating an unavailable check as PASS defeats the accepted security criteria. The proposed free controls reduce mistakes and make exact evidence repeatable, but an admin can bypass/alter them or directly push; independent review and server prevention are not claimed.

Re-review on due date, collaborator/credential/environment/authority changes and before signing/public release. If not accepted, keep JWD-117 incomplete and do not merge it; no exception or paid action is inferred. JWD-124 will own continuing policy and finding handling.

## Verification

Workflow positive/negative tests and integration evidence/expiry/identity tests use synthetic inputs, without real secrets. The local guard and real hosted candidate run must pass, and actual remote observations remain linked separately. Full current-task positive integration evidence can only occur after the owner approves the alternative and a clean completed candidate is pushed; it must never be fabricated ahead of that gate.
