"""Discover tools; --native also compiles/runs a temporary MSVC link probe.

Does not install tools or change machine settings. Run --native on the build
host; a standard-user editing client without MSVC correctly remains BLOCKED.
"""
import argparse
import os
from pathlib import Path
import shutil
import subprocess
import tempfile


def probe_native():
    try:
        with tempfile.TemporaryDirectory(prefix='wls-native-probe-') as folder:
            source = Path(folder) / 'probe.rs'
            executable = Path(folder) / 'probe.exe'
            source.write_text('fn main() { println!("wls-native-link-ok"); }\n', encoding='utf-8')
            compiled = subprocess.run(['rustc', '--edition=2021', '--target', 'x86_64-pc-windows-msvc',
                '-C', 'debuginfo=0', str(source), '-o', str(executable)], capture_output=True, timeout=120)
            if compiled.returncode:
                return False
            result = subprocess.run([str(executable)], capture_output=True, text=True, timeout=15)
            return result.returncode == 0 and result.stdout.strip() == 'wls-native-link-ok'
    except (OSError, subprocess.SubprocessError):
        return False


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native", action="store_true")
    args = parser.parse_args()
    required = ["bun", "node", "python", "git"] + (["rustup", "rustc", "cargo"] if args.native else [])
    missing = []
    for name in required:
        executable = shutil.which(name)
        if executable:
            print(f"FOUND {name}: {executable}")
        else:
            print(f"MISSING {name}")
            missing.append(name)
    if args.native:
        lock = Path(__file__).resolve().parents[1] / "Cargo.lock"
        if not lock.is_file():
            missing.append("Cargo.lock")
            print("MISSING Cargo.lock: JWD-001 must generate it with real Cargo.")
        if os.name == "nt":
            vswhere = Path(os.environ.get("ProgramFiles(x86)", "C:/Program Files (x86)")) / "Microsoft Visual Studio/Installer/vswhere.exe"
            if not vswhere.exists():
                print("MISSING verified MSVC tools: vswhere is unavailable.")
                missing.append("verified MSVC tools")
            else:
                result = subprocess.run([str(vswhere), "-latest", "-products", "*", "-requires", "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath"], capture_output=True, text=True, check=False)
                if result.returncode != 0 or not result.stdout.strip():
                    missing.append("verified MSVC tools")
                    print("MISSING verified MSVC C++ workload")
                else:
                    print("FOUND MSVC installation: " + result.stdout.strip())
                    if probe_native():
                        print('PASS: actual x64 MSVC/SDK Rust compile-link-run probe.')
                    else:
                        missing.append('MSVC/SDK compile-link-run probe')
                        print('BLOCKED: actual native compile-link-run probe failed.')
            print("MANUAL REQUIRED: verify a usable WebView2 runtime by launching the native artifact; folder presence is not proof.")
        else:
            missing.append('Windows MSVC build host')
    print("BLOCKED: " + ", ".join(missing) if missing else "PASS: required executables discovered; native launch/compatibility remains a separate check.")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
