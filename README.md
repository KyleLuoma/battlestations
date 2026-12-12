# Battlestations

🎵 **Battlestations** is a Rust-based TUI (Terminal User Interface) for musicians and performers. Navigate songs, manage MIDI devices, and perform with real-time control of synthesizers and effects from the command line.

**Status**: Phase 3 Complete ✅

---

## Quick Start

### Installation

```bash
# Clone repository
git clone https://github.com/KyleLuoma/battlestations.git
cd battlestations

# Build release binary
cargo build --release

# Run with the live configuration directory
./target/release/battlestations config/sets/set.yaml
```

### Web Configuration Editor

The editor is embedded in a separate Pi-friendly binary:

```bash
export BATTLESTATIONS_EDITOR_TOKEN="$(openssl rand -hex 32)"
./target/release/battlestations-editor \
  --config-root config \
  --bind 127.0.0.1:8095
```

Open `http://127.0.0.1:8095` and enter the same bearer token. To use it on the
Pi LAN, configure a token file and the authenticated `battlestations-editor`
systemd service as described in [deploy/README.md](deploy/README.md).

For detailed setup: [Getting Started Guide](docs/00-GETTING-STARTED.md)

### First Run

```bash
cargo run -- config/sets/set.yaml
```

**Configuration**: All song definitions, MIDI devices, and themes are in the `config/` directory. See [Configuration Structure](CONFIG_STRUCTURE.md) for details.

**Keyboard Shortcuts**:

| Key | Action |
|---|---|
| j / k | Next / Previous song |
| h / l | Previous / Next page (scroll within song) |
| ↑ / ↓ | Scroll up / down |
| Tab | Open settings |
| Enter | Expand song view |
| g | Generate song with AI |
| q | Quit |

### Full Documentation

👉 **[Documentation Index](docs/index.md)** - Start here for complete guides

---

## Features

### ✅ Current Features (Phase 1-2)

- 🎼 **Song Navigation** - Browse setlists and songs with keyboard controls
- 🎨 **Color Themes** - Customize appearance with YAML themes
- 🎸 **Multi-Instrument** - Support multiple instruments per song with color coding
- 🤖 **AI Song Generation** - Generate song cards from source material using OpenAI
- 🎹 **MIDI Integration** - Auto program change on song/arrangement selection
- ⚙️ **Settings Menu** - Configurable options (MIDI, themes, etc.)
- 📱 **Responsive UI** - Works on Raspberry Pi and development machines
- 🧪 **Well-Tested** - 31 unit tests, all passing

### 🚧 Planned Features (Phase 3+)

- 📊 Visual MIDI device indicators
- 🎛️ MIDI input routing (play devices from controller)
- 🎵 Built-in arpeggiator and sequencer
- 🎙️ Performance recording and playback
- 🔌 Plugin system for extensions

---

## Documentation

### For Musicians & Performers

- [Getting Started](docs/00-GETTING-STARTED.md) - Installation and first run
- [Features Overview](docs/01-FEATURES.md) - What Battlestations can do
- [Navigation Guide](docs/02-USER-GUIDE/navigation.md) - Keyboard shortcuts and navigation
- [Settings Guide](docs/02-USER-GUIDE/settings.md) - Configure MIDI and UI
- [Color Themes](docs/02-USER-GUIDE/color-themes.md) - Customize appearance

### For Song & Set Creation

- [Master Configuration Schema](docs/MASTER_CONFIG_SCHEMA.md) - Authoritative
  entity semantics, relationships, validation, and schema-drift contract
- [Configuration Structure](CONFIG_STRUCTURE.md) - Directory layout, file organization, loading order
- [Song Format Reference](docs/04-SONG-FORMAT/song-structure.md) - YAML schema and examples
- [Device Configuration](docs/04-SONG-FORMAT/device-configuration.md) - Set up MIDI devices
- [Multi-Instrument Support](docs/05-FEATURES/multi-instrument.md) - Use multiple instruments per song

### For Developers

- [Development Setup](docs/03-DEVELOPMENT/setup.md) - Build environment (Windows WSL, Mac, Linux)
- [Architecture Overview](docs/03-DEVELOPMENT/architecture.md) - Code structure and design
- [Building & Testing](docs/03-DEVELOPMENT/building.md) - Compile, test, deploy

### Project Management

- [Roadmap & Status](docs/07-PROJECT-MANAGEMENT/roadmap.md) - Current phase and future plans
- [Phase Reports](docs/07-PROJECT-MANAGEMENT/) - Detailed phase completion reports

