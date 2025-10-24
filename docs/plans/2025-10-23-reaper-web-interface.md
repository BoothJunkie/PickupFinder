# Reaper Web Interface Design

**Date:** 2025-10-23
**Status:** Approved for implementation
**Complexity:** Medium (3-5 days)

## Overview

Build a web-based interface for VORendersSearch that integrates with Reaper's web control system. This enables voiceover artists to search transcripts and jump directly to correction points in their DAW without switching between terminal and Reaper.

## User Problem

**Current workflow (painful):**
1. Receive QA pack with corrections (highlighted paragraphs/sentences to retake)
2. Search in terminal: `./vorsearch "fluphenazine prescription"`
3. Get results, note timestamp
4. **Alt-Tab to Reaper**
5. Manually navigate to timestamp
6. **Alt-Tab back to terminal**
7. Search next correction
8. Repeat 20+ times per chapter

**New workflow (streamlined):**
1. Open Reaper web interface (stays open)
2. Search: "fluphenazine prescription"
3. Click result → full transcript loads
4. Click phrase in transcript → Reaper cursor jumps automatically
5. Search next correction (no Alt-Tab needed)
6. Repeat seamlessly

## Use Cases

### Primary: QA Correction Pickups

**Scenario A:** QA sends highlighted paragraphs
- User searches for phrase from highlighted section
- Clicks result to load full transcript
- Uses browser Ctrl+F to find exact sentence if needed
- Clicks phrase → cursor jumps to project position
- Records pickup
- Searches next correction

**Scenario B:** QA sends spreadsheet with error descriptions
- User searches for phrase near error timestamp
- Loads transcript
- Scrolls to find exact correction spot
- Clicks → cursor jumps
- Records pickup

### Secondary: Script Review

- Load entire chapter transcript
- Browse chronologically while listening
- Click segments to verify sync with audio
- Mark problematic sections for re-recording

## Architecture

### System Components

```
┌──────────────────────────────────────────────────────────┐
│ Reaper (Web Server)                                       │
│ - Serves VORenderSearch.html from reaper_www_root        │
│ - Provides main.js (wwr_req, wwr_start)                  │
│ - Auto-assigned port (e.g., localhost:8123)              │
└──────────────────────────────────────────────────────────┘
                            ↓
┌──────────────────────────────────────────────────────────┐
│ VORenderSearch.html (Reaper-served)                      │
│ - Pure HTML/vanilla JavaScript                           │
│ - Sticky search header                                    │
│ - Results list                                            │
│ - Transcript viewer                                       │
│ - Calls wwr_req() for cursor control                     │
└──────────────────────────────────────────────────────────┘
         ↑ Fetch API calls                ↓ wwr_req()
┌────────────────────────┐    ┌──────────────────────────┐
│ vrs-api (localhost:3000)│    │ Reaper (cursor control)  │
│ - Rust HTTP server     │    │ - SET/POS command        │
│ - CORS enabled         │    │ - Jump to timestamp      │
│ - JSON responses       │    └──────────────────────────┘
│ - Queries SQLite DB    │
└────────────────────────┘
          ↓
┌────────────────────────┐
│ SQLite Database        │
│ ~/Library/Application  │
│   Support/VORendersSearch/index.db │
└────────────────────────┘
```

### Technology Stack

**Backend:**
- Rust (`actix-web` framework)
- Reuses existing `vrs-core` database code
- CORS middleware for cross-origin requests
- JSON serialization via `serde`

**Frontend:**
- Pure HTML5 (no frameworks)
- Vanilla JavaScript (ES6+)
- CSS3 with modern dark theme
- Fetch API for async requests
- Reaper `main.js` integration

**No build step required** - just copy HTML to `reaper_www_root`

---

## API Design

### Endpoint: Search Transcripts

```http
GET /api/search?q=fluphenazine&limit=50&min_conf=0.8
```

**Query Parameters:**
| Parameter | Type | Required | Default | Description |
|-----------|------|----------|---------|-------------|
| `q` | string | Yes | - | Search phrase (normalized automatically) |
| `limit` | integer | No | 50 | Maximum results to return |
| `min_conf` | float | No | 0.0 | Minimum confidence score (0.0-1.0) |

