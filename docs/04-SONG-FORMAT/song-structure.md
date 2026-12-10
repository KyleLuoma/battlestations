# Song Structure & Format Reference

The Battlestations song format defines musical arrangements with lyrics, chords, and optional MIDI routing. This document explains the YAML schema and how to structure songs properly.

## Quick Overview

A song has:
- **Metadata** (title, artist, ID)
- **Arrangements** (different versions/instruments of the song)
- **Pages** (logical sections of the arrangement)
- **Sections** (content blocks with lyrics, chords, etc.)

```yaml
title: "Song Title"
artist: "Artist Name"
arrangements:
  - id: keyboard-version
    role: "Description"
    pages:
      - id: page-1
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

---

## Schema Version

```yaml
schema_version: 1
```

Always use version 1. This ensures compatibility and validation.

---

## Song Metadata

```yaml
id: unique-song-id
title: "Song Title"
artist: "Artist Name"
```

### Fields

- **id**: Unique identifier (lowercase, hyphens OK, no spaces). Used internally for reference.
- **title**: Display name shown in UI
- **artist**: Artist/composer name

### Example

```yaml
id: when-you-were-young
title: "When You Were Young"
artist: "The Killers"
```

---

## Arrangements

An **Arrangement** is a specific performance version of a song. The same song can have multiple arrangements (keyboard version, synth version, etc.).

```yaml
arrangements:
  - id: keyboard-lead
    role: "Keyboard (Full Performance)"
    instruments: [...]
    pages: [...]
```

### Arrangement Fields

#### `id` (required)
Unique identifier within the song. Used to reference in set files.

**Example**: `keyboard-lead`, `synth-version`, `acoustic`

#### `role` (required)
Human-readable description of this arrangement's role. Shown in UI.

**Example**: "Keyboard (Full Performance)", "Synth Layer", "Rhythm Guitar"

#### `instruments` (optional)
List of all instruments used in this arrangement. Each instrument can have optional MIDI routing.

```yaml
instruments:
  - id: keyboard
    name: "Roland RD-700"
    color: "#FF1493"
    midi_device: rd700
  
  - id: synth
    name: "Korg microKorg"
    color: "#00BFFF"
    midi_device: korg-microkorg
```

**Instrument Fields:**
- **id**: Internal identifier (referenced in sections)
- **name**: Display name
- **color**: Optional hex color (#RRGGBB) for color-coding
- **midi_device**: Optional MIDI device ID (from midi-devices.yaml)

#### `midi` (optional) - MIDI Configuration
Arrangement-level MIDI routing and program change configuration.

Supports both single-device (legacy) and multi-instrument patch configuration:

**Single Device Mode** (Legacy - Still Supported):
```yaml
midi:
  device: rd700
  auto_patch: "Piano"
```

**Multi-Instrument Mode** (Recommended for Multiple Instruments):
```yaml
midi:
  instrument_patches:
    - instrument_id: keyboard
      device: rd700
      auto_patch: "Grand Piano"
    - instrument_id: synth
      device: korg-microkorg
      auto_patch: "Pad"
```

**All Options**:
```yaml
midi:
  # Legacy configuration (single device - optional)
  device: rd700                    # Primary MIDI device ID
  auto_patch: "Piano"              # Patch to load automatically
  
  # Multi-instrument configuration (recommended - optional)
  instrument_patches:              # Per-instrument patch mapping
    - instrument_id: keyboard      # Must match instruments[].id
      device: rd700                # Device ID from midi-devices.yaml
      auto_patch: "Grand Piano"    # Patch name on that device
    - instrument_id: synth
      device: korg-microkorg
      auto_patch: "Pad"
  
  # Other MIDI features
  secondary_devices: []            # Additional devices (future use)
  through_enabled: false           # MIDI input passthrough (Phase 4+)
  arpeggiator_enabled: false       # Enable arpeggiator (Phase 5+)
