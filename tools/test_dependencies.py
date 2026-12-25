import copy
import gzip
from datetime import datetime, timedelta, timezone
from http.server import BaseHTTPRequestHandler, HTTPServer
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
import unittest

from check_dependencies import (ROOT, MANIFEST, DependencyError, bun_audit, command, disposition,
                                ensure_binary, fresh, parse_json, rust_findings, rust_inventory)

NOW = datetime(2026, 12, 25, 12, tzinfo=timezone.utc)
FINDING = {'ecosystem': 'npm', 'package': 'synthetic-example', 'version': '1.0.0',
           'advisory': 'GHSA-aaaa-bbbb-cccc', 'kind': 'vulnerability'}


class DependencyGateTests(unittest.TestCase):
    def test_stale_absent_future_or_naive_advisory_time_never_passes(self):
        self.assertEqual(fresh(NOW.isoformat(), 24, NOW), NOW)
        for value in (None, 'invalid', '2026-12-25T12:00:00', (NOW-timedelta(hours=25)).isoformat(),
                      (NOW+timedelta(hours=1)).isoformat()):
            with self.subTest(value=value), self.assertRaises(DependencyError):
                fresh(value, 24, NOW)

    def test_tool_missing_tampered_and_malformed_output_are_errors(self):
        manifest = json.loads(MANIFEST.read_text())
        with tempfile.TemporaryDirectory(prefix='wls-dep-tool-') as directory:
            cache = Path(directory)
            with self.assertRaises(DependencyError): ensure_binary(manifest, cache, False)
            (cache/'cargo-audit.exe').write_bytes(b'synthetic invalid binary; never executed')
            with self.assertRaises(DependencyError): ensure_binary(manifest, cache, False)
        for payload in (b'', b'<html>proxy failure</html>', b'{invalid'):
            with self.assertRaises(DependencyError): parse_json(payload)

    def test_real_cli_missing_lock_is_unknown_not_clean(self):
        with tempfile.TemporaryDirectory(prefix='wls-dep-missing-') as directory:
            result = command([sys.executable, ROOT/'tools/check_dependencies.py', '--repo', directory, '--no-download'], ROOT)
            self.assertEqual(result.returncode, 2)
            self.assertIn(b'coverage UNKNOWN', result.stdout)

    def test_rust_report_must_cover_whole_lock_without_filters_or_hidden_failure(self):
        inventory = {'count': 1, 'packages': [('synthetic-example', '1.0.0')]}
        safe = {'lockfile': {'dependency-count': 1}, 'database': {'advisory-count': 100},
                'settings': {'ignore': [], 'target_arch': [], 'target_os': [], 'severity': None,
                             'informational_warnings': ['unmaintained', 'unsound', 'notice']},
                'vulnerabilities': {'found': False, 'count': 0, 'list': []}, 'warnings': {}}
        self.assertEqual(rust_findings(safe, inventory, 0), [])
        for field, value in [('lockfile', None), ('settings', None), ('database', None),
                             ('lockfile', {'dependency-count': 0}), ('warnings', None),
                             ('database', {'advisory-count': 0}), ('settings', {'ignore': ['RUSTSEC-2020-0001']})]:
            with self.subTest(field=field), self.assertRaises(DependencyError):
                rust_findings(dict(safe, **{field: value}), inventory, 0)
        with self.assertRaises(DependencyError): rust_findings(safe, inventory, 1)

    def test_unknown_native_source_cannot_be_silently_skipped(self):
        with tempfile.TemporaryDirectory(prefix='wls-dep-source-') as directory:
            p=Path(directory)
            (p/'Cargo.lock').write_text('version=4\n[[package]]\nname="example"\nversion="1.0.0"\nsource="git+https://example.invalid/repo"\n')
            with self.assertRaises(DependencyError): rust_inventory(p)

    def test_npm_audit_sends_complete_actual_lock_including_scoped_optional_packages(self):
        inventory = json.loads(command(['bun', ROOT/'tools/dependency_inventory.ts', ROOT], ROOT).stdout)
        bodies = []
        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                raw = self.rfile.read(int(self.headers['Content-Length']))
                if self.headers.get('Content-Encoding') == 'gzip':
                    raw = gzip.decompress(raw)
                bodies.append((self.path, json.loads(raw)))
                self.send_response(200); self.send_header('Content-Type', 'application/json'); self.end_headers(); self.wfile.write(b'{}')
            def log_message(self, *_args): pass
        server = HTTPServer(('127.0.0.1', 0), Handler)
        thread = threading.Thread(target=server.serve_forever, daemon=True); thread.start()
        try:
            manifest = json.loads(MANIFEST.read_text()); manifest['npmRegistry'] = 'http://127.0.0.1:' + str(server.server_port)
            with tempfile.TemporaryDirectory(prefix='wls-dep-npm-') as directory:
                self.assertEqual(bun_audit(ROOT, inventory, Path(directory), manifest), [])
            self.assertTrue(bodies)
            sent = {}
            for path, payload in bodies:
                self.assertEqual(path, '/-/npm/v1/security/advisories/bulk')
                sent.update(payload)
            expected = {p['name']: sorted({x['version'] for x in inventory['packages'] if x['name']==p['name']}) for p in inventory['packages']}
            self.assertEqual({k: sorted(v) for k,v in sent.items()}, expected)
        finally:
            server.shutdown(); server.server_close(); thread.join(timeout=3)

    def test_npm_invalid_or_unmapped_ranges_fail_instead_of_empty_success(self):
        for payload in ({'packages': [], 'advisories': []}, {'packages': [], 'advisories': {'unknown': [{'id': 1, 'vulnerable_versions': '<1.0.0'}]}}):
            result = command(['bun', ROOT/'tools/dependency_inventory.ts', 'npm'], ROOT, input=json.dumps(payload).encode())
            self.assertEqual(result.returncode, 2)

    def test_new_private_scope_is_rejected_before_any_query(self):
        manifest = json.loads(MANIFEST.read_text())
        with tempfile.TemporaryDirectory(prefix='wls-dep-private-') as directory:
            with self.assertRaisesRegex(DependencyError, 'public-source/data-sharing review'):
                bun_audit(ROOT, {'packages':[{'name':'@private-test/metadata','version':'1.0.0'}]}, Path(directory), manifest)

    def test_exception_exact_scope_and_due_boundaries(self):
        with tempfile.TemporaryDirectory(prefix='wls-dep-policy-') as directory:
            repo=Path(directory); record=repo/'docs/security/WLS-SEC-2026-999.md';record.parent.mkdir(parents=True);record.write_text('SYNTHETIC policy fixture, never a live approval')
            exception = dict(FINDING, finding='docs/security/WLS-SEC-2026-999.md', severity='Medium', approvedBy='ru5iru',
                approvedAt=NOW.isoformat(), reviewDue=(NOW+timedelta(days=1)).isoformat(), expiresAt=(NOW+timedelta(days=7)).isoformat(),
                reason='synthetic reason', evidence='synthetic evidence', remediation='JWD-120 synthetic test', originalFixDue=(NOW+timedelta(days=30)).isoformat())
            policy={'policy':'ADR-0010','exceptions':[exception]}
            self.assertEqual(disposition([FINDING], policy, repo, NOW), [])
            self.assertEqual(disposition([dict(FINDING,version='2.0.0'),FINDING], policy, repo, NOW), [dict(FINDING,version='2.0.0')])
            for changes in ({'approvedBy':'scanner'}, {'severity':'Critical'}, {'severity':'High'}, {'reviewDue':NOW.isoformat()},
                            {'expiresAt':(NOW+timedelta(days=31)).isoformat()}, {'evidence':''}):
                bad=copy.deepcopy(policy);bad['exceptions'][0].update(changes)
                with self.subTest(changes=changes), self.assertRaises(DependencyError): disposition([FINDING],bad,repo,NOW)
            for at in (NOW+timedelta(days=1), NOW+timedelta(days=7)):
                with self.assertRaises(DependencyError): disposition([FINDING], policy, repo, at)
            with self.assertRaises(DependencyError): disposition([],policy,repo,NOW)


if __name__ == '__main__':
    unittest.main()
