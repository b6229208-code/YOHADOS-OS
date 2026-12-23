# YOHADOS OS — System Architecture Specification (`SYSTEM_ARCHITECTURE.md`)

**Document Status:** `IMPLEMENTED`  
**Target Release:** `YOHADOS OS 1.0` (`x86_64` primary, `arm64` / Apple Silicon secondary architecture track)  
**Foundation:** Official **LFS `13.1-systemd`** + **BLFS `13.1-systemd`**

---

## 1. Architectural Overview

YOHADOS OS is an independent, source-founded desktop Linux distribution engineered from **Linux From Scratch (`13.1-systemd`)** and **Beyond Linux From Scratch (`13.1-systemd`)** with original system tooling:

```mermaid
flowchart TD
    HW["Hardware Layer: x86_64 UEFI PC / Intel Mac | ARM64 Generic / Apple Silicon"]
    BOOT["Boot Layer: UEFI ESP + GRUB 2.14 (m1n1 + U-Boot -> GRUB on Apple Silicon)"]
    KERN["Linux Kernel (7.3.10 LTS / 7.1.8 LFS): DRM/KMS, AMDGPU, VirtIO, NVMe, Btrfs, ext4, nftables"]
    INIT["Init & Core Userland: initramfs (cpio+zstd) -> systemd 261.2 + udev + logind + PAM"]
    STACK["Core Subsystems: Mesa 26.x (EGL/Vulkan/RADV) | PipeWire + WirePlumber | NetworkManager + BlueZ"]
    PKG["Package & Trust Layer: YPM (Rust + Ed25519 Signed Repos + SAT/Backtracking Resolver + Btrfs/Tx Rollback)"]
    DE["YOHADOS Desktop (Wayland Compositor Foundation + Qt 6 / QML Shell, Panel, Launcher, Settings, Lock Screen)"]
    APPS["First-Party Suite: Software Center | Graphical Installer | System Utilities | Optional Local AI"]

    HW --> BOOT --> KERN --> INIT --> STACK
    INIT --> PKG
    STACK --> DE --> APPS
    PKG --> APPS
```

---

## 2. Multi-Architecture Build Isolation (`x86_64` & `arm64`)

Per the **Universal Hardware Compatibility** mandate, architecture-specific concerns are strictly isolated under `build/arch/<arch>/`, `kernel/config/<arch>-*.config`, `boot/`, and `installer/`:

| Subsystem | `x86_64` (PC & Intel Mac) | `arm64` (`aarch64` Generic & Apple Silicon) |
| :--- | :--- | :--- |
| **Target Triplet** | `x86_64-yohados-linux-gnu` | `aarch64-yohados-linux-gnu` |
| **Bootloader** | UEFI `BOOTX64.EFI` (`grub-efi-amd64`) | Generic UEFI `BOOTAA64.EFI` (`grub-efi-arm64`); Apple Silicon: `m1n1` stage-1 + DeviceTree + `U-Boot` -> `GRUB` |
| **Page Size** | `4 KiB` | `4 KiB` (Generic ARM64) / `16 KiB` (`CONFIG_ARM64_16K_PAGES=y` required for Apple M1/M2/M3/M4 IOMMU/DART & AGX GPU) |
| **Graphics Stack** | `amdgpu` + `RADV`, `i915`/`xe` + `ANV`, `nouveau`/`NVK`, `virtio-gpu` | `virtio-gpu`, `panfrost`/`panthor`, Apple AGX (`drm-asahi` / Mesa Asahi Gallium & Honeykrisp on M1/M2) |
| **Platform Quirks** | Intel Mac T2 (`apple-bce`, `apple-ibridge`, Broadcom/BRCM firmware notice) | Apple Silicon DCP, SMC, `macsmc-power`, `snd-soc-macaudio` |

---

## 3. Core Engineering Decisions & Rationale

1. **Compositor Strategy (Section 9):**
   - *Decision:* Build YOHADOS Desktop atop a battle-tested `wlroots`-compatible Wayland compositor core (`labwc` / `weston` / `wlroots` C ABI supporting `wlr-layer-shell-unstable-v1`, `xdg-shell`, `wlr-output-management`, `ext-session-lock-v1`, `screencopy`) while authoring all user-facing shell surfaces (`yohados-shell`, panel, launcher, quick settings, notifications, lock screen, settings, installer, software center, utilities) in **C++20 + Qt 6 / QML**.
   - *Licensing & Maintenance:* `wlroots` and `Wayland` are **MIT-licensed**, `Qt 6` is **LGPL-3.0 / GPL-3.0**, and YOHADOS components are **GPL-3.0-or-later** — 100% license-compatible with zero proprietary encumbrance.
2. **Package Manager Strategy (Section 11 — `YPM`):**
   - *Decision:* Implemented in **Rust** for memory safety when parsing untrusted network metadata, archives, and cryptographic signatures as a privileged/semi-privileged system tool.
   - *Package Format (`.ypm`):* Zstandard-compressed POSIX tar archive containing deterministic `METADATA.json` (name, version, arch, channel, dependencies with version constraints, conflicts, provides, SHA-256 payload digest, installed size), `FILES.sha256` per-file manifest, and `payload/` filesystem tree. Zero arbitrary root `postinst` shell scripts; declarative system hooks (`systemd-tmpfiles`, `udevadm`, `ldconfig`, desktop-database) run via bounded privileged operations.
   - *Cryptographic Trust:* Ed25519 detached signatures on repository `repodata.json` (`repodata.json.sig`) with monotonic `serial` + `expires_at` timestamps to defeat replay, freeze, and downgrade attacks.
3. **Networking Stack (Section 8):**
   - *Decision:* Single authoritative desktop connection manager: **NetworkManager (`1.54.0`)** + `wpa_supplicant` / `iwd` + `BlueZ` for Bluetooth, with `systemd-networkd` explicitly disabled on desktop profiles to prevent race conditions (as documented in BLFS `13.1-systemd`).
4. **Audio Stack (Section 7 & 9):**
   - *Decision:* **ALSA** kernel drivers + **PipeWire (`1.6.8`)** + **WirePlumber** session manager (`pipewire-pulse` & `pipewire-alsa` compatibility shims enabled).
5. **Security & Defense-in-Depth (Section 15):**
   - *Decision:* Combine **nftables** default-deny inbound firewall, **AppArmor** LSM (`lsm=landlock,lockdown,yama,integrity,apparmor,bpf` — selected over SELinux for lower maintenance friction on an independent LFS distribution while remaining compatible with systemd sandboxing), **systemd unit sandboxing** (`ProtectSystem=strict`, `PrivateTmp=yes`, `NoNewPrivileges=yes`), **polkit** / `sudo` controlled privilege escalation, optional **LUKS2 (`argon2id`)** full-disk encryption, and kernel sysctl hardening (`kptr_restrict=2`, `dmesg_restrict=1`, `yama.ptrace_scope=1`, `unprivileged_bpf_disabled=1`).
6. **Optional Local AI Subsystem (Section 18):**
   - *Decision:* Strictly decoupled optional package (`yohados-ai`). Base OS has zero runtime dependency on AI. Connects exclusively to localhost inference endpoints (`127.0.0.1:11434` Ollama / `llama.cpp` server) + offline BM25/keyword index over `/usr/share/doc/yohados`. Any system action requires explicit human confirmation token; zero background telemetry or external API calls.