```

**MIDI Fields:**

- **device** (optional): Primary MIDI device ID (from midi-devices.yaml). Legacy mode for single device.
  
- **auto_patch** (optional): Patch name to load when entering this arrangement. Used with **device** for single-device mode.
  
- **instrument_patches** (optional): Array of per-instrument MIDI configuration. **NEW in Phase 2.5**
  - **instrument_id**: Must match an ID from the arrangement's `instruments[]` array
  - **device**: Device ID from midi-devices.yaml
  - **auto_patch**: Patch name to load on that device
  - Each entry sends a separate MIDI Program Change when the arrangement loads
  
- **secondary_devices** (optional): List of secondary device IDs (future use)
  
- **through_enabled** (optional): Enable MIDI input passthrough (Phase 4+)
  
- **arpeggiator_enabled** (optional): Enable arpeggiator (Phase 5+)

**Usage Notes:**

- If both `device`/`auto_patch` and `instrument_patches` are specified, **both execute**
- Use `device`/`auto_patch` for single-instrument arrangements
- Use `instrument_patches` for multi-instrument arrangements
- All patches load **simultaneously** when you navigate to the arrangement
- Requires "Auto Program Change on Song Load" enabled in settings (Tab menu)
- If a device or patch is not found, the PC is skipped (logged to console)

**Example: Multi-Instrument Song** (Recommended):
```yaml
arrangements:
  - id: full-performance
    role: "Guitar + Keyboard + Synth"
    
    instruments:
      - id: guitar
        name: "Guitar"
      - id: keyboard
        name: "Roland RD-700"
        midi_device: rd700
      - id: synth
        name: "Korg microKorg"
        midi_device: korg-microkorg
    
    # Multi-instrument MIDI configuration
    midi:
      instrument_patches:
        - instrument_id: keyboard
          device: rd700
          auto_patch: "Strings"
        - instrument_id: synth
          device: korg-microkorg
          auto_patch: "Pad"
```

#### `pages` (required)
List of pages in this arrangement. At least one page required.

---

## Pages

A **Page** is a logical section of content. It may span multiple screens.

```yaml
pages:
  - id: verse-chorus
    sections: [...]
  
  - id: bridge-outro
    sections: [...]
```

### Page Fields

#### `id` (required)
Unique identifier within the arrangement.

**Example**: `verse-chorus`, `intro`, `bridge`

#### `sections` (required)
List of content sections. At least one required.

---

## Sections

A **Section** is a content block containing lyrics, chords, cues, etc.

```yaml
sections:
  - type: lyric_cues
    title: "Verse 1"
    instruments: ["keyboard", "synth"]
    lines:
      - segments:
          - events:
              - type: chord
                value: C
            lyrics: "Lyric line "
          - events:
              - type: chord
                value: G
            lyrics: "1"
      - segments:
          - events: []
            lyrics: "Lyric line 2"
```

### Section Fields

#### `type` (required)
Content type. Determines how content is displayed.

**Allowed values:**
- `lyric_cues` - Lyric text with events anchored to lyric positions
- `melody` - Melodic notation
- `guitar_effects` - Effect settings
- `synth_patch` - Synth patch information
- `sample` - Sample or recording references
- `cue` - Performance cues/notes

#### `title` (required)
Section name shown in UI.

**Example**: "Verse 1", "Chorus", "Bridge", "Intro"

#### `instruments` (optional)
Instrument IDs active in this section. References instrument IDs from arrangement's `instruments` list.

```yaml
instruments: ["keyboard", "synth"]
```

If empty or omitted:
- For **first section**: All instruments from arrangement active
- For **later sections**: Inherits instruments from previous section

**When to use:**
- Specify when instruments **change** within the song
- Use to highlight which instrument plays which part
- Enables color-coded display of instrument changes

#### `lines` (`lyric_cues` only, required)
Ordered lyric lines. Each line contains one or more ordered segments.

```yaml
lines:
  - segments:
      - events:
          - type: chord
            value: Em
        lyrics: "You sit there "
      - events:
          - type: chord
            value: Am
        lyrics: "in your heartache"
```

An event starts when its segment begins. A segment can have no events, or
empty lyrics for an instrumental event.

Supported initial event kinds:

- `chord`: `type` and `value`
- `sample`: `type` and `value`
- `cue`: `type` and `value`
- `midi_patch`: `type`, `device`, and `patch`
- `effect`: `type`, `device`, and `preset`

The first event marker is displayed inline, for example:

```text
[Em] You sit there [Am] in your heartache
```

#### `content` (other section types only, required)
List of plain content lines.

---

## Complete Example: Multi-Instrument Song with Per-Instrument MIDI

This example demonstrates the recommended pattern for multi-instrument performances where each instrument loads its own patch automatically:

```yaml
schema_version: 1
id: when-you-were-young
title: "When You Were Young"
artist: "The Killers"

