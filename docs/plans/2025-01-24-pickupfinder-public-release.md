# PickupFinder Public Release Design

**Date:** 2025-01-24
**Status:** Approved for implementation
**Complexity:** Medium (6-8 hours)
**Repository:** New public repo (snapshot fork from private VORendersSearch)

## Overview

Prepare VORendersSearch for public release as "PickupFinder" - a professional-grade tool for the 3,000+ students who have taken the "Reaper for Voiceover" course and the broader voiceover community.

## Goals

1. **Safety First:** Keep private repo (`BoothJunkie/VORendersSearch`) untouched and functional
2. **Zero Maintenance:** "As-is" release with no ongoing support commitment
3. **Professional Polish:** Production-ready code that reflects well on the creator
4. **Low Barrier to Entry:** Comprehensive docs make setup easy for non-technical users

## Non-Goals

- Supporting Windows or Linux
- Providing pre-built binaries
- Accepting community contributions
- Ongoing feature development

## Repository Strategy

### Snapshot Fork Approach

Create one-time copy of private repo, clean it up, release publicly. No ongoing synchronization.

**Private repo (unchanged):**
- Name: `BoothJunkie/VORendersSearch`
- Visibility: Private
- Purpose: Production system for personal use
- Binaries: `vrs-index`, `vrs-api`, `vorsearch`
- Hardcoded paths: `/Users/delgaudm/Dropbox/VO Renders` (stays as-is)

**Public repo (new):**
- Name: `BoothJunkie/PickupFinder`
- Visibility: Public
- Domain: `pickupfinder.app` → redirects to GitHub
- Tagline: "Lightning-fast search for voiceover pickups and retakes"
- Binaries: `pf-index`, `pf-api`, `pickupfinder`
- Paths: Configurable via environment variables

### Creation Workflow

```bash
# 1. Clone current repo to new location
cd ~/Desktop
git clone git@github-work:BoothJunkie/VORendersSearch.git PickupFinder-work

# 2. Do all cleanup/renaming in this clone
cd PickupFinder-work

# 3. When ready, create new public repo on GitHub
gh repo create BoothJunkie/PickupFinder --public

# 4. Push cleaned version
git remote set-url origin git@github-work:BoothJunkie/PickupFinder.git
git push -u origin master
```

## Branding & Naming

### Full Rebrand: `vrs-*` → `pf-*`

**Why full rebrand:**
- User-facing consistency: "PickupFinder" everywhere
- Clear separation from private version
- Low risk: Rust compiler catches all broken references
- Small scope: 4 directories, 5 Cargo.toml files, 15 imports

**Directory structure:**
```
crates/vrs-core/     → crates/pf-core/
crates/vrs-index/    → crates/pf-index/
crates/vrs-api/      → crates/pf-api/
crates/vorsearch/    → crates/pickupfinder/
```

**Binary names:**
```
vrs-index    → pf-index       (indexer daemon)
vrs-api      → pf-api         (HTTP API server)
vorsearch    → pickupfinder   (CLI search tool)
```

**Crate imports:**
```rust
// Before
use vrs_core::{Database, Transcriber};

// After
use pf_core::{Database, Transcriber};
```

### Web Interface Branding

**File:** `VORenderSearch.html` → `PickupFinder.html`

**Page title:**
```html
<title>PickupFinder - Search Your Voiceover Transcripts</title>
```

**Header:**
```html
<h1>PickupFinder</h1>
<p class="tagline">Lightning-fast search for voiceover pickups and retakes</p>
```

## Code Cleanup: Path Flexibility

### Problem

Current code has hardcoded paths that only work on the developer's machine:

1. Default audio path: `/Users/delgaudm/Dropbox/VO Renders` (config.rs)
2. Test files with absolute paths to specific audio files
3. Hardcoded API URL: `http://localhost:8080` (web interface)

### Solution: Environment Variables & Sensible Defaults

#### Configuration Hierarchy

```
Priority (highest to lowest):
1. CLI flags (--root, --db, --model)
2. Environment variables (PF_ROOT, PF_DB, PF_MODEL)
3. Config file (optional: ~/.config/pickupfinder/config.toml)
4. Error if no path provided (no silent defaults)
```

#### Environment Variables

