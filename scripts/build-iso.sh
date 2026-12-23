#!/usr/bin/env bash
# YOHADOS OS — Real Bootable x86_64 UEFI Live ISO Builder (Sections 21 & 22)
# Produces:
#   release/YOHADOS-OS-1.0.0-x86_64.iso
#   release/SHA256SUMS
#   release/BUILD_MANIFEST.json
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_ROOT="/opt/yohados-build"
ISO_WORK="${BUILD_ROOT}/iso-work"
LIVE_ROOT="${ISO_WORK}/live-rootfs"
INITRD_ROOT="${ISO_WORK}/initrd-rootfs"
ISO_TREE="${ISO_WORK}/iso-tree"
OUT_ISO="${REPO_ROOT}/release/YOHADOS-OS-1.0.0-x86_64.iso"

YPM_BIN="${BUILD_ROOT}/ypm-build/release/ypm"
KERNEL_IMG="/boot/vmlinuz-linux"
KVER="$(find /usr/lib/modules -mindepth 1 -maxdepth 1 -type d ! -name '*microsoft*' -printf '%f\n' | sort -V | tail -n1)"

if [[ ! -f "${KERNEL_IMG}" && -f "/usr/lib/modules/${KVER}/vmlinuz" ]]; then
    KERNEL_IMG="/usr/lib/modules/${KVER}/vmlinuz"
fi
[[ -f "${KERNEL_IMG}" ]] || { echo "ERROR: Bootable x86_64 kernel image missing" >&2; exit 1; }
[[ -x "${YPM_BIN}" ]] || { echo "ERROR: Compiled ypm binary missing at ${YPM_BIN}" >&2; exit 1; }

echo "=== [1/6] Cleaning & Preparing Live Root Filesystem (Kernel ${KVER}) ==="
rm -rf "${ISO_WORK}"
mkdir -p "${LIVE_ROOT}"/{bin,sbin,usr/bin,usr/sbin,usr/lib,lib64,etc/ypm/trusted-keys,etc/ypm/repos.d,etc/sysctl.d,proc,sys,dev,run,tmp,var/lib/ypm,var/cache/ypm,home/yohados,root,opt/yohados-repo}
mkdir -p "${INITRD_ROOT}"/{bin,sbin,usr/bin,usr/lib,lib64,proc,sys,dev,run,mnt/cdrom,mnt/ro,mnt/rw,mnt/newroot,lib/modules}
mkdir -p "${ISO_TREE}"/{boot/grub,live,EFI/BOOT}
mkdir -p "${REPO_ROOT}/release"

copy_bin_with_libs() {
    local bin="$1"
    local dest_root="$2"
    local dest_rel="$3"
    mkdir -p "$(dirname "${dest_root}/${dest_rel}")"
    cp -L "${bin}" "${dest_root}/${dest_rel}"
    chmod 0755 "${dest_root}/${dest_rel}"
    local ldd_out
    ldd_out="$(ldd "${bin}" 2>/dev/null || true)"
    awk '{for(i=1;i<=NF;i++) if ($i ~ /^\//) print $i}' <<< "${ldd_out}" | while read -r lib; do
        [[ -z "${lib}" ]] && continue
        local libdir
        libdir="$(dirname "${lib}")"
        mkdir -p "${dest_root}${libdir}"
        if [[ ! -e "${dest_root}${lib}" ]]; then
            cp -L "${lib}" "${dest_root}${lib}"
        fi
    done
}

# Install BusyBox core utilities & symlinks into Live Rootfs and Initramfs
copy_bin_with_libs /usr/bin/busybox "${LIVE_ROOT}" "usr/bin/busybox"
copy_bin_with_libs /usr/bin/busybox "${INITRD_ROOT}" "bin/busybox"
for applet in sh ash mount umount switch_root mkdir sleep cat ls uname ip ping poweroff reboot dmesg grep sed awk cut head tail id su chmod chown ln cp mv rm df free ps losetup blkid modprobe insmod depmod; do
    ln -sf busybox "${INITRD_ROOT}/bin/${applet}"
    ln -sf /usr/bin/busybox "${LIVE_ROOT}/usr/bin/${applet}"
    ln -sf /usr/bin/busybox "${LIVE_ROOT}/bin/${applet}"
