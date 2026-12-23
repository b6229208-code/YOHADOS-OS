#!/usr/bin/env bash
# YOHADOS OS — Official Multi-Channel Signed Repository Builder
# Uses compiled `ypm` binary to package real artifacts and sign all 5 channels.
# Private signing key is stored EXCLUSIVELY in /opt/yohados-build/keys/private (never in Git).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_ROOT="/opt/yohados-build"
YPM_BIN="${BUILD_ROOT}/ypm-build/release/ypm"
KEY_PRIV_DIR="${BUILD_ROOT}/keys/private"
KEY_PUB_DIR="${REPO_ROOT}/repository/signing"
STAGE_ROOT="${BUILD_ROOT}/pkg-staging"

if [[ ! -x "${YPM_BIN}" ]]; then
    echo "ERROR: Compiled ypm binary not found at ${YPM_BIN}" >&2
    exit 1
fi

mkdir -p "${KEY_PRIV_DIR}" "${KEY_PUB_DIR}" "${STAGE_ROOT}"
chmod 700 "${KEY_PRIV_DIR}"

PRIV_KEY="${KEY_PRIV_DIR}/yohados-repo-ed25519.key"
PUB_TEMP="${KEY_PRIV_DIR}/yohados-repo-ed25519.pub"

if [[ ! -f "${PRIV_KEY}" ]]; then
    "${YPM_BIN}" keygen \
        --role "yohados-official-repository-2026" \
        --secret-out "${PRIV_KEY}" \
        --public-out "${PUB_TEMP}"
fi

