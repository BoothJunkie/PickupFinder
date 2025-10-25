use pf_core::probe::probe_media;

#[test]
    #[ignore]  // Requires local audio files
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
    #[ignore]  // Requires local audio files
fn test_probe_nonexistent_file() {
    let result = probe_media(std::path::Path::new("/nonexistent.wav"));
    assert!(result.is_err());
}

#[test]
    #[ignore]  // Requires local audio files
fn test_extract_start_offset_wav() {
    // Test WAV file with BWF time_reference metadata
    let path = std::path::Path::new("/Users/delgaudm/Dropbox/dev/VORendersSearch/OffsetTestRenders/Start Offest Test.wav");

    if !path.exists() {
        panic!("Test file not found: {}", path.display());
    }

    let info = probe_media(path).unwrap();

    // Verify basic properties
    assert!(info.duration_ms > 0);
    assert_eq!(info.sample_rate, Some(48000));
    assert_eq!(info.channels, Some(1));

    // Verify start offset extraction
    // time_reference = 480000 samples @ 48000 Hz = (480000 * 1000) / 48000 = 10000ms
    assert_eq!(info.start_offset_ms, Some(10000),
        "Expected start_offset_ms to be 10000ms (10 seconds)");
}

#[test]
    #[ignore]  // Requires local audio files
fn test_extract_start_offset_mp3() {
    // Test MP3 file with ID3 TIME_REFERENCE metadata
    let path = std::path::Path::new("/Users/delgaudm/Dropbox/dev/VORendersSearch/OffsetTestRenders/Start Offest Test.mp3");

    if !path.exists() {
        panic!("Test file not found: {}", path.display());
    }

    let info = probe_media(path).unwrap();

    // Verify basic properties
    assert!(info.duration_ms > 0);
    assert_eq!(info.sample_rate, Some(48000));
    assert_eq!(info.channels, Some(1));

    // Verify start offset extraction
    // TIME_REFERENCE = 480000 samples @ 48000 Hz = (480000 * 1000) / 48000 = 10000ms
    assert_eq!(info.start_offset_ms, Some(10000),
        "Expected start_offset_ms to be 10000ms (10 seconds)");
}

#[test]
    #[ignore]  // Requires local audio files
fn test_no_start_offset_metadata() {
    // Test file without time_reference metadata
    let path = std::path::Path::new("/Users/delgaudm/Dropbox/VO Renders/Matcher - Consumer Version.mp3");

    if !path.exists() {
        // Skip test if file doesn't exist
        eprintln!("Skipping test: file not found at {}", path.display());
        return;
    }

    let info = probe_media(path).unwrap();

    // Verify start_offset_ms is None for files without the metadata
    assert_eq!(info.start_offset_ms, None,
        "Expected start_offset_ms to be None for files without time_reference metadata");
}
