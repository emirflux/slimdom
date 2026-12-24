pub mod actions;
pub mod commerce;
pub mod extractor;
pub mod format;
pub mod mcp;

use std::collections::HashSet;
use std::time::Instant;

use scraper::Html;
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SectionFilter {
    All,
    Commerce,
    Actions,
    Content,
}

impl Default for SectionFilter {
    fn default() -> Self {
        Self::All
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DietOptions {
    pub max_text_blocks: usize,
    pub max_buttons: usize,
    pub max_inputs: usize,
    pub max_links: usize,
    pub max_catalog: usize,
    pub max_block_chars: usize,
    pub include_nav: bool,
    pub section_filter: SectionFilter,
    pub base_url: Option<String>,
}

impl Default for DietOptions {
    fn default() -> Self {
        Self {
            max_text_blocks: 16,
            max_buttons: 24,
            max_inputs: 16,
            max_links: 24,
            max_catalog: 24,
            max_block_chars: 220,
            include_nav: false,
            section_filter: SectionFilter::All,
            base_url: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PageMeta {
    pub title: Option<String>,
    pub description: Option<String>,
    pub canonical: Option<String>,
    pub headings: Vec<String>,
    pub text_blocks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductInfo {
    pub name: Option<String>,
    pub brand: Option<String>,
    pub sku: Option<String>,
    pub price: Option<String>,
    pub old_price: Option<String>,
    pub currency: Option<String>,
    pub availability: Option<String>,
    pub rating: Option<String>,
    pub review_count: Option<String>,
    pub breadcrumbs: Vec<String>,
    pub variants: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogItem {
    pub name: String,
    pub price: Option<String>,
    pub old_price: Option<String>,
    pub availability: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionItem {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub target: Option<String>,
    pub meta: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DietStats {
    pub raw_bytes: usize,
    pub diet_bytes: usize,
    pub raw_est_tokens: usize,
    pub diet_est_tokens: usize,
    pub saved_pct: f64,
    pub parse_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DietResult {
    pub meta: PageMeta,
    pub commerce: Option<ProductInfo>,
    pub catalog: Vec<CatalogItem>,
    pub buttons: Vec<ActionItem>,
    pub inputs: Vec<ActionItem>,
    pub links: Vec<ActionItem>,
    pub stats: DietStats,
}

/// Rough, deterministic token estimate (~4 UTF-8 chars per token for mixed EN/TR/HTML).
pub fn estimate_tokens(text: &str) -> usize {
    let chars = text.chars().count();
    (chars + 3) / 4
}

pub fn resolve_url(base: Option<&str>, href: &str) -> String {
    let trimmed = href.trim();
    if let Some(base_str) = base {
        if let Ok(base_url) = Url::parse(base_str) {
            if let Ok(joined) = base_url.join(trimmed) {
                return joined.to_string();
            }
        }
    }
    trimmed.to_string()
}

pub fn normalize_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_ws && !out.is_empty() {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

pub fn truncate_chars(s: &str, max_chars: usize) -> String {
    let mut iter = s.chars();
    let collected: String = iter.by_ref().take(max_chars).collect();
    if iter.next().is_some() {
        format!("{}…", collected.trim_end())
    } else {
        collected
    }
}

fn norm_key(s: &str) -> String {
    s.trim()
        .trim_end_matches("...")
        .trim_end_matches('…')
        .trim()
        .to_lowercase()
}

fn dedupe_catalog_echoes(
    meta: &mut PageMeta,
    links: &mut Vec<ActionItem>,
    catalog: &[CatalogItem],
) {
    if catalog.is_empty() {
        return;
    }

    let name_keys: HashSet<String> = catalog.iter().map(|c| norm_key(&c.name)).collect();
    let url_keys: HashSet<String> = catalog
        .iter()
        .filter_map(|c| c.url.as_deref())
        .map(|u| u.trim().to_lowercase())
        .collect();

    let matches_catalog_name = |s: &str| {
        let k = norm_key(s);
        if k.len() < 4 {
            return false;
        }
        name_keys
            .iter()
            .any(|ck| ck == &k || ck.starts_with(&k) || k.starts_with(ck))
    };

    meta.headings.retain(|h| !matches_catalog_name(h));
    meta.text_blocks.retain(|b| !matches_catalog_name(b));

    links.retain(|a| {
        let url_hit = a
            .target
            .as_deref()
            .map(|u| url_keys.contains(&u.trim().to_lowercase()))
            .unwrap_or(false);
        !url_hit && !matches_catalog_name(&a.label)
    });

    // Re-index remaining links cleanly [a1..aN]
    for (idx, link) in links.iter_mut().enumerate() {
        link.id = format!("a{}", idx + 1);
    }
}

pub fn digest_html(html: &str, options: &DietOptions) -> DietResult {
    let start = Instant::now();
    let document = Html::parse_document(html);

    let mut meta = extractor::extract_meta(&document, options);
    let commerce = commerce::extract_commerce(&document, html);
    let catalog = commerce::extract_catalog(&document, options.max_catalog, options.base_url.as_deref());
    let (buttons, inputs, mut links) = actions::extract_actions(&document, options);

    dedupe_catalog_echoes(&mut meta, &mut links, &catalog);

    let mut result = DietResult {
        meta,
        commerce,
        catalog,
        buttons,
        inputs,
        links,
        stats: DietStats {
            raw_bytes: html.len(),
            diet_bytes: 0,
            raw_est_tokens: estimate_tokens(html),
            diet_est_tokens: 0,
            saved_pct: 0.0,
            parse_ms: 0.0,
        },
    };

    let compact = format::to_compact(&result, options.section_filter, false);
    let diet_bytes = compact.len();
    let diet_tokens = estimate_tokens(&compact);
    let raw_tokens = result.stats.raw_est_tokens.max(1);
    let saved_pct = if diet_tokens >= raw_tokens {
        0.0
    } else {
        ((raw_tokens - diet_tokens) as f64 / raw_tokens as f64) * 100.0
    };

    result.stats.diet_bytes = diet_bytes;
    result.stats.diet_est_tokens = diet_tokens;
    result.stats.saved_pct = (saved_pct * 10.0).round() / 10.0;
    result.stats.parse_ms = (start.elapsed().as_secs_f64() * 1000.0 * 100.0).round() / 100.0;

    result
}
