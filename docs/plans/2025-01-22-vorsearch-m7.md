# VORendersSearch M7 Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement file watching with FSEvents so the indexer automatically detects and processes new/modified audio files without manual re-runs.

**Architecture:** Add file watcher to vrs-index using notify crate with FSEvents backend, handle file events (create/modify/delete), integrate with existing ingestor.

**Tech Stack:** notify crate (FSEvents), existing vrs-index infrastructure

---

## Context

Currently, users must manually run `vrs-index --once` to index new files. M7 adds automatic detection:
- Watch `/Users/delgaudm/Dropbox/VO Renders` for changes
- Auto-index new/modified files
- Remove deleted files from database
- Run continuously in the background

This makes the system convenient for daily use - record a new voiceover, save it, and it's automatically indexed and searchable within minutes.

---

## Task 1: Implement File Watcher Module

**Files:**
- Create: `crates/vrs-index/src/watcher.rs`
- Modify: `crates/vrs-index/src/main.rs`
- Modify: `crates/vrs-index/Cargo.toml`

**Step 1: Create watcher module**

crates/vrs-index/src/watcher.rs:
```rust
//! File system watcher for automatic indexing

use anyhow::{Context, Result};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher as NotifyWatcher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::time::Duration;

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
    /// Returns Some(paths) if files changed, None if no event within timeout
    pub fn wait_for_event(&self, timeout: Duration) -> Option<Vec<PathBuf>> {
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
    fn process_event(&self, event: Event) -> Option<Vec<PathBuf>> {
        match event.kind {
            EventKind::Create(_) | EventKind::Modify(_) => {
                let audio_files: Vec<PathBuf> = event
                    .paths
                    .into_iter()
                    .filter(|p| self.is_audio_file(p))
                    .collect();

                if !audio_files.is_empty() {
                    Some(audio_files)
                } else {
                    None
                }
            }
            EventKind::Remove(_) => {
                // Handle file deletion
                let audio_files: Vec<PathBuf> = event
                    .paths
                    .into_iter()
                    .filter(|p| self.is_audio_file(p))
                    .collect();

                if !audio_files.is_empty() {
                    println!("Files removed: {} files", audio_files.len());
                    // Note: Actual deletion from DB should be handled by caller
                }
                None
            }
            _ => None,
        }
    }

    /// Check if a path is a supported audio file
    fn is_audio_file(&self, path: &Path) -> bool {
        if !path.is_file() {
            return false;
        }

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
```

**Step 2: Add watcher module to main.rs**

crates/vrs-index/src/main.rs - add at top:
```rust
mod config;
mod ingestor;
mod scanner;
mod watcher;  // Add this

use watcher::Watcher;  // Add this
```

**Step 3: Update main.rs to use watcher**

Replace the main function in crates/vrs-index/src/main.rs:

```rust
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

    // Watch loop
    loop {
        // Check for events with 5-second timeout
        if let Some(paths) = watcher.wait_for_event(std::time::Duration::from_secs(5)) {
            println!("\n{} file(s) changed, processing...", paths.len());
            for path in paths {
                if let Err(e) = ingestor.ingest_file(&db, &path) {
                    eprintln!("Error ingesting {}: {}", path.display(), e);
                }
            }
            println!("Changes processed");
        }

        // Check for Ctrl-C (handled by default signal handler)
        // The loop will exit when the process receives SIGINT
    }
}
```

**Step 4: Build and test**

```bash
cargo build --release -p vrs-index
```

Expected: Clean build

**Step 5: Test file watching**

```bash
# Terminal 1: Start watcher
./target/release/vrs-index --root test-watch --db test-watch.db

# Terminal 2: Create a new audio file
cp "some-audio.mp3" test-watch/new-file.mp3

# Terminal 1 should show:
# "1 file(s) changed, processing..."
# "Ingesting: test-watch/new-file.mp3"
# "Changes processed"
```

**Step 6: Commit file watcher**

