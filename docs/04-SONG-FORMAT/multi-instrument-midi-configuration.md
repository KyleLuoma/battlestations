# Multi-Instrument MIDI Configuration

`auto_patch` values are case-sensitive patch IDs (keys in the device's
`patches` map), not the human-facing `name` field. IDs in the examples below
are illustrative; match the IDs in your own device configuration exactly.

**Status**: Design Phase (Architecture Update Required)  
**Priority**: High  
**Impact**: Phase 2.5 - Song Structure Update

## Problem Statement

Current architecture only supports a single `auto_patch` at the arrangement level:

```yaml
arrangements:
  - id: lead-full
    midi:
      device: roland-rd700         # Only ONE device
      auto_patch: "Strings"        # Only ONE patch
```

**But you need**: Each instrument to load its own patch automatically.

Example: "When You Were Young"
- Guitar (acoustic, no MIDI, no patch needed)
- microKorg Synth → load "Pad" patch
- Roland RD-700 → load "Strings" patch

---

## Proposed Solution

### Option 1: Extend MidiRouting to Support Multiple Devices (RECOMMENDED)

```yaml
arrangements:
  - id: lead-full
    midi:
      # Legacy single-device config (backward compatible)
      device: roland-rd700         # Still supported for simple songs
      auto_patch: "Strings"
      
      # NEW: Per-instrument MIDI configuration
      instruments:
        - id: synth
          device: korg-microkorg
          auto_patch: "Pad"
        - id: keyboard
          device: roland-rd700
          auto_patch: "Strings"
```

**Advantages**:
- ✅ Backward compatible (existing songs still work)
- ✅ Explicit and clear (each instrument has its device/patch)
- ✅ Aligns with existing `instruments[]` array structure
- ✅ Flexible (can be extended per-section later)
- ✅ Reduces confusion (all MIDI config in one place)

**Disadvantages**:
- Schema more complex
- Requires code changes to handle multiple devices

---

### Option 2: Per-Instrument MIDI Routing (Alternative)

```yaml
instruments:
  - id: synth
    name: "microKorg Synth"
    color: "#00BFFF"
    midi:
      device: korg-microkorg
      auto_patch: "Pad"
  
  - id: keyboard
    name: "Roland RD-700"
    color: "#FF1493"
    midi:
      device: roland-rd700
      auto_patch: "Strings"
```

**Advantages**:
- Each instrument owns its MIDI config
- Very clean and logical structure

**Disadvantages**:
- ❌ Not backward compatible (requires migration)
- ❌ Breaks existing schema
- ❌ Requires removing `instruments[].midi_device` metadata field

---

## Recommended Architecture (Option 1)

### New YAML Schema

Update `MidiRouting` struct to support multiple device configurations:

```yaml
midi:
  # Legacy configuration (still supported)
  device: optional-primary-device
  auto_patch: optional-patch-name
  
  # NEW: Per-instrument configuration
  instrument_patches:
    - instrument_id: synth
      device: korg-microkorg
      auto_patch: "Pad"
    - instrument_id: keyboard
      device: roland-rd700
      auto_patch: "Strings"
  
  # Existing features (unchanged)
  through_enabled: false
  arpeggiator_enabled: false
```

### Rust Code Changes

```rust
// In midi_domain.rs

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstrumentPatchMapping {
    /// Instrument ID from arrangements[].instruments[]
    pub instrument_id: String,
    /// Device ID from midi-devices.yaml
    pub device: String,
    /// Patch name to load automatically
    pub auto_patch: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MidiRouting {
    // Legacy support
    pub device: Option<String>,
    pub auto_patch: Option<String>,
    
    // NEW: Per-instrument configuration
    #[serde(default)]
    pub instrument_patches: Vec<InstrumentPatchMapping>,
    
    // Existing features
    pub secondary_devices: Vec<String>,
    pub through_enabled: bool,
    pub arpeggiator_enabled: bool,
    pub arpeggiator: Option<ArpeggiatorConfig>,
}
```

### Program Change Logic

**Current behavior** (unchanged):
```
If midi.device and midi.auto_patch are set:
  → Send PC to that device
```

**New behavior** (additive):
```
For each entry in midi.instrument_patches:
  → Find instrument by ID
  → Find device by ID
  → Find patch by name
  → Send PC to device channel
```

---

## Migration Path

### Phase 1: Backward Compatible Addition (Next Sprint)

1. Add `InstrumentPatchMapping` struct to `midi_domain.rs`
2. Add `instrument_patches: Vec<InstrumentPatchMapping>` to `MidiRouting`
3. Update program change handler to process both:
   - Legacy `device` + `auto_patch` (single device)
   - New `instrument_patches` (multiple devices)
4. Keep all existing behavior unchanged
5. Add tests for both configurations

### Phase 2: Update Documentation & Examples

1. Update `docs/04-SONG-FORMAT/song-structure.md`
2. Update `examples/when-you-were-young-multi.yaml` to use new feature
3. Add debugging guide for multi-device issues
4. Add quick reference for per-instrument setup

### Phase 3: UI Enhancement (Future)

1. Display which patches are loaded for each instrument
2. Show MIDI device status per instrument
3. Manual patch change per instrument from UI

---

## Example: "When You Were Young" Configuration

### Before (Current - Single Device Only)

```yaml
arrangements:
  - id: lead-full
    midi:
      device: roland-rd700
      auto_patch: "Strings"    # Only keyboard patch loads
    
    instruments:
      - id: guitar
        name: "Guitar"
        # No MIDI, acoustic
      - id: synth
        name: "microKorg Synth"
        midi_device: korg-microkorg  # Metadata only, patch doesn't load
      - id: keyboard
        name: "Roland RD-700"
        midi_device: roland-rd700
```

