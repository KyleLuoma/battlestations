# Song Structure & MIDI Integration

This document explains how song structure connects to MIDI features, clearing up the confusion about how program changes align with songs.

---

## The Big Picture: How MIDI Program Changes Work

### Single Device (Legacy Mode)

```
When You Perform
    ↓
You navigate to a song (Up/Down arrows)
    ↓
System loads the song's arrangement
    ↓
System checks arrangement.midi.device and arrangement.midi.auto_patch
    ↓
System loads device config from midi-devices.yaml
    ↓
System sends MIDI Program Change to THAT device
    ↓
Your synthesizer loads the patch
    ↓
You perform with the right sound
```

### Multiple Devices (New Per-Instrument Mode)

```
When You Perform
    ↓
You navigate to a song (Up/Down arrows)
    ↓
System loads the song's arrangement
    ↓
System checks arrangement.midi.instrument_patches[]
    ↓
For EACH instrument patch entry:
    ├─ Load device config from midi-devices.yaml
    ├─ Send MIDI Program Change to THAT device
    └─ Instrument's synthesizer loads its patch
    ↓
All instruments have correct patches
    ↓
You perform with the right sounds (plural!)
```

---

## Three Levels of Configuration

Device and patch references are case-sensitive IDs, not display names. For a
patch, the ID is the key under `patches`; its `name` is only the human-facing
label. Patch IDs are scoped to a device. For example, `auto_patch: strings`
references the key `strings` even when its label is `Strings`. Existing IDs
retain their case; there is no automatic conversion from a label to an ID.

### Level 1: Set File (set.yaml)
Defines which songs you're performing.

```yaml
entries:
  - song: when-you-were-young-multi.yaml
    arrangement: lead-full      # ← Which version of this song
```

### Level 2: Song File (when-you-were-young-multi.yaml)
Defines the arrangement's content, instruments, and MIDI configuration.

```yaml
arrangements:
  - id: lead-full
    role: "Lead (Full Performance)"
    
    # THIS IS WHERE MIDI PROGRAM CHANGE IS CONFIGURED
    midi:
      # Legacy mode (single device - still supported)
      device: roland-rd700         # ← Which device (from midi-devices.yaml)
      auto_patch: strings          # ← Patch ID to load
      
      # NEW: Per-instrument mode (multiple devices)
      instrument_patches:
        - instrument_id: synth      # ← Which instrument (from instruments[])
          device: korg-microkorg    # ← Its device (from midi-devices.yaml)
          auto_patch: "Pad"         # ← Its patch to load
        - instrument_id: keyboard
          device: roland-rd700
          auto_patch: strings
    
    instruments:
      - id: synth
        name: "microKorg Synth"
        midi_device: korg-microkorg  # ← Metadata for display/future use
      - id: keyboard
        name: "Roland RD-700"
        midi_device: roland-rd700
      # ...
    
    pages:
      - id: full
        sections:
          - type: lyric_cues
            instruments: ["keyboard"]  # ← For color-coding display only
            lines: [...]
```

### Level 3: Device File (midi-devices.yaml)
Defines what patches are available on each device.

```yaml
devices:
  - id: roland-rd700          # ← Referenced by song's midi.device or instrument_patches[].device
    name: "Roland RD-700"
    channel: 1
    patches:
      strings:                # ← Patch ID referenced by auto_patch
        program: 9
        bank_msb: 87
        bank_lsb: 68
        name: "Strings"
  
  - id: korg-microkorg        # ← Referenced by instrument_patches[].device
    name: "Korg microKorg"
    channel: 2                # Different channel (YAML channels are 1-16)
    patches:
      Pad:                    # ← Referenced by instrument_patches[].auto_patch
        program: 32
        name: "Pad"
```

---

## The Three YAML Fields That Connect

### In Song File (arrangement.midi)

```yaml
midi:
  device: roland-rd700         # Field 1: Which device?
  auto_patch: strings          # Field 2: Which patch ID?
```

### In Device File

```yaml
devices:
  - id: roland-rd700           # Field 3A: Device ID must match!
    patches:
      strings:                 # Field 3B: Patch ID must match!
        name: "Strings"        # Display label, not a lookup key
        program: 9
```

**The Match:**
- Song says: `device: roland-rd700`
- Device file has: `id: roland-rd700` ✅ MATCH
- Song says: `auto_patch: strings`
- Device has patch key: `strings: ...` ✅ MATCH
- Result: Send Program Change 9 with the configured bank select

---

## Why "When You Were Young" Wasn't Showing Program Changes

### Problem 1: Missing MIDI Configuration in Arrangement

