# Engineering and repository security

Date: 2026-12-24. Task: JWD-117. Accepted input: main at c7cd13f, including JWD-115. Apply SEC-17 and the acceptance rules in [SECURITY_REQUIREMENTS.md](SECURITY_REQUIREMENTS.md). This document distinguishes implemented repository controls, read-only remote observations and the scoped free alternative explicitly approved by the owner on 2026-12-24.

## Actual scope

The two current GitHub Actions workflows run on ephemeral `windows-2025` hosted runners. Workflow default permissions are empty; each job grants only `contents: read`. Neither job has a deployment environment, signing/publishing identity, secret reference, shared workflow cache or release/signing authority. ADR-0011 adds one explicitly owner-approved private development artifact transfer after native checks; see the bounded exception below. Checkout does not persist its token. Bun's executable cache and Node's package-manager cache are explicitly disabled; there is no configured Python dependency cache. Hosted/preinstalled tool caches and the runner image are platform-managed, not an immutable reproducible build promise.

Both workflows run for push, ordinary pull_request and manual dispatch. It never uses pull_request_target, workflow_run, inherited secrets or privileged downstream jobs. A reviewed concurrency group cancels superseded work and each job has a bounded timeout (20 minutes docs/frontend; 45 minutes native). Repository code executes only within that read-only untrusted-job boundary. Ordinary PR execution is not trusted as release/signing execution. Keep future privileged jobs separate and owner-approved; never consume an untrusted job's cache/artifact as trusted release input without a reviewed design.

JWD-001 activates the native workflow with a real Cargo-generated lock, actual MSVC/SDK compile-link-run probe, locked tests/Clippy and unbundled desktop build. The owner approved Windows CI as build host and this PC as runtime client on 2026-12-25 in [ADR-0011](adr/0011-ci-build-and-local-runtime.md). Real run/runtime results live in [JWD-001 evidence](evidence/JWD-001.md); workflow configuration itself is not acceptance. No product feature or release is added.

## Action and runtime provenance

The machine-readable [action inventory](../tools/ci-actions.json) records exact commits, human version labels, official source/license links and reviewed action-metadata hashes. Official release tags were resolved through the GitHub API on 2026-12-24, then action metadata and licenses were read at those commits. Human labels are explanatory; workflows execute full SHA references. The five JavaScript actions use Node 24 internally; the Rust action is composite. Hosted compatibility must be demonstrated by the actual baseline run, not inferred from this table.

| Action | Reviewed label | Immutable commit | License |
| --- | --- | --- | --- |
| actions/checkout | v7.0.1 | 3d3c42e5aac5ba805825da76410c181273ba90b1 | MIT |
| actions/setup-python | v7.1.0 | 6d4fd22b20465ccc0f7354476588e8df7c9ca0e0 | MIT |
| actions/setup-node | v7.2.0 | 8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce | MIT |
| oven-sh/setup-bun | v2.2.0 | 0c5077e51419868618aeaa5fe8019c62421857d6 | MIT |
| dtolnay/rust-toolchain | stable snapshot, 2026-12-10 | e3de266d830a87de7ef0d2a8fd0427848d6e58f1 | MIT |
| actions/upload-artifact | v7.0.2, reviewed 2026-12-25 | cf430e030ddbb5b0abf93d22962f4752f3646cd9 | MIT |

Runtime inputs are Python 3.13.14, Node 22.22.1, Bun 1.4.4 and, in the automatic native workflow, Rust 1.100.1 with rustfmt/Clippy. Normal frontend installation remains `bun install --frozen-lockfile --ignore-scripts`; native commands remain locked. No new package or global tool was installed. Bun 1.4.4's locally verified `Bun.YAML.parse` supplies workflow parsing without another dependency.

Pinning fixes which action source is selected; it does not audit every bundled dependency, freeze downloaded installers/runner image, certify vendor security or prove byte-for-byte reproducibility. Future pin updates require official provenance/license/compatibility review, inventory/policy updates, negative tests and an exact-commit hosted run. Native installer/download behavior remains part of JWD-001/JWD-047/JWD-122 verification.

## Local and CI workflow guard

`bun run check:workflows` parses the real YAML and applies [check-workflows.ts](../tools/check-workflows.ts). It permits exactly the two reviewed workflow/job/event profiles, their hosted runner/timeouts, deny-by-default/read-only permissions, reviewed immutable actions and exact restricted setup inputs. It rejects extra workflows/jobs, reusable/privileged execution, secrets/environments, shared-cache actions and artifact actions outside the exact ADR-0011 native upload profile, persisted checkout credentials, expression interpolation outside the reviewed concurrency keys, conditional bypass fields, parse errors and oversized inputs. This is a deliberately narrow policy, not a general GitHub Actions linter or shell security proof.

