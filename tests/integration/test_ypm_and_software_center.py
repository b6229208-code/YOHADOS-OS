from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
YPM_BIN = Path("/opt/yohados-build/ypm-build/release/ypm")
SC_BIN = Path("/opt/yohados-build/desktop-build/bin/yohados-software-center")


def test_official_multi_channel_repositories_healthy() -> None:
    proc = subprocess.run(
        [
            "python3",
            str(REPO_ROOT / "repository/tools/repo_manager.py"),
            "--repo-root",
            str(REPO_ROOT / "repository"),
            "health-check",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    report = json.loads(proc.stdout)
    assert report["healthy"] is True
    for ch in ("stable", "testing", "development", "security-updates", "optional"):
        assert report["channels"][ch]["healthy"] is True


def test_end_to_end_ypm_lifecycle_and_software_center_gui() -> None:
    assert YPM_BIN.exists(), f"Missing {YPM_BIN}"
    assert SC_BIN.exists(), f"Missing {SC_BIN}"

    pub_files = list((REPO_ROOT / "repository/signing").glob("*.pub"))
    assert len(pub_files) == 1
    key_id = json.loads(pub_files[0].read_text(encoding="utf-8"))["key_id"]

    with tempfile.TemporaryDirectory(dir="/opt/yohados-build/tmp") as td:
        sysroot = Path(td) / "root"
        key_dir = sysroot / "etc/ypm/trusted-keys"
        key_dir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(pub_files[0], key_dir / pub_files[0].name)

        for ch, prio in [("security-updates", "5"), ("stable", "10"), ("optional", "20")]:
            subprocess.run(
                [
                    str(YPM_BIN),
                    "--root",
                    str(sysroot),
                    "repo-add",
                    "--name",
                    f"yohados-{ch}",
                    "--channel",
                    ch,
                    "--url",
                    str(REPO_ROOT / "repository/channels" / ch),
                    "--key-id",
                    key_id,
                    "--priority",
                    prio,
                ],
                check=True,
            )

        subprocess.run([str(YPM_BIN), "--root", str(sysroot), "sync"], check=True)

        # Install yohados-software-center -> must pull yohados-base, ypm, yohados-desktop-shell
        res = subprocess.run(
            [str(YPM_BIN), "--root", str(sysroot), "--json", "install", "yohados-software-center"],
            capture_output=True,
            text=True,
            check=True,
        )
        tx = json.loads(res.stdout)
        assert len(tx["installed"]) == 4
        assert (sysroot / "etc/os-release").exists()
        assert (sysroot / "usr/bin/ypm").exists()

        # Launch real Qt6 Software Center GUI against this live sysroot in offscreen mode
        env = os.environ.copy()
        env["QT_QPA_PLATFORM"] = "offscreen"
        gui = subprocess.run(
            [
                str(SC_BIN),
                "--ypm-bin",
                str(YPM_BIN),
                "--ypm-root",
                str(sysroot),
                "--smoke-test",
            ],
            env=env,
            capture_output=True,
            text=True,
        )
        assert gui.returncode == 0, gui.stderr
