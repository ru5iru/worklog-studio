# Public repository transition

Repository visibility changed to public on 2026-12-27 following the owner's direct request and was verified through GitHub's API. Final preflight found the same 46 branch refs and 164 workflow attempts; all 18 retained artifacts were already inspected, with reported/returned totals both 18. No branch-protection setting, source ref, workflow or artifact was changed by that operation.

Public protected integration was activated on 2026-12-27 per explicit owner authorization: GitHub `main` branch protection is live and read back (`strict=true`, four `github-actions` app `15368` contexts, `enforce_admins=true`, `required_approving_review_count=0`, `allow_force_pushes=false`, `allow_deletions=false`, `required_conversation_resolution=true`), `tools/check_integration.py` enforces live public visibility and branch protection, and `tools/package_native.py` / `tools/fetch_native.py` align artifact metadata to `public-native-development`. [ADR-0013](adr/0013-public-repository-transition.md), [.github/integration-policy.json](../.github/integration-policy.json), and the historical [privacy review](evidence/PUBLIC_VISIBILITY_REVIEW.md) describe the controls and review.

## Exposure and approval

Standard GitHub-hosted public-repository compute is free under GitHub's documented billing model; larger runners remain billed. This does not replenish private-repository allowance or guarantee unlimited concurrency/storage. Public visibility exposes source, reachable history, commit metadata, workflow history/logs and retained downloadable artifacts. Public copies/forks can outlive a later return to private visibility.

The review identifies existing commit identity and owner-name references in source, docs, screenshots and compiled metadata/UI. Do not change the owner's configured Git identity, rewrite history, delete branches/runs/artifacts or rotate credentials by implication. If real credential exposure is found, retain only redacted location evidence and follow [VULNERABILITY_MANAGEMENT.md](VULNERABILITY_MANAGEMENT.md); separate authorization is required for live credential/remote cleanup actions.

Repeat the review against final refs and all newly created logs/artifacts immediately before switching. Include all branches/tags and PR refs, each workflow attempt and every retained artifact/release asset. Reconcile pagination totals and per-run artifact inventories; inaccessible material and inconsistent totals are visible gaps. Do not infer that a masked log or zero scanner findings proves the absence of private information. Keep raw evidence, signed storage URLs, local data and the user-provided API collection outside Git; publish only sanitized review conclusions.

## Proposed main protection

After explicit authorization for visibility and hosted administration, configure and read back main protection before allowing further integration. GitHub Free supports protection on public repositories. The proposed settings are:

- Require pull requests and the owner’s explicit review/integration decision. Require zero independent approvals while there is only one maintainer; do not claim that the owner can independently approve their own PR.
- Require the branch to be up to date and all current job contexts: `docs-and-frontend`, `windows-native-test`, `windows-native-clippy`, `windows-native-build`. Existing successful runs were read back on 2026-12-27: all four exact names are emitted by `github-actions`, app ID `15368`. Reverify on the final candidate. A same-named external status is insufficient.
- Enforce requirements for administrators; disallow force pushes and branch deletion; require conversation resolution. An administrator can still change repository settings, which remains a documented limit.
- Replace ADR-0009's private direct-fast-forward path with the approved protected-PR path and extend the guard/tests to verify actual live enforcement. Do not simply broaden `approval_errors` to allow a public scope or record unobserved protection as PASS.

Retain exact-candidate tests/evidence and the separate owner integration decision. Re-run blocked workflows after the billing/visibility issue is resolved. No failed, skipped or missing check becomes acceptable solely because compute was exhausted. Any temporary deviation needs its own explicit owner decision and evidence.

## Workflows and development artifacts

Keep ordinary `pull_request` execution, deny-by-default/read-only job permissions, immutable reviewed action revisions and unpersisted checkout credentials. No `pull_request_target`/privileged workflow chaining, public-PR self-hosted runner, signing/release secrets or trusted artifact/cache consumer is approved. Review the hosted fork-workflow approval settings before enabling outside contributions. Adding collaborators, variables, secrets, environments or release authority requires a new access review.

The current ADR-0011 artifact is labelled `private-native-development`. The repository is now public, so a signed-in reader may download retained artifacts; the word "private" in metadata provides no access control. Before activating public integration, align packaging purpose, download verifier/tests, workflow policy and current documentation together; retain one-day retention, only the bounded EXE plus metadata, exact commit/run/hash validation, and no credentials, user databases, private worklogs, PDBs, workspace archives or signing/release consumer. Preserve the native build/runtime acceptance surface.

Review all existing retained downloads too. Expired artifacts that cannot be downloaded are not represented as inspected contents; confirm their expiry/access state. A private approval does not authorize public transfer of old or future artifacts. Public CI build output remains development evidence rather than a signed or accepted application release.

The current D-075 workflow runs tests, Clippy and the build in parallel. The build job can upload its artifact while the other jobs are still running, including a run that ultimately fails or is cancelled. The existing download verifier requires a successfully completed whole native workflow before accepting a runtime candidate; publication must not imply that every raw Actions download has passed all checks. Decide public transfer with this actual availability model in view, and keep release/signing consumption separate.

## Activation evidence

For public integration, verify reviewed exact refs, final inventory/scan results, live visibility and read-back protection/settings, and the exact successful candidate checks. Replace the suspended private scope only with that evidence and reviewed executable support. Until then, `check_integration.py` deliberately rejects a live public repository under ADR-0009. The visibility change does not configure branch protection or renew either historical policy date.

Official platform sources and their check date are listed in [ADR-0013](adr/0013-public-repository-transition.md).
