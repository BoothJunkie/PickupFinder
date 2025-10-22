# VORendersSearch — MVP PRD v1.0 (Definitive)

> **Goal (MVP):** Local-only macOS tool that continuously indexes and transcribes narration audio under `/Users/delgaudm/Dropbox/VO Renders/**` and provides **deterministic, fast text search** to identify the **correct file and timestamp(s)** for any pasted phrase. **No REAPER integration, no multi-user, no cloud.**

---

## 1) Product Summary

* **Name:** VORendersSearch
* **Platform:** macOS (Apple Silicon, tested on macOS 12.7.5+).
* **Run Mode:** Background indexer + command‑line search client. (A GUI can be added later; out of scope for MVP.)
* **Primary Output:** For a query string, return a ranked list of `{file_path, start_time, end_time, text_snippet, score}`.

---

## 2) Scope & Non-Goals

**In scope (MVP):**

* Watch `/Users/delgaudm/Dropbox/VO Renders/**` for supported audio files.
* Transcribe all new/changed files locally with whisper.cpp.
* Store per‑segment transcripts with timestamps in SQLite.
* Full‑text + fuzzy search over transcripts.
* CLI tool `vorsearch` to query and print results (JSON and pretty formats).

**Out of scope (MVP):**

* Any DAW integrations; opening files; media playback; marker export.
* Vector/embedding search; paraphrase models.
* Cross‑machine/NAS indexing; GUI.

---

## 3) Deterministic Requirements

* **Default root path:** `/Users/delgaudm/Dropbox/VO Renders` (configurable via env `VRS_ROOT`).
* **Supported audio formats:** `wav, aiff, aif, mp3, flac, m4a`.
* **Transcription model default:** `small.en` (whisper.cpp). Config via env `VRS_MODEL`.
* **Concurrency default:** auto‑detect physical cores; use `max(1, cores-1)` threads for transcription (`VRS_THREADS` override). File indexing serial by default.
* **Index location:** `~/Library/Application Support/VORendersSearch/index.db` (override with `VRS_DB`).
* **Logs:** JSON Lines at `~/Library/Logs/VORendersSearch/vrs.log` (override `VRS_LOG`). Level `info` default; `debug` via `VRS_LOG_LEVEL=debug`.
* **Watcher:** macOS FSEvents. On startup, perform full scan before idle watch.
* **Network:** Must not perform any outbound network requests.

---

## 4) Architecture

**Components:**

1. **Scanner/Watcher**: Recursively enumerates root; enqueues files that match extensions and are not excluded.
2. **Ingestor**: Reads media metadata; computes identity; decides if transcription is needed; writes file row.
3. **Transcriber (whisper.cpp)**: Generates segments `{start_ms, end_ms, text, confidence}`; streams results to DB.
4. **Indexer/FTS**: Maintains SQLite tables and FTS5 index for normalized text.
5. **Searcher**: Executes exact + fuzzy queries; ranks results deterministically.
6. **CLI (`vorsearch`)**: Simple interface to query and format results.

**Excludes:** daemons, launch agents; MVP runs as foreground process `vrs-index` plus CLI `vorsearch` invoked on demand.

---

## 5) File Identity & Change Detection

* **Identity:** tuple `(rel_path, size_bytes, mtime_ns, fast_hash)`.
* **`rel_path`** is path relative to `VRS_ROOT` (POSIX separators).
* **`fast_hash`:** xxhash64 over first 256KB + last 256KB of file (or full file if <512KB). Stored as lowercase hex.
* If any element of identity changes, mark file `dirty` and re‑transcribe.

---

## 6) Text Normalization Rules (Deterministic)

Apply to both **stored** `text_norm` and **query**:

1. Unicode NFC normalize.
2. Lowercase.
3. Replace typographic quotes with `'` and `"` with `"` (escaped only in storage, not printed).
4. Remove punctuation except intra‑word apostrophes and hyphens (convert hyphen to space).
5. Collapse all whitespace to single spaces; trim ends.
6. Numerals ↔ words mapping (English):

   * Map spoken forms to numerals for 0–9999 (rules + dictionary) including:

     * hyphenated forms ("twenty‑one" → "21");
     * hundreds ("one hundred fifteen" → "115");
     * ordinals → cardinals ("115th" → "115");
     * phone‑style sequences ("two oh seven" → "207").
   * Keep original `text_raw` unchanged.

