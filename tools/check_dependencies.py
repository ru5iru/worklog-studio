"""Fail-closed advisory gate for the actual Cargo and Bun lockfiles (Windows x64)."""
from __future__ import annotations

import argparse
from datetime import datetime, timedelta, timezone
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import tempfile
import tomllib
from urllib.request import Request, build_opener
import zipfile

from check_secrets import RestrictedRedirectHandler, ScannerError

ROOT = Path(__file__).resolve().parents[1]
INVENTORY = ROOT / 'tools/dependency_inventory.ts'
MANIFEST = ROOT / 'tools/dependency-scanner.json'
MAX_OUTPUT = 8 * 1024 * 1024


class DependencyError(RuntimeError):
    """Missing/invalid coverage, distinct from known findings."""


def digest(data):
    return hashlib.sha256(data).hexdigest()


def command(args, cwd, *, env=None, input=None, timeout=180):
    result = subprocess.run([str(v) for v in args], cwd=cwd, env=env, input=input,
                            capture_output=True, timeout=timeout)
    if len(result.stdout) > MAX_OUTPUT or len(result.stderr) > MAX_OUTPUT:
        raise DependencyError('Tool output exceeds the supported bound.')
    return result


def parse_json(data):
    try:
        return json.loads(data)
    except (ValueError, UnicodeError) as error:
        raise DependencyError('Tool did not return valid JSON.') from error


def require_success(result, label):
    if result.returncode:
        raise DependencyError(label + ' failed; coverage is unknown.')
    return result.stdout


def fresh(timestamp, max_hours, now):
    try:
        value = datetime.fromisoformat(timestamp.replace('Z', '+00:00'))
        if value.tzinfo is None or value > now + timedelta(minutes=5) or now - value > timedelta(hours=max_hours):
            raise ValueError('stale/future timestamp')
        return value
    except (AttributeError, TypeError, ValueError) as error:
        raise DependencyError('Advisory/report timestamp is absent, stale or invalid.') from error


def ensure_binary(manifest, cache, allow_download=True):
    if platform.system() != 'Windows' or platform.machine().lower() not in ('amd64', 'x86_64'):
        raise DependencyError('Pinned advisory tool supports Windows x64 only.')
    target = cache / 'cargo-audit.exe'
    for parent in (cache, *cache.parents):
        if parent.exists() and (parent.is_symlink() or getattr(parent.lstat(), 'st_file_attributes', 0) & 1024):
            raise DependencyError('Refusing linked advisory tool cache.')
    if not target.exists():
        if not allow_download:
            raise DependencyError('Pinned advisory binary unavailable; downloads disabled.')
        # Exact official immutable release and hashes are reviewed in the manifest.
        expected = 'https://github.com/rustsec/rustsec/releases/download/cargo-audit/v' + manifest['version'] + '/'
        if not manifest['downloadUrl'].startswith(expected):
            raise DependencyError('Unreviewed advisory tool origin.')
        opener = build_opener(RestrictedRedirectHandler())
        with opener.open(Request(manifest['downloadUrl'], headers={'User-Agent': 'WorklogStudio-DependencyGate'}), timeout=60) as response:
            raw = response.read(32 * 1024 * 1024 + 1)
        if len(raw) > 32 * 1024 * 1024 or digest(raw) != manifest['archiveSha256']:
            raise DependencyError('Advisory binary archive digest/size mismatch.')
        with zipfile.ZipFile(io.BytesIO(raw)) as archive:
            item = archive.getinfo(manifest['binaryMember'])
            if item.file_size > 32 * 1024 * 1024:
                raise DependencyError('Advisory binary exceeds size bound.')
            data = archive.read(item)
        if digest(data) != manifest['binarySha256']:
            raise DependencyError('Extracted advisory binary digest mismatch.')
        cache.mkdir(parents=True, exist_ok=True)
        temporary = cache / ('cargo-audit.' + str(os.getpid()) + '.tmp')
        temporary.write_bytes(data)
        os.replace(temporary, target)
    if target.is_symlink() or target.stat().st_size > 32 * 1024 * 1024 or digest(target.read_bytes()) != manifest['binarySha256']:
        raise DependencyError('Cached advisory binary digest mismatch.')
    return target


