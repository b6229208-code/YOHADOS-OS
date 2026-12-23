# YOHADOS OS — Master Engineering Reference (`PROJECT_MASTER.md`)

**Project:** YOHADOS OS  
**Project Type:** Independent, Source-Founded Multi-Architecture Desktop Linux Distribution  
**Primary Architecture:** `x86_64` (PC & Intel Mac)  
**Secondary Architecture:** `arm64` / `aarch64` (Generic ARM64 & Apple Silicon M-series track)  
**Upstream Base:** Official **Linux From Scratch `13.1-systemd`** & **Beyond Linux From Scratch `13.1-systemd`**  
**Init & Boot:** `systemd 261.2` + `UEFI` + `GRUB 2.14` (`m1n1` + `U-Boot` -> `GRUB` on Apple Silicon)  
**UI & Display:** Wayland (`wlroots`/`labwc` compositor foundation) + Native **C++20 / Qt 6 / QML** Shell & Utilities  
**Package Manager:** **YPM** (Rust workspace + RFC 8032 Ed25519 signatures + transactional snapshots)  
**License:** `GPL-3.0-or-later` (original YOHADOS components); upstream licenses preserved strictly.

---

## 1. Engineering Organization & Authority Matrix (Section 2)

| Discipline | Primary Repository Scope | Engineering Decision Recorded |
| :--- | :--- | :--- |
| **1–5. Chief Architect, LFS, Kernel, Toolchain, systemd** | `build/lfs/`, `kernel/config/`, `system/`, `scripts/lfs-*.sh` | Locked to LFS/BLFS `13.1-systemd` (`GCC 16.2`, `Glibc 2.44`, `Binutils 2.47`, `systemd 261.2`) and Linux `7.3 LTS` (`7.3.9`/`7.3.10`) with dynamic RAM-guarded `-j4` parallelism. |
| **6–8. Hardware, AMD Graphics, Wayland Compositor** | `kernel/config/`, `drivers/`, `desktop/compositor/` | DRM/KMS + `AMDGPU` + Mesa Wayland EGL + Vulkan `RADV` on x86_64; `labwc`/`wlroots` (MIT) compositor foundation rather than writing a greenfield compositor from scratch. |
| **9, 16, 19, 20. Qt/QML Desktop, Software Center, A11y, L10n** | `desktop/`, `applications/`, `localization/`, `accessibility/` | Native C++20 / Qt 6 / QML executables with real `/proc` & `/sys` inspection, persistent JSON settings, High-Contrast + font scaling (`0.85x–1.75x`), and instant English (`LTR`) / Arabic (`RTL`) `LayoutMirroring`. |
| **10–11. Package Management & Repository Infra** | `package-manager/`, `repository/`, `scripts/build-repository.sh` | Memory-safe Rust `ypm` workspace using deterministic `tar+gzip` `.ypm` archives, Ed25519 signatures, monotonic repository `serial`, expiration timestamps, priority pinning, and pre-transaction file/DB rollback snapshots. |
| **12–13. Networking & Cybersecurity** | `networking/`, `security/`, `scripts/yohados-netdiag.sh` | Single authoritative desktop connection manager (`NetworkManager` + `wpa_supplicant` + `BlueZ`); default-deny inbound `nftables` firewall, `AppArmor` LSM, kernel sysctl hardening, and optional defensive-only `yohados-sec-defensive-kit`. |
| **14–15. Graphical Installer & Live ISO** | `installer/`, `live/`, `boot/`, `scripts/build-iso.sh` | 18-step Qt 6 / QML frontend + Python storage backend creating GPT + FAT32 ESP + `Btrfs`/`ext4` + UEFI `BOOTX64.EFI`, guarded against accidental physical-disk formatting; SquashFS+OverlayFS read-only Live ISO. |
| **17. Optional Local AI** | `ai/yohados_ai.py` | Decoupled `optional`-channel package; offline BM25 doc search + `127.0.0.1`-only inference client + mandatory `--confirm HUMAN_CONFIRMED` gate. |
| **21–25. DevOps, Reproducibility, QA, Release, Docs** | `.github/workflows/ci.yml`, `tests/`, `docs/`, `release/` | Bit-for-bit reproducible `.ypm` archives, `secret-scan.py`, `cargo test`, `ctest`, `shellcheck`, and real `qemu-system-x86_64 -enable-kvm` UEFI OVMF Live & Installed disk boot verification. |
