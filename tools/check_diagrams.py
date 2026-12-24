"""Local pinned PlantUML/Mermaid diagram renderer and catalog/freshness checker (JWD-093)."""
from __future__ import annotations

import argparse
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile
from urllib.error import HTTPError, URLError
from urllib.parse import urlparse
from urllib.request import HTTPRedirectHandler, Request, build_opener
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[1]
RENDERERS_MANIFEST = ROOT / "tools" / "diagram-renderers.json"
DEFAULT_CATALOG = ROOT / "docs" / "diagrams" / "catalog.json"
DEFAULT_TASKS = ROOT / "docs" / "TASKS.json"
ALLOWED_STATUSES = frozenset({
    "planned",
    "proposed",
    "reviewed",
    "implementation-verified",
    "later",
    "tooling-verified",
})
AUTHORED_STATUSES = frozenset({
    "proposed",
    "reviewed",
    "implementation-verified",
    "tooling-verified",
})
ALLOWED_NOTATIONS = frozenset({
    "plantuml-uml",
    "plantuml-chen-eer",
    "mermaid-c4",
    "mermaid-erd",
    "mermaid-dfd",
    "mermaid-flow",
})
ALLOWED_HOSTS = frozenset({
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "registry.npmjs.org",
})
RETIRED_REQUIREMENTS = frozenset({"FR-036"})
SOURCE_HASH_MARKER = re.compile(r"<!--\s*wls-source-sha256:\s*([a-f0-9]{64})\s*-->")
FORBIDDEN_SOURCE_PATTERNS = (
    (re.compile(r"!include(?:_many|_once|url)?\s+<?https?://", re.IGNORECASE), "Remote !include URL is forbidden"),
    (re.compile(r"<\s*script\b", re.IGNORECASE), "Embedded <script> tag is forbidden in diagram source"),
    (re.compile(r"javascript\s*:", re.IGNORECASE), "javascript: URI is forbidden in diagram source"),
)
FORBIDDEN_SVG_PATTERNS = (
    (re.compile(r"<\s*script\b", re.IGNORECASE), "Embedded <script> tag is forbidden in SVG"),
    (re.compile(r"""(?:xlink:)?href\s*=\s*["']https?://""", re.IGNORECASE), "External HTTP(S) reference is forbidden in SVG"),
)


class DiagramError(RuntimeError):
    """Raised when renderer setup, execution, or verification fails."""


class RestrictedRedirectHandler(HTTPRedirectHandler):
    def redirect_request(self, req, fp, code, msg, headers, newurl):
        parsed = urlparse(newurl)
        if parsed.scheme != "https" or parsed.hostname not in ALLOWED_HOSTS:
            raise DiagramError("Refused redirect to unreviewed host or non-HTTPS URL.")
        return super().redirect_request(req, fp, code, msg, headers, newurl)


def normalized_sha256(path: Path) -> str:
    text = path.read_text(encoding="utf-8").replace("\r\n", "\n")
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def sha256_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        while chunk := f.read(1024 * 1024):
            h.update(chunk)
    return h.hexdigest()


def shared_cache_root() -> Path:
    return Path.home() / ".cache" / "worklog-studio"


def download_verified(url: str, max_bytes: int, expected_sha256: str) -> bytes:
    parsed = urlparse(url)
    if parsed.scheme != "https" or parsed.hostname not in ALLOWED_HOSTS:
        raise DiagramError(f"Download URL host is not allowlisted: {url}")
    opener = build_opener(RestrictedRedirectHandler())
    req = Request(url, headers={"User-Agent": "WorklogStudio-DiagramRenderer"})
    try:
        with opener.open(req, timeout=120) as resp:
            data = resp.read(max_bytes + 1)
    except (HTTPError, URLError, OSError, TimeoutError) as exc:
        raise DiagramError(f"Failed downloading {url}: {exc}") from exc
    if len(data) > max_bytes:
        raise DiagramError(f"Downloaded asset exceeds manifest size bound ({max_bytes} bytes).")
    actual = sha256_bytes(data)
    if actual != expected_sha256:
        raise DiagramError(f"SHA-256 mismatch for {url}: expected {expected_sha256}, got {actual}")
    return data


