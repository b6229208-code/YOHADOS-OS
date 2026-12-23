# YOHADOS OS — Installation Guide (`INSTALLATION_GUIDE.md`)

**Applicable Build:** `YOHADOS-OS-1.0.0-x86_64.iso` (Development / Engineering Pre-Release)

> [!WARNING]
> **Pre-1.0 Development Notice:** YOHADOS OS `1.0.0-dev` is currently verified inside **UEFI Virtual Machines (QEMU/KVM + OVMF)**. Do **NOT** overwrite production physical workstations or Mac system drives until all Section 28 Release Gates pass.

---

## 1. System Requirements (`x86_64`)

- **Processor:** 64-bit `x86_64` CPU (AMD or Intel, 2+ cores recommended)
- **Firmware:** 64-bit **UEFI** firmware (Secure Boot currently must be set to Disabled / Custom until signed shim keys are enrolled)
- **Memory:** Minimum `1,024 MiB` RAM (Live CLI/Base); `4,096 MiB+` recommended for Wayland + Qt 6 Desktop
- **Storage:** Minimum `8 GiB` virtual/physical disk (`25 GiB+` recommended for full BLFS application suite)

---

## 2. Booting the Live Environment in QEMU/KVM (Verified Procedure)

```bash
cp /usr/share/edk2/x64/OVMF_VARS.4m.fd ./my_ovmf_vars.fd
qemu-img create -f raw yohados-target.img 8G

qemu-system-x86_64 \
  -enable-kvm -cpu host -smp 2 -m 2048M \
  -drive if=pflash,format=raw,readonly=on,file=/usr/share/edk2/x64/OVMF_CODE.4m.fd \
  -drive if=pflash,format=raw,file=./my_ovmf_vars.fd \
  -cdrom release/YOHADOS-OS-1.0.0-x86_64.iso \
  -drive file=yohados-target.img,format=raw,if=virtio \
  -netdev user,id=net0 -device virtio-net-pci,netdev=net0
```

Verify the ISO SHA-256 checksum prior to booting:
```bash
cd release && sha256sum -c SHA256SUMS
```

---

## 3. Installing onto a Virtual Disk (`Btrfs` or `ext4`)

### Graphical Flow (18-Step `yohados-installer`)
1. Launch **YOHADOS Graphical Installer** (`yohados-installer`).
2. Select Language (**English** LTR or **العربية** RTL), Keyboard layout (`us` / `ara`), and Timezone.
3. Review Hardware Checks and select **Automatic UEFI/GPT** or **Manual Partitioning**.
4. Explicitly choose the target disposable disk (the installer **never** silently selects a disk and blocks host physical disks by default).
5. Choose **`btrfs`** (recommended for snapshot rollback support) or **`ext4`**, and optional **LUKS2** encryption.
6. Create your daily non-root user account (minimum 8-character password) and confirm formatting explicitly.

### Direct Automated Backend Installation (Disposable Disk Image)
```bash
python3 installer/backend/yohados_install_backend.py \
  --target-image /opt/yohados-build/vm-disks/yohados-target.img \
  --filesystem btrfs \
  --username yohados \
  --hostname yohados-workstation \
  --locale en_US.UTF-8 \
  --timezone UTC \
  --confirm-format YES_FORMAT_VIRTUAL_DISK
```

---

## 4. Platform-Specific Notes for Apple Hardware

- **Intel Macs:** Require booting `EFI/BOOT/BOOTX64.EFI` via the Option (`⌥`) startup manager; T2 Macs (2018–2020) additionally require disabling Secure Boot and allowing external boot in macOS Recovery Startup Security Utility (currently `Experimental / Not Yet Tested`).
- **Apple Silicon Macs (M1/M2/M3/M4):** Standard `x86_64` PC ISOs **cannot** boot on Apple Silicon. Apple Silicon requires the `arm64` 16K-page kernel (`kernel/config/arm64-apple-silicon.config`) booted through `m1n1` -> `U-Boot` -> `GRUB arm64-efi` (currently `Experimental / Not Yet Tested`).