def rust_inventory(repo):
    raw = (repo / 'Cargo.lock').read_bytes()
    if len(raw) > MAX_OUTPUT:
        raise DependencyError('Cargo lock exceeds supported bound.')
    lock = tomllib.loads(raw.decode('utf-8'))
    if lock.get('version') != 4 or not lock.get('package') or len(lock['package']) > 10000:
        raise DependencyError('Unsupported Cargo lock format/count.')
    packages, workspace = [], []
    for package in lock['package']:
        source = package.get('source')
        if source is None:
            workspace.append(package['name'])
        elif (source != 'registry+https://github.com/rust-lang/crates.io-index' or
              not re.fullmatch('[a-f0-9]{64}', package.get('checksum', ''))):
            raise DependencyError('Unsupported Cargo source or missing registry checksum.')
        else:
            packages.append((package['name'], package['version']))
    # Every source-less lock package must actually be one of this workspace's members.
    workspace_manifest = tomllib.loads((repo / 'Cargo.toml').read_text(encoding='utf-8'))
    members = workspace_manifest.get('workspace', {}).get('members', [])
    if any('*' in member or '..' in Path(member).parts for member in members):
        raise DependencyError('Unsupported Cargo workspace member pattern.')
    names = [tomllib.loads((repo / member / 'Cargo.toml').read_text(encoding='utf-8'))['package']['name'] for member in members]
    if sorted(workspace) != sorted(names):
        raise DependencyError('Unknown source-less Cargo lock package.')
    return {'packages': packages, 'workspace': workspace, 'count': len(lock['package']), 'sha256': digest(raw)}


def fetch_database(folder, manifest, now):
    require_success(command(['git', 'clone', '--quiet', '--depth', '1', '--', manifest['rustsecDatabase'], folder],
                            folder.parent, timeout=120), 'RustSec database refresh')
    lines = require_success(command(['git', '-C', folder, 'log', '-1', '--format=%H%n%cI'], folder.parent), 'RustSec provenance').decode().splitlines()
    if len(lines) != 2 or not re.fullmatch('[a-f0-9]{40}', lines[0]):
        raise DependencyError('RustSec commit identity is unavailable.')
    fresh(lines[1], manifest['rustsecMaxCommitAgeHours'], now)
    return {'source': manifest['rustsecDatabase'], 'commit': lines[0], 'committedAt': lines[1], 'fetchedAt': now.isoformat()}


def rust_findings(report, inventory, code):
    if (not isinstance(report, dict) or not isinstance(report.get('lockfile'), dict) or
        report['lockfile'].get('dependency-count') != inventory['count']):
        raise DependencyError('Cargo audit did not cover the complete lockfile.')
    settings, database = report.get('settings', {}), report.get('database', {})
    if not isinstance(settings, dict) or not isinstance(database, dict):
        raise DependencyError('Invalid Cargo settings/database report.')
    if (settings.get('ignore') != [] or settings.get('target_arch') != [] or settings.get('target_os') != [] or
        settings.get('severity') is not None or
        set(settings.get('informational_warnings', [])) != {'unmaintained', 'unsound', 'notice'} or
        type(database.get('advisory-count')) is not int or database['advisory-count'] < 1):
        raise DependencyError('Cargo audit filtering or empty advisory database is unsupported.')
    vulnerabilities, warnings = report.get('vulnerabilities'), report.get('warnings')
    if (not isinstance(vulnerabilities, dict) or not isinstance(vulnerabilities.get('list'), list) or
        vulnerabilities.get('count') != len(vulnerabilities['list']) or
        vulnerabilities.get('found') != bool(vulnerabilities['list']) or not isinstance(warnings, dict)):
        raise DependencyError('Invalid Cargo advisory report.')
    findings = []
    groups = [('vulnerability', vulnerabilities['list']), *warnings.items()]
    for kind, entries in groups:
        if not isinstance(entries, list):
            raise DependencyError('Invalid Cargo warning report.')
        for item in entries:
            if (not isinstance(item, dict) or not isinstance(item.get('package'), dict) or
                not isinstance(item.get('advisory'), dict)):
                raise DependencyError('Invalid Cargo finding record.')
            package, advisory = item.get('package', {}), item.get('advisory', {})
            if ((package.get('name'), package.get('version')) not in inventory['packages'] or
                not re.fullmatch(r'RUSTSEC-\d{4}-\d{4,}', advisory.get('id', ''))):
                raise DependencyError('Unmapped Cargo advisory identity.')
            findings.append({'ecosystem': 'cargo', 'package': package['name'], 'version': package['version'],
                             'advisory': advisory['id'], 'kind': kind, 'url': 'https://rustsec.org/advisories/' + advisory['id'] + '.html'})
    if code not in (0, 1) or (code != 0) != bool(findings):
        raise DependencyError('Cargo scanner exit status/report disagree.')
    return findings


