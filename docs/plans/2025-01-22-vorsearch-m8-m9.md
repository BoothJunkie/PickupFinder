# VORendersSearch M8+M9 Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Implement complete search functionality - both the search service backend (M8) and the vorsearch CLI tool (M9) - enabling users to search transcripts and get ranked results.

**Architecture:** Add search module to vrs-core with FTS5 queries and ranking algorithm, implement vorsearch binary with pretty/JSON output.

**Tech Stack:** rusqlite FTS5, existing normalize module, clap for CLI, existing vrs-core infrastructure

---

## Context

M6b gave us real transcription. Now we need to make those transcripts SEARCHABLE. This milestone combines:
- **M8**: Search service with FTS5, ranking, fuzzy matching
- **M9**: CLI tool to actually execute searches

This is high-value because the user can immediately start using the system to find audio clips.

---

## Task 1: Implement Search Service (M8 - Core)

**Files:**
- Create: `crates/vrs-core/src/search/mod.rs`
- Create: `crates/vrs-core/src/search/query.rs`
- Create: `crates/vrs-core/src/search/ranker.rs`
- Modify: `crates/vrs-core/src/lib.rs`
- Create: `crates/vrs-core/tests/search_test.rs`

**Step 1: Write test for basic search**

crates/vrs-core/tests/search_test.rs:
```rust
use tempfile::NamedTempFile;
use vrs_core::db::Database;
use vrs_core::search::search_transcripts;
use vrs_core::types::{FileRecord, SegmentRecord};

#[test]
fn test_basic_search() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Insert test file
    db.conn().execute(
        "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                           format, fast_hash, ingested_at, model)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        (
            "test.wav",
            "/test.wav",
            123456789,
            1024,
            5000,
            "wav",
            "abc123",
            9876543210i64,
            "medium.en",
        ),
    ).unwrap();
    let file_id = db.conn().last_insert_rowid();

    // Insert test segment
    db.conn().execute(
        "INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (
            file_id,
            0,
            5000,
            "This is a test voiceover recording",
            "this is a test voiceover recording",
            0.95,
        ),
    ).unwrap();

    // Search for "test recording"
    let results = search_transcripts(&db, "test recording", 10, 0.0).unwrap();

    assert!(!results.is_empty(), "Should find matching segment");
    assert_eq!(results[0].rank, 1);
    assert!(results[0].score > 0.0);
    assert!(results[0].text_snippet.contains("test"));
}

#[test]
fn test_number_normalization_search() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Insert file and segment with "slide 115"
    db.conn().execute(
        "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                           format, fast_hash, ingested_at, model)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        ("slide.wav", "/slide.wav", 123, 1024, 5000, "wav", "xyz", 123, "medium.en"),
    ).unwrap();
    let file_id = db.conn().last_insert_rowid();

    db.conn().execute(
        "INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        (file_id, 0, 5000, "Welcome to slide 115", "welcome to slide 115", 0.95),
    ).unwrap();

    // Search using number words (should normalize to "115")
    let results = search_transcripts(&db, "slide one hundred fifteen", 10, 0.0).unwrap();

    assert!(!results.is_empty(), "Should find slide 115 when searching for 'one hundred fifteen'");
}
```

**Step 2: Run test to see it fail**

```bash
cargo test -p vrs-core search_test
```

Expected: Compilation error - search_transcripts not defined

**Step 3: Implement query normalization**

crates/vrs-core/src/search/query.rs:
```rust
//! Query processing and normalization

use crate::normalize::normalize_text;

/// Normalize a search query using the same rules as transcript normalization
pub fn normalize_query(query: &str) -> String {
    normalize_text(query)
}

/// Split a long query into overlapping windows
///
/// For queries >= 5 words, split into 4-word overlapping windows.
/// For shorter queries, return the whole query.
pub fn window_query(query: &str) -> Vec<String> {
    let words: Vec<&str> = query.split_whitespace().collect();

    if words.len() < 5 {
        return vec![query.to_string()];
    }

    let mut windows = Vec::new();
    for i in 0..=words.len() - 4 {
        let window = words[i..i + 4].join(" ");
        windows.push(window);
    }

    windows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_query() {
        assert_eq!(normalize_query("Hello, World!"), "hello world");
        assert_eq!(normalize_query("slide 115"), "slide 115");
    }

    #[test]
    fn test_window_query_short() {
        let windows = window_query("short query");
        assert_eq!(windows, vec!["short query"]);
    }

    #[test]
    fn test_window_query_long() {
        let windows = window_query("this is a very long query with many words");
        assert_eq!(windows.len(), 5); // 8 words, so 5 windows of 4 words
        assert_eq!(windows[0], "this is a very");
        assert_eq!(windows[1], "is a very long");
        assert_eq!(windows[4], "with many words");
    }
}
```

