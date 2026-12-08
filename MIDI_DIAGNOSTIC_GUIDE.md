# MIDI Signal Troubleshooting Guide

## Problem Analysis: Why MIDI Signals Aren't Reaching Devices

Based on code review and system documentation, here are the most likely causes and how to diagnose them:

---

## 🔍 Potential Issue #1: MIDI Port Connection Failure

### What Happens
The app tries to connect to a MIDI output port called **"mio"** but:
- Port name doesn't match exactly (e.g., different case, extra spaces)
- Port doesn't exist or isn't enumerated by the system
- Multiple ports with similar names confuse the search

**Location**: `src/main.rs:265` calls `session.midi_output.connect("mio")`

### Diagnosis Steps
1. **Check if connection succeeded at startup**:
   ```bash
   tail -f ~/.battlestations/midi.log
   ```
   Look for one of these messages:
   - ✅ **Connected**: `log_port_connection(port_name, "connected_successfully")`
   - ❌ **Failed**: `Error sending program change to...` or `Not connected to any MIDI output port`

2. **List available MIDI ports on the system**:
   ```bash
   # On Raspberry Pi:
   amidi -l
   aconnect -o  # Outgoing/output ports
   ```
   
   Expected output showing `mio`:
   ```
   client 20: 'mio' [kernel]
     0 'mio MIDI 1'
   ```

3. **Check the debug log for port discovery**:
   ```bash
   grep "Available MIDI output ports" ~/.battlestations/midi.log
   grep "Port [0-9]:" ~/.battlestations/midi.log
   ```
   
   This shows what ports the app actually found. Compare with `aconnect` output.

---

## 🔍 Potential Issue #2: Device Lookup Failure (Getting Channel Number)

### What Happens
When you press 'M' to select a patch, the app:
1. Looks up device in MIDI config (e.g., "roland-rd700")
2. Gets the channel number from that device
3. Sends program change on that channel

**If device lookup fails**: Program change isn't sent because we can't find the channel.

**Location**: `src/main.rs:364` and `src/main.rs:381` both do device lookup:
```rust
if let Some(device) = device_service.get_device(&session.patch_selection.current_device) {
    let pc_msg = midi::MidiOutputHelper::program_change(device.channel, pc);
    let _ = session.midi_output.send(&pc_msg);
}
```

### Diagnosis Steps
1. **Check device config file**:
   ```bash
   cat config/midi-devices.yaml
   ```
   
   Verify devices are defined:
   ```yaml
   devices:
     - id: roland-rd700          # This ID matters!
       name: "Roland RD-700"      # This is display name
       channel: 1                 # Channel number (0-15 or 1-16?)
   ```

2. **Check device service initialization**:
   ```bash
   grep "Device.*loaded\|Loading device" ~/.battlestations/midi.log
   ```
   
   Should show devices being loaded from config.

3. **When you press 'M' to select patch**, check the log:
   ```bash
   grep "current_device\|Selected device" ~/.battlestations/midi.log
   ```
   
   Should show which device is selected.

4. **When you select a patch**, check for:
   ```bash
   grep "Looking up device\|Device found\|Device.*not found" ~/.battlestations/midi.log
   ```

---

## 🔍 Potential Issue #3: Program Change Message Format

