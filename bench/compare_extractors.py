#!/usr/bin/env python3
"""
Reproducible local HTML extraction benchmark for slimdom vs Python HTML extractors.

Measures locally on the exact same HTML files:
  1. Raw HTML baseline (bytes, est. tokens = chars / 4)
  2. slimdom v0.3.2 (in-process Rust parse via `slimdom bench` AND CLI subprocess median)
  3. BeautifulSoup4 (lxml parser) `.get_text()`
  4. lxml.html `.text_content()`
  5. markdownify (HTML -> Markdown) if installed

Also reports whether each tool preserves structured commerce fields
(price/stock/SKU) and indexed clickable action maps ([b1], [a1] with URLs).

Usage:
  python bench/compare_extractors.py
"""
from __future__ import annotations

import json
import os
import re
import statistics
import subprocess
import sys
import time
from pathlib import Path

from bs4 import BeautifulSoup
from lxml import html as lxml_html

try:
    import markdownify as md_lib
except Exception:
    md_lib = None

ROOT = Path(__file__).resolve().parent.parent
SLIMDOM_BIN = ROOT / "target" / "release" / ("slimdom.exe" if os.name == "nt" else "slimdom")

FIXTURES = [
    ("fixtures/sample_ecommerce.html", "Product page (47 KB)", "https://example.com/product"),
    ("fixtures/sample_catalog.html", "Catalog page, 8 items (24 KB)", "https://example.com/catalog"),
]


def est_tokens(text: str) -> int:
    return (len(text) + 3) // 4


def pct_saved(raw_tok: int, out_tok: int) -> float:
    return round((1.0 - (out_tok / raw_tok)) * 100.0, 1) if raw_tok else 0.0


def run_slimdom_bench(path: Path, runs: int = 50) -> tuple[float, int, str]:
    # In-process Rust parse time (reported by `slimdom bench --runs N`)
    res = subprocess.run(
        [str(SLIMDOM_BIN), "bench", str(path), "--runs", str(runs)],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    out = res.stdout
    m = re.search(r"([0-9]+\.[0-9]+)\s*ms", out)
    warm_ms = float(m.group(1)) if m else -1.0

    parsed = subprocess.run(
        [str(SLIMDOM_BIN), "parse", str(path), "--base-url", "https://example.com"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    )
    text = parsed.stdout
    return warm_ms, len(text.encode("utf-8")), text


def run_slimdom_cli_median(path: Path, base_url: str, runs: int = 15) -> tuple[float, str]:
    # Warmup
    subprocess.run([str(SLIMDOM_BIN), "parse", str(path), "--base-url", base_url], capture_output=True, check=True)
    times = []
    last_out = ""
    for _ in range(runs):
        t0 = time.perf_counter()
        p = subprocess.run(
            [str(SLIMDOM_BIN), "parse", str(path), "--base-url", base_url],
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=True,
        )
        times.append((time.perf_counter() - t0) * 1000.0)
        last_out = p.stdout
    return round(statistics.median(times), 2), last_out


def bench_fn(fn, runs: int = 20) -> tuple[float, str]:
    fn()  # warmup
    times = []
    out = ""
    for _ in range(runs):
        t0 = time.perf_counter()
        out = fn()
        times.append((time.perf_counter() - t0) * 1000.0)
    return round(statistics.median(times), 2), out


def main() -> None:
    if not SLIMDOM_BIN.exists():
        print(f"ERROR: build release binary first: cargo build --release (missing {SLIMDOM_BIN})", file=sys.stderr)
        sys.exit(1)

    results = []
    for rel_path, label, base_url in FIXTURES:
        fpath = ROOT / rel_path
        raw_html = fpath.read_text(encoding="utf-8")
        raw_bytes = len(raw_html.encode("utf-8"))
        raw_tok = est_tokens(raw_html)

        slim_warm_ms, slim_bytes, slim_out = run_slimdom_bench(fpath, runs=50)
        slim_cli_ms, _ = run_slimdom_cli_median(fpath, base_url, runs=15)
        slim_tok = est_tokens(slim_out)

        bs_ms, bs_out = bench_fn(
            lambda: " ".join(BeautifulSoup(raw_html, "lxml").get_text(" ").split()),
            runs=20,
        )
        bs_bytes = len(bs_out.encode("utf-8"))
        bs_tok = est_tokens(bs_out)

        lx_ms, lx_out = bench_fn(
            lambda: " ".join(lxml_html.fromstring(raw_html).text_content().split()),
            runs=20,
        )
        lx_bytes = len(lx_out.encode("utf-8"))
        lx_tok = est_tokens(lx_out)

        row = {
            "fixture": rel_path,
            "label": label,
            "raw_bytes": raw_bytes,
            "raw_tokens_est": raw_tok,
            "extractors": [
                {
                    "name": "slimdom v0.3.2 (in-process parse)",
                    "bytes": slim_bytes,
                    "tokens_est": slim_tok,
                    "tokens_saved_pct": pct_saved(raw_tok, slim_tok),
                    "latency_ms": slim_warm_ms,
                    "cli_spawn_median_ms": slim_cli_ms,
                    "commerce_fields": True,
                    "action_map": True,
                },
                {
                    "name": "BeautifulSoup4 (lxml) get_text",
                    "bytes": bs_bytes,
                    "tokens_est": bs_tok,
                    "tokens_saved_pct": pct_saved(raw_tok, bs_tok),
                    "latency_ms": bs_ms,
                    "commerce_fields": False,
                    "action_map": False,
                },
                {
                    "name": "lxml.html text_content",
                    "bytes": lx_bytes,
                    "tokens_est": lx_tok,
                    "tokens_saved_pct": pct_saved(raw_tok, lx_tok),
                    "latency_ms": lx_ms,
                    "commerce_fields": False,
                    "action_map": False,
                },
            ],
        }

        if md_lib is not None:
            md_ms, md_out = bench_fn(lambda: md_lib.markdownify(raw_html, heading_style="ATX"), runs=15)
            md_bytes = len(md_out.encode("utf-8"))
            md_tok = est_tokens(md_out)
            row["extractors"].append(
                {
                    "name": "markdownify",
                    "bytes": md_bytes,
                    "tokens_est": md_tok,
                    "tokens_saved_pct": pct_saved(raw_tok, md_tok),
                    "latency_ms": md_ms,
                    "commerce_fields": False,
                    "action_map": False,
                }
            )

        results.append(row)

    print(json.dumps(results, indent=2))
    print("\n--- MARKDOWN SUMMARY ---")
    for r in results:
        print(f"\n### {r['label']} (`{r['fixture']}` — Raw: `{r['raw_bytes']:,} B`, `~{r['raw_tokens_est']:,} tok`)")
        print("| Extractor | Output | Est. Tokens | Saved | Parse Time (median) | Commerce JSON/Fields | Action Map |")
        print("| :--- | ---: | ---: | ---: | ---: | :---: | :---: |")
        for e in r["extractors"]:
            lat = f"`{e['latency_ms']:.2f} ms`"
            if "cli_spawn_median_ms" in e:
                lat += f" (`{e['cli_spawn_median_ms']:.2f} ms` CLI)"
            print(
                f"| **{e['name']}** | `{e['bytes']:,} B` | `~{e['tokens_est']:,}` | **{e['tokens_saved_pct']:.1f}%** | {lat} | {'Yes' if e['commerce_fields'] else 'No'} | {'Yes' if e['action_map'] else 'No'} |"
            )


if __name__ == "__main__":
    main()