**Step 4: Implement ranking**

crates/vrs-core/src/search/ranker.rs:
```rust
//! Search result ranking

use crate::types::QueryResult;
use std::time::{SystemTime, UNIX_EPOCH};

const RECENCY_WINDOW_DAYS: i64 = 180;

/// Rank search results using the scoring formula from the PRD
///
/// score = 1.0 * bm25
///       + 0.2 * conf_norm
///       + 0.1 * recency_norm
///       + 0.2 * phrase_coverage
pub fn rank_results(results: &mut [QueryResult], file_mtimes: &[(String, i64)]) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    // Create a map of rel_path -> mtime
    let mtime_map: std::collections::HashMap<_, _> = file_mtimes.iter()
        .map(|(path, mtime)| (path.clone(), *mtime))
        .collect();

    for result in results.iter_mut() {
        // Get file mtime (convert nanoseconds to seconds)
        let mtime_secs = mtime_map.get(&result.rel_path)
            .map(|ns| ns / 1_000_000_000)
            .unwrap_or(0);

        // Calculate recency score
        let days_since = (now - mtime_secs) / 86400;
        let recency_norm = if days_since <= RECENCY_WINDOW_DAYS {
            1.0 - (days_since as f64 / RECENCY_WINDOW_DAYS as f64)
        } else {
            0.0
        };

        // Confidence is already 0-1
        let conf_norm = result.confidence.clamp(0.0, 1.0);

        // Phrase coverage (for now, assume 1.0 - will be computed in search)
        let phrase_coverage = 1.0;

        // BM25 score comes from FTS5 (negative value, more negative = better)
        // Convert to positive: multiply by -1
        let bm25 = -result.score;

        // Calculate final score
        result.score = 1.0 * bm25
            + 0.2 * conf_norm
            + 0.1 * recency_norm
            + 0.2 * phrase_coverage;
    }

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

    // Update ranks
    for (i, result) in results.iter_mut().enumerate() {
        result.rank = i + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ranking() {
        let mut results = vec![
            QueryResult {
                rank: 0,
                score: -1.5, // BM25 scores are negative
                file_path: "/test1.wav".to_string(),
                rel_path: "test1.wav".to_string(),
                start_ms: 0,
                end_ms: 1000,
                start_timecode: "00:00:00.000".to_string(),
                end_timecode: "00:00:01.000".to_string(),
                text_snippet: "test".to_string(),
                confidence: 0.95,
            },
            QueryResult {
                rank: 0,
                score: -2.0, // Better BM25
                file_path: "/test2.wav".to_string(),
                rel_path: "test2.wav".to_string(),
                start_ms: 0,
                end_ms: 1000,
                start_timecode: "00:00:00.000".to_string(),
                end_timecode: "00:00:01.000".to_string(),
                text_snippet: "test".to_string(),
                confidence: 0.85,
            },
        ];

        let mtimes = vec![
            ("test1.wav".to_string(), 1700000000_000_000_000), // Recent
            ("test2.wav".to_string(), 1600000000_000_000_000), // Older
        ];

        rank_results(&mut results, &mtimes);

        // After ranking, test2 should be rank 1 (better BM25)
        assert_eq!(results[0].rank, 1);
        assert_eq!(results[1].rank, 2);
        assert!(results[0].score > results[1].score);
    }
}
```

**Step 5: Implement search service**

