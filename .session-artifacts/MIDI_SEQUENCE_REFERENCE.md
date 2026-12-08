# MIDI Byte Sequence Reference

## Overview
This document details the exact MIDI bytes being sent by the new bank select implementation.

## Channel Mapping

YAML uses human-readable 1-indexed channels (1-16), but MIDI protocol uses 0-indexed (0-15).

Conversion: `protocol_channel = yaml_channel - 1`

| YAML Channel | Protocol Channel | Status Byte Prefix |
|---|---|---|
| 1 | 0 | 0xB0 (CC), 0xC0 (PC) |
| 2 | 1 | 0xB1 (CC), 0xC1 (PC) |
| 3 | 2 | 0xB2 (CC), 0xC2 (PC) |
| ... | ... | ... |
| 16 | 15 | 0xBF (CC), 0xCF (PC) |

## Message Structures

### Program Change Only (2 bytes)
Used for simple devices without bank selection (e.g., Korg in Bank A).

```
Byte 0: Status = 0xC0 | channel
        0xC0 = Program Change status
        channel = 0-15 (from YAML: subtract 1)
        
Byte 1: Program = 0x00-0x7F (0-127)
        MIDI program number
```

**Example**: Korg on YAML channel 2, program 32
```
0xC1    0x20
│       │
└─ 0xC0 | 1 (channel 1 = YAML channel 2)
└─ 32 in hex = 0x20
```

### Bank Select + Program Change (8 bytes)
Used for multi-bank devices (Roland, Korg with multiple banks).

```
Byte 0: CC Status = 0xB0 | channel
Byte 1: Controller = 0x00 (Bank Select MSB)
Byte 2: Value = bank_msb (0-127)

Byte 3: CC Status = 0xB0 | channel
Byte 4: Controller = 0x20 (Bank Select LSB)
Byte 5: Value = bank_lsb (0-127)

Byte 6: PC Status = 0xC0 | channel
Byte 7: Program = program (0-127)
```

**Example**: Roland on YAML channel 1, Bank B, Program 10
```
0xB0 0x00 0x01   0xB0 0x20 0x00   0xC0 0x0A
│    │    │      │    │    │      │    │
│    │    │      │    │    │      │    └─ Program 10
│    │    │      │    │    │      └─────── PC status (channel 0)
│    │    │      │    │    └────────────── LSB value
│    │    │      │    └───────────────── CC 32 (LSB)
│    │    │      └──────────────────── CC status (channel 0)
│    │    └───────────────────────── MSB value (1 = Bank B)
│    └──────────────────────────── CC 0 (MSB)
└─────────────────────────────── CC status (channel 0)
```

## Roland RD-700 Specifications

### Banks
- Bank A: MSB=0, LSB=0
- Bank B: MSB=1, LSB=0
- Bank C: MSB=2, LSB=0
- Bank D: MSB=3, LSB=0

### Program Number Map
Programs 0-10: Grand Piano, E.Piano, Harpsichord, Organ, Vibraphone, Marimba, Xylophone, Bells, Harp, Pad, String

### YAML Example
```yaml
devices:
  - id: rd700
    name: "Roland RD-700"
    channel: 1  # Will be converted to channel 0
    patches:
      - name: "Grand Piano"
        program: 0
        bank_msb: 0
        bank_lsb: 0
      - name: "E.Piano"
        program: 1
        bank_msb: 0
        bank_lsb: 0
      - name: "String"
        program: 10
        bank_msb: 1
        bank_lsb: 0
```

### Expected MIDI Bytes

**Load "Grand Piano" (Bank A, Program 0)**:
```
Bytes: [0xB0, 0x00, 0x00, 0xB0, 0x20, 0x00, 0xC0, 0x00]
       CC0 MSB=0    CC32 LSB=0    PC program 0
```

**Load "String" (Bank B, Program 10)**:
```
Bytes: [0xB0, 0x00, 0x01, 0xB0, 0x20, 0x00, 0xC0, 0x0A]
       CC0 MSB=1    CC32 LSB=0    PC program 10 (0x0A hex)
```

## Korg microKorg Specifications

### Banks
- Bank A: Patches 0-63
- Bank B: Patches 0-63 (use MSB=1 if adding to YAML)
- Bank C: Patches 0-63 (use MSB=2 if adding to YAML)
- Bank D: Patches 0-63 (use MSB=3 if adding to YAML)

### YAML Example (Bank A only)
```yaml
devices:
  - id: korg
    name: "Korg microKorg"
    channel: 2
    patches:
      - name: "Pad"
        program: 32
        # No bank_msb/bank_lsb = stays in Bank A
      - name: "String"
        program: 48
```

### Expected MIDI Bytes

**Load "Pad" (Bank A, Program 32)**:
```
Bytes: [0xC2, 0x20]
       PC channel 1, program 32 (0x20 hex)
       No Bank Select needed (defaults to Bank A)
```

**If we added multi-bank support (Bank B)**:
```
YAML:
- name: "Pad Alt"
  program: 32
  bank_msb: 1
  bank_lsb: 0

Bytes: [0xB2, 0x00, 0x01, 0xB2, 0x20, 0x00, 0xC2, 0x20]
       CC0 MSB=1    CC32 LSB=0    PC program 32
```

## MIDI Log Interpretation

### Log Entry Format
```
[timestamp] RAW_SEND: Sending X bytes [bytes: 0xAA 0xBB 0xCC ...]
```

### Identifying Message Type

**2 bytes** (simple program change):
```
RAW_SEND: Sending 2 bytes [bytes: 0xC2 0x20]
                                  │    │
                                  PC   program
```

**8 bytes** (bank select + program change):
```
RAW_SEND: Sending 8 bytes [bytes: 0xB0 0x00 0x01 0xB0 0x20 0x00 0xC0 0x0A]
                                  └─CC0───┘ └─CC32───┘ └───PC────┘
```

## Verification Checklist

When viewing MIDI logs, verify:

- [ ] Channel number in status byte matches expected
- [ ] For 8-byte messages: first 0xB0/0xB1/etc (CC status)
- [ ] Second byte of CC: 0x00 (CC0) then 0x20 (CC32)
- [ ] Third byte of each CC: bank value (0-127)
- [ ] 7th byte: 0xC0/0xC1/etc (Program Change status)
- [ ] 8th byte: program number (0-127)
- [ ] For 2-byte messages: 0xC0/0xC1/etc (PC status)
- [ ] Second byte: program number (0-127)

## Common Issues

### Wrong Channel
**Problem**: Status byte shows 0xC0 but should be 0xC1
**Cause**: Channel in YAML not decreased by 1 during conversion
**Fix**: Check midi_service.rs line 20 - channel subtraction

### Missing Bank Select
**Problem**: Only 2 bytes sent when 8 expected
**Cause**: bank_msb or bank_lsb missing or None in YAML
**Fix**: Add bank_msb and bank_lsb to patch definition

### Wrong Bank Value
**Problem**: Device selecting wrong patch
**Cause**: bank_msb/bank_lsb values don't match device manual
**Fix**: Verify device bank numbering matches YAML

### Invalid Program Number
**Problem**: Device receiving PC but patch not changing
**Cause**: Program number exceeds device's program list
**Fix**: Verify program numbers valid for device (usually 0-127)

## Testing with Wireshark/USBmon

If using USB MIDI, can capture with:
```bash
sudo tcpdump -i usbmon0 -w capture.pcap
```

Or use Audacity's MIDI monitor to verify messages.

For Roland: Check physical display shows correct patch after MIDI message.
For Korg: Check LED and display show correct patch/bank.
