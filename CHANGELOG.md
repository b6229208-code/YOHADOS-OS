# Changelog

All notable engineering changes to **YOHADOS OS** are documented in this file.

## [1.0.0-dev] — 2026-12-22

### Added
- **Phase 0 Host Audit & Resource Guard:** `HOST_AUDIT.md`, `HARDWARE_AUDIT.json`, `BUILD_ENVIRONMENT_REPORT.md`, `RESOURCE_LIMITS.md`, and `scripts/resource_guard.py` enforcing RAM-safe `-j4` parallelism.
- **LFS / BLFS `13.1-systemd` Build Foundation:** `build/lfs/source-manifest-13.1-systemd.json`, `scripts/lfs-version-check.sh`, `scripts/lfs-bootstrap.sh`, and multi-architecture Linux kernel configurations (`x86_64-desktop`, `x86_64-vm`, `x86_64-debug`, `arm64-apple-silicon`).
- **YOHADOS Package Manager (`YPM`):** Complete Rust workspace (`ypm-core`, `ypm-signatures`, `ypm-resolver`, `ypm-repository`, `ypm-cli`) with Ed25519 signing, version-constraint dependency/conflict resolution, downgrade/replay/expiry rejection, transaction journal recovery, rollback snapshots, and bit-for-bit reproducible `.ypm` archives.
- **Official Multi-Channel Signed Repository:** 5 signed channels (`stable`, `testing`, `development`, `security-updates`, `optional`) and `repository/tools/repo_manager.py`.
- **YOHADOS Desktop, Software Center, Utilities & Installer:** Native C++20 / Qt 6 / QML suite (`yohados-shell`, `yohados-software-center`, `yohados-utilities`, `yohados-installer`) with real `/proc` & `/sys` telemetry, persistent settings, High-Contrast accessibility, and English (`LTR`) + Arabic (`RTL`) localization.
- **Live ISO & Virtual Disk Installer Backend:** `scripts/build-iso.sh` producing bootable UEFI `YOHADOS-OS-1.0.0-x86_64.iso` and `installer/backend/yohados_install_backend.py` provisioning GPT + FAT32 ESP + `ext4` / `Btrfs` disposable virtual disks.
- **Security, Networking & Optional Local AI:** `security/nftables.conf`, `security/99-yohados-hardening.conf`, `security/yohados_security_audit.py`, `scripts/secret-scan.py`, `scripts/yohados-netdiag.sh`, and `ai/yohados_ai.py`.
- **Automated QA Matrix:** `cargo test`, `CTest`, `ShellCheck`, and `pytest` with hardware-accelerated QEMU/KVM OVMF UEFI Live and Installed (`ext4` & `Btrfs`) boot tests.
