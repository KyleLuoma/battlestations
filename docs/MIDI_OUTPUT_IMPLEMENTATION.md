# MIDI Output Implementation - Program Change Sender

## Overview

This document describes the MIDI output implementation that enables Battlestations to send program change (patch) commands to connected synths when songs are loaded or when the user manually triggers a resend.

## Architecture

### Components

**MidiOutputPort** (`src/midi.rs`)
- Manages a single MIDI output connection using the `midir` crate
- Thread-safe using `Arc<Mutex<>>` for concurrent access
- Provides a simple interface: `connect()` and `send()`

**Session** (`src/session.rs`)
- Holds the `midi_output: MidiOutputPort` instance
- Feature-gated with `#[cfg(feature = "midi")]`
- Initialized in both `Session::new()` and `Session::new_with_settings()`

**Main Loop** (`src/main.rs`)
- Calls `session.midi_output.connect("mio")` during initialization
- Automatically sends program changes on:
  - Song navigation (up/down arrows)
  - Page navigation (left/right arrows)
  - Manual resend (press 'p' key)
  - Arrangement changes

### Message Flow

```
User presses arrow key / 'p' key
         ↓
handle_program_change_for_song()
         ↓
For each device/instrument:
  1. Look up patch info from MidiDeviceService
  2. Format program change byte sequence using MidiOutputHelper
  3. Call session.midi_output.send(&bytes)
         ↓
MidiOutputPort.send()
         ↓
Lock mutex → Send via midir → Unlock
         ↓
ALSA kernel receives MIDI bytes
         ↓
mio USB hub forwards to synths
         ↓
Synth receives program change, loads patch
```

## Implementation Details

### MidiOutputPort Structure

```rust
pub struct MidiOutputPort {
    connection: Option<Arc<Mutex<midir::MidiOutputConnection>>>,
    port_name: Option<String>,
}
```

- `connection`: The active MIDI connection (wrapped in Arc<Mutex> for thread safety)
- `port_name`: Name of the connected port (for reference/logging)

### Connection Process

1. `connect("mio")` creates a new MidiOutput instance
2. Scans available ports for one containing "mio" in its name
3. Connects to that port with client name "battlestations-output"
4. Stores connection in Arc<Mutex> for safe concurrent access
5. Logs success/failure to stderr

### Message Sending

1. `send(&bytes)` acquires the mutex lock
2. Calls `connection.send(bytes)` to transmit MIDI data
3. Returns error if not connected or if lock fails
4. MIDI byte format:
   - Program Change: `[0xC0 | channel, program & 0x7F]`
   - Bytes are properly masked to valid ranges (0-127)

### Error Handling

- Connection errors are logged but don't crash the app
- Failed sends log error messages with device name
- Graceful degradation: app continues to work even if MIDI unavailable
- Mutex lock errors are caught and reported

## Testing

### Manual Testing on Raspberry Pi

**Prerequisites:**
- MIDI device connected and visible to system (e.g., `aconnect -o`)
- Synths connected to MIDI device input
- Settings: "Auto Program Change on Song Load" enabled (or use 'p' key to manually trigger)

**Test Procedure:**

1. Connect to Pi via SSH:
   ```bash
   ssh -i ~/.ssh/elk root@10.0.0.56
   ```

2. Verify MIDI device is visible:
   ```bash
   aconnect -o  # Should show mio device
   ```

3. Run Battlestations with stderr capture:
   ```bash
   script -q -c "/home/mind/target/release/battlestations /home/mind/examples/set.yaml" /dev/null
   ```

4. Expected startup output:
   ```
   Connected to MIDI output: mio
   ```

5. Navigate to a song with MIDI configuration (e.g., "When You Were Young")
   - Press Down arrow to navigate through songs
   - Each song change should output program change messages

