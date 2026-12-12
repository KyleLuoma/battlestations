# Battlestations Configuration Structure

> The authoritative schema contract is
> [docs/MASTER_CONFIG_SCHEMA.md](docs/MASTER_CONFIG_SCHEMA.md). This file is a
> directory and operational overview.

## Overview
The `config/` directory contains all configuration, song definitions, and theme files for Battlestations. This document explains the structure, file organization, and how dependencies are resolved.

## Directory Layout

```
config/
├── midi-devices.yaml          # MIDI device definitions (devices, channels, essential patches)
├── settings.yaml              # Application settings (themes, preferences)
├── songs/                      # Song definitions
│   ├── Hangingaround.yaml
│   ├── practice-song.yaml
│   ├── song-card.yaml
│   ├── when-you-were-young-multi.yaml
│   └── ...                     # More song files
├── sets/                       # Song collections/setlists
│   └── set.yaml                # Main setlist (references songs)
├── themes/                     # Color theme definitions
│   └── theme.yaml              # Default theme
└── patches/                    # Instrument patch banks (optional extended definitions)
    └── rd-700-main-bank.yaml   # Complete RD-700 patch bank (200+ patches)
```

## Configuration Files

### 1. `midi-devices.yaml`
**Purpose**: Define all MIDI devices in your setup and their available patches.

**Structure**:
```yaml
devices:
  - id: device-unique-id
    name: "Device Display Name"
    channel: 1              # MIDI channel (1-16)
    banks:                  # (Optional) Bank definitions
      main:
        name: "Bank Name"
        msb: 87
        lsb: 64
    patches:                # Available patches on this device
      patch-id:
        name: "Display Name"
        program: 0          # Program number (0-127)
        bank_msb: 87        # Optional: bank MSB
        bank_lsb: 64        # Optional: bank LSB
        description: "..."
```

**Loading Priority**:
1. Project config directory: `config/midi-devices.yaml`
2. User home config: `~/.config/battlestations/midi-devices.yaml`
3. Fallback: `config/midi-devices.yaml` (current directory)

**Reference External Patch Banks** (Future Feature):
Instead of defining all patches inline, you can reference an external patch bank:
```yaml
devices:
  - id: roland-rd700
    patch_bank_file: "patches/rd-700-main-bank.yaml"
```

### 2. `settings.yaml`
**Purpose**: Store application preferences and settings.

**Example**:
```yaml
theme: default
auto_load_midi_devices: true
default_song_directory: songs/
logging:
  level: info
  location: ~/.battlestations/
```

### 3. `songs/` Directory
**Purpose**: Store individual song definitions.

**Song File Format**:
```yaml
metadata:
  title: "Song Title"
  artist: "Artist Name"
  key: "C Major"
  tempo: 120
  time_signature: "4/4"

structure:
  - section: "Verse"
    bars: 8
    chords: "C Am F G"
    
arrangement:
  - device_id: "roland-rd700"
    patch_id: "strings"
    
instrument_patches:
  - device_id: "roland-rd700"
    patch_id: "strings"
  - device_id: "korg-microkorg"
    patch_id: "pad"
```

**Key Sections**:
- `metadata`: Song information
- `structure`: Song sections and chord progressions
- `arrangement`: Which device plays what
- `instrument_patches`: Program changes to send on load

### 4. `sets/` Directory
**Purpose**: Define setlists (collections of songs in performance order).

**Set File Format**:
```yaml
metadata:
  name: "My Setlist"
  date_created: "2026-12-08"

songs:
  - song_file: "songs/when-you-were-young-multi.yaml"
    order: 1
  - song_file: "songs/Hangingaround.yaml"
    order: 2
```

### 5. `themes/` Directory
**Purpose**: Define color and display themes.

**Theme File Format**:
```yaml
metadata:
  name: "Theme Name"
  author: "Author"

colors:
  background: "#1a1a1a"
  text: "#ffffff"
  accent: "#00ff00"
  
sections:
  verse: "#cccccc"
  chorus: "#ffff00"
  bridge: "#00ccff"
```

### 6. `patches/` Directory
**Purpose**: Store large patch bank definitions (optional).

**Use Case**: When you want to load a complete instrument's patch bank from the manufacturer manual.

**Example: `rd-700-main-bank.yaml`**
- Contains 100+ patches organized by group (Piano, Strings, Pads, etc.)
- Each patch includes: name, program number, bank MSB/LSB
- Can be referenced from `midi-devices.yaml` using `patch_bank_file`

