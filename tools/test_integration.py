import copy
import io
import json
import unittest
from unittest.mock import patch

from check_integration import (
    approval_errors,
    branch_protection_errors,
    ci_errors,
    github_errors,
    local_errors,
    required_ci_errors,
    repository_scope_errors,
    WORKFLOW,
    NATIVE_WORKFLOW,
)
from datetime import date


CANDIDATE = 'a' * 40
BASE = 'b' * 40


class IntegrationEvidenceTests(unittest.TestCase):
    def payload(self):
        return {'total_count': 1, 'workflow_runs': [{
            'id': 10, 'run_attempt': 1, 'head_sha': CANDIDATE,
            'head_repository': {'full_name': 'ru5iru/worklog-studio'},
            'path': '.github/workflows/baseline-quality.yml', 'event': 'push',
            'status': 'completed', 'conclusion': 'success'}]}

    def test_accept_exact_successful_evidence(self):
        self.assertEqual(ci_errors(self.payload(), CANDIDATE), [])

    def test_require_both_exact_successful_workflows(self):
        native = self.payload()
        native['workflow_runs'][0]['path'] = NATIVE_WORKFLOW
        evidence = {WORKFLOW: self.payload(), NATIVE_WORKFLOW: native}
        self.assertEqual(required_ci_errors(evidence, CANDIDATE), [])
        for conclusion in ('skipped', 'failure', 'cancelled', None):
            with self.subTest(conclusion=conclusion):
                changed = copy.deepcopy(evidence)
                changed[NATIVE_WORKFLOW]['workflow_runs'][0]['conclusion'] = conclusion
                self.assertTrue(required_ci_errors(changed, CANDIDATE))
        self.assertTrue(required_ci_errors({WORKFLOW: self.payload()}, CANDIDATE))
        self.assertTrue(required_ci_errors({WORKFLOW: self.payload(), NATIVE_WORKFLOW: self.payload()}, CANDIDATE))

    def test_deny_different_commit_repository_workflow_or_event(self):
        for key, value in [('head_sha', BASE), ('head_repository', {'full_name': 'synthetic/fork'}),
                           ('path', '.github/workflows/untrusted.yml'), ('event', 'pull_request_target')]:
            with self.subTest(key=key):
                data = self.payload(); data['workflow_runs'][0][key] = value
                self.assertTrue(ci_errors(data, CANDIDATE))

    def test_deny_latest_failure_even_with_earlier_success(self):
        data = self.payload(); newer = copy.deepcopy(data['workflow_runs'][0])
        newer.update(id=11, conclusion='failure'); data['workflow_runs'].append(newer); data['total_count'] = 2
        self.assertTrue(ci_errors(data, CANDIDATE))

    def test_deny_pending_cancelled_failed_or_incomplete_evidence(self):
        for status, conclusion in [('queued', None), ('in_progress', None), ('completed', 'cancelled'), ('completed', 'failure')]:
            data = self.payload(); data['workflow_runs'][0].update(status=status, conclusion=conclusion)
            self.assertTrue(ci_errors(data, CANDIDATE))
        data = self.payload(); data['total_count'] = 2
        self.assertTrue(ci_errors(data, CANDIDATE))
        self.assertTrue(ci_errors({}, CANDIDATE))

    def test_reject_option_injection_before_any_git_command(self):
        with patch('check_integration.git') as query:
            self.assertTrue(local_errors('--unsafe', BASE, 'JWD-117'))
            query.assert_not_called()

    def test_accept_only_scoped_current_owner_approval(self):
        policy = {
            'status': 'owner-approved-public-protected',
            'approvedBy': 'ru5iru',
            'scope': 'single-owner-public-protected-pre-release',
            'reviewOn': '2027-01-17',
            'expiresOn': '2027-01-24',
            'publicTransition': {'status': 'active'},
        }
        self.assertEqual(approval_errors(policy, date(2026, 12, 27)), [])
        for today in (date(2027, 1, 17), date(2027, 1, 24)):
            self.assertTrue(approval_errors(policy, today))
        policy['status'] = 'suspended-visibility-changed'
        self.assertTrue(approval_errors(policy, date(2026, 12, 27)))

    def test_live_repository_must_remain_in_approved_public_scope(self):
        repository = {'full_name': 'ru5iru/worklog-studio', 'private': False,
                      'visibility': 'public', 'default_branch': 'main'}
        self.assertEqual(repository_scope_errors(repository), [])
        for key, value in [('private', True), ('private', 'false'), ('visibility', 'private'),
                           ('visibility', 'internal'), ('default_branch', 'other'),
                           ('full_name', 'synthetic/other')]:
            with self.subTest(key=key, value=value):
                changed = {**repository, key: value}
                self.assertTrue(repository_scope_errors(changed))
        for invalid in (None, [], {}, {'private': False}):
            with self.subTest(invalid=invalid):
                self.assertTrue(repository_scope_errors(invalid))

    def test_inactive_public_transition_is_rejected(self):
        policy = {
            'status': 'owner-approved-public-protected',
            'approvedBy': 'ru5iru',
            'scope': 'single-owner-public-protected-pre-release',
            'reviewOn': '2027-01-17',
            'expiresOn': '2027-01-24',
            'publicTransition': {'status': 'public-integration-pending'},
        }
        self.assertTrue(approval_errors(policy, date(2026, 12, 27)))

    def valid_protection(self):
        return {
            'required_status_checks': {
                'strict': True,
                'checks': [
                    {'context': 'docs-and-frontend', 'app_id': 15368},
                    {'context': 'windows-native-test', 'app_id': 15368},
                    {'context': 'windows-native-clippy', 'app_id': 15368},
                    {'context': 'windows-native-build', 'app_id': 15368},
                ],
            },
            'required_pull_request_reviews': {'required_approving_review_count': 0},
            'enforce_admins': {'enabled': True},
            'allow_force_pushes': {'enabled': False},
            'allow_deletions': {'enabled': False},
            'required_conversation_resolution': {'enabled': True},
        }

    def test_branch_protection_rejects_weakened_settings(self):
        self.assertEqual(branch_protection_errors(self.valid_protection()), [])
        bad_strict = copy.deepcopy(self.valid_protection())
        bad_strict['required_status_checks']['strict'] = False
        self.assertTrue(branch_protection_errors(bad_strict))
        bad_app = copy.deepcopy(self.valid_protection())
        bad_app['required_status_checks']['checks'][0]['app_id'] = 99999
        self.assertTrue(branch_protection_errors(bad_app))
        bad_admins = copy.deepcopy(self.valid_protection())
        bad_admins['enforce_admins']['enabled'] = False
        self.assertTrue(branch_protection_errors(bad_admins))
        bad_force = copy.deepcopy(self.valid_protection())
        bad_force['allow_force_pushes']['enabled'] = True
        self.assertTrue(branch_protection_errors(bad_force))

    def live_fixture(self, repository_public=True, variable_count=0):
        native = self.payload()
        native['workflow_runs'][0]['path'] = NATIVE_WORKFLOW
        return {
            '': {'full_name': 'ru5iru/worklog-studio', 'private': not repository_public,
                 'visibility': 'public' if repository_public else 'private', 'default_branch': 'main'},
            '/branches/main/protection': self.valid_protection(),
            '/branches/main': {'commit': {'sha': BASE}},
            '/collaborators?per_page=100': [{'login': 'ru5iru'}],
            '/actions/secrets': {'total_count': 0},
            '/actions/variables': {'total_count': variable_count},
            '/environments': {'total_count': 0},
            '/actions/workflows/baseline-quality.yml/runs?head_sha=' + CANDIDATE + '&per_page=100': self.payload(),
            '/actions/workflows/native-readiness.yml/runs?head_sha=' + CANDIDATE + '&per_page=100': native,
        }

    def run_live_fixture(self, payload):
        queried = []

        def respond(request, timeout):
            path = request.full_url.removeprefix('https://api.github.com/repos/ru5iru/worklog-studio')
            queried.append(path)
            return io.BytesIO(json.dumps(payload[path]).encode())

        with patch('check_integration.subprocess.run') as command, patch('check_integration.build_opener') as build:
            command.return_value.returncode = 0
            command.return_value.stdout = 'password=synthetic-non-secret-fixture\n'
            build.return_value.open.side_effect = respond
            result = github_errors(CANDIDATE, BASE)
        return result, queried

    def test_live_guard_stops_non_public_repository_before_other_evidence(self):
        errors, queried = self.run_live_fixture(self.live_fixture(repository_public=False))
        self.assertTrue(errors)
        self.assertEqual(queried, [''])

    def test_live_guard_accepts_public_protected_fixture_and_rejects_added_variables(self):
        errors, queried = self.run_live_fixture(self.live_fixture())
        self.assertEqual(errors, [])
        self.assertIn('/branches/main/protection', queried)
        self.assertIn('/actions/variables', queried)
        for count in (1, None):
            errors, queried = self.run_live_fixture(self.live_fixture(variable_count=count))
            self.assertTrue(errors)
            self.assertFalse(any('/workflows/' in path for path in queried))

    def test_accept_clean_local_candidate_with_accepted_prerequisite(self):
        import json
        proposed = {'tasks': [{'id': 'JWD-117', 'status': 'DONE', 'dependsOn': ['JWD-115']}]}
        accepted = {'tasks': [{'id': 'JWD-117', 'status': 'TODO'}, {'id': 'JWD-115', 'status': 'DONE'}]}
        answers = ['', CANDIDATE, BASE, BASE, json.dumps(proposed), json.dumps(accepted)]
        with patch('check_integration.git', side_effect=answers), patch('check_integration.subprocess.run') as command:
            command.return_value.returncode = 0
            self.assertEqual(local_errors(CANDIDATE, BASE, 'JWD-117'), [])

    def test_reject_dirty_tree_wrong_head_base_and_unaccepted_dependency(self):
        import json
        proposed = {'tasks': [{'id': 'JWD-117', 'status': 'DONE', 'dependsOn': ['JWD-115']}]}
        accepted = {'tasks': [{'id': 'JWD-115', 'status': 'TODO'}]}
        answers = [' M synthetic.txt', BASE, CANDIDATE, json.dumps(proposed), json.dumps(accepted)]
        with patch('check_integration.git', side_effect=answers), patch('check_integration.subprocess.run') as command:
            command.return_value.returncode = 0
            errors = local_errors(CANDIDATE, BASE, 'JWD-117')
        self.assertEqual(len(errors), 4)

    def test_accept_ordered_batch_and_reject_out_of_order_or_duplicate(self):
        import json
        proposed = {'tasks': [
            {'id': 'JWD-012', 'status': 'DONE', 'dependsOn': ['JWD-006']},
            {'id': 'JWD-029', 'status': 'DONE', 'dependsOn': ['JWD-012']},
        ]}
        accepted = {'tasks': [
            {'id': 'JWD-006', 'status': 'DONE'},
            {'id': 'JWD-012', 'status': 'TODO'},
            {'id': 'JWD-029', 'status': 'TODO'},
        ]}
        answers = ['', CANDIDATE, BASE, BASE, json.dumps(proposed), json.dumps(accepted)]
        with patch('check_integration.git', side_effect=answers), patch('check_integration.subprocess.run') as command:
            command.return_value.returncode = 0
            self.assertEqual(local_errors(CANDIDATE, BASE, 'JWD-012,JWD-029'), [])

        with patch('check_integration.git', side_effect=answers), patch('check_integration.subprocess.run') as command:
            command.return_value.returncode = 0
            self.assertTrue(local_errors(CANDIDATE, BASE, 'JWD-029,JWD-012'))

        with patch('check_integration.git') as query:
            self.assertTrue(local_errors(CANDIDATE, BASE, 'JWD-012,JWD-012'))
            query.assert_not_called()


if __name__ == '__main__':
    unittest.main()