def ensure_plantuml_jar(manifest: dict, allow_download: bool = True) -> Path:
    spec = manifest["renderers"]["plantuml"]
    cache_dir = shared_cache_root() / "tools" / "plantuml" / spec["version"]
    jar_path = cache_dir / spec["fileName"]
    if jar_path.is_file():
        actual = sha256_file(jar_path)
        if actual != spec["sha256"]:
            raise DiagramError(f"PlantUML JAR SHA-256 mismatch: expected {spec['sha256']}, got {actual}")
        return jar_path
    if not allow_download:
        raise DiagramError(f"PlantUML JAR missing and downloads disabled: {jar_path}")
    data = download_verified(spec["downloadUrl"], int(spec["maxBytes"]), spec["sha256"])
    cache_dir.mkdir(parents=True, exist_ok=True)
    tmp = cache_dir / f"{spec['fileName']}.{os.getpid()}.tmp"
    tmp.write_bytes(data)
    os.replace(tmp, jar_path)
    return jar_path


def ensure_mermaid_bundle(manifest: dict, allow_download: bool = True) -> Path:
    spec = manifest["renderers"]["mermaid"]
    cache_dir = shared_cache_root() / "tools" / "mermaid" / spec["version"]
    js_path = cache_dir / spec["bundleName"]
    if js_path.is_file():
        actual = sha256_file(js_path)
        if actual != spec["bundleSha256"]:
            raise DiagramError(f"Mermaid bundle SHA-256 mismatch: expected {spec['bundleSha256']}, got {actual}")
        return js_path
    if not allow_download:
        raise DiagramError(f"Mermaid bundle missing and downloads disabled: {js_path}")
    tgz = download_verified(spec["tarballUrl"], int(spec["maxTarballBytes"]), spec["tarballSha256"])
    try:
        with tarfile.open(fileobj=io.BytesIO(tgz), mode="r:gz") as tf:
            member = tf.getmember(spec["bundleEntry"])
            extracted = tf.extractfile(member)
            if extracted is None:
                raise DiagramError("Mermaid bundle entry could not be extracted.")
            js_bytes = extracted.read()
    except (tarfile.TarError, KeyError) as exc:
        raise DiagramError(f"Failed extracting Mermaid bundle: {exc}") from exc
    actual = sha256_bytes(js_bytes)
    if actual != spec["bundleSha256"]:
        raise DiagramError(f"Extracted Mermaid bundle SHA-256 mismatch: expected {spec['bundleSha256']}, got {actual}")
    cache_dir.mkdir(parents=True, exist_ok=True)
    tmp = cache_dir / f"{spec['bundleName']}.{os.getpid()}.tmp"
    tmp.write_bytes(js_bytes)
    os.replace(tmp, js_path)
    return js_path


def parse_java_major(java_exe: Path) -> int:
    try:
        res = subprocess.run([str(java_exe), "-version"], capture_output=True, text=True, timeout=15)
    except (OSError, subprocess.SubprocessError):
        return 0
    combined = (res.stderr or "") + "\n" + (res.stdout or "")
    match = re.search(r'version\s+"(\d+)(?:\.(\d+))?', combined)
    if not match:
        return 0
    first = int(match.group(1))
    if first == 1 and match.group(2):
        return int(match.group(2))
    return first


def find_java(min_major: int = 17) -> Path:
    candidates: list[Path] = []
    if os.environ.get("PLANTUML_JAVA"):
        candidates.append(Path(os.environ["PLANTUML_JAVA"]))
    for env_key in ("JAVA_HOME_21_X64", "JAVA_HOME_17_X64", "JAVA_HOME"):
        val = os.environ.get(env_key)
        if val:
            candidates.append(Path(val) / "bin" / ("java.exe" if os.name == "nt" else "java"))
    if os.name == "nt":
        for base in (Path(r"C:\Program Files\Java"), Path(r"C:\Program Files\Eclipse Adoptium")):
            if base.is_dir():
                for child in sorted(base.iterdir(), reverse=True):
                    exe = child / "bin" / "java.exe"
                    if exe.is_file():
                        candidates.append(exe)
    which_java = shutil.which("java")
    if which_java:
        candidates.append(Path(which_java))
    for candidate in candidates:
        if candidate.is_file() and parse_java_major(candidate) >= min_major:
            return candidate
    raise DiagramError(f"Compatible Java {min_major}+ runtime not found for PlantUML MIT rendering.")


