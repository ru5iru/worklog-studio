# Git workflow

The owner integrated the diagram and SSDLC planning revisions into main at c66c6c4 before starting JWD-115 on task/jwd-115-security-requirements. The task candidate remains separate from accepted main until owner-authorized integration. Existing local/tracking history does not prove hosted protections or a new CI result. A task start does not grant ongoing commit/push/merge authorization.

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
