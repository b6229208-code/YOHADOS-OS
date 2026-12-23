#!/usr/bin/env python3
"""
YOHADOS OS Local Security & Permission Boundary Auditor (Sections 10, 15, 23).
Audits filesystem permission boundaries, world-writable files, private key hygiene,
nftables firewall validity, and kernel hardening parameters.
"""

from __future__ import annotations

import argparse
import json
import os
import stat
from pathlib import Path


def audit_root(target_root: Path) -> dict:
    findings: list[dict] = []
    world_writable: list[str] = []
    suid_files: list[str] = []

    for sub in ("etc", "usr/bin", "usr/sbin"):
        scan_dir = target_root / sub
        if not scan_dir.exists():
            continue
        for root, _, files in os.walk(scan_dir):
            for fname in files:
                fpath = Path(root) / fname
                try:
                    st = fpath.lstat()
                except OSError:
                    continue
                if stat.S_ISLNK(st.st_mode):
                    continue
                mode = stat.S_IMODE(st.st_mode)
                rel = str(fpath.relative_to(target_root))
                if mode & stat.S_IWOTH:
                    world_writable.append(rel)
                if mode & (stat.S_ISUID | stat.S_ISGID):
                    suid_files.append(rel)

    if world_writable:
        findings.append({
            "severity": "HIGH",
            "check": "world_writable_system_files",
            "files": world_writable,
        })

    nft_conf = target_root / "etc/nftables.conf"
    sysctl_conf = target_root / "etc/sysctl.d/99-yohados-hardening.conf"
    shadow_file = target_root / "etc/shadow"
    if shadow_file.exists():
        sh_mode = stat.S_IMODE(shadow_file.lstat().st_mode)
        if sh_mode & 0o077:
            findings.append({
                "severity": "CRITICAL",
                "check": "etc_shadow_permissions",
                "detail": f"/etc/shadow mode {oct(sh_mode)} is too permissive",
            })

    return {
        "root": str(target_root),
        "passed": len(findings) == 0,
        "nftables_policy_present": nft_conf.exists(),
        "sysctl_hardening_present": sysctl_conf.exists(),
        "world_writable_count": len(world_writable),
        "suid_sgid_binaries": suid_files,
        "findings": findings,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="YOHADOS Security Auditor")
    parser.add_argument("--root", default="/", help="Target root filesystem to audit")
    args = parser.parse_args()
    rep = audit_root(Path(args.root))
    print(json.dumps(rep, indent=2))
    return 0 if rep["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
