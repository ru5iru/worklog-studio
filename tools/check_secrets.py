"""Pinned, redacted local and CI secret detection wrapper around Gitleaks."""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
from urllib.error import HTTPError, URLError
from urllib.parse import urlparse
from urllib.request import HTTPRedirectHandler, Request, build_opener
import zipfile

ROOT = Path(__file__).resolve().parents[1]
MANIFEST_PATH = ROOT / "tools" / "secret-scanner.json"
DEFAULT_CONFIG_PATH = ROOT / ".gitleaks.toml"
ALLOWED_DOWNLOAD_HOSTS = frozenset({
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
})
SAFE_FINDING_FIELDS = (
    "RuleID",
    "Description",
    "File",
    "StartLine",
    "EndLine",
    "Commit",
    "Date",
    "Fingerprint",
)


class ScannerError(RuntimeError):
    """Raised when the scanner binary, config, or execution fails."""


class RestrictedRedirectHandler(HTTPRedirectHandler):
    """Allow HTTPS redirects only to reviewed official GitHub release hosts."""

    def redirect_request(self, req, fp, code, msg, headers, newurl):
        parsed = urlparse(newurl)
        if parsed.scheme != "https" or parsed.hostname not in ALLOWED_DOWNLOAD_HOSTS:
            raise ScannerError("Refused redirect to unreviewed host or non-HTTPS URL.")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        while True:
            chunk = handle.read(1024 * 1024)
            if not chunk:
                break
            digest.update(chunk)
    return digest.hexdigest()


def load_manifest(path: Path = MANIFEST_PATH) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ScannerError(f"Secret scanner manifest unavailable or invalid: {exc}") from exc


def platform_spec(manifest: dict) -> dict:
    system = platform.system().lower()
    machine = platform.machine().lower()
    if system == "windows" and machine in ("amd64", "x86_64"):
        key = "windows_x64"
    else:
        raise ScannerError(f"Unsupported platform for pinned secret scanner: {system}/{machine}")
    spec = manifest.get("platforms", {}).get(key)
    if not isinstance(spec, dict):
        raise ScannerError(f"Manifest missing platform entry: {key}")
    return spec


def default_cache_dir(manifest: dict) -> Path:
    version = manifest["version"]
    local_app_data = os.environ.get("LOCALAPPDATA")
    if local_app_data:
        return Path(local_app_data) / "worklog-studio" / "tools" / "gitleaks" / version
    return Path.home() / ".cache" / "worklog-studio" / "tools" / "gitleaks" / version


def verify_binary(binary_path: Path, expected_sha256: str) -> Path:
    if not binary_path.is_file():
        raise ScannerError(f"Pinned secret scanner binary not found: {binary_path}")
    actual = sha256_file(binary_path)
    if actual != expected_sha256:
        raise ScannerError(
            f"Secret scanner binary SHA-256 mismatch for {binary_path.name}: expected {expected_sha256}, got {actual}"
        )
    return binary_path


def download_and_verify_binary(spec: dict, cache_dir: Path) -> Path:
    url = spec["downloadUrl"]
    parsed = urlparse(url)
    if parsed.scheme != "https" or parsed.hostname not in ALLOWED_DOWNLOAD_HOSTS:
        raise ScannerError("Manifest download URL is not an allowed official HTTPS host.")
    max_bytes = int(spec["maxArchiveBytes"])
    opener = build_opener(RestrictedRedirectHandler())
    req = Request(url, headers={"User-Agent": "WorklogStudio-SecretScanner"})
    try:
        with opener.open(req, timeout=60) as response:
            archive_bytes = response.read(max_bytes + 1)
    except (HTTPError, URLError, OSError, TimeoutError) as exc:
        raise ScannerError(f"Failed to download pinned secret scanner archive: {exc}") from exc
    if len(archive_bytes) > max_bytes:
        raise ScannerError("Downloaded secret scanner archive exceeds manifest size bound.")
    actual_archive_sha = sha256_bytes(archive_bytes)
    if actual_archive_sha != spec["archiveSha256"]:
        raise ScannerError(
            f"Archive SHA-256 mismatch: expected {spec['archiveSha256']}, got {actual_archive_sha}"
        )

    binary_name = spec["binaryName"]
    try:
        with zipfile.ZipFile(io.BytesIO(archive_bytes)) as archive:
            if binary_name not in archive.namelist():
                raise ScannerError(f"Expected binary {binary_name} not present in official archive.")
            binary_bytes = archive.read(binary_name)
    except zipfile.BadZipFile as exc:
        raise ScannerError(f"Downloaded secret scanner archive is corrupt: {exc}") from exc

    actual_bin_sha = sha256_bytes(binary_bytes)
    if actual_bin_sha != spec["binarySha256"]:
        raise ScannerError(
            f"Extracted binary SHA-256 mismatch: expected {spec['binarySha256']}, got {actual_bin_sha}"
        )

    cache_dir.mkdir(parents=True, exist_ok=True)
    target = cache_dir / binary_name
    tmp_target = cache_dir / f"{binary_name}.{os.getpid()}.tmp"
    tmp_target.write_bytes(binary_bytes)
    os.replace(tmp_target, target)
    return target


