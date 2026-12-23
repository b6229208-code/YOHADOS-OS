# YOHADOS OS `1.0.0-dev` — Engineering Pre-Release Notes (`RELEASE_NOTES.md`)

**Build Date:** `2026-12-23`  
**Artifact:** `YOHADOS-OS-1.0.0-x86_64.iso` (`68,349,952` bytes)  
**SHA-256:** `d57ec0aed7ec27f084edf095d379c2af9d29c472889e9ee20d64a5b9ddc5f96d`  
**Release Gate Status:** **`YOHADOS OS 1.0 — NOT READY FOR RELEASE`** *(Published strictly as verified `1.0.0-dev` Engineering / Development Build per Section 28 & Section 31)*

---

## 1. What Is Verified & Working in `1.0.0-dev`

1. **Bootable `x86_64` UEFI Live ISO (`YOHADOS-OS-1.0.0-x86_64.iso`):**
   - Verified booting via `edk2-ovmf` UEFI firmware + `GRUB` (`BOOTX64.EFI`) + Linux `7.3.9` kernel + `cpio+zstd` initramfs + read-only `SquashFS` + `tmpfs` `OverlayFS` inside hardware-accelerated `QEMU/KVM` in **< 3 seconds**, without touching host disks.
2. **Independent `UEFI/GPT` Disk Installation (`ext4` AND `Btrfs`):**
   - Verified partitioning disposable virtual disks with GPT (`64 MiB` FAT32 EFI System Partition + Root partition), formatting both **`ext4`** and **`Btrfs`**, installing `BOOTX64.EFI`, creating daily non-root user `yohados` (`uid=1000`), and booting both installed disks independently in `QEMU/KVM UEFI` with zero ISO attached.
3. **YOHADOS Package Manager (`YPM` v1.0.0 in Rust) & 5 Signed Repository Channels:**
   - Complete Ed25519-signed repository ecosystem (`stable`, `testing`, `development`, `security-updates`, `optional`), bit-for-bit reproducible `.ypm` builds, version-constrained dependency/conflict resolution, downgrade/expiry/replay defense, crash-journal `recover`, and snapshot `rollback` — verified both in 9 host Rust integration suites and live inside the booted UEFI guest VM.
4. **Native C++20 / Qt 6 / QML Desktop, Software Center, 13 System Utilities & 18-Step Graphical Installer:**
   - Compiled natively with `GCC 16.2.1` + `Qt 6.12.1` + `CMake 4.5.1` / `Ninja`, passing `CTest` and offscreen QML smoke tests, with persistent user settings, High-Contrast accessibility, honest `/proc` & `/sys` hardware telemetry, and instant **English (LTR) / Arabic (RTL)** layout mirroring.
5. **Defense-in-Depth Baseline & Optional Local AI:**
   - Kernel-validated `nftables` default-deny inbound firewall, sysctl hardening profile, `/etc/shadow` & world-writable permission auditor, pre-publish secret scanner, and localhost-only optional `yohados-ai` assistant with offline documentation search.

---

## 2. Known Limitations & Remaining Release-Blocking Gates for `1.0` Stable

1. **Full From-Tarball LFS/BLFS World Compilation:** `scripts/lfs-bootstrap.sh`, `source-manifest-13.1-systemd.json`, and build recipes are implemented and prerequisite-verified, while the multi-hour 300-package source tarball compilation and full graphical Wayland live ISO bundling remain scheduled for Milestone 2 (`/goal` long-running build).
2. **Physical Bare-Metal Hardware & Apple Mac Testing:** Bare-metal AMD `AMDGPU`/`RADV` physical display acceleration, MediaTek/Intel Wi-Fi (`WPA2`/`WPA3`), Bluetooth audio, ACPI sleep/resume, Intel Mac EFI/T2, and Apple Silicon (`arm64` 16K-page `m1n1`+`U-Boot`) have **not** been tested on physical machines and remain marked `Not Yet Tested` / `Experimental`.
3. **Secure Boot & End-to-End Encrypted Root Boot:** UEFI Secure Boot key signing (`shim`/`sbsign`) and automated `LUKS2` initramfs unlock boot tests remain pending Milestone 3.
4. **Public GitHub Distribution (`v1.0.0-dev` Experimental Pre-Release):** Published openly at https://github.com/b6229208-code/YOHADOS-OS as an explicitly labeled `v1.0.0-dev` pre-release (`--prerelease`). Dedicated public HTTPS YPM package mirrors remain planned prior to `1.0` Stable.
