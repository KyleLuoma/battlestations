# Song → MIDI Program Change Flow Diagram

This document shows the exact flow of data from songs to MIDI program changes.

---

## Simple Flow Diagram

```
┌─────────────────────────────────────────────────────────────────────┐
│                      YOU PERFORM A SONG                             │
│                                                                      │
│  1. Run: battlestations examples/set.yaml                           │
│  2. Enable Settings: Tab → Toggle "Auto Program Change"             │
│  3. Navigate: Up/Down arrows to select "When You Were Young"       │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────────┐
│                     SYSTEM LOADS SONG                               │
│                                                                      │
│  1. Load: set.yaml                                                  │
│  2. Find entry: when-you-were-young-multi.yaml                     │
│  3. Load song file                                                  │
│  4. Find arrangement: lead-full                                    │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────────┐
│              EXTRACT MIDI CONFIGURATION FROM ARRANGEMENT             │
│                                                                      │
│  arrangements[0]:                                                   │
│    id: lead-full                                                   │
│    midi:                                                            │
│      device: roland-rd700         ◄─── DEVICE ID                   │
│      auto_patch: "Strings"        ◄─── PATCH NAME                 │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────────┐
│          LOAD MIDI DEVICE CONFIGURATION                             │
│                                                                      │
│  File: midi-devices.yaml                                            │
│                                                                      │
│  devices:                                                           │
│    - id: roland-rd700          ◄─── MATCHES device field           │
│      name: "Roland RD-700"                                         │
│      channel: 0                                                     │
│      patches:                                                       │
│        Strings:                ◄─── MATCHES auto_patch field       │
│          program: 48           ◄─── PROGRAM NUMBER                 │
│          name: "Strings"                                            │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────────┐
│          SEND MIDI PROGRAM CHANGE MESSAGE                           │
│                                                                      │
│  To:    Channel 0 (Roland RD-700)                                   │
│  Send:  Program Change 48                                           │
│  Patch: Strings                                                     │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
                                  │
                                  ▼
┌─────────────────────────────────────────────────────────────────────┐
│          SYNTHESIZER RECEIVES PROGRAM CHANGE                        │
│                                                                      │
│  Roland RD-700 Keyboard:                                            │
│  - Receives: Program Change 48                                      │
│  - Loads: "Strings" patch                                           │
│  - Sound: Changes to string ensemble                                │
│                                                                      │
│  You now hear the right patch for this song! ▶ ♪ ♫                │
│                                                                      │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Three-File Relationship

```
FILE 1: set.yaml                FILE 2: when-you-were-young-multi.yaml      FILE 3: midi-devices.yaml
─────────────────────────────────────────────────────────────────────────────────────────────────
                                                                                               
entries:                        arrangements:                              devices:
  - song:                          - id: lead-full                           - id: roland-rd700
      when-you-were-                 role: "Lead"                              name: "Roland RD-700"
      young-multi.yaml              midi:                                      channel: 0
    arrangement:                       device: "roland-rd700" ─────────────► id: "roland-rd700" ✓
      lead-full ─────────────────────► auto_patch: "Strings" ──────────┐    patches:
                                                                        │      Strings:
                                                                        └───►   program: 48
                                                                              name: "String..."
                                                                                              
       ▲                                ▲                                     ▲
       │                                │                                     │
       └────────────── Set Points to Song ──────────► Song Points to Device ──┘
       
       Navigation happens here          Config defines what PC to send         Target receives PC
```

---

## MIDI Configuration Checklist

For program changes to work, verify this checklist:

```
Song File (when-you-were-young-multi.yaml)
┌────────────────────────────────────────┐
│ arrangements:                          │
│   - id: lead-full                      │ ✓ Arrangement ID exists
│     midi:                              │ ✓ Has "midi" section
│       device: roland-rd700             │ ✓ Has "device" field
│       auto_patch: "Strings"            │ ✓ Has "auto_patch" field
│       └─ MUST MATCH device.id below    │
│       └─ MUST MATCH patch name below   │
│                                        │
└────────────────────────────────────────┘
              │
              │ Check these values match...
              ▼
Device File (midi-devices.yaml)
┌────────────────────────────────────────┐
│ devices:                               │
│   - id: roland-rd700                   │ ✓ Matches midi.device
│     patches:                           │
│       Strings:                         │ ✓ Matches midi.auto_patch
│         program: 48                    │ ✓ Has program number
│                                        │
└────────────────────────────────────────┘

