# YOHADOS OS — Developer & Maintainer Guide (`DEVELOPER_GUIDE.md`)

**Status:** `IMPLEMENTED`

---

## 1. Repository Subsystems & Languages

| Component | Path | Language / Build Tool | Output Artifact |
| :--- | :--- | :--- | :--- |
| **YPM Package Manager** | `package-manager/` | Rust (`Edition 2021`, `cargo`) | `ypm` CLI & library crates (`ypm-core`, `ypm-signatures`, `ypm-resolver`, `ypm-repository`) |
| **Desktop, Software Center, Utilities & Installer** | `desktop/`, `applications/`, `installer/frontend/` | C++20 + Qt 6 (`Core`, `Gui`, `Qml`, `Quick`, `Test`) + CMake / Ninja | `yohados-shell`, `yohados-software-center`, `yohados-utilities`, `yohados-installer`, `yohados-desktop-tests` |
| **Installer Storage Backend** | `installer/backend/` | Python 3 + `sgdisk`, `mkfs.fat`, `mkfs.ext4`, `mkfs.btrfs`, `grub-mkstandalone` | GPT + UEFI ESP + Root filesystem provisioning on disposable virtual disks |
| **LFS/BLFS & Live ISO Pipeline** | `scripts/`, `build/lfs/`, `boot/` | Bash + Python 3 + `mksquashfs` + `cpio` + `zstd` + `xorriso` | `release/YOHADOS-OS-1.0.0-x86_64.iso`, `SHA256SUMS`, `BUILD_MANIFEST.json` |
| **Optional Local AI** | `ai/yohados_ai.py` | Python 3 standard library | `yohados-ai` CLI (offline doc search + `127.0.0.1` local inference client) |

---

## 2. Building & Packaging a New YOHADOS Component

1. Respect `scripts/resource-monitor.sh` (`MAKEFLAGS=-j4` on 7.3 GiB RAM environments).
2. Add package metadata to `repository/manifests/official-packages.json` with exact license attribution and version-constrained dependencies.
3. Build and sign via `./scripts/build-repository.sh` (verify with `ypm verify-pkg --archive ...` and `python3 repository/tools/repo_manager.py health-check`).
4. Add `cargo test`, `QtTest`, or `pytest` coverage and run `./scripts/secret-scan.py` before committing.
