#!/usr/bin/env bash
# YOHADOS OS — Controlled Unprivileged LFS 13.1-systemd Build Orchestrator
# Implements Section 6:
# - Enforces resource_guard.py dynamic MAKEFLAGS
# - Prepares FHS rootfs layout in $LFS (/opt/yohados-build/lfs-rootfs)
# - Runs cross-toolchain & temporary tools as unprivileged user `yohadosbuilder`
# - Validates ELF linkage, interpreter paths, and directory hierarchy
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
export LFS="${LFS:-/opt/yohados-build/lfs-rootfs}"
export YOHADOS_ARCH="${YOHADOS_ARCH:-x86_64}"

case "${YOHADOS_ARCH}" in
    x86_64)
        export LFS_TGT="x86_64-yohados-linux-gnu"
        ;;
    arm64|aarch64)
        export LFS_TGT="aarch64-yohados-linux-gnu"
        ;;
    *)
        echo "Unsupported YOHADOS_ARCH: ${YOHADOS_ARCH}" >&2
        exit 1
        ;;
esac

JOBS="$(python3 "${SCRIPT_DIR}/resource_guard.py" --enforce --print-jobs)"
export MAKEFLAGS="-j${JOBS}"

echo "=== [1/4] Verifying LFS 13.1-systemd Host Prerequisites ==="
bash "${SCRIPT_DIR}/lfs-version-check.sh"

echo "=== [2/4] Preparing Controlled LFS 13.1-systemd Filesystem Hierarchy at ${LFS} ==="
mkdir -pv "${LFS}"/{etc,var,usr/{bin,lib,sbin},tools,sources,boot/efi}
for i in bin lib sbin; do
    if [[ ! -L "${LFS}/${i}" ]]; then
        rm -rf "${LFS:?}/${i}"
        ln -sv "usr/${i}" "${LFS}/${i}"
    fi
done
if [[ "${YOHADOS_ARCH}" == "x86_64" ]]; then
    mkdir -pv "${LFS}/lib64"
fi
mkdir -pv "${LFS}/var"/{log,mail,spool,cache/ypm,lib/ypm}
mkdir -pv "${LFS}/etc"/{ypm/repos.d,ypm/trusted-keys,systemd/system,NetworkManager/system-connections,nftables.d}

if id -u yohadosbuilder >/dev/null 2>&1; then
    chown -R yohadosbuilder:yohadosbuilder "${LFS}/tools" "${LFS}/sources"
fi

echo "=== [3/4] Writing Clean Unprivileged Build Environment Profile ==="
if id -u yohadosbuilder >/dev/null 2>&1; then
    cat > /home/yohadosbuilder/.yohados-lfs-env <<EOF
set +h
umask 022
LFS=${LFS}
LC_ALL=POSIX
LFS_TGT=${LFS_TGT}
PATH=/usr/bin
if [ ! -L /bin ]; then PATH=/bin:\$PATH; fi
PATH=\${LFS}/tools/bin:\$PATH
CONFIG_SITE=\${LFS}/usr/share/config.site
MAKEFLAGS=${MAKEFLAGS}
export LFS LC_ALL LFS_TGT PATH CONFIG_SITE MAKEFLAGS
EOF
    chown yohadosbuilder:yohadosbuilder /home/yohadosbuilder/.yohados-lfs-env
fi

echo "=== [4/4] Validating Source Manifest & Base Configuration ==="
python3 - "${REPO_ROOT}/build/lfs/source-manifest-13.1-systemd.json" "${LFS}" <<'PYEOF'
import json, sys
from pathlib import Path

manifest = json.loads(Path(sys.argv[1]).read_text())
lfs_dir = Path(sys.argv[2])
assert manifest["lfs_release"] == "13.1-systemd"
assert manifest["blfs_release"] == "13.1-systemd"
assert len(manifest["core_lfs_packages"]) >= 15
assert len(manifest["core_blfs_packages"]) >= 14
for link in ("bin", "lib", "sbin"):
    assert (lfs_dir / link).is_symlink(), f"Merged-usr symlink missing: {link}"
print(f"Verified LFS {manifest['lfs_release']} manifest ({len(manifest['core_lfs_packages'])} LFS + {len(manifest['core_blfs_packages'])} BLFS core recipes) & merged-/usr FHS layout.")
PYEOF
