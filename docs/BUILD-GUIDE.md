# Battlestations Build Guide

**Last Updated:** December 6, 2024
**Status:** Consolidated to single build environment

This guide describes how to build Battlestations on the Raspberry Pi and development machine. There is now a single, standardized build process for both environments.

---

## Quick Start

### On Raspberry Pi (Target)
```bash
# SSH into Pi
ssh mind@10.0.0.56

# Activate Rust environment
source /udata/battlestations-build/env.sh

# Build
cd /home/mind
cargo build --release

# Run
./target/release/battlestations examples/set.yaml
```

### On Development Machine (WSL/Linux)
```bash
# In project root
cd /home/kyle/battlestations

# Option 1: Build locally (x86_64)
cargo build --release

# Option 2: Deploy and rebuild on Pi
./deploy.sh mind@10.0.0.56
```

---

## Build Environments

### Raspberry Pi (ARM64 Target)

**Location:** `/home/mind/` (project root)
**Rust Installation:** `/udata/battlestations-build/`
**Binary Output:** `/home/mind/target/release/battlestations`
**Source Code:** `/home/mind/`

**Setup Steps (Already Complete):**
1. ✅ Rust 1.100.1 installed in `/udata/battlestations-build/`
2. ✅ Environment script created at `/udata/battlestations-build/env.sh`
3. ✅ Cargo cache at `/udata/battlestations-build/cargo`
4. ✅ Rustup at `/udata/battlestations-build/rustup`

**To Build on Pi:**
```bash
ssh mind@10.0.0.56

# Activate Rust (required - non-standard location)
source /udata/battlestations-build/env.sh

# Verify Rust is available
rustc --version
cargo --version

# Navigate to source (project is in home directory)
cd /home/mind

# Build release binary
cargo build --release

# Binary output: /home/mind/target/release/battlestations (4.3 MB)
```

**Clean Rebuild:**
```bash
source /udata/battlestations-build/env.sh
cd /home/mind
cargo clean
cargo build --release  # ~7-8 minutes on Pi
```

**Key Notes:**
- Rust is installed in `/udata/battlestations-build/` (non-standard location)
- Must source `env.sh` before using cargo in every new shell session
- Binary is statically linked, no additional dependencies needed at runtime
- Full build takes ~7-8 minutes (incremental ~2-3 minutes)

---

### Development Machine (x86_64 / WSL)

**Location:** `/home/kyle/battlestations/`
**Rust Installation:** System default or WSL toolchain
**Note:** Full builds are NOT supported on WSL/x86 due to ALSA/MIDI library dependencies
**Cross-Compile:** Use `cross` tool or build on Pi directly

**Development Workflow:**
1. Edit source code on development machine
2. Push changes to git
3. SSH to Pi and build there (see Raspberry Pi section)
4. Test on Pi with hardware

**Why No x86 Builds?**
- Battlestations uses MIDI input (requires ALSA on Linux)
- ALSA development libraries require native system packages
- WSL does not provide ALSA support
- Target platform is ARM64 Raspberry Pi anyway
- Cross-compile setup would add complexity without benefit

**Local Testing (WSL - Known Issue):**
Building on WSL/x86 fails due to ALSA/MIDI dependencies:
```bash
cd /home/kyle/battlestations
export PATH="/home/kyle/.cargo/bin:$PATH"
cargo build --release

# FAILS: alsa-sys requires ALSA development libraries
# Error: thread 'main' panicked at build.rs:13:18
```

**Workaround: Use Deploy Script**
```bash
# From development machine
cd /home/kyle/battlestations

# This will:
# 1. Copy source to Pi
# 2. Build on Pi (ARM64, works fine)
# 3. Return binary to development machine
./deploy.sh mind@10.0.0.56
```

**Direct Testing on Pi**
```bash
ssh mind@10.0.0.56
source /udata/battlestations-build/env.sh
cd /home/mind
cargo build --release
./target/release/battlestations examples/set.yaml
```

---

## Rust Environment Setup (Pi Only)

**Why Non-Standard Location?**
- `/udata/` has more free space than typical `/home/` or `/opt/`
- Keeps build tools isolated from system Rust installation
- Facilitates easy cleanup if needed

**Setup Verification:**
```bash
ssh mind@10.0.0.56

# Check Rust installation exists
ls -la /udata/battlestations-build/
# Should show: cargo, rustup

# Verify environment script
cat /udata/battlestations-build/env.sh
# Should show: RUSTUP_HOME and CARGO_HOME exports

# Activate and verify
source /udata/battlestations-build/env.sh
rustc --version  # Should show 1.100.1 or higher
cargo --version
```