## Dependency Resolution

### Song → Devices
When loading a song:
1. App reads song file from `songs/` directory
2. Looks up devices in `midi-devices.yaml` using `device_id`
3. Looks up patches using `patch_id`
4. If device or patch not found → logs error, skips configuration

### Song → Patches
```yaml
instrument_patches:
  - device_id: "roland-rd700"
    patch_id: "strings"      # Must exist in midi-devices.yaml → roland-rd700 → patches
```

**Resolution Process**:
1. Find device by `device_id` in `midi-devices.yaml`
2. Find patch by `patch_id` in device's `patches` section
3. Extract MIDI message: program number + bank (if defined)
4. Send to device on its configured channel

### Set → Songs
```yaml
songs:
  - song_file: "songs/when-you-were-young-multi.yaml"
```

**Resolution Process**:
1. Resolve relative path: `config/songs/when-you-were-young-multi.yaml`
2. Load song file
3. Apply dependency resolution (Song → Devices)

### Theme Resolution
App looks for theme in this order:
1. Theme specified in CLI argument
2. Theme in `settings.yaml`
3. Default theme in `themes/theme.yaml`

## Loading Order (Application Startup)

1. **Load Settings**: `settings.yaml`
2. **Load MIDI Devices**: `midi-devices.yaml`
   - If patch banks referenced, load those too
3. **Load Initial Song/Set**: From command-line argument or last-loaded
4. **Load Theme**: From settings or default
5. **Apply Settings**: Apply all configuration

## File Formats

### YAML
All configuration files use YAML format for readability and ease of editing.

**Key Rules**:
- Spaces for indentation (not tabs)
- Colons followed by space for key-value pairs
- Lists use dash with space
- Comments use `#`

**Example**:
```yaml
key: value
list:
  - item1
  - item2
nested:
  key: value
```

## Relative Paths

All paths in config files are **relative to the config directory**.

**Examples**:
```yaml
# In a set file:
song_file: "songs/when-you-were-young-multi.yaml"   # ✓ Correct

# In a device file:
patch_bank_file: "patches/rd-700-main-bank.yaml"    # ✓ Correct
```

## Environment Variables

Override config locations using environment variables:

```bash
# Use different config directory
export BATTLESTATIONS_CONFIG=/path/to/config

# Use different songs directory
export BATTLESTATIONS_SONGS=/path/to/songs
```

## Extending Configuration

### Adding a New MIDI Device
1. Edit `midi-devices.yaml`
2. Add device definition with `id`, `name`, `channel`, `patches`
3. Reference patches by `patch_id` in songs

### Adding Patches for Large Instruments
1. Create `patches/device-name-bank.yaml`
2. Define patch groups and patches
3. Reference in `midi-devices.yaml` using `patch_bank_file` (future feature)

### Adding a New Song
1. Create `songs/song-name.yaml`
2. Define metadata, structure, arrangement, and instrument_patches
3. Reference devices and patches from `midi-devices.yaml`
4. Add to a set in `sets/` to include in setlist

### Creating a New Theme
1. Create `themes/theme-name.yaml`
2. Define colors for all UI elements
3. Reference in `settings.yaml` or CLI

## Validation & Error Handling

When loading configuration:
- **Missing file**: Logged as warning, app continues with defaults
- **Invalid YAML**: Logged as error, file skipped
- **Missing device**: Song loads but patch changes fail (logged)
- **Missing patch**: Device loads but patch not available (logged)
- **Invalid channel**: Warning logged, default channel used

## Migration from examples/

If you have existing config in `examples/`:
1. Move to `config/` directory:
   - `examples/midi-devices.yaml` → `config/midi-devices.yaml`
   - `examples/*.yaml` songs → `config/songs/`
   - `examples/set.yaml` → `config/sets/set.yaml`
   - `examples/theme.yaml` → `config/themes/theme.yaml`
   - `examples/settings.yaml` → `config/settings.yaml`

2. Update any references to `examples/` in your deployment

## Future Features (Editable View Mode)

Planned enhancement to allow editing configuration directly in the UI:
- **Toggle Mode**: Press key to switch between read-only and edit mode
- **In-Place Editing**: Edit song structures, patch selections, colors
- **Save/Save As**: Write changes back to YAML files
- **Change Tracking**: Visual indicators for modified values
- **Validation**: Real-time validation of MIDI values and references
