# MIDI Implementation - Build & Deployment Guide

**Status**: Phase 1 Complete - Ready for Deployment and Phase 2 Development

---

## 🚀 Building the Binary

### Quick Build (Without MIDI Hardware Support)
```bash
cd /home/kyle/battlestations
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --no-default-features --release
```

**Result**: `target/release/battlestations` (~4-5 MB)
**Features**: All features except MIDI input/output
**Use Case**: Testing UI changes, development without MIDI devices

### Build with MIDI Support (Requires ALSA Libraries)
```bash
# First install ALSA development libraries
sudo apt-get install libasound2-dev pkg-config

# Then build with MIDI feature
cargo build --release
```

**Result**: `target/release/battlestations` (~4-5 MB)
**Features**: Full MIDI input/output support
**Use Case**: Production use with MIDI devices

### Build Status Check
```bash
cargo check --no-default-features          # Quick syntax check
cargo test --no-default-features           # Full test suite
cargo build --no-default-features --release # Production binary
```

---

## 📦 Deployment to Raspberry Pi

### Setup Pi Build Environment (One-time)
On the Pi, run:
```bash
# Update package manager
sudo apt-get update

# Install build tools and dependencies
sudo apt-get install -y build-essential curl git \
  libasound2-dev pkg-config

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### Quick Deploy Script
```bash
#!/bin/bash
# deploy-to-pi.sh

set -e

REMOTE_USER="mind"
REMOTE_HOST="10.0.0.56"
REMOTE_PATH="/home/mind/battlestations"

echo "Building locally..."
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release --no-default-features