**Environment Variables (Set by env.sh):**
```bash
export RUSTUP_HOME="/udata/battlestations-build/rustup"
export CARGO_HOME="/udata/battlestations-build/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
```

---

## Disk Space Management

### Current Usage (Post-Cleanup)
- `/home/mind/target/`: ~424 MB (build artifacts + binary)
- `/udata/battlestations-build/cargo/`: ~195 MB (dependency cache)
- `/udata/battlestations-build/rustup/`: ~505 MB (Rust toolchain)
- **Total:** ~1.1 GB

### Cleanup If Needed

**Remove Build Artifacts (Keep Binary):**
```bash
source /udata/battlestations-build/env.sh
cd /home/mind
cargo clean
# Binary remains in target/release/battlestations
```

**Full Wipe (Rebuilding Required After):**
```bash
# Remove all Rust/Cargo
rm -rf /udata/battlestations-build/

# Remove build outputs
rm -rf /home/mind/target/

# Note: Must reinstall Rust before building again
```

---

## Build Configuration Files

### .cargo/config.toml (Pi)
Located at: `/home/mind/.cargo/config.toml`

Specifies the linker for native ARM64→ARM64 builds:
```toml
[build]
# Commented out for native builds on Pi
# linker = "aarch64-linux-gnu-gcc"

[target.aarch64-unknown-linux-gnu]
# Settings for cross-compilation (if needed)
```

**Key Point:** Linker is commented out for native Pi builds. Leave it commented for native ARM64 compilation.

---

## Troubleshooting

### "rustc: command not found"
**Solution:** Activate environment before building:
```bash
source /udata/battlestations-build/env.sh
cargo build --release
```

### "RUSTUP_HOME/CARGO_HOME not set"
**Solution:** Run the activation script:
```bash
source /udata/battlestations-build/env.sh
```

### Build fails with linker error
**Solution:** Verify linker config is commented out:
```bash
grep -A2 "\[build\]" /home/mind/.cargo/config.toml
# Should NOT show: linker = "aarch64-linux-gnu-gcc"
```

### Out of disk space
**Solution:** Clean build artifacts:
```bash
source /udata/battlestations-build/env.sh
cd /home/mind
cargo clean
```

### Binary not found after build
**Verify build succeeded:**
```bash
source /udata/battlestations-build/env.sh
cd /home/mind
cargo build --release
# Wait for "Finished release" message
ls -lh target/release/battlestations
```

---

## Deployment Workflow

### Local Test (Development Machine)
```bash
cd /home/kyle/battlestations
cargo test
cargo build --release
./target/release/battlestations examples/set.yaml
```

### Deploy to Pi (Option 1: Use Deploy Script)
```bash
cd /home/kyle/battlestations
./deploy.sh mind@10.0.0.56
# Script detects build artifacts and deploys or rebuilds
```

### Deploy to Pi (Option 2: Manual Build on Pi)
```bash
ssh mind@10.0.0.56
source /udata/battlestations-build/env.sh
cd /home/mind
git pull  # Get latest code
cargo build --release
./target/release/battlestations examples/set.yaml
```

### Run After Deployment
```bash
ssh mind@10.0.0.56
./target/release/battlestations examples/set.yaml
# Or absolute path:
/home/mind/target/release/battlestations examples/set.yaml
```

---

## For AI Agents

### Build Command (Pi)
```bash
# Activate environment
source /udata/battlestations-build/env.sh

# Navigate to project
cd /home/mind

# Build (choose one)
cargo build --release                    # Normal build (~2-3 min incremental)
cargo build --release --verbose          # With detailed output
cargo clean && cargo build --release     # Clean rebuild (~7-8 min)

# Binary location
./target/release/battlestations
```

### Quick Status Check
```bash
source /udata/battlestations-build/env.sh
cd /home/mind
cargo --version    # Should be 1.100.1+
ls -lh target/release/battlestations
file target/release/battlestations  # Should show: ELF 64-bit ARM
```

### Common Build Tweaks
```bash
# Fast debug build (faster, larger binary)
source /udata/battlestations-build/env.sh && cd /home/mind && cargo build

# Optimized release (slower build, smaller/faster binary)
source /udata/battlestations-build/env.sh && cd /home/mind && cargo build --release

# Specific modules only (faster iteration)
source /udata/battlestations-build/env.sh && cd /home/mind && cargo build --bin battlestations --release

# With verbose output for debugging
source /udata/battlestations-build/env.sh && cd /home/mind && RUST_BACKTRACE=1 cargo build --release
```

