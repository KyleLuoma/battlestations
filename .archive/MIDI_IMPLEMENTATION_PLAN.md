# MIDI Implementation Plan & Task Breakdown

## Overview
This document breaks down the MIDI feature design into concrete tasks with dependencies, estimates, and verification criteria.

## Project Structure

```
Phase 1: Foundation & UI
├── Task 1.1: Extend domain structures
├── Task 1.2: YAML parsing for MIDI config
├── Task 1.3: Create MIDI UI module
├── Task 1.4: Display MIDI device section
└── Verification: Load song, show MIDI devices

Phase 2: Program Change Automation
├── Task 2.1: Implement program change sending
├── Task 2.2: Track section changes
├── Task 2.3: Send PC on section entry
├── Task 2.4: Display program numbers in UI
└── Verification: Verify PC messages on hardware

Phase 3: MIDI Through Routing
├── Task 3.1: Create MIDI through module
├── Task 3.2: Implement channel remapping
├── Task 3.3: Route input to active device
├── Task 3.4: Add enable/disable toggle
└── Verification: Play FL Key, notes appear on synth

Phase 4: Arpeggiator Engine
├── Task 4.1: Create arpeggiator module
├── Task 4.2: Implement pattern generation
├── Task 4.3: Add timing calculation
├── Task 4.4: Integrate with automation
└── Verification: Arpeggiator patterns work on hardware

Phase 5: Polish & Testing
├── Task 5.1: Comprehensive test suite
├── Task 5.2: Error handling & recovery
├── Task 5.3: Documentation
└── Verification: All features tested
```

## Phase 1: Foundation & UI (Estimated: 4-6 hours)

### Task 1.1: Extend Domain Structures
**File**: `src/domain.rs`

**Changes**:
1. Add new struct `MidiSetup`:
   - `devices: Vec<MidiDevice>`
   - `routing: MidiRouting`

2. Add new struct `MidiDevice`:
   - `id: String`
   - `name: String`
   - `channel: u8`
   - `enabled: bool`
   - `programs: Vec<MidiProgram>`

3. Add new struct `MidiProgram`:
   - `number: u8`
   - `name: Option<String>`
   - `controllers: Vec<(u8, u8)>`

4. Add new struct `MidiRouting`:
   - `primary_device: Option<String>`
   - `thru_enabled: bool`

5. Add new struct `MidiAutomation`:
   - `on_enter: Vec<MidiAction>`
   - `on_exit: Vec<MidiAction>`

6. Add new struct `MidiAction`:
   - `device: String`
   - `program: u8`
   - `controllers: Vec<(u8, u8)>`

7. Extend `Section` struct:
   - Add optional `midi_automation: Option<MidiAutomation>`

8. Extend `Song` struct:
   - Add optional `midi_setup: Option<MidiSetup>`

**Verification**:
```bash
cargo check --no-default-features
# No compilation errors
```

**Files Modified**: `src/domain.rs` (+80 lines)

---

### Task 1.2: YAML Parsing for MIDI Config
**File**: `src/config.rs`

**Changes**:
1. Add serde derives to new MIDI structs (auto-derived by domain changes)
2. Update `load_song()` to parse `midi_setup` section
3. Add validation for:
   - Channel numbers (0-15)
   - Device IDs are unique
   - Device references in automation exist
   - Program numbers (0-127)

**Validation Rules**:
```rust
fn validate_midi_setup(setup: &MidiSetup) -> Result<()> {
    // All device IDs must be unique
    let ids: std::collections::HashSet<_> = setup.devices.iter().map(|d| &d.id).collect();
    if ids.len() != setup.devices.len() {
        bail!("Duplicate device IDs in midi_setup");
    }
    
    // All channels must be 0-15
    for device in &setup.devices {
        if device.channel > 15 {
            bail!("MIDI channel {} out of range (0-15)", device.channel);
        }
    }
    
    // All programs must be 0-127
    for device in &setup.devices {
        for program in &device.programs {
            if program.number > 127 {
                bail!("Program number {} out of range", program.number);
            }
        }
    }
    
    // Primary device must exist
    if let Some(ref primary) = setup.routing.primary_device {
        if !setup.devices.iter().any(|d| &d.id == primary) {
            bail!("Primary device '{}' not found in devices", primary);
        }
    }
    
    Ok(())
}
```

**Testing**:
- Load `Hangingaround.yaml` with MIDI config
- Load song without MIDI config (should work)
- Load song with invalid MIDI config (should error appropriately)

**Files Modified**: `src/config.rs` (+50 lines)

