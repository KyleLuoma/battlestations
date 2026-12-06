# ARM Cross-Compilation Setup for Raspberry Pi

## Overview

The Battlestations binary must be built for ARM64 (aarch64) to run on the Raspberry Pi with Elk Audio OS.

**Pi Architecture**: aarch64 (64-bit ARM)
**Target Triple**: `aarch64-unknown-linux-gnu`

## Two Deployment Options

### Option A: Build on the Pi (Recommended)

**Pros**: Guaranteed to work, no cross-compilation issues
**Cons**: Takes longer (10-15 minutes), uses Pi resources

```bash
# SSH into the Pi
ssh mind@10.0.0.56

# Navigate to battlestations
cd battlestations

# Build release binary
cargo build --release

# Binary will be at: target/release/battlestations
```

**Using the deploy script**:
```bash
# From your WSL environment
cd /home/kyle/battlestations
./deploy.sh mind@10.0.0.56 ~/battlestations/bin/
# Script will automatically rebuild on the Pi
```

### Option B: Cross-Compile Locally (Advanced)

**Pros**: Build once, deploy many times
**Cons**: Requires ARM toolchain, more complex setup

#### Prerequisites

Install ARM64 cross-compiler:

**On Ubuntu/Debian (WSL)**:
```bash
sudo apt-get update
sudo apt-get install -y gcc-aarch64-linux-gnu
```

**On other systems**:
Install the GCC ARM64 cross-compiler appropriate for your platform.

#### Build for ARM

```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd /home/kyle/battlestations

# Add ARM64 target if not already installed
rustup target add aarch64-unknown-linux-gnu

# Build for ARM64
cargo build --release --target aarch64-unknown-linux-gnu

# Binary will be at:
# target/aarch64-unknown-linux-gnu/release/battlestations
```

#### Deploy

```bash
# Transfer the binary
scp target/aarch64-unknown-linux-gnu/release/battlestations \
    mind@10.0.0.56:~/battlestations/bin/

# Or use the deploy script
./deploy.sh mind@10.0.0.56 ~/battlestations/bin/
```

## Automated Deploy Script

The `deploy.sh` script handles both scenarios:

```bash
./deploy.sh [host] [deploy_dir]

# Examples:
./deploy.sh                                    # Uses defaults
./deploy.sh mind@10.0.0.56                     # Custom host
./deploy.sh mind@10.0.0.56 ~/battlestations/bin/ # Everything custom
```

**What it does**:
1. Checks for local ARM64 or x86_64 binaries
2. If found, transfers via SCP
3. If not found, rebuilds on the Pi via SSH
4. Reports success and next steps

## Cargo Configuration

The `.cargo/config.toml` file configures:
- ARM64 linker: `aarch64-linux-gnu-gcc`
- Optimization: LTO enabled, single codegen unit
- Profile: Optimized for size and performance

## Testing the Build

After deployment, test the binary:

```bash
ssh mind@10.0.0.56

# Check binary exists
ls -lh ~/battlestations/bin/battlestations

# Test it runs
~/battlestations/bin/battlestations examples/set.yaml

# Press 'g' to test generation workflow
# Press Escape to exit (or Ctrl+C)
```

## Troubleshooting

### "Command not found: aarch64-linux-gnu-gcc"

The ARM cross-compiler is not installed. Either:
1. Install it: `sudo apt-get install gcc-aarch64-linux-gnu`
2. Use Option A (build on the Pi instead)

### "error: linker 'aarch64-linux-gnu-gcc' not found"

Same as above - ARM toolchain not installed or not in PATH.

### "Binary is x86_64, won't run on Pi"

You built for the wrong target. Ensure you're using:
```bash
cargo build --release --target aarch64-unknown-linux-gnu
```

Or rebuild on the Pi with Option A.

### "Connection refused" or "Host key verification failed"

SSH to the Pi is not working. Verify:
```bash
# Can you reach the Pi?
ping 10.0.0.56

# Can you SSH?
ssh -v mind@10.0.0.56 'echo Connected'

# Check known_hosts if needed
# ssh-keyscan -H 10.0.0.56 >> ~/.ssh/known_hosts
```

## Performance Notes

- **Build time (Pi)**: ~10-15 minutes first time, ~2-3 min incremental
- **Build time (cross-compile)**: ~5-10 minutes (if toolchain is installed)
- **Binary size**: ~12-15 MB (release, optimized)
- **Runtime**: Instant startup, responsive UI on Pi

## References

- [Rust Platform Support - aarch64-unknown-linux-gnu](https://doc.rust-lang.org/nightly/rustc/platform-support/aarch64-unknown-linux-gnu.html)
- [Cargo - Build Targets](https://doc.rust-lang.org/cargo/guide/build-targets.html)
- [`.cargo/config.toml`](./.cargo/config.toml) - Cargo configuration
- [`deploy.sh`](./deploy.sh) - Deployment script

## Next Steps

1. Choose deployment option (A recommended):
   - **Option A**: `./deploy.sh` (builds on Pi)
   - **Option B**: Install toolchain, then `./deploy.sh` (cross-compile)

2. Run deployment:
   ```bash
   ./deploy.sh mind@10.0.0.56 ~/battlestations/bin/
   ```

3. Test on Pi:
   ```bash
   ssh mind@10.0.0.56
   ~/battlestations/bin/battlestations examples/set.yaml
   ```

4. Begin generating song cards! 🎵