```bash
git add crates/vrs-index/src/watcher.rs crates/vrs-index/src/main.rs
git commit -m "feat: add file watching with FSEvents

- Implement Watcher using notify crate with FSEvents
- Detect create/modify events for audio files
- Filter hidden files and non-audio files
- Integrate watcher into main indexer loop
- Auto-process new/modified files
- Add graceful watch mode (Ctrl-C to exit)

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Add Signal Handling for Graceful Shutdown

**Files:**
- Modify: `crates/vrs-index/Cargo.toml`
- Modify: `crates/vrs-index/src/main.rs`

**Step 1: Add ctrlc dependency**

Add to workspace Cargo.toml:
```toml
[workspace.dependencies]
# ... existing dependencies ...
ctrlc = "3.4"
```

Add to crates/vrs-index/Cargo.toml:
```toml
[dependencies]
# ... existing dependencies ...
ctrlc = { workspace = true }
```

**Step 2: Add signal handler to main.rs**

At the top of main.rs:
```rust
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
```

In the main function, before the watch loop:
```rust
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
        // Check for events with 1-second timeout
        if let Some(paths) = watcher.wait_for_event(std::time::Duration::from_secs(1)) {
            println!("\n{} file(s) changed, processing...", paths.len());
            for path in paths {
                if let Err(e) = ingestor.ingest_file(&db, &path) {
                    eprintln!("Error ingesting {}: {}", path.display(), e);
                }
            }
            println!("Changes processed");
        }
    }

    println!("Indexer stopped");
    Ok(())
```

**Step 3: Test graceful shutdown**

```bash
# Start watcher
./target/release/vrs-index

# Press Ctrl-C
# Should see: "Received Ctrl-C, shutting down gracefully..."
# Should see: "Indexer stopped"
# Should exit cleanly
```

**Step 4: Commit signal handling**

```bash
git add Cargo.toml crates/vrs-index/Cargo.toml crates/vrs-index/src/main.rs
git commit -m "feat: add graceful shutdown with Ctrl-C handler

- Add ctrlc dependency for signal handling
- Implement AtomicBool flag for clean shutdown
- Exit watch loop gracefully on SIGINT
- Print shutdown message for user feedback

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Add File Deletion Handling

**Files:**
- Modify: `crates/vrs-core/src/db.rs`
- Modify: `crates/vrs-index/src/watcher.rs`
- Modify: `crates/vrs-index/src/main.rs`

**Step 1: Add delete_file method to Database**

crates/vrs-core/src/db.rs - add method to Database impl:
```rust
impl Database {
    // ... existing methods ...

    /// Delete a file and its segments from the database
    pub fn delete_file_by_path(&self, rel_path: &str) -> Result<bool> {
        let rows_affected = self.conn().execute(
            "DELETE FROM files WHERE rel_path = ?1",
            [rel_path],
        )?;

        Ok(rows_affected > 0)
    }

    /// Get relative path for an absolute path
    pub fn abs_to_rel_path(&self, root: &Path, abs_path: &Path) -> String {
        abs_path
            .strip_prefix(root)
            .unwrap_or(abs_path)
            .to_string_lossy()
            .to_string()
    }
}
```

**Step 2: Update watcher to return deletion events**

crates/vrs-index/src/watcher.rs - modify process_event:

```rust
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
                    .filter(|p| self.is_audio_file(p))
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
```

Add FileEvent enum at the top of watcher.rs:
```rust
/// File system event type
#[derive(Debug)]
pub enum FileEvent {
    Modified(Vec<PathBuf>),
    Deleted(Vec<PathBuf>),
}
```

Update wait_for_event return type:
```rust
    pub fn wait_for_event(&self, timeout: Duration) -> Option<FileEvent> {
        // ... same implementation, but return FileEvent
    }
```

**Step 3: Update main.rs to handle deletions**

```rust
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
```

**Step 4: Test deletion handling**

```bash
# Terminal 1: Start watcher
./target/release/vrs-index --root test-watch --db test-watch.db

# Terminal 2: Delete a file
rm test-watch/some-file.mp3

# Terminal 1 should show:
# "1 file(s) deleted, removing from index..."
# "  Removed: some-file.mp3"
# "Deletions processed"
```

**Step 5: Commit deletion handling**

```bash
git add crates/vrs-core/src/db.rs crates/vrs-index/src/watcher.rs crates/vrs-index/src/main.rs
git commit -m "feat: add file deletion handling

- Add delete_file_by_path method to Database
- Add FileEvent enum to distinguish create/modify/delete
- Handle file deletion events in watch loop
- Remove deleted files from database automatically
- Add logging for deletion operations

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 4: Update Documentation

**Files:**
- Modify: `docs/USAGE.md`
- Modify: `docs/INSTALL.md`

**Step 1: Add file watching section to USAGE.md**

Add after "Indexing Audio Files" section:

```markdown
### Watch Mode (Automatic Indexing)

Run the indexer in watch mode to automatically detect and index new/modified files:

```bash
./target/release/vrs-index
```

**What happens:**
1. Performs initial scan and indexing
2. Starts watching `/Users/delgaudm/Dropbox/VO Renders` for changes
3. Automatically indexes new or modified audio files
4. Removes deleted files from the database
5. Runs continuously until you press Ctrl-C