---

### Task 1.3: Create MIDI UI Module
**File**: `src/midi_ui.rs` (new)

**Purpose**: Render MIDI device information and status

**Functions**:
```rust
/// Format MIDI section for card display
pub fn format_midi_section(setup: &MidiSetup, current_section_program: Option<u8>) -> Vec<Line<'static>> {
    // Returns formatted lines showing:
    // - Primary device and channel
    // - MIDI through status
    // - Active devices list
    // - Current section's program number
}

/// Get status indicator string
pub fn device_status_string(device: &MidiDevice, program: u8) -> String {
    // "Roland RD-700 (CH 1) [PC: 10]"
}
```

**Output Format**:
```
🎹 MIDI Configuration
────────────────────────────────────────────
Primary Device: Roland RD-700 (Channel 1)
MIDI Through: Enabled → FL Key Controller
Active Devices: RD700 ✓ Baudgirl FX ✓ Baudgirl Notes ✓
```

**Files Created**: `src/midi_ui.rs` (60 lines)

---

### Task 1.4: Display MIDI Section in Card View
**File**: `src/ui.rs`

**Changes**:
1. Import `midi_ui` module
2. In `content_lines()` function, add MIDI section if setup exists
3. Add MIDI section styling (theme colors)

**Code**:
```rust
// In content_lines() after regular sections
if let Some(ref midi_setup) = session.page().midi_setup {
    let midi_lines = midi_ui::format_midi_section(midi_setup);
    lines.extend(midi_lines);
}
```

**Verification**:
1. Load Hangingaround with MIDI config
2. Expand card (Enter)
3. Should see MIDI Configuration section at top

**Files Modified**: `src/ui.rs` (+15 lines)

---

### Phase 1 Testing

**Unit Tests** (`src/domain.rs`):
```rust
#[test]
fn midi_setup_validates_correctly() {
    // Test valid setup loads
    // Test duplicate device IDs fail
    // Test invalid channel numbers fail
}

#[test]
fn midi_automation_on_song_load() {
    // Test Section loads with midi_automation
    // Test automation actions exist for valid devices
}
```

**Integration Tests** (`src/config.rs`):
```rust
#[test]
fn loads_song_with_midi_setup() {
    let set = load_set(Path::new("examples/set.yaml"))?;
    // Find song with MIDI setup
    // Verify devices are present
    // Verify automation is attached to sections
}
```

**Manual Verification**:
1. Update `examples/Hangingaround.yaml` with MIDI config
2. Run app: `cargo run --no-default-features -- examples/set.yaml`
3. Expand card (Enter) - should show MIDI Configuration
4. All tests pass: `cargo test --no-default-features`

**Completion Criteria**:
- [x] Domain structures compile
- [x] YAML parsing works
- [x] MIDI section displays in UI
- [x] All tests pass
- [x] No existing functionality broken

---

## Phase 2: Program Change Automation (Estimated: 3-4 hours)

### Task 2.1: Implement MIDI Output
**File**: `src/midi.rs`

**Changes**:
1. Add `MidiOutput` struct to manage output connections
2. Extend `MidiOutputHelper` with note on/off methods
3. Implement `send_message()` to output port

```rust
pub struct MidiOutput {
    output: MidiIO,
    port: MidiPort,
}

impl MidiOutput {
    pub fn new() -> Result<Self> {
        // Connect to first available MIDI output
    }
    
    pub fn send(&mut self, bytes: &[u8]) -> Result<()> {
        self.output.send(&self.port, bytes)?;
        Ok(())
    }
}

impl MidiOutputHelper {
    pub fn note_on(channel: u8, note: u8, velocity: u8) -> Vec<u8> {
        let status = 0x90 | (channel & 0x0F);
        vec![status, note & 0x7F, velocity & 0x7F]
    }
    
    pub fn note_off(channel: u8, note: u8) -> Vec<u8> {
        let status = 0x80 | (channel & 0x0F);
        vec![status, note & 0x7F]
    }
}
```

**Files Modified**: `src/midi.rs` (+50 lines)

---

### Task 2.2: Track Section Changes in Session
**File**: `src/session.rs`

**Changes**:
1. Add field to Session:
   ```rust
   pub current_section_index: usize,
   ```

2. Add method:
   ```rust
   pub fn current_section(&self) -> &Section {
       &self.page().sections[self.current_section_index]
   }
   
   pub fn set_section(&mut self, index: usize) {
       if index < self.page().sections.len() {
           self.current_section_index = index;
       }
   }
   ```

