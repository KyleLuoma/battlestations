# Settings & Configuration

Learn how to configure Battlestations options through the settings menu and configuration files.

## Accessing Settings

Press **Tab** at the main view to open the Settings Menu.

```
┌─ Settings Menu ───────────────────────────────────────┐
│                                                        │
│  MIDI Options                                          │
│  ✗ Auto Program Change on Song Load                   │
│                                                        │
│  [Enter] Toggle  [q] Back                             │
│                                                        │
└────────────────────────────────────────────────────────┘
```

**Note**: Press **q** to close settings (not Esc, which exits the program).

---

## Settings by Category

### MIDI Options

#### Auto Program Change on Song Load

**What it does**: When enabled, automatically sends MIDI Program Change messages to configured devices when you switch songs or arrangements.

**Default**: Disabled (off)

**When to enable**:
- You have MIDI devices connected
- You want sounds to change automatically with songs
- You have configured device mappings in `midi-devices.yaml`

**How to use**:
1. Configure MIDI devices in `midi-devices.yaml`
2. Configure arrangements to use devices
3. Open settings (Tab)
4. Toggle "Auto Program Change on Song Load"
5. Navigate to a new song - device should switch patches

**Example flow**:
```
Song 1: Keyboard arrangement with device "rd700", patch "Strings"
Song 2: Keyboard arrangement with device "rd700", patch "Piano"

Navigate to Song 2:
  ├─ Setting is enabled
  ├─ Battlestations detects device change
  └─ Sends MIDI Program Change to load "Piano"
  └─ You hear the patch change
```

**Requires**:
- MIDI device connected or MIDI virtual loopback configured
- `midi-devices.yaml` with device definitions
- Arrangements with device mappings

**Learn more**: [MIDI Device Configuration](../04-SONG-FORMAT/device-configuration.md)

---

## Configuration Files

### Application Configuration

Create `battlestations.yaml` in your working directory:

```yaml
# MIDI Configuration
midi:
  enabled: true
  output: "RaspberryPi MIDI Out"      # MIDI output port name
  default_velocity: 100

# UI Configuration
ui:
  theme: "default"                    # or path to theme.yaml
  two_column_view: false
  show_section_names: true

# AI Configuration (optional)
ai:
  enabled: false
  api_key_env: "OPENAI_API_KEY"       # Environment variable
  model: "gpt-4"
  temperature: 0.7

# Session Configuration
session:
  autoload_last: true
  save_scroll_position: true
```

**Default behavior**: If no config file exists, Battlestations uses built-in defaults.

### Device Configuration

Create `midi-devices.yaml` in your working directory:

```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    patches:
      Piano: 0
      Strings: 48
```

Required if you want:
- Auto program change
- MIDI device selection
- Patch mapping

See [Device Configuration Guide](../04-SONG-FORMAT/device-configuration.md) for detailed reference.

### Theme Configuration

Create a custom theme file (e.g., `themes/dark.yaml`):

```yaml
theme:
  name: "Dark"
  author: "Your Name"
  
  colors:
    background: "#000000"
    foreground: "#ffffff"
    
  elements:
    section_header: "cyan"
    lyrics: "white"
    chords: "green"
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
      Guitar: "yellow"
```

Reference in songs:

```yaml
title: "My Song"
theme: "themes/dark.yaml"
```

See [Color Themes](./color-themes.md) for complete theme reference.

---

## Command-Line Options

### Basic Usage

```bash
battlestations <SONG_SET_FILE>
```

**Example**:
```bash
battlestations examples/set.yaml
```

### With Configuration Files

Battlestations looks for config files in this order:

1. Current directory: `battlestations.yaml`, `midi-devices.yaml`
2. Working directory when you run the command
3. Home directory (future feature)
4. Built-in defaults

**To specify custom locations** (future feature):
```bash
# Not yet implemented, but planned
battlestations \
  --config my-config.yaml \
  --devices my-devices.yaml \
  examples/set.yaml
```

---

## Environment Variables

### OpenAI API Key

For AI song generation:

```bash
export OPENAI_API_KEY="sk-..."
battlestations examples/set.yaml
```

Alternatively, set in `battlestations.yaml`:

```yaml
ai:
  api_key_env: "OPENAI_API_KEY"
```

### Logging

Enable debug logging:

```bash
RUST_LOG=debug battlestations examples/set.yaml
```

Log levels:
- `error` - Only errors
- `warn` - Errors and warnings
- `info` - General information
- `debug` - Detailed debugging information
- `trace` - Very detailed tracing

**Example output**:
```
[2024-12-07T10:30:45] [INFO] Loading song set from examples/set.yaml
[2024-12-07T10:30:45] [INFO] Loaded 3 songs
[2024-12-07T10:30:45] [INFO] Loading MIDI devices from midi-devices.yaml
[2024-12-07T10:30:45] [INFO] Loaded device: Roland RD-700 (channel 1)
[2024-12-07T10:30:46] [DEBUG] User pressed 'j' - navigating to next song
[2024-12-07T10:30:46] [DEBUG] Sending program change: PC 48 to channel 1
```

---

## Settings by Use Case

### Setup 1: Single Keyboard, No MIDI

