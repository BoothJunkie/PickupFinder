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

#[test]
fn test_file_with_start_offset() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Insert file with start_offset_ms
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
            Some(10000i64),
        ),
    ).unwrap();

    // Retrieve and verify
    let start_offset: Option<i64> = db.conn()
        .query_row("SELECT start_offset_ms FROM files WHERE rel_path = ?1", ["test.wav"], |row| row.get(0))
        .unwrap();

    assert_eq!(start_offset, Some(10000));
}

#[test]
fn test_file_without_start_offset() {
    let temp_db = NamedTempFile::new().unwrap();
    let db = Database::new(temp_db.path()).unwrap();

    // Insert file without start_offset_ms (NULL)
    db.conn().execute(
        "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                           format, fast_hash, ingested_at, model, start_offset_ms)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        (
            "test2.wav",
            "/test2.wav",
            123456789,
            1024,
            5000,
            "wav",
            "xyz789",
            9876543210i64,
            "medium.en",
            None::<i64>,
        ),
    ).unwrap();

    // Retrieve and verify NULL handling
    let start_offset: Option<i64> = db.conn()
        .query_row("SELECT start_offset_ms FROM files WHERE rel_path = ?1", ["test2.wav"], |row| row.get(0))
        .unwrap();

    assert_eq!(start_offset, None);
}