**Required:**
```bash
PF_ROOT="/Users/username/VO Renders"   # Audio directory to index
# OR use CLI flag:
pf-index --root "/Users/username/VO Renders"
```

**Optional (with defaults):**
```bash
PF_DB="~/Library/Application Support/PickupFinder/index.db"  # Database
PF_MODEL="./models/ggml-medium.en.bin"                       # Whisper model
PF_API_PORT=8080                                              # API server port
PF_LOG_LEVEL=info                                             # Logging verbosity
```

#### Startup Behavior

**If PF_ROOT not set and no --root flag:**
```
Error: No audio directory specified

Set via environment variable:
  export PF_ROOT="/path/to/audio"

Or use CLI flag:
  pf-index --root "/path/to/audio"

See setup guide: https://github.com/BoothJunkie/PickupFinder/blob/master/docs/SETUP-GUIDE.md
```

**Database auto-creation:**
- Creates `~/Library/Application Support/PickupFinder/` if missing
- Initializes SQLite database on first run
- Logs location: "Database created at: /Users/..."

#### Code Changes

**File:** `crates/pf-index/src/config.rs`

```rust
// Before (hardcoded default)
let root = env::var("VRS_ROOT")
    .unwrap_or_else(|_| "/Users/delgaudm/Dropbox/VO Renders".to_string());

// After (explicit error)
let root = env::var("PF_ROOT")
    .or_else(|_| {
        if let Some(path) = matches.value_of("root") {
            Ok(path.to_string())
        } else {
            Err(anyhow::anyhow!(
                "No audio directory specified. Set PF_ROOT or use --root flag.\n\
                 See: https://github.com/BoothJunkie/PickupFinder#setup"
            ))
        }
    })?;
```

**File:** `PickupFinder.html`

```javascript
// Before (hardcoded localhost)
const API_BASE = 'http://localhost:8080/api';

// After (auto-detect)
const API_PORT = 8080;  // Could read from localStorage if user customizes
const API_BASE = window.location.hostname === 'localhost'
    ? `http://localhost:${API_PORT}/api`
    : `http://${window.location.hostname}:${API_PORT}/api`;

// Fallback for Reaper web server on different IP
if (!API_BASE.startsWith('http://localhost')) {
    console.log(`API server detected at: ${API_BASE}`);
}
```

### Web Interface Improvements

**Auto-detect API server:**
- Try `localhost:8080` first (most common)
- Fallback to current hostname if Reaper serves from different IP
- Show connection error with troubleshooting link if API unreachable

**Error message enhancement:**
```javascript
container.innerHTML = `
    <div class="error">
        <strong>Cannot connect to API server</strong><br><br>
        Make sure pf-api is running:
        <pre>./target/release/pf-api</pre>
        Expected URL: ${API_BASE}<br><br>
        See <a href="https://github.com/BoothJunkie/PickupFinder/blob/master/docs/TROUBLESHOOTING.md">troubleshooting guide</a>
    </div>
`;
```

## Test Infrastructure

### Problem

Tests have hardcoded paths to developer's machine:
- `/Users/delgaudm/Dropbox/VO Renders/Matcher - Consumer Version.mp3`
- `/Users/delgaudm/Dropbox/dev/VORendersSearch/OffsetTestRenders/...`
- `/Users/delgaudm/Dropbox/dev/VORendersSearch/models/ggml-medium.en.bin`

These fail for anyone else who clones the repo.

### Solution: Portable Test Fixtures

**Create test fixtures directory:**

```
tests/
  fixtures/
    audio/
      sample-with-offset.wav     # 5-10 sec, BWF time_reference metadata
      sample-without-offset.mp3  # 5-10 sec, no offset metadata
      sample-speech.wav          # 5-10 sec, actual speech for transcription
    models/
      README.md                  # "Symlink your whisper model here for integration tests"
```

**Test file generation script:**

`scripts/create-fixtures.sh`:
```bash
#!/bin/bash
# Extract 10-second samples from real audio files for testing

ffmpeg -i "source-with-offset.wav" -t 10 -c copy tests/fixtures/audio/sample-with-offset.wav
ffmpeg -i "source-without-offset.mp3" -t 10 tests/fixtures/audio/sample-without-offset.mp3
ffmpeg -i "source-speech.wav" -t 10 tests/fixtures/audio/sample-speech.wav

