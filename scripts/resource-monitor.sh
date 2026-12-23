#!/usr/bin/env bash
# YOHADOS OS — Shell Resource Guard Wrapper
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
JOBS="$(python3 "${SCRIPT_DIR}/resource_guard.py" --enforce --print-jobs)"

export YOHADOS_JOBS="${JOBS}"
export MAKEFLAGS="-j${JOBS}"
export CARGO_BUILD_JOBS="${JOBS}"
export CMAKE_BUILD_PARALLEL_LEVEL="${JOBS}"
export TMPDIR="/opt/yohados-build/tmp"
mkdir -p "${TMPDIR}"

if [[ $# -gt 0 ]]; then
    exec "$@"
else
    python3 "${SCRIPT_DIR}/resource_guard.py"
fi
