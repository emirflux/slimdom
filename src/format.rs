use std::fmt::Write;

use crate::{DietResult, SectionFilter};

pub fn to_compact(res: &DietResult, filter: SectionFilter, include_stats: bool) -> String {
    let mut out = String::with_capacity(1024);

    let show_meta = matches!(filter, SectionFilter::All | SectionFilter::Content);
    let show_commerce = matches!(filter, SectionFilter::All | SectionFilter::Commerce);
    let show_content = matches!(filter, SectionFilter::All | SectionFilter::Content);
    let show_actions = matches!(filter, SectionFilter::All | SectionFilter::Actions);

    if show_meta || filter == SectionFilter::Commerce {
        if let Some(title) = &res.meta.title {
            let _ = writeln!(out, "TITLE: {title}");
        }
    }
    if show_meta {
        if let Some(desc) = &res.meta.description {
            let _ = writeln!(out, "DESC: {desc}");
        }
        if let Some(canon) = &res.meta.canonical {
            let _ = writeln!(out, "URL: {canon}");
        }
    }

    if show_commerce {
        // On multi-product catalog pages, skip noisy fallback single-product block if no SKU/rating/name exists
        let show_single = match (&res.commerce, !res.catalog.is_empty()) {
            (Some(c), true) => c.sku.is_some() || c.rating.is_some() || c.name.is_some(),
            (Some(_), false) => true,
            (None, _) => false,
        };
        if show_single {
            if let Some(c) = &res.commerce {
                out.push_str("\n[PRODUCT]\n");
                if let Some(v) = &c.name {
                    let _ = writeln!(out, "name: {v}");
                }
                if let Some(v) = &c.brand {
                    let _ = writeln!(out, "brand: {v}");
                }
                if let Some(v) = &c.sku {
                    let _ = writeln!(out, "sku: {v}");
                }
                match (&c.price, &c.currency, &c.old_price) {
                    (Some(p), Some(cur), Some(old)) => {
                        let _ = writeln!(out, "price: {p} {cur} (was: {old})");
                    }
                    (Some(p), Some(cur), None) => {
                        let _ = writeln!(out, "price: {p} {cur}");
                    }
                    (Some(p), None, Some(old)) => {
                        let _ = writeln!(out, "price: {p} (was: {old})");
                    }
                    (Some(p), None, None) => {
                        let _ = writeln!(out, "price: {p}");
                    }
                    _ => {}
                }
                if let Some(v) = &c.availability {
                    let _ = writeln!(out, "stock: {v}");
                }
                if let Some(v) = &c.rating {
                    let count = c.review_count.as_deref().unwrap_or("?");
                    let _ = writeln!(out, "rating: {v} ({count} reviews)");
                }
                if !c.breadcrumbs.is_empty() {
                    let _ = writeln!(out, "path: {}", c.breadcrumbs.join(" > "));
                }
                if !c.variants.is_empty() {
                    let _ = writeln!(out, "variants: {}", c.variants.join(" | "));
                }
            }
        }

        if !res.catalog.is_empty() {
            let _ = writeln!(out, "\n[CATALOG] ({} items)", res.catalog.len());
            for (idx, item) in res.catalog.iter().enumerate() {
                let mut parts = vec![item.name.clone()];
                match (&item.price, &item.old_price) {
                    (Some(p), Some(old)) => parts.push(format!("{p} (was: {old})")),
                    (Some(p), None) => parts.push(p.clone()),
                    _ => {}
                }
                if let Some(stock) = &item.availability {
                    parts.push(stock.clone());
                }
                let url_part = item
                    .url
                    .as_deref()
                    .map(|u| format!(" -> {u}"))
                    .unwrap_or_default();
                let _ = writeln!(out, "{}. {}{}", idx + 1, parts.join(" | "), url_part);
            }
        }
    }

    if show_content {
        if !res.meta.headings.is_empty() {
            out.push_str("\n[HEADINGS]\n");
            for h in &res.meta.headings {
                let _ = writeln!(out, "- {h}");
            }
        }

        if !res.meta.text_blocks.is_empty() {
            out.push_str("\n[CONTENT]\n");
            for b in &res.meta.text_blocks {
                let _ = writeln!(out, "- {b}");
            }
        }
    }

    if show_actions
        && (!res.buttons.is_empty() || !res.inputs.is_empty() || !res.links.is_empty())
    {
        out.push_str("\n[ACTIONS]\n");
        for b in &res.buttons {
            let extra = b
                .meta
                .as_deref()
                .map(|m| format!(" ({m})"))
                .unwrap_or_default();
            let _ = writeln!(out, "[{}] btn {}{}", b.id, b.label, extra);
        }
        for i in &res.inputs {
            let extra = i
                .meta
                .as_deref()
                .map(|m| format!(" ({m})"))
                .unwrap_or_default();
            let _ = writeln!(out, "[{}] input:{} {}{}", i.id, i.kind, i.label, extra);
        }
        for a in &res.links {
            let target = a.target.as_deref().unwrap_or("");
            let _ = writeln!(out, "[{}] link {} -> {}", a.id, a.label, target);
        }
    }

    if include_stats {
        let _ = writeln!(
            out,
            "\n[STATS] raw={}B (~{} tok) -> diet={}B (~{} tok) | saved={:.1}% | time={:.2}ms",
            res.stats.raw_bytes,
            res.stats.raw_est_tokens,
            res.stats.diet_bytes,
            res.stats.diet_est_tokens,
            res.stats.saved_pct,
            res.stats.parse_ms
        );
    }

    out
}

pub fn to_json(res: &DietResult) -> String {
    serde_json::to_string_pretty(res).unwrap_or_else(|_| "{}".to_string())
}
