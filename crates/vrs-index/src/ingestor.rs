//! File ingestion and transcription

use anyhow::{Context, Result};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use vrs_core::{
    db::Database,
    hash::compute_fast_hash,
    probe::probe_media,
    transcribe::{Transcriber, WhisperTranscriber},
    types::{FileRecord, SegmentRecord},
};

pub struct Ingestor {
    root: std::path::PathBuf,
    transcriber: Box<dyn Transcriber + Send>,
    model_name: String,
}

impl Ingestor {
    pub fn new(root: std::path::PathBuf, model_path: &Path) -> Result<Self> {
        // Load whisper model
        let transcriber = WhisperTranscriber::new(model_path)
            .context("Failed to initialize WhisperTranscriber")?;

        let model_name = model_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        Ok(Self {
            root,
            transcriber: Box::new(transcriber),
            model_name,
        })
    }

    /// Ingest a single file
    pub fn ingest_file(&self, db: &Database, path: &Path) -> Result<()> {
        println!("Ingesting: {}", path.display());

        // Probe media
        let media_info = probe_media(path)
            .with_context(|| format!("Failed to probe {}", path.display()))?;

        // Compute identity
        let metadata = std::fs::metadata(path)?;
        let mtime_ns = metadata
            .modified()?
            .duration_since(UNIX_EPOCH)?
            .as_nanos() as i64;
        let size_bytes = metadata.len() as i64;
        let fast_hash = compute_fast_hash(path)?;

        let rel_path = path
            .strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .to_string();

        let abs_path = path.to_string_lossy().to_string();

        // Check if file already transcribed
        let existing = self.find_existing(db, &rel_path, &fast_hash)?;

        if existing.is_some() {
            println!("  Already transcribed, skipping");
            return Ok(());
        }

        // Create file record
        let file_record = FileRecord {
            id: None,
            rel_path: rel_path.clone(),
            abs_path,
            mtime_ns,
            size_bytes,
            duration_ms: media_info.duration_ms,
            samplerate: media_info.sample_rate,
            channels: media_info.channels,
            format: media_info.format,
            fast_hash,
            ingested_at: SystemTime::now()
                .duration_since(UNIX_EPOCH)?
                .as_secs() as i64,
            transcribed_at: None,
            model: self.model_name.clone(),
            start_offset_ms: None, // Will be populated when metadata extraction is added
        };

        // Insert file record
        let file_id = self.insert_file(db, &file_record)?;

        // Transcribe with retry logic
        println!("  Transcribing...");
        let segments = self.transcribe_with_retry(path, media_info.duration_ms)?;

        println!("  Got {} segments", segments.len());

        // Insert segments
        self.insert_segments(db, file_id, &segments)?;

        // Update file as transcribed
        self.mark_transcribed(db, file_id)?;

        println!("  Done");

        Ok(())
    }

    /// Transcribe with exponential backoff retry
    fn transcribe_with_retry(&self, path: &Path, duration_ms: i64) -> Result<Vec<SegmentRecord>> {
        let max_retries = 3;
        let mut retry_delay_ms = 1000; // Start with 1 second

        for attempt in 1..=max_retries {
            match self.transcriber.transcribe(path, duration_ms) {
                Ok(segments) => return Ok(segments),
                Err(e) => {
                    if attempt < max_retries {
                        eprintln!("  Transcription attempt {} failed: {}", attempt, e);
                        eprintln!("  Retrying in {}ms...", retry_delay_ms);
                        std::thread::sleep(std::time::Duration::from_millis(retry_delay_ms));
                        retry_delay_ms *= 2; // Exponential backoff
                    } else {
                        eprintln!("  Transcription failed after {} attempts", max_retries);
                        return Err(e);
                    }
                }
            }
        }

        unreachable!()
    }

    fn find_existing(
        &self,
        db: &Database,
        rel_path: &str,
        fast_hash: &str,
    ) -> Result<Option<i64>> {
        let mut stmt = db
            .conn()
            .prepare("SELECT id FROM files WHERE rel_path = ?1 AND fast_hash = ?2")?;

        let result = stmt.query_row([rel_path, fast_hash], |row| row.get(0));

        match result {
            Ok(id) => Ok(Some(id)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn insert_file(&self, db: &Database, record: &FileRecord) -> Result<i64> {
        db.conn().execute(
            "INSERT INTO files (rel_path, abs_path, mtime_ns, size_bytes, duration_ms,
                               samplerate, channels, format, fast_hash, ingested_at, model, start_offset_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            (
                &record.rel_path,
                &record.abs_path,
                record.mtime_ns,
                record.size_bytes,
                record.duration_ms,
                record.samplerate,
                record.channels,
                &record.format,
                &record.fast_hash,
                record.ingested_at,
                &record.model,
                record.start_offset_ms,
            ),
        )?;

        Ok(db.conn().last_insert_rowid())
    }

    fn insert_segments(&self, db: &Database, file_id: i64, segments: &[SegmentRecord]) -> Result<()> {
        let tx = db.conn().unchecked_transaction()?;

        for segment in segments {
            tx.execute(
                "INSERT INTO segments (file_id, start_ms, end_ms, text_raw, text_norm, confidence)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                (
                    file_id,
                    segment.start_ms,
                    segment.end_ms,
                    &segment.text_raw,
                    &segment.text_norm,
                    segment.confidence,
                ),
            )?;
        }

        tx.commit()?;
        Ok(())
    }

    fn mark_transcribed(&self, db: &Database, file_id: i64) -> Result<()> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs() as i64;

        db.conn().execute(
            "UPDATE files SET transcribed_at = ?1 WHERE id = ?2",
            [now, file_id],
        )?;

        Ok(())
    }
}
