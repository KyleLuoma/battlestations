# Development Environment Setup

This guide walks you through setting up a development environment for Battlestations on Windows (WSL2), macOS, or Linux.

## Prerequisites

### Required

- Rust 1.70+ (install from https://rustup.rs/)
- Git
- A text editor or IDE (VS Code recommended)

### Optional

- Python 3.8+ (for AI patch map generator - future feature)
- OpenAI API key (for AI song generation features)
- MIDI hardware/controllers (for testing MIDI features)

---

## Windows (WSL2) Setup

### 1. Install WSL2

```bash
# In PowerShell (as Administrator)
wsl --install
```

Restart your computer and select your Linux distribution (Ubuntu recommended).

### 2. Inside WSL, Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 3. Install Build Tools

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libasound2-dev
```

### 4. Clone Repository

```bash
cd ~
git clone https://github.com/KyleLuoma/battlestations.git
cd battlestations
```

### 5. Build and Test

```bash
cargo build
cargo test
cargo run -- examples/set.yaml
```

---

## macOS Setup

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Install Xcode Command Line Tools

```bash
xcode-select --install
```

### 3. Install Homebrew Dependencies

```bash
brew install pkg-config
```

### 4. Clone Repository

```bash
cd ~
git clone https://github.com/KyleLuoma/battlestations.git
cd battlestations
```

### 5. Build and Test

```bash
cargo build
cargo test
cargo run -- examples/set.yaml
```

---

## Linux Setup

### 1. Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 2. Install Build Tools (Ubuntu/Debian)

```bash
sudo apt update
sudo apt install -y build-essential pkg-config libasound2-dev
```

For other distributions, install equivalent packages:
- Build tools (gcc, make, etc.)
- pkg-config
- ALSA development headers

### 3. Clone Repository

```bash
cd ~
git clone https://github.com/KyleLuoma/battlestations.git
cd battlestations
```

### 4. Build and Test

```bash
cargo build
cargo test
cargo run -- examples/set.yaml
```

---

## Remote Raspberry Pi Development

### 1. SSH Setup

Configure passwordless SSH to your Pi:

```bash
# Generate key (if you don't have one)
ssh-keygen -t ed25519 -f ~/.ssh/id_battlestations

# Copy to Pi
ssh-copy-id -i ~/.ssh/id_battlestations.pub mind@10.0.0.56
```

Add to `~/.ssh/config`:

```
Host battlepi
    HostName 10.0.0.56
    User mind
    IdentityFile ~/.ssh/id_battlestations
    StrictHostKeyChecking no
```

### 2. Cross-Compilation Setup

Install ARM64 target:

```bash
rustup target add aarch64-unknown-linux-gnu
```

Install cross-compiler:

```bash
# Ubuntu/Debian
sudo apt install -y gcc-aarch64-linux-gnu

# macOS (using Homebrew)
brew install aarch64-linux-gnu
```

### 3. Build Script

Create `.cargo/config.toml`:

```toml
[target.aarch64-unknown-linux-gnu]
linker = "aarch64-linux-gnu-gcc"
```

Build release binary:

```bash
cargo build --release --target aarch64-unknown-linux-gnu
```

### 4. Deploy to Pi

Create `deploy.sh`:

```bash
#!/bin/bash
TARGET_HOST=${1:-battlepi}
BINARY="./target/aarch64-unknown-linux-gnu/release/battlestations"

if [ ! -f "$BINARY" ]; then
    echo "Binary not found: $BINARY"
    echo "Run: cargo build --release --target aarch64-unknown-linux-gnu"
    exit 1
fi

echo "Deploying to $TARGET_HOST..."
scp "$BINARY" "$TARGET_HOST:~/battlestations"
scp -r examples "$TARGET_HOST:~/"
scp -r themes "$TARGET_HOST:~/"

echo "✅ Deployment complete"
echo "Run on Pi: ~/battlestations ~/examples/set.yaml"
```

Make executable and run:

```bash
chmod +x deploy.sh
./deploy.sh battlepi
```

---

## VS Code Setup

### Recommended Extensions

1. **rust-analyzer** (Rust language support)
2. **Rust Test Explorer** (Run tests from UI)
3. **Even Better TOML** (Cargo.toml support)
4. **GitHub Copilot** (Optional AI assistance)

### Configuration

Create `.vscode/settings.json`:

```json
{
  "[rust]": {
    "editor.formatOnSave": true,
    "editor.defaultFormatter": "rust-lang.rust-analyzer",
    "editor.codeActionsOnSave": {
      "source.fixAll": "explicit",
      "source.organizeImports": "explicit"
    }
  },
  "rust-analyzer.checkOnSave.command": "clippy"
}
```

### Launch Configuration

Create `.vscode/launch.json`:

```json
{
  "version": "0.2.0",
  "configurations": [
    {
      "type": "lldb",
      "request": "launch",
      "name": "Debug",
      "cargo": {
        "args": ["build", "--bin=battlestations", "--package=battlestations"],
        "filter": {"name": "battlestations", "kind": "bin"}
      },
      "args": ["examples/set.yaml"],
      "cwd": "${workspaceFolder}"
    }
  ]
}
```

---

## Development Workflow

### Code Style

Format code before committing:

```bash
cargo fmt --all
```

Check for issues:

```bash
cargo clippy --all-targets -- -D warnings
```

### Testing

Run all tests:

```bash
cargo test --all
```

Run specific test:

```bash
cargo test test_name
```

Run with logging:

```bash
RUST_LOG=debug cargo test -- --nocapture
```

### Building

Debug build:

```bash
cargo build
```

Release build (optimized):

```bash
cargo build --release
```

For ARM64 (Pi):

```bash
cargo build --release --target aarch64-unknown-linux-gnu
```

### Running

Local development:

```bash
cargo run -- examples/set.yaml
```

With logging:

```bash
RUST_LOG=debug cargo run -- examples/set.yaml
```

---

## Troubleshooting

### "Cannot find -lasound" error

Install ALSA development headers:

```bash
# Ubuntu/Debian
sudo apt install libasound2-dev

# Fedora/RHEL
sudo dnf install alsa-lib-devel

# macOS (usually not needed, but if required)
brew install portaudio
```

### Cross-compilation target not found

Add the target:

```bash
rustup target add aarch64-unknown-linux-gnu
```

### SSH key issues

Verify key permissions:

```bash
chmod 600 ~/.ssh/id_battlestations
chmod 600 ~/.ssh/id_battlestations.pub
```

Test connection:

```bash
ssh -v battlepi "echo 'SSH working'"
```

### MIDI device not found

Verify MIDI connectivity:

```bash
# List MIDI ports
aconnect -l

# Or on macOS
system_profiler SPAudioDataType
```

---

## Next Steps

After setup, explore:

1. **[Building Documentation](./building.md)** - Detailed build process
2. **[Architecture](./architecture.md)** - Code structure and design
3. **[Testing](./testing.md)** - Writing and running tests
4. **[Contributing](./contributing.md)** - How to contribute changes

---

**Last Updated**: 2024-12-07
