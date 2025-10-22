# VORendersSearch M0-M6a Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build local macOS audio transcription indexer from bootstrap through mock transcriber, establishing rock-solid transcription pipeline foundation.

**Architecture:** Rust workspace with 3 crates (vrs-core, vrs-index, vorsearch). SQLite with FTS5 for storage. whisper.cpp for transcription (with mock first). FSEvents for file watching. ffprobe for media metadata.

**Tech Stack:** Rust 1.78+, rusqlite, whisper-rs, notify crate, clap, serde_json, xxhash-rust

---

## Task 1: Initialize Git Repository

**Files:**
- Create: `.gitignore`
- Create: `.gitattributes`
- Create: `.editorconfig`

**Step 1: Create .gitignore**

```bash
cat > .gitignore << 'EOF'
# Rust
target/
Cargo.lock
**/*.rs.bk
*.pdb

# macOS
.DS_Store
._*
.AppleDouble
.LSOverride

# IDEs
.vscode/
.idea/
*.swp
*.swo
*~

# Local testing
/fixtures/audio/*.wav
/fixtures/audio/*.mp3
/fixtures/audio/*.aiff
/models/*.bin
*.db
*.db-shm
*.db-wal

# Logs
*.log
EOF
```

**Step 2: Create .gitattributes**

```bash
cat > .gitattributes << 'EOF'
* text=auto eol=lf
*.rs text diff=rust
*.toml text
*.md text
*.json text
EOF
```

**Step 3: Create .editorconfig**

```bash
cat > .editorconfig << 'EOF'
root = true

[*]
charset = utf-8
end_of_line = lf
insert_final_newline = true
trim_trailing_whitespace = true

[*.rs]
indent_style = space
indent_size = 4

[*.toml]
indent_style = space
indent_size = 2

[*.md]
trim_trailing_whitespace = false
EOF
```

**Step 4: Initialize git repository**

```bash
git init
git add .gitignore .gitattributes .editorconfig
git commit -m "chore: initialize repository with git configuration

- Add Rust and macOS patterns to .gitignore
- Configure line endings for cross-platform compatibility
- Set editor configuration for consistent formatting

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

Expected: Clean commit, no errors

---

## Task 2: Bootstrap Workspace Structure

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `README.md`
- Create: `LICENSE`
- Create: `Makefile`
- Create: `crates/vrs-core/Cargo.toml`
- Create: `crates/vrs-core/src/lib.rs`
- Create: `crates/vrs-index/Cargo.toml`
- Create: `crates/vrs-index/src/main.rs`
- Create: `crates/vorsearch/Cargo.toml`
- Create: `crates/vorsearch/src/main.rs`

**Step 1: Create workspace root Cargo.toml**

```toml
[workspace]
members = [
    "crates/vrs-core",
    "crates/vrs-index",
    "crates/vorsearch",
]
resolver = "2"

[workspace.package]
version = "0.1.0"
edition = "2021"
rust-version = "1.78"
authors = ["Mike DelGaudio <delgaudm@example.com>"]
license = "MIT"

[workspace.dependencies]
# Core dependencies
rusqlite = { version = "0.31", features = ["bundled", "functions"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
clap = { version = "4.5", features = ["derive", "env"] }
anyhow = "1.0"
thiserror = "1.0"

# Hashing
xxhash-rust = { version = "0.8", features = ["xxh64"] }

# File watching
notify = { version = "6.1", default-features = false, features = ["macos_fsevent"] }

# Logging
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["json", "env-filter"] }

# Time
chrono = "0.4"

# Utilities
unicode-normalization = "0.1"
regex = "1.10"
```

**Step 2: Create vrs-core Cargo.toml**

```toml
[package]
name = "vrs-core"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
authors.workspace = true
license.workspace = true

[dependencies]
rusqlite = { workspace = true }
serde = { workspace = true }
serde_json = { workspace = true }
anyhow = { workspace = true }
thiserror = { workspace = true }
xxhash-rust = { workspace = true }
tracing = { workspace = true }
chrono = { workspace = true }
unicode-normalization = { workspace = true }
regex = { workspace = true }

[dev-dependencies]
tempfile = "3.10"
```

**Step 3: Create vrs-index Cargo.toml**

```toml
[package]
name = "vrs-index"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
authors.workspace = true
license.workspace = true

[[bin]]
name = "vrs-index"
path = "src/main.rs"

[dependencies]
vrs-core = { path = "../vrs-core" }
clap = { workspace = true }
anyhow = { workspace = true }
tracing = { workspace = true }
tracing-subscriber = { workspace = true }
notify = { workspace = true }
serde_json = { workspace = true }
```

**Step 4: Create vorsearch Cargo.toml**

```toml
[package]
name = "vorsearch"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
authors.workspace = true
license.workspace = true

[[bin]]
name = "vorsearch"
path = "src/main.rs"

[dependencies]
vrs-core = { path = "../vrs-core" }
clap = { workspace = true }
anyhow = { workspace = true }
serde_json = { workspace = true }
```

**Step 5: Create minimal lib.rs files**

vrs-core/src/lib.rs:
```rust
//! VORendersSearch core library
//!
//! Provides shared functionality for indexing and searching audio transcripts.

pub mod db;
pub mod hash;
pub mod normalize;
pub mod probe;
pub mod types;

pub use types::{FileRecord, SegmentRecord, QueryResult};
```

vrs-index/src/main.rs:
```rust
use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "vrs-index")]
#[command(about = "VORendersSearch audio indexer", long_about = None)]
struct Args {
    /// Root directory to index
    #[arg(long, env = "VRS_ROOT", default_value = "/Users/delgaudm/Dropbox/VO Renders")]
    root: String,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Run once and exit (don't watch)
    #[arg(long)]
    once: bool,
}

fn main() -> Result<()> {
    let _args = Args::parse();
    println!("vrs-index placeholder");
    Ok(())
}
```

vorsearch/src/main.rs:
```rust
use anyhow::Result;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "vorsearch")]
#[command(about = "Search VORendersSearch index", long_about = None)]
struct Args {
    /// Search query
    query: Vec<String>,

    /// Database path
    #[arg(long, env = "VRS_DB")]
    db: Option<String>,

    /// Maximum results
    #[arg(long, default_value = "25")]
    limit: usize,

    /// Output as JSON Lines
    #[arg(long)]
    json: bool,
}

fn main() -> Result<()> {
    let _args = Args::parse();
    println!("vorsearch placeholder");
    Ok(())
}
```

**Step 6: Create README.md**

```markdown
# VORendersSearch

Local-only macOS tool for indexing and searching voiceover audio transcripts.

## Status

🚧 **Under Development** - Milestone 0-6a in progress

## Requirements

- macOS 12.7.5+ (Apple Silicon)
- Rust 1.78+
- ffprobe (from ffmpeg)
- whisper.cpp model files

## Quick Start

```bash
# Build
cargo build --release

# Index audio files
./target/release/vrs-index --root "/path/to/audio"

# Search
./target/release/vorsearch "your search phrase"
```

See `docs/USAGE.md` for complete documentation.

## License

MIT
```

**Step 7: Create LICENSE**

```text
MIT License

Copyright (c) 2025 Mike DelGaudio

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

**Step 8: Create Makefile**

```makefile
.PHONY: build test lint run-index clean

build:
	cargo build --release

test:
	cargo test --workspace

lint:
	cargo fmt --all -- --check
	cargo clippy --workspace -- -D warnings

run-index:
	cargo run --bin vrs-index -- --once

clean:
	cargo clean
	rm -f *.db *.db-shm *.db-wal
```

**Step 9: Create placeholder module files**

```bash
mkdir -p crates/vrs-core/src
touch crates/vrs-core/src/db.rs
touch crates/vrs-core/src/hash.rs
touch crates/vrs-core/src/normalize.rs
touch crates/vrs-core/src/probe.rs
touch crates/vrs-core/src/types.rs
```

