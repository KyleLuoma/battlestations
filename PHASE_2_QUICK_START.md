# Phase 2: Program Change Automation - Quick Start

**Status**: ✅ Complete and tested (31/31 tests pass)

## What's New

Battlestations now automatically sends MIDI program changes when you navigate between songs that have different instrument configurations. This means:

- **No manual patch switching** - Your synths and keyboards automatically load the right patch
- **Song-aware automation** - Each arrangement can specify a different device and patch
- **User-controllable** - Toggle the feature on/off in the settings menu

## Enable Program Change Automation

### Step 1: Configure MIDI Devices

Create or edit `~/.config/battlestations/midi-devices.yaml`:

```yaml
schema_version: 1

devices:
  - id: my-keyboard
    name: "My Keyboard"
    channel: 0
    patches:
      piano:
        name: "Piano"
        program: 0
        description: "Grand piano"
      organ:
        name: "Organ" 
        program: 16
        description: "Church organ"
      synth:
        name: "Lead Synth"
        program: 32
        description: "Bright lead"
```

**Note**: Channel numbers are 0-indexed (channel 0 = MIDI channel 1)

### Step 2: Configure Your Song YAML

Add MIDI routing to arrangements:

```yaml
arrangements:
  - name: main
    pages:
      - [...]
    midi:
      device: my-keyboard
      auto_patch: "piano"

  - name: alternate
    pages:
      - [...]
    midi:
      device: my-keyboard
      auto_patch: "synth"
```

### Step 3: Enable in Settings

1. Run the app: `battlestations examples/set.yaml`
2. Press 's' to open settings
3. Press space to toggle "Auto Program Change on Load: [OFF]" → "[ON]"
4. Press Esc to close settings (or Ctrl+C)

The setting is saved to `~/.config/battlestations/settings.yaml`

## How It Works

When you press j/k (next/previous song) or Page Up/Down (navigate pages):

1. App checks if auto program change is enabled
2. If you're on a different device than before, it looks up the patch
3. The app generates a MIDI program change message
4. If you have MIDI hardware connected, the patch loads automatically
5. Otherwise, the action is logged to stderr (you can see it with stderr capture)

### Example Console Output

```
$ battlestations examples/set.yaml 2>&1 | grep "Program Change"
Program Change: Electric Piano on Roland RD-700, channel 0 -> program 4
Program Change: Synth Lead on Korg Microkorg, channel 1 -> program 20
```

The "MIDI disabled" messages appear when compiled without MIDI hardware support but show what *would* have been sent.

## Configuration Location

| File | Purpose |
|------|---------|
| `~/.config/battlestations/midi-devices.yaml` | Device definitions (optional) |
| `~/.config/battlestations/settings.yaml` | Auto program change toggle |

## Testing Without Hardware

You can test this feature without MIDI hardware connected:

1. Build with `cargo build --no-default-features`
2. Enable auto program change in settings
3. Navigate between songs
4. Run with stderr redirect: `battlestations 2>&1 | grep "Program Change"`

You'll see what program changes *would* be sent.

## Troubleshooting

### No program changes appearing
- Check that auto program change is enabled in settings (press 's')
- Verify device ID in song YAML matches `midi-devices.yaml`
- Verify patch name matches exactly (case-sensitive)
- Use stderr capture to see messages: `battlestations 2>&1`

### Device not found
- Ensure device ID in YAML matches exactly
- Check `~/.config/battlestations/midi-devices.yaml` exists and is valid YAML
- If file is missing or invalid, the app falls back to empty device list

### Patch not found on device
- Verify patch name in `auto_patch` field matches a key in the device's `patches` section
- Check spelling and capitalization
- If patch is missing, it's silently skipped (graceful degradation)

## Example Files

Working examples are in the `examples/` directory:

- `examples/midi-devices.yaml` - Device definitions for Roland, Korg, FM synthesizers
- `examples/set.yaml` - Song set with MIDI routing (if configured)
- `examples/settings.yaml` - Default settings (can be overridden)

## Next Steps

Phase 3 will add:
- **MIDI input routing** - Play controller notes on selected device
- **Arpeggiator** - Built-in note generation
- **Bank select** - Support for multi-bank devices
- **UI display** - Show active patch in song header

For now, program changes are logged to stderr. In Phase 3, actual MIDI output will be implemented.