---

## Example Song

Songs are stored in `config/songs/`. Example structure:

```yaml
metadata:
  title: "When You Were Young"
  artist: "The Killers"
  key: "E Minor"
  tempo: 120

arrangement:
  - device_id: "roland-rd700"
    patch_id: "strings"

instrument_patches:
  - device_id: "roland-rd700"
    patch_id: "strings"

structure:
  - section: "Verse"
    chords: "Em D A E"
    lyrics: "She sits with you in the dark"
```

Navigate with `j`/`k` for songs, `h`/`l` for pages within songs.

**Learn more**: [Configuration Structure](CONFIG_STRUCTURE.md)

---

## MIDI Device Support

Connect your synthesizers and have Battlestations automatically send program changes.

Devices are configured in `config/midi-devices.yaml`:

```yaml
# config/midi-devices.yaml
devices:
  - id: roland-rd700
    name: "Roland RD-700"
    channel: 1
    patches:
      strings:
        name: "Strings"
        program: 9
        bank_msb: 87
        bank_lsb: 68
      piano:
        name: "Grand Piano"
        program: 0
        bank_msb: 87
        bank_lsb: 64
```

Enable "auto program change" in settings (Tab), and patches switch automatically as you navigate songs.

**For large patch banks** (e.g., RD-700's 100+ patches), reference external patch bank files:
- Complete RD-700 patch bank: `config/patches/rd-700-main-bank.yaml`

[Full MIDI Setup Guide](docs/04-SONG-FORMAT/device-configuration.md)

---

## Deployment

### Raspberry Pi

Deploy to Raspberry Pi for live performance:

```bash
# From development machine
./deploy.sh mind@10.0.0.56

# On Raspberry Pi
~/target/release/battlestations ~/config/sets/set.yaml
```

[Deployment Guide](docs/06-DEPLOYMENT/build-and-deploy.md)

### Cross-Compilation

Supports:
- **Linux** (x86-64, ARM64)
- **macOS** (Intel, Apple Silicon)
- **Windows** (via WSL2)

---

## Project Status

### Phase Completion

| Phase | Status | Date | Features |
|-------|--------|------|----------|
| **Phase 1** | ✅ Complete | Dec 4 | Core TUI, navigation, themes |
| **Phase 1.5** | ✅ Complete | Dec 4 | Multi-instrument support |
| **Phase 2** | ✅ Complete | Dec 7 | Auto MIDI program changes |
| **Phase 3** | 🚧 Planned | Soon | Visual MIDI indicators |
| **Phase 4** | 🚧 Planned | Later | MIDI input routing |
| **Phase 5** | 🚧 Planned | Later | Arpeggiator, automation |

### Code Quality

- ✅ 31/31 tests passing
- ✅ Formatting compliant
- ✅ Clippy lint clean
- ✅ Release build optimized (4.4MB binary)
- ✅ Performance: <100ms startup, <10ms navigation

---

## Contributing

### Getting Started

1. Install Rust: https://rustup.rs/
2. Clone repo: `git clone https://github.com/KyleLuoma/battlestations.git`
3. Build: `cargo build`
4. Test: `cargo test`
5. Run: `cargo run -- examples/set.yaml`

### Code Style

```bash
cargo fmt --all         # Format code
cargo clippy --all-targets  # Lint check
cargo test              # Run tests
```

### Pull Requests

1. Create a feature branch
2. Make changes (and tests)
3. Ensure all tests pass
4. Submit PR with description

---

## Resources

### Community & Support

- **Issues**: Report bugs on [GitHub Issues](https://github.com/KyleLuoma/battlestations/issues)
- **Discussions**: Ask questions on [GitHub Discussions](https://github.com/KyleLuoma/battlestations/discussions)
- **Documentation**: Browse [full docs](docs/index.md)

### External Resources

- [Rust Documentation](https://doc.rust-lang.org/)
- [Ratatui TUI Framework](https://github.com/ratatui-org/ratatui)
- [MIDI Specification](https://en.wikipedia.org/wiki/MIDI)

---

## License

[License information - add license file]

---

## About

Battlestations started as a tool for musicians performing multi-instrument songs. It combines:
- Real-time song navigation
- MIDI device control
- AI-assisted song preparation
- Performance-focused UX

Built with ❤️ in Rust for reliability, speed, and cross-platform compatibility.

**Latest Update**: Phase 2 Complete (Dec 7, 2024)  
**Next Phase**: Visual MIDI enhancements
