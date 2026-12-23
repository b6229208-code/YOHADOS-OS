#!/usr/bin/env bash
set -euo pipefail

REPO="/mnt/c/Users/PC/.gemini/antigravity/scratch/YOHADOS-OS"
for doc in RELEASE_NOTES.md HARDWARE_COMPATIBILITY.md SECURITY_AUDIT.md TEST_REPORT.md INSTALLATION_GUIDE.md; do
    cp "${REPO}/docs/${doc}" "${REPO}/release/${doc}"
done

python3 "${REPO}/scripts/secret-scan.py"

cd "${REPO}"
git config --global --add safe.directory "${REPO}"
git config user.name "YOHADOS Engineering"
git config user.email "engineering@yohados.org"
git add -A
if ! git diff --cached --quiet; then
    git commit -m "feat: YOHADOS OS 1.0.0-dev foundation, YPM Rust engine, Qt6 suite, signed repos, and KVM UEFI boot-verified ISO"
fi
git tag -f v1.0.0-dev
echo "GIT_HEAD=$(git rev-parse HEAD)"
echo "TRACKED_FILES=$(git ls-files | wc -l)"