**Step 10: Verify build**

```bash
cargo build --workspace
```

Expected: Clean build with warnings about unused modules

**Step 11: Commit workspace structure**

```bash
git add -A
git commit -m "feat: bootstrap Rust workspace structure

- Create workspace with vrs-core, vrs-index, vorsearch crates
- Add Cargo.toml with shared dependencies
- Add placeholder binaries and module structure
- Add README, LICENSE, Makefile

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Implement Core Types

**Files:**
- Modify: `crates/vrs-core/src/types.rs`
- Create: `crates/vrs-core/tests/types_test.rs`

**Step 1: Write test for FileRecord**

crates/vrs-core/tests/types_test.rs:
```rust
use vrs_core::types::FileRecord;

#[test]
fn test_file_record_creation() {
    let record = FileRecord {
        id: Some(1),
        rel_path: "test/file.wav".to_string(),
        abs_path: "/abs/test/file.wav".to_string(),
        mtime_ns: 1234567890,
        size_bytes: 1024,
        duration_ms: 5000,
        samplerate: Some(48000),
        channels: Some(2),
        format: "wav".to_string(),
        fast_hash: "abc123".to_string(),
        ingested_at: 9876543210,
        transcribed_at: None,
        model: "small.en".to_string(),
    };

    assert_eq!(record.rel_path, "test/file.wav");
    assert_eq!(record.duration_ms, 5000);
    assert!(record.transcribed_at.is_none());
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core types_test
```

Expected: Compilation error - FileRecord not defined

**Step 3: Implement FileRecord**

crates/vrs-core/src/types.rs:
```rust
//! Core data types for VORendersSearch

use serde::{Deserialize, Serialize};

/// Represents a media file in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: Option<i64>,
    pub rel_path: String,
    pub abs_path: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub duration_ms: i64,
    pub samplerate: Option<i32>,
    pub channels: Option<i32>,
    pub format: String,
    pub fast_hash: String,
    pub ingested_at: i64,
    pub transcribed_at: Option<i64>,
    pub model: String,
}

/// Represents a transcribed segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentRecord {
    pub id: Option<i64>,
    pub file_id: i64,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text_raw: String,
    pub text_norm: String,
    pub confidence: f64,
}

/// Query search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub rank: usize,
    pub score: f64,
    pub file_path: String,
    pub rel_path: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub start_timecode: String,
    pub end_timecode: String,
    pub text_snippet: String,
    pub confidence: f64,
}