---

## 7) Fuzzy Matching & Ranking

**Storage:**

* `segments(text_norm)` in FTS5 with tokenizer `unicode61 remove_diacritics 2`.
* Auxiliary `ngrams(text_ngram)` table for 3‑ to 5‑character grams (generated from `text_norm`, alnum only).

**Query Handling:**

1. Normalize query with rules above.
2. If query ≥ 5 words, split into overlapping 4‑word windows; otherwise use whole query.
3. Execute **FTS5 phrase query** for each window; union results.
4. If no hits, fallback to LIKE `%query%` on `text_norm` and an n‑gram intersection (>=2 shared 4‑grams).

**Ranking Score (deterministic):**

```
score = 1.0 * bm25                       -- FTS5 bm25
      + 0.2 * conf_norm                  -- segment confidence [0..1]
      + 0.1 * recency_norm               -- newer files within 180 days boosted
      + 0.2 * phrase_coverage            -- % of query tokens matched contiguously
```

Where:

* `conf_norm = clamp(confidence, 0, 1)` (whisper segment avg).
* `recency_norm = max(0, 1 - days_since_file/180)`.
* `phrase_coverage = matched_tokens / total_tokens` in best matching span.
  Tie‑breakers: (1) higher `phrase_coverage`, (2) shorter span (end_ms‑start_ms), (3) lexicographic `rel_path`.

**Result Limit:** default top 25 (configurable in CLI).

---

## 8) SQLite Schema (Authoritative)

```
PRAGMA foreign_keys=ON;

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

CREATE TABLE IF NOT EXISTS segments (
  id INTEGER PRIMARY KEY,
  file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
  start_ms INTEGER NOT NULL,
  end_ms INTEGER NOT NULL,
  text_raw TEXT NOT NULL,
  text_norm TEXT NOT NULL,
  confidence REAL NOT NULL
);

CREATE VIRTUAL TABLE IF NOT EXISTS segments_fts USING fts5(
  text_norm, content='segments', content_rowid='id', tokenize='unicode61 remove_diacritics 2'
);

CREATE TABLE IF NOT EXISTS ngrams (
  segment_id INTEGER NOT NULL REFERENCES segments(id) ON DELETE CASCADE,
  n INTEGER NOT NULL,           -- 3..5
  gram TEXT NOT NULL,           -- lowercase alnum only
  PRIMARY KEY (segment_id, n, gram)
);

CREATE INDEX IF NOT EXISTS idx_files_mtime ON files(mtime_ns);
CREATE INDEX IF NOT EXISTS idx_segments_file_id ON segments(file_id);
CREATE INDEX IF NOT EXISTS idx_ngrams_gram ON ngrams(gram);
```

**Triggers:**

* After insert/update on `segments`, update `segments_fts` accordingly.
* After insert on `segments`, populate `ngrams` for n=3..5.

---

## 9) CLI Specification (`vorsearch`)

**Synopsis:**

```
vorsearch [--root PATH] [--db PATH] [--limit N] [--min-conf C] [--json] QUERY...
```

* `QUERY...` (required): one or more tokens forming the phrase to search; shell handles quoting.
* `--root PATH`: overrides `VRS_ROOT` for this query only.
* `--db PATH`: path to SQLite DB; overrides `VRS_DB`.
* `--limit N`: number of results (default 25; max 200).
* `--min-conf C`: float 0..1; discard segments below confidence C (default 0.0).
* `--json`: output JSON Lines; otherwise pretty table.

**Output (pretty):**

```
RANK SCORE  START     END       FILE
1    2.431  00:12:39  00:12:44  Clients/Acme/Mod2/slide_115.wav
      “... our goal is to reduce downtime by 17 percent by Q3 ...”
```

**Output (JSON Lines):** one object per result:

```
{
  "rank": 1,
  "score": 2.431,
  "file_path": "/Users/delgaudm/Dropbox/VO Renders/Clients/Acme/Mod2/slide_115.wav",
  "rel_path": "Clients/Acme/Mod2/slide_115.wav",
  "start_ms": 759000,
  "end_ms": 764000,
  "start_timecode": "00:12:39.000",
  "end_timecode": "00:12:44.000",
  "text_snippet": "our goal is to reduce downtime by 17 percent by q3",
  "confidence": 0.93
}
```