KEY_ID="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["key_id"])' "${PUB_TEMP}")"
rm -f "${KEY_PUB_DIR}"/*.pub
cp "${PUB_TEMP}" "${KEY_PUB_DIR}/${KEY_ID}.pub"
echo "Using trusted repository Ed25519 key: ${KEY_ID}"

# Wipe previous staged .ypm files cleanly
for ch in stable testing development security-updates optional; do
    mkdir -p "${REPO_ROOT}/repository/channels/${ch}/packages"
    rm -f "${REPO_ROOT}/repository/channels/${ch}/packages"/*.ypm
done

# Build every official package from real compiled binaries & configuration files
python3 - "${REPO_ROOT}" "${BUILD_ROOT}" "${YPM_BIN}" "${PRIV_KEY}" <<'PYEOF'
import json
import os
import shutil
import stat
import subprocess
import sys
from pathlib import Path

repo_root = Path(sys.argv[1])
build_root = Path(sys.argv[2])
ypm_bin = Path(sys.argv[3])
priv_key = Path(sys.argv[4])

manifest = json.loads((repo_root / "repository/manifests/official-packages.json").read_text())
desktop_bin_dir = build_root / "desktop-build/bin"

for pkg in manifest["packages"]:
    name = pkg["name"]
    ver = pkg["version"]
    ch = pkg["channel"]
    stage = build_root / "pkg-staging" / f"{name}-{ver}"
    if stage.exists():
        shutil.rmtree(stage)
    payload = stage / "payload"
    payload.mkdir(parents=True, exist_ok=True)

    # Populate real files per package
    if name == "yohados-base":
        etc = payload / "etc"
        etc.mkdir(parents=True, exist_ok=True)
        (etc / "os-release").write_text(
            'NAME="YOHADOS OS"\n'
            'VERSION="1.0.0 (Aurora)"\n'
            'ID=yohados\n'
            'VERSION_ID="1.0.0"\n'
            'PRETTY_NAME="YOHADOS OS 1.0.0"\n'
            'HOME_URL="https://github.com/YOHADOS-OS/YOHADOS-OS"\n'
            'BUG_REPORT_URL="https://github.com/YOHADOS-OS/YOHADOS-OS/issues"\n'
        )
        (etc / "hostname").write_text("yohados\n")
    elif name == "ypm":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(ypm_bin, bindir / "ypm")
        os.chmod(bindir / "ypm", 0o755)
    elif name == "yohados-desktop-shell":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        if (desktop_bin_dir / "yohados-shell").exists():
            shutil.copy2(desktop_bin_dir / "yohados-shell", bindir / "yohados-shell")
            os.chmod(bindir / "yohados-shell", 0o755)
        sess = payload / "usr/share/wayland-sessions"
        sess.mkdir(parents=True, exist_ok=True)
        (sess / "yohados.desktop").write_text(
            "[Desktop Entry]\nName=YOHADOS Desktop (Wayland)\n"
            "Comment=YOHADOS Wayland Session\nExec=/usr/bin/yohados-session\nType=Application\n"
        )
    elif name == "yohados-software-center":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        if (desktop_bin_dir / "yohados-software-center").exists():
            shutil.copy2(desktop_bin_dir / "yohados-software-center", bindir / "yohados-software-center")
            os.chmod(bindir / "yohados-software-center", 0o755)
        apps = payload / "usr/share/applications"
        apps.mkdir(parents=True, exist_ok=True)
        (apps / "yohados-software-center.desktop").write_text(
            "[Desktop Entry]\nName=YOHADOS Software Center\nName[ar]=مركز برامج يوهادوس\n"
            "Exec=/usr/bin/yohados-software-center\nType=Application\nCategories=System;PackageManager;\n"
        )
    elif name == "yohados-system-utilities":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        if (desktop_bin_dir / "yohados-utilities").exists():
            shutil.copy2(desktop_bin_dir / "yohados-utilities", bindir / "yohados-utilities")
            os.chmod(bindir / "yohados-utilities", 0o755)
        shutil.copy2(repo_root / "scripts/yohados-netdiag.sh", bindir / "yohados-netdiag")
        os.chmod(bindir / "yohados-netdiag", 0o755)
    elif name == "yohados-installer":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        if (desktop_bin_dir / "yohados-installer").exists():
            shutil.copy2(desktop_bin_dir / "yohados-installer", bindir / "yohados-installer")
            os.chmod(bindir / "yohados-installer", 0o755)
        shutil.copy2(repo_root / "installer/backend/yohados_install_backend.py", bindir / "yohados-install-backend")
        os.chmod(bindir / "yohados-install-backend", 0o755)
    elif name == "yohados-security-baseline":
        etc = payload / "etc"
        (etc / "sysctl.d").mkdir(parents=True, exist_ok=True)
        shutil.copy2(repo_root / "security/nftables.conf", etc / "nftables.conf")
        shutil.copy2(repo_root / "security/99-yohados-hardening.conf", etc / "sysctl.d/99-yohados-hardening.conf")
    elif name == "yohados-ai":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(repo_root / "ai/yohados_ai.py", bindir / "yohados-ai")
        os.chmod(bindir / "yohados-ai", 0o755)
    elif name == "yohados-sec-defensive-kit":
        bindir = payload / "usr/bin"
        bindir.mkdir(parents=True, exist_ok=True)
        shutil.copy2(repo_root / "security/yohados_security_audit.py", bindir / "yohados-sec-audit")
        os.chmod(bindir / "yohados-sec-audit", 0o755)
    else:
        docdir = payload / "usr/share/yohados/profiles"
        docdir.mkdir(parents=True, exist_ok=True)
        (docdir / f"{name}.json").write_text(json.dumps(pkg, indent=2) + "\n")

    meta_obj = {
        "name": name,
        "version": ver,
        "architecture": "x86_64",
        "channel": ch,
        "category": pkg["category"],
        "summary": pkg["summary"],
        "description": pkg["description"],
        "license": pkg["license"],
        "installed_size": 0,
        "dependencies": pkg["dependencies"],
        "conflicts": pkg["conflicts"],
        "provides": pkg["provides"],
        "declarative_hooks": []
    }
    meta_file = stage / "metadata.json"
    meta_file.write_text(json.dumps(meta_obj, indent=2))

    # Build .ypm onto native ext4 staging first, then copy to repository channel
    stage_ypm = build_root / "repo" / f"{name}-{ver}-x86_64.ypm"
    stage_ypm.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            str(ypm_bin),
            "build-pkg",
            "--metadata", str(meta_file),
            "--payload-dir", str(payload),
            "--secret-key-file", str(priv_key),
            "--output", str(stage_ypm),
        ],
        check=True,
    )
    out_ypm = repo_root / "repository/channels" / ch / "packages" / f"{name}-{ver}-x86_64.ypm"
    shutil.copy2(stage_ypm, out_ypm)
PYEOF

# Index and sign all 5 channels
for ch in stable testing development security-updates optional; do
    "${YPM_BIN}" repo-index \
        --repo-dir "${REPO_ROOT}/repository/channels/${ch}" \
        --repo-name "yohados-${ch}" \
        --channel "${ch}" \
        --arch "x86_64" \
        --serial 1 \
        --validity-secs 15552000 \
        --secret-key-file "${PRIV_KEY}" \
        --keyring-dir "${KEY_PUB_DIR}"
done

python3 "${REPO_ROOT}/repository/tools/repo_manager.py" --repo-root "${REPO_ROOT}/repository" health-check
python3 "${REPO_ROOT}/repository/tools/repo_manager.py" --repo-root "${REPO_ROOT}/repository" snapshot --label "1.0.0-dev-baseline"
