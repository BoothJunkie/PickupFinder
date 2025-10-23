//! Search service for transcript queries

mod query;
mod ranker;

pub use query::{normalize_query, window_query};
pub use ranker::rank_results;

use crate::db::Database;
use crate::types::QueryResult;
use anyhow::{Context, Result};

/// Search transcripts with ranking
///
/// Returns a ranked list of results matching the query.
pub fn search_transcripts(
    db: &Database,
    query: &str,
    limit: usize,
    min_confidence: f64,
) -> Result<Vec<QueryResult>> {
    // Normalize query
    let normalized_query = normalize_query(query);

    // Execute FTS5 search
    let mut stmt = db.conn().prepare(
        "SELECT
            s.id,
            s.file_id,
            s.start_ms,
            s.end_ms,
            s.text_norm,
            s.confidence,
            f.rel_path,
            f.abs_path,
            bm25(segments_fts) as score
         FROM segments_fts
         JOIN segments s ON segments_fts.rowid = s.id
         JOIN files f ON s.file_id = f.id
         WHERE segments_fts MATCH ?1 AND s.confidence >= ?2
         ORDER BY score
         LIMIT ?3",
    )?;

    let results = stmt
        .query_map([&normalized_query, &min_confidence.to_string(), &limit.to_string()], |row| {
            let start_ms: i64 = row.get(2)?;
            let end_ms: i64 = row.get(3)?;
            let text_snippet: String = row.get(4)?;
            let confidence: f64 = row.get(5)?;
            let rel_path: String = row.get(6)?;
            let file_path: String = row.get(7)?;
            let score: f64 = row.get(8)?;

            Ok(QueryResult {
                rank: 0, // Will be set by ranker
                score,
                file_path,
                rel_path,
                start_ms,
                end_ms,
                start_timecode: QueryResult::format_timecode(start_ms),
                end_timecode: QueryResult::format_timecode(end_ms),
                text_snippet,
                confidence,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    // Get file mtimes for recency scoring
    let mut mtime_stmt = db.conn().prepare("SELECT rel_path, mtime_ns FROM files")?;
    let mtimes: Vec<(String, i64)> = mtime_stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<Result<Vec<_>, _>>()?;

    // Rank results
    let mut ranked_results = results;
    rank_results(&mut ranked_results, &mtimes);

    Ok(ranked_results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_query_integration() {
        let normalized = normalize_query("Hello, World!");
        assert_eq!(normalized, "hello world");
    }
}
