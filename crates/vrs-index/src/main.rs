mod config;
mod ingestor;
mod scanner;
mod watcher;

use anyhow::Result;
use clap::Parser;
use config::Config;
use ingestor::Ingestor;
use scanner::scan_directory;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use vrs_core::db::Database;
use watcher::Watcher;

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

    // Load whisper model
    println!("\nLoading whisper model: {}", config.model_path.display());
    let ingestor = Ingestor::new(config.root.clone(), &config.model_path)?;
    println!("Model loaded successfully");

    // Initial scan
    println!("\nScanning for audio files...");
    let files = scan_directory(&config.root)?;
    println!("Found {} audio files", files.len());

    // Ingest files
    if !files.is_empty() {
        println!("\nIndexing files...");
        for (i, file) in files.iter().enumerate() {
            println!("[{}/{}]", i + 1, files.len());
            if let Err(e) = ingestor.ingest_file(&db, file) {
                eprintln!("Error ingesting {}: {}", file.display(), e);
            }
        }
    }

    println!("\nInitial indexing complete!");

    if config.run_once {
        println!("Exiting (--once flag specified)");
        return Ok(());
    }

    // Start file watching
    println!("\nStarting file watcher...");
    let mut watcher = Watcher::new(&config.root)?;
    watcher.start()?;
    println!("Watching for changes (Ctrl-C to exit)");

    // Setup Ctrl-C handler
    let running = Arc::new(AtomicBool::new(true));
    let r = running.clone();

    ctrlc::set_handler(move || {
        println!("\n\nReceived Ctrl-C, shutting down gracefully...");
        r.store(false, Ordering::SeqCst);
    })
    .expect("Error setting Ctrl-C handler");

    // Watch loop
    while running.load(Ordering::SeqCst) {
        if let Some(event) = watcher.wait_for_event(std::time::Duration::from_secs(1)) {
            match event {
                watcher::FileEvent::Modified(paths) => {
                    println!("\n{} file(s) changed, processing...", paths.len());
                    for path in paths {
                        if let Err(e) = ingestor.ingest_file(&db, &path) {
                            eprintln!("Error ingesting {}: {}", path.display(), e);
                        }
                    }
                    println!("Changes processed");
                }
                watcher::FileEvent::Deleted(paths) => {
                    println!("\n{} file(s) deleted, removing from index...", paths.len());
                    for path in paths {
                        let rel_path = db.abs_to_rel_path(&config.root, &path);
                        match db.delete_file_by_path(&rel_path) {
                            Ok(true) => println!("  Removed: {}", rel_path),
                            Ok(false) => println!("  Not in index: {}", rel_path),
                            Err(e) => eprintln!("  Error removing {}: {}", rel_path, e),
                        }
                    }
                    println!("Deletions processed");
                }
            }
        }
    }

    println!("Indexer stopped");
    Ok(())
}
