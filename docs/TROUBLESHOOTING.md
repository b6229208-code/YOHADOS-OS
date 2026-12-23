# YOHADOS OS — Troubleshooting Guide (`TROUBLESHOOTING.md`)

---

## 1. Boot & UEFI Issues

- **VM boots into UEFI Interactive Shell instead of GRUB:**
  Verify `OVMF_CODE.4m.fd` and a writable copy of `OVMF_VARS.4m.fd` are attached as `pflash` drives, and Secure Boot is not using `OVMF_CODE.secboot.4m.fd` with enforced Microsoft-only keys.
- **Root filesystem not found (`switch_root` drops to rescue shell):**
  Inspect `/proc/cmdline` (`root=/dev/vda2 rootfstype=btrfs` or `ext4`) and check `blkid` inside the initramfs rescue shell to confirm block device naming (`vda2` vs `nvme0n1p2` vs `sda2`).

## 2. Package Manager (`YPM`) Errors

- **`Interrupted transaction detected in journal! Run ypm recover`:**
  A prior transaction terminated abnormally. Run `ypm recover` to restore the pre-transaction snapshot.
- **`Repository metadata expired` or `trust check failed`:**
  Verify system UTC clock (`date -u`) is accurate and `/etc/ypm/trusted-keys/*.pub` matches the repository's Ed25519 key ID. Never bypass signature verification.

## 3. Networking & DNS

- Run `yohados-netdiag --json`:
  - If `ipv4_default_route_present` is `false`: DHCP lease or static gateway failed (`nmcli device status`).
  - If `ipv4_default_route_present` is `true` and `dns_resolution_ok` is `false`: Inspect `/etc/resolv.conf` nameservers.

## 4. Build Host Memory Exhaustion

- Always wrap builds with `./scripts/resource-monitor.sh <command>`. On 7–8 GiB RAM Linux hosts, never override `MAKEFLAGS` above `-j4`.
