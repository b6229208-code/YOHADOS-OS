# YOHADOS OS — Long-Term Maintenance, Mirror & Incident Response Policy (`MAINTENANCE_POLICY.md`)

**Status:** `IMPLEMENTED`

---

## 1. Upstream Lifecycle Alignment

- **Linux Kernel:** Tracks active `kernel.org` LTS series (`Linux 7.3 LTS`, upstream EOL October 2028). Point releases (`7.3.x`) are built and staged in `testing` before promotion to `stable`.
- **Base System & Libraries:** Synchronized with official **LFS `13.1-systemd`** and **BLFS `13.1-systemd`** security advisories.
- **No Unbacked Lifecycle Claims:** YOHADOS OS makes zero false claim of 5–10 year enterprise support without funded infrastructure; support tracks active open-source maintainer capacity and reproducible local rebuild scripts.

## 2. Repository Hosting, Mirror Synchronization & Backup

- **Atomic Mirror Sync:** Public mirrors must synchronize `packages/*.ypm` **first**, and sync `repodata.json` + `repodata.json.sig` in a second pass (`rsync --delay-updates --delete-after`) so clients never fetch metadata referencing not-yet-uploaded packages.
- **Health Checks:** `python3 repository/tools/repo_manager.py health-check` validates signature SHA-256 bindings, metadata freshness (`expires_at_epoch`), and every `.ypm` file digest.
- **Snapshots & Backups:** Before promoting any channel update, run `repo_manager.py snapshot --label <tag>` to archive signed `repodata.json` + `repodata.json.sig` under `repository/metadata/snapshots/`.

## 3. Signing Key Compromise & Incident Response

1. Immediately publish a security advisory in GitHub Security Advisories & `SECURITY.md`.
2. Revoke the compromised channel key ID by shipping an updated `yohados-base` keyring package signed by an uncompromised offline root/recovery key.
3. Increment the repository `serial` monotonically (`serial_new > serial_compromised`) and re-sign all verified `.ypm` packages from clean, reproducible builds.
