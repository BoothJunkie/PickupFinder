use vrs_core::probe::{probe_media, MediaInfo};

#[test]
#[ignore] // Requires ffprobe and test fixture
fn test_probe_wav_file() {
    // This test requires a real audio file
    // Will be enabled when we have fixtures
    let path = std::path::Path::new("/Users/delgaudm/Dropbox/VO Renders/Matcher - Consumer Version.mp3");
    if !path.exists() {
        return; // Skip if file doesn't exist
    }

    let info = probe_media(path).unwrap();
    assert!(info.duration_ms > 0);
    assert!(info.sample_rate.is_some());
    assert!(info.channels.is_some());
}

#[test]
fn test_probe_nonexistent_file() {
    let result = probe_media(std::path::Path::new("/nonexistent.wav"));
    assert!(result.is_err());
}