arrangements:
  - id: lead-full
    role: "Guitar + Keyboard + Synth (Full Performance)"
    
    # Define all instruments in this arrangement
    instruments:
      - id: guitar
        name: "Acoustic Guitar"
        color: "#FF8C00"           # Orange
        # Acoustic - no MIDI needed
      
      - id: keyboard
        name: "Roland RD-700"
        color: "#FF1493"           # Deep pink
        midi_device: rd700
      
      - id: synth
        name: "Korg microKorg"
        color: "#00BFFF"           # Deep sky blue
        midi_device: korg-microkorg
    
    # MIDI configuration - Per-instrument patches load automatically
    midi:
      # Optional: Primary device (backward compatible)
      device: rd700
      auto_patch: "Strings"
      
      # NEW: Each instrument gets its own patch
      instrument_patches:
        - instrument_id: keyboard
          device: rd700
          auto_patch: "Strings"
        - instrument_id: synth
          device: korg-microkorg
          auto_patch: "Pad"
    
    # Arrangement content with instrument switching
    pages:
      - id: full-song
        sections:
          # Intro - guitar only
          - type: lyric_cues
            title: "Intro"
            instruments: ["guitar"]
            lines:
              - segments:
                  - events: [{ type: chord, value: Em }]
                    lyrics: ""
                  - events: [{ type: chord, value: Am }]
                    lyrics: ""
          
          # Verse - guitar and synth
          - type: lyric_cues
            title: "Verse 1"
            instruments: ["guitar", "synth"]
            lines:
              - segments:
                  - events: [{ type: chord, value: Em }]
                    lyrics: "You sit there "
                  - events: [{ type: chord, value: Am }]
                    lyrics: "in your heartache"
              - segments:
                  - events: []
                    lyrics: "Waiting on some beautiful boy to"
              - segments:
                  - events: []
                    lyrics: "To save you from your ways"
          
          # Chorus - keyboard takes the lead
          - type: lyric_cues
            title: "Chorus"
            instruments: ["keyboard"]
            lines:
              - segments:
                  - events: [{ type: chord, value: F }]
                    lyrics: "If you ever were alone"
              - segments:
                  - events: [{ type: chord, value: Bb }]
                    lyrics: "Forget about it now"
              - segments:
                  - events: [{ type: chord, value: F }]
                    lyrics: "'Cause everybody knows"
          
          # Verse 2 - back to guitar and synth
          - type: lyric_cues
            title: "Verse 2"
            instruments: ["guitar", "synth"]
            lines:
              - segments:
                  - events: []
                    lyrics: "And God rest your soul"
              - segments:
                  - events: []
                    lyrics: "I loved you so much"
          
          # Bridge - all three instruments
          - type: lyric_cues
            title: "Bridge"
            instruments: ["guitar", "keyboard", "synth"]
            lines:
              - segments:
                  - events: [{ type: chord, value: Dm }]
                    lyrics: "Oh, and what did you think"
              - segments:
                  - events: [{ type: chord, value: Bb }]
                    lyrics: "I would say to that?"
```

**Key Features Demonstrated:**
- ✓ Three instruments with different roles
- ✓ Acoustic guitar (no MIDI)
- ✓ Each MIDI instrument gets its own patch via `instrument_patches`
- ✓ Sections specify which instruments are playing
- ✓ Patches load automatically when arrangement is selected
- ✓ Backward compatible (old `device`/`auto_patch` still works)

**When You Navigate to This Song:**
```
System loads "lead-full" arrangement
  ↓
System sees instrument_patches[] array
  ↓
Sends Program Change for keyboard → "Strings" (program 48)
Sends Program Change for synth → "Pad" (program 25)
  ↓
Console output:
  Program Change (keyboard): Strings on Roland RD-700, channel 0 → program 48
  Program Change (synth): Pad on Korg microKorg, channel 1 → program 25
  ↓
Both instruments ready to play!
```

---

## Legacy Example: Single-Instrument Song

For simpler songs without instrument changes or with only one MIDI device:

```yaml
schema_version: 1
id: simple-song
title: "Simple Song"
artist: "Simple Artist"

arrangements:
  - id: keyboard-version
    role: "Keyboard"
    
    instruments:
      - id: keyboard
        name: "Roland RD-700"
        midi_device: rd700
    
    # Simple MIDI configuration (legacy single-device mode)
    midi:
      device: rd700
      auto_patch: "Grand Piano"
    
    pages:
      - id: full-song
        sections:
          - type: lyric_cues
            title: "Verse"
            lines:
              - segments:
                  - events: [{ type: chord, value: Em }]
                    lyrics: "Oh when you "
                  - events: [{ type: chord, value: Am }]
                    lyrics: "hear this song"
              - segments:
                  - events: []
                    lyrics: "Remember to play along"
          
          - type: lyric_cues
            title: "Chorus"
            lines:
              - segments:
                  - events: []
                    lyrics: "Na na na na"
              - segments:
                  - events: []
                    lyrics: "Na na na na"
