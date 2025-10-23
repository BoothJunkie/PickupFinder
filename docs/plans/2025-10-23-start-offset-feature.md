# Start Offset Feature Design

**Date:** 2025-10-23
**Status:** Approved for implementation
**Complexity:** Low (1-2 days)

## Overview

Add support for extracting and displaying project timeline offsets from exported audio files. This enables users to locate search results in both the audio file itself and within the original DAW project timeline.

## User Problem

When exporting audio from Reaper with "Embed start offset" enabled, the audio file contains metadata indicating where it was positioned in the project timeline. Currently, search results only show timestamps within the audio file, making it difficult to jump to the exact location in the DAW project.

## Solution

Extract the `time_reference` metadata during indexing, store it in the database, and display three timestamps in search results:

1. **File Start**: Position within the audio file (existing)
2. **Offset**: Where the file starts in the project timeline (new)
3. **Absolute**: Exact project timeline position (File Start + Offset, new)

## Use Cases

### Primary: DAW Navigation
- User searches for a phrase
- Results show "ABSOLUTE: 01:47:45"
- User opens Reaper project and jumps to 01:47:45
- Cursor lands within a few seconds of the spoken phrase

### Future: Web Control Integration
- Web interface displays search results
- User clicks result
- JavaScript calls Reaper API: `wwr_req("SET/POS/" + absoluteSeconds)`
- Reaper cursor automatically jumps to position

## Technical Design

### Database Schema

**Add column to `files` table:**
```sql
-- Stores where this audio file begins in the original project timeline (in milliseconds)
-- NULL = no offset metadata available (show "N/A" in search results)
-- 0 = file starts at project beginning (00:00:00.000)
-- Convert to seconds for Reaper API: start_offset_ms / 1000.0
ALTER TABLE files ADD COLUMN start_offset_ms INTEGER;

CREATE INDEX idx_files_start_offset ON files(start_offset_ms);
```

**Why milliseconds?**
- Consistency with existing schema (`duration_ms`, `start_ms`, `end_ms`)
- No floating point precision loss
- Easy conversion to seconds for Reaper API: `start_offset_ms / 1000.0`
- Integer math is exact and SQL-friendly

### Metadata Extraction

**Reaper exports two metadata formats:**

1. **BWF (Broadcast Wave Format)** - WAV, FLAC, WV
   - Tag: `time_reference`
   - Value: Sample count (integer)
   - Example: `"480000"` = 480,000 samples

2. **ID3** - MP3, WAV, AIFF
   - Tag: `TIME_REFERENCE`
   - Value: Sample count (integer)
   - Example: `"480000"` = 480,000 samples

**Calculation:**
```
start_offset_ms = (time_reference * 1000) / sample_rate
```

**Example:**
```
time_reference = 480000 samples
sample_rate = 48000 Hz
start_offset_ms = (480000 * 1000) / 48000 = 10000 ms = 10.0 seconds
```

### Code Changes

#### 1. FileRecord Type (types.rs)
```rust
pub struct FileRecord {
    pub id: Option<i64>,
    pub rel_path: String,
    pub abs_path: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub duration_ms: i64,
    pub fast_hash: String,
    pub transcribed_at: Option<i64>,
    pub model: String,
    pub start_offset_ms: Option<i64>,  // NEW FIELD
}
```

#### 2. Media Probe (probe.rs)
```rust
pub struct MediaInfo {
    pub duration_ms: i64,
    pub sample_rate: u32,
    pub start_offset_ms: Option<i64>,  // NEW FIELD
}

impl MediaInfo {
    pub fn from_ffprobe(path: &Path) -> Result<Self> {
        let output = Command::new("ffprobe")
            .args(["-v", "quiet", "-print_format", "json",
                   "-show_format", "-show_streams"])
            .arg(path)
            .output()?;

        let data: Value = serde_json::from_slice(&output.stdout)?;

        // Existing extraction logic for duration, sample_rate...

        // NEW: Extract start offset
        let start_offset_ms = Self::extract_start_offset(&data, sample_rate);

        Ok(MediaInfo { duration_ms, sample_rate, start_offset_ms })
    }

    fn extract_start_offset(data: &Value, sample_rate: u32) -> Option<i64> {
        let tags = data["format"]["tags"].as_object()?;

        // Try BWF format first (time_reference)
        let time_ref_str = tags.get("time_reference")
            .or_else(|| tags.get("TIME_REFERENCE"))?  // Try ID3 format
            .as_str()?;

        let time_ref_samples: i64 = time_ref_str.parse().ok()?;

        // Convert samples to milliseconds
        let start_offset_ms = (time_ref_samples * 1000) / sample_rate as i64;

        Some(start_offset_ms)
    }
}
```

