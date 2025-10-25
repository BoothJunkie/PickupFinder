//! Mock transcriber for testing pipeline
//!
//! Generates deterministic fake transcripts based on file duration.

use crate::normalize::normalize_text;
use crate::transcribe::Transcriber;
use crate::types::SegmentRecord;
use anyhow::Result;
use std::path::Path;

/// Mock transcriber that generates fake segments
pub struct MockTranscriber {
    segment_duration_ms: i64,
}

impl MockTranscriber {
    /// Create a new mock transcriber
    ///
    /// Generates segments of ~5 seconds each
    pub fn new() -> Self {
        Self {
            segment_duration_ms: 5000,
        }
    }

    /// Generate mock text for a segment
    fn generate_mock_text(segment_index: usize) -> String {
        let phrases = [
            "This is a test voiceover recording for segment",
            "The quick brown fox jumps over the lazy dog in segment",
            "We are testing the transcription system with segment",
            "Audio quality is excellent in this recording number",
            "Professional narration sample for segment number",
        ];

        format!(
            "{} {}",
            phrases[segment_index % phrases.len()],
            segment_index + 1
        )
    }
}

impl Default for MockTranscriber {
    fn default() -> Self {
        Self::new()
    }
}

impl Transcriber for MockTranscriber {
    fn transcribe(&self, _path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>> {
        let num_segments = ((duration_ms as f64) / (self.segment_duration_ms as f64)).ceil() as usize;
        let mut segments = Vec::new();

        for i in 0..num_segments {
            let start_ms = i as i64 * self.segment_duration_ms;
            let end_ms = ((i + 1) as i64 * self.segment_duration_ms).min(duration_ms);

            let text_raw = Self::generate_mock_text(i);
            let text_norm = normalize_text(&text_raw);

            // Mock confidence between 0.85 and 0.98
            let confidence = 0.85 + (i % 13) as f64 * 0.01;

            segments.push(SegmentRecord {
                id: None,
                file_id: 0, // Will be set when inserted to DB
                start_ms,
                end_ms,
                text_raw,
                text_norm,
                confidence,
            });
        }

        Ok(segments)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_transcriber_basic() {
        let transcriber = MockTranscriber::new();
        let segments = transcriber.transcribe(Path::new("/test.wav"), 30000).unwrap();

        assert_eq!(segments.len(), 6); // 30s / 5s = 6 segments
        assert_eq!(segments[0].start_ms, 0);
        assert_eq!(segments[0].end_ms, 5000);
    }
}
