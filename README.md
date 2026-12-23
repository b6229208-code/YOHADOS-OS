# YOHADOS OS

**An Independent, Source-Founded, Multi-Architecture Desktop Linux Distribution**  
*Built on Linux From Scratch (`13.1-systemd`) + Beyond Linux From Scratch (`13.1-systemd`), powered by Wayland, Qt 6 / QML, systemd, and the Rust-based YOHADOS Package Manager (`YPM`).*

---

## Project Release Status Notice (Absolute Truth Policy)

> [!IMPORTANT]
> **Current Release Gate Verdict:** `YOHADOS OS 1.0 — NOT READY FOR RELEASE` (Active Engineering / Development Build `1.0.0-dev`)
>
> Per the **YOHADOS OS Absolute Truth Policy (Section 3 & Section 28)**, YOHADOS OS 1.0 Stable is not declared released until every mandatory bare-metal, multi-architecture, and full-world LFS/BLFS acceptance gate passes on verified hardware. See [`PROJECT_STATUS.md`](PROJECT_STATUS.md) and [`docs/TEST_REPORT.md`](docs/TEST_REPORT.md) for exact component-by-component `IMPLEMENTED AND TESTED` vs `PARTIALLY IMPLEMENTED` vs `NOT TESTED` evidence.

---

## Key Architecture Highlights

- **Foundation:** Linux From Scratch `13.1-systemd` & BLFS `13.1-systemd` (`systemd 261.2`, `GCC 16.2`, `Glibc 2.44`, `Linux 7.3 LTS / 7.1.8`).
- **Architectures:** `x86_64` (UEFI PCs & Intel Macs) and `arm64` (`aarch64` generic & Apple Silicon M-series build track).
- **Desktop Environment:** YOHADOS Desktop — Wayland compositor integration (`wlroots` / `labwc` / `weston`) with native **Qt 6 / QML** Shell, Taskbar/Panel, Application Launcher, Quick Settings, Notifications, Lock Screen, and full **English + Arabic (RTL)** localization.
- **Package Management (`YPM`):** Memory-safe Rust package manager with Ed25519 repository metadata signing, SAT/backtracking version-constraint dependency & conflict resolution, downgrade/expiration protection, transaction journaling, dry-run, offline install, and rollback snapshots.
- **Graphical Installer & Live OS:** 18-step Qt 6 / QML installer + CLI backend supporting UEFI/GPT, `Btrfs` (with `@`, `@home`, `@snapshots` subvolumes) and `ext4`, optional `LUKS2` encryption, and `GRUB 2.14`, tested solely against disposable virtual disks with physical-disk safety guards.
- **Defense-in-Depth Security:** Default-deny inbound `nftables` firewall, `AppArmor` + `systemd` service sandboxing, kernel hardening sysctls, signed packages, and zero telemetry.
- **Optional Local AI:** Strictly offline/localhost system assistant & documentation search with explicit human authorization gates and zero cloud callbacks.

---

## Repository Layout

- [`HOST_AUDIT.md`](HOST_AUDIT.md), [`HARDWARE_AUDIT.json`](HARDWARE_AUDIT.json), [`BUILD_ENVIRONMENT_REPORT.md`](BUILD_ENVIRONMENT_REPORT.md), [`RESOURCE_LIMITS.md`](RESOURCE_LIMITS.md) — Phase 0 audited build host baseline
- [`PROJECT_STATUS.md`](PROJECT_STATUS.md) — Live engineering & acceptance-gate status ledger
- [`package-manager/`](package-manager/) — **YPM** Rust workspace (CLI, core, resolver, repository, Ed25519 signatures, integration tests)
- [`repository/`](repository/) — Multi-channel (`stable`, `testing`, `development`, `security-updates`, `optional`) repository generator & signing tools
- [`desktop/`](desktop/) — Native C++20 / Qt 6 / QML YOHADOS Desktop Environment components
- [`applications/`](applications/) — YOHADOS Software Center, 13 System Utilities, and curated upstream package manifests
- [`installer/`](installer/) — 18-step YOHADOS Graphical Installer frontend & storage/partitioning backend
- [`build/`](build/) & [`kernel/`](kernel/) — LFS `13.1-systemd` / BLFS recipes, checksums, and `x86_64` / `arm64` kernel configurations
- [`live/`](live/) & [`boot/`](boot/) — UEFI GRUB, `cpio+zstd` initramfs, and SquashFS Live ISO builder
- [`networking/`](networking/) & [`security/`](security/) — NetworkManager profiles, `nftables`, `sysctl`, `AppArmor`, and `polkit` policies
- [`ai/`](ai/) — Optional local AI inference & offline documentation assistant
- [`localization/`](localization/) & [`accessibility/`](accessibility/) — English (`en_US`) & Arabic (`ar_SA` RTL) translations and accessibility profiles
- [`tests/`](tests/) — Automated `pytest`, `cargo test`, `ctest`, `shellcheck`, and QEMU/KVM OVMF UEFI boot & install test suite
- [`docs/`](docs/) — Complete 20-document technical, security, installation, recovery, and maintenance suite

---

## Quick Verification Commands (Linux / WSL2 Build Host)

```bash
# 1. Check safe build parallelism against live RAM & disk
./scripts/resource-monitor.sh

# 2. Build and run YPM (Rust Package Manager) unit & integration tests
cargo test --manifest-path package-manager/Cargo.toml

# 3. Build native Qt 6 / QML YOHADOS Desktop, Software Center, Utilities & Installer
cmake -S desktop -B /opt/yohados-build/desktop-build -G Ninja && cmake --build /opt/yohados-build/desktop-build

# 4. Build signed YOHADOS repository & Bootable x86_64 UEFI Live ISO
./scripts/build-repository.sh
./scripts/build-iso.sh

# 5. Run full automated QA suite (including QEMU/KVM UEFI boot & disposable virtual-disk install)
pytest tests/ -v
```

---

## License

Original YOHADOS OS code and tooling are licensed under **GPL-3.0-or-later** ([`LICENSE`](LICENSE)). Third-party upstream components retain their original open-source licenses and copyrights.
