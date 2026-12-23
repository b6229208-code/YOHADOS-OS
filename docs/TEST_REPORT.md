# YOHADOS OS — Evidence-Based QA, Boot & Performance Test Report (`TEST_REPORT.md`)

**Execution Timestamp:** `2026-12-23T14:32:21Z` (`2026-12-23T17:32:21+03:00`)  
**Tested Artifact:** `release/YOHADOS-OS-1.0.0-x86_64.iso` (`68,349,952` bytes, SHA-256 `d57ec0aed7ec27f084edf095d379c2af9d29c472889e9ee20d64a5b9ddc5f96d`)  
**Test Environment:** Arch Linux WSL2 (`6.18.58.1-microsoft-standard-WSL2`) on `AMD Ryzen 5 9600X` (6C/12T) with hardware `/dev/kvm`, `QEMU 11.1.4`, `edk2-ovmf 202611-1` (`OVMF_CODE.4m.fd`), `rustc 1.100.1`, `GCC 16.2.1`, `Qt 6.12.1`, `pytest 9.2.0`

---

## 1. Master Test Suite Results Summary

| Test Suite | Runner | Executed | Passed | Failed | Duration | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **YPM Rust Package Manager & Ed25519 Crypto** | `cargo test` (`ypm_integration.rs`) | `9` suites (14 scenarios) | **`9`** | `0` | `0.06s` | `IMPLEMENTED AND TESTED` |
| **Qt 6 / QML Desktop, Utilities & Installer** | `CTest` (`YohadosDesktopAndInstallerSuite`) + 4 QML `--smoke-test` binaries | `5` tests + `4` GUI binaries | **`9`** | `0` | `0.06s` + smoke | `IMPLEMENTED AND TESTED` |
| **Shell Script Static Analysis** | `ShellCheck` (`scripts/*.sh`, `build/recipes/*.sh`, `yohados-session`) | `10` scripts | **`10`** | `0` | `0.3s` | `IMPLEMENTED AND TESTED` |
| **System, Security, Repo & QEMU/KVM UEFI Boot Matrix** | `pytest tests/ -v` | `13` tests | **`13`** | `0` | `38.70s` | `IMPLEMENTED AND TESTED` |

---

## 2. Detailed Verification Evidence

### 2.1 QEMU/KVM + EDK2 OVMF UEFI Boot & Virtual-Disk Installation Evidence

1. **Live ISO UEFI Cold Boot (`artifacts/qemu-live-uefi-boot.log` — `PASSED`):**
   - Firmware & Bootloader: `OVMF_CODE.4m.fd` -> `EFI/BOOT/BOOTX64.EFI` (`GRUB 2.16-1`) -> Linux `7.3.9-arch1-1` + `initramfs.img` (`cpio+zstd`).
   - Root Mount Verified: `overlay / overlay rw,relatime,lowerdir=/mnt/ro,upperdir=/mnt/rw/upper,workdir=/mnt/rw/work` (Read-only `SquashFS` live media, zero host disk modification).
   - In-Guest Package Verification: `ypm sync` verified Ed25519 key `ypm-ed25519-7e6e23faa7642a0b` and `ypm install yohados-security-baseline` committed `tx-1798036311-0002` inside the live VM.
   - Least-Privilege User Verified: `uid=1000(yohados) gid=1000(yohados) groups=10(wheel),1000(yohados)`.
   - Guest Network Stack Verified: `eth0` (`virtio-net-pci`) `10.0.2.15/24`, default route `10.0.2.2`.
2. **Disposable Virtual Disk `UEFI/GPT` + `ext4` Installation & Independent First Boot (`artifacts/qemu-installed-ext4-uefi-boot.log` — `PASSED`):**
   - Provisioned `512 MiB` raw GPT disk (`Partition 1`: `64 MiB` FAT32 ESP `EF00` with `BOOTX64.EFI`; `Partition 2`: `ext4` root `8300`).
   - Booted in `qemu-system-x86_64 -enable-kvm` with **zero ISO/CD-ROM attached**.
   - Verified `HOSTNAME=yohados-ext4`, `ROOT_MOUNT=/dev/vda2 / ext4 rw,relatime 0 0`, `uid=1000(yohados)`, and intact `ypm` database.
