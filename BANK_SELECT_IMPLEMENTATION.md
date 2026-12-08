# Bank Select Implementation for MIDI Devices

## Overview
Implemented support for multi-bank MIDI devices (Roland RD-700, Korg microKorg) by adding Bank Select CC messages (CC0 MSB, CC32 LSB) before Program Change messages.

## Changes Made

### 1. midi.rs - New Helper Function
Added `program_change_with_bank()` function that generates the full MIDI message sequence:
- CC0 (Bank Select MSB)
- CC32 (Bank Select LSB)  
- Program Change

This follows MIDI standard for devices requiring bank selection before patch change.

### 2. main.rs - Program Change Logic
Updated two key areas:

#### a. `handle_program_change_for_song()` - Auto-patch on page load/song change
- Checks if patch has `bank_msb` and `bank_lsb` fields
- If present: uses `program_change_with_bank()` for full sequence
- If absent: uses simple `program_change()` for compatibility

#### b. Patch Selection UI Handlers
- **Quick select (1-9 keys)**: Calls `selected_patch_info()` to get full PatchInfo
- **Enter key**: Gets full patch info with bank data
- Both now conditionally send bank select messages

### 3. session.rs - Patch Selection State
Restructured PatchSelectionState to work with full PatchInfo objects:
- Changed `available_patches` from `Vec<(String, u8)>` to `Vec<PatchInfo>`
- Changed `device_patches` from `HashMap<String, Vec<(String, u8)>>` to `HashMap<String, Vec<PatchInfo>>`
- Added new method `selected_patch_info()` that returns full PatchInfo
- Updated `open_for_devices()` to accept PatchInfo vectors

### 4. main.rs - open_patch_selection()
Updated to build PatchInfo objects instead of tuples:
- Clones full PatchInfo from device.patches instead of mapping to tuples
- Passes complete patch data to patch selection state

### 5. ui.rs - Patch Selection Display
Updated UI rendering to work with PatchInfo:
- Changed enumeration from `(name, pc)` tuples to `patch_info` objects
- Renders patch name and program number from PatchInfo fields

## YAML Configuration Support

The existing YAML structure already supports bank selection:

```yaml
midi:
  instrument_patches:
    - device: rd700
      instrument_id: pad
      auto_patch: "Pad"

# In midi-devices.yaml:
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 1
    patches:
      - name: "Pad"
        program: 0
        bank_msb: 0    # Bank A
        bank_lsb: 0
      - name: "Bright"
        program: 10
        bank_msb: 0
        bank_lsb: 0
  
  - id: korg
    name: "Korg microKorg"
    channel: 2
    patches:
      - name: "Pad"
        program: 32
        bank_msb: 0    # Bank A
        bank_lsb: 0
      - name: "String"
        program: 48
        bank_msb: 1    # Bank B
        bank_lsb: 0
```

## Flow Diagram

### Initialization (Page Load)
```
Song page loaded
↓
handle_program_change_for_song()
↓
Iterate through instrument_patches
↓
Get PatchInfo for each device
↓
Check if patch.bank_msb and patch.bank_lsb exist
├─ YES → Send CC0, CC32, Program Change (Roland/complex devices)
└─ NO  → Send Program Change only (Korg in Bank A)
```

### Manual Patch Selection
```
User presses 'p' or selects from patch menu
↓
Patch selection UI opens
↓
User selects patch via arrow keys or 1-9
↓
selected_patch_info() returns full PatchInfo
↓
Check for bank_msb/bank_lsb
├─ YES → program_change_with_bank()
└─ NO  → program_change()
↓
Send MIDI bytes
```

## Testing Checklist

- [x] Code compiles without syntax errors (verified with cargo check --no-default-features)
- [ ] Cross-compilation to ARM64 succeeds (blocked by ALSA dev libs requirement)
- [ ] Auto-patch selection sends Bank Select for Roland
- [ ] Auto-patch selection sends simple PC for Korg
- [ ] Manual patch selection (Enter key) sends Bank Select
- [ ] Quick select (1-9) sends Bank Select
- [ ] Multi-device switching (Left/Right arrows) maintains correct device context
- [ ] MIDI log shows Bank Select messages before Program Change
- [ ] Roland RD-700 patch selection works correctly
- [ ] Korg microKorg patch selection works correctly with Bank A/B/C/D

## Backward Compatibility

No backward compatibility concerns:
- Devices without `bank_msb`/`bank_lsb` fall back to simple program change
- Existing YAML files work unchanged (banks are optional)
- UI handles both new PatchInfo objects and legacy single-device mode

## Next Steps

1. Cross-compile on Pi or in environment with ALSA dev libs
2. Deploy to Raspberry Pi
3. Test with Roland RD-700 device
4. Test with Korg microKorg with multi-bank selection
5. Verify MIDI log shows all messages in correct sequence
6. Confirm patch selection works with physical hardware

## Technical Notes

- MIDI channels are 1-indexed in YAML (1-16) but 0-indexed in protocol (0-15) - conversion happens in midi_service.rs
- Bank Select requires THREE separate MIDI messages (CC0, CC32, Program Change)
- Each CC message is 3 bytes: status, controller, value
- Program Change is 2 bytes: status, program number
- All values are 7-bit (masked with 0x7F) per MIDI spec