**Output:**
```
VORendersSearch Indexer
Root: /Users/delgaudm/Dropbox/VO Renders
DB: ~/Library/Application Support/VORendersSearch/index.db

Database initialized (schema v1)
Loading whisper model: models/ggml-medium.en.bin
Model loaded successfully

Initial indexing complete!

Starting file watcher...
Watching for changes (Ctrl-C to exit)

2 file(s) changed, processing...
Ingesting: VO Renders/new-recording.wav
  Transcribing...
  Got 15 segments
  Done
Changes processed
```

**Use Cases:**
- Leave running in the background while you work
- New recordings are automatically indexed within minutes
- No need to manually re-run the indexer
- Deleted files are automatically removed from search results

**Running as a Background Service:**
See `docs/INSTALL.md` for launchd configuration to run automatically on login.
```

**Step 2: Add launchd section to INSTALL.md**

Add new section:

```markdown
## Running as a Background Service (Optional)

You can configure vrs-index to run automatically in the background using launchd.

### Create Launch Agent

Create file: `~/Library/LaunchAgents/com.vorsearch.indexer.plist`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.vorsearch.indexer</string>

    <key>ProgramArguments</key>
    <array>
        <string>/Users/delgaudm/Dropbox/dev/VORendersSearch/target/release/vrs-index</string>
    </array>

    <key>RunAtLoad</key>
    <true/>

    <key>KeepAlive</key>
    <true/>

    <key>StandardOutPath</key>
    <string>/Users/delgaudm/Library/Logs/vrs-index.log</string>

    <key>StandardErrorPath</key>
    <string>/Users/delgaudm/Library/Logs/vrs-index-error.log</string>

    <key>EnvironmentVariables</key>
    <dict>
        <key>VRS_ROOT</key>
        <string>/Users/delgaudm/Dropbox/VO Renders</string>
        <key>VRS_MODEL</key>
        <string>/Users/delgaudm/Dropbox/dev/VORendersSearch/models/ggml-medium.en.bin</string>
    </dict>
</dict>
</plist>
```

### Load the Service

```bash
# Load the service
launchctl load ~/Library/LaunchAgents/com.vorsearch.indexer.plist

# Check if running
launchctl list | grep vorsearch

# View logs
tail -f ~/Library/Logs/vrs-index.log

# Unload the service
launchctl unload ~/Library/LaunchAgents/com.vorsearch.indexer.plist
```

**Note:** Adjust paths to match your installation location.
```

**Step 3: Update Current Status**

Update "Current Status" in USAGE.md:

```markdown
## Current Status (M7)

✅ **Implemented:**
- Repository structure and build system
- Core data types (FileRecord, SegmentRecord, QueryResult)
- Fast file hashing (xxhash64)
- Media probing with ffprobe
- SQLite database with FTS5
- Text normalization (Unicode, lowercase, punctuation, numbers)
- Real whisper.cpp transcription (medium.en model)
- Retry logic with exponential backoff
- Search service with BM25 ranking
- vorsearch CLI tool (pretty + JSON output)
- **File watching with FSEvents** ← NEW
- **Automatic indexing of new/modified files** ← NEW
- **Automatic deletion handling** ← NEW
- **Graceful shutdown (Ctrl-C)** ← NEW

⏳ **Coming Next:**
- M10: Acceptance tests and fixtures
```

**Step 4: Commit documentation**

```bash
git add docs/USAGE.md docs/INSTALL.md
git commit -m "docs: add file watching documentation

- Document watch mode usage
- Add launchd configuration for background service
- Update current status for M7 completion
- Add troubleshooting tips for file watching

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Handoff to User

After all tasks complete:

**You'll be able to:**
1. Run `vrs-index` without `--once` flag for continuous watching
2. Add new audio files and see them automatically indexed
3. Delete files and see them removed from search
4. Press Ctrl-C for graceful shutdown
5. (Optional) Configure as launchd service for always-on indexing

**Testing Checklist:**
1. ✅ Build succeeds
2. ✅ Watch mode starts and shows "Watching for changes"
3. ✅ New file added → automatically indexed
4. ✅ Existing file modified → automatically re-indexed
5. ✅ File deleted → removed from database
6. ✅ Ctrl-C → graceful shutdown
7. ✅ Search finds newly-indexed files

**Next Steps:**
- Test file watching with real workflow
- Consider setting up as launchd service
- Then: M10 (acceptance tests) for final validation