**Response:**
```json
{
  "query": "fluphenazine",
  "result_count": 3,
  "results": [
    {
      "segment_id": 45,
      "file_id": 12,
      "file_name": "Chapter3_Medications.wav",
      "rel_path": "Audiobook/Chapter3_Medications.wav",
      "start_ms": 135000,
      "end_ms": 140000,
      "start_offset_ms": 10000,
      "absolute_ms": 145000,
      "absolute_seconds": 145.0,
      "text_snippet": "...the dosage of fluphenazine should be carefully monitored...",
      "confidence": 0.95,
      "score": 4.23
    }
  ]
}
```

**SQL Implementation:**
```sql
SELECT
    s.id AS segment_id,
    f.id AS file_id,
    f.rel_path,
    s.start_ms,
    s.end_ms,
    f.start_offset_ms,
    (s.start_ms + COALESCE(f.start_offset_ms, 0)) AS absolute_ms,
    s.text_raw AS text_snippet,
    s.confidence,
    bm25(segments_fts) AS score
FROM segments_fts
JOIN segments s ON segments_fts.rowid = s.id
JOIN files f ON s.file_id = f.id
WHERE segments_fts MATCH ?
  AND s.confidence >= ?
ORDER BY score
LIMIT ?
```

---

### Endpoint: Get File Transcript

```http
GET /api/files/:id/segments
```

**Path Parameters:**
| Parameter | Type | Description |
|-----------|------|-------------|
| `id` | integer | File ID from search results |

**Response:**
```json
{
  "file_id": 12,
  "file_name": "Chapter3_Medications.wav",
  "rel_path": "Audiobook/Chapter3_Medications.wav",
  "duration_ms": 1800000,
  "start_offset_ms": 10000,
  "segment_count": 342,
  "segments": [
    {
      "id": 40,
      "start_ms": 0,
      "end_ms": 5200,
      "start_timecode": "00:00:00.000",
      "absolute_seconds": 10.0,
      "text": "Chapter 3: Medication Management in Primary Care"
    },
    {
      "id": 41,
      "start_ms": 5200,
      "end_ms": 12400,
      "start_timecode": "00:00:05.200",
      "absolute_seconds": 15.2,
      "text": "Welcome to the third chapter of our clinical guidelines series."
    }
  ]
}
```

**Calculation:**
```rust
absolute_seconds = (segment.start_ms + file.start_offset_ms.unwrap_or(0)) as f64 / 1000.0
```

**SQL Implementation:**
```sql
SELECT
    s.id,
    s.start_ms,
    s.end_ms,
    s.text_raw AS text,
    (s.start_ms + COALESCE(f.start_offset_ms, 0)) / 1000.0 AS absolute_seconds
FROM segments s
JOIN files f ON s.file_id = f.id
WHERE f.id = ?
ORDER BY s.start_ms
```

---

### Endpoint: Health Check

```http
GET /api/health
```

**Response:**
```json
{
  "status": "ok",
  "database": "connected",
  "file_count": 42,
  "segment_count": 8234
}
```

---

## Frontend Design

### HTML Structure

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>VO Render Search</title>
    <script src="main.js"></script>
    <style>
        /* Color scheme and styles */
    </style>
</head>
<body>
    <!-- 1. STICKY HEADER -->
    <div id="searchHeader">
        <div class="search-container">
            <input type="text" id="searchBox" placeholder="Search transcript...">
            <button id="searchBtn" onclick="search()">Search</button>
            <span id="resultCount"></span>
        </div>
    </div>

    <!-- 2. SEARCH RESULTS -->
    <div id="searchResults">
        <div id="resultsContainer"></div>
    </div>

    <!-- 3. TRANSCRIPT VIEWER -->
    <div id="transcriptSection" style="display:none;">
        <h2 id="transcriptTitle"></h2>
        <div id="transcriptSegments"></div>
    </div>

    <script>
        // JavaScript implementation
    </script>
