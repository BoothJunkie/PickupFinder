use anyhow::{Context, Result};
use clap::Parser;
use vrs_core::db::Database;
use vrs_core::search::search_transcripts;

#[derive(Parser, Debug)]
#[command(name = "vorsearch")]
#[command(about = "Search VORendersSearch transcript index", long_about = None)]
struct Args {
    /// Search query (one or more words)
    query: Vec<String>,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Maximum number of results
    #[arg(long, default_value = "25")]
    limit: usize,

    /// Minimum confidence threshold (0.0-1.0)
    #[arg(long, default_value = "0.0")]
    min_conf: f64,

    /// Output as JSON Lines instead of pretty table
    #[arg(long)]
    json: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Build query string
    if args.query.is_empty() {
        eprintln!("Error: Query is required");
        std::process::exit(2);
    }
    let query = args.query.join(" ");

    // Determine database path
    let db_path = args.db.unwrap_or_else(|| {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        format!(
            "{}/Library/Application Support/VORendersSearch/index.db",
            home
        )
    });

    // Open database
    let db = Database::new(&db_path)
        .with_context(|| format!("Failed to open database: {}", db_path))?;

    // Validate arguments
    if args.limit == 0 || args.limit > 200 {
        eprintln!("Error: --limit must be between 1 and 200");
        std::process::exit(2);
    }

    if args.min_conf < 0.0 || args.min_conf > 1.0 {
        eprintln!("Error: --min-conf must be between 0.0 and 1.0");
        std::process::exit(2);
    }

    // Execute search
    let results = search_transcripts(&db, &query, args.limit, args.min_conf)
        .context("Search failed")?;

    // Output results
    if args.json {
        output_json(&results)?;
    } else {
        output_pretty(&results, &query);
    }

    Ok(())
}

/// Output results as JSON Lines
fn output_json(results: &[vrs_core::types::QueryResult]) -> Result<()> {
    for result in results {
        let json = serde_json::to_string(result)?;
        println!("{}", json);
    }
    Ok(())
}

/// Output results as a pretty table
fn output_pretty(results: &[vrs_core::types::QueryResult], query: &str) {
    if results.is_empty() {
        println!("No results found for: {}", query);
        return;
    }

    println!("\nFound {} result(s) for: {}\n", results.len(), query);
    println!(
        "{:<4} {:<7} {:<12} {:<12} {:<12} {}",
        "RANK", "SCORE", "FILE START", "OFFSET", "ABSOLUTE", "FILE"
    );
    println!("{}", "=".repeat(100));

    for result in results {
        println!(
            "{:<4} {:<7.3} {:<12} {:<12} {:<12} {}",
            result.rank,
            result.score,
            result.start_timecode,
            result.start_offset_timecode,
            result.absolute_timecode,
            result.rel_path
        );

        // Show snippet with ellipsis
        let snippet = if result.text_snippet.len() > 76 {
            format!("{}...", &result.text_snippet[..73])
        } else {
            result.text_snippet.clone()
        };
        println!("      \"{}\"", snippet);
        println!();
    }
}
