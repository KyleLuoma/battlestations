# Battlestations Examples

This directory contains example YAML configuration files for Battlestations. Use these as templates for your own setups.

---

## 📚 Example Files

### Core Configuration

#### `set.yaml` ⭐ **START HERE**
Your setlist - defines which songs to perform and in what order.

**Key Sections**:
- `title`: Name of your setlist (e.g., "Rehearsal", "Performance Set")
- `view`: Display settings (theme, insets, visible section types)
- `entries`: List of songs and arrangements to perform

**Usage**: 
```bash
./battlestations set.yaml
```

**To add your songs**:
1. Create a song YAML file (see `when-you-were-young-multi.yaml` as template)
2. Add an entry to `set.yaml`:
   ```yaml
   - song: your-song.yaml
     arrangement: arrangement-id
   ```

---

### Song Examples

#### `when-you-were-young-multi.yaml` ⭐ **MULTI-INSTRUMENT EXAMPLE**
Complete example showing the Phase 1.5 multi-instrument architecture.

**Features**:
- Single arrangement with 3 instruments (guitar, microKorg, Roland RD-700)
- 8 sections showing realistic instrument transitions
- Color-coded instruments (#FF8C00 orange, #00BFFF blue, #FF1493 pink)
- MIDI device mapping for synth and keyboard
- Full lyrics and chord charts

**Use this as a template** if you:
- Play multiple instruments in one song
- Want to transition between devices during performance
- Need visual color-coding for instrument changes

**How to create your own**:
1. Copy structure from this file
2. Add your instruments to `instruments:` section
3. Mark sections with active instrument IDs
4. Update pages/sections with your content

---

#### `Hangingaround.yaml`
Working example of a standard song without multi-instrument setup.

**Features**:
- Single arrangement (keyboard)
- Complete song structure
- Chord charts and lyrics
- Good for reference

---

### Device Configuration

#### `midi-devices.yaml`
MIDI device definitions - maps your physical devices to Battlestations.

**Contains**:
- Roland RD-700 (channel 1)
- Korg microKorg (channel 2)
- FM-1 mini-synth variants (channels 3-8)

**To use your own devices**:
1. Add device definitions with:
   - `id`: Unique identifier
   - `name`: Display name
   - `channel`: MIDI channel (0-15)
   - `patches`: Map of patch names to program changes
2. Reference device `id` in song arrangements

**Patch Format**:
```yaml
patches:
  patch-name:
    name: "Display Name"
    program: 42          # MIDI program change value
    bank_msb: 0          # Optional bank select
    bank_lsb: 32         # Optional bank select
    description: "Details about this patch"
```

---

### Display Configuration

#### `theme.yaml`
Color scheme and visual styling for the TUI interface.

**Customizable**:
- Section colors
- Text colors
- Background colors
- Border styles

**Usage**: Reference in `set.yaml`:
```yaml
view:
  theme: theme.yaml
```

---

## 🎯 Common Tasks

### Create a New Multi-Instrument Song

1. **Copy and rename**:
   ```bash
   cp when-you-were-young-multi.yaml my-song.yaml
   ```

2. **Edit the metadata**:
   ```yaml
   schema_version: 1
   id: my-song
   title: My Song Title
   artist: Artist Name
   ```

3. **Define your instruments**:
   ```yaml
   arrangements:
     - id: lead
       instruments:
         - id: guitar
           name: Guitar
           color: "#FF8C00"
         - id: synth
           name: Synth
           color: "#00BFFF"
           midi_device: korg-microkorg
   ```

4. **Add sections with active instruments**:
   ```yaml
   sections:
     - type: lyric_cues
       title: Verse
       instruments: ["guitar", "synth"]
       lines:
         - segments:
             - events: []
               lyrics: "Your lyrics here"
   ```

5. **Add to your setlist** (`set.yaml`):
   ```yaml
   entries:
     - song: my-song.yaml
       arrangement: lead
   ```

### Add a New MIDI Device

1. **Get device info**:
   - MIDI channel (1-16)
   - Program change numbers for each patch
   - Bank select values (if multi-bank device)

2. **Add to `midi-devices.yaml`**:
   ```yaml
   - id: my-device
     name: My Device Name
     channel: 2
     patches:
       patch1:
         name: "Patch 1"
         program: 10
       patch2:
         name: "Patch 2"
         program: 11
   ```

3. **Reference in song**:
   ```yaml
   instruments:
     - id: my-instrument
       name: My Instrument
       midi_device: my-device
   ```

### Customize Display Settings

Edit `set.yaml` view section:
```yaml
view:
  theme: theme.yaml          # Color scheme
  ascii_borders: true        # Use ASCII or unicode borders
  visible_sections:          # Only show these section types
    - lyric_cues
    - cue
  insets:                    # Safe area margins
    top: 3
    right: 6
    bottom: 3
    left: 6
```

---

## 📋 YAML Structure Reference

### Song File Structure
```yaml
schema_version: 1
id: unique-identifier
title: Song Title
artist: Artist Name

arrangements:
  - id: arrangement-id
    role: Arrangement Role
    
    # Phase 1.5: Multiple instruments in one arrangement
    instruments:
      - id: instrument-id
        name: Display Name
        color: "#RRGGBB"           # Optional hex color
        midi_device: device-id     # Optional MIDI device
    
    # Song content
    pages:
      - id: page-id
        sections:
          - type: lyric_cues
            title: Section Title
            instruments:           # Phase 1.5: Mark active instruments
              - instrument-id
            lines:
              - segments:
                  - events: []
                    lyrics: "Line 1"
                  - events:
                      - type: chord
                        value: C
                    lyrics: "Line 2"
```

### Set File Structure
```yaml
schema_version: 1
id: setlist-id
title: Setlist Name

view:
  theme: theme.yaml
  ascii_borders: true
  insets:
    top: 3
    right: 6
    bottom: 3
    left: 6

entries:
  - song: song-file.yaml
    arrangement: arrangement-id
```

---

## 🎓 Design Patterns

### Pattern 1: Multi-Instrument Song (Recommended)
**When**: You play multiple instruments in one song

**Structure**: One arrangement with multiple instruments
```
Song Entry → Arrangement (lead-full)
  ├─ Instrument: Guitar (#FF8C00)
  ├─ Instrument: Synth (#00BFFF, MIDI device)
  └─ Instrument: Keyboard (#FF1493, MIDI device)
```

**Navigation**: Scroll left/right to move through sections  
**Benefit**: Smooth performance, instrument changes in one entry

**Example**: `when-you-were-young-multi.yaml`

### Pattern 2: Different Arrangements of One Song
**When**: Band members each have their own part

**Structure**: Multiple entries, each with different arrangement
```
Setlist
├─ Song (Keyboard arrangement)
├─ Song (Bass arrangement)
└─ Song (Drums arrangement)
```

**Navigation**: Up/Down to switch between parts  
**Benefit**: Each member sees their specific role

**How to create**:
1. Create one song with multiple `arrangements`
2. Add multiple entries in setlist, each pointing to different arrangement

---

## ✅ Verification

After creating your examples, verify they load correctly:

```bash
# Build and run
export PATH=$HOME/.cargo/bin:$PATH
cargo build --release
./target/release/battlestations set.yaml

# Or deploy to Pi
./deploy.sh mind@10.0.0.56
```

---

## 🔗 Related Documentation

- **PHASE_1_5_QUICK_START.md** - Quick guide for creating multi-instrument songs
- **MULTI_INSTRUMENT_DESIGN.md** - Full architecture specification
- **BUILD_AND_DEPLOY_GUIDE.md** - Build and deployment procedures
- **INDEX.md** - Complete project documentation index

---

## 📝 Notes

- All example files use `schema_version: 1`
- File paths are relative to working directory
- YAML is strict about indentation (use 2 spaces)
- Instrument IDs must be unique within an arrangement
- Section instrument lists must reference defined instrument IDs
- Colors are optional (UI will use defaults if not specified)
- MIDI device is optional (supports acoustic instruments)

---

**Last Updated**: Phase 1.5 Multi-Instrument Architecture  
**Examples Updated**: Dec 7, 2026