</body>
</html>
```

---

### Color Scheme (Modern Dark Theme)

**Base Colors:**
```css
--bg-primary: #0d1117;       /* GitHub Dark background */
--bg-secondary: #161b22;     /* Slightly lighter panels */
--bg-tertiary: #21262d;      /* Input backgrounds */
--bg-hover: #30363d;         /* Hover states */

--text-primary: #c9d1d9;     /* Primary text */
--text-secondary: #8b949e;   /* Secondary text */
--text-muted: #6e7681;       /* Muted text */

--accent-primary: #58a6ff;   /* Blue - clickable items */
--accent-success: #3fb950;   /* Green - highlights */
--accent-warning: #d29922;   /* Gold - matches */

--border-primary: #30363d;   /* Borders */
--shadow: rgba(0, 0, 0, 0.3); /* Shadows */
```

**Component Styles:**

```css
/* Sticky Header */
#searchHeader {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border-primary);
    padding: 16px;
    box-shadow: 0 2px 8px var(--shadow);
    z-index: 1000;
}

/* Search Input */
input[type="text"] {
    background: var(--bg-tertiary);
    color: var(--text-primary);
    border: 1px solid var(--border-primary);
    padding: 10px 14px;
    font-size: 14px;
    border-radius: 6px;
    width: 500px;
}

input[type="text"]:focus {
    outline: none;
    border-color: var(--accent-primary);
    box-shadow: 0 0 0 3px rgba(88, 166, 255, 0.1);
}

/* Search Button */
button {
    background: var(--accent-primary);
    color: #fff;
    border: none;
    padding: 10px 20px;
    font-size: 14px;
    font-weight: 500;
    border-radius: 6px;
    cursor: pointer;
    margin-left: 8px;
}

button:hover {
    background: #1f6feb;
}

/* Result Items */
.result-item {
    background: var(--bg-secondary);
    border: 1px solid var(--border-primary);
    border-radius: 6px;
    padding: 12px 16px;
    margin-bottom: 8px;
    cursor: pointer;
    transition: all 0.2s;
}

.result-item:hover {
    background: var(--bg-hover);
    border-color: var(--accent-primary);
}

.result-item .file-name {
    color: var(--accent-primary);
    font-weight: 600;
    font-size: 14px;
}

.result-item .text-snippet {
    color: var(--text-secondary);
    font-size: 13px;
    display: block;
    margin-top: 4px;
}

/* Transcript Segments */
.segment {
    padding: 8px 12px;
    margin: 4px 0;
    border-radius: 4px;
    cursor: pointer;
    transition: background 0.15s;
}

.segment:hover {
    background: var(--bg-tertiary);
}

.segment .timecode {
    color: var(--text-muted);
    font-family: 'Courier New', monospace;
    font-size: 12px;
    margin-right: 12px;
}

.segment .text {
    color: var(--text-primary);
    font-size: 14px;
    line-height: 1.6;
}

/* Search Match Highlighting */
.match-highlight {
    background: var(--accent-warning);
    color: var(--bg-primary);
    padding: 2px 4px;
    border-radius: 3px;
    font-weight: 600;
}
```

---

### JavaScript Implementation

```javascript
// Configuration
const API_BASE = 'http://localhost:3000/api';
let currentFileId = null;

// Initialize Reaper connection
window.onload = function() {
    wwr_start();

    // Enable Enter key for search
    document.getElementById('searchBox').addEventListener('keypress', function(e) {
        if (e.key === 'Enter') search();
    });
};

// Search transcripts
async function search() {
    const query = document.getElementById('searchBox').value.trim();
    if (!query) {
        alert('Please enter a search term');
        return;
    }

    try {
        const response = await fetch(`${API_BASE}/search?q=${encodeURIComponent(query)}`);
        const data = await response.json();
        displayResults(data);
    } catch (error) {
        console.error('Search failed:', error);
        alert('Search failed. Is the API server running?');
    }
}

