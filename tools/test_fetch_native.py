import hashlib
import io
import json
import unittest
import zipfile

from fetch_native import artifact_errors, verified_payloads
from check_integration import NATIVE_WORKFLOW, REPOSITORY

SHA = 'a' * 40
INPUTS = {name: 'b' * 64 for name in ('Cargo.lock', 'bun.lock', 'rust-toolchain.toml')}


class NativeDownloadTests(unittest.TestCase):
    def fixture(self, extra=None, change=None):
        data = b'MZsynthetic-artifact-test'
        evidence = {'schemaVersion': 1, 'purpose': 'private-native-development',
            'sourceCommit': SHA, 'workflowRunId': '123', 'target': 'x86_64-pc-windows-msvc',
            'executable': {'file': 'worklog-studio.exe', 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()},
            'inputs': INPUTS}
        if change: change(evidence)
        output = io.BytesIO()
        with zipfile.ZipFile(output, 'w') as archive:
            archive.writestr('worklog-studio.exe', data)
            archive.writestr('native-evidence.json', json.dumps(evidence))
            if extra: archive.writestr(extra, 'synthetic unwanted file')
        raw = output.getvalue()
        return raw, hashlib.sha256(raw).hexdigest()

    def test_verify_only_bound_bytes_without_extracting_or_executing(self):
        raw, digest = self.fixture()
        payloads, evidence = verified_payloads(raw, digest, SHA, 123, INPUTS)
        self.assertEqual(set(payloads), {'worklog-studio.exe', 'native-evidence.json'})
        self.assertEqual(evidence['sourceCommit'], SHA)

    def test_reject_digest_path_identity_and_lock_mismatch(self):
        raw, digest = self.fixture()
        with self.assertRaises(ValueError): verified_payloads(raw, '0' * 64, SHA, 123, INPUTS)
        for extra in ('../outside', 'nested/private', 'unexpected.txt'):
            raw, digest = self.fixture(extra=extra)
            with self.assertRaises(ValueError): verified_payloads(raw, digest, SHA, 123, INPUTS)
        for change in (lambda e: e.update(sourceCommit='c' * 40),
                       lambda e: e.update(workflowRunId='456'),
                       lambda e: e['executable'].update(sha256='0' * 64),
                       lambda e: e.update(inputs={})):
            raw, digest = self.fixture(change=change)
            with self.assertRaises(ValueError): verified_payloads(raw, digest, SHA, 123, INPUTS)

    def test_reject_untrusted_run_expiry_and_digest_metadata(self):
        run = {'id': 123, 'run_attempt': 1, 'path': NATIVE_WORKFLOW, 'head_sha': SHA,
            'head_repository': {'full_name': REPOSITORY}, 'event': 'push',
            'status': 'completed', 'conclusion': 'success'}
        item = {'id': 12, 'name': 'worklog-studio-native', 'expired': False,
            'workflow_run': {'id': 123, 'head_sha': SHA}, 'size_in_bytes': 100, 'digest': 'sha256:' + 'b' * 64}
        self.assertEqual(artifact_errors(run, {'total_count': 1, 'artifacts': [item]}, SHA, 123), [])
        for key, value in [('expired', True), ('digest', ''), ('workflow_run', {'id': 124, 'head_sha': SHA})]:
            bad = dict(item, **{key: value})
            self.assertTrue(artifact_errors(run, {'total_count': 1, 'artifacts': [bad]}, SHA, 123))
        self.assertTrue(artifact_errors(dict(run, conclusion='skipped'), {'total_count': 1, 'artifacts': [item]}, SHA, 123))


if __name__ == '__main__':
    unittest.main()
