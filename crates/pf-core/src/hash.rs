//! Fast file hashing using xxhash64
//!
//! Computes partial hash from first 256KB + last 256KB of file
//! for efficient change detection.

use anyhow::{Context, Result};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use xxhash_rust::xxh64::Xxh64;

const CHUNK_SIZE: usize = 256 * 1024; // 256KB

/// Compute fast hash of a file
///
/// For files < 512KB: hash entire file
/// For files >= 512KB: hash first 256KB + last 256KB
///
/// Returns lowercase hex string of xxhash64
pub fn compute_fast_hash(path: &Path) -> Result<String> {
    let mut file = File::open(path)
        .with_context(|| format!("Failed to open file for hashing: {}", path.display()))?;

    let metadata = file.metadata()?;
    let file_size = metadata.len() as usize;

    let mut hasher = Xxh64::new(0);

    if file_size < CHUNK_SIZE * 2 {
        // Small file: hash entire contents
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;
        hasher.update(&buffer);
    } else {
        // Large file: hash first 256KB
        let mut buffer = vec![0u8; CHUNK_SIZE];
        file.read_exact(&mut buffer)?;
        hasher.update(&buffer);

        // Hash last 256KB
        file.seek(SeekFrom::End(-(CHUNK_SIZE as i64)))?;
        file.read_exact(&mut buffer)?;
        hasher.update(&buffer);
    }

    let hash = hasher.digest();
    Ok(format!("{:016x}", hash))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_empty_file() {
        let file = NamedTempFile::new().unwrap();
        let hash = compute_fast_hash(file.path()).unwrap();
        assert_eq!(hash.len(), 16);
    }
}
