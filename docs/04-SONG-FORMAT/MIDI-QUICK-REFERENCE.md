# MIDI Program Change: Quick Reference Card

Print this or keep it handy when configuring songs with MIDI.

---

## The Three Files You Need

```
FILE 1: set.yaml                    FILE 2: song.yaml              FILE 3: midi-devices.yaml
─────────────────────────────────────────────────────────────────────────────────
entries:                            arrangements:                  devices:
  - song: when-you-...yaml            - id: lead-full              - id: roland-rd700 ✓
    arrangement: lead-full ────────► id: lead-full                name: "Roland RD-700"
                                   midi:                          channel: 0
                                     device: "roland-rd700" ◄─────patches:
                                     auto_patch: "Strings" ◄────┐   Strings:
                                                               │    program: 48
                                                               └──┐
                                                                  └─► Sends PC 48
```

---

## Setup Checklist

- [ ] **File 1 (set.yaml)** - Entry points to song file
  - `song:` - Correct filename
  - `arrangement:` - Correct arrangement ID

- [ ] **File 2 (song.yaml)** - Has MIDI configuration
  - `arrangements[0].midi.device:` - Set to device ID
  - `arrangements[0].midi.auto_patch:` - Set to patch name

- [ ] **File 3 (midi-devices.yaml)** - Device defined
  - `devices[].id:` - Matches midi.device
  - `devices[].patches.{name}:` - Matches midi.auto_patch
  - `devices[].patches.{name}.program:` - Has program number

- [ ] **Settings** - Feature enabled
  - Run app: `battlestations examples/set.yaml`
  - Press: Tab
  - Toggle: "Auto Program Change on Song Load" ON

---

## Quick Copy-Paste Template

### Song File Template
```yaml
schema_version: 1
id: my-song
title: "My Song"
artist: "Artist"

arrangements:
  - id: my-arrangement
    role: "Keyboard"
    
    # ADD THIS SECTION
    midi:
      device: rd700           # Device ID from midi-devices.yaml
      auto_patch: "Piano"     # Patch name from device
    
    instruments:
      - id: keyboard
        name: "Keyboard"
        midi_device: rd700
    
    pages:
      - id: full
        sections:
          - type: lyric_cues
            title: "Verse"
            instruments: ["keyboard"]
            lines:
              - segments:
                  - events: []
                    lyrics: "Line 1"
              - segments:
                  - events: []
                    lyrics: "Line 2"
```

### Device File Template
```yaml
schema_version: 1
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 0
    patches:
      Piano:                    # This name must match auto_patch
        program: 0
        name: "Grand Piano"
      Strings:
        program: 48
        name: "String Ensemble"
```

---

## Common Values

### MIDI Channels
- Channel 0 = MIDI Channel 1
- Channel 1 = MIDI Channel 2
- ... and so on (0-based in YAML, 1-based in MIDI spec)

### Common Program Numbers
- 0-7: Pianos
- 8-15: Chromatic percussion
- 16-23: Organs
- 24-31: Guitars
- 32-39: Bass
- 40-47: Strings
- 48-55: Ensemble
- 56-63: Brass
- 64-71: Reeds
- 72-79: Pipes
- 80-87: Synth lead
- 88-95: Synth pad
- 96-103: Synth effects
- 104-111: Ethnic
- 112-119: Percussive
- 120-127: Sound effects

---

## Troubleshooting Quick Links

**No program change sent?**
→ Check all three values match exactly (device ID, patch name, ID in file 3)

**Device not found error?**
→ Check device ID spelling (case-sensitive)

**Patch not found error?**
→ Check patch name spelling (case-sensitive)

**Settings option missing?**
→ midi-devices.yaml not loading or invalid YAML

**Sound didn't change?**
→ MIDI cable disconnected OR wrong channel configured

---

## Real Example: When You Were Young

**File 1: set.yaml**
```yaml
entries:
  - song: when-you-were-young-multi.yaml
    arrangement: lead-full
```

**File 2: when-you-were-young-multi.yaml**
```yaml
arrangements:
  - id: lead-full
    midi:
      device: roland-rd700         # ← ID from file 3
      auto_patch: "Strings"        # ← Patch name from file 3
```

**File 3: midi-devices.yaml**
```yaml
devices:
  - id: roland-rd700               # ← Matches device field
    patches:
      Strings:                     # ← Matches auto_patch field
        program: 48
```

**Result**: When you navigate to the song, your Roland sends Program Change 48 and loads Strings patch.

---

## Three Most Common Mistakes

### 1. Using wrong field for PC configuration
❌ Wrong: `instruments[].midi_device`
✅ Right: `midi.device` and `midi.auto_patch`

### 2. Spelling/case mismatch
❌ Wrong: device id is "rd700" but song uses "roland-rd700"
✅ Right: They match exactly

### 3. Forgetting to enable setting
❌ Wrong: Everything configured but PC not sending
✅ Right: Tab → Toggle "Auto Program Change" ON

---

## See Full Docs

- [MIDI Integration Guide](midi-integration-guide.md) - Complete explanation
- [MIDI Connection Diagram](midi-connection-diagram.md) - Visual flows
- [Song Structure Reference](song-structure.md) - Full schema
- [Device Configuration](device-configuration.md) - Device setup

---

**Keep this handy!** Print it, bookmark it, or save it.

Last Updated: 2024-12-07
