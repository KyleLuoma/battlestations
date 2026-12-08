# MIDI Device Configuration

This guide explains how to configure MIDI devices for use with Battlestations, including patch mapping for different synthesizers.

## Overview

MIDI device configuration tells Battlestations:
- What devices are connected to your system
- Which MIDI channels to use for each device
- What patches/programs are available on each device
- How to send program change commands

---

## Device Configuration File

Create a file named `midi-devices.yaml` in your working directory:

```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    patches:
      Default: 0
      Piano 1: 1
      Piano 2: 2
      Electric Piano: 15
      Strings: 48

  synth1:
    name: "Korg Microkorg"
    channel: 2
    type: "synthesizer"
    patches:
      Lead: 0
      Bass: 1
      Pad: 2
      Pluck: 3

  synth2:
    name: "FM-1 (Baudgirl)"
    channel: 3
    type: "synthesizer"
    patches:
      Saw Pad: 0
      Square Lead: 1
      Bass Synth: 2
```

---

## Device Structure

### Top Level

```yaml
devices:
  device_id:        # Unique identifier (use in songs)
    name: string    # Display name
    channel: int    # MIDI channel (1-16)
    type: string    # Device type (synthesizer, drum_machine, sampler, etc.)
    patches: map    # Program number mappings
```

### Field Definitions

#### `name`
Display name shown in UI. Example: "Roland RD-700"

#### `channel`
MIDI channel for this device (1-16). Used to route MIDI messages.

**Note**: Channel 1-based in YAML, converted to 0-based (0-15) for MIDI transmission.

#### `type`
Device category. Used for UI filtering and automation rules.

Suggested values:
- `synthesizer` - Polyphonic synth
- `drum_machine` - Percussion
- `sampler` - Sample playback
- `sequencer` - Pattern sequencer
- `effects` - Effects processor
- `controller` - Control surface

#### `patches`
Mapping of patch names to MIDI program numbers (0-127).

Format: `PatchName: program_number`

Example:
```yaml
patches:
  Piano 1: 0
  Piano 2: 1
  Electric Piano: 15
```

---

## Complete Example Configuration

```yaml
devices:
  rd700:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    description: "88-key stage piano"
    patches:
      Piano 1: 0
      Piano 2: 1
      Grand Piano: 2
      Bright Piano: 3
      Electric Piano 1: 15
      Electric Piano 2: 16
      Harpsichord: 7
      Strings: 48
      Pad: 50

  microkorg:
    name: "Korg Microkorg"
    channel: 2
    type: "synthesizer"
    description: "Portable synthesizer"
    patches:
      Lead: 0
      Bass: 1
      Pad: 2
      Pluck: 3
      Keys: 4
      Saw Pad: 10
      Square Lead: 11

  fm1_baudgirl:
    name: "FM-1 (Baudgirl)"
    channel: 3
    type: "synthesizer"
    description: "FM synth with Baudgirl firmware"
    patches:
      Sine Pad: 0
      Saw Pad: 1
      Square Lead: 2
      Bass Synth: 3
      Bells: 10
      Pads: 20

  fm1_fellucca:
    name: "FM-1 (Fellucca)"
    channel: 5
    type: "synthesizer"
    description: "FM synth with Fellucca firmware - 4 voices"
    patches:
      Voice 1: 0
      Voice 2: 1
      Voice 3: 2
      Voice 4: 3

  drum_hub:
    name: "Drum Machine"
    channel: 10
    type: "drum_machine"
    description: "Dedicated drum channel"
    patches:
      Standard: 0
      Acoustic: 1
      Electronic: 2
```

---

## Using Device Configurations in Songs

Reference devices in your song arrangements:

```yaml
title: "When You Were Young"
artist: "The Killers"

arrangements:
  keyboard_lead:
    instruments:
      - name: "Keyboard"
        device: "rd700"      # References rd700 from midi-devices.yaml
        patch: "Strings"     # Will send PC to load Strings patch
        channels: [1]

      - name: "Synth Layer"
        device: "microkorg"
        patch: "Pad"
        channels: [2]

pages:
  - sections:
      - name: "Intro"
        chords: "Em D A E"
        lyrics: ""
        instruments: ["Keyboard", "Synth Layer"]
```

---

## Program Change Behavior

When "auto program change on song load" is enabled:

1. User navigates to song/arrangement
2. For each instrument with a device configured:
   - Send MIDI Program Change message to device's channel
   - Use program number from patch mapping
3. Continue to next instrument

Example flow:
```
User selects "keyboard_lead" arrangement
  ├─ Send PC 48 to channel 1 (Roland: Strings)
  ├─ Send PC 2 to channel 2 (Korg: Pad)
  └─ Display success in UI
```

---

## Finding Program Numbers

### For Common Devices

#### Roland RD-700
Check the manual or use:
```
Bank Select CC: 0 (for bank)
Program Change: 0-127
```

Commonly used programs:
- 0: Piano 1
- 1: Piano 2
- 15: Electric Piano 1
- 48: Strings

#### Korg Microkorg
Built-in programs are simply 0-127. Check your manual for which program does what.

#### Volca FM / FM-1
Consult device documentation for program layout.

### Generic Method

1. Connect device to MIDI monitor
2. Play device manually, send PC messages
3. Listen to what loads
4. Note the program number
5. Add to `midi-devices.yaml`

