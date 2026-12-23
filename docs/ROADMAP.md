# YOHADOS OS — Engineering Roadmap (`ROADMAP.md`)

---

## Milestone 1: `1.0.0-dev` Foundation (Current Checkpoint — Verified in Session 1)
- [x] Phase 0 Host & WSL2/KVM Hardware Audit + Dynamic RAM/Disk Resource Guard
- [x] YPM Rust Package Manager (Ed25519 signing, SAT/backtracking resolver, rollback snapshots, 9/9 integration test suites)
- [x] Multi-channel Signed YOHADOS Repository (`stable`, `testing`, `development`, `security-updates`, `optional`)
- [x] Native C++20 / Qt 6 / QML Desktop Shell, Software Center, 13 System Utilities, and 18-Step Graphical Installer (`CTest` + offscreen smoke tests + EN/AR RTL)
- [x] Bootable `x86_64` UEFI Live ISO + Disposable Virtual Disk `ext4` & `Btrfs` Installation + Independent QEMU/KVM OVMF UEFI Boot Verification

## Milestone 2: `1.0.0-alpha` Full From-Tarball LFS/BLFS World Build
- [ ] Execute multi-hour automated LFS `13.1-systemd` Chapter 5–8 + Linux `7.3.10` LTS kernel source compilation inside `/opt/yohados-build/lfs-rootfs`
- [ ] Execute BLFS `13.1-systemd` graphical world build (`Linux-PAM`, `systemd-logind`, `Wayland 1.26`, `Mesa 26.1.7`, `labwc`, `PipeWire 1.6.8`, `WirePlumber`, `NetworkManager 1.54`, `Qt 6.11.2`, `Firefox`) and bundle full GUI Wayland session into the Live SquashFS image
- [ ] Graphical QEMU `virtio-gpu` Wayland live desktop interactive session test & screenshot capture

## Milestone 3: `1.0.0-beta` Encryption, Secure Boot & ARM64 Cross-Build
- [ ] Automated end-to-end `LUKS2` (`cryptsetup`) encrypted root initramfs unlock boot test in QEMU/KVM
- [ ] Custom UEFI Secure Boot key generation, `sbsign` signing of `BOOTX64.EFI` & `vmlinuz`, and verification against `OVMF_CODE.secboot.4m.fd`
- [ ] `aarch64-yohados-linux-gnu` ARM64 image build & `qemu-system-aarch64` (`virt` + `AAVMF` UEFI) boot verification

## Milestone 4: `1.0.0` Stable Public Release (All Section 28 Gates Green)
- [ ] Bare-metal `x86_64` AMD (`AMDGPU`/`RADV`), Intel, Wi-Fi (`WPA2`/`WPA3`), Bluetooth audio, and suspend/resume testing
- [ ] Verified Intel Mac and Apple Silicon M1/M2 (`16K`-page kernel + `m1n1`/`U-Boot`) hardware validation runs
- [ ] Public repository mirror hosting, air-gapped root Ed25519 key ceremony, and public GitHub repository publication
