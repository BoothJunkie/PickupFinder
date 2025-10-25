# PickupFinder

> Lightning-fast search for voiceover pickups and retakes

Find that one line your client wants re-recorded in seconds, not minutes. PickupFinder transcribes your Reaper audio exports and lets you search by phrase, then jumps your DAW cursor right to the spot.

![macOS](https://img.shields.io/badge/macOS-12.7%2B-blue)
![Rust](https://img.shields.io/badge/rust-1.78%2B-orange)
![License](https://img.shields.io/badge/license-MIT-green)

## Features

- 🚀 **Blazing fast** - Search thousands of hours in milliseconds using SQLite FTS5
- 🎯 **Accurate** - Whisper.cpp transcription with confidence scores
- 🎛️ **Reaper integration** - Web interface jumps cursor to exact position
- 📍 **Project-aware** - Handles start offsets for multi-file sessions
- 🔒 **Privacy-first** - Everything runs locally, no cloud services

## Quick Start

```bash
# 1. Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Clone and build
git clone https://github.com/BoothJunkie/PickupFinder.git
cd PickupFinder
cargo build --release

# 3. Download whisper model (1.4 GB) - See docs/INSTALL.md for instructions

# 4. Set your audio directory
export PF_ROOT="$HOME/VO Renders"

# 5. Index your audio files
./target/release/pf-index --once

# 6. Search!
./target/release/pickupfinder "immunization recommendations"
```

## Web Interface

PickupFinder includes a web interface that integrates with Reaper's web control:

1. Start the API server: `./target/release/pf-api`
2. Configure Reaper web control to serve `PickupFinder.html`
3. Search, click result, Reaper cursor jumps to position

Perfect for QA workflows with pickup lists!

## Requirements

- **macOS 12.7+** (Intel or Apple Silicon)
- **Rust 1.78+** for building from source
- **ffmpeg/ffprobe** for audio metadata extraction
- **~2GB disk space** for whisper model

## Documentation

- **[Installation Guide](docs/INSTALL.md)** - Detailed setup instructions
- **[Usage Guide](docs/USAGE.md)** - Search examples and advanced features
- **[Database Schema](docs/DATABASE_SCHEMA.md)** - Technical details

## Configuration

PickupFinder uses environment variables for configuration:

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `PF_ROOT` | **Yes** | *(none)* | Audio directory to index |
| `PF_DB` | No | `~/Library/Application Support/PickupFinder/index.db` | Database location |
| `PF_MODEL` | No | `models/ggml-medium.en.bin` | Whisper model path |
| `PF_THREADS` | No | cores/2 | Transcription threads |

Set in your `.zshrc` or `.bashrc`:

```bash
export PF_ROOT="$HOME/VO Renders"
export PF_DB="$HOME/Library/Application Support/PickupFinder/index.db"
```

## How It Works

1. **Index**: `pf-index` watches your audio directory, transcribes new files via whisper.cpp
2. **Search**: `pickupfinder "phrase"` queries the SQLite FTS5 index with BM25 ranking
3. **Navigate**: Results show file position + project timeline offset for precise DAW navigation

## As-Is Disclaimer

This is a **personal tool** I built for my workflow and decided to share with the voiceover community. It works great for me, and I hope you find it useful too!

⚠️ **No support promised**: I can't provide technical support or feature requests. Feel free to fork and modify for your needs.

⚠️ **No contributions accepted**: This project reflects my specific workflow. If you want different features, please fork the repo.

⚠️ **macOS only**: Built for the platform I use daily. Not planning Windows/Linux ports.

## License

MIT License - see [LICENSE](LICENSE)

## About

Built by [Mike DelGaudio](https://github.com/BoothJunkie) for the 3,000+ students who have taken my "Reaper for Voiceover" course.

If this tool saves you time during QA sessions, that's awesome! If you run into issues, check the docs or fork it to fix it yourself.

**Website**: https://pickupfinder.app

---

*PickupFinder: Because life's too short to scrub through 45 minutes of audio looking for "the immunization recommendations line."*
