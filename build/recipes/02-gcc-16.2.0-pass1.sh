#!/usr/bin/env bash
# LFS 13.1-systemd Chapter 5.3 — GCC-16.2.0 Pass 1 Cross-Compiler Recipe
set -euo pipefail

: "${LFS:?LFS root must be set}"
: "${LFS_TGT:?LFS_TGT triplet must be set}"

for req in gcc-16.2.0.tar.xz mpfr-4.2.2.tar.xz gmp-6.3.0.tar.xz mpc-1.3.1.tar.gz; do
    [[ -f "${LFS}/sources/${req}" ]] || { echo "Missing ${LFS}/sources/${req}" >&2; exit 1; }
done

WORK_DIR="${LFS}/sources/build-gcc-pass1"
rm -rf "${WORK_DIR}"
mkdir -p "${WORK_DIR}"
tar -xf "${LFS}/sources/gcc-16.2.0.tar.xz" -C "${WORK_DIR}" --strip-components=1
cd "${WORK_DIR}"

mkdir -p mpfr gmp mpc
tar -xf "${LFS}/sources/mpfr-4.2.2.tar.xz" -C mpfr --strip-components=1
tar -xf "${LFS}/sources/gmp-6.3.0.tar.xz" -C gmp --strip-components=1
tar -xf "${LFS}/sources/mpc-1.3.1.tar.gz" -C mpc --strip-components=1

case "$(uname -m)" in
  x86_64)
    sed -e '/m64=/s/lib64/lib/' -i.orig gcc/config/i386/t-linux64
  ;;
esac

mkdir -p build && cd build
../configure \
    --target="${LFS_TGT}" \
    --prefix="${LFS}/tools" \
    --with-glibc-version=2.44 \
    --with-sysroot="${LFS}" \
    --with-newlib \
    --without-headers \
    --enable-default-pie \
    --enable-default-ssp \
    --disable-nls \
    --disable-shared \
    --disable-multilib \
    --disable-threads \
    --disable-libatomic \
    --disable-libgomp \
    --disable-libquadmath \
    --disable-libssp \
    --disable-libvtv \
    --disable-libstdcxx \
    --enable-languages=c,c++

make
make install
cd "${WORK_DIR}"
cat gcc/limitx.h gcc/glimits.h gcc/limity.h > \
  "$(dirname "$("${LFS}/tools/bin/${LFS_TGT}-gcc" -print-libgcc-file-name)")/include/limits.h"
cd /
rm -rf "${WORK_DIR}"