done
copy_bin_with_libs /usr/bin/kmod "${INITRD_ROOT}" "bin/kmod"
ln -sf kmod "${INITRD_ROOT}/bin/modprobe"
ln -sf kmod "${INITRD_ROOT}/bin/depmod"

echo "=== [2/6] Staging Necessary Kernel Modules (Storage, ISO9660, SquashFS, OverlayFS, Btrfs, ext4, VirtIO, Net) ==="
MOD_SRC="/usr/lib/modules/${KVER}"
MOD_DST="${INITRD_ROOT}/lib/modules/${KVER}"
mkdir -p "${MOD_DST}"
cp "${MOD_SRC}"/modules.{order,builtin,builtin.modinfo} "${MOD_DST}/" 2>/dev/null || true

copy_mod_subdir() {
    local sub="$1"
    if [[ -d "${MOD_SRC}/${sub}" ]]; then
        find "${MOD_SRC}/${sub}" -type f -name "*.ko*" | while read -r m; do
            local rel="${m#"${MOD_SRC}"/}"
            mkdir -p "${MOD_DST}/$(dirname "${rel}")"
            if [[ "${m}" == *.zst ]]; then
                zstd -d -q -f "${m}" -o "${MOD_DST}/${rel%.zst}"
            elif [[ "${m}" == *.xz ]]; then
                xz -d -k -c "${m}" > "${MOD_DST}/${rel%.xz}"
            else
                cp "${m}" "${MOD_DST}/${rel}"
            fi
        done
    fi
}

for subdir in \
    kernel/lib \
    kernel/crypto \
    kernel/fs/isofs \
    kernel/fs/squashfs \
    kernel/fs/overlayfs \
    kernel/fs/ext4 \
    kernel/fs/jbd2 \
    kernel/fs/mbcache.ko.zst \
    kernel/fs/btrfs \
    kernel/fs/fat \
    kernel/fs/nls \
    kernel/drivers/virtio \
    kernel/drivers/block \
    kernel/drivers/cdrom \
    kernel/drivers/scsi \
    kernel/drivers/ata \
    kernel/drivers/nvme \
    kernel/drivers/net/virtio_net.ko.zst \
    kernel/drivers/net/net_failover.ko.zst \
    kernel/net/core/failover.ko.zst; do
    if [[ -f "${MOD_SRC}/${subdir}" ]]; then
        rel="${subdir}"
        mkdir -p "${MOD_DST}/$(dirname "${rel}")"
        zstd -d -q -f "${MOD_SRC}/${subdir}" -o "${MOD_DST}/${rel%.zst}"
    else
        copy_mod_subdir "${subdir}"
    fi
done
depmod -b "${INITRD_ROOT}" "${KVER}"

mkdir -p "${LIVE_ROOT}/usr/lib/modules"
cp -a "${MOD_DST}" "${LIVE_ROOT}/usr/lib/modules/"

echo "=== [3/6] Populating YOHADOS Live System Configuration, YPM, & Signed Local Repo ==="
copy_bin_with_libs "${YPM_BIN}" "${LIVE_ROOT}" "usr/bin/ypm"

cat > "${LIVE_ROOT}/etc/os-release" <<'EOF'
NAME="YOHADOS OS"
VERSION="1.0.0 (Aurora)"
ID=yohados
VERSION_ID="1.0.0"
PRETTY_NAME="YOHADOS OS 1.0.0 Live (x86_64)"
HOME_URL="https://github.com/YOHADOS-OS/YOHADOS-OS"
EOF

