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
          - type: lyrics
            title: "Verse"
            instruments: ["keyboard"]
            content: ["Line 1", "Line 2"]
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

```yaml
midi:
  device: rd700
  auto_patch: "Piano"
  secondary_devices: []
  through_enabled: false
```

**MIDI Fields:**
- **device**: Primary MIDI device ID (from midi-devices.yaml)
- **auto_patch**: Patch name to load when entering this arrangement (triggers program change)
- **secondary_devices**: List of secondary device IDs
- **through_enabled**: Enable MIDI input passthrough (Phase 4+)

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
  - type: lyrics
    title: "Verse 1"
    instruments: ["keyboard", "synth"]
    content:
      - "Lyric line 1"
      - "Lyric line 2"
      - "Lyric line 3"
```

### Section Fields

#### `type` (required)
Content type. Determines how content is displayed.

**Allowed values:**
- `lyrics` - Lyric text
- `chord_chart` - Chord notations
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

#### `content` (required)
List of content lines. Can be empty.

```yaml
content:
  - "First line"
  - "Second line"
  - "Third line"
```

---

## Complete Example: Multi-Instrument Song

```yaml
schema_version: 1
id: example-song
title: "Example Song"
artist: "Example Artist"

arrangements:
  - id: full-performance
    role: "Keyboard + Synth (Full Performance)"
    
    # Define all instruments in this arrangement
    instruments:
      - id: keyboard
        name: "Roland RD-700"
        color: "#FF1493"      # Deep pink
        midi_device: rd700
      
      - id: synth
        name: "Korg microKorg"
        color: "#00BFFF"      # Deep sky blue
        midi_device: korg-microkorg
    
    # MIDI configuration
    midi:
      device: rd700
      auto_patch: "Grand Piano"
    
    # Arrangement content
    pages:
      - id: verse-chorus
        sections:
          # Intro - keyboard only
          - type: chord_chart
            title: "Intro"
            instruments: ["keyboard"]
            content:
              - "Em   Am"
              - "Em   Am"
          
          # Verse - both instruments
          - type: lyrics
            title: "Verse 1"
            instruments: ["keyboard", "synth"]
            content:
              - "Line 1 of verse"
              - "Line 2 of verse"
          
          # Chorus - synth takes over
          - type: lyrics
            title: "Chorus"
            instruments: ["synth"]
            content:
              - "Line 1 of chorus"
              - "Line 2 of chorus"
          
          # Bridge - back to keyboard
          - type: lyrics
            title: "Bridge"
            instruments: ["keyboard"]
            content:
              - "Bridge line 1"
              - "Bridge line 2"
```

---

## Single-Instrument Example

For simpler songs without instrument changes:

```yaml
schema_version: 1
id: simple-song
title: "Simple Song"
artist: "Simple Artist"

arrangements:
  - id: basic
    role: "Rhythm Guitar"
    pages:
      - id: full-song
        sections:
          - type: chord_chart
            title: "Verse"
            content:
              - "Em   Am"
              - "Em   Am"
          
          - type: lyrics
            title: "Verse Lyrics"
            content:
              - "Oh when you hear this song"
              - "Remember to play along"
          
          - type: lyrics
            title: "Chorus"
            content:
              - "Na na na na"
              - "Na na na na"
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
          - type: lyrics
            title: "Verse"
            instruments: ["keyboard"]  # ← Color-codes section
            content: [...]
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
  - type: lyrics
    title: "Verse"
    instruments: ["guitar", "bass"]  # Both playing
    content: [...]
  
  - type: lyrics
    title: "Chorus"
    instruments: ["keyboard"]         # Instrument changes!
    content: [...]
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
          - type: lyrics
            title: "Verse"
            instruments: ["keyboard", "synth"]
            content: [...]
          
          - type: lyrics
            title: "Chorus"
            instruments: ["keyboard"]
            content: [...]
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
      - type: chord_chart
        title: "Intro"
        content: [...]
      - type: lyrics
        title: "Verse 1"
        content: [...]
      - type: lyrics
        title: "Chorus"
        content: [...]
  
  - id: verse-2-bridge
    sections:
      - type: lyrics
        title: "Verse 2"
        content: [...]
      - type: lyrics
        title: "Bridge"
        content: [...]
  
  - id: final-chorus-outro
    sections:
      - type: lyrics
        title: "Chorus"
        content: [...]
      - type: lyrics
        title: "Outro"
        content: [...]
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

---

## Troubleshooting

### "Device not found: rd700"
**Problem**: Song references device that doesn't exist
**Solution**: 
1. Check `midi-devices.yaml` has device with matching ID
2. Check spelling (case-sensitive)
3. Verify device is in same directory or correct path

### "Patch not found: Piano"
**Problem**: Song references patch that device doesn't have
**Solution**:
1. Check device has patch with exact name
2. Patch names are case-sensitive
3. Verify patch key matches device.patches in YAML

### No Program Change Sent
**Problem**: Settings enabled, MIDI connected, but no sound change
**Solution**:
1. Check `midi.device` is set in arrangement
2. Check `midi.auto_patch` is set
3. Enable logging: `RUST_LOG=debug`
4. Check MIDI monitor for messages
5. Verify device MIDI channel matches

### Instruments Not Showing Colors
**Problem**: Sections have instruments but no colors appear
**Solution**:
1. Check `instruments` list has `color` fields
2. Colors must be hex format: `#RRGGBB`
3. Section's `instruments` field references correct IDs
4. Verify terminal supports colors

---

## See Also

- [MIDI Device Configuration](device-configuration.md) - Device setup and patch mapping
- [Settings Guide](../02-USER-GUIDE/settings.md) - Enable auto program change
- [Navigation Guide](../02-USER-GUIDE/navigation.md) - How to navigate songs
- [Multi-Instrument Support](../05-FEATURES/multi-instrument.md) - Feature details

---

**Last Updated**: 2024-12-07
