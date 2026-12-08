# MIDI Connection Issue: Most Likely Cause Found

## 🎯 The Problem

The app is **failing silently** when it can't connect to the MIDI port "mio":

1. At startup (line 265 of main.rs):
   ```rust
   if let Err(e) = session.midi_output.connect("mio") {
       debug_log("Warning: Could not connect to MIDI output (mio): ...");
       // ⚠️ APP CONTINUES ANYWAY
   }
   ```

2. When you press 'M' and select a patch (line 381 of main.rs):
   ```rust
   let _ = session.midi_output.send(&pc_msg);
   // ⚠️ IGNORES ERRORS SILENTLY
   ```

**Result**: Program appears to work, but no MIDI messages ever leave the system!

---

## 🔧 Immediate Fix: Show Connection Status at Startup

Add this to `src/main.rs` around line 272 (after the MIDI connection block):

```rust
        // Initialize MIDI output port (try to connect to mio device)
        #[cfg(feature = "midi")]
        {
            if let Err(e) = session.midi_output.connect("mio") {
                debug_log(&format!("Warning: Could not connect to MIDI output (mio): {}", e));
                debug_log("Program changes will not be sent to MIDI devices");
            } else {
                debug_log("✅ MIDI output connected successfully!");
            }
        }
```

This way you'll see in the logs whether connection succeeded or failed.

---

## 📊 Diagnostic Command (Run on Raspberry Pi)

```bash
# 1. Check what MIDI ports exist
echo "=== Available MIDI Output Ports ===" 
amidi -l | grep -i out

# 2. Run the app and check if it connected
./target/release/battlestations config/sets/your-set.yaml &
sleep 2

# 3. Check the log file
echo ""
echo "=== MIDI Connection Log ===" 
head -30 ~/.battlestations/midi.log | grep -i "port\|available\|connected"

# 4. Kill the app
pkill -f battlestations
```

---

## 🏗️ Expected Output

**If MIDI port is found and connected**:
```
Available MIDI output ports: 2
  Port 0: TiMidity port 0
  Port 1: mio MIDI 1
✅ MIDI output connected successfully!
```

**If MIDI port is NOT found**:
```
Available MIDI output ports: 2
  Port 0: TiMidity port 0
  Port 1: Bluetooth MIDI Out
Warning: Could not connect to MIDI output (mio): MIDI output port 'mio' not found
Program changes will not be sent to MIDI devices
```

---

## 💡 Possible Solutions

### Solution 1: Port Name Is Different

If `amidi -l` shows the port but with a different name:

```bash
# Check exact name
amidi -l | grep mio
# Output might be: "mio MIDI 1" or "iConnectivity mio" or just "mio"
```

Then edit `src/main.rs` line 265:
```rust
// From:
session.midi_output.connect("mio")?

// To:
session.midi_output.connect("mio MIDI 1")?  // or whatever the exact name is
```

### Solution 2: Port Doesn't Exist

If `amidi -l` shows no mio device:

```bash
# Check if kernel module is loaded
lsmod | grep -i midi

# Check if USB device is connected
lsusb | grep -i midi

# Try to list all ALSA devices
aconnect -l
```

**Next steps**:
1. Plug in USB MIDI device
2. Run `amidi -l` again
3. Update port name in code if needed
4. Rebuild and redeploy

### Solution 3: Permission Denied

If `amidi -l` shows the device but can't connect:

```bash
# Check permissions
ls -la /dev/snd/midi*
ls -la /dev/midi*

# Try with sudo
sudo amidi -l

# Check if user is in audio group
id | grep audio
```

**To fix**:
```bash
# Add user to audio group
sudo usermod -a -G audio mind
# May need to log out and back in
```

---

## 🔧 Code Change to Add Debugging

Make MIDI connection errors more visible by modifying `src/main.rs`:

**Current code (line 262-269)**:
```rust
        // Initialize MIDI output port (try to connect to mio device)
        #[cfg(feature = "midi")]
        {
            if let Err(e) = session.midi_output.connect("mio") {
                debug_log(&format!("Warning: Could not connect to MIDI output (mio): {}", e));
                debug_log("Program changes will not be sent to MIDI devices");
            }
        }
```

**Suggested replacement**:
```rust
        // Initialize MIDI output port (try to connect to mio device)
        #[cfg(feature = "midi")]
        {
            match session.midi_output.connect("mio") {
                Ok(()) => {
                    debug_log("✅ MIDI output port connected: 'mio'");
                    debug_log("Ready to send program changes to synths");
                }
                Err(e) => {
                    debug_log(&format!("❌ MIDI Connection Failed: {}", e));
                    debug_log("Available MIDI ports will be listed in debug log");
                    debug_log("⚠️ Program changes will NOT be sent to devices");
                    debug_log("⚠️ Check ~/.battlestations/midi.log for port names");
                }
            }
        }
```

---

## 📝 Step-by-Step Resolution

1. **Build the diagnostic version**:
   ```bash
   cd /home/kyle/battlestations
   
   # Edit src/main.rs and apply the diagnostic code change above
   # (Or use the safer option below)
   
   cargo build --release
   ```

2. **Run on Raspberry Pi**:
   ```bash
   ./deploy.sh  # Rebuilds and deploys
   
   # SSH to Pi
   ssh mind@10.0.0.56
   cd ~/battlestations
   
   # Run the app briefly
   ./target/release/battlestations config/sets/your-set.yaml
   # (Wait 2-3 seconds then Ctrl+C)
   ```

3. **Check the results**:
   ```bash
   head -50 ~/.battlestations/midi.log
   ```

4. **Post results with**:
   - Full MIDI log output (first 50 lines)
   - Output of `amidi -l` on the Pi
   - Output of `aconnect -o` on the Pi

---

## 🎯 Once You Know the Port Name

If the port name is different from "mio":

1. Update `src/main.rs` line 265:
   ```rust
   session.midi_output.connect("YOUR_ACTUAL_PORT_NAME")?
   ```

2. Rebuild:
   ```bash
   cargo build --release
   ```

3. Redeploy:
   ```bash
   ./deploy.sh
   ```

4. Test on Raspberry Pi:
   ```bash
   ./target/release/battlestations config/sets/your-set.yaml
   # Load song → Press 'M' → Select patch → Check if synth responds
   ```

---

## ✅ Success Indicators

When MIDI is working correctly:

1. **In the log** (`~/.battlestations/midi.log`):
   ```
   ✅ MIDI output port connected: 'mio'
   Ready to send program changes to synths
   
   MIDI: PROGRAM_CHANGE: device='Roland RD-700' channel=1 program=0 name='Grand Piano' bytes=[0xC1 0x00]
   MIDI: RAW_SEND: Sending 2 bytes
   ```

2. **On your synth**:
   - Program number changes when you select a patch
   - Sound changes to the selected patch

3. **No errors in log**:
   - No "Not connected"
   - No "SEND_ERROR"
   - No "Failed to send"

---

## 🚨 If It's Still Not Working

After confirming MIDI port connection succeeds:

1. The port name matches what `amidi -l` shows
2. No errors in the log
3. But synth still doesn't respond:

**Then the issue is likely**:
- **Channel number mismatch** - See MIDI_DIAGNOSTIC_GUIDE.md issue #2
- **Program number out of range** - See MIDI_DIAGNOSTIC_GUIDE.md issue #3
- **Device not listening on that channel** - Check synth settings
- **Bank select needed first** - See MIDI_DIAGNOSTIC_GUIDE.md issue #3

---

## 📞 Reference Files

- Main code: `src/main.rs` (lines 262-269)
- MIDI port code: `src/midi.rs` (lines 250-310)
- Complete diagnostic guide: `MIDI_DIAGNOSTIC_GUIDE.md`
- Device config: `config/midi-devices.yaml`
- MIDI logging: `~/.battlestations/midi.log`
