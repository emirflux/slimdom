# Launch Kit — `dom-diet` v0.3.0

Exact measured numbers from v0.3.0:
- Single Rust binary: **3.20 MB** (built-in TLS + HTML5 parser + MCP server)
- Local warm speed: **0.83–1.23 ms/page** (`816–1,200 pages/sec`)
- Token reduction: **97.2%** (product fixture), **95.4%** (catalog fixture), **92.0%** (live `books.toscrape.com` 20-item catalog), **94.4%** (live Hacker News)

---

## 1. X / Twitter Post (English)

I built `dom-diet` — a 3.20 MB Rust CLI + MCP server that compresses bloated e-commerce HTML into tiny commerce data + clickable action maps for AI agents.

No headless browser. No API calls. Just ~1 ms/page.

Real numbers:
- 47 KB product page (11,694 tok) -> 328 tok (97.2% saved, 1.23 ms)
- 24 KB catalog page (6,072 tok) -> 278 tok (95.4% saved, 0.83 ms)
- Live books.toscrape.com (20 items) -> 1,029 tok (92.0% saved, 10.23 ms)
- Live Hacker News -> 451 tok (94.4% saved, 8.30 ms)

Extracts JSON-LD + visible prices, stock status (EN/TR), variants, catalog cards, resolves relative URLs, and indexes buttons/inputs/links (`[b1]`, `[i1]`, `[a1]`).

MIT licensed, runs on Windows/macOS/Linux.
GitHub: https://github.com/emirflux/dom-diet

---

## 2. X / Twitter Gönderisi (Türkçe)

AI ajanları bir e-ticaret sayfasını okurken 12.000+ token HTML çöpü yakıyordu.

`dom-diet`'i yazdım: **3.20 MB** tek Rust binary (CLI + MCP sunucusu). Tarayıcı yok, API yok, ~1 ms/sayfa.

Gerçek ölçümler:
- Ürün sayfası: 47 KB (~11.694 tok) → 328 tok (**%97.2 tasarruf**, 1.23 ms)
- 8 ürünlü katalog: 24 KB (~6.072 tok) → 278 tok (**%95.4 tasarruf**, 0.83 ms)
- Canlı books.toscrape.com (20 ürün): **%92.0 tasarruf** (10.23 ms)
- Canlı Hacker News: **%94.4 tasarruf** (8.30 ms)

Fiyat, indirim, stok (TR/EN), varyant, katalog listesi ve tıklanabilir `[b1]/[i1]/[a1]` haritası çıkarıyor. MIT lisanslı.
GitHub: https://github.com/emirflux/dom-diet

---

## 3. Show HN / Reddit (`r/rust`, `r/LocalLLaMA`, `r/ClaudeAI`)

**Title:** Show HN: dom-diet – 3.2 MB Rust CLI/MCP to shrink e-commerce HTML by 92–97% for AI agents

**Body:**
Article extractors like Readability strip out buttons, forms, prices, and product grids. Headless browsers eat tons of RAM and seconds per page.

So I built `dom-diet` in Rust (`scraper` + `serde` + `ureq` + `url`, single 3.20 MB binary with a built-in stdio MCP server). It turns raw HTML or live URLs into two compact sections:
- `[PRODUCT]` / `[CATALOG]`: JSON-LD (`Product`, `Offer`, `ItemList`) + DOM fallbacks for prices, discounts, stock status (EN/TR), variants, and full `a[title]` recovery.
- `[ACTIONS]`: deduplicated, indexed controls (`[b1]`, `[i1]`, `[a1]`), prioritizing `<main>`/`<article>` links and auto-resolving relative URLs.

Measured benchmarks (release build, Windows x86_64-gnu):
- Product fixture: 47,024 B (~11,694 tok) -> 1,372 B (~328 tok), **97.2% saved**, **1.23 ms** warm avg (816 pages/s)
- Catalog fixture (8 items): 24,334 B (~6,072 tok) -> 1,131 B (~278 tok), **95.4% saved**, **0.83 ms** warm avg (1,200 pages/s)
- Live `books.toscrape.com` (20 items): 51,294 B -> 4,150 B (**92.0% saved**, 10.23 ms cold parse)
- Live `news.ycombinator.com`: 32,430 B -> 1,802 B (**94.4% saved**, 8.30 ms cold parse)

MIT licensed. Repo: https://github.com/emirflux/dom-diet
Would love feedback on tricky real-world HTML patterns to add to the test suite!