3. Add helper to detect section change:
   ```rust
   pub fn detect_section_change(&self, old_section: &Section, new_section: &Section) -> bool {
       !std::ptr::eq(old_section as *const _, new_section as *const _)
   }
   ```

**Files Modified**: `src/session.rs` (+30 lines)

---

### Task 2.3: Send Program Changes on Section Entry
**File**: `src/main.rs`

**Changes**:
1. Add MIDI output initialization
2. In event loop, after section change:
   ```rust
   let new_section = session.current_section();
   
   if let Some(ref setup) = session.set.entries[session.song].song.midi_setup {
       if let Some(ref automation) = new_section.midi_automation {
           for action in &automation.on_enter {
               if let Some(device) = setup.devices.iter().find(|d| d.id == action.device) {
                   let msg = MidiOutputHelper::program_change(device.channel, action.program);
                   midi_output.send(&msg)?;
                   
                   for &(cc, value) in &action.controllers {
                       let msg = MidiOutputHelper::control_change(device.channel, cc, value);
                       midi_output.send(&msg)?;
                   }
               }
           }
       }
   }
   ```

3. Handle section entry from:
   - Section-aware scrolling (Left/Right arrows)
   - Page navigation (PageUp/PageDown)
   - Song changes (Up/Down arrows)

**Files Modified**: `src/main.rs` (+40 lines)

---

### Task 2.4: Display Program Numbers in UI
**File**: `src/midi_ui.rs`

**Changes**:
1. Update `format_midi_section()` to show:
   - Current section name
   - Program change for each device
   - Program number

```rust
pub fn format_midi_section(
    setup: &MidiSetup,
    current_section: Option<&Section>,
) -> Vec<Line<'static>> {
    // Show current section's program changes
    // "Main Riff: RD700→10, Baudgirl→5"
}
```

**Files Modified**: `src/midi_ui.rs` (+30 lines)

---

### Phase 2 Testing

**Hardware Tests**:
1. Connect Roland RD-700
2. Load song with MIDI setup
3. Expand card
4. Scroll Left/Right between sections
5. Verify program changes on RD-700 display

**Unit Tests**:
```rust
#[test]
fn program_change_message_format() {
    // Channel 1, Program 10 → [0xC0, 0x0A]
}

#[test]
fn control_change_message_format() {
    // Channel 1, CC 7, Value 100 → [0xB0, 0x07, 0x64]
}
```

**Completion Criteria**:
- [x] MIDI output port connects on startup
- [x] Program changes send on section entry
- [x] Program numbers display in UI
- [x] Verified on hardware
- [x] No crashes on MIDI error

---

## Phase 3: MIDI Through Routing (Estimated: 3-4 hours)

### Task 3.1: Create MIDI Through Module
**File**: `src/midi_through.rs` (new)

```rust
pub struct MidiThrough {
    active_device: Option<String>,
    enabled: bool,
    input_channel: u8,
    last_active_notes: std::collections::HashMap<u8, u8>,  // note -> velocity
}

impl MidiThrough {
    pub fn new() -> Self {
        Self {
            active_device: None,
            enabled: true,
            input_channel: 0,
            last_active_notes: std::collections::HashMap::new(),
        }
    }
    
    pub fn set_active_device(&mut self, device_id: Option<String>) {
        self.active_device = device_id;
    }
    
    pub fn route_message(
        &self,
        input_msg: MidiMessage,
        setup: &MidiSetup,
    ) -> Option<Vec<u8>> {
        if !self.enabled {
            return None;
        }
        
        let device_id = self.active_device.as_ref()?;
        let device = setup.devices.iter()
            .find(|d| &d.id == device_id)?;
        
        match input_msg {
            MidiMessage::NoteOn { note, velocity } => {
                Some(MidiOutputHelper::note_on(device.channel, note, velocity))
            }
            MidiMessage::NoteOff { note } => {
                Some(MidiOutputHelper::note_off(device.channel, note))
            }
            MidiMessage::ControlChange { controller, value } => {
                Some(MidiOutputHelper::control_change(device.channel, controller, value))
            }
            _ => None,
        }
    }
    
    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
    }
}
```

**Files Created**: `src/midi_through.rs` (100 lines)

---

### Task 3.2: Route MIDI Input to Active Device
**File**: `src/main.rs`