echo "Test fixtures created in tests/fixtures/audio/"
```

### Test Strategy

**Unit tests (fast, always run):**
```rust
#[cfg(test)]
mod tests {
    use super::*;
    use pf_core::transcribe::MockTranscriber;  // Existing mock

    #[test]
    fn test_metadata_extraction() {
        let path = Path::new("tests/fixtures/audio/sample-with-offset.wav");
        let info = MediaInfo::from_ffprobe(path).unwrap();
        assert_eq!(info.start_offset_ms, Some(10000));
    }
}
```

**Integration tests (slow, require model):**
```rust
#[test]
#[ignore]  // Skip by default, run with: cargo test -- --ignored
fn test_real_transcription() {
    let model_path = Path::new("tests/fixtures/models/ggml-medium.en.bin");
    if !model_path.exists() {
        eprintln!("Skipping: Whisper model not found at {:?}", model_path);
        eprintln!("See tests/fixtures/models/README.md for setup");
        return;
    }

    let audio = Path::new("tests/fixtures/audio/sample-speech.wav");
    let transcriber = WhisperTranscriber::new(model_path).unwrap();
    let segments = transcriber.transcribe(audio).unwrap();

    assert!(segments.len() > 0);
}
```

**Test command updates in README:**
```bash
# Run fast unit tests
cargo test

# Run all tests including integration tests (requires whisper model)
cargo test -- --ignored
```

### Rewrite Existing Tests

**Before:**
```rust
let path = Path::new("/Users/delgaudm/Dropbox/VO Renders/Matcher - Consumer Version.mp3");
```

**After:**
```rust
let path = Path::new("tests/fixtures/audio/sample-with-offset.wav");
```

**Files to update:**
- `crates/pf-core/tests/probe_test.rs`
- `crates/pf-core/tests/whisper_test.rs`

## Documentation

### README.md (Hero Page)

**Structure:**
1. **Hero section** with logo/banner
2. **Elevator pitch** (2-3 sentences)
3. **Demo GIF** (placeholder initially)
4. **Key features** (bullet points)
5. **Quick start** (5 commands from zero to searching)
6. **Requirements**
7. **As-is disclaimer**
8. **Links** to comprehensive docs

**Example hero section:**

```markdown
# PickupFinder

> Lightning-fast search for voiceover pickups and retakes

Find that one line your client wants re-recorded in seconds, not minutes.
PickupFinder transcribes your Reaper audio exports and lets you search by
phrase, then jumps your DAW cursor right to the spot.

