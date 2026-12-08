# Testing Plan for Bank Select MIDI Implementation

## Pre-Test Setup

### Equipment Required
- Raspberry Pi with battlestations built and running
- Roland RD-700 connected via MIDI interface
- Korg microKorg connected via MIDI interface
- MIDI logger configured and running
- SSH terminal access to Pi

### Configuration
Ensure `examples/midi-devices.yaml` has:
```yaml
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 1
    patches:
      - name: "Pad"
        program: 0
        bank_msb: 0
        bank_lsb: 0
      - name: "String"
        program: 10
        bank_msb: 1
        bank_lsb: 0
  
  - id: korg
    name: "Korg microKorg"
    channel: 2
    patches:
      - name: "Pad"
        program: 32
        bank_msb: 0
        bank_lsb: 0
      - name: "String"
        program: 48
        bank_msb: 1
        bank_lsb: 0
```

And `examples/when-you-were-young-multi.yaml` has:
```yaml
arrangements:
  - id: "intro"
    role: "intro"
    midi:
      instrument_patches:
        - device: "rd700"
          instrument_id: "pad"
          auto_patch: "Pad"
        - device: "korg"
          instrument_id: "synth"
          auto_patch: "Pad"
```

## Test Cases

### Test 1: Auto-Patch on Song Load (Roland)
**Objective**: Verify Roland receives Bank Select messages on song load

**Steps**:
1. SSH into Pi and tail MIDI log: `tail -f ~/.battlestations/midi.log`
2. Navigate to "When You Were Young" arrangement
3. Observe MIDI log output
4. Physically verify Roland patch changes to "Pad"

**Expected MIDI Log**:
```
[timestamp] PORT_CONNECTION: port='mio' event='connected_successfully'
[timestamp] PROGRAM_CHANGE: device='Roland RD-700' channel=1 program=0 name='Pad' bytes=[0xB0, 0x00, 0x00, 0xB0, 0x20, 0x00, 0xC0, 0x00]
[timestamp] RAW_SEND: Sending 8 bytes [bytes: 0xB0 0x00 0x00 0xB0 0x20 0x00 0xC0 0x00]
```

**Success Criteria**:
- [ ] 8 bytes sent (3 for CC0, 3 for CC32, 2 for Program Change)
- [ ] CC0 and CC32 values match YAML (bank_msb=0, bank_lsb=0)
- [ ] Program Change to program 0
- [ ] Roland physically switches to "Pad" patch

### Test 2: Auto-Patch on Song Load (Korg)
**Objective**: Verify Korg receives simple Program Change (no bank select)

**Steps**:
1. Same song/arrangement as Test 1
2. Observe Korg MIDI messages in log

**Expected MIDI Log**:
```
[timestamp] PROGRAM_CHANGE: device='Korg microKorg' channel=2 program=32 name='Pad' bytes=[0xC2, 0x20]
[timestamp] RAW_SEND: Sending 2 bytes [bytes: 0xC2 0x20]
```

**Success Criteria**:
- [ ] Only 2 bytes sent (Program Change only)
- [ ] No Bank Select messages
- [ ] Program to program 32
- [ ] Korg stays on Bank A and shows appropriate patch

### Test 3: Manual Patch Selection with Enter Key (Roland)
**Objective**: Verify bank select works with manual patch selection

**Steps**:
1. Press 'p' to open patch selection
2. Use left/right arrows to select Roland RD-700
3. Use up/down arrows to select "String" patch
4. Press Enter
5. Check MIDI log

**Expected MIDI Log**:
```
[timestamp] PROGRAM_CHANGE: device='Roland RD-700' channel=1 program=10 name='String' bytes=[0xB0, 0x00, 0x01, 0xB0, 0x20, 0x00, 0xC0, 0x0A]
[timestamp] RAW_SEND: Sending 8 bytes [bytes: 0xB0 0x00 0x01 0xB0 0x20 0x00 0xC0 0x0A]
```

**Success Criteria**:
- [ ] 8 bytes sent with bank_msb=1, bank_lsb=0
- [ ] Program change to 10
- [ ] Roland physically switches to "String" patch (Bank B)

