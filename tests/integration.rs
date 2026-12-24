use dom_diet::{digest_html, format, mcp, DietOptions, SectionFilter};
use serde_json::Value;

const SAMPLE_HTML: &str = include_str!("../fixtures/sample_ecommerce.html");
const CATALOG_HTML: &str = include_str!("../fixtures/sample_catalog.html");

#[test]
fn extracts_product_commerce_data() {
    let res = digest_html(SAMPLE_HTML, &DietOptions::default());
    let prod = res.commerce.expect("expected commerce product info");
    assert_eq!(prod.name.as_deref(), Some("AeroSound Pro Kablosuz Kulaklık"));
    assert_eq!(prod.brand.as_deref(), Some("AeroSound"));
    assert_eq!(prod.sku.as_deref(), Some("AS-PRO-2026-BLK"));
    assert_eq!(prod.price.as_deref(), Some("4299.00"));
    assert_eq!(prod.currency.as_deref(), Some("TRY"));
    assert_eq!(prod.availability.as_deref(), Some("InStock"));
    assert_eq!(prod.old_price.as_deref(), Some("5.499,00 TL"));
    assert_eq!(prod.rating.as_deref(), Some("4.8"));
    assert!(prod.variants.iter().any(|v| v.contains("Gece Siyahı")));
}

#[test]
fn prioritizes_main_links_and_skips_nav_by_default() {
    let res = digest_html(SAMPLE_HTML, &DietOptions::default());
    assert!(res.buttons.iter().any(|b| b.id == "b1" && b.label.contains("Ara")));
    assert!(res
        .buttons
        .iter()
        .any(|b| b.id.starts_with('b') && b.label.contains("Sepete Ekle")));
    assert!(!res.buttons.iter().any(|b| b.label.contains("Gizli Bot")));

    assert_eq!(res.links.len(), 3, "expected 3 main links, got {:?}", res.links);
    assert!(res.links[0].label.contains("AeroSound Lite"));
    assert!(res.links[1].label.contains("Tüm Değerlendirmeler"));
    assert!(res.links[2].label.contains("Garanti ve İade"));

    let with_nav = digest_html(
        SAMPLE_HTML,
        &DietOptions {
            include_nav: true,
            ..DietOptions::default()
        },
    );
    assert!(with_nav.links.len() > 3);
}

#[test]
fn extracts_catalog_listing_with_stock_status_and_dedupes() {
    let res = digest_html(CATALOG_HTML, &DietOptions::default());
    assert_eq!(res.catalog.len(), 8, "expected 8 catalog items, got {}", res.catalog.len());
    assert_eq!(res.catalog[0].name, "AeroSound Pro ANC Kulaklık");
    assert_eq!(res.catalog[0].price.as_deref(), Some("4.299,00 TL"));
    assert_eq!(res.catalog[0].old_price.as_deref(), Some("5.499,00 TL"));
    assert_eq!(res.catalog[0].availability.as_deref(), Some("InStock"));

    let out_of_stock: Vec<_> = res
        .catalog
        .iter()
        .filter(|i| i.availability.as_deref() == Some("OutOfStock"))
        .collect();
    assert_eq!(out_of_stock.len(), 2);

    // Catalog echoes must be deduplicated from headings & links
    assert!(
        !res.meta
            .headings
            .iter()
            .any(|h| h == "AeroSound Pro ANC Kulaklık"),
        "expected catalog titles removed from headings"
    );
    assert!(
        !res.links
            .iter()
            .any(|l| l.label == "AeroSound Pro ANC Kulaklık"),
        "expected catalog titles removed from links"
    );
    assert!(
        res.links.iter().any(|l| l.label == "Sonraki Sayfa"),
        "expected pagination link preserved"
    );
    assert!(
        res.stats.saved_pct >= 92.0,
        "expected >=92% saved on catalog, got {:.1}%",
        res.stats.saved_pct
    );
}

#[test]
fn resolves_relative_urls_and_product_pod_cards() {
    let html = r#"
    <html><body><main>
      <article class="product_pod">
        <h3><a href="catalogue/a-light-in-the-attic_1000/index.html" title="A Light in the Attic">A Light in the ...</a></h3>
        <p class="price_color">£51.77</p>
        <p class="instock availability">In stock</p>
        <button>Add to basket</button>
      </article>
      <article class="product_pod">
        <h3><a href="catalogue/tipping-the-velvet_999/index.html" title="Tipping the Velvet">Tipping the Velvet</a></h3>
        <p class="price_color">£53.74</p>
        <p class="instock availability">In stock</p>
      </article>
      <a href="../../index.html">Home</a>
    </main></body></html>
    "#;
    let res = digest_html(
        html,
        &DietOptions {
            base_url: Some("https://books.toscrape.com/catalogue/a/index.html".to_string()),
            ..DietOptions::default()
        },
    );
    assert_eq!(res.catalog.len(), 2);
    assert_eq!(res.catalog[0].name, "A Light in the Attic");
    assert_eq!(res.catalog[0].price.as_deref(), Some("£51.77"));
    assert_eq!(res.catalog[0].availability.as_deref(), Some("InStock"));
    assert_eq!(
        res.catalog[0].url.as_deref(),
        Some("https://books.toscrape.com/catalogue/a/catalogue/a-light-in-the-attic_1000/index.html")
    );
    assert_eq!(
        res.links[0].target.as_deref(),
        Some("https://books.toscrape.com/index.html")
    );
}

#[test]
fn supports_section_filtering_and_high_compression() {
    let res = digest_html(SAMPLE_HTML, &DietOptions::default());
    assert!(
        res.stats.saved_pct >= 94.0,
        "expected >=94% saved, got {:.1}% (raw={} -> diet={})",
        res.stats.saved_pct,
        res.stats.raw_est_tokens,
        res.stats.diet_est_tokens
    );

    let full = format::to_compact(&res, SectionFilter::All, true);
    assert!(full.contains("[PRODUCT]"));
    assert!(full.contains("[ACTIONS]"));
    assert!(full.contains("[STATS]"));

    let commerce_only = format::to_compact(&res, SectionFilter::Commerce, false);
    assert!(commerce_only.contains("[PRODUCT]"));
    assert!(!commerce_only.contains("[ACTIONS]"));
    assert!(!commerce_only.contains("[CONTENT]"));
}

#[test]
fn mcp_initialize_list_and_call() {
    let init = mcp::handle_message(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
        .expect("init response");
    assert_eq!(init["result"]["serverInfo"]["name"], "dom-diet");
    assert_eq!(init["result"]["serverInfo"]["version"], "0.3.0");

    let list = mcp::handle_message(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#)
        .expect("list response");
    let tools = list["result"]["tools"].as_array().expect("tools array");
    assert_eq!(tools.len(), 2);

    let call_req = serde_json::json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "diet_html",
            "arguments": {
                "html": "<html><head><title>Mini</title></head><body><div class='price'>₺1.250</div><div class='stock'>Stokta 4 adet</div><button>Satın Al</button></body></html>",
                "format": "compact",
                "only": "all"
            }
        }
    });
    let call_resp: Value = mcp::handle_message(&call_req.to_string()).expect("call response");
    let txt = call_resp["result"]["content"][0]["text"].as_str().unwrap();
    assert!(txt.contains("₺1.250"));
    assert!(txt.contains("Stokta 4 adet"));
    assert!(txt.contains("[b1] btn Satın Al"));
}
