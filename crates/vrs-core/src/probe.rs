//! Media file probing using ffprobe
//!
//! Extracts duration, sample rate, channels, and format from audio files.

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::path::Path;
use std::process::Command;

/// Media file information
#[derive(Debug, Clone)]
pub struct MediaInfo {
    pub duration_ms: i64,
    pub sample_rate: Option<i32>,
    pub channels: Option<i32>,
    pub format: String,
    pub start_offset_ms: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct FfprobeOutput {
    format: FfprobeFormat,
    streams: Vec<FfprobeStream>,
}

#[derive(Debug, Deserialize)]
struct FfprobeFormat {
    duration: Option<String>,
    format_name: Option<String>,
    tags: Option<std::collections::HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
struct FfprobeStream {
    codec_type: Option<String>,
    sample_rate: Option<String>,
    channels: Option<i32>,
}

/// Probe media file using ffprobe
///
/// Returns metadata about the audio file.
/// Rejects files with duration < 1 second.
pub fn probe_media(path: &Path) -> Result<MediaInfo> {
    // Check file exists
    if !path.exists() {
        return Err(anyhow!("File does not exist: {}", path.display()));
    }

    // Run ffprobe
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
            path.to_str().unwrap(),
        ])
        .output()
        .context("Failed to run ffprobe - is it installed?")?;

    if !output.status.success() {
        return Err(anyhow!(
            "ffprobe failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    // Parse JSON output
    let probe: FfprobeOutput = serde_json::from_slice(&output.stdout)
        .context("Failed to parse ffprobe output")?;

    // Extract duration
    let duration_secs: f64 = probe
        .format
        .duration
        .as_ref()
        .and_then(|d| d.parse().ok())
        .ok_or_else(|| anyhow!("No duration found in ffprobe output"))?;

    let duration_ms = (duration_secs * 1000.0) as i64;

    // Reject files < 1 second
    if duration_ms < 1000 {
        return Err(anyhow!(
            "File too short: {} ms (minimum 1000ms)",
            duration_ms
        ));
    }

    // Find audio stream
    let audio_stream = probe
        .streams
        .iter()
        .find(|s| s.codec_type.as_deref() == Some("audio"));

    let sample_rate = audio_stream
        .and_then(|s| s.sample_rate.as_ref())
        .and_then(|sr| sr.parse().ok());

    let channels = audio_stream.and_then(|s| s.channels);

    // Extract start offset from metadata tags (before consuming format)
    let start_offset_ms = extract_start_offset(&probe.format, sample_rate);

    let format = probe
        .format
        .format_name
        .unwrap_or_else(|| "unknown".to_string());

    Ok(MediaInfo {
        duration_ms,
        sample_rate,
        channels,
        format,
        start_offset_ms,
    })
}

/// Extract start offset from time_reference metadata tag
///
/// Looks for:
/// - `time_reference` (BWF format - WAV/FLAC)
/// - `TIME_REFERENCE` (ID3 format - MP3)
///
/// Calculates: `start_offset_ms = (time_reference_samples * 1000) / sample_rate`
fn extract_start_offset(format: &FfprobeFormat, sample_rate: Option<i32>) -> Option<i64> {
    let tags = format.tags.as_ref()?;
    let sample_rate = sample_rate? as i64;

    // Try BWF format first (time_reference), then ID3 format (TIME_REFERENCE)
    let time_ref_str = tags
        .get("time_reference")
        .or_else(|| tags.get("TIME_REFERENCE"))?;

    let time_ref_samples: i64 = time_ref_str.parse().ok()?;

    // Convert samples to milliseconds
    let start_offset_ms = (time_ref_samples * 1000) / sample_rate;

    Some(start_offset_ms)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nonexistent_file_error() {
        let result = probe_media(Path::new("/this/does/not/exist.wav"));
        assert!(result.is_err());
    }
}
