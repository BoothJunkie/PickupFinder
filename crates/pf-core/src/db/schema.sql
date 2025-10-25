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
    model TEXT NOT NULL,
    -- Stores where this audio file begins in the original project timeline (in milliseconds)
    -- NULL = no offset metadata available, 0 = file starts at project beginning
    start_offset_ms INTEGER
);

CREATE INDEX IF NOT EXISTS idx_files_mtime ON files(mtime_ns);
CREATE INDEX IF NOT EXISTS idx_files_hash ON files(fast_hash);
CREATE INDEX IF NOT EXISTS idx_files_start_offset ON files(start_offset_ms);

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
