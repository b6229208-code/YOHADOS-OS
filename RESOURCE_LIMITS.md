# YOHADOS OS — RESOURCE LIMITS & SAFE PARALLELISM POLICY (`RESOURCE_LIMITS.md`)

**Status:** `IMPLEMENTED AND TESTED`  
**Enforced By:** `scripts/resource_guard.py` and `scripts/resource-monitor.sh`

---

## 1. Measured Resource Envelope

| Resource | Physical Host Limit | WSL2 Linux Build Limit | Available at Audit | Hard Safety Floor |
| :--- | :--- | :--- | :--- | :--- |
| **CPU Logical Threads** | 12 (`Ryzen 5 9600X`) | 12 | 12 | Reserve >= 2 threads for host responsiveness |
| **RAM** | 15,528 MB | 7,475 MiB (`7.3 GiB`) | 6,963 MiB (`6.8 GiB` in WSL2; `1.4 GB` free on Windows host) | **Abort/Pause below `900 MiB` `MemAvailable`** |
| **Swap** | Windows Pagefile (`32.9 GB` max) | 2,048 MiB (`/dev/sdc`) | 2,048 MiB | Warn if swap usage > `1,024 MiB` |
| **Disk Free Space** | `384.96 GB` (`358.5 GiB`) on `C:\` | `358.5 GiB` physical backing `/dev/sdd` | `358.5 GiB` | **Abort builds below `25.0 GiB` free** |
| **`/tmp` (`tmpfs`)** | Backed by WSL2 RAM | `3.7 GiB` | `3.7 GiB` | Never extract large tarballs or build ISOs in `/tmp`; use `/opt/yohados-build/tmp` on `ext4` |

---

## 2. Safe Build Parallelism Calculation

Why `-j12` is **UNSAFE** on this host:
- Although the AMD Ryzen 5 9600X provides 12 logical threads, WSL2 is capped at `7.3 GiB` RAM (and the Windows 11 host currently has high memory pressure with `~1.4 GB` free physical RAM).
- Modern C++20 (`Qt 6 / QML`), Rust (`cargo`), GCC bootstrap, and LTO linker jobs consume **`900 MiB – 1,600 MiB` RAM per worker**.
- Running 12 concurrent compiler/linker jobs would require `11–18 GiB` RAM, triggering the Linux OOM killer or thrashing Windows virtual memory.

### Dynamic Parallelism Tiers (`scripts/resource_guard.py`)

| Available Linux RAM (`MemAvailable`) | Free Physical Disk | Assigned `MAKEFLAGS` / `CARGO_BUILD_JOBS` / `CMAKE_BUILD_PARALLEL_LEVEL` | Action |
| :--- | :--- | :--- | :--- |
| **`>= 4,500 MiB`** | `>= 25 GiB` | **`-j4`** (max `4` parallel jobs; linker jobs capped at `2`) | Normal safe execution |
| **`2,500 – 4,499 MiB`** | `>= 25 GiB` | **`-j2`** | Throttled execution |
| **`900 – 2,499 MiB`** | `>= 25 GiB` | **`-j1`** | Single-threaded low-memory survival mode |
| **`< 900 MiB`** or **Disk `< 25 GiB`** | Below floor | **`0` (HALT)** | Refuse/pause build cleanly with diagnostic report |

---

## 3. QEMU / KVM Virtual Machine Test Caps

- **Guest RAM per Test VM:** `1,024 MiB` (`-m 1024M`) for console/installer/boot tests; maximum `1,536 MiB` (`-m 1536M`) for graphical live tests.
- **Guest vCPUs per Test VM:** `2` vCPUs (`-smp 2`).
- **Concurrent VMs:** Strictly **`1`** VM at a time; every automated QEMU test runs with an explicit wall-clock timeout and deterministic shutdown (`poweroff` / `kill`) so orphaned VMs never leak host RAM.
- **Disposable Virtual Disk Cap:** `4 GiB – 8 GiB` thin-provisioned (`qcow2` or sparse `raw`) stored in `/opt/yohados-build/vm-disks` and cleaned up or archived after verification.
