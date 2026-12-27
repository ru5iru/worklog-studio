"""Read-only free integration guard. It does not approve, merge or push a change."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from datetime import date
from urllib.error import HTTPError, URLError
from urllib.parse import urlencode
from urllib.request import HTTPRedirectHandler, Request, build_opener

ROOT = Path(__file__).resolve().parents[1]
REPOSITORY = 'ru5iru/worklog-studio'
WORKFLOW = '.github/workflows/baseline-quality.yml'
NATIVE_WORKFLOW = '.github/workflows/native-readiness.yml'
REQUIRED_WORKFLOWS = (WORKFLOW, NATIVE_WORKFLOW)
REQUIRED_CHECK_CONTEXTS = (
    'docs-and-frontend',
    'windows-native-test',
    'windows-native-clippy',
    'windows-native-build',
)
GITHUB_ACTIONS_APP_ID = 15368
SHA = re.compile(r'[a-f0-9]{40}')
TASK_ID = re.compile(r'JWD-\d{3,}')
MAX_BATCH_TASKS = 10


def git(*args):
    result = subprocess.run(['git', *args], cwd=ROOT, capture_output=True, text=True,
                            encoding='utf-8', timeout=20)
    if result.returncode:
        raise ValueError('Required local Git query failed; no action taken.')
    return result.stdout.strip()


def normalize_tasks(task_or_tasks):
    if isinstance(task_or_tasks, str):
        items = [part.strip() for part in task_or_tasks.split(',') if part.strip()]
    elif isinstance(task_or_tasks, (list, tuple)):
        items = [str(part).strip() for part in task_or_tasks]
    else:
        return None
    if not items or len(items) > MAX_BATCH_TASKS:
        return None
    if len(set(items)) != len(items):
        return None
    if any(not TASK_ID.fullmatch(item) for item in items):
        return None
    return items


def local_errors(candidate, base, task):
    errors = []
    tasks = normalize_tasks(task)
    if not SHA.fullmatch(candidate) or not SHA.fullmatch(base) or not tasks:
        return ['Require full lowercase commit SHAs and 1..=10 unique valid JWD task IDs.']
    if candidate == base:
        return ['Candidate must advance the accepted base.']
    if git('status', '--porcelain'):
        errors.append('Working tree/index must be clean.')
    if git('rev-parse', 'HEAD') != candidate:
        errors.append('HEAD is not the reviewed candidate.')
    if git('rev-parse', 'main') != base or git('rev-parse', 'origin/main') != base:
        errors.append('Local/remote-tracking main does not match the reviewed base; fetch and inspect.')
    relation = subprocess.run(['git', 'merge-base', '--is-ancestor', base, candidate], cwd=ROOT,
                              capture_output=True, timeout=20)
    if relation.returncode:
        errors.append('Fast-forward ancestry not established.')
    proposed = json.loads(git('show', candidate + ':docs/TASKS.json'))
    accepted = json.loads(git('show', base + ':docs/TASKS.json'))
    proposed_map = {item['id']: item for item in proposed['tasks']}
    prior = {item['id']: item for item in accepted['tasks']}
    satisfied = {tid for tid, item in prior.items() if item.get('status') == 'DONE'}
    for tid in tasks:
        active = proposed_map.get(tid)
        if not active or active['status'] != 'DONE':
            errors.append(f'Candidate task {tid} is not locally DONE.')
        elif prior.get(tid, {}).get('status') == 'DONE':
            errors.append(f'Selected task {tid} was already DONE on the accepted base.')
        elif any(dep not in satisfied for dep in active['dependsOn']):
            errors.append(f'A prerequisite for {tid} is not DONE on the accepted base or earlier in the ordered batch.')
        else:
            satisfied.add(tid)
    return errors


def ci_errors(payload, candidate, workflow=WORKFLOW):
    if not isinstance(payload, dict) or not isinstance(payload.get('workflow_runs'), list):
        return ['Invalid workflow evidence.']
    runs = payload['workflow_runs']
    if any(not isinstance(run, dict) or not isinstance(run.get('head_repository'), dict) or
           not isinstance(run.get('path'), str) or type(run.get('id')) is not int or run['id'] <= 0 or
           type(run.get('run_attempt')) is not int for run in runs):
        return ['Invalid workflow run metadata.']
    total = payload.get('total_count')
    if not isinstance(total, int) or total != len(runs) or total > 100:
        return ['Workflow evidence is incomplete or exceeds its bound.']
    matching = [run for run in runs if run.get('head_sha') == candidate and
                run.get('head_repository', {}).get('full_name') == REPOSITORY and
                run.get('path', '').split('@')[0] == workflow and run.get('event') == 'push']
    if not matching:
        return ['No push workflow evidence for this exact candidate/repository/path.']
    latest = max(matching, key=lambda run: (run.get('id', 0), run.get('run_attempt', 0)))
    if latest.get('status') != 'completed' or latest.get('conclusion') != 'success':
        return ['Latest exact-candidate workflow is not completed successfully.']
    return []


def required_ci_errors(evidence, candidate):
    errors = []
    for workflow in REQUIRED_WORKFLOWS:
        errors.extend(workflow + ': ' + message for message in ci_errors(evidence.get(workflow), candidate, workflow))
    return errors


def approval_errors(policy, today=None):
    today = today or date.today()
    try:
        if policy.get('status') != 'owner-approved-public-protected' or policy.get('approvedBy') != 'ru5iru':
            return ['Public protected integration policy still needs explicit owner approval.']
        review = date.fromisoformat(policy['reviewOn'])
        expiry = date.fromisoformat(policy['expiresOn'])
        if today >= review or review >= expiry:
            return ['Integration policy review is due/expired; obtain a fresh owner decision.']
        if policy.get('scope') != 'single-owner-public-protected-pre-release':
            return ['Integration policy scope is not reviewed.']
        transition = policy.get('publicTransition')
        if not isinstance(transition, dict) or transition.get('status') != 'active':
            return ['Public transition is not active in integration policy.']
        return []
    except (KeyError, TypeError, ValueError):
        return ['Integration policy approval dates are invalid/missing.']


def repository_scope_errors(repository):
    """Verify live public repository identity and default branch per ADR-0013."""
    if (not isinstance(repository, dict) or
        repository.get('full_name') != REPOSITORY or
        repository.get('private') is not False or
        repository.get('visibility') != 'public' or
        repository.get('default_branch') != 'main'):
        return ['Live repository identity/visibility/default branch is outside the approved public scope.']
    return []


def branch_protection_errors(protection):
    """Verify live server-enforced main branch protection matches ADR-0013."""
    if not isinstance(protection, dict):
        return ['Live main branch protection metadata is missing/invalid.']
    checks_cfg = protection.get('required_status_checks')
    if not isinstance(checks_cfg, dict) or checks_cfg.get('strict') is not True:
        return ['Live main protection must require up-to-date branches (strict=true).']
    raw_checks = checks_cfg.get('checks')
    if not isinstance(raw_checks, list):
        return ['Live main protection required status checks are missing.']
    found = {(c.get('context'), c.get('app_id')) for c in raw_checks if isinstance(c, dict)}
    for ctx in REQUIRED_CHECK_CONTEXTS:
        if (ctx, GITHUB_ACTIONS_APP_ID) not in found:
            return [f'Live main protection missing required GitHub Actions check: {ctx} (app_id={GITHUB_ACTIONS_APP_ID}).']
    if not isinstance(protection.get('required_pull_request_reviews'), dict):
        return ['Live main protection must require pull requests.']
    if (protection.get('enforce_admins') or {}).get('enabled') is not True:
        return ['Live main protection must enforce rules for administrators.']
    if (protection.get('allow_force_pushes') or {}).get('enabled') is not False:
        return ['Live main protection must disallow force pushes.']
    if (protection.get('allow_deletions') or {}).get('enabled') is not False:
        return ['Live main protection must disallow branch deletion.']
    if (protection.get('required_conversation_resolution') or {}).get('enabled') is not True:
        return ['Live main protection must require conversation resolution.']
    return []


class NoRedirect(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        return None


def github_errors(candidate, base):
    # Existing encrypted Git credentials are read only into this process. Nothing
    # is sent to a shell, command argument, environment variable, file or log.
    settings = os.environ.copy()
    settings.update(GIT_TERMINAL_PROMPT='0', GCM_INTERACTIVE='never')
    result = subprocess.run(['git', 'credential', 'fill'], cwd=ROOT, env=settings,
        input='protocol=https\nhost=github.com\npath=' + REPOSITORY + '.git\n\n',
        capture_output=True, text=True, timeout=25)
    credential = dict(line.split('=', 1) for line in result.stdout.splitlines() if '=' in line).get('password')
    if result.returncode or not credential:
        return ['Existing noninteractive GitHub credential unavailable.']
    opener = build_opener(NoRedirect())

    def read(path):
        req = Request('https://api.github.com/repos/' + REPOSITORY + path,
            headers={'Accept': 'application/vnd.github+json', 'User-Agent': 'WorklogStudio-IntegrationGuard',
                     'Authorization': 'Bearer ' + credential})
        with opener.open(req, timeout=20) as response:
            raw = response.read(2 * 1024 * 1024 + 1)
        if len(raw) > 2 * 1024 * 1024:
            raise ValueError('GitHub evidence response exceeds bound.')
        return json.loads(raw)

    scope_errors = repository_scope_errors(read(''))
    if scope_errors:
        return scope_errors
    prot_errors = branch_protection_errors(read('/branches/main/protection'))
    if prot_errors:
        return prot_errors
    branch = read('/branches/main')
    if branch.get('commit', {}).get('sha') != base:
        return ['Live remote main changed; fetch, inspect and review the new base.']
    collaborators = read('/collaborators?per_page=100')
    if not isinstance(collaborators, list) or len(collaborators) != 1 or collaborators[0].get('login') != 'ru5iru':
        return ['Collaborator/access scope changed; review the integration alternative.']
    if (read('/actions/secrets').get('total_count') != 0 or
        read('/actions/variables').get('total_count') != 0 or
        read('/environments').get('total_count') != 0):
        return ['Secrets/variables/environments scope changed; review data and release isolation before integration.']
    query = urlencode({'head_sha': candidate, 'per_page': 100})
    evidence = {workflow: read('/actions/workflows/' + workflow.rsplit('/', 1)[-1] + '/runs?' + query)
                for workflow in REQUIRED_WORKFLOWS}
    return required_ci_errors(evidence, candidate)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', required=True)
    parser.add_argument('--base', required=True)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument('--task', help='Single JWD task ID')
    group.add_argument('--tasks', help='Ordered comma-separated JWD task IDs for an owner-approved batch (D-075)')
    parser.add_argument('--github', action='store_true', help='Read live remote main and exact-candidate CI using existing Git credentials')
    args = parser.parse_args()
    target = args.task if args.task else args.tasks
    try:
        policy = json.loads((ROOT / '.github/integration-policy.json').read_text(encoding='utf-8'))
        errors = approval_errors(policy)
        errors += local_errors(args.candidate, args.base, target)
        if not errors and args.github:
            errors += github_errors(args.candidate, args.base)
        elif not args.github:
            errors.append('Live GitHub verification not requested; full integration gate did not pass.')
    except (ValueError, KeyError, TypeError, HTTPError, URLError, OSError, subprocess.SubprocessError):
        errors = ['Integration evidence unavailable/invalid; no merge or push performed.']
    for error in errors:
        print('BLOCKED: ' + error)
    if not errors:
        print('PASS: exact candidate/base, clean state, accepted prerequisites and live hosted CI. Owner approval remains separately required; no merge/push performed.')
    return 1 if errors else 0


if __name__ == '__main__':
    raise SystemExit(main())
