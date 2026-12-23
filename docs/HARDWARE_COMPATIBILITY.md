# YOHADOS OS — Universal Hardware Compatibility Database (`HARDWARE_COMPATIBILITY.md`)

**Policy:** Per **Section 3 (Absolute Truth Policy)** and the **Universal Hardware Compatibility** specification, every platform and device entry carries an honest, evidence-backed test status:
`Fully Tested` | `Partially Tested` | `Experimental` | `Unsupported` | `Not Yet Tested`.

---

## 1. Tested & Verified Virtual / Host Hardware Matrix

| Platform / Device | Vendor & ID / Driver | Architecture | Kernel Tested | Environment | Status | Functional Result & Known Limitations |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **QEMU/KVM Standard PC (`q35`/`pc`) + EDK2 OVMF UEFI** | `edk2-ovmf 202611-1`, `virtio-blk`, `virtio-net`, `virtio-pci` | `x86_64` | `7.3.9-arch1-1` | QEMU `11.1.4` + `/dev/kvm` on Ryzen 5 9600X | **Partially Tested** | Live UEFI ISO boot, GPT+ESP `ext4` & `Btrfs` install, independent UEFI first boot, `ypm` signed package install, and IPv4 VirtIO networking verified. Graphical Wayland DRM output inside guest pending full BLFS GUI image packaging. |
| **AMD Ryzen 5 9600X (Zen 5)** | `AuthenticAMD` Family 26 Model 68 (`AMD-V`, `k10temp`, `amd_pstate`) | `x86_64` | `6.18.58.1-WSL2` / `7.3.9` KVM | WSL2 + Nested KVM Host CPU (`-cpu host`) | **Partially Tested** | Native instruction set, 6C/12T SMP, and hardware `AMD-V` `/dev/kvm` virtualization verified. Bare-metal ACPI sleep/cpufreq `Not Yet Tested`. |
| **Netac NVMe SSD 2TB** | NVMe (`nvme` driver) | `x86_64` | Host / Virtualized I/O | Host SMART `Healthy` | **Not Yet Tested (Bare-Metal)** | Protected by host safety rules; never directly formatted. `CONFIG_BLK_DEV_NVME=y` enabled in YOHADOS kernel configs. |
| **AMD Radeon Integrated Graphics (RDNA2 `0x13C0`)** | `1002:13c0` (`amdgpu` + Mesa `radv`/`radeonsi`) | `x86_64` | Config `7.3.10` | Kernel/Mesa config enabled | **Not Yet Tested** | `CONFIG_DRM_AMDGPU=m` and Mesa Wayland/RADV configured; requires bare-metal boot outside WSL2 to test physical KMS/Vulkan acceleration. |
| **NVIDIA GeForce RTX 5060 Ti (Blackwell)** | `10de:*` (`nouveau` / `NVK` / NVIDIA open kernel modules) | `x86_64` | Host WDDM `621.47` | Exposed via `/dev/dxg` in WSL2 | **Experimental / Not Yet Tested** | Blackwell requires recent Linux firmware + `nouveau`/NVK or official NVIDIA open-gpu-kernel-modules; bare-metal Wayland rendering `Not Yet Tested`. |
| **Realtek PCIe 2.5GbE (`r8169` / `r8125`)** | Realtek 2.5GbE (`CONFIG_R8169=m`) | `x86_64` | Config `7.3.10` | Bridged to WSL2 `eth0` | **Not Yet Tested (Bare-Metal)** | Driver enabled in `x86_64-desktop.config`; bare-metal link negotiation `Not Yet Tested`. |
| **MediaTek Wi-Fi 6E MT7922 (RZ616)** | MediaTek (`CONFIG_MT7921E=m` + `linux-firmware-mediatek`) | `x86_64` | Config `7.3.10` | Disconnected on host | **Not Yet Tested** | Kernel module `mt7921e` enabled; requires `WM_RAM_CODE_MT7922` firmware blob and live AP testing. |

---

## 2. Multi-Platform PC & Apple Mac Compatibility Matrix

| Target Platform | Boot & Installer Path | Kernel Config | Current Status | Engineering Notes & Limitations |
| :--- | :--- | :--- | :--- | :--- |
| **x86_64 UEFI Desktops & Laptops (AMD / Intel)** | Standard UEFI `BOOTX64.EFI` -> GRUB 2.14 -> GPT (`ESP` + `Btrfs`/`ext4`) | `kernel/config/x86_64-desktop.config` | **Partially Tested (QEMU/KVM UEFI)** | Verified in OVMF UEFI KVM; physical OEM UEFI NVRAM, Wi-Fi, audio, and S3/s2idle suspend require bare-metal validation. |
| **Apple Intel Macs (Pre-T2, 2013–2017)** | Apple EFI `EFI/BOOT/BOOTX64.EFI` (blessed HFS+/FAT32 ESP) | `kernel/config/x86_64-desktop.config` (`HID_APPLE`, `SENSORS_APPLESMC`, `DRM_GMUX`) | **Not Yet Tested** | Do NOT assume standard PC Secure Boot works; Broadcom Wi-Fi (`brcmfmac`) requires redistributable firmware extraction from macOS. |
| **Apple Intel Macs (T2 Security Chip, 2018–2020)** | Requires T2 Startup Security Utility ("Allow booting from external media" + No Security) + out-of-tree `apple-bce` / `apple-ibridge` modules | Planned T2 patchset | **Experimental / Not Yet Tested** | Internal NVMe, keyboard, trackpad, and audio on T2 Macs depend on `apple-bce` communication with the T2 co-processor. |
| **Generic ARM64 (`aarch64` UEFI / QEMU `virt` / SBCs)** | UEFI `BOOTAA64.EFI` -> GRUB `arm64-efi` | `kernel/config/arm64-apple-silicon.config` / generic 4K-page profile | **Not Yet Tested** | Architecture isolation (`build/arch/arm64/`) and `aarch64-yohados-linux-gnu` LFS triplet implemented; cross-compilation & `qemu-system-aarch64` boot pending execution. |
| **Apple Silicon Macs — M1 & M2 Series** | `m1n1` stage-1 bootloader -> DeviceTree -> `U-Boot` -> `GRUB arm64-efi` (NEVER standard PC ISO!) | `kernel/config/arm64-apple-silicon.config` (`CONFIG_ARM64_16K_PAGES=y`, `CONFIG_ARCH_APPLE=y`) | **Experimental / Not Yet Tested** | Upstream Linux 7.3 + Asahi stack has mature M1/M2 SoC, NVMe, DCP, Wi-Fi, audio, and AGX Mesa GPU support, **strictly requiring 16 KiB kernel pages** and macOS stub partition setup via Asahi installer flow. Untested on physical M1/M2 hardware for YOHADOS. |
| **Apple Silicon Macs — M3 Series** | `m1n1` + `U-Boot` + `GRUB arm64-efi` (`16K` pages) | `kernel/config/arm64-apple-silicon.config` | **Experimental / Not Yet Tested** | Upstream/Asahi M3 has basic boot, NVMe, Wi-Fi, USB3, and audio, while full 3D AGX GPU acceleration, external display output, and laptop sleep remain limited upstream. |
| **Apple Silicon Macs — M4 Series** | Early bring-up DeviceTree + `m1n1` serial/TTY | Upstream bring-up DT | **Unsupported for Desktop Use (Not Yet Tested)** | Upstream Linux M4 support is currently in early SoC/TTY bring-up without desktop GPU acceleration, audio, or full power management. |
