from __future__ import annotations

import json
import subprocess
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]


def test_nftables_firewall_policy_syntax_valid() -> None:
    proc = subprocess.run(
        ["nft", "-c", "-f", str(REPO_ROOT / "security/nftables.conf")],
        capture_output=True,
        text=True,
    )
    assert proc.returncode == 0, f"nftables validation failed: {proc.stderr}"


def test_live_rootfs_security_and_permission_audit() -> None:
    live_rootfs = Path("/opt/yohados-build/live-export/rootfs")
    assert live_rootfs.exists(), "Build Live ISO first so live-export/rootfs exists"

    proc = subprocess.run(
        [
            "python3",
            str(REPO_ROOT / "security/yohados_security_audit.py"),
            "--root",
            str(live_rootfs),
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    audit = json.loads(proc.stdout)
    assert audit["passed"] is True
    assert audit["nftables_policy_present"] is True
    assert audit["sysctl_hardening_present"] is True
    assert audit["world_writable_count"] == 0


def test_installer_blocks_device_nodes_and_unconfirmed_formats() -> None:
    backend = REPO_ROOT / "installer/backend/yohados_install_backend.py"

    # 1. Refuses /dev/* paths strictly
    dev_try = subprocess.run(
        [
            "python3",
            str(backend),
            "--target-image",
            "/dev/null",
            "--confirm-format",
            "YES_FORMAT_VIRTUAL_DISK",
        ],
        capture_output=True,
        text=True,
    )
    assert dev_try.returncode != 0
    assert "SAFETY BLOCK" in dev_try.stderr

    # 2. Refuses missing confirmation token
    no_confirm = subprocess.run(
        [
            "python3",
            str(backend),
            "--target-image",
            "/tmp/nonexistent.img",
        ],
        capture_output=True,
        text=True,
    )
    assert no_confirm.returncode != 0
    assert "Destructive format refused" in no_confirm.stderr
