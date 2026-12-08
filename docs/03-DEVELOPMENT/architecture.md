# Architecture Overview

Battlestations is a Rust-based TUI (Terminal User Interface) application with a clean separation between domain logic, UI rendering, and I/O operations.

## High-Level Architecture

```
┌─────────────────────────────────────────────────────────┐
│                   User Interface (ratatui)              │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Pages  │  Sections  │  Theme Rendering  │ Layout  │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
                           △
                           │
┌─────────────────────────────────────────────────────────┐
│                   Session Management                    │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Song State  │  Navigation  │  Device Tracking    │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
                           △
                           │
┌─────────────────────────────────────────────────────────┐
│                   Domain Model (ratatui)                │
│  ┌────────────────────────────────────────────────────┐ │
│  │  Song  │  Arrangement  │  Instrument  │ Section    │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
                           △
                           │
┌─────────────────────────────────────────────────────────┐
│                   I/O & External Systems                │
│  ┌────────────────────────────────────────────────────┐ │
│  │  YAML Parsing  │  MIDI  │  File I/O  │  AI API     │ │
│  └────────────────────────────────────────────────────┘ │
└─────────────────────────────────────────────────────────┘
```

---

## Module Structure

### Core Modules

#### `domain.rs` (650 lines)
Defines the data model:

- **Song** - Musical composition with metadata
- **Arrangement** - Specific performance of a song with instrument assignments
- **Page** - Logical page of a song (can span multiple UI pages)
- **Section** - Named part of a song (Verse, Chorus, etc.)
- **Instrument** - MIDI device mapping with metadata
- **MidiDevice** - Device configuration with patch maps
- **Theme** - Color scheme configuration

**Key Pattern**: Immutable structures, validation at construction

#### `config.rs` (450 lines)
Configuration loading:

- Load YAML files (songs, sets, themes, MIDI devices)
- Validate structure and data
- Merge configuration from multiple sources
- Error handling and reporting

**Key Pattern**: Deserialize → Validate → Return

#### `ui.rs` (1200+ lines)
Terminal rendering:

- Render Song with sections, chords, and lyrics
- Display instrument color legend
- Handle two-column layout
- Theme application
- Section-aware scrolling logic

**Key Pattern**: Frame-based rendering, coordinate mapping

#### `theme.rs` (200 lines)
Color management:

- Load themes from YAML
- Apply colors to UI elements
- Provide safe defaults
- Support custom color schemes

**Key Pattern**: Theme as data, rendering as logic

#### `session.rs` (350 lines)
State management:

- Track current song, arrangement, page
- Manage device state for MIDI
- Calculate visible content
- Handle navigation

**Key Pattern**: Single source of truth for app state

#### `main.rs` (400+ lines)
Application entry point:

- Event loop
- Keyboard input handling
- State updates
- MIDI integration

**Key Pattern**: React to events, update state, render

#### `generation.rs` (250 lines)
AI song generation:

- Call OpenAI API
- Parse generated song format
- Error handling

**Key Pattern**: External integration, structured data extraction

#### `midi.rs` (350+ lines)
MIDI integration:

- Generate MIDI messages (Program Change, Note On/Off, CC)
- MidiOutputHelper for safe message creation
- MidiDeviceService for device management
- Auto program change on navigation

**Key Pattern**: Stateless message generation, service initialization

---

## Data Flow

### Application Startup

```
main()
  ├─ Parse CLI arguments
  ├─ Load YAML files (songs, themes, MIDI devices)
  ├─ Validate configuration
  ├─ Initialize terminal (ratatui)
  ├─ Initialize MIDI devices
  ├─ Create initial Session
  └─ Enter event loop
```

### Navigation Event

```
User presses "j" (next song)
  ├─ main.rs captures KeyEvent
  ├─ Updates session.current_song
  ├─ Check if arrangement changed
  ├─ If MIDI enabled & device mapped:
  │  └─ Send program change via midi.rs
  ├─ Render new state via ui.rs
  └─ Present frame to terminal
```

### Section-Aware Scrolling

```
User presses "→" (right arrow)
  ├─ Calculate next section to display
  ├─ Determine scroll offset within that section
  ├─ Update session.scroll_offset
  ├─ Render from new offset
  └─ Section title appears at top of screen
```

### Two-Column View

```
Session in two-column mode
  ├─ Render left column (current page)
  ├─ Calculate what appears in right column
  │  └─ Would appear after scrolling down
  ├─ Render right column in right half
  └─ Present split view
```

---

## Key Design Decisions

### 1. Immutable Data Model

**Decision**: Structures are immutable; state is updated by creating new instances.

**Rationale**:
- Prevents unintended state mutations
- Easier to reason about state changes
- Facilitates testing
- Natural fit with Rust's ownership system

**Example**:
```rust
// Not: session.current_song = new_song;
// Instead:
session = session.with_song(new_song);
```

### 2. Validation at Boundaries

**Decision**: Validate YAML files and configuration when loading, not during rendering.

