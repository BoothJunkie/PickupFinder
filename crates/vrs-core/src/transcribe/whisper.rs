//! Real transcription using whisper.cpp via whisper-rs

use crate::normalize::normalize_text;
use crate::transcribe::Transcriber;
use crate::types::SegmentRecord;
use anyhow::{anyhow, Context, Result};
use std::path::Path;
use whisper_rs::{WhisperContext, WhisperContextParameters, FullParams, SamplingStrategy};

/// Real transcriber using whisper.cpp
pub struct WhisperTranscriber {
    ctx: WhisperContext,
}

impl std::fmt::Debug for WhisperTranscriber {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WhisperTranscriber").finish()
    }
}

impl WhisperTranscriber {
    /// Create a new WhisperTranscriber with the specified model
    pub fn new<P: AsRef<Path>>(model_path: P) -> Result<Self> {
        let model_path = model_path.as_ref();

        if !model_path.exists() {
            return Err(anyhow!(
                "Whisper model not found: {}\nRun: ./scripts/download-model.sh",
                model_path.display()
            ));
        }

        let ctx = WhisperContext::new_with_params(
            model_path.to_str().unwrap(),
            WhisperContextParameters::default(),
        )
        .context("Failed to load whisper model")?;

        Ok(Self { ctx })
    }

    /// Convert audio file to PCM format for whisper
    fn convert_to_pcm(&self, audio_path: &Path) -> Result<Vec<f32>> {
        // Use ffmpeg to convert to 16kHz mono PCM
        let output = std::process::Command::new("ffmpeg")
            .args([
                "-i",
                audio_path.to_str().unwrap(),
                "-ar",
                "16000", // Whisper requires 16kHz
                "-ac",
                "1", // Mono
                "-f",
                "f32le", // 32-bit float PCM
                "-",
            ])
            .output()
            .context("Failed to run ffmpeg for audio conversion")?;

        if !output.status.success() {
            return Err(anyhow!(
                "ffmpeg conversion failed: {}",
                String::from_utf8_lossy(&output.stderr)
            ));
        }

        // Convert bytes to f32 samples
        let samples: Vec<f32> = output
            .stdout
            .chunks_exact(4)
            .map(|chunk| f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect();

        Ok(samples)
    }
}

impl Transcriber for WhisperTranscriber {
    fn transcribe(&self, path: &Path, _duration_ms: i64) -> Result<Vec<SegmentRecord>> {
        // Convert audio to PCM
        let samples = self.convert_to_pcm(path)
            .with_context(|| format!("Failed to convert audio: {}", path.display()))?;

        // Create transcription parameters
        let mut params = FullParams::new(SamplingStrategy::Greedy { best_of: 5 });

        // Configure parameters per PRD
        params.set_n_threads(num_cpus::get() as i32 / 2); // CPU throttling
        params.set_language(Some("en"));
        params.set_translate(false);
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_token_timestamps(false); // Segment-level only
        params.set_no_context(false);
        params.set_single_segment(false);
        params.set_temperature(0.0); // Deterministic

        // Create a new state for this transcription
        let mut state = self.ctx.create_state()
            .context("Failed to create whisper state")?;

        // Run transcription
        state
            .full(params, &samples)
            .context("Whisper transcription failed")?;

        // Extract segments
        let num_segments = state
            .full_n_segments()
            .context("Failed to get segment count")?;

        let mut segments = Vec::new();

        for i in 0..num_segments {
            let text_raw = state
                .full_get_segment_text(i)
                .context("Failed to get segment text")?
                .trim()
                .to_string();

            // Skip empty segments
            if text_raw.is_empty() {
                continue;
            }

            let start_ms = (state.full_get_segment_t0(i)? * 10) as i64; // centiseconds to ms
            let end_ms = (state.full_get_segment_t1(i)? * 10) as i64;

            let text_norm = normalize_text(&text_raw);

            // Whisper doesn't provide per-segment confidence in the same way
            // We'll use a placeholder or compute from token probabilities if needed
            // For now, use a high confidence since whisper is generally accurate
            let confidence = 0.95;

            segments.push(SegmentRecord {
                id: None,
                file_id: 0, // Set by DB insert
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
    fn test_model_not_found() {
        let result = WhisperTranscriber::new("/nonexistent/model.bin");
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("not found"));
    }
}
