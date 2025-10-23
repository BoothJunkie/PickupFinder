mod config;
mod ingestor;
mod scanner;

use anyhow::Result;
use clap::Parser;
use config::Config;
use ingestor::Ingestor;
use scanner::scan_directory;
use std::path::PathBuf;
use vrs_core::db::Database;

#[derive(Parser, Debug)]
#[command(name = "vrs-index")]
#[command(about = "VORendersSearch audio indexer", long_about = None)]
struct Args {
    /// Root directory to index
    #[arg(long, env = "VRS_ROOT")]
    root: Option<String>,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Run once and exit (don't watch)
    #[arg(long)]
    once: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    // Build config
    let mut config = Config::from_args()?;
    if let Some(root) = args.root {
        config.root = PathBuf::from(root);
    }
    if let Some(db) = args.db {
        config.db_path = PathBuf::from(db);
    }
    config.run_once = args.once;

    println!("VORendersSearch Indexer");
    println!("Root: {}", config.root.display());
    println!("DB: {}", config.db_path.display());
    println!();

    // Ensure DB directory exists
    if let Some(parent) = config.db_path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    // Open database
    let db = Database::new(&config.db_path)?;
    println!("Database initialized (schema v{})", db.schema_version()?);

    // Scan for files
    println!("\nScanning for audio files...");
    let files = scan_directory(&config.root)?;
    println!("Found {} audio files", files.len());

    // Create ingestor with real whisper model
    println!("\nLoading whisper model: {}", config.model_path.display());
    let ingestor = Ingestor::new(config.root.clone(), &config.model_path)?;
    println!("Model loaded successfully");

    // Ingest files
    for file in &files {
        if let Err(e) = ingestor.ingest_file(&db, file) {
            eprintln!("Error ingesting {}: {}", file.display(), e);
        }
    }

    println!("\nIndexing complete!");

    if !config.run_once {
        println!("Watching for changes (Ctrl-C to exit)...");
        // TODO: Implement file watching
        println!("(File watching not yet implemented - exiting)");
    }

    Ok(())
}