![macOS](https://img.shields.io/badge/macOS-12.7%2B-blue)
![Rust](https://img.shields.io/badge/rust-1.78%2B-orange)
![License](https://img.shields.io/badge/license-MIT-green)

## Quick Start

```bash
# 1. Install Rust (if needed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# 2. Clone and build
git clone https://github.com/BoothJunkie/PickupFinder.git
cd PickupFinder
cargo build --release

# 3. Download whisper model (1.4 GB)
./scripts/download-model.sh

# 4. Index your audio files
export PF_ROOT="$HOME/VO Renders"
./target/release/pf-index --once

# 5. Search!
./target/release/pickupfinder "immunization recommendations"
```

## Features

- 🚀 **Blazing fast** - Search thousands of hours in milliseconds
- 🎯 **Accurate** - Whisper.cpp transcription with confidence scores
- 🎛️ **Reaper integration** - Web interface jumps cursor to exact position
- 📍 **Project-aware** - Handles start offsets for multi-file sessions
- 🔒 **Privacy-first** - Everything runs locally, no cloud services

## Requirements

- macOS 12.7+ (Intel or Apple Silicon)
- Rust 1.78+ (installation in setup guide)
- ffmpeg/ffprobe (for audio metadata)
- 2GB disk space for whisper model

## Documentation

- [Setup Guide](docs/SETUP-GUIDE.md) - Complete installation walkthrough
- [Usage Guide](docs/USAGE.md) - Search examples and advanced features
- [Troubleshooting](docs/TROUBLESHOOTING.md) - Common issues and solutions

## As-Is Disclaimer

This is a personal tool I built for my workflow and decided to share with the
voiceover community. It works great for me, and I hope you find it useful too!

**No support promised:** I can't provide technical support or feature requests.
Feel free to fork and modify for your needs.

**No contributions accepted:** This project reflects my specific workflow. If
you want different features, please fork the repo.

**macOS only:** Built for the platform I use daily. Not planning Windows/Linux ports.

## License

MIT License - see [LICENSE](LICENSE)

## About

Built by [Mike DelGaudio](https://github.com/BoothJunkie) for the 3,000+ students
who have taken my "Reaper for Voiceover" course. If you found this useful, check
out the course at [link].
```

### SETUP-GUIDE.md (Comprehensive)

**Sections:**
1. **Prerequisites** - Install Homebrew, Rust, ffmpeg (step-by-step)
2. **Clone Repository** - Git commands
3. **Download Whisper Model** - Direct links, verification
4. **Build Binaries** - Cargo commands, what to expect
5. **Configuration** - Environment variables, config file
6. **First Index** - Run pf-index, verify database
7. **First Search** - Run pickupfinder, interpret results
8. **Web Interface Setup** - Configure Reaper web control
9. **Troubleshooting** - Common errors and solutions
10. **Next Steps** - Automation, integration tips

**Example section - Prerequisites:**

```markdown
## Prerequisites

### 1. Install Homebrew (if not already installed)

```bash
/bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
```

### 2. Install ffmpeg

```bash
brew install ffmpeg
```

Verify installation:
```bash
ffprobe -version
# Should output: ffprobe version 6.x.x
```

### 3. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Follow the prompts (defaults are fine). Then:

```bash
source $HOME/.cargo/env
rustc --version
# Should output: rustc 1.78.x
```

**Time estimate:** 10-15 minutes
```

### TROUBLESHOOTING.md (New file)

**Common issues:**
- "Database locked" - Multiple indexers running
- "Model not found" - Invalid PF_MODEL path
- "Permission denied" - Database directory permissions
- "API connection failed" - pf-api not running
- "No results found" - Audio not indexed yet
- "Transcription failed" - Unsupported audio format

**Example entry:**

```markdown
## Error: "Cannot connect to API server"

**Symptom:** Web interface shows "Make sure the API server is running on localhost:8080"

**Cause:** The pf-api server is not running.

**Solution:**

1. Open a new terminal window
2. Navigate to PickupFinder directory:
   ```bash
   cd ~/PickupFinder
   ```
3. Start the API server:
   ```bash
   ./target/release/pf-api
   ```
4. Leave this terminal window open while using the web interface
5. Refresh the web page

**Alternative:** Run pf-api in background:
```bash
./target/release/pf-api &
```
```

### Marketing Materials

**Location:** `docs/marketing/`

#### email-template.md

```markdown
# Email to "Reaper for Voiceover" Students

**Subject:** New Tool: PickupFinder - Search Your VO Transcripts Instantly

Hi [Student Name],

I've built a tool that might save you hours during QA revisions, and I'm sharing
it with my "Reaper for Voiceover" students.

**What is PickupFinder?**

You know that moment when your client emails: "Can you re-record the line about
immunization recommendations?" And you have to scrub through 45 minutes of audio
to find it?

PickupFinder solves this. It transcribes your VO renders and lets you search by
phrase. Type "immunization recommendations" → see all 7 places you said it →
click one → your Reaper cursor jumps right there.

**Who's it for?**

- Audiobook narrators with pickup lists
- eLearning artists doing revisions
- Commercial VO artists tracking multiple takes
- Anyone using Reaper and exporting to "VO Renders" directory

**How does it work?**

1. Export your audio from Reaper like normal
2. PickupFinder automatically transcribes in the background
3. Search from terminal or web interface
4. Results show up in milliseconds

**Is it hard to set up?**

If you can install Homebrew and run Terminal commands, you can set this up in
20 minutes. The repo has a complete setup guide.

**Link:** https://github.com/BoothJunkie/PickupFinder

**Important notes:**

- macOS only (sorry Windows folks)
- Requires 2GB for AI model download
- This is a personal tool I'm sharing "as-is" - I can't provide tech support
- Completely free and open source (MIT license)

If you find it useful, feel free to share with other VO artists!

- Mike

---

P.S. This works especially well with the Reaper export settings from Module 3
of the course (embedding start offsets). If you haven't enabled that yet,
check the updated course materials.
```

#### social-posts.md

```markdown
# Social Media Posts for PickupFinder Launch

## Twitter/X (280 chars)

**Option 1 - Problem/Solution:**
```
Client: "Can you re-record the line about X?"
Me: *scrubs through 45 min of audio*

Built PickupFinder to solve this. Type a phrase → find all instances → Reaper
cursor jumps to exact spot.

macOS + Reaper + open source
https://github.com/BoothJunkie/PickupFinder
```

**Option 2 - Technical:**
```
Shipped PickupFinder: Lightning-fast search for voiceover transcripts

- Whisper.cpp transcription
- Full-text search with BM25 ranking
- Reaper web integration
- Runs 100% locally

Built it for my workflow, sharing with the VO community
https://github.com/BoothJunkie/PickupFinder
```

**Option 3 - Community:**
```
Built a tool for the 3,000+ students in my "Reaper for Voiceover" course

PickupFinder: Search your VO transcripts and jump to exact pickup locations in
Reaper

Free, open source, macOS
https://github.com/BoothJunkie/PickupFinder

Hope it saves you time on QA revisions!
```

## LinkedIn

**Title:** Introducing PickupFinder: Open Source Search for Voiceover Transcripts

**Post:**
```
After teaching 3,000+ voice actors how to optimize their Reaper workflow, I kept
hearing the same pain point:

"My client wants me to re-record one line, but I can't remember where I said it."

So I built PickupFinder to solve it.

🎯 What it does:
- Automatically transcribes your VO renders (Whisper.cpp AI)
- Full-text search across thousands of hours in milliseconds
- Integrates with Reaper web control to jump cursor to exact position
- Handles multi-file sessions with project timeline offsets

🛠️ Technical stack:
- Rust for performance (SQLite FTS5, actix-web)
- whisper.cpp for offline transcription
- Vanilla JS for web UI (Reaper's built-in server)
- 100% local processing - no cloud services

💡 Design philosophy:
Built for MY workflow (macOS + Reaper + audiobooks), then generalized just enough
to share. Not trying to solve every use case - just this specific pain point.

Releasing as open source (MIT license) because the voiceover community has given
me so much over the years.

👉 Check it out: https://github.com/BoothJunkie/PickupFinder

If you're a voice actor working in Reaper with frequent pickup sessions, this
might save you hours. And if you're a developer curious about Rust + AI for
audio workflows, the code is all there.

Feedback welcome! (Though fair warning: I built this as a personal tool and won't
be actively maintaining feature requests.)

#voiceover #opensource #rust #AI #ReaperDAW #productivity
```

## Facebook (VO Groups)

**Title:** [Tool] Search Your VO Transcripts Instantly - PickupFinder (Free/Open Source)

**Post:**
```
Hey folks! Sharing a tool I built that might help with QA revisions.

**The problem:**
Client: "Can you re-record the line where you mention immunization recommendations?"
You: *opens 45-minute session, starts scrubbing*

**The solution:**
PickupFinder transcribes your audio and lets you search by phrase. Type
"immunization recommendations" and it shows you all 7 places you said it, with
timestamps. Click one and Reaper jumps right there.

**Who's it for?**
- Audiobook narrators with pickup lists
- eLearning artists doing revisions
- Anyone using Reaper on macOS

**What's the catch?**
- macOS only (that's what I use)
- Requires some comfort with Terminal
- No tech support (personal project I'm sharing "as-is")
- 20-minute setup process

**Link:**
https://github.com/BoothJunkie/PickupFinder

Complete setup guide included. If you get it working, let me know! And if you're
a developer, the code is open source (MIT license).

Built this for my own workflow after teaching Reaper to 3,000+ VO students. Hope
it helps some of you too!
```

## Reddit (r/voiceacting, r/Reaper)

**Title:** [Tool] I built PickupFinder to search voiceover transcripts - open source

**Post:**
```
Hey r/voiceacting,

I teach Reaper to voice actors and kept hearing the same frustration: clients
request pickups but you can't find where you said the line.

Built PickupFinder to solve this:

- Transcribes your VO renders automatically (Whisper AI, runs locally)
- Search by phrase across all your files
- Click result → Reaper cursor jumps to exact spot
- Works with project timeline offsets for multi-file sessions

**Tech details:**
- Rust + SQLite for speed
- whisper.cpp for transcription (1.4GB model download)
- Web interface integrates with Reaper's built-in web server
- Everything runs locally - no cloud, no tracking

**Requirements:**
- macOS (that's what I use, not planning Windows port)
- Comfort with Terminal
- 2GB disk space for AI model

**Link:** https://github.com/BoothJunkie/PickupFinder

**Disclaimer:** This is a personal tool I built for MY workflow. Sharing it
because maybe it helps others, but I can't provide support or add features.
Fork it if you want to customize.

Setup takes ~20 minutes if you follow the guide. Questions welcome but no
promises I can answer!

Hope someone finds it useful.
```
```

## GitHub Repository Setup

### Repository Settings

**General:**
- Visibility: Public
- Default branch: `master`
- Allow squash merging: Yes
- Allow merge commits: No
- Allow rebase merging: No

**Features to DISABLE:**
- ❌ Wikis (use docs/ instead)
- ❌ Issues (see GitHub template below)
- ❌ Projects
- ❌ Discussions (enable this instead for community)

**Features to ENABLE:**
- ✅ Discussions (let community help each other)
- ✅ Preserve this repository (archive mode)

**Topics (for discoverability):**
- `voiceover`
- `reaper`
- `transcription`
- `whisper`
- `rust`
- `macos`
- `audio-search`
- `daw`

### GitHub Templates

**.github/ISSUE_TEMPLATE.md:**
```markdown
---
This repository has Issues disabled.
---

# PickupFinder is a personal tool shared "as-is"

Thank you for your interest! However, I'm not accepting bug reports or feature
requests at this time.

**Why?**
PickupFinder is a personal tool I built for my specific workflow. I decided to
share it publicly in case others find it useful, but I don't have time to provide
ongoing support or maintenance.

**What are my options?**

1. **Check Discussions:** Other users might have encountered similar issues
   → https://github.com/BoothJunkie/PickupFinder/discussions

2. **Fork the repo:** The code is MIT licensed - feel free to modify it for your needs
   → https://github.com/BoothJunkie/PickupFinder/fork

3. **Read the docs:** Most setup issues are covered in the troubleshooting guide
   → https://github.com/BoothJunkie/PickupFinder/blob/master/docs/TROUBLESHOOTING.md

Thanks for understanding!
```

**.github/PULL_REQUEST_TEMPLATE.md:**
```markdown
---
This repository is not accepting pull requests.
---

# PickupFinder is a personal tool shared "as-is"

Thank you for wanting to contribute! However, I'm not accepting pull requests
at this time.

**Why?**
PickupFinder is a snapshot of my personal workflow. I'm sharing it publicly in
case it helps others, but I'm not looking to maintain it as a community project.

**What are my options?**

1. **Fork the repo:** The code is MIT licensed!
   → https://github.com/BoothJunkie/PickupFinder/fork

2. **Share your fork:** If you make improvements, share your fork in Discussions
   → https://github.com/BoothJunkie/PickupFinder/discussions

3. **Create a derivative:** Build something better and share it with the community!

The MIT license gives you full freedom to modify and redistribute. Go wild!

Thanks for understanding!
```

**.github/FUNDING.yml:** (Optional)
```yaml
# If you want to add sponsorship links
github: BoothJunkie
custom: ["https://yourwebsite.com/courses"]
```

### Repository Description

**About section:**
```
Lightning-fast search for voiceover pickups and retakes. Built for Reaper users on macOS. Personal tool shared as-is with the VO community.
```

**Website:** `https://pickupfinder.app`

**Social preview image:** (Optional - can add later)
- 1280x640px PNG
- PickupFinder logo + tagline
- Dark theme to match brand

## Implementation Checklist

### Phase 1: Repository Setup (30 min)
- [ ] Clone VORendersSearch to new directory `PickupFinder-work`
- [ ] Create new public repo `BoothJunkie/PickupFinder` on GitHub
- [ ] Set up remote and verify connection
- [ ] Configure repository settings (disable issues, enable discussions)
- [ ] Add topics for discoverability

### Phase 2: Branding Rebrand (45 min)
- [ ] Rename directories: `vrs-*` → `pf-*`
- [ ] Update all Cargo.toml files (workspace + 4 crates)
- [ ] Find/replace imports: `use vrs_core` → `use pf_core`
- [ ] Rename binaries in Cargo.toml `[[bin]]` sections
- [ ] Update README binary references
- [ ] Rename `VORenderSearch.html` → `PickupFinder.html`
- [ ] Update HTML title and branding
- [ ] Test build: `cargo build --release`

### Phase 3: Code Cleanup (90 min)
- [ ] Remove hardcoded path from `config.rs`
- [ ] Add environment variable support (PF_ROOT, PF_DB, PF_MODEL)
- [ ] Improve error messages when paths not configured
- [ ] Update web interface API detection
- [ ] Create `tests/fixtures/` directory structure
- [ ] Generate test audio samples with `scripts/create-fixtures.sh`
- [ ] Rewrite tests to use fixtures
- [ ] Mark integration tests as `#[ignore]`
- [ ] Test: `cargo test` (should pass)

### Phase 4: Documentation (2 hours)
- [ ] Write new `README.md` (hero page)
- [ ] Write `docs/SETUP-GUIDE.md` (comprehensive walkthrough)
- [ ] Write `docs/TROUBLESHOOTING.md` (common issues)
- [ ] Update `docs/USAGE.md` (change vrs → pf binaries)
- [ ] Update `docs/INSTALL.md` (change vrs → pf binaries)
- [ ] Create `docs/marketing/email-template.md`
- [ ] Create `docs/marketing/social-posts.md`
- [ ] Create `docs/marketing/linkedin-article.md` (optional)

### Phase 5: GitHub Polish (30 min)
- [ ] Add `.github/ISSUE_TEMPLATE.md`
- [ ] Add `.github/PULL_REQUEST_TEMPLATE.md`
- [ ] Add LICENSE file (MIT)
- [ ] Add shields.io badges to README
- [ ] Create `CONTRIBUTING.md` (explaining no contributions policy)

### Phase 6: Testing & Validation (60 min)
- [ ] Build release binaries: `cargo build --release`
- [ ] Run unit tests: `cargo test`
- [ ] Test pf-index with fresh database
- [ ] Test pickupfinder search
- [ ] Test pf-api server startup
- [ ] Test web interface in browser
- [ ] Verify all docs links work
- [ ] Proofread all documentation

### Phase 7: Launch (15 min)
- [ ] Commit all changes
- [ ] Push to GitHub: `git push -u origin master`
- [ ] Verify GitHub rendering (README, shields, links)
- [ ] Set up pickupfinder.app domain redirect
- [ ] Make repository public
- [ ] Post to social media (use templates from docs/marketing/)

**Total estimated time:** 6-8 hours

## Success Criteria

✅ Private repo remains untouched and functional
✅ Public repo builds cleanly with `cargo build --release`
✅ All tests pass with `cargo test`
✅ No hardcoded paths to developer's machine
✅ Comprehensive setup guide walks through installation
✅ README clearly states "as-is" policy
✅ Marketing materials ready to send
✅ Repository properly configured (issues disabled, discussions enabled)

## Post-Launch

**When pickupfinder.app domain is ready:**
- Point DNS to GitHub Pages or simple redirect to repo
- Update README website link
- Verify redirect works

**Social media posting:**
- Use templates from `docs/marketing/social-posts.md`
- Post to LinkedIn, Twitter, relevant Facebook groups
- Email student list with `docs/marketing/email-template.md`

**Monitoring (optional):**
- Watch GitHub stars/forks for interest level
- Check Discussions for common questions
- Consider adding FAQ section to README if patterns emerge

**Future iterations (if desired):**
- Add demo GIF to README
- Record setup walkthrough video
- Write detailed blog post about architecture
- Submit to Hacker News / Product Hunt (if interested in wider audience)

## Notes

**Why snapshot fork vs. long-lived branch?**
- Zero ongoing maintenance burden
- Private version stays pristine
- Public version can diverge without guilt
- Clean separation of concerns

**Why full rebrand vs. marketing-only?**
- User confusion: "Install PickupFinder... run vrs-index" is jarring
- Professional polish: Consistent naming looks intentional
- Low risk: Compiler catches all errors, 15 min of work
- Future-proof: Easier to remember one naming scheme

**Why comprehensive docs?**
- Reduces "how do I install" questions
- Shows you care about user experience
- Reflects well on you professionally
- Useful reference for yourself later

**Why "as-is" disclaimer everywhere?**
- Sets clear expectations upfront
- Protects your time
- GitHub users understand and respect this
- Can always change policy later if you want