def find_local_browser() -> Path:
    candidates: list[Path] = []
    if os.environ.get("MERMAID_BROWSER"):
        candidates.append(Path(os.environ["MERMAID_BROWSER"]))
    if os.name == "nt":
        candidates.extend([
            Path(r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
            Path(r"C:\Program Files\Microsoft\Edge\Application\msedge.exe"),
            Path(r"C:\Program Files\Google\Chrome\Application\chrome.exe"),
            Path(r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe"),
        ])
    for name in ("msedge", "google-chrome", "chromium", "chromium-browser", "chrome"):
        found = shutil.which(name)
        if found:
            candidates.append(Path(found))
    for candidate in candidates:
        if candidate.is_file():
            return candidate
    raise DiagramError("Local Microsoft Edge or Google Chrome executable not found for Mermaid rendering.")


def render_plantuml(source_path: Path, jar_path: Path, java_exe: Path) -> str:
    text = source_path.read_text(encoding="utf-8")
    cmd = [
        str(java_exe),
        "-Djava.awt.headless=true",
        "-DPLANTUML_SECURITY_PROFILE=ALLOWLIST",
        "-jar",
        str(jar_path),
        "-Playout=smetana",
        "-tsvg",
        "-pipe",
        "-charset",
        "UTF-8",
        "-failfast2",
    ]
    try:
        res = subprocess.run(
            cmd,
            input=text,
            capture_output=True,
            text=True,
            encoding="utf-8",
            timeout=60,
        )
    except (OSError, subprocess.SubprocessError) as exc:
        raise DiagramError(f"PlantUML execution failed for {source_path.name}: {exc}") from exc
    if res.returncode != 0 or "<svg" not in res.stdout:
        detail = (res.stderr or res.stdout or "").strip().splitlines()
        hint = detail[-1] if detail else f"exit code {res.returncode}"
        raise DiagramError(f"PlantUML syntax/render failed for {source_path.name}: {hint}")
    return res.stdout


def render_mermaid(source_path: Path, js_path: Path, browser_exe: Path) -> str:
    src = source_path.read_text(encoding="utf-8")
    tmp_root = shared_cache_root() / "tmp"
    tmp_root.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="wls-mmd-", dir=tmp_root) as tmp_dir:
        tmp_path = Path(tmp_dir)
        shutil.copy2(js_path, tmp_path / "mermaid.min.js")
        html_path = tmp_path / "render.html"
        html_path.write_text(
            f"""<!doctype html><html><head><meta charset="utf-8"></head><body>
<div id="out"></div><pre id="err"></pre>
<script charset="utf-8" src="./mermaid.min.js"></script>
<script>
window.addEventListener('DOMContentLoaded', async () => {{
  try {{
    window.mermaid.initialize({{ startOnLoad: false, securityLevel: 'strict', theme: 'default' }});
    const {{ svg }} = await window.mermaid.render('wlsDiagram', {json.dumps(src)});
    document.getElementById('out').innerHTML = svg;
    document.body.dataset.status = 'ok';
  }} catch (e) {{
    document.getElementById('err').textContent = String(e && e.message ? e.message : e);
    document.body.dataset.status = 'err';
  }}
}});
</script></body></html>""",
            encoding="utf-8",
        )
        cmd = [
            str(browser_exe),
            "--headless=new",
            "--disable-gpu",
            "--no-sandbox",
            "--virtual-time-budget=10000",
            "--dump-dom",
            html_path.as_uri(),
        ]
        try:
            res = subprocess.run(
                cmd,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                timeout=60,
            )
        except (OSError, subprocess.SubprocessError) as exc:
            raise DiagramError(f"Mermaid browser execution failed for {source_path.name}: {exc}") from exc
        if res.returncode != 0 or 'data-status="ok"' not in res.stdout:
            err_match = re.search(r'<pre id="err">(.*?)</pre>', res.stdout, re.DOTALL)
            detail = err_match.group(1).strip() if err_match else f"exit code {res.returncode}"
            raise DiagramError(f"Mermaid syntax/render failed for {source_path.name}: {detail}")
        out_match = re.search(r'<div id="out">(<svg\b.*?</svg>)</div>', res.stdout, re.DOTALL)
        if not out_match:
            raise DiagramError(f"Mermaid produced no SVG output for {source_path.name}.")
        svg_text = out_match.group(1)
        vb_match = re.search(r'viewBox="[^"]*\s+([0-9.]+)\s+([0-9.]+)"', svg_text)
        if vb_match:
            w, h = vb_match.group(1), vb_match.group(2)
            svg_text = re.sub(r'(<svg\b[^>]*?)\s+width="100%"', rf'\1 width="{w}" height="{h}"', svg_text, count=1)
        return svg_text


def embed_source_hash(svg_text: str, source_hash: str) -> str:
    cleaned = SOURCE_HASH_MARKER.sub("", svg_text).strip()
    return f"<!-- wls-source-sha256: {source_hash} -->\n{cleaned}\n"


def validate_source_security(source_path: Path) -> list[str]:
    text = source_path.read_text(encoding="utf-8")
    errors: list[str] = []
    for pattern, message in FORBIDDEN_SOURCE_PATTERNS:
        if pattern.search(text):
            errors.append(f"{source_path}: {message}")
    return errors


def validate_svg_file(svg_path: Path, expected_source_hash: str) -> list[str]:
    errors: list[str] = []
    text = svg_path.read_text(encoding="utf-8")
    if "<svg" not in text:
        errors.append(f"{svg_path}: missing <svg> root element")
    for pattern, message in FORBIDDEN_SVG_PATTERNS:
        if pattern.search(text):
            errors.append(f"{svg_path}: {message}")
    marker = SOURCE_HASH_MARKER.search(text)
    if not marker:
        errors.append(f"{svg_path}: missing wls-source-sha256 freshness marker")
    elif marker.group(1) != expected_source_hash:
        errors.append(f"{svg_path}: stale SVG render (source changed without re-rendering)")
    # Strip leading XML declaration/comments to verify well-formed XML around <svg>
    svg_start = text.find("<svg")
    if svg_start >= 0:
        try:
            ET.fromstring(text[svg_start:])
        except ET.ParseError as exc:
            errors.append(f"{svg_path}: invalid SVG XML: {exc}")
    return errors


def check_catalog(
    catalog_path: Path,
    tasks_path: Path,
    repo_root: Path,
    manifest: dict,
    verify_syntax: bool = False,
    allow_download: bool = True,
) -> list[str]:
    errors: list[str] = []
    try:
        catalog = json.loads(catalog_path.read_text(encoding="utf-8"))
        tasks_data = json.loads(tasks_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        return [f"Failed loading catalog or TASKS.json: {exc}"]

    valid_reqs = {r["id"] for r in tasks_data.get("requirements", [])}
    valid_tasks = {t["id"] for t in tasks_data.get("tasks", [])}
    entries = catalog.get("entries")
    if not isinstance(entries, list) or not entries:
        return ["Catalog must contain a non-empty entries list."]

    seen_ids: set[str] = set()
    java_exe: Path | None = None
    jar_path: Path | None = None
    browser_exe: Path | None = None
    mermaid_js: Path | None = None

    for entry in entries:
        eid = entry.get("id", "<missing>")
        if not isinstance(eid, str) or not eid or eid in seen_ids:
            errors.append(f"Duplicate or invalid diagram ID: {eid}")
            continue
        seen_ids.add(eid)

        status = entry.get("status")
        if status not in ALLOWED_STATUSES:
            errors.append(f"{eid}: invalid status '{status}'")
        notation = entry.get("notation")
        if notation not in ALLOWED_NOTATIONS:
            errors.append(f"{eid}: invalid notation '{notation}'")

        owner = entry.get("ownerTask")
        if owner not in valid_tasks:
            errors.append(f"{eid}: unknown ownerTask '{owner}'")
        for consumer in entry.get("consumers", []):
            if consumer not in valid_tasks:
                errors.append(f"{eid}: unknown consumer task '{consumer}'")
        for req in entry.get("requirements", []):
            if req in RETIRED_REQUIREMENTS:
                errors.append(f"{eid}: references retired requirement '{req}'")
            elif req not in valid_reqs:
                errors.append(f"{eid}: unknown requirement '{req}'")
        for adr in entry.get("adrs", []):
            if not (repo_root / adr).is_file():
                errors.append(f"{eid}: missing ADR reference '{adr}'")

        artifacts = entry.get("artifacts", [])
        if status in ("planned", "later"):
            if artifacts:
                errors.append(f"{eid}: {status} entry must not claim rendered artifacts")
            continue

        if status in AUTHORED_STATUSES and not artifacts:
            errors.append(f"{eid}: authored status '{status}' requires at least one source/SVG artifact")
            continue

        for art in artifacts:
            src_rel = art.get("source", "")
            svg_rel = art.get("svg", "")
            renderer = art.get("renderer", "")
            recorded_sha = art.get("sourceSha256", "")
            src_path = repo_root / src_rel
            svg_path = repo_root / svg_rel
            if not src_rel or not src_path.is_file():
                errors.append(f"{eid}: missing diagram source '{src_rel}'")
                continue
            errors.extend(validate_source_security(src_path))
            actual_sha = normalized_sha256(src_path)
            if recorded_sha != actual_sha:
                errors.append(f"{eid}: stale catalog sourceSha256 for '{src_rel}' (re-run diagrams:render)")
            if not svg_rel or not svg_path.is_file():
                errors.append(f"{eid}: missing rendered SVG export '{svg_rel}'")
            else:
                errors.extend(validate_svg_file(svg_path, actual_sha))

            if verify_syntax:
                try:
                    if renderer == "plantuml":
                        if jar_path is None:
                            jar_path = ensure_plantuml_jar(manifest, allow_download=allow_download)
                            java_exe = find_java(int(manifest["renderers"]["plantuml"]["minJavaMajor"]))
                        render_plantuml(src_path, jar_path, java_exe)
                    elif renderer == "mermaid":
                        if mermaid_js is None:
                            mermaid_js = ensure_mermaid_bundle(manifest, allow_download=allow_download)
                            browser_exe = find_local_browser()
                        render_mermaid(src_path, mermaid_js, browser_exe)
                    else:
                        errors.append(f"{eid}: unknown renderer '{renderer}'")
                except DiagramError as exc:
                    errors.append(f"{eid}: {exc}")

    return errors


def render_catalog(catalog_path: Path, repo_root: Path, manifest: dict, allow_download: bool = True) -> int:
    catalog = json.loads(catalog_path.read_text(encoding="utf-8"))
    rendered_count = 0
    java_exe: Path | None = None
    jar_path: Path | None = None
    browser_exe: Path | None = None
    mermaid_js: Path | None = None

    for entry in catalog.get("entries", []):
        if entry.get("status") not in AUTHORED_STATUSES:
            continue
        for art in entry.get("artifacts", []):
            src_path = repo_root / art["source"]
            svg_path = repo_root / art["svg"]
            if not src_path.is_file():
                raise DiagramError(f"{entry['id']}: missing source file '{art['source']}'")
            sec_errors = validate_source_security(src_path)
            if sec_errors:
                raise DiagramError("; ".join(sec_errors))

            renderer = art["renderer"]
            if renderer == "plantuml":
                if jar_path is None:
                    jar_path = ensure_plantuml_jar(manifest, allow_download=allow_download)
                    java_exe = find_java(int(manifest["renderers"]["plantuml"]["minJavaMajor"]))
                svg_raw = render_plantuml(src_path, jar_path, java_exe)
            elif renderer == "mermaid":
                if mermaid_js is None:
                    mermaid_js = ensure_mermaid_bundle(manifest, allow_download=allow_download)
                    browser_exe = find_local_browser()
                svg_raw = render_mermaid(src_path, mermaid_js, browser_exe)
            else:
                raise DiagramError(f"{entry['id']}: unsupported renderer '{renderer}'")

            src_sha = normalized_sha256(src_path)
            svg_final = embed_source_hash(svg_raw, src_sha)
            svg_path.parent.mkdir(parents=True, exist_ok=True)
            svg_path.write_text(svg_final, encoding="utf-8", newline="\n")
            art["sourceSha256"] = src_sha
            rendered_count += 1

    catalog_path.write_text(json.dumps(catalog, indent=2) + "\n", encoding="utf-8", newline="\n")
    return rendered_count


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mode", choices=("check", "render"), default="check")
    parser.add_argument("--catalog", type=Path, default=DEFAULT_CATALOG)
    parser.add_argument("--tasks", type=Path, default=DEFAULT_TASKS)
    parser.add_argument("--repo", type=Path, default=ROOT)
    parser.add_argument("--manifest", type=Path, default=RENDERERS_MANIFEST)
    parser.add_argument("--verify-syntax", action="store_true", help="Invoke local renderers to verify authored diagram syntax")
    parser.add_argument("--no-download", action="store_true", help="Fail if pinned renderers are not already cached")
    args = parser.parse_args(argv)

    try:
        manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
        if args.mode == "render":
            count = render_catalog(args.catalog, args.repo, manifest, allow_download=not args.no_download)
            print(f"PASS: rendered {count} diagram(s) to SVG and updated sourceSha256 in {args.catalog.name}.")
            return 0
        errors = check_catalog(
            args.catalog,
            args.tasks,
            args.repo,
            manifest,
            verify_syntax=args.verify_syntax,
            allow_download=not args.no_download,
        )
    except (DiagramError, OSError, json.JSONDecodeError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2

    for err in errors:
        print(f"ERROR: {err}", file=sys.stderr)
    if not errors:
        mode_note = " with local renderer syntax verification" if args.verify_syntax else ""
        print(f"PASS: diagram catalog, requirement/task/ADR links, security rules, and SVG freshness{mode_note}.")
        return 0
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