**Problem**: Synth doesn't load its patch automatically.

### After (Proposed - Multi-Device)

```yaml
arrangements:
  - id: lead-full
    midi:
      # Optional: keep legacy config for backward compatibility
      # Can be removed in future
      device: roland-rd700
      auto_patch: "Strings"
      
      # NEW: Per-instrument MIDI configuration
      instrument_patches:
        - instrument_id: synth
          device: korg-microkorg
          auto_patch: "Pad"
        - instrument_id: keyboard
          device: roland-rd700
          auto_patch: "Strings"
    
    instruments:
      - id: guitar
        name: "Guitar"
        # Acoustic, no MIDI needed
      - id: synth
        name: "microKorg Synth"
        color: "#00BFFF"
        midi_device: korg-microkorg  # Metadata for UI/future use
      - id: keyboard
        name: "Roland RD-700"
        color: "#FF1493"
        midi_device: roland-rd700
```

**Result**: Each instrument gets its own patch loaded automatically.

---

## Testing Strategy

### Unit Tests

```rust
#[test]
fn test_multiple_instrument_patches() {
    let arrangement = /* load from YAML */;
    let patches = &arrangement.midi.instrument_patches;
    
    assert_eq!(patches.len(), 2);
    assert_eq!(patches[0].instrument_id, "synth");
    assert_eq!(patches[1].instrument_id, "keyboard");
}

#[test]
fn test_backward_compatibility() {
    // Old format still works
    let routing = MidiRouting {
        device: Some("roland-rd700".to_string()),
        auto_patch: Some("Strings".to_string()),
        instrument_patches: Vec::new(),
        ..Default::default()
    };
    
    assert_eq!(routing.device, Some("roland-rd700".to_string()));
}

#[test]
fn test_program_change_multiple_devices() {
    // Verify PC sent to both devices
    // device: korg-microkorg, channel 2, program X
    // device: roland-rd700, channel 1, program Y
}
```

### Integration Tests

1. Load "When You Were Young" with multi-device config
2. Verify all three patches load in correct order
3. Verify backward compatibility with single-device songs
4. Test error handling (missing device, missing patch)

---

## Validation Rules

```
If instrument_patches is specified:
  ✓ Each entry MUST have instrument_id that exists in instruments[]
  ✓ Each entry MUST have device that exists in midi-devices.yaml
  ✓ Each entry MUST have auto_patch that exists on the device
  ✓ Duplicate instrument_ids are not allowed

If both legacy (device/auto_patch) and new (instrument_patches) are set:
  ✓ Both configurations execute
  ✓ Legacy config executes first
  ✓ instrument_patches execute after
  ⚠️ Document this behavior clearly
```

---

## Debugging Guide

### "My synth patch isn't loading"

Check in this order:

1. **Is `instrument_patches` configured?**
   ```yaml
   midi:
     instrument_patches:
       - instrument_id: synth    # Must match instruments[].id exactly
   ```

2. **Does the instrument exist?**
   ```yaml
   instruments:
     - id: synth  # Must match instrument_id above
   ```

3. **Does the device exist?**
   ```
   midi-devices.yaml must have device with id: korg-microkorg
   ```

4. **Does the patch exist?**
   ```
   Device must have patch named "Pad" in its patches section
   ```

5. **Is auto_program_change enabled?**
   ```
   Tab menu → "Auto Program Change on Song Load" must be ON
   ```

6. **Check the logs:**
   ```
   Program Change: Pad on microKorg Synth, channel 1 → program 25
   Program Change: Strings on Roland RD-700, channel 0 → program 48
   ```

---

## Impact Analysis

| Component | Impact | Effort |
|-----------|--------|--------|
| `midi_domain.rs` | Add new struct | Low |
| `domain.rs` | No changes | None |
| `main.rs` | Update PC handler logic | Medium |
| `midi_service.rs` | No changes | None |
| Documentation | Update 3 files | Low |
| Examples | Update song files | Low |
| Tests | Add 3-4 new tests | Low |
| **Total** | | **Medium (2-3 hours)** |

---

## Decision Matrix

| Aspect | Option 1 (Recommended) | Option 2 |
|--------|------------------------|----------|
| Backward Compatible | ✅ Yes | ❌ No |
| Implementation Effort | Medium | Low |
| Clarity | ✅ Very clear | ✅ Clear |
| Flexibility | ✅ High | Medium |
| Breaking Changes | None | Requires migration |

---

## Next Steps

1. **Confirm Design**: Does Option 1 work for your use case?
2. **Code Implementation**: Update Rust structs and program change logic
3. **Example Update**: Configure "When You Were Young" with all 3 patches
4. **Testing**: Verify patches load in correct order on actual hardware
5. **Documentation**: Update guides with new feature

---

## Questions for Clarification

1. **Patch loading order**: Should all patches load simultaneously, or in sequence?
   - Current plan: All simultaneously (send all PC messages in quick succession)

2. **Section-level patching**: Will you want to change patches mid-song in a section?
   - Not in current scope, but architecture supports it
   - Could be Phase 3 feature

3. **Auto patch fallback**: If a patch isn't found, should we:
   - Skip silently (current approach)
   - Display warning in UI
   - Abort loading

---

**Status**: Ready for Implementation  
**Owner**: Phase 2.5 Enhancement  
**Follow-up**: Design review + implementation sprint
