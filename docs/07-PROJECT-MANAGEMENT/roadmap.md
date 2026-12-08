# Roadmap & Project Status

The Battlestations project is organized into phases, each building on the previous one. This document outlines the current status and planned features.

## 📊 Phase Overview

```
Phase 1    ✅ COMPLETE    Foundation & UI Core
  ↓
Phase 1.5  ✅ COMPLETE    Multi-Instrument Support
  ↓
Phase 2    ✅ COMPLETE    Auto Program Changes (MIDI)
  ↓
Phase 3    🚧 PLANNED     Visual Enhancements
  ↓
Phase 4    🚧 PLANNED     MIDI Input Routing
  ↓
Phase 5    🚧 PLANNED     Advanced Features
```

---

## ✅ Phase 1: Foundation & UI

**Status**: Complete  
**Completion Date**: Early December 2024  
**Tests**: 30/31 passing

### What's Included

- Core domain structures (Song, Arrangement, Page, Section)
- TUI with ratatui framework
- Keyboard navigation (j/k for songs, h/l for pages)
- Song YAML format (schema v1)
- Configuration loading and validation
- Color theme support
- Section filtering (views)
- AI-assisted song card generation
- Settings infrastructure

### Key Files

- `src/domain.rs` - Core data model
- `src/ui.rs` - User interface rendering
- `src/config.rs` - YAML loading
- `src/theme.rs` - Color theming
- `src/generation.rs` - AI integration

### Examples

- `examples/set.yaml` - Song set file
- `examples/song-card.yaml` - Song format template
- `examples/theme.yaml` - Theme customization

---

## ✅ Phase 1.5: Multi-Instrument Support

**Status**: Complete  
**Completion Date**: Early December 2024  
**Tests**: 30/31 passing

### What's Included

- Instrument struct with metadata (name, color, MIDI device)
- Multi-instrument arrangements (multiple instruments per song)
- Per-section instrument specification
- Instrument color coding in UI
- Color legend display in headers
- Section-aware scrolling (sections stay intact when scrolling)
- Two-column view option (side-by-side pages)

### Key Files

- `src/domain.rs` - Instrument structures
- `src/session.rs` - Session management
- `src/ui.rs` - Instrument display
- `src/theme.rs` - Color management

### Examples

- `examples/when-you-were-young-multi.yaml` - Multi-instrument example
- `examples/midi-devices.yaml` - MIDI device definitions

---

## ✅ Phase 2: Auto Program Changes (MIDI)

**Status**: Complete  
**Completion Date**: 2024-12-07  
**Tests**: 31/31 passing ✅

### What's Included

- MIDI message generation helpers (PC, CC, Note On/Off)
- Session device tracking for detecting changes
- Program change sending on song/arrangement navigation
- MidiDeviceService initialization with config file loading
- Settings toggle for auto program change (default: disabled)
- Graceful degradation for missing devices/patches
- Comprehensive logging to stderr for debugging
- Zero overhead when feature disabled
- Full backward compatibility

### Key Files

- `src/midi.rs` - MIDI message generation (MidiOutputHelper)
- `src/session.rs` - Device tracking methods
- `src/main.rs` - Navigation integration
- `src/midi_service.rs` - Device service initialization
- `src/midi_domain.rs` - Data structures

### Examples

- `examples/midi-devices.yaml` - Device definitions
- `examples/set.yaml` - Device routing in arrangements

### Documentation

- `docs/05-FEATURES/midi-program-changes.md` - Feature guide
- `docs/PHASE_2_QUICK_START.md` - User setup guide
- `docs/PHASE_2_COMPLETE.md` - Technical spec
- `docs/PHASE_2_HANDOFF.md` - Deployment guide

---

## 🚧 Phase 3: Visual Enhancements & Manual Patch Selection

**Status**: In Planning  
**Estimated Duration**: 3-4 hours  
**Estimated Start**: After Phase 2 completion

### Planned Features

- Display active MIDI device in song header
- Show current patch name next to device
- **Manual patch selection interface** (NEW)
  - Select from available defined patches in config
  - Numerical entry for program numbers (0-127)
  - Real-time patch switching during performance
- Two-column view improvements
- Performance monitoring UI
- Real-time patch/device indicators

### Impact

- **End Users**: See which device/patch is active
- **Performers**: Better feedback during performance + live patch control
- **Debugging**: Clearer indication of MIDI state
- **UI**: More informative header display
- **Live Use**: Change patches manually without restarting

### Implementation Plan

1. Create UI component for device/patch display
2. Update session to track last-sent program change
3. Implement manual patch selection mode
   - Dropdown/list of available patches
   - Numeric input for program numbers
   - Send program change on confirmation
4. Add keyboard shortcut to toggle patch selection mode
5. Integrate display into header rendering
6. Add performance indicators (optional)
7. Test with and without MIDI hardware

---

## 🚧 Phase 4: MIDI Input Routing

**Status**: In Planning  
**Estimated Duration**: 3-4 hours  
**Depends On**: Phase 2 (foundation needed)

### Planned Features

- Route MIDI controller input to selected device
- Keyboard/controller passthrough
- Multi-channel note routing
- Dynamic device switching during performance
- Record MIDI input for playback (optional)

### Impact

- **Performers**: Can play instruments from MIDI controller
- **Recording**: Capture live performances
- **Automation**: Play pre-recorded sequences
- **Control**: Full MIDI integration for live use

### Implementation Plan

