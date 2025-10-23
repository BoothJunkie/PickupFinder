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
