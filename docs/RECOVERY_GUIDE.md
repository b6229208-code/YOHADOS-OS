# YOHADOS OS — System Recovery & Rollback Guide (`RECOVERY_GUIDE.md`)

**Status:** `IMPLEMENTED AND TESTED` (YPM transaction recovery & rollback tested; GRUB recovery boot entries configured)

---

## 1. Interrupted Package Transaction Recovery (`ypm recover`)

If power loss, process termination, or storage exhaustion interrupts a `ypm` installation or upgrade mid-transaction:
1. `ypm` preserves an active journal at `/var/lib/ypm/journal/active_tx.json` (`state: InProgress`) and refuses new mutating operations until recovery completes.
2. Run:
   ```bash
   ypm recover
   ```
3. `ypm` deletes any partially written new files recorded in the journal, restores backed-up files from `/var/lib/ypm/snapshots/<tx_id>/files/`, restores `/var/lib/ypm/installed.json`, and marks the transaction `RolledBack`.

---

## 2. Rolling Back a Bad Upgrade (`ypm rollback`)

Every committed `ypm` transaction snapshots replaced files and database state under `/var/lib/ypm/snapshots/<tx_id>/`:
```bash
# Roll back the most recent committed transaction
ypm rollback

# Or roll back a specific transaction ID from /var/lib/ypm/transactions.jsonl
ypm rollback tx-1800000010-0002
```
*(Note: Per Section 16 Absolute Truth Policy, `ypm` file-snapshot rollback is transactional and crash-recoverable, not a full immutable OSTree-style atomic root image swap. On `Btrfs` installations, pairing `ypm` with `@snapshots` Btrfs subvolumes provides filesystem-level root snapshots.)*

---

## 3. Boot & Filesystem Failure Recovery

1. **GRUB Recovery Entry:** Select `YOHADOS OS 1.0.0 Recovery Mode` in the UEFI GRUB menu (or boot `YOHADOS-OS-1.0.0-x86_64.iso` into `Recovery Console (Read-Only Safe Mode)`).
2. **ext4 Repair (Unmounted):** `e2fsck -f /dev/<root_partition>`
3. **Btrfs Scrub & Check:** `btrfs scrub start /` (mounted) or `btrfs check --readonly /dev/<root_partition>` (unmounted — never pass `--repair` without taking a backup first).
4. **LUKS2 Warning:** If you enabled LUKS2 encryption during installation, recovery requires your user passphrase; YOHADOS OS never stores plaintext recovery keys on disk.
