# Battlestations Features

This document provides an overview of all Battlestations features, current and planned.

## ✅ Current Features (Implemented)

### Core Features

#### 🎵 Song Navigation
- Navigate through songs with keyboard shortcuts
- Multiple pages per arrangement
- Multiple sections per page (lyrics, chords, effects, etc.)
- Smooth scrolling with page-aware navigation
- Expandable song cards for detailed view

**Learn more**: [Navigation Guide](02-USER-GUIDE/navigation.md)

#### 📋 Song Management
- YAML-based song format for easy editing
- Support for multiple arrangements per song
- Multiple song entries per set
- Section filtering and views
- Safe-area margins for different terminal sizes

**Learn more**: [Song Structure](04-SONG-FORMAT/song-structure.md)

#### 🎨 UI Customization
- Customizable color themes
- Multiple text colors and styles
- Border and background colors
- Section-specific theming
- ASCII or Unicode border options

**Learn more**: [Color Themes](02-USER-GUIDE/color-themes.md)

#### ⚙️ Settings System
- User settings persist to config file
- Settings menu within the app
- Per-feature toggle switches
- Located at: `~/.config/battlestations/settings.yaml`

**Learn more**: [Settings Guide](02-USER-GUIDE/settings.md)

#### 🤖 AI-Assisted Generation
- Generate song cards from source material
- OpenAI-compatible API support
- Customizable performance notes
- Multi-page card generation
- Generated cards added to set automatically

**Learn more**: [AI Generation](02-USER-GUIDE/ai-generation.md)

---

### MIDI Features (Phase 1-2 ✅)

#### 🎹 MIDI Device Support
- Define MIDI devices in configuration
- Multiple devices supported
- Per-device patch/program definitions
- Bank select support (optional)
- Channel-based routing

**Learn more**: [MIDI Devices](04-SONG-FORMAT/device-configuration.md)

#### 🎼 Multi-Instrument Arrangements
- Multiple instruments per song
- Instrument color coding for visual reference
- Section-aware instrument switching
- Instrument metadata (name, color, MIDI device)
- Per-section instrument specification

**Learn more**: [Multi-Instrument Support](05-FEATURES/multi-instrument.md)

#### 🔄 Auto Program Changes (Phase 2 ✅)
- Automatic MIDI program changes on song navigation
- Smart change detection (only when device changes)
- Patch auto-loading from device configuration
- User-configurable via settings toggle
- Graceful degradation for missing configs

**Learn more**: [Auto Program Changes](05-FEATURES/midi-program-changes.md)

---

### Visual Features

#### 📄 Two-Column View
- Side-by-side page layout
- Preview of content below
- Useful for wide terminals
- Improves navigation on large screens

**Learn more**: [Two-Column View](05-FEATURES/two-column-view.md)

#### 🎨 Instrument Color Legends
- Visual indicator of active instruments
- Color-coded section content
- Matches handwritten notation style
- Customizable per performance

**Learn more**: [Instrument Colors](05-FEATURES/instrument-colors.md)

#### 📺 Section-Aware Scrolling
- Smart page navigation between sections
- Sections stay at top of screen when scrolling
- Prevents mid-section splits
- Smooth navigation experience

**Learn more**: [Navigation Guide](02-USER-GUIDE/navigation.md)

---

## 🚧 Planned Features

### Phase 3: Visual Enhancements (In Planning)
- Display active MIDI device in UI
- Show current patch name in header
- Instrument indicator in status bar
- UI improvements for large displays

### Phase 4: MIDI Input Routing (Planned)
- Route controller/keyboard input to selected device
- Multi-channel note routing
- Dynamic device switching during performance
- Record MIDI input for playback

### Phase 5: Advanced Features (Planned)
- Built-in arpeggiator
- Automation recording and playback
- Macro/preset support
- Performance statistics and monitoring

---

## 🔧 Configuration & Customization

### Song YAML
- Define arrangements, pages, sections
- Instrument mappings per section
- MIDI device routing
- Multiple pages with custom layouts

