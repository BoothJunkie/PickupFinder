//! File system scanner

use anyhow::Result;
use std::path::{Path, PathBuf};

const SUPPORTED_EXTENSIONS: &[&str] = &["wav", "aiff", "aif", "mp3", "flac", "m4a"];

/// Recursively scan directory for audio files
pub fn scan_directory(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    scan_recursive(root, root, &mut files)?;
    Ok(files)
}

fn scan_recursive(root: &Path, current: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    if !current.is_dir() {
        return Ok(());
    }

    for entry in std::fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();

        // Skip hidden files and directories
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') || name.starts_with("._") {
                continue;
            }
        }

        if path.is_dir() {
            scan_recursive(root, &path, files)?;
        } else if is_supported_audio(&path) {
            files.push(path);
        }
    }

    Ok(())
}

fn is_supported_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| SUPPORTED_EXTENSIONS.contains(&ext.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_supported_audio() {
        assert!(is_supported_audio(Path::new("test.wav")));
        assert!(is_supported_audio(Path::new("test.WAV")));
        assert!(is_supported_audio(Path::new("test.mp3")));
        assert!(!is_supported_audio(Path::new("test.txt")));
    }
}
