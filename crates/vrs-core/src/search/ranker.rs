//! Search result ranking

use crate::types::QueryResult;
use std::time::{SystemTime, UNIX_EPOCH};

const RECENCY_WINDOW_DAYS: i64 = 180;

/// Rank search results using the scoring formula from the PRD
///
/// score = 1.0 * bm25
///       + 0.2 * conf_norm
///       + 0.1 * recency_norm
///       + 0.2 * phrase_coverage
pub fn rank_results(results: &mut [QueryResult], file_mtimes: &[(String, i64)]) {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;

    // Create a map of rel_path -> mtime
    let mtime_map: std::collections::HashMap<_, _> = file_mtimes.iter()
        .map(|(path, mtime)| (path.clone(), *mtime))
        .collect();

    for result in results.iter_mut() {
        // Get file mtime (convert nanoseconds to seconds)
        let mtime_secs = mtime_map.get(&result.rel_path)
            .map(|ns| ns / 1_000_000_000)
            .unwrap_or(0);

        // Calculate recency score
        let days_since = (now - mtime_secs) / 86400;
        let recency_norm = if days_since <= RECENCY_WINDOW_DAYS {
            1.0 - (days_since as f64 / RECENCY_WINDOW_DAYS as f64)
        } else {
            0.0
        };

        // Confidence is already 0-1
        let conf_norm = result.confidence.clamp(0.0, 1.0);

        // Phrase coverage (for now, assume 1.0 - will be computed in search)
        let phrase_coverage = 1.0;

        // BM25 score comes from FTS5 (negative value, more negative = better)
        // Convert to positive: multiply by -1
        let bm25 = -result.score;

        // Calculate final score
        result.score = 1.0 * bm25
            + 0.2 * conf_norm
            + 0.1 * recency_norm
            + 0.2 * phrase_coverage;
    }

    // Sort by score descending
    results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());

    // Update ranks
    for (i, result) in results.iter_mut().enumerate() {
        result.rank = i + 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ranking() {
        let mut results = vec![
            QueryResult {
                rank: 0,
                score: -1.5, // BM25 scores are negative
                file_path: "/test1.wav".to_string(),
                rel_path: "test1.wav".to_string(),
                start_ms: 0,
                end_ms: 1000,
                start_timecode: "00:00:00.000".to_string(),
                end_timecode: "00:00:01.000".to_string(),
                text_snippet: "test".to_string(),
                confidence: 0.95,
            },
            QueryResult {
                rank: 0,
                score: -2.0, // Better BM25
                file_path: "/test2.wav".to_string(),
                rel_path: "test2.wav".to_string(),
                start_ms: 0,
                end_ms: 1000,
                start_timecode: "00:00:00.000".to_string(),
                end_timecode: "00:00:01.000".to_string(),
                text_snippet: "test".to_string(),
                confidence: 0.85,
            },
        ];

        let mtimes = vec![
            ("test1.wav".to_string(), 1700000000_000_000_000), // Recent
            ("test2.wav".to_string(), 1600000000_000_000_000), // Older
        ];

        rank_results(&mut results, &mtimes);

        // After ranking, test2 should be rank 1 (better BM25)
        assert_eq!(results[0].rank, 1);
        assert_eq!(results[1].rank, 2);
        assert!(results[0].score > results[1].score);
    }
}
