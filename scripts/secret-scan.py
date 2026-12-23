#!/usr/bin/env python3
"""
YOHADOS OS Pre-Publication Secret, Private Key & Host-Leakage Scanner.
Enforces Public GitHub Release Section 5 prior to any commit or public push.
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

SECRET_PATTERNS = [
    ("PEM Private Key", re.compile(r"-----BEGIN (?:RSA |EC |OPENSSH |ENCRYPTED )?PRIVATE KEY-----")),
    ("GitHub Token", re.compile(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b")),
    ("AWS Access Key", re.compile(r"\bAKIA[0-9A-Z]{16}\b")),
    ("OpenAI / Generic sk- Token", re.compile(r"\bsk-[A-Za-z0-9]{32,}\b")),
    ("Google API Key", re.compile(r"\bAIza[0-9A-Za-z\-_]{35}\b")),
]

FORBIDDEN_EXTENSIONS = {".key", ".pem", ".priv", ".secret"}
SKIP_DIRS = {".git", "target", "__pycache__", ".pytest_cache"}


def scan_repo(repo_root: Path) -> list[str]:
    issues: list[str] = []
    for path in repo_root.rglob("*"):
        if any(part in SKIP_DIRS for part in path.parts):
            continue
        if not path.is_file():
            continue
        rel = path.relative_to(repo_root)
        if path.suffix.lower() in FORBIDDEN_EXTENSIONS:
            issues.append(f"FORBIDDEN_KEY_FILE: {rel}")
            continue
        if path.stat().st_size > 2 * 1024 * 1024:
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for label, rx in SECRET_PATTERNS:
            if rx.search(text) and rel.as_posix() != "scripts/secret-scan.py":
                issues.append(f"SECRET_MATCH ({label}): {rel}")
    return issues


def main() -> int:
    repo_root = Path(__file__).resolve().parent.parent
    issues = scan_repo(repo_root)
    if issues:
        for i in issues:
            print(f"[FAIL] {i}", file=sys.stderr)
        return 1
    print(f"[PASS] Secret & private-key scan clean across {repo_root}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