**Exit Codes:** `0` success (even if zero results), `2` invalid args, `3` DB error.

---

## 10) Indexer Specification (`vrs-index`)

**Synopsis:**

```
vrs-index [--root PATH] [--db PATH] [--model NAME] [--threads N] [--once]
```

* Without `--once`, perform full scan then **watch** for changes; Ctrl‑C to exit.
* With `--once`, perform full scan + index then exit (useful for cron/launchd later).
* Reads env vars `VRS_ROOT`, `VRS_DB`, `VRS_MODEL`, `VRS_THREADS` if flags not provided.

**Exclusions:** skip hidden files/dirs, `._*`, files < 1s duration, and any path matching glob list:

```
VRS_EXCLUDE="**/Temp/**,**/.Trash/**,**/_render_cache/**"
```

**Transcription Parameters (defaults):**

* model=`small.en`, vad=`on`, beam_size=5, temperature=0.0, word_timestamps=`off` (segment‑level only).

**Retries:** exponential backoff (1s, 2s, 4s, 8s, max 60s) up to 6 attempts; then mark error.

**Logging:** JSONL records include `ts_iso`, `level`, `event`, and fields per event (e.g., `file_scanned`, `file_transcribed`, `error`).

---

## 11) Media Metadata Extraction

* Use `AVFoundation` (Swift) or `ffprobe` (static build) to read duration, samplerate, channels, format. **Choose:** **ffprobe** (deterministic output, language‑agnostic). Store raw ffprobe JSON in logs only, not DB.

---

## 12) Performance Targets

* **Search latency:** ≤ 1s for 1M segments DB on M2/32GB (warm cache), ≤ 3s cold.
* **Transcription throughput:** small.en ~ real‑time factor ≤ 0.6 on M2 (guideline; non‑blocking for UI since MVP has no UI).
* **Disk footprint:** DB + transcripts ≤ 10% of audio duration as text; keep DB under 10GB with periodic VACUUM.

---

## 13) Privacy & Security

* Entirely local; no outbound network calls.
* Paths and transcripts reside under user’s home. Permissions inherit user.
* Log redaction: none by default; logs are local only.

---

## 14) Acceptance Tests (Contract)

1. **Cold start index:** With a fixture folder containing 3 audio files totaling 10 minutes, running `vrs-index --root fixtures --once` creates `index.db`, populates `files` and `segments` tables, and exits with code 0.
2. **Search exact phrase:** Querying an exact 7‑word sentence returns the correct file as rank 1 with `phrase_coverage=1.0` and timecodes within ±1s of ground truth.
3. **Fuzzy partial:** Removing two middle words still returns at least one hit with coverage ≥ 0.6.
4. **Numeric normalization:** Searching `"slide 115"` vs `"slide one hundred fifteen"` returns identical top‑3 ordering.
5. **Rename file:** Renaming a file (same content) updates `rel_path` but keeps same `fast_hash`; re‑scan updates path without re‑transcribing.
6. **Modify file:** Re‑exporting a file (different `fast_hash`) triggers re‑transcription and updates segments.
7. **Confidence filter:** `--min-conf 0.95` removes low‑quality segments deterministically.
8. **No results:** Nonexistent phrase yields exit code 0 and empty result set.

---

## 15) Build/Packaging (for AI Codegen)

* **Language:** Rust 1.78+ (stable) for both `vrs-index` and `vorsearch` binaries.
* **Bindings:** Use `whisper-rs` or C FFI to `whisper.cpp`; bundle model download instructions but do not auto‑fetch.
* **DB:** `rusqlite` with FTS5 enabled.
* **CLI:** `clap` for argument parsing; `serde_json` for JSONL output.
* **Hash:** `xxhash-rust`.
* **Watcher:** `notify` crate with macOS `FSEvents` backend.
* **Media probe:** `ffprobe` executed via `std::process::Command`; parse JSON.
* **Makefile:** targets `build`, `run-index`, `test-fixtures`, `lint`.

**Repo Structure:**