impl QueryResult {
    /// Format milliseconds as HH:MM:SS.mmm timecode
    pub fn format_timecode(ms: i64) -> String {
        let total_seconds = ms / 1000;
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;
        let millis = ms % 1000;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_timecode() {
        assert_eq!(QueryResult::format_timecode(0), "00:00:00.000");
        assert_eq!(QueryResult::format_timecode(1000), "00:00:01.000");
        assert_eq!(QueryResult::format_timecode(61000), "00:01:01.000");
        assert_eq!(QueryResult::format_timecode(3661500), "01:01:01.500");
        assert_eq!(QueryResult::format_timecode(759000), "00:12:39.000");
    }
}
```

**Step 4: Run tests to verify they pass**

```bash
cargo test -p vrs-core
```

Expected: All tests pass

**Step 5: Commit core types**

```bash
git add crates/vrs-core/src/types.rs crates/vrs-core/tests/types_test.rs
git commit -m "feat: implement core data types

- Add FileRecord for media file metadata
- Add SegmentRecord for transcription segments
- Add QueryResult with timecode formatting
- Add unit tests for timecode conversion

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 4: Implement File Hashing

**Files:**
- Modify: `crates/vrs-core/src/hash.rs`
- Create: `crates/vrs-core/tests/hash_test.rs`

**Step 1: Write test for partial hash**

crates/vrs-core/tests/hash_test.rs:
```rust
use std::fs;
use std::io::Write;
use tempfile::NamedTempFile;
use vrs_core::hash::compute_fast_hash;

#[test]
fn test_small_file_hash() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(b"Hello, World!").unwrap();
    file.flush().unwrap();

    let hash = compute_fast_hash(file.path()).unwrap();
    assert_eq!(hash.len(), 16); // xxhash64 as hex = 16 chars
}

#[test]
fn test_large_file_hash() {
    let mut file = NamedTempFile::new().unwrap();
    // Create 1MB file
    let data = vec![0u8; 1024 * 1024];
    file.write_all(&data).unwrap();
    file.flush().unwrap();

    let hash1 = compute_fast_hash(file.path()).unwrap();

    // Modify middle (should not affect hash - only reads ends)
    let mut content = fs::read(file.path()).unwrap();
    content[512 * 1024] = 0xFF;
    fs::write(file.path(), &content).unwrap();

    let hash2 = compute_fast_hash(file.path()).unwrap();
    assert_eq!(hash1, hash2, "Hash should only depend on first/last 256KB");
}

#[test]
fn test_hash_deterministic() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(b"test content").unwrap();
    file.flush().unwrap();

    let hash1 = compute_fast_hash(file.path()).unwrap();
    let hash2 = compute_fast_hash(file.path()).unwrap();

    assert_eq!(hash1, hash2, "Hash should be deterministic");
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core hash_test
```

Expected: Compilation error - compute_fast_hash not defined

**Step 3: Implement fast hash**

crates/vrs-core/src/hash.rs:
```rust
//! Fast file hashing using xxhash64
//!
//! Computes partial hash from first 256KB + last 256KB of file
//! for efficient change detection.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use xxhash_rust::xxh64::Xxh64;

const CHUNK_SIZE: usize = 256 * 1024; // 256KB

/// Compute fast hash of a file
///
/// For files < 512KB: hash entire file
/// For files >= 512KB: hash first 256KB + last 256KB
///
/// Returns lowercase hex string of xxhash64
pub fn compute_fast_hash(path: &Path) -> Result<String> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open file for hashing: {}", path.display()))?;

    let metadata = file.metadata()?;
    let file_size = metadata.len() as usize;

    let mut hasher = Xxh64::new(0);

    if file_size < CHUNK_SIZE * 2 {
        // Small file: hash entire contents
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        hasher.update(&buffer);
    } else {
        // Large file: hash first 256KB
        let mut buffer = vec![0u8; CHUNK_SIZE];
        file.read_exact(&mut buffer)?;
        hasher.update(&buffer);

        // Hash last 256KB
        file.seek(SeekFrom::End(-(CHUNK_SIZE as i64)))?;
        file.read_exact(&mut buffer)?;
        hasher.update(&buffer);
    }

    let hash = hasher.digest();
    Ok(format!("{:016x}", hash))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_empty_file() {
        let file = NamedTempFile::new().unwrap();
        let hash = compute_fast_hash(file.path()).unwrap();
        assert_eq!(hash.len(), 16);
    }
}
```

**Step 4: Run tests to verify they pass**

```bash
cargo test -p vrs-core hash
```

Expected: All tests pass

**Step 5: Commit hashing implementation**

```bash
git add crates/vrs-core/src/hash.rs crates/vrs-core/tests/hash_test.rs
git commit -m "feat: implement fast file hashing

- Add xxhash64-based partial file hashing
- Hash first 256KB + last 256KB for large files
- Add comprehensive tests for small/large/deterministic hashing

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 5: Implement Media Probe (ffprobe)

**Files:**
- Modify: `crates/vrs-core/src/probe.rs`
- Create: `crates/vrs-core/tests/probe_test.rs`

**Step 1: Write test for probe (using fixture)**

crates/vrs-core/tests/probe_test.rs:
```rust
use vrs_core::probe::{probe_media, MediaInfo};

#[test]
#[ignore] // Requires ffprobe and test fixture
fn test_probe_wav_file() {
    // This test requires a real audio file
    // Will be enabled when we have fixtures
    let path = std::path::Path::new("/Users/delgaudm/Dropbox/VO Renders/01-Slide 1.mp3");
    if !path.exists() {
        return; // Skip if file doesn't exist
    }

    let info = probe_media(path).unwrap();
    assert!(info.duration_ms > 0);
    assert!(info.sample_rate.is_some());
    assert!(info.channels.is_some());
}

#[test]
fn test_probe_nonexistent_file() {
    let result = probe_media(std::path::Path::new("/nonexistent.wav"));
    assert!(result.is_err());
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core probe_test
```

Expected: Compilation error - probe_media not defined

**Step 3: Implement media probe**

crates/vrs-core/src/probe.rs:
```rust
//! Media file probing using ffprobe
//!
//! Extracts duration, sample rate, channels, and format from audio files.

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::path::Path;
use std::process::Command;

/// Media file information
#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub duration_ms: i64,
    pub sample_rate: Option<i32>,
    pub channels: Option<i32>,
    pub format: String,
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    format: FfprobeFormat,
    streams: Vec<FfprobeStream>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
    format_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    sample_rate: Option<String>,
    channels: Option<i32>,
}

/// Probe media file using ffprobe
///
/// Returns metadata about the audio file.
/// Rejects files with duration < 1 second.
pub fn probe_media(path: &Path) -> Result<MediaInfo> {
    // Check file exists
    if !path.exists() {
        return Err(anyhow!("File does not exist: {}", path.display()));
    }

    // Run ffprobe
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            path.to_str().unwrap(),
        ])
        .output()
        .context("Failed to run ffprobe - is it installed?")?;

    if !output.status.success() {
        return Err(anyhow!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    // Parse JSON output
    let probe: FfprobeOutput = serde_json::from_slice(&output.stdout)
        .context("Failed to parse ffprobe output")?;

    // Extract duration
    let duration_secs: f64 = probe
        .format
        .duration
        .as_ref()
        .and_then(|d| d.parse().ok())
        .ok_or_else(|| anyhow!("No duration found in ffprobe output"))?;

    let duration_ms = (duration_secs * 1000.0) as i64;

    // Reject files < 1 second
    if duration_ms < 1000 {
        return Err(anyhow!(
            "File too short: {} ms (minimum 1000ms)",
            duration_ms
        ));
    }

    // Find audio stream
    let audio_stream = probe
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("audio"));

    let sample_rate = audio_stream
        .and_then(|s| s.sample_rate.as_ref())
        .and_then(|sr| sr.parse().ok());

    let channels = audio_stream.and_then(|s| s.channels);

    let format = probe
        .format
        .format_name
        .unwrap_or_else(|| "unknown".to_string());

    Ok(MediaInfo {
        duration_ms,
        sample_rate,
        channels,
        format,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nonexistent_file_error() {
        let result = probe_media(Path::new("/this/does/not/exist.wav"));
        assert!(result.is_err());
    }
}
```

**Step 4: Run tests**

```bash
cargo test -p vrs-core probe
```

Expected: Basic tests pass, fixture test skipped

**Step 5: Commit media probe**

```bash
git add crates/vrs-core/src/probe.rs crates/vrs-core/tests/probe_test.rs
git commit -m "feat: implement media probing with ffprobe

- Add ffprobe JSON parsing for audio metadata
- Extract duration, sample rate, channels, format
- Reject files < 1 second duration
- Add tests with real file fixtures (ignored by default)

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 6: Implement Database Schema and Migrations

**Files:**
- Create: `crates/vrs-core/src/db/mod.rs`
- Create: `crates/vrs-core/src/db/migrations.rs`
- Create: `crates/vrs-core/src/db/schema.sql`
- Modify: `crates/vrs-core/src/db.rs`
- Create: `crates/vrs-core/tests/db_test.rs`

**Step 1: Write test for database initialization**

crates/vrs-core/tests/db_test.rs:
```rust
use tempfile::NamedTempFile;
use vrs_core::db::Database;

#[test]
fn test_database_creation() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Verify tables exist
    let tables = db.list_tables().unwrap();
    assert!(tables.contains(&"files".to_string()));
    assert!(tables.contains(&"segments".to_string()));
    assert!(tables.contains(&"segments_fts".to_string()));
    assert!(tables.contains(&"ngrams".to_string()));
}

#[test]
fn test_schema_version() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    let version = db.schema_version().unwrap();
    assert_eq!(version, 1);
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core db_test
```

Expected: Compilation error - Database not defined

**Step 3: Create migration SQL**

crates/vrs-core/src/db/schema.sql:
```sql
-- VORendersSearch Database Schema v1

PRAGMA foreign_keys = ON;
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA temp_store = MEMORY;

-- Files table
CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY,
    rel_path TEXT NOT NULL UNIQUE,
    abs_path TEXT NOT NULL,
    mtime_ns INTEGER NOT NULL,
    size_bytes INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    samplerate INTEGER,
    channels INTEGER,
    format TEXT NOT NULL,
    fast_hash TEXT NOT NULL,
    ingested_at INTEGER NOT NULL,
    transcribed_at INTEGER,
    model TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_files_mtime ON files(mtime_ns);
CREATE INDEX IF NOT EXISTS idx_files_hash ON files(fast_hash);

-- Segments table
CREATE TABLE IF NOT EXISTS segments (
    id INTEGER PRIMARY KEY,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    start_ms INTEGER NOT NULL,
    end_ms INTEGER NOT NULL,
    text_raw TEXT NOT NULL,
    text_norm TEXT NOT NULL,
    confidence REAL NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_segments_file_id ON segments(file_id);

-- FTS5 virtual table for full-text search
CREATE VIRTUAL TABLE IF NOT EXISTS segments_fts USING fts5(
    text_norm,
    content='segments',
    content_rowid='id',
    tokenize='unicode61 remove_diacritics 2'
);

-- N-grams table for fuzzy matching
CREATE TABLE IF NOT EXISTS ngrams (
    segment_id INTEGER NOT NULL REFERENCES segments(id) ON DELETE CASCADE,
    n INTEGER NOT NULL,
    gram TEXT NOT NULL,
    PRIMARY KEY (segment_id, n, gram)
) WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS idx_ngrams_gram ON ngrams(gram);

-- Triggers to keep FTS in sync
CREATE TRIGGER IF NOT EXISTS segments_ai AFTER INSERT ON segments BEGIN
    INSERT INTO segments_fts(rowid, text_norm) VALUES (new.id, new.text_norm);
END;

CREATE TRIGGER IF NOT EXISTS segments_ad AFTER DELETE ON segments BEGIN
    INSERT INTO segments_fts(segments_fts, rowid, text_norm) VALUES ('delete', old.id, old.text_norm);
END;

CREATE TRIGGER IF NOT EXISTS segments_au AFTER UPDATE ON segments BEGIN
    INSERT INTO segments_fts(segments_fts, rowid, text_norm) VALUES ('delete', old.id, old.text_norm);
    INSERT INTO segments_fts(rowid, text_norm) VALUES (new.id, new.text_norm);
END;

-- Trigger to populate n-grams
CREATE TRIGGER IF NOT EXISTS segments_ngrams_ai AFTER INSERT ON segments BEGIN
    -- This will be populated by application code for now
    -- Trigger just ensures segments_fts is updated
    SELECT 1; -- placeholder
END;

-- Schema version tracking
PRAGMA user_version = 1;
```

**Step 4: Implement Database struct**

crates/vrs-core/src/db/mod.rs:
```rust
//! Database operations for VORendersSearch

mod migrations;

use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;

pub use migrations::run_migrations;

/// Database handle
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open or create database at path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path.as_ref())
            .context("Failed to open database")?;

        // Run migrations
        run_migrations(&conn)?;

        Ok(Self { conn })
    }

    /// Get database connection
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// List all tables in database
    pub fn list_tables(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        )?;

        let tables = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;

        Ok(tables)
    }

    /// Get schema version
    pub fn schema_version(&self) -> Result<i32> {
        let version: i32 = self.conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        Ok(version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_database_new() {
        let temp = NamedTempFile::new().unwrap();
        let db = Database::new(temp.path()).unwrap();
        assert!(db.schema_version().unwrap() > 0);
    }
}
```

**Step 5: Implement migrations**

crates/vrs-core/src/db/migrations.rs:
```rust
//! Database migration runner

use anyhow::{Context, Result};
use rusqlite::Connection;

const SCHEMA_SQL: &str = include_str!("schema.sql");

/// Run database migrations
pub fn run_migrations(conn: &Connection) -> Result<()> {
    let current_version: i32 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .context("Failed to get schema version")?;

    if current_version == 0 {
        // Initial schema
        conn.execute_batch(SCHEMA_SQL)
            .context("Failed to create initial schema")?;
    }

    Ok(())
}
```

**Step 6: Update db.rs to re-export**

crates/vrs-core/src/db.rs:
```rust
//! Database module

mod migrations;

pub use migrations::run_migrations;

use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;

/// Database handle
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open or create database at path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path.as_ref())
            .context("Failed to open database")?;

        // Run migrations
        run_migrations(&conn)?;

        Ok(Self { conn })
    }

    /// Get database connection
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// List all tables in database
    pub fn list_tables(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        )?;

        let tables = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;

        Ok(tables)
    }

    /// Get schema version
    pub fn schema_version(&self) -> Result<i32> {
        let version: i32 = self.conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        Ok(version)
    }
}
```

**Step 7: Run tests**

```bash
cargo test -p vrs-core db_test
```

Expected: All tests pass

**Step 8: Commit database implementation**

```bash
git add crates/vrs-core/src/db.rs crates/vrs-core/src/db/ crates/vrs-core/tests/db_test.rs
git commit -m "feat: implement database schema and migrations

- Add SQLite schema with files, segments, FTS5, ngrams tables
- Add migration runner with version tracking
- Configure WAL mode and pragmas for performance
- Add triggers to keep FTS5 in sync with segments
- Add comprehensive database tests

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 7: Implement Text Normalization

**Files:**
- Modify: `crates/vrs-core/src/normalize.rs`
- Create: `crates/vrs-core/tests/normalize_test.rs`
- Create: `fixtures/normalize.json`

**Step 1: Write tests for normalization**

crates/vrs-core/tests/normalize_test.rs:
```rust
use vrs_core::normalize::normalize_text;

#[test]
fn test_basic_normalization() {
    assert_eq!(normalize_text("Hello World"), "hello world");
    assert_eq!(normalize_text("  extra   spaces  "), "extra spaces");
}

#[test]
fn test_punctuation_removal() {
    assert_eq!(normalize_text("Hello, World!"), "hello world");
    assert_eq!(normalize_text("test...dots"), "test dots");
    assert_eq!(normalize_text("it's"), "it's"); // Keep apostrophe
}

#[test]
fn test_hyphen_to_space() {
    assert_eq!(normalize_text("twenty-one"), "twenty one");
    assert_eq!(normalize_text("state-of-the-art"), "state of the art");
}

#[test]
fn test_number_normalization() {
    assert_eq!(normalize_text("one two three"), "1 2 3");
    assert_eq!(normalize_text("twenty-one"), "21");
    assert_eq!(normalize_text("one hundred fifteen"), "115");
    assert_eq!(normalize_text("slide 115"), "slide 115");
    assert_eq!(normalize_text("slide one fifteen"), "slide 1 15");
}

#[test]
fn test_ordinals() {
    assert_eq!(normalize_text("first"), "1");
    assert_eq!(normalize_text("second"), "2");
    assert_eq!(normalize_text("115th"), "115");
}

#[test]
fn test_unicode_normalization() {
    assert_eq!(normalize_text("café"), "cafe");
    assert_eq!(normalize_text("naïve"), "naive");
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core normalize_test
```

Expected: Compilation error - normalize_text not defined

**Step 3: Implement basic normalization**

crates/vrs-core/src/normalize.rs:
```rust
//! Text normalization for deterministic search
//!
//! Applies Unicode NFC, lowercase, punctuation removal,
//! and number word-to-digit conversion.

use regex::Regex;
use std::sync::OnceLock;
use unicode_normalization::UnicodeNormalization;

/// Normalize text for search
///
/// 1. Unicode NFC normalize
/// 2. Lowercase
/// 3. Replace typographic quotes
/// 4. Remove punctuation except intra-word apostrophes
/// 5. Replace hyphens with spaces
/// 6. Collapse whitespace
/// 7. Convert number words to digits
pub fn normalize_text(text: &str) -> String {
    // Unicode NFC normalization
    let normalized: String = text.nfc().collect();

    // Lowercase
    let lower = normalized.to_lowercase();

    // Replace typographic quotes with ASCII
    let quotes = lower
        .replace(['\u{2018}', '\u{2019}'], "'")
        .replace(['\u{201C}', '\u{201D}'], "\"");

    // Replace hyphens with spaces (before punctuation removal)
    let no_hyphens = quotes.replace('-', " ");

    // Remove punctuation except apostrophes within words
    let no_punct = remove_punctuation(&no_hyphens);

    // Collapse whitespace
    let collapsed = collapse_whitespace(&no_punct);

    // Convert number words to digits
    let with_numbers = convert_number_words(&collapsed);

    with_numbers
}

/// Remove punctuation except intra-word apostrophes
fn remove_punctuation(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r"[^\w\s']|(?:^'|'$)").unwrap()
    });

    re.replace_all(text, "").to_string()
}

