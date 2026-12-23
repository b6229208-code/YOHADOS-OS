# Contributing to YOHADOS OS

Thank you for contributing to **YOHADOS OS**. Because YOHADOS OS is an operating system distribution where build reproducibility, cryptographic integrity, licensing clarity, and hardware safety are paramount, all contributions follow strict engineering standards.

## Core Contribution Rules

1. **Absolute Truth Policy:** Never claim a hardware device, driver, architecture, or package works unless you attach reproducible test logs (QEMU/KVM serial logs, `pytest`/`cargo test` outputs, or `dmesg`/`lspci` hardware verification).
2. **Third-Party License Hygiene:** Never copy proprietary firmware, closed-source binaries, or incompatible license code into the repository. Document upstream licenses and copyright holders for every new package recipe under `build/recipes/` or `applications/manifests/`.
3. **Zero Secrets / Host Leakage:** Never commit private signing keys (`*.key`, `*.priv`), tokens, passwords, or private host logs. Run `./scripts/secret-scan.py` prior to submitting any Pull Request.
4. **Safe Storage Testing:** Installer and filesystem tests MUST only use file-backed virtual disks (`qemu-img`) — never hardcode `/dev/sdX` or `/dev/nvmeXnY` paths in tests.

## Local Verification Before Opening a Pull Request

```bash
./scripts/secret-scan.py
cargo test --manifest-path package-manager/Cargo.toml
shellcheck scripts/*.sh
pytest tests/ -v
```