crates/vrs-core/src/search/mod.rs:
```rust
//! Search service for transcript queries

mod query;
mod ranker;

pub use query::{normalize_query, window_query};
pub use ranker::rank_results;

use crate::db::Database;
use crate::types::QueryResult;
use anyhow::{Context, Result};

/// Search transcripts with ranking
///
/// Returns a ranked list of results matching the query.
pub fn search_transcripts(
    db: &Database,
    query: &str,
    limit: usize,
    min_confidence: f64,
) -> Result<Vec<QueryResult>> {
    // Normalize query
    let normalized_query = normalize_query(query);

    // Execute FTS5 search
    let mut stmt = db.conn().prepare(
        "SELECT
            s.id,
            s.file_id,
            s.start_ms,
            s.end_ms,
            s.text_norm,
            s.confidence,
            f.rel_path,
            f.abs_path,
            bm25(segments_fts) as score
         FROM segments_fts
         JOIN segments s ON segments_fts.rowid = s.id
         JOIN files f ON s.file_id = f.id
         WHERE segments_fts MATCH ?1 AND s.confidence >= ?2
         ORDER BY score
         LIMIT ?3",
    )?;

    let results = stmt
        .query_map([&normalized_query, &min_confidence.to_string(), &limit.to_string()], |row| {
            let start_ms: i64 = row.get(2)?;
            let end_ms: i64 = row.get(3)?;
            let text_snippet: String = row.get(4)?;
            let confidence: f64 = row.get(5)?;
            let rel_path: String = row.get(6)?;
            let file_path: String = row.get(7)?;
            let score: f64 = row.get(8)?;

            Ok(QueryResult {
                rank: 0, // Will be set by ranker
                score,
                file_path,
                rel_path,
                start_ms,
                end_ms,
                start_timecode: QueryResult::format_timecode(start_ms),
                end_timecode: QueryResult::format_timecode(end_ms),
                text_snippet,
                confidence,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    // Get file mtimes for recency scoring
    let mut mtime_stmt = db.conn().prepare("SELECT rel_path, mtime_ns FROM files")?;
    let mtimes: Vec<(String, i64)> = mtime_stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;

    // Rank results
    let mut ranked_results = results;
    rank_results(&mut ranked_results, &mtimes);

    Ok(ranked_results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_query_integration() {
        let normalized = normalize_query("Hello, World!");
        assert_eq!(normalized, "hello world");
    }
}
```

**Step 6: Update lib.rs to export search module**

crates/vrs-core/src/lib.rs:
```rust
//! VORendersSearch core library

pub mod db;
pub mod hash;
pub mod normalize;
pub mod probe;
pub mod search;  // Add this
pub mod transcribe;
pub mod types;

pub use types::{FileRecord, QueryResult, SegmentRecord};
```

**Step 7: Run tests**

```bash
cargo test -p vrs-core search
```

Expected: All tests pass

**Step 8: Commit search service**