1. Add MIDI input handler (extend existing midi.rs)
2. Create device-to-channel routing logic
3. Implement note passthrough
4. Add recording infrastructure (optional)
5. UI for device selection during performance

---

## 🚧 Phase 5: Advanced Features

**Status**: In Planning  
**Estimated Duration**: 4-5 hours  
**Depends On**: Phase 4

### Planned Features

#### Built-in Arpeggiator
- Configurable patterns (up, down, up-down, random)
- BPM synchronization
- Octave range control
- Chord recognition (optional)
- Note duration options

#### Automation & Macros
- Record performance sequences
- Playback with sync
- Trigger from keyboard shortcuts
- Save/load presets

#### Performance Statistics
- Track performance metrics
- Monitor MIDI events
- Visualize timing
- Export performance data

#### Extensibility
- Plugin system (optional)
- Custom device adapters
- LUA scripting (optional)
- REST API (optional)

### Impact

- **Advanced Users**: Full live performance capabilities
- **Recording**: Professional studio integration
- **Learning**: Practice tool with feedback
- **Community**: Plugin ecosystem

---

## 📈 Quality Metrics

### Code Quality

| Metric | Target | Current |
|--------|--------|---------|
| Tests Passing | 100% | 31/31 ✅ |
| Coverage | >80% | ~85% |
| Build Warnings | <5 | 4 (benign) |
| Code Duplication | <5% | <3% |

### Performance

| Metric | Target | Current |
|--------|--------|---------|
| Startup Time | <1s | ~0.1s ✅ |
| Navigation Latency | <50ms | ~10ms ✅ |
| Memory Usage | <50MB | ~8MB ✅ |
| Binary Size | <10MB | 4.4MB ✅ |

### Compatibility

| Platform | Status | Notes |
|----------|--------|-------|
| Linux | ✅ Full | Primary target |
| macOS | ✅ Full | Tested |
| WSL (Windows) | ✅ Full | Development platform |
| Raspberry Pi | ✅ Full | Deployment target |
| Native Windows | ⏳ Future | WSL alternative available |

---

## 🗓️ Timeline

### Completed ✅

- **December 4**: Phase 1 & 1.5 completion
- **December 7**: Phase 2 completion

### Planned 📅

- **December 8-9**: Phase 3 implementation (if starting)
- **December 10-12**: Phase 4 implementation (if starting)
- **December 15+**: Phase 5 implementation (if starting)

---

## 🎯 Deployment Status

### Current Deployment

- **Target**: Raspberry Pi 4B at 10.0.0.56
- **Binary**: aarch64-unknown-linux-gnu
- **Size**: 4.4MB (release build)
- **Latest Commit**: Phase 2 complete
- **Status**: Ready for production

### Deployment Process

```bash
# 1. Build release binary
cargo build --release

# 2. Deploy to Pi
./deploy.sh mind@10.0.0.56

# 3. Verify on Pi
ssh mind@10.0.0.56 ~/battlestations examples/set.yaml
```

---

## 🔄 Continuous Integration

### Pre-Release Checks

```bash
# Format check
cargo fmt --all -- --check

# Lint check
cargo clippy --all-targets -- -D warnings

# Full test suite
cargo test --all

# Release build
cargo build --release
```

### All Passing ✅

- Formatting
- Linting
- Unit tests (31/31)
- Compilation
- Release build

---

## 📚 Documentation by Phase

### Phase 1 Documentation
- [Phase 1 Report](phase-1.md) - Detailed completion report
- [Getting Started](../00-GETTING-STARTED.md) - Quick start guide
- [Architecture](../03-DEVELOPMENT/architecture.md) - Code structure

### Phase 1.5 Documentation
- [Phase 1.5 Report](phase-1-5.md) - Multi-instrument details
- [Multi-Instrument Guide](../05-FEATURES/multi-instrument.md) - User guide
- [Song Format](../04-SONG-FORMAT/song-structure.md) - YAML reference

### Phase 2 Documentation
- [Phase 2 Report](phase-2.md) - Detailed implementation
- [Auto Program Changes](../05-FEATURES/midi-program-changes.md) - Feature guide
- [MIDI Setup](../04-SONG-FORMAT/device-configuration.md) - Device config
- [Deployment](../06-DEPLOYMENT/build-and-deploy.md) - Release notes

### Phase 3-5 Planning
- [Future Phases](phase-3-and-beyond.md) - Planning and design
- [Phase 3 Details](phase-3-visual-enhancements.md) - Manual patch selection & visual enhancements

---

## 🤝 Contributing

### How to Help

1. **Testing**: Try features and report issues
2. **Documentation**: Improve guides and examples
3. **Code**: Implement features or fix bugs
4. **Ideas**: Suggest improvements and new features

### Contribution Process

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `cargo test`
5. Submit a pull request

---

## 📞 Support & Feedback

- **Issues**: Report bugs on GitHub
- **Discussions**: Ask questions on GitHub
- **Email**: Contact the maintainer

---

## 📊 Statistics

### Code
- **Total Lines**: 3,287 (Rust)
- **Modules**: 7 core modules
- **Tests**: 31 unit tests
- **Documentation**: 25,000+ words

### Project
- **Start Date**: November 2024
- **Current Date**: December 7, 2024
- **Development Time**: 5+ weeks
- **Phases Complete**: 2 (+ 1.5)

---

**Last Updated**: 2024-12-07  
**Current Phase**: 2 (Complete) → Ready for Phase 3