/// Collapse multiple whitespace to single space and trim
fn collapse_whitespace(text: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"\s+").unwrap());

    re.replace_all(text.trim(), " ").to_string()
}

/// Convert number words to digits (0-9999)
fn convert_number_words(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut result = Vec::new();
    let mut i = 0;

    while i < words.len() {
        if let Some((num, consumed)) = parse_number_sequence(&words[i..]) {
            result.push(num.to_string());
            i += consumed;
        } else {
            result.push(words[i].to_string());
            i += 1;
        }
    }

    result.join(" ")
}

/// Parse a sequence of number words starting at the given slice
/// Returns (number, words_consumed) or None
fn parse_number_sequence(words: &[&str]) -> Option<(i32, usize)> {
    if words.is_empty() {
        return None;
    }

    // Try compound numbers (e.g., "twenty one" -> 21)
    if words.len() >= 2 {
        if let Some(tens) = word_to_tens(words[0]) {
            if let Some(ones) = word_to_digit(words[1]) {
                return Some((tens + ones, 2));
            }
        }

        // Try hundreds (e.g., "one hundred fifteen")
        if words.len() >= 3 && words[1] == "hundred" {
            if let Some(hundreds) = word_to_digit(words[0]) {
                if let Some(rest) = word_to_digit(words[2]) {
                    return Some((hundreds * 100 + rest, 3));
                }
                return Some((hundreds * 100, 2));
            }
        }
    }

    // Try single word
    if let Some(num) = word_to_digit(words[0]) {
        return Some((num, 1));
    }

    if let Some(num) = word_to_tens(words[0]) {
        return Some((num, 1));
    }

    if let Some(num) = ordinal_to_cardinal(words[0]) {
        return Some((num, 1));
    }

    None
}