`bun run test:workflows` exercises the 20 current allowed/denied cases in [check-workflows.test.ts](../tools/check-workflows.test.ts). The untrusted-expression/command canary is parsed but never executed and creates no marker file. `bun run check` runs the workflow guard/tests, `bun run check:secrets` (pinned Gitleaks v8.30.1 per-change scan; see [SECRET_DETECTION.md](SECRET_DETECTION.md)), and then the existing repository/Python (including `tools/test_secrets.py`)/IPC/TypeScript/frontend gates. A failing/unavailable guard or scanner exits nonzero; it never becomes a clean scan result. Scripts themselves remain untrusted reviewed repository code, with no privileged secrets; this guard cannot replace owner review of its own modifications.

## Observed hosted settings

Read-only authenticated GitHub API observations on 2026-12-24 are retained in [the sanitized snapshot](evidence/JWD-117-repository-observation.json). The existing Git credential was used only in process memory; no token, secret/variable name/value, recovery code or private provider content was recorded.

| Surface | Observed response | Meaning / limit |
| --- | --- | --- |
| Repository/default branch | Private ru5iru/worklog-studio; main | No visibility or ownership change performed. |
| main | protected=false; commit c7cd13f61644d7ac41ae3d9337b7179133d21ea8 | No server-enforced branch/review/check gate was observed. |
| Branch protection and rulesets | Both APIs HTTP 403 requiring GitHub Pro or public visibility | Required platform capability is unavailable for the observed private setup; not a permission/CI PASS or an instruction to spend money/change visibility. |
| Actions policy | Enabled, allowed_actions=all, sha_pinning_required=false | Repo-wide action restriction/pin enforcement was not configured; local/CI policy adds reviewed checks, not a remote setting. |
| Default workflow token | read; workflows cannot approve pull-request reviews | Observed API setting, with stricter per-workflow/job permissions in the candidate. |
| Collaborators | One returned account, ru5iru, admin | Current single-owner scope; no collaborator/access/recovery setting changed. |
| Repository secrets/variables and environments | Counts 0 / 0 / 0 | No repository signing secret or protected release environment exists. Account/org-level security and external credential stores were not audited. |
| Account MFA/recovery | API did not expose usable verification | Unknown, not disabled or verified. Owner is responsible for checking MFA, protected recovery material and recovery access privately; never put codes in Git/evidence. |

This snapshot does not remain current automatically. Recheck on integration and whenever access, credentials, workflow authority or distribution changes. A private repository is not an authentication or secrecy boundary against its own write/admin users.

## Owner-approved free integration alternative

2026-12-27 maintenance: the repository is now public following the requested [privacy review](evidence/PUBLIC_VISIBILITY_REVIEW.md); see [ADR-0013](adr/0013-public-repository-transition.md) and [PUBLIC_REPOSITORY_TRANSITION.md](PUBLIC_REPOSITORY_TRANSITION.md). The private approval is suspended as out of scope, with its original dates preserved. The guard verifies live repository identity, private visibility/default branch and zero repository variables; public/unknown scope fails before CI evidence can authorize the old path. Public integration still requires observed protected-main settings, aligned public artifact handling and reviewed executable guard support. The visibility operation configured no protection and changed no refs.

**Approval: explicitly accepted by ru5iru on 2026-12-24.** See [ADR-0009](adr/0009-free-integration-gate.md) and [the policy record](../.github/integration-policy.json). The owner answered yes to the specific approval question identifying the free gate, administrator-bypass risk and review/expiry dates. This satisfies JWD-117's alternative-control decision, separately from task/Git permission. It does not approve remote administration or establish server enforcement.

The approved alternative is limited to current **single-owner, private, pre-release development**:

1. The owner reviews the exact diff, workflow/policy changes and task evidence and explicitly authorizes integration. An assistant/check cannot approve itself. No force push, reset, bypass or branch deletion is introduced.
2. Run `bun run check` and the normal brownfield checker on the candidate; update the complete task record. Commit/push only the authorized task branch.
3. Fetch/inspect main and run `python tools/check_integration.py --candidate <full-sha> --base <full-reviewed-main-sha> --task JWD-NNN --github`. The guard requires a clean index/tree, matching HEAD/main/origin-main, fast-forward ancestry, the selected task newly DONE and its prerequisites DONE on the accepted base.
4. The guard checks live repository identity/private visibility/default branch, remote main and both workflows' complete bounded run evidence for the exact candidate/repository/workflow path. The latest matching push run must be completed/successful; an older success cannot hide a later failure/pending run. Missing credentials/API/evidence or incomplete results fail visibly. It also rejects changed collaborator scope, added repository variables/secrets/environments and missing/expired alternative approval.
5. Only with explicit owner authorization and a passing gate, fast-forward main and use a normal non-force push. Verify both remote refs and clean state afterwards. A concurrent remote change makes the normal push fail; fetch/review again rather than forcing it.

Approved review date: **2027-01-17**; expiry: **2027-01-24**. The executable gate blocks from the review date until the owner renews/replaces the decision. Re-evaluate earlier before adding collaborators, credentials/environments, privileged cache/artifact consumers or release/signing workflows. The [JWD-124 policy](VULNERABILITY_MANAGEMENT.md), separately accepted by the owner on 2026-12-24, covers general findings/exceptions; these existing dates apply only to this concrete alternative and are not renewed by that task.

