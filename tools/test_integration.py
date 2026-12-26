import copy
import unittest
from unittest.mock import patch

from check_integration import approval_errors, ci_errors, local_errors, required_ci_errors, WORKFLOW, NATIVE_WORKFLOW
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
        policy = {'status': 'owner-approved', 'approvedBy': 'ru5iru', 'scope': 'single-owner-private-pre-release',
                  'reviewOn': '2027-01-17', 'expiresOn': '2027-01-24'}
        self.assertEqual(approval_errors(policy, date(2026, 12, 24)), [])
        for today in (date(2027, 1, 17), date(2027, 1, 24)):
            self.assertTrue(approval_errors(policy, today))
        policy['status'] = 'pending-owner-approval'
        self.assertTrue(approval_errors(policy, date(2026, 12, 24)))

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