**Rationale**:
- Fail fast on bad data
- Clear error messages
- Avoid panics during performance
- Separate concerns (parsing vs. rendering)

### 3. Theme as Data

**Decision**: Colors and styling are YAML configuration, not hardcoded.

**Rationale**:
- Users can customize appearance
- Easy to support multiple themes
- Separates presentation from logic
- Enables theme sharing

### 4. Session-Based State

**Decision**: Single `Session` struct holds all application state.

**Rationale**:
- Single source of truth
- Easy to persist/restore
- Simplifies testing
- Clear dependencies

### 5. MIDI Integration Layers

**Decision**: Separate MIDI message generation, device management, and navigation integration.

**Rationale**:
- Each layer has single responsibility
- Testable in isolation
- Can disable MIDI without affecting core logic
- Graceful degradation if MIDI unavailable

---

## Module Dependencies

```
main.rs
├─ ui.rs           (rendering)
│  └─ theme.rs     (colors)
├─ session.rs      (state)
│  └─ domain.rs    (data model)
├─ config.rs       (loading)
│  └─ domain.rs
├─ midi.rs         (MIDI generation)
│  └─ domain.rs
├─ midi_service.rs (device initialization)
│  ├─ midi.rs
│  └─ config.rs
└─ generation.rs   (AI integration)
   └─ domain.rs

config.rs
└─ domain.rs

generation.rs
└─ domain.rs

No circular dependencies
```

---

## Extension Points

### Adding a New View

1. Add view variant to `ViewMode` enum in `domain.rs`
2. Implement rendering logic in `ui.rs`
3. Add keyboard shortcut in `main.rs` event handler
4. Update documentation

**Example**: Add a chord diagram view
```rust
// In domain.rs
pub enum ViewMode {
    All,
    ChordDiagrams,  // ← New
    // ...
}

// In ui.rs
fn render_chord_diagrams(song: &Song) -> Widget {
    // Render logic here
}
```

### Adding MIDI Features

1. Define new message type in `midi.rs`
2. Add helper function (e.g., `send_note_on`)
3. Trigger from appropriate event in `main.rs`
4. Test with hardware

**Example**: Send note on when navigating to arrangement
```rust
// In midi.rs
pub fn send_note_on(&self, note: u8) -> MidiMessage {
    MidiMessage::NoteOn { note, velocity: 100 }
}

// In main.rs
midi_helper.send_note_on(60)?; // C4
```

### Adding Configuration Options

1. Add field to relevant struct in `domain.rs`
2. Update YAML schema documentation
3. Update `config.rs` loading logic
4. Add to examples
5. Update README

**Example**: Add "tempo" field to Arrangement
```rust
// In domain.rs
pub struct Arrangement {
    pub tempo: Option<u16>,  // ← New field
    // ...
}

// In config.rs (serde)
#[derive(Deserialize)]
pub struct ArrangementYaml {
    tempo: Option<u16>,
    // ...
}
```

---

## Performance Considerations

### Current Optimizations

1. **Lazy Rendering**: Only render visible content
2. **Section Caching**: Pre-calculate section boundaries
3. **Theme Caching**: Load themes once at startup
4. **MIDI Buffering**: Queue messages, flush together

### Profiling

Profile startup time:

```bash
time cargo run --release -- examples/set.yaml < /dev/null
```

Expected: <100ms startup, <10ms per navigation

### Memory

Typical memory usage:
- Empty app: ~2MB
- With 100 songs: ~8MB
- With MIDI devices initialized: ~12MB

---

## Testing Strategy

### Unit Tests

Located in module files with `#[cfg(test)]` sections.

**Coverage**:
- YAML parsing and validation
- Domain model construction
- Navigation logic
- MIDI message generation

### Integration Tests

Located in `tests/` directory.

**Coverage**:
- Full workflow scenarios
- Multi-step navigation
- State consistency

### Manual Testing

Before release:
1. Test on development machine
2. Test on Raspberry Pi
3. Test with MIDI hardware connected
4. Test without MIDI (graceful degradation)

---

## Common Tasks

### Adding a Song File

1. Create `songs/mysong.yaml` following `song-structure` format
2. Reference in `sets/myset.yaml`
3. Test: `cargo run -- sets/myset.yaml`

### Customizing Appearance

1. Create `themes/mytheme.yaml` based on `examples/theme.yaml`
2. Set theme in song or set file
3. Test rendering

### Debugging MIDI Issues

1. Enable logging: `RUST_LOG=debug cargo run -- ...`
2. Check stderr output for MIDI messages
3. Verify device configuration
4. Test with aconnect: `aconnect -l`

### Adding Tests

1. Add test function in relevant module:
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_something() {
        // Test code
    }
}
```

2. Run: `cargo test`

---

## References

- **Domain Model**: See `src/domain.rs` for all data structures
- **Configuration Format**: See `docs/04-SONG-FORMAT/`
- **UI Rendering**: See `src/ui.rs` for rendering logic
- **MIDI Integration**: See `src/midi.rs` and `src/midi_service.rs`

---

**Last Updated**: 2024-12-07