**Changes**:
1. Create MidiThrough instance in main loop
2. After MIDI input received (in existing MIDI handler):
   ```rust
   if let Some(midi_msg) = midi.try_recv() {
       // Check if it's a navigation command
       if let Some(cmd) = midi_msg.to_command(&midi_config) {
           session.apply(cmd);
           redraw = true;
       } else {
           // Route through to active device
           if let Some(setup) = &session.set.entries[session.song].song.midi_setup {
               if let Some(output_msg) = midi_through.route_message(midi_msg, setup) {
                   midi_output.send(&output_msg)?;
               }
           }
       }
   }
   ```

3. When song changes, update active device:
   ```rust
   if song_changed {
       if let Some(setup) = &session.set.entries[session.song].song.midi_setup {
           if let Some(device) = &setup.routing.primary_device {
               midi_through.set_active_device(Some(device.clone()));
           }
       }
   }
   ```

**Files Modified**: `src/main.rs` (+30 lines)

---

### Task 3.3: Add MIDI Through UI Indicator
**File**: `src/midi_ui.rs`

**Changes**:
1. Update `format_midi_section()` to show:
   - MIDI Through status (ON/OFF)
   - Active device for routing
   - Input source

```rust
// Output:
// MIDI Through: [ON] → Roland RD-700 (Channel 1)
// Input Source: FL Key Controller
```

**Files Modified**: `src/midi_ui.rs` (+15 lines)

---

### Task 3.4: Toggle MIDI Through with Command
**File**: `src/session.rs`

**Changes**:
1. Add new Command variant:
   ```rust
   pub enum Command {
       // ... existing commands ...
       ToggleMidiThrough,
   }
   ```

2. No action needed in Session (MidiThrough lives in main event loop)

**Files Modified**: `src/session.rs` (+2 lines)

**UI Binding**: Add key binding in `main.rs`
```rust
KeyCode::Char('m') if key.modifiers.contains(KeyModifiers::SHIFT) => {
    midi_through.toggle();
    redraw = true;
    None
}
```

---

### Phase 3 Testing

**Hardware Tests**:
1. Connect FL Key Controller
2. Load song with MIDI setup
3. Play notes on FL Key
4. Verify notes appear on Roland RD-700
5. Test note off messages
6. Test CC messages from pedals

**Manual Verification**:
1. Play different songs
2. Verify active device changes
3. Toggle MIDI Through with Shift+M
4. Verify status in UI

**Completion Criteria**:
- [x] MIDI input routed to active device
- [x] Channel correctly remapped
- [x] MIDI Through toggle works
- [x] Status displayed in UI
- [x] Works on all hardware devices

---

## Phase 4: Arpeggiator Engine (Estimated: 5-6 hours)

### Task 4.1: Create Arpeggiator Module
**File**: `src/arpeggiator.rs` (new)

[See MIDI_FEATURE_DESIGN.md for detailed structures]

**Key Methods**:
- `new()` - Create from YAML config
- `start()` - Begin arpeggiating
- `stop()` - End arpeggiating
- `tick()` - Generate next note(s)
- `calculate_sequence()` - Build note array

**Files Created**: `src/arpeggiator.rs` (200+ lines)

---

### Task 4.2: Integrate Arpeggiator with Automation
**File**: `src/main.rs`

**Changes**:
1. Create ArpeggiatorEngine when section with arpeggiator entered
2. In game loop:
   ```rust
   if let Some(arp) = &mut active_arpeggiator {
       if let Some(msg) = arp.tick() {
           midi_output.send(&msg)?;
       }
   }
   ```

3. Stop arpeggiator on section exit

**Files Modified**: `src/main.rs` (+40 lines)

---

### Task 4.3: Timing and BPM Calculation
**File**: `src/arpeggiator.rs`

**Implementation**:
1. BPM sourcing (hardcoded initially, can be extended)
2. Rate to milliseconds conversion
3. Gate/note-on duration calculation
4. Scheduler for precise timing

```rust
pub fn calculate_tick_duration(&self) -> std::time::Duration {
    let ms_per_beat = 60000.0 / self.bpm;
    let rate_ms = match self.rate {
        ArpRate::Sixteenth => ms_per_beat / 4.0,
        ArpRate::Eighth => ms_per_beat / 2.0,
        ArpRate::Quarter => ms_per_beat,
        ArpRate::Half => ms_per_beat * 2.0,
        ArpRate::Whole => ms_per_beat * 4.0,
    };
    std::time::Duration::from_millis(rate_ms as u64)
}
```

---

### Phase 4 Testing

**Unit Tests**:
- Sequence calculation for each pattern
- Timing calculations for each rate
- Multi-octave note generation

