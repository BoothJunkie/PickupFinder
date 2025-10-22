use std::fs;
use std::io::Write;
use tempfile::NamedTempFile;
use vrs_core::hash::compute_fast_hash;

#[test]
fn test_small_file_hash() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(b"Hello, World!").unwrap();
    file.flush().unwrap();

    let hash = compute_fast_hash(file.path()).unwrap();
    assert_eq!(hash.len(), 16); // xxhash64 as hex = 16 chars
}

#[test]
fn test_large_file_hash() {
    let mut file = NamedTempFile::new().unwrap();
    // Create 1MB file
    let data = vec![0u8; 1024 * 1024];
    file.write_all(&data).unwrap();
    file.flush().unwrap();

    let hash1 = compute_fast_hash(file.path()).unwrap();

    // Modify middle (should not affect hash - only reads ends)
    let mut content = fs::read(file.path()).unwrap();
    content[512 * 1024] = 0xFF;
    fs::write(file.path(), &content).unwrap();

    let hash2 = compute_fast_hash(file.path()).unwrap();
    assert_eq!(hash1, hash2, "Hash should only depend on first/last 256KB");
}

#[test]
fn test_hash_deterministic() {
    let mut file = NamedTempFile::new().unwrap();
    file.write_all(b"test content").unwrap();
    file.flush().unwrap();

    let hash1 = compute_fast_hash(file.path()).unwrap();
    let hash2 = compute_fast_hash(file.path()).unwrap();

    assert_eq!(hash1, hash2, "Hash should be deterministic");
}
