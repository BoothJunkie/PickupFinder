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
    pub start_offset_ms: Option<i64>,
    pub start_offset_timecode: String,
    pub absolute_ms: Option<i64>,
    pub absolute_timecode: String,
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

    /// Create a new QueryResult with calculated timecodes
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        rank: usize,
        score: f64,
        file_path: String,
        rel_path: String,
        start_ms: i64,
        end_ms: i64,
        text_snippet: String,
        confidence: f64,
        start_offset_ms: Option<i64>,
    ) -> Self {
        let start_timecode = Self::format_timecode(start_ms);
        let end_timecode = Self::format_timecode(end_ms);

        let (start_offset_timecode, absolute_ms, absolute_timecode) =
            if let Some(offset) = start_offset_ms {
                let abs = start_ms + offset;
                (
                    Self::format_timecode(offset),
                    Some(abs),
                    Self::format_timecode(abs),
                )
            } else {
                ("N/A".to_string(), None, "N/A".to_string())
            };

        QueryResult {
            rank,
            score,
            file_path,
            rel_path,
            start_ms,
            end_ms,
            start_timecode,
            end_timecode,
            text_snippet,
            confidence,
            start_offset_ms,
            start_offset_timecode,
            absolute_ms,
            absolute_timecode,
        }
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

    #[test]
    fn test_query_result_with_start_offset() {
        // Test with start_offset_ms = Some(10000) (10 seconds)
        let result = QueryResult::new(
            1,
            3.421,
            "/test.wav".to_string(),
            "test.wav".to_string(),
            135000, // 2:15 file start
            140000,
            "test snippet".to_string(),
            0.95,
            Some(10000), // 10 second offset
        );

        assert_eq!(result.rank, 1);
        assert_eq!(result.score, 3.421);
        assert_eq!(result.start_ms, 135000);
        assert_eq!(result.start_timecode, "00:02:15.000");
        assert_eq!(result.start_offset_ms, Some(10000));
        assert_eq!(result.start_offset_timecode, "00:00:10.000");
        assert_eq!(result.absolute_ms, Some(145000)); // 135000 + 10000
        assert_eq!(result.absolute_timecode, "00:02:25.000"); // 2:15 + 0:10 = 2:25
    }

    #[test]
    fn test_query_result_without_start_offset() {
        // Test with start_offset_ms = None (no offset metadata)
        let result = QueryResult::new(
            2,
            2.834,
            "/old-file.wav".to_string(),
            "old-file.wav".to_string(),
            12000, // 12 seconds file start
            17000,
            "test snippet".to_string(),
            0.90,
            None, // no offset
        );

        assert_eq!(result.rank, 2);
        assert_eq!(result.score, 2.834);
        assert_eq!(result.start_ms, 12000);
        assert_eq!(result.start_timecode, "00:00:12.000");
        assert_eq!(result.start_offset_ms, None);
        assert_eq!(result.start_offset_timecode, "N/A");
        assert_eq!(result.absolute_ms, None);
        assert_eq!(result.absolute_timecode, "N/A");
    }

    #[test]
    fn test_query_result_absolute_calculation() {
        // Test absolute calculation with various values
        let result = QueryResult::new(
            1,
            1.0,
            "/test.wav".to_string(),
            "test.wav".to_string(),
            60000,  // 1 minute
            65000,
            "test".to_string(),
            1.0,
            Some(120000), // 2 minutes offset
        );

        assert_eq!(result.absolute_ms, Some(180000)); // 60000 + 120000 = 180000 (3 minutes)
        assert_eq!(result.absolute_timecode, "00:03:00.000");
    }
}
