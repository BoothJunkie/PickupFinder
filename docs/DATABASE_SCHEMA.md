# VORendersSearch Database Schema Documentation

**Version:** 1.0
**Last Updated:** 2025-10-23
**Database Type:** SQLite 3
**Default Location:** `~/Library/Application Support/VORendersSearch/index.db`

## Overview

VORendersSearch uses a SQLite database with Full-Text Search (FTS5) to index and search transcribed audio files. The schema supports:
- Audio file metadata and change tracking
- Timestamped transcript segments with confidence scores
- Full-text search with BM25 ranking
- Project timeline offset tracking (for DAW integration)

## Table of Contents

1. [Tables Overview](#tables-overview)
2. [Table: files](#table-files)
3. [Table: segments](#table-segments)
4. [Table: segments_fts](#table-segments_fts)
5. [Indexes](#indexes)
6. [Triggers](#triggers)
7. [Common Queries](#common-queries)
8. [Data Flow](#data-flow)
9. [Future Web API Considerations](#future-web-api-considerations)

---

## Tables Overview

| Table | Type | Purpose |
|-------|------|---------|
| `files` | Standard | Stores audio file metadata and indexing state |
| `segments` | Standard | Stores individual transcript segments with timestamps |
| `segments_fts` | Virtual (FTS5) | Full-text search index for normalized transcript text |

**Relationships:**
- `segments.file_id` → `files.id` (one-to-many)
- `segments_fts.rowid` → `segments.id` (one-to-one, via triggers)

---

## Table: files

**Purpose:** Tracks audio files, their metadata, and indexing status.

### Schema

```sql
CREATE TABLE files (
    id INTEGER PRIMARY KEY,
    rel_path TEXT NOT NULL UNIQUE,
    abs_path TEXT NOT NULL,
    mtime_ns INTEGER NOT NULL,
    size_bytes INTEGER NOT NULL,
    duration_ms INTEGER NOT NULL,
    fast_hash TEXT NOT NULL,
    transcribed_at INTEGER,
    model TEXT NOT NULL,
    start_offset_ms INTEGER
);
```

### Column Details

| Column | Type | Nullable | Description | Semantic Meaning |
|--------|------|----------|-------------|------------------|
| `id` | INTEGER | NO | Auto-incrementing primary key | Internal file identifier |
| `rel_path` | TEXT | NO | Path relative to VRS_ROOT | User-friendly file path (e.g., "APHA/Module5/intro.wav") |
| `abs_path` | TEXT | NO | Absolute filesystem path | Full path for file access (e.g., "/Users/you/Dropbox/VO Renders/APHA/Module5/intro.wav") |
| `mtime_ns` | INTEGER | NO | File modification time in nanoseconds | Unix timestamp for change detection (nanoseconds since epoch) |
| `size_bytes` | INTEGER | NO | File size in bytes | Used for change detection |
| `duration_ms` | INTEGER | NO | Audio duration in milliseconds | Total length of audio file |
| `fast_hash` | TEXT | NO | xxHash64 of first+last 256KB | Quick file content verification without full read |
| `transcribed_at` | INTEGER | YES | Timestamp when transcription completed | Unix timestamp (seconds), NULL if not transcribed |
| `model` | TEXT | NO | Whisper model name | e.g., "ggml-medium.en.bin" |
| `start_offset_ms` | INTEGER | YES | Project timeline offset in milliseconds | NULL = no metadata, 0 = starts at project beginning, >0 = offset from project start |

### start_offset_ms Semantics

The `start_offset_ms` field represents where this audio file begins in the original DAW project timeline:

- **NULL**: File has no embedded offset metadata (not exported from DAW with offset, or exported before feature was enabled)
- **0**: File starts at the very beginning of the project (00:00:00.000)
- **10000**: File starts 10 seconds into the project (00:00:10.000)
- **38000000**: File starts ~10.5 hours into the project (10:33:20.000)

**Formula for project position:**
```
absolute_project_position_ms = start_offset_ms + segment.start_ms
```

**For Reaper API (requires seconds as float):**
```javascript
const offsetSeconds = file.start_offset_ms / 1000.0;
const segmentSeconds = segment.start_ms / 1000.0;
const absoluteSeconds = offsetSeconds + segmentSeconds;

// Jump cursor in Reaper
wwr_req("SET/POS/" + absoluteSeconds);
```

### Example Rows

```sql
id  rel_path                    abs_path                                    mtime_ns           size_bytes  duration_ms  fast_hash          transcribed_at  model                  start_offset_ms
--  --------------------------  ------------------------------------------  -----------------  ----------  -----------  -----------------  --------------  ---------------------  ---------------
1   APHA/Module5/intro.wav      /Users/.../APHA/Module5/intro.wav          1706123456789000   12983120    36198        a3f5c8d2e1b4f7a9   1735000000      ggml-medium.en.bin     NULL
2   Projects/Chapter1.wav       /Users/.../Projects/Chapter1.wav           1706234567890000   24561234    62450        b7e3d9f1c8a5b2e4   1735000100      ggml-medium.en.bin     0
3   Pickups/retake-v2.wav       /Users/.../Pickups/retake-v2.wav           1706345678901000   8742198     18320        c9a1e7f3b5d8c2a6   1735000200      ggml-medium.en.bin     37988286
```

### Change Detection Strategy

Files are re-indexed if any of these change:
- `mtime_ns` (modification time)
- `size_bytes` (file size)
- `fast_hash` (content hash)

---

## Table: segments

**Purpose:** Stores individual transcript segments with timestamps and confidence scores.

### Schema

```sql
CREATE TABLE segments (
    id INTEGER PRIMARY KEY,
    file_id INTEGER NOT NULL,
    start_ms INTEGER NOT NULL,
    end_ms INTEGER NOT NULL,
    text_raw TEXT NOT NULL,
    text_norm TEXT NOT NULL,
    confidence REAL NOT NULL,
    FOREIGN KEY (file_id) REFERENCES files(id) ON DELETE CASCADE
);
```

### Column Details

| Column | Type | Nullable | Description | Semantic Meaning |
|--------|------|----------|-------------|------------------|
| `id` | INTEGER | NO | Auto-incrementing primary key | Internal segment identifier |
| `file_id` | INTEGER | NO | Foreign key to files.id | Which audio file this segment belongs to |
| `start_ms` | INTEGER | NO | Segment start time in milliseconds | Position within the audio file (relative to file start, not project start) |
| `end_ms` | INTEGER | NO | Segment end time in milliseconds | Position within the audio file |
| `text_raw` | TEXT | NO | Original transcript text | Exact text from Whisper model |
| `text_norm` | TEXT | NO | Normalized text for search | Lowercased, punctuation removed, number words converted (e.g., "twenty-one" → "21") |
| `confidence` | REAL | NO | Transcription confidence (0.0-1.0) | Whisper model's confidence score, typically 0.85-0.98 |

### Text Normalization

The `text_norm` field is optimized for search accuracy:

**Transformations:**
1. Unicode NFC normalization (handles accents, special characters)
2. Lowercase conversion
3. Smart quote replacement (curly quotes → straight quotes)
4. Hyphen to space conversion
5. Punctuation removal
6. Whitespace collapse
7. Number word to digit conversion ("twenty-one" → "21", "one hundred fifteen" → "115")

**Examples:**
```
text_raw:  "Welcome to Module 5, covering the twenty-first century!"
text_norm: "welcome to module 5 covering the 21 century"

text_raw:  "It's 4:30 PM—time for the show."
text_norm: "it s 4 30 pm time for the show"
```

### Confidence Scores

| Range | Meaning | Typical Cause |
|-------|---------|---------------|
| 0.95-1.0 | Very high confidence | Clear speech, studio quality |
| 0.85-0.95 | High confidence | Normal speech, good audio |
| 0.70-0.85 | Medium confidence | Background noise, unclear speech |
| <0.70 | Low confidence | Poor audio, heavy accent, technical terms |

**Note:** Search queries can filter by confidence using `--min-conf` flag.

### Example Rows

```sql
id  file_id  start_ms  end_ms  text_raw                                          text_norm                                      confidence
--  -------  --------  ------  ------------------------------------------------  ---------------------------------------------  ----------
1   1        0         3420    "Welcome to Module 5 of the course."              "welcome to module 5 of the course"            0.95
2   1        3420      7840    "Today we'll cover immunization recommendations." "today we ll cover immunization recommendations" 0.92
3   2        0         5200    "Chapter 1: The Beginning"                        "chapter 1 the beginning"                      0.97
4   3        10400     15600   "This defense was stacked with hall of famers."  "this defense was stacked with hall of famers" 0.89
```

### Calculating Absolute Project Position

To find where a segment occurs in the DAW project timeline:

```sql
SELECT
    s.start_ms AS file_position_ms,
    f.start_offset_ms AS project_offset_ms,
    (s.start_ms + COALESCE(f.start_offset_ms, 0)) AS absolute_position_ms
FROM segments s
JOIN files f ON s.file_id = f.id
WHERE s.id = 4;
```

**Result:**
```
file_position_ms: 10400
project_offset_ms: 37988286
absolute_position_ms: 37998686  (10h 33m 18s on project timeline)
```

---

## Table: segments_fts

**Purpose:** Full-text search virtual table using SQLite FTS5 for fast text matching.

### Schema

```sql
CREATE VIRTUAL TABLE segments_fts USING fts5(
    text_norm,
    content='segments',
    content_rowid='id',
    tokenize='unicode61 remove_diacritics 2'
);
```

### Configuration Details

| Setting | Value | Purpose |
|---------|-------|---------|
| `text_norm` | Column | Searches normalized text (see segments.text_norm) |
| `content='segments'` | External content | Data lives in segments table, not duplicated |
| `content_rowid='id'` | Rowid mapping | Maps FTS rowid to segments.id |
| `tokenize='unicode61 remove_diacritics 2'` | Tokenizer | Unicode-aware, removes accents, 2-3 char tokens |

### FTS5 Features

**Operators:**
- `MATCH 'word'` - Simple word search
- `MATCH 'word1 word2'` - Both words (AND)
- `MATCH '"exact phrase"'` - Phrase search
- `MATCH 'word*'` - Prefix search
- `MATCH 'word1 OR word2'` - Either word
- `MATCH 'word1 NOT word2'` - Exclude words

**Ranking:**
- `bm25(segments_fts)` - Returns BM25 relevance score (lower = better)
- Used in ORDER BY for result ranking

### How It Works

1. **Indexing:** Triggers automatically populate segments_fts when segments are inserted/updated/deleted
2. **Searching:** Queries use `segments_fts MATCH 'query'` for fast text lookup
3. **Joining:** Results join back to segments table for full data
4. **Ranking:** BM25 scores combined with confidence, recency, phrase coverage for final ranking

### Example Query

```sql
SELECT
    s.id,
    s.text_norm,
    bm25(segments_fts) AS bm25_score
FROM segments_fts
JOIN segments s ON segments_fts.rowid = s.id
WHERE segments_fts MATCH 'immunization'
ORDER BY bm25_score
LIMIT 5;
```

**Result:**
```
id  text_norm                                      bm25_score
--  ---------------------------------------------  ----------
2   "today we ll cover immunization recommendations" -2.834
5   "the immunization schedule for adults"          -2.421
8   "immunization is critical for public health"    -2.118
```

---

## Indexes

### Primary Keys (Automatic)

```sql
-- Automatically created by SQLite
files.id
segments.id
```

### Unique Constraints

```sql
-- Prevents duplicate file paths
CREATE UNIQUE INDEX sqlite_autoindex_files_1 ON files(rel_path);
```

### Foreign Key Indexes

```sql
-- Speeds up JOIN between segments and files
-- Automatically created by SQLite for ON DELETE CASCADE
CREATE INDEX idx_segments_file_id ON segments(file_id);
```

### Search Optimization Indexes

```sql
-- Speeds up queries filtering by start_offset_ms presence
CREATE INDEX IF NOT EXISTS idx_files_start_offset ON files(start_offset_ms);

-- Note: segments_fts is itself an index (virtual table)
```

### Query Performance

| Query Pattern | Index Used | Performance |
|---------------|------------|-------------|
| `SELECT * FROM files WHERE rel_path = ?` | UNIQUE on rel_path | O(log n) |
| `SELECT * FROM segments WHERE file_id = ?` | idx_segments_file_id | O(log n) |
| `SELECT * FROM files WHERE start_offset_ms IS NOT NULL` | idx_files_start_offset | O(log n) |
| `SELECT * FROM segments_fts WHERE text_norm MATCH ?` | FTS5 index | O(log n) |

---

## Triggers

Triggers keep the FTS5 index synchronized with the segments table.

### INSERT Trigger

```sql
CREATE TRIGGER segments_ai AFTER INSERT ON segments BEGIN
    INSERT INTO segments_fts(rowid, text_norm)
    VALUES (new.id, new.text_norm);
END;
```

**When:** After a new segment is inserted
**Action:** Adds the segment's normalized text to FTS5 index

### DELETE Trigger

```sql
CREATE TRIGGER segments_ad AFTER DELETE ON segments BEGIN
    INSERT INTO segments_fts(segments_fts, rowid, text_norm)
    VALUES('delete', old.id, old.text_norm);
END;
```

**When:** After a segment is deleted
**Action:** Removes the segment from FTS5 index

### UPDATE Trigger

```sql
CREATE TRIGGER segments_au AFTER UPDATE ON segments BEGIN
    INSERT INTO segments_fts(segments_fts, rowid, text_norm)
    VALUES('delete', old.id, old.text_norm);
    INSERT INTO segments_fts(rowid, text_norm)
    VALUES (new.id, new.text_norm);
END;
```

**When:** After a segment is updated
**Action:** Deletes old entry, inserts new entry in FTS5 index

**Important:** These triggers are critical. If you modify segments directly in SQL without triggers, the FTS index will become out of sync.

---

## Common Queries

### Find All Files with Offsets

```sql
SELECT
    rel_path,
    start_offset_ms,
    start_offset_ms / 1000.0 AS start_offset_seconds,
    printf('%02d:%02d:%02d.%03d',
        start_offset_ms / 3600000,
        (start_offset_ms % 3600000) / 60000,
        (start_offset_ms % 60000) / 1000,
        start_offset_ms % 1000
    ) AS start_offset_timecode
FROM files
WHERE start_offset_ms IS NOT NULL
ORDER BY start_offset_ms DESC;
```

### Search Transcripts (Full Implementation)

```sql
SELECT
    s.id,
    s.start_ms,
    s.end_ms,
    s.text_norm,
    s.confidence,
    f.rel_path,
    f.abs_path,
    f.start_offset_ms,
    bm25(segments_fts) AS bm25_score
FROM segments_fts
JOIN segments s ON segments_fts.rowid = s.id
JOIN files f ON s.file_id = f.id
WHERE segments_fts MATCH ?
  AND s.confidence >= ?
ORDER BY bm25_score
LIMIT ?;
```

**Parameters:**
- `?1` - Search query (e.g., "immunization")
- `?2` - Minimum confidence (e.g., 0.8)
- `?3` - Result limit (e.g., 50)

### Get All Segments for a File

```sql
SELECT
    s.id,
    s.start_ms,
    s.end_ms,
    s.text_raw,
    s.confidence,
    printf('%02d:%02d:%02d.%03d',
        s.start_ms / 3600000,
        (s.start_ms % 3600000) / 60000,
        (s.start_ms % 60000) / 1000,
        s.start_ms % 1000
    ) AS start_timecode
FROM segments s
JOIN files f ON s.file_id = f.id
WHERE f.rel_path = ?
ORDER BY s.start_ms;
```

### Calculate Storage Statistics

```sql
SELECT
    COUNT(*) AS total_files,
    SUM(size_bytes) AS total_size_bytes,
    SUM(size_bytes) / 1024.0 / 1024.0 AS total_size_mb,
    SUM(duration_ms) / 1000.0 / 60.0 AS total_duration_minutes,
    COUNT(CASE WHEN transcribed_at IS NOT NULL THEN 1 END) AS transcribed_files,
    COUNT(CASE WHEN start_offset_ms IS NOT NULL THEN 1 END) AS files_with_offset
FROM files;
```

### Find Files Modified Recently

```sql
SELECT
    rel_path,
    datetime(mtime_ns / 1000000000, 'unixepoch') AS modified_date,
    size_bytes / 1024.0 / 1024.0 AS size_mb,
    duration_ms / 1000.0 AS duration_seconds
FROM files
WHERE mtime_ns > ?
ORDER BY mtime_ns DESC;
```

**Parameter:** `?1` - Cutoff timestamp in nanoseconds (e.g., 1735000000000000000 for a specific date)

### Get Segment Count Per File

```sql
SELECT
    f.rel_path,
    COUNT(s.id) AS segment_count,
    AVG(s.confidence) AS avg_confidence,
    f.duration_ms / 1000.0 AS duration_seconds
FROM files f
LEFT JOIN segments s ON f.id = s.file_id
GROUP BY f.id
ORDER BY segment_count DESC;
```

---

## Data Flow

### Indexing Flow

```
1. vrs-index scans filesystem
   ↓
2. For each audio file:
   - Compute fast_hash (xxHash64 of first+last 256KB)
   - Check if file exists in database
   - If NEW or CHANGED:
     ↓
3. Probe with ffprobe:
   - Extract duration_ms, sample_rate
   - Extract start_offset_ms from time_reference metadata (if present)
     ↓
4. Transcribe with Whisper:
   - Convert audio to 16kHz mono PCM via ffmpeg
   - Run whisper.cpp model
   - Get segments with start_ms, end_ms, text_raw, confidence
     ↓
5. Normalize text:
   - Apply Unicode NFC, lowercase, remove punctuation
   - Convert number words to digits
   - Result: text_norm
     ↓
6. Store in database:
   - INSERT into files table
   - INSERT into segments table (triggers auto-populate segments_fts)
```

### Search Flow

```
1. User enters query: "immunization recommendations"
   ↓
2. Normalize query (same as text_norm)
   ↓
3. FTS5 MATCH against segments_fts
   - Returns matching segment IDs with BM25 scores
     ↓
4. JOIN to segments table
   - Get full segment data (text_raw, confidence, timestamps)
     ↓
5. JOIN to files table
   - Get file path and start_offset_ms
     ↓
6. Calculate absolute position:
   - absolute_ms = start_ms + start_offset_ms (if offset exists)
     ↓
7. Rank results:
   - Combine BM25, confidence, recency, phrase coverage
     ↓
8. Format output:
   - Convert ms to timecodes (HH:MM:SS.mmm)
   - Display FILE START, OFFSET, ABSOLUTE columns
```

---

## Future Web API Considerations

### RESTful Endpoints (Proposed)

```
GET  /api/files                    - List all files
GET  /api/files/:id                - Get file details
GET  /api/files/:id/segments       - Get segments for file
GET  /api/search?q=...             - Search transcripts
GET  /api/stats                    - Database statistics
POST /api/reaper/jump              - Jump Reaper cursor (web control)
```

### JSON Response Format

**File Object:**
```json
{
  "id": 1,
  "rel_path": "APHA/Module5/intro.wav",
  "abs_path": "/Users/.../APHA/Module5/intro.wav",
  "duration_ms": 36198,
  "duration_timecode": "00:00:36.198",
  "start_offset_ms": null,
  "start_offset_timecode": null,
  "transcribed_at": 1735000000,
  "model": "ggml-medium.en.bin",
  "segment_count": 12
}
```

**Segment Object:**
```json
{
  "id": 1,
  "file_id": 1,
  "start_ms": 0,
  "end_ms": 3420,
  "start_timecode": "00:00:00.000",
  "end_timecode": "00:00:03.420",
  "text": "Welcome to Module 5 of the course.",
  "confidence": 0.95
}
```

**Search Result Object:**
```json
{
  "rank": 1,
  "score": 3.421,
  "segment": {
    "id": 2,
    "start_ms": 3420,
    "end_ms": 7840,
    "start_timecode": "00:00:03.420",
    "end_timecode": "00:00:07.840",
    "text": "Today we'll cover immunization recommendations.",
    "confidence": 0.92
  },
  "file": {
    "id": 1,
    "rel_path": "APHA/Module5/intro.wav",
    "start_offset_ms": 10000,
    "start_offset_timecode": "00:00:10.000"
  },
  "absolute_ms": 13420,
  "absolute_timecode": "00:00:13.420"
}
```

### Reaper Integration API

**POST /api/reaper/jump**
```json
{
  "segment_id": 4,
  "position_type": "absolute"  // or "file_start"
}
```

**Response:**
```json
{
  "success": true,
  "position_seconds": 10553.1,
  "reaper_response": "OK"
}
```

**Backend Implementation:**
```javascript
// Calculate position
const segment = await getSegment(segment_id);
const file = await getFile(segment.file_id);

let positionMs;
if (position_type === 'absolute' && file.start_offset_ms) {
  positionMs = segment.start_ms + file.start_offset_ms;
} else {
  positionMs = segment.start_ms;
}

const positionSeconds = positionMs / 1000.0;

// Call Reaper API
wwr_start();
wwr_req("SET/POS/" + positionSeconds);
```

### Database Locking Considerations

SQLite supports concurrent reads but only one writer at a time:

- **Multiple web requests:** Can read simultaneously ✓
- **Search while indexing:** Read queries block until write completes ⚠️
- **WAL mode (enabled):** Improves concurrency by allowing reads during writes ✓

**Recommendation:** For web frontend, consider:
1. Keep WAL mode enabled (`PRAGMA journal_mode=WAL`)
2. Use read-only connections for search endpoints
3. Queue write operations (re-indexing) to avoid blocking reads
4. Cache frequent queries (file list, stats) in memory

### Security Considerations

**SQL Injection Prevention:**
```javascript
// ❌ NEVER do this
const query = `SELECT * FROM files WHERE rel_path = '${userInput}'`;

// ✓ Always use parameterized queries
const query = `SELECT * FROM files WHERE rel_path = ?`;
db.get(query, [userInput]);
```

**Path Traversal Prevention:**
```javascript
// Validate rel_path doesn't contain ../ or absolute paths
function isValidRelPath(path) {
  return !path.includes('..') && !path.startsWith('/');
}
```

---

## Database Maintenance

### Vacuum

Reclaim unused space after deleting many files:
```sql
VACUUM;
```

### Integrity Check

Verify database structure:
```sql
PRAGMA integrity_check;
```

### FTS5 Rebuild

If FTS index becomes corrupted:
```sql
INSERT INTO segments_fts(segments_fts) VALUES('rebuild');
```

### Analyze

Update query planner statistics:
```sql
ANALYZE;
```

---

## Schema Version History

### Version 1.0 (2025-10-23)

**Initial schema with start_offset_ms support:**
- Added `files` table with start_offset_ms field
- Added `segments` table with text normalization
- Added `segments_fts` virtual table for full-text search
- Added triggers for FTS5 synchronization
- Added indexes for query performance

**Migration Notes:**
- Clean slate approach (delete old DB, re-index)
- start_offset_ms nullable for backward compatibility
- All timestamps stored as INTEGER milliseconds for consistency

---

## Appendix: Sample Database

Here's a minimal sample database for testing:

```sql
-- Insert sample file without offset
INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms, fast_hash, transcribed_at, model, start_offset_ms)
VALUES ('test/sample.wav', '/path/to/test/sample.wav', 1735000000000000000, 1000000, 30000, 'abc123', 1735000000, 'ggml-medium.en.bin', NULL);

-- Insert sample file with offset
INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms, fast_hash, transcribed_at, model, start_offset_ms)
VALUES ('test/offset.wav', '/path/to/test/offset.wav', 1735000100000000000, 2000000, 45000, 'def456', 1735000100, 'ggml-medium.en.bin', 10000);

-- Insert segments (triggers will auto-populate FTS)
INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
VALUES (1, 0, 5000, 'Welcome to the test recording.', 'welcome to the test recording', 0.95);

INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
VALUES (1, 5000, 10000, 'This demonstrates the database schema.', 'this demonstrates the database schema', 0.92);

INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
VALUES (2, 0, 8000, 'This file has a project offset.', 'this file has a project offset', 0.97);
```

---

## Questions?

For implementation details, see:
- `crates/vrs-core/src/db/schema.sql` - Raw SQL schema
- `crates/vrs-core/src/db/mod.rs` - Rust database operations
- `docs/plans/2025-10-23-start-offset-feature.md` - Start offset feature design
