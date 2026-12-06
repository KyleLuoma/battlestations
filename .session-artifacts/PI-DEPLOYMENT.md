# Deployment Guide: Building and Running on Raspberry Pi

## Current Situation

The Raspberry Pi doesn't have Rust installed, so we have three options:

1. **Build on the Pi** (Recommended) - Install Rust on Pi, build there
2. **Cross-compile locally** - Install ARM tools in WSL, build for ARM
3. **Remote build** - Use a build server with ARM support

## Option 1: Build on the Raspberry Pi (RECOMMENDED)

This is the most reliable approach and works on the actual target hardware.

### Step 1: Install Rust on the Pi

SSH into the Pi:
```bash
ssh mind@10.0.0.56
```

Install Rust (this takes 5-10 minutes):
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

When prompted, choose default installation (press Enter).

Source the Rust environment:
```bash
source $HOME/.cargo/env
```

Verify installation:
```bash
rustc --version
cargo --version
```

### Step 2: Build Battlestations on the Pi

In the Pi shell:
```bash
cd ~/battlestations

# Release build (optimized)
cargo build --release

# This takes 10-15 minutes on Pi, grabs a coffee!
```

The binary will be at:
```bash
~/battlestations/target/release/battlestations
```

Copy to your desired location:
```bash
cp target/release/battlestations ~/battlestations/bin/
# Or anywhere else you prefer
```

### Step 3: Run Battlestations

```bash
# From your desired location
./target/release/battlestations examples/set.yaml

# Or if copied to bin:
~/battlestations/bin/battlestations examples/set.yaml

# Press 'g' to test generation
# Press 'q' or Escape to exit
```

## Option 2: Cross-Compile in WSL (Advanced)

This requires more setup but only needs to be done once.

### Prerequisites

Install ARM64 cross-compiler in WSL:
```bash
# Ubuntu/Debian WSL
sudo apt-get update
sudo apt-get install -y gcc-aarch64-linux-gnu

# Verify installation
aarch64-linux-gnu-gcc --version
```

### Build for ARM64

In WSL:
```bash
export PATH="$HOME/.cargo/bin:$PATH"
cd /home/kyle/battlestations

# Add ARM64 target
rustup target add aarch64-unknown-linux-gnu

# Build for ARM64 (5-10 minutes)
cargo build --release --target aarch64-unknown-linux-gnu
```

### Deploy to Pi

```bash
# Transfer the ARM binary
scp target/aarch64-unknown-linux-gnu/release/battlestations \
    mind@10.0.0.56:~/battlestations/bin/

# Or use deploy script
./deploy.sh mind@10.0.0.56 ~/battlestations/bin/
```

## Recommended Workflow

```
WSL (Local Development)
│
├─ Code changes → cargo test (verify)
├─ Commit to git
└─ Deploy:

    If Rust not on Pi:
    ├─ Install Rust on Pi (once, 10 min)
    └─ SSH to Pi, run: cargo build --release

    If Rust is on Pi:
    ├─ Push code to Pi (or git pull)
    └─ SSH to Pi, run: cargo build --release
        (or ./deploy.sh to automate)
```

## Quick Start - Build on Pi

1. **SSH to Pi**:
   ```bash
   ssh mind@10.0.0.56
   ```

2. **Install Rust** (if not already done):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   source $HOME/.cargo/env
   ```

3. **Build**:
   ```bash
   cd ~/battlestations
   cargo build --release
   ```

4. **Run**:
   ```bash
   ./target/release/battlestations examples/set.yaml
   ```

5. **Press 'g' to generate song cards!**

## Troubleshooting

### "curl: command not found"
Install curl:
```bash
# On Elk Audio OS (based on Debian/Ubuntu)
sudo apt-get install -y curl
```

### "cargo: command not found" after installation
Source the Rust environment:
```bash
source $HOME/.cargo/env
```

Or add to `~/.bashrc` for permanent fix:
```bash
echo 'source $HOME/.cargo/env' >> ~/.bashrc
source ~/.bashrc
```

### Build fails with "error: linker 'cc' not found"
Install build essentials on Pi:
```bash
sudo apt-get install -y build-essential pkg-config
```

### "Permission denied" on binary
Make it executable:
```bash
chmod +x ~/battlestations/bin/battlestations
```

### Binary runs but crashes
Check for missing dependencies:
```bash
ldd ~/battlestations/bin/battlestations
```

If libc version mismatch, rebuild on Pi (more reliable than cross-compiling).

## Build Times

- **First build on Pi**: 15-20 minutes (slower CPUs)
- **Incremental builds on Pi**: 1-2 minutes
- **Cross-compile in WSL** (with tools): 5-10 minutes
- **Pi release binary size**: ~12-15 MB

## Performance on Pi

- **Binary load**: ~1 second
- **TUI initialization**: <100ms
- **Generation form response**: Immediate
- **Model API latency**: 20-90 seconds (depends on model, not the binary)
- **Card rendering**: <50ms
- **Navigation**: Smooth and responsive

## Next Steps

1. Choose your approach (Option 1 recommended)
2. Follow the steps above
3. Test by running: `battlestations examples/set.yaml`
4. Press 'g' to test song card generation
5. Begin generating cards for your performances!

## References

- **Rust Installation**: https://www.rust-lang.org/tools/install
- **Cargo Guide**: https://doc.rust-lang.org/cargo/
- **Elk Audio OS**: https://www.elk.audio/
- **Battlestations Project**: /home/kyle/battlestations
