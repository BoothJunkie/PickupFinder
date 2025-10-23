use tempfile::NamedTempFile;
use vrs_core::db::Database;
use vrs_core::search::search_transcripts;

#[test]
fn test_basic_search() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Insert test file
    db.conn().execute(
        "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                           format, fast_hash, ingested_at, model, start_offset_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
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
            None::<i64>,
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
                           format, fast_hash, ingested_at, model, start_offset_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        ("slide.wav", "/slide.wav", 123, 1024, 5000, "wav", "xyz", 123, "medium.en", None::<i64>),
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