```

---

## MIDI Integration

### How Program Changes Work

1. **User navigates to arrangement** (using Up/Down keys)
2. **MIDI settings "auto program change" is enabled** (Tab → Settings)
3. **System checks arrangement's `midi.device` and `midi.auto_patch`**
4. **System loads device from `midi-devices.yaml`**
5. **System looks up patch name and finds program number**
6. **System sends MIDI Program Change message**
7. **Device changes to new patch**

### Configuring MIDI in Arrangements

```yaml
arrangements:
  - id: keyboard-arrangement
    role: "Keyboard"
    
    # MIDI configuration - triggers program change on song load
    midi:
      device: rd700           # Device ID from midi-devices.yaml
      auto_patch: "Piano"     # Patch name from device patches
    
    pages: [...]
```

### Understanding Device and Patch

**Device** (from `midi-devices.yaml`):
```yaml
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 0
    patches:
      Piano:
        program: 0
        name: "Grand Piano"
```

**Arrangement** references device and patch:
```yaml
midi:
  device: rd700           # ← Matches device.id
  auto_patch: "Piano"    # ← Matches device.patches key
```

**Result**: Sends `Program Change 0` on channel 0 to load Piano

### No Instruments vs. With Instruments

**Without instruments** (legacy, program change only):
```yaml
arrangements:
  - id: keyboard
    role: "Keyboard"
    midi:
      device: rd700
      auto_patch: "Piano"
    pages: [...]
```

**With instruments** (color-coded display):
```yaml
arrangements:
  - id: keyboard
    role: "Keyboard"
    
    instruments:
      - id: keyboard
        name: "Keyboard"
        color: "#FF1493"
        midi_device: rd700
    
    midi:
      device: rd700
      auto_patch: "Piano"
    
    pages:
      - id: full
        sections:
          - type: lyric_cues
            title: "Verse"
            instruments: ["keyboard"]  # ← Color-codes section
            lines: [...]
```

---

## Best Practices

### 1. Use Clear IDs
```yaml
# Good
id: verse-chorus
id: keyboard-lead
id: synth-layer

# Avoid
id: v1
id: arr1
```

### 2. Organize Content Logically
One page = approximately one performance "section"
```yaml
pages:
  - id: intro-verse-chorus
    sections: [intro, verse, verse, chorus]
  
  - id: bridge-finale
    sections: [bridge, chorus, outro]
```

### 3. Use Section Instruments to Mark Changes
```yaml
sections:
  - type: lyric_cues
    title: "Verse"
    instruments: ["guitar", "bass"]  # Both playing
    lines: [...]
  
  - type: lyric_cues
    title: "Chorus"
    instruments: ["keyboard"]         # Instrument changes!
    lines: [...]
```

### 4. Provide Complete Patch Information
```yaml
# Good - clear what patch this is
midi:
  device: rd700
  auto_patch: "Grand Piano"

# Incomplete - which patch?
midi:
  device: rd700
```

### 5. Reference Devices That Exist
Ensure the `device` ID in `midi` matches a device in `midi-devices.yaml`:

**Song:**
```yaml
midi:
  device: rd700  # ← Must exist in midi-devices.yaml
```

**midi-devices.yaml:**
```yaml
devices:
  - id: rd700    # ← Matches!
    name: "Roland RD-700"
    channel: 0
```

---

## Common Patterns

### Pattern 1: Multi-Instrument Song with Patch Changes

```yaml
arrangements:
  - id: full-setup
    role: "Keyboard + Synth (Full)"
    
    instruments:
      - id: keyboard
        name: "Keyboard"
        midi_device: rd700
      
      - id: synth
        name: "Synth"
        midi_device: korg
    
    midi:
      device: rd700          # Primary device
      auto_patch: "Strings"
    
    pages:
      - id: full
        sections:
          - type: lyric_cues
            title: "Verse"
            instruments: ["keyboard", "synth"]
            lines: [...]
          
          - type: lyric_cues
            title: "Chorus"
            instruments: ["keyboard"]
            lines: [...]
```

### Pattern 2: Multiple Arrangements of Same Song

Create separate entries in `set.yaml`:

```yaml
entries:
  - song: mysong.yaml
    arrangement: keyboard-version
  
  - song: mysong.yaml
    arrangement: synth-version
