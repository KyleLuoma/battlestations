# Quick Start: Testing AI Card Generation Improvements

## TL;DR - Deploy and Test

### Build on Raspberry Pi (Recommended)

```bash
# SSH into Pi
ssh mind@10.0.0.56

# Install Rust (first time only, ~10 min)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Build Battlestations
cd battlestations
cargo build --release

# Binary ready: target/release/battlestations
```

### Run It

```bash
# From the Pi
./target/release/battlestations examples/set.yaml

# Or if copied to bin/:
~/battlestations/bin/battlestations examples/set.yaml

# Then:
# 1. Press 'g' to open generation form
# 2. Try Ctrl+L to open file browser
# 3. Use ← → Home End to navigate cursor in fields
# 4. Enter test data and press Enter on last field
# 5. Wait for model response or press Escape to cancel
```

### Alternative: Cross-Compile in WSL

For advanced users (requires ARM toolchain):

```bash
# WSL setup (one time)
export PATH="$HOME/.cargo/bin:$PATH"
sudo apt-get install -y gcc-aarch64-linux-gnu
rustup target add aarch64-unknown-linux-gnu

# Build for ARM64
cd /home/kyle/battlestations
cargo build --release --target aarch64-unknown-linux-gnu

# Deploy to Pi
scp target/aarch64-unknown-linux-gnu/release/battlestations \
    mind@10.0.0.56:~/battlestations/bin/
```

## What's New (The 3 Improvements)

### 1. Song Name Inference ✨
**What**: AI model now extracts song title/artist from your source material
```
Before: title: Unknown, artist: Unknown
After:  title: Hanging Around, artist: [inferred from lyrics]
```

### 2. Text Editing 📝
**What**: Proper text input with cursor movement
```
Keys available:
  ← → Home End     : Move cursor
  Backspace Delete : Delete characters
  Ctrl+L           : Open file browser
```

### 3. Multi-Page Pagination 📄
**What**: Long cards split into multiple pages for display
```
Before: Single page, truncates if too long
After:  Multiple pages (page-1, page-2, etc.) with Up/Down navigation
```

## Test Checklist

### Feature 1: Song Name Inference
- [ ] Generate a card with lyrics that contain the song name
- [ ] Check if title/artist fields are populated (not "Unknown")
- [ ] If still "Unknown", that's OK—model limitation, model can still generate

### Feature 2: Cursor Navigation
- [ ] In generation form, type some text
- [ ] Press `←` and `→` arrows—cursor should move
- [ ] Press `Home` and `End`—cursor jumps to start/end
- [ ] Press `Backspace`—deletes character before cursor
- [ ] Delete key—removes character at cursor

### Feature 3: File Browser
- [ ] In generation form, any field, press `Ctrl+L`
- [ ] File browser should appear showing current directory
- [ ] Press `↑` / `↓` to navigate
- [ ] Press `Enter` on folder to enter it
- [ ] Press `Backspace` to go up one level
- [ ] Select a file → field auto-fills with path
- [ ] Press `Esc` to cancel (closes browser without changing field)

### Feature 4: Multi-Page (If Generated)
- [ ] Generate a card from `external-assets/hangingaround-chords-lyrics.txt`
- [ ] In review modal, check if YAML shows multiple pages (page-1, page-2, etc.)
- [ ] Press `↑` / `↓` to scroll through content
- [ ] Can view entire card without truncation

## Common Commands

| Task | Command |
|------|---------|
| Build locally | `cargo build --release` |
| Run tests | `cargo test` |
| Check format | `cargo fmt --all -- --check` |
| Check warnings | `cargo clippy --all-targets -- -D warnings` |
| Deploy binary | `scp target/release/battlestations mind@10.0.0.56:~/battlestations/bin/` |
| SSH to Pi | `ssh mind@10.0.0.56` |
| Run on Pi | `~/battlestations/bin/battlestations examples/set.yaml` |
| View latest commit | `git log --oneline -1` |

## File Locations

| File | Purpose |
|------|---------|
| `src/ai.rs` | AI service integration & system prompt |
| `src/generation.rs` | Form UI, file browser, generation workflow |
| `src/main.rs` | Integration with event loop |
| `README.md` | User documentation (updated with new features) |
| `examples/set.yaml` | Example song set |
| `examples/song-card.yaml` | Example song card structure |
| `external-assets/hangingaround-chords-lyrics.txt` | Test input for generation |
| `.local/reflection.json` | Your API credentials (Git-ignored, not committed) |

## Git Status

```
Main branch: 3751c31 - "Improve AI card generation..."
Status:      Clean, all changes committed
Tests:       15/15 passing
Build:       No warnings, optimized release binary ready
```

## If Something Goes Wrong

### "Command not found: cargo"
```bash
export PATH="$HOME/.cargo/bin:$PATH"
# Or add to ~/.bashrc for permanent fix
```

### Tests fail
```bash
cargo test 2>&1 | tail -20
# Should show: "test result: ok. 15 passed; 0 failed"
```

### Generation form looks wrong
- Terminal size too small? Need ~50 chars wide, 12+ chars tall
- Press `Esc` to close and try in larger terminal

### File browser isn't opening
- Make sure you're in a field (should be highlighted/selected)
- Press `Ctrl+L` (capital L, not lowercase)
- If still not working, type path directly with cursor keys

### Generated card shows "Unknown" title
- Model may not have song in training data
- This is acceptable; you can edit manually
- Try with clearer source material next time

## Documentation

For detailed information, see:
- **User Guide**: `README.md` - Full feature documentation
- **Testing**: `.session-artifacts/deployment-testing-checklist.md`
- **Technical**: `.session-artifacts/improvements-summary.md`
- **Full Summary**: `.session-artifacts/IMPLEMENTATION-COMPLETE.md`

## Next Steps

1. ✅ Build the code
2. ✅ Run tests locally
3. ✅ Deploy to Raspberry Pi
4. ✅ Test all three features
5. 📝 Generate a real card with your music
6. 🎵 Use generated cards for your performance

---

**Happy generating!** 🚀
