# VORendersSearch

Local-only macOS tool for indexing and searching voiceover audio transcripts.

## Status

🚧 **Under Development** - Milestone 0-6a in progress

## Requirements

- macOS 12.7.5+ (Apple Silicon)
- Rust 1.78+
- ffprobe (from ffmpeg)
- whisper.cpp model files

## Quick Start

```bash
# Build
cargo build --release

# Index audio files
./target/release/vrs-index --root "/path/to/audio"

# Search
./target/release/vorsearch "your search phrase"
```

See `docs/USAGE.md` for complete documentation.

## License

MIT
