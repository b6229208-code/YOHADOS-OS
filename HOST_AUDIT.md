# YOHADOS OS — HOST SYSTEM AUDIT (`HOST_AUDIT.md`)

**Audit Timestamp:** `2026-12-22T22:28:00+03:00`  
**Audit Phase:** Phase 0 (Pre-Modification Baseline Inspection)  
**Classification Status:** `IMPLEMENTED AND TESTED`

---

## 1. Executive Summary & Architectural Reality Check

Per **Section 3 (Absolute Truth Policy)** and **Section 4 (Host System Audit)**, the execution environment was inspected prior to any system modifications:

- **Physical Host Operating System:** Microsoft Windows 11 Pro (`10.0.26300`, Build `26300`, `x86_64`), UEFI Firmware with **Secure Boot Enabled** (`UEFISecureBootEnabled = 1`) and Hyper-V / VBS active.
- **Linux Build & KVM Virtualization Environment:** **Arch Linux (`IMAGE_VERSION=2026.12.01`, rolling)** running inside **WSL 2** (`Linux 6.18.58.1-microsoft-standard-WSL2 x86_64`), backed by a native `ext4` virtual block device (`/dev/sdd`, 1007 GiB logical capacity, ~358–385 GiB physical free space on the underlying 2 TB NVMe SSD).
- **Hardware-Assisted Virtualization (`KVM`):** **VERIFIED AVAILABLE** inside WSL2 Arch Linux (`/dev/kvm` character device `10, 232` present with `AMD-V` nested virtualization enabled, alongside `qemu-system-x86_64` `11.1.4` and `edk2-ovmf` `202611-1` UEFI virtual firmware including Secure Boot `OVMF_CODE.secboot.4m.fd`).
- **Critical Memory Observation:** Physical host RAM is `15,528 MB` (~16 GiB), with only `~1,401 MB` free on the Windows host side while WSL2 has `7.3 GiB` total (`6.8 GiB` available) plus `2.0 GiB` swap (`/dev/sdc`). **Unthrottled 12-thread (`-j12`) builds WILL exhaust memory.** Safe dynamic build parallelism (`-j4` default, throttled to `-j2` below 2.5 GiB available RAM) is mandatory and enforced by `scripts/resource_guard.py`.

---

## 2. Host Operating System & Linux Environment Details

| Attribute | Windows Physical Host | Dedicated Linux Build Environment (WSL2) |
| :--- | :--- | :--- |
| **Hostname** | `DESKTOP-ETFTP13` | `DESKTOP-ETFTP13` |
| **OS / Distribution** | Microsoft Windows 11 Pro (`10.0.26300`) | Arch Linux (`rolling`, `2026.12.01`) |
| **Kernel Version** | NT `10.0.26300` | `6.18.58.1-microsoft-standard-WSL2` (`#1 SMP PREEMPT_DYNAMIC`) |
| **Architecture** | `x86_64` (`AMD64`) | `x86_64` |
| **System Locale / TZ** | `ar-sa` (Arabic - Saudi Arabia), `UTC+03:00` | `C.UTF-8` / POSIX |
| **Boot / Firmware** | UEFI (AMI BIOS `3602`, `2025-11-12`), Secure Boot `ON` | WSL2 Hyper-V VM + `edk2-ovmf` (`OVMF_CODE.4m.fd`) for guest VMs |
| **Virtualization** | Hyper-V + AMD-V active | Nested `AMD-V` active; `/dev/kvm` character device verified |
| **Package Manager** | `winget` | `pacman` (`/usr/sbin/pacman`) |
| **Container Systems** | None (`docker`: MISSING, `podman`: MISSING) | `chroot` / `unshare` namespaces available (`docker`/`podman`: MISSING) |

---

## 3. CPU, Memory, Swap, and Storage Audit

### 3.1 Processor
- **Model:** `AMD Ryzen 5 9600X 6-Core Processor` (`AuthenticAMD`, Family 26 / Zen 5, Model 68, Stepping 0)
- **Architecture:** `x86_64`
- **Cores / Threads:** `6` physical cores, `12` logical threads (`2` threads per core, single socket, NUMA node 0: CPUs `0-11`)
- **Base Clock:** `~3900 MHz`
- **Hardware Virtualization:** `AMD-V` enabled in firmware and exposed to Linux guest (`/dev/kvm`).

### 3.2 Memory & Swap
- **Physical Host Total RAM:** `15,528 MB` (`15.16 GiB`)
- **Physical Host Free RAM at Audit:** `1,401 MB` (Host virtual memory committed: `24,496 MB / 32,936 MB`)
- **WSL2 Linux Total RAM:** `7.3 GiB` (`512 MiB` used, `6.6 GiB` free, `6.8 GiB` available)
- **WSL2 Linux Swap:** `2.0 GiB` on `/dev/sdc` (`0 B` used)

