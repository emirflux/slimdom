<div align="center">

<p><strong>English</strong> · <a href="README.zh-CN.md">简体中文</a> · <a href="https://ornitorank.me?utm_source=github&utm_medium=slimdom">OrnitoRank</a></p>

# slimdom

**Single 3.20 MB Rust CLI & MCP server that compresses bloated HTML by 90%–97% into agent-ready commerce data & clickable action maps.**

Zero headless browser · **0.83–1.23 ms/page** (local warm) · Built-in TLS + HTML5 parser + URL resolver + stdio MCP server.

[![CI](https://github.com/emirflux/slimdom/actions/workflows/ci.yml/badge.svg)](https://github.com/emirflux/slimdom/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-6d38f5.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-3.20%20MB%20binary-orange?logo=rust&logoColor=white)](Cargo.toml)
[![MCP Server](https://img.shields.io/badge/MCP-2%20Tools%20(stdio)-10B981.svg)](server.json)
[![Token Savings](https://img.shields.io/badge/Token%20Savings-89.5%25--97.2%25-059669.svg)](#measured-benchmarks)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/slimdom-benchmark-dark.svg">
  <img src="assets/slimdom-benchmark-light.svg" width="880" alt="slimdom HTML Token Reduction Benchmarks">
</picture>

</div>

---

## Why `slimdom`?

- **Article extractors** (`Readability`, `webxtract`) strip out buttons, forms, prices, and catalog grids.
- **Headless browsers** (`Playwright`, `Chromium`) burn hundreds of MB of RAM and take seconds per page.
- **`slimdom`** runs in **~1 ms** with zero browser and emits two things AI agents actually need:
  1. **Commerce data (`[PRODUCT]` & `[CATALOG]`):** Name, brand, SKU, price, old price, currency, normalized `InStock`/`OutOfStock`, rating, breadcrumbs, variants, and deduplicated multi-product cards.
  2. **Indexed action map (`[ACTIONS]`):** Clickable references (`[b1..]`, `[i1..]`, `[a1..]`) prioritizing `<main>` / `<article>` controls, skipping hidden nodes & mega-menu noise, and resolving relative URLs automatically.

---

## Measured Benchmarks

Measured on `x86_64-pc-windows-gnu`, release build (`opt-level = "z"`, `lto = true`, `strip = true`):

| Source | Type | Raw HTML | `slimdom` Output | Tokens Saved | Latency |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `fixtures/sample_ecommerce.html` | Product (50 warm runs) | `47,024 B (~11,694 tok)` | `1,372 B (~328 tok)` | **97.2%** | `1.23 ms` (`816 pages/s`) |
| `fixtures/sample_catalog.html` | Catalog, 8 items (50 warm runs) | `24,334 B (~6,072 tok)` | `1,131 B (~278 tok)` | **95.4%** | `0.83 ms` (`1,200 pages/s`) |
| `https://books.toscrape.com/` | Live catalog (20 items) | `51,294 B (~12,819 tok)` | `4,150 B (~1,029 tok)` | **92.0%** | `10.23 ms` (cold parse) |
| `https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html` | Live product | `9,279 B (~2,319 tok)` | `974 B (~243 tok)` | **89.5%** | `4.66 ms` (cold parse) |
| `https://news.ycombinator.com/` | Live feed | `32,430 B (~8,107 tok)` | `1,802 B (~451 tok)` | **94.4%** | `8.30 ms` (cold parse) |

---

## Install & Quick Start

```bash
# macOS / Linux (one-line prebuilt binary)
curl -fsSL https://raw.githubusercontent.com/emirflux/slimdom/main/install.sh | sh

# Homebrew (macOS / Linux)
brew install emirflux/tap/slimdom

# Scoop (Windows)
scoop bucket add emirflux https://github.com/emirflux/scoop-bucket
scoop install slimdom

# Or build from source (Rust)
cargo install --git https://github.com/emirflux/slimdom
```

```bash
# Compress a live catalog page (relative URLs resolved automatically)
slimdom parse https://books.toscrape.com/ --stats

# Smallest prompt: extract only commerce data
slimdom parse https://books.toscrape.com/ --only commerce

# Pipe HTML from stdin with base URL
cat page.html | slimdom parse - --base-url https://example.com --stats

# Structured JSON output
slimdom parse fixtures/sample_catalog.html --format json

# Reproducible local benchmark
slimdom bench fixtures/sample_ecommerce.html --runs 50 --markdown
```

---

## MCP Server Configuration (Claude Code, Cursor, Codex, Antigravity)

```json
{
  "mcpServers": {
    "slimdom": {
      "command": "slimdom",
      "args": ["mcp"]
    }
  }
}
```

### Exposed MCP Tools (`2`)
- `diet_html({ html, base_url?, format?: "compact" | "json", only?: "all" | "commerce" | "actions" | "content", include_nav?: false })`
- `diet_url({ url, format?: "compact" | "json", only?: "all" | "commerce" | "actions" | "content", include_nav?: false })`

*(Tool names `diet_html` / `diet_url` are preserved for full backward compatibility with `dom-diet` v0.3.0.)*

---

## Part of the Agent-Readable Web Ecosystem

- **[`emirflux/ornitorank`](https://github.com/emirflux/ornitorank)** — MIT GEO Fix Compiler, CI Gate & Citation Hijack Engine (10 MCP tools)
- **[`emirflux/coding-agent-sdk-bench`](https://github.com/emirflux/coding-agent-sdk-bench)** — Live benchmark of 50 top API/SDK docs for Claude Code & Cursor
- **[`emirflux/open-geo-benchmarks`](https://github.com/emirflux/open-geo-benchmarks)** — Reproducible GEO Engine benchmark + 10,344-domain index
- **Web Platform:** [ornitorank.me](https://ornitorank.me?utm_source=github&utm_medium=slimdom_footer)

## License

[MIT License](LICENSE) · Copyright © 2026 OrnitoRank.

<!-- mcp-name: io.github.emirflux/slimdom -->
