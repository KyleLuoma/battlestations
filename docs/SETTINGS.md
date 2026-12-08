# Settings Menu - Implementation Complete

## Overview
A settings menu system has been added to Battlestations, allowing you to configure application behavior and MIDI options.

## Accessing Settings
Press **`s`** to open the settings menu. Press **`Esc`** to exit.

## Available Settings

### MIDI Options

#### Auto Program Change on Load
- **Default**: OFF (`false`)
- **Description**: When enabled, Battlestations will automatically send a MIDI program change to the specified device when you load a song
- **How it works**:
  - When you switch to a song with a MIDI arrangement that has `auto_patch` defined, the app will immediately send that program change
  - The program change and bank settings come from the patch definition in your MIDI device configuration
  - Useful for automatic setup when performing, minimizing manual device control
- **To toggle**: Open settings menu (press `s`), then press `Space` to toggle the setting on/off

## Configuration Files

Settings are stored at: `~/.config/battlestations/settings.yaml` (Linux/Mac) or `%APPDATA%\battlestations\settings.yaml` (Windows)

Example settings.yaml:
```yaml
schema_version: 1
midi:
  auto_program_change_on_load: false
```

## Program Changes in Songs

To use auto program changes, define patches in your MIDI device config and reference them:

```yaml
arrangements:
  - id: synth
    role: Microorg Synth
    midi:
      device: korg-microkorg
      auto_patch: "electric_piano"  # Will load on song switch if auto_program_change_on_load is ON
```

The patch must be defined in your `midi-devices.yaml`:
```yaml
devices:
  - id: korg-microkorg
    name: Korg Microkorg
    channel: 2
    patches:
      electric_piano:
        name: Electric Piano
        program: 15
        bank_msb: 0
```

## Keyboard Controls
- **s**: Open Settings (when not in settings menu)
- **Space**: Toggle currently selected setting
- **Esc**: Close Settings menu

## Implementation Details

### Code Changes
- **New file**: `src/settings.rs` - Settings data structures and persistence
- **Updated**: `src/session.rs` - Added settings state and OpenSettings/CloseSettings commands
- **Updated**: `src/ui.rs` - Added settings popup rendering (draw_settings function)
- **Updated**: `src/main.rs` - Keyboard handling for 's' key and settings loading/saving
- **Updated**: `Cargo.toml` - Added `dirs` crate dependency

### How It Works
1. On startup, settings are loaded from `~/.config/battlestations/settings.yaml`
2. If the file doesn't exist, defaults are used
3. Settings are saved to disk when changed in the menu
4. Settings can be referenced by game logic to trigger behaviors like auto program changes

### Future Extensions
The settings system is designed for easy extension:
1. Add new fields to `Settings` struct
2. Add new MIDI settings to `MidiSettings` struct
3. Update `draw_settings()` to display new options
4. Add keyboard handlers in `main.rs` for new settings
5. Settings automatically persist to YAML
