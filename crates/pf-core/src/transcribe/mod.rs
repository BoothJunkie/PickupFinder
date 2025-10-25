//! Transcription backends for audio files

pub mod mock;
pub mod whisper;

pub use mock::MockTranscriber;
pub use whisper::WhisperTranscriber;

use crate::types::SegmentRecord;
use anyhow::Result;
use std::path::Path;

/// Transcriber trait for different backends
pub trait Transcriber {
    /// Transcribe an audio file
    ///
    /// Returns a vector of segments with timestamps, text, and confidence.
    fn transcribe(&self, path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>>;
}