### Using MIDI Monitor Tools

```bash
# On Linux - use aconnect to monitor MIDI
aconnect -l                    # List ports
aconnect 128:0 129:0          # Connect two ports
amidi -d -p hw:1,0,0          # Listen to incoming MIDI
```

---

## Multiple Banks

For devices with multiple banks:

```yaml
devices:
  moog_synth:
    name: "Moog Minimoog"
    channel: 1
    type: "synthesizer"
    banks:
      user:
        programs:
          Lead 1: 0
          Lead 2: 1
          Bass: 2
      factory:
        bank_select: 1
        programs:
          Classic Lead: 0
          Classic Bass: 1
```

**Note**: Full bank support planned for Phase 3+. Current version uses simple program mapping.

---

## Testing Configuration

### Verify Devices are Recognized

```bash
# Start application with debug logging
RUST_LOG=debug cargo run -- examples/set.yaml

# Look for startup messages about device initialization
# Example output:
# [INFO] Loaded device: Roland RD-700 (channel 1)
# [INFO] Loaded 8 patches for rd700
```

### Test Program Changes

1. Enable "auto program change on song load" in settings
2. Connect MIDI monitor
3. Navigate between songs
4. Watch for program change messages in monitor
5. Verify correct device receives message
6. Verify correct patch loads on device

### Hardware Verification

1. Physically connect device
2. Launch app: `battlestations set.yaml`
3. Navigate to song with device configured
4. Listen: does the patch/sound change?
5. Check device display: what program is active?

---

## Troubleshooting

### Device Not Found Error

**Problem**: "Device not found: rd700"

**Solution**:
1. Check YAML file exists: `midi-devices.yaml`
2. Check device ID matches exactly (case-sensitive)
3. Verify no typos in arrangement device reference
4. Check YAML syntax (use `yamllint midi-devices.yaml`)

### Program Change Not Sent

**Problem**: Device doesn't load patch when navigating

**Solution**:
1. Verify "auto program change on song load" enabled in settings
2. Check device is wired to correct MIDI input
3. Verify MIDI Out port in Battlestations config
4. Test with MIDI monitor: does message appear?
5. Check device channel matches configuration
6. Verify patch name is spelled correctly

### Wrong Patch Loads

**Problem**: Song loads but wrong patch plays

**Solution**:
1. Check patch name in device config (case-sensitive)
2. Verify program number is correct (use MIDI monitor)
3. Check device channel (YAML is 1-based, MIDI is 0-based - should be automatic)
4. Some devices use bank select before PC - may need manual configuration

### MIDI Port Issues

**Problem**: "Cannot connect to MIDI output"

**Solution**:
1. List available ports: `aconnect -l`
2. Verify physical connection
3. Check permissions: `ls -la /dev/snd/`
4. If needed: `sudo chmod 666 /dev/snd/seq`

---

## Examples

### Setup 1: Single Keyboard

```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    patches:
      Piano: 0
      Strings: 48
      Synth: 50
```

### Setup 2: Multiple Synths

```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    patches:
      Piano: 0
      Strings: 48

  synth1:
    name: "Korg Microkorg"
    channel: 2
    type: "synthesizer"
    patches:
      Lead: 0
      Pad: 2

  synth2:
    name: "Volca FM"
    channel: 3
    type: "synthesizer"
    patches:
      Bell: 0
      Pluck: 1
```

### Setup 3: Synth + Drums

```yaml
devices:
  synth:
    name: "Moog Minitaur"
    channel: 1
    type: "synthesizer"
    patches:
      Bass: 0
      Lead: 1

  drums:
    name: "TR-808"
    channel: 10
    type: "drum_machine"
    patches:
      Standard: 0
```

---

## AI-Powered Patch Map Generator (Planned)

Future versions will support automatic patch map generation:

```bash
# Generate patches from device manual
battlestations generate-patches \
  --device "Korg Microkorg" \
  --manual path/to/microkorg_manual.pdf \
  --output midi-devices.yaml
```

This will:
1. Parse device documentation
2. Extract patch names and program numbers
3. Generate YAML configuration
4. Validate against device (if connected)

---

## Best Practices

1. **Use Consistent Names**: Keep device IDs lowercase with underscores (e.g., `rd700`, `korg_micro`)

2. **Document Your Setup**: Add comments in YAML
   ```yaml
   # Physical Setup:
   # Raspberry Pi MIDI Out → MIDI Hub Channel 1→4
   # Hub Channel 1 → Roland RD-700
   # Hub Channel 2 → Korg Microkorg
   devices:
     rd700:
       ...
   ```

3. **Test After Changes**: Restart app and verify one device before testing all

4. **Keep Backups**: Version control your `midi-devices.yaml` file

5. **Use Device Defaults**: Start with manufacturer's default patch map, customize as needed

---

## References

- [MIDI Program Change Specification](https://en.wikipedia.org/wiki/Program_change)
- [Song Configuration](./song-structure.md) - How to reference devices in songs
- [Settings](../02-USER-GUIDE/settings.md) - Enable/disable MIDI features
- [MIDI Feature Guide](../05-FEATURES/midi-program-changes.md) - Feature overview

---

**Last Updated**: 2024-12-07