### What Happens
The message is created and sent, but the device doesn't recognize it because:
- **Channel number is wrong** (device expects channel 1, we send 0, or vice versa)
- **Program number is out of range** (device has 100 patches, we try to select patch 200)
- **Bank select needed first** (device requires CC#0/CC#32 before program change)

**Location**: `src/midi.rs:206` creates the message:
```rust
pub fn program_change(channel: u8, program: u8) -> Vec<u8> {
    let status = 0xC0 | (channel & 0x0F);  // 0xC0 = program change
    vec![status, program & 0x7F]            // Program 0-127
}
```

### Diagnosis Steps
1. **Check exact bytes being sent**:
   ```bash
   grep "RAW_SEND\|Sending.*bytes" ~/.battlestations/midi.log
   ```
   
   Output format: `[bytes: 0xC1 0x05]` means channel 1, program 5

2. **Verify channel mapping**:
   - Config says `channel: 1` → Firmware sends `0xC1` (channel 1)
   - Config says `channel: 2` → Firmware sends `0xC2` (channel 2)
   - etc.
   
   **Check**: Are your devices listening on those channels?

3. **Verify program numbers**:
   ```bash
   grep "program_number\|program:" config/midi-devices.yaml
   ```
   
   Are the program numbers correct for the patches? Examples:
   - Grand Piano on RD-700: usually program 0
   - Microkorg pad: check your manual for correct program number

---

## 🔍 Potential Issue #4: Message Not Actually Being Sent

### What Happens
The app creates the message and thinks it sent it, but it never actually goes out:
- MIDI port disconnect happens between connect and send
- Mutex lock fails (thread safety issue)
- Send returns error silently

**Location**: `src/midi.rs:290` sends the message:
```rust
pub fn send(&self, bytes: &[u8]) -> Result<()> {
    if let Some(conn) = &self.connection {
        let mut connection = conn.lock()...
        connection.send(bytes)...
    } else {
        // Not connected!
    }
}
```

### Diagnosis Steps
1. **Check if port stayed connected**:
   ```bash
   grep "connected_successfully\|SEND_ERROR.*Not connected" ~/.battlestations/midi.log
   ```
   
   If you see "Not connected", port disconnected.

2. **Check for send errors**:
   ```bash
   grep "SEND_ERROR\|Failed to send\|Error sending" ~/.battlestations/midi.log
   ```
   
   These indicate errors that happened silently.

3. **Verify messages are leaving the system**:
   On Raspberry Pi, monitor MIDI events in real-time:
   ```bash
   # Terminal 1: Start app
   ./target/release/battlestations config/sets/your-set.yaml
   
   # Terminal 2: Monitor MIDI
   aseqdump -p "system:announce" -p "mio:0"
   
   # Or use Linux MIDI monitoring tool
   amidi -d -p hw:2,0,0  # or hw:1,0,0 depending on system
   ```

---

## 📋 Complete Diagnostic Checklist

Run these in order to identify the problem:

```bash
# 1. Check if app connected to MIDI port at startup
echo "=== MIDI Connection Status ==="
tail -20 ~/.battlestations/midi.log | grep -i "port\|connect\|available"

# 2. Check available MIDI ports on system
echo "=== System MIDI Ports ==="
amidi -l
echo ""
aconnect -o

# 3. Load a song in the app and press 'M' to open patch selection
# Then check the log for device lookup
echo "=== Device Lookup ==="
tail -50 ~/.battlestations/midi.log | grep -i "device\|lookup\|channel"

# 4. Select a patch and check for the actual send
echo "=== MIDI Send Events ==="
tail -50 ~/.battlestations/midi.log | grep -i "send\|bytes\|0xC"

# 5. Check for any errors
echo "=== Errors ==="
tail -100 ~/.battlestations/midi.log | grep -i "error\|failed\|not found"
```

---

## 🚀 Quick Fix Attempts (In Order of Likelihood)

### Fix #1: Port Name Mismatch
If app can't find "mio" but `amidi -l` shows it:

```bash
# Get exact port name
amidi -l | grep -i "mio"

# If it's something like "mio MIDI 1" instead of just "mio":
# Edit src/main.rs line 265 from:
session.midi_output.connect("mio")?

# To:
session.midi_output.connect("mio MIDI 1")?

# Then rebuild:
cargo build --release
```

### Fix #2: Channel Number Off-by-One
Devices often use 1-based channels (1-16) but MIDI uses 0-based (0-15).

```yaml
# Try this in config/midi-devices.yaml:
devices:
  - id: roland-rd700
    name: "Roland RD-700"
    channel: 0  # Try 0 instead of 1
    
  - id: korg-microkorg
    name: "Korg microKorg"
    channel: 1  # Try 1 instead of 2
```

### Fix #3: Bank Select First (Advanced)
Some devices need bank selection before program change:

```rust
// In src/midi.rs, modify the send code to do:
let bank_msb = MidiOutputHelper::control_change(channel, 0, 0);
let bank_lsb = MidiOutputHelper::control_change(channel, 32, 0);
let pc = MidiOutputHelper::program_change(channel, program);

session.midi_output.send(&bank_msb)?;
session.midi_output.send(&bank_lsb)?;
session.midi_output.send(&pc)?;
```

---

## 🔧 Debugging Code Changes

If you need to add more logging to debug MIDI sending:

```rust
// In src/main.rs, around line 364 (patch selection):
debug_log(&format!("[DEBUG] Patch selection - device: {}", session.patch_selection.current_device));
debug_log(&format!("[DEBUG] Device service has devices: TODO"));

// Add this to check if device was found:
match device_service.get_device(&session.patch_selection.current_device) {
    Some(device) => {
        debug_log(&format!("[DEBUG] Device found! Channel: {}", device.channel));
    }
    None => {
        debug_log(&format!("[DEBUG] Device NOT found! Check config/midi-devices.yaml"));
    }
}
```

---

## 📞 Hardware Connection Checklist

Before software debugging, verify hardware:

- [ ] USB MIDI cable connected from Pi to synth
- [ ] Synth powered on
- [ ] Synth MIDI IN port selected/enabled
- [ ] Pi USB hub powered (if using USB MIDI interface)
- [ ] `amidi -l` shows the device
- [ ] `aconnect -l` shows connection path

---

## 🎯 Next Steps

1. **Run the diagnostic checklist above** and collect the logs
2. **Post the MIDI log** (from `~/.battlestations/midi.log`) with:
   - App startup lines (port discovery)
   - Lines from when you pressed 'M' (device lookup)
   - Lines from when you selected a patch (send)
3. **Post output of**:
   ```bash
   amidi -l
   aconnect -o
   ```
4. **Post your** `config/midi-devices.yaml` file

With this info, we can pinpoint exactly why signals aren't sending.

---

## 🔗 Reference

- **RD-700 Manual MIDI Info**: `external-assets/rd-700-midi-info.txt`
- **MIDI Implementation**: `docs/MIDI_OUTPUT_IMPLEMENTATION.md`
- **Device Config**: `config/midi-devices.yaml`
- **MIDI Code**: `src/midi.rs` (message formatting)
- **Main Loop**: `src/main.rs` (patch selection, device lookup)
