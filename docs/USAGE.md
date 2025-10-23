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

## Current Status (M6b)

✅ **Implemented:**
- Repository structure and build system
- Core data types (FileRecord, SegmentRecord)
- Fast file hashing (xxhash64)
- Media probing with ffprobe
- SQLite database with FTS5
- Text normalization (Unicode, lowercase, punctuation, numbers)
- **Real whisper.cpp transcription (medium.en model)**
- Basic indexer (scan + ingest)
- Retry logic with exponential backoff

⏳ **Coming Next:**
- M7: File watching with FSEvents
- M8: Search ranking algorithm
- M9: vorsearch CLI tool
- M10: Acceptance tests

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

## Real Transcription (M6b)

The indexer now uses **whisper.cpp** for real audio transcription:

**Model:** medium.en (1.5GB)
- Optimized for English studio-quality audio
- ~0.3-0.5x realtime speed on M-series Macs
- High accuracy for clean recordings

**Example transcript:**
```
start: 0ms
end: 3420ms
text: "Welcome to Module 5 of the Immunization Recommendations course."
confidence: 0.95
```

**Performance:**
- CPU throttling active (uses cores/2 threads)
- Retry logic with exponential backoff
- Processes ~5-15 minutes of audio per minute (depends on CPU)

**To use a different model:**
```bash
export VRS_MODEL=models/ggml-base.en.bin  # Faster, less accurate
./target/release/vrs-index --once
```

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
