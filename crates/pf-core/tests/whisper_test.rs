use std::path::Path;
use pf_core::transcribe::{Transcriber, WhisperTranscriber};

#[test]
    #[ignore]  // Requires local audio files
#[ignore] // Requires model file and audio fixture
fn test_whisper_transcriber_real_file() {
    let model_path = Path::new("/Users/delgaudm/Dropbox/dev/VORendersSearch/models/ggml-medium.en.bin");
    if !model_path.exists() {
        eprintln!("Skipping: model not found at {:?}", model_path);
        return;
    }

    let audio_path = Path::new("/Users/delgaudm/Dropbox/dev/VORendersSearch/VO Renders/PICKUP - KOBE PRIME - He kept listening.wav");
    if !audio_path.exists() {
        eprintln!("Skipping: test audio not found");
        return;
    }

    let transcriber = WhisperTranscriber::new(model_path).unwrap();

    // Get duration from probe
    let media_info = vrs_core::probe::probe_media(audio_path).unwrap();

    let segments = transcriber.transcribe(audio_path, media_info.duration_ms).unwrap();

    assert!(!segments.is_empty(), "Should generate at least one segment");

    for segment in &segments {
        assert!(!segment.text_raw.is_empty(), "Segment text should not be empty");
        assert!(segment.confidence >= 0.0 && segment.confidence <= 1.0);
        assert!(segment.start_ms >= 0);
        assert!(segment.end_ms > segment.start_ms);
    }

    println!("Transcribed {} segments", segments.len());
    for (i, seg) in segments.iter().take(3).enumerate() {
        println!("Segment {}: {}", i, seg.text_raw);
    }
}