Residual risk: this is an owner-run process, **not server-enforced branch protection**. An admin can bypass scripts, alter the policy or push directly; no independent reviewer is invented. Upgrading/changing visibility, enforcing hosted settings or changing account controls requires separate explicit authorization. If approval is withdrawn, due or out of scope, retain the affected task IN_PROGRESS/BLOCKED and its implementation branch; do not silently mark acceptance or merge.

The integration command reads an existing Git credential using its helper without echo/persistence and sends it only to the fixed GitHub API origin with redirects disabled. It does not write settings, approve reviews, merge, push, publish or contact others. GitHub workflow evidence is not proof of native/app security or independent human approval.

## Maintainer, release and recovery responsibilities

- ru5iru currently owns repository review, access/recovery checks and exact integration decisions. Verify MFA and a usable privately protected recovery route; review/revoke stale local/remote credentials when authorized, without storing them in docs or logs. No MFA/recovery claim is made by this task.
- Use the existing configured Git identity and OS/Git credential storage. Never place Git/Jira tokens or signing material in workflow inputs, source/history, fixtures, uploaded artifacts or tool output. This task performs no Jira calls or credential rotation.
- No signing/release workflow or credential exists here. Before enabling one, the owner chooses the distribution/trust policy; restrict its identities/secrets/environments to reviewed trusted execution and separately authorized actions. Do not turn a pull-request build into a signing job. JWD-047/JWD-049/JWD-122/JWD-123/JWD-125 own release/security/support evidence.
- Checks are requirements-driven engineering controls; JWD-118/119/120 still own secret/source/dependency scanning and JWD-121 native abuse tests. No vulnerability-free or full supply-chain audit claim follows from this task.

## Sources and maintenance

Official sources checked 2026-12-24: GitHub [secure workflow use](https://docs.github.com/en/actions/reference/security/secure-use), [workflow permissions/events](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax), [branch protection availability](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-protected-branches/about-protected-branches) and Bun [YAML support](https://bun.sh/docs/runtime/yaml). Action-specific official source/license links are pinned in the inventory. These sources explain the controls and availability; the observed snapshot and real tests establish this repository's actual results.

Update this document, the action inventory, guard/tests, relevant diagrams when they exist and the task record whenever authority or workflow behavior changes. Keep historical observations labelled and re-verify live settings; do not rewrite past evidence as if new enforcement existed then.

## JWD-001 private development artifact exception

The owner approved ADR-0011 on 2026-12-25. Only the native workflow may upload `target/readiness-artifact/*`, after every required native command succeeds. The packager permits only the starter EXE and bounded JSON commit/run/input/executable digests; the pinned upload step requires one-day retention, no hidden files, no overwrite and no compression. There is no privileged downstream consumer, release, signing, workspace archive or shared cache. The baseline workflow still forbids artifact actions. Workflow negative tests reject broadened paths, retention, hidden files, missing commands and manual-only native execution.

[fetch_native.py](../tools/fetch_native.py) verifies the authenticated exact repository/workflow/run/commit, one unexpired artifact, archive digest, bounded flat regular files and executable/input hashes before saving to a fresh ignored directory. It forwards no GitHub credential to signed storage, persists no signed URL and never executes a download. [NATIVE_READINESS.md](NATIVE_READINESS.md) defines the subsequent actual local WebView2/IPC surface. The integration guard requires both exact-candidate push workflows; prior ADR-0009 approval/review/expiry dates and administrator-bypass limits are unchanged. Artifact identity is not an independent source audit, publisher signature or reproducibility guarantee.

## JWD-120 dependency gate

[DEPENDENCY_SECURITY.md](DEPENDENCY_SECURITY.md) defines the live Cargo/Bun gate in local `bun run check` and both read-only CI workflows. Native CI additionally runs isolated safe/unsafe metadata probes before native checks. Official cargo-audit 0.23.0 is archive/binary SHA-256 pinned; Bun remains 1.4.4. No action pin, product dependency, cache/signing authority, workflow event or remote setting changes. The workflow guard now requires the baseline's three exact ordered commands and both native dependency commands; 20 workflow tests/30 assertions cover allowed/denied profiles. Known findings exit 1; stale/invalid/unsupported/tool failures exit 2; neither is a clean scan.

RustSec's current Git snapshot is fetched for local graph matching; Bun discloses only the approved public npm package names/versions to the official advisory service. Unknown scopes/sources fail before disclosure. No private source/credential/worklog/report upload or scheduled monitoring is configured. Raw source/query recency, exact lock hashes, complete lock counts and explicit runtime/opaque-code/yank exclusions remain visible. New findings and time-bound exact exceptions follow JWD-124; the default live exception list is empty. This gate does not establish independent review, platform security or a release SBOM.
