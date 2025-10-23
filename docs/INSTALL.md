# VORendersSearch Installation Guide

## Prerequisites

### Required

1. **macOS 12.7.5+** (Apple Silicon recommended)
2. **Rust 1.78+**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
3. **ffprobe** (from ffmpeg)
   ```bash
   brew install ffmpeg
   ```

### For Real Transcription (M6b and beyond)

4. **whisper.cpp** and models
   - Will be set up in Milestone 6b
   - For now, the mock transcriber is used

## Building from Source

1. **Clone the repository**
   ```bash
   cd /Users/delgaudm/Dropbox/dev/VORendersSearch
   ```

2. **Build release binaries**
   ```bash
   make build
   # Or directly with cargo:
   cargo build --release
   ```

3. **Verify installation**
   ```bash
   ./target/release/vrs-index --help
   ./target/release/vorsearch --help
   ```

### 4. Download Whisper Model

For real transcription, you need a whisper.cpp model file:

```bash
# Download medium.en model (~1.5GB, recommended for studio-quality audio)
./scripts/download-model.sh
```

This downloads `ggml-medium.en.bin` to the `models/` directory.

**Model Options:**
- `tiny.en` - Fastest, lowest accuracy (75MB)
- `base.en` - Good balance (140MB)
- `small.en` - Better accuracy (465MB)
- `medium.en` - **Recommended for studio audio** (1.5GB) ← Default
- `large` - Best accuracy, slowest (3GB)

To use a different model, set `VRS_MODEL`:
```bash
export VRS_MODEL=/path/to/models/ggml-base.en.bin
```

## Directory Structure

The indexer will create these directories automatically:

```
~/Library/Application Support/VORendersSearch/
  └── index.db          # SQLite database

~/Library/Logs/VORendersSearch/
  └── vrs.log           # JSON Lines log (future)
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `VRS_ROOT` | `/Users/delgaudm/Dropbox/VO Renders` | Root directory to index |
| `VRS_DB` | `~/Library/Application Support/VORendersSearch/index.db` | Database path |
| `VRS_MODEL` | `small.en` | Whisper model (unused in mock mode) |
| `VRS_THREADS` | `cores/2` | Transcription threads |

## Quick Start

1. **Index your audio files** (using mock transcriber)
   ```bash
   ./target/release/vrs-index --once
   ```

2. **Search** (after M9 is implemented)
   ```bash
   ./target/release/vorsearch "your phrase here"
   ```

## Troubleshooting

### Error: "ffprobe: command not found"

**Solution:** Install ffmpeg via Homebrew
```bash
brew install ffmpeg
```

### Error: "Failed to open database"

**Solution:** Ensure parent directory exists
```bash
mkdir -p ~/Library/Application\ Support/VORendersSearch
```

### Error: "Permission denied"

**Solution:** Check file permissions on your audio directory
```bash
ls -la "/Users/delgaudm/Dropbox/VO Renders"
```

## Running as a Background Service (Optional)

You can configure vrs-index to run automatically in the background using launchd.

### Create Launch Agent

Create file: `~/Library/LaunchAgents/com.vorsearch.indexer.plist`

```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.vorsearch.indexer</string>

    <key>ProgramArguments</key>
    <array>
        <string>/Users/delgaudm/Dropbox/dev/VORendersSearch/target/release/vrs-index</string>
    </array>

    <key>RunAtLoad</key>
    <true/>

    <key>KeepAlive</key>
    <true/>

    <key>StandardOutPath</key>
    <string>/Users/delgaudm/Library/Logs/vrs-index.log</string>

    <key>StandardErrorPath</key>
    <string>/Users/delgaudm/Library/Logs/vrs-index-error.log</string>

    <key>EnvironmentVariables</key>
    <dict>
        <key>VRS_ROOT</key>
        <string>/Users/delgaudm/Dropbox/VO Renders</string>
        <key>VRS_MODEL</key>
        <string>/Users/delgaudm/Dropbox/dev/VORendersSearch/models/ggml-medium.en.bin</string>
    </dict>
</dict>
</plist>
```

### Load the Service

```bash
# Load the service
launchctl load ~/Library/LaunchAgents/com.vorsearch.indexer.plist

# Check if running
launchctl list | grep vorsearch

# View logs
tail -f ~/Library/Logs/vrs-index.log

# Unload the service
launchctl unload ~/Library/LaunchAgents/com.vorsearch.indexer.plist
```

**Note:** Adjust paths to match your installation location.

## Next Steps

See `docs/USAGE.md` for detailed usage instructions.
