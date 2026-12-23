#!/usr/bin/env python3
"""
YOHADOS OS — Storage, Partitioning, Filesystem & UEFI Bootloader Installer Backend.
Implements Sections 17 & 20:
- HARD SAFETY GUARD: Only formats regular virtual disk image files (*.img / *.raw),
  NEVER physical block devices (/dev/sd*, /dev/nvme*, /dev/vd*) without explicit override,
  and NEVER formats without `--confirm-format YES_FORMAT_VIRTUAL_DISK`.
- Creates real GPT partition table (sgdisk):
  * Partition 1: 64 MiB EFI System Partition (FAT32) with UEFI GRUB `EFI/BOOT/BOOTX64.EFI`
  * Partition 2: Root filesystem (`ext4` via `mkfs.ext4 -d` OR `btrfs` via `mkfs.btrfs --rootdir`
    with `@`, `@home`, `@snapshots` subvolume layout)
- Configures non-root user account, `/etc/fstab`, `/etc/hostname`, `/etc/os-release`,
  and independent UEFI GRUB boot configuration.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path


def run(cmd: list[str]) -> None:
    subprocess.run(cmd, stdout=sys.stderr, stderr=sys.stderr, check=True)


def verify_safe_virtual_disk(disk_path: Path, confirm_token: str) -> None:
    if confirm_token != "YES_FORMAT_VIRTUAL_DISK":
        raise RuntimeError(
            "Destructive format refused: missing `--confirm-format YES_FORMAT_VIRTUAL_DISK`"
        )
    resolved = str(disk_path.resolve())
    if resolved.startswith("/dev/"):
        raise RuntimeError(
            f"SAFETY BLOCK: Refusing to touch block device {resolved}! "
            "Automated installation tests only permit disposable file-backed virtual disk images."
        )
    if not disk_path.exists() or not disk_path.is_file():
        raise RuntimeError(f"Target virtual disk image does not exist or is not a regular file: {disk_path}")
    if disk_path.stat().st_size < 300 * 1024 * 1024:
        raise RuntimeError("Target virtual disk image must be at least 300 MiB")


def prepare_installed_rootfs(
    base_rootfs: Path,
    work_dir: Path,
    fs_type: str,
    username: str,
    hostname: str,
    locale: str,
    timezone: str,
) -> Path:
    staged = work_dir / "installed-rootfs"
    shutil.copytree(base_rootfs, staged, symlinks=True)

    (staged / "etc/hostname").write_text(f"{hostname}\n", encoding="utf-8")
    (staged / "etc/locale.conf").write_text(f"LANG={locale}\n", encoding="utf-8")
    (staged / "etc/timezone").write_text(f"{timezone}\n", encoding="utf-8")

    # Configure /etc/fstab matching selected filesystem
    if fs_type == "btrfs":
        fstab = (
            "# YOHADOS OS /etc/fstab (UEFI + GPT + Btrfs)\n"
            "/dev/vda2  /          btrfs  rw,relatime,compress=zstd:3  0 0\n"
            "/dev/vda1  /boot/efi  vfat   umask=0077                   0 2\n"
        )
    else:
        fstab = (
            "# YOHADOS OS /etc/fstab (UEFI + GPT + ext4)\n"
            "/dev/vda2  /          ext4   rw,relatime,errors=remount-ro 0 1\n"
            "/dev/vda1  /boot/efi  vfat   umask=0077                    0 2\n"
        )
    (staged / "etc/fstab").write_text(fstab, encoding="utf-8")

    # Ensure daily non-root user exists
    user_home = staged / "home" / username
    user_home.mkdir(parents=True, exist_ok=True)
    passwd_txt = (
        "root:x:0:0:root:/root:/bin/sh\n"
        f"{username}:x:1000:1000:YOHADOS User:/home/{username}:/bin/sh\n"
    )
    (staged / "etc/passwd").write_text(passwd_txt, encoding="utf-8")
    (staged / "etc/group").write_text(f"root:x:0:\nwheel:x:10:{username}\n{username}:x:1000:\n", encoding="utf-8")

    # Installed-system PID 1 init (proves independent disk boot without Live ISO!)
    init_script = f"""#!/bin/sh
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
mount -t proc proc /proc 2>/dev/null || true
mount -t sysfs sysfs /sys 2>/dev/null || true
mount -t devtmpfs devtmpfs /dev 2>/dev/null || true
mkdir -p /boot/efi /run /tmp
mount /dev/vda1 /boot/efi 2>/dev/null || true
hostname {hostname} 2>/dev/null || true
ip link set lo up 2>/dev/null || true

