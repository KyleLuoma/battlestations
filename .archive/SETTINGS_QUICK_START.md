# Settings Menu - Quick Start

## Open Settings
Press **`s`** while playing

## Toggle Setting
Press **`Space`** to toggle "Auto Program Change on Load" on/off

## Close Settings
Press **`Esc`**

## What's Auto Program Change?

When enabled, Battlestations will automatically send MIDI program changes when you switch songs.

**Example workflow:**
1. Enable "Auto Program Change on Load" in settings
2. Set up your song with:
   ```yaml
   midi:
     device: "korg-microkorg"
     auto_patch: "electric_piano"
   ```
3. Switch to that song
4. 🎹 Microkorg instantly loads "Electric Piano" patch
5. Play! No need to manually select the patch on the device

## Settings File

Located at: `~/.config/battlestations/settings.yaml`

```yaml
schema_version: 1
midi:
  auto_program_change_on_load: false   # Set to true to enable
```

## Program Changes in Songs

Define patches in your MIDI device config:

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
      strings:
        name: Warm Strings
        program: 48
```

Then reference in your song:

```yaml
arrangements:
  - id: synth
    role: Keys
    midi:
      device: korg-microkorg
      auto_patch: "electric_piano"  # Auto-loads when song switches
```

## Tips

- Settings persist automatically to disk
- Default settings are used if config file doesn't exist
- Settings work independently from song arrangements
- Can be toggled on/off at any time during performance
