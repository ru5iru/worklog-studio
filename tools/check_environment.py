"""Read-only tool discovery. Does not install tools or change machine settings."""
import argparse
import os
from pathlib import Path
import shutil
import subprocess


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
            print("MANUAL REQUIRED: verify a usable WebView2 runtime by launching the native artifact; folder presence is not proof.")
    print("BLOCKED: " + ", ".join(missing) if missing else "PASS: required executables discovered; native launch/compatibility remains a separate check.")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