If ANY value doesn't match: Program change won't send!
```

---

## Side-by-Side Configuration Example

Here's what the actual files look like:

### File 1: set.yaml
```yaml
entries:
  - song: when-you-were-young-multi.yaml
    arrangement: lead-full
```

### File 2: when-you-were-young-multi.yaml
```yaml
arrangements:
  - id: lead-full
    role: "Lead (Full Performance)"
    
    midi:                              ◄─── KEY CONFIGURATION
      device: roland-rd700             │
      auto_patch: "Strings"            │
                                       │
    instruments:                       │
      - id: keyboard                   │
        name: "Keyboard"               │
    pages: [...]                       │
```

### File 3: midi-devices.yaml
```yaml
devices:
  - id: roland-rd700                   ◄─── MUST MATCH midi.device
    name: "Roland RD-700"
    channel: 0
    
    patches:                           ◄─── midi.auto_patch must exist here
      Strings:                         ◄─── MUST MATCH auto_patch value
        program: 48                    ◄─── This number is sent to device
        name: "String Ensemble"
```

### Result
When you navigate to "When You Were Young":
- Sends: `Program Change 48` on channel 0
- Device receives: PC 48
- Loads: "Strings" patch

---

## Multi-Device Setup Example

If you have multiple devices:

```
set.yaml
├─ Song A: arrangement with device "rd700"
│          midi.auto_patch: "Piano" ──┐
│                                      │
└─ Song B: arrangement with device "korg"
           midi.auto_patch: "Lead" ──┐│
                                     ││
midi-devices.yaml                    ││
├─ device: rd700                      │└──► Sends PC 0 to channel 0
│   patches:                          │
│     Piano: program 0 ◄──────────────┘
│
└─ device: korg
    patches:
      Lead: program 20 ◄─────────────── Sends PC 20 to channel 1
```

---

## Error Cases: What Happens When Config Doesn't Match

### Error 1: Device ID Doesn't Match

```
Song says:              Device file has:         Result:
─────────────────────────────────────────────────────────
midi.device: "rd700"    id: "roland-rd700"      ✗ No match!
                                                 PC NOT sent
```

**Fix**: Make device IDs match exactly
```yaml
# In song:
midi:
  device: roland-rd700    # ← Changed to match

# In midi-devices.yaml:
devices:
  - id: roland-rd700      # ← Now matches!
```

### Error 2: Patch Name Doesn't Match

```
Song says:              Device has:             Result:
─────────────────────────────────────────────────────────
auto_patch: "Piano"     patches:                ✗ No match!
                          Piano: program 0      PC NOT sent
                          Synth: program 50
```

**Fix**: Make patch names match exactly (case-sensitive!)
```yaml
# In song:
midi:
  auto_patch: "Piano"     # ← Exact case

# In midi-devices.yaml:
devices:
  - id: rd700
    patches:
      Piano:              # ← Exact case match
        program: 0
```

### Error 3: Device Found But Patch Not Found

```
Device: Found ✓                        Result:
Patch: Not found ✗                     PC NOT sent
                                       Error logged
```

**Fix**: Ensure patch exists on device
```yaml
# In midi-devices.yaml:
devices:
  - id: rd700
    patches:
      Piano:              # ← Add missing patch
        program: 0
      Synth:              # ← Existing patch
        program: 50
```

### Error 4: Settings Not Enabled

```
Configuration: ✓ Correct                       Result:
Settings: ✗ Auto PC disabled                   PC NOT sent
                                               No error shown!
```

**Fix**: Enable in UI
1. Press: Tab
2. Find: "Auto Program Change on Song Load"
3. Toggle: To ON
4. Close: Press q

---

## Debug Output

When enabled correctly, you'll see this in stderr/logs:

```
Navigating to: When You Were Young
Program Change: Strings on Roland RD-700, channel 0 → program 48
```

If you see this but device doesn't change sound:
- Check MIDI cable connections
- Verify device is on correct channel
- Check device volume/speaker
- Try sending program change manually

If you don't see this:
- Review the error cases above
- Check all three files exist
- Verify settings are enabled
- Run with debug logging: `RUST_LOG=debug`

---

## See Also

- [Song Structure Reference](song-structure.md) - Full YAML schema
- [Device Configuration Guide](device-configuration.md) - Device setup
- [Settings Guide](../02-USER-GUIDE/settings.md) - Enable features
- [Navigation Guide](../02-USER-GUIDE/navigation.md) - How to navigate

---

**Last Updated**: 2024-12-07