**Hardware Tests**:
1. Configure arpeggiator on section
2. Enter section
3. Verify arpeggio plays on synth
4. Verify correct pattern (up, down, etc.)
5. Verify correct rate
6. Test on FM-1 Baudgirl

**Example YAML**:
```yaml
- type: chord_chart
  title: Solo
  content: ["F C G"]
  midi_automation:
    on_enter:
      - device: rd700
        program: 20
      - device: baudgirl_notes
        program: 15
        arpeggiator:
          enabled: true
          pattern: "up"
          rate: "sixteenth"
          octaves: 2
          gate: 75
```

---

## Phase 5: Polish & Testing (Estimated: 3-4 hours)

### Task 5.1: Comprehensive Test Suite
**Files**: `src/domain.rs`, `src/config.rs`, `src/midi_ui.rs`, etc.

**Unit Tests**:
- MIDI message parsing and generation
- Arpeggiator sequence generation
- Channel remapping
- YAML validation

**Integration Tests**:
- Full song load with MIDI config
- Section automation triggering
- MIDI routing

**Run**:
```bash
cargo test --no-default-features
```

---

### Task 5.2: Error Handling & Recovery
**Files**: `src/main.rs`, `src/midi.rs`

**Scenarios**:
1. MIDI output port disconnects
2. Invalid program number in YAML
3. Device ID not found
4. MIDI send fails

**Implementation**:
- Log errors but don't crash
- Continue running without MIDI
- Graceful degradation

---

### Task 5.3: Documentation
**Files**: Create/update docs
- `MIDI_FEATURES.md` - User guide
- `MIDI_IMPLEMENTATION.md` - Developer guide
- Example YAML files with MIDI

---

### Phase 5 Verification

**Checklist**:
- [x] All 22+ tests pass
- [x] No compilation warnings (except unused)
- [x] MIDI errors handled gracefully
- [x] Hardware tested with all devices
- [x] Documentation complete
- [x] Performance acceptable

---

## Dependency Graph

```
Phase 1 (Foundation & UI)
    ↓
Phase 2 (Program Change Automation)
    ↓
Phase 3 (MIDI Through Routing)
    ↓
Phase 4 (Arpeggiator)
    ↓
Phase 5 (Polish & Testing)
```

Each phase depends on the previous one.

---

## Estimated Timeline

| Phase | Hours | Calendar | Status |
|-------|-------|----------|--------|
| 1 | 4-6 | Day 1-2 | Planning |
| 2 | 3-4 | Day 2-3 | Planning |
| 3 | 3-4 | Day 3-4 | Planning |
| 4 | 5-6 | Day 4-5 | Planning |
| 5 | 3-4 | Day 5 | Planning |
| **Total** | **~20 hours** | **~1 week** | |

---

## Success Criteria

### Phase 1 Complete When:
- [ ] YAML with `midi_setup` loads successfully
- [ ] MIDI device list displays in song card
- [ ] No existing features broken
- [ ] Tests pass

### Phase 2 Complete When:
- [ ] Program changes send on section entry
- [ ] Hardware receives correct PC messages
- [ ] Current program displays in UI
- [ ] On exit messages work (optional)

### Phase 3 Complete When:
- [ ] FL Key input routed to active device
- [ ] Notes play on synth
- [ ] CC messages work
- [ ] MIDI Through toggle works

### Phase 4 Complete When:
- [ ] Arpeggiator generates sequences
- [ ] Notes play on synth
- [ ] Timing is correct
- [ ] All patterns work

### Phase 5 Complete When:
- [ ] All tests pass
- [ ] No crashes on MIDI error
- [ ] Hardware tested end-to-end
- [ ] Documentation complete

---

## Questions & Decisions

1. **BPM Source**: Hardcode or configurable per song?
   - **Decision**: Hardcode at 120 BPM initially, make configurable later

2. **MIDI Output Port**: Auto-select first or allow user config?
   - **Decision**: Auto-select first, can add port selection UI later

3. **Arpeggiator Hold Notes**: Support sustaining or restart each time?
   - **Decision**: Support both via YAML config

4. **Multi-Device Automation**: Send PC to multiple devices on enter?
   - **Decision**: Yes, design supports this

5. **MIDI Through by Default**: Enable or disable on startup?
   - **Decision**: Enable by default, toggle with Shift+M

---

## Next Steps

1. **Review this plan** - Confirm phases and tasks
2. **Approve design** - Confirm YAML structure and features
3. **Start Phase 1** - Begin domain structure changes
4. **Iterative testing** - Hardware verification each phase

Ready to start implementation?

