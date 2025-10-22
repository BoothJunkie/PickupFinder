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
