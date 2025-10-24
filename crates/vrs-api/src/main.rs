use actix_cors::Cors;
use actix_web::{get, web, App, HttpResponse, HttpServer, Responder};
use anyhow::{Context, Result};
use log::info;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use vrs_core::db::Database;
use vrs_core::search::search_transcripts;

/// Shared application state
struct AppState {
    db: Mutex<Database>,
}

/// Search query parameters
#[derive(Deserialize)]
struct SearchQuery {
    q: String,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    min_conf: f64,
}

fn default_limit() -> usize {
    50
}

/// Search result response structure
#[derive(Serialize)]
struct SearchResponse {
    query: String,
    result_count: usize,
    results: Vec<SearchResultItem>,
}

#[derive(Serialize)]
struct SearchResultItem {
    segment_id: i64,
    file_id: i64,
    file_name: String,
    rel_path: String,
    start_ms: i64,
    end_ms: i64,
    start_offset_ms: Option<i64>,
    absolute_ms: Option<i64>,
    absolute_seconds: Option<f64>,
    text_snippet: String,
    confidence: f64,
    score: f64,
}

/// File transcript response structure
#[derive(Serialize)]
struct FileTranscriptResponse {
    file_id: i64,
    file_name: String,
    rel_path: String,
    duration_ms: i64,
    start_offset_ms: Option<i64>,
    segment_count: usize,
    segments: Vec<SegmentItem>,
}

#[derive(Serialize)]
struct SegmentItem {
    id: i64,
    start_ms: i64,
    end_ms: i64,
    start_timecode: String,
    absolute_seconds: f64,
    text: String,
}

/// Health check response structure
#[derive(Serialize)]
struct HealthResponse {
    status: String,
    database: String,
    file_count: i64,
    segment_count: i64,
}

/// Health check endpoint
#[get("/api/health")]
async fn health_check(data: web::Data<AppState>) -> impl Responder {
    let db = data.db.lock().unwrap();

    // Get file count
    let file_count: i64 = match db
        .conn()
        .query_row("SELECT COUNT(*) FROM files", [], |row| row.get(0))
    {
        Ok(count) => count,
        Err(_) => 0,
    };

    // Get segment count
    let segment_count: i64 = match db
        .conn()
        .query_row("SELECT COUNT(*) FROM segments", [], |row| row.get(0))
    {
        Ok(count) => count,
        Err(_) => 0,
    };

    let response = HealthResponse {
        status: "ok".to_string(),
        database: "connected".to_string(),
        file_count,
        segment_count,
    };

    HttpResponse::Ok().json(response)
}

/// Search transcripts endpoint
#[get("/api/search")]
async fn search(query: web::Query<SearchQuery>, data: web::Data<AppState>) -> impl Responder {
    let db = data.db.lock().unwrap();

    // Search using vrs_core
    let results = match search_transcripts(&db, &query.q, query.limit, query.min_conf) {
        Ok(results) => results,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Search failed: {}", e)
            }))
        }
    };

    // Get segment IDs and file metadata
    let search_results: Vec<SearchResultItem> = results
        .iter()
        .filter_map(|r| {
            // Query for segment ID and file ID
            use rusqlite::params;
            let query_result = db.conn().query_row(
                "SELECT s.id, s.file_id, f.rel_path
                 FROM segments s
                 JOIN files f ON s.file_id = f.id
                 WHERE s.start_ms = ?1 AND s.end_ms = ?2 AND f.rel_path = ?3",
                params![r.start_ms, r.end_ms, r.rel_path],
                |row| {
                    let segment_id: i64 = row.get(0)?;
                    let file_id: i64 = row.get(1)?;
                    let rel_path: String = row.get(2)?;
                    Ok((segment_id, file_id, rel_path))
                },
            );

            match query_result {
                Ok((segment_id, file_id, rel_path)) => {
                    // Extract file name from rel_path
                    let file_name = rel_path
                        .split('/')
                        .last()
                        .unwrap_or(&rel_path)
                        .to_string();

                    let absolute_seconds = r.absolute_ms.map(|ms| ms as f64 / 1000.0);

                    Some(SearchResultItem {
                        segment_id,
                        file_id,
                        file_name,
                        rel_path: rel_path.clone(),
                        start_ms: r.start_ms,
                        end_ms: r.end_ms,
                        start_offset_ms: r.start_offset_ms,
                        absolute_ms: r.absolute_ms,
                        absolute_seconds,
                        text_snippet: r.text_snippet.clone(),
                        confidence: r.confidence,
                        score: r.score,
                    })
                }
                Err(_) => None,
            }
        })
        .collect();

    let response = SearchResponse {
        query: query.q.clone(),
        result_count: search_results.len(),
        results: search_results,
    };

    HttpResponse::Ok().json(response)
}

