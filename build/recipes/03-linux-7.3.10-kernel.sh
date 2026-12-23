#!/usr/bin/env bash
# YOHADOS OS — Upstream Linux 7.3.10 LTS Kernel Build Recipe (x86_64 & arm64)
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
ARCH_TARGET="${YOHADOS_ARCH:-x86_64}"
PROFILE="${YOHADOS_KERNEL_PROFILE:-desktop}"
KVER="${YOHADOS_KERNEL_VER:-7.3.10}"
SRC_ARCHIVE="/opt/yohados-build/sources/linux-${KVER}.tar.xz"

[[ -f "${SRC_ARCHIVE}" ]] || { echo "Missing ${SRC_ARCHIVE}" >&2; exit 1; }

JOBS="$(python3 "${REPO_ROOT}/scripts/resource_guard.py" --enforce --print-jobs)"
WORK_DIR="/opt/yohados-build/kernel-build-${ARCH_TARGET}-${PROFILE}"
rm -rf "${WORK_DIR}"
mkdir -p "${WORK_DIR}"
tar -xf "${SRC_ARCHIVE}" -C "${WORK_DIR}" --strip-components=1
cd "${WORK_DIR}"

make mrproper
if [[ "${ARCH_TARGET}" == "arm64" ]]; then
    cp "${REPO_ROOT}/kernel/config/arm64-apple-silicon.config" .config
    make ARCH=arm64 CROSS_COMPILE=aarch64-yohados-linux-gnu- olddefconfig
    make ARCH=arm64 CROSS_COMPILE=aarch64-yohados-linux-gnu- -j"${JOBS}" Image modules dtbs
else
    cp "${REPO_ROOT}/kernel/config/x86_64-${PROFILE}.config" .config
    make ARCH=x86_64 olddefconfig
    make ARCH=x86_64 -j"${JOBS}" bzImage modules
fi
