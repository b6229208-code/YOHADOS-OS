# YOHADOS OS — Desktop Networking Guide (`NETWORKING_GUIDE.md`)

**Status:** `IMPLEMENTED` (VirtIO IPv4 networking & `yohados-netdiag` `IMPLEMENTED AND TESTED`; bare-metal Wi-Fi/Bluetooth `NOT TESTED`)

---

## 1. Networking Architecture

To avoid race conditions between competing daemons (per BLFS `13.1-systemd` best practices):
- **Desktop Connection Daemon:** **NetworkManager (`1.54.0`)** is the single authoritative manager for Ethernet (`r8169`, `e1000e`, `igc`, `virtio_net`) and Wi-Fi (`wpa_supplicant` / `iwd` for WPA2-PSK & WPA3-SAE).
- **`systemd-networkd`:** Explicitly disabled on desktop profiles so NetworkManager controls link state, DHCPv4/v6, SLAAC, routes, and `/etc/resolv.conf`.
- **Bluetooth:** **BlueZ (`5.82`)** paired with **PipeWire + WirePlumber** (`libspa-0.2-bluetooth`) for A2DP/HFP audio routing.
- **Firewall:** **nftables** (`security/nftables.conf`) enforces default-deny inbound filtering while permitting loopback, established sessions, DHCPv4/v6 client replies, and RFC 4890 IPv6 Neighbor Discovery.

---

## 2. Diagnostic Separation (`yohados-netdiag`)

Run `yohados-netdiag --json` (or open **YOHADOS Utilities -> Network Manager**) to isolate failures across four independent layers:
1. **Layer 1/2 Interface State:** `/sys/class/net/<iface>/operstate` (`up` vs `down` / missing firmware).
2. **Layer 3 Routing & Gateway:** `ipv4_default_route_present` and `ipv6_routes` (identifies missing DHCP lease or static gateway misconfiguration).
3. **DNS Resolution:** Independent `getaddrinfo` probe + `/etc/resolv.conf` inspection (distinguishes pure DNS failure from general IP outage).
4. **Firewall Policy:** Verifies `/etc/nftables.conf` integrity (`nft -c -f /etc/nftables.conf`).
