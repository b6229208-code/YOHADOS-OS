# Security Policy (`SECURITY.md`)

## Supported Versions

| Version | Channel | Security Support Status |
| :--- | :--- | :--- |
| `1.0.0-dev` | `development` / `testing` | Active engineering development (Pre-1.0 Release) |
| `1.0.x` | `stable` / `security-updates` | Planned upon passing all Section 28 Release Gates |

## Reporting a Vulnerability

**Do NOT open a public GitHub issue for undisclosed security vulnerabilities** affecting privilege boundaries, YPM signature verification, Secure Boot/LUKS2 handling, firewall rules, or default systemd services.

1. Use **GitHub Private Vulnerability Reporting** (`Security -> Advisories -> Report a vulnerability`) once the public repository is live, or contact the maintainers via PGP-encrypted security mail (`security@yohados.org`).
2. Provide:
   - Affected component (`ypm`, `yohados-installer`, kernel config, `nftables`, desktop session, etc.)
   - Exact reproduction steps in QEMU/KVM or chroot
   - Impact assessment (privilege escalation, signature bypass, network exposure, data loss)

## Response & Patch SLA Policy

- **Acknowledgment:** Within 48 hours of receipt.
- **Triage & Severity Classification (CVSS v4.0):** Within 5 business days.
- **Critical Fixes (`security-updates` channel):** Signed `.ypm` update + advisory issued prior to coordinated disclosure.
- **Key Compromise Procedure:** Documented in [`docs/SECURITY_POLICY.md`](docs/SECURITY_POLICY.md) (root offline revocation + rotated repository signing subkey).