**Before (doesn't work):**
```yaml
arrangements:
  - id: lead-full
    role: "Lead (Full Performance)"
    
    instruments:
      - id: keyboard
        midi_device: roland-rd700  # ← This is NOT used for PC!
    
    pages: [...]
    # ← Missing: midi: device and auto_patch
```

**After (works):**
```yaml
arrangements:
  - id: lead-full
    role: "Lead (Full Performance)"
    
    # THIS ENABLES PROGRAM CHANGE
    midi:
      device: roland-rd700
      auto_patch: "Strings"
    
    instruments:
      - id: keyboard
        midi_device: roland-rd700
    
    pages: [...]
```

### Problem 2: Confusion Between `instruments[].midi_device` and `midi.device`

These serve different purposes:

**`instruments[].midi_device`** - Per-instrument MIDI info
- Used for: Future features (MIDI input routing, etc.)
- Current purpose: Metadata only
- Doesn't trigger program change

**`midi.device`** - Arrangement-level MIDI configuration
- Used for: Program change on song load
- Current purpose: Triggers PC immediately when song loads
- Must be set for PC to work

They can be the same device, but they're separate configurations.

### Problem 3: Settings Must Be Enabled

Even with MIDI configured, program changes only work if:

1. `midi-devices.yaml` exists and is loaded
2. Settings have "Auto Program Change on Song Load" enabled
3. MIDI hardware is connected (or virtual loopback configured)

**To enable:**
1. Run: `battlestations examples/set.yaml`
2. Press: Tab (opens Settings)
3. Toggle: "Auto Program Change on Song Load"
4. Navigate songs with Up/Down arrows
5. Watch for MIDI messages in stderr/logs

---

## Complete Working Example

### Step 1: Create midi-devices.yaml

```yaml
schema_version: 1
devices:
  - id: roland-rd700
    name: "Roland RD-700"
    channel: 0
    patches:
      Piano:
        program: 0
        name: "Grand Piano"
      Strings:
        program: 48
        name: "String Ensemble"
      Synth:
        program: 50
        name: "Synth Pad"
```

### Step 2: Create song file

```yaml
schema_version: 1
id: example-song
title: "Example Song"
artist: "Artist"

arrangements:
  - id: example-arrangement
    role: "Keyboard"
    
    # MIDI CONFIGURATION - THIS IS REQUIRED
    midi:
      device: roland-rd700         # ← Must match device id above
      auto_patch: "Strings"        # ← Must match patch name above
    
    instruments:
      - id: keyboard
        name: "Keyboard"
        midi_device: roland-rd700
    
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

### Step 3: Reference in set.yaml

```yaml
entries:
  - song: example-song.yaml
    arrangement: example-arrangement
```

### Step 4: Enable and Test

```bash
# 1. Run the app
battlestations examples/set.yaml

# 2. Enable MIDI in app (Tab → Toggle "Auto Program Change")

# 3. Navigate to song with Up/Down arrows

# 4. See output:
# "Program Change: Strings on Roland RD-700, channel 0 → program 48"
```

---

## Multi-Instrument MIDI Configuration (NEW!)

If you play multiple instruments in one song (like guitar + synth + keyboard), you can now configure a **separate patch for each instrument**.

### Example: "When You Were Young"

You play three instruments:
- **Guitar** (acoustic, no MIDI)
- **microKorg Synth** (needs "Pad" patch)
- **Roland RD-700** (keyboard, needs "Strings" patch)

### Configuration

```yaml
# In when-you-were-young-multi.yaml
arrangements:
  - id: lead-full
    midi:
      # Optional: Primary device (backward compatible)
      device: roland-rd700
      auto_patch: "Strings"
      
      # NEW: Per-instrument patches
      instrument_patches:
        # Synth gets "Pad" patch
        - instrument_id: synth
          device: korg-microkorg
          auto_patch: "Pad"
        
        # Keyboard gets "Strings" patch
        - instrument_id: keyboard
          device: roland-rd700
          auto_patch: "Strings"
    
    instruments:
      - id: guitar
        name: "Guitar"
        # Acoustic, no MIDI needed
      
      - id: synth
        name: "microKorg Synth"
        midi_device: korg-microkorg
      
      - id: keyboard
        name: "Roland RD-700"
        midi_device: roland-rd700
```

### How It Works

When you navigate to this song:

```
System loads arrangement "lead-full"
    ↓
System sees midi.instrument_patches[] entries
    ↓
For synth:
  ├─ Look up korg-microkorg device
  ├─ Find "Pad" patch
  └─ Send Program Change to channel 1
    ↓
For keyboard:
  ├─ Look up roland-rd700 device
  ├─ Find "Strings" patch
  └─ Send Program Change to channel 0
    ↓
Both synths have correct patches loaded!
```

**Result in console:**
```
Program Change (synth): Pad on Korg microKorg, channel 1 → program 25
Program Change (keyboard): Strings on Roland RD-700, channel 0 → program 48
```

### Key Points

✓ Each instrument can have a **different device**  
✓ Each instrument can have a **different patch**  
✓ All patches load **simultaneously** when you switch songs  
✓ **Fully backward compatible** with existing single-device songs  
✓ **Instrument IDs must match** exactly (synth, keyboard, etc.)  

---

## Troubleshooting Flow

### No Program Change When Navigating Songs

**Check 1: Is MIDI enabled in settings?**
```
Tab → Settings → Look for "Auto Program Change on Song Load"
If OFF: Toggle it ON
If missing: midi-devices.yaml not loaded or invalid
```

**Check 2: Does song have midi configured?**
```yaml
arrangements:
  - id: my-arrangement
    midi:          # ← Must be present
      # Either use legacy mode:
      device: xxx
      auto_patch: yyy
      
      # Or use per-instrument mode:
      # instrument_patches:
      #   - instrument_id: ...
```

**Check 3: Does device exist?**
```yaml
# In midi-devices.yaml, check:
devices:
  - id: xxx      # ← Must match midi.device
    patches:
      yyy:       # ← Must match midi.auto_patch
        program: 48
```

**Check 4: Enable debug logging**
```bash
RUST_LOG=debug battlestations examples/set.yaml 2>&1 | grep -i midi
```

Should show:
```
Program Change: Strings on Roland RD-700, channel 0 → program 48
```

If not showing, check steps 1-3.

---

## Common Mistakes

### Mistake 1: Using `instruments[].midi_device` for Program Change

❌ **Wrong** - This doesn't trigger PC:
```yaml
arrangements:
  - id: example
    instruments:
      - id: keyboard
        midi_device: roland-rd700  # ← Wrong! This is for display/future use
    pages: [...]
```

✅ **Right** - Use `midi.device` and `midi.auto_patch`:
```yaml
arrangements:
  - id: example
    midi:
      device: roland-rd700         # ← Correct! This triggers PC
      auto_patch: "Strings"
    instruments:
      - id: keyboard
        midi_device: roland-rd700  # ← Can also be here for consistency
    pages: [...]
```

### Mistake 2: Mismatched IDs

❌ **Wrong** - Device ID doesn't match:
```yaml
# In song:
midi:
  device: rd700           # ← ID is "rd700"

# In midi-devices.yaml:
devices:
  - id: roland-rd700      # ← ID is "roland-rd700" - NO MATCH!
```

✅ **Right** - IDs must match exactly:
```yaml
# In song:
midi:
  device: roland-rd700    # ← ID is "roland-rd700"

# In midi-devices.yaml:
devices:
  - id: roland-rd700      # ← ID is "roland-rd700" - MATCH!
```

### Mistake 3: Patch ID Case Mismatch

❌ **Wrong** - Case doesn't match:
```yaml
# In song:
midi:
  auto_patch: "strings"   # ← Lowercase "s"

# In midi-devices.yaml:
patches:
  Strings:                # ← Uppercase "S" - NO MATCH!
    program: 48
```

✅ **Right** - Case must match exactly:
```yaml
# In song:
midi:
  auto_patch: "Strings"   # ← Uppercase "S"

# In midi-devices.yaml:
patches:
  Strings:                # ← Uppercase "S" - MATCH!
    program: 48
```

### Mistake 4: Missing auto_patch

❌ **Wrong** - No patch specified:
```yaml
midi:
  device: roland-rd700    # ← Which patch?
  # auto_patch missing!
```

✅ **Right** - Specify patch:
```yaml
midi:
  device: roland-rd700
  auto_patch: "Strings"   # ← Specific patch
```

---

## Documentation Relationship Map

```
docs/04-SONG-FORMAT/
├─ song-structure.md ..................... WHAT - Song YAML schema
├─ midi-integration-guide.md ............. HOW - How MIDI connects (THIS FILE)
└─ device-configuration.md .............. WHERE - Device YAML schema

docs/02-USER-GUIDE/
└─ settings.md ........................... ENABLE - How to turn on MIDI features

examples/
├─ set.yaml ............................. Example set file (annotated)
├─ when-you-were-young-multi.yaml ........ Example song (with MIDI configured)
└─ midi-devices.yaml .................... Example device config
```

---

## See Also

- [Song Structure Reference](song-structure.md) - Complete YAML schema
- [MIDI Device Configuration](device-configuration.md) - Device setup and patches
- [Settings Guide](../02-USER-GUIDE/settings.md) - Enable auto program change
- [Features Overview](../01-FEATURES.md) - Feature status and phases

---

**Last Updated**: 2024-12-07