### Environment Activation Shortcut
To avoid typing the full path each time, add to `~/.bashrc`:
```bash
alias rust-battlestations='source /udata/battlestations-build/env.sh'
```

Then use:
```bash
rust-battlestations
cd /home/mind
cargo build --release
```

---

## Project Structure

### On Development Machine (Linux/WSL)
```
/home/kyle/battlestations/
├── Cargo.toml              # Project manifest
├── Cargo.lock              # Dependency lock file
├── src/                    # Rust source code
├── examples/               # Example songs, themes
├── prompts/                # AI generation prompts
├── docs/                   # Documentation (this file)
├── deploy.sh               # Deployment script
├── README.md               # Project overview
└── target/                 # Build artifacts (after build)
    └── release/
        └── battlestations  # x86_64 binary
```

### On Raspberry Pi
```
/home/mind/                            # Project root (source + build)
├── Cargo.toml
├── Cargo.lock
├── src/
├── examples/
├── prompts/
├── docs/
├── deploy.sh
├── README.md
└── target/                            # Build artifacts
    └── release/
        └── battlestations             # ARM64 binary (4.3 MB)

/udata/battlestations-build/           # Rust toolchain
├── rustup/                            # Rust compiler, std library
├── cargo/                             # Dependency caches
├── env.sh                             # Environment activation script
└── [other temp directories]
```

---

## Version Control & Deployment

### Git Workflow
```bash
# On development machine
cd /home/kyle/battlestations
git status
git add .
git commit -m "..."
git push

# On Pi
cd /home/mind
git pull
source /udata/battlestations-build/env.sh
cargo build --release
```

### Environment Files (Git Ignored)
These are not tracked and must exist on both machines:
```
.local/reflection.json     # AI API credentials (Pi only)
examples/theme.yaml        # Optional theme file (tracked)
examples/set.yaml          # Song set (tracked in examples/)
```

---

## Migration & Re-Setup

### If Rust Tools Become Corrupted
```bash
# Back up current binary
cp /home/mind/target/release/battlestations ~/battlestations.bak

# Remove corrupted Rust installation
rm -rf /udata/battlestations-build/

# Reinstall Rust (contact administrator for installation media)
# Then rebuild:
source /udata/battlestations-build/env.sh
cd /home/mind
cargo build --release
```

### Moving to Different Storage Location
If `/udata/` fills up and you need to move Rust installation:
```bash
# Note: Requires administrator intervention, not recommended unless necessary

# Move installation
mv /udata/battlestations-build /path/to/new/location/

# Update env.sh to point to new location
# Then distribute new env.sh to all users
```

---

## Performance Notes

### Build Times (Pi ARM64)
- **Clean build:** 7-8 minutes (first time, compiles all 90+ dependencies)
- **Incremental (1 file changed):** 2-3 minutes
- **Incremental (small change):** 30-60 seconds
- **Just binary relink:** 10-15 seconds

### Optimization Levels
- **Debug (default):** Faster compile, larger binary, slower runtime
- **Release (--release):** Slower compile, smaller binary (4.3MB), faster runtime
  - Used for deployment and performance testing
  - Recommended for live performance use

### Disk Space
- Keep at least 2GB free on `/udata/` for cache growth
- Build can use up to 1.5GB during compilation
- After build, only binary (~4.3MB) needed for runtime

---

## Documentation for Future Sessions

### Quick Reference Commands
```bash
# Pi build (most common)
ssh mind@10.0.0.56
source /udata/battlestations-build/env.sh
cd /home/mind && cargo build --release

# Development machine test
cd /home/kyle/battlestations
cargo test && cargo build --release

# Deploy
cd /home/kyle/battlestations && ./deploy.sh mind@10.0.0.56

# Run application
/home/mind/target/release/battlestations examples/set.yaml
```

### Key File Locations
| Item | Location |
|------|----------|
| **Project (Dev)** | `/home/kyle/battlestations/` |
| **Project (Pi)** | `/home/mind/` |
| **Rust Install** | `/udata/battlestations-build/` |
| **Environment** | `/udata/battlestations-build/env.sh` |
| **Binary (Pi)** | `/home/mind/target/release/battlestations` |
| **Source** | Same directory as project root |

---

## Related Documentation

- [DEVELOPMENT-ENVIRONMENT.md](DEVELOPMENT-ENVIRONMENT.md) - Hardware setup and networking
- [ARCHITECTURE.md](ARCHITECTURE.md) - Code structure and design
- [README.md](../README.md) - Project overview and usage

---

**Last Updated:** December 6, 2024
**Status:** ✅ Consolidated and Documented
**Next Review:** When adding new build targets or platforms
