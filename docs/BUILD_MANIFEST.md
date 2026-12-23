# YOHADOS OS — Verified Build & Artifact Manifest (`BUILD_MANIFEST.md`)

**Generated At:** `2026-12-22T19:55:17Z`  
**Machine-Readable Manifest:** [`../release/BUILD_MANIFEST.json`](../release/BUILD_MANIFEST.json)  
**Checksums File:** [`../release/SHA256SUMS`](../release/SHA256SUMS)  
**Status:** `IMPLEMENTED AND TESTED`

---

## 1. Bootable Live ISO Artifact (`x86_64` UEFI)

| Property | Verified Value |
| :--- | :--- |
| **Artifact Path** | `release/YOHADOS-OS-1.0.0-x86_64.iso` |
| **Architecture** | `x86_64` |
| **Bootloader** | UEFI `EFI/BOOT/BOOTX64.EFI` (`GRUB 2.14` standalone `x86_64-efi` + GPT/El-Torito hybrid) |
| **Packaged Kernel** | `7.3.9-arch1-1` (`x86_64`, SquashFS + OverlayFS + Btrfs + ext4 + VirtIO + NVMe) |
| **LFS / BLFS Foundation Spec** | `13.1-systemd` |
| **Exact Byte Size** | `68,349,952` bytes (`~65.18 MiB`) |
| **SHA-256 Checksum** | `d57ec0aed7ec27f084edf095d379c2af9d29c472889e9ee20d64a5b9ddc5f96d` |
| **Ed25519 Signing Key ID** | `ypm-ed25519-7e6e23faa7642a0b` (`repository/signing/ypm-ed25519-7e6e23faa7642a0b.pub`) |

---

## 2. Official Signed `.ypm` Package Artifacts (5 Channels)

| Package | Version | Channel | Verified SHA-256 |
| :--- | :--- | :--- | :--- |
| `yohados-base` | `1.0.0-1` | `stable` | `339f012e626290e8bfe49ebeb156b83db482bd896f129722659f60239fff3269` |
| `ypm` | `1.0.0-1` | `stable` | `d200fa06b322d4c3e2f2cfbe72fafd0fbee7d302e999c9e6a323b77a4eccf326` |
| `yohados-desktop-shell` | `1.0.0-1` | `stable` | `82026177ef0753913745c0b683a639b833164cae44c5f51063b015f397bd07ef` |
| `yohados-software-center` | `1.0.0-1` | `stable` | `6ceaee15f66d820feab79b9436812e41f7f5ac7843cc3d980f6b668c84bce403` |
| `yohados-system-utilities` | `1.0.0-1` | `stable` | `18bee359fb6ec9a2c55b77ce909c9ff9f89c9ae3ce87df95cb1cd2aa72fbd243` |
| `yohados-installer` | `1.0.0-1` | `stable` | `669f3f7a05ee553d02ced3fb198bed645fb0cb787dd816eb84be9ada6b12eb06` |
| `yohados-dev-meta` | `1.0.0-1` | `stable` | `c0348051379953d2557f0877cc52d5c88247b5c5f582528ee8dddfa154fa540c` |
| `yohados-security-baseline` | `1.0.1-1` | `security-updates` | `97ec2287ce8259043e6462e9db4929d307287d4e3ce54c5e22dc9e15e19ccd51` |
| `yohados-multimedia-profile` | `1.0.0-1` | `testing` | `089e0f140765a7435aa45466c451f4c99b85f2153eacdd2a1720bc8bc01e9974` |
| `yohados-compositor-next` | `1.1.0-1` | `development` | `bd05b54de71aa76cd68604c39683b0ddd27804b51d824627abe23b353015d052` |
| `yohados-ai` | `1.0.0-1` | `optional` | `3424e196e92777d76896c9bc5e38831dbedaa159f735865e9c9dca43a2b0df7d` |
| `yohados-sec-defensive-kit` | `1.0.0-1` | `optional` | `6dd9643d061fe1dc749e330f48093c441fed6d71e7f51ab337103acac9234085` |

---

## 3. Build Host Toolchain Record

- **Linux Environment:** Arch Linux (`2026.12.01`, WSL2 `6.18.58.1-microsoft-standard-WSL2`, `AMD Ryzen 5 9600X`)
- **C/C++ Compiler:** `GCC 16.2.1 20260810`
- **Rust Toolchain:** `rustc 1.100.1` / `cargo 1.100.1`
- **Qt / QML Framework:** `Qt 6.12.1` (`qt6-base`, `qt6-declarative`, `qt6-svg`, `qt6-tools`)
- **CMake / Ninja:** `CMake 4.5.1` / `Ninja 1.13.2`
- **ISO / Virtualization:** `xorriso 1.5.8.pl02`, `mksquashfs 4.7.5`, `QEMU 11.1.4` (`/dev/kvm`), `edk2-ovmf 202611-1`
