# Phase 3: Manual Patch Selection Feature

**Status**: Planned  
**Scope**: 3-4 hours  
**Added**: December 8, 2026  

---

## Quick Summary

Extend Phase 3 visual enhancements to include **live patch/program change selection during performance**.

Performers can:
1. Press `M` to open patch selection interface
2. Choose from available patches defined in config
3. Or manually enter program numbers (0-127)
4. See active device and patch name in song header
5. Send program changes without leaving main view

---

## Two Selection Methods

### Method 1: Patch List (Preferred)
```
╔════════════════════════════════════════╗
║ Select Patch for: Roland RD-700        ║
╠════════════════════════════════════════╣
║ > Piano                      (PC: 0)   ║
║   Strings                    (PC: 2)   ║
║   Electric Piano             (PC: 4)   ║
║   Organ                      (PC: 19)  ║
╠════════════════════════════════════════╣
║ ↑/↓: Navigate | Enter: Select | Esc: X ║
╚════════════════════════════════════════╝
```

Navigate with arrow keys, press Enter to send program change.

### Method 2: Numeric Input (Fallback)
```
╔════════════════════════════════════════╗
║ Enter Program Number                   ║
║ Device: Roland RD-700                  ║
╠════════════════════════════════════════╣
║ Program: 42                            ║
║ (Patch names not configured)           ║
╠════════════════════════════════════════╣
║ 0-9: Input | Enter: Send | Esc: Cancel ║
╚════════════════════════════════════════╝
```

For devices without configured patches, or for custom program numbers.

---

## Header Display

**Current** (Phase 2):
```
When You Were Young | G | 1:14-2:07
Verse | Em Am | d:lead-full a:lead
```

**After Phase 3**:
```
When You Were Young | G | 1:14-2:07
Verse | Em Am | [Roland RD-700: Strings] | d:lead-full a:lead
```

Shows active device and current patch name in song header at all times.

---

## Keyboard Shortcuts

| Key | Action |
|---|---|
| `M` | Open manual patch selection |
| `↑ / ↓` | Navigate patch list |
| `Enter` | Select patch / Send PC |
| `Esc` | Cancel patch selection |
| `1-9` | Quick select patches 1-9 |

---

## Implementation Points

### 1. UI Component
- Centered popup overlay
- Shows list of available patches
- Highlights selected item
- Displays program numbers

### 2. Input Handling
- Track selection mode on/off
- Handle navigation keys
- Validate numeric input (0-127)
- Quick select support (1-9)

### 3. Data Integration
- Read patches from `config/midi-devices.yaml`
- Look up patch names by device
- Send program changes via MIDI

### 4. Session State
- Track active device/patch
- Display in header
- Update on selection
- Remember last selection

### 5. Settings
```yaml
performance:
  manual_patch_selection: true
  quick_select_enabled: true
  show_device_in_header: true
  show_patch_name: true
```

---

## Use Cases

### Live Performance
1. Mid-song, need to switch to strings patch
2. Press `M` → Select "Strings" → Enter
3. Program change sent, header updated
4. No interruption to performance flow

### Practice Session
1. Testing different patches on synth
2. Use numeric input to try PC# 42-50
3. Quick feedback on what each patch does
4. Configure favorites in config later

### Device Management
1. Multiple synths in setup
2. Quick way to verify/change patches
3. Visual feedback in header
4. Troubleshoot MIDI routing

---

## Configuration Example

The app reads from existing config structure:

```yaml
# config/midi-devices.yaml
devices:
  - name: roland-rd700
    display_name: Roland RD-700
    channel: 1
    patches:
      - name: Piano
        program_number: 0
      - name: Electric Piano
        program_number: 4
      - name: Strings
        program_number: 2
      - name: Organ
        program_number: 19
      
  - name: korg-microkorg
    display_name: Korg Microkorg
    channel: 2
    patches:
      - name: Lead
        program_number: 10
      - name: Bass
        program_number: 25
```

---

## Technical Architecture

```
Keyboard Input (M)
        ↓
    Open Selection UI
        ↓
    Load patches for device
        ↓
    Navigate list / Enter numeric
        ↓
    User selects patch
        ↓
    Send Program Change via MIDI
        ↓
    Update session state
        ↓
    Render patch name in header
        ↓
    Close UI, return to main view
```

---

## Testing Checklist

**Functional**:
- [ ] Press `M` opens patch selection
- [ ] Arrow keys navigate list
- [ ] Enter selects and sends PC
- [ ] Esc cancels without sending
- [ ] Quick select (1-9) works
- [ ] Numeric input validates 0-127
- [ ] Program changes sent to device
- [ ] Header updates with patch name

**Edge Cases**:
- [ ] No patches configured → numeric only
- [ ] Device not found → graceful fallback
- [ ] Invalid PC# → error message
- [ ] MIDI send failure → show error
- [ ] Multiple devices → list correct patches

**Integration**:
- [ ] All 31 existing tests still pass
- [ ] No performance regression
- [ ] Works with Phase 1, 1.5, 2 features
- [ ] Settings integration working

---

## Success Metrics

✅ Manual patch selection fully functional  
✅ Both list and numeric methods work  
✅ Program changes sent correctly  
✅ Header displays device/patch  
✅ No breaking changes to existing features  
✅ Keyboard shortcuts responsive  
✅ Graceful degradation without MIDI  

---

## Files to Update/Create

**New Files**:
- `docs/07-PROJECT-MANAGEMENT/phase-3-visual-enhancements.md` - Full spec

**Update**:
- `docs/07-PROJECT-MANAGEMENT/roadmap.md` - Add Phase 3 details
- `src/ui.rs` - Render patch selection UI
- `src/session.rs` - Track active patch
- `src/main.rs` - Input handling for `M` key
- `Cargo.toml` - No new dependencies needed
- Tests - Add patch selection tests

---

## Estimated Timeline

- **Design & Planning**: Done ✅
- **UI Component**: 45-60 min
- **Input Handling**: 30-45 min
- **MIDI Integration**: 30 min
- **Testing**: 30-45 min
- **Documentation**: 15 min
- **Total**: 3-4 hours

---

## Related Features

**Phase 2** (Complete):
- Auto program changes on navigation

**Phase 3** (This):
- Manual patch selection during performance

**Phase 4** (Future):
- MIDI input routing
- Note passthrough

**Phase 5** (Future):
- Arpeggiator
- Automation/macros

---

For full technical details, see: [Phase 3 Implementation Spec](docs/07-PROJECT-MANAGEMENT/phase-3-visual-enhancements.md)