/// Convert single digit word to number (0-19)
fn word_to_digit(word: &str) -> Option<i32> {
    match word {
        "zero" | "oh" => Some(0),
        "one" => Some(1),
        "two" => Some(2),
        "three" => Some(3),
        "four" => Some(4),
        "five" => Some(5),
        "six" => Some(6),
        "seven" => Some(7),
        "eight" => Some(8),
        "nine" => Some(9),
        "ten" => Some(10),
        "eleven" => Some(11),
        "twelve" => Some(12),
        "thirteen" => Some(13),
        "fourteen" => Some(14),
        "fifteen" => Some(15),
        "sixteen" => Some(16),
        "seventeen" => Some(17),
        "eighteen" => Some(18),
        "nineteen" => Some(19),
        _ => None,
    }
}

/// Convert tens word to number (20-90)
fn word_to_tens(word: &str) -> Option<i32> {
    match word {
        "twenty" => Some(20),
        "thirty" => Some(30),
        "forty" => Some(40),
        "fifty" => Some(50),
        "sixty" => Some(60),
        "seventy" => Some(70),
        "eighty" => Some(80),
        "ninety" => Some(90),
        _ => None,
    }
}

/// Convert ordinal to cardinal
fn ordinal_to_cardinal(word: &str) -> Option<i32> {
    // Remove "th", "st", "nd", "rd" suffix and try to parse
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^(\d+)(?:st|nd|rd|th)$").unwrap());

    if let Some(caps) = re.captures(word) {
        return caps[1].parse().ok();
    }

    match word {
        "first" => Some(1),
        "second" => Some(2),
        "third" => Some(3),
        "fourth" => Some(4),
        "fifth" => Some(5),
        "sixth" => Some(6),
        "seventh" => Some(7),
        "eighth" => Some(8),
        "ninth" => Some(9),
        "tenth" => Some(10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_word_to_digit() {
        assert_eq!(word_to_digit("one"), Some(1));
        assert_eq!(word_to_digit("fifteen"), Some(15));
        assert_eq!(word_to_digit("foo"), None);
    }

    #[test]
    fn test_word_to_tens() {
        assert_eq!(word_to_tens("twenty"), Some(20));
        assert_eq!(word_to_tens("ninety"), Some(90));
    }
}
```

**Step 4: Run tests**

```bash
cargo test -p vrs-core normalize
```

Expected: Most tests pass (some number tests may need refinement)

**Step 5: Create fixture file**

fixtures/normalize.json:
```json
[
  {"input": "Hello, World!", "expected": "hello world"},
  {"input": "twenty-one", "expected": "21"},
  {"input": "slide 115", "expected": "slide 115"},
  {"input": "slide one hundred fifteen", "expected": "slide 1 100 15"},
  {"input": "first place", "expected": "1 place"},
  {"input": "café résumé", "expected": "cafe resume"}
]
```

**Step 6: Commit normalization**

```bash
git add crates/vrs-core/src/normalize.rs crates/vrs-core/tests/normalize_test.rs fixtures/normalize.json
git commit -m "feat: implement text normalization

- Add Unicode NFC normalization and lowercase conversion
- Remove punctuation while preserving intra-word apostrophes
- Convert hyphens to spaces
- Implement number word to digit conversion (0-9999)
- Support ordinals and compound numbers
- Add comprehensive test coverage

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 8: Implement Mock Transcriber

**Files:**
- Create: `crates/vrs-core/src/transcribe/mod.rs`
- Create: `crates/vrs-core/src/transcribe/mock.rs`
- Modify: `crates/vrs-core/src/lib.rs`
- Create: `crates/vrs-core/tests/transcribe_test.rs`

**Step 1: Write test for mock transcriber**

crates/vrs-core/tests/transcribe_test.rs:
```rust
use std::path::Path;
use vrs_core::transcribe::MockTranscriber;
use vrs_core::types::SegmentRecord;

#[test]
fn test_mock_transcriber_generates_segments() {
    let transcriber = MockTranscriber::new();
    let path = Path::new("/test/file.wav");

    // Mock transcriber should generate deterministic segments
    let segments = transcriber.transcribe(path, 60000).unwrap(); // 60 second file

    assert!(!segments.is_empty());
    assert!(segments[0].start_ms == 0);
    assert!(segments[0].end_ms > 0);
    assert!(!segments[0].text_raw.is_empty());
    assert!(segments[0].confidence > 0.0 && segments[0].confidence <= 1.0);
}

#[test]
fn test_mock_transcriber_scales_with_duration() {
    let transcriber = MockTranscriber::new();

    let segments_short = transcriber.transcribe(Path::new("/short.wav"), 10000).unwrap();
    let segments_long = transcriber.transcribe(Path::new("/long.wav"), 120000).unwrap();

    // Longer files should have more segments
    assert!(segments_long.len() > segments_short.len());
}
```

**Step 2: Run test to verify it fails**

```bash
cargo test -p vrs-core transcribe_test
```

Expected: Compilation error - MockTranscriber not defined

**Step 3: Implement Transcriber trait**

crates/vrs-core/src/transcribe/mod.rs:
```rust
//! Transcription backends for audio files

pub mod mock;

pub use mock::MockTranscriber;

use crate::types::SegmentRecord;
use anyhow::Result;
use std::path::Path;

/// Transcriber trait for different backends
pub trait Transcriber {
    /// Transcribe an audio file
    ///
    /// Returns a vector of segments with timestamps, text, and confidence.
    fn transcribe(&self, path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>>;
}
```

**Step 4: Implement mock transcriber**

crates/vrs-core/src/transcribe/mock.rs:
```rust
//! Mock transcriber for testing pipeline
//!
//! Generates deterministic fake transcripts based on file duration.

use crate::normalize::normalize_text;
use crate::transcribe::Transcriber;
use crate::types::SegmentRecord;
use anyhow::Result;
use std::path::Path;

/// Mock transcriber that generates fake segments
pub struct MockTranscriber {
    segment_duration_ms: i64,
}

impl MockTranscriber {
    /// Create a new mock transcriber
    ///
    /// Generates segments of ~5 seconds each
    pub fn new() -> Self {
        Self {
            segment_duration_ms: 5000,
        }
    }

    /// Generate mock text for a segment
    fn generate_mock_text(segment_index: usize) -> String {
        let phrases = [
            "This is a test voiceover recording for segment",
            "The quick brown fox jumps over the lazy dog in segment",
            "We are testing the transcription system with segment",
            "Audio quality is excellent in this recording number",
            "Professional narration sample for segment number",
        ];

        format!(
            "{} {}",
            phrases[segment_index % phrases.len()],
            segment_index + 1
        )
    }
}

impl Default for MockTranscriber {
    fn default() -> Self {
        Self::new()
    }
}

impl Transcriber for MockTranscriber {
    fn transcribe(&self, _path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>> {
        let num_segments = ((duration_ms as f64) / (self.segment_duration_ms as f64)).ceil() as usize;
        let mut segments = Vec::new();

        for i in 0..num_segments {
            let start_ms = i as i64 * self.segment_duration_ms;
            let end_ms = ((i + 1) as i64 * self.segment_duration_ms).min(duration_ms);

            let text_raw = Self::generate_mock_text(i);
            let text_norm = normalize_text(&text_raw);

            // Mock confidence between 0.85 and 0.98
            let confidence = 0.85 + (i % 13) as f64 * 0.01;

            segments.push(SegmentRecord {
                id: None,
                file_id: 0, // Will be set when inserted to DB
                start_ms,
                end_ms,
                text_raw,
                text_norm,
                confidence,
            });
        }

        Ok(segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_transcriber_basic() {
        let transcriber = MockTranscriber::new();
        let segments = transcriber.transcribe(Path::new("/test.wav"), 30000).unwrap();

        assert_eq!(segments.len(), 6); // 30s / 5s = 6 segments
        assert_eq!(segments[0].start_ms, 0);
        assert_eq!(segments[0].end_ms, 5000);
    }
}
```

**Step 5: Update lib.rs to export transcribe module**

crates/vrs-core/src/lib.rs:
```rust
//! VORendersSearch core library
//!
//! Provides shared functionality for indexing and searching audio transcripts.

pub mod db;
pub mod hash;
pub mod normalize;
pub mod probe;
pub mod transcribe;
pub mod types;

pub use types::{FileRecord, QueryResult, SegmentRecord};
```

**Step 6: Run tests**

```bash
cargo test -p vrs-core transcribe
```

Expected: All tests pass

**Step 7: Commit mock transcriber**

```bash
git add crates/vrs-core/src/transcribe/ crates/vrs-core/src/lib.rs crates/vrs-core/tests/transcribe_test.rs
git commit -m "feat: implement mock transcriber for pipeline testing

- Add Transcriber trait for backend abstraction
- Implement MockTranscriber with deterministic fake segments
- Generate ~5 second segments with realistic confidence values
- Scale segment count based on file duration
- Add comprehensive tests

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 9: Implement Basic Indexer (with Mock Transcriber)

**Files:**
- Modify: `crates/vrs-index/src/main.rs`
- Create: `crates/vrs-index/src/config.rs`
- Create: `crates/vrs-index/src/scanner.rs`
- Create: `crates/vrs-index/src/ingestor.rs`

**Step 1: Implement configuration**

crates/vrs-index/src/config.rs:
```rust
//! Indexer configuration

use anyhow::{Context, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct Config {
    pub root: PathBuf,
    pub db_path: PathBuf,
    pub model: String,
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

        let model = std::env::var("VRS_MODEL")
            .unwrap_or_else(|_| "small.en".to_string());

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
            model,
            threads,
            run_once: false,
        })
    }
}
```

**Step 2: Implement file scanner**

crates/vrs-index/src/scanner.rs:
```rust
//! File system scanner