### 3.3 Storage, Filesystems, Mounted Partitions & Disk Health
- **Physical Disk:** `Netac NVMe SSD 2TB` (`2,000,398,934,016` bytes)
  - **Media Type:** NVMe SSD
  - **Operational Status:** `OK`
  - **Health Status (Windows Storage Management / SMART):** `Healthy`
- **Windows Host Partition (`C:\`):** `NTFS`, `1,999.15 GB` total, `384.96 GB` (`~358.5 GiB`) physically free.
- **Linux Native Root Partition (`/` on `/dev/sdd`):** `ext4` (`rw,relatime,discard,errors=remount-ro,data=ordered`), `1007 GiB` virtual sparse limit, `30 GiB` used, constrained physically by the `358.5 GiB` free on `C:\`.
- **Additional Linux Mounts:**
  - `/usr/lib/modules/6.18.58.1-microsoft-standard-WSL2` (`overlay`)
  - `/usr/src/linux-headers-6.18.58.1-microsoft-standard-WSL2` (`/dev/sdb`, `ext4`, `ro`, `97 MiB`)
  - `/mnt/wslg` (`tmpfs`, Wayland/X11 WSLg bridge)
  - `/tmp`, `/run`, `/dev/shm` (`tmpfs`, `3.7 GiB` cap each)

> **Filesystem Build Rule:** All POSIX-sensitive LFS/rootfs staging, device nodes, permissions, and compilations MUST use native `ext4` inside WSL2 (`/opt/yohados-build`), never `9p`/`NTFS` (`/mnt/c`), while source code, manifests, docs, and exported build artifacts reside in `/mnt/c/Users/PC/.gemini/antigravity/scratch/YOHADOS-OS`.

---

## 4. Graphics & Display Subsystem

1. **Discrete GPU:** `NVIDIA GeForce RTX 5060 Ti` (`8,151 MiB` VRAM, PCI `0000:01:00.0`, Windows WDDM Driver `32.0.16.2147` / NVIDIA-SMI `621.47`, CUDA `13.5`, idle temp `43°C`, power `23W / 180W`).
2. **Integrated GPU:** `AMD Radeon(TM) Graphics` (Ryzen 5 9600X RDNA2 iGPU `0x13C0`, `512 MiB` UMA, Driver `32.0.21042.62`).
3. **Linux GPU Devices:** `/dev/dxg` (DirectX WDDM paravirtualized compute/graphics), `/dev/dri/card0`, `/dev/dri/renderD128`, `Mesa 26.3.1-3` installed.
4. **Limitation Disclosure:** Direct bare-metal `amdgpu` DRM/KMS mode-setting and `RADV` Vulkan physical display output cannot be executed directly against physical PCIe hardware from inside WSL2; inside QEMU/KVM guests we test `virtio-gpu` / `bochs-drm` + Mesa KMS/EGL/Wayland, while `AMDGPU` + `RADV` kernel/Mesa configs are implemented and marked `NOT TESTED` on bare-metal Radeon hardware until booted natively on physical silicon.

---

## 5. Networking, Connectivity & DNS Audit

- **Physical NICs:**
  1. `Realtek PCIe 2.5GbE Family Controller` (Ethernet — **Connected**, DHCP active `100.40.0.22`, IPv6 link-local `fe80::5550:bd66:5e39:bd5`)
  2. `MediaTek Wi-Fi 6E MT7922 (RZ616) 160MHz Wireless LAN Card` (**Media disconnected** on host)
  3. `Bluetooth Device (Personal Area Network)` (**Media disconnected** on host)
- **Linux Virtual NIC (`eth0`):** `UP`, IPv4 `192.168.31.147/20`, default gateway `192.168.16.1`, IPv6 `fe80::215:5dff:febe:5fc0/64`.
- **DNS Resolution:** Nameserver `10.255.255.254`; verified `getent hosts www.linuxfromscratch.org` -> `208.118.68.85` (`rivendell.linuxfromscratch.org`).
- **HTTPS Upstream Reachability:** Verified `HTTP/2 200` against `https://www.linuxfromscratch.org/lfs/view/13.1-systemd/`.

---

## 6. Safety Invariants Enforced

1. **Zero Host Disk Modification:** `/dev/sda`, `/dev/sdb`, `/dev/sdc`, `/dev/sdd`, and Windows `PhysicalDrive0` (`Netac NVMe SSD 2TB`) are strictly off-limits to partitioning/formatting tools.
2. **Disposable Virtual Disks Only:** All installer, partitioning, LUKS2, ext4/Btrfs, and GRUB tests operate exclusively on file-backed raw/qcow2 virtual disk images created via `qemu-img` and tested inside unprivileged or isolated QEMU/KVM virtual machines.
3. **Host Bootloader Protection:** Host Windows EFI System Partition and BCD/NVRAM are never mounted or touched.
