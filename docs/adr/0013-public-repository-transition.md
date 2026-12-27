# ADR-0013: Prepare a reviewed public repository transition

Date: 2026-12-27. Status: active — public visibility verified, live `main` branch protection configured and verified, and public integration guard + `public-native-development` artifact verifier activated on 2026-12-27 per explicit owner authorization. Maintenance follow-up to JWD-117/JWD-118 and ADR-0009/ADR-0011.

Operational follow-up: GitHub confirmed public visibility after the owner's direct request. The final preflight found unchanged refs/workflow attempts and 18/18 retained artifacts, all previously inspected. The private integration approval is suspended; branch protection and the public guard/artifact implementation are pending. The preparation decision below retains its original scope and does not claim those controls were configured.

## Context

The owner reported exhausted Actions compute and requested a review of Git history, logs and artifacts, plus an integration-policy update. GitHub documents free standard hosted compute for public repositories, including standard Windows runners. Public visibility also exposes existing source/history and Actions history/logs; signed-in readers can download retained artifacts. The review therefore covers existing material rather than treating visibility as a billing-only toggle.

The [review record](../evidence/PUBLIC_VISIBILITY_REVIEW.md) records the exact inspected base, coverage, personal information and unresolved gaps. It is a point-in-time assessment, not a guarantee that no private information exists. Raw downloads and matched values stay in ignored local output; discovered credentials must never be copied into tracked evidence.

## Decision

Keep ADR-0009's existing private, single-owner approval and its original dates active. Add an explicitly inactive `publicTransition` to [.github/integration-policy.json](../../.github/integration-policy.json). The live integration guard now checks repository identity, private visibility and default branch, and zero repository variables as well as secrets/environments. Previously, the policy named a private scope without checking live visibility. A public repository cannot use the old approval merely by changing its scope string.

Prepare the [public transition runbook](../PUBLIC_REPOSITORY_TRANSITION.md). Public hosting makes main branch protection available on GitHub Free, so prefer server-required PRs and exact Actions checks, strict up-to-date checks, administrator enforcement, no force pushes/deletion and resolved conversations. Zero required independent approvals is deliberate for a sole owner: owner review remains required, but self-review is not represented as independent approval. Actual live settings and check sources must be verified; this document configures none.

Before any separately authorized transition, the owner must resolve/accept the specific privacy disclosures and coverage gaps, approve public visibility and hosted settings, and decide whether unsigned development EXEs may be public downloads. ADR-0011's private transfer approval does not authorize public transfer. Update the artifact purpose/verifier/workflow policy together if public transfer is approved. Resume integration only under the subsequently reviewed public policy and executable guard; do not weaken the old gate to work around a quota failure.

## Alternatives and consequences

Keeping the repository private preserves current visibility but does not restore compute allowance. Waiting for renewal or buying compute are separate owner decisions. Silently extending the private exception to public hosting ignores a changed exposure model and newly available protection. Rewriting published Git history or deleting remote logs/artifacts would be destructive remediation and is outside this review authorization. Removing a current file does not remove its historical versions or commit identities.

No task completion, old observation, approval date or Git identity is rewritten. The task list remains unchanged because this is the explicitly requested engineering-policy maintenance, rather than execution of the next product task. Commit/push/merge, repository publication, credential rotation and remote cleanup are not performed by this change.

## Verification and sources

The review record contains actual scan, inventory, visual-inspection and test results. Integration negative tests reject public/internal/unknown repository state and reject an unapproved public scope, while preserving the current private path. A public integration PASS or configured hosted protection is not claimed.

Official sources checked 2026-12-27: [Actions billing](https://docs.github.com/en/billing/concepts/product-billing/github-actions), [repository visibility](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/managing-repository-settings/setting-repository-visibility), [protected branch availability](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches), [artifact access](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts), and [secure workflow use](https://docs.github.com/en/actions/reference/security/secure-use). These explain platform behavior; the review's observations establish this repository's inspected state.