// Display search results
function displayResults(data) {
    const container = document.getElementById('resultsContainer');
    const countEl = document.getElementById('resultCount');

    countEl.textContent = `${data.result_count} result(s)`;

    if (data.result_count === 0) {
        container.innerHTML = '<p class="no-results">No results found</p>';
        return;
    }

    container.innerHTML = data.results.map(r => `
        <div class="result-item" onclick="loadTranscript(${r.file_id})">
            <div class="file-name">${escapeHtml(r.file_name)}</div>
            <div class="text-snippet">${highlightMatch(r.text_snippet, data.query)}</div>
            <div class="metadata">
                <span class="timecode">${formatTimecode(r.start_ms)}</span>
                <span class="confidence">Confidence: ${(r.confidence * 100).toFixed(0)}%</span>
            </div>
        </div>
    `).join('');
}

// Load full transcript for a file
async function loadTranscript(fileId) {
    currentFileId = fileId;

    try {
        const response = await fetch(`${API_BASE}/files/${fileId}/segments`);
        const data = await response.json();
        displayTranscript(data);
    } catch (error) {
        console.error('Failed to load transcript:', error);
        alert('Failed to load transcript');
    }
}

// Display transcript
function displayTranscript(data) {
    const section = document.getElementById('transcriptSection');
    const title = document.getElementById('transcriptTitle');
    const container = document.getElementById('transcriptSegments');

    section.style.display = 'block';
    title.textContent = `TRANSCRIPT: ${data.file_name} (${data.segment_count} segments)`;

    container.innerHTML = data.segments.map(seg => `
        <div class="segment" onclick="jumpToPosition(${seg.absolute_seconds})">
            <span class="timecode">[${seg.start_timecode}]</span>
            <span class="text">${escapeHtml(seg.text)}</span>
        </div>
    `).join('');

    // Scroll to transcript
    section.scrollIntoView({ behavior: 'smooth' });
}

// Jump Reaper cursor to position
function jumpToPosition(seconds) {
    console.log(`Jumping to ${seconds} seconds`);
    wwr_req('SET/POS/' + seconds);
}

// Format milliseconds as HH:MM:SS.mmm
function formatTimecode(ms) {
    const hours = Math.floor(ms / 3600000);
    const minutes = Math.floor((ms % 3600000) / 60000);
    const seconds = Math.floor((ms % 60000) / 1000);
    const millis = ms % 1000;
    return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}.${pad(millis, 3)}`;
}

function pad(num, size = 2) {
    return String(num).padStart(size, '0');
}

// Highlight search matches in text
function highlightMatch(text, query) {
    if (!query) return escapeHtml(text);
    const regex = new RegExp(`(${escapeRegex(query)})`, 'gi');
    return escapeHtml(text).replace(regex, '<span class="match-highlight">$1</span>');
}

// Escape HTML to prevent XSS
function escapeHtml(text) {
    const div = document.createElement('div');
    div.textContent = text;
    return div.innerHTML;
}

// Escape regex special characters
function escapeRegex(str) {
    return str.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
}
```

---

## Implementation Plan

### Task 1: Backend API Server

**Create:** `crates/vrs-api/`

**Files:**
- `Cargo.toml` - Dependencies (actix-web, actix-cors, serde, vrs-core)
- `src/main.rs` - HTTP server with endpoints

**Steps:**
1. Create new binary crate
2. Implement `/api/search` endpoint
3. Implement `/api/files/:id/segments` endpoint
4. Implement `/api/health` endpoint
5. Add CORS middleware
6. Test with curl

**Testing:**
```bash
# Start server
cargo run --bin vrs-api

# Test search
curl "http://localhost:3000/api/search?q=test"

# Test transcript
curl "http://localhost:3000/api/files/1/segments"
```

---

### Task 2: Frontend HTML/CSS/JS

**Create:** `VORenderSearch.html`

**Steps:**
1. HTML structure (header, results, transcript)
2. CSS styling (dark theme, responsive)
3. JavaScript functions (search, load, jump)
4. Reaper integration (`wwr_start`, `wwr_req`)
5. Test with mock data

**Installation:**
```bash
# Copy to Reaper web root
cp VORenderSearch.html ~/Library/Application\ Support/REAPER/reaper_www_root/
```