def ensure_binary(
    manifest: dict,
    binary_override: Path | None = None,
    cache_dir: Path | None = None,
    allow_download: bool = True,
) -> Path:
    spec = platform_spec(manifest)
    expected_sha = spec["binarySha256"]
    if binary_override is not None:
        return verify_binary(binary_override, expected_sha)
    target_dir = cache_dir or default_cache_dir(manifest)
    cached = target_dir / spec["binaryName"]
    if cached.is_file():
        return verify_binary(cached, expected_sha)
    if not allow_download:
        raise ScannerError(f"Pinned secret scanner binary missing and downloads disabled: {cached}")
    return download_and_verify_binary(spec, target_dir)


def sanitize_findings(raw_findings: object, scope: str) -> list[dict[str, object]]:
    if raw_findings is None:
        return []
    if not isinstance(raw_findings, list):
        raise ScannerError("Unexpected secret scanner report structure.")
    sanitized: list[dict[str, object]] = []
    for item in raw_findings:
        if not isinstance(item, dict):
            raise ScannerError("Invalid finding entry in secret scanner report.")
        entry: dict[str, object] = {"Scope": scope}
        for field in SAFE_FINDING_FIELDS:
            if field in item and item[field] not in ("", None):
                entry[field] = item[field]
        sanitized.append(entry)
    return sanitized


def run_gitleaks(binary: Path, config_path: Path, args: list[str], scope: str, cwd: Path) -> list[dict[str, object]]:
    if not config_path.is_file():
        raise ScannerError(f"Secret scanner configuration missing: {config_path}")
    with tempfile.TemporaryDirectory(prefix="wls-gitleaks-report-") as report_dir:
        report_path = Path(report_dir) / "report.json"
        cmd = [
            str(binary),
            *args,
            "--config",
            str(config_path),
            "--redact",
            "--no-banner",
            "--exit-code",
            "1",
            "--report-format",
            "json",
            "--report-path",
            str(report_path),
        ]
        try:
            result = subprocess.run(
                cmd,
                cwd=cwd,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=180,
            )
        except (OSError, subprocess.SubprocessError) as exc:
            raise ScannerError(f"Secret scanner execution failed ({scope}): {exc}") from exc

        if result.returncode not in (0, 1):
            detail = (result.stderr or result.stdout or "").strip().splitlines()
            hint = detail[-1] if detail else f"exit code {result.returncode}"
            raise ScannerError(f"Secret scanner error in {scope} (exit {result.returncode}): {hint}")

        if not report_path.is_file():
            if result.returncode == 0:
                return []
            raise ScannerError(f"Secret scanner reported findings in {scope} without writing a JSON report.")

        try:
            raw = json.loads(report_path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError) as exc:
            raise ScannerError(f"Failed to parse secret scanner report ({scope}): {exc}") from exc

        findings = sanitize_findings(raw, scope)
        if result.returncode == 1 and not findings:
            raise ScannerError(f"Secret scanner exited 1 in {scope} with zero parsed findings.")
        return findings


def git_command(repo: Path, *args: str) -> str:
    result = subprocess.run(
        ["git", *args],
        cwd=repo,
        capture_output=True,
        text=True,
        encoding="utf-8",
        timeout=30,
    )
    if result.returncode != 0:
        raise ScannerError(f"Git query failed ({' '.join(args)}): {result.stderr.strip()}")
    return result.stdout


def scan_selected_files(
    binary: Path,
    config_path: Path,
    repo: Path,
    relative_paths: list[str],
    scope: str,
) -> list[dict[str, object]]:
    existing = [rel for rel in relative_paths if rel and (repo / rel).is_file()]
    if not existing:
        return []
    with tempfile.TemporaryDirectory(prefix="wls-sec-snapshot-") as snap_dir:
        snap_root = Path(snap_dir)
        for rel in existing:
            src = repo / rel
            dst = snap_root / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)
        findings = run_gitleaks(binary, config_path, ["dir", str(snap_root)], scope, cwd=snap_root)
        for item in findings:
            file_val = str(item.get("File", ""))
            try:
                rel_path = Path(file_val).resolve().relative_to(snap_root.resolve())
                item["File"] = rel_path.as_posix()
            except ValueError:
                item["File"] = file_val.replace("\\", "/")
        return findings


def scan_changes(
    binary: Path,
    config_path: Path,
    repo: Path,
    rev_range: str | None = None,
) -> tuple[list[dict[str, object]], list[str]]:
    scopes_run: list[str] = []
    findings: list[dict[str, object]] = []

    log_opts = rev_range if rev_range else "-1"
    scopes_run.append(f"git({log_opts})")
    findings.extend(
        run_gitleaks(binary, config_path, ["git", f"--log-opts={log_opts}", str(repo)], f"git:{log_opts}", cwd=repo)
    )

    staged = [line for line in git_command(repo, "diff", "--cached", "--name-only").splitlines() if line.strip()]
    if staged:
        scopes_run.append(f"staged({len(staged)} files)")
        findings.extend(
            run_gitleaks(binary, config_path, ["git", "--staged", str(repo)], "git:staged", cwd=repo)
        )

    changed_working = sorted(
        set(
            line.strip()
            for line in git_command(repo, "ls-files", "--modified", "--others", "--exclude-standard").splitlines()
            if line.strip()
        )
    )
    if changed_working:
        scopes_run.append(f"working-tree({len(changed_working)} files)")
        findings.extend(scan_selected_files(binary, config_path, repo, changed_working, "working-tree"))

    return findings, scopes_run


