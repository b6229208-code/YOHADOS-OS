# YOHADOS OS — Automated Quality Assurance & Test Plan (`TEST_PLAN.md`)

**Status:** `IMPLEMENTED AND TESTED`

---

## 1. Test Frameworks & Verification Tooling

| Layer | Framework / Tool | Target Scope |
| :--- | :--- | :--- |
| **Package Manager & Cryptography** | `cargo test` (`ypm_integration.rs`) | All 13 Section 11 scenarios: fresh install, dependency graph, missing/conflicting deps, removal, autoremove, upgrade, downgrade rejection, Ed25519 signature tampering/expiry/replay, corrupted `.ypm`, interrupted download, interrupted transaction `recover`, `rollback`, offline signed install, bit-for-bit reproducibility. |
| **Qt 6 / QML Desktop & Installer** | `CTest` / `QtTest` + `--smoke-test` (`QT_QPA_PLATFORM=offscreen`) | `/proc` & `/sys` telemetry accuracy, honest unavailable-sensor reporting, persistent JSON settings, English/Arabic RTL switching, physical-disk safety lock, QML scene instantiation of Shell, Software Center, Utilities, and Installer. |
| **Shell Static Analysis** | `ShellCheck` | `scripts/*.sh` and `desktop/compositor/yohados-session` POSIX/Bash safety. |
| **Security & Pre-Publish Hygiene** | `pytest` + `nft -c` + `yohados_security_audit.py` + `secret-scan.py` | Kernel `nftables` ruleset compilation, `/etc/shadow` `0600` & world-writable file checks, installer `/dev/*` block-device refusal, zero leaked keys/tokens. |
| **UEFI Live & Installed Boot QA** | `pytest` + `qemu-system-x86_64 -enable-kvm` + `edk2-ovmf` (`OVMF_CODE.4m.fd`) | 1) Live ISO UEFI boot -> SquashFS+OverlayFS -> YPM repo sync & install inside VM -> non-root `uid=1000` check -> clean poweroff. 2) GPT + UEFI ESP + `ext4` virtual disk install & independent UEFI boot. 3) GPT + UEFI ESP + `Btrfs` virtual disk install & independent UEFI boot. |

---

## 2. Classification Rule

Per **Section 3 (Absolute Truth Policy)** and **Section 23**:
- Every test actually executed with captured log output is recorded as `IMPLEMENTED AND TESTED` (or `FAILED` if non-zero).
- Any test requiring physical bare-metal Wi-Fi, Bluetooth audio hardware, multi-monitor DisplayPort hotplugging, suspend-to-RAM S3/s2idle silicon, Intel Mac T2, or Apple Silicon M1–M4 hardware not physically connected to the QEMU/WSL2 runner MUST remain explicitly classified as `NOT TESTED`.
