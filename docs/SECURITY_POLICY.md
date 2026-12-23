# YOHADOS OS — Security, Cryptography & Privacy Policy (`SECURITY_POLICY.md`)

**Status:** `IMPLEMENTED`

---

## 1. Threat Model

| Threat Actor / Vector | Attack Surface | Implemented Mitigation |
| :--- | :--- | :--- |
| **MITM / Malicious Mirror** | Package downloads & repository metadata | Detached **Ed25519** signatures (`repodata.json.sig` + embedded `SIGNATURE.ed25519` inside `.ypm`), SHA-256 per-archive and per-file digests, pinned repository `key_id`. |
| **Freeze / Replay / Downgrade Attack** | Stale repository metadata or older vulnerable `.ypm` | Monotonic `serial` counter persisted in `/var/lib/ypm/installed.json`, mandatory `expires_at_epoch` freshness check, strict SemVer downgrade rejection by default. |
| **Dependency Confusion** | Lower-priority optional/third-party repo shadowing core package names | Repository `priority` ownership pinning in `ypm-repository`: lower-priority repositories cannot override package names owned by higher-priority official channels. |
| **Malicious Maintainer Script Execution** | Arbitrary root `postinst` shell scripts | `.ypm` v1 format forbids arbitrary root shell scripts; only bounded declarative hooks are permitted. |
| **Network Inbound Intrusion** | Exposed listening ports on public Wi-Fi/LAN | Default-deny inbound `nftables` policy (`security/nftables.conf`), dropping unsolicited IPv4/IPv6 inbound connections while permitting outbound & DHCP/ICMPv6 NDP. |
| **Local Privilege Escalation** | Kernel pointers, `ptrace`, symlink races, SUID abuse | `99-yohados-hardening.conf` (`kptr_restrict=2`, `dmesg_restrict=1`, `yama.ptrace_scope=1`, `unprivileged_bpf_disabled=1`, `protected_symlinks=1`, `suid_dumpable=0`), daily non-root UID 1000 user, `AppArmor` LSM + `systemd` service sandboxing. |
| **Physical Device Theft** | Offline disk extraction | Optional `LUKS2` (`cryptsetup` with `argon2id`) full-disk encryption; recovery passphrases are NEVER stored in plaintext on disk. |
| **Undisclosed Telemetry / AI Data Exfiltration** | Background daemons or cloud AI calls | **Zero telemetry policy.** Base OS includes zero analytics daemons; optional `yohados-ai` binds strictly to `127.0.0.1` and requires `--confirm HUMAN_CONFIRMED` for allowlisted commands. |

---

## 2. Secure Boot & Key Management Strategy

- **Current Status:** `PLANNED / PARTIALLY IMPLEMENTED` (`OVMF_CODE.secboot.4m.fd` available in QA environment; UEFI `BOOTX64.EFI` standalone bootloader implemented, while Microsoft/shim UEFI CA signing and Machine Owner Key `MOK` enrollment remain `NOT TESTED` and therefore Secure Boot must remain disabled or use custom enrolled keys until full shim/sbsigntools validation passes).
- **Repository Signing Keys:** Ephemeral build signing private keys reside exclusively in `/opt/yohados-build/keys/private` (`0700` dir, `0600` file) outside the Git tree; `scripts/secret-scan.py` blocks any `.key`/`.pem`/`.priv` commit. Production releases require an air-gapped root offline Ed25519 key certifying short-lived online channel subkeys.
