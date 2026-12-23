from __future__ import annotations

import json
import os
import select
import shutil
import subprocess
import time
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
OVMF_CODE = Path("/usr/share/edk2/x64/OVMF_CODE.4m.fd")
OVMF_VARS = Path("/usr/share/edk2/x64/OVMF_VARS.4m.fd")
VM_DIR = Path("/opt/yohados-build/vm-disks")


def run_uefi_qemu(
    extra_args: list[str],
    vars_name: str,
    completion_marker: str,
    send_poweroff_on_marker: bool = True,
    timeout_sec: int = 75,
) -> tuple[float, str]:
    VM_DIR.mkdir(parents=True, exist_ok=True)
    vars_copy = VM_DIR / vars_name
    shutil.copy2(OVMF_VARS, vars_copy)

    cmd = [
        "qemu-system-x86_64",
        "-enable-kvm",
        "-cpu",
        "host",
        "-smp",
        "2",
        "-m",
        "1024M",
        "-display",
        "none",
        "-serial",
        "stdio",
        "-no-reboot",
        "-drive",
        f"if=pflash,format=raw,readonly=on,file={OVMF_CODE}",
        "-drive",
        f"if=pflash,format=raw,file={vars_copy}",
        "-netdev",
        "user,id=net0",
        "-device",
        "virtio-net-pci,netdev=net0",
        *extra_args,
    ]

    t0 = time.monotonic()
    proc = subprocess.Popen(
        cmd,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.STDOUT,
    )
    assert proc.stdout is not None
    assert proc.stdin is not None

    fd = proc.stdout.fileno()
    os.set_blocking(fd, False)

    chunks: list[bytes] = []
    sent_poweroff = False
    deadline = t0 + timeout_sec

    try:
        while time.monotonic() < deadline:
            if proc.poll() is not None:
                # Drain any remaining bytes
                while True:
                    try:
                        rem = os.read(fd, 65536)
                        if not rem:
                            break
                        chunks.append(rem)
                    except BlockingIOError:
                        break
                break

            ready, _, _ = select.select([fd], [], [], 0.25)
            if ready:
                try:
                    data = os.read(fd, 65536)
                    if data:
                        chunks.append(data)
                        text_so_far = b"".join(chunks).decode("utf-8", errors="replace")
                        if (
                            send_poweroff_on_marker
                            and not sent_poweroff
                            and completion_marker in text_so_far
                        ):
                            proc.stdin.write(b"\npoweroff -f\n")
                            proc.stdin.flush()
                            sent_poweroff = True
                except BlockingIOError:
                    pass
        else:
            proc.kill()
            proc.wait(timeout=5)
            partial = b"".join(chunks).decode("utf-8", errors="replace")
            raise AssertionError(
                f"QEMU UEFI boot timed out after {timeout_sec}s. Partial serial console:\n{partial[-4000:]}"
            )
    finally:
        if proc.poll() is None:
            proc.kill()
            proc.wait(timeout=5)

    elapsed = round(time.monotonic() - t0, 2)
    full_log = b"".join(chunks).decode("utf-8", errors="replace")
    return elapsed, full_log


def test_01_live_iso_boots_in_qemu_kvm_uefi_and_verifies_ypm() -> None:
    iso_path = REPO_ROOT / "release/YOHADOS-OS-1.0.0-x86_64.iso"
    assert iso_path.exists(), f"ISO missing: {iso_path}"

    elapsed, log = run_uefi_qemu(
        ["-cdrom", str(iso_path), "-boot", "d"],
        "ovmf_vars_live.fd",
        completion_marker="YOHADOS_LIVE_AUTOTEST_PASSED",
        send_poweroff_on_marker=True,
        timeout_sec=75,
    )
    (REPO_ROOT / "artifacts/qemu-live-uefi-boot.log").write_text(
        f"# QEMU/KVM UEFI Live Boot Elapsed: {elapsed}s\n{log}", encoding="utf-8"
    )

    assert "YOHADOS_LIVE_BOOT_OK" in log, f"Live boot marker missing:\n{log[-3000:]}"
    assert 'PRETTY_NAME="YOHADOS OS 1.0.0' in log
    assert "overlay" in log
    assert "yohados-security-baseline" in log
    assert "uid=1000(yohados)" in log
    assert "YOHADOS_LIVE_AUTOTEST_PASSED" in log


def _verify_disposable_disk_install_and_independent_uefi_boot(fs_type: str, size_mib: int) -> None:
    VM_DIR.mkdir(parents=True, exist_ok=True)
    disk_img = VM_DIR / f"yohados-installed-{fs_type}.img"
    if disk_img.exists():
        disk_img.unlink()
    with disk_img.open("wb") as f:
        f.truncate(size_mib * 1024 * 1024)

    backend = REPO_ROOT / "installer/backend/yohados_install_backend.py"
    inst = subprocess.run(
        [
            "python3",
            str(backend),
            "--target-image",
            str(disk_img),
            "--filesystem",
            fs_type,
            "--username",
            "yohados",
            "--hostname",
            f"yohados-{fs_type}",
            "--confirm-format",
            "YES_FORMAT_VIRTUAL_DISK",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    rep = json.loads(inst.stdout)
    assert rep["status"] == "INSTALLED"
    assert rep["filesystem"] == fs_type

    # Boot the installed virtual disk WITHOUT ANY ISO ATTACHED!
    elapsed, log = run_uefi_qemu(
        ["-drive", f"file={disk_img},format=raw,if=virtio"],
        f"ovmf_vars_{fs_type}.fd",
        completion_marker="YOHADOS_INSTALLED_FIRST_BOOT_VERIFIED",
        send_poweroff_on_marker=False,
        timeout_sec=75,
    )
    (REPO_ROOT / f"artifacts/qemu-installed-{fs_type}-uefi-boot.log").write_text(
        f"# QEMU/KVM UEFI Installed ({fs_type}) Boot Elapsed: {elapsed}s\n{log}",
        encoding="utf-8",
    )

    assert "YOHADOS_INSTALLED_SYSTEM_BOOT_OK" in log, f"Installed {fs_type} boot failed:\n{log[-3000:]}"
    assert f"HOSTNAME=yohados-{fs_type}" in log
    assert f"/ {fs_type} rw" in log
    assert "uid=1000(yohados)" in log
    assert "YOHADOS_INSTALLED_FIRST_BOOT_VERIFIED" in log


def test_02_uefi_gpt_ext4_install_and_first_boot() -> None:
    _verify_disposable_disk_install_and_independent_uefi_boot("ext4", 512)


def test_03_uefi_gpt_btrfs_install_and_first_boot() -> None:
    _verify_disposable_disk_install_and_independent_uefi_boot("btrfs", 640)
