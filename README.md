# dom-diet

**Turn bloated e-commerce & SaaS HTML into ultra-compact commerce data and clickable action maps for AI agents.**  
Single Rust binary · **3.20 MB** · **~0.83–1.23 ms/page** (local warm) · **89.5%–97.2% token reduction** · Zero headless browser · Built-in stdio MCP server.

---

## Real Measured Benchmarks (v0.3.0)

Measured on Windows (`x86_64-pc-windows-gnu`, release build `opt-level = "z"`, `lto = true`, `strip = true`):

| Source | Type | Raw HTML | `dom-diet` Output | Tokens Saved | Latency |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `fixtures\sample_ecommerce.html` | Product (50 warm runs) | `47,024 B (~11,694 tok)` | `1,372 B (~328 tok)` | **97.2%** | `1.23 ms` (`816 pages/s`) |
| `fixtures\sample_catalog.html` | Catalog, 8 items (50 warm runs) | `24,334 B (~6,072 tok)` | `1,131 B (~278 tok)` | **95.4%** | `0.83 ms` (`1,200 pages/s`) |
| `https://books.toscrape.com/` | Live catalog (20 items) | `51,294 B (~12,819 tok)` | `4,150 B (~1,029 tok)` | **92.0%** | `10.23 ms` (cold parse) |
| `https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html` | Live product | `9,279 B (~2,319 tok)` | `974 B (~243 tok)` | **89.5%** | `4.66 ms` (cold parse) |
| `https://news.ycombinator.com/` | Live feed | `32,430 B (~8,107 tok)` | `1,802 B (~451 tok)` | **94.4%** | `8.30 ms` (cold parse) |

- **Release binary:** **`3.20 MB`** (`3,356,672 B`, single `.exe` with built-in TLS + HTML5 parser + URL resolver + MCP server).
- **Tests:** `6/6` integration tests passing (`0.04s`).

---

## Why Not Just Use a Scraper or Article Extractor?

- **Article extractors** (`Readability`, `webxtract`) strip out buttons, forms, prices, and catalog grids.
- **Headless browsers** (`Playwright`, `Chromium`) eat hundreds of MB of RAM and take seconds per page.
- **`dom-diet`** runs in ~1 ms without a browser and outputs two things AI agents actually need:
  1. **Commerce data:** Single product (`[PRODUCT]` — name, brand, SKU, price, old price, currency, normalized `InStock`/`OutOfStock` in EN & TR, rating, breadcrumbs, variants) **and** multi-product catalog listings (`[CATALOG]` — JSON-LD `ItemList` + repeated product cards with full `a[title]` recovery and deduplication).
  2. **Indexed action map (`[ACTIONS]`):** Compact clickable references (`[b1..]`, `[i1..]`, `[a1..]`), skips hidden elements, prioritizes `<main>` / `<article>` links over mega-menu `<nav>` / `<footer>`, and resolves relative links to absolute URLs automatically.

---

## Install & Quick Start

Download the prebuilt Windows binary from [GitHub Releases](https://github.com/emirflux/dom-diet/releases/latest) (e.g. `dom-diet-v0.3.0-x86_64-pc-windows-gnu.zip`), or build from source:

```powershell
git clone https://github.com/emirflux/dom-diet.git
cd dom-diet
cargo test
cargo build --release
```

### Usage

```powershell
# Single product page (local fixture)
dom-diet parse fixtures\sample_ecommerce.html --stats

# Catalog listing page (live URL — links resolved automatically)
dom-diet parse https://books.toscrape.com/ --stats

# Fetch only commerce data (smallest possible prompt)
dom-diet parse https://books.toscrape.com/ --only commerce

# Supply base URL when parsing local HTML or stdin
Get-Content page.html | dom-diet parse - --base-url https://example.com --stats

# Include navigation/footer links (excluded by default)
dom-diet parse fixtures\sample_ecommerce.html --include-nav

# Output structured JSON
dom-diet parse fixtures\sample_catalog.html --format json

# Run benchmark (add --markdown for a README table row)
dom-diet bench fixtures\sample_ecommerce.html --runs 50
dom-diet bench fixtures\sample_catalog.html --runs 50 --markdown
```

### Example Live Output (`https://books.toscrape.com/`)

```text
TITLE: All products | Books to Scrape - Sandbox

[CATALOG] (20 items)
1. A Light in the Attic | £51.77 | InStock -> https://books.toscrape.com/catalogue/a-light-in-the-attic_1000/index.html
2. Tipping the Velvet | £53.74 | InStock -> https://books.toscrape.com/catalogue/tipping-the-velvet_999/index.html
...
20. It's Only the Himalayas | £45.17 | InStock -> https://books.toscrape.com/catalogue/its-only-the-himalayas_981/index.html

[ACTIONS]
[b1] btn Add to basket
[a1] link Books to Scrape -> https://books.toscrape.com/index.html
...

[STATS] raw=51294B (~12819 tok) -> diet=4150B (~1029 tok) | saved=92.0% | time=10.23ms
```

---

## MCP Server Configuration

Add to Claude Code, Cursor, Antigravity, or any stdio MCP client:

```json
{
  "mcpServers": {
    "dom-diet": {
      "command": "dom-diet",
      "args": ["mcp"]
    }
  }
}
```

### Tools
- `diet_html({ html, base_url?, format?: "compact" | "json", only?: "all" | "commerce" | "actions" | "content", include_nav?: false })`
- `diet_url({ url, format?: "compact" | "json", only?: "all" | "commerce" | "actions" | "content", include_nav?: false })`

---

## License
MIT — see [LICENSE](LICENSE).
