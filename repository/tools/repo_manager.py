#!/usr/bin/env python3
"""
YOHADOS OS Repository Health Check, Retention Policy, & Release Snapshot Tool.
Implements Section 12 repository governance over signed YPM channels.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import sys
import time
from pathlib import Path

CHANNELS = ["stable", "testing", "development", "security-updates", "optional"]


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def check_channel_health(channel_dir: Path, now_epoch: int) -> tuple[bool, list[str]]:
    errors: list[str] = []
    repodata_path = channel_dir / "repodata.json"
    sig_path = channel_dir / "repodata.json.sig"
    if not repodata_path.exists():
        return False, [f"Missing {repodata_path}"]
    if not sig_path.exists():
        return False, [f"Missing {sig_path}"]

    repodata_raw = repodata_path.read_bytes()
    repodata = json.loads(repodata_raw.decode("utf-8"))
    sig = json.loads(sig_path.read_text(encoding="utf-8"))

    actual_repodata_sha = hashlib.sha256(repodata_raw).hexdigest()
    if sig.get("payload_sha256") != actual_repodata_sha:
        errors.append(
            f"Signature digest mismatch in {channel_dir.name}: "
            f"{sig.get('payload_sha256')} != {actual_repodata_sha}"
        )

    if repodata.get("expires_at_epoch", 0) <= now_epoch:
        errors.append(f"Expired repodata in {channel_dir.name}")

    for pkg in repodata.get("packages", []):
        pkg_file = channel_dir / "packages" / pkg["filename"]
        if not pkg_file.exists():
            errors.append(f"Missing indexed package file: {pkg_file}")
            continue
        if pkg_file.stat().st_size != pkg["archive_size"]:
            errors.append(f"Size mismatch for {pkg_file.name}")
        if sha256_file(pkg_file) != pkg["archive_sha256"]:
            errors.append(f"SHA-256 mismatch for {pkg_file.name}")

    return len(errors) == 0, errors


def health_check(repo_root: Path) -> int:
    now = int(time.time())
    report: dict[str, dict] = {}
    all_ok = True
    for ch in CHANNELS:
        ch_dir = repo_root / "channels" / ch
        ok, errs = check_channel_health(ch_dir, now)
        if not ok:
            all_ok = False
        count = 0
        rp = ch_dir / "repodata.json"
        if rp.exists():
            count = len(json.loads(rp.read_text(encoding="utf-8")).get("packages", []))
        report[ch] = {"healthy": ok, "package_count": count, "errors": errs}

    print(json.dumps({"timestamp_epoch": now, "healthy": all_ok, "channels": report}, indent=2))
    return 0 if all_ok else 1


def create_snapshot(repo_root: Path, label: str) -> int:
    if health_check(repo_root) != 0:
        print("Refusing to snapshot unhealthy repository!", file=sys.stderr)
        return 1
    snap_dest = repo_root / "metadata" / "snapshots" / label
    if snap_dest.exists():
        shutil.rmtree(snap_dest)
    snap_dest.mkdir(parents=True, exist_ok=True)
    for ch in CHANNELS:
        src_ch = repo_root / "channels" / ch
        dst_ch = snap_dest / ch
        dst_ch.mkdir(parents=True, exist_ok=True)
        shutil.copy2(src_ch / "repodata.json", dst_ch / "repodata.json")
        shutil.copy2(src_ch / "repodata.json.sig", dst_ch / "repodata.json.sig")
    print(f"Created verified repository metadata snapshot at {snap_dest}")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="YOHADOS Repository Governance Tool")
    parser.add_argument("--repo-root", default="repository", help="Path to repository root")
    sub = parser.add_subparsers(dest="cmd", required=True)
    sub.add_parser("health-check")
    snap = sub.add_parser("snapshot")
    snap.add_argument("--label", required=True)
    args = parser.parse_args()

    root = Path(args.repo_root)
    if args.cmd == "health-check":
        return health_check(root)
    if args.cmd == "snapshot":
        return create_snapshot(root, args.label)
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