def scan_baseline(
    binary: Path,
    config_path: Path,
    repo: Path,
    allow_shallow: bool = False,
) -> tuple[list[dict[str, object]], list[str]]:
    is_shallow = git_command(repo, "rev-parse", "--is-shallow-repository").strip().lower() == "true"
    if is_shallow and not allow_shallow:
        raise ScannerError("Shallow clone detected; full-history baseline requires complete Git history.")

    commit_count = git_command(repo, "rev-list", "--count", "HEAD").strip()
    tracked_files = [line.strip() for line in git_command(repo, "ls-files").splitlines() if line.strip()]

    findings: list[dict[str, object]] = []
    scopes_run = [f"git-history({commit_count} commits)", f"tracked-tree({len(tracked_files)} files)"]
    findings.extend(run_gitleaks(binary, config_path, ["git", str(repo)], "git:history", cwd=repo))
    findings.extend(scan_selected_files(binary, config_path, repo, tracked_files, "tracked-tree"))
    return findings, scopes_run


def scan_directory(
    binary: Path,
    config_path: Path,
    target: Path,
) -> tuple[list[dict[str, object]], list[str]]:
    if not target.exists():
        raise ScannerError(f"Scan target does not exist: {target}")
    findings = run_gitleaks(binary, config_path, ["dir", str(target)], "dir", cwd=target if target.is_dir() else target.parent)
    return findings, [f"dir({target.name})"]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=("changes", "baseline", "dir"), default="changes")
    parser.add_argument("--repo", type=Path, default=ROOT, help="Git repository root for changes/baseline modes")
    parser.add_argument("--target", type=Path, help="Target directory/file for dir mode")
    parser.add_argument("--range", dest="rev_range", help="Optional git log-opts commit range for changes mode")
    parser.add_argument("--config", type=Path, default=DEFAULT_CONFIG_PATH, help="Path to Gitleaks TOML config")
    parser.add_argument("--manifest", type=Path, default=MANIFEST_PATH, help="Path to scanner provenance manifest")
    parser.add_argument("--binary", type=Path, help="Explicit path to pinned gitleaks binary")
    parser.add_argument("--cache-dir", type=Path, help="Override local binary cache directory")
    parser.add_argument("--no-download", action="store_true", help="Fail if pinned binary is not already cached")
    parser.add_argument("--allow-shallow", action="store_true", help="Permit baseline scan on shallow clone")
    parser.add_argument("--json", action="store_true", dest="as_json", help="Emit safe redacted JSON summary")
    args = parser.parse_args(argv)

    try:
        manifest = load_manifest(args.manifest)
        binary = ensure_binary(
            manifest,
            binary_override=args.binary,
            cache_dir=args.cache_dir,
            allow_download=not args.no_download,
        )
        if args.mode == "changes":
            findings, scopes = scan_changes(binary, args.config, args.repo, rev_range=args.rev_range)
        elif args.mode == "baseline":
            findings, scopes = scan_baseline(binary, args.config, args.repo, allow_shallow=args.allow_shallow)
        else:
            if not args.target:
                raise ScannerError("--target is required when --mode dir is selected.")
            findings, scopes = scan_directory(binary, args.config, args.target)
    except ScannerError as exc:
        if args.as_json:
            print(json.dumps({"status": "error", "error": str(exc)}, indent=2))
        else:
            print(f"ERROR: {exc}", file=sys.stderr)
        return 2

    summary = {
        "status": "fail" if findings else "pass",
        "tool": manifest["tool"],
        "version": manifest["version"],
        "mode": args.mode,
        "scopes": scopes,
        "findingCount": len(findings),
        "redacted": True,
        "findings": findings,
    }
    if args.as_json:
        print(json.dumps(summary, indent=2))
    else:
        scope_label = ", ".join(scopes)
        if not findings:
            print(
                f"PASS: secret scan ({manifest['tool']} v{manifest['version']}, mode={args.mode}, "
                f"scopes=[{scope_label}]): 0 findings (redacted)."
            )
        else:
            print(
                f"FAIL: secret scan ({manifest['tool']} v{manifest['version']}, mode={args.mode}, "
                f"scopes=[{scope_label}]): {len(findings)} redacted finding(s):"
            )
            for item in findings:
                rule = item.get("RuleID", "unknown")
                file_path = item.get("File", "unknown")
                line = item.get("StartLine", "?")
                commit = str(item.get("Commit", ""))[:12]
                commit_part = f" commit={commit}" if commit else ""
                print(f"  - [{item.get('Scope')}] rule={rule} file={file_path}:{line}{commit_part}")
    return 1 if findings else 0


if __name__ == "__main__":
    raise SystemExit(main())
