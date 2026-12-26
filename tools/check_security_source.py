#!/usr/bin/env python3
"""Offline security-focused static source & configuration analysis (JWD-119).

Zero cloud uploads, zero paid services, zero third-party Python dependencies.
Complements (and never replaces) hosted native Clippy (`cargo clippy --workspace
--all-targets --locked -- -D warnings`), strict TypeScript (`tsc --noEmit`),
secret scanning (`check_secrets.py`), and dependency advisories (`check_dependencies.py`).

Exit codes:
  0 - Clean scan (no unsuppressed findings, valid policy/config)
  1 - One or more unsuppressed security findings detected
  2 - Tool/configuration/policy error (missing targets, invalid JSON, due/expired/blanket exception)
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from dataclasses import dataclass
from pathlib import Path
from typing import Iterable

SCANNER_VERSION = "1.0.0"
APPROVED_OWNER = "ru5iru"


@dataclass(frozen=True)
class Rule:
    rule_id: str
    severity: str
    surface: str
    pattern: re.Pattern[str]
    message: str


@dataclass(frozen=True)
class Finding:
    rule_id: str
    severity: str
    path: str
    line: int
    message: str


TS_RULES: tuple[Rule, ...] = (
    Rule(
        "SEC-TS-001",
        "High",
        "react-ts",
        re.compile(
            r"\b(dangerouslySetInnerHTML|innerHTML|outerHTML|insertAdjacentHTML|document\.write)\b|\beval\s*\(|\bnew\s+Function\s*\("
        ),
        "Unsafe DOM/script injection sink in frontend source.",
    ),
    Rule(
        "SEC-TS-002",
        "High",
        "react-ts",
        re.compile(r"""['"`]\s*javascript:|\bwindow\.open\s*\("""),
        "Unsafe javascript: URL or unreviewed window.open() call in frontend source.",
    ),
    Rule(
        "SEC-TS-003",
        "High",
        "react-ts",
        re.compile(r"\b(localStorage|sessionStorage|indexedDB)\b|\bdocument\.cookie\b"),
        "Direct WebView storage/cookie access violates Rust/OS credential & storage boundaries.",
    ),
    Rule(
        "SEC-TS-004",
        "High",
        "react-ts",
        re.compile(r"\b(fetch|XMLHttpRequest|WebSocket)\s*\("),
        "Direct renderer network call violates native Rust network boundary.",
    ),
    Rule(
        "SEC-TS-005",
        "Medium",
        "react-ts",
        re.compile(r"""target\s*=\s*['"]_blank['"]"""),
        "target=_blank requires explicit rel='noopener noreferrer' review.",
    ),
)

RUST_RULES: tuple[Rule, ...] = (
    Rule(
        "SEC-RS-001",
        "Critical",
        "rust",
        re.compile(r"\bunsafe\s*\{|\bunsafe\s+fn\b|#!\s*\[allow\([^\]]*unsafe_code|#\s*\[allow\([^\]]*unsafe_code"),
        "Unsafe Rust block/function or unsafe_code lint override violates workspace forbid policy.",
    ),
    Rule(
        "SEC-RS-002",
        "High",
        "rust",
        re.compile(r"\b(?:std|tokio)::process::Command\b"),
        "OS subprocess invocation requires explicit security review and exception.",
    ),
    Rule(
        "SEC-RS-003",
        "High",
        "rust",
        re.compile(
            r"""\bformat!\s*\(\s*"\s*(?:SELECT|INSERT|UPDATE|DELETE|DROP|ALTER)\b""",
            re.IGNORECASE,
        ),
        "Dynamic SQL string formatting risks SQL injection; use parameterized statements.",
    ),
    Rule(
        "SEC-RS-004",
        "High",
        "rust",
        re.compile(
            r"\b(danger_accept_invalid_certs|danger_accept_invalid_hostnames|accept_invalid_certs)\b"
        ),
        "TLS certificate/hostname verification bypass is forbidden.",
    ),
    Rule(
        "SEC-RS-005",
        "High",
        "rust",
        re.compile(r"\b(TcpListener::bind|HttpServer::new|axum::serve|warp::serve)\b"),
        "Local HTTP/TCP listener violates FR-042 (no generic local HTTP relay).",
    ),
)


