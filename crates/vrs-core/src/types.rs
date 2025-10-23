//! Core data types for VORendersSearch

use serde::{Deserialize, Serialize};

/// Represents a media file in the database
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: Option<i64>,
    pub rel_path: String,
    pub abs_path: String,
    pub mtime_ns: i64,
    pub size_bytes: i64,
    pub duration_ms: i64,
    pub samplerate: Option<i32>,
    pub channels: Option<i32>,
    pub format: String,
    pub fast_hash: String,
    pub ingested_at: i64,
    pub transcribed_at: Option<i64>,
    pub model: String,
    pub start_offset_ms: Option<i64>,
}

/// Represents a transcribed segment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SegmentRecord {
    pub id: Option<i64>,
    pub file_id: i64,
    pub start_ms: i64,
    pub end_ms: i64,
    pub text_raw: String,
    pub text_norm: String,
    pub confidence: f64,
}

/// Query search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryResult {
    pub rank: usize,
    pub score: f64,
    pub file_path: String,
    pub rel_path: String,
    pub start_ms: i64,
    pub end_ms: i64,
    pub start_timecode: String,
    pub end_timecode: String,
    pub text_snippet: String,
    pub confidence: f64,
}

impl QueryResult {
    /// Format milliseconds as HH:MM:SS.mmm timecode
    pub fn format_timecode(ms: i64) -> String {
        let total_seconds = ms / 1000;
        let hours = total_seconds / 3600;
        let minutes = (total_seconds % 3600) / 60;
        let seconds = total_seconds % 60;
        let millis = ms % 1000;
        format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_timecode() {
        assert_eq!(QueryResult::format_timecode(0), "00:00:00.000");
        assert_eq!(QueryResult::format_timecode(1000), "00:00:01.000");
        assert_eq!(QueryResult::format_timecode(61000), "00:01:01.000");
        assert_eq!(QueryResult::format_timecode(3661500), "01:01:01.500");
        assert_eq!(QueryResult::format_timecode(759000), "00:12:39.000");
    }
}
