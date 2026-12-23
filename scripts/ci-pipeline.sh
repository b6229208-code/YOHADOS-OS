#!/usr/bin/env bash
# YOHADOS OS — Automated 12-Stage Local Build & CI Verification Pipeline (Section 26)
# Halts immediately and refuses artifact release if ANY verification gate fails.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
LOG_ARCHIVE="${REPO_ROOT}/build/logs/ci-$(date -u +%Y%m%dT%H%M%SZ)"
mkdir -p "${LOG_ARCHIVE}"

echo "[1/12] Enforcing Build Host Resource Limits & Secret Scan..."
python3 "${SCRIPT_DIR}/resource_guard.py" --enforce | tee "${LOG_ARCHIVE}/01-resources.json"
python3 "${SCRIPT_DIR}/secret-scan.py" | tee "${LOG_ARCHIVE}/01-secrets.log"

echo "[2/12] Verifying LFS 13.1-systemd Source Manifest & Host Prerequisites..."
bash "${SCRIPT_DIR}/lfs-bootstrap.sh" | tee "${LOG_ARCHIVE}/02-lfs-bootstrap.log"

echo "[3/12] Static Shell Analysis (ShellCheck)..."
shellcheck "${SCRIPT_DIR}"/*.sh "${REPO_ROOT}/desktop/compositor/yohados-session"

echo "[4/12] Building YOHADOS Package Manager (YPM) & Running Cryptographic/Resolver Unit Tests..."
export CARGO_TARGET_DIR="/opt/yohados-build/ypm-build"
JOBS="$(python3 "${SCRIPT_DIR}/resource_guard.py" --print-jobs)"
export CARGO_BUILD_JOBS="${JOBS}"
cargo build --release --manifest-path "${REPO_ROOT}/package-manager/Cargo.toml"
cargo test --manifest-path "${REPO_ROOT}/package-manager/Cargo.toml" | tee "${LOG_ARCHIVE}/04-ypm-tests.log"

echo "[5/12] Building Native Qt 6 / QML Desktop, Software Center, Utilities & Installer..."
cmake -S "${REPO_ROOT}/desktop" -B /opt/yohados-build/desktop-build -G Ninja -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=ON
cmake --build /opt/yohados-build/desktop-build -j"${JOBS}"

echo "[6/12] Running Qt6 CTest & Offscreen QML Smoke Verification..."
QT_QPA_PLATFORM=offscreen ctest --test-dir /opt/yohados-build/desktop-build --output-on-failure | tee "${LOG_ARCHIVE}/06-qt6-ctest.log"

echo "[7/12] Building & Signing Multi-Channel Official YOHADOS Repositories..."
bash "${SCRIPT_DIR}/build-repository.sh" | tee "${LOG_ARCHIVE}/07-repository.log"

echo "[8/12] Building Bootable x86_64 UEFI Live ISO..."
bash "${SCRIPT_DIR}/build-iso.sh" | tee "${LOG_ARCHIVE}/08-iso-build.log"

echo "[9/12] Inspecting Generated ISO Structure (xorriso)..."
xorriso -indev "${REPO_ROOT}/release/YOHADOS-OS-1.0.0-x86_64.iso" -find / -print 2>/dev/null | tee "${LOG_ARCHIVE}/09-iso-contents.log"

echo "[10/12] Executing Full Pytest + QEMU/KVM UEFI Boot & Virtual-Disk Install QA Matrix..."
pytest "${REPO_ROOT}/tests" -v | tee "${LOG_ARCHIVE}/10-pytest-qa.log"

echo "[11/12] Verifying Release Checksums..."
(cd "${REPO_ROOT}/release" && sha256sum -c SHA256SUMS) | tee "${LOG_ARCHIVE}/11-sha256-verify.log"

echo "[12/12] Archiving CI Run Metadata..."
echo "CI_PIPELINE_COMPLETED_OK at $(date -u +%Y-%m-%dT%H:%M:%SZ)" | tee "${LOG_ARCHIVE}/12-status.txt"