```

Each arrangement is a separate entry in the song list.

### Pattern 3: Multiple Pages for Long Song

```yaml
pages:
  - id: intro-verse-chorus-1
    sections:
      - type: lyric_cues
        title: "Intro"
        lines: [...]
      - type: lyric_cues
        title: "Verse 1"
        lines: [...]
      - type: lyric_cues
        title: "Chorus"
        lines: [...]
  
  - id: verse-2-bridge
    sections:
      - type: lyric_cues
        title: "Verse 2"
        lines: [...]
      - type: lyric_cues
        title: "Bridge"
        lines: [...]
  
  - id: final-chorus-outro
    sections:
      - type: lyric_cues
        title: "Chorus"
        lines: [...]
      - type: lyric_cues
        title: "Outro"
        lines: [...]
```

---

## Validation Rules

### Required Fields
- `schema_version` - Must be 1
- `id` - Unique song identifier
- `title` - Song title
- `artist` - Artist name
- `arrangements` - At least one arrangement
- Each arrangement must have:
  - `id` - Unique within song
  - `role` - Description
  - `pages` - At least one page
- Each page must have:
  - `id` - Unique within arrangement
  - `sections` - At least one section
- Each section must have:
  - `type` - Valid section type
  - `title` - Section name
  - `content` - Content list (can be empty)

### Field Constraints
- IDs must be unique at their level
- No unknown fields (validation fails)
- Colors (if present) must be valid hex: `#RRGGBB`
- Section types must match allowed values
- Device references must match device IDs in midi-devices.yaml

### MIDI Validation

**Legacy Mode** (`device` + `auto_patch`):
- If `device` is set, it must exist in midi-devices.yaml
- If `auto_patch` is set, it must exist on the device
- Both can be set independently

**Multi-Instrument Mode** (`instrument_patches`):
- Each `instrument_id` must match an ID in the arrangement's `instruments[]`
- Each `device` must exist in midi-devices.yaml
- Each `auto_patch` must exist on that device
- Duplicate `instrument_id` values not allowed
- Empty array is valid (no patches load)

**Mixed Mode** (both `device`/`auto_patch` and `instrument_patches`):
- Both configurations are valid
- Both execute when arrangement loads
- Legacy config executes first, then per-instrument patches

---

## Troubleshooting

### "Device not found: rd700"
**Problem**: Song references device that doesn't exist
**Solution**: 
1. Check `midi-devices.yaml` has device with matching ID
2. Check spelling (case-sensitive)
3. Verify device is in same directory or correct path
4. If using `instrument_patches`, verify device in that array matches

### "Patch not found: Piano"
**Problem**: Song references patch that device doesn't have
**Solution**:
1. Check device has patch with exact name
2. Patch names are case-sensitive
3. Verify patch key matches device.patches in YAML
4. If using `instrument_patches`, verify patch exists on the right device

### No Program Change Sent
**Problem**: Settings enabled, MIDI connected, but no sound change
**Solution**:
1. Check `midi.device` is set (legacy mode) OR `midi.instrument_patches` populated (multi-instrument)
2. Check `midi.auto_patch` is set for each patch entry
3. Enable auto program change: Tab → Toggle "Auto Program Change on Song Load"
4. Enable logging: `RUST_LOG=debug`
5. Check MIDI monitor for messages
6. Verify device MIDI channel matches

### "Invalid arrangement: instrument_id references unknown instrument"
**Problem**: `instrument_patches` references instrument that doesn't exist
**Solution**:
1. Check `instrument_id` matches exactly (case-sensitive)
2. Verify ID exists in arrangement's `instruments[]` array
3. Add instrument to `instruments[]` if needed

### Instruments Not Showing Colors
**Problem**: Sections have instruments but no colors appear
**Solution**:
1. Check `instruments` list has `color` fields
2. Colors must be hex format: `#RRGGBB`
3. Section's `instruments` field references correct IDs
4. Verify terminal supports colors

### Only One Instrument Getting Patch
**Problem**: Using `instrument_patches` but only one device receives PC
**Solution**:
1. Verify all entries in `instrument_patches` are configured correctly
2. Check MIDI console output for all patches
3. Verify each device is on correct MIDI channel
4. Check midi-devices.yaml has all devices configured

---

## See Also

- [MIDI Integration Guide](midi-integration-guide.md) - How MIDI program changes work
- [Multi-Instrument MIDI Configuration](multi-instrument-midi-configuration.md) - Design and implementation details
- [MIDI Device Configuration](device-configuration.md) - Device setup and patch mapping
- [Settings Guide](../02-USER-GUIDE/settings.md) - Enable auto program change
- [Navigation Guide](../02-USER-GUIDE/navigation.md) - How to navigate songs
- [Multi-Instrument Support](../05-FEATURES/multi-instrument.md) - Feature details

---

**Last Updated**: 2024-12-07  
**Latest Changes**: Added multi-instrument MIDI patch configuration documentation

