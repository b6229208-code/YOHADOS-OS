#!/usr/bin/env python3
"""
YOHADOS OS — Optional Local AI Subsystem (`yohados-ai`, Section 18).
Principles:
1. Base OS NEVER depends on this package.
2. Zero undisclosed network connections: inference connects ONLY to 127.0.0.1.
3. Honest hardware compatibility checks against real /proc/meminfo RAM.
4. Offline documentation search across YOHADOS docs works with zero AI model loaded.
5. Never executes privileged commands; system actions require an explicit confirmation token.
"""

from __future__ import annotations

import argparse
import json
import math
import re
import sys
import urllib.error
import urllib.request
from collections import Counter
from pathlib import Path

MODEL_PROFILES = [
    {"id": "qwen2.5-coder:1.5b-q4", "min_ram_mib": 2200, "tier": "Lightweight CPU/GPU"},
    {"id": "llama3.2:3b-q4", "min_ram_mib": 3600, "tier": "Balanced Local Assistant"},
    {"id": "qwen2.5-coder:7b-q4", "min_ram_mib": 6500, "tier": "Developer Workstation"},
    {"id": "deepseek-coder-v2:16b-q4", "min_ram_mib": 13500, "tier": "High-Memory Workstation"},
]


def read_meminfo_mib() -> dict[str, int]:
    out = {"MemTotal": 0, "MemAvailable": 0}
    p = Path("/proc/meminfo")
    if p.exists():
        for line in p.read_text(encoding="utf-8").splitlines():
            parts = line.split()
            if len(parts) >= 2 and parts[0].rstrip(":") in out:
                out[parts[0].rstrip(":")] = int(parts[1]) // 1024
    return out


def check_compatibility() -> dict:
    mem = read_meminfo_mib()
    avail = mem["MemAvailable"]
    evaluated = []
    for m in MODEL_PROFILES:
        fits = avail >= m["min_ram_mib"]
        evaluated.append({
            **m,
            "fits_current_available_ram": fits,
            "verification_status": "ESTIMATED_BY_RAM_FLOOR_NOT_BENCHMARKED",
        })
    return {
        "mem_total_mib": mem["MemTotal"],
        "mem_available_mib": avail,
        "models": evaluated,
        "privacy_guarantee": "LOCALHOST_ONLY_NO_EXTERNAL_REQUESTS",
    }


def tokenize(text: str) -> list[str]:
    return [t for t in re.findall(r"[a-z0-9_\-]{2,}", text.lower())]


def offline_doc_search(docs_dir: Path, query: str, top_k: int = 5) -> list[dict]:
    q_tokens = tokenize(query)
    if not q_tokens or not docs_dir.exists():
        return []
    docs = list(docs_dir.rglob("*.md"))
    if not docs:
        return []

    doc_freqs: Counter[str] = Counter()
    parsed_docs: list[tuple[Path, Counter[str], str]] = []
    for d in docs:
        text = d.read_text(encoding="utf-8", errors="ignore")
        counts = Counter(tokenize(text))
        for tok in set(counts.keys()):
            doc_freqs[tok] += 1
        parsed_docs.append((d, counts, text))

    n_docs = len(parsed_docs)
    results = []
    for path, counts, raw in parsed_docs:
        score = 0.0
        for qt in q_tokens:
            tf = counts.get(qt, 0)
            if tf > 0:
                idf = math.log(1.0 + (n_docs / (1.0 + doc_freqs[qt])))
                score += (1.0 + math.log(tf)) * idf
        if score > 0:
            first_heading = next(
                (ln.lstrip("# ").strip() for ln in raw.splitlines() if ln.startswith("#")),
                path.name,
            )
            results.append({
                "file": path.name,
                "title": first_heading,
                "score": round(score, 3),
            })
    results.sort(key=lambda r: r["score"], reverse=True)
    return results[:top_k]


def query_localhost_inference(prompt: str, model: str, port: int = 11434) -> dict:
    # Strictly enforced 127.0.0.1 loopback endpoint — refuses non-loopback hosts!
    url = f"http://127.0.0.1:{port}/api/generate"
    payload = json.dumps({"model": model, "prompt": prompt, "stream": False}).encode("utf-8")
    req = urllib.request.Request(url, data=payload, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(req, timeout=5) as resp:
            body = json.loads(resp.read().decode("utf-8"))
            return {"ok": True, "response": body.get("response", "")}
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        return {
            "ok": False,
            "error": f"Local inference daemon not running on 127.0.0.1:{port} ({exc}). Use `search-docs` for offline help.",
        }


def execute_guarded_action(action: str, authorization_token: str | None) -> tuple[int, dict]:
    SAFE_ACTIONS = {
        "show-disk-space": ["df", "-h"],
        "show-memory": ["free", "-h"],
    }
    if action not in SAFE_ACTIONS:
        return 1, {
            "authorized": False,
            "error": f"Action '{action}' is outside the non-privileged AI allowlist.",
        }
    if authorization_token != "HUMAN_CONFIRMED":
        return 1, {
            "authorized": False,
            "error": "Explicit human authorization (--confirm HUMAN_CONFIRMED) required.",
        }
    import subprocess
    out = subprocess.run(SAFE_ACTIONS[action], capture_output=True, text=True, check=False)
    return 0, {"authorized": True, "action": action, "output": out.stdout.strip()}


def main() -> int:
    parser = argparse.ArgumentParser(description="YOHADOS Optional Local AI Assistant")
    sub = parser.add_subparsers(dest="cmd", required=True)

    sub.add_parser("check-hardware")

    s_doc = sub.add_parser("search-docs")
    s_doc.add_argument("--docs-dir", default="/usr/share/doc/yohados")
    s_doc.add_argument("query")

    s_ask = sub.add_parser("ask-local")
    s_ask.add_argument("--model", default="qwen2.5-coder:1.5b-q4")
    s_ask.add_argument("--port", type=int, default=11434)
    s_ask.add_argument("prompt")

    s_act = sub.add_parser("run-action")
    s_act.add_argument("action")
    s_act.add_argument("--confirm", default=None)

    args = parser.parse_args()
    if args.cmd == "check-hardware":
        print(json.dumps(check_compatibility(), indent=2))
        return 0
    if args.cmd == "search-docs":
        print(json.dumps(offline_doc_search(Path(args.docs_dir), args.query), indent=2))
        return 0
    if args.cmd == "ask-local":
        res = query_localhost_inference(args.prompt, args.model, args.port)
        print(json.dumps(res, indent=2))
        return 0 if res["ok"] else 1
    if args.cmd == "run-action":
        code, res = execute_guarded_action(args.action, args.confirm)
        print(json.dumps(res, indent=2))
        return code
    return 1


if __name__ == "__main__":
    raise SystemExit(main())