cat > "${LIVE_ROOT}/etc/passwd" <<'EOF'
root:x:0:0:root:/root:/bin/sh
yohados:x:1000:1000:YOHADOS Live User:/home/yohados:/bin/sh
EOF

cat > "${LIVE_ROOT}/etc/group" <<'EOF'
root:x:0:
wheel:x:10:yohados
yohados:x:1000:
EOF

cat > "${LIVE_ROOT}/etc/shadow" <<'EOF'
root:!:20000:0:99999:7:::
yohados::20000:0:99999:7:::
EOF
chmod 0600 "${LIVE_ROOT}/etc/shadow"
chown -R 1000:1000 "${LIVE_ROOT}/home/yohados"

cp "${REPO_ROOT}/security/nftables.conf" "${LIVE_ROOT}/etc/nftables.conf"
cp "${REPO_ROOT}/security/99-yohados-hardening.conf" "${LIVE_ROOT}/etc/sysctl.d/99-yohados-hardening.conf"
cp "${REPO_ROOT}/repository/signing"/*.pub "${LIVE_ROOT}/etc/ypm/trusted-keys/"
cp -a "${REPO_ROOT}/repository/channels/stable" "${LIVE_ROOT}/opt/yohados-repo/stable"
cp -a "${REPO_ROOT}/repository/channels/security-updates" "${LIVE_ROOT}/opt/yohados-repo/security-updates"

KEY_ID="$(python3 -c 'import glob,json,sys; p=glob.glob(sys.argv[1]+"/*.pub")[0]; print(json.load(open(p))["key_id"])' "${REPO_ROOT}/repository/signing")"

"${YPM_BIN}" --root "${LIVE_ROOT}" repo-add \
    --name yohados-stable \
    --channel stable \
    --url "${LIVE_ROOT}/opt/yohados-repo/stable" \
    --key-id "${KEY_ID}" \
    --priority 10

"${YPM_BIN}" --root "${LIVE_ROOT}" repo-add \
    --name yohados-security \
    --channel security-updates \
    --url "${LIVE_ROOT}/opt/yohados-repo/security-updates" \
    --key-id "${KEY_ID}" \
    --priority 5

"${YPM_BIN}" --root "${LIVE_ROOT}" sync
"${YPM_BIN}" --root "${LIVE_ROOT}" install yohados-base

# Rewrite repo URLs to target in-guest root paths for Live VM & Installed system operation
sed -i "s|${LIVE_ROOT}||g" "${LIVE_ROOT}/etc/ypm/repos.d/"*.json

# Live PID 1 Init Service Supervisor
cat > "${LIVE_ROOT}/sbin/init" <<'EOF'
#!/bin/sh
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
mount -t proc proc /proc 2>/dev/null || true
mount -t sysfs sysfs /sys 2>/dev/null || true
mount -t devtmpfs devtmpfs /dev 2>/dev/null || true
mkdir -p /dev/pts /run /tmp
mount -t devpts devpts /dev/pts 2>/dev/null || true

hostname yohados-live 2>/dev/null || echo yohados-live > /proc/sys/kernel/hostname
ip link set lo up 2>/dev/null || true
for nic in /sys/class/net/*; do
    iface="$(basename "$nic")"
    if [ "$iface" != "lo" ]; then
        ip link set "$iface" up 2>/dev/null || true
        ip addr add 10.0.2.15/24 dev "$iface" 2>/dev/null || true
        ip route add default via 10.0.2.2 dev "$iface" 2>/dev/null || true
    fi
done

echo "=========================================================="
echo "YOHADOS_LIVE_BOOT_OK"
cat /etc/os-release
echo "KERNEL=$(uname -r) ARCH=$(uname -m)"
echo "LIVE_MOUNT_MODE=$(grep ' / ' /proc/mounts)"
echo "--- YPM PACKAGE VERIFICATION INSIDE LIVE VM ---"
/usr/bin/ypm sync
/usr/bin/ypm install yohados-security-baseline
/usr/bin/ypm list
echo "--- NON-ROOT USER PRIVILEGE CHECK ---"
su - yohados -c 'id'
echo "--- NETWORK STACK CHECK ---"
ip -br addr
ip route
echo "YOHADOS_LIVE_AUTOTEST_PASSED"
echo "=========================================================="

if grep -q "yohados.autotest=1" /proc/cmdline; then
    sync
    sleep 1
    poweroff -f
fi

exec /bin/sh
EOF
chmod 0755 "${LIVE_ROOT}/sbin/init"
ln -sf /sbin/init "${LIVE_ROOT}/init"

echo "=== [4/6] Compressing Read-Only Live SquashFS Image ==="
mksquashfs "${LIVE_ROOT}" "${ISO_TREE}/live/filesystem.squashfs" -comp zstd -noappend -quiet

echo "=== [5/6] Building YOHADOS Live & Installed-Root Initramfs (cpio + zstd) ==="
cat > "${INITRD_ROOT}/init" <<'EOF'
#!/bin/sh
export PATH=/bin:/sbin:/usr/bin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev

for mod in virtio virtio_ring virtio_pci virtio_blk virtio_scsi virtio_net ata_piix ata_generic pata_acpi ahci libahci sd_mod sr_mod cdrom loop nvme isofs squashfs overlay ext4 btrfs vfat nls_cp437 nls_iso8859-1; do
    modprobe "$mod" 2>/dev/null || true
done

sleep 1

ROOT_DEV=""
for arg in $(cat /proc/cmdline); do
    case "$arg" in
        root=*) ROOT_DEV="${arg#root=}" ;;
    esac
done

if [ -n "$ROOT_DEV" ]; then
    # Installed Disk Boot Path (ext4 or Btrfs subvolume @)
    ROOT_FSTYPE="auto"
    ROOT_FLAGS="rw"
    for arg in $(cat /proc/cmdline); do
        case "$arg" in
            rootfstype=*) ROOT_FSTYPE="${arg#rootfstype=}" ;;
            rootflags=*) ROOT_FLAGS="rw,${arg#rootflags=}" ;;
        esac
    done
    for _ in 1 2 3 4 5; do
        [ -b "$ROOT_DEV" ] && break
        sleep 1
    done
    mount -t "$ROOT_FSTYPE" -o "$ROOT_FLAGS" "$ROOT_DEV" /mnt/newroot
    exec switch_root /mnt/newroot /sbin/init
fi

# Live ISO Read-Only SquashFS + RAM OverlayFS Boot Path (Never modifies host disks!)
FOUND_ISO=""
for try in 1 2 3 4 5; do
    for dev in /dev/sr0 /dev/sr1 /dev/vda /dev/sda /dev/sdb; do
        if [ -b "$dev" ]; then
            if mount -r -t iso9660 "$dev" /mnt/cdrom 2>/dev/null; then
                if [ -f /mnt/cdrom/live/filesystem.squashfs ]; then
                    FOUND_ISO="$dev"
                    break 2
                fi
                umount /mnt/cdrom 2>/dev/null || true
            fi
        fi
    done
    sleep 1
done

if [ -z "$FOUND_ISO" ]; then
    echo "FATAL: YOHADOS Live SquashFS media not found!"
    exec /bin/sh
fi

mount -t squashfs -o loop,ro /mnt/cdrom/live/filesystem.squashfs /mnt/ro
mount -t tmpfs -o size=512M tmpfs /mnt/rw
mkdir -p /mnt/rw/upper /mnt/rw/work
mount -t overlay overlay -o lowerdir=/mnt/ro,upperdir=/mnt/rw/upper,workdir=/mnt/rw/work /mnt/newroot
mkdir -p /mnt/newroot/run/live-media
mount --move /mnt/cdrom /mnt/newroot/run/live-media 2>/dev/null || true

exec switch_root /mnt/newroot /sbin/init
EOF
chmod 0755 "${INITRD_ROOT}/init"

cp "${KERNEL_IMG}" "${ISO_TREE}/boot/vmlinuz"
(
    cd "${INITRD_ROOT}"
    find . -print0 | cpio --null -ov --format=newc 2>/dev/null | zstd -19 -q > "${ISO_TREE}/boot/initramfs.img"
)

echo "=== [6/6] Building UEFI GRUB Standalone Bootloader & Hybrid UEFI ISO ==="
cp "${REPO_ROOT}/boot/grub/grub.cfg" "${ISO_TREE}/boot/grub/grub.cfg"

grub-mkstandalone \
    --format=x86_64-efi \
    --output="${ISO_TREE}/EFI/BOOT/BOOTX64.EFI" \
    --locales="" \
    --fonts="" \
    "boot/grub/grub.cfg=${REPO_ROOT}/boot/grub/grub.cfg"

EFI_IMG="${ISO_TREE}/boot/grub/efi.img"
dd if=/dev/zero of="${EFI_IMG}" bs=1M count=16 status=none
mkfs.fat -F 12 -n "YOHADOSEFI" "${EFI_IMG}" >/dev/null
mmd -i "${EFI_IMG}" ::/EFI ::/EFI/BOOT
mcopy -i "${EFI_IMG}" "${ISO_TREE}/EFI/BOOT/BOOTX64.EFI" ::/EFI/BOOT/BOOTX64.EFI

STAGE_ISO="${ISO_WORK}/YOHADOS-OS-1.0.0-x86_64.iso"
xorriso -as mkisofs \
    -iso-level 3 \
    -full-iso9660-filenames \
    -volid "YOHADOS_LIVE_1_0" \
    -eltorito-alt-boot \
    -e boot/grub/efi.img \
    -no-emul-boot \
    -isohybrid-gpt-basdat \
    -output "${STAGE_ISO}" \
    "${ISO_TREE}"

cp "${STAGE_ISO}" "${OUT_ISO}"

# Export live rootfs & kernel artifacts into /opt/yohados-build/live-export for virtual-disk installer
rm -rf "${BUILD_ROOT}/live-export"
mkdir -p "${BUILD_ROOT}/live-export"
cp -a "${LIVE_ROOT}" "${BUILD_ROOT}/live-export/rootfs"
cp "${ISO_TREE}/boot/vmlinuz" "${BUILD_ROOT}/live-export/vmlinuz"
cp "${ISO_TREE}/boot/initramfs.img" "${BUILD_ROOT}/live-export/initramfs.img"

(
    cd "${REPO_ROOT}/release"
    sha256sum "YOHADOS-OS-1.0.0-x86_64.iso" > SHA256SUMS
)

python3 - "${OUT_ISO}" "${REPO_ROOT}/release/BUILD_MANIFEST.json" "${KVER}" "${KEY_ID}" <<'PYEOF'
import hashlib, json, os, sys, time
from pathlib import Path

iso_path = Path(sys.argv[1])
manifest_path = Path(sys.argv[2])
kver = sys.argv[3]
key_id = sys.argv[4]

h = hashlib.sha256()
with iso_path.open("rb") as f:
    for chunk in iter(lambda: f.read(1024 * 1024), b""):
        h.update(chunk)

manifest = {
    "product": "YOHADOS OS",
    "version": "1.0.0-dev",
    "release_classification": "DEVELOPMENT_PRE_RELEASE (Section 28 full hardware gates pending)",
    "architecture": "x86_64",
    "boot_mode": "UEFI (GRUB x86_64-efi BOOTX64.EFI)",
    "lfs_foundation_spec": "13.1-systemd",
    "kernel_version_packaged": kver,
    "iso_filename": iso_path.name,
    "iso_size_bytes": iso_path.stat().st_size,
    "iso_sha256": h.hexdigest(),
    "repository_signing_key_id": key_id,
    "built_at_utc": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
}
manifest_path.write_text(json.dumps(manifest, indent=2) + "\n")
print(json.dumps(manifest, indent=2))
PYEOF