3. **Disposable Virtual Disk `UEFI/GPT` + `Btrfs` Installation & Independent First Boot (`artifacts/qemu-installed-btrfs-uefi-boot.log` — `PASSED`):**
   - Provisioned `640 MiB` raw GPT disk (`Partition 1`: `64 MiB` FAT32 ESP `EF00`; `Partition 2`: `Btrfs` root `8300` with `@snapshots` directory).
   - Booted in `qemu-system-x86_64 -enable-kvm` with **zero ISO/CD-ROM attached**.
   - Verified `HOSTNAME=yohados-btrfs`, `ROOT_MOUNT=/dev/vda2 / btrfs rw,relatime,discard=async,space_cache=v2,subvolid=5,subvol=/ 0 0`, `uid=1000(yohados)`, and clean shutdown.

---

## 3. Measured Performance Benchmarks (Section 24)

All measurements recorded on identical hardware (`AMD Ryzen 5 9600X`, `2` KVM vCPUs, `1024 MiB` VM RAM, NVMe SSD backing):

| Metric | Measured Value | Evidence Source |
| :--- | :--- | :--- |
| **Live UEFI ISO Total Boot + Self-Test + Shutdown (OVMF + GRUB 1s + Kernel + YPM Install)** | **`8.51 s`** wall-clock (`1.83 s` kernel-to-poweroff) | `artifacts/qemu-live-uefi-boot.log` |
| **Installed `ext4` UEFI/GPT Cold Boot + Verification + Shutdown** | **`6.69 s`** wall-clock (`2.82 s` kernel-to-poweroff) | `artifacts/qemu-installed-ext4-uefi-boot.log` |
| **Installed `Btrfs` UEFI/GPT Cold Boot + Verification + Shutdown** | **`7.05 s`** wall-clock (`2.97 s` kernel-to-poweroff) | `artifacts/qemu-installed-btrfs-uefi-boot.log` |
| **YPM 4-Package Dependency Resolution + Ed25519 Verification + Extraction (`yohados-software-center` tree)** | **`< 0.25 s`** | `test_end_to_end_ypm_lifecycle_and_software_center_gui` |
| **Qt 6 / QML Application Cold Launch (`--smoke-test` offscreen instantiation)** | **`~0.18 s`** | `yohados-shell`, `yohados-software-center`, `yohados-utilities`, `yohados-installer` |
| **Live ISO Artifact Footprint (`zstd` SquashFS + `zstd` initramfs + Kernel `7.3.9` + Signed Repo)** | **`65.18 MiB`** (`68,349,952` bytes) | `release/BUILD_MANIFEST.json` |

---

## 4. Untested Areas (Classified Strictly as `NOT TESTED` per Section 3 & Section 23)

- Bare-metal physical GPU acceleration (`AMDGPU`/`RADV`, Intel `Xe`, NVIDIA `RTX 5060 Ti` native DRM/KMS), monitor DisplayPort/HDMI hotplugging, and ACPI S3/`s2idle` suspend/resume.
- Physical Wi-Fi (`mt7921e` WPA2/WPA3 RF association) and physical Bluetooth A2DP hardware pairing.
- Interactive full graphical Wayland live desktop boot inside QEMU `virtio-gpu` with bundled BLFS `Qt 6.11.2` + `Mesa 26.1.7` + `Firefox` libraries inside the SquashFS (scheduled for Milestone 2 full LFS/BLFS world build).
- Multi-hour stress/soak desktop session testing, `LUKS2` initramfs interactive unlock boot, UEFI Secure Boot `OVMF_CODE.secboot.4m.fd` signed shim verification, Apple Intel Mac physical boot, and Apple Silicon (`arm64` 16K-page) physical boot.