```
/ (root)
  /crates
    /vrs-index
    /vorsearch
  /models   # empty, user places whisper models here
  /fixtures # test audio + golden transcripts
  /docs
```

---

## 16) Operational Notes

* Provide a `launchd` plist example in `/docs` for optional background indexing (not part of MVP binary).
* Provide a script `/docs/normalize_numbers.md` documenting the exact numeric rules and edge cases (e.g., years vs counts).

---

## 17) Versioning

* Semantic versioning starting at `v0.1.0` for MVP.
* DB schema version stored in `PRAGMA user_version`; migrations via SQL scripts under `/crates/vrs-index/migrations`.

---

## Technical Implementation Plan — v1.0 (Authoritative)

> This plan converts the PRD into an ordered task list your AI coding tool can follow. Each task has concrete deliverables, file paths, and exit criteria. No network calls are permitted during runtime; model files are user‑provided.

### Milestone 0 — Repository Bootstrap

**Deliverables**

* Repo root with workspace Cargo.
* `.editorconfig`, `.gitattributes`, `.gitignore` (Rust, macOS, ffprobe artifacts).
* `LICENSE` (MIT) and `README.md` stub referencing PRD.
* `Makefile` with targets: `build`, `lint`, `test`, `run-index`, `fixtures`, `migrate`.
* Workspace layout:

```
/ (root)
  Cargo.toml            # workspace
  Makefile
  /crates
    /vrs-core           # shared: db, normalize, hash, probe
    /vrs-index          # indexer daemon/foreground
    /vorsearch          # CLI search client
  /docs
  /fixtures
  /models               # empty (user places whisper models)
```

**Exit criteria**: `cargo build -p vrs-core -p vrs-index -p vorsearch` succeeds.

### Milestone 1 — Core crate scaffolding (`crates/vrs-core`)

**Modules**

* `db/` (SQLite handle, migrations, queries)
* `normalize/` (text + numbers)
* `hash/` (xxhash64 partial hashing)
* `probe/` (ffprobe JSON parser)
* `types.rs` (shared structs: FileRecord, SegmentRecord, QueryResult)
* `logging.rs` (JSONL logger helper)
  **Exit criteria**: Public API compiles; no functionality yet.

### Milestone 2 — Media Probe (`ffprobe`)

**Tasks**

* Add `ffprobe` invocation with `-v quiet -print_format json -show_format -show_streams`.
* Parse duration (ms), sample rate, channels, format container/codec.
* Reject files < 1s.
  **Exit criteria**: Unit test reads a known file in `/fixtures/audio` and returns deterministic fields.

### Milestone 3 — Database & Migrations

**Tasks**

* Embed migrations under `crates/vrs-core/migrations/` and apply at startup.
* Implement schema exactly as in PRD (FTS5 + ngrams) and PRAGMA settings (`journal_mode=WAL`, `synchronous=NORMAL`, `temp_store=MEMORY`).
* Provide functions: `upsert_file`, `insert_segments(batch)`, `update_path`, `mark_transcribed`, `search_fts`, `search_like_ngrams`, `vacuum`.
  **Deliverables**
* `migrations/0001_init.sql` with full schema and triggers to sync `segments` → `segments_fts` and populate `ngrams` (3..5) on insert.
  **Exit criteria**: Integration test creates DB in temp dir, runs migration, verifies tables/indices exist.

### Milestone 4 — Normalization (Text & Numbers)

**Tasks**

* Implement Unicode NFC, lowercase, punctuation removal (keep intra‑word apostrophe), hyphen→space, whitespace collapse.
* Implement number normalization covering 0..9999 with rules:

  * cardinal, ordinal→cardinal, hyphenated tens, chained hundreds, "oh/zero" handling, year forms (e.g., "twenty fifteen"→"2015").
* Provide `normalize_query(&str)->String` and `normalize_segment(&str)->String`.
  **Deliverables**
* `/docs/normalize_numbers.md` with exhaustive examples and edge cases.
* Unit tests with ≥100 test vectors (JSON file under `/fixtures/normalize.json`).
  **Exit criteria**: Tests pass deterministically.

### Milestone 5 — Hashing & Identity

**Tasks**