def bun_audit(repo, inventory, folder, manifest):
    # Isolate audit configuration from source-controlled scripts and user registries.
    for name in ('package.json', 'bun.lock'):
        shutil.copyfile(repo / name, folder / name)
    scopes = {p['name'].split('/')[0] for p in inventory['packages'] if p['name'].startswith('@')}
    if not scopes.issubset(set(manifest['publicNpmScopes'])):
        raise DependencyError('New npm scope requires public-source/data-sharing review before audit.')
    registry = manifest['npmRegistry']
    config = folder / '.npmrc'
    config.write_text('registry=' + registry + '\n' + ''.join(s + ':registry=' + registry + '\n' for s in sorted(scopes)), encoding='utf-8')
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(('NPM_', 'BUN_CONFIG_', 'BUN_AUTH_', 'NODE_AUTH_'))}
    env.update(NPM_CONFIG_USERCONFIG=str(config), NPM_CONFIG_GLOBALCONFIG=str(config))
    result = command(['bun', 'audit', '--json', '--registry', registry], folder, env=env)
    if result.returncode not in (0, 1) or result.stderr.strip():
        raise DependencyError('npm advisory query failed or reported incomplete coverage.')
    data = {'packages': inventory['packages'], 'advisories': parse_json(result.stdout)}
    normalized = command(['bun', INVENTORY, 'npm'], folder, input=json.dumps(data).encode())
    findings = parse_json(require_success(normalized, 'npm advisory normalization'))
    if (result.returncode != 0) != bool(findings):
        raise DependencyError('Bun scanner exit status/report disagree.')
    return findings


def disposition(findings, policy, repo, now):
    exceptions = policy.get('exceptions')
    if policy.get('policy') != 'ADR-0010' or not isinstance(exceptions, list):
        raise DependencyError('Missing dependency exception policy.')
    allowed = set()
    keys = ('ecosystem', 'package', 'version', 'advisory')
    for item in exceptions:
        approved = fresh(item.get('approvedAt'), 24 * 30, now)
        review = datetime.fromisoformat(item['reviewDue'].replace('Z', '+00:00'))
        expiry = datetime.fromisoformat(item['expiresAt'].replace('Z', '+00:00'))
        original_due = datetime.fromisoformat(item['originalFixDue'].replace('Z', '+00:00'))
        record = repo / item['finding']
        if (item.get('approvedBy') != 'ru5iru' or item.get('severity') not in ('Low', 'Medium') or
            approved > now or original_due.tzinfo is None or not approved < review < expiry or review > approved + timedelta(days=7) or
            expiry > approved + timedelta(days=30) or now >= review or now >= expiry or
            not re.fullmatch(r'docs/security/WLS-SEC-\d{4}-\d{3,}\.md', item['finding']) or
            not record.is_file() or record.is_symlink() or
            any(not isinstance(item.get(k), str) or not item[k].strip() for k in ('reason', 'evidence', 'remediation', 'originalFixDue'))):
            raise DependencyError('Dependency exception is unapproved, incomplete, due or outside policy.')
        identity = tuple(item[k] for k in keys)
        if identity in allowed or not any(tuple(f[k] for k in keys) == identity for f in findings):
            raise DependencyError('Duplicate or obsolete dependency exception; review/remove it.')
        allowed.add(identity)
    return [f for f in findings if tuple(f[k] for k in keys) not in allowed]