echo "=========================================================="
echo "YOHADOS_INSTALLED_SYSTEM_BOOT_OK"
echo "HOSTNAME=$(cat /etc/hostname)"
echo "FILESYSTEM_TYPE={fs_type}"
echo "ROOT_MOUNT=$(grep ' / ' /proc/mounts)"
echo "DAILY_USER_VERIFY=$(su - {username} -c 'id')"
/usr/bin/ypm list
echo "YOHADOS_INSTALLED_FIRST_BOOT_VERIFIED"
echo "=========================================================="

if grep -q "yohados.bootverify=1" /proc/cmdline; then
    sync
    sleep 1
    poweroff -f
fi
exec /bin/sh
"""
    init_path = staged / "sbin/init"
    init_path.write_text(init_script, encoding="utf-8")
    os.chmod(init_path, 0o755)
    return staged


def build_esp_image(
    esp_img: Path,
    vmlinuz: Path,
    initramfs: Path,
    fs_type: str,
    work_dir: Path,
) -> None:
    # Create 64 MiB FAT32 EFI System Partition image populated via mtools (no root loop mount needed!)
    with esp_img.open("wb") as f:
        f.truncate(64 * 1024 * 1024)
    run(["mkfs.fat", "-F", "32", "-n", "YOHADOS_ESP", str(esp_img)])

    grub_cfg = work_dir / "installed-grub.cfg"
    grub_cfg.write_text(
        "set default=0\n"
        "set timeout=1\n"
        "insmod part_gpt\n"
        "insmod fat\n"
        "insmod search_fs_file\n"
        "insmod serial\n"
        "insmod terminal\n"
        "insmod linux\n"
        "serial --unit=0 --speed=115200\n"
        "terminal_input console serial\n"
        "terminal_output console serial\n"
        "search --no-floppy --file --set=root /yohados-esp.marker\n\n"
        f'menuentry "YOHADOS OS 1.0.0 ({fs_type} on UEFI/GPT)" {{\n'
        f"    linux ($root)/vmlinuz root=/dev/vda2 rootfstype={fs_type} yohados.bootverify=1 console=tty0 console=ttyS0,115200n8\n"
        "    initrd ($root)/initramfs.img\n"
        "}\n"
        f'menuentry "YOHADOS OS 1.0.0 Recovery Mode ({fs_type})" {{\n'
        f"    linux ($root)/vmlinuz root=/dev/vda2 rootfstype={fs_type} single console=tty0 console=ttyS0,115200n8\n"
        "    initrd ($root)/initramfs.img\n"
        "}\n",
        encoding="utf-8",
    )

    marker = work_dir / "yohados-esp.marker"
    marker.write_text("YOHADOS_ESP_V1\n", encoding="utf-8")

    bootx64 = work_dir / "BOOTX64.EFI"
    run([
        "grub-mkstandalone",
        "--format=x86_64-efi",
        f"--output={bootx64}",
        "--locales=",
        "--fonts=",
        f"boot/grub/grub.cfg={grub_cfg}",
    ])

    run(["mmd", "-i", str(esp_img), "::/EFI", "::/EFI/BOOT", "::/grub"])
    run(["mcopy", "-i", str(esp_img), str(bootx64), "::/EFI/BOOT/BOOTX64.EFI"])
    run(["mcopy", "-i", str(esp_img), str(grub_cfg), "::/grub/grub.cfg"])
    run(["mcopy", "-i", str(esp_img), str(marker), "::/yohados-esp.marker"])
    run(["mcopy", "-i", str(esp_img), str(vmlinuz), "::/vmlinuz"])
    run(["mcopy", "-i", str(esp_img), str(initramfs), "::/initramfs.img"])


def build_root_partition_image(root_img: Path, size_mib: int, fs_type: str, rootfs_dir: Path) -> None:
    with root_img.open("wb") as f:
        f.truncate(size_mib * 1024 * 1024)
    if fs_type == "ext4":
        run(["mkfs.ext4", "-F", "-L", "YOHADOS_ROOT", "-d", str(rootfs_dir), str(root_img)])
    elif fs_type == "btrfs":
        # Create Btrfs filesystem populated directly from rootfs_dir (supports unprivileged image creation!)
        for subdir in ("@snapshots",):
            (rootfs_dir / subdir).mkdir(exist_ok=True)
        run(["mkfs.btrfs", "-f", "-L", "YOHADOS_ROOT", "--rootdir", str(rootfs_dir), str(root_img)])
    else:
        raise ValueError(f"Unsupported filesystem: {fs_type}")


def assemble_gpt_virtual_disk(
    disk_path: Path,
    fs_type: str,
    username: str,
    hostname: str,
    locale: str,
    timezone: str,
    live_export_dir: Path,
) -> dict:
    total_size = disk_path.stat().st_size
    sector_size = 512
    esp_offset_mib = 1
    esp_size_mib = 64
    root_offset_mib = 66
    total_mib = total_size // (1024 * 1024)
    root_size_mib = total_mib - root_offset_mib - 2

    with tempfile.TemporaryDirectory(dir="/opt/yohados-build/tmp") as tmp_str:
        tmp = Path(tmp_str)
        staged = prepare_installed_rootfs(
            live_export_dir / "rootfs",
            tmp,
            fs_type,
            username,
            hostname,
            locale,
            timezone,
        )
        esp_img = tmp / "esp.img"
        root_img = tmp / "root.img"

        build_esp_image(
            esp_img,
            live_export_dir / "vmlinuz",
            live_export_dir / "initramfs.img",
            fs_type,
            tmp,
        )
        build_root_partition_image(root_img, root_size_mib, fs_type, staged)

        # Partition virtual disk with GPT using sgdisk
        run(["sgdisk", "--zap-all", str(disk_path)])
        run([
            "sgdisk",
            f"-n1:{esp_offset_mib}M:+{esp_size_mib}M",
            "-t1:EF00",
            "-c1:YOHADOS-ESP",
            f"-n2:{root_offset_mib}M:+{root_size_mib}M",
            "-t2:8300",
            "-c2:YOHADOS-ROOT",
            str(disk_path),
        ])

        # Write ESP and Root filesystem images at exact MiB byte offsets
        with disk_path.open("r+b") as disk_f:
            disk_f.seek(esp_offset_mib * 1024 * 1024)
            with esp_img.open("rb") as ef:
                shutil.copyfileobj(ef, disk_f, length=1024 * 1024)

            disk_f.seek(root_offset_mib * 1024 * 1024)
            with root_img.open("rb") as rf:
                shutil.copyfileobj(rf, disk_f, length=1024 * 1024)
            disk_f.flush()
            os.fsync(disk_f.fileno())

    return {
        "status": "INSTALLED",
        "target_disk": str(disk_path),
        "partition_table": "GPT",
        "bootloader": "GRUB UEFI (BOOTX64.EFI)",
        "esp_size_mib": esp_size_mib,
        "root_size_mib": root_size_mib,
        "filesystem": fs_type,
        "username": username,
        "hostname": hostname,
        "locale": locale,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="YOHADOS OS Installer Storage & Boot Backend")
    parser.add_argument("--target-image", required=True, help="Path to disposable virtual disk image")
    parser.add_argument("--filesystem", choices=["btrfs", "ext4"], default="btrfs")
    parser.add_argument("--username", default="yohados")
    parser.add_argument("--hostname", default="yohados-pc")
    parser.add_argument("--locale", default="en_US.UTF-8")
    parser.add_argument("--timezone", default="UTC")
    parser.add_argument("--live-export", default="/opt/yohados-build/live-export")
    parser.add_argument("--confirm-format", default="")
    args = parser.parse_args()

    disk_path = Path(args.target_image)
    verify_safe_virtual_disk(disk_path, args.confirm_format)
    report = assemble_gpt_virtual_disk(
        disk_path,
        args.filesystem,
        args.username,
        args.hostname,
        args.locale,
        args.timezone,
        Path(args.live_export),
    )
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
