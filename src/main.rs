use std::fs;
use std::io::{self, Read};
use std::process;
use std::time::Instant;

use clap::{Parser, Subcommand, ValueEnum};
use dom_diet::{digest_html, format, mcp, DietOptions, SectionFilter};

#[derive(Parser)]
#[command(
    name = "dom-diet",
    version,
    about = "Compress bloated HTML into ultra-compact commerce data & clickable action maps for AI agents."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Compact,
    Json,
}

#[derive(Clone, ValueEnum)]
enum OnlyArg {
    All,
    Commerce,
    Actions,
    Content,
}

impl From<OnlyArg> for SectionFilter {
    fn from(value: OnlyArg) -> Self {
        match value {
            OnlyArg::All => SectionFilter::All,
            OnlyArg::Commerce => SectionFilter::Commerce,
            OnlyArg::Actions => SectionFilter::Actions,
            OnlyArg::Content => SectionFilter::Content,
        }
    }
}

#[derive(Subcommand)]
enum Commands {
    /// Parse a local HTML file, live URL, or '-' for stdin
    Parse {
        /// File path, HTTP(S) URL, or '-' for stdin
        source: String,
        #[arg(long, value_enum, default_value_t = OutputFormat::Compact)]
        format: OutputFormat,
        #[arg(long, value_enum, default_value_t = OnlyArg::All)]
        only: OnlyArg,
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long)]
        include_nav: bool,
        #[arg(long)]
        stats: bool,
        #[arg(long, default_value_t = 24)]
        max_links: usize,
        #[arg(long, default_value_t = 24)]
        max_buttons: usize,
        #[arg(long, default_value_t = 24)]
        max_catalog: usize,
    },
    /// Benchmark parsing speed and token reduction on a local HTML file
    Bench {
        file: String,
        #[arg(long, default_value_t = 50)]
        runs: usize,
        #[arg(long)]
        markdown: bool,
    },
    /// Run as a stdio MCP server exposing diet_html and diet_url tools
    Mcp,
}

fn load_source(source: &str) -> Result<String, String> {
    if source == "-" {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("stdin read failed: {e}"))?;
        Ok(buf)
    } else if source.starts_with("http://") || source.starts_with("https://") {
        mcp::fetch_url(source)
    } else {
        fs::read_to_string(source).map_err(|e| format!("file read failed ({source}): {e}"))
    }
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::Parse {
            source,
            format,
            only,
            base_url,
            include_nav,
            stats,
            max_links,
            max_buttons,
            max_catalog,
        } => {
            let html = match load_source(&source) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(1);
                }
            };
            let resolved_base = base_url.or_else(|| {
                if source.starts_with("http://") || source.starts_with("https://") {
                    Some(source.clone())
                } else {
                    None
                }
            });
            let filter: SectionFilter = only.into();
            let opts = DietOptions {
                max_links,
                max_buttons,
                max_catalog,
                include_nav,
                section_filter: filter,
                base_url: resolved_base,
                ..DietOptions::default()
            };
            let res = digest_html(&html, &opts);
            match format {
                OutputFormat::Compact => print!("{}", format::to_compact(&res, filter, stats)),
                OutputFormat::Json => println!("{}", format::to_json(&res)),
            }
        }
        Commands::Bench {
            file,
            runs,
            markdown,
        } => {
            let html = match fs::read_to_string(&file) {
                Ok(h) => h,
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(1);
                }
            };
            let opts = DietOptions::default();
            let runs = runs.max(1);
            let sample = digest_html(&html, &opts);
            let start = Instant::now();
            for _ in 0..runs {
                let _ = digest_html(&html, &opts);
            }
            let total_ms = start.elapsed().as_secs_f64() * 1000.0;
            let avg_ms = total_ms / runs as f64;
            if markdown {
                println!(
                    "| `{file}` | `{} B (~{} tok)` | `{} B (~{} tok)` | **{:.1}%** | `{:.2} ms` | `{:.0} pages/s` |",
                    sample.stats.raw_bytes,
                    sample.stats.raw_est_tokens,
                    sample.stats.diet_bytes,
                    sample.stats.diet_est_tokens,
                    sample.stats.saved_pct,
                    avg_ms,
                    1000.0 / avg_ms.max(0.001)
                );
            } else {
                println!("file:        {file}");
                println!("runs:        {runs}");
                println!(
                    "raw size:    {} B (~{} est. tokens)",
                    sample.stats.raw_bytes, sample.stats.raw_est_tokens
                );
                println!(
                    "diet size:   {} B (~{} est. tokens)",
                    sample.stats.diet_bytes, sample.stats.diet_est_tokens
                );
                println!("saved:       {:.1}%", sample.stats.saved_pct);
                println!(
                    "avg latency: {:.2} ms/page ({:.0} pages/sec)",
                    avg_ms,
                    1000.0 / avg_ms.max(0.001)
                );
            }
        }
        Commands::Mcp => {
            if let Err(e) = mcp::serve_stdio() {
                eprintln!("mcp error: {e}");
                process::exit(1);
            }
        }
    }
}
