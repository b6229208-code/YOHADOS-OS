#!/usr/bin/env python3
"""
YOHADOS OS Automatic Build Resource Monitor & Parallelism Guard.
Enforces Section 4 & RESOURCE_LIMITS.md rules before and during builds.
"""

from __future__ import annotations

import argparse
import json
import os
import shutil
import sys
import time
from pathlib import Path


MIN_MEM_AVAILABLE_MIB = 900
MIN_DISK_FREE_GIB = 25.0


def read_meminfo_mib() -> dict[str, int]:
    info: dict[str, int] = {}
    meminfo = Path("/proc/meminfo")
    if not meminfo.exists():
        return {"MemTotal": 0, "MemAvailable": 0, "SwapTotal": 0, "SwapFree": 0}
    for line in meminfo.read_text(encoding="utf-8").splitlines():
        parts = line.split()
        if len(parts) >= 2:
            key = parts[0].rstrip(":")
            if parts[1].isdigit():
                info[key] = int(parts[1]) // 1024
    return info


def read_disk_free_gib(target_path: Path) -> float:
    check_path = target_path if target_path.exists() else Path("/")
    usage = shutil.disk_usage(check_path)
    return round(usage.free / (1024 ** 3), 2)


def compute_safe_jobs(mem_avail_mib: int, disk_free_gib: float, cpu_threads: int) -> tuple[int, str]:
    if disk_free_gib < MIN_DISK_FREE_GIB:
        return 0, f"CRITICAL: Free disk {disk_free_gib} GiB < minimum {MIN_DISK_FREE_GIB} GiB"
    if mem_avail_mib < MIN_MEM_AVAILABLE_MIB:
        return 0, f"CRITICAL: Available RAM {mem_avail_mib} MiB < minimum {MIN_MEM_AVAILABLE_MIB} MiB"
    if mem_avail_mib >= 4500:
        jobs = min(4, max(1, cpu_threads - 2))
        return jobs, "NORMAL (-j4 safe tier)"
    if mem_avail_mib >= 2500:
        return min(2, cpu_threads), "THROTTLED (-j2 medium-memory tier)"
    return 1, "SURVIVAL (-j1 low-memory tier)"


def snapshot(build_dir: Path, host_mount: Path | None = None) -> dict:
    mem = read_meminfo_mib()
    cpu_threads = os.cpu_count() or 1
    build_free = read_disk_free_gib(build_dir)
    host_free = read_disk_free_gib(host_mount) if host_mount and host_mount.exists() else build_free
    effective_free_gib = min(build_free, host_free)
    mem_avail = mem.get("MemAvailable", 0)
    jobs, reason = compute_safe_jobs(mem_avail, effective_free_gib, cpu_threads)
    return {
        "timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
        "cpu_threads": cpu_threads,
        "mem_total_mib": mem.get("MemTotal", 0),
        "mem_available_mib": mem_avail,
        "swap_total_mib": mem.get("SwapTotal", 0),
        "swap_free_mib": mem.get("SwapFree", 0),
        "build_disk_free_gib": build_free,
        "effective_physical_free_gib": effective_free_gib,
        "recommended_jobs": jobs,
        "policy_tier": reason,
        "safe_to_build": jobs > 0,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="YOHADOS OS Resource Guard")
    parser.add_argument("--build-dir", default="/opt/yohados-build", help="Linux native build directory")
    parser.add_argument(
        "--host-mount",
        default="/mnt/c",
        help="Underlying physical host mount for sparse WSL2 disk free-space check",
    )
    parser.add_argument("--print-jobs", action="store_true", help="Print only recommended job integer")
    parser.add_argument("--enforce", action="store_true", help="Exit non-zero if resources are below safety floor")
    args = parser.parse_args()

    data = snapshot(Path(args.build_dir), Path(args.host_mount))
    if args.print_jobs:
        print(data["recommended_jobs"])
    else:
        print(json.dumps(data, indent=2))

    if args.enforce and not data["safe_to_build"]:
        print(f"RESOURCE GUARD HALT: {data['policy_tier']}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