#### 3. Database Operations (db/mod.rs)
```rust
// Update INSERT query
pub fn insert_file(&self, file: &FileRecord) -> Result<i64> {
    self.conn.execute(
        "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes,
                           duration_ms, fast_hash, transcribed_at, model, start_offset_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            file.rel_path, file.abs_path, file.mtime_ns, file.size_bytes,
            file.duration_ms, file.fast_hash, file.transcribed_at, file.model,
            file.start_offset_ms,  // NEW
        ],
    )?;
    Ok(self.conn.last_insert_rowid())
}

// Update SELECT queries to include start_offset_ms
```

#### 4. Search Results (types.rs, search/mod.rs)
```rust
pub struct QueryResult {
    pub rank: usize,
    pub score: f64,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text_snippet: String,
    pub confidence: f64,
    pub rel_path: String,
    pub abs_path: String,
    pub start_timecode: String,
    pub end_timecode: String,
    pub start_offset_ms: Option<i64>,      // NEW
    pub start_offset_timecode: String,     // NEW
    pub absolute_ms: Option<i64>,          // NEW
    pub absolute_timecode: String,         // NEW
}

impl QueryResult {
    pub fn new(/* ... */, start_offset_ms: Option<i64>) -> Self {
        let start_timecode = Self::format_timecode(start_ms);
        let end_timecode = Self::format_timecode(end_ms);

        let (start_offset_timecode, absolute_ms, absolute_timecode) =
            if let Some(offset) = start_offset_ms {
                let abs = start_ms + offset;
                (Self::format_timecode(offset), Some(abs), Self::format_timecode(abs))
            } else {
                ("N/A".to_string(), None, "N/A".to_string())
            };

        QueryResult {
            // ... existing fields
            start_offset_ms,
            start_offset_timecode,
            absolute_ms,
            absolute_timecode,
        }
    }
}
```

#### 5. Search Display (vorsearch/main.rs)

**Pretty output:**
```rust
fn print_results(results: &[QueryResult]) {
    println!("{:<4} {:<7} {:<12} {:<12} {:<12} {}",
             "RANK", "SCORE", "FILE START", "OFFSET", "ABSOLUTE", "FILE");
    println!("{}", "=".repeat(80));

    for result in results {
        println!("{:<4} {:<7.3} {:<12} {:<12} {:<12} {}",
                 result.rank,
                 result.score,
                 result.start_timecode,
                 result.start_offset_timecode,  // NEW
                 result.absolute_timecode,       // NEW
                 result.rel_path);
        println!("      \"{}\"", result.text_snippet);
    }
}
```

**JSON output:**
```rust
#[derive(Serialize)]
struct JsonResult {
    rank: usize,
    score: f64,
    start_ms: i64,
    start_timecode: String,
    start_offset_ms: Option<i64>,     // NEW
    start_offset_timecode: String,     // NEW
    absolute_ms: Option<i64>,          // NEW
    absolute_timecode: String,         // NEW
    end_ms: i64,
    // ... rest
}
```

### Example Output

**Search: "immunization recommendations"**

**Pretty format:**
```
Found 2 result(s) for: immunization recommendations

RANK SCORE   FILE START   OFFSET       ABSOLUTE     FILE
================================================================================
1    3.421   00:02:15     00:00:10     00:02:25     test.wav
      "welcome to the immunization recommendations course..."

2    2.834   00:00:12     N/A          N/A          old-file.wav
      "today we'll cover immunization recommendations..."
```

