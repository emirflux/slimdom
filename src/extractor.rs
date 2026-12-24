use std::collections::HashSet;

use scraper::{ElementRef, Html, Selector};

use crate::{normalize_ws, truncate_chars, DietOptions, PageMeta};

fn should_skip_ancestor(el: ElementRef<'_>) -> bool {
    let mut cur = el.parent();
    while let Some(node) = cur {
        if let Some(parent_el) = ElementRef::wrap(node) {
            let tag = parent_el.value().name();
            if matches!(
                tag,
                "script" | "style" | "noscript" | "svg" | "template" | "head" | "nav" | "footer"
            ) {
                return true;
            }
            if parent_el.value().attr("aria-hidden") == Some("true")
                || parent_el.value().attr("hidden").is_some()
            {
                return true;
            }
        }
        cur = node.parent();
    }
    false
}

pub fn extract_meta(document: &Html, options: &DietOptions) -> PageMeta {
    let title_sel = Selector::parse("title").unwrap();
    let meta_desc_sel =
        Selector::parse("meta[name='description'], meta[property='og:description']").unwrap();
    let canonical_sel = Selector::parse("link[rel='canonical']").unwrap();
    let heading_sel = Selector::parse("h1, h2, h3").unwrap();
    let block_sel = Selector::parse("main p, article p, p, li").unwrap();

    let title = document
        .select(&title_sel)
        .next()
        .map(|el| normalize_ws(&el.text().collect::<String>()))
        .filter(|s| !s.is_empty());

    let description = document
        .select(&meta_desc_sel)
        .find_map(|el| el.value().attr("content"))
        .map(normalize_ws)
        .filter(|s| !s.is_empty())
        .map(|s| truncate_chars(&s, 220));

    let canonical = document
        .select(&canonical_sel)
        .find_map(|el| el.value().attr("href"))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);

    let mut seen_h = HashSet::new();
    let mut headings = Vec::new();
    for el in document.select(&heading_sel) {
        if should_skip_ancestor(el) {
            continue;
        }
        let text = normalize_ws(&el.text().collect::<String>());
        if text.len() < 2 {
            continue;
        }
        let text = truncate_chars(&text, 120);
        if seen_h.insert(text.to_lowercase()) {
            headings.push(text);
            if headings.len() >= 12 {
                break;
            }
        }
    }

    let mut seen_b = HashSet::new();
    let mut text_blocks = Vec::new();
    for el in document.select(&block_sel) {
        if should_skip_ancestor(el) {
            continue;
        }
        let text = normalize_ws(&el.text().collect::<String>());
        if text.len() < 28 {
            continue;
        }
        let text = truncate_chars(&text, options.max_block_chars);
        let key = text.to_lowercase();
        if seen_b.insert(key) {
            text_blocks.push(text);
            if text_blocks.len() >= options.max_text_blocks {
                break;
            }
        }
    }

    PageMeta {
        title,
        description,
        canonical,
        headings,
        text_blocks,
    }
}
