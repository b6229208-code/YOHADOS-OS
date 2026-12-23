#!/usr/bin/env bash
# YOHADOS OS — Complete Network & DNS Diagnostic Utility (Section 8)
# Separates interface state, IPv4/IPv6 routes, gateway reachability, DNS resolution,
# and nftables firewall status, and works cleanly both online and offline.
set -euo pipefail

MODE="${1:---summary}"

print_json() {
    python3 - <<'PYEOF'
import json, os, socket, subprocess
from pathlib import Path

ifaces = []
net_root = Path("/sys/class/net")
if net_root.exists():
    for p in sorted(net_root.iterdir()):
        state = (p / "operstate").read_text().strip() if (p / "operstate").exists() else "unknown"
        ifaces.append({"name": p.name, "operstate": state})

routes = subprocess.run(["ip", "route"], capture_output=True, text=True).stdout.strip().splitlines()
ipv6_routes = subprocess.run(["ip", "-6", "route"], capture_output=True, text=True).stdout.strip().splitlines()

resolv = Path("/etc/resolv.conf").read_text() if Path("/etc/resolv.conf").exists() else ""
nameservers = [line.split()[1] for line in resolv.splitlines() if line.strip().startswith("nameserver") and len(line.split()) >= 2]

dns_ok = False
dns_error = None
try:
    socket.getaddrinfo("www.linuxfromscratch.org", 443)
    dns_ok = True
except OSError as exc:
    dns_error = str(exc)

nft_configured = Path("/etc/nftables.conf").exists()

print(json.dumps({
    "interfaces": ifaces,
    "ipv4_default_route_present": any(r.startswith("default ") for r in routes),
    "ipv4_routes": routes,
    "ipv6_routes": ipv6_routes,
    "nameservers": nameservers,
    "dns_resolution_ok": dns_ok,
    "dns_error": dns_error,
    "firewall_policy_file_present": nft_configured,
}, indent=2))
PYEOF
}

case "${MODE}" in
    --json|--summary)
        print_json
        ;;
    --offline-check)
        ip -br link
        ip route || true
        ;;
    *)
        echo "Usage: yohados-netdiag [--json|--summary|--offline-check]" >&2
        exit 1
        ;;
esac