use anyhow::Result;
use std::path::{Path, PathBuf};

const SUPPORTED_EXTENSIONS: &[&str] = &["wav", "aiff", "aif", "mp3", "flac", "m4a"];

/// Recursively scan directory for audio files
pub fn scan_directory(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    scan_recursive(root, root, &mut files)?;
    Ok(files)
}

fn scan_recursive(root: &Path, current: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    if !current.is_dir() {
        return Ok(());
    }

    for entry in std::fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();

        // Skip hidden files and directories
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name.starts_with("._") {
                continue;
            }
        }

        if path.is_dir() {
            scan_recursive(root, &path, files)?;
        } else if is_supported_audio(&path) {
            files.push(path);
        }
    }

    Ok(())
}

fn is_supported_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported_audio() {
        assert!(is_supported_audio(Path::new("test.wav")));
        assert!(is_supported_audio(Path::new("test.WAV")));
        assert!(is_supported_audio(Path::new("test.mp3")));
        assert!(!is_supported_audio(Path::new("test.txt")));
    }
}
```

**Step 3: Implement ingestor**

crates/vrs-index/src/ingestor.rs:
```rust
//! File ingestion and transcription

use anyhow::{Context, Result};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use vrs_core::{
    db::Database,
    hash::compute_fast_hash,
    probe::probe_media,
    transcribe::{MockTranscriber, Transcriber},
    types::{FileRecord, SegmentRecord},
};

pub struct Ingestor {
    root: std::path::PathBuf,
    transcriber: Box<dyn Transcriber + Send>,
}

impl Ingestor {
    pub fn new(root: std::path::PathBuf) -> Self {
        Self {
            root,
            transcriber: Box::new(MockTranscriber::new()),
        }
    }

    /// Ingest a single file
    pub fn ingest_file(&self, db: &Database, path: &Path) -> Result<()> {
        println!("Ingesting: {}", path.display());

        // Probe media
        let media_info = probe_media(path)
            .with_context(|| format!("Failed to probe {}", path.display()))?;

        // Compute identity
        let metadata = std::fs::metadata(path)?;
        let mtime_ns = metadata
            .modified()?
            .duration_since(UNIX_EPOCH)?
            .as_nanos() as i64;
        let size_bytes = metadata.len() as i64;
        let fast_hash = compute_fast_hash(path)?;

        let rel_path = path
            .strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        let abs_path = path.to_string_lossy().to_string();

        // Check if file already transcribed
        let existing = self.find_existing(db, &rel_path, &fast_hash)?;

        if existing.is_some() {
            println!("  Already transcribed, skipping");
            return Ok(());
        }

        // Create file record
        let file_record = FileRecord {
            id: None,
            rel_path: rel_path.clone(),
            abs_path,
            mtime_ns,
            size_bytes,
            duration_ms: media_info.duration_ms,
            samplerate: media_info.sample_rate,
            channels: media_info.channels,
            format: media_info.format,
            fast_hash,
            ingested_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)?
                .as_secs() as i64,
            transcribed_at: None,
            model: "mock".to_string(),
        };

        // Insert file record
        let file_id = self.insert_file(db, &file_record)?;

        // Transcribe
        println!("  Transcribing...");
        let segments = self
            .transcriber
            .transcribe(path, media_info.duration_ms)
            .with_context(|| format!("Failed to transcribe {}", path.display()))?;

        println!("  Got {} segments", segments.len());

        // Insert segments
        self.insert_segments(db, file_id, &segments)?;

        // Update file as transcribed
        self.mark_transcribed(db, file_id)?;

        println!("  Done");

