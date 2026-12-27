# Git workflow

Accepted input for JWD-117 is main at c7cd13f, including owner-integrated JWD-115. The owner authorized JWD-117 execution, commit, push and merge, then explicitly approved ADR-0009's scoped free alternative and dates on 2026-12-24. This separate decision addresses the unavailable private-repository protection capability; it does not authorize changing hosted settings. Historical task evidence retains its capture-time state.

## Branch and review

Use accepted main as the baseline, not a direct development work area. Inspect `git status --short --branch`, current branch, history and diff. Preserve owner changes; do not auto-stash, hard reset, clean, force-push or rewrite published history. Branch `task/jwd-NNN-short-description` for one eligible task. A conflicting dirty tree or changed accepted base requires resolution, not guessed acceptance.

Keep one coherent task change with code, tests, design updates and engineering record. Stage explicit paths; review `git diff --cached` and `git diff --cached --check`. Local task commits require authorization. Creating the requested starter authorizes its initial local baseline commit; it does not grant ongoing remote actions.

Conventional Commits 1.0.0: `type(scope): imperative description`, preferably at most 72 subject characters; body explains why and ends with a separate `Task: JWD-NNN` trailer. Types include feat/fix/docs/test/refactor/perf/build/ci/style/chore/revert. Approved breaking changes use `!` or a BREAKING CHANGE footer plus migration notes. Baseline commit may omit a task trailer.

## Integration and acceptance

Owner reviews an exact candidate SHA plus green required checks on that SHA, or explicitly accepts a documented local-only gate. New changes invalidate old approval. Never insert a future review claim in the task record; merged PR/accepted integration history or a separate owner-approved acceptance note is evidence. No dependent task begins before that evidence exists on accepted main.

Push, PR creation, merge, branch deletion, protection changes and publication each need authorization. If approved, use the owner-selected merge policy; a fast-forward requires unchanged main and no divergence. The owner may prefer squash while preserving the Conventional Commit and task trailer. Do not merge automatically.

## Identity and rollback

Use the owner's existing configured Git identity for author and committer. Do not supply an agent, role or placeholder identity through command flags, environment variables, co-author trailers or repository/global configuration. Do not change the configured identity unless the owner explicitly asks. If identity is missing, ask the owner for the intended identity instead of inventing one. The owner explicitly requested correction of the initial local baseline commits to their existing configured identity on 2026-12-23.

Rollback accepted work with a reviewed revert/corrective task. Consider database version/backups and compatible binaries; reverting code does not undo committed Jira mutations or guarantee database downgrade. Re-test the real entry point and record the recovery. No destructive history reset.

## Planned engineering security

[SSDLC_PLAN.md](SSDLC_PLAN.md) JWD-117 verifies workflow/repository/release-access controls, and JWD-118/119/120 establish secret/source/dependency checks with JWD-124 finding rules. These tasks do not authorize remote administrative changes by implication; required protections or owner-approved equivalents need actual evidence. Trusted signing/release jobs remain separate from untrusted change execution. Current planning does not change workflows/settings, create incidents or publish disclosures.

## Scoped free integration alternative

The repository is now public; [PUBLIC_REPOSITORY_TRANSITION.md](PUBLIC_REPOSITORY_TRANSITION.md) and [ADR-0013](adr/0013-public-repository-transition.md) distinguish completed visibility from pending integration controls. The private approval is suspended. The guard checks live repository identity/private visibility/default branch and zero variables as well as secrets/environments; the private exception cannot carry across a visibility change. Before public integration, refresh review coverage, configure/verify hosted protection and public artifact handling, and replace the suspended private path with the reviewed protected-PR path.

Read [ENGINEERING_SECURITY.md](ENGINEERING_SECURITY.md), [ADR-0009](adr/0009-free-integration-gate.md) and .github/integration-policy.json. The owner approved the alternative on 2026-12-24, with review due 2027-01-17 and expiry 2027-01-24. It does not enforce remote branch protection. While approval is current and within scope, run `python tools/check_integration.py --candidate <full-sha> --base <full-reviewed-main-sha> --task JWD-NNN --github` after pushing the reviewed task branch and before every authorized fast-forward/non-force main update. Missing/expired approval, dirty/wrong refs, changed visibility/access/variables/secrets/environments or incomplete/failing exact-candidate CI blocks the operation. ADR-0011 requires the latest successful push run of both baseline-quality.yml and native-readiness.yml for the same candidate; neither substitutes for the other. Native tasks additionally record actual local execution of the verified private native artifact per NATIVE_READINESS.md. The guard performs no merge or push; owner authorization remains separate. Re-review at the recorded due date and before authority/release changes.