/// Get all segments for a file
#[get("/api/files/{file_id}/segments")]
async fn get_file_segments(
    path: web::Path<i64>,
    data: web::Data<AppState>,
) -> impl Responder {
    let file_id = path.into_inner();
    let db = data.db.lock().unwrap();

    // Get file metadata
    let file_metadata = match db.conn().query_row(
        "SELECT rel_path, duration_ms, start_offset_ms FROM files WHERE id = ?1",
        [file_id],
        |row| {
            let rel_path: String = row.get(0)?;
            let duration_ms: i64 = row.get(1)?;
            let start_offset_ms: Option<i64> = row.get(2)?;
            Ok((rel_path, duration_ms, start_offset_ms))
        },
    ) {
        Ok(metadata) => metadata,
        Err(_) => {
            return HttpResponse::NotFound().json(serde_json::json!({
                "error": "File not found"
            }))
        }
    };

    let (rel_path, duration_ms, start_offset_ms) = file_metadata;

    // Extract file name
    let file_name = rel_path
        .split('/')
        .last()
        .unwrap_or(&rel_path)
        .to_string();

    // Get all segments for this file
    let mut stmt = match db.conn().prepare(
        "SELECT id, start_ms, end_ms, text_raw
         FROM segments
         WHERE file_id = ?1
         ORDER BY start_ms",
    ) {
        Ok(stmt) => stmt,
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Database error: {}", e)
            }))
        }
    };

    let segments: Vec<SegmentItem> = match stmt
        .query_map([file_id], |row| {
            let id: i64 = row.get(0)?;
            let start_ms: i64 = row.get(1)?;
            let end_ms: i64 = row.get(2)?;
            let text: String = row.get(3)?;

            // Calculate absolute_seconds
            let absolute_ms = start_ms + start_offset_ms.unwrap_or(0);
            let absolute_seconds = absolute_ms as f64 / 1000.0;

            // Format start_timecode
            let start_timecode = format_timecode(start_ms);

            Ok(SegmentItem {
                id,
                start_ms,
                end_ms,
                start_timecode,
                absolute_seconds,
                text,
            })
        }) {
        Ok(rows) => rows.filter_map(|r| r.ok()).collect(),
        Err(e) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "error": format!("Failed to query segments: {}", e)
            }))
        }
    };

    let segment_count = segments.len();

    let response = FileTranscriptResponse {
        file_id,
        file_name,
        rel_path,
        duration_ms,
        start_offset_ms,
        segment_count,
        segments,
    };

    HttpResponse::Ok().json(response)
}

/// Format milliseconds as HH:MM:SS.mmm
fn format_timecode(ms: i64) -> String {
    let total_seconds = ms / 1000;
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    let millis = ms % 1000;
    format!("{:02}:{:02}:{:02}.{:03}", hours, minutes, seconds, millis)
}

/// Get database path
fn get_db_path() -> Result<PathBuf> {
    let home = dirs::home_dir().context("Failed to get home directory")?;
    Ok(home
        .join("Library")
        .join("Application Support")
        .join("VORendersSearch")
        .join("index.db"))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logger
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();

    // Get database path
    let db_path = get_db_path().expect("Failed to determine database path");
    info!("Opening database at: {:?}", db_path);

    // Open database
    let db = Database::new(&db_path).expect("Failed to open database");
    info!("Database opened successfully");

    // Create shared state
    let app_state = web::Data::new(AppState { db: Mutex::new(db) });

    let bind_addr = "127.0.0.1:8080";
    info!("Starting vrs-api server at http://{}", bind_addr);

    // Start HTTP server
    HttpServer::new(move || {
        // Configure CORS to allow all origins (for development)
        let cors = Cors::permissive();

        App::new()
            .wrap(cors)
            .app_data(app_state.clone())
            .service(health_check)
            .service(search)
            .service(get_file_segments)
    })
    .bind(bind_addr)?
    .run()
    .await
}
