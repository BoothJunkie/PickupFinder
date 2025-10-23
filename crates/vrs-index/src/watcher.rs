//! File system watcher for automatic indexing

use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

/// File system event type
#[derive(Debug)]
pub enum FileEvent {
    Modified(Vec<PathBuf>),
    Deleted(Vec<PathBuf>),
}

/// File watcher that monitors for audio file changes
pub struct Watcher {
    watcher: RecommendedWatcher,
    receiver: Receiver<Result<Event, notify::Error>>,
    root: PathBuf,
}

impl Watcher {
    /// Create a new file watcher for the given root directory
    pub fn new(root: &Path) -> Result<Self> {
        let (tx, rx) = channel();

        let watcher = RecommendedWatcher::new(
            move |res| {
                let _ = tx.send(res);
            },
            notify::Config::default(),
        )
        .context("Failed to create file watcher")?;

        Ok(Self {
            watcher,
            receiver: rx,
            root: root.to_path_buf(),
        })
    }

    /// Start watching the root directory
    pub fn start(&mut self) -> Result<()> {
        println!("Starting file watcher on: {}", self.root.display());
        self.watcher
            .watch(&self.root, RecursiveMode::Recursive)
            .context("Failed to start watching directory")?;
        Ok(())
    }

    /// Wait for the next file event
    ///
    /// Returns Some(FileEvent) if files changed, None if no event within timeout
    pub fn wait_for_event(&self, timeout: Duration) -> Option<FileEvent> {
        match self.receiver.recv_timeout(timeout) {
            Ok(Ok(event)) => self.process_event(event),
            Ok(Err(e)) => {
                eprintln!("Watch error: {}", e);
                None
            }
            Err(_) => None, // Timeout
        }
    }

    /// Process a file system event and extract relevant paths
    fn process_event(&self, event: Event) -> Option<FileEvent> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                let audio_files: Vec<PathBuf> = event
                    .paths
                    .into_iter()
                    .filter(|p| self.is_audio_file(p))
                    .collect();

                if !audio_files.is_empty() {
                    Some(FileEvent::Modified(audio_files))
                } else {
                    None
                }
            }
            EventKind::Remove(_) => {
                let audio_files: Vec<PathBuf> = event
                    .paths
                    .into_iter()
                    .filter(|p| self.is_audio_file_by_extension(p))
                    .collect();

                if !audio_files.is_empty() {
                    Some(FileEvent::Deleted(audio_files))
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Check if a path is a supported audio file
    fn is_audio_file(&self, path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }

        self.is_audio_file_by_extension(path)
    }

    /// Check if a path has a supported audio file extension (works for deleted files)
    fn is_audio_file_by_extension(&self, path: &Path) -> bool {
        // Skip hidden files
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name.starts_with("._") {
                return false;
            }
        }

        // Check extension
        const SUPPORTED: &[&str] = &["wav", "aiff", "aif", "mp3", "flac", "m4a"];
        path.extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| SUPPORTED.contains(&ext.to_lowercase().as_str()))
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_is_audio_file() {
        let temp = TempDir::new().unwrap();
        let watcher = Watcher::new(temp.path()).unwrap();

        // Create test files
        let audio = temp.path().join("test.wav");
        fs::write(&audio, b"fake audio").unwrap();

        let not_audio = temp.path().join("test.txt");
        fs::write(&not_audio, b"text").unwrap();

        let hidden = temp.path().join(".hidden.wav");
        fs::write(&hidden, b"hidden").unwrap();

        assert!(watcher.is_audio_file(&audio));
        assert!(!watcher.is_audio_file(&not_audio));
        assert!(!watcher.is_audio_file(&hidden));
    }
}