**Learn more**: [Song Structure](04-SONG-FORMAT/song-structure.md)

### MIDI Device Configuration
- Device names and MIDI channels
- Patch definitions (program numbers)
- Bank information (optional)
- Multiple devices per performance

**Learn more**: [MIDI Devices](04-SONG-FORMAT/device-configuration.md)

### Theme Configuration
- UI colors and styles
- Section-specific theming
- Hex or named colors
- Border and background customization

**Learn more**: [Themes](04-SONG-FORMAT/theme-format.md)

### Settings
- Auto program change toggle
- Future: Performance preferences
- Future: Display options
- Located in: `~/.config/battlestations/settings.yaml`

**Learn more**: [Settings Guide](02-USER-GUIDE/settings.md)

---

## 🎯 Use Cases

### Solo Performer
- Single instrument, single arrangement
- Use themes for visual organization
- Navigate with keyboard shortcuts
- Generate new arrangements with AI

### Band/Ensemble
- Multiple instruments per song
- Color-coded instrument sections
- MIDI device mapping for each instrument
- Settings to toggle auto program changes

### Studio Production
- Detailed chord charts and effects
- Multiple arrangements per song
- AI-assisted documentation
- Export to other formats (future)

### Learning/Practice
- Reference materials (tabs, scales, etc.)
- Multiple views for different focus areas
- Color themes for learning styles
- Settings to customize display

---

## 📊 Feature Matrix

| Feature | Phase | Status | Notes |
|---------|-------|--------|-------|
| Song navigation | 1 | ✅ Complete | Keyboard shortcuts |
| Song YAML format | 1 | ✅ Complete | Schema version 1 |
| UI themes | 1 | ✅ Complete | Customizable colors |
| AI generation | 1 | ✅ Complete | OpenAI-compatible |
| Settings system | 1.5 | ✅ Complete | Persistent config |
| Multi-instrument | 1.5 | ✅ Complete | Per-section instruments |
| Instrument colors | 1.5 | ✅ Complete | Visual indicators |
| MIDI devices | 1.5 | ✅ Complete | Device definitions |
| Auto program changes | 2 | ✅ Complete | Smart change detection |
| Two-column view | 1.5 | ✅ Complete | Wide terminal support |
| Section-aware scroll | 2 | ✅ Complete | Smart navigation |
| UI device display | 3 | 🚧 Planned | Show active device |
| MIDI input routing | 4 | 🚧 Planned | Controller input |
| Arpeggiator | 5 | 🚧 Planned | Built-in note gen |
| Automation | 5 | 🚧 Planned | Record/playback |
| Macros/Presets | 5 | 🚧 Planned | Performance sets |

---

## 🔒 Limitations (By Design)

- **No mouse support** (yet) - Keyboard-driven by design
- **Text only** (yet) - No audio/MIDI playback visualization
- **Config files only** (yet) - No in-app editor for songs
- **Linux/macOS/WSL** - No native Windows support yet

---

## 🚀 Getting Started with Features

### Essential Features
1. Start with [Getting Started](00-GETTING-STARTED.md)
2. Learn [Navigation](02-USER-GUIDE/navigation.md)
3. Create your [first song](04-SONG-FORMAT/song-structure.md)

### MIDI Features (optional)
1. Set up [MIDI devices](04-SONG-FORMAT/device-configuration.md)
2. Add [instrument mappings](05-FEATURES/multi-instrument.md)
3. Enable [auto program changes](05-FEATURES/midi-program-changes.md)

### Advanced Features
1. Customize [UI themes](02-USER-GUIDE/color-themes.md)
2. Use [AI generation](02-USER-GUIDE/ai-generation.md)
3. Deploy to [Raspberry Pi](06-DEPLOYMENT/raspberry-pi.md)

---

## 📞 Feature Support

For detailed information about any feature, see the [documentation index](index.md).

For feature requests or bug reports, visit the [GitHub repository](https://github.com/KyleLuoma/battlestations).

---

**Last Updated**: 2024-12-07  
**Current Phase**: 2 (Auto Program Changes)
