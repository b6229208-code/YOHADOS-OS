from __future__ import annotations

import json
import subprocess
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]


def test_resource_guard_enforces_safe_parallelism() -> None:
    proc = subprocess.run(
        ["python3", str(REPO_ROOT / "scripts/resource_guard.py")],
        capture_output=True,
        text=True,
        check=True,
    )
    data = json.loads(proc.stdout)
    assert data["cpu_threads"] >= 1
    assert data["mem_total_mib"] > 0
    # Must never allow unsafe -j12 on 7.3 GiB WSL2 RAM
    assert 1 <= data["recommended_jobs"] <= 6
    assert data["safe_to_build"] is True


def test_secret_scanner_passes_repo_and_catches_leaks() -> None:
    clean = subprocess.run(
        ["python3", str(REPO_ROOT / "scripts/secret-scan.py")],
        capture_output=True,
        text=True,
    )
    assert clean.returncode == 0, clean.stderr

    # Verify scanner detects a synthetic private key file in an isolated temp dir
    import importlib.util

    spec = importlib.util.spec_from_file_location(
        "secret_scan", REPO_ROOT / "scripts/secret-scan.py"
    )
    assert spec and spec.loader
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)

    with tempfile.TemporaryDirectory() as td:
        tpath = Path(td)
        (tpath / "leaked.key").write_text("dummy", encoding="utf-8")
        issues = mod.scan_repo(tpath)
        assert any("FORBIDDEN_KEY_FILE" in i for i in issues)


def test_localization_en_and_ar_rtl_parity() -> None:
    en = json.loads((REPO_ROOT / "localization/en/strings.json").read_text(encoding="utf-8"))
    ar = json.loads((REPO_ROOT / "localization/ar/strings.json").read_text(encoding="utf-8"))
    assert en["direction"] == "LTR"
    assert ar["direction"] == "RTL"
    for section in ("desktop", "software_center", "installer"):
        assert set(en[section].keys()) == set(ar[section].keys())


def test_optional_local_ai_offline_search_and_permission_gate() -> None:
    hw = subprocess.run(
        ["python3", str(REPO_ROOT / "ai/yohados_ai.py"), "check-hardware"],
        capture_output=True,
        text=True,
        check=True,
    )
    hw_data = json.loads(hw.stdout)
    assert hw_data["privacy_guarantee"] == "LOCALHOST_ONLY_NO_EXTERNAL_REQUESTS"

    search = subprocess.run(
        [
            "python3",
            str(REPO_ROOT / "ai/yohados_ai.py"),
            "search-docs",
            "--docs-dir",
            str(REPO_ROOT / "docs"),
            "Wayland YPM architecture",
        ],
        capture_output=True,
        text=True,
        check=True,
    )
    results = json.loads(search.stdout)
    assert len(results) >= 1

    # Unconfirmed action MUST be denied
    denied = subprocess.run(
        ["python3", str(REPO_ROOT / "ai/yohados_ai.py"), "run-action", "show-memory"],
        capture_output=True,
        text=True,
    )
    assert denied.returncode != 0
    assert json.loads(denied.stdout)["authorized"] is False


def test_network_diagnostics_json_mode() -> None:
    proc = subprocess.run(
        ["bash", str(REPO_ROOT / "scripts/yohados-netdiag.sh"), "--json"],
        capture_output=True,
        text=True,
        check=True,
    )
    data = json.loads(proc.stdout)
    assert isinstance(data["interfaces"], list)
    assert len(data["interfaces"]) >= 1
    assert "dns_resolution_ok" in data