### Test 4: Quick Select (1-9 keys)
**Objective**: Verify bank select works with quick select

**Steps**:
1. With patch selection open on Korg
2. Press '2' to select second patch
3. Check MIDI log

**Expected MIDI Log**:
```
[timestamp] PROGRAM_CHANGE: device='Korg microKorg' channel=2 program=48 name='String' bytes=[0xC2, 0x30]
[timestamp] RAW_SEND: Sending 2 bytes [bytes: 0xC2 0x30]
```

**Success Criteria**:
- [ ] 2 bytes sent (simple program change)
- [ ] Program to 48
- [ ] Patch selection closes
- [ ] Korg switches to String patch

### Test 5: Device Switching in Patch Menu
**Objective**: Verify multi-device context switching

**Steps**:
1. Open patch selection with 'p'
2. Use left arrow to cycle through devices
3. Verify device name displayed updates
4. Select patch on each device

**Success Criteria**:
- [ ] Device list displays both Roland and Korg
- [ ] Left/right arrows cycle through devices
- [ ] Patch list updates to show correct device's patches
- [ ] Sending patch from each device works correctly

### Test 6: Resend Program Change ('p' key)
**Objective**: Verify 'p' key resends current arrangement patches

**Steps**:
1. Navigate to "When You Were Young" arrangement
2. Wait for MIDI initialization
3. Press 'p' multiple times
4. Check that both devices receive patches each time

**Expected MIDI Log** (each 'p' press):
```
[timestamp] PROGRAM_CHANGE: device='Roland RD-700' channel=1 program=0 ...
[timestamp] PROGRAM_CHANGE: device='Korg microKorg' channel=2 program=32 ...
```

**Success Criteria**:
- [ ] Both devices receive patches on each 'p' press
- [ ] Bank select sent for Roland each time
- [ ] Simple program change for Korg each time
- [ ] No errors in log

## Edge Cases

### Test 7: Devices Without Bank Info
**Objective**: Verify backward compatibility with devices having no bank_msb/bank_lsb

**Steps**:
1. Create a test device in YAML without bank_msb/bank_lsb
2. Load arrangement with this device
3. Check MIDI output

**Expected**: Only Program Change sent (2 bytes)

### Test 8: Partial Bank Info
**Objective**: Verify behavior if only one of bank_msb or bank_lsb is present

**Steps**:
1. Create device with only bank_msb (no bank_lsb)
2. Load and test

**Expected**: Should use simple program change (since both are required)

## Logging Verification

### MIDI Log Format
Each program change should appear as:
```
PROGRAM_CHANGE: device='<name>' channel=<num> program=<num> name='<patch>' bytes=[hex values]
RAW_SEND: Sending <count> bytes [bytes: hex values]
```

### Channel Verification
- Roland (channel 1 in YAML) → 0xB0 or 0xC0 status (channel 0 in protocol)
- Korg (channel 2 in YAML) → 0xB1 or 0xC1 status (channel 1 in protocol)

## Rollback Plan

If tests fail:
1. Check YAML configuration for bank_msb/bank_lsb values
2. Verify MIDI port connections
3. Check device channel assignments
4. Review git log to see exact changes made
5. Revert to previous commit if needed: `git revert HEAD`

## Success Criteria Summary

All tests must pass:
- [ ] Test 1: Roland auto-patch with bank select
- [ ] Test 2: Korg auto-patch without bank select
- [ ] Test 3: Manual patch selection with bank select
- [ ] Test 4: Quick select patches
- [ ] Test 5: Multi-device switching
- [ ] Test 6: Resend with 'p' key
- [ ] Test 7: Edge case backward compatibility
- [ ] Test 8: Edge case partial bank info
- [ ] No errors in MIDI log
- [ ] No panics in application

## Post-Test

1. Document any issues found
2. Collect MIDI log for analysis
3. Take screenshots of successful patch changes
4. Create new test fixture if edge cases found
5. Update documentation with discovered behavior