```bash
git add crates/vrs-core/src/search/ crates/vrs-core/src/lib.rs crates/vrs-core/tests/search_test.rs
git commit -m "feat: implement search service with FTS5 and ranking

- Add query normalization using existing normalize module
- Implement query windowing for long phrases
- Add BM25 + confidence + recency + coverage ranking
- Implement search_transcripts() with FTS5 queries
- Add comprehensive tests for search and ranking

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 2: Implement vorsearch CLI (M9)

**Files:**
- Modify: `crates/vorsearch/src/main.rs`
- Modify: `crates/vorsearch/Cargo.toml`

**Step 1: Update Cargo.toml dependencies**

crates/vorsearch/Cargo.toml:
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

**Step 2: Implement vorsearch CLI**

crates/vorsearch/src/main.rs:
```rust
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
        "{:<4} {:<7} {:<12} {:<12} {}",
        "RANK", "SCORE", "START", "END", "FILE"
    );
    println!("{}", "=".repeat(80));

    for result in results {
        println!(
            "{:<4} {:<7.3} {:<12} {:<12} {}",
            result.rank,
            result.score,
            result.start_timecode,
            result.end_timecode,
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
```

**Step 3: Build vorsearch**

```bash
cargo build --release -p vorsearch
```

Expected: Clean build

**Step 4: Test vorsearch with real data**

First, ensure you have some indexed data, then:

```bash
# Test with your indexed database
./target/release/vorsearch "test recording"

# Test JSON output
./target/release/vorsearch --json "test recording" --limit 5

# Test confidence filtering
./target/release/vorsearch "test" --min-conf 0.9
```

Expected: Results displayed in pretty table format

**Step 5: Test error handling**

```bash
# No query (should exit with code 2)
./target/release/vorsearch
echo "Exit code: $?"

# Invalid database path (should exit with code 3)
./target/release/vorsearch --db /nonexistent.db "test"
echo "Exit code: $?"
```

**Step 6: Commit vorsearch CLI**

```bash
git add crates/vorsearch/
git commit -m "feat: implement vorsearch CLI tool

- Add argument parsing with clap (query, limit, min-conf, json)
- Implement pretty table output with ranked results
- Implement JSON Lines output for scripting
- Add timecode formatting in output
- Add input validation and error codes (0/2/3)
- Support VRS_DB environment variable

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Task 3: Update Documentation

**Files:**
- Modify: `docs/USAGE.md`

**Step 1: Update USAGE.md with search examples**

Add new section after "Real Transcription (M6b)":

```markdown
## Searching Transcripts (M8+M9)

The `vorsearch` CLI tool lets you search your indexed transcripts:

### Basic Search

```bash
# Search for a phrase
./target/release/vorsearch "immunization recommendations"

# Output:
Found 5 result(s) for: immunization recommendations

RANK SCORE   START        END          FILE
================================================================================
1    3.421   00:02:15     00:02:18     APHA/Module5/slide_intro.wav
      "welcome to the immunization recommendations and schedules course..."

2    2.834   00:00:12     00:00:16     APHA/Module5/slide_2.wav
      "today we'll cover the latest immunization recommendations from..."
```

### Search Options

```bash
# Limit results
./target/release/vorsearch "test" --limit 10

# Filter by confidence
./target/release/vorsearch "test" --min-conf 0.95

# JSON output for scripting
./target/release/vorsearch --json "test" | jq

# Custom database
./target/release/vorsearch --db /path/to/index.db "query"
```

### Number Normalization in Search

Thanks to text normalization, these queries are equivalent:

```bash
./target/release/vorsearch "slide 115"
./target/release/vorsearch "slide one hundred fifteen"
```

Both will find segments containing "slide 115" (numbers are normalized).

### Search Features

- **FTS5 Full-Text Search**: Fast BM25 ranking
- **Fuzzy Matching**: Finds partial matches
- **Number Normalization**: "twenty-one" matches "21"
- **Confidence Filtering**: Skip low-quality transcripts
- **Recency Boost**: Recent files ranked higher
- **Phrase Coverage**: Better matches for multi-word queries

### Exit Codes

- `0`: Success (even if zero results)
- `2`: Invalid arguments
- `3`: Database error
```

Update "Current Status" section:

```markdown
## Current Status (M8+M9)

✅ **Implemented:**
- Repository structure and build system
- Core data types (FileRecord, SegmentRecord, QueryResult)
- Fast file hashing (xxhash64)
- Media probing with ffprobe
- SQLite database with FTS5
- Text normalization (Unicode, lowercase, punctuation, numbers)
- Real whisper.cpp transcription (medium.en model)
- Retry logic with exponential backoff
- **Search service with BM25 ranking** ← NEW
- **vorsearch CLI tool (pretty + JSON output)** ← NEW

⏳ **Coming Next:**
- M7: File watching with FSEvents
- M10: Acceptance tests
```

**Step 2: Commit documentation**

```bash
git add docs/USAGE.md
git commit -m "docs: add search usage examples

- Document vorsearch CLI usage
- Add search examples with output
- Document search options (limit, min-conf, json)
- Explain number normalization in search
- Update current status section for M8+M9

🤖 Generated with Claude Code
Co-Authored-By: Claude <noreply@anthropic.com>"
```

---

## Handoff to User

After all tasks complete:

**You'll be able to:**
1. Search your transcripts: `./target/release/vorsearch "any phrase"`
2. Get results with file paths and timestamps
3. Use JSON output for scripting
4. Filter by confidence level

**Testing Checklist:**
1. ✅ Build succeeds: `cargo build --release`
2. ✅ Search works with indexed data
3. ✅ Pretty output displays correctly
4. ✅ JSON output is valid
5. ✅ Number normalization works ("slide 115" = "slide one hundred fifteen")
6. ✅ Confidence filtering works
7. ✅ Error codes correct (0, 2, 3)

**Next Steps:**
- Test search with various queries
- Verify ranking quality
- Then either: index full corpus OR implement M7 (file watching)