* Implement partial xxhash64 (first 256KB + last 256KB, whole file if <512KB).
* Define `FileIdentity { rel_path, size_bytes, mtime_ns, fast_hash }` and equality semantics.
  **Exit criteria**: Unit tests cover stable hash across renames and changes when bytes differ.

### Milestone 6 — Transcription (whisper.cpp via `whisper-rs` or C FFI)

**Tasks**

* Add configurable model path (env `VRS_MODEL`, default `small.en` under `/models`).
* Expose `transcribe_file(path)->Vec<SegmentRecord>` returning `{start_ms,end_ms,text_raw,text_norm,confidence}` with VAD, beam_size=5, temperature=0.0.
* Stream long files to limit memory; persist in batches.
  **Exit criteria**: Integration test on a short fixture WAV produces non‑empty segments.

### Milestone 7 — Indexer Binary (`vrs-index`)

**Flow**

1. Resolve `root` and `db` from flags/env.
2. Full recursive scan; build worklist based on identity changes.
3. For each file: probe → upsert file → decide transcribe (dirty/new) → transcribe → insert segments → mark transcribed.
4. Start FSEvents watch; on change, repeat for affected file.
5. Respect exclusions: hidden, `._*`, globs from `VRS_EXCLUDE`.
6. Logging: JSONL events `file_scanned`, `file_skipped`, `file_transcribed`, `db_write`, `error`.
   **Exit criteria**: Manual run on `/fixtures` populates DB and remains watching; `Ctrl‑C` exits cleanly.

### Milestone 8 — Search Service (Library)

**Tasks**

* Implement search pipeline:

  * Normalize query
  * Windowing (≥5 words → 4‑word overlaps)
  * FTS5 phrase queries union
  * Fallback LIKE + n‑gram intersection
  * Ranking formula from PRD; include recency based on `files.mtime_ns`.
* Return `Vec<QueryResult>` with computed fields and pretty timecodes.
  **Exit criteria**: Unit tests with fixture transcripts validate ranking determinism and tie‑breakers.

### Milestone 9 — CLI Client (`vorsearch`)

**Tasks**

* `clap` flags as specified; pretty table + JSONL output.
* Implement `--min-conf`, `--limit`, `--db`, `--root` handling.
* Exit codes: `0` success, `2` bad args, `3` DB error.
  **Exit criteria**: Acceptance tests 2, 3, 4, 8 pass against fixtures.

### Milestone 10 — Fixtures & Acceptance Tests

**Fixtures**

* `/fixtures/audio/` small corpus (≤60s each) with scripted lines covering numbers, hyphenation, ordinals.
* Golden JSON of expected results for key queries under `/fixtures/golden/`.
  **Automation**
* `make fixtures` generates synthetic speech via TTS **offline** or uses pre‑recorded WAVs included in repo (preferred to avoid tool deps).
* `make test` runs unit + integration + acceptance.
  **Exit criteria**: All acceptance tests in PRD section 14 pass locally.

### Milestone 11 — Packaging & Docs

**Deliverables**

* `/docs/INSTALL.md` (Rust toolchain, placing whisper model, ffprobe requirement).
* `/docs/USAGE.md` (examples for `vrs-index` and `vorsearch`).
* `/docs/launchd.md` with sample plist (commented) for optional background indexing.
* `/docs/TROUBLESHOOTING.md` mapping common errors to fixes.
  **Exit criteria**: Fresh clone + follow docs → build, index fixtures, search works.

### Non‑Interactive QA Checklist (for CI or local runs)

* `cargo fmt -- --check` and `cargo clippy -D warnings` pass.
* `RUSTFLAGS='-D warnings' cargo build --release` succeeds.
* DB migrations are idempotent; `PRAGMA integrity_check` returns `ok`.
* Search results stable across two consecutive runs with no file changes.

### Operational Guardrails

* Indexer must never delete audio files.
* If whisper model missing, indexer logs error and skips transcription; process continues.
* If DB is locked, retry with backoff; after N attempts, exit with non‑zero and log.

### Handoff Note for Codegen Tool

* Implement in milestone order. Do not invent flags or outputs beyond this plan. When ambiguity arises, prefer the PRD defaults and this plan’s values. Where test fixtures constrain behavior, treat them as the source of truth.