**JSON format:**
```json
{
  "rank": 1,
  "score": 3.421,
  "start_ms": 135000,
  "start_timecode": "00:02:15.000",
  "start_offset_ms": 10000,
  "start_offset_timecode": "00:00:10.000",
  "absolute_ms": 145000,
  "absolute_timecode": "00:02:25.000",
  "file": "test.wav"
}
```

## Migration Strategy

**Approach:** Clean slate (Option B)

Since production database has minimal data (few dozen files), we'll clear and re-index:

```bash
# 1. Backup existing database (optional)
cp ~/Library/Application\ Support/VORendersSearch/index.db ~/Desktop/index-backup.db

# 2. Remove old database
rm ~/Library/Application\ Support/VORendersSearch/index.db

# 3. Rebuild with new schema
./target/release/vrs-index --once
```

Re-indexing will:
- Create new database with updated schema
- Extract start_offset_ms for all files
- Transcribe all files fresh (takes ~minutes for few dozen files)

## Testing

### Test Files
Located at: `/Users/delgaudm/Dropbox/dev/VORendersSearch/OffsetTestRenders/`

1. **Start Offest Test.wav**
   - BWF format with `time_reference: "480000"`
   - Sample rate: 48000 Hz
   - Expected offset: 10.000 seconds

2. **Start Offest Test.mp3**
   - ID3 format with `TIME_REFERENCE: "480000"`
   - Sample rate: 48000 Hz
   - Expected offset: 10.000 seconds

### Validation Steps

1. **Index test files:**
   ```bash
   ./target/release/vrs-index --root OffsetTestRenders --db test.db --once
   ```

2. **Verify database:**
   ```bash
   sqlite3 test.db "SELECT rel_path, start_offset_ms FROM files;"
   # Expected: start_offset_ms = 10000
   ```

3. **Search and verify display:**
   ```bash
   ./target/release/vorsearch --db test.db "test"
   # Expected: OFFSET shows 00:00:10.000
   ```

4. **Test JSON output:**
   ```bash
   ./target/release/vorsearch --db test.db --json "test" | jq '.start_offset_ms'
   # Expected: 10000
   ```

5. **Test files without offset:**
   - Search should show "N/A" for OFFSET and ABSOLUTE columns

## Future Enhancements

### Web Control Integration (Out of Scope)

**Vision:** Click search result → Reaper jumps to position

**Implementation sketch:**
```javascript
function jumpToSearchResult(result) {
    const absoluteSeconds = result.absolute_ms / 1000.0;
    wwr_start();  // Initialize Reaper web control
    wwr_req("SET/POS/" + absoluteSeconds);
}
```

**Requirements:**
- Web interface displaying search results
- Reaper web control enabled (same machine)
- Click handler on search results

**Data is ready:** `absolute_ms` provides exact position in seconds

## Files Modified

1. `crates/vrs-core/src/types.rs` - Add start_offset_ms to FileRecord, QueryResult
2. `crates/vrs-core/src/probe.rs` - Extract time_reference metadata
3. `crates/vrs-core/src/db/schema.sql` - Add start_offset_ms column
4. `crates/vrs-core/src/db/mod.rs` - Update queries to include start_offset_ms
5. `crates/vrs-core/src/search/mod.rs` - Calculate absolute timestamps
6. `crates/vorsearch/src/main.rs` - Display new columns
7. `docs/USAGE.md` - Document new search output format

## Success Criteria

✅ Test files show correct 10.000 second offset
✅ Search results display three timestamp columns
✅ Files without offset show "N/A" gracefully
✅ JSON output includes new fields
✅ Production database rebuilt with new schema
✅ All existing tests pass

## Timeline

**Estimated effort:** 1-2 days
- Schema + types: 1-2 hours
- Metadata extraction: 2-3 hours
- Search display: 2-3 hours
- Testing + docs: 1-2 hours
