# Battlestations Documentation

Welcome to the Battlestations documentation! This is a Rust TUI application for navigating song arrangements with optional MIDI integration and AI-assisted song generation.

## 🚀 Quick Start

**New to Battlestations?** Start here:
- [Getting Started](00-GETTING-STARTED.md) - Installation, first run, basic navigation
- [Features Overview](01-FEATURES.md) - What Battlestations can do

## 📚 Documentation by Audience

### For Musicians & Performers
- [User Guide - Navigation](02-USER-GUIDE/navigation.md) - How to navigate songs
- [Settings Guide](02-USER-GUIDE/settings.md) - Configure the application
- [AI Song Generation](02-USER-GUIDE/ai-generation.md) - Generate song cards with AI
- [Color Themes](02-USER-GUIDE/color-themes.md) - Customize the UI appearance
- [Troubleshooting](02-USER-GUIDE/troubleshooting.md) - FAQ and common issues

### For Developers & Contributors
- [Architecture](03-DEVELOPMENT/architecture.md) - Code structure and design
- [Development Setup](03-DEVELOPMENT/setup.md) - Setting up dev environment
- [Build Guide](03-DEVELOPMENT/building.md) - Compiling and testing
- [Testing](03-DEVELOPMENT/testing.md) - Running tests and quality checks
- [Contributing](03-DEVELOPMENT/contributing.md) - How to contribute

### For Configuration & YAML Format
- [Song Structure](04-SONG-FORMAT/song-structure.md) - Complete song YAML schema reference
- [MIDI Integration Guide](04-SONG-FORMAT/midi-integration-guide.md) - **START HERE: How songs connect to MIDI program changes**
- [Multi-Instrument MIDI Configuration](04-SONG-FORMAT/multi-instrument-midi-configuration.md) - **NEW: Per-instrument patch configuration design & examples**
- [MIDI Connection Diagram](04-SONG-FORMAT/midi-connection-diagram.md) - Visual flow diagrams and debugging
- [MIDI Devices](04-SONG-FORMAT/device-configuration.md) - Device definitions and patch mapping
- [MIDI Quick Reference](04-SONG-FORMAT/MIDI-QUICK-REFERENCE.md) - Cheat sheet and templates
- [Arrangements](04-SONG-FORMAT/arrangement-format.md) - Arrangement configuration
- [Themes](04-SONG-FORMAT/theme-format.md) - Theme YAML format

### For Feature Details
- [Multi-Instrument Support](05-FEATURES/multi-instrument.md) - Multiple instruments in one song
- [MIDI Integration](05-FEATURES/midi-overview.md) - MIDI features overview
- [Auto Program Changes](05-FEATURES/midi-program-changes.md) - Automatic patch switching (Phase 2)
- [Two-Column View](05-FEATURES/two-column-view.md) - Side-by-side page layout
- [Instrument Colors](05-FEATURES/instrument-colors.md) - Color-coded instruments
- [Settings System](05-FEATURES/settings-system.md) - Settings infrastructure

### For Deployment & Operations
- [Build & Deploy](06-DEPLOYMENT/build-and-deploy.md) - Compilation and deployment
- [Raspberry Pi Setup](06-DEPLOYMENT/raspberry-pi.md) - Pi-specific configuration
- [Hardware Setup](06-DEPLOYMENT/hardware-setup.md) - MIDI hardware connections
- [Performance Tuning](06-DEPLOYMENT/performance-tuning.md) - Optimization tips

### For Project Management
- [Roadmap](07-PROJECT-MANAGEMENT/roadmap.md) - Feature roadmap and phases
- [Phase 1 Report](07-PROJECT-MANAGEMENT/phase-1.md) - Foundation & UI
- [Phase 1.5 Report](07-PROJECT-MANAGEMENT/phase-1-5.md) - Multi-instrument support
- [Phase 2 Report](07-PROJECT-MANAGEMENT/phase-2.md) - Auto program changes
- [Phase 3+ Planning](07-PROJECT-MANAGEMENT/phase-3-and-beyond.md) - Future features

---

## 🗂️ Documentation Structure

