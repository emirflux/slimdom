use std::collections::HashSet;
use std::sync::OnceLock;

use regex::Regex;
use scraper::{ElementRef, Html, Selector};
use serde_json::Value;

use crate::{normalize_ws, resolve_url, truncate_chars, CatalogItem, ProductInfo};

fn price_regex() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)(?:[₺$€£]\s?\d{1,3}(?:[.,]\d{3})*(?:[.,]\d{2})?|\d{1,3}(?:[.,]\d{3})*(?:[.,]\d{2})?\s?(?:TL|TRY|USD|EUR|GBP|₺|\$|€|£))",
        )
        .unwrap()
    })
}

fn is_old_price_class(el: ElementRef<'_>) -> bool {
    let cls = el.value().attr("class").unwrap_or("").to_lowercase();
    cls.contains("old")
        || cls.contains("was")
        || cls.contains("compare")
        || cls.contains("list-price")
        || cls.contains("strike")
        || cls.contains("prc-org")
}

fn val_to_str(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => {
            let clean = normalize_ws(s);
            if clean.is_empty() {
                None
            } else {
                Some(clean)
            }
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

fn has_type(v: &Value, expected: &str) -> bool {
    match v.get("@type") {
        Some(Value::String(t)) => t.eq_ignore_ascii_case(expected),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(Value::as_str)
            .any(|t| t.eq_ignore_ascii_case(expected)),
        _ => false,
    }
}

fn clean_availability(raw: &str) -> String {
    let lower = raw.to_lowercase();
    if lower.contains("outofstock")
        || lower.contains("out_of_stock")
        || lower.contains("out of stock")
        || lower.contains("tükendi")
        || lower.contains("stokta yok")
    {
        "OutOfStock".to_string()
    } else if lower.contains("instock")
        || lower.contains("in_stock")
        || lower.contains("in stock")
        || lower.contains("stokta")
    {
        "InStock".to_string()
    } else if lower.contains("preorder") || lower.contains("pre-order") {
        "PreOrder".to_string()
    } else if lower.contains("limitedavailability") {
        "LimitedAvailability".to_string()
    } else {
        raw.rsplit('/').next().unwrap_or(raw).to_string()
    }
}

fn walk_json_ld(node: &Value, info: &mut ProductInfo) {
    match node {
        Value::Array(items) => {
            for item in items {
                walk_json_ld(item, info);
            }
        }
        Value::Object(map) => {
            if let Some(graph) = map.get("@graph") {
                walk_json_ld(graph, info);
            }
            if has_type(node, "Product") {
                if info.name.is_none() {
                    info.name = map.get("name").and_then(val_to_str);
                }
                if info.sku.is_none() {
                    info.sku = map.get("sku").and_then(val_to_str);
                }
                if info.brand.is_none() {
                    info.brand = map.get("brand").and_then(|b| match b {
                        Value::Object(bm) => bm.get("name").and_then(val_to_str),
                        _ => val_to_str(b),
                    });
                }
                if let Some(offers) = map.get("offers") {
                    extract_offer(offers, info);
                }
                if let Some(Value::Object(rating)) = map.get("aggregateRating") {
                    if info.rating.is_none() {
                        info.rating = rating.get("ratingValue").and_then(val_to_str);
                    }
                    if info.review_count.is_none() {
                        info.review_count = rating
                            .get("reviewCount")
                            .or_else(|| rating.get("ratingCount"))
                            .and_then(val_to_str);
                    }
                }
            } else if has_type(node, "Offer") {
                extract_offer(node, info);
            } else if has_type(node, "BreadcrumbList") && info.breadcrumbs.is_empty() {
                if let Some(Value::Array(items)) = map.get("itemListElement") {
                    for item in items {
                        let name = item.get("name").and_then(val_to_str).or_else(|| {
                            item.get("item")
                                .and_then(|i| i.get("name"))
                                .and_then(val_to_str)
                        });
                        if let Some(n) = name {
                            info.breadcrumbs.push(n);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn walk_item_list(
    node: &Value,
    items: &mut Vec<CatalogItem>,
    seen: &mut HashSet<String>,
    max: usize,
    base_url: Option<&str>,
) {
    if items.len() >= max {
        return;
    }
    match node {
        Value::Array(arr) => {
            for el in arr {
                walk_item_list(el, items, seen, max, base_url);
            }
        }
        Value::Object(map) => {
            if let Some(graph) = map.get("@graph") {
                walk_item_list(graph, items, seen, max, base_url);
            }
            if has_type(node, "ItemList") {
                if let Some(Value::Array(list)) = map.get("itemListElement") {
                    for entry in list {
                        if items.len() >= max {
                            break;
                        }
                        let target = entry.get("item").unwrap_or(entry);
                        let name = target
                            .get("name")
                            .and_then(val_to_str)
                            .or_else(|| entry.get("name").and_then(val_to_str));
                        let Some(name) = name else {
                            continue;
                        };
                        let name = truncate_chars(&name, 90);
                        if !seen.insert(name.to_lowercase()) {
                            continue;
                        }
                        let url = target
                            .get("url")
                            .and_then(val_to_str)
                            .or_else(|| entry.get("url").and_then(val_to_str))
                            .map(|u| truncate_chars(&resolve_url(base_url, &u), 140));
                        let mut tmp = ProductInfo {
                            name: None,
                            brand: None,
                            sku: None,
                            price: None,
                            old_price: None,
                            currency: None,
                            availability: None,
                            rating: None,
                            review_count: None,
                            breadcrumbs: Vec::new(),
                            variants: Vec::new(),
                        };
                        if let Some(offers) = target.get("offers") {
                            extract_offer(offers, &mut tmp);
                        }
                        let price = match (tmp.price, tmp.currency) {
                            (Some(p), Some(c)) => Some(format!("{p} {c}")),
                            (Some(p), None) => Some(p),
                            _ => None,
                        };
                        items.push(CatalogItem {
                            name,
                            price,
                            old_price: tmp.old_price,
                            availability: tmp.availability,
                            url,
                        });
                    }
                }
            }
        }
        _ => {}
    }
}

fn extract_offer(offers: &Value, info: &mut ProductInfo) {
    match offers {
        Value::Array(arr) => {
            if let Some(first) = arr.first() {
                extract_offer(first, info);
            }
        }
        Value::Object(om) => {
            if info.price.is_none() {
                info.price = om
                    .get("price")
                    .or_else(|| om.get("lowPrice"))
                    .and_then(val_to_str);
            }
            if info.old_price.is_none() {
                if let (Some(low), Some(high)) = (
                    om.get("lowPrice").and_then(val_to_str),
                    om.get("highPrice").and_then(val_to_str),
                ) {
                    if low != high {
                        info.old_price = Some(high);
                    }
                }
            }
            if info.currency.is_none() {
                info.currency = om.get("priceCurrency").and_then(val_to_str);
            }
            if info.availability.is_none() {
                info.availability = om
                    .get("availability")
                    .and_then(val_to_str)
                    .map(|a| clean_availability(&a));
            }
        }
        _ => {}
    }
}

fn extract_visible_heuristics(document: &Html, info: &mut ProductInfo) {
    if info.old_price.is_none() {
        let old_sel =
            Selector::parse("del, s, .old-price, .price-old, .compare-price, .list-price").unwrap();
        for el in document.select(&old_sel) {
            let txt = normalize_ws(&el.text().collect::<String>());
            if let Some(m) = price_regex().find(&txt) {
                info.old_price = Some(m.as_str().trim().to_string());
                break;
            }
        }
    }

    if info.price.is_none() {
        let price_sel = Selector::parse(
            "[itemprop='price'], [data-price], .price_color, .a-price, .product__price, .current-price, .sale-price, .product-price, .prc-dsc, [class*='price' i]",
        )
        .unwrap();
        for el in document.select(&price_sel) {
            if is_old_price_class(el) {
                continue;
            }
            if let Some(c) = el
                .value()
                .attr("content")
                .or_else(|| el.value().attr("data-price"))
            {
                let clean = normalize_ws(c);
                if !clean.is_empty() {
                    info.price = Some(clean);
                    break;
                }
            }
            let txt = normalize_ws(&el.text().collect::<String>());
            if txt.len() > 80 {
                continue;
            }
            if let Some(m) = price_regex().find(&txt) {
                info.price = Some(m.as_str().trim().to_string());
                break;
            }
        }
    }

    if info.availability.is_none() {
        let stock_sel =
            Selector::parse("[itemprop='availability'], .stock, .availability, .in-stock, .out-of-stock, [data-stock]")
                .unwrap();
        for el in document.select(&stock_sel) {
            let raw = el
                .value()
                .attr("content")
                .or_else(|| el.value().attr("href"))
                .or_else(|| el.value().attr("data-stock"))
                .map(str::to_string)
                .unwrap_or_else(|| normalize_ws(&el.text().collect::<String>()));
            let lower = raw.to_lowercase();
            if lower.contains("tükendi")
                || lower.contains("stokta yok")
                || lower.contains("out of stock")
                || lower.contains("outofstock")
            {
                info.availability = Some("OutOfStock".to_string());
                break;
            } else if lower.contains("stokta")
                || lower.contains("in stock")
                || lower.contains("instock")
                || lower.contains("son ")
            {
                info.availability = Some(if raw.len() <= 40 {
                    normalize_ws(&raw)
                } else {
                    "InStock".to_string()
                });
                break;
            }
        }
    }

    let mut seen = HashSet::new();
    let var_sel = Selector::parse(
        "select[name*='size' i] option, select[name*='color' i] option, select[name*='beden' i] option, select[name*='renk' i] option, [data-variant], .variant-option, .swatch",
    )
    .unwrap();
    for el in document.select(&var_sel) {
        let label = el
            .value()
            .attr("data-variant")
            .or_else(|| el.value().attr("aria-label"))
            .map(normalize_ws)
            .unwrap_or_else(|| normalize_ws(&el.text().collect::<String>()));
        if label.is_empty() || label.len() > 32 {
            continue;
        }
        let lower = label.to_lowercase();
        if lower.contains("seç") || lower.contains("select") {
            continue;
        }
        if seen.insert(lower) {
            info.variants.push(label);
            if info.variants.len() >= 12 {
                break;
            }
        }
    }
}

pub fn extract_catalog(
    document: &Html,
    max_items: usize,
    base_url: Option<&str>,
) -> Vec<CatalogItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    // 1. JSON-LD ItemList
    let ld_sel = Selector::parse("script[type='application/ld+json']").unwrap();
    for el in document.select(&ld_sel) {
        let raw = el.text().collect::<String>();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(json) = serde_json::from_str::<Value>(trimmed) {
            walk_item_list(&json, &mut items, &mut seen, max_items, base_url);
        }
    }

    // 2. Repeated DOM product cards (only treat as catalog when >=2 cards exist)
    let card_sel = Selector::parse(
        "[data-product-id], [data-sku], .product-card, .product-item, .p-card-wrppr, article.product, article[class*='product' i], li[class*='product' i], [class*='product-card' i], [class*='product_card' i]",
    )
    .unwrap();
    let title_sel =
        Selector::parse("h2, h3, h4, .product-title, .product-name, .title, a[title], a[href]")
            .unwrap();
    let old_sel =
        Selector::parse("del, s, .old-price, .price-old, .compare-price, .list-price").unwrap();
    let price_sel = Selector::parse(
        "[data-price], .current-price, .sale-price, .product-price, .price_color, .a-price, .product__price, .prc-dsc, .price, [class*='price' i]",
    )
    .unwrap();
    let stock_sel =
        Selector::parse(".stock, .availability, .in-stock, .out-of-stock, .badge-stock, [data-stock]")
            .unwrap();
    let link_sel = Selector::parse("a[href]").unwrap();

    let cards: Vec<_> = document.select(&card_sel).collect();
    if cards.len() >= 2 && items.len() < max_items {
        for card in cards {
            if items.len() >= max_items {
                break;
            }
            // Prefer a[title] when it exists and is fuller than truncated link text (e.g. "A Light in the ...")
            let titled = card
                .select(&Selector::parse("a[title]").unwrap())
                .find_map(|a| a.value().attr("title").map(normalize_ws))
                .filter(|s| s.len() >= 3);

            let name = titled.or_else(|| {
                card.select(&title_sel)
                    .map(|t| {
                        let txt = normalize_ws(&t.text().collect::<String>());
                        if txt.ends_with("...") || txt.ends_with('…') {
                            if let Some(attr_title) = t
                                .value()
                                .attr("title")
                                .or_else(|| {
                                    t.select(&link_sel)
                                        .next()
                                        .and_then(|a| a.value().attr("title"))
                                })
                                .map(normalize_ws)
                                .filter(|s| s.len() > txt.len())
                            {
                                return attr_title;
                            }
                        }
                        txt
                    })
                    .find(|s| s.len() >= 3)
            });

            let Some(name) = name else {
                continue;
            };
            let name = truncate_chars(&name, 90);
            if !seen.insert(name.to_lowercase()) {
                continue;
            }

            let old_price = card.select(&old_sel).find_map(|el| {
                let txt = normalize_ws(&el.text().collect::<String>());
                price_regex().find(&txt).map(|m| m.as_str().trim().to_string())
            });

            let price = card
                .select(&price_sel)
                .filter(|el| !is_old_price_class(*el))
                .find_map(|el| {
                    let txt = normalize_ws(&el.text().collect::<String>());
                    if txt.len() > 60 {
                        return None;
                    }
                    price_regex().find(&txt).map(|m| m.as_str().trim().to_string())
                })
                .or_else(|| {
                    let card_txt = normalize_ws(&card.text().collect::<String>());
                    price_regex()
                        .find_iter(&card_txt)
                        .map(|m| m.as_str().trim().to_string())
                        .find(|p| old_price.as_deref() != Some(p.as_str()))
                });

            let availability = card
                .select(&stock_sel)
                .find_map(|el| {
                    let raw = el
                        .value()
                        .attr("data-stock")
                        .map(str::to_string)
                        .unwrap_or_else(|| normalize_ws(&el.text().collect::<String>()));
                    if raw.is_empty() {
                        None
                    } else {
                        Some(clean_availability(&raw))
                    }
                })
                .or_else(|| {
                    let lower = card.text().collect::<String>().to_lowercase();
                    if lower.contains("tükendi")
                        || lower.contains("stokta yok")
                        || lower.contains("out of stock")
                    {
                        Some("OutOfStock".to_string())
                    } else if lower.contains("stokta") || lower.contains("in stock") {
                        Some("InStock".to_string())
                    } else {
                        None
                    }
                });

            let url = card
                .select(&link_sel)
                .find_map(|a| a.value().attr("href").map(str::trim))
                .filter(|h| !h.is_empty() && *h != "#")
                .map(|h| truncate_chars(&resolve_url(base_url, h), 140));

            if price.is_some() || url.is_some() {
                items.push(CatalogItem {
                    name,
                    price,
                    old_price,
                    availability,
                    url,
                });
            }
        }
    }

    items
}

pub fn extract_commerce(document: &Html, raw_html: &str) -> Option<ProductInfo> {
    let mut info = ProductInfo {
        name: None,
        brand: None,
        sku: None,
        price: None,
        old_price: None,
        currency: None,
        availability: None,
        rating: None,
        review_count: None,
        breadcrumbs: Vec::new(),
        variants: Vec::new(),
    };

    let ld_sel = Selector::parse("script[type='application/ld+json']").unwrap();
    for el in document.select(&ld_sel) {
        let raw = el.text().collect::<String>();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(json) = serde_json::from_str::<Value>(trimmed) {
            walk_json_ld(&json, &mut info);
        }
    }

    extract_visible_heuristics(document, &mut info);

    if info.price.is_some() && info.currency.is_none() {
        if let Some(p) = &info.price {
            if p.contains('₺') || p.to_uppercase().contains("TL") {
                info.currency = Some("TRY".to_string());
            } else if p.contains('$') {
                info.currency = Some("USD".to_string());
            } else if p.contains('€') {
                info.currency = Some("EUR".to_string());
            } else if p.contains('£') {
                info.currency = Some("GBP".to_string());
            }
        }
    }

    if info.price.is_some() && info.availability.is_none() {
        let lower = raw_html.to_lowercase();
        if lower.contains("tükendi") || lower.contains("stokta yok") {
            info.availability = Some("OutOfStock".to_string());
        }
    }

    let has_data = info.name.is_some()
        || info.price.is_some()
        || info.availability.is_some()
        || info.sku.is_some()
        || !info.variants.is_empty();

    if has_data {
        Some(info)
    } else {
        None
    }
}
