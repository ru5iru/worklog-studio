"""Verify/download a private exact-commit CI development build; never execute it."""
import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import stat
import subprocess
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import Request, build_opener
import zipfile

from check_integration import NoRedirect, NATIVE_WORKFLOW, REPOSITORY, SHA, ci_errors
from package_native import FILES, MAX_EXE

ROOT = Path(__file__).resolve().parents[1]
INPUTS = ('Cargo.lock', 'bun.lock', 'rust-toolchain.toml')
MAX_ZIP = MAX_EXE + 1024 * 1024


def artifact_errors(run, payload, candidate, run_id):
    errors = ci_errors({'total_count': 1, 'workflow_runs': [run]}, candidate, NATIVE_WORKFLOW)
    if run.get('id') != run_id:
        errors.append('Workflow run identity mismatch.')
    artifacts = payload.get('artifacts')
    if payload.get('total_count') != 1 or not isinstance(artifacts, list) or len(artifacts) != 1:
        return errors + ['Require exactly one bounded development artifact.']
    item = artifacts[0]
    if not isinstance(item, dict):
        return errors + ['Invalid artifact metadata.']
    origin = item.get('workflow_run') or {}
    if (item.get('name') != 'worklog-studio-native' or item.get('expired') is not False or
        type(item.get('id')) is not int or item['id'] <= 0 or
        origin.get('id') != run_id or origin.get('head_sha') != candidate or
        type(item.get('size_in_bytes')) is not int or not 0 < item['size_in_bytes'] <= MAX_ZIP or
        not re.fullmatch(r'sha256:[a-f0-9]{64}', item.get('digest', ''))):
        errors.append('Artifact identity, expiry, size or digest is invalid.')
    return errors


def verified_payloads(raw, digest, candidate, run_id, expected_inputs):
    if len(raw) > MAX_ZIP or hashlib.sha256(raw).hexdigest() != digest:
        raise ValueError('Archive digest/size mismatch.')
    with zipfile.ZipFile(io.BytesIO(raw)) as archive:
        entries = archive.infolist()
        if len(entries) != 2 or {item.filename for item in entries} != FILES:
            raise ValueError('Archive must contain exactly the two approved flat files.')
        for item in entries:
            mode = stat.S_IFMT(item.external_attr >> 16)
            limit = MAX_EXE if item.filename.endswith('.exe') else 16384
            if mode not in (0, stat.S_IFREG) or item.flag_bits & 1 or not 0 < item.file_size <= limit:
                raise ValueError('Linked, encrypted or oversized archive entry.')
        payloads = {item.filename: archive.read(item) for item in entries}
    evidence = json.loads(payloads['native-evidence.json'])
    executable = evidence.get('executable') or {}
    data = payloads['worklog-studio.exe']
    if (evidence.get('schemaVersion') != 1 or evidence.get('purpose') != 'private-native-development' or
        evidence.get('sourceCommit') != candidate or evidence.get('workflowRunId') != str(run_id) or
        evidence.get('target') != 'x86_64-pc-windows-msvc' or executable.get('file') != 'worklog-studio.exe' or
        executable.get('bytes') != len(data) or executable.get('sha256') != hashlib.sha256(data).hexdigest() or
        evidence.get('inputs') != expected_inputs or not data.startswith(b'MZ')):
        raise ValueError('Executable/source/input binding mismatch.')
    return payloads, evidence


def existing_credential():
    settings = os.environ.copy()
    settings.update(GIT_TERMINAL_PROMPT='0', GCM_INTERACTIVE='never')
    result = subprocess.run(['git', 'credential', 'fill'], cwd=ROOT, env=settings,
        input='protocol=https\nhost=github.com\npath=' + REPOSITORY + '.git\n\n',
        capture_output=True, text=True, timeout=25)
    credential = dict(line.split('=', 1) for line in result.stdout.splitlines() if '=' in line).get('password')
    if result.returncode or not credential:
        raise ValueError('Existing credential unavailable.')
    return credential


def fetch(candidate, run_id):
    credential = existing_credential()
    opener = build_opener(NoRedirect())

    def request(path):
        return Request('https://api.github.com/repos/' + REPOSITORY + path,
            headers={'Accept': 'application/vnd.github+json', 'User-Agent': 'WorklogStudio-NativeReadiness',
                     'Authorization': 'Bearer ' + credential})

    def read(path):
        with opener.open(request(path), timeout=25) as response:
            raw = response.read(2 * 1024 * 1024 + 1)
        if len(raw) > 2 * 1024 * 1024:
            raise ValueError('Evidence exceeds bound.')
        return json.loads(raw)

    run = read('/actions/runs/' + str(run_id))
    payload = read('/actions/runs/' + str(run_id) + '/artifacts?per_page=100')
    if artifact_errors(run, payload, candidate, run_id):
        raise ValueError('Run/artifact evidence rejected.')
    item = payload['artifacts'][0]
    # Do not forward the GitHub credential to the signed storage URL or log it.
    try:
        opener.open(request('/actions/artifacts/' + str(item['id']) + '/zip'), timeout=25).close()
        raise ValueError('Expected an authenticated artifact redirect.')
    except HTTPError as error:
        if error.code != 302:
            raise
        location = error.headers.get('Location', '')
    parsed = urlsplit(location)
    if (parsed.scheme != 'https' or parsed.username or parsed.password or
        not ((parsed.hostname or '').endswith('.blob.core.windows.net') or
             (parsed.hostname or '').endswith('.actions.githubusercontent.com'))):
        raise ValueError('Unreviewed artifact storage origin.')
    with opener.open(Request(location, headers={'User-Agent': 'WorklogStudio-NativeReadiness'}), timeout=60) as response:
        raw = response.read(MAX_ZIP + 1)
    inputs = {}
    for name in INPUTS:
        value = subprocess.check_output(['git', 'show', candidate + ':' + name], cwd=ROOT, timeout=20)
        inputs[name] = hashlib.sha256(value).hexdigest()
    payloads, evidence = verified_payloads(raw, item['digest'][7:], candidate, run_id, inputs)
    destination = ROOT / 'output/native' / candidate
    for parent in (ROOT / 'output', ROOT / 'output/native', destination):
        if parent.is_symlink() or parent.is_junction():
            raise ValueError('Refusing linked artifact destination.')
    destination.mkdir(parents=True, exist_ok=False)
    for name, data in payloads.items():
        (destination / name).write_bytes(data)
    return destination, evidence


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--candidate', required=True)
    parser.add_argument('--run-id', required=True)
    args = parser.parse_args()
    if not SHA.fullmatch(args.candidate) or not re.fullmatch(r'[1-9][0-9]{0,19}', args.run_id):
        parser.error('Require full lowercase commit and positive run ID.')
    try:
        folder, evidence = fetch(args.candidate, int(args.run_id))
        print(json.dumps(evidence, indent=2))
        print('PASS: exact private candidate artifact verified at ' + str(folder) + '; not executed.')
        return 0
    except (OSError, ValueError, KeyError, TypeError, RuntimeError, zipfile.BadZipFile, subprocess.SubprocessError):
        print('ERROR: native artifact evidence/download invalid or unavailable; no execution performed.')
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