def parse_utc(raw: str, field_name: str) -> dt.datetime:
    if not isinstance(raw, str) or not raw.strip():
        raise ValueError(f"Exception field '{field_name}' must be a non-empty UTC timestamp.")
    text = raw.strip()
    if len(text) == 10 and re.fullmatch(r"\d{4}-\d{2}-\d{2}", text):
        return dt.datetime.strptime(text, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc)
    if text.endswith("Z"):
        text = text[:-1] + "+00:00"
    parsed = dt.datetime.fromisoformat(text)
    if parsed.tzinfo is None:
        raise ValueError(f"Exception field '{field_name}' must include UTC timezone.")
    return parsed.astimezone(dt.timezone.utc)


def load_exceptions(path: Path, now_utc: dt.datetime) -> list[dict[str, str]]:
    if not path.is_file():
        raise ValueError(f"Missing exceptions file: {path}")
    data = json.loads(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("policy") != "ADR-0010":
        raise ValueError("Exceptions file must declare policy 'ADR-0010'.")
    items = data.get("exceptions")
    if not isinstance(items, list):
        raise ValueError("Exceptions file 'exceptions' must be a list.")

    validated: list[dict[str, str]] = []
    required_fields = (
        "id",
        "ruleId",
        "path",
        "findingId",
        "approver",
        "justification",
        "reviewDue",
        "expiresAt",
        "removalTrigger",
    )
    for idx, entry in enumerate(items):
        if not isinstance(entry, dict):
            raise ValueError(f"Exception #{idx} must be a JSON object.")
        for field in required_fields:
            val = entry.get(field)
            if not isinstance(val, str) or not val.strip():
                raise ValueError(f"Exception #{idx} missing required string field '{field}'.")
        rel_path = entry["path"].strip().replace("\\", "/")
        if "*" in rel_path or rel_path.endswith("/") or rel_path in (".", ""):
            raise ValueError(
                f"Exception '{entry['id']}' uses blanket/wildcard path '{rel_path}', which ADR-0010 forbids."
            )
        if entry["approver"].strip() != APPROVED_OWNER:
            raise ValueError(
                f"Exception '{entry['id']}' approver must be '{APPROVED_OWNER}'."
            )
        if not re.fullmatch(r"WLS-SEC-\d{4}-\d{3}", entry["findingId"].strip()):
            raise ValueError(
                f"Exception '{entry['id']}' findingId must match WLS-SEC-YYYY-NNN."
            )
        review_due = parse_utc(entry["reviewDue"], "reviewDue")
        expires_at = parse_utc(entry["expiresAt"], "expiresAt")
        if review_due > expires_at:
            raise ValueError(f"Exception '{entry['id']}' has reviewDue after expiresAt.")
        if now_utc >= expires_at:
            raise ValueError(
                f"Exception '{entry['id']}' expired at {entry['expiresAt']} (ADR-0010 HOLD)."
            )
        if now_utc >= review_due:
            raise ValueError(
                f"Exception '{entry['id']}' review is due since {entry['reviewDue']} (ADR-0010 HOLD)."
            )
        validated.append(
            {
                "id": entry["id"].strip(),
                "ruleId": entry["ruleId"].strip(),
                "path": rel_path,
            }
        )
    return validated


def strip_line_comment(line: str, is_rust: bool) -> str:
    # Remove simple trailing // comments for heuristic scanning without hiding strings.
    idx = line.find("//")
    if idx != -1:
        prefix = line[:idx]
        if prefix.count('"') % 2 == 0 and (is_rust or prefix.count("'") % 2 == 0):
            return prefix
    return line


def scan_text_file(root: Path, file_path: Path, rules: Iterable[Rule], is_rust: bool) -> list[Finding]:
    rel = file_path.relative_to(root).as_posix()
    text = file_path.read_text(encoding="utf-8")
    findings: list[Finding] = []
    for lineno, raw_line in enumerate(text.splitlines(), start=1):
        code = strip_line_comment(raw_line, is_rust=is_rust)
        for rule in rules:
            if rule.pattern.search(code):
                if rule.rule_id == "SEC-TS-005" and "noopener" in code and "noreferrer" in code:
                    continue
                findings.append(
                    Finding(
                        rule_id=rule.rule_id,
                        severity=rule.severity,
                        path=rel,
                        line=lineno,
                        message=rule.message,
                    )
                )
    return findings


def scan_tauri_config(root: Path) -> list[Finding]:
    findings: list[Finding] = []
    conf_path = root / "src-tauri" / "tauri.conf.json"
    if not conf_path.is_file():
        raise ValueError(f"Required Tauri config missing: {conf_path}")
    conf = json.loads(conf_path.read_text(encoding="utf-8"))
    csp = conf.get("app", {}).get("security", {}).get("csp")
    rel = conf_path.relative_to(root).as_posix()
    if not isinstance(csp, str) or not csp.strip():
        findings.append(
            Finding("SEC-CFG-001", "Critical", rel, 1, "Tauri CSP must be explicitly configured.")
        )
    else:
        bad_tokens = ("'unsafe-inline'", "'unsafe-eval'", "https://", "http://*", " *")
        for token in bad_tokens:
            if token in csp:
                findings.append(
                    Finding(
                        "SEC-CFG-001",
                        "Critical",
                        rel,
                        1,
                        f"Tauri CSP contains forbidden directive token '{token.strip()}'.",
                    )
                )
        if "object-src 'none'" not in csp or "frame-ancestors 'none'" not in csp:
            findings.append(
                Finding(
                    "SEC-CFG-001",
                    "Critical",
                    rel,
                    1,
                    "Tauri CSP must enforce object-src 'none' and frame-ancestors 'none'.",
                )
            )

    cap_dir = root / "src-tauri" / "capabilities"
    if not cap_dir.is_dir():
        raise ValueError(f"Required Tauri capabilities directory missing: {cap_dir}")
    cap_files = sorted(cap_dir.glob("*.json"))
    if not cap_files:
        raise ValueError(f"No capability JSON files found in {cap_dir}")
    forbidden_perms = ("shell:allow-execute", "shell:default", "fs:allow-write", "http:default", "*")
    for cap_file in cap_files:
        cap_rel = cap_file.relative_to(root).as_posix()
        cap_data = json.loads(cap_file.read_text(encoding="utf-8"))
        perms = cap_data.get("permissions", [])
        if not isinstance(perms, list):
            raise ValueError(f"Malformed permissions list in {cap_rel}")
        for perm in perms:
            perm_str = perm if isinstance(perm, str) else json.dumps(perm)
            for bad in forbidden_perms:
                if perm_str == bad or (bad != "*" and bad in perm_str):
                    findings.append(
                        Finding(
                            "SEC-CFG-002",
                            "Critical",
                            cap_rel,
                            1,
                            f"Forbidden broad/privileged Tauri capability permission detected ({bad}).",
                        )
                    )
        if "remote" in cap_data:
            findings.append(
                Finding(
                    "SEC-CFG-002",
                    "Critical",
                    cap_rel,
                    1,
                    "Remote URL capability access is forbidden in local desktop capabilities.",
                )
            )

    index_html = root / "frontend" / "index.html"
    if not index_html.is_file():
        raise ValueError(f"Required frontend entry missing: {index_html}")
    html_text = index_html.read_text(encoding="utf-8")
    html_rel = index_html.relative_to(root).as_posix()
    for lineno, line in enumerate(html_text.splitlines(), start=1):
        if re.search(r"""<(?:script|link)\b[^>]+(?:src|href)\s*=\s*['"]https?://""", line, re.IGNORECASE):
            findings.append(
                Finding(
                    "SEC-CFG-003",
                    "High",
                    html_rel,
                    lineno,
                    "External CDN script/stylesheet reference in frontend/index.html is forbidden.",
                )
            )
    return findings


def scan_repository(
    root: Path,
    exceptions_path: Path,
    now_utc: dt.datetime | None = None,
) -> tuple[list[Finding], list[Finding], dict[str, int]]:
    now = now_utc or dt.datetime.now(dt.timezone.utc)
    exceptions = load_exceptions(exceptions_path, now)
    suppressed_keys = {(e["ruleId"], e["path"]) for e in exceptions}

    fe_src = root / "frontend" / "src"
    crates_dir = root / "crates"
    tauri_src = root / "src-tauri" / "src"
    for required_dir in (fe_src, crates_dir, tauri_src):
        if not required_dir.is_dir():
            raise ValueError(f"Required source directory missing: {required_dir}")

    all_findings: list[Finding] = []
    counts = {"ts_files": 0, "rust_files": 0, "config_files": 0}

    for ts_file in sorted(fe_src.rglob("*")):
        if ts_file.is_file() and ts_file.suffix in (".ts", ".tsx"):
            counts["ts_files"] += 1
            all_findings.extend(scan_text_file(root, ts_file, TS_RULES, is_rust=False))

    for rust_root in (crates_dir, tauri_src):
        for rs_file in sorted(rust_root.rglob("*.rs")):
            if rs_file.is_file():
                counts["rust_files"] += 1
                all_findings.extend(scan_text_file(root, rs_file, RUST_RULES, is_rust=True))

    counts["config_files"] = 2 + len(list((root / "src-tauri" / "capabilities").glob("*.json")))
    all_findings.extend(scan_tauri_config(root))

    active: list[Finding] = []
    suppressed: list[Finding] = []
    for f in all_findings:
        if (f.rule_id, f.path) in suppressed_keys:
            suppressed.append(f)
        else:
            active.append(f)
    return active, suppressed, counts


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Offline security source & config analyzer (JWD-119).")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parent.parent)
    parser.add_argument(
        "--exceptions",
        type=Path,
        default=None,
        help="Path to ADR-0010 exceptions JSON (default: <root>/tools/security-source-exceptions.json).",
    )
    parser.add_argument("--json", action="store_true", help="Emit sanitized JSON summary.")
    args = parser.parse_args(argv)

    root = args.root.resolve()
    exc_path = (args.exceptions or (root / "tools" / "security-source-exceptions.json")).resolve()

    try:
        active, suppressed, counts = scan_repository(root, exc_path)
    except Exception as err:  # noqa: BLE001
        print(f"ERROR [security-source]: {err}", file=sys.stderr)
        return 2

    summary = {
        "scanner": "check_security_source.py",
        "version": SCANNER_VERSION,
        "counts": counts,
        "activeFindings": [
            {
                "ruleId": f.rule_id,
                "severity": f.severity,
                "path": f.path,
                "line": f.line,
                "message": f.message,
            }
            for f in active
        ],
        "suppressedCount": len(suppressed),
    }

    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        if active:
            for f in active:
                print(
                    f"FINDING [{f.severity}] {f.rule_id} {f.path}:{f.line} - {f.message}",
                    file=sys.stderr,
                )
            print(
                f"FAIL: {len(active)} unsuppressed security source finding(s) across "
                f"{counts['ts_files']} TS/TSX, {counts['rust_files']} Rust, {counts['config_files']} config files.",
                file=sys.stderr,
            )
        else:
            print(
                f"PASS: security source analysis clean (0 active, {len(suppressed)} suppressed) across "
                f"{counts['ts_files']} TS/TSX, {counts['rust_files']} Rust, {counts['config_files']} config files."
            )
    return 1 if active else 0


if __name__ == "__main__":
    raise SystemExit(main())
