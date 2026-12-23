# YOHADOS OS — Update & Long-Term Maintenance Guide (`UPDATE_GUIDE.md`)

**Status:** `IMPLEMENTED`

---

## 1. Update Architecture & Channels

YOHADOS OS delivers signed updates through `ypm` and the graphical **YOHADOS Software Center** / **Update Manager** across prioritized channels:
- **`security-updates` (`priority = 5`):** Highest priority; delivers CVE fixes, firewall/sysctl updates (`yohados-security-baseline`), and critical patches without waiting for feature releases.
- **`stable` (`priority = 10`):** Standard verified userland, desktop, and kernel updates.
- **`optional` (`priority = 20`):** Optional tools (`yohados-ai`, defensive security auditing kit).
- **`testing` / `development` (`priority = 30 / 40`):** Opt-in QA and bleeding-edge channels.

## 2. Applying Updates Safely

```bash
# 1. Refresh & verify Ed25519 repository metadata (rejects expired or replayed metadata)
ypm sync

# 2. Preview updates without modifying disk
ypm upgrade --dry-run

# 3. Apply verified upgrades (creates pre-upgrade snapshot automatically)
ypm upgrade
```

## 3. Sustainable Upstream Support Lifecycle Policy (Section 27)

- **Linux Kernel:** Tracks upstream `kernel.org` active LTS branch (`Linux 7.3 LTS`, supported upstream through October 2028) while retaining the previous working kernel entry in GRUB for boot fallback.
- **LFS / BLFS Userland:** Synchronized against official `13.1-systemd` errata and security advisories (`https://www.linuxfromscratch.org/lfs/errata/13.1-systemd/`).
- **Honest Maintenance Scope:** YOHADOS OS does not promise multi-year commercial SLA guarantees without dedicated build-farm and mirror funding; security advisories and source rebuild scripts are published openly so any maintainer or user can reproduce signed updates locally.
