"""Package only the native development executable and exact-source metadata."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
MAX_EXE = 64 * 1024 * 1024
FILES = {'worklog-studio.exe', 'native-evidence.json'}


def package(repo, commit, run_id):
    if not re.fullmatch(r'[a-f0-9]{40}', commit) or not re.fullmatch(r'[1-9][0-9]{0,19}', run_id):
        raise ValueError('Require exact Git commit and positive workflow run ID.')
    source = repo / 'target/release/worklog-studio.exe'
    if source.is_symlink() or not source.is_file() or not 2 <= source.stat().st_size <= MAX_EXE:
        raise ValueError('Native executable missing, linked or outside its size bound.')
    data = source.read_bytes()
    if not data.startswith(b'MZ'):
        raise ValueError('Native executable has no Windows executable header.')
    folder = repo / 'target/readiness-artifact'
    if folder.is_symlink():
        raise ValueError('Artifact directory must not be linked.')
    folder.mkdir(exist_ok=True)
    if any(p.name not in FILES or p.is_symlink() or not p.is_file() for p in folder.iterdir()):
        raise ValueError('Unexpected artifact directory contents; refusing upload preparation.')
    evidence = {
        'schemaVersion': 1, 'purpose': 'private-native-development',
        'sourceCommit': commit, 'workflowRunId': run_id,
        'target': 'x86_64-pc-windows-msvc',
        'executable': {'file': 'worklog-studio.exe', 'bytes': len(data),
                       'sha256': hashlib.sha256(data).hexdigest()},
        'inputs': {name: hashlib.sha256((repo / name).read_bytes()).hexdigest()
                   for name in ('Cargo.lock', 'bun.lock', 'rust-toolchain.toml')},
    }
    (folder / 'worklog-studio.exe').write_bytes(data)
    (folder / 'native-evidence.json').write_text(json.dumps(evidence, indent=2) + '\n', encoding='utf-8')
    return evidence


def main():
    try:
        commit = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True, timeout=20).strip()
        evidence = package(ROOT, commit, os.environ.get('GITHUB_RUN_ID', ''))
        print(json.dumps(evidence, indent=2))
        print('PASS: bounded private development artifact; no signing or release claim.')
        return 0
    except (ValueError, OSError, subprocess.SubprocessError):
        print('ERROR: native artifact packaging failed; no upload readiness claimed.')
        return 1


if __name__ == '__main__':
    raise SystemExit(main())