If you just want to view lyrics and chords:

**No configuration needed**

Just run:
```bash
battlestations examples/set.yaml
```

Leave all settings in defaults. Everything works.

### Setup 2: Keyboard with Auto-Switching Sounds

If you have a synthesizer and want sounds to change per song:

**1. Create `midi-devices.yaml`**:
```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    type: "synthesizer"
    patches:
      Piano: 0
      Strings: 48
```

**2. Configure arrangements**:
```yaml
arrangements:
  with_piano:
    instruments:
      - name: "Keyboard"
        device: "keyboard"
        patch: "Piano"
```

**3. Enable in settings**:
- Press Tab
- Toggle "Auto Program Change on Song Load"

**4. Test**:
- Navigate between songs
- Listen for sound changes

### Setup 3: Multiple Instruments with Different MIDI Devices

If you have several synthesizers:

**1. Create `midi-devices.yaml`**:
```yaml
devices:
  keyboard:
    name: "Roland RD-700"
    channel: 1
    patches:
      Piano: 0
      Strings: 48

  synth:
    name: "Korg Microkorg"
    channel: 2
    patches:
      Lead: 0
      Pad: 2
```

**2. Configure multi-instrument arrangements**:
```yaml
arrangements:
  full_setup:
    instruments:
      - name: "Keyboard"
        device: "keyboard"
        patch: "Strings"

      - name: "Synth"
        device: "synth"
        patch: "Pad"

sections:
  - name: "Verse"
    instruments: ["Keyboard", "Synth"]
```

**3. Enable auto program change in settings**

**4. When navigating**:
- PC sent to channel 1 (Keyboard)
- PC sent to channel 2 (Synth)
- Both devices switch together

### Setup 4: Custom Theme

Create `mytheme.yaml`:
```yaml
theme:
  name: "My Theme"
  
  colors:
    section_header: "cyan"
    lyrics: "white"
    chords: "green"
    
  elements:
    instrument_colors:
      Keyboard: "blue"
      Synth: "magenta"
```

Reference in song:
```yaml
title: "Song Title"
theme: "mytheme.yaml"
```

---

## Troubleshooting Settings

### Setting Won't Toggle

**Problem**: "Auto Program Change on Song Load" won't turn on

**Solution**:
1. Make sure `midi-devices.yaml` exists
2. Check YAML syntax: `yamllint midi-devices.yaml`
3. Verify device IDs match in arrangements
4. Check device is physically connected (or use virtual loopback)

### MIDI Messages Not Sending

**Problem**: Program changes not reaching device

**Solutions**:
1. Verify setting is enabled (open Tab menu)
2. Check device is selected in arrangement
3. Use MIDI monitor: `aconnect -l`
4. Enable debug logging: `RUST_LOG=debug`
5. Verify MIDI cable connections

### Wrong Patch Loads

**Problem**: Song loads but wrong patch plays

**Solutions**:
1. Check patch name spelling (case-sensitive)
2. Verify program number in device config
3. Test with MIDI monitor to see actual message
4. Check device channel (YAML is 1-based)

### Configuration File Not Found

**Problem**: Settings not loading

**Solutions**:
1. Put config file in working directory (where you run command)
2. Check filename: `battlestations.yaml`
3. Verify YAML syntax
4. Check file permissions: `ls -la battlestations.yaml`

---

## Advanced Configuration

### Multiple MIDI Output Ports

**Current**: Battlestations uses first available MIDI output

**Planned**: Select specific MIDI port in future versions

**Workaround**: Use MIDI router
```bash
aconnect -o  # List outputs
aconnect -l  # List current connections
```

Connect Battlestations to specific output:
```bash
aconnect 128:0 129:0  # Connect input 128:0 to output 129:0
```

### Safe Mode (No MIDI)

If MIDI is causing issues:

1. Comment out or remove `midi-devices.yaml`
2. Settings menu will have no MIDI section
3. Application works normally, just no auto program changes
4. This is graceful degradation - designed to work

### Custom MIDI Implementation

For advanced users who want to extend MIDI functionality:

See [Architecture Guide](../03-DEVELOPMENT/architecture.md) - "Adding MIDI Features" section.

---

## Performance Tips

### Optimize for Low-Latency Performance

1. **Close other applications** to reduce CPU load
2. **Disable two-column view** if not needed (reduces rendering)
3. **Use release build**: `cargo build --release`
4. **Disable logging** (or set to `warn` level)

### Monitor Performance

```bash
# Check startup time
time battlestations examples/set.yaml < /dev/null

# Monitor with logging
RUST_LOG=debug battlestations examples/set.yaml 2> debug.log
```

Target: <100ms startup, <10ms navigation latency

---

## See Also

- [Navigation Guide](./navigation.md) - Keyboard shortcuts
- [Song Format Reference](../04-SONG-FORMAT/song-structure.md) - YAML schema
- [Device Configuration](../04-SONG-FORMAT/device-configuration.md) - MIDI devices
- [Color Themes](./color-themes.md) - Theme customization
- [MIDI Features](../05-FEATURES/midi-program-changes.md) - MIDI integration guide

---

**Last Updated**: 2024-12-07