6. Press 'p' to manually resend program changes
   - Should see output like:
     ```
     Program Change: Strings on Roland RD-700, channel 0 -> program 10
     Program Change (Keyboard): Pad on Korg microKorg, channel 1 -> program 20
     ```

7. Check synth patches changed on the hardware
   - Roland RD-700 should switch to "Strings" patch
   - Korg microKorg should switch to "Pad" patch
   - And so on for each instrument configured

### Expected Output Examples

**Successful startup:**
```
Connected to MIDI output: mio
```

**Program change sent:**
```
Program Change: Strings on Roland RD-700, channel 0 -> program 10
Program Change (Keyboard): Pad on Korg microKorg, channel 1 -> program 20
```

**Error cases:**
```
Warning: Could not connect to MIDI output (mio): MIDI output port 'mio' not found
Program changes will not be sent to MIDI devices
```

```
Error sending program change to Roland RD-700: Failed to send MIDI: ...
```

## Configuration

### Song YAML Format

```yaml
arrangement: lead-full
midi:
  device: rd700
  auto_patch: strings
  instrument_patches:
    - instrument_id: keyboard
      device: microkorg
      auto_patch: pad
    - instrument_id: guitar
      device: fm1-guitar
      auto_patch: lead
```

- `device` and `auto_patch`: Legacy single-device mode
- `instrument_patches[]`: New multi-instrument mode (can have multiple entries)

### Device Configuration (`midi-devices.yaml`)

```yaml
devices:
  - id: rd700
    name: Roland RD-700
    channel: 0
    patches:
      - name: strings
        program: 10
      - name: piano
        program: 0
```

## Troubleshooting

### MIDI device not found

**Problem:** "MIDI output port 'mio' not found"

**Solution:**
1. Verify device is connected: `aconnect -o`
2. Check port name matches configuration
3. Try connecting with different port name fragment

### MIDI sends but synth doesn't change patches

**Problem:** Synth receives MIDI but patch doesn't change

**Possible causes:**
1. Synth MIDI input channel mismatch
   - Verify synth is listening on configured channel
   - Check hardware channel settings on synth

2. Program number out of range
   - Verify patch program numbers in YAML match synth
   - Some synths may have limited program ranges

3. MIDI connection not established
   - Verify `Connected to MIDI output: mio` appears at startup
   - Check for error messages in stderr output

### App crashes or hangs

**Problem:** Application terminates unexpectedly

**Solution:**
- MIDI output is non-critical: app should continue even if MIDI fails
- If app crashes, check system logs for resource issues
- Verify ALSA configuration is correct: `cat /proc/asound/cards`

## Feature Flags

The MIDI output implementation is feature-gated:

```toml
# Cargo.toml
[features]
default = ["midi"]
midi = ["midir"]
```

**Build without MIDI:**
```bash
cargo build --no-default-features
```

When MIDI is disabled:
- MidiOutputPort is not compiled in
- Program change logging still works (via MIDI disabled code path)
- No MIDI output messages are sent

## Dependencies

- `midir 0.9.x` - MIDI I/O library
- `anyhow` - Error handling
- `std::sync::{Arc, Mutex}` - Thread-safe connection management
- ALSA libraries (system-level, for MIDI support)

## Code References

- **MIDI Output Port**: `src/midi.rs:219-279` (MidiOutputPort struct and impl)
- **Session Integration**: `src/session.rs:33-35` (midi_output field)
- **Initialization**: `src/main.rs:154-162` (startup connection)
- **Program Change Sending**: `src/main.rs:79-115` (handle_program_change_for_song)
- **Message Formatting**: `src/midi.rs:184-217` (MidiOutputHelper methods)

## Related Documentation

- [Song Structure](docs/song-structure.md) - YAML configuration guide
- [MIDI Integration](docs/MIDI_INTEGRATION.md) - Overall MIDI architecture
- [Multi-Instrument Design](docs/MULTI_INSTRUMENT_DESIGN.md) - Per-instrument MIDI support