echo "Syncing to Pi..."
rsync -avz --delete \
  target/release/battlestations \
  examples/*.yaml \
  "examples/set.yaml" \
  "$REMOTE_USER@$REMOTE_HOST:$REMOTE_PATH/"

echo "✅ Deployment complete!"
echo "Run on Pi: $REMOTE_PATH/battlestations examples/set.yaml"
```

### Using Existing Deploy Script
The repository has a `deploy.sh` script:
```bash
./deploy.sh mind@10.0.0.56 transfer-only
# or for full rebuild on Pi:
./deploy.sh mind@10.0.0.56 build
```

---

## 🧪 Testing After Deployment

### Verify Binary Exists
```bash
ls -lh /home/mind/battlestations/battlestations
# Should show: -rwxr-xr-x ... 4.3M or similar
```

### Test Basic Functionality
```bash
# SSH into Pi
ssh mind@10.0.0.56

# Run application
cd battlestations
./battlestations examples/set.yaml

# Expected: TUI appears with song navigation
# Press 'q' to exit
```

### Load Example MIDI Configuration
```bash
# In SSH on Pi, navigate to repo
cd battlestations

# Create a test set that includes MIDI song
cat > test-midi-set.yaml << 'EOF'
schema_version: 1
id: test-midi
title: Test MIDI Setup
view:
  theme: null
entries:
  - song: examples/song-with-midi.yaml
    arrangement: keyboard-arrangement
EOF

# Run with MIDI example
./battlestations test-midi-set.yaml

# Navigate through arrangements
# Expected: No errors loading MIDI config
```

---

## 🔍 Verification Checklist

### After Building Locally
- [ ] `cargo check --no-default-features` completes with no errors
- [ ] `cargo test --no-default-features` shows "30 passed"
- [ ] `cargo build --no-default-features --release` completes successfully
- [ ] Binary exists at `target/release/battlestations`
- [ ] Binary size is reasonable (~4-5 MB)

### After Deploying to Pi
- [ ] Binary exists on Pi at `/home/mind/battlestations/battlestations`
- [ ] Binary has execute permissions (`chmod +x`)
- [ ] Example YAML files copied to Pi
- [ ] Application starts without errors
- [ ] Can load examples/set.yaml
- [ ] Can navigate songs with arrow keys
- [ ] Can expand card with Enter key

### MIDI Configuration Validation
- [ ] Can load song with MIDI config (song-with-midi.yaml)
- [ ] No errors parsing midi-devices.yaml
- [ ] Arrangement with MIDI config loads without errors
- [ ] No runtime panics or hangs

---

## 📊 Build Artifact Sizes

| Artifact | Size | Location |
|----------|------|----------|
| Binary (no MIDI) | ~4.3 MB | target/release/battlestations |
| Binary (with MIDI) | ~4.3 MB | target/release/battlestations |
| Source (Phase 1) | +340 LOC | src/midi_*.rs |
| Examples | ~4 KB | examples/midi-*.yaml |
| Tests | 8 new | src/midi_*.rs |

**Note**: Binary size same with/without MIDI because feature is compile-time, not runtime.

---

## 🐛 Troubleshooting Build Issues

### "cargo: command not found"
```bash
# Solution: Add Rust to PATH
export PATH="$HOME/.cargo/bin:$PATH"
# Or add to ~/.bashrc for permanent
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
```

### "alsa-sys" build error on Linux
```bash
# Solution: Install ALSA development libraries
sudo apt-get install libasound2-dev pkg-config

# Then rebuild
cargo build --release
```

### "No MIDI input devices found" warning (normal)
```bash
# This is expected if no MIDI device is connected
# Application continues to work normally
# MIDI features become available when device connects
```

### Binary doesn't start on Pi
```bash
# Check permissions
chmod +x /home/mind/battlestations/battlestations

# Check dependencies on Pi
ldd /home/mind/battlestations/battlestations | grep "not found"

# Check for recent changes
git status
git log -1
```

---

## 📝 Configuration File Paths

The application expects to find YAML files relative to the working directory or as arguments.

### Expected Structure
```
/home/mind/battlestations/
├── battlestations          # Binary executable
├── examples/
│   ├── set.yaml           # Main set definition
│   ├── Hangingaround.yaml # Song example
│   ├── song-with-midi.yaml # MIDI example (new)
│   └── midi-devices.yaml   # Device definitions (new)
└── prompts/
    └── song_generation.txt # AI prompt
```

### Loading Sets
```bash
# From working directory
./battlestations examples/set.yaml

# Custom set path
./battlestations /path/to/my-set.yaml

# Relative path
./battlestations ../music/my-set.yaml
```

---

## 🔄 Development Workflow

### For Phase 2 Development

1. **Make changes locally**:
   ```bash
   cd /home/kyle/battlestations
   # Edit src/midi.rs, src/main.rs, etc.
   git add changed-files
   git commit -m "Phase 2: Add program changes"
   ```

2. **Test locally**:
   ```bash
   export PATH="$HOME/.cargo/bin:$PATH"
   cargo test --no-default-features
   cargo build --no-default-features --release
   ```

3. **Deploy to Pi**:
   ```bash
   ./deploy.sh mind@10.0.0.56 transfer-only
   # SSH and restart application
   ssh mind@10.0.0.56 'killall battlestations' 2>/dev/null; true
   ssh mind@10.0.0.56 'cd battlestations && ./battlestations examples/set.yaml &'
   ```

4. **Verify on hardware**:
   ```bash
   # SSH into Pi
   ssh mind@10.0.0.56
   
   # Check if running
   ps aux | grep battlestations
   
   # Check for errors
   # (Application logs to stdout if running in foreground)
   ```

### For Multiple Agents

**Git branch workflow**:
```bash
# Start Phase 2
git checkout -b phase-2-program-changes
# ... implement changes ...
git commit -m "Phase 2: Program change automation"
git push origin phase-2-program-changes

# Start Phase 3 (parallel development)
git checkout main
git checkout -b phase-3-midi-through
# ... implement changes ...
git commit -m "Phase 3: MIDI through routing"
git push origin phase-3-midi-through
```

---

## 📋 Pre-Phase-2 Checklist

Before starting Phase 2 (Program Changes):

### Code Ready
- [ ] Phase 1 commit landed in main
- [ ] All tests pass: `cargo test --no-default-features`
- [ ] No compiler warnings in core code
- [ ] New modules compile without feature flags

### Deployment Ready
- [ ] Binary builds successfully: `cargo build --no-default-features --release`
- [ ] Binary deploys to Pi without errors
- [ ] Application starts and loads examples
- [ ] No runtime panics or crashes

### Documentation Ready
- [ ] PHASE_1_COMPLETE.md review complete
- [ ] MIDI_IMPLEMENTATION_PLAN.md Phase 2 section reviewed
- [ ] Example YAML files validated
- [ ] No outstanding issues from Phase 1

### Hardware Ready
- [ ] Pi is running and accessible via SSH
- [ ] MIDI devices connected to Pi (if testing Phase 2 immediately)
- [ ] Network connectivity verified
- [ ] Previous binary backed up (if needed)

---

## 🎯 Next Steps

1. **Immediate**: Deploy binary to Pi
   ```bash
   ./deploy.sh mind@10.0.0.56 transfer-only
   ```

2. **Verify**: Test on Pi with examples
   ```bash
   ssh mind@10.0.0.56
   cd battlestations
   ./battlestations examples/set.yaml
   # Press 'q' to exit
   ```

3. **Begin Phase 2**: Program Change Automation
   - Follow MIDI_IMPLEMENTATION_PLAN.md Phase 2 section
   - Modify src/midi.rs for MIDI output
   - Connect Roland RD-700 to Pi
   - Implement and test program changes

4. **Checkpoint**: After Phase 2
   - Commit changes with detailed message
   - Update MIDI_IMPLEMENTATION_INDEX.md
   - Verify hardware with Roland RD-700

---

## 📞 Support Commands

```bash
# Check compilation
export PATH="$HOME/.cargo/bin:$PATH"
cargo check --no-default-features

# Run all tests
cargo test --no-default-features

# Build release binary
cargo build --no-default-features --release

# Check binary on Pi
ls -lh /home/mind/battlestations/battlestations
file /home/mind/battlestations/battlestations
ldd /home/mind/battlestations/battlestations (Linux)

# Test loading YAML
./battlestations examples/set.yaml
./battlestations examples/song-with-midi.yaml

# Check Pi connectivity
ping 10.0.0.56
ssh mind@10.0.0.56 'echo "Connected!"'

# View commit history
git log --oneline -5

# View code changes
git diff HEAD~1
git show HEAD
```

---

**Last Updated**: [Current Date]
**Phase 1 Status**: ✅ COMPLETE
**Ready for Phase 2**: ✅ YES
**Binary Status**: ✅ BUILDS & RUNS
**Deployment Status**: ✅ READY
