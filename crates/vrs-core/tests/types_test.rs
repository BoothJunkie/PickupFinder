use vrs_core::types::FileRecord;

#[test]
fn test_file_record_creation() {
    let record = FileRecord {
        id: Some(1),
        rel_path: "test/file.wav".to_string(),
        abs_path: "/abs/test/file.wav".to_string(),
        mtime_ns: 1234567890,
        size_bytes: 1024,
        duration_ms: 5000,
        samplerate: Some(48000),
        channels: Some(2),
        format: "wav".to_string(),
        fast_hash: "abc123".to_string(),
        ingested_at: 9876543210,
        transcribed_at: None,
        model: "small.en".to_string(),
        start_offset_ms: None,
    };

    assert_eq!(record.rel_path, "test/file.wav");
    assert_eq!(record.duration_ms, 5000);
    assert!(record.transcribed_at.is_none());
}

#[test]
fn test_file_record_with_start_offset() {
    let record = FileRecord {
        id: Some(1),
        rel_path: "test/file.wav".to_string(),
        abs_path: "/abs/test/file.wav".to_string(),
        mtime_ns: 1234567890,
        size_bytes: 1024,
        duration_ms: 5000,
        samplerate: Some(48000),
        channels: Some(2),
        format: "wav".to_string(),
        fast_hash: "abc123".to_string(),
        ingested_at: 9876543210,
        transcribed_at: None,
        model: "small.en".to_string(),
        start_offset_ms: Some(10000),
    };

    assert_eq!(record.start_offset_ms, Some(10000));
}

#[test]
fn test_file_record_without_start_offset() {
    let record = FileRecord {
        id: Some(1),
        rel_path: "test/file.wav".to_string(),
        abs_path: "/abs/test/file.wav".to_string(),
        mtime_ns: 1234567890,
        size_bytes: 1024,
        duration_ms: 5000,
        samplerate: Some(48000),
        channels: Some(2),
        format: "wav".to_string(),
        fast_hash: "abc123".to_string(),
        ingested_at: 9876543210,
        transcribed_at: None,
        model: "small.en".to_string(),
        start_offset_ms: None,
    };

    assert!(record.start_offset_ms.is_none());
}
