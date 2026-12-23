# YOHADOS OS — Phased Build & Execution Plan (`BUILD_PLAN.md`)

**Status:** `IMPLEMENTED`  
**Resource Policy:** Dynamically governed by `scripts/resource_guard.py` (`MAKEFLAGS=-j4` on 7.3 GiB WSL2 RAM / Ryzen 5 9600X)

---

## 1. End-to-End Build Pipeline Stages

1. **Stage 0 — Host Audit & Resource Guard (`scripts/resource_guard.py`, `scripts/lfs-version-check.sh`)**
   - Verifies >= 25 GiB free disk space, >= 900 MiB available RAM, and all 21 LFS `13.1-systemd` host compiler/tool version floors.
2. **Stage 1 — LFS `13.1-systemd` Cross-Toolchain & FHS Bootstrap (`scripts/lfs-bootstrap.sh`, `build/lfs/source-manifest-13.1-systemd.json`)**
   - Establishes merged-`/usr` Filesystem Hierarchy Standard (`bin -> usr/bin`, `lib -> usr/lib`, `sbin -> usr/sbin`) and unprivileged `yohadosbuilder` build account (`LFS_TGT=x86_64-yohados-linux-gnu` or `aarch64-yohados-linux-gnu`).
   - Full source tarball compilation sequence: Binutils Pass 1 -> GCC 16.2.0 Pass 1 -> Linux 7.1.8 API Headers -> Glibc 2.44 -> Libstdc++ -> Chapter 6 temporary tools -> Chroot Chapter 8 final system + systemd 261.2 + Linux 7.3 LTS.
3. **Stage 2 — BLFS `13.1-systemd` System & Graphics Stack**
   - Linux-PAM -> systemd rebuild (`systemd-logind`) -> AppArmor + nftables -> Btrfs-progs + Cryptsetup -> Wayland 1.26.0 -> Mesa 26.x (Wayland EGL, Gallium3D, RADV) -> PipeWire 1.6.8 + WirePlumber -> NetworkManager 1.54.0 + BlueZ -> Qt 6 (`qtbase`, `qtdeclarative`, `qtwayland`, `qtsvg`).
4. **Stage 3 — YOHADOS First-Party Rust & C++20/Qt6 Compilation**
   - `cargo build --release --manifest-path package-manager/Cargo.toml` -> `/usr/bin/ypm`
   - `cmake -S desktop -B /opt/yohados-build/desktop-build -G Ninja && cmake --build ...` -> `yohados-shell`, `yohados-software-center`, `yohados-utilities`, `yohados-installer`.
5. **Stage 4 — Signed Multi-Channel Repository Assembly (`scripts/build-repository.sh`)**
   - Packages `.ypm` archives and generates Ed25519-signed `repodata.json` + `repodata.json.sig` across `stable`, `testing`, `development`, `security-updates`, and `optional`.
6. **Stage 5 — Bootable UEFI Live ISO Assembly (`scripts/build-iso.sh`)**
   - Assembles SquashFS live rootfs, `cpio+zstd` initramfs supporting both Live OverlayFS and installed `ext4`/`Btrfs` root partitions, standalone UEFI GRUB `BOOTX64.EFI`, hybrid GPT/El-Torito ISO (`release/YOHADOS-OS-1.0.0-x86_64.iso`), `SHA256SUMS`, and `BUILD_MANIFEST.json`.
7. **Stage 6 — Automated Verification Gate (`pytest tests/ -v`)**
   - Executes unit tests, cryptographic repository tests, `nft -c` firewall validation, rootfs permission audit, and hardware-accelerated QEMU/KVM OVMF UEFI Live boot + disposable virtual-disk `ext4` & `Btrfs` installations and independent boots.
