use std::path::Path;
use vrs_core::transcribe::{MockTranscriber, Transcriber};

#[test]
fn test_mock_transcriber_generates_segments() {
    let transcriber = MockTranscriber::new();
    let path = Path::new("/test/file.wav");

    // Mock transcriber should generate deterministic segments
    let segments = transcriber.transcribe(path, 60000).unwrap(); // 60 second file

    assert!(!segments.is_empty());
    assert!(segments[0].start_ms == 0);
    assert!(segments[0].end_ms > 0);
    assert!(!segments[0].text_raw.is_empty());
    assert!(segments[0].confidence > 0.0 && segments[0].confidence <= 1.0);
}

#[test]
fn test_mock_transcriber_scales_with_duration() {
    let transcriber = MockTranscriber::new();

    let segments_short = transcriber.transcribe(Path::new("/short.wav"), 10000).unwrap();
    let segments_long = transcriber.transcribe(Path::new("/long.wav"), 120000).unwrap();

    // Longer files should have more segments
    assert!(segments_long.len() > segments_short.len());
}
