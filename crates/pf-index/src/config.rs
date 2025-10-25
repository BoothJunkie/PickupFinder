//! Indexer configuration

use anyhow::{Context, Result};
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
    pub fn from_env_and_args(root_override: Option<String>) -> Result<Self> {
        // Root directory: CLI flag takes precedence, then env var, then error
        let root = if let Some(path) = root_override {
            path
        } else {
            std::env::var("PF_ROOT").context(
                "No audio directory specified.\n\n\
                Set via environment variable:\n  \
                export PF_ROOT=\"/path/to/audio\"\n\n\
                Or use CLI flag:\n  \
                pf-index --root \"/path/to/audio\"\n\n\
                See: https://github.com/BoothJunkie/PickupFinder#setup"
            )?
        };

        let db_path = std::env::var("PF_DB")
            .unwrap_or_else(|_| {
                let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
                format!("{}/Library/Application Support/PickupFinder/index.db", home)
            });

        let model_path = std::env::var("PF_MODEL")
            .unwrap_or_else(|_| "models/ggml-medium.en.bin".to_string());

        let threads = std::env::var("PF_THREADS")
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
