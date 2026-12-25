"""Real safe/unsafe advisory probes; resolve metadata only, never install/run fixtures."""
import json
from pathlib import Path
import subprocess
import sys
import tempfile

from check_dependencies import ROOT, command, digest, require_success


def fixture(folder, cargo_package, cargo_version, npm_package, npm_version):
    (folder / 'fixture/src').mkdir(parents=True)
    (folder / 'Cargo.toml').write_text('[workspace]\nmembers=["fixture"]\nresolver="2"\n', encoding='utf-8')
    (folder / 'fixture/Cargo.toml').write_text(
        '[package]\nname="wls-advisory-fixture"\nversion="0.0.0"\nedition="2021"\n'
        + '[dependencies]\n' + cargo_package + '="=' + cargo_version + '"\n', encoding='utf-8')
    (folder / 'fixture/src/lib.rs').write_text('// Metadata-only test fixture; never compiled or run.\n', encoding='utf-8')
    (folder / 'package.json').write_text(json.dumps({'name': 'wls-advisory-fixture', 'private': True,
        'version': '0.0.0', 'dependencies': {npm_package: npm_version}}), encoding='utf-8')
    require_success(command(['cargo', '+1.100.1', 'generate-lockfile', '--manifest-path', folder / 'Cargo.toml'], folder), 'Isolated Cargo lock generation')
    require_success(command(['bun', 'install', '--lockfile-only', '--ignore-scripts', '--registry', 'https://registry.npmjs.org'], folder), 'Isolated Bun lock generation')
    if (folder / 'node_modules').exists() or (folder / 'target').exists():
        raise ValueError('Fixture unexpectedly installed or compiled package code.')


def main():
    before = {name: digest((ROOT / name).read_bytes()) for name in ('Cargo.lock', 'bun.lock', 'package.json')}
    cases = [('reviewed-safe', 'serde', '1.0.230', '@fontsource/ibm-plex-sans', '5.3.1', 0, None),
             ('unsafe-cargo', 'time', '0.1.43', '@fontsource/ibm-plex-sans', '5.3.1', 1, 'time'),
             ('unsafe-npm', 'serde', '1.0.230', 'lodash', '4.17.20', 1, 'lodash')]
    observations = []
    for name, crate, version, npm_name, npm_version, expected, affected in cases:
        with tempfile.TemporaryDirectory(prefix='wls-advisory-fixture-') as directory:
            folder = Path(directory)
            fixture(folder, crate, version, npm_name, npm_version)
            result = command([sys.executable, ROOT / 'tools/check_dependencies.py', '--repo', folder], ROOT, timeout=240)
            if result.returncode != expected:
                raise ValueError(name + ': expected gate exit ' + str(expected) + ', got ' + str(result.returncode))
            report = json.loads(result.stdout)
            if affected and not any(f['package'] == affected for f in report['blockingFindings']):
                raise ValueError('Known vulnerable fixture was not identified.')
            observations.append({'case': name, 'exitCode': result.returncode, 'status': report['status'],
                                 'advisories': sorted({f['advisory'] for f in report['findings']}),
                                 'rustsec': report['rustsec']['commit']})
    if before != {name: digest((ROOT / name).read_bytes()) for name in before}:
        raise ValueError('Production dependency files changed during isolated probes.')
    print(json.dumps({'purpose': 'isolated metadata-only real scanner probes', 'cases': observations,
                      'productionDependenciesChanged': False}, indent=2))
    return 0


if __name__ == '__main__':
    try:
        raise SystemExit(main())
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError):
        print('ERROR: real dependency fixture probe failed; no acceptance claimed.')
        raise SystemExit(2)
