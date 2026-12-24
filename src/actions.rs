use std::collections::HashSet;

use scraper::{ElementRef, Html, Selector};

use crate::{normalize_ws, resolve_url, truncate_chars, ActionItem, DietOptions};

fn is_hidden(el: ElementRef<'_>) -> bool {
    if el.value().attr("hidden").is_some() || el.value().attr("aria-hidden") == Some("true") {
        return true;
    }
    if let Some(style) = el.value().attr("style") {
        let s = style.to_lowercase().replace(' ', "");
        if s.contains("display:none") || s.contains("visibility:hidden") {
            return true;
        }
    }
    if let Some(input_type) = el.value().attr("type") {
        if input_type.eq_ignore_ascii_case("hidden") {
            return true;
        }
    }
    false
}

fn is_in_main(el: ElementRef<'_>) -> bool {
    let mut cur = el.parent();
    while let Some(node) = cur {
        if let Some(parent_el) = ElementRef::wrap(node) {
            let tag = parent_el.value().name();
            if matches!(tag, "main" | "article")
                || parent_el.value().attr("role") == Some("main")
            {
                return true;
            }
        }
        cur = node.parent();
    }
    false
}

fn is_in_nav_or_footer(el: ElementRef<'_>) -> bool {
    let mut cur = el.parent();
    while let Some(node) = cur {
        if let Some(parent_el) = ElementRef::wrap(node) {
            let tag = parent_el.value().name();
            if matches!(tag, "nav" | "footer") {
                return true;
            }
            if matches!(
                parent_el.value().attr("role"),
                Some("navigation") | Some("contentinfo")
            ) {
                return true;
            }
        }
        cur = node.parent();
    }
    false
}

fn label_for_element(el: ElementRef<'_>) -> String {
    let text = normalize_ws(&el.text().collect::<String>());
    if !text.is_empty() {
        return truncate_chars(&text, 64);
    }
    for attr in ["aria-label", "title", "value", "placeholder", "name", "id"] {
        if let Some(v) = el.value().attr(attr) {
            let clean = normalize_ws(v);
            if !clean.is_empty() {
                return truncate_chars(&clean, 64);
            }
        }
    }
    String::new()
}

pub fn extract_actions(
    document: &Html,
    options: &DietOptions,
) -> (Vec<ActionItem>, Vec<ActionItem>, Vec<ActionItem>) {
    let btn_sel = Selector::parse(
        "button, input[type='submit'], input[type='button'], [role='button']",
    )
    .unwrap();
    let input_sel = Selector::parse(
        "input:not([type='hidden']):not([type='submit']):not([type='button']), textarea, select",
    )
    .unwrap();
    let link_sel = Selector::parse("a[href]").unwrap();

    let mut seen_b = HashSet::new();
    let mut buttons = Vec::new();
    for el in document.select(&btn_sel) {
        if is_hidden(el) {
            continue;
        }
        let label = label_for_element(el);
        if label.is_empty() {
            continue;
        }
        if !seen_b.insert(label.to_lowercase()) {
            continue;
        }
        let disabled = el.value().attr("disabled").is_some();
        let meta = if disabled {
            Some("disabled".to_string())
        } else {
            el.value().attr("data-action").map(str::to_string)
        };
        buttons.push(ActionItem {
            id: format!("b{}", buttons.len() + 1),
            kind: "button".to_string(),
            label,
            target: el.value().attr("name").map(str::to_string),
            meta,
        });
        if buttons.len() >= options.max_buttons {
            break;
        }
    }

    let mut seen_i = HashSet::new();
    let mut inputs = Vec::new();
    for el in document.select(&input_sel) {
        if is_hidden(el) {
            continue;
        }
        let tag = el.value().name();
        let itype = if tag == "input" {
            el.value().attr("type").unwrap_or("text")
        } else {
            tag
        };
        let label = ["placeholder", "aria-label", "name", "id"]
            .into_iter()
            .find_map(|a| el.value().attr(a))
            .map(normalize_ws)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| itype.to_string());
        let label = truncate_chars(&label, 64);
        let key = format!("{}:{}", itype, label.to_lowercase());
        if !seen_i.insert(key) {
            continue;
        }
        inputs.push(ActionItem {
            id: format!("i{}", inputs.len() + 1),
            kind: itype.to_string(),
            label,
            target: el.value().attr("name").map(str::to_string),
            meta: el
                .value()
                .attr("required")
                .map(|_| "required".to_string()),
        });
        if inputs.len() >= options.max_inputs {
            break;
        }
    }

    // Prioritize links: (1) <main>/<article>, (2) other non-nav/footer, (3) nav/footer only if include_nav or fallback
    let mut main_links = Vec::new();
    let mut body_links = Vec::new();
    let mut nav_links = Vec::new();
    let mut seen_a = HashSet::new();

    for el in document.select(&link_sel) {
        if is_hidden(el) {
            continue;
        }
        let Some(href) = el.value().attr("href").map(str::trim) else {
            continue;
        };
        if href.is_empty() || href == "#" || href.starts_with("javascript:") {
            continue;
        }
        let label = label_for_element(el);
        if label.len() < 2 {
            continue;
        }
        let key = format!("{}|{}", label.to_lowercase(), href);
        if !seen_a.insert(key) {
            continue;
        }
        let resolved = resolve_url(options.base_url.as_deref(), href);
        let entry = (label, truncate_chars(&resolved, 140));
        if is_in_main(el) {
            main_links.push(entry);
        } else if is_in_nav_or_footer(el) {
            nav_links.push(entry);
        } else {
            body_links.push(entry);
        }
    }

    let mut links = Vec::new();
    let max_links = options.max_links;
    let push_batch = |links: &mut Vec<ActionItem>, batch: Vec<(String, String)>| {
        for (label, target) in batch {
            if links.len() >= max_links {
                break;
            }
            links.push(ActionItem {
                id: format!("a{}", links.len() + 1),
                kind: "link".to_string(),
                label,
                target: Some(target),
                meta: None,
            });
        }
    };

    push_batch(&mut links, main_links);
    push_batch(&mut links, body_links);
    if options.include_nav {
        push_batch(&mut links, nav_links);
    } else if links.is_empty() {
        // Tiny fallback so pure-navigation pages aren't completely blank
        let fallback: Vec<_> = nav_links.into_iter().take(8.min(max_links)).collect();
        push_batch(&mut links, fallback);
    }

    (buttons, inputs, links)
}