```
docs/
├── index.md                              ← You are here
├── 00-GETTING-STARTED.md                 Quick start guide
├── 01-FEATURES.md                        Feature overview
├── 02-USER-GUIDE/                        End-user documentation
│   ├── navigation.md
│   ├── settings.md
│   ├── ai-generation.md
│   ├── color-themes.md
│   └── troubleshooting.md
├── 03-DEVELOPMENT/                       Developer documentation
│   ├── architecture.md
│   ├── setup.md
│   ├── building.md
│   ├── testing.md
│   └── contributing.md
├── 04-SONG-FORMAT/                       YAML and format specs
│   ├── song-structure.md
│   ├── midi-integration-guide.md
│   ├── multi-instrument-midi-configuration.md   ← NEW
│   ├── midi-connection-diagram.md
│   ├── midi-devices.yaml reference
│   ├── MIDI-QUICK-REFERENCE.md
│   ├── arrangement-format.md
│   └── theme-format.md
├── 05-FEATURES/                          Feature deep dives
│   ├── multi-instrument.md
│   ├── midi-overview.md
│   ├── midi-program-changes.md
│   ├── two-column-view.md
│   ├── instrument-colors.md
│   └── settings-system.md
├── 06-DEPLOYMENT/                        Deployment & operations
│   ├── build-and-deploy.md
│   ├── raspberry-pi.md
│   ├── hardware-setup.md
│   └── performance-tuning.md
└── 07-PROJECT-MANAGEMENT/                Project & planning
    ├── roadmap.md
    ├── phase-1.md
    ├── phase-1-5.md
    ├── phase-2.md
    └── phase-3-and-beyond.md
```

---

## 🎯 Find What You Need

### I want to...

**...get started quickly**
→ Read [Getting Started](00-GETTING-STARTED.md)

**...learn how to navigate songs**
→ Read [Navigation Guide](02-USER-GUIDE/navigation.md)

**...create or edit song files**
→ Read [Song Structure](04-SONG-FORMAT/song-structure.md)

**...set up MIDI hardware**
→ Read [Hardware Setup](06-DEPLOYMENT/hardware-setup.md)

**...understand the codebase**
→ Read [Architecture](03-DEVELOPMENT/architecture.md)

**...see what's planned**
→ Read [Roadmap](07-PROJECT-MANAGEMENT/roadmap.md)

**...deploy to Raspberry Pi**
→ Read [Pi Setup](06-DEPLOYMENT/raspberry-pi.md)

**...configure MIDI devices**
→ Read [MIDI Devices](04-SONG-FORMAT/device-configuration.md)

**...understand multi-instrument songs**
→ Read [Multi-Instrument](05-FEATURES/multi-instrument.md)

**...troubleshoot problems**
→ Read [Troubleshooting](02-USER-GUIDE/troubleshooting.md)

---

## 📊 Project Status

**Current Version**: Phase 2 Complete ✅
- ✅ Phase 1: Foundation & UI
- ✅ Phase 1.5: Multi-instrument support
- ✅ Phase 2: Auto program changes (MIDI)
- ⏳ Phase 3: Visual enhancements
- ⏳ Phase 4: MIDI input routing
- ⏳ Phase 5: Advanced features (arpeggiator)

**Tests**: 31/31 passing  
**Code Quality**: Production-ready  
**Documentation**: Comprehensive  

For detailed phase reports, see [Project Management](07-PROJECT-MANAGEMENT/).

---

## 🔗 External Resources

- **GitHub Repository**: [KyleLuoma/battlestations](https://github.com/KyleLuoma/battlestations)
- **Examples**: See `examples/` directory for working YAML files
- **Source Code**: See `src/` directory for Rust implementation

---

## 📞 Quick Reference

| Task | Location |
|------|----------|
| Run the app | [Getting Started](00-GETTING-STARTED.md) |
| Song keyboard shortcuts | [Navigation](02-USER-GUIDE/navigation.md) |
| Song YAML format | [Song Structure](04-SONG-FORMAT/song-structure.md) |
| MIDI setup | [Hardware Setup](06-DEPLOYMENT/hardware-setup.md) |
| Development | [Dev Setup](03-DEVELOPMENT/setup.md) |
| Phase progress | [Roadmap](07-PROJECT-MANAGEMENT/roadmap.md) |

---

**Last Updated**: 2024-12-07  
**Status**: Phase 2 Complete, Documentation Reorganized
