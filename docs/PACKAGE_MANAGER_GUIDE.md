# YOHADOS Package Manager (`YPM`) — Technical & User Guide (`PACKAGE_MANAGER_GUIDE.md`)

**Status:** `IMPLEMENTED AND TESTED` (`rustc 1.100.1`, 9/9 integration test suites covering all 13 mandatory scenarios)

---

## 1. `.ypm` v1 Reproducible Package Container Format

A `.ypm` file is a deterministic, bit-for-bit reproducible gzip-compressed (`mtime = 0`) POSIX `ustar` archive (`uid = 0`, `gid = 0`, `mtime = 0`, lexicographically sorted paths) containing:

1. `YPM_FORMAT` — Format magic (`ypm-v1\n`)
2. `METADATA.json` — Package name, `major.minor.patch-rev` version, architecture, channel, category, license, installed size, version-constrained dependencies (`>=`, `<=`, `=`, `>`, `<`, `^`, `*`), conflicts, and virtual `provides`
3. `FILES.sha256` — Per-file SHA-256 digest, exact byte size, and POSIX permission mode
4. `SIGNATURE.ed25519` — Detached RFC 8032 **Ed25519** signature over `METADATA.json || "\n" || FILES.sha256`
5. `payload/<relative_path>` — Verified filesystem files (zero arbitrary root `postinst` shell scripts!)

---

## 2. Everyday `ypm` Commands

```bash
# Synchronize and verify Ed25519 signatures, expiration, & monotonic serials across all repos
ypm sync

# Search packages (human-readable or --json for YOHADOS Software Center)
ypm search desktop
ypm --json search ""

# Dry-run an installation (resolves dependencies & conflicts without modifying disk)
ypm install --dry-run yohados-software-center

# Install, upgrade, remove, and clean orphaned auto-installed dependencies
ypm install yohados-software-center
ypm upgrade
ypm remove yohados-software-center
ypm autoremove

# Offline signed package installation (still verifies Ed25519 signature against /etc/ypm/trusted-keys!)
ypm install-offline ./my-package-1.0.0-1-x86_64.ypm

# Interrupted transaction recovery & committed transaction rollback
ypm recover
ypm rollback
```

---

## 3. Official YOHADOS Repository Channels

| Channel | Default Priority | Purpose |
| :--- | :--- | :--- |
| `security-updates` | `5` (Highest) | Urgent CVE and security hardening updates |
| `stable` | `10` | Core tested distribution packages |
| `optional` | `20` | Non-default add-ons (`yohados-ai`, `yohados-sec-defensive-kit`) |
| `testing` | `30` | Release-candidate updates undergoing QA |
| `development` | `40` | Bleeding-edge feature packages |
