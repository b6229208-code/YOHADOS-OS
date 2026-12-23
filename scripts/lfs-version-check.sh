#!/usr/bin/env bash
# YOHADOS OS — Official LFS 13.1-systemd Host Prerequisite Verification Script
# Verifies every required host compiler, parser, archiver, and kernel API floor.
set -euo pipefail

LC_ALL=C
PATH=/usr/bin:/bin:/usr/sbin:/sbin

bail() { echo "FATAL: $1" >&2; exit 1; }

grep --version > /dev/null 2> /dev/null || bail "grep does not work"
sed '' /dev/null || bail "sed does not work"
sort /dev/null || bail "sort does not work"

ver_check() {
   if ! type -p "$2" &>/dev/null; then
     echo "ERROR: Cannot find $2 ($1)"
     return 1
   fi
   v=$("$2" --version 2>&1 | grep -E -o '[0-9]+\.[0-9]+(\.[0-9]+)?' | head -n1)
   if printf '%s\n' "$3" "$v" | sort --version-sort --check &>/dev/null; then
     printf "OK:    %-12s %-8s >= %s\n" "$1" "$v" "$3"
     return 0
   else
     printf "ERROR: %-12s is TOO OLD (%s < %s)\n" "$1" "$v" "$3"
     return 1
   fi
}

ver_kernel() {
   kver=$(uname -r | grep -E -o '^[0-9\.]+')
   if printf '%s\n' "$1" "$kver" | sort --version-sort --check &>/dev/null; then
     printf "OK:    Linux Kernel %-8s >= %s\n" "$kver" "$1"
     return 0
   else
     printf "ERROR: Linux Kernel (%s) is TOO OLD (< %s)\n" "$kver" "$1"
     return 1
   fi
}

FAIL=0
ver_check Coreutils      sort     8.1   || FAIL=1
ver_check Bash           bash     3.2   || FAIL=1
ver_check Binutils       ld       2.13.1|| FAIL=1
ver_check Bison          bison    2.7   || FAIL=1
ver_check Diffutils      diff     2.8.1 || FAIL=1
ver_check Findutils      find     4.2.31|| FAIL=1
ver_check Gawk           gawk     4.0.1 || FAIL=1
ver_check GCC            gcc      5.4   || FAIL=1
ver_check "GCC (C++)"    g++      5.4   || FAIL=1
ver_check Grep           grep     2.5.1a|| FAIL=1
ver_check Gzip           gzip     1.3.12|| FAIL=1
ver_check M4             m4       1.4.10|| FAIL=1
ver_check Make           make     4.0   || FAIL=1
ver_check Patch          patch    2.5.4 || FAIL=1
ver_check Perl           perl     5.8.8 || FAIL=1
ver_check Python         python3  3.4   || FAIL=1
ver_check Sed            sed      4.1.5 || FAIL=1
ver_check Tar            tar      1.22  || FAIL=1
ver_check Texinfo        texi2any 5.0   || FAIL=1
ver_check Xz             xz       5.0.0 || FAIL=1
ver_kernel 5.4                          || FAIL=1

MOUNT_OUT="$(mount)"
if grep -q 'devpts on /dev/pts' <<< "${MOUNT_OUT}" && [ -e /dev/ptmx ]; then
    echo "OK:    Linux Kernel supports UNIX 98 PTY"
else
    echo "ERROR: UNIX 98 PTY not mounted"
    FAIL=1
fi

printf 'int main(){}\n' > /tmp/lfs_dummy.c
if g++ -o /tmp/lfs_dummy /tmp/lfs_dummy.c && [ -x /tmp/lfs_dummy ]; then
    echo "OK:    g++ compilation & runtime linkage check passed"
else
    echo "ERROR: g++ compilation failed"
    FAIL=1
fi
rm -f /tmp/lfs_dummy.c /tmp/lfs_dummy

exit "${FAIL}"
