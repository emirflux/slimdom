use std::io::{self, BufRead, Write};

use serde_json::{json, Value};

use crate::{digest_html, format, DietOptions, SectionFilter};

fn parse_section_filter(s: Option<&str>) -> SectionFilter {
    match s.unwrap_or("all").to_lowercase().as_str() {
        "commerce" | "product" | "catalog" => SectionFilter::Commerce,
        "actions" | "controls" => SectionFilter::Actions,
        "content" | "text" => SectionFilter::Content,
        _ => SectionFilter::All,
    }
}

pub fn handle_message(line: &str) -> Option<Value> {
    let req: Value = serde_json::from_str(line).ok()?;
    let method = req.get("method").and_then(Value::as_str)?;
    let id = req.get("id").cloned();

    let resp_id = id?;

    let result = match method {
        "initialize" => json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": {}
            },
            "serverInfo": {
                "name": "dom-diet",
                "version": env!("CARGO_PKG_VERSION")
            }
        }),
        "tools/list" => json!({
            "tools": [
                {
                    "name": "diet_html",
                    "description": "Compress raw HTML into a tiny agent-ready commerce summary (single product or multi-product catalog, price, stock, variants) and indexed clickable action map ([b1], [i1], [a1]).",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "html": { "type": "string", "description": "Raw HTML string to compress" },
                            "base_url": { "type": "string", "description": "Optional base URL to resolve relative links" },
                            "format": { "type": "string", "enum": ["compact", "json"], "default": "compact" },
                            "only": { "type": "string", "enum": ["all", "commerce", "actions", "content"], "default": "all" },
                            "include_nav": { "type": "boolean", "default": false }
                        },
                        "required": ["html"]
                    }
                },
                {
                    "name": "diet_url",
                    "description": "Fetch a live HTTP(S) URL without a headless browser and compress it into an agent-ready commerce summary and clickable action map.",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "url": { "type": "string", "description": "HTTP(S) URL to fetch and compress" },
                            "format": { "type": "string", "enum": ["compact", "json"], "default": "compact" },
                            "only": { "type": "string", "enum": ["all", "commerce", "actions", "content"], "default": "all" },
                            "include_nav": { "type": "boolean", "default": false }
                        },
                        "required": ["url"]
                    }
                }
            ]
        }),
        "tools/call" => {
            let params = req.get("params").cloned().unwrap_or_else(|| json!({}));
            let tool = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
            let fmt = args
                .get("format")
                .and_then(Value::as_str)
                .unwrap_or("compact");
            let mut opts = DietOptions {
                include_nav: args
                    .get("include_nav")
                    .and_then(Value::as_bool)
                    .unwrap_or(false),
                section_filter: parse_section_filter(args.get("only").and_then(Value::as_str)),
                base_url: args
                    .get("base_url")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                ..DietOptions::default()
            };

            let html_res: Result<String, String> = match tool {
                "diet_html" => args
                    .get("html")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .ok_or_else(|| "missing required argument: html".to_string()),
                "diet_url" => {
                    let url = args.get("url").and_then(Value::as_str).unwrap_or("");
                    if !url.starts_with("http://") && !url.starts_with("https://") {
                        Err("url must start with http:// or https://".to_string())
                    } else {
                        if opts.base_url.is_none() {
                            opts.base_url = Some(url.to_string());
                        }
                        fetch_url(url)
                    }
                }
                _ => Err(format!("unknown tool: {tool}")),
            };

            match html_res {
                Ok(html) => {
                    let res = digest_html(&html, &opts);
                    let text = if fmt == "json" {
                        format::to_json(&res)
                    } else {
                        format::to_compact(&res, opts.section_filter, true)
                    };
                    json!({
                        "content": [{ "type": "text", "text": text }]
                    })
                }
                Err(err) => json!({
                    "isError": true,
                    "content": [{ "type": "text", "text": err }]
                }),
            }
        }
        _ => {
            return Some(json!({
                "jsonrpc": "2.0",
                "id": resp_id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }));
        }
    };

    Some(json!({
        "jsonrpc": "2.0",
        "id": resp_id,
        "result": result
    }))
}

pub fn fetch_url(url: &str) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(std::time::Duration::from_secs(12))
        .user_agent("dom-diet/0.3 (+https://github.com/emirflux/dom-diet)")
        .build();
    let resp = agent
        .get(url)
        .call()
        .map_err(|e| format!("fetch error: {e}"))?;
    resp.into_string()
        .map_err(|e| format!("body read error: {e}"))
}

pub fn serve_stdio() -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = io::BufWriter::new(stdout.lock());

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Some(resp) = handle_message(trimmed) {
            serde_json::to_writer(&mut out, &resp)
                .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;
            out.write_all(b"\n")?;
            out.flush()?;
        }
    }
    Ok(())
}
