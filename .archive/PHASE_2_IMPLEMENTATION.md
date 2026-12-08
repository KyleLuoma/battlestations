# Phase 2: Program Change Automation - Implementation Checklist

## Status: Ready to Implement

### Overview
Phase 2 automates MIDI program changes when songs/sections change. When `auto_program_change_on_load` is enabled in settings, the app sends a program change message to load the specified patch on the MIDI device.

### Foundation Already In Place
✅ Settings infrastructure with `auto_program_change_on_load` toggle
✅ MidiDevice and PatchInfo structures defined in midi_domain.rs
✅ MidiDeviceService for device/patch lookups
✅ MidiRouting with auto_patch field (in arrangements)
✅ Instrument support with MIDI device association

### Phase 2 Tasks

#### Task 2.1: Create MIDI Output Handler
**File**: `src/midi.rs` (extend)

**Objective**: Add ability to send MIDI program change messages

**Changes**:
1. Add struct `MidiOutputHandler`:
   - Hold MIDI output port connection
   - Methods to send program change messages
   - Support for bank select (CC0, CC32) if needed

2. Add helper function `send_program_change()`:
   - Takes device channel, patch info
   - Generates MIDI bytes for PC message
   - Handles optional bank selects

3. Add helper function `send_control_change()`:
   - For bank select and other CC messages

**Implementation**:
```rust
pub struct MidiOutputHandler {
    // Will be implemented when we have midir output support
}

impl MidiOutputHandler {
    pub fn send_program_change(channel: u8, program: u8) -> Vec<u8> {
        let status = 0xC0 | (channel & 0x0F);
        vec![status, program & 0x7F]
    }
    
    pub fn send_control_change(channel: u8, controller: u8, value: u8) -> Vec<u8> {
        let status = 0xB0 | (channel & 0x0F);
        vec![status, controller & 0x7F, value & 0x7F]
    }
}
```

**Tests**:
- Verify PC message format
- Verify CC message format
- Verify channel masking

**Deliverable**: Working MIDI message generation (stubbed output for now)

---

#### Task 2.2: Extend Session for Active Device Tracking
**File**: `src/session.rs` (extend)

**Objective**: Track which device/patch is active, detect when device changes

**Changes**:
1. Add field to Session:
   ```rust
   pub active_device: Option<String>,  // Currently active MIDI device ID
   pub active_patch: Option<String>,   // Currently active patch name
   ```

2. Add method `update_active_device()`:
   - When song/arrangement changes, update active device from arrangement's MIDI routing
   - Only if `auto_program_change_on_load` is enabled in settings

3. Add method `should_send_program_change()`:
   - Returns true if device or patch changed
   - Called when navigating songs/arrangements

**Implementation**:
```rust
impl Session {
    pub fn update_active_device(&mut self) {
        let arrangement = self.arrangement();
        if let Some(ref auto_patch) = arrangement.midi.auto_patch {
            self.active_patch = Some(auto_patch.clone());
        }
    }
    
    pub fn has_device_changed(&self) -> bool {
        let arrangement = self.arrangement();
        arrangement.midi.device != self.active_device
    }
}
```

**Tests**:
- Verify device updates on song change
- Verify patch updates on arrangement change
- Verify no change when device_id is None

---

#### Task 2.3: Integrate PC Sending with Song Navigation
**File**: `src/main.rs` (modify)

**Objective**: Send program change when user navigates to new song/arrangement

**Changes**:
1. After `Command::NextSong` or `Command::PreviousSong`:
   - Check if `session.settings.midi.auto_program_change_on_load` is true
   - Check if device changed via `session.has_device_changed()`
   - If changed, generate PC message bytes and log/send them
   - Update session's active device tracking

2. Create helper function `handle_program_change_for_song()`:
   - Takes session and device service
   - Looks up device and patch
   - Generates PC/CC messages
   - Logs what would be sent

**Implementation**:
```rust
fn handle_program_change_for_song(
    session: &mut Session,
    device_service: &MidiDeviceService,
) -> anyhow::Result<Option<Vec<u8>>> {
    if !session.settings.midi.auto_program_change_on_load {
        return Ok(None);
    }
    
    let arrangement = session.arrangement();
    if arrangement.midi.device.is_none() || arrangement.midi.auto_patch.is_none() {
        return Ok(None);
    }
    
    // ... look up device and patch, generate MIDI bytes
}
```

**Tests**:
- Verify PC sent when navigating between songs with different devices
- Verify no PC sent when feature disabled
- Verify no PC sent when no auto_patch specified

---

#### Task 2.4: Display MIDI Device Info in UI (Optional for Phase 2)
**File**: `src/ui.rs` (extend)

**Objective**: Show current active device and patch in UI

**Changes**:
1. Add MIDI device info to song header (similar to instrument legend)
2. Display active device name in a small section
3. Display current patch name if loaded

**Example**:
```
When You Were Young  |  song 4/4  |  page 1/1  |  [All]
  [Guitar | microKorg | Roland RD-700]
  MIDI: Roland RD-700 (channel 1) → Electric Piano
```

**Tests**:
- Verify device name displays
- Verify patch name displays
- Verify no MIDI info when no device

---

### Verification Criteria

#### Before Phase 2
- ✅ All 31 tests pass
- ✅ Application builds without warnings (except unrelated future features)
- ✅ Settings menu works (open with 's', toggle with space, close with esc)
- ✅ Instrument color coding works
- ✅ When-you-were-young example loaded correctly

#### After Task 2.1
- ✅ MIDI message generation helper functions created
- ✅ All message format tests pass
- ✅ Proper channel and status byte masking

#### After Task 2.2
- ✅ Session tracks active device/patch
- ✅ Updates when song navigation occurs
- ✅ Works with multi-instrument arrangements

#### After Task 2.3
- ✅ PC messages generated when navigating songs (logged)
- ✅ Respects auto_program_change_on_load setting
- ✅ Handles missing device/patch gracefully

#### After Task 2.4 (Optional)
- ✅ MIDI info displays in header
- ✅ Updates when active device changes
- ✅ Works with and without devices

### Integration Points with Existing Code

1. **settings.rs**: Already has `auto_program_change_on_load` boolean
2. **midi_domain.rs**: Has MidiDevice, PatchInfo, MidiRouting structs
3. **midi_service.rs**: Can lookup devices and patches by ID
4. **domain.rs**: Instrument struct links to MIDI device
5. **session.rs**: Needs to track active device (new)
6. **main.rs**: Needs to call program change handler on song change
7. **ui.rs**: Can display device info next to instrument legend

### Notes

- Phase 2 focuses on sending program changes, not receiving them
- Actual MIDI output will be stubbed/logged for now
- Full MIDI input/output integration happens in later phases
- Settings toggle already works; just need to act on it
- All MIDI device definitions are in midi-devices.yaml example

### Timeline

- Task 2.1: 30 minutes (straightforward message generation)
- Task 2.2: 20 minutes (session tracking)
- Task 2.3: 30 minutes (integration with navigation)
- Task 2.4: 20 minutes (optional UI update)
- Testing/debugging: 30 minutes

**Total estimated time**: 2.5 hours