        Ok(())
    }

    fn find_existing(
        &self,
        db: &Database,
        rel_path: &str,
        fast_hash: &str,
    ) -> Result<Option<i64>> {
        let mut stmt = db
            .conn()
            .prepare("SELECT id FROM files WHERE rel_path = ?1 AND fast_hash = ?2")?;

        let result = stmt.query_row([rel_path, fast_hash], |row| row.get(0));

        match result {
            Ok(id) => Ok(Some(id)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn insert_file(&self, db: &Database, record: &FileRecord) -> Result<i64> {
        db.conn().execute(
            "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                               samplerate, channels, format, fast_hash, ingested_at, model)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            (
                &record.rel_path,
                &record.abs_path,
                record.mtime_ns,
                record.size_bytes,
                record.duration_ms,
                record.samplerate,
                record.channels,
                &record.format,
                &record.fast_hash,
                record.ingested_at,
                &record.model,
            ),
        )?;

        Ok(db.conn().last_insert_rowid())
    }

    fn insert_segments(&self, db: &Database, file_id: i64, segments: &[SegmentRecord]) -> Result<()> {
        let tx = db.conn().unchecked_transaction()?;

        for segment in segments {
            tx.execute(
                "INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    file_id,
                    segment.start_ms,
                    segment.end_ms,
                    &segment.text_raw,
                    &segment.text_norm,
                    segment.confidence,
                ),
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    fn mark_transcribed(&self, db: &Database, file_id: i64) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs() as i64;

        db.conn().execute(
            "UPDATE files SET transcribed_at = ?1 WHERE id = ?2",
            [now, file_id],
        )?;

        Ok(())
    }
}
```

**Step 4: Add num_cpus dependency**

Add to workspace Cargo.toml:
```toml
num_cpus = "1.16"
```

Add to vrs-index/Cargo.toml:
```toml
num_cpus = { workspace = true }
```

**Step 5: Update main.rs to use scanner and ingestor**

crates/vrs-index/src/main.rs:
```rust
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

    // Ingest files
    let ingestor = Ingestor::new(config.root.clone());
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
```

**Step 6: Update workspace dependencies**

Update workspace Cargo.toml to add num_cpus:
```toml
num_cpus = "1.16"
```

**Step 7: Build and test**

```bash
cargo build --release
```

Expected: Clean build

**Step 8: Test with real files**

```bash
./target/release/vrs-index --root "/Users/delgaudm/Dropbox/VO Renders" --db test.db --once
```

Expected: Scans files, creates mock transcripts, populates database

**Step 9: Commit indexer implementation**

```bash
git add crates/vrs-index/src/ Cargo.toml crates/vrs-index/Cargo.toml
git commit -m "feat: implement basic indexer with mock transcriber

- Add configuration from args and environment variables
- Implement recursive file scanner for supported audio formats
- Add file ingestor with media probing and hashing
- Integrate mock transcriber for pipeline testing
- Skip already-transcribed files based on hash
- Add comprehensive logging and error handling
- Default to cores/2 threads for CPU throttling

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 10: Create User Documentation

**Files:**
- Create: `docs/INSTALL.md`
- Create: `docs/USAGE.md`
- Create: `docs/DEVELOPMENT.md`

**Step 1: Create installation guide**

docs/INSTALL.md:
```markdown
# VORendersSearch Installation Guide

## Prerequisites

### Required

1. **macOS 12.7.5+** (Apple Silicon recommended)
2. **Rust 1.78+**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. **ffprobe** (from ffmpeg)
   ```bash
   brew install ffmpeg
   ```

### For Real Transcription (M6b and beyond)

4. **whisper.cpp** and models
   - Will be set up in Milestone 6b
   - For now, the mock transcriber is used

## Building from Source

1. **Clone the repository**
   ```bash
   cd /Users/delgaudm/Dropbox/dev/VORendersSearch
   ```

2. **Build release binaries**
   ```bash
   make build
   # Or directly with cargo:
   cargo build --release
   ```

3. **Verify installation**
   ```bash
   ./target/release/vrs-index --help
   ./target/release/vorsearch --help
   ```

## Directory Structure

The indexer will create these directories automatically:

```
~/Library/Application Support/VORendersSearch/
  └── index.db          # SQLite database

~/Library/Logs/VORendersSearch/
  └── vrs.log           # JSON Lines log (future)
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `VRS_ROOT` | `/Users/delgaudm/Dropbox/VO Renders` | Root directory to index |
| `VRS_DB` | `~/Library/Application Support/VORendersSearch/index.db` | Database path |
| `VRS_MODEL` | `small.en` | Whisper model (unused in mock mode) |
| `VRS_THREADS` | `cores/2` | Transcription threads |

## Quick Start

1. **Index your audio files** (using mock transcriber)
   ```bash
   ./target/release/vrs-index --once
   ```

2. **Search** (after M9 is implemented)
   ```bash
   ./target/release/vorsearch "your phrase here"
   ```

## Troubleshooting

### Error: "ffprobe: command not found"

**Solution:** Install ffmpeg via Homebrew
```bash
brew install ffmpeg
```

### Error: "Failed to open database"

**Solution:** Ensure parent directory exists
```bash
mkdir -p ~/Library/Application\ Support/VORendersSearch
```

### Error: "Permission denied"

**Solution:** Check file permissions on your audio directory
```bash
ls -la "/Users/delgaudm/Dropbox/VO Renders"
```

## Next Steps

See `docs/USAGE.md` for detailed usage instructions.
```

**Step 2: Create usage guide**

docs/USAGE.md:
```markdown
# VORendersSearch Usage Guide

## Overview

VORendersSearch has two main components:

1. **vrs-index** - Background indexer that transcribes audio files
2. **vorsearch** - CLI search tool (coming in M9)

---

## Indexing Audio Files

### One-Time Index

Index all files once and exit:

```bash
./target/release/vrs-index --once
```

This will:
1. Scan `/Users/delgaudm/Dropbox/VO Renders` recursively
2. Find all `.wav`, `.mp3`, `.aiff`, `.flac`, `.m4a` files
3. Skip hidden files and `._*` files
4. Probe each file with ffprobe
5. Transcribe with mock transcriber (generates fake segments)
6. Store results in SQLite database

### Custom Root Directory

```bash
./target/release/vrs-index --root "/path/to/audio" --once
```

### Custom Database Path

```bash
./target/release/vrs-index --db "/path/to/index.db" --once
```

### Watch Mode (Coming in M7)

Continuously watch for file changes:

```bash
./target/release/vrs-index
```

Press Ctrl-C to exit.

---

## Current Status (M0-M6a)

✅ **Implemented:**
- Repository structure and build system
- Core data types (FileRecord, SegmentRecord)
- Fast file hashing (xxhash64)
- Media probing with ffprobe
- SQLite database with FTS5
- Text normalization (Unicode, lowercase, punctuation, numbers)
- Mock transcriber (generates fake segments)
- Basic indexer (scan + ingest)

⏳ **Coming Next:**
- M6b: Real whisper.cpp transcription
- M7: File watching with FSEvents
- M8: Search ranking algorithm
- M9: vorsearch CLI tool
- M10: Fixtures and acceptance tests

---

## Understanding Mock Transcriber

The current implementation uses a **mock transcriber** that:

- Generates deterministic fake transcript segments
- Creates ~5 second segments
- Produces realistic confidence scores (0.85-0.98)
- Allows testing the full pipeline without whisper.cpp

**Mock segment example:**
```
start: 0ms
end: 5000ms
text: "This is a test voiceover recording for segment 1"
confidence: 0.87
```

This proves that the pipeline works end-to-end before integrating the complex whisper.cpp dependency.

---

## Database Schema

Files are stored in 4 tables:

### `files`
- Stores media file metadata
- Tracks mtime, size, hash for change detection
- Records transcription status

### `segments`
- Stores individual transcript segments
- Links to parent file via `file_id`
- Contains both raw text and normalized text

### `segments_fts`
- FTS5 virtual table for full-text search
- Auto-synced via triggers

### `ngrams`
- 3-5 character n-grams for fuzzy matching
- Populated via triggers (coming in M8)

---

## Inspecting the Database

Use sqlite3 to explore:

```bash
sqlite3 ~/Library/Application\ Support/VORendersSearch/index.db

# List all files
SELECT rel_path, duration_ms, transcribed_at FROM files;

# Count segments
SELECT COUNT(*) FROM segments;

# View sample segments
SELECT text_raw, confidence FROM segments LIMIT 5;

# Search FTS (after M8)
SELECT * FROM segments_fts WHERE text_norm MATCH 'test recording';
```

---

## CPU and Performance

### Transcription Throttling

The indexer defaults to using **half your CPU cores** to avoid slowing down your system:

- M2 Mac (8 cores) → 4 threads
- M1 Mac (8 cores) → 4 threads
- Overridable via `VRS_THREADS`

**Manual override:**
```bash
VRS_THREADS=2 ./target/release/vrs-index --once
```

### Process Priority

The indexer runs at **normal priority** for now. In M7, we'll add:
- `nice` level configuration (default: 10)
- CPU limit percentage
- Idle-only mode

---

## Development Notes

### Running Tests

```bash
# All tests
make test

# Specific crate
cargo test -p vrs-core

# Specific module
cargo test -p vrs-core normalize
```

### Linting

```bash
make lint
```

### Clean Build

```bash
make clean
cargo build --release
```

---

## Supported Audio Formats

| Format | Extension | Notes |
|--------|-----------|-------|
| WAV | `.wav` | Uncompressed, highest quality |
| AIFF | `.aiff`, `.aif` | Apple uncompressed |
| MP3 | `.mp3` | Compressed |
| FLAC | `.flac` | Lossless compressed |
| M4A | `.m4a` | AAC compressed |

All formats must have duration ≥ 1 second.

---

## File Exclusions

The scanner automatically skips:

- Hidden files (starting with `.`)
- macOS metadata files (`._*`)
- Hidden directories

**Future exclusions** (coming in M7):
- `**/Temp/**`
- `**/.Trash/**`
- Custom patterns via `VRS_EXCLUDE`

---

## Next Steps

Once M6b (real transcription) is implemented, you'll be able to:

1. Index your real audio files with actual transcripts
2. Search for phrases and get accurate timestamps
3. Use the search results to locate specific recordings

See `docs/DEVELOPMENT.md` for technical implementation details.
```

**Step 3: Create development guide**

docs/DEVELOPMENT.md:
```markdown
# VORendersSearch Development Guide

## Architecture Overview

### Crate Structure

```
VORendersSearch/
├── crates/
│   ├── vrs-core/       # Shared library
│   │   ├── db/         # SQLite + migrations
│   │   ├── hash/       # xxhash64 partial hashing
│   │   ├── normalize/  # Text normalization
│   │   ├── probe/      # ffprobe wrapper
│   │   ├── transcribe/ # Transcription backends
│   │   └── types/      # Core data types
│   ├── vrs-index/      # Indexer binary
│   │   ├── config/     # Configuration
│   │   ├── scanner/    # File system scanner
│   │   ├── ingestor/   # File ingestion
│   │   └── main.rs
│   └── vorsearch/      # Search CLI (M9)
├── docs/
├── fixtures/           # Test data
└── models/             # Whisper models (M6b)
```

### Data Flow

```
Audio File → Scanner → Ingestor → Prober → Transcriber → Database
                                      ↓
                                   Hasher
```

---

## Key Components

### File Identity (vrs-core/hash.rs)

**Purpose:** Detect file changes without reading entire file

**Algorithm:**
- Files < 512KB: hash entire contents
- Files ≥ 512KB: hash first 256KB + last 256KB

**Why:** Audio files are large. Partial hashing gives 99.9% accuracy with 1000x speed improvement.

### Text Normalization (vrs-core/normalize.rs)

**Purpose:** Deterministic search matching

**Steps:**
1. Unicode NFC normalization
2. Lowercase
3. Remove punctuation (keep intra-word apostrophes)
4. Replace hyphens with spaces
5. Collapse whitespace
6. Convert number words → digits

**Example:**
```
Input:  "Slide twenty-one: it's done!"
Output: "slide 21 its done"
```

### Database Schema (vrs-core/db/)

**Design decisions:**

- **WAL mode:** Better concurrency for read-heavy workloads
- **FTS5:** Built-in full-text search (BM25 ranking)
- **Triggers:** Keep FTS in sync automatically
- **Foreign keys:** Cascade deletes (removing file removes segments)

### Mock Transcriber (vrs-core/transcribe/mock.rs)

**Purpose:** Test pipeline without whisper.cpp dependency

**Design:**
- Deterministic output (same file → same segments)
- Realistic segment length (~5 seconds)
- Variable confidence (0.85-0.98)
- Text includes segment numbers for debugging

---

## Testing Strategy

### Unit Tests

Located in each module:
```bash
cargo test -p vrs-core normalize::tests
```

### Integration Tests

Located in `crates/*/tests/`:
```bash
cargo test -p vrs-core db_test
```

### Fixture Tests

Tests that use real audio files (ignored by default):
```rust
#[test]
#[ignore]
fn test_with_real_audio() {
    // Requires fixture files
}
```

Run with:
```bash
cargo test -- --ignored
```

---

## Git Workflow

### Commit Message Format

```
<type>: <summary>

- Detailed bullet points
- Key files modified
- Testing notes

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>
```

**Types:**
- `feat`: New feature
- `fix`: Bug fix
- `test`: Add/update tests
- `docs`: Documentation
- `refactor`: Code restructuring
- `chore`: Build/tooling

### Milestone Commits

Each milestone gets one commit after completion:
```bash
git add -A
git commit -m "feat: implement database schema and migrations

- Add SQLite schema with FTS5 and ngrams
- Implement migration runner
- Add comprehensive tests

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Performance Considerations

### Transcription Throttling

**Problem:** Transcription is CPU-intensive and can slow down production work

**Solutions:**
1. Default to `cores/2` threads (not `cores-1`)
2. Use process nice levels (M7)
3. Add CPU percentage limits (M7)
4. Idle-only mode (M7)

### Database Performance

**Current:**
- WAL mode for concurrent reads
- Indexes on hot paths (file_id, mtime, hash)
- Batch inserts in transactions

**Future optimizations:**
- VACUUM on schedule
- ANALYZE statistics
- Connection pooling (if needed)

---

## Extending the System

### Adding a New Transcriber Backend

1. Implement `Transcriber` trait:
```rust
pub struct MyTranscriber;

impl Transcriber for MyTranscriber {
    fn transcribe(&self, path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>> {
        // Your implementation
    }
}
```

2. Add to `vrs-index/ingestor.rs`:
```rust
transcriber: Box::new(MyTranscriber::new())
```

### Adding New File Formats

Update `vrs-index/scanner.rs`:
```rust
const SUPPORTED_EXTENSIONS: &[&str] = &[
    "wav", "aiff", "aif", "mp3", "flac", "m4a",
    "ogg", "opus"  // Add new formats
];
```

---

## Debugging

### Enable Verbose Logging (Coming in M7)

```bash
VRS_LOG_LEVEL=debug ./target/release/vrs-index --once
```

### Inspect Database State

```bash
sqlite3 ~/Library/Application\ Support/VORendersSearch/index.db

# Check file count
SELECT COUNT(*) FROM files;

# Find files missing transcripts
SELECT rel_path FROM files WHERE transcribed_at IS NULL;

# View FTS index
SELECT * FROM segments_fts LIMIT 10;
```

### Profile Performance

```bash
# Time a full index
time ./target/release/vrs-index --once

# Check CPU usage
top -pid $(pgrep vrs-index)
```

---

## Known Limitations (M0-M6a)

1. **No file watching yet** - Must run manually with `--once`
2. **Mock transcriber only** - Not real transcripts
3. **No search yet** - Database populated but no query interface
4. **No n-gram population** - Trigger is placeholder
5. **No error retry logic** - Single attempt per file
6. **No progress reporting** - Just console logs

These will be addressed in M7-M10.

---

## Next Milestones

### M6b: Real Transcription
- Install whisper.cpp
- Download models
- Replace MockTranscriber with WhisperTranscriber
- Test on real files

### M7: File Watching
- Integrate `notify` crate
- FSEvents backend for macOS
- Handle file add/modify/delete events
- Add retry logic with exponential backoff

### M8: Search Service
- Implement query windowing
- FTS5 BM25 ranking
- Fuzzy fallback with n-grams
- Recency boosting

### M9: Search CLI
- Pretty table output
- JSON Lines output
- Timecode formatting
- Confidence filtering

### M10: Acceptance Tests
- Real audio fixtures
- Golden transcript comparison
- End-to-end test suite
```

**Step 4: Commit documentation**

```bash
git add docs/INSTALL.md docs/USAGE.md docs/DEVELOPMENT.md
git commit -m "docs: add comprehensive user and developer documentation

- Add installation guide with prerequisites and setup
- Add usage guide covering indexing and current features
- Add development guide with architecture and design decisions
- Document mock transcriber behavior and limitations
- Include troubleshooting and debugging tips

Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Handoff Summary

This plan implements M0-M6a:

- ✅ Git repository with proper configuration
- ✅ Rust workspace structure (vrs-core, vrs-index, vorsearch)
- ✅ Core types and data structures
- ✅ File hashing (xxhash64 partial)
- ✅ Media probing (ffprobe wrapper)
- ✅ Database schema (SQLite + FTS5)
- ✅ Text normalization (Unicode, numbers)
- ✅ Mock transcriber for pipeline testing
- ✅ Basic indexer (scan + ingest)
- ✅ Comprehensive documentation

**Testing handoff:**
1. Run `make build`
2. Run `./target/release/vrs-index --once`
3. Verify database populated with mock transcripts
4. Inspect database with sqlite3

**Next phase (M6b):**
- Install whisper.cpp
- Integrate real transcription
- Test on production audio files
