#!/usr/bin/env bash
# LFS 13.1-systemd Chapter 5.2 — Binutils-2.47 Pass 1 Cross-Assembler & Linker Recipe
set -euo pipefail

: "${LFS:?LFS root must be set}"
: "${LFS_TGT:?LFS_TGT triplet must be set}"

SRC_ARCHIVE="${LFS}/sources/binutils-2.47.tar.xz"
[[ -f "${SRC_ARCHIVE}" ]] || { echo "Missing ${SRC_ARCHIVE}" >&2; exit 1; }

WORK_DIR="${LFS}/sources/build-binutils-pass1"
rm -rf "${WORK_DIR}"
mkdir -p "${WORK_DIR}"
tar -xf "${SRC_ARCHIVE}" -C "${WORK_DIR}" --strip-components=1
mkdir -p "${WORK_DIR}/build"
cd "${WORK_DIR}/build"

../configure \
    --prefix="${LFS}/tools" \
    --with-sysroot="${LFS}" \
    --target="${LFS_TGT}" \
    --disable-nls \
    --enable-gprofng=no \
    --disable-werror \
    --enable-new-dtags \
    --enable-default-hash-style=gnu

make
make install
cd /
rm -rf "${WORK_DIR}"