def scan(repo, manifest, cache, allow_download=True):
    now = datetime.now(timezone.utc)
    if require_success(command(['bun', '--version'], repo), 'Bun version').decode().strip() != manifest['bunVersion']:
        raise DependencyError('Unreviewed Bun audit version.')
    for name in ('Cargo.lock', 'bun.lock'):
        if not (repo / name).is_file() or (repo / name).stat().st_size > MAX_OUTPUT:
            raise DependencyError('Real bounded lockfiles are required.')
    native = rust_inventory(repo)
    npm = parse_json(require_success(command(['bun', INVENTORY, repo], repo), 'Bun lock inventory'))
    binary = ensure_binary(manifest, cache, allow_download)
    if require_success(command([binary, '--version'], repo), 'Cargo audit version').decode().strip() != 'cargo-audit ' + manifest['version']:
        raise DependencyError('Unreviewed Cargo audit version.')
    before = {name: digest((repo / name).read_bytes()) for name in ('Cargo.lock', 'bun.lock')}
    with tempfile.TemporaryDirectory(prefix='wls-dependency-audit-') as directory:
        work = Path(directory)
        database = fetch_database(work / 'advisory-db', manifest, now)
        env = os.environ.copy()
        env['CARGO_HOME'] = str(work / 'cargo-home')
        result = command([binary, 'audit', '--file', repo / 'Cargo.lock', '--db', work / 'advisory-db',
                          '--no-fetch', '--no-yanked', '--json', '--deny', 'warnings'], work, env=env)
        if result.stderr.strip():
            raise DependencyError('Cargo audit reported an error or incomplete coverage.')
        findings = rust_findings(parse_json(result.stdout), native, result.returncode)
        advisory_count = parse_json(result.stdout)['database']['advisory-count']
        npm_work = work / 'npm'
        npm_work.mkdir()
        findings += bun_audit(repo, npm, npm_work, manifest)
    if before != {name: digest((repo / name).read_bytes()) for name in before}:
        raise DependencyError('Lockfiles changed during audit; repeat against stable inputs.')
    pending = disposition(findings, parse_json((ROOT / 'tools/dependency-exceptions.json').read_bytes()), ROOT, now)
    report = {'schemaVersion': 1, 'checkedAt': datetime.now(timezone.utc).isoformat(), 'inputs': before,
              'tools': {'cargo-audit': manifest['version'], 'bun-audit': manifest['bunVersion']},
              'rustsec': dict(database, advisoryCount=advisory_count),
              'npm': {'source': manifest['npmRegistry'], 'queriedAt': datetime.now(timezone.utc).isoformat(),
                      'upstreamSnapshotTime': None, 'freshnessLimit': 'live query; npm exposes no database snapshot timestamp'},
              'coverage': {'cargoTotal': native['count'], 'cargoRegistry': len(native['packages']),
                           'cargoWorkspace': native['workspace'], 'npmTotal': len(npm['packages']), 'npmDirect': npm['direct'],
                           'scope': 'all locked targets, direct/transitive/build/dev/optional; no target/severity/ID exclusions',
                           'limits': ['registry yank status excluded; RustSec advisory warnings included',
                                      'OS/WebView2, embedded native code and tooling internals require upstream/manual review']},
              'findings': findings, 'blockingFindings': pending, 'status': 'HOLD' if pending else 'PASS'}
    fresh(report['checkedAt'], manifest['reportMaxAgeHours'], datetime.now(timezone.utc))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--repo', type=Path, default=ROOT)
    parser.add_argument('--report', type=Path)
    parser.add_argument('--no-download', action='store_true')
    args = parser.parse_args()
    try:
        manifest = parse_json(MANIFEST.read_bytes())
        report = scan(args.repo.resolve(), manifest, ROOT / 'output/tools/cargo-audit' / manifest['version'], not args.no_download)
        if args.report:
            args.report.parent.mkdir(parents=True, exist_ok=True)
            args.report.write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
        print(json.dumps(report, indent=2))
        return 1 if report['blockingFindings'] else 0
    except (DependencyError, ScannerError, OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError, zipfile.BadZipFile):
        print('ERROR: dependency audit unavailable, stale, unsupported or invalid; coverage UNKNOWN, never clean.')
        return 2


if __name__ == '__main__':
    raise SystemExit(main())
