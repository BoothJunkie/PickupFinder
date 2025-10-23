//! Indexer configuration

use anyhow::Result;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub root: PathBuf,
    pub db_path: PathBuf,
    pub model_path: PathBuf,
    pub threads: usize,
    pub run_once: bool,
}

impl Config {
    pub fn from_args() -> Result<Self> {
        // Get from clap args (in main.rs) or env vars
        let root = std::env::var("VRS_ROOT")
            .unwrap_or_else(|_| "/Users/delgaudm/Dropbox/VO Renders".to_string());

        let db_path = std::env::var("VRS_DB")
            .unwrap_or_else(|_| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                format!("{}/Library/Application Support/VORendersSearch/index.db", home)
            });

        let model_path = std::env::var("VRS_MODEL")
            .unwrap_or_else(|_| "models/ggml-medium.en.bin".to_string());

        let threads = std::env::var("VRS_THREADS")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or_else(|| {
                let cores = num_cpus::get();
                (cores / 2).max(1)
            });

        Ok(Self {
            root: PathBuf::from(root),
            db_path: PathBuf::from(db_path),
            model_path: PathBuf::from(model_path),
            threads,
            run_once: false,
        })
    }
}