**Configuration in Reaper:**
1. Open Reaper Preferences → Control/OSC/web
2. Click "Add"
3. Select "Web browser interface"
4. Choose file: `VORenderSearch.html`
5. Reaper assigns port (e.g., 8123)
6. Access at: `http://localhost:8123`

---

### Task 3: Integration Testing

**Test Scenarios:**

1. **Search Flow:**
   - Enter query → results appear
   - Click result → transcript loads
   - Verify segment count matches

2. **Cursor Jump:**
   - Click segment in transcript
   - Verify Reaper cursor moves to correct position
   - Check offset calculation (file position + project offset)

3. **Long Transcripts:**
   - Load 30+ minute file (300+ segments)
   - Verify scrolling works smoothly
   - Test browser Ctrl+F within transcript

4. **Error Handling:**
   - Search with no results
   - API server not running
   - Invalid file ID

5. **Multiple Files:**
   - Search returns multiple files
   - Load each file's transcript
   - Verify correct data for each

---

## User Workflow Example

**Scenario:** Correct "fluphenazine" mispronunciation in Chapter 3

1. **Start API server:**
   ```bash
   cargo run --bin vrs-api
   # Server running on localhost:3000
   ```

2. **Open Reaper web interface:**
   - Navigate to `http://localhost:8123` (Reaper-assigned port)
   - VORenderSearch.html loads

3. **Search for phrase:**
   - Type: "fluphenazine prescription dosage"
   - Click Search
   - Results show: "Chapter3_Medications.wav" at 00:02:15

4. **Load transcript:**
   - Click "Chapter3_Medications.wav"
   - Full transcript loads (342 segments)
   - Search phrase highlighted

5. **Navigate to correction:**
   - Use browser Ctrl+F to find exact sentence if needed
   - Or scroll to segment around 00:02:15

6. **Jump cursor:**
   - Click segment: "the dosage of fluphenazine should be..."
   - Reaper cursor jumps to 00:02:25 (absolute project position)

7. **Record pickup:**
   - Verify position in Reaper
   - Record correction

8. **Next correction:**
   - Search for next phrase from QA pack
   - Repeat (no Alt-Tab needed!)

---

## Future Enhancements (Out of Scope)

### Phase 2: Advanced Features
- Highlight multiple search terms in transcript
- Keyboard shortcuts (arrow keys to jump between matches)
- Confidence score filtering in UI
- Export transcript to text file

### Phase 3: QA Pack Integration
- Paste QA pack text → auto-extract phrases
- Batch search multiple corrections
- Progress tracking (5 of 23 corrections done)

### Phase 4: Collaboration
- Share transcript URLs with QA engineer
- Annotate segments with notes
- Version tracking for re-recordings

---

## File Locations

**Development:**
```
VORendersSearch/
├── crates/
│   ├── vrs-api/          ← New API server
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── main.rs
│   ├── vrs-core/         ← Existing (reused)
│   └── ...
├── VORenderSearch.html   ← Web interface
└── docs/
    └── plans/
        └── 2025-10-23-reaper-web-interface.md
```

**Deployment:**
```
~/Library/Application Support/
├── REAPER/
│   └── reaper_www_root/
│       └── VORenderSearch.html  ← Copy here
└── VORendersSearch/
    └── index.db                  ← Existing database
```

---

## Success Criteria

✅ API server starts and responds to requests
✅ Search returns relevant results from database
✅ Clicking result loads full transcript
✅ Clicking segment jumps Reaper cursor to correct position
✅ Absolute position calculation is accurate (file + offset)
✅ Long transcripts (30+ min) scroll smoothly
✅ Browser Ctrl+F works within transcript
✅ Dark theme is readable and pleasant
✅ No Alt-Tab needed during correction workflow

---

## Timeline

**Estimated effort:** 3-5 days
- Task 1 (API server): 1-2 days
- Task 2 (Frontend): 1-2 days
- Task 3 (Testing): 1 day

**Delivery:**
- Working API server binary
- HTML file ready to copy to reaper_www_root
- Documentation for setup and usage
